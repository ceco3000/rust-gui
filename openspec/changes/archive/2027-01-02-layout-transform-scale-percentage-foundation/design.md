# Design

## Context

版本 `1.23` 的受限静态二维变换已覆盖 `scale`、`scaleX`、`scaleY` 的无单位有限十进制，并完成 `translate` 的 `Length::{Px, Percent}` 延迟解析与 `transform-origin` 的 `TransformOrigin { x: Length, y: Length }` 最终边框盒解析。当前 `Transform::Scale { x: f32, y: f32 }`、`TransformFunction::Scale { x: f32, y: f32 }`、`rgui_lang::TransformList::new`、布局归一和最终 `Affine2D` 路径均已存在；`rgui-macros/src/css.rs` 的 `scale`/`scaleX`/`scaleY` 参数调用 `parse_plain_decimal`，因此 `%` 被拒绝。

与平移和原点不同，CSS `scale()` 的百分比是相对于自身比例的纯无量纲因数：`50%` 就是 `0.5`，不依赖 `border_box`、包含块、祖先或布局结果。因此无需把单位身份保留到布局阶段。本轮在过程宏编译期把受限百分比直接折算为有限 `f32` 比例字面量，公开模型、布局、裁剪、命中与渲染协议全部保持不变。

## Goals / Non-Goals

**Goals:**

- 在编译期严格接受 `scale`/`scaleX`/`scaleY` 的无单位有限十进制与紧邻小写 `%` 的百分比，并拒绝 `px` 及其他单位/语法。
- 保持 `Transform::Scale`、`TransformFunction::Scale` 的公开 `f32` 字段与所有既有归一、级联、列表容量/顺序和程序化 API 兼容。
- 用 `f64` 将百分比点数折算为 `f32` 比例，负零归正零并保证有限；无运行期解析器、无新类型、无新依赖、无 `unsafe`。
- 验证百分比写法与等价值产生相同最终仿射、精确多边形、裁剪、可见性、显示、命中与 CPU/GPU 结果，同时保持显式变换身份、奇异与反射语义。
- 准确迁移受影响的编译失败夹具，保持 `scale(1px)`、其他函数百分比与非法语法继续失败，并更新 `1.24` 文档。

**Non-Goals:**

- 不保留源码 `50%` 与 `0.5` 的区分，不新增 `ScaleValue` 或百分比缩放枚举，不迁移公开 `Transform`/`TransformFunction` 字段类型。
- 不接受 `px`/`em`/`rem`/`pt` 等单位，不支持 `calc()`、表达式、指数、非有限字面量或运行期解析。
- 不改变布局求解、单次原点、列表/祖先组合、精确凸裁剪、逆仿射命中、CPU/GPU 显示契约或任何非缩放变换函数。

## Decisions

### 1. 保持公开 `f32` 缩放模型，在宏编译期折算百分比

公开模型保持：

```rust
Transform::Scale { x: f32, y: f32 }
TransformFunction::Scale { x: f32, y: f32 }
```

`x`/`y` 始终是归一后的标量比例。`style!` 输入 `scale(50%)` 在编译期展开为 `Transform::Scale { x: 0.5_f32, y: 0.5_f32 }`，`scaleX(50%)` 展开为 `{ x: 0.5, y: 1.0 }`，`scaleY(50%)` 展开为 `{ x: 1.0, y: 0.5 }`。`scale(50%, 2)`、`scale(2, -25%)` 与列表中的混合写法同理。宏不生成字符串、运行期解析函数、`Length`、`ScaleValue` 或额外枚举变体。

显式选择不保留 `50%` 与 `0.5` 的源码身份：二者公开值与最终几何完全相同。缩放百分比不依赖布局尺寸，保留词法身份只会增加公开类型、迁移与分支成本，不能改善计算正确性。该等价性写入规格与文档，避免后续误判为数据丢失。

替代方案评估：

| 方案 | 结论 | 原因 |
|---|---|---|
| 新增 `ScaleValue::{Number(f32), Percent(f32)}` 并修改 `Transform::Scale`/`TransformFunction::Scale` | 拒绝 | 对无量纲比例引入不必要的公开字段破坏，迫使仓内调用点与用户代码迁移；还需在 `TransformList::new`、布局投影和归一阶段维护两套身份，最终仿射仍需折算为同一 `f32`。 |
| 新增百分比缩放专用 `Transform`/`TransformFunction` 变体 | 拒绝 | 复制缩放语义并扩大列表、原点、仿射、裁剪与配置穷尽匹配面，容易造成单轴/列表路径分叉。 |
| 保持 `f32` 字段并在过程宏编译期折算 `%` | 采用 | 与 CSS `scale()` 百分比的无量纲语义一致，公开 API 与全部下游代码零迁移，无运行期解析，安全与几何契约完全复用。 |

### 2. 编译期单位语法与比例折算

`rgui-macros` 新增或整理缩放参数解析，使每个 `scale`/`scaleX`/`scaleY` 参数独立执行：

