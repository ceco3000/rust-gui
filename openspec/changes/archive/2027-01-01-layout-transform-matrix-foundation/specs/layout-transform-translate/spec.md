# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform::List、公开模型与兼容字段（版本 1.18）
**Reason**: 1.19 在 `Transform`/`TransformFunction` 新增六分量 `Matrix`，并明确单矩阵与含矩阵列表的节点元数据回退规则。
**Migration**: 改用下方“Transform::Matrix/List、公开模型与兼容字段（版本 1.19）”。

### Requirement: style! 编译期 transform 列表与单函数语法（版本 1.18）
**Reason**: `style!` 的受限函数集合新增六参数 `matrix(...)`，需覆盖单矩阵与含矩阵列表编译期展开及拒绝矩阵。
**Migration**: 改用下方“style! 编译期 matrix 与 transform 列表语法（版本 1.19）”。

### Requirement: translate/scale/rotate/skew 列表的仿射传播与布局隔离（版本 1.18）
**Reason**: 有序列表新增矩阵项，自身仿射与祖先传播需证明矩阵公式、单一原点和既有布局隔离。
**Migration**: 改用下方“matrix 与旧函数列表的仿射传播和布局隔离（版本 1.19）”。

### Requirement: 精确裁剪、局部显示、逆仿射命中与双后端（版本 1.18）
**Reason**: 精确裁剪、局部显示、逆仿射命中与 CPU/GPU 契约需覆盖非奇异矩阵及奇异/零行列式矩阵降级。
**Migration**: 改用下方“矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.19）”。

### Requirement: 版本 1.18 数值安全、兼容迁移与文档边界（版本 1.18）
**Reason**: 1.19 增加矩阵分量归一、穷尽匹配迁移与文档证据，同时保留 1.18 全量基线。
**Migration**: 改用下方“版本 1.19 数值安全、兼容迁移与文档边界（版本 1.19）”。

## ADDED Requirements

### Requirement: Transform::Matrix/List、公开模型与兼容字段（版本 1.19）
`rgui_lang` SHALL 重导出 `MAX_TRANSFORM_FUNCTIONS = 8`、五变体 `TransformFunction`、`TransformList`、`TransformListError`、`Transform` 与 `Affine2D`；`Transform` 和 `TransformFunction` 新增 `Matrix { a, b, c, d, tx, ty }`，保留旧四变体与 `List`，值类型保持 `Debug + Clone + Copy + PartialEq`。矩阵字段与归一规则 SHALL 与 `Affine2D` 同义。`Style.transform` 保持 `Option` 与最后声明覆盖；`LayoutNode` 保留旧字段并公开仅自身规范的 `transform_list`，单旧函数沿用旧投影，单矩阵及任意 `List` 旧标量字段回退默认值，同时继续公开最终仿射、精确多边形与保守 AABB。

#### Scenario: 单矩阵、含矩阵列表与旧函数公开模型及旧字段投影

- **WHEN** 分别构造 `Transform::Translate`、`Scale`、`Rotate`、`Skew`、`Matrix` 与含矩阵的 `Transform::List` 并布局
- **THEN** 旧单函数保留旧变体与对应字段投影；单矩阵及多函数列表 `transform_list` 保序为 `Some`，旧标量字段为 `(0,0)`、`(1,1)`、`0.0`、`0.0`、`0.0`；局部盒、仿射和三类多边形反映规范矩阵与祖先链

#### Scenario: 缺省、显式零、单位矩阵与旧单位函数可区分

- **WHEN** 分别声明缺省、旧显式零函数、`matrix(1, 0, 0, 1, 0, 0)`、`matrix(0, 0, 0, 0, 0, 0)` 与含单位矩阵的列表
- **THEN** 缺省 `Style.transform` 与 `transform_list` 为 `None`；其余均为 `Some` 并保留有效 transform 存在性，列表不折叠显式函数，单位矩阵自身仿射等于单位矩阵

### Requirement: style! 编译期 matrix 与 transform 列表语法（版本 1.19）
`style!` SHALL 大小写敏感地在编译期接受 1 至 8 个 ASCII 空白分隔的 `translate`、`scale`、`rotate(<angle>deg)`、`skew(<angle>deg[, <angle>deg])` 与 `matrix(a, b, c, d, tx, ty)`，并按最后声明整体覆盖为 `Option` 字面量。`matrix` MUST 严格小写且紧跟左括号，恰有 6 个有限十进制参数，仅允许可选符号、ASCII 数字、至多小数点与参数外围 ASCII 空白，不接受单位、百分比、`calc()`/表达式、指数、非有限值、空项、错误参数/括号/逗号/分隔或额外 token；旧函数参数规则保持。单矩阵展开 `Transform::Matrix`，多函数展开保序 `Transform::List` 且矩阵项为 `TransformFunction::Matrix`，不得引入运行期 CSS 解析器。

#### Scenario: 合法单矩阵与含矩阵列表声明展开

- **WHEN** `style!` 声明 `matrix(1, 0, 0, 1, 10, -4.5)`、`translate(12px, -4.5px)`、`matrix(1, 2, 3, 4, 5, 6) rotate(+90deg) skew(-0.5deg, +30deg)`、8 项含矩阵列表与重复 `transform` 声明
- **THEN** 单旧函数和单矩阵分别展开对应旧变体与 `Transform::Matrix`，多函数展开有序 `TransformList`，重复声明只保留最后一次且不追加旧列表，负零/角度规范化，编译产物无运行期源码解析

