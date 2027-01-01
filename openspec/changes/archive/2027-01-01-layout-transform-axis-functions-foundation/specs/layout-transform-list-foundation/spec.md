# layout-transform-list-foundation Specification

## REMOVED Requirements

### Requirement: 受限二维含 skewX/skewY/矩阵 transform 列表公开模型与容量不变量（版本 1.20）
**Reason**: 1.21 允许四个轴函数作为列表普通项，需保持既有 `TransformFunction` 五变体、固定容量、单参数 `scale(a)` 映射与显式零不变量。
**Migration**: 改用下方“受限二维含 translateX/translateY/scaleX/scaleY/矩阵 transform 列表公开模型与容量不变量（版本 1.21）”。

### Requirement: 受限编译期含 skewX/skewY/matrix transform 列表语法与诊断（版本 1.20）
**Reason**: 1.21 列表函数集合新增 `translateX`/`translateY`/`scaleX`/`scaleY`，需更新严格语法、完整拒绝矩阵与诊断。
**Migration**: 改用下方“受限编译期含轴函数/matrix transform 列表语法与诊断（版本 1.21）”。

### Requirement: skewX/skewY/矩阵列表组合顺序与单一原点仿射（版本 1.20）
**Reason**: 四个轴函数必须作为既有 `Translate`/`Scale` 普通项参与 `F1 ∘ ... ∘ Fn`，与整表单一原点和 `parent ∘ own` 传播保持一致。
**Migration**: 改用下方“轴函数/矩阵列表组合顺序与单一原点仿射（版本 1.21）”。

### Requirement: transform_list 单轴切变/矩阵元数据、存在性与布局隔离（版本 1.20）
**Reason**: 单轴 translate/scale 函数及多函数列表的 `transform_list`、旧字段投影、显式零存在性与布局输入隔离需明确且可测试。
**Migration**: 改用下方“transform_list 轴函数/矩阵元数据、存在性与布局隔离（版本 1.21）”。

### Requirement: 含 skewX/skewY/矩阵精确几何、奇异列表与显示命中不变量（版本 1.20）
**Reason**: 含新轴函数的列表与旧函数/缩放/矩阵/祖先组合后必须共享精确凸几何、奇异降级、显示与命中真值。
**Migration**: 改用下方“含轴函数/矩阵精确几何、奇异列表与显示命中不变量（版本 1.21）”。

### Requirement: 1.20 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.20）
**Reason**: 1.21 增加轴函数列表回归、等价关系、夹具复查与文档证据，并保持既有列表及双后端基线兼容。
**Migration**: 改用下方“1.21 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.21）”。

## ADDED Requirements

### Requirement: 受限二维含 translateX/translateY/scaleX/scaleY/矩阵 transform 列表公开模型与容量不变量（版本 1.21）
`rgui_lang` SHALL 公开固定 8 项容量的 `TransformList`、五变体 `TransformFunction`、`Transform`、`Affine2D` 与 `Point`，不得为四个轴函数新增变体或字段。`TransformList::new` SHALL 拒绝空与超限并保序归一；`translateX(a)`/`translateY(b)` MUST 映射为既有 `TransformFunction::Translate { x: a, y: 0.0 }`/`{ x: 0.0, y: b }`，`scaleX(a)`/`scaleY(b)` MUST 映射为既有 `TransformFunction::Scale { x: a, y: 1.0 }`/`{ x: 1.0, y: b }`，单参数 `scale(a)` MUST 保持 `(a, a)`；显式零与单位/零矩阵不得折叠。`Style.transform` 保持 `Option` 与最后声明覆盖。

#### Scenario: 安全构造含轴函数与矩阵的 1、2、8 项列表并保序归一

- **WHEN** 使用 `TransformList::new` 分别传入 1、2、8 个含 `Translate`、`Scale`（含四个轴函数展开值）、`Matrix`、`Rotate`、`Skew` 的混合项，并注入 `NaN`、无穷、负零、极端有限值与显式零/单位函数
- **THEN** 构造成功，长度为对应项数，`as_slice` 逐项等于按输入顺序规范化的函数；轴函数保持既有 `Translate`/`Scale` 单轴字段，平移非有限归零/有限钳制/负零归正零，缩放非有限归 `1.0`/有限钳制/负零归正零，矩阵按既定规则归一，显式零轴函数、单位/零矩阵仍作为显式函数存在，`Copy` 与 `PartialEq` 结果稳定

#### Scenario: 拒绝空列表与第 9 项并保持单函数兼容

- **WHEN** 传入空切片或 9 个含四个轴函数/矩阵的列表构造 `TransformList`，并分别构造 `Transform::Translate`、`Transform::Scale`、旧单函数、`Transform::Matrix` 与程序化单元素 `TransformList`
- **THEN** 空切片返回 `Empty`、9 项返回 `TooMany`；既有变体、字段、派生与单函数宏展开保持兼容，程序化单元素含轴函数/矩阵列表仍合法

