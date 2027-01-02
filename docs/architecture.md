# rgui 架构说明

本文记录首轮重建后各层的职责边界、共享绘制契约、后端行为、组件依赖规则与运行期硬约束。对应规格见 `openspec/specs/`，实现验证见 `docs/verification.md`。

## 1. 总体分层与依赖方向

```text
apps/rgui-vertical-slice
├── rgui-component-counter-card
│   ├── rgui-component-panel
│   └── rgui-component-button
├── rgui-runtime
├── rgui-window
├── rgui-platform-macos ──> rgui-window
├── rgui-lang ──> rgui-macros（仅编译期）
├── rgui-graphics-cpu
└── rgui-graphics-gpu

共享向下依赖：
- rgui-component-panel / rgui-component-button ──> rgui-lang、rgui-graphics-core
- rgui-component-counter-card ──> 两个基础组件、rgui-lang、rgui-graphics-core
- rgui-runtime ──> rgui-lang、rgui-graphics-core
- rgui-window ──> 无外部依赖（平台无关生命周期/资源/错误/指标/事件契约）
- rgui-platform-macos ──> rgui-window（普通依赖仅此一项；objc2/AppKit/Foundation 仅在 macOS target 私有引入）
- rgui-graphics-cpu / rgui-graphics-gpu ──> rgui-graphics-core
```

- 基础绘制层由 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个独立 crate 组成。三者只向下依赖，不依赖 `rgui-lang`、`rgui-macros`、组件或应用。
- 语言层 `rgui-lang` 与所有组件只依赖 `rgui-graphics-core`，不直接依赖具体 CPU 或 GPU 后端。
- 运行时层 `rgui-runtime` 位于语言/布局层之上、应用之下，直接正常依赖仍恰为 `rgui-lang` 与 `rgui-graphics-core`，不依赖 CPU/GPU 后端、组件、窗口契约、平台层或宏解析器；组件不得依赖 `rgui-runtime`。
- 窗口契约 `rgui-window` 无外部依赖、无平台类型、无 `unsafe`；它只定义单窗口生命周期、结构化错误、资源台账、指标/事件、显式后端选择与适配器接口，不依赖语言、布局、图形后端或操作系统绑定。
- macOS 适配层 `rgui-platform-macos` 的普通依赖仅为 `rgui-window`；AppKit/`objc2`/Foundation 类型只在 macOS target 的私有实现中引入，公共 API 不暴露原生类型，并保持 workspace `unsafe_code = "deny"`。
- 应用 `rgui-vertical-slice` 显式依赖并选择具体后端，仍是整个工作区中唯一同时连接组件层、两个具体后端、平台无关窗口契约与 macOS 实窗适配层的成员；它同时组合既有组件、无窗口交互运行时、逻辑调度器与语言层，以及单窗口生命周期和离屏/实窗冒烟入口。
- 依赖方向始终向下；不存在反向依赖或环。

## 2. 三个绘制 crate 的职责

| Crate | 职责 | 不负责 |
|---|---|---|
| `rgui-graphics-core` | `Color`、`Point`、`Size`、`Rect`、`Affine2D`、`ConvexPolygon`、`Clip { rect, polygon }`、`RenderTarget`、`DisplayList`、`DrawCommand`、`FillRect`、`StrokeRect`、`Frame`、`RenderBackend`、`RenderError` 等共享模型与契约 | 任何 CPU/GPU 光栅化、具体设备或后端选择 |
| `rgui-graphics-cpu` | `CpuRenderer`，纯 Rust 软件离屏光栅化 | GPU 依赖、设备枚举、PNG 编码或 UI 逻辑 |
| `rgui-graphics-gpu` | `GpuRenderer`，基于 `wgpu` 的离屏纹理渲染、WGSL 着色与 RGBA8 回读 | CPU 软件回退、UI 逻辑或 PNG 编码 |

拆分收益：共享契约保持零 GPU 依赖；软件后端可在无图形适配器环境中稳定构建与测试；GPU 相关的编译成本与依赖树（`wgpu`、`pollster`、`bytemuck`）被隔离在独立包中，不污染语言层与组件层。

## 3. 共享绘制契约

### 3.1 显示列表与帧

- `DisplayList` 由 `RenderTarget`、清屏颜色和有序的 `DrawCommand` 列表组成，只描述绘制意图，不持有后端资源。
- 当前 `DrawCommand` 支持 `FillRect(FillRect)` 与 `StrokeRect(StrokeRect)`，两者都携带 `Color`、局部未缩放 `rect`、圆角半径、可选 `Affine2D`（默认单位矩阵）与精确 `Clip { rect, polygon }`；圆角半径与描边宽度为局部空间值，经 `affine` 映射到最终视觉空间。`Clip` 仅派生 `Debug + Clone + PartialEq`（有意不实现 `Copy`），`rect` 为保守 AABB 兼 scissor，`polygon` 为精确凸裁剪真值。
- `RenderBackend` 是对象安全 trait：

```rust
pub trait RenderBackend {
    fn backend_name(&self) -> &'static str;
    fn render(&mut self, display_list: &DisplayList) -> Result<Frame, RenderError>;
}
```

- `Frame` 保存 `RenderTarget` 与 `Vec<u8>` 像素缓冲；`Frame::from_pixels` 拒绝零尺寸目标或长度不匹配的缓冲，`Frame::pixel` 对越界坐标返回 `None`。
- `RenderError` 区分 `GpuUnavailable(String)`、`InvalidDisplayList(String)` 与 `Backend(String)`。

### 3.2 颜色空间与 PNG 输出

- 两个后端的内部帧缓冲都使用 **RGBA8 预乘 alpha**（straight 颜色乘以 alpha 后存储），与 `src_factor = One`、`dst_factor = OneMinusSrcAlpha` 的混合语义一致。
- 写 PNG 前由 `apps/rgui-vertical-slice/src/artifacts.rs` 的 `write_png` 把预乘 alpha 转换为 **straight alpha**；透明像素（alpha 为 0）的 RGB 写为 `0`，避免除零并保持确定性输出。
- CPU 与 GPU 使用相同的尺寸、通道顺序与预乘语义，因此同一显示列表可以逐通道比较。

## 4. CPU 与 GPU 后端行为

### 4.1 CPU 后端

- `CpuRenderer::new()` 无设备依赖，`backend_name()` 返回 `cpu-software`。
- 支持清屏、实心矩形、圆角矩形、边框、透明混合与裁剪；实心区域像素完全确定，不依赖浮点设备驱动或线程调度。仿射与精确裁剪契约下，CPU 对每条命令以 `Clip` 保守 AABB 扫描目标像素，用 `polygon.half_planes()` 精确凸半平面裁剪，共享 `fill.affine.inverse()`/`stroke.affine.inverse()` 映射到局部空间后在局部坐标计算圆角与描边 SDF；奇异矩阵、空半平面与空裁剪命令跳过。
- 相同输入重复渲染得到一致结果，作为一致性测试与无 GPU 环境的基准后端。

