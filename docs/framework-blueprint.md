# rgui 框架开发蓝图

> **文档性质**：框架开发蓝图（Framework Blueprint），不是开发计划、迭代排期或 Backlog。
> **用途**：定义“完整 GUI 框架”的目标形态、必须补齐的能力域、架构不变量与迭代判据，供每次迭代定位差距和判断进展。
> **基线**：2027-01-02，分层架构重建后的离屏垂直切片、无窗口交互、确定性调度与布局基础，以及平台无关单窗口生命周期与 macOS 实窗适配子集（13 个 workspace package；当前能力版本 `1.25`）。
> **权威关系**：本文不替代 OpenSpec 规格、架构决策记录或验证报告；涉及行为契约的变更仍需单独形成规格并验证。
> **关联文档**：[架构说明](architecture.md)、[交互运行时说明](interaction-runtime.md)、[调度与失效说明](runtime-scheduling.md)、[编译期语言子集](language-subset.md)、[组件开发指南](component-guide.md)、[验证报告](verification.md)、[绘制基础规格](../openspec/specs/rendering-foundation/spec.md)、[编译期语言规格](../openspec/specs/compile-time-language/spec.md)、[组件包规格](../openspec/specs/component-packages/spec.md)。

## 1. 核心判断

当前 rgui 已经完成的是一套可编译、可测试、可复现的 **GUI 框架骨架与离屏垂直切片**：基础绘制契约、CPU/GPU 双后端、编译期语言子集、独立组件包和无环依赖治理。它证明了架构方向可行，但还不是完整的 GUI 框架。

距离完整 GUI 框架，主要缺口不是组件数量不够，而是以下端到端闭环尚未形成：

- **平台闭环**：原生窗口、事件循环、输入、IME、剪贴板、对话框与绘制呈现。
- **布局闭环**：完整盒模型、尺寸约束、弹性/网格布局、滚动裁剪、几何查询与命中测试。
- **内容闭环**：字体发现、文本整形与排版、行断、图片/矢量/图标资源、纹理缓存与合成。
- **状态闭环**：事件路由、焦点、状态更新、异步任务、取消、定时器、动画调度与失效传播。
- **组件闭环**：属性/事件/插槽契约、生命周期、主题化、可复用基础组件库与交互状态。
- **可访问性闭环**：语义树、键盘等价操作、屏幕阅读器桥接、国际化与双向文本。
- **工程闭环**：调试器、可重放测试工具、性能预算、跨平台/跨后端质量矩阵与稳定 API 策略。

### 1.1 完整框架的一句话判据

> 只依赖公开文档和组件 API 的开发者，能够在不接触绘制后端、事件循环和操作系统适配内部细节的情况下，构建一个支持键盘/IME/滚动/对话框/主题切换/无障碍的原生桌面应用，并在至少一个主平台上达到可交付质量；其跨后端一致性、性能、安全和诊断证据均可复现。

### 1.2 本文负责与不负责

| 本文负责 | 本文不负责 |
|---|---|
| 定义完整 GUI 框架的目标形态与边界 | 规定先做哪个模块、迭代顺序或发布日期 |
| 列出当前基线、能力差距与目标契约 | 替代 OpenSpec 需求提案与验收规格 |
| 定义架构红线和跨域不变量 | 拆分具体实现任务、估算工期或分配负责人 |
| 提供统一的迭代成熟度与验收判据 | 维护代码级待办清单或每轮任务状态 |
| 记录仍需裁决的架构问题及其影响 | 用文档替代实际测试、审查和验证证据 |

## 2. 当前基线

### 2.1 已经建立的骨架

| 层 | 当前成员 | 已证明的能力 | 尚未形成的框架能力 |
|---|---|---|---|
| 基础绘制 | `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` | 共享几何/颜色/显示列表/帧契约（含 `Affine2D`、`ConvexPolygon` 与精确 `Clip { rect, polygon }`）；CPU 确定性光栅化（保守 AABB 扫描、精确凸半平面裁剪、逆仿射到局部空间的圆角/描边 SDF）；GPU `wgpu` 离屏渲染（uniform + 只读 storage buffer 半平面、同一逆仿射与局部 SDF、scissor 仅保守优化）；CPU/GPU 输出一致性 | 窗口表面与呈现、路径/渐变/图片/阴影、通用变换栈与合成组、资源与场景模型、色彩管理、批处理与设备丢失恢复 |
| 编译期语言 | `rgui-macros`、`rgui-lang` | `view!`、`style!`、`script!` 编译期展开为原生 Rust；无运行期 HTML/CSS/JS 解析器、JIT、tracing GC 或 VM；通过/失败编译测试；`style!` 支持 `overflow`、`overflow-x`、`overflow-y` 五值精确小写静态语法与受限非负有限像素 `overflow-clip-margin`，以及受限静态 `translate(...)`（1.22 起坐标支持无单位/`px`/`%`，如 `translate(10%, 20%)`、`translateX(-50%)`，字段复用 `Length::Percent`）、`translateX(<x>)`、`translateY(<y>)`、`scale(...)`、`scaleX(<s>)`、`scaleY(<s>)`（1.24 起每个参数支持无单位/`%`，如 `scale(50%)`、`scaleX(-25%)`，编译期以 `f64` 折算为有限 `f32` 比例，公开模型不变且不保留源码词法身份）、`rotate(<angle>)`、`skew(<angle>)`/`skew(<angle>, <angle>)`、`skewX(<angle>)`/`skewY(<angle>)`（1.25 起四者按严格语法接受紧邻且严格小写的 `deg`/`rad`/`grad`/`turn`，编译期以 `f64 → f32` 换算并检查有限性、负零归 `+0.0`、公开模型不变且不保留源码词法身份；`rotate` 复用既有 `(-180, 180]` 归一，`skew`/`skewX`/`skewY` 保持非周期存储与未指定轴 `+0.0`，`skewX(a)`/`skew(a)`/`skew(a, 0)` 等单轴等价；完整拒绝矩阵保持不变，不新增 `Angle`/`AngleUnit` 公开类型）、`matrix(a, b, c, d, tx, ty)` 的 1–8 项 ASCII 空白列表（单函数生成旧变体、`Transform::Translate`/`Transform::Scale`/`Transform::Skew` 或 `Transform::Matrix`，列表项生成 `TransformFunction::Translate`/`TransformFunction::Scale`/`TransformFunction::Skew`，多函数生成固定内联 `TransformList`）与 `transform-origin`（1.23 起两轴支持无单位/`px`/`%` 按轴混合，如 `transform-origin: -12.5% +4px;`，生成 `TransformOrigin { x: Length, y: Length }`）；布局入口支持 `ScrollOffset` 与确定性逐轴滚动偏移 | 自定义组件标签、完整事件与状态契约、主题/状态选择、动画声明、异步行为与更完整的诊断体验 |
| 状态与调度运行时 | `rgui-runtime` | 只依赖 `rgui-lang` 与 `rgui-graphics-core`；规范输入、布局命中、`click` 冒泡、可见 `Button` 焦点、`Enter`/`Space` 激活、类型化消息；`InputEvent::Wheel` 整体校验四分量有限性，并按 x/y 分别查找最近同轴可滚动祖先、按 `source_path` 累计/钳制偏移且只重算一次布局，`sync` 在任一轴仍为 `Scroll`/`Auto` 时保留并逐轴钳制；逻辑时间、可取消定时器、任务句柄、失效分类、帧请求合并与确定性重放；无窗口垂直切片接入 | 平台事件循环、pointer capture、hover/disabled、快捷键优先级、焦点陷阱、真实异步执行器与系统时钟集成、动画、树级失效传播、增量布局、帧绘制/呈现与错误边界 |
| 单窗口生命周期 | `rgui-window` | 平台无关单窗口状态机、十类结构化错误与清理聚合、稳定资源句柄与逆序释放台账、物理/逻辑尺寸与缩放指标、仅生命周期事件、显式 CPU/GPU 选择、确定性脚本适配器与单窗口会话编排 | 窗口表面像素呈现、完整平台事件循环、输入/IME、多窗口、剪贴板、对话框、多显示器与系统菜单/托盘 |
| macOS 实窗适配 | `rgui-platform-macos` | 通过私有 `objc2`/AppKit 边界创建 macOS 真实单窗口，执行有界事件泵、两次尺寸变化与缩放观测、原生关闭归一化及逆序资源清理；原生类型不泄漏到平台无关契约 | 窗口表面绘制/像素呈现、完整系统输入/IME、其他平台、多显示器、全屏、系统菜单/托盘与生产驱动矩阵 |
| 组件层 | `rgui-component-panel`、`rgui-component-button`、`rgui-component-counter-card` | 独立 Cargo package；无环向下 DAG；静态组合与基础点击状态 | 通用属性/插槽/生命周期、焦点与禁用状态、主题化、可访问性语义、完整基础组件库 |
| 应用与验证 | `rgui-vertical-slice`、`rgui-workspace-checks` | 既有手动状态分发与 `VerticalSliceSession` 无窗口交互会话；固定视口离屏渲染与 PNG 产物；显式 `--window-smoke --backend cpu|gpu` 单窗口冒烟入口及可核验 JSON 产物；拓扑、运行期依赖、平台依赖隔离与许可证审计 | 完整应用启动器、完整平台事件循环、平台输入/IME、多窗口/覆盖层、资源打包、调试与性能观测 |

### 2.2 代码层面可见的边界

以下事实来自当前源码，用于避免把局部切片误判为完整能力：

- `rgui-graphics-core/src/display_list.rs` 的 `DrawCommand` 目前仍只有 `FillRect` 与 `StrokeRect`；布局派生命令已携带局部 `rect`、`Affine2D` 与精确 `Clip { rect, polygon }`，圆角半径与描边宽度为局部空间值，但仍无路径、文本、变换栈或嵌套裁剪栈。
- `rgui-lang/src/layout.rs` 已通过 `compute_layout` 与 `compute_layout_with_scroll_offsets` 返回可查询节点几何、层级、逐轴滚动范围与生效偏移、有效裁剪区域与命中信息的 `LayoutTree`；公开权威 `overflow_x`/`overflow_y` 与 `overflow_clip_margin` 字段，保留仅作保守聚合投影的 `overflow`；支持 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 按轴独立生效与保守投影优先级 `Visible < Clip < Hidden < Auto < Scroll`，仅对有效 `Clip` 轴在本地先扩展裁剪边距再经仿射变换求精确交集，`Clip` 保持静态非滚动身份且不进入滚动范围、滚轮路由、`sync` 键保留或粘性同轴滚动参考，按稳定 `source_path` 归一化/钳制滚动偏移、两轴独立嵌套累计、精确凸裁剪、逐轴粘性与固定隔离；最终视觉阶段以 `Affine2D` 按 `parent ∘ own` 支持受限 `translate`（含 1.22 百分比，在最终本地 `border_box` 上以 `f64` 解析）/`scale`（1.24 起每个参数支持无单位/`%`，`scale(50%)` 在编译期以 `f64` 折算为有限 `f32` 比例、不保留源码词法身份、公开模型不变且布局继续按 `±1_000_000.0` 归一）/`rotate`/`skew`（1.25 起 `rotate`/`skew`/`skewX`/`skewY` 支持 `deg`/`rad`/`grad`/`turn` 四角度单位，编译期以 `f64 → f32` 换算并检查有限性、负零归 `+0.0`，公开模型不变且不保留源码词法身份，无运行期解析器）、1–8 项 `TransformList` 与 `transform-origin`（1.23 起公开 `TransformOrigin { x: Length, y: Length }`，两轴经 `normalize_signed_length` 做 signed 归一，百分比在最终本地 `border_box` 上以 `f64` 解析，显式零/缺省中心与仅原点不构成 transform 身份，单 `Translate` 不读取原点，其余单函数/矩阵/列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，无 GPU 专用原点分支；`rotate`/`skew`/`matrix` 百分比仍拒绝）（`Transform::Skew` 的 `skew_x_degrees`/`skew_y_degrees` 仅记录自身归一化角；列表按 `F1 ∘ ... ∘ Fn` 由 `acc.after(Fi)` 折叠，整个列表只应用一次 `T(origin) ∘ list ∘ T(-origin)`），`Style.transform` 支持单函数旧变体或 `Transform::List`，公开仅记录自身规范化列表的 `LayoutNode.transform_list`（旧标量字段在多函数时回退默认投影），公开 `local_border_box`/`local_content_box`/`local_to_final`/`border_polygon`/`content_polygon`/`clip_polygon`，奇异（含双轴 skew 退化）或零缩放节点不可见不可命中；`build_display_list` 只是其显示列表派生的兼容包装，`hit_test` 已与绘制共用同一份最终几何并按逆仿射检查半开本地边框盒，但完整布局能力尚未实现。
- `rgui-lang/src/view.rs` 的 `Tag` 固定为 `Column`、`Row`、`Panel`、`Label`、`Button`；`ViewNode` 保存静态消息绑定，尚未承载组件标识、焦点、禁用、状态或无障碍语义。
- `rgui-lang/src/style.rs` 当前覆盖固定尺寸、基础 flex、间距、背景、边框和圆角等属性，样式按声明顺序覆盖，尚无主题令牌、继承、状态选择器和动画。
- `rgui-macros/src/script.rs` 将白名单内的 Rust 语句直接展开为原生代码，但明确拒绝循环、`match`、闭包和异步块。
- `rgui-runtime/src/runtime.rs` 已提供仅无窗口、显式同步的 `InteractionRuntime<M>`：以 `LayoutTree::hit_test` 命中、目标到根 `click` 冒泡、可见 `Button` 先序焦点与 `sync` 复核、`Enter`/`Space` 激活、`InputEvent::Wheel` 按 x/y 独立查找最近同轴可滚动祖先并只重算一次布局、`sync` 在任一轴可滚动时保留并逐轴钳制和确定性重放；尚无平台事件源、pointer capture、hover/disabled 或快捷键优先级。并列的 `rgui-runtime/src/schedule.rs` 提供 `RuntimeScheduler<M>` 的逻辑时间、定时器、任务句柄、失效分类与帧请求合并，但不拥有真实异步执行器、系统时钟、动画、树级失效传播、增量布局、实际绘制/呈现或错误边界。
- `rgui-graphics-core/src/backend.rs` 的 `RenderBackend::render` 直接返回带完整 RGBA8 像素的 `Frame`；`rgui-graphics-gpu/src/lib.rs` 采用离屏纹理并向 CPU 回读，尚不存在窗口表面与直接呈现契约；当前 GPU 路径还会为绘制命令创建缓冲与绑定组，并在回读时同步等待。
- 工作区已有无窗口交互与确定性调度基础 crate `rgui-runtime`，以及平台无关单窗口生命周期 crate `rgui-window`、隔离的 macOS 实窗适配 crate `rgui-platform-macos` 和 `rgui-vertical-slice --window-smoke` 冒烟入口：已具备单窗口状态机、结构化错误与清理聚合、稳定资源句柄与逆序释放、尺寸/缩放指标与生命周期事件、显式 CPU/GPU 选择、确定性脚本适配器和真实 macOS 单窗口创建/两次尺寸变化/原生关闭/清理；仍无窗口表面像素呈现、平台输入/IME、剪贴板、拖放、系统对话框、多窗口、多显示器、全屏、菜单/托盘、真实异步执行器与系统时钟集成、动画、文本整形/字体/图片资源、可访问性语义或完整应用生命周期。`GpuRenderer` 仍只做离屏渲染，不创建窗口表面。