### Requirement: 受限编译期含轴函数/matrix transform 列表语法与诊断（版本 1.21）
`style!` SHALL 在编译期严格解析 1 至 8 个 ASCII 空白分隔的既有函数、`translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`、`matrix(a, b, c, d, tx, ty)`；四个轴函数 MUST 大小写精确、紧邻 `(` 且仅含一个无逗号有限参数，`translateX`/`translateY` 复用可选 `px` 的坐标规则，`scaleX`/`scaleY` 复用禁止单位的十进制规则，矩阵 MUST 严格小写且仅含六个有限十进制参数。任何非法语法 MUST 编译失败并给出含 `transform` 与出错函数或分隔语境的诊断；不得生成运行期解析与降级样式。

#### Scenario: 合法轴函数、矩阵与混合列表在编译期展开

- **WHEN** `style!` 分别声明 `translateX(12px)`、`translateY(-4.5px)`、`scaleX(2)`、`scaleY(-0.5)`、`matrix(1, 0, 0, 1, 10, -4.5)`、四函数位于首/中/尾且与 `translate`/`scale`/`rotate`/`skewX`/`skewY`/矩阵混合的 2 至 8 项列表、显式零/单位轴函数与重复声明
- **THEN** 单函数展开为对应既有变体，多函数展开为有序 `Transform::List` 且各项为既有 `TransformFunction`，轴函数未指定轴为 `0.0`/`1.0`，参数规范化符合规则，重复声明只保留最后一次，显式零/单位值仍为 `Some`，编译产物不含运行期字符串解析器

#### Scenario: 非法轴函数/矩阵列表分隔、层级、单位与数量在编译期失败

- **WHEN** 编译 `rotate(10deg), translateX(10px)`、`translateX(10px)scaleY(2)`、`translateY(10px) scaleX(2),`、`translateX(10px, 20px)`、`scaleY(2,)`、`translateX(10%)`、`translateY(10em)`、`scaleX(2px)`、`translatex(10px)`、`SCALEY(2)`、`scaleX (2)`、`calc()`/表达式/指数/非有限值、畸形括号、`matrix3d(...)`、额外 token 或 9 个含轴函数/矩阵的列表
- **THEN** 编译失败，诊断包含 `transform` 与对应轴函数/矩阵或列表分隔原因，不生成可执行规则、部分 AST 或运行期回退

### Requirement: 轴函数/矩阵列表组合顺序与单一原点仿射（版本 1.21）
任意含 `translateX`/`translateY`/`scaleX`/`scaleY`、矩阵或旧函数的列表 SHALL 严格按 `F1 ∘ ... ∘ Fn` 组合，最右函数先作用于点，不得重排、折叠或去重。`translateX(a)` SHALL 等价于 `translate(a, 0)`，`translateY(b)` SHALL 等价于 `translate(0, b)`，`scaleX(a)` SHALL 等价于 `scale(a, 1)`，`scaleY(b)` SHALL 等价于 `scale(1, b)`，单参数 `scale(a)` 保持 `(a, a)`。`transform-origin` SHALL 仅对完整列表应用一次，后代仿射 SHALL 满足 `parent ∘ own`；组合复用 `Affine2D` 的 `f64` 精度与数值安全规则。

#### Scenario: 轴函数与 translate/rotate/scale/matrix 顺序相关组合

- **WHEN** 比较 `translateX(20px) scaleY(2) rotate(30deg)` 与反序、`scaleX(2) translateY(10px) matrix(1, 0, 0, 1, 5, 0)` 与反序，使用缺省与显式原点并置于轴函数/旋转/矩阵祖先下
- **THEN** 每种顺序严格等于其 `F1 ∘ F2 ∘ F3` 结果且最右项先作用，整表仅围绕本地原点应用一次，子节点 `local_to_final = parent ∘ own`，顺序不同得到符合各自公式的不同结果

#### Scenario: 显式零/单位轴函数列表不折叠且保持单函数兼容