1. 去外围 ASCII 空白；参数必须非空、无逗号、无嵌套括号；参数数量沿用 `scale(a)` 或 `scale(a, b)`、`scaleX(a)`、`scaleY(b)` 规则。
2. 若字符串以紧邻的小写 `%` 结尾，先剥离 `%`；否则按既有无单位规则解析。`px` 不作为缩放后缀处理：`scale(1px)`、`scaleX(2px)`、`scaleY(50px)` 必须落入非法数值并保留 `transform scale*` 语境。
3. 数值部分必须符合现有严格十进制规则：可选单个 `+`/`-`，ASCII 数字与至多一个小数点，至少一位数字；非有限、指数、`NaN`/`inf`、字母、表达式、额外符号、空白隔开单位（如 `50 %`）、多个小数点及错误大小写均拒绝。
4. 无单位数值沿用既有 `parse_plain_decimal` 结果，负零归 `+0.0`；百分比数值以同一规则校验，使用 `f64::from(parsed_percent) / 100.0` 折算，转回 `f32` 后必须有限并将负零归 `+0.0`。宏只生成 `Literal::f32_suffixed`。
5. 单参数 `scale(a)` 将同一折算结果写入两轴；双参数分别折算，允许无单位与 `%` 按轴混合；`scaleX` 的 y 与 `scaleY` 的 x 固定为 `1.0_f32`。

接受与拒绝矩阵：

