# Change: 建立受限静态二维 skewX/skewY 单轴切变语法基础

## Why

版本 `1.19` 已完成受限静态二维 `translate`、`scale`、`rotate`、`skew`、`matrix(...)`、1 至 8 项有序 `transform` 列表、单一 `transform-origin`、公开 `Affine2D`、精确凸裁剪、逆仿射命中与 CPU/GPU 局部空间 SDF。当前 `style!` 仍将 `skewX(...)`/`skewY(...)` 作为非法别名拒绝，无法用标准单轴切变函数直接表达“仅 x 轴切变”或“仅 y 轴切变”。

本轮推进版本 `1.20`：在 `style!` 编译期严格接受小写 `skewX(<angle>deg)` 与 `skewY(<angle>deg)`，并复用现有公开 `Transform::Skew` 与 `TransformFunction::Skew`，分别展开为 `x_degrees = a, y_degrees = 0.0` 和 `x_degrees = 0.0, y_degrees = b`。不新增枚举变体、几何类型、后端字段或依赖，完整继承 1.19 的列表顺序、原点、祖先传播、奇异降级、精确裁剪、命中与双后端语义。

## What Changes

- 扩展 `style!` 编译期 `transform` 语法：大小写敏感地接受 `skewX(<angle>deg)` 与 `skewY(<angle>deg)`，函数名与 `(` 之间不得有空白，恰好包含 1 个逗号分隔的角度参数；角度复用现有 `skew` 十进制规则，仅允许可选 `+`/`-`、ASCII 数字、至多一个小数点和紧邻的小写 `deg`。
- `skewX(a)` SHALL 在单函数语境展开为 `Transform::Skew { x_degrees: a, y_degrees: 0.0 }`，在列表中展开为 `TransformFunction::Skew { x_degrees: a, y_degrees: 0.0 }`；`skewY(b)` 对应展开为 `Transform::Skew { x_degrees: 0.0, y_degrees: b }` 与 `TransformFunction::Skew { x_degrees: 0.0, y_degrees: b }`。不新增 `Transform`、`TransformFunction` 或 `TransformList` 变体，既有公开模型与派生保持兼容。
- 锁定等价语义：`skewX(a)` 与 `skew(a)`、`skew(a, 0)` 等价；`skewY(b)` 与 `skew(0, b)` 等价；两者可作为 1 至 8 项 ASCII 空白分隔列表中的普通项，保持 `F1 ∘ F2 ∘ ... ∘ Fn` 顺序，且单个函数或整表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，`local_to_final` 继续满足 `parent ∘ own`。
- 复用既有归一与仿射路径：公开/列表归一保持有限值钳制到 `±(f32::MAX / 4.0)`、非有限归 `0.0`、负零归正零且不按周期改写存储角；`Affine2D::skew_degrees` 保持 `f64` 中间精度、`[0, 180)` 周期、`0/45/135deg` 精确系数与 `90deg` 正向有限钳制。
- 保持节点元数据与存在性：单个 `skewX`/`skewY` 的 `transform_list` 为保序单元素 `Some`，旧字段 `skew_x_degrees`/`skew_y_degrees` 按对应单函数投影；多函数列表保留原始顺序且旧标量字段按既有规则回退默认值；显式 `skewX(0deg)`/`skewY(0deg)` 保持 `Some` 与有效 transform 身份，仅 `transform-origin` 仍不构成有效 transform。
- 保持精确几何、奇异与双后端不变量：非奇异结果复用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部空间圆角/描边 SDF；单轴切变与双轴 `skew`、缩放、矩阵或祖先组合后奇异、近奇异、映射溢出或退化时，沿用不可逆、不可见、无显示命令、不可命中、有限确定且无 panic 的语义，不新增后端分支、GPU uniform/storage 字段或依赖。
- 严格拒绝非法语法：错误大小写（含 `skewx`/`skewy`/`SKEWX`/`SkewX`）、其他单位（`rad`/`turn`/`grad`/`%`/大写 `DEG`）、`calc()`/表达式、科学计数法、非有限值、空/缺失/额外逗号参数、多参数、嵌套或畸形括号、函数名与 `(` 空白、错误列表分隔、无空白相邻函数、额外 token 与第 9 项均 MUST 编译失败并保留 `transform` 与 `skewX`/`skewY` 或列表语境。
- 迁移现有失效测试：不再把 `skewX`/`skewY` 当作非法别名；将 `style_transform_skew_x_alias.rs/.stderr`、`style_transform_skew_y_alias.rs/.stderr` 与 `style_transform_list_invalid_function.rs/.stderr` 改为真正不支持的函数样本，并新增 `skewX`/`skewY` 合法与非法编译期测试矩阵。
- 实现并验证后更新语言、布局几何、架构、框架蓝图与验证文档至 `1.20`，移除“skewX/skewY 未实现”描述并记录真实命令、夹具迁移、成熟库评估与剩余非目标。明确排除 `matrix3d`、三维/透视、百分比/`calc()`、`rad`/`turn`/`grad`、动画、`clip-path`、完整 CSS transform、grid、文本测量、增量布局、运行期 CSS/几何解析器、新依赖、`unsafe`、JIT 与 tracing GC。