## 3. “完整 GUI 框架”的目标定义

### 3.1 目标类别

rgui 的目标类别是 **面向原生桌面应用的编译期类型安全 GUI 框架**：保留类 HTML/CSS/JS 的声明体验，但所有界面结构与行为仍在编译期展开为原生 Rust；运行期以 Rust 所有权和普通分配管理状态。

“完整”在这里不代表复制浏览器、实现完整 HTML5/CSS3/ECMAScript，或穷举所有可能存在的控件。它表示框架在以下四个闭环上足以支撑真实桌面应用，并具备可验证的工程质量：

1. **交互闭环**：平台输入 → 命中测试 → 焦点与键盘路由 → 类型化事件 → 状态更新 → 失效传播 → 布局/样式/文本 → 场景与绘制 → 表面呈现 → 无障碍事件。
2. **表达闭环**：布局、样式、主题、文本、资源、图形效果与合成能力足以表达常见生产力应用界面，而非只能摆放彩色矩形。
3. **工程闭环**：组件契约、基础组件库、国际化、无障碍、调试工具、可重放测试、性能预算、安全与依赖治理可随框架一同交付。
4. **演进闭环**：公共 API、组件包规则、架构决策、规格与验证证据可持续演进，不因新增能力破坏分层与被依赖方向。

### 3.2 成熟度刻度

成熟度用于描述某个能力域的当前状态，**不是实施阶段或排期**：

| 等级 | 含义 | 典型证据 |
|---|---|---|
| L0 | 占位或未实现 | 无公共契约，仅文档描述或实验代码 |
| L1 | 骨架与静态样例 | 固定子集可工作；有基础单测；只能离屏或手工驱动 |
| L2 | 契约闭环 | 公共类型、错误语义和边界清晰；单元/集成/失败用例可重复验证 |
| L3 | 真实应用可用 | 接入原生窗口、输入、文本/主题/焦点等完整交互链路；跨后端与平台测试成立 |
| L4 | 生产级完备 | 性能预算、诊断工具、回归基准、兼容矩阵、稳定 API 与迁移策略齐全 |

## 4. 架构红线与不变量

后续任何迭代都必须同时满足以下不变量。标为“已建立”的条目已有规格或自动审计；标为“待建立”的条目是走向完整框架时必须形成的架构约束。

| 状态 | 不变量 | 当前落点或约束含义 |
|---|---|---|
| 已建立 | 界面语法在编译期展开 | `view!`、`style!`、`script!` 不引入运行期 HTML/CSS/JS 解析器、解释器、JIT、动态执行器。 |
| 已建立 | UI 与行为状态由原生 Rust 管理 | 不依赖 tracing GC、GC 托管对象图或外部 VM 堆；运行期依赖审计继续生效。 |
| 已建立 | 后端与上层隔离、选择显式 | 语言层和组件只依赖共享绘制契约；应用显式选择后端；GPU 不可用不静默回退 CPU。 |
| 已建立 | 组件为独立包且依赖向下无环 | 组件不得依赖应用、具体后端或同层/上层组件；共享能力下沉到更低层。 |
| 已建立 | 不使用 `unsafe` | Workspace 维持 `unsafe_code = "deny"`；平台 FFI 若未来必须使用 `unsafe`，需独立 ADR、最小封装边界和安全审查，不得扩散到上层。 |
| 已建立 | 核心语义可确定性验证 | CPU 作为确定性基准；CPU/GPU 对同一输入遵守明确的像素一致性与容差契约；失败必须可复现。 |
| 待建立 | 绘制、命中测试、无障碍共用几何与语义源 | 布局输出必须是可查询的布局树，而不是只产出绘制命令；绘制、交互和无障碍不得各自维护一套位置/状态真值。 |
| 待建立 | 交互呈现与离屏回读分离 | 窗口表面直接呈现帧；离屏 `Frame` 回读只用于测试、截图、导出或调试，不作为窗口路径的强制中间步骤。 |
| 待建立 | 平台差异收敛在适配层 | 窗口、输入、IME、剪贴板、对话框、系统主题与无障碍桥接位于平台适配层；组件与语言不得感知具体 OS 类型。 |
| 待建立 | 交互路径有资源与延迟边界 | 窗口路径不得无界分配或同步阻塞；GPU 资源复用、帧合并、任务取消和失效范围可控，并有可测量预算。 |

## 5. 目标分层与包边界

目标架构不是一次性推翻现有分层，而是在现有骨架上补齐下层契约与上层运行时。建议职责关系如下（箭头表示调用/依赖方向，不锁定最终 crate 名称或拆分数量）：

```text
应用 / 示例 / 组件库
        │
应用运行时（窗口生命周期、事件循环、焦点与覆盖层、任务调度）
        ├── 状态与组件模型（属性、事件、生命周期、组合）
        ├── 无障碍语义与国际化
        └── 平台适配层（窗口、输入、IME、剪贴板、对话框、系统主题、屏幕阅读器桥接）
                    │
布局 / 样式 / 主题 / 文本排版 / 资源
                    │
绘制契约 / 场景与显示列表 / 布局树 / 语义树 / 资源句柄
                    │
CPU 后端 │ GPU 离屏后端 │ GPU 呈现后端 │ 测试后端
```

| 职责层 | 拥有的核心契约 | 禁止感知的内部细节 |
|---|---|---|
| 绘制与场景 | 几何、颜色、路径、文本/图片资源句柄、显示列表或场景、后端与呈现契约、能力查询、错误类型 | 窗口系统、OS 事件、组件状态、应用路由 |
| 绘制后端 | CPU 光栅化、GPU 离屏渲染、GPU 表面呈现、测试/捕获后端 | 布局规则、主题解析、组件与业务逻辑 |
| 内容能力 | 字体与文本整形、断行与测量、图片/矢量资源解码、缓存与内存预算 | 窗口生命周期、输入路由、组件状态 |
| 布局与样式 | 测量、布局树、计算后样式、主题令牌、命中几何、滚动指标 | 具体后端、OS API、应用生命周期 |
| 编译期语言 | 宏解析与代码生成、视图/事件描述、编译期诊断与卫生性 | 具体 OS、具体绘制后端、运行期动态引擎 |
| 运行时 | 事件路由、焦点、状态更新、失效传播、异步任务、时钟、帧调度 | 后端内部实现、OS 原生事件结构 |
| 平台适配 | 窗口、表面、输入、IME、剪贴板、拖放、对话框、系统外观、无障碍桥接 | 布局、样式、组件实现、业务状态 |
| 组件 | 属性、事件、插槽、默认表现、可访问性描述、主题适配 | 平台 crate、具体渲染后端、应用入口 |

共享能力必须下沉到更低层。例如焦点状态、语义描述和主题令牌若需要被组件复用，应归入语言层或更低的公共契约，而不是让组件互相依赖或直接依赖平台。

## 6. 能力域蓝图与差距清单

### 6.1 成熟度总览

以下等级为 2027-01-02 基线的概览判断，每次实质性迭代后应依据实际证据更新。

