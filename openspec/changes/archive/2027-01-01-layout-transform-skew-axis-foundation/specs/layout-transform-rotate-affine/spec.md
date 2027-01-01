# layout-transform-rotate-affine Specification

## REMOVED Requirements

### Requirement: Affine2D、matrix 与有序 transform 精确几何公开模型（版本 1.19）
**Reason**: 1.20 的 `skewX`/`skewY` 复用既有 `Skew` 与 `Affine2D::skew_degrees`，需锁定公开模型不扩充且精确几何继续消费同一最终仿射。
**Migration**: 改用下方“Affine2D、skewX/skewY/matrix 与有序 transform 精确几何公开模型（版本 1.20）”。

### Requirement: style! 编译期 matrix、transform 列表与角度/参数规则（版本 1.19）
**Reason**: 编译期函数集合新增严格单参数 `deg` 的 `skewX`/`skewY`，需与既有角度、矩阵和列表规则共同更新诊断矩阵。
**Migration**: 改用下方“style! 编译期 skewX/skewY、matrix、transform 列表与角度/参数规则（版本 1.20）”。

### Requirement: transform-origin、未缩放基准与矩阵祖先仿射传播（版本 1.19）
**Reason**: 单轴切变必须走同一一般原点、列表顺序、祖先传播和未缩放基准，不得另设简化路径或写回布局。
**Migration**: 改用下方“transform-origin、未缩放基准与含 skewX/skewY 祖先仿射传播（版本 1.20）”。

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与矩阵可见性（版本 1.19）
**Reason**: `skewX`/`skewY` 及其与缩放/矩阵/祖先组合后的可见性、精确凸裁剪和奇异降级必须统一。
**Migration**: 改用下方“Clip 精确凸裁剪、overflow-clip-margin 与单轴切变/矩阵可见性（版本 1.20）”。

### Requirement: 显示列表、矩阵局部空间 SDF 与精确命中（版本 1.19）
**Reason**: 单轴切变展开的既有 `Skew` 显示命令必须继续保留单一最终仿射、局部空间圆角/描边 SDF 与逆仿射命中。
**Migration**: 改用下方“显示列表、单轴切变/矩阵局部空间 SDF 与精确命中（版本 1.20）”。

### Requirement: CPU/GPU 矩阵精确凸裁剪、局部 SDF 与统一显示契约（版本 1.19）
**Reason**: CPU/GPU 必须继续消费同一显示契约与既有 GPU uniform/storage 布局，验证含 `skewX`/`skewY` 的精确凸裁剪而无需后端分支。
**Migration**: 改用下方“CPU/GPU 单轴切变/矩阵精确凸裁剪、局部 SDF 与统一显示契约（版本 1.20）”。

### Requirement: 数值安全、确定性、兼容性与 1.19 文档证据（版本 1.19）
**Reason**: 1.20 扩展单轴切变数值/极端/重复布局回归、夹具迁移与文档证据，并保持 1.19 基线兼容。
**Migration**: 改用下方“数值安全、确定性、兼容性与 1.20 文档证据（版本 1.20）”。

## ADDED Requirements

### Requirement: Affine2D、skewX/skewY/matrix 与有序 transform 精确几何公开模型（版本 1.20）
`rgui_graphics_core` SHALL 公开 `Affine2D`/`ConvexPolygon`，`rgui_lang` SHALL 重导出变换与几何类型。`skewX`/`skewY` MUST 复用既有 `Skew` 与 `Affine2D::skew_degrees`，不得扩充公开变体或字段。矩阵按六分量映射仿射；列表从单位矩阵按顺序组合。布局节点 SHALL 输出规范 `transform_list`、局部几何、最终仿射、精确多边形与保守 AABB。

#### Scenario: 单轴别名映射、列表顺序、仿射构造与逆变换方向正确

- **WHEN** 构造 `skewX(a)`/`skew(a)`/`skew(a, 0)`、`skewY(b)`/`skew(0, b)`、单矩阵、旧函数与含单轴切变/矩阵混合列表，并计算 `outer.after(inner)`、列表累积、多点映射与逆矩阵
- **THEN** 单轴别名映射为逐字段相同的既有 `Skew`，矩阵映射严格符合六分量公式，`outer.after(inner)` 先应用 `inner` 再应用 `outer`，列表从单位矩阵按顺序执行 `acc = acc.after(function)` 得到 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点；非奇异逆矩阵可回映原点，零行列式、非有限输入或组合后奇异返回 `None`