#### Scenario: 非法矩阵、分隔、参数与超限编译期失败

- **WHEN** 尝试编译 `matrix()`、5/7 个参数、空参数、`matrix(1px, 0, 0, 1, 0, 0)`、`matrix(1, 0, 0, 1, 10deg, 0)`、百分比、`calc()`、指数、`NaN`、大写、`matrix3d`、额外 token、`matrix(...), rotate(...)`、无空白相邻函数或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与 `matrix` 或列表分隔语境及具体原因，不生成运行期解析或降级样式

### Requirement: matrix 与旧函数列表的仿射传播和布局隔离（版本 1.19）
`matrix` SHALL 映射为 `Affine2D { a, b, c, d, tx, ty }` 并作为列表普通项按 `acc = acc.after(function)` 参与组合，保证最右函数先作用且不重排。单个 `Matrix` 与所有 `List` MUST 仅对完整变换应用一次 `T(origin) ∘ M ∘ T(-origin)`，缺省原点为本地未缩放边框盒中心、显式原点保持本地值；`local_to_final` 继续严格满足 `parent ∘ own`。矩阵、列表顺序、原点与祖先变化 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动、粘性输入、相对偏移或绝对/固定未缩放包含块；有效 transform（含显式单位/零矩阵）仍按原始 `Style.transform.is_some()` 建立原子层叠上下文与包含块候选。

#### Scenario: 矩阵顺序与原点、祖先链精确传播

- **WHEN** 比较 `matrix(1, 2, 3, 4, 5, 6) translate(10px, 0px)` 与反序组合，并将含矩阵列表置于旋转/缩放祖先下且使用缺省或显式原点
- **THEN** 两种顺序分别严格等于其 `F1 ∘ F2` 结果；自身先按列表顺序再围绕原点应用一次，后代 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射，布局输入逐项不变

#### Scenario: 矩阵存在性与固定边界保持

- **WHEN** 在固定路径上切换仅原点、单位矩阵、零矩阵、单旧函数与含矩阵混合列表祖先
- **THEN** 仅原点不构成有效 transform；单位/零/混合矩阵均建立候选并按未缩放 `content_box` 与最终仿射参与固定边界，无候选时才重置祖先滚动、位移、仿射与裁剪

### Requirement: 矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.19）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随矩阵/列表变换。`visible` SHALL 依据精确边框与裁剪正面积交集、正本地宽高及有效非奇异最终仿射判定，不得使用变形 AABB。显示命令 SHALL 保持局部几何与单一最终 `Affine2D`，圆角/描边通过既有逆仿射局部 SDF 随矩阵变形；命中 SHALL 按 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒。矩阵行列式为零、近奇异、溢出或与列表/祖先组合后不可逆时，节点不可见、无显示命令、不可命中；CPU/GPU 与无窗口交互共享同一最终真值且不新增后端字段。

#### Scenario: 矩阵显示与 AABB 角外误命中回归

- **WHEN** 对含反射/切变/非均匀缩放的矩阵与含矩阵混合列表生成显示列表，并查询变形 AABB 角外点、精确多边形内点、裁剪边界外点与零行列式矩阵点
- **THEN** 命令映射精确等于 `border_polygon` 而非 `border_box`；仅精确裁剪内且反仿射后位于本地边框内的点可命中，奇异矩阵无命令且不可命中

#### Scenario: 局部圆角描边与双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含单矩阵、含矩阵列表、矩阵祖先裁剪、局部圆角/描边与奇异矩阵命令的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面与逆仿射 SDF；两端在既有容差内一致，不可逆命令跳过，旧单函数与无变换基线不回归

### Requirement: 版本 1.19 数值安全、兼容迁移与文档边界（版本 1.19）
`TransformList::new` SHALL 拒绝空列表与超过 8 项，并对矩阵与旧函数逐项归一：矩阵有限分量钳制、`a`/`d` 非有限归 `1.0`、`b`/`c`/`tx`/`ty` 非有限归 `0.0`、负零归正零，旧函数保持既有规则；映射、组合、逆、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果有限、宽高非负且无 panic，重复布局确定。实现 SHALL 保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF、既有 `Transform` 字段与 GPU uniform/storage buffer 兼容，MUST NOT 新增后端矩阵字段；更新文档至 `1.19`，记录成熟库评估、真实证据与夹具迁移，保留 `matrix3d`、三维/透视、百分比/`calc()`、`clip-path`、动画与完整 CSS transform 等剩余非目标。

#### Scenario: 矩阵非有限、奇异、容量边界与重复布局

- **WHEN** 用空/9 项构造列表、注入非有限/极端矩阵与旧函数值、构造零行列式/近奇异/溢出及组合奇异并连续布局两次
- **THEN** 非法容量在构造边界返回错误；合法列表的行列式结果、公开矩阵/元数据/多边形/AABB/裁剪与命中有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均跳过

#### Scenario: 1.19 文档与实际证据一致

- **WHEN** 核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档准确说明 matrix 六参数语法、公开模型、分量归一、列表顺序/单一原点、`transform_list` 与旧字段回退、布局隔离、局部 SDF、GPU 兼容及全部剩余非目标，测试与命令结果来自实际执行
