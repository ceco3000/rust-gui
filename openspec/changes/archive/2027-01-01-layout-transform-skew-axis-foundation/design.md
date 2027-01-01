# Design

## Context

版本 `1.19` 已把静态二维变换统一为受限函数集合：`translate`、`scale`、`rotate`、`skew(a[, b])` 与 `matrix(a, b, c, d, tx, ty)`。单个函数展开为 `Transform` 变体，2 至 8 项列表展开为 `Transform::List(TransformList)`；布局阶段统一经 `Affine2D::skew_degrees` 等构造最终仿射，再复用单一 `transform-origin`、`parent ∘ own` 传播、精确凸裁剪、逆仿射命中与 CPU/GPU 显示契约。

当前 `style!` 明确拒绝 `skewX`/`skewY` 别名，但底层 `Transform::Skew { x_degrees, y_degrees }` 与 `TransformFunction::Skew` 已能完整表达单轴切变。`skewX(a)` 在数学上等价于 `skew(a, 0)`，`skewY(b)` 等价于 `skew(0, b)`；因此本能力只扩展编译期语法糖和诊断，不新增数据模型、几何计算或后端协议。

## Goals / Non-Goals

**Goals:**

- 在 `style!` 编译期接受严格小写、恰好一个角度参数的 `skewX(<angle>deg)` 与 `skewY(<angle>deg)`，支持单函数与 1 至 8 项列表普通项。
- 将 `skewX(a)` 展开为既有 `Transform::Skew { x_degrees: a, y_degrees: 0.0 }` / `TransformFunction::Skew`，将 `skewY(b)` 展开为 `Transform::Skew { x_degrees: 0.0, y_degrees: b }` / `TransformFunction::Skew`，不新增任何公开变体或字段。
- 锁定与 `skew(...)` 的语义等价、列表顺序、单一原点、祖先传播、节点元数据投影与显式零存在性。
- 完整继承既有数值归一、负零归正零、有限钳制、周期角、奇异/溢出降级、精确凸多边形/裁剪、保守 AABB、逆仿射命中、局部 SDF 与 CPU/GPU 一致性。
- 保持零新增依赖、`unsafe_code = "deny"`、编译期展开和运行期无 CSS 解析器，并迁移失效测试夹具与文档至 `1.20`。

**Non-Goals:**

- 不实现或改变 `skew(a[, b])` 双轴函数语义，不新增 `skewX`/`skewY` 枚举变体、独立公开类型或序列化字段。
- 不支持大小写变体（`skewx`、`skewy`、`SKEWX`、`SkewX`）、`rad`/`turn`/`grad`/`%`、`calc()`、表达式、科学计数法、非有限字面量、空参数、多参数、逗号分隔函数、函数名与 `(` 间空白或运行期动态字符串。
- 不实现 `matrix3d`、三维变换、透视、`clip-path`、动画、过渡、完整 CSS transform 引擎或独立运行期样式/几何解析器。
- 不改变 `Transform`/`TransformFunction`/`TransformList`/`Affine2D`/`ConvexPolygon`/`LayoutNode` 公开布局，不新增后端分支、GPU uniform/storage 字段、依赖、`unsafe`、JIT 或 tracing GC。
- 不引入文本/字形变换、grid、文本测量、增量布局、滚动条、IME、原生窗口、pointer capture 或完整无障碍。

## Decisions

### 1. 用编译期语法糖复用 `Transform::Skew`

不新增枚举变体。`rgui-macros` 继续通过内部 `TransformSpec::Skew { x_degrees, y_degrees }` 表达解析结果：

- `skewX(a)` -> `TransformSpec::Skew { x_degrees: a, y_degrees: 0.0 }`；
- `skewY(b)` -> `TransformSpec::Skew { x_degrees: 0.0, y_degrees: b }`。

单函数继续展开为 `Transform::Skew`，列表项继续展开为 `TransformFunction::Skew`。这样下游穷尽匹配、`Debug + Clone + Copy + PartialEq`、`Style.transform: Option<Transform>`、`LayoutNode` 旧字段投影和所有几何/渲染代码均无需迁移，也避免把两个纯语法别名扩散为重复的公开模型分支。

替代方案是新增 `Transform::SkewX`/`SkewY` 变体并让布局层穷尽处理；其公开 API 与测试迁移面更大，且会引入三个等价表示。因此拒绝该方案。

