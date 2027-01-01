# layout-transform-list-foundation Specification

## REMOVED Requirements

### Requirement: 受限二维 transform 列表公开模型与容量不变量（版本 1.18）
**Reason**: 列表函数集合新增 `TransformFunction::Matrix`，需保留 1 至 8 项容量、顺序、归一与显式存在性并覆盖矩阵作为列表项。
**Migration**: 改用下方“受限二维含矩阵 transform 列表公开模型与容量不变量（版本 1.19）”。

### Requirement: 受限编译期 transform 列表语法与诊断（版本 1.18）
**Reason**: 编译期列表函数集合新增严格六参数 `matrix(...)`，需覆盖矩阵位于列表中任意位置的展开与拒绝矩阵诊断。
**Migration**: 改用下方“受限编译期含矩阵 transform 列表语法与诊断（版本 1.19）”。

### Requirement: 列表组合顺序与单一原点仿射（版本 1.18）
**Reason**: 矩阵作为普通仿射项参与 `F1 ∘ ... ∘ Fn`，且完整列表只应用一次原点，需验证矩阵顺序差异与祖先传播。
**Migration**: 改用下方“含矩阵列表组合顺序与单一原点仿射（版本 1.19）”。

### Requirement: transform_list 元数据、存在性与布局隔离（版本 1.18）
**Reason**: `LayoutNode.transform_list` 与旧字段投影需区分单旧函数、单矩阵和任意 `Transform::List`，并保留矩阵项存在性与布局隔离。
**Migration**: 改用下方“transform_list 矩阵元数据、存在性与布局隔离（版本 1.19）”。

### Requirement: 精确几何、奇异列表与显示命中不变量（版本 1.18）
**Reason**: 含矩阵列表的精确凸几何、可见性、无命令与不可命中不变量需覆盖零行列式、近奇异、溢出及组合后退化。
**Migration**: 改用下方“含矩阵精确几何、奇异列表与显示命中不变量（版本 1.19）”。

### Requirement: 1.18 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.18）
**Reason**: 1.19 需增加矩阵列表回归、数值安全、成熟库评估与文档证据，并从剩余非目标移除受限二维矩阵。
**Migration**: 改用下方“1.19 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.19）”。

## ADDED Requirements

### Requirement: 受限二维含矩阵 transform 列表公开模型与容量不变量（版本 1.19）
`rgui_lang` SHALL 重导出 `MAX_TRANSFORM_FUNCTIONS = 8`、五变体 `TransformFunction`、固定 `TransformList`、`TransformListError`、`Transform`、`Affine2D` 与 `Point`；`Transform` 和 `TransformFunction` 新增同字段 `Matrix { a, b, c, d, tx, ty }` 并保留旧四变体与 `List`，值类型保持 `Debug + Clone + Copy + PartialEq`。`TransformList::new` SHALL 拒绝空（`Empty`）与超 8 项（`TooMany`），合法项保序并提供 `len`/`is_empty`/`as_slice`。矩阵项按有限分量钳制、`a`/`d` 非有限归 `1.0`、其余非有限归 `0.0` 与负零归正零归一；显式单位/零矩阵不折叠，`Style.transform` 保持 `Option` 与最后声明整体替换。

#### Scenario: 安全构造含矩阵的 1、2、8 项列表并保序归一

- **WHEN** 使用 `TransformList::new` 分别传入 1、2、8 个含 `Matrix` 与旧 `Translate`/`Scale`/`Rotate`/`Skew` 的混合项，并注入 `NaN`、无穷、负零、极端有限值与显式单位/零矩阵
- **THEN** 构造成功，长度为对应项数，`as_slice` 逐项等于按输入顺序规范化的函数；矩阵有限分量被钳制、非有限按 `a`/`d` 为 `1.0` 与其他为 `0.0` 归一、负零归正零，单位/零矩阵仍作为显式函数存在，`Copy` 与 `PartialEq` 结果稳定

#### Scenario: 拒绝空列表与第 9 项并保持单矩阵/单函数兼容

- **WHEN** 传入空切片或 9 个含矩阵函数构造列表，并分别构造 `Transform::Matrix`、旧单函数与程序化单元素 `TransformList`
- **THEN** 空切片返回 `Empty`、9 项返回 `TooMany`；旧四函数与 `Transform::Matrix` 字段及派生不变，单函数宏输入仍展开为旧单函数变体，单矩阵宏输入展开为 `Transform::Matrix`，程序化单元素含矩阵列表仍合法