#### Scenario: 布局树同时提供单轴切变/矩阵局部几何、列表元数据、精确多边形与保守 AABB

- **WHEN** 对无变换、旧单函数、单 `skewX`/`skewY`、单 `skew`、单矩阵、显式零单轴切变与含单轴切变/矩阵的 2 至 8 项列表节点完成布局
- **THEN** `local_border_box`/`local_content_box` 保存局部未缩放几何，`local_to_final` 映射局部坐标到最终世界，`border_polygon`/`content_polygon` 为精确最终凸多边形，`border_box`/`content_box` 仅为保守 AABB；`transform_list` 保留顺序、单轴切变与单位/零矩阵，单矩阵及多函数列表旧标量字段为 `(0,0)`、`(1,1)`、`0`、`0`、`0`

### Requirement: style! 编译期 skewX/skewY、matrix、transform 列表与角度/参数规则（版本 1.20）
`style!` SHALL 在编译期按严格语法接受 1 至 8 个空白分隔的既有变换函数及 `skewX`、`skewY`、`matrix`。单轴函数 MUST 大小写精确且仅含一个有限 `deg` 参数；矩阵 MUST 严格小写且仅含六个有限十进制参数；非法分隔、单位、表达式、非有限值或超限 MUST 编译失败。合法单函数 SHALL 展开为既有变体，多函数 SHALL 展开为保序列表。

#### Scenario: 合法单轴切变、矩阵与旧角度函数列表精确展开

- **WHEN** `style!` 声明 `skewX(20deg)`、`skewY(-30.5deg)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translate(10px, 0px) skewX(20deg) matrix(1, 2, 3, 4, 5, 6) skewY(-10deg) rotate(+90deg) skew(-0.5deg, +30deg)`、8 项含单轴切变/矩阵列表、显式 `skewX(0deg)`/`skewY(0deg)` 与单位/零矩阵及重复声明
- **THEN** 单函数展开对应旧变体、既有 `Transform::Skew` 或 `Transform::Matrix`，多函数展开有序 `TransformList`，参数负零归正零且角度规范，重复声明整体替换，编译产物无运行期解析

#### Scenario: 非法单轴切变、矩阵角度参数与列表语法编译失败

- **WHEN** 编译 `skewx(10deg)`、`SkewY(10deg)`、`skewX()`、`skewY(10deg, 20deg)`、`skewX(10rad)`、`skewY(10deg,)`、`skewX (10deg)`、`matrix()`、少于/多于 6 个参数、空参数、单位/百分比/`calc()`/表达式、指数、`NaN`/无限值、嵌套/畸形括号、`matrix3d`、大写、额外 token、错误列表分隔或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与 `skewX`/`skewY`/`matrix`/对应函数或列表分隔语境及具体原因，不生成可执行规则或运行期回退

### Requirement: transform-origin、未缩放基准与含 skewX/skewY 祖先仿射传播（版本 1.20）
单个 `Skew`（含 `skewX`/`skewY` 展开结果）、单个 `Matrix` 与所有 `Transform::List` SHALL 计算 `M_own = T(origin) ∘ M ∘ T(-origin)`，仅对整个变换应用一次原点；单个 `Translate` 保留直接平移等价路径。`skewX(a)`/`skewY(b)`、双轴 `Skew` 与 `Matrix` 作为列表普通项按 `F1 ∘ ... ∘ Fn` 累积，不重排或折叠。缺省原点取本地未缩放边框盒中心，显式原点保持本地有限坐标；正常流、祖先滚动、相对/粘性位移构成未缩放基准，`local_to_final` 严格为 `parent ∘ own`。单轴切变/矩阵/列表/原点 MUST NOT 写回正常流、flex、尺寸、滚动、粘性、相对偏移与未缩放包含块；显式 `skewX(0deg)`/`skewY(0deg)`、单位/零矩阵仍按 `Style.transform.is_some()` 建立上下文和候选。

#### Scenario: 单轴切变/矩阵原点单次应用与列表顺序差异

- **WHEN** 对同一局部点比较 `skewX(20deg) translate(10px, 0px)` 与反序、`matrix(1, 2, 3, 4, 5, 6) skewY(-10deg)` 与反序，并分别使用缺省/显式原点及含单轴切变/矩阵祖先
- **THEN** 单 `skewX`/`skewY`、单矩阵和列表自身严格等于 `T(origin) ∘ M ∘ T(-origin)`，列表结果分别符合各自 `F1 ∘ F2` 且通常不同，祖先下 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射

