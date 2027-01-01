# Design

## Context

版本 `1.24` 已完成受限静态二维变换、百分比缩放与百分比平移/原点，但 `rgui-macros/src/css.rs` 中 `rotate`、`skew`、`skewX`、`skewY` 的参数解析仍只剥离严格小写 `deg`，`rad`/`grad`/`turn` 被诊断拒绝。公开模型 `Transform::Rotate { degrees: f32 }`、`Transform::Skew { x_degrees: f32, y_degrees: f32 }`、`TransformFunction`、`TransformList` 及 `rgui-lang/src/style.rs` 的归一函数已经存在。

CSS 角度单位是无量纲角度换算，不依赖 `border_box`、包含块、祖先或布局结果。因此无需保留单位身份到布局阶段。本轮在过程宏编译期把受限角度单位换算为有限 `f32` 度字面量，公开模型、布局、裁剪、命中与渲染协议全部保持不变。

## Goals / Non-Goals

**Goals:**

- 在编译期严格接受 `rotate`、`skew`、`skewX`、`skewY` 的有限十进制角度值紧邻小写 `deg`/`rad`/`grad`/`turn`，并拒绝裸数字、`%`、其他单位与非法语法。
- 保持 `Transform::Rotate`、`Transform::Skew`、`TransformFunction` 与 `TransformList` 的公开 `f32` 字段、归一、级联、列表容量/顺序和程序化 API 兼容。
- 用 `f64` 完成单位换算后转为有限 `f32`，负零归正零，溢出或非有限结果编译失败；无运行期解析器、无新类型、无新依赖、无 `unsafe`。
- 验证四种单位与等价 `deg` 写法产生相同公开值与最终仿射、精确多边形、裁剪、可见性、显示、命中与 CPU/GPU 结果，同时保持旋转/切变既有归一和奇异语义。
- 准确迁移受影响的编译失败夹具，保留非法角度与缩放单位拒绝矩阵，并更新 `1.25` 文档。

**Non-Goals:**

- 不保留源码单位与度数的区分，不新增 `Angle`/`AngleUnit` 类型，不迁移公开 `Transform`/`TransformFunction` 字段。
- 不接受无单位角度、`%`、`px`/`em`/`rem`/`pt` 等其他单位、`calc()`、表达式、指数、非有限字面量或运行期解析。
- 不改变 `rotate` 的 `(-180, 180]` 归一、`skew` 存储角钳制、`Affine2D::skew_degrees` 的三角周期规则、布局求解、原点、列表/祖先组合、精确裁剪、逆仿射命中或 CPU/GPU 显示契约。
- 不为 `scale`/`scaleX`/`scaleY`、`translate*`、`matrix` 或 `transform-origin` 增加角度单位。

## Decisions

### 1. 保持公开 `f32` 度模型，在宏编译期完成角度换算

公开模型保持：

```rust
Transform::Rotate { degrees: f32 }
Transform::Skew { x_degrees: f32, y_degrees: f32 }
TransformFunction::Rotate { degrees: f32 }
TransformFunction::Skew { x_degrees: f32, y_degrees: f32 }
```

`style!` 中的角度参数在宏展开前换算为度数值。例如 `rotate(1rad)` 展开为既有的 `Rotate` 变体，其 `degrees` 为 `1.0_f64 * 180.0 / std::f64::consts::PI` 转换得到的有限 `f32`；`rotate(0.5turn)` 为 `180.0_f32`；`skew(50grad)` 的 `x_degrees` 为 `45.0_f32`；`skewY(1rad)` 的 `y_degrees` 与等价值度数完全一致。宏不生成字符串、运行期解析函数、角度单位枚举、`Length` 或额外公开类型。

显式选择不保留单位源码身份：`1rad` 与等价度数在 macros 展开、公开 `Style.transform`、`transform_list` 与最终几何中完全相同。单位只影响编译期数值，保留词法身份会增加公开类型、迁移与分支成本且不能改善计算正确性。

替代方案评估：

| 方案 | 结论 | 原因 |
|---|---|---|
| 新增 `Angle { value, unit }` 并修改 `Transform::Rotate`/`Skew` 字段 | 拒绝 | 破坏公开模型与仓内调用点；下游最终仍需度数，需在 `TransformList::new`、布局、裁剪与 GPU 上传链维护两套身份。 |
| 新增带单位字段或角度枚举变体 | 拒绝 | 复制既有旋转/切变语义并扩大变换、列表、仿射与显示匹配面；单位不依赖布局，无需延迟解析。 |
| 保持 `f32` 度字段并在过程宏编译期换算单位 | 采用 | 公开 API 零迁移，无运行期解析；与现有严格十进制解析、归一与几何契约完全复用。 |

