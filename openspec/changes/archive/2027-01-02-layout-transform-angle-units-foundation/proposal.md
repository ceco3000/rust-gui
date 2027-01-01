# Change: 为受限编译期二维旋转与切变增加角度单位

## Why

版本 `1.24` 已完成受限静态二维变换、px/% 平移、百分比缩放、百分比 `transform-origin`、精确凸裁剪、逆仿射命中与 CPU/GPU 同一显示契约，但 `rotate`、`skew`、`skewX`、`skewY` 仍只接受紧邻小写 `deg` 的角度。真实界面常使用 `rotate(1rad)`、`rotate(0.5turn)`、`skew(50grad)`、`skewX(100grad)` 等 CSS 角度写法；当前这些输入被过程宏拒绝。

角度单位是可在编译期确定的纯数值换算，不依赖元素尺寸、布局求解或运行期状态。本轮推进版本 `1.25`：保持公开 `Transform::Rotate { degrees: f32 }`、`Transform::Skew { x_degrees: f32, y_degrees: f32 }`、`TransformFunction` 与 `TransformList` 不变，仅在 `style!` 过程宏编译期把 `deg`、`rad`、`grad`、`turn` 严格换算为既有 `f32` 度值。不保留单位与源码词法身份，不引入运行期解析器或新依赖。

## What Changes