| 能力域 | 当前概览 | 完整目标 | 主要缺口 |
|---|---|---|---|
| 绘制、场景与合成 | L1 | L4 | 基础图元之外的全套绘制、资源、变换、合成、表面呈现与批处理 |
| 文本、字体与资源 | L0 | L3–L4 | 字体发现/回退、整形/断行、字形缓存、图片与矢量资源 |
| 布局与几何查询 | L2（像素约束、多行 flex、盒模型、五值逐轴溢出裁剪与静态裁剪边距、滚动容器、静态 z-index/层叠上下文、相对/绝对/固定/粘性定位基础子集、静态 translate（含 1.22 百分比平移）/scale（含 1.24 百分比缩放）/rotate/skew/skewX/skewY（含 1.25 四角度单位）/matrix、1–8 项受限二维列表（含六参数 matrix）与 transform-origin（含 1.23 百分比/像素混合）基础子集、通用二维仿射 `parent ∘ own` 最终传播、精确凸多边形裁剪与局部空间渲染、有效 transform 包含块/层叠上下文基础子集） | L4 | 已覆盖 `margin`/`padding`、`Length::{Px, Percent}` 宽高与四向 `min/max`、`BoxSizing::{BorderBox, ContentBox}`、`Style.overflow_x`/`overflow_y`、`Style.overflow_clip_margin` 与 `LayoutNode.overflow_x`/`overflow_y`/`overflow_clip_margin`、`Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 逐轴裁剪、嵌套交集与保守投影优先级 `Visible < Clip < Hidden < Auto < Scroll`、`overflow` 简写/`overflow-x`/`overflow-y` 级联与独立 `overflow-clip-margin` 级联、`Clip` 静态非滚动身份且不进入滚动范围/滚轮/`sync` 键保留/粘性同轴滚动参考、仅有效 `Clip` 轴扩展裁剪边距、`ScrollOffset` 按稳定 `source_path` 的逐轴范围/归一化/钳制与嵌套累计、逐轴粘性同轴祖先选择、条件固定视口隔离与 `LayoutTree::is_fixed_viewport_isolated`、`rgui_lang::Point` 根重导出、`Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`/`MAX_TRANSFORM_FUNCTIONS = 8`/`TransformFunction`/`TransformList`/`TransformListError`/`TransformOrigin { x: Length, y: Length }`/`Style.transform`/`Style.transform_origin: Option<TransformOrigin>`/`normalize_signed_length`/`LayoutNode.transform_list`/`translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees`/`transform_origin`（`transform_list` 仅记录自身规范化列表，旧标量字段仅单个旧四函数为兼容投影，单矩阵及所有列表回退默认值）/`local_border_box`/`local_content_box`/`local_to_final`/`border_polygon`/`content_polygon`/`clip_polygon`、编译期受限 `style! transform: translate(...)`/`scale(...)`/`rotate(<angle>)`/`skew(<angle>)`/`skew(<angle>, <angle>)`/`skewX(<angle>)`/`skewY(<angle>)`/`matrix(a, b, c, d, tx, ty)` 的 1–8 项 ASCII 空白列表（单函数生成旧变体、`Transform::Skew` 或 `Transform::Matrix`，多函数生成 `Transform::List`）与 `transform-origin` 语法、独立级联、有效 `Style.transform.is_some()` 身份（显式零平移、零/负缩放、`rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`skewX(0deg)`/`skewY(0deg)`、显式单位/零矩阵与显式零或单位列表及非有限归零后仍有效，单设 `transform_origin` 无效）、最终本地 `border_box` 以 `f64` 解析原点、显式零与缺省中心/显式 `50% 50%` 数值等价但身份保持可区分、最终视觉链（未缩放基准含正常流、祖先滚动、相对偏移与粘性位移，随后自身变换，单矩阵与列表按 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after(Fi)`）组合且自身变换仅应用一次 `T(origin) ∘ M ∘ T(-origin)`（单 `Translate` 不读取原点，`Skew` 保留既有自身矩阵语义），再沿祖先链严格按 `parent ∘ own` 复合为 `Affine2D`）、`skewX`/`skewY` 复用 `Affine2D::skew_degrees`（`TransformFunction::Skew` 为列表项；有限角钳制到 `±(f32::MAX / 4.0)`、非有限归 `0.0`、负零归 `+0.0`）、矩阵 `x' = a*x + c*y + tx`/`y' = b*x + d*y + ty` 映射与有限分量 `±(f32::MAX / 4.0)` 归一、非有限回退、旋转角度归一化到 `(-180, 180]` 与 `0`/`±90`/`±180` 精确矩阵、`skew` 存储角非有限归零/有限角钳制/不按 `180°` 取模且不累计祖先、`Affine2D::skew_degrees` 按 `180°` 周期求值且 `0`/`45`/`90`/`135` 使用精确系数、公开 `Affine2D`/`ConvexPolygon` 与仅 `Clone` 的 `Clip { rect, polygon }`、精确凸半平面裁剪与保守 `clip_rect`/`visible` 正面积判定、半开本地边框盒逆仿射命中、`SINGULAR_REL_EPSILON = f32::EPSILON as f64` 相对奇异判定与双轴 skew 退化/矩阵或列表奇异/零缩放不可见不可命中、未缩放布局/滚动/粘性/包含块不读取仿射、`overflow-clip-margin` 先本地扩展再随自身与祖先仿射、嵌套传播、CPU/GPU 共享逆仿射与局部圆角/描边 SDF、只读 storage buffer 半平面、无 GPU 专用原点分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无有效 transform 祖先的固定边界重置与嵌套固定重锚定、绝对/固定最近有效 transform 祖先 `content_box` 候选、`Auto` transform 原子上下文、`local_to_final`/`clip_polygon`/`local_border_box`/`clip_rect`/`visible`/`display_list`/`hit_test` 统一消费最终仿射与精确几何、非有限归零/有限极值钳制/`-0.0` 归零与确定性、CPU/GPU 一致、`ZIndex::{Auto, Integer(i32)}` 静态层叠与层叠上下文基础、`Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}`、`style!` 五值定位语法、相对定位本地偏移与祖先累计、绝对定位最近定位或有效 transform 祖先正常流内容盒包含块、固定定位优先取最近有效 transform 祖先 `content_box` 并回退目标视口、固定子树条件性祖先偏移与隐藏/`Clip` 裁剪隔离、嵌套固定重锚定、固定节点作为绝对定位祖先、固定定位本身不自动创建层叠上下文、粘性定位完整参与正常流与 flex 分配、未移位快照逐轴求解、父内容盒与视口双约束、祖先传播与条件固定子树隔离、未移位粘性内容盒绝对包含块、简化轴拉伸/锚定/`margin`/`box-sizing`/`min/max` 求解、最终几何统一驱动裁剪/可见性/显示/命中、`gap`/`row-gap`/`column-gap`、多行像素 flex 的 `flex-wrap`/`align-content`/`align-self`/`order`/`wrap-reverse`、每行独立 `flex-basis`/`flex-grow`/`flex-shrink`/`justify-content`、`align-items`；仍缺 `em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`、`auto` 约束、宽高比、基线对齐、wrap-aware 固有尺寸、`grid`、完整 CSS sticky 与完整 CSS 滚动包含块语义、完整 CSS 固定包含块条件（`filter`/`contain`/滚动容器等剩余条件，`transform` 基础已覆盖）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、三维变换/独立 perspective/`matrix3d`/动画与过渡；1.18 已覆盖单节点 1–8 项受限静态列表，1.19 已覆盖受限静态二维 `matrix(...)` 仿射矩阵，1.20 已覆盖受限静态二维 `skewX(...)`/`skewY(...)` 单轴切变，1.21 已覆盖单轴函数，1.22 已覆盖受限 `translate` 百分比平移，1.23 已覆盖受限编译期百分比 `transform-origin`，如 `transform-origin: -12.5% +4px;`，1.24 已覆盖受限编译期百分比 `scale`/`scaleX`/`scaleY`，如 `scale(50%)`/`scaleX(-25%)`，编译期以 `f64` 折算为有限 `f32` 比例）、`transform-origin` 关键字/单值或三值简写/三维原点、滚动条、滚动条占位、惯性/平滑/吸附、滚动事件协议、完整 CSS `overflow-clip-margin` 与滚动耦合、`clip-path`、遮罩、完整 CSS 绘制阶段层叠上下文（`opacity`/`filter`/`isolation` 等）、RTL/逻辑属性、增量布局、文本测量与 DPI 等 |
| 样式、主题与动画 | L1 | L3–L4 | 级联语义、状态选择、主题令牌、系统外观与声明式动画 |
| 编译期语言与宏 | L2 | L3–L4 | 自定义组件标签、丰富静态语法、事件/状态表达与诊断卫生性 |
| 组件模型与基础组件库 | L1 | L3–L4 | 通用组件契约、生命周期、焦点/禁用/校验、主题化与通用控件库 |
| 状态、事件与调度运行时 | L2（无窗口交互与确定性调度子集） | L3–L4 | 已覆盖无窗口命中/点击冒泡、可见按钮焦点/键盘激活、`Wheel` 按 x/y 独立命中最近同轴可滚动祖先与只重算一次布局、`sync` 任一轴可滚动保留并逐轴钳制、逻辑时间、可取消定时器、任务句柄、失效分类/帧合并与确定性重放；仍缺平台事件循环、pointer capture、hover/disabled、快捷键优先级、焦点陷阱、真实异步执行器与系统时钟集成、动画、树级失效传播、增量布局、帧绘制/呈现与错误边界 |
| 窗口、平台、输入与 IME | L1（仅 macOS 单窗口生命周期与实窗适配子集） | L3+（主平台） | 已具备平台无关单窗口状态机、错误/清理、资源台账、生命周期指标/事件、显式后端选择、确定性脚本适配器，以及 macOS 真实窗口创建、两次尺寸变化、缩放观测、原生关闭与逆序清理；仍缺像素呈现/窗口表面、输入/IME、剪贴板、拖放、文件对话框、多窗口/多显示器、全屏、菜单/托盘及其他平台 |
| 无障碍与国际化 | L0 | L3–L4 | 语义树、键盘等价、屏幕阅读器桥接、本地化、RTL 与双向文本 |
| 应用运行时与生命周期 | L1（仅单窗口会话、清理与结构化错误子集） | L3 | 已具备单窗口会话状态机、资源守恒、结构化错误和冒烟入口；仍缺完整应用启动器、多窗口/覆盖层、应用包与资源路径解析、全局快捷键、对话框、崩溃恢复、打包/重启语义等 |
| 工具链、诊断与可观测性 | L1–L2 | L4 | 结构检查器、事件/状态追踪、可重放测试、性能计数器与基准 |
| 质量、性能、安全与兼容性 | L2 | L4 | 性能预算、跨平台矩阵、模糊测试、依赖策略与稳定 API |

> `1.21` 成熟度增补：布局与几何查询的当前能力在既有 `translate`/`scale`/`rotate`/`skew`/`skewX`/`skewY`/`matrix` 与 1–8 项受限静态列表之上，新增受限静态二维 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数；`Transform::Translate`/`Transform::Scale` 与列表项 `TransformFunction::Translate`/`TransformFunction::Scale` 复用既有模型、`F1 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、`parent ∘ own`、精确凸裁剪与 CPU/GPU 一致绘制契约。

> `1.23` 成熟度增补：布局与几何查询在既有变换与 `1.22` 百分比平移之上，新增受限编译期百分比 `transform-origin`，两轴支持无单位/`px`/`%` 按轴混合并展开为 `TransformOrigin { x: Length, y: Length }`；`Style.transform_origin` 迁移为 `Option<TransformOrigin>`，`normalize_signed_length` 保留单位身份并完成 signed 归一；百分比在元素最终本地 `border_box` 上以 `f64` 解析，缺省中心与显式零/缺省中心身份可区分，仅原点不构成 transform 身份。单 `Translate` 不读取原点，其余单函数、矩阵与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`、祖先保持 `parent ∘ own`；精确凸裁剪/命中/CPU/GPU 共享同一最终仿射，无 GPU 专用原点分支、无运行期解析器。

> `1.24` 成熟度增补：布局与几何查询在既有变换、`1.22` 百分比平移与 `1.23` 百分比原点之上，新增受限编译期百分比 `scale`/`scaleX`/`scaleY`，每个参数独立支持有限十进制无单位值或紧邻小写 `%` 的百分比（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），编译期折算以 `f64` 计算 `percent / 100.0` 后折算为有限 `f32` 比例、负零归 `+0.0`、不提前钳制；公开 `Transform::Scale { x: f32, y: f32 }`/`TransformFunction::Scale { x: f32, y: f32 }` 与布局归一、显式 `Some` 身份保持兼容，公开模型不变，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份。列表 `F1 ∘ F2 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、精确凸裁剪/命中与 CPU/GPU 一致绘制契约不变，无 GPU 专用缩放百分比分支、无运行期解析器。

> `1.25` 成熟度增补：布局与几何查询在既有变换之上，将 `rotate`、`skew`、`skewX`、`skewY` 的编译期角度参数扩展为严格小写 `deg`/`rad`/`grad`/`turn`；严格执行 `严格语法` 与 `拒绝矩阵`，以 `f64 → f32` 换算并检查 `有限性`、`负零` 归 `+0.0`，`公开模型不变` 且 `不保留源码词法身份`，不新增 `Angle`/`AngleUnit` 公开类型。`rotate` 复用既有 `(-180, 180]` `归一`，`skew`/`skewX`/`skewY` 保持非周期存储与 `未指定轴` `+0.0`，保持 `单轴等价`、列表/原点/祖先、精确凸裁剪、逆仿射命中与 CPU/GPU 一致；`无运行期` 解析器、`新依赖` 或 `unsafe`，`成熟库评估` 的 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均 `不引入`。

### 6.2 绘制、场景与合成

**目标形态**：在共享绘制契约上形成完整的 2D 绘制与合成能力，覆盖路径/曲线/描边样式、渐变、图片与文本图元、变换（平移/缩放/旋转/仿射）、分组透明度、裁剪栈、阴影/滤镜、图层与合成顺序，并支持稳定资源句柄、批量提交、窗口表面呈现和设备丢失恢复。

**当前差距**：显示列表只有矩形填充和矩形描边；圆角与透明混合已有，布局派生命令已携带局部 `rect`、`Affine2D` 与精确 `Clip { rect, polygon }`，CPU/GPU 共享逆仿射在局部空间计算圆角/描边 SDF 并以半平面精确裁剪，但仍没有路径、渐变、图片、文本、图层、资源表、通用变换栈、合成组或嵌套裁剪栈；`RenderBackend` 只提供带全帧回读的离屏契约，没有 `Surface`/`Presenter` 模型；GPU 端尚未建立常驻资源池与绘制批处理或表面呈现路径。

**目标契约**：

- 场景/显示列表可引用稳定资源句柄，后端负责上传、缓存、释放与能力查询；场景数据不直接持有 GPU 对象。
- 离屏渲染契约与窗口呈现契约分离；离屏用于测试/导出，窗口路径不强制回读整帧。
- 颜色空间、预乘 alpha、抗锯齿、像素对齐和裁剪语义在 CPU、GPU 与呈现路径上有一致定义。
- 后端能力可查询（最大纹理、支持的效果、适配器信息），能力不足必须返回结构化错误而非静默退化。
- 设备丢失、表面重建、尺寸变化与呈现失败有明确恢复或错误语义。

**迭代判据**：新增图元/效果必须给出 CPU/GPU 语义一致性与像素容差说明；覆盖变换、裁剪、透明分组和资源生命周期的黄金图测试；窗口路径不得依赖全帧同步回读；交互场景有可复现的帧耗时与内存指标。

### 6.3 文本、字体与资源

**目标形态**：建立共享的文本测量/排版契约与字体管理能力，覆盖字体发现与加载、回退链、字形整形、字距/连字、复杂文字（至少 CJK、拉丁与 RTL 代表语言）、断行与省略、文本对齐、富文本分段、基线度量、光标/选区/IME 预编辑；建立图片、矢量/图标等资源解码、缓存、异步加载与内存预算。

**当前差距**：`ViewNode::label` 只是模型字段，文本不参与尺寸测量也不绘制；叶子节点没有文本固有尺寸；没有字体发现、字形缓存、整形、断行、图片解码或资源缓存；DPI 缩放只体现为离屏目标像素尺寸，尚未与逻辑坐标和字体度量联动。

**目标契约**：

