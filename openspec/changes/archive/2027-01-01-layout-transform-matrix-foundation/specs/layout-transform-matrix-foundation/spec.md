# layout-transform-matrix-foundation Specification

## Purpose
定义版本 `1.19` 的受限静态二维 `matrix(...)` 仿射矩阵基础：在既有 translate、scale、rotate、skew 与 1 至 8 项有序列表模型上增加六分量二维矩阵公开模型与严格编译期语法，按 `Affine2D` 字段公式形成单一最终仿射、围绕完整变换只应用一次 `transform-origin`，并让祖先传播、精确凸裁剪、奇异矩阵不可见/不可命中、局部 SDF、显示列表与 CPU/GPU 或交互查询共享同一最终几何真值，同时保持布局与包含块求解不写回。

## ADDED Requirements

### Requirement: 受限二维 matrix 公开模型与分量归一（版本 1.19）
`rgui_lang` SHALL 在 `Transform` 与 `TransformFunction` 新增并重导出 `Matrix { a, b, c, d, tx, ty }`，保留既有四函数、`Transform::List`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformList`、`TransformListError` 与 `Affine2D`。矩阵字段 MUST 与 `Affine2D` 同义；列表构造与布局归一 SHALL 钳制有限分量、非有限按 `a`/`d` 归 `1.0` 与其他归 `0.0`、负零归正零，且不得折叠显式单位/零矩阵。公开值类型保持 `Debug + Clone + Copy + PartialEq`，`Style.transform` 保持 `Option` 与最后声明整体替换。

#### Scenario: 程序化构造单矩阵与含矩阵列表并保序归一

- **WHEN** 使用 `Transform::Matrix`、`TransformFunction::Matrix` 与 `TransformList::new` 构造单矩阵、1/2/8 项含矩阵列表，并注入 `NaN`、无穷、负零、极大/极小有限值与显式单位/零矩阵
- **THEN** 既有变体与字段保持兼容，新变体保持 `Copy`/`PartialEq`；合法列表长度与 `as_slice` 顺序等于输入顺序，有限分量被钳制、非有限按 `a`/`d` 为 `1.0` 与其他为 `0.0` 归一、负零归正零，单位/零矩阵仍作为显式函数存在

#### Scenario: 列表容量边界与旧函数兼容

- **WHEN** 向 `TransformList::new` 传入空切片、1/2/8 项混合矩阵与旧四函数、9 项含矩阵输入，并依次穷尽匹配 `Transform` 与 `TransformFunction`
- **THEN** 空切片返回 `Empty`、9 项返回 `TooMany`，1/2/8 项成功且矩阵可位于任意位置；所有既有四个变体、字段、`List` 与派生不回归，workspace 穷尽匹配补齐 `Matrix`

### Requirement: 编译期 matrix 六参数语法与完整拒绝矩阵（版本 1.19）
`style!` SHALL 大小写敏感地在编译期解析 `transform` 中的 `matrix(a, b, c, d, tx, ty)`：函数名严格小写且与 `(` 紧邻，恰好 6 个逗号分隔参数，每项去外围 ASCII 空白后允许可选 `+`/`-`、ASCII 数字与至多一个小数点且至少含一个数字，必须解析为有限 `f32`，不接受任何单位或非十进制形式。矩阵 MUST 可作为单函数或 1 至 8 项 ASCII 空白分隔列表中的普通项；旧四函数规则保持兼容。非法参数数量、空项、缺失/额外逗号、单位、`%`、`calc()`/表达式、嵌套或畸形括号、指数、非有限值、大写、`matrix3d`、额外 token、错误列表分隔或第 9 项 MUST 编译失败并保留 `transform` 与 `matrix` 或列表分隔语境，不得生成降级值或运行期解析。

#### Scenario: 合法单矩阵与混合列表在编译期展开

- **WHEN** `style!` 分别声明 `matrix(1, 0, 0, 1, 10, -4.5)`、带不同参数外围 ASCII 空白的矩阵、`translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) rotate(30deg)`、含矩阵的 8 项列表、显式单位/零矩阵与重复 `transform` 声明
- **THEN** 单函数展开为 `Some(Transform::Matrix { ... })`，多函数展开为保序 `Transform::List` 且矩阵项为 `TransformFunction::Matrix { ... }`，参数负零归正零，重复声明只保留最后一次；显式单位/零矩阵仍为 `Some`，编译产物不含运行期矩阵字符串解析

#### Scenario: 非法 matrix 语法在编译期失败

- **WHEN** 尝试编译 `matrix()`、少于或多于 6 个参数、空参数、尾随/双逗号、缺失逗号、`matrix(1px, 0, 0, 1, 0, 0)`、`matrix(1, 0, 0, 1, 10px, 0)`、百分比、`deg`、`calc(1)`、嵌套/未闭合/多余括号、`1e2`、`NaN`、`infinity`、大写 `MATRIX(...)`、`matrix3d(...)`、额外 token、`matrix(...), translate(...)`、无空白相邻函数或使列表达到 9 项
- **THEN** 编译失败，诊断定位到调用 span 并包含 `transform` 与 `matrix` 或列表分隔原因，不生成可执行样式、部分 AST 或运行期回退

### Requirement: 矩阵仿射映射、列表顺序与单一原点（版本 1.19）
规范化 `Matrix` SHALL 映射为 `Affine2D { a, b, c, d, tx, ty }`。列表 SHALL 继续从 `Affine2D::IDENTITY` 按顺序执行 `acc = acc.after(function)`，使 `[F1, ..., Fn]` 严格等于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点，`matrix` 不得重排、折叠或获得特殊组合位置。单个 `Transform::Matrix` 与所有 `Transform::List` MUST 计算 `M_own = T(origin) ∘ M ∘ T(-origin)`，仅对整个变换应用一次原点；单个 `Translate` 的现有直接平移等价路径保持兼容。缺省原点为本地未缩放边框盒中心，显式原点保持本地有限坐标，`local_to_final` 严格满足 `parent ∘ own`；组合复用 `Affine2D` 的 `f64` 中间精度与数值归一。

#### Scenario: matrix 映射公式与列表组合顺序精确

- **WHEN** 用 `matrix(a, b, c, d, tx, ty)` 映射多个局部点，并比较 `matrix(...) translate(10px, 0px)` 与 `translate(10px, 0px) matrix(...)` 以及矩阵位于混合列表首/中/尾的仿射
- **THEN** 每个映射点严格等于 `(a*x + c*y + tx, b*x + d*y + ty)`；列表仿射严格等于按输入顺序 `acc = acc.after(Fi)` 的结果，最右函数先作用，交换 `matrix` 与 `translate` 在含线性分量时产生各自正确且通常不同的几何

#### Scenario: 单矩阵不误走平移路径且仅应用一次原点

- **WHEN** 对含平移/旋转/缩放/切变分量的单个矩阵分别使用缺省与显式 `transform-origin`，并置于含旧函数或矩阵的祖先下；同时比较含矩阵的 2 项列表
- **THEN** 单个矩阵自身矩阵等于 `T(origin) ∘ M_matrix ∘ T(-origin)`，含矩阵列表自身矩阵等于 `T(origin) ∘ (F1 ∘ ... ∘ Fn) ∘ T(-origin)`，原点仅应用一次，后代 `local_to_final = parent ∘ own` 且精确多边形与命中符合最终仿射

### Requirement: 矩阵节点元数据、存在性与布局隔离（版本 1.19）
`LayoutNode.transform_list` SHALL 保留单矩阵与含矩阵列表的规范化原始顺序且不累计祖先：无 transform 为 `None`，单旧函数或单矩阵为单元素 `Some`，多函数列表保序。旧标量 `translate`/`scale`/`rotate`/`skew_*` 字段仅在恰为单个旧函数时沿用 1.18 规则；单个 `Transform::Matrix` 以及任意 `Transform::List` MUST 全部回退默认值 `(0, 0)`、`(1, 1)`、`0.0`、`0.0`、`0.0`。有效 transform、原子层叠上下文与包含块候选 SHALL 仅由原始 `Style.transform.is_some()` 等既定条件判定，显式单位/零矩阵保持存在性，不得由分量、行列式或最终仿射反推。矩阵与矩阵列表 MUST NOT 写回正常流、flex、尺寸、margin/padding、兄弟、滚动范围/偏移、粘性、相对偏移、固定边界或未缩放包含块求解。

#### Scenario: 单矩阵/含矩阵列表元数据与旧字段默认投影

- **WHEN** 分别布局缺省、单矩阵、单位矩阵、零矩阵、旧单函数、2 至 8 项含矩阵列表与仅 `transform-origin` 节点
- **THEN** 缺省与仅原点节点 `transform_list = None`；单旧函数保持旧字段投影；单矩阵与含矩阵列表 `transform_list` 保序且旧标量字段全部为默认值；显式单位/零矩阵仍为 `Some` 并建立原子层叠上下文与包含块候选

#### Scenario: 矩阵不改变布局与包含块求解输入

- **WHEN** 仅给节点或祖先添加、移除、重排或替换矩阵函数、切换单位/奇异矩阵、改变 `transform_origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点以及百分比 inset
- **THEN** 正常流、尺寸、子节点顺序、margin/padding、定位结果、滚动输入、粘性输入、未缩放包含块尺寸与 `source_path` 逐项不变，只有最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 非奇异矩阵精确几何、奇异降级与双后端一致（版本 1.19）
非奇异矩阵 SHALL 输出有限精确 `local_to_final`、由本地盒映射的 `border_polygon`/`content_polygon`、视口与有效祖先裁剪精确凸交的 `clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随完整矩阵变换。节点公开几何有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中 MUST 适用于矩阵行列式为零、落入相对奇异阈值、映射溢出/非有限或退化几何，以及列表或祖先组合后不可逆，不得 panic。命中继续按 `stacking_order` 逆序执行“精确裁剪 → 逆仿射 → 本地边框盒”。显示、CPU/GPU 与无窗口交互 SHALL 消费同一显示契约与局部空间圆角/描边 SDF，不得重解析矩阵、不新增后端矩阵分支或 GPU uniform/storage 字段。

#### Scenario: 非奇异矩阵精确多边形、裁剪与逆仿射命中

- **WHEN** 对含旋转/切变/反射/非均匀缩放的矩阵、含矩阵混合列表及矩阵祖先裁剪节点查询精确多边形、变形 AABB 角外点、裁剪边界内外点与反仿射本地边框边界点
- **THEN** `border_polygon`/`content_polygon`/`clip_polygon` 精确等于对应凸变换与凸交集，AABB 仅为保守范围；仅精确裁剪内且逆仿射后位于本地边框盒的点可命中，AABB 角外不误命中

#### Scenario: 奇异/零行列式矩阵统一降级且显示跳过

- **WHEN** 节点声明行列式为零的矩阵、接近相对奇异阈值的矩阵、极端分量映射溢出矩阵、含奇异矩阵的列表或与矩阵祖先组合后不可逆，并与可见节点重叠且连续布局两次
- **THEN** 该节点几何有限确定、`inverse()` 为 `None`、`visible = false`、显示列表无其命令、命中返回下方可见节点或空，两次布局与命中原语逐项一致且无 panic

#### Scenario: 局部圆角/描边随矩阵变形且 CPU/GPU 一致

- **WHEN** CPU 与 GPU 渲染同一包含矩阵反射/切变/缩放、含矩阵有序列表、精确凸裁剪、局部圆角/描边与奇异矩阵命令的 `DisplayList`
- **THEN** 两端跳过不可逆命令，以同一局部 SDF 与全部凸半平面在既有容差内输出一致形状、圆角/描边与透明区域，无 AABB 角外溢出，GPU scissor 仅作保守优化

### Requirement: 1.19 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.19）
矩阵构造、归一、映射、逆、凸交、裁剪与 AABB MUST 使用 `f64` 中间精度、输出有限、宽高非负、负零归正零、可重复且无 panic；空与超 8 项在构造边界拒绝。实现 SHALL 覆盖矩阵 API、编译通过/失败、顺序/原点/祖先传播、元数据、布局隔离、奇异/极端、精确几何/命中与 CPU/GPU 回归，并保持 1.18 无变换、旧四函数、列表、`Clip` 仅 `Clone`、`Clip::new(rect)`、GPU uniform/storage 与旧字段兼容基线。验证后 SHALL 更新语言、几何、架构、蓝图与验证文档至 `1.19`，记录成熟库评估、真实命令结果与夹具迁移；`matrix3d`、三维/透视、百分比/`calc()`、单位函数、`clip-path`、动画、完整 CSS transform、grid、文本测量、增量布局、运行期 CSS/几何解析、新依赖、`unsafe`、JIT 与 tracing GC 仍为非目标。

#### Scenario: 1.18 基线不回归且完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata、diff 检查与目标体积检查，并回归旧无变换/四函数/有序列表夹具和新增矩阵夹具
- **THEN** 所有验证命令来自实际执行且通过，1.18 基线不回归，矩阵编译期、归一、组合、原点、元数据、奇异、精确几何、命中与双后端测试全部通过，目标目录未超过 5 GB

#### Scenario: 文档准确记录 1.19 矩阵能力与剩余边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明 `matrix` 六参数语法与拒绝边界、公开 `Transform::Matrix`/`TransformFunction::Matrix`、分量公式与归一、列表顺序与单一原点、节点元数据回退、奇异不变量、成熟库评估、真实命令结果与剩余非目标
