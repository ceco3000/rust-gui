# Design

## Context

版本 `1.22` 的受限静态二维变换已覆盖 `translate`、`translateX`/`translateY` 的 `Length::{Px, Percent}` 坐标、`scale`、`rotate`、`skew`、`matrix` 与 1 至 8 项有序列表。当前 `Style.transform_origin: Option<Point>` 与宏内部 `TransformOriginSpec { x: f32, y: f32 }` 只保留有限像素，无法在源码或布局前表达百分比原点。

`rgui_lang` 已公开 `Length::{Px(f32), Percent(f32)}`，`rgui-macros` 已有内部 `LengthSpec::{Px, Percent}` 与严格十进制解析规则。布局阶段在 `append_node` 已知节点最终本地 `border_box` 与规范化样式，随后构造 `LayoutNode.transform_origin: Point` 并计算最终 `Affine2D`。因此本能力将原点单位身份保留到最终本地边框盒确定后解析，同时不改变正常流、布局求解、列表顺序、裁剪、显示或命中算法。

## Goals / Non-Goals

**Goals:**

- 在编译期严格接受 `transform-origin` 的像素、百分比及按轴混合两坐标语法，并拒绝其余关键字、单位、数值与语法。
- 新增公开 `TransformOrigin { pub x: Length, pub y: Length }` 并迁移 `Style.transform_origin`；保持 `LayoutNode.transform_origin: Point` 为解析后的本地像素值。
- 两轴载荷执行一致 signed 归一；百分比在自身最终本地 `border_box` 确定后按宽/高以 `f64` 解析并安全钳制。
- 保持缺省中心、显式 `50% 50%`、显式零、仅原点不建立 transform 身份、单 Translate 直接路径、单次原点、列表/祖先传播、精确几何/裁剪/命中及 CPU/GPU 一致性。
- 无新依赖、无运行期 CSS/几何解析器、无 `unsafe`、无 GPU 新字段或分支；准确迁移受影响的旧 UI 夹具并更新 `1.23` 文档。

**Non-Goals:**

- 不支持 `center` 等关键字、单值简写、`calc()`、其他单位、表达式、指数、非有限字面量、单位转换、三维/透视、`matrix3d`、`clip-path`、动画、grid、文本测量或增量布局。
- 不改写正常流、flex、尺寸、定位、滚动、粘性、包含块求解或显示列表/GPU 协议。

## Decisions

### 1. 新增 `TransformOrigin` 并迁移 `Style` 字段

公开模型采用：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformOrigin {
    pub x: Length,
    pub y: Length,
}

