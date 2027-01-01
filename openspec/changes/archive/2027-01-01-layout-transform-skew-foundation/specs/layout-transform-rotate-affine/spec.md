# layout-transform-rotate-affine Specification

## REMOVED Requirements

### Requirement: Affine2D、Rotate 与精确几何公开模型（版本 1.16）
**Reason**: 1.17 在 `Affine2D` 新增 `skew_degrees`，并将 `Transform` 与 `LayoutNode` 扩展至 `Skew` 及其自身角度字段。
**Migration**: 改用下方“Affine2D::skew_degrees、Skew 与精确几何公开模型（版本 1.17）”。

### Requirement: style! 编译期 rotate 角度语法与角度规则（版本 1.16）
**Reason**: 角度规则需区分 `rotate` 的 `(-180, 180]` 归一与 `skew` 的严格单位、有限 `f32`、不按模 `180` 改写存储角以及矩阵阶段 `tan` 周期处理。
**Migration**: 改用下方“style! 编译期 rotate/skew 角度语法与角度规则（版本 1.17）”。

### Requirement: transform-origin、未缩放基准与祖先仿射传播（版本 1.16）
**Reason**: 本地原心与祖先 `parent ∘ own` 传播扩展至第四个 `Skew` 变体，并需保持布局/包含块求解不写回。
**Migration**: 改用下方“transform-origin、未缩放基准与祖先仿射传播（版本 1.17）”。

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与可见性（版本 1.16）
**Reason**: 精确凸裁剪与可见性需覆盖 skew 平行四边形、双轴奇异行列式与极端映射降级，继续禁止 AABB 替代。
**Migration**: 改用下方“Clip 精确凸裁剪、overflow-clip-margin 与可见性（版本 1.17）”。

### Requirement: 显示列表、局部空间 SDF 与精确命中（版本 1.16）
**Reason**: 显示、局部圆角/描边与逆仿射命中需覆盖 skew 变形和奇异节点跳过，同时保留 1.16 局部空间语义。
**Migration**: 改用下方“显示列表、局部空间 SDF 与精确命中（版本 1.17）”。

### Requirement: CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.16）
**Reason**: 1.17 需确认 skew 复用既有 GPU uniform/半平面 storage buffer 与局部 SDF，不新增后端特定分支。
**Migration**: 改用下方“CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.17）”。

### Requirement: 数值安全、确定性、兼容性与 1.16 文档证据（版本 1.16）
**Reason**: 1.17 增加 skew 数值规则、测试矩阵与文档边界，并从剩余非目标移除受限 `skew`。
**Migration**: 改用下方“数值安全、确定性、兼容性与 1.17 文档证据（版本 1.17）”。

## ADDED Requirements