### 4.2 GPU 后端

- `GpuRenderer::new()` 通过 `wgpu` 请求高性能硬件适配器并创建离屏纹理管线，`backend_name()` 返回 `gpu-wgpu`。
- 目标纹理格式为 `Rgba8Unorm`，清屏颜色在写入前预乘，混合模式为预乘 alpha；绘制 uniform 扩展为 `UNIFORM_SIZE = 112`（7 个 `vec4`），携带局部 `rect`、逆仿射、圆角/描边参数与半平面计数，精确裁剪半平面经 `@group(0) @binding(1)` 只读 storage buffer `clip_planes` 传入。scissor 仅按保守 AABB 作优化，不承担精确裁剪；shader 使用与 CPU 相同的逆仿射在局部空间计算圆角/描边 SDF，并以同一半平面集合精确裁剪。
- 拒绝 `wgpu::DeviceType::Cpu` 软件适配器；无可用硬件适配器、设备创建失败或仅发现软件适配器时，返回 `RenderError::GpuUnavailable(reason)`，**不 panic、不静默回退 CPU**。
- 只有显式请求 GPU 且硬件可用时才输出 GPU 帧；调用方若需要 CPU 结果，必须显式选择 CPU 后端。

### 4.3 一致性约束

- CPU 与 GPU 必须返回相同宽高与相同通道布局的 RGBA8 帧缓冲。
- 测试要求实心区域内部像素逐通道完全一致，圆角与边缘像素的最大通道差不超过测试声明的容差 `3`。
- 当前环境实测 `render_consistency` 与垂直切片测试的最大通道差均为 `0`，两份 PNG 文件逐字节哈希一致（详见 `docs/verification.md`）。

## 5. 垂直切片应用与退出码

`apps/rgui-vertical-slice` 以 `320 x 200` 视口组合 `rgui-component-counter-card`，通过 `script!` 编译出的本地状态更新逻辑处理点击，再把同一显示列表分别交给 CPU 与 GPU 后端：

- 既有 `VerticalSlice` 保持手动状态分发接口；`VerticalSliceSession` 私有组合 `InteractionRuntime` 与 `RuntimeScheduler`，通过前者接收规范化输入，通过后者接收逻辑时间、定时器与任务消息，并在状态变化后重建视图、同步布局与标记 `LAYOUT | PAINT` 帧请求。
- 产物路径：`artifacts/renders/vertical-slice-cpu.png` 与 `artifacts/renders/vertical-slice-gpu.png`。
- `--backend cpu`：CPU 成功退出 `0`；渲染或写文件失败退出 `1`。
- `--backend gpu`：硬件 GPU 可用时退出 `0`；`GpuUnavailable` 或其他渲染失败退出 `1`，不回退生成 CPU 产物。
- `--backend both`（默认）：CPU 必须成功；GPU 可用时同时生成两份产物并退出 `0`；GPU 不可用时 stdout 输出 `GPU unavailable: <reason>`，保留 CPU 产物并退出 `0`；其他 GPU 错误退出 `1`。
- 非法或重复参数：stderr 输出用法并退出 `2`。
- 单窗口实窗冒烟入口：`cargo run -p rgui-vertical-slice -- --window-smoke --backend cpu` 或 `--backend gpu`；要求显式单一后端，缺失、传入 `both`、重复标志、未知参数或缺少值均输出 usage 并退出 `2`。
- 实窗冒烟成功时退出 `0` 并输出 `window smoke succeeded: backend=<cpu|gpu> state=Stopped resources=4/4 active=0 artifact=artifacts/windows/macos-single-window-smoke.json`；后端不可用或平台/验证失败退出 `1` 且不写成功 JSON。
- artifact 位于 `artifacts/windows/macos-single-window-smoke.json`，采用临时文件原子替换；写失败退出 `1` 并清理 `.tmp`，失败运行不保留旧成功产物。既有离屏路径失败退出 `1`，不调用窗口冒烟入口、不生成窗口冒烟产物。
- `M1-D1` 成功冒烟只验证窗口创建、两次尺寸变化观测、原生关闭归一化与逆序资源清理（`created=4`、`released=4`、`active=0`），产物明确记录 `pixels_presented=false`、`screenshot=null`；`GpuRenderer` 仍只做离屏渲染，不创建窗口表面。
- 单窗口契约、错误、资源、指标/事件与 macOS 适配细节见 `docs/window-lifecycle-macos.md`；`M1-D1` 不实现 `M1-D2`–`M1-D4` 的文本/图片表面呈现、输入/IME 或端到端演示。

## 6. 编译期语言层与运行期硬约束

- `view!`、`style!`、`script!` 均由 `rgui-macros` 在编译期解析并展开为原生 Rust 代码；`rgui-lang` 只提供展开后代码所需的普通 Rust 数据结构、布局树模型与样式解析函数。
- **硬约束一**：运行期不允许 HTML/CSS/JavaScript 解释器、脚本引擎、动态执行器、JIT、运行期语法解析器。
- **硬约束二**：生成的 UI 与行为状态必须由 Rust 所有权、借用与普通 Rust 堆分配管理，不允许依赖 tracing GC、GC 托管对象图或外部 VM 堆。
- `syn`、`quote`、`proc-macro2` 仅作为 `rgui-macros` 的编译期依赖存在；不得进入运行期依赖闭包。
- 运行期依赖审计测试（`tools/rgui-workspace-checks/tests/runtime_dependencies.rs`）按目标 kind 剪枝过程宏子树，检查语言层、全部组件与应用包的正常依赖闭包不含动态引擎、JIT、tracing GC 或运行期 HTML/CSS/JS 解析器。

### 6.1 布局树与几何查询

