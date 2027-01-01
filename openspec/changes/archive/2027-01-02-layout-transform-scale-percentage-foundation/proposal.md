# Change: 为受限编译期二维缩放增加百分比比例

## Why

版本 `1.23` 已完成受限静态二维变换、px/% 平移、百分比 `transform-origin`、精确凸裁剪、逆仿射命中与 CPU/GPU 同一显示契约，但 `scale`、`scaleX`、`scaleY` 仍只接受无单位有限十进制。真实界面常直接使用 `scale(50%)`、`scale(50%, 150%)` 或 `scaleY(-100%)` 表达比例；当前这些输入被过程宏拒绝。

缩放百分比是无量纲比例，可在编译期确定，不依赖元素尺寸或布局求解，与必须延迟到最终本地 `border_box` 才解析的百分比平移、百分比原点不同。本轮推进版本 `1.24`：保持公开 `Transform::Scale { x: f32, y: f32 }`、`TransformFunction::Scale { x: f32, y: f32 }` 与全部布局/渲染数据模型不变，仅在 `style!` 过程宏编译期把紧邻 `%` 的受限十进制折算为 `f32` 比例字面量。`px` 继续被拒绝，不保留 `%` 与数值的源码词法身份，也不引入运行期解析器。

## What Changes

- 扩展 `style!` 编译期 `scale`、`scaleX`、`scaleY` 参数语法：每个参数独立接受既有可选的单个 `+`/`-`、ASCII 数字、至多一个小数点且至少一位数字的有限十进制无单位数值，或同一数值紧邻小写 `%` 的百分比；单位必须紧邻数值。`scale(a)` 同时设置两轴，`scale(a, b)` 分别设置两轴，`scaleX(a)` 的 y 为 `1.0`，`scaleY(b)` 的 x 为 `1.0`；两轴可混用无单位数值与 `%`。继续拒绝 `px`、`em`/`rem`/`pt`/`deg` 等其他单位、`calc()`、指数、非有限字面量、错误大小写、非法空白、错误参数数量与运行期解析回退。
- 锁定编译期比例规则：无单位 `scale(0.5)` 保持既有行为；百分比 `scale(50%)` 在编译期以 `f64` 将十进制百分比点数除以 `100.0` 后转回有限 `f32` 比例，按同一 signed 规则把负零归为 `+0.0`。宏只生成既有 `Transform::Scale` / `TransformFunction::Scale` 的 `f32` 字面量，不生成 `ScaleValue`、`Length` 缩放坐标、字符串或运行期解析代码。`scale(50%)` 与 `scale(0.5)` 展开为相同公开值，两者源码身份不保留；该等价性是本轮明确契约。
- 保持公开缩放模型与数值安全：`rgui_lang` 的 `Transform::Scale` 与 `TransformFunction::Scale` 字段仍为 `f32`，`Style` 派生、独立级联、最后声明覆盖、`TransformList` 1 至 8 项容量和顺序均不变。既有缩放归一继续执行：有限值逐轴钳制到 `±1_000_000.0`，非有限程序化值回退 `1.0`，负零归 `+0.0`；`100%`、单位缩放和 `0%` 等显式变换保持存在性，`0%`/零轴缩放保持奇异身份。
- 复用既有布局与渲染语义：缩放比例仍参与单个 `Scale` 及完整列表仅一次的 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`，祖先保持 `parent ∘ own`，单个 `Translate` 不受原点影响的直接路径不变。正常流、flex、尺寸、定位、滚动、粘性、包含块、`source_path` 与布局修订不因百分比写法改变；精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、负缩放反射、奇异缩放不可见且不可命中、局部圆角/描边 SDF 与 CPU/GPU 显示契约保持不变，不新增后端字段、分支或 shader 布局。
- 复查并迁移冲突夹具：`rgui-lang/tests/ui/fail/style_transform_scale_percent.rs` 的 `scale(50%)`、`style_transform_axis_functions_units.rs` 的 `scaleY(50%)` 与 `style_transform_translate_percent_invalid_units.rs` 的 `scale(50%)`/`scaleY(50%)` 在 `1.24` 起合法，必须从失败断言迁移或拆分并同步对应 `.stderr`。`style_transform_scale_unit.rs` 的 `scale(1px)`、`style_transform_axis_functions_units.rs` 的 `scaleX(2px)`/`scaleX(2em)`/`scaleY(-1.5deg)`、其余非法平移单位及其他变换函数百分比必须继续失败。任务与最终报告只记录实际复查和修改的夹具，不虚构迁移。
- 实现并验证后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.24`，准确记录仅无单位/`%` 的缩放语法、编译期 `f64` 折算、公开 `f32` 模型不变与源码身份取舍、归一顺序、非目标、成熟库评估、实际夹具迁移和真实命令结果。

