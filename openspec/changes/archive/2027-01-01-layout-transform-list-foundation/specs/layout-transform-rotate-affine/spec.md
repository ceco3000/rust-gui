# layout-transform-rotate-affine Specification

## REMOVED Requirements

### Requirement: Affine2D::skew_degrees、Skew 与精确几何公开模型（版本 1.17）
**Reason**: 1.18 在 `Affine2D` 组合能力上新增固定容量有序 `TransformList` 与 `Transform::List`，并把公开几何模型扩展到完整列表与 `LayoutNode.transform_list`。
**Migration**: 改用下方“Affine2D、有序 transform 列表与精确几何公开模型（版本 1.18）”。

### Requirement: style! 编译期 rotate/skew 角度语法与角度规则（版本 1.17）
**Reason**: 单函数角度与参数语法需组合进 1 至 8 项 ASCII 空白分隔列表，并严格区分函数间分隔与函数内参数逗号。
**Migration**: 改用下方“style! 编译期 transform 列表与角度/参数规则（版本 1.18）”。

### Requirement: transform-origin、未缩放基准与祖先仿射传播（版本 1.17）
**Reason**: 原点语义需扩展到整个有序列表仅应用一次，列表仿射顺序与祖先传播需明确覆盖多函数。
**Migration**: 改用下方“transform-origin、未缩放基准与列表祖先仿射传播（版本 1.18）”。

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与可见性（版本 1.17）
**Reason**: 精确凸裁剪与可见性需覆盖混合列表的任意非奇异最终仿射以及列表自身/组合后奇异降级。
**Migration**: 改用下方“Clip 精确凸裁剪、overflow-clip-margin 与列表可见性（版本 1.18）”。

### Requirement: 显示列表、局部空间 SDF 与精确命中（版本 1.17）
**Reason**: 显示、局部圆角/描边与逆仿射命中需明确消费列表的单一最终仿射，并覆盖列表顺序、奇异与 AABB 角外回归。
**Migration**: 改用下方“显示列表、局部空间 SDF 与精确命中（版本 1.18）”。

### Requirement: CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.17）
**Reason**: 1.18 需确认有序列表继续复用既有 GPU uniform/半平面 storage buffer 与局部 SDF，不新增后端特定列表分支。
**Migration**: 改用下方“CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.18）”。

### Requirement: 数值安全、确定性、兼容性与 1.17 文档证据（版本 1.17）
**Reason**: 1.18 增加列表容量、组合顺序、奇异、测试矩阵与文档边界，并从剩余非目标移除受限多函数列表。
**Migration**: 改用下方“数值安全、确定性、兼容性与 1.18 文档证据（版本 1.18）”。

## ADDED Requirements