### Requirement: Affine2D::skew_degrees、Skew 与精确几何公开模型（版本 1.17）
`rgui_graphics_core` SHALL 公开 `Affine2D`/`ConvexPolygon`，`rgui_lang` 重导出 `Affine2D`/`Point`。`Affine2D` SHALL 提供单位、平移、缩放、旋转、`skew_degrees`、映射、`after` 与逆变换，使用 `f64` 中间精度、负零归一，奇异或非有限时为不可逆。`skew_degrees(x,y)` MUST 生成 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0` 的 CSS 切变：非有限角按零，有限角取对 `180` 的余数，精确 `0/45/135deg` 返回 `0/1/-1`，精确 `90deg` 正向钳制到 `MAX_AFFINE_COMPONENT`，系数有限且负零归零。`Transform` SHALL 扩展为四变体并保持既有派生；`LayoutNode` 新增自身 `rotate`/`skew_x_degrees`/`skew_y_degrees`（否则零）及局部几何/仿射/精确多边形字段。

#### Scenario: 仿射构造、skew 矩阵、组合与逆变换顺序正确

- **WHEN** 构造平移、缩放、旋转与单/双轴 skew 并计算 `outer.after(inner)`、映射点与逆矩阵
- **THEN** 组合先应用 `inner` 再应用 `outer`，skew 公开字段符合 CSS 切变公式，逆矩阵映射回原点，结果使用 `f64` 中间精度且负零归零；非有限输入、零缩放、奇异双轴 skew（如 `skew_degrees(45, 45)`、`skew_degrees(30, 60)`）或逆结果非有限时逆变换为 `None`

#### Scenario: 布局树同时提供局部几何、最终仿射、精确多边形与保守 AABB

- **WHEN** 对无变换、平移、缩放、旋转、skew 与非均匀缩放节点完成布局
- **THEN** `local_border_box` 与 `local_content_box` 保存局部未缩放几何，`local_to_final` 把局部坐标映射到最终世界，`border_polygon`/`content_polygon` 为精确最终凸多边形（skew 矩形映射为平行四边形），`border_box`/`content_box` 分别为对应多边形的保守 AABB；`rotate`/`skew_x_degrees`/`skew_y_degrees` 仅记录自身规范值，否则为零

### Requirement: style! 编译期 rotate/skew 角度语法与角度规则（版本 1.17）
`style!` SHALL 大小写敏感地在编译期接受单函数 `rotate(<angle>deg)` 与 `skew(<angle>deg[, <angle>deg])`；角度仅允许可选符号、ASCII 数字、至多一个小数点与紧邻小写 `deg`。非法单位、数值、大小写、`skewX`/`skewY`、参数分隔/数量、多函数、额外 token 与畸形括号 MUST 编译失败并含 `transform`/`rotate`/`skew` 语境。负零归零；rotate 归一化到 `(-180, 180]`，0/±90/±180 使用精确矩阵值；skew 单参数 Y 角为零，须为有限 `f32`，存储角不取模，程序化非有限角归零、极端角钳制到 `±MAX_LAYOUT_EXTENT`。显式零 rotate/skew SHALL 保持 `Some`，`Style.transform` 仍只允许单函数。

#### Scenario: 合法 rotate/skew 展开并规范化

- **WHEN** `style!` 声明 `rotate(45deg)`、`rotate(-0.5deg)`、`rotate(+90deg)`、`rotate(180deg)`、`rotate(-180deg)`、`rotate(-0.0deg)`、`skew(20deg)`、`skew(-0.5deg, +30deg)`、`skew(0deg)` 或 `skew(-0.0deg, -0.0deg)`，并含重复声明
- **THEN** 编译期展开为 `Some(Transform::Rotate { degrees })` 或 `Some(Transform::Skew { x_degrees, y_degrees })`，重复声明取最后一次，旋转角落入 `(-180, 180]`，skew 单参数 Y 角为零且存储角度不取模，负零均归零，旋转 90/180 映射使用精确矩阵值，编译后不存在运行期 CSS 解析路径

#### Scenario: 非法 rotate/skew 语法在编译期失败

- **WHEN** 尝试编译 `rotate(45)`、`skew(20)`、`rotate(0.5rad)`、`skew(0.5rad)`、`rotate(1turn)`、`skew(1turn)`、`rotate(100grad)`、`rotate(50%)`、`skew(50%)`、`rotate(calc(1deg + 2deg))`、`skew(calc(1deg + 2deg))`、`skew(1e2deg)`、`skew(NaNdeg)`、`skew(infinitedeg)`、`rotate(90DEG)`、`skew(90DEG)`、`skewX(10deg)`、`skewY(10deg)`、`translate(1px) rotate(90deg)`、`skew(10deg) scale(2)` 或带额外 token/畸形逗号的 rotate/skew
- **THEN** 编译失败，诊断指出 `transform`/`rotate`/`skew` 声明错误，不生成可执行样式、降级值或运行期解析回退

### Requirement: transform-origin、未缩放基准与祖先仿射传播（版本 1.17）
正常流/定位求解结果、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；`Translate` 不移动原点，`Scale`、`Rotate` 与 `Skew` SHALL 围绕节点本地、未缩放边框盒坐标系中的 `transform_origin` 执行，其中 skew 自身矩阵为 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`。缺省原点为本地边框盒中心，显式原点保持本地坐标。`local_to_final` SHALL 先应用节点自身变换，再按父到根逆序应用祖先仿射，满足 `parent ∘ own`。父级旋转、缩放/非均匀缩放、平移或 skew SHALL 影响后代最终位置、形状、裁剪与命中，但 MUST NOT 写回正常流、flex 布局、尺寸、滚动范围/偏移、粘性求解输入或绝对/固定包含块求解。`transform_origin` 单独声明不构成有效 transform；`Rotate(0)`、`Skew(0, 0)` 与其他显式有效变换构成有效 transform。