## Capabilities

### New Capabilities

- `layout-transform-scale-percentage-foundation`: 定义版本 `1.24` 的受限编译期百分比缩放语法、`f64` 到 `f32` 比例折算、公开 `f32` 缩放模型兼容、显式身份与归一、列表/原点/祖先传播、精确几何/命中/CPU+GPU 不回归、夹具迁移和验证边界。

### Modified Capabilities

- `compile-time-language`: 更新 `style!` 的缩放百分比编译期解析、`f32` 比例展开与拒绝矩阵，保持 `view!`/`script!` 透明传递和无运行期 CSS/变换字符串解析；更新 `1.24` 诊断矩阵、受影响 UI 夹具迁移及文档证据。
- `layout-transform-scale-origin`: 更新缩放公开模型兼容说明与百分比比例输入边界，保持 `Transform`/`TransformFunction` 的 `f32` 字段、既有缩放归一、单次原点、列表/祖先组合、精确几何、裁剪、命中及 CPU/GPU 同一显示契约，并记录 `1.24` 兼容和回归证据。

## Impact

- `rgui-macros`: 扩展 `rgui-macros/src/css.rs` 的 `scale`/`scaleX`/`scaleY` 参数解析，新增严格百分比后缀与编译期 `f64` 到 `f32` 比例折算，继续展开为既有 `Transform::Scale`/`TransformFunction::Scale` 字面量；不改其他 transform 函数或运行期依赖。
- `rgui-lang`: `rgui-lang/src/style.rs` 的公开 `Transform::Scale`、`TransformFunction::Scale`、`MAX_TRANSFORM_SCALE_COMPONENT` 与归一函数保持不变；`rgui-lang/src/layout.rs` 的最终仿射、精确几何、裁剪、显示与命中路径不新增百分比类型或运行期分支，仅补充或调整测试锁定 `50%` 与 `0.5` 等价及极端/奇异行为。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增公开类型、依赖、字段、后端分支或 shader 布局；继续消费同一最终 `Affine2D`、精确 `Clip` 与显示列表，并补充百分比缩放与 CPU/GPU 回归。
- 测试与夹具: 新增编译通过/失败、编译期折算、负零与极端载荷、混合参数、单轴函数、1/2/8 项列表、公开 `f32` 模型断言；迁移 `style_transform_scale_percent.rs`、`style_transform_axis_functions_units.rs` 与 `style_transform_translate_percent_invalid_units.rs` 中将成为合法的行及对应 `.stderr`；新增布局等价、显式零/单位、原点、列表、祖先、奇异/反射、精确几何/命中与双后端测试，保持 `scale(1px)` 与其他非目标拒绝。
- 文档与验证: 实现成功后更新语言、布局几何、架构、框架蓝图与验证文档至 `1.24`，记录成熟库评估、实际迁移夹具、命令输出与剩余非目标。

## Non-Goals

- 不为 `scale`/`scaleX`/`scaleY` 接受 `px`、其他长度单位或带单位的百分比组合；不把百分比缩放解释为元素宽高乘数之外的任何布局尺寸，也不延迟到布局解析。
- 不新增 `ScaleValue`、缩放百分比枚举、`Length` 缩放字段或保留 `50%` 与 `0.5` 的源码身份，不改变公开 `Transform::Scale`/`TransformFunction::Scale` 的 `f32` 字段。
- 不支持 `calc()`、CSS 变量、表达式、科学计数法指数、非有限字面量、函数名/单位大小写变体或运行期 CSS/几何字符串解析。
- 不为 `rotate`、`skew`/`skewX`/`skewY`、`matrix` 增加百分比；不支持三维变换、透视、`matrix3d`、`clip-path`、动画/过渡、grid、文本测量或增量布局。
- 不改变正常流、flex、滚动、粘性、定位、包含块求解、GPU 协议或既有缩放归一契约，不引入新依赖、`unsafe`、JIT 或 tracing GC。