## Capabilities

### New Capabilities

- `layout-transform-skew-axis-foundation`: 定义版本 `1.20` 的受限编译期 `skewX(...)`/`skewY(...)` 单轴切变语法、到既有 `Skew` 公开模型的映射、与 `skew(...)` 的语义等价、列表/原点/祖先传播、元数据存在性、数值与奇异安全、精确几何/显示/命中/CPU/GPU 兼容及验证边界。

### Modified Capabilities

- `compile-time-language`: 在 `style!` 编译期函数集合中加入大小写敏感的 `skewX`/`skewY`，更新合法/非法诊断矩阵、透明样式传递与版本 `1.20` 文档证据。
- `layout-transform-skew-foundation`: 将 `skewX`/`skewY` 从拒绝矩阵移入支持范围，明确其展开为既有 `Skew` 单函数或列表项且不改变既有 `skew` 数值与几何语义。
- `layout-transform-list-foundation`: 允许 `skewX`/`skewY` 作为 1 至 8 项列表普通项并保留顺序、容量、单一原点、编译诊断与 `skew` 组合回归。
- `layout-transform-translate`: 更新编译期 `transform` 函数集合与列表展开契约，明确 `skewX`/`skewY` 展开为既有 `Skew` 并继续遵守平移、存在性与双后端不变量。
- `layout-transform-rotate-affine`: 更新编译期函数与角度规则，覆盖 `skewX`/`skewY` 单参数角度、列表项展开、仿射/裁剪/命中/双后端回归与 `1.20` 文档证据。

## Impact

- `rgui-macros`: 扩展 `rgui-macros/src/css.rs` 的函数名白名单、`parse_transform_list` 与 `parse_transform` 单轴分支，复用既有 skew 角度解析和 `TransformSpec::Skew`，仅新增编译期解析与诊断，不引入运行期字符串解析。
- `rgui-lang`: 不新增公开枚举变体、字段或依赖；通过宏展开、既有 `Transform::Skew`/`TransformFunction::Skew`、归一化、布局自身仿射、`LayoutNode` 元数据、精确凸裁剪、逆仿射命中与局部 SDF 路径承接新语法，并新增/迁移 API、宏、布局与 UI 编译测试。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增几何类型、依赖、GPU uniform/storage 字段或后端分支，继续消费同一最终 `Affine2D`、精确 `Clip` 与显示列表，并增加 `skewX`/`skewY` 与既有 `skew` 等价性及双后端回归。
- 测试与文档: 新增 `skewX`/`skewY` 编译通过/失败、API 映射、列表顺序与容量、单一原点、祖先传播、元数据、奇异/极端、精确裁剪/命中与 CPU/GPU 对比测试；迁移三组旧失效夹具；实现验证通过后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.20`。