- 布局与渲染共享同一 `TextMeasure`/`TextLayout` 结果，避免布局测量的文本与最终绘制不一致。
- 字体回退、字重/斜体、行高、基线、断行规则、字素/光标位置可查询；文本编辑状态与 IME 组合文本有独立模型。
- 字形图集/纹理缓存由后端实现，上层只提交文本布局与样式；缓存具有容量、淘汰和诊断指标。
- 图片/矢量资源具有解码边界、格式错误、尺寸限制、取消加载和内存预算；资源生命周期不依赖当前工作目录。
- 测试使用可确定的测试字体与资源夹具，跨后端比较使用明确的文本渲染容差。

**迭代判据**：CJK + 拉丁 + RTL 样例可测量、断行、绘制和命中；字体回退与 DPI 缩放有快照；图片缩放/解码/取消有测试；缓存上限与淘汰可观测；布局与绘制使用同一文本测量结果。

### 6.4 布局与几何查询

**目标形态**：形成完整、可查询且可增量更新的布局系统，覆盖盒模型（margin/padding/border/box-sizing）、尺寸（`auto`/`px`/百分比/`min`/`max`/宽高比/固有尺寸）、完整 flex（换行、grow/shrink/basis、主轴与交叉轴对齐、justify）、grid、绝对/固定/粘性定位、z 序、溢出裁剪与滚动视口、逻辑属性与 RTL 镜像。

**当前差距**：当前已验证的是独立 `LayoutTree`、`Point`/半开 `Rect` 查询、统一 `margin`/`padding`、`Length::{Px, Percent}` 宽高与四向 `min/max`、`BoxSizing::{BorderBox, ContentBox}`、公开 `Style.overflow_x`/`overflow_y`/`overflow_clip_margin`、`LayoutNode.overflow_x`/`overflow_y`/`overflow_clip_margin` 与仅作保守聚合投影的 `overflow`、`Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 五值逐轴级联与聚合优先级 `Visible < Clip < Hidden < Auto < Scroll`、`style!` 对 `overflow`/`overflow-x`/`overflow-y` 的五值精确小写编译期白名单及源码顺序折叠、受限非负有限像素 `overflow-clip-margin` 编译期语法与独立级联、每轴 `Clip`/`Hidden`/`Scroll`/`Auto` 逐轴裁剪与最终 `border_box` 区间求交、仅有效 `Clip` 轴按归一化裁剪边距扩展且 `Hidden`/`Scroll`/`Auto` 不扩展、`Clip` 保持静态非滚动身份且不进入滚动范围、滚轮路由、`sync` 键保留或粘性同轴滚动参考、嵌套裁剪轴区间交集与空交集 `(0,0,0,0)` 归一化、被完全裁掉后代保留几何但 `visible = false`、`ScrollOffset { x, y }` 与 `compute_layout_with_scroll_offsets`、按未滚动正常流 `border_box` 逐轴计算滚动范围、逐轴非有限/负值归零及 `f64` 钳制、未知路径/非滚动容器/零范围/零视口保持零偏移、`LayoutTree::applied_scroll_offset` 返回实际生效偏移、两轴独立祖先滚动累计、容器自身不移动、滚动不改变正常流几何/父子关系/`children`/`source_path`/节点 ID/`stacking_order`、`Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`/`MAX_TRANSFORM_FUNCTIONS = 8`/`TransformFunction`/`TransformList`/`TransformListError`/`TransformOrigin { x: Length, y: Length }`/`Style.transform`/`Style.transform_origin: Option<TransformOrigin>`/`normalize_signed_length`/`LayoutNode.transform_list`/`translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees`/`transform_origin`（`transform_list` 仅记录自身规范化列表，旧标量字段仅单个旧四函数为兼容投影，单矩阵及所有列表回退默认值）与受限编译期 `translate(...)`/`scale(...)`（1.24 起每个参数支持无单位/`%`，如 `scale(50%)`，编译期以 `f64` 折算为有限 `f32` 比例且公开模型不变、不保留源码词法身份）/`rotate(<angle>)`/`skew(<angle>)`/`skew(<angle>, <angle>)`/`skewX(<angle>)`/`skewY(<angle>)`/`matrix(a, b, c, d, tx, ty)` 的 1–8 项 ASCII 空白列表（单函数生成旧变体、`Transform::Skew` 或 `Transform::Matrix`，多函数生成 `Transform::List`）/`transform-origin` 语法、公开 `Affine2D`/`ConvexPolygon` 与仅 `Clone` 的 `Clip { rect, polygon }`、独立级联、有效 `Style.transform.is_some()` 身份（显式零平移、零/负缩放、`rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`skewX(0deg)`/`skewY(0deg)`、显式单位/零矩阵、显式零或单位列表与非有限归零后仍有效，单设 `transform_origin` 无效）、最终本地 `border_box` 以 `f64` 解析原点、显式零与缺省中心/显式 `50% 50%` 数值等价但身份保持可区分、最终视觉链（未缩放基准含正常流、祖先滚动、相对与粘性位移，随后自身变换，单矩阵与列表按 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after(Fi)`）组合且整个自身变换仅应用一次 `T(origin) ∘ M ∘ T(-origin)`（单 `Translate` 不读取原点，`Skew` 保留既有自身矩阵语义），再沿祖先链严格按 `parent ∘ own` 复合为 `Affine2D`，`LayoutNode` 公开 `local_border_box`/`local_content_box`/`local_to_final`/`border_polygon`/`content_polygon`/`clip_polygon`）、`skewX`/`skewY` 复用 `Affine2D::skew_degrees`（`TransformFunction::Skew` 为列表项；有限角钳制到 `±(f32::MAX / 4.0)`、非有限归 `0.0`、负零归 `+0.0`）、矩阵 `x' = a*x + c*y + tx`/`y' = b*x + d*y + ty` 映射与有限分量 `±(f32::MAX / 4.0)` 归一、非有限回退、旋转角度归一化到 `(-180, 180]` 与 `0`/`±90`/`±180` 精确矩阵、`skew` 存储角非有限归零/有限角钳制/不按 `180°` 取模且不累计祖先、`Affine2D::skew_degrees` 按 `180°` 周期求值且 `0`/`45`/`90`/`135` 使用精确系数、多祖先旋转/缩放/skew/矩阵仿射复合、负/零缩放归一化、`SINGULAR_REL_EPSILON = f32::EPSILON as f64` 相对奇异判定与双轴 skew 退化/矩阵或列表奇异不可逆仿射/零缩放不可见不可命中、仿射不写回正常流/尺寸/flex/滚动/粘性/包含块、`overflow-clip-margin` 先本地扩展再随自身与祖先仿射、精确凸半平面裁剪与保守 `clip_rect`/`visible` 正面积判定、祖先传播与嵌套累计、无有效 transform 祖先的固定边界重置/嵌套固定重锚定、绝对/固定最近有效 transform 祖先 `content_box` 候选、`Auto` transform 原子上下文、显式零/单位矩阵与显式零/单位列表的有效身份、条件固定视口隔离、裁剪/可见性/显示/命中统一消费最终仿射与精确多边形、CPU/GPU 共享逆仿射与局部圆角/描边 SDF 及半平面、无 GPU 专用原点分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、数值归一化与双后端一致、`ZIndex::{Auto, Integer(i32)}` 与静态层叠上下文、`Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 五值定位基础、相对/绝对/固定/粘性定位及条件固定两轴隔离、粘性逐轴选择最近同轴滚动祖先、最终 `border_box`/`content_box`/`clip_rect`/`visible` 统一驱动显示与命中、`gap`/`row-gap`/`column-gap`、多行像素 flex 及稳定 `order`。其余完整布局能力仍未实现：`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、`auto` 外边距/约束、宽高比、完整 flex 剩余能力（基线对齐、wrap-aware 固有尺寸、方向与书写模式）、grid、完整 CSS sticky/滚动包含块/固定包含块语义、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、完整 CSS transform（`rotate`/`skew`/`matrix` 百分比、`calc()`、三维变换/独立 perspective/`matrix3d`/动画与过渡；1.18 已覆盖单节点 1–8 项受限静态列表，1.19 已覆盖受限静态二维 `matrix(...)` 仿射矩阵，1.20 已覆盖受限静态二维 `skewX(...)`/`skewY(...)` 单轴切变，1.21 已覆盖单轴函数，1.22 已覆盖受限 `translate` 百分比平移，1.23 已覆盖受限编译期百分比 `transform-origin`，如 `transform-origin: -12.5% +4px;`，1.24 已覆盖受限编译期百分比 `scale`/`scaleX`/`scaleY`，如 `scale(50%)`/`scaleX(-25%)`，编译期折算为有限 `f32` 比例）、`transform-origin` 关键字/单值或三值简写/三维原点、滚动条与滚动条占位、惯性/平滑/吸附、滚动事件协议、完整 CSS `overflow-clip-margin`（含 `content-box`/`padding-box`、百分比与滚动耦合）、`clip-path`、遮罩与圆角裁剪、完整 CSS 绘制阶段层叠（`opacity`/`filter`/`isolation` 等剩余上下文）、RTL/逻辑属性、DPI 与像素网格、文本与图片固有尺寸、增量布局、稳定节点身份、输入路由与焦点。

**已验证子集与证据**：约束求解、盒模型与百分比包含块、`margin`、主轴分配、换行、行盒分布、行内对齐、五值逐轴溢出裁剪与静态裁剪边距、滚动容器与确定性逐轴滚动偏移、静态 `z-index`/层叠上下文、相对/绝对/固定/粘性定位、静态 `translate` 最终视觉累计、静态 `scale`/`rotate`/`skew`/`skewX`/`skewY`/`matrix`（1.25 起四角度函数支持 `deg`/`rad`/`grad`/`turn`，编译期 `f64 → f32` 折算并检查有限性、负零归 `+0.0`，公开模型不变且不保留源码词法身份；`rotate` 复用既有归一，`skew`/`skewX`/`skewY` 保持非周期存储、未指定轴 `+0.0` 与单轴等价；不新增 `Angle`/`AngleUnit` 公开类型）、1–8 项 `TransformList` 列表（含六参数矩阵）/`transform-origin` 与通用二维仿射 `parent ∘ own` 最终传播、精确凸裁剪与局部空间渲染、有效 transform 包含块与层叠上下文基础及未实现项的公开契约见 [`docs/layout-geometry.md`](layout-geometry.md)；`overflow`/`overflow-x`/`overflow-y` 五值与受限 `overflow-clip-margin`、`position` 五值静态语法、`transform: translate(...)`/`scale(...)`/`rotate(<angle>)`/`skew(<angle>)`/`skew(<angle>, <angle>)`/`skewX(<angle>)`/`skewY(<angle>)`/`matrix(a, b, c, d, tx, ty)` 的 1–8 项 ASCII 空白列表与 `transform-origin` 受限语法、`ScrollOffset`、API 迁移与缺省差异见 [`docs/language-subset.md`](language-subset.md)；`1.24` 新增受限编译期百分比缩放：`scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)` 等参数独立支持无单位/`%`，编译期折算以 `f64` 计算 `percent / 100.0` 后折算为有限 `f32` 比例并归正负零、不提前钳制；公开 `Transform::Scale { x: f32, y: f32 }`/`TransformFunction::Scale { x: f32, y: f32 }` 不变，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份，显式 `scale(100%)`/`scale(0%)` 保留 `Some` 身份；布局继续按 `±1_000_000.0` 归一，列表、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、精确凸裁剪/命中、双后端与 `UNIFORM_SIZE = 112` 不变，无 GPU 专用原点分支且无运行期 CSS/几何解析器；本轮命令、测试数量、CPU/GPU 垂直切片与百分比缩放/仿射/精确裁剪/包含块场景渲染证据见 [`docs/verification.md`](verification.md) 第 37 节。当前仅覆盖盒模型、多行像素 flex、五值逐轴 `overflow` 与静态裁剪边距基础子集、静态 `z-index`/层叠上下文、相对/绝对/固定/粘性定位基础子集、静态 `translate`/`scale`/`rotate`/`skew`/`skewX`/`skewY`/`matrix`、1–8 项 `TransformList` 列表（含六参数矩阵）/`transform-origin` 与通用二维仿射 `parent ∘ own`、精确凸裁剪与局部空间渲染基础子集、有效 transform 包含块/层叠上下文基础子集，不代表完整 flex/grid、完整 CSS sticky/滚动包含块/固定包含块、完整 CSS transform、`transform-origin` 关键字/单值或三值简写/三维原点、完整 CSS `overflow-clip-margin`、滚动条、滚动事件或增量布局已经完成。
**1.21 增量**：当前已验证子集新增受限静态二维 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数，映射至既有 `Transform::Translate`/`Transform::Scale` 与列表项 `TransformFunction::Translate`/`TransformFunction::Scale`；平移非有限归 `0.0`/有限钳制 `f32::MAX / 4.0`，缩放非有限归 `1.0`/有限钳制 `±1_000_000.0`，负零归 `+0.0`；单参数 `scale(a)` 保持 `(a, a)`，显式 `translateX(0px)`/`translateY(0px)`/`scaleX(0)`/`scaleY(0)`/`scaleX(1)`/`scaleY(1)` 保持有效身份，奇异/溢出不可见不可命中；无 GPU 专用 translateX/translateY/scaleX/scaleY 分支、无运行期 CSS 解析器、无新依赖或 `unsafe`。成熟库评估与目标契约、剩余非目标见 [`docs/layout-geometry.md`](layout-geometry.md)，四轴增量验证见 [`docs/verification.md`](verification.md) 第 34 节。

**1.21 证据**：本轮命令、测试统计、CPU/GPU 与运行时验证、成熟库评估及剩余非目标以 [`docs/verification.md`](verification.md) 第 34 节为准；四轴函数语言契约与自研边界见 [`docs/language-subset.md`](language-subset.md) 与 [`docs/layout-geometry.md`](layout-geometry.md)。

**1.23 增量**：当前已验证子集新增受限编译期百分比 `transform-origin`，两轴支持无单位/`px`/`%` 按轴混合（如 `transform-origin: -12.5% +4px;`）；公开 `TransformOrigin { x: Length, y: Length }`，`Style.transform_origin` 为 `Option<TransformOrigin>`，两轴由 `normalize_signed_length` 完成 signed 归一并保留 `Px`/`Percent` 身份。百分比仅在元素最终本地 `border_box` 上以 `f64` 解析，包含自身 border 与 padding；缺省中心、显式零/缺省中心与显式 `50% 50%` 数值等价但身份保持可区分，仅原点不构成 transform 身份。单 `Translate` 不读取原点，其余单函数、矩阵与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`、祖先保持 `parent ∘ own`。精确凸裁剪/命中/CPU/GPU 与无窗口运行时共享同一最终仿射；无 GPU 专用原点分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无运行期 CSS/几何解析器、无新依赖或 `unsafe`。成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；`transform-origin` 关键字、单值/三值简写、`calc()`、其他单位、三维原点、`scale`/`rotate`/`skew`/`matrix` 百分比、`matrix3d`、独立 perspective、`clip-path`、动画与过渡及完整 CSS transform 仍为非目标。

