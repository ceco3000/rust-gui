# layout-transform-rotate-affine Specification

## REMOVED Requirements

### Requirement: Affine2D、skewX/skewY/matrix 与有序 transform 精确几何公开模型（版本 1.20）
**Reason**: 1.21 的四个轴函数复用既有 `Translate`/`Scale` 与 `Affine2D` 精确几何路径，需锁定公开模型不扩充和等价映射。
**Migration**: 改用下方“Affine2D、轴函数/matrix 与有序 transform 精确几何公开模型（版本 1.21）”。

### Requirement: style! 编译期 skewX/skewY、matrix、transform 列表与角度/参数规则（版本 1.20）
**Reason**: 编译期函数集合新增四个单轴函数，需与既有角度、矩阵、列表和完整拒绝矩阵共同更新诊断。
**Migration**: 改用下方“style! 编译期轴函数、matrix、transform 列表与参数规则（版本 1.21）”。

### Requirement: transform-origin、未缩放基准与含 skewX/skewY 祖先仿射传播（版本 1.20）
**Reason**: 轴函数必须走同一一般原点、列表顺序、祖先传播和未缩放基准，不得另设简化路径或写回布局。
**Migration**: 改用下方“transform-origin、未缩放基准与含轴函数祖先仿射传播（版本 1.21）”。

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与单轴切变/矩阵可见性（版本 1.20）
**Reason**: 轴函数及其与缩放/矩阵/祖先组合后的可见性、精确凸裁剪和奇异降级必须统一。
**Migration**: 改用下方“Clip 精确凸裁剪、overflow-clip-margin 与轴函数/矩阵可见性（版本 1.21）”。

### Requirement: 显示列表、单轴切变/矩阵局部空间 SDF 与精确命中（版本 1.20）
**Reason**: 轴函数展开的既有 `Translate`/`Scale` 显示命令必须继续保留单一最终仿射、局部空间圆角/描边 SDF 与逆仿射命中。
**Migration**: 改用下方“显示列表、轴函数/矩阵局部空间 SDF 与精确命中（版本 1.21）”。

### Requirement: CPU/GPU 单轴切变/矩阵精确凸裁剪、局部 SDF 与统一显示契约（版本 1.20）
**Reason**: CPU/GPU 必须继续消费同一显示契约与既有 GPU uniform/storage 布局，验证含轴函数的精确凸裁剪而无需后端分支。
**Migration**: 改用下方“CPU/GPU 轴函数/矩阵精确凸裁剪、局部 SDF 与统一显示契约（版本 1.21）”。

### Requirement: 数值安全、确定性、兼容性与 1.20 文档证据（版本 1.20）
**Reason**: 1.21 扩展轴函数参数归一、极端/奇异/重复布局回归、夹具复查与文档证据，并保持 1.20 基线兼容。
**Migration**: 改用下方“数值安全、确定性、兼容性与 1.21 文档证据（版本 1.21）”。

## ADDED Requirements

### Requirement: Affine2D、轴函数/matrix 与有序 transform 精确几何公开模型（版本 1.21）
`rgui_graphics_core` SHALL 公开 `Affine2D`/`ConvexPolygon`，`rgui_lang` SHALL 重导出变换与几何类型。四个轴函数 MUST 复用既有 `Translate`/`Scale` 与对应仿射构造，不得扩充公开变体或字段。`translateX(a)`/`translateY(b)` MUST 映射为 `Translate { x:a, y:0.0 }`/`{ x:0.0, y:b }`，`scaleX(a)`/`scaleY(b)` MUST 映射为 `Scale { x:a, y:1.0 }`/`{ x:1.0, y:b }`，单参数 `scale(a)` MUST 保持 `(a, a)`；矩阵按六分量映射仿射；列表从单位矩阵按顺序组合。布局节点 SHALL 输出规范 `transform_list`、局部几何、最终仿射、精确多边形与保守 AABB。

#### Scenario: 轴函数映射、列表顺序、仿射构造与逆变换方向正确