pub struct Style {
    pub transform_origin: Option<TransformOrigin>,
    // 其余字段保持不变
}
```

`Length::Px(f32)` 表示本地像素，`Length::Percent(f32)` 表示相对元素自身最终本地 `border_box` 对应轴的百分比。`TransformOrigin` 从 `rgui_lang` 重导出，字段公开，不另建 `OriginCoordinate` 等重复类型；`Point` 继续作为解析后的几何像素类型，`LayoutNode.transform_origin` 保持 `Point`。

这是公开字段类型变化：仓内所有 `Style { transform_origin: Some(Point::new(...)) }`、`Style.transform_origin` 断言、宏展开与 compile-pass 样例必须机械迁移为 `TransformOrigin { x: Length::Px(...), y: Length::Px(...) }`；`Style::apply_over` 继续使用 `other.transform_origin.or(self.transform_origin)`，保持独立级联、最后声明整体替换与 `Debug + Clone + PartialEq` 派生。

替代方案评估：

| 方案 | 结论 | 原因 |
|---|---|---|
| 将 `Point` 改为 `Length` 坐标 | 拒绝 | 破坏通用几何像素类型，扩大 graphics-core 与所有 `Point` 使用面的语义变化。 |
| 新增 `TransformOriginPercent` 或专用轴枚举 | 拒绝 | 与既有 `Length::{Px, Percent}` 重复，增加转换、穷尽匹配与列表/样式模型分叉。 |
| 复用 `Length` 新增 `TransformOrigin` | 采用 | 单位身份、归一、测试与解析均复用现有模型；源码迁移由编译器穷尽检查，公开 API 最小。 |

### 2. 编译期严格解析与拒绝矩阵

`rgui-macros` 将 `TransformOriginSpec` 的两个坐标字段改为 `LengthSpec`，复用/整理坐标解析逻辑：

- `transform-origin` 值按 ASCII 空白分隔，必须恰好两个参数；参数数量错误保留 `非法 transform-origin 参数 '{value}'`。
- 每个轴独立去外围 ASCII 空白后，接受可选单个 `+`/`-`、ASCII 数字、至多一个小数点且至少一位数字的有限十进制；无单位或紧邻小写 `px` 映射 `LengthSpec::Px`，紧邻 `%` 映射 `LengthSpec::Percent`。
- 两轴可混合单位：`10% 20px`、`-12.5% +4px`、`0% 0` 均合法；解析结果负零归正零并保留 `Px`/`Percent` 身份。
- 任一坐标不合法时保留 `非法 transform-origin 坐标 '{full_value}'`，不生成部分样式或降级值。
- 明确拒绝 `center` 等关键字、空值、单值、三值及以上、`calc()`/表达式、指数、`NaN`/无穷、`em`/`rem`/`pt`/`vw`、`PX`/`Px`/`%%`、数字与单位间空白、单位前导空白、缺失第二坐标及畸形标点。其他 `transform` 函数的参数规则保持不变。

宏展开将原点映射为 `rgui_lang::TransformOrigin { x: rgui_lang::Length::Px(...) | Percent(...), y: ... }`，不生成运行期字符串解析。

### 3. signed 归一与保留单位身份

在 `rgui-lang/src/layout.rs` 对 `TransformOrigin` 两轴执行统一纯函数归一：

- 非有限载荷归 `0.0`；
- 有限载荷钳制到 `±(f32::MAX / 4.0)`；
- 负零归 `+0.0`；
- 始终保留 `Length::Px` 或 `Length::Percent` 身份，不在样式归一或列表阶段折算为像素。

`NormalizedStyle.transform_origin` 使用规范化后的 `Option<TransformOrigin>`，最终 `LayoutNode.transform_origin` 才保存解析后的 `Point`。宏输入只接受有限 `f32` 字面量；程序化 `Style` 可注入非有限或极端载荷，布局归一提供一致的有限输出且不 panic。

### 4. 最终本地 `border_box` 延迟解析

原点的百分比解析只在 `append_node` 获得元素最终本地 `border_box` 之后发生：

- x 轴使用 `border_box.width`，y 轴使用 `border_box.height`；
- 基准包含元素自身 border 与 padding，不是 `content_box`、祖先尺寸、包含块尺寸、滚动偏移或其他 transform 函数产生的中间盒；
- `Px(v)` 使用 signed 归一结果；`Percent(p)` 使用 `f64` 计算 `f64::from(normalize_length(base)) * f64::from(normalized_p) / 100.0`，再钳制到 `±(f32::MAX / 4.0)`、非有限归 `0.0`、负零归 `+0.0`；
- 允许负百分比和超出边框盒的原点；零宽/零高时对应百分比解析为 `0.0`；
- `None` 继续解析为 `(border_box.width / 2.0, border_box.height / 2.0)`；显式 `50% 50%` 与缺省中心数值等价但保留 `Style.transform_origin = Some(...)`；`0px 0%`、`0% 0%` 保持显式零身份。

解析使用同一套纯函数和有限性规则，重复布局得到逐项一致的有限结果。

### 5. 单次原点、单 Translate 直接路径与布局隔离

`own_visual_affine` 消费已解析的本地像素 `origin: Point` 一次：

- 无 `transform` 返回单位矩阵；仅声明 `transform-origin` 不建立 `has_transform`、`transform_list`、层叠上下文或包含块候选；
- 单个 `Transform::Translate` 继续走直接平移等价路径，数学结果不受原点影响；
- 单个 `Scale`、`Rotate`、`Skew`、`Matrix` 与所有 `Transform::List` 继续计算 `T(origin) ∘ M ∘ T(-origin)`，其中 `M = F1 ∘ F2 ∘ ... ∘ Fn`，原点不重复应用、不进入列表项重排；
- 百分比平移项与百分比原点都使用同一最终本地 `border_box`，但二者独立解析；后代传播继续严格为 `parent ∘ own`；
- 原点变化不写回正常流、flex、尺寸、定位、滚动范围/偏移、粘性、包含块尺寸或 `source_path`，只影响最终视觉仿射及派生的精确几何、裁剪、显示与命中。

### 6. 精确几何、命中与 CPU/GPU 后端契约

百分比原点不新增另一套几何算法。解析后的 `LayoutNode.transform_origin` 进入既有最终 `Affine2D`，随后继续使用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、显示列表、局部圆角/描边逆仿射 SDF 与 `stacking_order` 逆序“精确裁剪 → 逆仿射 → 本地边框盒”命中。非奇异与奇异/不可逆的判定、容差和 `GpuUnavailable` 语义保持不变。

CPU/graphics-gpu/无窗口交互继续消费同一显示列表与最终几何；不新增 GPU uniform/storage 字段、上传格式、shader 分支或后端专用原点字段。

### 7. 夹具迁移策略

实现阶段先复查 `rgui-lang/tests/ui/` 的实际夹具，按 `1.23` 新合法语法处理已确认冲突：

- `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs` 当前以 `transform-origin: 10% 20px` 断言失败；`1.23` 后该输入合法，必须移除、拆分或转换为 compile-pass，并同步移除/更新对应 `.stderr`。
- `style_transform_origin_property.rs`（`center`）、`style_transform_origin_single_value.rs`、`style_transform_origin_three_values.rs`、`style_transform_origin_exponent.rs`、`style_transform_origin_expression.rs` 与 `style_transform_origin_unit.rs` 不得迁移为合法，必须继续处于 compile-fail 矩阵并保持诊断语境。
- `style_transform_scale_valid.rs`、`style_transform_rotate_valid.rs`、`style_transform_skew_valid.rs` 等 compile-pass 夹具以及 `style_scale_origin.rs` 和布局测试中的 `Some(Point::new(...))` 必须机械迁移到 `TransformOrigin`/`Length` 模型。

任务与最终报告只记录实际复查和实际修改的夹具，不虚构迁移；新增 compile-pass/fail 用例覆盖合法混合单位、显式零、负百分比、错误数量/单位/数值/表达式与完整拒绝矩阵。

### 8. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 覆盖完整 CSS 变换与打包流程，超出受限原点子集并扩大构建/依赖面，不能替代过程宏内强类型展开 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 不是 CSS 原点百分比解析器，通用类型不能替代项目现有 `Affine2D` 的有限钳制、奇异与凸几何契约 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，曲线/路径库使用广 | 本轮只扩展现有 `Length`、原点字段与 `f64` 比例解析，完全复用既有仿射/裁剪路径，引入只会扩大依赖和 API 面 | 不引入 |

项目已有 `Length::{Px, Percent}`、严格十进制过程宏解析、`Affine2D`、精确凸裁剪与双后端显示契约。本轮扩展局限于一个二元 `Length` 结构、两个坐标后缀分支与最终边框盒纯解析器，无可用成熟库能在不违反“无运行期解析器、不新增重复模型、无新依赖”的前提下减少复杂度，因此选择在项目内自研，并保持 `unsafe_code = "deny"` 与依赖审计不变。

## Risks / Trade-offs

- [`Style.transform_origin` 字段类型迁移造成源码与模式匹配破坏] -> 在 `proposal.md`、`design.md` 与 `1.23` 文档明示迁移，编译器强制更新仓内全部 `Point` 构造与断言，测试锁定 `TransformOrigin`/`Length` 模型。
- [百分比在宏展开或样式归一阶段被过早折叠为像素，导致基准错误或显式身份丢失] -> 样式与规范化阶段只 signed 归一并保留 `Px`/`Percent`；百分比只在最终本地 `border_box` 确定后由布局纯函数解析；`Style.transform_origin` 显式值保持 `Some`。
- [误用 `content_box`、祖先尺寸或包含块尺寸作为百分比基准] -> 统一从同一节点最终本地 `border_box` 宽/高解析，新增 border/padding、零尺寸、祖先缩放/旋转与越界原点测试。
- [非有限或极端百分比产生 `NaN`、无穷、负零或 panic] -> 两轴载荷 signed 归一，解析使用 `f64` 后钳制，非有限归零、负零归正零；覆盖程序化极端值、负百分比与重复布局确定性。
- [原点被重复应用，或错误影响单 Translate/only-origin/列表顺序] -> 保持既有 `own_visual_affine` 分支和单次 `T(origin) ∘ M ∘ T(-origin)`；以单函数、混合列表、祖先传播和仅原点测试锁定。
- [旧 UI 夹具仍断言新合法百分比为失败，或误改仍应失败的关键字/单位] -> 规格与任务明确只迁移复查确认的 `style_transform_origin_percent.rs` 及对应 `.stderr`，保持其余 `style_transform_origin_*` 夹具继续失败。
- [宏与程序化入口出现两套归一/解析规则] -> 程序化路径统一经布局归一与解析纯函数；编译期只承担语法和字面量有限性检查，并以交叉测试锁定结果。
