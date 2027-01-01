# Design

## Context

版本 `1.21` 的受限静态二维变换已覆盖 `translate`、`translateX`/`translateY`、`scale`、`rotate`、`skew`/`skewX`/`skewY`、`matrix` 与 1 至 8 项有序列表。当前 `Transform::Translate { x, y }`、`TransformFunction::Translate { x, y }` 与宏内部 `TransformSpec::Translate` 均以 `f32` 像素表示平移，导致 `style!` 无法保留或表达百分比坐标。

`rgui_lang` 已公开 `Length::{Px(f32), Percent(f32)}`，`rgui-macros` 也有内部 `LengthSpec::{Px(f32), Percent(f32)}`。布局阶段在 `append_node` 已知节点最终本地 `border_box`、`transform_origin` 与规范化样式，随后统一构造精确多边形、裁剪、显示与命中所需的最终 `Affine2D`。因此本能力把单位身份保留到布局阶段，在最终本地边框盒确定后解析百分比平移，同时不改变布局求解、列表组合、原点、裁剪或双后端协议。

## Goals / Non-Goals

**Goals:**

- 在编译期严格接受 `translate`、`translateX`、`translateY` 的 `px`/百分比及混合坐标，并拒绝其余函数的百分比与所有非法数值/语法。
- 复用既有 `Length`，将 `Transform::Translate` 与 `TransformFunction::Translate` 的坐标字段迁移为 `Length`，不在 `TransformList::new` 中丢失 `Px`/`Percent` 身份。
- 将百分比解析延迟到元素自身最终本地 `border_box` 可知之后，按宽/高对应解析，使用 `f64` 中间精度并安全归一。
- 完整保持列表顺序、单个平移直接路径、单次原点、后代 `parent ∘ own`、布局隔离、元数据与显式零身份、精确凸几何/裁剪、逆仿射命中及 CPU/GPU 一致性。
- 无新依赖、无运行期 CSS/几何解析器、无 `unsafe`、无 GPU 新字段或分支；准确迁移受影响的旧 UI 夹具并更新 `1.22` 文档。

**Non-Goals:**

- 不为 `scale`/`scaleX`/`scaleY`、`rotate`、`skew`/`skewX`/`skewY`、`matrix` 增加百分比。
- 不支持 `calc()`、其他单位、表达式、指数、非有限字面量、单位转换、三维/透视、`matrix3d`、`clip-path`、动画、grid、文本测量或增量布局。
- 不改写正常流、flex、尺寸、定位、滚动、粘性、包含块求解或显示列表/GPU 协议。

## Decisions

### 1. 复用 `Length` 并迁移既有 Translate 字段类型

公开模型采用：

```rust
Transform::Translate { x: Length, y: Length }
TransformFunction::Translate { x: Length, y: Length }
```

其中 `Length::Px(f32)` 表示像素，`Length::Percent(f32)` 表示相对自身最终本地 `border_box` 对应轴的百分比。宏输入 `10px` 与既有合法无单位 `10` 映射为 `Length::Px(10.0)`，`10%` 映射为 `Length::Percent(10.0)`。

这是公开字段类型变化：仓内所有 `Transform::Translate`/`TransformFunction::Translate`/`TransformSpec::Translate` 构造、模式匹配、`EMPTY_TRANSFORM_FUNCTION`、`TransformList::new`、坐标归一、布局仿射、旧字段投影、宏展开、测试与文档示例都必须机械迁移到 `Length::Px(...)` 或 `Length::Percent(...)`。字段名与枚举变体不新增，`Debug + Clone + Copy + PartialEq` 等既有派生保持。

替代方案评估：

| 方案 | 结论 | 原因 |
|---|---|---|
| 新增 `TranslatePercent`/`TranslateAxisPercent` 等枚举变体或列表项 | 拒绝 | 同时增加单函数、列表、归一、仿射与穷尽匹配分支，产生与现有 `Translate` 重复的语义表示，容易让列表组合和原点路径分叉。 |
| 新建专用 `TranslateCoordinate { Px, Percent }` | 拒绝 | 与已有 `Length::{Px, Percent}` 完全重复，扩大公开 API 与转换面，仍需在布局阶段解析。 |
| 复用 `Length` 并迁移 `Translate` 字段 | 采用 | 单位身份、派生、测试与布局解析都复用既有模型，不增加变体或依赖；源码迁移范围明确且可由编译器穷尽检查。 |

### 2. 编译期严格解析与拒绝矩阵

`rgui-macros` 复用 `LengthSpec::{Px, Percent}`，将 `parse_translate_coordinate` 扩展为返回 `LengthSpec`：