- **WHEN** 构造 `translateX(a)`/`translate(a)`/`translate(a, 0)`、`translateY(b)`/`translate(0, b)`、`scaleX(a)`/`scale(a, 1)`、`scaleY(b)`/`scale(1, b)`、`scale(a)`、单矩阵、旧函数与含轴函数/矩阵混合列表，并计算 `outer.after(inner)`、列表累积、多点映射与逆矩阵
- **THEN** 轴函数映射为逐字段相同的既有 `Translate`/`Scale`，单参数 `scale(a)` 仍为 `(a,a)`，列表从单位矩阵按顺序执行 `acc = acc.after(function)` 得到 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点；非奇异逆矩阵可回映原点，零行列式、非有限输入或组合后奇异返回 `None`

#### Scenario: 布局树同时提供轴函数/矩阵局部几何、列表元数据、精确多边形与保守 AABB

- **WHEN** 对无变换、旧单函数、四轴函数、显式零轴函数与含轴函数/矩阵的 2 至 8 项列表节点完成布局
- **THEN** `local_border_box`/`local_content_box` 保存局部未缩放几何，`local_to_final` 映射局部坐标到最终世界，`border_polygon`/`content_polygon` 为精确最终凸多边形，`border_box`/`content_box` 仅为保守 AABB；`transform_list` 保留顺序、轴函数与单位/零矩阵，单轴函数保留旧字段投影，矩阵及多函数列表旧标量字段回退默认值

### Requirement: style! 编译期轴函数、matrix、transform 列表与参数规则（版本 1.21）
`style!` SHALL 在编译期按严格语法接受 1 至 8 个空白分隔的既有变换函数、`translateX`、`translateY`、`scaleX`、`scaleY`、`matrix`。四个轴函数 MUST 大小写精确、紧邻 `(` 且仅含一个有限参数，`translateX`/`translateY` 复用可选 `px` 的坐标规则，`scaleX`/`scaleY` 复用禁止单位的缩放十进制规则；矩阵 MUST 严格小写且仅含六个有限十进制参数；非法分隔、单位、百分比、表达式、非有限值或超限 MUST 编译失败。合法单函数 SHALL 展开为既有变体，多函数 SHALL 展开为保序列表。

#### Scenario: 合法轴函数、矩阵与旧函数列表精确展开

- **WHEN** `style!` 声明 `translateX(10px)`、`translateY(-4.5px)`、`scaleX(2)`、`scaleY(-0.5)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translateX(10px) scaleY(2) matrix(1, 2, 3, 4, 5, 6) translateY(-10px) rotate(+90deg)`、8 项含轴函数/矩阵列表、显式零轴函数与单位/零矩阵及重复声明
- **THEN** 单函数展开对应既有变体，多函数展开有序 `TransformList`，参数负零归正零且归一，重复声明整体替换，显式零/单位值仍为 `Some`，编译产物无运行期解析

#### Scenario: 非法轴函数、矩阵参数与列表语法编译失败

- **WHEN** 编译错误大小写、函数名与 `(` 间空白、空/逗号/额外/尾随/双逗号参数、`translateX(10%)`/`translateY(10em)`、`scaleX(2px)`/`scaleY(50%)`、`calc()`/表达式/指数、`NaN`/无穷、嵌套/畸形括号、`matrix3d`、无空白相邻函数、逗号分隔函数、额外 token 或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与对应轴函数/矩阵或列表分隔语境及具体原因，不生成可执行规则或运行期回退

### Requirement: transform-origin、未缩放基准与含轴函数祖先仿射传播（版本 1.21）
单个 `Translate`（含 `translateX`/`translateY`）SHALL 保留直接平移等价路径；单个 `Scale`（含 `scaleX`/`scaleY`）、`Matrix` 与所有 `Transform::List` SHALL 计算 `M_own = T(origin) ∘ M ∘ T(-origin)`，仅对整个变换应用一次原点。四个轴函数 MUST 作为列表普通项按 `F1 ∘ ... ∘ Fn` 累积；缺省原点为本地未缩放边框盒中心，显式原点保持本地有限坐标。正常流、祖先滚动、相对/粘性位移构成未缩放基准，`local_to_final` 严格为 `parent ∘ own`；轴函数、矩阵、列表与原点 MUST NOT 写回布局或未缩放包含块。

#### Scenario: 轴函数、矩阵与原点仅对整次变换生效