### Requirement: 受限编译期含矩阵 transform 列表语法与诊断（版本 1.19）
`style!` SHALL 大小写敏感地在编译期解析 `transform`：去除首尾 ASCII 空白后为 1 至 8 个 ASCII 空白分隔的 `translate`、`scale`、`rotate`、`skew` 与 `matrix` 调用，函数名与 `(` 间无空白，内部参数复用既有单函数规则；`matrix(a, b, c, d, tx, ty)` MUST 严格小写且恰有 6 个有限十进制参数，每项去外围 ASCII 空白后仅允许可选 `+`/`-`、ASCII 数字与至多一个小数点且至少含一个数字，禁止单位、百分比、`calc()`/表达式、科学计数法、非有限值。违规分隔、逗号、括号层级、参数/单位/数值、错误大小写、`matrix3d`、`skewX`/`skewY`、额外 token 或第 9 项 MUST 编译失败并定位含 `transform` 与 `matrix`/出错函数或列表分隔语境的诊断，不得生成运行期解析、降级或部分样式。

#### Scenario: 合法单矩阵与含矩阵列表在编译期展开

- **WHEN** `style!` 分别声明 `matrix(1, 0, 0, 1, 10, -4.5)`、`translate(12px, -4.5px) matrix(1, 2, 3, 4, 5, 6) rotate(45deg) skew(20deg, -10deg)`、矩阵位于首/中/尾的 2 至 8 项列表、显式单位/零矩阵与重复声明
- **THEN** 单矩阵展开为 `Transform::Matrix`，多函数展开为有序 `Transform::List` 且矩阵项为 `TransformFunction::Matrix`，矩阵与旧函数参数规范化符合规则，重复声明只保留最后一次，显式单位/零矩阵仍为 `Some`，编译产物不含运行期字符串解析器

#### Scenario: 非法矩阵列表分隔、层级与数量在编译期失败

- **WHEN** 编译 `rotate(10deg), matrix(1, 0, 0, 1, 0, 0)`、`matrix(1, 0, 0, 1, 0, 0)translate(1px, 0)`、`translate(1px, 0) matrix(1, 0, 0, 1, 0, 0),`、`matrix(1px, 0, 0, 1, 0, 0) rotate(10deg)`、`matrix(1, 0, 0, 1, calc(1), 0)`、`matrix(1, 0, 0, 1, 1e2, 0)`、`MATRIX(1, 0, 0, 1, 0, 0)`、`matrix3d(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1)`、额外 token、畸形括号或 9 个含矩阵函数列表
- **THEN** 编译失败，诊断包含 `transform` 与 `matrix` 或列表分隔原因，不生成可执行规则、部分 AST 或运行期回退

### Requirement: 含矩阵列表组合顺序与单一原点仿射（版本 1.19）
对含矩阵列表 `[F1, ..., Fn]`，自身列表仿射 SHALL 严格等于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右侧 `Fn` 先作用于点；实现 MUST 从 `Affine2D::IDENTITY` 开始按列表顺序执行 `acc = acc.after(function)`，矩阵映射为 `Affine2D { a, b, c, d, tx, ty }` 并作为普通项参与，不得逆序、重排或特殊折叠。`transform-origin` SHALL 仅对完整列表应用一次：`M_own = T(origin) ∘ M_list ∘ T(-origin)`，不得逐函数分别应用；缺省原点取本地未缩放边框盒中心，显式原点保持本地有限坐标。`local_to_final` SHALL 继续严格满足 `parent ∘ own`。所有组合 SHALL 复用 `Affine2D` 的 `f64` 中间精度、有限钳制、负零归一与相对奇异阈值；旧四函数列表语义 MUST NOT 回归。

#### Scenario: matrix 与 translate/rotate 的顺序影响最终位置

- **WHEN** 对同一局部点比较 `matrix(1, 2, 3, 4, 5, 6) translate(10px, 0px)` 与 `translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6)`，并比较旧 `translate`/`rotate` 列表
- **THEN** 各列表严格等于对应 `F1 ∘ F2`，最右函数先作用，矩阵与平移的不同顺序产生各自精确结果且未被重排，旧 `translate`/`rotate` 顺序差异保持 1.18 语义

#### Scenario: 原点只对完整含矩阵列表应用一次并随祖先传播

- **WHEN** 列表为 `translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) rotate(90deg) skew(20deg)`、显式或不足时缺省 `transform-origin`，节点位于含矩阵、scale 或 rotate 的祖先下
- **THEN** 自身矩阵等于 `T(origin) ∘ translate ∘ matrix ∘ rotate ∘ skew ∘ T(-origin)`，祖先下 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射