- **WHEN** 声明 `translateX(0px)`、`translateY(0px)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、`translateX(0px) scaleY(1)`、`scaleX(1) translateY(0px)` 与程序化单元素列表
- **THEN** 单函数仍展开既有单函数变体，多函数保留原顺序与所有显式项，程序化单元素列表合法，单位项不折叠，零轴缩放保持奇异身份

### Requirement: transform_list 轴函数/矩阵元数据、存在性与布局隔离（版本 1.21）
缺省与仅 `transform-origin` 节点的 `transform_list` SHALL 为 `None` 且不建立有效 transform；单 `translateX`/`translateY` SHALL 为保序单元素 `Some` 且旧 translate 字段按对应轴投影，单 `scaleX`/`scaleY` SHALL 为保序单元素 `Some` 且旧 scale 字段按对应轴投影；单旧函数保持既有投影，单矩阵与任意 `Transform::List` 保留原顺序且旧标量字段回退默认值；显式零/单位轴函数仍为 `Some` 并建立原子层叠上下文与包含块候选。列表、参数与原点变化 MUST NOT 改变正常流、尺寸、定位、滚动、粘性、包含块求解或 `source_path`。

#### Scenario: 单轴函数与多函数列表元数据、显式零身份

- **WHEN** 布局缺省、仅原点、单 `translateX`/`translateY`、单 `scaleX`/`scaleY`、显式零/单位轴函数、单矩阵、程序化单元素列表、混合多函数列表节点
- **THEN** 缺省与仅原点节点 `transform_list = None`；单轴函数为单元素 `Some` 且旧字段精确投影；矩阵与多函数列表保序且旧字段为默认值；显式零/单位仍为 `Some` 并建立有效 transform 身份

#### Scenario: 含轴函数列表不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排轴函数/矩阵/旧函数，改变轴函数参数、矩阵分量与 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 含轴函数/矩阵精确几何、奇异列表与显示命中不变量（版本 1.21）
非奇异含四个轴函数、双轴函数、矩阵或旧函数列表 SHALL 输出有限精确 `local_to_final`、由本地盒映射的 `border_polygon`/`content_polygon`、视口与有效祖先裁剪精确凸交的 `clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随完整列表仿射变换。`scaleX(0)`/`scaleY(0)` 与矩阵/缩放/切变项组合、列表组合或祖先传播后行列式为零、落入相对奇异阈值、溢出、非有限或退化时，公开几何 SHALL 有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中。`hit_test` SHALL 按 `stacking_order` 逆序执行精确裁剪→逆仿射→本地边框盒；显示、CPU/GPU 与无窗口交互 MUST 消费同一最终真值，不得重解析样式或仿射链，不新增后端特定轴函数/矩阵/列表分支或 GPU uniform/storage 字段。

#### Scenario: 非奇异轴函数列表精确裁剪与命中

- **WHEN** 节点声明 `translateX(10px) scaleY(2) rotate(30deg) translateY(-5px) scaleX(0.5)` 混合列表或位于轴函数/矩阵/旋转/非均匀缩放裁剪祖先下，查询变形 AABB 角外区域、裁剪边界内外点与逆仿射后本地边框盒边界点
- **THEN** 仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中；轴函数与其等价 `translate`/`scale` 结果一致，CPU/GPU 在既有容差内渲染一致的圆角/描边与精确裁剪边缘

#### Scenario: 含轴函数列表奇异或组合后奇异一致降级

- **WHEN** 列表含 `scaleX(0)`、`scaleY(0)`、`scaleX(0) rotate(30deg)`、零矩阵、零行列式矩阵、`translateY(10px) scaleX(0)`、极值溢出，或非奇异轴函数列表与祖先组合后落入相对奇异阈值，并有重叠可见节点
- **THEN** 该节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示无其命令且命中返回下方可见节点或空，重复布局/命中结果逐项一致且无 panic

### Requirement: 1.21 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.21）
含轴函数与矩阵列表的构造、归一、仿射与几何 SHALL 结果有限、确定、无 panic 并拒绝非法容量；实现 SHALL 完成回归、复查旧夹具并仅在确认存在时迁移，给出成熟库评估与真实验证证据，并更新文档至 `1.21`，明确四个轴函数不再是剩余非目标，其他未列能力保持非目标。实现 MUST NOT 虚构轴函数旧夹具迁移。

#### Scenario: 1.20 基线与含轴函数列表完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata、diff 与目标体积检查，并回归旧无变换/四函数/双轴 skew/轴切变/matrix/1.20 列表夹具和新增轴函数列表夹具
- **THEN** 1.20 基线不回归，新增轴函数列表编译期、归一、顺序、原点、元数据、布局隔离、奇异、显示与双后端测试全部通过，夹具事实与仓库一致，文档准确记录 1.21 公开模型、语法、成熟库评估、剩余非目标与真实命令结果

#### Scenario: 文档准确记录 1.21 轴函数列表边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明四个轴函数可作为 1 至 8 项空白分隔列表任意位置的普通项、展开为既有 `TransformFunction::Translate`/`Scale`、映射与等价关系、列表顺序与单次原点、`LayoutNode.transform_list` 与旧字段投影、奇异不变量、局部 SDF、CPU/GPU 兼容、夹具复查结论、真实验证命令结果与剩余非目标，且不再把四函数列为未实现