**1.23 证据**：本轮命令、测试统计、CPU/GPU 与运行时验证、成熟库评估及剩余非目标以 [`docs/verification.md`](verification.md) 第 36 节为准；百分比原点语言契约与自研边界见 [`docs/language-subset.md`](language-subset.md) 与 [`docs/layout-geometry.md`](layout-geometry.md)。

**1.24 增量**：当前已验证子集新增受限编译期百分比 `scale`/`scaleX`/`scaleY`，每个参数独立接受有限十进制无单位值或紧邻小写 `%` 的百分比（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），编译期折算以 `f64` 计算 `percent / 100.0` 后折算为有限 `f32` 比例、负零归 `+0.0`、不提前钳制；公开 `Transform::Scale { x: f32, y: f32 }`/`TransformFunction::Scale { x: f32, y: f32 }` 与布局 `±1_000_000.0` 归一、公开模型不变、显式 `Some` 身份保持兼容，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份。列表 `F1 ∘ F2 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、精确凸裁剪/命中与 CPU/GPU 一致绘制契约不变；无 GPU 专用缩放百分比分支、无运行期 CSS/几何解析器、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无新依赖或 `unsafe`。成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；`px` 缩放、`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡及完整 CSS transform 仍为剩余非目标。

**1.24 证据**：本轮命令、测试统计、CPU/GPU 与运行时验证、成熟库评估、夹具迁移及剩余非目标以 [`docs/verification.md`](verification.md) 第 37 节为准；百分比缩放语言契约与自研边界见 [`docs/language-subset.md`](language-subset.md) 与 [`docs/layout-geometry.md`](layout-geometry.md)。

**1.25 增量**：当前已验证子集新增受限编译期四角度单位 `deg`/`rad`/`grad`/`turn`，覆盖 `rotate`、`skew`、`skewX` 与 `skewY`；采用 `严格语法` 与完整 `拒绝矩阵`，以 `f64 → f32` 完成换算，检查原始值、换算结果与最终 `f32` 的 `有限性`，`负零` 归 `+0.0`。公开 `Transform::Rotate`/`Transform::Skew`、`TransformFunction` 与 `TransformList` 模型不变且不保留源码词法身份，不新增 `Angle` 或 `AngleUnit` 公开类型；`rotate` 复用既有 `(-180, 180]` 归一，`skew`/`skewX`/`skewY` 保持非周期存储、未指定轴 `+0.0` 与单轴等价。列表 `F1 ∘ F2 ∘ ... ∘ Fn`、单次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、精确凸裁剪/逆仿射命中/局部 SDF 与 CPU/GPU 最终仿射不变；无运行期 CSS/几何解析器、无 GPU 专用角度分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无新依赖或 `unsafe`。成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；`skew`/`matrix` 百分比、其他单位、`calc()`、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡及完整 CSS transform 仍为剩余非目标。

**1.25 证据**：本轮命令、测试统计、CPU/GPU 与运行时验证、成熟库评估、夹具迁移及剩余非目标以 [`docs/verification.md`](verification.md) 第 38 节为准；角度单位语言契约与自研边界见 [`docs/language-subset.md`](language-subset.md) 与 [`docs/layout-geometry.md`](layout-geometry.md)。

**目标契约**：

- 布局引擎输出独立的 `LayoutTree`：节点矩形、内容盒/边框盒、裁剪区域、滚动范围、可见性、层叠顺序与稳定节点标识。
- 绘制、命中测试、焦点导航、滚动和可访问性框共享同一份布局结果，禁止各自重新推算。
- 布局对文本固有尺寸、图片尺寸、字体回退和 DPI 变化有明确测量依赖；结果必须有限（拒绝/钳制 `NaN`、无穷与负尺寸）。
- 浮点布局到像素网格的取整策略统一，跨后端与跨缩放级别不抖动。
- 布局失效可按子树/属性传播；完整重算与增量重算的语义一致。

**迭代判据**：固定视口、窗口缩放、文本变化和主题密度变化均有布局快照；命中测试坐标与绘制几何一致；滚动/裁剪/覆盖层的可见性与输入行为一致；大规模树有布局耗时和失效范围证据。

### 6.5 样式、主题与动画

**目标形态**：在编译期静态样式子集上补齐可预测的级联与计算值，覆盖继承/初始值、优先级与来源顺序、状态选择（hover/pressed/focus/disabled/checked/selected/invalid）、主题令牌与多主题切换、系统外观（浅/深色、对比度、减少动态效果、字体缩放）、声明式过渡与动画，并支持组件样式作用域。

**当前差距**：`Style` 目前只有固定尺寸、基础 flex、间距、背景、边框和圆角等有限字段；级联仅按规则顺序覆盖，没有继承、优先级、状态伪类、主题令牌、系统外观或动画；`display` 目前只有 flex；没有 hover/focus/disabled 视觉状态。

**目标契约**：

- 作者样式与计算后样式分离；计算值可查询、可调试、可序列化用于快照。
- 主题以类型化令牌表达（颜色、间距、圆角、字体层级、密度、动效时长），主题切换不要求修改组件业务逻辑。
- 交互状态由运行时输入/焦点/校验结果驱动，样式解析仍在编译期静态子集中完成，不引入运行期 CSS 解析器。
- 动画由声明式、类型化的属性/状态描述定义，由运行时时钟与调度器驱动；遵守减少动态效果设置，可取消、可暂停、可测试。
- 不支持的属性/选择器继续在编译期报错，并保持可定位诊断。

**迭代判据**：主题切换与系统外观变化无需重写组件；hover/focus/disabled/validation 有视觉和状态测试；减少动态效果下动画可关闭；样式竞争结果确定；新增属性同步进入语言文档与失败编译测试。

### 6.6 编译期语言与宏

**目标形态**：保持“编译期展开为原生 Rust”的核心，同时让 `view!`、`style!`、`script!` 足以表达真实组件树与交互：自定义组件、类型化属性与事件、插槽/子节点、key/稳定标识、条件与列表表达式、主题令牌、状态样式和清晰的编译诊断。

**当前差距**：`view!` 只接受 5 个内置标签和 4 类属性，事件只有 `on-click`；复合组件目前通过 Rust 函数组合而不是 `view!` 中的组件标签；`script!` 仅接受白名单 Rust 语句块，拒绝循环、`match`、闭包、异步块与宏调用；诊断测试有通过/失败样例，但缺少卫生性、IDE 展开、错误恢复和跨版本兼容验证。

**目标契约**：

- 自定义组件在 `view!` 中的引用方式、类型检查、属性检查与事件推断有稳定规则；展开结果具备宏卫生性，不产生意外变量捕获。
- `style!` 支持完整的已声明静态子集、主题令牌与状态选择；`script!` 的表达式边界经过明确裁决，并继续保证不生成运行期解析/执行引擎。
- 宏错误尽量指向用户源码中的标签、属性、表达式或选择器；错误信息包含可操作原因；合法样例可被 `rustfmt`、IDE 展开与普通 Rust 工具链处理。
- 语法演进具备版本化与迁移说明；废弃语法有诊断与替代路径。
- 宏展开的编译时间与代码体积有基准，避免为语法便利引入不可控展开或无界单态化。

**迭代判据**：自定义组件可在 `view!` 中声明并完成类型检查；宏卫生性、错误 span、失败编译与展开结果均有测试；新增语法同步更新语言文档与审计；运行期依赖图仍不包含解析器、动态引擎、JIT 或 GC。

### 6.7 组件模型与基础组件库

**目标形态**：建立可组合、可主题化、可访问的组件契约，并形成覆盖常见桌面界面的基础组件库：容器/布局、文本/图标/按钮、输入与表单校验、选择控件、列表/表格/树、滚动、标签页/导航、菜单/提示/弹层/对话框/通知等；行为逻辑与默认表现可分层，允许组件复用而不复制状态机。

**当前差距**：仅有 Panel、Button、CounterCard 三个示例组件；`ViewNode<M>` 没有通用属性/插槽/生命周期契约；按钮只绑定点击消息；组件样式硬编码尺寸与颜色，缺少禁用、焦点、加载、错误、校验、键盘操作、覆盖层和主题化；没有组件契约测试或交互状态测试。

**目标契约**：

- 每个组件仍为独立 Cargo package，遵守无环向下 DAG；组件不依赖平台层或具体绘制后端。
- 组件契约包含：属性、事件、插槽/子节点、受控/非受控状态、生命周期、节点标识、焦点与禁用语义、加载/错误状态、可访问性描述和主题令牌。
- 行为核心与默认视觉层可分离；复合组件组合基础组件，不形成庞大的全能组件。
- 覆盖层/弹出层有统一定位、层叠、焦点陷阱、关闭与恢复焦点规则，不依赖各组件自行实现。
- 每个组件具备 API 文档、交互测试、键盘/无障碍测试和主题快照；公共 API 遵循稳定与弃用策略。

**迭代判据**：存在可完整键盘操作的表单流程（输入、校验、焦点切换、提交）；弹层/对话框能正确管理焦点和层级；主题切换不破坏组件；组件依赖审计通过；组件库变化有视觉回归与 API 兼容检查。

### 6.8 状态、事件与调度运行时

**目标形态**：提供统一的 UI 运行时，将平台输入转换为类型化事件，执行命中测试、捕获/冒泡或等价路由、焦点与快捷键处理、消息分发、状态更新、失效传播、异步任务与动画调度、帧合并和资源清理。

**当前已覆盖**：独立 `rgui-runtime` crate 以 `LayoutTree` 为唯一目标几何真值，由 `InteractionRuntime<M>` 建立规范输入、仅经 `hit_test` 的命中路由、同修订同目标点击状态机、目标到根 `click` 冒泡、可见 `Button` 先序焦点与 `sync` 复核、`Enter`/`Space` 键盘激活、`InputEvent::Wheel` 命中后自身到父链查找最近 `Scroll`/`Auto` 容器的滚动与布局重算、类型化消息输出和确定性重放；`Wheel` 对非有限输入安全忽略，不形成点击也不改变焦点，按稳定 `source_path` 保存经 `f64` 累加与钳制的有限偏移，`sync` 保留仍存在且仍可滚动的滚动键并清理消失键。并列的 `RuntimeScheduler<M>` 建立单调逻辑时间、可取消定时器、任务句柄、取消/销毁、稳定消息总序、`LAYOUT`/`STYLE`/`PAINT`/`SEMANTICS` 显式失效分类、帧请求合并与确定性重放。`VerticalSliceSession` 已组合两者，在输入或定时/任务消息导致状态变化时同步布局并合并 `LAYOUT | PAINT` 帧请求，同时保留既有手动 `VerticalSlice` 与离屏渲染行为。该子集仍是由调用方显式驱动的无窗口基础，不代表完整 GUI 运行时。

**当前差距**：没有平台事件循环、pointer capture、hover、disabled、右键/双击/多点触控、滚轮惯性/平滑/吸附/滚动条与滚动事件协议、快捷键优先级、焦点陷阱与恢复、状态订阅、派生值、真实异步执行器/线程/后台 I/O、系统时钟集成、外部工作超时取消、动画、树级失效传播、增量布局/样式重算、帧绘制/呈现或错误边界；GPU 渲染仍采用同步初始化与回读等待。调用方仍负责应用消息并在状态变化后显式重建视图与 `sync`，`RuntimeScheduler` 不执行回调或 reducer。`Invalidation` 当前是显式分类与合并结果，不是自动传播系统。