- 1.17 兼容基线：保留 `Transform::Skew { x_degrees, y_degrees }`、`Affine2D::skew_degrees` 与严格编译期 `skew(<angle>deg)` / `skew(<angle>deg, <angle>deg)` 语义，双轴 skew 退化、奇异矩阵与零缩放轴继续不可见且不可命中。
- 1.18 变换列表扩展：公开 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError` 与 `Transform::List(TransformList)`；`style!` 在编译期严格接受 1–8 个以 ASCII 空白分隔的 `translate`/`scale`/`rotate`/`skew`，单函数继续展开旧变体、多函数展开 `Transform::List`，无运行期 CSS 解析器。布局按 `acc.after(function)` 将列表折叠为 `F1 ∘ F2 ∘ ... ∘ Fn`，对整个列表仅应用一次 `T(origin) ∘ list ∘ T(-origin)`，再沿祖先链按 `parent ∘ own` 传播，并继续由显示列表、命中、运行时与 CPU/GPU 共享同一最终仿射、精确凸裁剪与半平面；无 GPU 专用列表分支，GPU uniform/storage 布局不变。
- 1.19 矩阵仿射扩展：公开 `Transform::Matrix { a, b, c, d, tx, ty }` 与 `TransformFunction::Matrix { a, b, c, d, tx, ty }`；`style!` 在编译期严格解析小写 `matrix(a, b, c, d, tx, ty)`（六个有限十进制参数，允许可选符号/小数及参数外围 ASCII 空白），单矩阵展开 `Transform::Matrix`、列表项展开 `TransformFunction::Matrix`，无运行期 CSS 解析器。矩阵按 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty` 映射为 `Affine2D`；归一化将有限分量钳制到 `±(f32::MAX / 4.0)`，`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`、负零归 `+0.0`。单矩阵与所有列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`；列表保持 `F1 ∘ ... ∘ Fn`（`acc.after(function)`）并沿祖先按 `parent ∘ own` 传播。单矩阵及所有 `Transform::List` 的旧标量字段回退默认投影，显式单位/零矩阵仍保持有效 `transform` 身份；CPU/GPU 共享最终仿射、精确多边形与局部 SDF，无 GPU 专用矩阵分支且 `UNIFORM_SIZE = 112` 不变。
- 1.20 单轴切变扩展：`style!` 在编译期严格解析区分大小写的 `skewX(<angle>deg)`/`skewY(<angle>deg)`，单参数复用小写 `deg` 十进制与有限性校验；单函数映射到既有 `Transform::Skew { x_degrees, y_degrees }`（`skewX(a)` 为 `(a, 0.0)`、`skewY(b)` 为 `(0.0, b)`），列表项映射到既有 `TransformFunction::Skew`，不新增枚举变体或字段；`skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`，无运行期 CSS 解析器。复用 `Affine2D::skew_degrees`、`F1 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)` 与祖先 `parent ∘ own` 传播；有限角钳制到 `±(f32::MAX / 4.0)`，非有限归 `0.0`、负零归 `+0.0`，单轴投影保留旧 `skew_x_degrees`/`skew_y_degrees`，显式 `skewX(0deg)`/`skewY(0deg)` 保持有效 `transform` 身份，奇异或溢出映射不可见不可命中；无 GPU 专用 skewX/skewY 分支，沿用 CPU/GPU 最终仿射、精确多边形与局部 SDF 契约。
- 1.21 单轴平移/缩放函数扩展：`style!` 在编译期严格解析区分大小写的 `translateX(<x>)`/`translateY(<y>)`/`scaleX(<s>)`/`scaleY(<s>)`，函数名紧邻 `(` 且每项恰好一个无逗号有限参数；单函数分别映射到既有 `Transform::Translate { x: a, y: 0.0 }`、`Transform::Translate { x: 0.0, y: b }`、`Transform::Scale { x: a, y: 1.0 }`、`Transform::Scale { x: 1.0, y: b }`，列表项映射到既有 `TransformFunction::Translate`/`TransformFunction::Scale`，不新增公开枚举变体或字段；`translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`，单参数 `scale(a)` 仍为 `(a, a)`。平移复用坐标解析与归一（非有限归 `0.0`、有限钳制到 `f32::MAX / 4.0`、负零归 `+0.0`），缩放复用无单位十进制解析与归一（非有限归 `1.0`、有限钳制到 `±1_000_000.0`、负零归 `+0.0`）；沿用 `Affine2D`、`F1 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)` 与祖先 `parent ∘ own` 传播。显式 `translateX(0px)`/`translateY(0px)`/`scaleX(0)`/`scaleY(0)`/`scaleX(1)`/`scaleY(1)` 保持有效 `transform` 身份；奇异或溢出保持有限确定、`inverse() == None`、不可见、无显示命令且不可命中。无 GPU 专用 translateX/translateY/scaleX/scaleY 分支，无运行期 CSS 解析器，`UNIFORM_SIZE = 112` 不变；自 1.21 起有效 `transform` 按 1.18/1.19/1.20/1.21 参与包含块候选、条件固定隔离、层叠上下文与 `Auto` 原子性。
- 1.22 百分比平移扩展：`style!` 在编译期严格解析 `translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)` 的受限 `px`/`%` 坐标（如 `translate(10%, 20%)`、`translateX(-50%)`），未指定轴生成 `Length::Px(0.0)`，公开 `Transform::Translate`/`TransformFunction::Translate` 字段迁移为既有 `Length` 并保留显式零与 `Length::Percent` 身份；百分比仅在布局视觉阶段以元素最终本地 border_box 同轴宽高为基准，用 `f64` 解析 `base * percent / 100.0` 并有限钳制、非有限归零、负零归一。列表继续按 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`）保序、整表一次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 传播，单 `Translate` 保持直接平移路径，`LayoutNode.translate: Point` 投影解析后的像素值。无运行期 CSS/几何解析器、无 GPU 专用百分比平移分支、无新增 uniform/storage 布局或依赖、无 `unsafe`；`scale`/`rotate`/`skew`/`matrix` 百分比仍被拒绝。
- 1.23 百分比原点扩展：`style!` 在编译期严格解析 `transform-origin` 恰好两个 ASCII 空白分隔坐标（如 `transform-origin: -12.5% +4px;`），每轴支持裸数字、紧邻小写 `px` 或 `%` 并按轴混合；公开 `TransformOrigin { x: Length, y: Length }`，`Style.transform_origin` 迁移为 `Option<TransformOrigin>`，`normalize_signed_length` 对两轴执行 signed 归一（保留 `Px`/`Percent` 身份、非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，规范化阶段不提前折算百分比）。百分比仅在最终本地 `border_box` 上以 `f64` 计算并钳制/归零，缺省解析为未缩放本地边框盒中心，显式零/缺省中心身份保留，仅原点不构成 transform 身份。单 `Translate` 不读取原点，其余单函数、矩阵与完整列表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`、祖先保持 `parent ∘ own`；精确凸裁剪/命中/CPU/GPU 与无窗口运行时共享同一最终仿射。无运行期 CSS/几何解析器、无 GPU 专用原点分支、无新增 uniform/storage 布局或依赖、无 `unsafe`，`UNIFORM_SIZE = 112` 不变；`transform-origin` 关键字、单值/三值简写、`calc()`、其他单位与三维原点仍不在当前子集内。
- 1.24 百分比缩放扩展：`style!` 的 `scale`/`scaleX`/`scaleY` 参数独立接受有限十进制无单位值或紧邻小写 `%` 的百分比（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），编译期折算以 `f64` 计算 `percent / 100.0` 后折算为有限 `f32` 比例、负零归 `+0.0`，直接展开既有 `Transform::Scale { x: f32, y: f32 }` / `TransformFunction::Scale { x: f32, y: f32 }`；公开模型不变（既有公开 `f32` 模型），`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份，显式 `scale(100%)`/`scaleX(1)` 等保留 `Some` 身份；宏不提前钳制上限，布局继续按 `±1_000_000.0` 归一，列表、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 与精确几何/双后端协议不变。无运行期 CSS/几何解析器、无 GPU 专用缩放百分比分支、无新增 uniform/storage 布局或依赖、无 `unsafe`，`UNIFORM_SIZE = 112` 不变；当前百分比拒绝仅余 `rotate`/`skew`/`matrix`。
- 1.25 角度单位扩展：`style!` 的 `rotate`、`skew`、`skewX`、`skewY` 每个角度参数接受紧邻且严格小写的 `deg`、`rad`、`grad`、`turn`，执行 `严格语法`（可选符号、至多一个小数点、外围 ASCII 空白）与完整 `拒绝矩阵`，拒绝裸数字、`%`、其他单位、错误大小写、数字与单位间空白、表达式、`calc()`、指数、非有限与溢出；宏以 `f64` 换算并按 `f64 → f32` 检查原始值、结果与最终 `f32` 的 `有限性`，`负零` 归 `+0.0`，直接展开既有 `Transform::Rotate`/`Transform::Skew` 与 `TransformFunction::Rotate`/`TransformFunction::Skew` 的 `f32` 度字段。`公开模型不变`，不新增 `Angle`/`AngleUnit` 类型、字段或变体，等价写法 `不保留源码词法身份`；`rotate` 换算后复用既有 `normalize_rotate_degrees` 的 `(-180, 180]` `归一`（`0.5turn = 180deg`、`1turn = 0deg`，布局归一幂等），`skew`/`skewX`/`skewY` 保持 `非周期` 存储角，`未指定轴` 为 `+0.0` 并保持 `单轴等价`；列表 `F1 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、精确凸裁剪/逆仿射命中/局部 SDF 与 CPU/GPU/runtime 最终仿射不变。无运行期 CSS/几何解析器、无 GPU 专用角度分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无 `新依赖` 或 `unsafe`；`成熟库评估` 覆盖 `cssparser`/`lightningcss`/`euclid`/`kurbo` 并均 `不引入`；实际完成 `夹具迁移`（移除 5 组旧角度拒绝夹具、迁移 `style_transform_skew_axis_units` 与 `style_transform_rotate_multi_function`、新增 3 个 pass 与 3 组拒绝矩阵），`剩余非目标` 包括非四标准角度单位、百分比、源码词法类型、三维/透视、`clip-path`、动画、运行期解析、JIT/GC 与 unsafe。
- `compute_layout` 与 `compute_layout_with_scroll_offsets` 将视图、样式与有序 `source_path -> ScrollOffset` 映射计算为独立 `LayoutTree`，集中保存正常流与最终视觉几何、有效裁剪区域、可见性、层叠顺序、定位与溢出元数据、实际生效滚动偏移及绘制属性快照；`compute_layout` 等价于空映射零偏移入口。内部以 `NormalizedStyle` 保留逐轴 `overflow_x`/`overflow_y`、归一化 `overflow_clip_margin`、归一化自身 `transform_list`（将 `Transform`、`Transform::Matrix` 或 `Transform::List` 规范为 1–8 项有序列表；`transform_source` 保留原始 `Option<Transform>` 供有效身份与旧字段兼容投影）、归一化兼容字段 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 与归一化 `transform_origin: Option<TransformOrigin>`（两轴经 `normalize_signed_length` 做 signed 归一，保留 `Px`/`Percent` 身份且不提前折算百分比）、基于原始 `Style.transform.is_some()` 的 `has_transform`（显式零平移、零/负缩放、`rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`skewX(0deg)`/`skewY(0deg)`、显式单位/零 `matrix(1, 0, 0, 1, 0, 0)`/`matrix(0, 0, 0, 0, 0, 0)`、显式零或单位列表与非有限归一化后仍保留有效身份；仅设置 `transform_origin` 不构成有效 `transform`），以 `NodeVisualMeta` 记录逐轴溢出、裁剪边距、滚动、裁剪状态、自身 `transform_list`、兼容 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 投影、`transform_origin` 与最近有效 `transform` 祖先区块；`LayoutNode` 公开权威轴字段、`overflow_clip_margin`、归一化 `transform_list`、兼容标量投影 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 与 `transform_origin` 以及 `local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`（`transform_list` 只记录节点自身规范化列表；仅单个旧四函数在恰有 1 项时按 1.17 规则记录该自身函数，单 `Matrix` 及所有 `Transform::List`（含程序化单项列表）的旧标量字段回退默认投影且均不累计祖先，`skew` 存储角不按 `180°` 取模，`LayoutNode.transform_origin` 仍是最终本地 `border_box` 解析后的 `Point`（百分比以 `f64` 计算，缺省中心，显式零/缺省中心身份仅在 `Style` 保留）；`border_box`/`content_box`/`clip_rect` 为对应精确多边形的保守 AABB），`LayoutNode.overflow` 仅是按 `Visible < Clip < Hidden < Auto < Scroll` 计算的保守聚合投影，不参与内部布局决策。正常流、尺寸、flex、滚动、粘性、包含块与布局树关系继续使用未缩放几何；正常流遍历同时传递目标视口、最近绝对定位包含块与最近有效 `transform` 祖先区块；正常流建树后逐个有效可滚动轴基于未滚动正常流基础几何计算 `[0, max_scroll]` 并归一化/钳制偏移，再生成逐轴滚动后基础几何与滚动感知粘性位移，最后执行独立视觉几何阶段，先由祖先滚动、相对偏移与粘性位移构成未缩放基准，再以解析后的未缩放本地 `transform_origin` 对整个规范化列表锚定一次构造节点 `Affine2D`（仅单 `Translate` 不读取原点；其余旧单函数 `Scale`/`Rotate`/`Skew`、单 `Matrix` 与所有 `Transform::List`（含程序化单项列表）均为 `T(origin) ∘ M_own ∘ T(-origin)`，其中列表 `M_own = F1 ∘ ... ∘ Fn` 由 `acc.after(Fi)` 折叠），并沿祖先链严格按 `parent ∘ own` 生成 `local_to_final` 与精确多边形；无有效 `transform` 祖先的固定节点以目标视口锚定并重置祖先视觉与裁剪，存在有效 `transform` 祖先的固定节点以候选 `content_box` 求解并累计祖先视觉与裁剪。
- 布局求解按阶段推进：长度/权重归一化与 `min/max` 区间钳制（根节点以目标视口为包含块，子项以直接父容器同物理轴的 `content_box` 为包含块；`Length::Percent` 按包含块解析，`BoxSizing::ContentBox` 显式尺寸先加 `2 * padding` 转为边框盒候选再应用边框盒 `min/max`，`flex-basis: Px` 仍为边框盒基值，`border_width` 仅参与绘制） → 递归固有尺寸与主轴/假设交叉轴基础值计算（`flex-basis`/显式尺寸/固有尺寸；无确定包含块时百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束，交叉轴取最大子项贡献且不计间距） → 按 `(order, source_index)` 稳定确定视觉定位顺序，并按初始外框主轴尺寸与解析后的主轴间距贪心换行分组（`Row` 主轴使用 `column-gap`、`Column` 主轴使用 `row-gap`，未声明时回退 `gap`；`nowrap` 保持单行兼容） → 每个非空行独立执行 `flex-grow`/`flex-shrink` 加权冻结分配与 `justify-content` 主轴分布 → 计算行盒初始/最终交叉尺寸与 `align-content` 分布、`align-self` 行内覆盖（含 `wrap-reverse` 反向交叉轴映射；`Row` 行间使用 `row-gap`、`Column` 行间使用 `column-gap`，未声明时回退 `gap`） → 按原始 `source_index` 写回几何并递归建树。每个阶段只产出有限、非负的长度，越界或负自由空间保持确定回退。
- 定位支持 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 与四边 `Inset::{Auto, Px(f32), Percent(f32)}`，缺省为 `Static` 且忽略全部 inset。`Relative` 解析本地视觉偏移：`top`/`bottom` 控制纵轴且 `top` 优先、`bottom` 正值向上取负，`left`/`right` 控制横轴且 `left` 优先、`right` 正值向左取负；`Auto` 回退同轴另一侧，非有限 inset 归一化为数值零但保留“已指定”身份，百分比参照直接父节点正常流 `content_box` 或根视口。正常流包含块与绝对/固定定位包含块分离：绝对节点从父级向根回溯最近的满足 `Position != Position::Static` 或具有有效 `transform` 的祖先，以其正常流 `content_box` 为包含块（`Sticky` 使用未移位正常流内容盒），跳过无候选条件的祖先，根或无候选祖先回退目标视口；固定节点从父级向根回溯最近有效 `transform` 祖先，以其正常流 `content_box` 为包含块并累计祖先视觉与裁剪，无有效 `transform` 祖先时回退目标视口并忽略祖先的定位、相对偏移、绝对求解位置、裁剪与可见性，`LayoutTree::is_fixed_viewport_isolated` 仅对后者返回 `true`；粘性节点完整参与正常流与 flex 分配，逐轴独立寻找最近同轴可滚动祖先，并按该轴滚动后视口（无同轴滚动祖先时该轴回退目标视口）与父正常流 `content_box` 逐轴求解区间位移，两轴允许参照不同滚动容器，同轴 `top`/`left` 优先于 `bottom`/`right`，百分比 inset 参照视口，空区间位移为零。
- 受限静态 2D 变换支持 `Transform::{Translate { x, y }, Scale { x, y }, Rotate { degrees }, Skew { x_degrees, y_degrees }, Matrix { a, b, c, d, tx, ty }, List(TransformList)}`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList` 与 `TransformListError`、`TransformOrigin { x: Length, y: Length }`、`Style.transform: Option<Transform>`、`Style.transform_origin: Option<TransformOrigin>` 与受限编译期 `style! transform: translate(...)`/`scale(...)`/`rotate(<angle>deg)`/`skew(<angle>deg)`/`skew(<angle>deg, <angle>deg)`/`matrix(a, b, c, d, tx, ty)` 的 1–8 项 ASCII 空白列表与 `transform-origin` 语法（单函数生成旧变体或 `Transform::Matrix`、多函数生成 `Transform::List`；两轴支持无单位/`px`/`%` 按轴混合，如 `transform-origin: -12.5% +4px;`）；`Style::apply_over` 对 `transform` 与 `transform_origin` 分别执行 `other.or(self)` 独立级联。有效 `transform` 严格按原始 `Style.transform.is_some()` 判定，显式零平移、零/负缩放、`rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、显式单位/零矩阵、显式零或单位列表、角度回绕到 `0` 的旋转与非有限分量归一化后仍保留有效身份；仅设置 `transform_origin` 不构成有效 `transform`。`translate` 经有符号归一化；`scale` 非有限分量归一化为 `1.0` 且有限分量钳制到 `±1_000_000.0`；`rotate` 非有限角度归一化为 `0.0`，有限角度归一到 `(-180, 180]`，`0`/`±90`/`±180` 使用精确矩阵值；`skew` 非有限角归 `0.0`、有限角按有符号方式钳制到 `±MAX_LAYOUT_EXTENT`、`-0.0` 归零，不改写为 `180°` 周期存储角、不累计祖先；`matrix` 有限分量钳制到 `±(f32::MAX / 4.0)`、`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`、`-0.0` 归 `+0.0`；`TransformOrigin` 两轴经 `normalize_signed_length` 保持 `Px`/`Percent` 身份、非有限归 `0.0`、有限钳制到 `±(f32::MAX / 4.0)`、`-0.0` 归 `+0.0`，不提前折算百分比。矩阵映射精确为 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`。单函数与列表只进入最终视觉阶段：单 `Translate` 不读取原点，`Scale`/`Rotate`/`Skew`/`Matrix` 与所有 `Transform::List`（含程序化单项列表）以最终本地 `border_box` 解析后的 `transform_origin` 为锚点，单矩阵 `M` 或整个规范化列表 `M_list = F1 ∘ ... ∘ Fn`（`acc.after(Fi)`）组合并只应用一次 `T(origin) ∘ M ∘ T(-origin)`，`Affine2D::skew_degrees` 以 `a = 1`、`d = 1`、`b = skew_component(y)`、`c = skew_component(x)` 在 `f64` 中按 `180°` 周期求值，非有限角归零且 `0`/`45`/`90`/`135` 使用精确系数、`90` 正向钳制到 `MAX_AFFINE_COMPONENT`；节点自身 `Affine2D` 使用 `f64` 中间计算，随后按最近祖先到根祖先严格沿 `parent ∘ own` 复合为 2×3 的 `local_to_final`（分量按 `MAX_AFFINE_COMPONENT` 钳制、`-0.0` 归一，`inverse` 以相对行列式阈值 `SINGULAR_REL_EPSILON = f32::EPSILON as f64` 判定奇异），不进行运行期 CSS 解析；有效 `transform` 建立层叠上下文并成为绝对/固定包含块候选、影响后代视觉与裁剪，但仍不创建滚动容器、不改变正常流或触发重排；`Position::Fixed` 仅在其无有效 `transform` 祖先时作为视口隔离边界清空祖先累计并保留自身视觉贡献，嵌套固定按最近有效 `transform` 候选重新判定。`LayoutNode.transform_list` 只记录节点自身规范化 1–8 项列表，旧标量字段 `LayoutNode.translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 仅单个旧四函数沿 1.17 规则投影，单 `Matrix` 与所有 `Transform::List`（含程序化单项列表）回退默认值且均不累计祖先，`LayoutNode.transform_origin` 记录最终本地 `border_box` 解析后的像素 `Point`（百分比用 `f64` 解析，缺省为未缩放本地边界盒中心，显式零/缺省中心身份保留在 `Style`）；最终 `border_polygon`/`content_polygon`/`local_to_final` 与裁剪、显示、命中统一消费同一最终仿射结果，奇异或不可逆仿射（含矩阵、列表任一项奇异、双轴 skew 退化或组合后奇异）节点不可见、显示列表跳过且不可命中。
- 相对定位不改变正常流求解结果：节点尺寸、兄弟位置、父容器尺寸、flex 换行/对齐/分配、`order`、节点 ID、父子关系与来源路径保持不变；`LayoutNode` 公开 `position: Position` 与仅含 `Relative` 自身本地偏移的 `relative_offset: Point`，静态、绝对、固定与粘性节点恒为零。粘性节点与静态节点一样参与正常流与 flex 分配；绝对与固定定位子节点脱离 flex 正常流，不参与父级行分组、gap、grow/shrink、交叉轴拉伸、游标推进或固有/父级尺寸贡献，但保留直接父子关系、`children` 顺序、`source_path`、`source_children`、节点身份与源先序；绝对节点后代按该节点求解后的正常流 `content_box` 排布，固定节点与粘性节点未移位正常流内容盒同样成为后代绝对定位的最近定位祖先，并可继续被人为嵌套的绝对定位节点继承。
- 绝对轴求解按包含块分别处理横纵轴：两侧指定且尺寸自动时按 `max(0, cb_size - start - end - 2 * margin)` 拉伸并应用 `min/max`；两侧指定且有明确尺寸时起始侧优先；仅终点侧指定时以对应边锚定；无侧指定时落在包含块起点加 `margin`；`Auto` 与缺省均视为未指定。求解复用 `box-sizing`、`min/max` 与百分比包含块规则，非有限 inset 作为已指定数值零，坐标与拉伸使用 `f64` 中间精度并钳制到安全范围。
- 逐轴滚动范围与偏移归一化：仅 `overflow_x`/`overflow_y` 为 `Scroll` 或 `Auto` 的轴按未滚动正常流基础 `border_box` 计算该轴滚动范围，排除脱离正常流的 `Absolute`/`Fixed` 子树与视觉偏移；`ScrollOffset` 每轴非有限值归零、负值归零，经 `f64` 中间精度钳制到 `MAX_LAYOUT_EXTENT` 与该轴 `[0, max_scroll]`，不可滚动轴恒为零。未知路径、两轴均不可滚动、零范围与零视口得到确定零偏移；容器自身不因自身偏移移动，祖先滚动沿后代逐轴累计，嵌套滚动逐轴叠加，`Fixed` 节点及其子树同时清空两轴外层滚动累计并独立处理内部滚动。
- 正常流建树、逐轴滚动范围与绝对/固定轴求解完成后执行确定性视觉阶段：先基于祖先滚动累计逐轴生成滚动后基础几何，再以逐轴最近同轴可滚动祖先的滚动后视口（无同轴滚动祖先时该轴回退目标视口）、滚动后节点基础几何与父正常流 `content_box` 预计算每个粘性节点的本地逐轴位移；随后将祖先滚动平移、`Relative` 本地偏移与粘性位移分开计算并沿祖先链累计一次，生成最终 `border_box` 与按 padding 内缩的 `content_box`。绝对节点可由该阶段随滚动、相对与粘性祖先整体移动而不会重复累计；固定节点处同时重置两轴祖先滚动、相对偏移与粘性位移累计及两轴裁剪基准，固定子树只累计自身内部的滚动、相对偏移与粘性位移，嵌套固定节点重新以目标视口锚定。最终坐标可为负但始终有限，宽高非负，`content_box` 不越出 `border_box`。
- `order` 只重映射子项 `border_box` 的视觉位置，不重排 `LayoutTree::children`、`source_path`、节点插入顺序或源先序；最终 `stacking_order` 与同值 `z-index` 决胜始终按原树先序派生，不因 `order` 重排。多行几何继续由同一 `LayoutTree` 输出给 `display_list` 与 `hit_test`，不新增第二套命中推算。
- 精确凸裁剪在视觉阶段按最终仿射几何重算：目标视口保持固定，根节点以目标视口 `Rect` 经 `ConvexPolygon::from_rect` 得到初始 `clip_polygon`；每个轴独立读取归一化 `overflow_x`/`overflow_y` 与 `overflow_clip_margin`，`Visible` 在该轴原样传递继承到的多边形，`Clip` 先在未缩放本地 `border_box` 上按该轴裁剪边距向两端扩展，再经节点 `local_to_final` 映射为轴带半平面并与继承多边形做精确凸求交，`Hidden`/`Scroll`/`Auto` 只改变该轴后代裁剪而不裁剪节点自身，且仅 `Clip` 轴应用边距扩展。多级裁剪祖先按从根到叶顺序逐层对 `ConvexPolygon` 做精确半平面求交，最终得到单一 `clip_polygon`；`clip_rect` 只是 `clip_polygon.bounds()` 的保守 AABB，空交集、边界接触、零面积或非有限结果统一收敛为空多边形并把 `clip_rect` 归一化为 `(0,0,0,0)`，因此所有裁剪区有限、宽高非负且重复计算确定一致。视口隔离的固定节点及其固定子树跳过祖先两轴裁剪并重置为目标视口基准，具有有效 `transform` 祖先的固定节点不逃逸祖先裁剪并继续参与仿射链与精确交集；视口隔离固定节点自身非 `Visible` 轴以最终 `border_polygon`（`Clip` 轴先本地扩展再仿射）裁剪该轴普通与绝对后代，但不裁剪后续视口隔离固定后代。粘性节点不重置祖先裁剪（含 `Clip` 与边距扩展），其自身非 `Visible` 轴同样以最终 `border_polygon`（`Clip` 轴先本地扩展再仿射）裁剪该轴普通与绝对后代，无有效 `transform` 祖先的固定后代仍逃逸并重新以视口为两轴裁剪基准。被完全裁掉的后代保留树结构、最终几何与关系，仅 `visible = false`；可见性以本地边框盒正有限宽高、`local_to_final.inverse()` 存在、本地内容盒有限非负与 `border_polygon.intersection(&clip_polygon).area() > 0.0` 判定。
- 层叠顺序在视觉阶段后一次性派生：根节点始终建立根层叠上下文，非根节点在 `z_index` 为 `ZIndex::Integer(_)` 或存在有效 `Style.transform` 时建立独立上下文，`ZIndex::Auto` 且无有效 transform 不创建上下文且其显式整数后代归属最近祖先上下文；仅由有效 `transform` 触发且 `ZIndex::Auto` 的上下文保留正常流组身份并作为原子成员参与父级排序。每个上下文先输出自身，再按负整数、正常流、正整数三组稳定排序（同值按原树先序），显式子上下文与 `Auto` transform 上下文整体原子化且内部 `z-index` 不逃逸。最终 `stacking_order` 为连续唯一序列，`z-index` 不改变几何、裁剪或可见性；相对、绝对、固定与粘性定位本身均不创建层叠上下文，也不改变 `z-index`/`stacking_context`/`stacking_order`。
- `LayoutTree::display_list` 与 `LayoutTree::hit_test` 共用同一份最终布局几何（含祖先滚动平移、相对偏移、粘性最终位移与自身/祖先 `Affine2D` 复合结果）与最终 `stacking_order`，只读取 `local_to_final`、`local_border_box`、`local_content_box`、`border_polygon`、`content_polygon`、`clip_polygon`、`clip_rect`、`visible` 等最终字段，不重新解析样式、滚动状态或偏移；`display_list` 跳过不可见或不可逆节点，命令携带局部边框盒、局部圆角/描边宽度、`local_to_final` 与 `Clip { rect, polygon }`；`hit_test` 在可见节点中按 `stacking_order` 降序检查有限查询点是否满足 `clip_polygon.contains(point)`、`local_to_final.inverse()` 成功、逆映射本地有限且落在半开 `local_border_box` 内，奇异矩阵、零缩放轴与双轴 skew 退化不可命中；`build_display_list` 只是 `compute_layout(...).display_list()` 的兼容包装，避免旧入口与显式两步流程产生分歧。
- 共享几何契约位于 `rgui-graphics-core`：`Point` 与半开 `Rect::contains`、正面积 `Rect::intersection`/`intersects`、2×3 仿射 `Affine2D`、规范凸多边形 `ConvexPolygon`（`from_rect`/`bounds`/`contains`/`area`/`transformed`/`intersection`/`half_planes`）与携带 `rect` + `polygon` 的 `Clip` 不依赖任何上层包或具体绘制后端。
- 当前布局闭环支持像素与百分比长度（`Length::{Px, Percent}` 用于 `gap`/`row-gap`/`column-gap`、宽高、四向 `min/max` 与 1.22 `translate`/`translateX`/`translateY` 坐标）、`BoxSizing::{BorderBox, ContentBox}`、逐轴 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 与 `overflow`/`overflow-x`/`overflow-y` 语法、受限非负有限像素 `overflow-clip-margin`、`ScrollOffset`、`compute_layout_with_scroll_offsets`、`ZIndex::{Auto, Integer(i32)}`、`Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 的定位基础、`Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`/`MAX_TRANSFORM_FUNCTIONS = 8`/`TransformFunction`/`TransformList`/`TransformListError`/`Style.transform`/`TransformOrigin { x: Length, y: Length }`/`Style.transform_origin`/`LayoutNode.transform_list`/`translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees`/`transform_origin`（`transform_list` 仅记录自身规范化 1–8 项列表，旧标量字段仅单个旧四函数为兼容投影，单矩阵及所有列表回退默认值）、编译期受限 `translate(x)`/`translate(x, y)`/`translateX(x)`/`translateY(y)`（1.22 起坐标支持无单位/`px`/`%`，如 `translate(10%, 20%)`、`translateX(-50%)`）/`scale(...)`/`scaleX`/`scaleY`（1.24 起 `scale`/`scaleX`/`scaleY` 每个参数支持无单位/`%`，如 `scale(50%)`、`scaleX(-25%)`，编译期以 `f64` 折算为有限 `f32` 比例，公开 `f32` 模型不变且不保留源码词法身份）/`rotate`/`skew`/`skewX`/`skewY`（1.25 起角度参数支持紧邻严格小写 `deg`/`rad`/`grad`/`turn`，编译期 `f64 → f32` 检查有限性并归零负零；`rotate` 复用既有归一、`skew` 保持非周期，未指定轴 `+0.0`）/`matrix(a, b, c, d, tx, ty)` 的 1–8 项 ASCII 空白列表（单函数生成旧变体、`Transform::Skew` 或 `Transform::Matrix`，多函数生成 `Transform::List`）、`transform-origin` 语法（1.23 起两轴支持无单位/`px`/`%` 按轴混合，如 `transform-origin: -12.5% +4px;`，生成 `TransformOrigin { x: Length, y: Length }`）与 `Affine2D` `parent ∘ own` 最终视觉传播、`ConvexPolygon` 精确凸裁剪与保守 `clip_rect`、基于原始 `Style.transform.is_some()` 的有效 transform 身份（含 `rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`skewX(0deg)`/`skewY(0deg)`、`translate(0%, 0%)`/`translateX(0%)`、`scale(100%)`/`scaleX(1)`、显式单位/零矩阵与显式零/单位列表）、仅 `transform_origin` 不构成有效身份、缩放/旋转/skew/矩阵与所有列表以最终本地 border_box 上解析后的原点为锚点且自身变换只应用一次 `T(origin) ∘ M ∘ T(-origin)`（1.23 两轴经 `normalize_signed_length` 做 signed 归一，百分比以 `f64` 解析，缺省中心、显式零与显式 `50% 50%` 保留 `Style` 身份），列表按 `F1 ∘ ... ∘ Fn`（`acc.after(Fi)`）组合，单 `Translate` 不读取原点（百分比项在最终本地 border_box 上以 `f64` 解析）、绝对/固定 `content_box` 包含块候选、条件固定视口隔离与 `is_fixed_viewport_isolated`、`Auto` transform 原子层叠上下文、`local_border_box`/`local_to_final`/精确多边形与 `clip_polygon`/`visible`/`display_list`/`hit_test`/运行时及 CPU/GPU 统一消费、`overflow-clip-margin` 本地先扩展再仿射、行/列排列、统一 `margin`/`padding`、`gap` 回退与独立 `row-gap`/`column-gap`、`min/max` 约束、`flex-basis`/`flex-grow`/`flex-shrink`、六种 `justify-content`、四种 `align-items`、`flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、行盒 `align-content`、行内 `align-self`、稳定视觉排序 `order`、逐轴裁剪与条件固定视口裁剪、静态 `Clip` 仅裁剪非视口隔离固定后代且仅 `Clip` 轴扩展裁剪边距、视口隔离固定子树两轴祖先裁剪逃逸与偏移/滚动隔离、固定与粘性节点作为绝对定位祖先、粘性未移位内容盒包含块、逐轴确定性滚动范围与偏移钳制（仅 `Scroll`/`Auto` 可滚动）、逐轴嵌套滚动累计与条件固定子树隔离、逐轴滚动感知粘性求解、静态 `z-index`/层叠上下文基础；`LayoutTree` 是绘制、命中与裁剪的唯一几何、仿射、精确多边形与层叠真值源，`display_list` 与 `hit_test` 不自行读取样式或祖先裁剪。无新增 crate/第三方依赖、`unsafe`、运行期 CSS 解析器、JIT/VM/GC 或反向依赖环，也不存在 GPU 专用 skew/矩阵分支，亦无 GPU 专用列表分支，无 GPU 专用 skewX/skewY 分支，无 GPU 专用百分比平移分支，无 GPU 专用原点分支，无 GPU 专用缩放百分比分支，无 GPU 专用角度单位分支；有效 `transform` 不创建滚动容器、不改变正常流，但按 1.18/1.19/1.20/1.21/1.22/1.23/1.24/1.25 参与包含块候选、条件固定隔离、层叠上下文与 `Auto` 原子性（1.23 仅原点不建立有效身份）。固有尺寸仍使用单行公式且不感知换行，交叉轴取最大子项贡献且不计间距；`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`、`auto` 外边距/自动对齐与约束、宽高比、基线对齐、wrap-aware 固有尺寸、`grid`、完整 CSS sticky 与完整滚动包含块、完整 CSS 固定包含块条件（`filter`/`contain`/滚动容器等剩余条件，`transform` 基础已覆盖）、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（`transform-origin` 关键字/单值或三值简写/三维原点、`rotate`/`skew`/`matrix` 百分比、`calc()`、四角度单位之外的其他 transform 单位、三维变换/独立 perspective/`matrix3d`/动画与过渡；1.18 已覆盖单节点 1–8 项受限静态列表，1.19 已覆盖受限静态二维 `matrix(...)` 仿射矩阵，1.20 已覆盖受限静态二维 `skewX(...)`/`skewY(...)` 单轴切变，1.21 已覆盖 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数，1.22 已覆盖受限 `translate` 百分比平移，1.23 已覆盖受限 `transform-origin` 百分比与 px/% 混合原点，1.24 已覆盖受限编译期 `scale`/`scaleX`/`scaleY` 百分比，1.25 已覆盖受限编译期 `deg`/`rad`/`grad`/`turn` 角度单位且余下百分比拒绝仅为 `rotate`/`skew`/`matrix`）、滚动条、惯性/吸附、滚动事件协议、完整 CSS `overflow-clip-margin` 语法、`clip-path`、遮罩、完整 CSS 绘制阶段层叠与 `opacity`/`filter`/`isolation` 等剩余层叠上下文、RTL/逻辑属性、增量布局、稳定跨修订节点身份与文本测量仍属于后续迭代，契约与边界见 `docs/layout-geometry.md`。

```text
ViewNode + StyleSheet + RenderTarget
  → compute_layout
  → LayoutTree
  → InteractionRuntime
  → Vec<M>
  → reducer
  → 新 ViewNode
  → sync
  → RuntimeScheduler::invalidate(LAYOUT | PAINT)
  → FrameRequest