- **WHEN** 节点声明 `translateX(20px) scaleY(2)`、`scaleX(2) translateY(10px)`、含四函数的 8 项列表与不同 `transform-origin`，并置于平移、缩放、旋转、skew、矩阵或列表祖先之下
- **THEN** 单个 `Translate` 保持直接平移等价结果，单个 `Scale` 与列表仅在完整 `M` 两侧应用一次 `T(origin)`/`T(-origin)`，后代 `local_to_final = parent ∘ own`，正常流、定位、滚动、粘性与未缩放包含块输入逐项不变

#### Scenario: 显式零/单位轴函数与仅原点可区分

- **WHEN** 分别只声明 `transform-origin`、`translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)`，并在固定路径上切换这些祖先
- **THEN** 仅原点不构成有效 transform；显式零/单位轴函数建立有效上下文与候选，无有效 transform 祖先时正确重置祖先滚动、位移、仿射与裁剪

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与轴函数/矩阵可见性（版本 1.21）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先本地扩展再随轴函数/矩阵/列表最终仿射映射，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非奇异最终仿射、边框与裁剪正面积交集，不得用变形 AABB 判定。`scaleX(0)`/`scaleY(0)` 及任意组合后行列式为零、接近相对奇异阈值、溢出或退化时，节点 SHALL 不可见、无显示命令且不可命中。显示、命中和无窗口交互 MUST 共享最终真值与 `stacking_order`。

#### Scenario: 轴函数、矩阵、旋转、skew 与列表的精确裁剪和可见性

- **WHEN** 轴函数/矩阵/混合列表祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，查询变形 AABB 角外但位于精确凸多边形内的点及反向区域，并包含 `scaleX(0)`/`scaleY(0)` 节点
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中，奇异轴函数不可见且不可命中

#### Scenario: 嵌套裁剪与保守 AABB 不成为命中真值

- **WHEN** 多层轴函数/矩阵/缩放祖先分别应用 `overflow: clip` 与本地裁剪边距，并查询交集外部、单层裁剪内部但最终交集外部及精确交集内部的点
- **THEN** 仅最终精确凸交集内且本地边框盒内的点可命中，任何中间 AABB 角外不误命中，连续布局两次结果一致

### Requirement: 显示列表、轴函数/矩阵局部空间 SDF 与精确命中（版本 1.21）
每条非奇异显示命令 SHALL 由局部几何与单一最终 `Affine2D` 精确生成，不得以变形 AABB 替代边框多边形；圆角与描边 SHALL 通过既有逆仿射到局部空间的 SDF 随轴函数/矩阵/列表/祖先变形。命中 SHALL 按 `stacking_order` 逆序执行精确裁剪检查、逆仿射与本地边框盒判断；不可逆命令无显示输出且不可命中。轴函数 MUST NOT 新增显示命令类型、后端字段或分支，精确 `Clip`、局部几何与最终仿射保持既有显示契约。

#### Scenario: 非奇异轴函数/矩阵显示与命中共享精确最终几何

- **WHEN** 对包含四轴函数、单矩阵、含轴函数/矩阵列表、非均匀/负缩放、反射、切变、局部圆角与描边宽度的布局树执行显示列表与命中测试
- **THEN** 每条非奇异命令由局部几何和单一最终仿射精确生成，轴函数与等价 `translate`/`scale` 命令一致，圆角/描边随最终仿射变形；命中仅接受精确裁剪内且逆仿射后位于本地边框盒内的点，零行列式/奇异组合无命令且不可命中，显示与命中共享同一 `stacking_order`

#### Scenario: 轴函数列表顺序差异与 AABB 角外误命中回归

- **WHEN** 比较 `translateX(20px) scaleY(2)` 与 `scaleY(2) translateX(20px)`、`scaleX(2) translateY(10px)` 与反序的命令与命中，并查询变形 AABB 角外区域及精确边界
- **THEN** 不同顺序的命令最终仿射与命中区域不同且各等于对应精确多边形，AABB 角外区域不误命中，局部边框边界点按精确规则一致处理