- 数值沿用既有可选 `+`/`-`、ASCII 十进制数字与至多一个小数的有限十进制规则；
- 无单位或紧邻 `px` 映射 `LengthSpec::Px`；
- 紧邻 `%` 映射 `LengthSpec::Percent`；
- 数值与单位之间不得出现非法空白，单位大小写、指数、表达式、`calc()`、嵌套括号、逗号与超出 `f32` 有限范围的输入继续拒绝；
- 单参数 `translate(a)` 使用 `x = a, y = LengthSpec::Px(0.0)`；双参数分别解析 x/y；`translateX(a)` 使用 `x = a, y = Px(0.0)`；`translateY(b)` 使用 `x = Px(0.0), y = b`；
- `scale`/`scaleX`/`scaleY` 继续调用禁止单位的十进制解析，`rotate`/`skew`/`matrix` 保持各自角度或十进制规则，全部拒绝 `%`。

`parse_transform_axis_argument` 继续负责“恰好一个无逗号、无嵌套参数”的诊断边界，确保 `translate(10%, 20%)` 与 `translateX(10%)` 合法，而 `translate(10%,)`、`translateX(10%, 20%)`、`translateX(calc(10%))`、`translateX(10vw)`、`scaleX(50%)` 等仍编译失败。最终生成的 Rust 表达式直接构造 `Length::Px`/`Length::Percent`，不保留输入字符串，也不生成运行期解释器。

### 3. Signed 归一必须保留单位身份

`TransformList::new` 与程序化入口对每个 `Translate` 的 `Length` 载荷调用 signed 平移归一，而不是非负布局长度归一：

- 非有限载荷归 `0.0`；
- 有限载荷钳制到 `[-(f32::MAX / 4.0), +(f32::MAX / 4.0)]`；
- `-0.0` 归 `+0.0`；
- `Px(v)` 归一后仍为 `Px(v)`，`Percent(v)` 归一后仍为 `Percent(v)`，不得把 `Percent` 折算成像素，也不得把非有限百分比改为像素零。

该规则允许负平移与负百分比延用同一有符号范围，同时确保 `transform_list` 在布局前保留原始单位身份。`Percent(0.0)`、`Px(0.0)` 与显式函数项均不折叠。

### 4. 在最终本地 `border_box` 确定后解析百分比

百分比解析发生在正常布局已完成、元素最终本地 `border_box` 与 `transform_origin` 已知的视觉几何阶段，早于自身最终仿射、后代传播、裁剪多边形、显示列表与命中生成。解析器为纯函数，接收规范化 `Length`、本地 `border_box.width` 与 `border_box.height`：

- x 轴组件：`Px(v)` 直接取 `v`；`Percent(p)` 使用 `f64::from(width) * f64::from(p) / 100.0`；
- y 轴组件：`Px(v)` 直接取 `v`；`Percent(p)` 使用 `f64::from(height) * f64::from(p) / 100.0`；
- 解析结果在转换为 `f32` 前按既有平移范围钳制，非有限归 `0.0`、负零归 `+0.0`。

`border_box` 是元素自身最终本地边框盒，包含元素自身 border 与 padding；不得使用 `content_box`、父容器、滚动容器、包含块或祖先变换后尺寸。元素为零宽/零高、极窄/极高或具有非对称 border/padding 时，x/y 分别严格按对应边框盒维度计算。祖先仿射、自身其他 transform 函数、`transform-origin`、滚动偏移与重复布局不得改变该基准。

单个 `Transform::Translate` 在解析后继续走既有直接平移等价路径。完整列表中的每个 `Translate` 项都使用同一个原始本地 `border_box` 解析，再按原始位置进入既有 `F1 ∘ F2 ∘ ... ∘ Fn` 折叠；不得用前一函数变换后的中间盒子作为后一函数基准。单 `Scale`、多函数列表与程序化单元素列表继续只应用一次 `T(origin) ∘ M ∘ T(-origin)`，后代 `local_to_final = parent ∘ own`。

### 5. 元数据保留单位身份，旧像素字段只做单平移投影

`NormalizedStyle.transform`、`NodeVisualMeta.transform` 与公开 `LayoutNode.transform_list` 保留规范化后的 `TransformList`，其中 `Translate` 项仍保存 `Length::Px`/`Percent` 与显式零项；布局几何使用同一列表解析出的像素副本/临时值，不得把公开元数据改写为已解析像素列表。

`LayoutNode.translate: Point` 是既有像素投影字段：仅当原始规范化样式是单个 `Transform::Translate`（沿用 `single_transform_function` 不把 `Transform::List` 与单矩阵展开为单函数的规则）时：

- `Px(v)` 直接投影为 `v`；
- `Percent(p)` 按该节点最终本地 `border_box` 对应轴解析后投影为像素；
- 投影结果保持有限、负零归正零。

单元素 `Transform::List`、多函数列表、`Scale`/`Rotate`/`Skew`/`Matrix` 与其他旧函数继续使用既有默认字段投影。`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)`、`translate(0%, 10px)` 等均保留 `Some` 与有效 transform 身份；仅 `transform-origin` 不构成有效 transform。

### 6. 几何、裁剪、命中与双后端共享同一最终真值