### 2. 编译期严格单轴解析与上下文诊断

在 `parse_transform_list` 的函数名白名单中加入精确区分大小写的 `skewX`、`skewY`，并保持函数名与左括号紧邻、列表空白分隔与 1 至 8 项容量。在 `parse_transform` 中，先匹配精确前缀 `skewX(` / `skewY(`，再进入既有 `skew(` 与大小写错误检查，避免 `skewX` 落入旧的“不支持别名”分支。

单轴解析复用既有 `parse_transform_skew_angle` 的十进制角度规则：去除参数外围 ASCII 空白后，仅允许可选 `+`/`-`、ASCII 数字、至多一个小数点且至少一个数字，必须紧邻小写 `deg`，结果必须为有限 `f32`。单轴只接受恰好一个参数，不接受逗号分隔第二参数或尾随逗号；诊断包含 `transform` 与 `skewX`/`skewY` 或列表分隔语境，并继续由 Rust 编译器定位源码。

必须拒绝的语法包括：`skewx`/`skewy`/`SKEWX`/`SkewX`、`skew_X`、`skewY3d`、`skewX()`、`skewX(10deg, 20deg)`、`skewX(10deg,)`、`skewX(,10deg)`、裸数字、`10DEG`、`rad`/`turn`/`grad`/`%`、`calc()`/表达式/嵌套括号、`1e2`、`NaN`/`infinity`、数值与 `deg` 间空白、函数名与 `(` 间空白、缺失/多余括号、函数间逗号、无空白相邻函数、额外 token 与第 9 项。

### 3. 与 `skew(...)` 完全等价的仿射和列表语义

`skewX(a)` 与 `skew(a)`、`skew(a, 0)` MUST 得到同一 `Affine2D::skew_degrees(a, 0.0)`：`a = 1`、`b = tan(0) = 0`、`c = tan(a)`、`d = 1`、`tx = ty = 0`。`skewY(b)` MUST 得到 `Affine2D::skew_degrees(0.0, b)`：`a = 1`、`b = tan(b)`、`c = 0`、`d = 1`。两者继续使用 `f64` 中间精度、非有限角归零、周期角 `[0, 180)`、`0/45/135deg` 精确系数和 `90deg` 正向有限钳制。

单轴函数作为列表普通项参与既有 `acc = acc.after(function)`，使 `[F1, ..., Fn]` 严格等于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点；不重排、不折叠、不去重、不与相邻项合并。单个函数与整表均只应用一次 `T(origin) ∘ M ∘ T(-origin)`，缺省原点仍为本地未缩放边框盒中心，`local_to_final = parent ∘ own`。正常流、flex、尺寸、滚动、粘性、相对偏移和未缩放包含块求解不读取该语法或最终仿射。

### 4. 元数据、存在性与几何/双后端不变量

单个 `skewX`/`skewY` 解析为单个 `Transform::Skew`，因此仍使用旧标量投影：`LayoutNode.skew_x_degrees`/`skew_y_degrees` 等于对应 `x_degrees`/`y_degrees`，`transform_list` 为保序单元素 `Some`。多函数列表继续保留 `Transform::List` 原始顺序，旧标量字段按既定规则回退默认值。显式 `skewX(0deg)`/`skewY(0deg)` 仍为 `Some` 并建立有效 transform 身份；仅 `transform-origin` 声明仍不构成有效 transform。

`style!` 只生成既有 `Skew` 值，因此布局归一、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`stacking_order`、显示命令、逆仿射命中、局部圆角/描边 SDF 与 CPU/GPU 渲染路径均无需新增分支。单轴切变在有限钳制下保持非奇异；与双轴 `skew`、`scale`、`matrix`、列表或祖先组合后落入相对奇异阈值、映射溢出或几何退化时，继续由 `Affine2D::inverse()` 给出 `None`，节点不可见、无命令、不可命中且结果有限确定、无 panic。GPU scissor 仍仅作保守优化，不新增 uniform/storage 字段。

### 5. 成熟库评估与自研边界

