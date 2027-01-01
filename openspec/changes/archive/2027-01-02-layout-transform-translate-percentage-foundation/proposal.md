# Change: 为受限编译期 translate 增加自身边框盒百分比平移

## Why

版本 `1.21` 已支持受限静态二维 `translate(...)`、`translateX(...)`、`translateY(...)`、`scale(...)`、`rotate(...)`、`skew(...)`、`skewX(...)`/`skewY(...)`、`matrix(...)`、1 至 8 项有序 `transform` 列表、单一 `transform-origin`、精确凸裁剪、逆仿射命中与 CPU/GPU 局部空间 SDF，但平移坐标仍只接受像素值，`translate(10%, 20%)`、`translateX(50%)`、`translateY(-25%)` 均在编译期被拒绝。

真实界面经常需要让元素按自身尺寸的百分比做视觉位移，例如按自身宽度居中、按自身高度上移或与像素偏移混合。本轮推进版本 `1.22`：在保持无运行期 CSS/几何解析器、无新依赖、无 `unsafe` 与布局求解写回不变的约束下，让编译期 `translate(...)`、`translateX(...)`、`translateY(...)` 接受像素与百分比坐标，并统一按元素自身最终本地 `border_box` 解析百分比。

## What Changes

- 扩展 `style!` 编译期 `transform` 语法：`translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)` 的坐标除既有可选 `px`/无单位像素值外，接受紧邻 ASCII `%` 的有限十进制百分比；每个坐标槽位可独立为 `px` 或 `%`，并可混合使用。函数名大小写、紧邻 `(`、参数数量、逗号规则、ASCII 空白分隔列表、1 至 8 项容量、重复声明整体替换及禁止运行期解析的边界保持不变。
- 复用 `rgui_lang::Length::{Px, Percent}`，将公开模型 `Transform::Translate { x, y }` 与 `TransformFunction::Translate { x, y }` 的坐标类型由 `f32` 迁移为 `Length`，从而在构造、规范化、列表与布局前保留 `Px`/`Percent` 身份。该字段类型变化是公开源码兼容性变化，必须机械迁移仓内构造器、模式匹配、宏展开与测试；不新增 `TranslatePercent` 等枚举变体，不新建重复坐标类型。
- 锁定百分比基准：每个百分比平移分量只按该元素自身最终本地 `border_box` 的对应尺寸解析。`translate(x%, y%)` 的 x 使用 `border_box.width`、y 使用 `border_box.height`；`translateX(p%)` 只使用宽度且 y 为零；`translateY(p%)` 只使用高度且 x 为零。基准包含元素自身的 border 与 padding，不是 `content_box`、祖先尺寸或包含块尺寸，也不受其他 transform 函数、原点、祖先仿射或滚动偏移影响。
- 锁定解析与数值规则：平移坐标的 `Px` 与 `Percent` 载荷均使用 signed 归一：非有限值归 `0.0`、有限值钳制到 `f32::MAX / 4.0`、负零归正零，并保留 `Px`/`Percent` 身份；百分比在最终布局尺寸确定后使用 `f64` 公式 `base * percent / 100.0` 解析，再按既有平移范围钳制、非有限归零、负零归正零。不得用非负布局长度规则处理负百分比，也不得在 `TransformList::new` 阶段把百分比折叠为像素。
- 保持列表、原点与布局隔离：列表中每个平移函数在原始位置使用同一个元素本地最终 `border_box` 解析百分比；严格保持 `F1 ∘ F2 ∘ ... ∘ Fn`（最右函数先作用）、单个 `Translate` 的直接平移等价路径、单 `Scale` 与完整列表的单次 `T(origin) ∘ M ∘ T(-origin)`，以及后代 `local_to_final = parent ∘ own`。百分比平移不得写回正常流、flex、尺寸、定位、滚动、粘性或包含块求解，也不得改变 `source_path`。
- 锁定元数据与显式零身份：`LayoutNode.transform_list` 保存规范化后的 `TransformList`，其中平移项继续保留 `Length::Px`/`Length::Percent` 身份与原顺序，不因几何解析而丢失。`LayoutNode.translate: Point` 仅对单个 `Transform::Translate` 投影解析后的像素值（`Px` 直接投影，`Percent` 按最终本地 `border_box` 解析后投影）；单元素列表、多函数列表及其他函数继续使用既有默认投影。`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)`、`translate(0%, 10px)` 等显式零或混合项仍保持 `Some` 与有效 transform 身份。
- 保持几何、命中与双后端契约：非奇异百分比平移复用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、可见性、显示列表、局部圆角/描边 SDF 与 `stacking_order` 逆序精确裁剪 → 逆仿射 → 本地边框盒命中；CPU/GPU 与无窗口交互继续消费同一最终 `Affine2D` 真值，不新增后端字段、分支或 shader 布局。
- 锁定编译期拒绝矩阵：`scale`/`scaleX`/`scaleY` 仍拒绝百分比；`rotate`/`skew`/`skewX`/`skewY`/`matrix` 仍拒绝百分比；`calc()`、其他单位、表达式、科学计数法指数、非有限字面量、空/额外/尾随/双逗号参数、畸形括号、错误大小写、函数名与 `(` 间空白、无空白相邻函数、逗号分隔函数与第 9 项继续编译失败，且不生成降级样式、部分 AST 或运行期回退。
- 复查并迁移被新合法语法影响的 UI 夹具：`rgui-lang/tests/ui/fail/style_transform_percent.rs` 的 `translate(10%, 20%)` 在 `1.22` 起合法，必须迁移或拆分并同步移除/更新对应 `.stderr`；`rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs` 中的 `translateX(10%)` 也变为合法，必须从失败夹具中移除或拆分并同步 `.stderr`，同时保留其中 `translateY(10em)`、`scaleX(2px)`、`scaleY(50%)` 等仍非法输入的失败断言。`style_transform_scale_percent.rs`、`style_transform_rotate_percent.rs`、`style_transform_skew_percent.rs` 与 `style_transform_matrix_percent.rs` 必须继续失败。实现前必须再次复查实际夹具，不得虚构迁移记录。
- 实现并验证后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.22`，准确记录语法、公开 `Length` 字段迁移、自身 `border_box` 基准、解析时机、列表/原点/祖先、元数据投影、显式零、数值安全、精确几何/命中/CPU+GPU、夹具迁移、成熟库评估与真实命令结果。

## Capabilities

### New Capabilities

- `layout-transform-translate-percentage-foundation`: 定义版本 `1.22` 的编译期百分比 `translate`/`translateX`/`translateY` 语法、公开 `Length` 平移坐标模型、signed 归一、按自身最终本地 `border_box` 的延迟解析、列表/原点/祖先传播、元数据投影与显式零身份、精确几何/裁剪/命中/CPU+GPU、夹具迁移和回归边界。

### Modified Capabilities

- `compile-time-language`: 扩展 `style!` 的 `translate`/`translateX`/`translateY` 编译期单位语法，更新 `view!`/`script!` 对 `Length` 平移模型的透明传递与脚本驱动、拒绝矩阵、受影响 UI 夹具迁移及 `1.22` 文档证据。
- `layout-transform-translate`: 更新平移公开模型、编译期百分比语法、等价关系、最终边框盒解析、布局隔离、数值安全、元数据投影、精确几何与 `1.22` 回归边界。
- `layout-transform-axis-functions-foundation`: 更新 `translateX`/`translateY` 的百分比与混合坐标规则、单轴等价关系、列表/原点/祖先传播、元数据投影、数值解析和 `1.22` 回归矩阵，同时保持 `scaleX`/`scaleY` 拒绝百分比。
- `layout-transform-list-foundation`: 更新含百分比平移项的 `TransformList` 公开模型、容量与归一、列表语法、组合顺序与单一原点、元数据保留、精确几何/奇异边界、夹具迁移与 `1.22` 回归证据。

## Impact

- `rgui-macros`: 扩展 `rgui-macros/src/css.rs` 的平移坐标解析，将 `TransformSpec::Translate` 的坐标改为 `LengthSpec`/`Length` 语义，复用 `LengthSpec::{Px, Percent}` 与 `parse_transform_axis_argument` 的单参数严格诊断；单参数 `translate`/`translateX`/`translateY` 未指定轴生成像素零，保留 `Px`/`Percent` 与显式零；`scale`、旋转、切变与矩阵继续使用无单位/角度规则并拒绝百分比；不引入运行期解析器。
- `rgui-lang`: 公开 `Transform::Translate` 与 `TransformFunction::Translate` 的字段类型从 `f32` 迁移为 `Length`；更新 `EMPTY_TRANSFORM_FUNCTION`、`TransformList::new` 的 signed 归一、`rgui-lang/src/layout.rs` 的最终 `border_box` 百分比解析、仿射组合、旧 `translate` 字段投影、测试与文档示例。`LayoutNode.transform_list` 保留 `Length` 身份，布局求解与 `Clip` 不受写回影响。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增公开几何类型、依赖、GPU uniform/storage 字段、后端分支或 shader 布局；继续消费同一最终 `Affine2D`、精确 `Clip` 与显示列表，并补充百分比平移及 CPU/GPU 回归。
- 测试与夹具: 新增编译通过/失败、公开 `Length` 字段、负百分比与混合坐标、最终 `border_box`（含 border/padding）基准、列表顺序/原点/祖先、元数据/显式零、极端值、精确几何/命中与双后端测试；迁移 `style_transform_percent.rs` 与 `style_transform_axis_functions_units.rs` 中因新合法语法失效的断言及对应 `.stderr`，保持其他百分比拒绝夹具继续失败。
- 文档与验证: 实现成功后更新语言、布局几何、架构、框架蓝图与验证文档至 `1.22`，记录成熟库评估、实际迁移夹具、命令输出与剩余非目标。

## Non-Goals

- 不支持 `scale`/`scaleX`/`scaleY`、`rotate`、`skew`/`skewX`/`skewY`、`matrix` 的百分比参数。
- 不支持 `calc()`、其他 CSS 单位（如 `em`/`rem`/`pt`/`vw`）、表达式、科学计数法指数、非有限字面量、隐式单位转换或运行期 CSS/几何字符串解析。
- 不支持三维变换、透视、`matrix3d`、`clip-path`、动画/过渡、grid、文本测量或增量布局。
- 不改变正常流、flex、滚动、粘性、定位、包含块尺寸或 GPU 协议，不引入新依赖、`unsafe`、JIT 或 tracing GC。