#### Scenario: 布局与包含块输入不随单轴切变或矩阵变化

- **WHEN** 仅改变节点或祖先的 `skewX`/`skewY`/双轴 skew/矩阵函数、列表顺序、原点、显式零单轴切变、单位/零矩阵，同时包含 flex、滚动、粘性、相对定位与绝对/固定子节点
- **THEN** 正常流尺寸、flex、定位、滚动、粘性、来源路径与未缩放包含块输入逐项不变，仅最终视觉几何、裁剪、显示与命中变化

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与单轴切变/矩阵可见性（版本 1.20）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅为保守 AABB；`overflow-clip-margin` 先本地扩展再随 `skewX`/`skewY`/双轴 skew/矩阵/列表最终仿射映射。`visible` SHALL 要求正本地宽高、非奇异最终仿射、边框与裁剪正面积交集，不得用变形 AABB 判定。`skewX`/`skewY` 与缩放/矩阵/列表/祖先组合后行列式为零、落入相对奇异阈值、映射溢出/非有限或不可逆时，节点 MUST 公开有限确定几何、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中；非奇异单轴/双轴切变与矩阵继续输出精确凸多边形与保守 AABB。

#### Scenario: 非奇异单轴切变/矩阵精确裁剪与 AABB 角外区域

- **WHEN** `skewX`/`skewY`、矩阵反射/切变/非均匀缩放节点及单轴切变/矩阵祖先裁剪一个边框位于变形 AABB 内但精确裁剪外的后代
- **THEN** `border_polygon`、`content_polygon` 与 `clip_polygon` 精确等于单轴切变/矩阵映射与凸交集，别名与等价 `skew` 结果一致，`clip_rect` 仅作保守 scissor，AABB 角外区域不可见且不可命中

#### Scenario: 单轴切变/矩阵零行列式、近奇异与组合奇异统一降级

- **WHEN** 节点声明零行列式矩阵、近奇异阈值矩阵、极端分量溢出矩阵、`skewX(30deg) skewY(60deg)`、`skewX(20deg) scale(0)`、`matrix(1, 2, 3, 4, 5, 6) skewY(20deg)` 或与单轴切变/矩阵祖先组合后不可逆，连续布局两次
- **THEN** 公开矩阵/多边形/AABB/裁剪有限确定、`inverse()` 为 `None`、`visible = false`，显示跳过其命令且命中不可达，两次结果逐项一致且无 panic

### Requirement: 显示列表、单轴切变/矩阵局部空间 SDF 与精确命中（版本 1.20）
`FillRect`/`StrokeRect` SHALL 保留 `affine`，旧 `fill_rect`/`stroke_rect` 以单位矩阵保持兼容。显示命令 SHALL 消费 `local_border_box`、单轴切变/双轴 skew/含矩阵列表的单一最终 `local_to_final` 与精确 `Clip`，不得假设矩形等于最终 `border_box`；圆角与描边定义在局部空间并随单轴切变、旋转、缩放或反射变形。CPU/GPU 以同一逆仿射映射到局部空间计算 SDF；命中 SHALL 按 `stacking_order` 逆序先查精确 `clip_polygon`，再逆仿射至 `local_border_box`，奇异/近奇异或映射溢出时不可命中，不得使用 AABB。显示列表 MUST 跳过 `visible = false` 或不可逆节点。

#### Scenario: 单轴切变/矩阵显示命令、局部圆角/描边与反仿射命中一致

- **WHEN** 对包含单 `skewX`/`skewY`、单矩阵、含单轴切变/矩阵列表、非均匀/负缩放、反射、切变、局部圆角与描边宽度的布局树执行显示列表与命中测试
- **THEN** 每条非奇异命令由局部几何和单一最终仿射精确生成，`skewX`/`skewY` 与其等价 `skew` 命令一致，圆角/描边随单轴切变变形；命中仅接受精确裁剪内且逆仿射后位于本地边框盒内的点，零行列式/奇异组合无命令且不可命中，显示与命中共享同一 `stacking_order`

#### Scenario: 单轴切变列表顺序差异与 AABB 角外误命中回归

- **WHEN** 比较 `skewX(20deg) translate(10px, 0px)` 与 `translate(10px, 0px) skewX(20deg)`、`skewX(20deg) matrix(1, 2, 3, 4, 5, 6)` 与反序的命令与命中，并查询变形 AABB 角外区域及精确边界
- **THEN** 不同顺序的命令最终仿射与命中区域不同且各等于对应精确多边形，AABB 角外区域不误命中，局部边框边界点按精确规则一致处理