- 合法：`scale(50%)`、`scale(-12.5%)`、`scale(+0.5)`、`scale(50%, 2)`、`scale(2, -25%)`、`scale(50%, 150%)`、`scaleX(50%)`、`scaleY(-100%)`、`scale(-0%)`、带合法外围 ASCII 空白的参数，以及 1、2、8 项含上述写法的有序列表。
- 继续非法：`scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(1em)`、`scale(50%px)`、`scale(%50)`、`scale(50 %)`、`scale(50%%)`、`scale(1e2)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、`scale()`、`scale(1,)`、`scale(1, 2, 3)`、错误大小写函数/单位、畸形括号、函数间无分隔与第 9 项。
- 其他函数不扩展：`rotate(10%)`、`skew(10%)`、`skewX(50%)`、`skewY(50%)`、`matrix` 百分比参数继续失败；`translate` 的 `px`/`%` 与 `transform-origin` 的 px/% 规则不变。

### 3. 归一顺序、显式身份与数值安全

缩放归一继续由 `rgui_lang` 的既有 `normalize_transform_scale_component` 与 `TransformList::new`/布局规范化负责：

1. 宏只负责语法与无量纲折算，将百分比转为有限 `f32` 比例；不提前钳制到 `MAX_TRANSFORM_SCALE_COMPONENT`，从而保持 `scale(p%)` 与等价值 `scale(p/100)` 在公开 `Style` 中一致。
2. 布局规范化按轴执行既有规则：有限值钳制到 `[-1_000_000.0, 1_000_000.0]`，非有限值回退 `1.0`，负零归 `+0.0`。因此 `scale(100000001%)` 与 `scale(1000000.01)` 同为有限输入并在布局中钳制至 `1_000_000.0`；超出 `f32` 有限字面量范围的源码仍编译失败。
3. `scale(100%)` 与 `scale(1)` 保留 `Style.transform = Some(...)`、`transform_list = Some(...)` 与既有 `has_transform`/层叠上下文/包含块候选身份；`scale(0%)`/`scaleX(0%)` 保留显式奇异身份，不折叠成缺省。两者均不因数值单位改变级联或最后声明覆盖。
4. 程序化 `Transform::Scale`/`TransformFunction::Scale` 入口与 `TransformList::new` 契约不变；`NaN`/无穷仍逐轴回退 `1.0`，有限极值仍钳制，所有公开值保持有限且无 panic。重复布局、`TransformList` 顺序和 `source_path` 结果确定。

### 4. 复用原点、列表、祖先与精确几何路径

宏折算后的比例直接进入既有 `Transform::Scale`/`TransformFunction::Scale`：

- 单个 `Scale` 保持 `M_own = T(origin) ∘ M ∘ T(-origin)`；单个 `Translate` 保持不依赖原点的直接路径。
- `Transform::List` 保持 `F1 ∘ ... ∘ Fn`；混合列表中的百分比缩放与等价值产生同一列表函数序列；后代保持 `parent ∘ own`。
- 显式/缺省/百分比/像素/混合 `transform-origin`、px/% 平移与缩放列表继续使用同一最终本地几何；缩放本身不新增任何坐标基准或布局依赖。
- `scaleX(-100%)`、`scale(-100%, 100%)` 等负缩放在布局中保持负行列式反射；`scale(0%)`、`scaleX(0%)`、`scaleY(0%)` 与组合后奇异继续不可见、无显示命令且不可命中。精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`overflow-clip-margin`、局部圆角/描边逆仿射 SDF 与 `stacking_order` 命中均复用同一最终 `Affine2D`。
- CPU、GPU 与无窗口交互消费完全相同显示列表与几何真值；本轮不新增 GPU uniform/storage 字段、分支或 shader 布局，不改变 `GpuUnavailable` 语义。

### 5. 夹具迁移策略

实现阶段先复查 `rgui-lang/tests/ui/` 的实际夹具，再按 `1.24` 合法集合迁移已确认冲突：

- `rgui-lang/tests/ui/fail/style_transform_scale_percent.rs` 当前为 `scale(50%)`；`1.24` 后合法，必须移除、拆分或转为 compile-pass，并同步移除或更新 `.stderr`。
- `rgui-lang/tests/ui/fail/style_transform_axis_functions_units.rs` 中 `scaleY(50%)` 将合法；必须迁移该行或拆分夹具，保留 `translateY(2em)`、`translateX(1rem)`、`translateY(3pt)`、`scaleX(2px)`、`scaleX(2em)` 与 `scaleY(-1.5deg)` 继续失败，并同步 `.stderr`。
- `rgui-lang/tests/ui/fail/style_transform_translate_percent_invalid_units.rs` 中 `scale(50%)` 与 `scaleY(50%)` 将合法；必须迁移这两行，保留非法平移单位与 `scaleX(2px)` 继续失败，并同步 `.stderr`。
- `style_transform_scale_unit.rs`（`scale(1px)`）、`style_transform_scale_exponent.rs`、`style_transform_scale_expression.rs`、`style_transform_scale_extra_token.rs`、`style_transform_scale_non_finite.rs`、`style_transform_scale_overflow.rs`、`style_transform_scale_empty_argument.rs`、`style_transform_rotate_percent.rs`、`style_transform_skew_percent.rs` 与 `style_transform_matrix_percent.rs` 不得迁移为合法，必须继续处于 compile-fail 矩阵。
- 现有 compile-pass 夹具中的 `Transform::Scale { x: f32, y: f32 }` 断言保持兼容，无需公开模型迁移；新增 compile-pass 用例断言百分比折算后的精确 `f32` 值、单轴缺省轴、混合/列表顺序与公开 `Style` 存在性。

任务与最终报告只记录实际复查和实际修改的夹具，不虚构迁移；新增 compile-fail 用例覆盖 `%` 周围非法空白、`%` 重复/位置错误、`px`/其他单位、指数、表达式、非有限、错误参数数量与嵌套括号。

### 6. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 覆盖完整 CSS 变换与打包流程，超出受限缩放子集并扩大构建/依赖面，不能替代过程宏内强类型展开 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 不是 CSS 缩放参数解析器，通用类型不能替代项目现有 `Affine2D` 的有限钳制、奇异与凸几何契约 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，曲线/路径库使用广 | 本轮只扩展既有十进制参数后缀与一次 `f64` 比例折算，完全复用既有仿射/裁剪路径，引入只会扩大依赖和 API 面 | 不引入 |

项目已有严格十进制过程宏解析、`TransformSpec::Scale`、`Transform::Scale`/`TransformFunction::Scale`、`TransformList` 归一、`Affine2D`、精确凸裁剪与双后端显示契约。本轮扩展局限于三个缩放函数的参数后缀分支、一次 `f64` 除法和宏展开字面量，无成熟库能在不违反“无运行期解析器、保持公开模型、无新依赖”的前提下降低复杂度，因此选择在项目内自研，并保持 `unsafe_code = "deny"` 与依赖审计不变。

## Risks / Trade-offs

- [源码 `50%` 与 `0.5` 不再可区分] -> 在提案、本设计、规格与 `1.24` 文档明确公开值与几何等价；测试锁定两者 `Transform::Scale` 完全相等，避免误以为百分比身份被破坏。
- [误把缩放 `%` 按 `Length::Percent` 或元素宽高解析] -> 缩放折算为无量纲 `f32` 比例，仅在宏编译期除以 `100.0`，不进入平移/原点解析器，不依赖 `border_box`。
- [错误接受 `px`、指数、空白或非有限字面量] -> 独立缩放参数解析严格执行无双单位规则，保留 `parse_plain_decimal` 校验与函数语境诊断，并用完整编译失败矩阵锁定。
- [`f64` 折算或负零导致 `NaN`、溢出或与无单位值不等价] -> 输入先经过有限十进制校验，百分比用 `f64` 除法后转回并检查有限、负零归正零；测试覆盖 `-0%`、极值、负数与比例边界。
- [宏提前钳制导致 `Style` 与等价值不一致，或布局归一被绕过] -> 宏不做上限钳制，仅归一负零；布局继续通过既有 `normalize_transform_scale_component` 执行 `±1_000_000.0` 钳制与非有限回退。
- [旧 UI 夹具仍断言新合法 `%` 为失败，或误删仍应失败的 `px` 夹具] -> 规格与任务逐项列出已确认迁移文件与保留失败文件，并在实现时重新核对实际 `.stderr`。
- [修改宏影响单轴函数、列表、原点、裁剪、命中或 GPU 契约] -> 保持公开模型与布局/渲染代码不变，新增与数值等价、列表/祖先、反射/奇异、精确几何/命中及 CPU/GPU 回归对比。