#### Scenario: 原点与祖先逆序仿射影响后代最终几何

- **WHEN** 祖先声明 `rotate(90deg)`、`skew(20deg, -10deg)` 或非均匀 `scale(2, 0.5)`，子节点声明以显式/缺省原点旋转、缩放或 skew，并组合相对偏移、滚动与粘性位移
- **THEN** 子节点基准保持未缩放输入，`local_to_final` 精确执行自身绕原点变换后应用祖先链，后代最终非奇异多边形、AABB 与裁剪按组合结果变化，布局几何/滚动/粘性/包含块字段不变；奇异组合节点令 `visible = false`

#### Scenario: 固定条件隔离与显式零角有效性

- **WHEN** 固定节点位于有或没有有效 transform 祖先的子树中，并分别声明 `rotate(0deg)`、`skew(0deg)`、`skew(0deg, 0deg)` 或仅声明 `transform-origin`
- **THEN** 显式零角使节点成为有效 transform 候选与层叠上下文；无有效 transform 祖先的固定节点重置祖先滚动、位移、仿射与裁剪到目标视口，有候选祖先时继续消费祖先精确仿射链

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与可见性（版本 1.17）
`Clip` SHALL 保留 `{ rect, polygon }`、`Debug + Clone + PartialEq`（仅 `Clone`）与 `Clip::new(rect)` 兼容，调用点使用 `.clone()`。节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先在本地扩展再随仿射变换并入凸交集，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非负内容、非奇异仿射及边框与裁剪正面积交集；零缩放、奇异 skew、映射溢出或零宽高节点不可见，不得用倾斜 AABB 判定。

#### Scenario: rotate/skew 祖先与逐轴裁剪精确求交

- **WHEN** 多层旋转、skew 或缩放祖先分别设置 `overflow: hidden`、`overflow: clip`、`overflow-x`/`overflow-y` 与 `overflow-clip-margin`，后代边框位于倾斜 AABB 内但在精确裁剪多边形外或反之
- **THEN** `clip_polygon` 为逐层精确凸交集，`clip_rect` 为其保守 AABB，`visible` 按精确边框多边形与裁剪交集的正面积判断，AABB 内的裁剪外区域不可见且不会误判可见

#### Scenario: 边距先本地扩展、Clip 兼容迁移与奇异 skew

- **WHEN** 节点声明 `overflow: clip`、`overflow-clip-margin: 10px` 并声明旋转、skew 与非均匀缩放，或直接调用 `Clip::new(rect)`，或节点具有零缩放轴/双轴奇异 skew
- **THEN** 10px 先在本地 Clip 轴扩展再随仿射变换，`Clip::new(rect)` 保持轴对齐矩形裁剪，`Clip` 以 `Clone` 正常复制；零缩放轴与奇异 skew 节点不可见、无显示命令且 `clip_rect` 不决定可见性

### Requirement: 显示列表、局部空间 SDF 与精确命中（版本 1.17）
`FillRect`/`StrokeRect` SHALL 保留 `affine`，`fill_rect`/`stroke_rect` 以单位矩阵保持兼容。显示命令 SHALL 消费 `local_border_box`、`local_to_final` 与精确 `Clip`，不得假设矩形等于最终 `border_box`；圆角/描边定义在局部空间并随旋转、skew、非均匀缩放变形。CPU/GPU 以同一逆仿射映射到局部空间计算 SDF；命中 SHALL 先精确 `clip_polygon` 再逆仿射到 `local_border_box`，奇异矩阵不可命中，不得使用 AABB。显示列表 MUST 跳过 `visible = false` 或不可逆节点。

#### Scenario: 显示命令、局部圆角/描边与反仿射命中一致

- **WHEN** 对包含旋转、skew、非均匀缩放、负缩放、零缩放、局部圆角与描边宽度的布局树执行显示列表与命中测试
- **THEN** 每条非奇异命令由局部几何和最终仿射精确生成，圆角/描边随仿射旋转、倾斜和缩放变形；命中只命中精确裁剪内、逆仿射后位于本地边框盒内的区域，零缩放/奇异 skew 节点无命令且不可命中，显示顺序与命中优先级由同一 `stacking_order` 决定

