# Change: 建立受限静态二维 matrix 仿射矩阵基础

## Why

版本 `1.18` 已具备受限单函数 `translate`、`scale`、`rotate`、`skew`、1 至 8 项有序 `transform` 列表、单一 `transform-origin`、公开 `Affine2D`、精确凸裁剪、`parent ∘ own` 传播、逆仿射命中及 CPU/GPU 局部空间 SDF。当前 `Transform`、`TransformFunction` 与 `style!` 仍无法直接表达任意受限二维仿射矩阵，无法声明同时含线性分量和位移的单个矩阵，也无法将矩阵作为有序列表中的普通仿射项参与组合。

本轮推进下一项独立的二维仿射能力：新增公开 `Transform::Matrix` 与 `TransformFunction::Matrix`，表达 `a/b/c/d/tx/ty` 六个二维仿射分量；在 `style!` 编译期严格解析小写 `matrix(a, b, c, d, tx, ty)`，并将矩阵作为单个函数或 1 至 8 项列表中的普通项，按既有 `F1 ∘ ... ∘ Fn` 顺序和单一原点语义执行。本能力继续复用现有 `Affine2D`、精确凸裁剪、逆仿射命中、显示列表与 CPU/GPU 管线，不引入完整 CSS transform 引擎、运行期解析器、新依赖或 `unsafe`。

## What Changes

- 在 `rgui_lang` 扩展公开 `Transform` 与 `TransformFunction`，新增 `Matrix { a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32 }`；保持既有变体/字段、`Debug + Clone + Copy + PartialEq`、`Style.transform: Option<Transform>` 与最后声明整体替换语义。矩阵字段语义与现有 `Affine2D` 一致：`x' = a*x + c*y + tx`、`y' = b*x + d*y + ty`。
- `TransformList` 容量仍为 8，`TransformFunction::Matrix` SHALL 可作为单元素、混合列表项或 8 项列表末项参与组合。构造时矩阵 `a/d` 非有限值归 `1.0`、`b/c/tx/ty` 非有限值归 `0.0`，所有有限分量钳制到 `±(f32::MAX / 4.0)`，负零归正零；显式单位矩阵仍保持 `Some`，不折叠或重排。
- 扩展 `style!` 编译期解析：支持严格小写 `matrix(...)`，恰好 6 个逗号分隔的有限十进制参数 `a, b, c, d, tx, ty`；可选正负号、ASCII 数字、至多一个小数点，允许参数外围 ASCII 空白，禁止单位、百分比、`calc()`/表达式、科学计数法、非有限值、缺失/额外参数、空项、嵌套或畸形括号、额外 token、大写函数名与 `matrix3d`。单函数展开 `Transform::Matrix`，列表中展开 `TransformFunction::Matrix`，仍受 1 至 8 项上限约束并保留属性/函数语境诊断。
- 锁定矩阵自身仿射与原点语义：单个矩阵 MUST 经过 `T(origin) ∘ M_matrix ∘ T(-origin)`，不得误走纯平移路径；作为列表项时先按既有顺序累积 `M_list = F1 ∘ ... ∘ Fn`（`matrix` 可位于任意位置），再仅对整表应用一次 `T(origin) ∘ M_list ∘ T(-origin)`；`local_to_final` 继续严格满足 `parent ∘ own`。
- `LayoutNode.transform_list` 保留单矩阵或多函数中的矩阵项及原始顺序；仅含单个矩阵或任何多函数列表时旧标量字段回退默认值 `(0, 0)`、`(1, 1)`、`0.0`、`0.0`、`0.0`。有效 transform、原子层叠上下文与包含块候选仍由原始 `Style.transform.is_some()` 判定，显式单位/零矩阵保持存在性。
- 矩阵自身、列表组合或与祖先组合后行列式为零、落入相对奇异阈值、映射非有限或几何退化时，`inverse()` MUST 为 `None`、`visible = false`、不生成显示命令、不可命中、无 panic、重复布局确定；非奇异矩阵继续使用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中与局部空间圆角/描边 SDF，不新增后端字段或分支。
- 新增 `layout-transform-matrix-foundation` 能力，并同步更新编译期语言、translate/list/scale/rotate/containment/tree/skew 能力的受影响规格与未来文档至 `1.19`。明确排除 `matrix3d`、三维、透视、百分比参数、`calc()`、动画、`clip-path`、完整 CSS transform、grid、文本测量、增量布局、运行期 CSS/几何解析器、新依赖、`unsafe`、JIT 与 tracing GC。

## Capabilities

### New Capabilities

- `layout-transform-matrix-foundation`: 定义版本 `1.19` 的受限静态二维 `matrix(...)` 公开模型、六参数编译期语法与拒绝矩阵、矩阵原点/列表组合、节点元数据兼容、奇异降级、精确几何、显示命中、CPU/GPU 一致性、数值安全与验证边界。

### Modified Capabilities

- `compile-time-language`: 将 `matrix(...)` 纳入受限 `transform` 编译期函数集合，保留旧函数和单/多函数展开兼容，并扩展合法与非法诊断矩阵。
- `layout-transform-translate`: 公开变换模型新增 `Transform::Matrix`/`TransformFunction::Matrix`；`transform_list` 保留矩阵项，单矩阵及多函数旧标量字段按默认投影。
- `layout-transform-scale-origin`: 明确单矩阵与含矩阵列表围绕本地未缩放 `transform-origin` 只应用一次，并继续证明布局、滚动与包含块求解隔离。
- `layout-transform-rotate-affine`: 精确仿射公开模型、精确凸裁剪、显示、局部 SDF、命中与 CPU/GPU 契约覆盖矩阵函数及奇异矩阵降级。
- `layout-transform-containment`: 有效 transform、原子层叠上下文与包含块候选覆盖 `Transform::Matrix` 和显式单位/零矩阵，求解仍不读取最终仿射。
- `layout-tree-foundation`: `LayoutNode` 公开真值、精确多边形、可见性与命中覆盖单个矩阵和含矩阵列表。
- `layout-transform-list-foundation`: 列表项集合新增 `TransformFunction::Matrix`，扩展容量、顺序、原点、奇异与精确几何回归。
- `layout-transform-skew-foundation`: 保留 skew 语义，并将受限二维 `matrix(...)` 从剩余非目标移除，明确混合列表中的矩阵项不改变既有层叠/裁剪/双后端边界。

## Impact

- `rgui-lang`: 扩展 `Transform`、`TransformFunction`、重导出、归一化、布局自身仿射、旧字段投影与 `LayoutNode.transform_list`；不改变 `Style.transform` 字段类型。
- `rgui-macros`: 扩展 `TransformSpec` 与 `parse_transform` 支持单矩阵，复用现有列表扫描与 `parse_plain_decimal` 解析六个参数并补充错误诊断；不引入运行期字符串解析。
- `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 与 `rgui-runtime`: 不新增几何类型、依赖、GPU uniform/storage 字段或后端矩阵分支，继续消费最终 `Affine2D`、精确 `Clip` 与显示列表，并增加矩阵映射、精确裁剪/命中及 CPU/GPU 回归。
- 测试与文档: 新增矩阵 API、编译通过/失败、原点/列表/祖先传播、节点元数据、奇异/退化、精确裁剪/命中与 CPU/GPU 对比测试；实现验证通过后更新语言、几何、架构、框架蓝图与验证文档至 `1.19`。