### Requirement: Affine2D、有序 transform 列表与精确几何公开模型（版本 1.18）
`rgui_graphics_core` SHALL 公开 `Affine2D`/`ConvexPolygon`，`rgui_lang` 重导出 `Affine2D`/`Point`、`MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、`TransformList`、`TransformListError` 与 `Transform`。`Affine2D` 提供单位、平移、缩放、旋转、`skew_degrees`、映射、`after` 与逆，使用 `f64` 中间精度与负零归一，奇异或非有限时不可逆。`TransformList::new` 拒绝空与超 8 项并保序归一；`Transform` 保留旧四变体并新增 `List`。`LayoutNode` 公开仅自身且不累计祖先的 `transform_list`、旧标量字段、局部几何、仿射与精确多边形；恰一项沿用旧规则，多函数回退默认值。

#### Scenario: 列表顺序、仿射构造与逆变换方向正确

- **WHEN** 构造单函数与混合列表并计算 `outer.after(inner)`、列表累积、点映射与逆矩阵
- **THEN** `outer.after(inner)` 先应用 `inner` 再应用 `outer`，列表从单位矩阵按顺序执行 `acc = acc.after(function)` 得到 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点；非奇异逆矩阵可回映原点，零缩放、非有限输入或组合后奇异返回 `None`，结果使用 `f64` 且负零归一

#### Scenario: 布局树同时提供局部几何、列表元数据、精确多边形与保守 AABB

- **WHEN** 对无变换、单函数与 2 至 8 项混合列表节点完成布局
- **THEN** `local_border_box`/`local_content_box` 保存局部未缩放几何，`local_to_final` 映射局部坐标到最终世界，`border_polygon`/`content_polygon` 为精确最终凸多边形，`border_box`/`content_box` 仅为对应多边形的保守 AABB；`transform_list` 保留顺序和单位项，多函数旧标量字段为 `(0,0)`、`(1,1)`、`0`、`0`、`0`

### Requirement: style! 编译期 transform 列表与角度/参数规则（版本 1.18）
`style!` SHALL 大小写敏感地在编译期接受 1 至 8 个由 ASCII 空白分隔的 `translate`、`scale`、`rotate(<angle>deg)`、`skew(<angle>deg[, <angle>deg])` 函数；函数间不得以逗号或相邻括号分隔，名称与 `(` 间不得有空白。角度仅允许可选符号、ASCII 数字、至多一个小数点与紧邻小写 `deg` 且须为有限 `f32`；非法单位、数值、大小写、`skewX`/`skewY`、参数分隔/数量、嵌套 `calc()`/括号、额外 token 与第 9 项 MUST 编译失败并含 `transform` 与对应函数语境。负零归零；rotate 归一化到 `(-180, 180]`，0/±90/±180 使用精确矩阵常量，skew 单参数 Y 角为零、双参数按 X/Y、存储角不取模。单函数 SHALL 展开为旧单函数变体，多函数 SHALL 展开为有序 `Transform::List`，显式单位列表仍为 `Some`。

#### Scenario: 合法列表顺序、参数与角度在编译期展开

- **WHEN** 声明 `translate(12px, 0px) rotate(90deg)`、`rotate(90deg) translate(12px, 0px)`、`scale(1.5, -0.5) rotate(+180deg) skew(-0.5deg, +30deg)`、8 项列表、显式单位列表与重复声明
- **THEN** 单函数展开旧变体，多函数展开保留顺序的 `TransformList`，重复声明整体替换，合法角度规范且负零归零，显式单位列表仍为 `Some`

#### Scenario: 非法函数、角度与列表结构编译期失败

- **WHEN** 编译 `rotate(45)`、`skew(20)`、`rotate(1e2deg)`、`rotate(90DEG)`、`rotate(0.5rad)`、`skewX(10deg)`、`translate(1px 0)`、`rotate(10deg), translate(1px, 0)`、`rotate(10deg)translate(1px, 0)`、尾随逗号、空项/双逗号、嵌套括号、额外 token、畸形括号或 9 项列表
- **THEN** 编译失败，诊断包含 `transform`/对应函数与具体原因，不生成降级样式、可执行规则或运行期解析回退

### Requirement: transform-origin、未缩放基准与列表祖先仿射传播（版本 1.18）
正常流、定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准。列表自身仿射 SHALL 先计算 `M_list = F1 ∘ F2 ∘ ... ∘ Fn`（最右函数先作用于点），再仅对整个列表应用一次 `M_own = T(origin) ∘ M_list ∘ T(-origin)`；不得逐函数应用原点。缺省原点解析为本地未缩放边框盒中心，显式 `Point` 保持本地有限坐标；单函数 translate 保持不读取原点的等价结果。祖先链 SHALL 严格按 `parent ∘ own` 传播，祖先列表影响后代最终位置、形状、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动、粘性、相对偏移或绝对/固定未缩放包含块。有效 transform 按原始 `Style.transform.is_some()` 判定，显式单位列表建立原子层叠上下文和包含块候选。

#### Scenario: 列表顺序、单一原点与祖先链精确传播

- **WHEN** 祖先声明 `translate(10px, 0px) rotate(90deg)` 或 `scale(2, 0.5) skew(20deg)`，后代声明反向顺序列表并使用显式/缺省原点
- **THEN** 每层自身先按 `F1 ∘ ... ∘ Fn` 再以 `T(origin) ∘ M_list ∘ T(-origin)` 应用一次原点，最终 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合顺序结果，布局输入逐项不变

#### Scenario: 显式单位列表与仅原点身份隔离

- **WHEN** 分别布局 `translate(0, 0) rotate(0deg)`、含元素旋转但净组合接近单位的列表与仅 `transform-origin` 节点
- **THEN** 单位列表仍为 `Some`、`transform_list` 保留全部函数、建立层叠上下文与包含块候选且最终自身矩阵为单位；仅原点节点不建立有效 transform；列表变化不写回任何布局或包含块求解输入

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与列表可见性（版本 1.18）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 仅裁剪后代；`clip_rect` 仅作保守 AABB/scissor。`overflow-clip-margin` SHALL 先在本地扩展再随列表最终仿射变换并参与精确凸交集。`visible` SHALL 要求本地宽高为正、最终 `local_to_final` 非奇异（含相对奇异阈值）且 `border_polygon` 与 `clip_polygon` 有正面积交集，不得以变形后的 AABB 代替。列表自身、列表内单项或与祖先组合后奇异/近奇异、映射溢出或多边形退化时，节点 MUST `visible = false`、不生成显示命令、不可命中，公开几何仍有限且确定。不可用 AABB 代替裁剪、可见性或命中真值。

#### Scenario: 混合列表精确裁剪与正面积可见

- **WHEN** 含 `translate rotate scale skew` 的列表祖先以 `overflow: clip` 和局部裁剪边距裁剪后代，且边框位于变形 AABB 内但精确多边形/凸交集外或仅边界接触
- **THEN** `clip_polygon` 为精确凸交集、`clip_rect` 仅为保守 AABB；仅精确交集正面积时 `visible = true`，零面积/边界接触与裁剪外区域不可见且无命令/命中

#### Scenario: 列表奇异与退化可见性

- **WHEN** 列表包含零缩放、奇异 `skew(45deg, 45deg)`、极端溢出函数，或与祖先组合后落入相对奇异阈值，并重复布局
- **THEN** 每次公开仿射、多边形、AABB 与裁剪字段有限、无 panic，最终 `inverse()` 为 `None`、`visible = false`、无显示命令且不可命中

### Requirement: 显示列表、局部空间 SDF 与精确命中（版本 1.18）
`FillRect`/`StrokeRect` SHALL 保留 `affine`，旧 `fill_rect`/`stroke_rect` 以单位矩阵保持兼容。显示命令 SHALL 消费 `local_border_box`、列表的单一最终 `local_to_final` 与精确 `Clip`，不得假设矩形等于最终 `border_box`；圆角与描边定义在局部空间并随完整列表仿射旋转、倾斜、缩放或反射变形。CPU/GPU 以同一逆仿射映射到局部空间计算 SDF；命中 SHALL 按 `stacking_order` 逆序先查精确 `clip_polygon`，再逆仿射至 `local_border_box`，奇异/近奇异或映射溢出时不可命中，不得使用 AABB。显示列表 MUST 跳过 `visible = false` 或不可逆节点。

#### Scenario: 列表显示命令、局部圆角/描边与反仿射命中一致

- **WHEN** 对包含顺序相关列表、非均匀/负缩放、旋转、局部圆角与描边宽度的布局树执行显示列表与命中测试
- **THEN** 每条非奇异命令由局部几何和单一最终仿射精确生成，圆角/描边随列表变形；命中仅接受精确裁剪内且逆仿射后位于本地边框盒内的点，零缩放/奇异列表无命令且不可命中，显示与命中共享同一 `stacking_order`

#### Scenario: 顺序差异与 AABB 角外误命中回归

- **WHEN** 比较 `translate(10px, 0px) rotate(90deg)` 与 `rotate(90deg) translate(10px, 0px)` 的命令与命中，并查询变形 AABB 角外区域
- **THEN** 两个列表命令最终仿射与命中区域不同且各自等于对应精确多边形，AABB 角外区域不误命中，局部边框边界点按精确规则一致处理

### Requirement: CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.18）
CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 的局部矩形、单一最终 `Affine2D` 与精确 `Clip`，并使用同一逆仿射到局部空间的圆角/描边 SDF；不可逆命令不渲染。GPU scissor SHALL 仅作为 `Clip.rect ∩ viewport` 的保守优化，精确列表变形后的裁剪 MUST 由 shader 使用 `Clip.polygon` 的全部凸半平面完成，不得截断或退回 AABB。GPU uniform 布局、`UNIFORM_SIZE` 与只读半平面 storage buffer SHALL 保持 1.17 兼容；1.18 列表 MUST NOT 新增后端特定 shader 分支、列表上传格式或 uniform/storage 字段，CPU/GPU 在既有容差内输出一致。

#### Scenario: 混合列表裁剪、局部 SDF 与双后端一致

- **WHEN** CPU 与 GPU 渲染包含顺序相关列表、旋转/非均匀缩放/负缩放祖先裁剪、局部圆角/描边与精确多边形边界的同一 `DisplayList`
- **THEN** GPU 使用既有 uniform、逆仿射与全部半平面完成精确裁剪，scissor 仅缩小绘制范围；CPU/GPU 在既有容差内产生一致的形状、圆角/描边与透明区域，不出现 AABB 角外溢出

#### Scenario: 奇异列表命令与旧兼容基线

- **WHEN** 显示列表包含含奇异函数或组合后不可逆的列表命令、`clip: None`、`Clip::new(rect)` 或旧单函数/无变换命令
- **THEN** 不可逆命令在两端均不渲染，无裁剪/旧矩形裁剪与旧单函数/无变换基线不回归

### Requirement: 数值安全、确定性、兼容性与 1.18 文档证据（版本 1.18）
`TransformList::new` SHALL 拒绝空与超过 8 项，并安全归一每项非有限/极端/负零值；仿射组合、逆、映射、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果 SHALL 有限、负零归零且无 panic；相同输入重复布局 SHALL 逐项确定。实现 SHALL 记录并验证列表顺序、单一原点、奇异、精确裁剪、局部 SDF、命中、`Clip` 仅 `Clone`、旧单函数断言与 GPU uniform/storage 兼容，完成成熟库评估并更新语言/几何/架构/蓝图/验证文档至 `1.18`，保留 `skewX`/`skewY`、百分比/`calc()`、三维、`clip-path`、动画与完整 CSS transform 等非目标。

#### Scenario: 极端输入、重复布局与 1.17 基线回归

- **WHEN** 注入 `NaN`、无穷、极端数值、0/1/2/8/9 项列表边界、零缩放、奇异/极端组合、极端原点与多层列表裁剪，连续布局两次并运行旧无变换及单函数基线
- **THEN** 非法容量构造失败；合法场景所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段有限、负零归零、两次逐项一致且无 panic，奇异列表不显示不可命中，1.17 基线不回归

#### Scenario: 文档准确反映 1.18 能力与剩余边界

- **WHEN** 实现完成后对照变更规格检查 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档移除多函数列表未实现表述，记录 1.18 列表语法/上限/顺序/单一原点、公开模型、元数据、精确裁剪、局部 SDF、双后端兼容、真实验证命令与结果，并保留全部未实现非目标