**目标契约**：

- 运行时拥有明确的 UI 线程模型和状态所有权；组件更新通过类型化事件/动作进入，不依赖全局可变单例。
- 事件路由顺序、指针捕获、焦点转移、键盘激活与快捷键优先级有确定语义，可用事件序列重放测试。
- 异步任务与定时器支持取消、超时、错误传播和卸载清理；不得阻塞 UI 线程执行磁盘/网络 I/O。
- 失效传播区分布局、样式、绘制与语义变化；多个输入可合并为单帧；动画与输入具有明确调度优先级。
- 提供可替换的时钟、任务执行器与输入源，用于无窗口确定性测试。

**迭代判据**：输入脚本重放得到确定的状态与画面；组件卸载后异步任务不再写入；焦点切换与快捷键优先级有测试；连续事件触发帧合并且不丢失最终状态；错误不会导致无声挂起或后台任务泄漏。

### 6.9 窗口、原生平台与输入/IME

**目标形态**：建立平台抽象与操作系统适配层，至少让一个主平台具备完整的原生窗口与交互能力，并为其他平台保留一致契约：窗口创建/显示/关闭/最小化、表面与缩放、多显示器与 DPI 变化、指针/触摸/滚轮、键盘/修饰键/快捷键、IME 预编辑与提交、剪贴板、拖放、文件对话框、菜单/托盘、光标、系统外观与电源/可见性通知。

**当前差距**：已有 `rgui-window`、`rgui-platform-macos` 与 macOS 单窗口实窗适配，可完成窗口创建、两次尺寸变化、缩放观测、原生关闭与逆序清理；`GpuRenderer` 仍只做离屏渲染，不创建与窗口关联的 surface，尚未实现像素呈现。既无完整平台事件循环（当前仅有界冒烟事件泵），也仍缺输入队列、指针/键盘、IME、剪贴板、拖放、文件对话框、多显示器、全屏、菜单/托盘、光标、系统外观与电源/可见性通知。

**目标契约**：

- 平台适配层隔离 OS 原生 API 与必要的最小 `unsafe`，向运行时输出规范化事件、能力和错误；上层不出现平台专用枚举/句柄。
- 输入事件保留时间戳、设备、修饰键、压力/滚轮增量、指针捕获等必要信息，同时提供可测试的稳定语义。
- 窗口与表面生命周期覆盖 resize、scale factor 变化、遮挡/恢复、最小化、关闭和设备丢失。
- IME 的预编辑、提交、取消、候选窗定位和文本选区有完整状态机；键盘仅依赖输入路由，不依赖具体控件。
- 提供 headless/mock 平台实现，用于 CI 与事件回放；真实平台与 mock 共享同一运行时契约。

**迭代判据**：在真实窗口运行交互示例；窗口缩放/多显示器移动/DPI 变化不撕裂；键盘、指针、IME（含中文输入）和剪贴板可用；关闭窗口可清理任务与资源；mock 平台与真实平台行为一致；平台细节未泄漏到组件与宏。

### 6.10 无障碍与国际化

**目标形态**：无障碍语义、焦点顺序与交互行为来自组件和布局模型，并桥接到主平台屏幕阅读器；支持键盘等价操作、高对比度、减少动态效果、字体缩放。国际化覆盖本地化资源、数字/日期/货币/复数规则、伪本地化、RTL 镜像、双向文本和字体回退。

**当前差距**：没有语义树、角色/状态/动作描述、焦点或屏幕阅读器桥接；`Label` 文本尚未渲染；没有 locale、翻译目录、方向性或 RTL 布局；测试也不包含无障碍与本地化断言。

**目标契约**：

- 组件在声明界面时同时产生可访问性描述；运行时汇总为语义树，并与布局树、焦点和事件路由保持同步。
- 焦点顺序、键盘激活、禁用/只读/校验状态和弹层焦点陷阱有统一规则；纯视觉状态必须有非视觉等价信息。
- 屏幕阅读器桥接放在平台适配层，组件不依赖 OS 无障碍 API；无桥接平台仍可导出结构化语义树做测试。
- 国际化资源作为数据加载，不引入运行期脚本执行；文本方向、语言标签和字体回退贯穿布局、文本与绘制。
- 可访问性与本地化在组件新增时就纳入契约，而不是事后补丁。

**迭代判据**：主要组件均有角色/名称/状态/动作语义；全流程可仅用键盘完成；语义树快照与焦点顺序测试通过；RTL 与伪本地化快照通过；字体缩放/高对比/减少动态效果可验证；主平台屏幕阅读器冒烟测试有记录。

### 6.11 应用运行时与生命周期

**目标形态**：提供应用入口与生命周期管理：窗口配置、应用状态初始化、多窗口或主窗口 + 对话框、覆盖层/弹层管理、全局快捷键、资源解析、关闭与重启语义、结构化应用错误与退出处理；如有开发期热重建，也只作为开发工具能力。

**当前差距**：`rgui-vertical-slice` 仍是固定场景 CLI，但已接入 `rgui-window` 单窗口会话，具备启动/运行/关闭/停止状态机、结构化错误、资源守恒与 `--window-smoke` 冒烟入口；仍缺应用入口对象与打包资源路径解析、多窗口/对话框、覆盖层/焦点栈管理、全局快捷键、崩溃恢复与重启语义等完整应用运行时能力。

**目标契约**：

- 应用启动/关闭是确定的状态机；窗口、任务、渲染资源和平台句柄均有明确所有者与释放顺序。
- 资源从应用包/显式配置解析，不依赖当前工作目录；打包后的应用能复现开发期资源行为。
- 覆盖层、对话框与焦点栈由运行时统一管理，关闭后焦点返回原触发元素。
- 开发期热重建若引入，只能通过开发工具重新编译/替换受限模块，不得演变为运行期源码解析器或 VM。
- 应用级错误可定位到组件/资源/平台边界，不因单个资源失败导致无信息崩溃。

**迭代判据**：可从公开 API 构建并运行窗口应用；覆盖层/对话框焦点行为正确；打包资源路径可复现；关闭时无残留任务/设备错误；应用级故障有诊断输出与可恢复路径。

### 6.12 工具链、诊断与可观测性

**目标形态**：为框架开发者与应用开发者提供可解释、可重放的调试能力：视图/组件树检查、布局树与样式计算检查、命中测试叠加、事件与焦点轨迹、状态差异、失效原因、语义树、绘制批次、帧耗时、GPU/纹理内存和资源缓存指标；提供确定性测试工具与基准工具。

**当前差距**：已有格式、Clippy、单元测试、trybuild、依赖审计与 CPU/GPU 一致性检查，但没有运行时检查器、指标、事件回放、结构快照、视觉回归工具或性能基准；错误诊断主要停留在编译期和 CLI 退出码。

**目标契约**：

- 所有核心子系统暴露只读诊断视图和计数器；检查器不应改变布局、焦点或渲染语义。
- 测试工具可注入时钟、输入、async 完成顺序和窗口尺寸，并在固定种子上重放；失败可导出可复现记录。
- 视觉回归同时覆盖 CPU 确定基线、GPU 容差比较和文本/主题/DPI 变体。
- 结构化错误包含稳定类别、上下文（组件/节点/资源/平台能力）与恢复建议；日志默认不记录敏感输入。
- 基准覆盖启动、布局、样式、文本、绘制、GPU 提交、表面呈现与内存/分配；结果可比较并设置回归阈值。

**迭代判据**：任一核心能力迭代都能用检查器解释结果；失败样例可重放；视觉/基准回归纳入自动验证；诊断不改变性能与输出；文档能说明如何定位该能力域的典型问题。

### 6.13 质量、性能、安全与兼容性

**目标形态**：以可测量预算和持续验证支撑框架演进：交互延迟、帧时间、启动时间、内存、每帧分配、GPU 资源复用、构建时间与宏展开规模都有指标；安全策略覆盖依赖、资源解码、着色器、路径与外部输入边界；明确支持的平台、MSRV、特性开关与 API 稳定策略。

**当前差距**：当前有基础测试与审计，但没有性能预算/基准；GPU 路径仍为每条命令创建缓冲与绑定组，并在离屏回读时同步等待；`cargo deny` 尚未配置；没有跨平台 CI、模糊测试或长期兼容矩阵。

**目标契约**：

- 性能预算必须是可复现命令与数值阈值，而不是主观“感觉流畅”；交互路径不得同步等待离屏回读。
- GPU 管线、纹理、字形图集与缓冲有复用/淘汰策略和诊断计数；CPU 后端保持确定性基准定位而非仅作为兜底实现。
- 资源解码与宏输入（非可信开发输入）有边界检查、错误返回与模糊测试；依赖安全审计和许可证策略进入固定门禁。
- 平台/后端/特性组合有支持矩阵；公开 API 有语义化版本、弃用周期与迁移文档；MSRV 与工具链升级有明确策略。

**迭代判据**：核心基准有基线与回归阈值；高严重度安全发现为零，依赖策略可重复执行；跨后端/平台/特性组合在 CI 中明确执行或明确标记；公开 API 变更通过兼容性检查；性能回归可定位到具体阶段。

## 7. 迭代评估规则

本蓝图不规定迭代顺序。无论下一轮选择哪个能力域，都可以用同一组判据判断它是否真正推进了“完整 GUI 框架”，而不是增加孤立的演示代码。

| 判据 | 需要回答的问题 | 通过条件 |
|---|---|---|
| 目标对齐 | 本次迭代推进哪个能力域，成熟度从哪一级到哪一级？ | 明确对应第 6 节的能力域与目标契约；不以“多了一个控件”替代能力闭环。 |
| 架构守恒 | 是否保持编译期展开、后端隔离、组件 DAG 与无 `unsafe`？ | 依赖审计、运行期依赖审计和跨层调用审查通过；无反向依赖或平台类型泄漏。 |
| 契约完整 | 公共类型、生命周期、错误语义、线程/所有权边界是否明确？ | 有公开契约、边界行为与错误路径说明；不依赖隐藏全局状态或未声明前置条件。 |
| 行为验证 | 正常、边界、失败和取消路径是否可重复验证？ | 单测/集成/编译失败/golden/跨后端等适用测试通过，且验证命令与结果可复现。 |
| 非功能 | 是否测量了延迟、内存、分配、构建或代码体积影响？ | 与基线比较并满足对应预算；没有不可解释的同步阻塞或资源增长。 |
| 可访问性与国际化 | 是否同步定义语义、键盘操作、方向性和文本缩放？ | 适用组件有语义/焦点/键盘测试；文本与布局考虑 locale/RTL/DPI；不把无障碍留作事后补丁。 |
| 诊断与文档 | 出问题时能否定位，使用者能否理解？ | 有结构化错误、必要计数器/检查视图、示例和文档；宏诊断保持源码定位。 |
| 可演进性 | 是否引入难移除的临时边界或隐含兼容承诺？ | 公共 API 有版本/迁移策略；行为契约变更通过 OpenSpec/ADR 记录；蓝图基线随之更新。 |

一次迭代被纳入框架基线时，至少留下以下证据：

- 对应能力域的成熟度与差距更新，以及尚未覆盖的边界。
- 可执行的契约/API 文档或示例，以及明确的错误与限制说明。
- 适用的测试、视觉对比、基准或平台冒烟记录；不能用“编译通过”代替交互与一致性验证。
- 架构不变量与依赖审计结果；若触及红线或未决问题，补充 ADR/规格。
- 若改变了目标定义、成熟度刻度或架构边界，同步更新本蓝图。

## 8. 待裁决的架构问题

以下问题会影响完整框架的形态，本蓝图只记录问题、影响与约束，不替迭代擅自作出决定。裁决后应记录为 ADR 或 OpenSpec 设计决策，并回写本蓝图。