### 2. 统一严格角度单位语法与换算顺序

`rgui-macros` 为 `rotate`、`skew`、`skewX`、`skewY` 共用一个编译期角度解析路径，每个角度参数执行：

1. 去外围 ASCII 空白；参数必须非空、无逗号、无嵌套括号；参数数量沿用 `rotate(angle)`、`skew(a)`/`skew(a, b)`、`skewX(a)`、`skewY(b)` 规则。
2. 单位必须紧邻数值且严格小写，只接受 `deg`、`rad`、`grad`、`turn` 四个后缀。不接受无单位数字、`%`、`px`/`em`/`rem`/`pt`、错误大小写、单位间空白或未知后缀。
3. 数值部分必须符合现有严格有限十进制规则：可选单个 `+`/`-`，至少一位 ASCII 数字，至多一个小数点；拒绝空数值、多个小数点、指数、`NaN`/`inf`、表达式、额外符号与 `calc()`。
4. 用 `f64` 按单位换算：`deg = n`、`rad = n * 180.0 / PI`、`grad = n * 0.9`、`turn = n * 360.0`。先将数值解析为有限 `f64`，执行换算后检查结果有限且可表示为有限 `f32`；如果溢出到非有限 `f32` 或不可表示，则编译失败，不静默降级。负零统一归为 `+0.0`。
5. 将有限 `f32` 度值交给既有变体映射：单函数映射 `Transform::Rotate`/`Skew`，列表中映射对应 `TransformFunction`，`skewX` 未指定轴固定 `0.0`、`skewY` 未指定轴固定 `0.0`。宏不提前执行旋转周期归一或切变存储角钳制，留给既有布局归一/仿射路径，避免双重舍入与等价值偏差。

### 3. 保持旋转与切变各自的既有归一语义

`rotate` 在宏输出有限度值后继续走既有旋转归一：单值置入 `(-180, 180]`，并保留特殊角行为；例如 `rotate(1turn)` 归一为 `180deg`，`rotate(0.5turn)` 为 `180deg`，`rotate(-0.25turn)` 为 `-90deg`，`rotate(2π rad)` 与等价 `360deg` 具有相同公开归一值。不同单位的等价值必须产生相同有限 `f32` 度载荷与最终仿射。

`skew`/`skewX`/`skewY` 的公开存储角继续使用既有 `normalize_transform_skew_degrees`：只执行有限值钳制、非有限回退与负零归一，不改成 `(-180, 180]` 周期存储。`Affine2D::skew_degrees` 继续用 `f64` 中间精度与既有周期三角规则（周期角取 `[0,180)`、特殊 `0/45/135/90deg` 行为不变）。角度换算与存储归一不得改变 `skewX(a) == skew(a, 0)`、`skewY(b) == skew(0, b)` 的等价关系。

### 4. 公开模型、列表与几何路径不变

