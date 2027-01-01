# Change: 为受限编译期 transform-origin 增加自身边框盒百分比坐标

## Why

版本 `1.22` 已完成受限静态二维变换与自身 `border_box` 百分比平移，但 `transform-origin` 仍以 `rgui_graphics_core::Point` 的像素坐标公开，并在编译期拒绝 `10%` 等百分比坐标。真实界面常需让缩放、旋转、切变或矩阵围绕元素自身宽度、高度或边角进行，例如 `transform-origin: 0% 50%`、`transform-origin: 100% 100%` 与像素坐标混合使用。

当前编译失败夹具 `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs` 以 `transform-origin: 10% 20px` 断言失败；本轮推进版本 `1.23` 后该输入将合法，必须同步迁移。实现将在保持无运行期 CSS/几何解析器、无新依赖、无 `unsafe` 与布局求解写回不变的约束下，为编译期 `transform-origin` 增加受限百分比支持，并统一按元素自身最终本地 `border_box` 解析。

## What Changes

- 扩展 `style!` 编译期 `transform-origin` 语法：恰好两个 ASCII 空白分隔坐标，每个轴独立接受无单位像素、紧邻小写 `px` 的像素或紧邻 `%` 的百分比，允许 `10% 20px` 等混合形式。数字沿用严格有限十进制规则，可选单个 `+`/`-`、ASCII 数字、至多一个小数点且至少一位数字；数值与单位必须紧邻，负零归正零。保留现有参数数量与坐标诊断语境，继续拒绝 `center`、单值、三值、`calc()`、指数、非有限字面量、其他单位、错误大小写和非法空白，不引入运行期解析器。
- 在 `rgui_lang` 新增公开 `TransformOrigin { pub x: Length, pub y: Length }` 并重导出；将 `Style.transform_origin` 从 `Option<Point>` 迁移为 `Option<TransformOrigin>`。该字段类型变化是公开源码兼容性变化，必须机械迁移仓内全部构造、模式匹配、宏展开、测试与示例，同时保持 `Style` 派生、独立级联和最后声明覆盖行为。`Point` 继续作为几何像素类型，`LayoutNode.transform_origin` 继续为解析后的本地像素 `Point`，不新增专用百分比坐标枚举或重复类型。
- 锁定归一与解析规则：`TransformOrigin` 的 `Length::Px` 与 `Length::Percent` 载荷均执行 signed 归一：非有限值归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，并保留 `Px`/`Percent` 身份。百分比在元素最终本地 `border_box` 确定后解析：x 使用 `border_box.width`、y 使用 `border_box.height`，以 `f64` 计算 `base * percent / 100.0` 后钳制到既有范围、非有限归零、负零归正零；基准包含元素自身 border 与 padding，不使用 `content_box`、祖先尺寸、包含块、滚动偏移或其他 transform 中间盒。允许负百分比和超出边框盒的原点。
- 锁定显式原点与缺省中心：`None` 继续解析为本地 `border_box` 中心；显式 `50% 50%` 与缺省中心数值等价但保留 `Some` 身份，`0px 0%`、`0% 0%` 等显式零同样保留 `Some`。`transform-origin` 单独声明仍不建立有效 transform、`transform_list`、层叠上下文或包含块候选，`has_transform` 继续仅取决于 `Style.transform.is_some()`。
- 保持变换组合与后端几何契约：原点只解析一次；单个 `Transform::Translate` 继续使用不依赖原点的直接平移路径；单个 `Scale`/`Rotate`/`Skew`/`Matrix` 与完整列表继续计算 `T(origin) ∘ M ∘ T(-origin)`，列表顺序、祖先 `parent ∘ own`、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF 与 CPU/GPU 显示列表契约均不改变，不新增后端字段、分支或 shader 布局。
- 复查并迁移冲突夹具：`rgui-lang/tests/ui/fail/style_transform_origin_percent.rs` 的 `transform-origin: 10% 20px` 在 `1.23` 起合法，必须迁移或移除并同步处理对应 `.stderr`；`style_transform_origin_property.rs`（`center`）、`style_transform_origin_single_value.rs`、`style_transform_origin_three_values.rs`、`style_transform_origin_exponent.rs`、`style_transform_origin_expression.rs` 与 `style_transform_origin_unit.rs` 必须继续失败。compile-pass 夹具中使用 `Point` 断言或构造 `Style.transform_origin` 的样例必须迁移到公开 `TransformOrigin`/`Length` 模型。
- 实现并验证后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.23`，准确记录语法、公开模型迁移、最终 `border_box` 基准、归一与 `f64` 解析、显式零/缺省中心、单次原点与列表/祖先、精确几何/命中/双后端、夹具迁移、成熟库评估与真实命令结果。

## Capabilities

### New Capabilities

- `layout-transform-origin-percentage-foundation`: 定义版本 `1.23` 的受限编译期百分比 `transform-origin` 语法、公开 `TransformOrigin { x: Length, y: Length }` 模型、signed 归一、按自身最终本地 `border_box` 的延迟解析、显式零与缺省中心、单次原点/列表/祖先组合、精确几何/命中/CPU+GPU、夹具迁移和回归边界。

### Modified Capabilities

- `compile-time-language`: 更新 `style!` 的 `transform-origin` 编译期单位与拒绝矩阵、公开 `TransformOrigin` 的宏展开、`view!`/`script!` 透明传递、受影响 UI 夹具迁移及 `1.23` 文档证据。
- `layout-transform-scale-origin`: 更新原点公开模型、百分比语法与最终边框盒解析、显式零身份、单次原点传播、数值安全、精确几何/双后端及 `1.23` 回归边界，同时保持缩放/矩阵/列表既有语义。

## Impact

- `rgui-macros`: 扩展 `rgui-macros/src/css.rs` 的 `parse_transform_origin`/坐标解析以复用 `LengthSpec::{Px, Percent}`，将 `TransformOriginSpec` 展开为 `rgui_lang::TransformOrigin` 与 `Length::Px`/`Length::Percent` 字面量；保留最后声明覆盖、严格参数数量诊断与禁止运行期解析，不改动其他 transform 函数语法。
- `rgui-lang`: 在 `rgui-lang/src/style.rs` 新增并重导出 `TransformOrigin`，迁移 `Style.transform_origin` 字段类型；在 `rgui-lang/src/layout.rs` 对两轴执行 signed 归一，并在最终本地 `border_box` 已知后将原点解析为 `LayoutNode.transform_origin: Point`；保持 `own_visual_affine`、列表、祖先传播、精确裁剪、命中与显示契约，只机械迁移仓内构造与测试。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增公开几何类型、依赖、GPU uniform/storage 字段、后端分支或 shader 布局；继续消费同一最终 `Affine2D`、精确 `Clip` 与显示列表，并补充百分比原点与 CPU/GPU 回归。
- 测试与夹具: 新增编译通过/失败、公开 `TransformOrigin`、级联/显式零、signed 归一、最终 `border_box`（含 border/padding）、负百分比/越界原点、单 Translate、Scale/Rotate/Skew/Matrix/列表单次原点、祖先传播、精确几何/裁剪/命中与双后端测试；迁移 `style_transform_origin_percent.rs` 及对应 `.stderr`，机械迁移仓内 `Style.transform_origin` 的 `Point` 构造与 compile-pass 断言，保持其余原点拒绝夹具继续失败。
- 文档与验证: 实现成功后更新语言、布局几何、架构、框架蓝图与验证文档至 `1.23`，记录成熟库评估、实际迁移夹具、命令输出与剩余非目标。

## Non-Goals

- 不支持 `center`/`top`/`left` 等关键字或单值/三值简写。
- 不支持 `calc()`、其他 CSS 单位（如 `em`/`rem`/`pt`/`vw`）、表达式、科学计数法指数、非有限字面量或运行期 CSS/几何字符串解析。
- 不支持三维变换、透视、`matrix3d`、`clip-path`、动画/过渡、grid、文本测量或增量布局。
- 不改变正常流、flex、滚动、粘性、定位、包含块求解或 GPU 协议，不引入新依赖、`unsafe`、JIT 或 tracing GC。