| 待裁决问题 | 影响范围 | 不可违反的约束 |
|---|---|---|
| 支持哪些目标平台，哪个平台先达到 L3？ | 平台适配、验收矩阵、发布与 CI 成本 | 至少一个主平台端到端可用；其他平台不承诺为“已支持”，除非有对应验证。 |
| 窗口系统/事件循环采用自研 OS 适配还是成熟 crate？ | 平台层依赖树、事件语义、可测试性与维护成本 | 平台细节不得泄漏到组件与语言层；需要 mock/headless 路径与明确错误行为。 |
| 场景/绘制模型保持立即显示列表、保留场景树，还是混合模型？ | 布局失效、动画、合成、命中测试、增量绘制 | 必须满足布局/命中/绘制/语义共用几何真值，且不削弱 CPU 确定性测试。 |
| 文本栈采用自研还是成熟整形/字体 crate？ | 语言覆盖、CJK/RTL、DPI、字形缓存与构建体积 | 布局与绘制共享测量契约；不使用 GC/VM；测试字体可确定；许可证与安全策略可接受。 |
| GPU 呈现、批处理、同步/异步资源上传与设备丢失策略如何取舍？ | 帧延迟、内存、复杂性、平台差异 | 窗口路径不强制回读；不 panic、不静默回退 CPU；无界同步等待不得进入交互路径。 |
| 状态应由组件本地持有、集中 Store/Reducer，还是混合？ | 组件 API、运行时所有权、跨组件共享与测试 | 状态所有权明确；无隐藏全局可变状态；异步/卸载/取消可确定测试。 |
| `view!` 如何引用自定义组件并保持类型安全与宏卫生？ | 宏能力、编译时间、组件 API、IDE 体验 | 不全量扫描源码或依赖运行期反射/注册表；错误定位到调用处；保持向下依赖。 |
| `script!` 的能力边界是否扩展（循环、`match`、闭包、异步）？ | 行为表达力、学习成本、编译产物与约束审计 | 仍编译期展开为原生 Rust，不引入运行期解释器/JIT/VM/GC；扩展需有明确静态约束与安全边界。 |
| 无障碍语义树与 OS 桥接如何分层？ | 组件契约、平台依赖、测试与合规 | 语义源自组件/布局；平台桥接隔离；无桥接时仍可导出可测试语义树。 |
| 主题、国际化、资源打包与组件发布遵循什么稳定/兼容政策？ | API 版本、生态、平台矩阵与构建产物体积 | 数据驱动不变成脚本执行；公共契约可版本化；依赖政策与 MSRV 明确。 |

## 9. 明确非目标与边界

- **不做浏览器引擎**：不追求完整 HTML5、CSS3、ECMAScript 兼容，也不以浏览器 DOM/BOM API 为目标。
- **不引入运行期动态语言栈**：不加入 HTML/CSS/JS 解释器、脚本引擎、JIT、tracing GC 或外部 VM 堆。
- **不静默切换后端**：CPU/GPU/平台能力失败必须显式报告或由调用方明确选择策略。
- **不让组件感知平台或具体后端**：窗口、输入、剪贴板、无障碍桥接等细节不得进入组件包 API。
- **不以控件数量定义完整**：完整由能力闭环、可组合性、可访问性和工程质量决定，而不是组件清单长度。
- **不默认承诺移动端或 Web**：这些目标需要单独的平台架构裁决，不能因“完整 GUI 框架”自动推导。
- **不通过运行期解析实现热更新**：若未来提供开发期热重建，只能采用开发工具级重新编译/替换，不得绕过编译期展开约束。
- **不固定 API 形态**：本蓝图不要求复制任何既有 GUI 工具包的组件命名或样式语法，但必须维持第 4 节不变量与第 5 节职责方向。

## 10. 蓝图维护

| 版本 | 日期 | 基线 | 说明 |
|---|---|---|---|
| 1.0 | 2026-12-29 | 分层架构重建后的离屏垂直切片 | 初始框架开发蓝图 |
| 1.1 | 2026-12-29 | 布局树、几何查询与命中测试基础闭环 | 布局树与命中测试形成基础闭环；不改变完整布局目标与其余差距 |
| 1.2 | 2026-12-29 | 无窗口交互运行时基础闭环 | 补充无窗口命中/点击冒泡、可见按钮焦点/键盘激活与确定性重放基线；不改变完整运行时与平台目标 |
| 1.3 | 2026-12-29 | 无窗口确定性调度与失效基础闭环 | 补充逻辑时间、可取消定时器、任务句柄、显式失效分类/帧合并与垂直切片接入基线；不改变平台事件循环、真实异步执行、动画与增量传播目标 |
| 1.4 | 2026-12-29 | 多行 Flex 布局基础闭环 | 补充 `flex-wrap`/`wrap-reverse`、行盒 `align-content`、行内 `align-self`、`order` 稳定视觉排序与统一 `gap` 行间距基线；仍不改变完整布局与其余差距目标 |
| 1.5 | 2026-12-29 | 盒模型、百分比与独立间距基础闭环 | 补充 `Length::{Px, Percent}`、`BoxSizing`、百分比尺寸/`min/max`/间距、独立 `row-gap`/`column-gap` 与 `gap` 回退基线；不改变完整布局目标与其余差距 |
| 1.6 | 2026-12-29 | 相对定位与 inset 偏移基础闭环 | 补充 `Position::{Static, Relative}`、`Inset::{Auto, Px, Percent}`、同轴优先级/父内容盒百分比、正常流几何不变、祖先偏移累计与最终视觉几何/裁剪/命中基线；仍不改变绝对/固定/粘性定位、完整包含块与其余完整布局目标 |
| 1.7 | 2026-12-30 | 绝对定位与最近定位祖先包含块基础闭环 | 补充 `Position::Absolute`、`style!` 三值定位语法、最近定位祖先正常流内容盒包含块、简化 inset 轴求解、脱离 flex 正常流并保留源树身份、最终视觉几何/裁剪/显示/命中与 CPU/GPU 一致基线；仍不改变固定/粘性定位、完整 CSS 包含块、自动对齐、完整 shrink-to-fit、BFC 与其余完整布局目标 |
| 1.8 | 2026-12-30 | 固定定位与视口包含块基础闭环 | 补充 `Position::Fixed`、`style!` 四值定位语法、始终以目标视口为包含块、脱离父级正常流并保留源树关系、固定子树祖先偏移与隐藏裁剪隔离、嵌套固定重锚定、固定节点作为绝对定位祖先、不自动创建层叠上下文、数值安全与 CPU/GPU 一致基线；仍不改变 `sticky`、完整 CSS 固定包含块条件、滚动、自动对齐、完整 shrink-to-fit、BFC 与其余完整布局目标 |
| 1.9 | 2026-12-30 | 粘性定位与最终视觉累计基础闭环 | 补充 `Position::Sticky`、`style!` 五值定位语法、粘性节点正常流与 flex 参与、未移位正常流快照逐轴求解、父正常流内容盒与目标视口双约束、祖先位移传播与固定子树隔离、未移位粘性内容盒作为绝对包含块、裁剪/层叠/显示/命中一致与 CPU/GPU 一致基线；仍不改变滚动与滚动容器、完整 CSS sticky、完整 CSS 固定包含块条件、`transform`/`translate`、grid、自动对齐、完整 shrink-to-fit、BFC 与其余完整布局目标 |
| 1.10 | 2026-12-30 | 滚动容器与确定性滚动偏移基础闭环 | 补充 `Overflow::{Visible, Hidden, Scroll, Auto}`、`style!` 四值 `overflow` 语法、`ScrollOffset` 与 `compute_layout_with_scroll_offsets`、基于未滚动正常流 `border_box` 的每轴滚动范围与 `f64` 归一化/钳制、嵌套滚动累计与固定子树隔离、滚动感知粘性求解、最终裁剪/显示/命中一致、`InteractionRuntime` 的 `Wheel` 最近可滚动容器路由与 `sync` 滚动键保留/清理、CPU/GPU 一致基线；仍不改变滚动条、惯性/平滑/吸附、滚动事件协议、分轴 `overflow-x`/`overflow-y`、完整 CSS 滚动包含块、完整 CSS sticky、完整 CSS 固定包含块条件、`transform`/`translate`、grid、增量布局与其余完整布局目标 |
| 1.11 | 2026-12-30 | 逐轴 Overflow 与确定性逐轴滚动基础闭环 | 补充公开 `overflow_x`/`overflow_y`、`style!` 的 `overflow`/`overflow-x`/`overflow-y` 与单样式/跨规则级联、逐轴滚动/裁剪/粘性/固定、`Wheel` 独立轴路由、`sync` 任一轴保留、保守 `LayoutNode.overflow` 聚合投影及 CPU/GPU 一致基线；仍未实现滚动条、惯性/平滑/吸附、滚动事件协议、完整 CSS 滚动/固定/sticky 包含块、`transform`/`translate`、grid、增量布局与其余完整布局目标 |
| 1.12 | 2026-12-31 | `Overflow::Clip` 与静态裁剪边距基础闭环 | 补充 `Overflow::Clip` 与公开 `overflow_clip_margin`、`style!` 五值 `overflow` 及受限非负有限像素 `overflow-clip-margin` 语法、`Visible < Clip < Hidden < Auto < Scroll` 聚合投影与独立级联、仅有效 `Clip` 轴按 `f64` 安全扩展裁剪区间、`Clip` 静态非滚动身份与不参与滚轮/`sync` 保留/粘性同轴滚动参考、固定子树裁剪隔离、`clip_rect` 唯一最终裁决及 CPU/GPU 一致基线；仍未实现完整 CSS `overflow-clip-margin` 语法与滚动耦合、`clip-path`、遮罩与圆角裁剪、滚动条、惯性/平滑/吸附、滚动事件协议、完整 CSS 滚动/固定/sticky 包含块、`transform`/`translate`、grid、增量布局与其余完整布局目标 |
| 1.13 | 2026-12-31 | 静态 `transform: translate(...)` 基础闭环 | 补充根重导出 `Transform::Translate { x, y }`、`Style.transform` 独立级联、`LayoutNode.translate`、`style!` 编译期精确小写 `translate(...)` 一/两参数语法与完整拒绝矩阵、最终视觉累计顺序（祖先滚动→相对偏移→粘性位移→祖先/自身 `translate`）、非固定后代传播与嵌套累计、`Position::Fixed` 边界重置与嵌套固定重锚定、`clip_rect`/`visible`/`display_list`/`hit_test` 统一消费最终几何、非有限归零/有限极值钳制/`-0.0` 归零与确定性、CPU/GPU 一致基线；仍未实现完整 CSS transform、`rotate`/`scale`/`skew`、`transform-origin`、百分比/`calc()`/多函数/三维变换，以及由 `transform` 触发固定包含块或层叠上下文等完整规则 |
| 1.14 | 2026-12-31 | 有效 `transform` 包含块与层叠上下文基础闭环 | 补充基于原始 `Style.transform.is_some()` 的有效身份（显式零平移与非有限归零后仍有效）、`has_transform`/最近有效 transform 祖先传播、绝对与固定定位最近 `content_box` 候选、无候选固定视口回退与 `LayoutTree::is_fixed_viewport_isolated`、条件固定视觉/裁剪隔离、非根有效 transform 与显式整数建立层叠上下文、`Auto` transform 原子上下文及内部不逃逸、显示/命中/CPU/GPU 统一消费、确定性/极端值/条件隔离测试基线；仍未实现 `rotate`/`scale`/`skew`/`transform-origin`/百分比/`calc()`/多函数/三维变换，以及 `filter`/`contain`/完整滚动容器等剩余固定包含块条件与完整 CSS 绘制阶段层叠 |
| 1.15 | 2026-12-31 | 静态 `scale` 与 `transform-origin` 基础闭环 | 补充 `rgui_lang::Point` 根重导出、`Transform::Scale`、`Style.transform_origin`、`LayoutNode.translate`/`scale`/`transform_origin`、编译期 `scale(...)`/`transform-origin` 与完整拒绝矩阵、独立级联、缺省中心原点与未缩放本地坐标、有效 `transform` 身份保持、自身变换后最近祖先到根祖先的受限轴对齐变换链、多祖先缩放逐轴相乘、负缩放端点归一化与零缩放不可见不可命中、正常流/尺寸/flex/滚动/粘性/包含块不写回、`overflow-clip-margin` 先本地扩展再缩放、祖先最终裁剪、条件固定与包含块/层叠上下文保持、最终几何统一驱动显示/命中/运行时、非有限/极值/负零/零视口/极端嵌套确定性及 CPU/GPU 一致基线；仍未实现 `rotate`/`skew`/多函数/百分比/`calc()`/三维变换/通用 `Affine` 与完整 CSS transform |
| 1.16 | 2027-01-01 | 受限二维通用仿射、`rotate` 与精确凸裁剪基础闭环 | 补充公开 `Affine2D`（2×3、`f64` 中间精度、平移/缩放/`rotation_degrees`、`after`、`map_point`、`inverse`、`MAX_AFFINE_COMPONENT` 与 `SINGULAR_REL_EPSILON`）、`ConvexPolygon`（规范绕序、`bounds`/`contains`/`area`/`transformed`/`intersection`/`half_planes`、`POLYGON_REL_EPSILON`）与仅 `Clone` 的 `Clip { rect, polygon }`；`Transform::Rotate { degrees }` 与严格编译期 `rotate(<angle>deg)` 及完整拒绝矩阵、角度归一化到 `(-180, 180]` 与 `0`/`±90`/`±180` 精确矩阵；`LayoutNode` 新增 `rotate`/`local_border_box`/`local_content_box`/`local_to_final`/`border_polygon`/`content_polygon`/`clip_polygon`，最终视觉沿 `parent ∘ own` 生成 `local_to_final`，`border_box`/`content_box`/`clip_rect` 改为精确多边形的保守 AABB，未缩放布局/滚动/粘性/包含块不读取仿射；裁剪改为继承 `clip_polygon` 与本地轴半平面的精确凸交集、`overflow-clip-margin` 先本地扩展再仿射、`visible` 以精确正面积判定、命中按 `clip_polygon` → 逆仿射 → 半开本地边框盒、奇异矩阵与零缩放不可命中；`FillRect`/`StrokeRect` 携带局部 `rect`/`affine`/精确 `Clip`，CPU/GPU 共享逆仿射在局部空间计算圆角/描边 SDF 并以半平面精确裁剪，GPU `UNIFORM_SIZE = 112` 与只读 storage buffer 半平面、scissor 仅保守优化；无新增 crate 或 `unsafe`、数值安全与确定性、1.15 显式迁移及 CPU/GPU 一致基线；仍未实现 `skew`/多函数/百分比/`calc()`/三维变换/动画与完整 CSS transform |
| 1.17 | 2027-01-01 | 受限静态二维 `skew` 变换基础闭环 | 补充 `Affine2D::skew_degrees`（2×3、`f64` 中间精度、非有限归零、`180°` 周期、`0`/`45`/`90`/`135` 精确系数与 `90` 正向钳制到 `MAX_AFFINE_COMPONENT`）、`Transform::Skew { x_degrees, y_degrees }`/`Style.transform` 独立级联、`LayoutNode.skew_x_degrees`/`skew_y_degrees` 与自身 `T(origin) ∘ Skew ∘ T(-origin)`、严格小写编译期 `skew(<angle>deg)`/`skew(<angle>deg, <angle>deg)` 与完整拒绝矩阵（单参数 Y 为 `0°`）、存储角非有限归零/有限角钳制/`-0.0` 归零且不按 `180°` 取模/不累计祖先、最终沿 `parent ∘ own` 与祖先旋转/缩放/skew 复合、`SINGULAR_REL_EPSILON = f32::EPSILON as f64` 相对奇异判定与双轴 skew 退化/奇异矩阵/零缩放不可见不可命中、精确凸裁剪/显示/命中/无窗口运行时与 CPU/GPU 一致基线、数值确定性与 1.16 显式迁移；仍未实现 `skewX`/`skewY`/多函数/百分比/`calc()`/三维变换/动画、`clip-path` 与完整 CSS transform |
| 1.18 | 2027-01-01 | 受限静态二维 transform 列表基础闭环 | 补充 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError` 与 `Transform::List`，严格编译期 1–8 项 ASCII 空白 `translate`/`scale`/`rotate`/`skew` 列表与拒绝矩阵（单函数生成旧变体、多函数生成 `Transform::List`）、`LayoutNode.transform_list` 与单函数兼容标量投影（多函数回退默认值）、`F1 ∘ ... ∘ Fn`（`acc.after(Fi)`）顺序、整个列表只应用一次 `T(origin) ∘ list ∘ T(-origin)`、显式零/单位列表有效身份与 `parent ∘ own` 传播、奇异/近奇异列表不可见不可命中、精确凸裁剪/显示/命中/无窗口运行时与 CPU/GPU 局部 SDF 一致基线、成熟库评估与夹具拆分迁移；仍未实现 `skewX`/`skewY`/百分比/`calc()`/三维变换/独立 perspective/`matrix`/`matrix3d`/`clip-path`/动画与过渡及完整 CSS transform |
| 1.19 | 2027-01-01 | 受限静态二维 matrix 仿射矩阵基础闭环 | 补充 `Transform::Matrix { a, b, c, d, tx, ty }` 与 `TransformFunction::Matrix { a, b, c, d, tx, ty }`，严格编译期小写六参数十进制 `matrix(a, b, c, d, tx, ty)` 与完整拒绝矩阵、`x' = a*x + c*y + tx`/`y' = b*x + d*y + ty` 映射、有限分量 `±(f32::MAX / 4.0)` 归一与非有限回退、单矩阵/列表一次 `T(origin) ∘ M ∘ T(-origin)` 与 `F1 ∘ ... ∘ Fn`/`parent ∘ own` 顺序、单矩阵及所有列表旧标量字段默认投影、显式单位/零矩阵有效身份、奇异/溢出不可见不可命中、精确凸裁剪/显示/命中/无窗口运行时与 CPU/GPU 一致基线、成熟库评估与夹具扩展；仍未实现 `skewX`/`skewY`/百分比/`calc()`/三维变换/独立 perspective/`matrix3d`/`clip-path`/动画与过渡及完整 CSS transform |
| 1.20 | 2027-01-01 | 受限静态二维 `skewX`/`skewY` 单轴切变基础闭环 | 严格编译期区分大小写的 `skewX(<angle>deg)`/`skewY(<angle>deg)` 与完整拒绝矩阵；映射到既有 `Transform::Skew { x_degrees, y_degrees }` 和列表项 `TransformFunction::Skew`，不新增公开变体/字段，`skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`；复用 `Affine2D::skew_degrees`、`F1 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)` 与 `parent ∘ own`；有限角钳制到 `±(f32::MAX / 4.0)`、非有限归零、负零归一，保留旧单轴字段投影，显式零有效 transform 身份，奇异/溢出不可见不可命中；精确凸裁剪/显示/命中/无窗口运行时与 CPU/GPU 一致基线、成熟库评估与夹具迁移；仍未实现百分比/`calc()`/三维变换/独立 perspective/`matrix3d`/`clip-path`/动画与过渡及完整 CSS transform |

| 1.21 | 2027-01-01 | 受限静态二维 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴函数基础闭环 | 严格编译期区分大小写的 `translateX(<x>)`/`translateY(<y>)`/`scaleX(<s>)`/`scaleY(<s>)` 与完整拒绝矩阵；映射到既有 `Transform::Translate { x, y }`、`Transform::Scale { x, y }` 与列表项 `TransformFunction::Translate`/`TransformFunction::Scale`，不新增公开变体/字段；`translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`，单参数 `scale(a)` 仍为 `(a, a)`；复用 `Affine2D`、`F1 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)` 与 `parent ∘ own`；平移非有限归零/有限钳制 `f32::MAX / 4.0`、缩放非有限归 `1.0`/有限钳制 `±1_000_000.0`、负零归一，显式 `translateX(0px)`/`translateY(0px)`/`scaleX(0)`/`scaleY(0)`/`scaleX(1)`/`scaleY(1)` 有效身份，奇异/溢出不可见不可命中；精确凸裁剪/显示/命中/无窗口运行时与 CPU/GPU 一致基线、成熟库评估与夹具复查；无 GPU 专用 translateX/translateY/scaleX/scaleY 分支、无运行期 CSS 解析器；仍未实现百分比/`calc()`/三维变换/独立 perspective/`matrix3d`/`clip-path`/动画与过渡及完整 CSS transform |

| 1.22 | 2027-01-01 | 受限编译期百分比平移基础闭环 | `translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)` 在编译期接受可选符号、至多一个小数点的有限十进制坐标及无单位/`px`/`%` 后缀，允许按轴混合（如 `translate(10%, 20%)`、`translateX(-50%)`），未指定轴生成 `Length::Px(0.0)`，显式零保持有效身份；公开 `Transform::Translate`/`TransformFunction::Translate` 字段迁移为既有 `Length`（`Length::Px`/`Length::Percent`），signed 归一保留单位身份、非有限归 `0.0`、有限钳制 `±(f32::MAX / 4.0)`、负零归零；百分比在布局视觉阶段以元素最终本地 border_box 同轴宽高为基准、用 `f64` 解析并做相同钳制；列表严格保持 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`）、整表一次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 传播与单 `Translate` 直接路径；`LayoutNode.transform_list` 保序并为单元素列表提供解析后像素的 `translate: Point` 投影；精确凸裁剪、逆仿射命中、局部 SDF、CPU/GPU 显示一致与无窗口交互验证，无 GPU 专用百分比平移分支、无运行期 CSS/几何解析器、无新增依赖、`unsafe` 或 uniform/storage 变化；成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；`scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡及完整 CSS transform 仍为非目标 |

| 1.23 | 2027-01-02 | 受限编译期百分比原点基础闭环 | `transform-origin` 在编译期严格解析恰好两个 ASCII 空白分隔坐标，每轴支持无单位/紧邻小写 `px`/紧邻 `%` 的有限十进制并按轴混合（如 `transform-origin: -12.5% +4px;`）；公开 `TransformOrigin { x: Length, y: Length }`，`Style.transform_origin` 迁移为 `Option<TransformOrigin>`，两轴经 `normalize_signed_length` 做 signed 归一、保留单位身份、非有限归 `0.0`、有限钳制 `±(f32::MAX / 4.0)`、负零归 `+0.0`；百分比仅在元素最终本地 `border_box` 上以 `f64` 解析，基准含自身 border/padding，缺省中心、显式零/缺省中心与显式 `50% 50%` 数值等价但身份保持可区分，仅原点不构成 transform 身份；单 `Translate` 不读取原点，其余单函数、矩阵与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`、祖先保持 `parent ∘ own`；精确凸裁剪/命中/CPU/GPU 与无窗口运行时共享同一最终仿射，无 GPU 专用原点分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无运行期 CSS/几何解析器、无新增依赖或 `unsafe`；成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；`transform-origin` 关键字/单值或三值简写、`calc()`、其他单位、三维原点、`scale`/`rotate`/`skew`/`matrix` 百分比、`matrix3d`、独立 perspective、`clip-path`、动画与过渡及完整 CSS transform 仍为非目标 |