### Requirement: CPU/GPU 轴函数/矩阵精确凸裁剪、局部 SDF 与统一显示契约（版本 1.21）
CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 的局部矩形、含轴函数/矩阵列表的单一最终 `Affine2D` 与精确 `Clip`，并使用同一逆仿射到局部空间的圆角/描边 SDF；不可逆命令不渲染。GPU scissor SHALL 仅作为 `Clip.rect ∩ viewport` 的保守优化，精确裁剪 MUST 由 shader 使用 `Clip.polygon` 的全部凸半平面完成，不得截断或退回 AABB。GPU uniform 布局、`UNIFORM_SIZE` 与只读半平面 storage buffer SHALL 保持既有兼容；1.21 轴函数 MUST NOT 新增后端特定 shader 分支、变换上传格式或 uniform/storage 字段，CPU/GPU 在既有容差内输出一致。

#### Scenario: 轴函数/矩阵裁剪、局部 SDF 与双后端一致

- **WHEN** CPU 与 GPU 渲染包含四轴函数单函数、单矩阵、含轴函数/矩阵列表、轴函数/矩阵/旋转/非均匀缩放/负缩放祖先裁剪、局部圆角/描边与精确多边形边界的同一 `DisplayList`
- **THEN** GPU 使用既有 uniform、逆仿射与全部半平面完成精确裁剪，scissor 仅缩小绘制范围；CPU/GPU 在既有容差内产生一致的轴函数/矩阵形状、圆角/描边与透明区域，不出现 AABB 角外溢出

#### Scenario: 奇异轴函数/矩阵命令与旧兼容基线

- **WHEN** 显示列表包含 `scaleX(0)`、`scaleY(0)`、`translateX(20px) scaleY(0)`、`scaleX(2) matrix(0, 0, 0, 0, 0, 0)`、组合不可逆矩阵命令、`clip: None`、`Clip::new(rect)` 或旧列表/单函数/无变换命令
- **THEN** 不可逆命令在两端均不渲染，无裁剪/旧矩形裁剪与 1.20 基线不回归

### Requirement: 数值安全、确定性、兼容性与 1.21 文档证据（版本 1.21）
`TransformList::new` SHALL 拒绝空与超过 8 项，并安全归一轴函数、矩阵与旧函数：平移非有限归 `0.0`、有限值钳制到 `f32::MAX / 4.0`、负零归正零；缩放非有限归 `1.0`、有限值钳制到 `±1_000_000.0`、负零归正零；矩阵按既有分量规则归一。仿射组合、逆、映射、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果 SHALL 有限、负零归零且无 panic；相同输入重复布局 SHALL 逐项确定。实现 SHALL 记录并验证轴函数语法/映射/等价关系/列表顺序/单一原点/奇异/精确裁剪/局部 SDF/命中/`Clip` 仅 `Clone`/旧基线/GPU uniform-storage 兼容，复查旧夹具并仅在确认存在时迁移，完成成熟库评估并更新语言、几何、架构、蓝图与验证文档至 `1.21`，保留 `matrix3d`、三维/透视、错误大小写、其他单位、百分比/`calc()`、`clip-path`、动画与完整 CSS transform 等非目标。

#### Scenario: 极端输入、重复布局与 1.20 基线回归

- **WHEN** 注入 `NaN`、无穷、极端轴函数参数/矩阵分量、0/1/2/8/9 项列表边界、零轴缩放/负行列式/奇异/极端组合、极端原点与多层轴函数/矩阵裁剪，连续布局两次并运行旧无变换、旧函数、双轴函数、轴切变、矩阵、列表与 `Clip` 基线
- **THEN** 非法容量构造失败；合法场景所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段有限、按规则归一、负零归零、两次逐项一致且无 panic，奇异组合不显示不可命中，1.20 基线不回归

#### Scenario: 文档准确反映 1.21 轴函数能力与剩余边界

- **WHEN** 实现完成后对照变更规格检查 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档记录 1.21 四轴函数严格语法、到既有 `Translate`/`Scale` 的映射、等价关系、单参数 `scale(a)` 不变、列表顺序/单一原点、元数据/显式零、精确裁剪、局部 SDF、双后端兼容、成熟库评估、夹具复查结论、真实验证命令与结果，不再把四函数列为未实现，并保留全部未实现非目标
