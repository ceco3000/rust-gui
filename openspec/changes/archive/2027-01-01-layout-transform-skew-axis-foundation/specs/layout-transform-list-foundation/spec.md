# layout-transform-list-foundation Specification

## REMOVED Requirements

### Requirement: 受限二维含矩阵 transform 列表公开模型与容量不变量（版本 1.19）
**Reason**: 1.20 允许 `skewX`/`skewY` 作为列表普通项，需保持固定五变体 `TransformFunction`、`TransformList` 容量与显式零不变量。
**Migration**: 改用下方“受限二维含 skewX/skewY/矩阵 transform 列表公开模型与容量不变量（版本 1.20）”。

### Requirement: 受限编译期含矩阵 transform 列表语法与诊断（版本 1.19）
**Reason**: 1.20 列表函数集合新增精确大小写且单 `deg` 参数的 `skewX`/`skewY`，旧拒绝矩阵和失效夹具需同步迁移。
**Migration**: 改用下方“受限编译期含 skewX/skewY/matrix transform 列表语法与诊断（版本 1.20）”。

### Requirement: 含矩阵列表组合顺序与单一原点仿射（版本 1.19）
**Reason**: `skewX`/`skewY` 必须作为既有 `Skew` 普通项参与 `F1 ∘ ... ∘ Fn`，与整表单一原点和 `parent ∘ own` 传播保持一致。
**Migration**: 改用下方“skewX/skewY/矩阵列表组合顺序与单一原点仿射（版本 1.20）”。

### Requirement: transform_list 矩阵元数据、存在性与布局隔离（版本 1.19）
**Reason**: 单 `skewX`/`skewY` 与多函数列表的 `transform_list`、旧 skew 字段投影、显式零存在性及布局输入隔离需明确且可测试。
**Migration**: 改用下方“transform_list 单轴切变/矩阵元数据、存在性与布局隔离（版本 1.20）”。

### Requirement: 含矩阵精确几何、奇异列表与显示命中不变量（版本 1.19）
**Reason**: 含 `skewX`/`skewY` 的列表与双轴 skew/矩阵/缩放组合后必须共享精确凸几何、奇异降级、显示与命中真值。
**Migration**: 改用下方“含 skewX/skewY/矩阵精确几何、奇异列表与显示命中不变量（版本 1.20）”。

### Requirement: 1.19 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.19）
**Reason**: 1.20 增加单轴切变列表回归、夹具迁移与文档证据，并将 `skewX`/`skewY` 从剩余非目标移除。
**Migration**: 改用下方“1.20 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.20）”。

## ADDED Requirements

### Requirement: 受限二维含 skewX/skewY/矩阵 transform 列表公开模型与容量不变量（版本 1.20）
`rgui_lang` SHALL 公开固定 8 项容量的 `TransformList`、五变体 `TransformFunction`、`Transform`、`Affine2D` 与 `Point`，不得为 `skewX`/`skewY` 新增变体或字段。`TransformList::new` SHALL 拒绝空与超限并保序归一；`skewX(a)`/`skewY(b)` MUST 映射为既有单轴 `Skew`，显式零与单位/零矩阵不得折叠。`Style.transform` 保持 `Option` 与最后声明覆盖。

#### Scenario: 安全构造含单轴切变与矩阵的 1、2、8 项列表并保序归一

- **WHEN** 使用 `TransformList::new` 分别传入 1、2、8 个含 `Skew`（含 `skewX`/`skewY` 展开值）、`Matrix` 与旧 `Translate`/`Scale`/`Rotate` 的混合项，并注入 `NaN`、无穷、负零、极端有限值与显式零/单位函数
- **THEN** 构造成功，长度为对应项数，`as_slice` 逐项等于按输入顺序规范化的函数；`skewX`/`skewY` 保持既有 `Skew` 单轴字段，有限角被钳制、非有限归零、负零归正零但不按周期改写，矩阵按既定规则归一，显式零单轴切变、单位/零矩阵仍作为显式函数存在，`Copy` 与 `PartialEq` 结果稳定

#### Scenario: 拒绝空列表与第 9 项并保持单函数兼容

- **WHEN** 传入空切片或 9 个含 `skewX`/`skewY`/矩阵函数构造列表，并分别构造 `Transform::Skew`（单轴与双轴）、旧单函数、`Transform::Matrix` 与程序化单元素 `TransformList`
- **THEN** 空切片返回 `Empty`、9 项返回 `TooMany`；旧四函数、`Transform::Matrix` 与单轴展开后的 `Transform::Skew` 字段及派生不变，单函数宏输入仍展开为旧单函数变体，单矩阵宏输入展开为 `Transform::Matrix`，程序化单元素含单轴/矩阵列表仍合法