#### Scenario: 1.15/1.16 显示断言迁移且不退回 AABB

- **WHEN** 核对已有显示列表测试并对旋转及 skew 矩形的 AABB 角外点、精确多边形内点与边界点执行命中
- **THEN** 测试断言命令矩形经仿射映射等于最终边框多边形而非字面等于最终 `border_box`，AABB 角外点不被误命中，精确裁剪内且局部边框内点按最上层顺序命中

### Requirement: CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.17）
CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 的局部矩形、`Affine2D` 与精确 `Clip`，并使用同一逆仿射到局部空间的圆角/描边 SDF；不可逆命令不渲染。GPU scissor SHALL 仅作为 `Clip.rect ∩ viewport` 的保守优化，精确旋转/倾斜裁剪 MUST 由 shader 对 `Clip.polygon` 生成的全部凸半平面判断，不得截断或退回 AABB。GPU uniform 布局与 `UNIFORM_SIZE` SHALL 保持 1.16 扩展以携带逆仿射与半平面数量，变长半平面 SHALL 通过只读 storage buffer 提供；1.17 skew MUST NOT 新增后端特异 shader 分支或改变 uniform/storage 字段布局，CPU/GPU 在既有容差内输出一致。

#### Scenario: GPU 半平面精确裁剪与 CPU 一致

- **WHEN** CPU 与 GPU 渲染包含 rotate/skew 祖先裁剪、非均匀缩放、局部圆角/描边与精确多边形边界的同一 `DisplayList`
- **THEN** GPU 使用既有扩展 uniform、逆仿射与全部半平面 storage buffer 完成精确裁剪，scissor 仅缩小绘制范围；CPU/GPU 在同一既有容差内产生一致的倾斜/旋转裁剪边缘、圆角/描边像素与透明区域，不出现 AABB 角外溢出

#### Scenario: 奇异显示命令与无裁剪基线

- **WHEN** 显示列表包含不可逆仿射命令（含 `skew(45deg, 45deg)`、`skew(30deg, 60deg)`）、`clip: None`、`Clip::new(rect)` 或旧无 transform 单位矩阵命令
- **THEN** 不可逆命令在两端均不渲染，无裁剪/旧矩形裁剪按同一保守 scissor 与精确半平面正确处理，旧无变换渲染基线不回归

### Requirement: 数值安全、确定性、兼容性与 1.17 文档证据（版本 1.17）
程序化 transform/原点 SHALL 安全归一非有限值（Translate/原点归零、Scale 归 `1.0`、Rotate 与 Skew 角归 `0.0`），极端有限值钳制；仿射、逆、映射、凸求交与 AABB 使用 `f64` 中间精度，公开结果有限、负零归零且无 panic。相同输入重复布局 SHALL 逐项确定。实现 SHALL 记录并验证 skew、局部 SDF、`Clip` 仅 `Clone` 与旧断言兼容，完成成熟库评估并更新语言/几何/架构/蓝图/验证文档至 `1.17`，保留 `skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path` 与其余非目标。

#### Scenario: 极端输入、重复布局、旧基线与奇异确定

- **WHEN** 样式 API 注入 `NaN`、无穷、极大数值、零缩放、极端原点、双轴奇异/极端 skew 与多层旋转/倾斜/裁剪，连续布局两次并比较公开结果；同时运行旧无 transform、单位仿射与 1.16 基线场景
- **THEN** 所有公开仿射、多边形、AABB、裁剪与可见字段有限、负零归零且两次结果逐项一致，无 panic，奇异命令不显示且不可命中；旧无 transform 几何、显示与命中基线不回归

#### Scenario: 文档准确反映 1.17 能力与剩余边界

- **WHEN** 实现完成后对照变更规格检查 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档移除二维 `skew` 未实现表述及旧三变体/非目标描述，记录 1.17 的受限 skew 语法与矩阵、精确凸裁剪、局部 SDF、GPU storage buffer 兼容、真实验证命令与结果，并保留所有未实现非目标