### Requirement: transform_list 矩阵元数据、存在性与布局隔离（版本 1.19）
`LayoutNode` SHALL 公开仅记录自身规范化完整列表的 `transform_list: Option<TransformList>`，不累计祖先：无 transform 为 `None`，单旧函数或单矩阵为单元素 `Some`，含矩阵多函数列表保序并保留显式单位/零矩阵项。仅单旧函数时旧标量字段沿用 1.18 规则；单矩阵与所有 `Transform::List`（包括程序化单元素列表）时全部旧标量字段回退默认值，不得由矩阵分量或旧字段反推有效性。有效 transform、原子层叠上下文与包含块候选 SHALL 仅依原始 `Style.transform.is_some()` 等既定条件判定；矩阵、列表、原点与祖先仿射 MUST NOT 写回正常流、flex、尺寸、margin/padding、滚动、粘性、相对偏移或未缩放包含块。

#### Scenario: transform_list 保留矩阵顺序且旧字段按单旧函数/矩阵/列表兼容

- **WHEN** 分别布局缺省、单旧函数 `scale(2)`、单矩阵 `matrix(1, 2, 3, 4, 5, 6)`、程序化单元素旧函数列表、含矩阵二函数列表、显式单位/零矩阵列表与仅 `transform-origin` 节点
- **THEN** 缺省与仅原点节点 `transform_list = None`；单旧函数为单元素列表且旧 `scale=(2,2)`；单矩阵为单元素列表且全部旧标量字段回退默认值；任意 `Transform::List` 保留原顺序且旧字段为默认值；显式单位/零矩阵列表为 `Some` 并建立原子层叠上下文与包含块候选

#### Scenario: 含矩阵列表不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排矩阵或旧函数，改变矩阵分量与 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 含矩阵精确几何、奇异列表与显示命中不变量（版本 1.19）
非奇异含矩阵列表 SHALL 输出有限精确 `local_to_final`、由本地盒映射的 `border_polygon`/`content_polygon`、视口与有效祖先裁剪精确凸交的 `clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随完整列表仿射变换。任一矩阵项、列表组合或祖先传播后行列式为零、落入相对奇异阈值、溢出、非有限或退化时，公开几何 SHALL 有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中。`hit_test` SHALL 按 `stacking_order` 逆序执行精确裁剪→逆仿射→本地边框盒；显示、CPU/GPU 与无窗口交互 MUST 消费同一最终真值，不得重解析样式或仿射链，不新增后端特定矩阵/列表分支或 GPU uniform/storage 字段。

#### Scenario: 非奇异含矩阵列表精确裁剪与命中

- **WHEN** 节点声明 `translate matrix rotate scale skew` 混合列表或位于矩阵、旋转、非均匀缩放裁剪祖先下，查询变形 AABB 角外区域、裁剪边界内外点与逆仿射后本地边框盒边界点
- **THEN** 仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中；CPU/GPU 在既有容差内渲染一致的矩阵变形圆角/描边与精确裁剪边缘

#### Scenario: 含矩阵列表奇异或组合后奇异一致降级

- **WHEN** 列表含零矩阵、零行列式矩阵、零缩放项、矩阵与旧函数组合奇异、单项极端溢出，或非奇异含矩阵列表与祖先组合后落入相对奇异阈值，并有重叠可见节点
- **THEN** 该节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示无其命令且命中返回下方可见节点或空，重复布局/命中结果逐项一致

### Requirement: 1.19 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.19）
含矩阵列表构造、归一、仿射、逆、映射、凸交与 AABB SHALL 使用 `f64` 中间精度，结果有限、负零归一、宽高非负、可重复且无 panic；空与超 8 项在构造边界拒绝，矩阵归一遵循既定规则。实现 SHALL 覆盖矩阵列表 API、语法、顺序/原点/传播、元数据、隔离、奇异/极端与双后端回归，保持 1.18 基线兼容；验证后 SHALL 更新语言、几何、架构、蓝图与验证文档至 `1.19`，记录成熟库评估、真实命令与夹具迁移。受限二维矩阵已支持，不再列为非目标；`matrix3d`、三维/透视、`calc()`、`clip-path`、动画、grid、文本、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 GC 仍为非目标。

#### Scenario: 1.18 基线与含矩阵列表完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata 与 diff 检查，并回归旧无变换/四函数/1.18 列表夹具和新增含矩阵列表夹具
- **THEN** 1.18 基线不回归，新增含矩阵列表编译期、分量归一、顺序、原点、元数据、布局隔离、奇异、显示与双后端测试全部通过，文档准确记录 1.19 公开模型、语法、成熟库评估、剩余非目标与真实命令结果

#### Scenario: 文档准确记录 1.19 含矩阵列表边界

- **WHEN** 核对语言、布局几何、架构、框架蓝图与验证文档
- **THEN** 文档准确说明 `matrix(...)` 可作为 1 至 8 项空白分隔列表任意位置的普通项、含矩阵 `TransformList` 顺序与单次原点、`LayoutNode.transform_list` 与单矩阵/任意列表旧字段回退、奇异不变量、局部 SDF、CPU/GPU 兼容、真实命令结果与剩余非目标