### Requirement: 受限编译期含 skewX/skewY/matrix transform 列表语法与诊断（版本 1.20）
`style!` SHALL 在编译期严格解析 1 至 8 个 ASCII 空白分隔的既有函数及 `skewX(<angle>deg)`、`skewY(<angle>deg)`、`matrix(a, b, c, d, tx, ty)`；单轴函数 MUST 大小写精确且仅含一个有限 `deg` 参数，矩阵 MUST 严格小写且仅含六个有限十进制参数。任何非法语法 MUST 编译失败并给出含 `transform` 与出错函数或分隔语境的诊断；不得生成运行期解析与降级样式。

#### Scenario: 合法单轴切变、矩阵与混合列表在编译期展开

- **WHEN** `style!` 分别声明 `skewX(20deg)`、`skewY(-30.5deg)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translate(12px, -4.5px) skewX(20deg) matrix(1, 2, 3, 4, 5, 6) skewY(-10deg) rotate(45deg) skew(20deg, -10deg)`、`skewX`/`skewY` 位于首/中/尾的 2 至 8 项列表、显式 `skewX(0deg)`/`skewY(0deg)` 与单位/零矩阵及重复声明
- **THEN** 单函数展开为对应旧变体或 `Transform::Skew`/`Transform::Matrix`，多函数展开为有序 `Transform::List` 且单轴项为既有 `TransformFunction::Skew`、矩阵项为 `TransformFunction::Matrix`，未指定轴为 `0.0`，参数规范化符合规则，重复声明只保留最后一次，显式零/单位矩阵仍为 `Some`，编译产物不含运行期字符串解析器

#### Scenario: 非法单轴切变/矩阵列表分隔、层级、单位与数量在编译期失败

- **WHEN** 编译 `rotate(10deg), skewX(10deg)`、`skewX(10deg)translate(1px, 0)`、`translate(1px, 0) skewY(10deg),`、`skewX(10deg, 20deg)`、`skewY(10deg,)`、`skewX(10rad)`、`skewx(10deg)`、`SKEWY(10deg)`、`skewX (10deg)`、`matrix(1px, 0, 0, 1, 0, 0) skewX(10deg)`、`matrix(1, 0, 0, 1, calc(1), 0)`、`matrix(1, 0, 0, 1, 1e2, 0)`、`MATRIX(1, 0, 0, 1, 0, 0)`、`matrix3d(...)`、额外 token、畸形括号或 9 个含单轴切变/矩阵函数列表
- **THEN** 编译失败，诊断包含 `transform` 与 `skewX`/`skewY`/`matrix` 或列表分隔原因，不生成可执行规则、部分 AST 或运行期回退

### Requirement: skewX/skewY/矩阵列表组合顺序与单一原点仿射（版本 1.20）
任意含 `skewX`/`skewY`、矩阵或旧函数的列表 SHALL 严格按 `F1 ∘ ... ∘ Fn` 组合，最右函数先作用于点，不得重排、折叠或去重。`transform-origin` SHALL 仅对完整列表应用一次，后代仿射 SHALL 满足 `parent ∘ own`；组合复用 `Affine2D` 的 `f64` 精度与数值安全规则。

#### Scenario: skewX/skewY 与 translate/rotate/matrix/skew 的顺序影响最终位置

- **WHEN** 对同一局部点比较 `skewX(20deg) translate(10px, 0px)` 与反序、`skewY(-10deg) matrix(1, 2, 3, 4, 5, 6)` 与反序、`rotate(30deg) skewX(20deg) skewY(-10deg)` 与反序，并比较旧 `translate`/`rotate`/`skew` 列表
- **THEN** 各列表严格等于对应 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用，顺序不同的列表产生各自精确结果且未被重排，旧函数与矩阵列表语义不回归

#### Scenario: 原点只对完整含单轴切变列表应用一次并随祖先传播

- **WHEN** 列表为 `translate(10px, 0px) skewX(20deg) matrix(1, 2, 3, 4, 5, 6) rotate(90deg) skewY(-10deg)`、显式或不足时缺省 `transform-origin`，节点位于含 `skewX`/`skewY`/矩阵、scale 或 rotate 的祖先下
- **THEN** 自身矩阵等于 `T(origin) ∘ translate ∘ skewX ∘ matrix ∘ rotate ∘ skewY ∘ T(-origin)`，祖先下 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射

### Requirement: transform_list 单轴切变/矩阵元数据、存在性与布局隔离（版本 1.20）
`LayoutNode.transform_list` SHALL 仅记录自身规范化列表：缺省为 `None`，单函数、单矩阵与列表为保序 `Some`，并保留显式零项。单旧函数保留旧字段投影；单矩阵与任意列表旧标量字段回退默认值。存在性与上下文 SHALL 依 `Style.transform.is_some()` 判定，`skewX`/`skewY` 与矩阵 MUST NOT 改变正常流、定位、滚动、粘性或未缩放包含块输入。

