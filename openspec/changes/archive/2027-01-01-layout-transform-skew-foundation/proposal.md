# Change: 建立受限静态二维 skew 变换基础

## Why

版本 `1.16` 已具备受限单函数 `translate`、`scale`、`rotate`、本地 `transform-origin`、公开 `Affine2D`、精确凸多边形裁剪、`parent ∘ own` 视觉传播、逆仿射命中以及 CPU/GPU 局部空间 SDF。当前 `style!` 仍明确拒绝 `skew(...)`，`Transform` 也只有三种变换，无法表达平行四边形元素、沿指定轴的静态倾斜及其精确裁剪与命中。

本轮推进下一项独立的二维仿射能力：新增严格编译期 `skew(<angle>deg)` 与可选双参数 `skew(<angle>deg, <angle>deg)`，扩展 `Affine2D::skew_degrees`、`Transform::Skew` 与节点自身 skew 元数据，并复用现有精确凸裁剪、逆仿射命中、显示列表和 CPU/GPU 管线。双轴组合可能产生奇异矩阵，因此保留并强化“奇异节点不可见、不可命中、跳过显示命令”的不变量。本能力仍不引入完整 CSS transform 引擎、多函数列表、运行期解析器、新依赖或 `unsafe`。

## What Changes

- 在 `rgui_graphics_core` 为 `Affine2D` 新增 `skew_degrees(x_degrees, y_degrees)`，表示 CSS 风格的二维 skew 矩阵：`x' = x + tan(x_degrees) * y`、`y' = y + tan(y_degrees) * x`；使用 `f64` 中间精度、有限输出钳制和负零规范化，不新增几何类型或第三方依赖。
- 将 `Transform` 扩展为 `Skew { x_degrees: f32, y_degrees: f32 }`，继续满足 `Debug + Clone + Copy + PartialEq`；`LayoutNode` 新增 `skew_x_degrees` 与 `skew_y_degrees`，仅记录自身规范化角度，缺省均为 `0.0`。
- 扩展 `style!` 编译期语法：严格接受小写单参数 `skew(<angle>deg)`（Y 角为 `0`）与双参数 `skew(<angle>deg, <angle>deg)`，两个角度均只允许可选正负号、ASCII 数字、至多一个小数点及紧邻的小写 `deg`。拒绝裸数字、百分比、`rad`/`turn`/`grad`、`calc()`、表达式、科学计数法、`NaN`、`infinite`、错误大小写、缺失逗号、空参数、超过两个参数、`skewX`/`skewY`、多函数列表、额外 token 与畸形括号，诊断保留 `transform`/`skew` 语境。
- 与 `scale`/`rotate` 一致，`Skew` 围绕节点本地未缩放 `transform_origin` 执行，自身矩阵为 `T(origin) ∘ skew(x, y) ∘ T(-origin)`，祖先链继续严格满足 `parent ∘ own`。`skew(0deg)` 与 `skew(0deg, 0deg)` 保持 `Style.transform.is_some()`，建立有效 transform 上下文、原子层叠上下文与包含块候选，但最终自身矩阵保持单位。
- 保持正常流、flex、尺寸、布局树身份、滚动范围/偏移、粘性求解输入、相对偏移和绝对/固定未缩放包含块不读取 skew；固定边界继续仅在不存在有效 transform 祖先时重置祖先滚动、位移、仿射与裁剪。
- 复用现有精确凸多边形与保守 AABB：`local_to_final` 携带 skew 仿射，`border_polygon`/`content_polygon` 与裁剪保持精确凸交集，命中严格按“精确 `clip_polygon` → 逆仿射 → 本地边框盒”。当双轴 skew 或其组合导致奇异或近似奇异矩阵时，`inverse()` 为 `None`，节点 `visible = false`，不生成显示命令且不可命中；CPU 与 GPU 使用同一显示契约，不新增后端特异的 skew 逻辑。
- 新增 `layout-transform-skew-foundation` 能力，并更新编译期语言、变换公开模型、原点缩放、包含块/层叠与旋转仿射的受影响规格及文档至 `1.17`。明确保留 `skewX`/`skewY`、多函数 transform 列表、百分比/`calc`、三维变换、`clip-path`、文本/字形缩放、grid、文本测量、增量布局、运行期 CSS 解析器、新依赖、`unsafe`、JIT 与 tracing GC 为非目标。

## Capabilities

### New Capabilities

- `layout-transform-skew-foundation`: 定义版本 `1.17` 的 `skew(...)` 编译期语法、`Transform::Skew`、`Affine2D::skew_degrees`、围绕原点的 skew 仿射、祖先传播、奇异矩阵可见性/显示/命中语义、数值安全、CPU/GPU 一致性与验证边界。

### Modified Capabilities

- `compile-time-language`: 将 `skew` 从拒绝矩阵迁移为严格编译期合法单函数，同时保留畸形、其他单位、表达式、非有限值、错误大小写、`skewX`/`skewY` 与多函数拒绝。
- `layout-transform-translate`: `Transform` 扩展为四变体并公开节点自身 skew 角度；单函数变换集合与剩余非目标更新至 `1.17`。
- `layout-transform-scale-origin`: `transform-origin` 的局部原心语义扩展到 `Skew`；公开模型与数值安全边界更新至 `1.17`。
- `layout-transform-containment`: 有效 transform、原子层叠上下文与绝对/固定包含块候选覆盖 `Skew`（含零角度），不写回未缩放求解输入。
- `layout-transform-rotate-affine`: 公开 `Affine2D` 扩展 `skew_degrees` 构造，`Transform`/`LayoutNode` 扩展 skew 成员；通用精确仿射管线不变，剩余非目标移除 `skew`。
- `layout-tree-foundation`: 布局树公开新增 `skew_x_degrees`/`skew_y_degrees` 自身元数据，公开几何查询覆盖 `Affine2D::skew_degrees` 与奇异 skew 的有限确定结果。

## Impact

- `rgui-graphics-core`: 为 `Affine2D` 新增 `skew_degrees` 构造与有限数值规则；复用既有 `after`、`inverse`、`map_point`、`ConvexPolygon`，不改变 `Clip`/显示命令公开结构。
- `rgui-lang`: 扩展 `Transform::Skew`、`NormalizedStyle` 与 `LayoutNode` 自身 skew 字段；把最终视觉自身仿射分支扩展到 skew，保持布局、滚动、粘性、包含块与层叠输入不写回。
- `rgui-macros`: 扩展 `style!` 的 `TransformSpec::Skew`、参数解析、大小写/错误诊断与编译期展开；不引入运行期 CSS 解析器。
- `rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 继续消费现有局部几何、仿射、逆仿射和精确 `Clip`，新增 skew 双后端/命中/裁剪回归，不预期改变 GPU uniform 或 storage buffer 布局。
- 测试与文档: 新增 skew 编译通过/失败、矩阵/原点/祖先传播、奇异矩阵、精确裁剪/命中与 CPU/GPU 对比测试，并更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.17`。