LogicalTime / timer / task
  → RuntimeScheduler::advance_to / tick
  → SchedulerTick<M>
  → reducer（按消息顺序）
  → 新 ViewNode + sync
  → RuntimeScheduler::invalidate(LAYOUT | PAINT)
  → take_frame
```

- `InteractionRuntime<M>` 以当前布局修订为唯一目标几何真值，持有当前 `StyleSheet` 与有序 `source_path -> ScrollOffset` 状态，提供规范输入（含有限 `InputEvent::Wheel`）、命中点击、`click` 冒泡、可见按钮焦点、`Enter`/`Space` 激活、类型化消息与确定性重放；`Wheel` 先整体校验 `position`/`delta` 四分量有限，再经 `hit_test` 按 x/y 分别沿父链查找最近同轴 `Scroll`/`Auto` 容器（两轴可命中不同容器，`Clip`/`Hidden`/`Visible` 均不可滚动），逐轴累计并归一化偏移后只重算一次布局，返回空消息且不产生点击或改变焦点；`sync` 对任一轴仍为 `Scroll`/`Auto` 的存活路径保留键并逐轴钳制，不可滚动轴归零，消失、仅 `Clip`/`Hidden`/`Visible` 或两轴均不可滚动的路径清除。它不拥有 reducer、事件循环或平台适配，支持边界见 `docs/interaction-runtime.md`。
- `RuntimeScheduler<M>` 与 `InteractionRuntime<M>` 并列，提供逻辑时间、可取消定时器、任务句柄、稳定消息总序、失效分类、帧请求合并与显式销毁；它不执行回调、不应用 reducer，也不执行树级失效传播、增量布局或实际绘制，支持边界见 `docs/runtime-scheduling.md`。
- `VerticalSliceSession` 是两者的组合示例：输入消息与调度消息都按顺序交给既有 `update`，状态变化后同步布局并合并为 `LAYOUT | PAINT` 帧请求；调度器销毁后仍保留既有输入行为，但不再生成帧请求。

语言细节见 `docs/language-subset.md`。

## 7. 组件层包边界与无环向下 DAG

- `components/` 下每个组件都是独立 Cargo package 与 workspace member，拥有自己的 `Cargo.toml`、`src/lib.rs` crate 根与测试目录，可单独执行 `cargo check -p <package>`。
- **基础/叶子组件**：GUI 项目直接依赖必须恰好是 `rgui-lang` 与 `rgui-graphics-core`，不得依赖其他 UI 组件、具体 CPU/GPU 后端或上层应用。
- **复合组件**：可依赖一个或多个基础组件或更小的复合组件，也可同时依赖 `rgui-lang` 与 `rgui-graphics-core`；通过强类型 Rust API 与宏语言静态组合视图、样式和行为。
- **向下无环 DAG**：每条组件依赖边必须指向更低层组件，图中不得存在环；当前层级为 `Panel=0`、`Button=0`、`CounterCard=1`，`CounterCard` 依赖 `Panel` 与 `Button`。
- **禁止依赖方向**：组件不得依赖 `apps/` 下任何应用，不得依赖 `rgui-runtime`、`rgui-graphics-cpu` 或 `rgui-graphics-gpu`。
- **缓存与重编范围**：组件作为独立编译单元，修改一个基础组件只需重编该组件、其上层复合组件与最终应用；共享能力放在向下的 `rgui-lang`/`rgui-graphics-core` 中。
- 上述规则由 `tools/rgui-workspace-checks/tests/dependency_policy.rs` 通过 `cargo metadata` 自动审计；新增组件流程见 `docs/component-guide.md`。