#### Scenario: transform_list 保留单轴切变/矩阵顺序且旧字段按规则投影

- **WHEN** 分别布局缺省、仅原点、单旧函数 `scale(2)`、单 `skewX(12deg)`、单 `skewY(-7.5deg)`、显式 `skewX(0deg)`/`skewY(0deg)`、单矩阵 `matrix(1, 2, 3, 4, 5, 6)`、程序化单元素 `Skew` 列表、`translate(10px, 0px) skewX(20deg) skewY(-10deg)` 多函数列表、含矩阵列表与显式单位/零矩阵列表节点
- **THEN** 缺省与仅原点节点 `transform_list = None` 且不建立有效 transform；单 `skewX`/`skewY` 为保序单元素 `Some` 且旧字段按对应轴投影；单旧函数保持既有投影；单矩阵与任意 `Transform::List` 保留原顺序且旧字段为默认值；显式零仍为 `Some` 并建立原子层叠上下文与包含块候选

#### Scenario: 含单轴切变列表不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排 `skewX`/`skewY`/矩阵或旧函数，改变单轴切变角度、矩阵分量与 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 含 skewX/skewY/矩阵精确几何、奇异列表与显示命中不变量（版本 1.20）
非奇异含 `skewX`/`skewY`/双轴 skew/矩阵或旧函数列表 SHALL 输出有限精确 `local_to_final`、由本地盒映射的 `border_polygon`/`content_polygon`、视口与有效祖先裁剪精确凸交的 `clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随完整列表仿射变换。任一单轴切变与矩阵/零缩放/双轴 skew 项组合、列表组合或祖先传播后行列式为零、落入相对奇异阈值、溢出、非有限或退化时，公开几何 SHALL 有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中。`hit_test` SHALL 按 `stacking_order` 逆序执行精确裁剪→逆仿射→本地边框盒；显示、CPU/GPU 与无窗口交互 MUST 消费同一最终真值，不得重解析样式或仿射链，不新增后端特定单轴切变/矩阵/列表分支或 GPU uniform/storage 字段。

#### Scenario: 非奇异含单轴切变列表精确裁剪与命中

- **WHEN** 节点声明 `translate skewX matrix rotate skewY scale` 混合列表或位于 `skewX`/`skewY`、矩阵、旋转、非均匀缩放裁剪祖先下，查询变形 AABB 角外区域、裁剪边界内外点与逆仿射后本地边框盒边界点
- **THEN** 仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中；`skewX`/`skewY` 与其等价 `skew` 形式结果一致，CPU/GPU 在既有容差内渲染一致的单轴切变圆角/描边与精确裁剪边缘

#### Scenario: 含单轴切变列表奇异或组合后奇异一致降级

- **WHEN** 列表含 `skewX(30deg) skewY(60deg)`、零矩阵、零行列式矩阵、零缩放项、`skewX(20deg) scale(0)`、矩阵与旧函数组合奇异、单项极端溢出，或非奇异含单轴切变列表与祖先组合后落入相对奇异阈值，并有重叠可见节点
- **THEN** 该节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示无其命令且命中返回下方可见节点或空，重复布局/命中结果逐项一致且无 panic

### Requirement: 1.20 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.20）
含单轴切变与矩阵列表的构造、归一、仿射与几何 SHALL 结果有限、确定、无 panic 并拒绝非法容量；实现 SHALL 完成回归、迁移三组旧夹具、给出成熟库评估与真实验证证据，并更新文档至 1.20。`skewX`/`skewY` 不再是剩余非目标，其他未列能力保持非目标。

#### Scenario: 1.19 基线与含单轴切变列表完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata、diff 与目标体积检查，并回归旧无变换/四函数/双轴 skew/matrix/1.19 列表夹具和新增/迁移的单轴切变列表夹具
- **THEN** 1.19 基线不回归，新增单轴切变列表编译期、分量归一、顺序、原点、元数据、布局隔离、奇异、显示与双后端测试全部通过，文档准确记录 1.20 公开模型、语法、成熟库评估、剩余非目标与真实命令结果

#### Scenario: 文档准确记录 1.20 单轴切变列表边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明 `skewX`/`skewY` 可作为 1 至 8 项空白分隔列表任意位置的普通项、展开为既有 `TransformFunction::Skew`、列表顺序与单次原点、`LayoutNode.transform_list` 与旧字段投影、奇异不变量、局部 SDF、CPU/GPU 兼容、夹具迁移、真实命令结果与剩余非目标，且不再把 `skewX`/`skewY` 列为未实现