| 1.24 | 2027-01-02 | 受限编译期百分比缩放基础闭环 | `style!` 的 `scale`、`scaleX`、`scaleY` 每个参数独立接受可选符号、至多一个小数点的有限十进制无单位值或紧邻小写 `%` 的百分比，允许按轴混合（如 `scale(50%)`、`scale(50%, 2)`、`scaleX(-25%)`、`scaleY(-100%)`），未指定轴继续生成 `1.0`；百分比在宏编译期折算：以 `f64` 计算 `percent / 100.0` 后折算为有限 `f32` 比例、负零归 `+0.0`、宏不提前钳制，分别展开既有 `Transform::Scale { x: f32, y: f32 }` 与 `TransformFunction::Scale { x: f32, y: f32 }`；公开模型不变，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份，显式 `scale(100%)`/`scale(0%)` 保留 `Some` 身份；布局继续经既有归一钳制到 `±1_000_000.0`、程序化非有限值回退 `1.0`、负零归 `+0.0`；列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own` 与单 `Translate` 直接路径不变；精确凸裁剪/逆仿射命中/局部 SDF/CPU/GPU 一致与无窗口运行时共享最终仿射，奇异、反射与零缩放保持既有可见/命中契约；无运行期 CSS/几何解析器、无 GPU 专用缩放百分比分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无新增依赖或 `unsafe`；成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；实际完成夹具迁移（`style_transform_scale_percent`、`style_transform_axis_functions_units` 与 `style_transform_translate_percent_invalid_units`）并新增百分比缩放 pass/拒绝矩阵；剩余非目标包括 `px` 缩放单位、`rotate`/`skew`/`matrix` 百分比、`ScaleValue` 源码词法身份、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡及完整 CSS transform |

| 1.25 | 2027-01-02 | 受限编译期角度单位基础闭环 | `style!` 的 `rotate`、`skew`、`skewX`、`skewY` 按严格语法与拒绝矩阵解析紧邻且严格小写的 `deg`/`rad`/`grad`/`turn`，外围 ASCII 空白可选、数值可选单个符号、至多一个小数点；以 `f64 → f32` 换算并检查原始值、结果与最终 `f32` 的有限性，负零归 `+0.0`，溢出与非有限输入编译失败；直接展开既有 `Transform::Rotate`/`Transform::Skew`/`TransformFunction`/`TransformList`，公开模型不变且不保留源码词法身份，不新增 `Angle`/`AngleUnit` 公开类型；`rotate` 复用既有 `(-180, 180]` 归一，`skew`/`skewX`/`skewY` 保持非周期存储、未指定轴 `+0.0` 与单轴等价；列表 `F1 ∘ F2 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)`、祖先 `parent ∘ own`、精确凸裁剪/逆仿射命中/局部 SDF/CPU/GPU 一致与无窗口运行时共享最终仿射；奇异、反射与不可逆保持既有可见/命中契约；无运行期 CSS/几何解析器、无 GPU 专用角度分支、无新增 uniform/storage（`UNIFORM_SIZE = 112` 不变）、无新依赖或 `unsafe`；成熟库评估 `cssparser`/`lightningcss`/`euclid`/`kurbo` 均不引入；实际完成夹具迁移（删除旧 `style_transform_rotate_rad`/`rotate_turn`/`skew_rad`/`skew_turn`/`skew_grad`，迁移 `style_transform_skew_axis_units` 与 `style_transform_rotate_multi_function`，新增四单位 pass 与拒绝矩阵）并保持剩余非目标边界 |

维护约定：

- 每次框架迭代完成并验证后，更新第 6 节的成熟度概览、能力差距与证据链接；不把迭代过程写成排期。
- 出现新的架构边界、跨域契约或红线时，先通过 ADR/OpenSpec 记录裁决，再更新本蓝图；本蓝图不直接覆盖行为规格。
- 若某项能力已被删除或明确放弃，删除或降级对应目标，并说明原因，避免蓝图保留过期主张。
- 本文始终只描述“完整 GUI 框架需要什么、如何判断进展”，不维护任务清单、负责人、工期或优先级。