解析后的 `Translate` 只改变最终仿射的平移分量，不改变线性部分。非奇异节点继续由最终 `Affine2D` 变换本地边框/内容盒生成精确 `border_polygon`/`content_polygon`、与视口和祖先裁剪做精确凸交的 `clip_polygon`、保守 AABB，以及按最终几何判断的 `visible`；`overflow-clip-margin` 先本地扩展再随最终仿射映射。

显示列表继续保留局部几何与单一最终 `Affine2D`，圆角/描边通过既有逆仿射局部 SDF 变形；`hit_test` 按 `stacking_order` 逆序先查精确裁剪，再逆仿射到本地边框盒。百分比解析不增加后端代码路径、uniform/storage 字段或 shader 分支。CPU、GPU 与无窗口交互消费同一显示列表与最终几何，既有容差与 `GpuUnavailable` 语义不变。

### 7. 夹具迁移策略

实现阶段先复查 `rgui-lang/tests/ui/`，按 `1.22` 新合法语法处理已确认冲突：

- `rgui-lang/tests/ui/fail/style_transform_percent.rs` 当前以 `transform: translate(10%, 20%);` 断言失败；`1.22` 后该输入合法，必须从失败套件移除、拆分或转换为 compile-pass，并同步移除/更新对应 `.stderr`。
- `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs` 当前包含 `transform: translateX(10%);`；`1.22` 后该行合法，必须从失败夹具移除或拆分为合法用例并同步 `.stderr`。同一夹具中的 `translateY(10em)`、`scaleX(2px)`、`scaleY(50%)`、其他非 `px`/`%` 单位与角度参数错误必须继续失败。
- `style_transform_scale_percent.rs`、`style_transform_rotate_percent.rs`、`style_transform_skew_percent.rs` 与 `style_transform_matrix_percent.rs` 不得迁移为合法，必须继续处于 compile-fail 矩阵。

任务与最终报告只记录实际复查和实际修改的夹具，不虚构迁移；新增 compile-pass/fail 用例覆盖合法百分比、混合单位与完整拒绝矩阵。

### 8. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 覆盖完整 CSS 变换与打包流程，超出受限百分比平移范围并扩大构建/依赖面，不能替代过程宏内强类型展开 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 不是 CSS 函数或百分比基准解析器，通用类型不能替代项目现有 `Affine2D` 的有限钳制、奇异与凸几何契约 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，曲线/路径库使用广 | 本轮仅扩展已有 `Length`、平移字段与布局解析，完全复用既有仿射/裁剪路径，引入只会扩大依赖和 API 面 | 不引入 |

项目已有 `Length::{Px, Percent}`、受限 `parse_translate_coordinate`、`TransformList` 归一、`Affine2D`、精确凸裁剪与双后端显示契约。本轮扩展局限于既有单位枚举、平移字段类型、一个严格坐标后缀分支与最终边框盒纯解析器，无可用成熟库能在不违反“无运行期解析器、不新增重复模型、无新依赖”的前提下减少复杂度，因此选择在项目内自研，并保持 `unsafe_code = "deny"` 与依赖审计不变。

## Risks / Trade-offs

- [`Transform::Translate`/`TransformFunction::Translate` 字段类型迁移造成源码与模式匹配破坏] -> 在 `proposal.md`、`design.md` 与 `1.22` 文档明示迁移，编译器强制更新仓内全部 `f32` 构造/使用点，测试锁定 `Length::Px`/`Percent` 身份。
- [百分比在宏展开、`TransformList::new` 或样式归一阶段被过早折叠为像素，导致基准错误或元数据丢失] -> 归一仅保留并 signed 归一 `Length` 载荷；百分比只在最终本地 `border_box` 确定后由布局纯函数解析；`transform_list` 保留 `Length` 断言。
- [误用 `content_box`、祖先尺寸或包含块尺寸作为百分比基准，或同一列表内后一项使用前一项后的尺寸] -> 统一从同一节点最终本地 `border_box` 宽/高解析，新增 border/padding、零尺寸、祖先变换与多平移列表测试。
- [非有限或百分比极值产生 `NaN`、无穷、负零或 panic] -> 载荷 signed 归一、解析使用 `f64` 后按既有范围钳制，非有限归零、负零归正零；覆盖程序化极端值、负百分比与重复布局确定性。
- [`LayoutNode.translate` 像素投影反向覆盖 `transform_list` 中的百分比身份，或显式零被折叠] -> 几何解析使用临时像素值，公开 `transform_list` 保留原 `Length` 与列表项；显式零/混合项保持 `Some` 与有效身份。
- [旧 UI 夹具仍断言新合法百分比为失败，造成验证假红或误改仍应失败的其他单位] -> 规格与任务明确只在复查确认的 `style_transform_percent.rs` 与 `style_transform_axis_functions_units.rs` 中迁移对应合法行，保持 `scale`/`rotate`/`skew`/`matrix` 百分比夹具继续失败。
- [宏与程序化入口使用两套归一或解析规则] -> 两者共享 `TransformList::new` signed 归一与布局阶段同一 `Length` 解析器，并以等价性与极端值交叉测试锁定一致结果。