`TransformList` 保持固定 8 项容量、空/第 9 项拒绝、保序组合 `F1 ∘ ... ∘ Fn`、单调原点 `T(origin) ∘ M ∘ T(-origin)` 与祖先 `parent ∘ own` 传播。转换后的度值只是既有 `TransformFunction::Rotate`/`Skew` 载荷，因此 `transform_list` 元数据、旧标量投影、显式零/单位身份、正常流/定位/滚动/粘性/包含块求解、`border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`stacking_order`、局部圆角/描边 SDF 与命中规则均复用既有实现。旋转/切变组合后奇异、相对奇异阈值、映射溢出或非有限仍统一不可见、无显示命令且不可命中。

### 5. 夹具复查与迁移策略

实现阶段先复查 `rgui-lang/tests/ui/` 的实际夹具，再按 `1.25` 合法集合迁移已确认冲突：

- 只读检查已确认以下失败夹具包含将成为合法的角度写法：`style_transform_rotate_rad.rs`（`rotate(1rad)`）、`style_transform_rotate_turn.rs`（`rotate(0.5turn)`）、`style_transform_skew_rad.rs`（`skew(1rad)`）、`style_transform_skew_turn.rs`（`skew(0.5turn)`）、`style_transform_skew_grad.rs`（`skew(50grad)`）及 `style_transform_skew_axis_units.rs` 中 `skewY(1rad)`、`skewY(0.5turn)`、`skewX(100grad)`。这些行必须迁出失败断言或转为通过并同步 `.stderr`，不得继续宣称合法输入失败。
- `style_transform_skew_axis_units.rs` 仍须保留 `skewX(10)`、`skewX(10DEG)`、`skewX(10 deg)`、`skewY(10%)`、`skewY(calc(10deg))` 及其他畸形参数失败；`style_transform_skew_uppercase_unit.rs`、`style_transform_skew_unit_space.rs`、`style_transform_rotate_uppercase.rs`、`style_transform_skew_overflow.rs`、`style_transform_skew_axis_numeric.rs`、`style_transform_skew_axis_arguments.rs`、`style_transform_skew_axis_syntax.rs` 等拒绝矩阵继续保留。
- `style_transform_axis_functions_units.rs` 当前覆盖非法平移单位与 `scaleX`/`scaleY` 单位，不因本轮角度单位变为合法；`scale`/`scaleX`/`scaleY` 传入角度单位仍须失败。现有 compile-pass 夹具仅覆盖 `deg`，实现阶段应补充四单位的 rotate、双轴 skew、skewX、skewY 及混合单位列表用例。
- 任务与最终报告只记录实际复查和实际修改的夹具，不虚构迁移；所有新增/修改夹具须先红后绿。

### 6. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 覆盖完整 CSS 变换与打包流程，超出受限静态子集并增加构建/依赖面，不能替代过程宏内强类型展开 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 成熟二维几何库，但不是角度单位语法解析器，且不能替代项目既有 `Affine2D` 的有限钳制、奇异与凸几何契约 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，曲线/路径库使用广 | 不提供本仓库所需的受限 CSS 角度单位语法；本轮只扩展四个后缀和一次 `f64` 换算，引入只会扩大依赖与 API 面 | 不引入 |

项目已有严格十进制过程宏解析、`TransformSpec`、公开 `Transform`/`TransformFunction`、`TransformList` 归一、`Affine2D`、精确凸裁剪与双后端显示契约。本轮扩展局限于四个角度函数的单位后缀解析、一次 `f64` 换算和宏展开字面量，无成熟库能在不违反“无运行期解析器、保持公开模型、无新依赖”的前提下降低复杂度，因此选择在项目内自研，并保持 `unsafe_code = "deny"` 与依赖审计不变。

## Risks / Trade-offs

- [不同单位的浮点路径导致等价值 `f32` 度载荷不完全相等] -> 统一使用 `f64` 换算后单次转 `f32`，测试固定 `deg`/`rad`/`grad`/`turn` 的预期常量、负零归一和等价值比较，不宣称所有无理数转换在任意写法下逐位相等，只对明确等价常量与规格公式作断言。
- [宏提前归一与布局归一重复舍入] -> 宏只做单位换算、有限性与负零处理，旋转周期归一和切变存储角钳制留在既有函数；测试锁定公开值与最终几何符合既有规则。
- [溢出、极小负数或负零产生非有限/符号差异] -> `f64` 换算后检查有限可表示性，非法即编译失败；负零统一为 `+0.0`；测试覆盖极端有限值、溢出、非有限与 `-0`。
- [错误接受裸数字、`%`、单位空白或大小写变体] -> 单位紧邻且严格小写，拒绝矩阵覆盖全部非法形式，保留既有诊断定位与函数语境。
- [误改 `skew` 为周期存储或改变 `Affine2D::skew_degrees` 特殊角] -> 设计明确不动 `normalize_transform_skew_degrees` 与 `skew_degrees` 契约，测试覆盖周期角、特殊角、奇异与极端组合。
- [旧 UI 夹具仍断言新合法单位失败，或误迁移仍应失败样例] -> 实现阶段逐项复查并同步 `.stderr`，保留非法角度与缩放单位夹具，报告仅记录真实改动。
- [修改宏影响列表、原点、祖先、裁剪、命中或 GPU 契约] -> 保持公开模型与布局/渲染代码不变，新增单位等价、1/2/8 项列表、单次原点、祖先传播、奇异/反射、精确几何/命中及 CPU/GPU 回归。