- 扩展 `style!` 编译期 `rotate`、`skew`、`skewX`、`skewY` 的角度参数语法：每个角度参数必须由严格有限十进制数与紧邻的严格小写单位 `deg`、`rad`、`grad` 或 `turn` 组成；数值支持可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点，单位与数值之间不得有空白。`skew` 接受 1 或 2 个同类角度参数，`rotate`、`skewX`、`skewY` 各接受恰好 1 个同类角度参数。继续拒绝裸数字、`%`、其他单位、错误大小写、单位间空白、`calc()`、表达式、科学计数法、`NaN`/`inf`、空/多余/尾随参数、畸形括号与相邻函数错误；`scale`/`scaleX`/`scaleY` 不接受角度单位。
- 锁定编译期角度换算：`deg = n`、`rad = n * 180 / π`、`grad = n * 0.9`、`turn = n * 360`。宏使用 `f64` 中间精度计算，转换为有限 `f32` 度值并将负零归为 `+0.0`；若换算结果超出有限 `f32` 范围则编译失败。宏只生成既有 `Transform::Rotate`/`Transform::Skew` 与 `TransformFunction::Rotate`/`TransformFunction::Skew` 的 `f32` 度字面量，不生成单位枚举、字符串或运行期解析代码。等价值源码写法展开为相同公开值，单位身份明确不保留。
- 保持既有语义与数值安全：`rotate` 的宏结果与程序化路径继续通过既有 `(-180, 180]` 角度归一和特殊角规则；`skew`、`skewX`、`skewY` 继续使用既有 `normalize_transform_skew_degrees` 有限钳制、非有限回退及负零归一，不擅自改为周期存储或改写 `Affine2D::skew_degrees` 的三角计算契约。`skewX(a)` 与 `skew(a, 0)`、`skewY(b)` 与 `skew(0, b)` 等价关系、`TransformList` 1 至 8 项容量与顺序均不变。
- 复用既有布局与渲染语义：单位换算仅改变编译期生成的度值，不改变正常流、flex、尺寸、定位、滚动、粘性、包含块、`source_path`、布局修订、单次原点、列表组合顺序、祖先传播、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、可见性、局部圆角/描边 SDF、逆仿射命中或 CPU/GPU 显示契约。
- 实现阶段复查并迁移实际冲突夹具：`style_transform_rotate_rad.rs`、`style_transform_rotate_turn.rs`、`style_transform_skew_rad.rs`、`style_transform_skew_turn.rs`、`style_transform_skew_grad.rs` 及 `style_transform_skew_axis_units.rs` 中当前被作为非法样例的合法角度单位需迁出失败断言或转为通过并同步 `.stderr`。`skewX(10)`、`skewX(10DEG)`、`skewX(10 deg)`、`skewY(10%)`、`skewY(calc(10deg))`、其他非法语法及 `scale`/缩放轴函数角度单位必须继续失败；仅记录实际复查和修改的夹具，不虚构迁移。
- 实现并验证后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.25`，准确记录四单位语法、编译期 `f64` 到 `f32` 换算、公开度模型不变与源码身份取舍、归一顺序、非目标、成熟库评估、实际夹具迁移和真实验证结果。

## Capabilities

### New Capabilities

- `layout-transform-angle-units-foundation`: 定义版本 `1.25` 的受限编译期角度单位语法、`deg`/`rad`/`grad`/`turn` 换算、公开 `f32` 度模型兼容、旋转与切变各自归一语义、几何/命中/CPU+GPU 不回归、夹具迁移和验证边界。

### Modified Capabilities

- `compile-time-language`: 更新 `style!` 的角度单位编译期解析、`f32` 度值展开与拒绝矩阵，保持 `view!`/`script!` 透明传递和无运行期 CSS/几何解析；更新 `1.25` 诊断矩阵、受影响 UI 夹具迁移及文档证据。
- `layout-transform-rotate-affine`: 更新 `rotate` 的编译期角度单位输入边界与数值换算说明，保持公开 `Transform::Rotate { degrees: f32 }`、既有 `(-180, 180]` 归一、原点、列表、裁剪、命中及双后端契约，并记录 `1.25` 兼容与回归证据。
- `layout-transform-skew-foundation`: 更新 `skew` 及单轴别名的编译期角度单位输入边界，保持 `Skew` 公开 `f32` 度字段、既有 `skew_degrees` 语义、单次原点、列表、精确几何、裁剪/命中与 CPU/GPU 显示契约。
- `layout-transform-skew-axis-foundation`: 更新 `skewX`/`skewY` 的编译期角度单位语法与 `skew(a, 0)`/`skew(0, b)` 等价关系，保持未指定轴为 `0.0`、既有归一、奇异安全、元数据和双后端一致性。

## Impact

- `rgui-macros`: 在 `rgui-macros/src/css.rs` 复用或整理严格角度参数解析与单位换算，供 `rotate`、`skew`、`skewX`、`skewY` 共用；继续只展开现有变换变体，不处理其他函数单位或运行期字符串。
- `rgui-lang`: 公开 `Transform::Rotate`、`Transform::Skew`、`TransformFunction`、`TransformList` 与 `rgui-lang/src/style.rs` 的数值归一函数保持字段与类型不变；`rgui-lang/src/layout.rs` 的仿射、几何、裁剪、显示与命中路径不新增单位类型或运行期分支，仅补充或调整等价、极端值、负零、奇异与回归测试。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增公开类型、依赖、字段、后端分支或 shader 布局；继续消费同一最终 `Affine2D`、精确 `Clip` 与显示列表，并补充角度单位等价的 CPU/GPU 回归。
- 测试与夹具: 新增 compile-pass/compile-fail、编译期精确换算、负零、极端有限/溢出、混合单位列表、单轴别名、行为等价、原点/祖先、奇异、精确几何/裁剪/命中与双后端测试；迁移确认变为合法的角度单位 UI 夹具及对应 `.stderr`，保留其余拒绝矩阵。
- 文档与验证: 实现成功后更新语言、布局几何、架构、框架蓝图与验证文档至 `1.25`，记录成熟库评估、实际迁移夹具、命令输出与剩余非目标。

## Non-Goals

- 不接受无单位角度、`%`、`px`/`em`/`rem`/`pt` 等其他单位、单位空白分隔、错误大小写或科学计数法；不改变 `scale`/缩放轴函数、`translate`、`matrix` 或 `transform-origin` 的单位规则。
- 不新增 `Angle`/`AngleUnit` 枚举、度/弧度公开字段、字符串载荷或保留 `1rad` 与等价值度数的源码身份，不改变公开 `Transform::Rotate`/`Transform::Skew` 与 `TransformFunction` 的 `f32` 字段。
- 不支持 `calc()`、CSS 变量、表达式、非有限字面量、函数名/单位大小写变体或运行期 CSS/几何字符串解析；不新增三维变换、透视、`matrix3d`、`clip-path`、动画/过渡、grid、文本测量或增量布局。
- 不改变 `rotate` 的 `(-180, 180]` 归一、`skew_degrees` 的周期三角契约、`skew` 存储角既有钳制、正常流、flex、滚动、粘性、定位、包含块求解、GPU 协议；不引入新依赖、`unsafe`、JIT 或 tracing GC。