| 候选 | 许可证 | 维护与使用面 | 与本项目契合度 | 结论 |
|---|---|---|---|---|
| `cssparser` | MPL-2.0 | Servo 生态长期活跃，Rust CSS token 解析使用广 | 面向运行期 CSS token 解析，与 `style!` 编译期展开及禁止运行期 CSS 解析器红线冲突 | 不引入 |
| `lightningcss` | MPL-2.0 | 维护活跃，完整 CSS 解析/转换使用广 | 能力覆盖完整 CSS 变换与打包流程，超出单个受限函数语法，无法替代过程宏内部强类型展开，且增加构建/依赖面 | 不引入 |
| `euclid` | MPL-2.0 | Servo 生态活跃，二维几何类型使用广 | 不提供 CSS 函数解析，且通用变换类型不能直接承载现有 `Affine2D` 有限钳制与奇异契约，仍需适配 | 不引入 |
| `kurbo` | Apache-2.0 OR MIT | Linebender 生态活跃，二维几何库使用广 | 关注曲线与路径，本轮切变完全复用既有 `Affine2D::skew_degrees`，引入只会扩大依赖与 API 面 | 不引入 |

项目已有 `Affine2D`、精确凸裁剪与 `rgui-macros` 编译期解析器。本轮只需在固定白名单增加两个单参数函数，并复用现有角度解析与 `TransformSpec::Skew`；自研范围极小、无 `unsafe`、无新依赖，能直接满足编译期展开、许可证审计与现有布局/几何契约。因此不引入上述库。

### 6. 测试迁移与 1.20 证据

旧失效夹具 `rgui-lang/tests/ui/fail/style_transform_skew_x_alias.rs/.stderr`、`style_transform_skew_y_alias.rs/.stderr` 与 `style_transform_list_invalid_function.rs/.stderr` 当前把 `skewX`/`skewY` 断言为非法，必须迁移为真正不支持的函数名（如错误大小写 `skewx`/`skewy` 或未知函数 `skewZ`）并同步 stderr。

- 编译期合法测试覆盖：单 `skewX`/`skewY`、带不同 ASCII 空白和符号/小数/`-0deg`、列表首/中/尾、8 项混合列表、重复声明整体替换、显式零保持 `Some`。
- 编译期非法测试覆盖完整拒绝矩阵并断言诊断包含 `transform` 与 `skewX`/`skewY` 或列表语境。
- API/布局测试覆盖：`skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`、单/双轴与 translate/scale/rotate/matrix 组合顺序、`transform_list` 与旧字段投影、缺省/显式原点、祖先 `parent ∘ own`、布局输入快照不变。
- 边缘与管线测试覆盖：周期角/精确系数/90° 有限钳制、负零、极端有限角、单轴与双轴/缩放/矩阵/祖先组合奇异或映射溢出、精确多边形/裁剪、AABB 角外不命中、局部圆角/描边、CPU/GPU 既有容差一致。
- 验证通过后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.20`，移除把 `skewX`/`skewY` 列为未实现或非法别名的表述，并记录真实命令结果与目标目录 5 GB 检查。

## Risks / Trade-offs

- [旧 `skew` 大小写诊断先于 `skewX`/`skewY` 精确分支捕获] -> 在 `parse_transform` 中先匹配精确前缀 `skewX(`/`skewY(`，再执行通用 `skew` 大小写/别名检查，并用 `skewx`/`skewy` 等失效样本锁定行为。
- [单轴函数被误解析为双参数 `skew` 或接受逗号] -> 单轴分支复用同一角度解析但仅切分/验证恰好 1 个无逗号参数，拒绝空项、第二参数与尾随逗号。
- [语法糖引入重复公开变体导致下游穷尽匹配迁移] -> 明确映射到既有 `Transform::Skew`/`TransformFunction::Skew`，不新增枚举变体或字段。
- [旧失效测试误将新合法语法继续断言为失败] -> 同步迁移三组 `.rs`/`.stderr` 夹具，并新增 `skewX`/`skewY` 合法编译通过测试，确保测试与规格一致。
- [单轴 90° 被误解为必然奇异或产生非有限结果] -> 明确 `Affine2D::skew_degrees` 的正向有限钳制，单轴有限结果由统一 `inverse()`/映射溢出/组合奇异规则决定，不另设阈值或分支。
- [GPU 与 CPU 因语法别名产生不同路径] -> 宏只生成既有 `Skew` 值，双后端继续消费同一显示契约与最终 `Affine2D`，不新增 uniform/storage 或 shader 分支。