### Requirement: CPU/GPU 单轴切变/矩阵精确凸裁剪、局部 SDF 与统一显示契约（版本 1.20）
CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 的局部矩形、含 `skewX`/`skewY`/双轴 skew/矩阵列表的单一最终 `Affine2D` 与精确 `Clip`，并使用同一逆仿射到局部空间的圆角/描边 SDF；不可逆命令不渲染。GPU scissor SHALL 仅作为 `Clip.rect ∩ viewport` 的保守优化，精确裁剪 MUST 由 shader 使用 `Clip.polygon` 的全部凸半平面完成，不得截断或退回 AABB。GPU uniform 布局、`UNIFORM_SIZE` 与只读半平面 storage buffer SHALL 保持 1.19 兼容；1.20 单轴切变 MUST NOT 新增后端特定 shader 分支、变换上传格式或 uniform/storage 字段，CPU/GPU 在既有容差内输出一致。

#### Scenario: 单轴切变/矩阵裁剪、局部 SDF 与双后端一致

- **WHEN** CPU 与 GPU 渲染包含单 `skewX`/`skewY`、单矩阵、含单轴切变/矩阵列表、单轴切变/矩阵/旋转/非均匀缩放/负缩放祖先裁剪、局部圆角/描边与精确多边形边界的同一 `DisplayList`
- **THEN** GPU 使用既有 uniform、逆仿射与全部半平面完成精确裁剪，scissor 仅缩小绘制范围；CPU/GPU 在既有容差内产生一致的单轴切变/矩阵形状、圆角/描边与透明区域，不出现 AABB 角外溢出

#### Scenario: 奇异单轴切变/矩阵命令与旧兼容基线

- **WHEN** 显示列表包含 `skewX(20deg) scale(0)`、`skewX(30deg) skewY(60deg)`、组合不可逆矩阵命令、`clip: None`、`Clip::new(rect)` 或旧列表/单函数/无变换命令
- **THEN** 不可逆命令在两端均不渲染，无裁剪/旧矩形裁剪与 1.19 基线不回归

### Requirement: 数值安全、确定性、兼容性与 1.20 文档证据（版本 1.20）
`TransformList::new` SHALL 拒绝空与超过 8 项，并安全归一 `skewX`/`skewY`/双轴 skew、矩阵与旧函数非有限/极端/负零值：单轴与双轴切变有限角钳制、非有限归零、负零归正零且不按周期改写，矩阵有限分量钳制、`a`/`d` 非有限归 `1.0`、其余非有限归 `0.0`、负零归正零；仿射组合、逆、映射、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果 SHALL 有限、负零归零且无 panic；相同输入重复布局 SHALL 逐项确定。实现 SHALL 记录并验证单轴切变语法/映射/与 `skew` 等价/列表顺序/单一原点/奇异/精确裁剪/局部 SDF/命中/`Clip` 仅 `Clone`/旧基线/GPU uniform-storage 兼容，迁移三组旧失效夹具，完成成熟库评估并更新语言、几何、架构、蓝图与验证文档至 `1.20`，保留 `matrix3d`、三维/透视、错误大小写、`rad`/`turn`/`grad`/`%`/`calc()`、`clip-path`、动画与完整 CSS transform 等非目标。

#### Scenario: 极端输入、重复布局与 1.19 基线回归

- **WHEN** 注入 `NaN`、无穷、极端单轴切变角度/矩阵分量、0/1/2/8/9 项列表边界、零缩放/负行列式/奇异/极端组合、极端原点与多层单轴切变/矩阵裁剪，连续布局两次并运行旧无变换、旧函数、双轴 skew、矩阵和列表基线
- **THEN** 非法容量构造失败；合法场景所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段有限、负零归零、两次逐项一致且无 panic，奇异组合不显示不可命中，1.19 基线不回归

#### Scenario: 文档准确反映 1.20 单轴切变能力与剩余边界

- **WHEN** 实现完成后对照变更规格检查 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档记录 1.20 `skewX`/`skewY` 严格单参数语法、到既有 `Skew` 的映射、与 `skew` 等价、列表顺序/单一原点、元数据投影、精确裁剪、局部 SDF、双后端兼容、夹具迁移、真实验证命令与结果，不再把 `skewX`/`skewY` 列为未实现，并保留全部未实现非目标
