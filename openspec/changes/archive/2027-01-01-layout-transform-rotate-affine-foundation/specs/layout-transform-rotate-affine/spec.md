# layout-transform-rotate-affine Specification

## Purpose
定义版本 `1.16` 的受限静态二维旋转、仿射变换与精确凸多边形裁剪：新增 `Transform::Rotate`、公开 `Affine2D`/`ConvexPolygon`，以局部未缩放几何、局部到最终仿射、精确多边形和保守 AABB 贯通布局、裁剪、显示、命中、无窗口交互与 CPU/GPU 渲染。

## ADDED Requirements

### Requirement: Affine2D、Rotate 与精确几何公开模型（版本 1.16）
`rgui_graphics_core` SHALL 公开 `Affine2D` 与 `ConvexPolygon`，`rgui_lang` 根模块重导出 `Affine2D` 并继续重导出 `Point`。`Affine2D` SHALL 以 2×3 矩阵提供单位、平移、缩放、旋转、点映射、`outer.after(inner)` 组合与逆变换，使用 `f64` 中间精度并归一负零，非有限、奇异或逆结果非有限时视为不可逆。`Transform` SHALL 扩展为 `Translate { x, y }`、`Scale { x, y }`、`Rotate { degrees }` 并保持 `Debug + Clone + Copy + PartialEq`。`LayoutNode` SHALL 保留 AABB 字段并新增 `rotate`、局部边框/内容盒、`local_to_final`、边框/内容/裁剪多边形字段。

#### Scenario: 仿射构造、组合与逆变换顺序正确

- **WHEN** 构造平移、缩放与旋转并计算 `outer.after(inner)`、映射点与逆矩阵
- **THEN** 组合先应用 `inner` 再应用 `outer`，逆矩阵映射回原点，结果使用 `f64` 中间精度且负零归一；非有限输入、零缩放奇异矩阵或逆结果非有限时逆变换为 `None`

#### Scenario: 布局树同时提供局部几何、最终仿射、精确多边形与保守 AABB

- **WHEN** 对无变换、平移、缩放、旋转与非均匀缩放节点完成布局
- **THEN** `local_border_box` 与 `local_content_box` 保存局部未缩放几何，`local_to_final` 把局部坐标映射到最终世界，`border_polygon`/`content_polygon` 为精确最终凸多边形，`border_box`/`content_box` 分别为对应多边形的保守 AABB；`rotate` 仅记录自身旋转，否则为 `0.0`

### Requirement: style! 编译期 rotate 角度语法与角度规则（版本 1.16）
`style!` SHALL 在编译期、大小写敏感地接受 `transform: rotate(<angle>deg)`，其中角度只允许可选 `+`/`-`、ASCII 数字与至多一个小数点并严格带小写 `deg`。编译器 MUST 拒绝裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、`NaN`、`infinite`、错误大小写、多函数 transform 列表、额外 token 与畸形括号，并在诊断中包含 `transform`/`rotate` 语境。角度 `-0.0` SHALL 归一为 `0.0`；有限角度 SHALL 归一化到 `(-180, 180]`；程序化非有限角度 SHALL 归一为 `0.0`；`0`、`±90`、`±180` SHALL 使用精确矩阵常量。`rotate(0deg)` SHALL 保持 `Style.transform.is_some()`；`Style.transform` 仍只允许单个函数。

#### Scenario: 合法 rotate 展开并规范化

- **WHEN** `style!` 声明 `rotate(45deg)`、`rotate(-0.5deg)`、`rotate(+90deg)`、`rotate(180deg)`、`rotate(-180deg)` 或 `rotate(-0.0deg)`，并含重复声明
- **THEN** 编译期展开为 `Some(Transform::Rotate { degrees })`，重复声明取最后一次，角度落入 `(-180, 180]`、负零归零，90/180 映射使用精确矩阵值，编译后不存在运行期 CSS 解析路径

#### Scenario: 非法 rotate 语法在编译期失败

- **WHEN** 尝试编译 `rotate(45)`、`rotate(0.5rad)`、`rotate(1turn)`、`rotate(100grad)`、`rotate(50%)`、`rotate(calc(1deg + 2deg))`、`rotate(1e2deg)`、`rotate(NaNdeg)`、`rotate(infinitedeg)`、`rotate(90DEG)`、`translate(1px) rotate(90deg)` 或带额外 token 的 rotate
- **THEN** 编译失败，诊断指出 `transform`/`rotate` 声明错误，不生成可执行样式、降级值或运行期解析回退

### Requirement: transform-origin、未缩放基准与祖先仿射传播（版本 1.16）
正常流/定位求解结果、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；`Translate` 不移动原点，`Scale` 与 `Rotate` SHALL 围绕节点本地、未缩放边框盒坐标系中的 `transform_origin` 执行。缺省原点为本地边框盒中心，显式原点保持本地坐标。`local_to_final` SHALL 先应用节点自身变换，再按父到根逆序应用祖先仿射，满足 `parent ∘ own`。父级旋转、缩放/非均匀缩放或平移 SHALL 影响后代最终位置、形状、裁剪与命中，但 MUST NOT 写回正常流、flex 布局、尺寸、滚动范围/偏移、粘性求解输入或绝对/固定包含块求解。`transform_origin` 单独声明不构成有效 transform；`Transform::Rotate(0)` 构成有效 transform。

#### Scenario: 原点与祖先逆序仿射影响后代最终几何

- **WHEN** 祖先声明 `rotate(90deg)` 或非均匀 `scale(2, 0.5)`，子节点声明以显式/缺省原点旋转或缩放，并组合相对偏移、滚动与粘性位移
- **THEN** 子节点基准保持未缩放输入，`local_to_final` 精确执行自身绕原点变换后应用祖先链，后代最终多边形、AABB 与裁剪按组合结果变化，布局几何/滚动/粘性/包含块字段不变

#### Scenario: 固定条件隔离与显式零旋转有效性

- **WHEN** 固定节点位于有或没有有效 transform 祖先的子树中，并分别声明 `rotate(0deg)` 或仅声明 `transform-origin`
- **THEN** 仅 `rotate(0deg)` 使节点成为有效 transform 候选与层叠上下文；无有效 transform 祖先的固定节点重置祖先滚动、位移、仿射与裁剪到目标视口，有候选祖先时继续消费祖先精确仿射链

### Requirement: Clip 精确凸裁剪、overflow-clip-margin 与可见性（版本 1.16）
`Clip` SHALL 包含保守 `rect: Rect` 与精确 `polygon: ConvexPolygon`，`Clip::new(rect)` SHALL 保持调用兼容并生成对应矩形凸多边形；`Clip` 有意只保留 `Debug + Clone + PartialEq` 而移除 `Copy`，调用点迁移为 `.clone()` 并在文档中记录。节点 `clip_polygon` SHALL 为目标视口与所有有效祖先裁剪的精确凸交集；节点自身 overflow 只裁剪后代。`overflow-clip-margin` SHALL 先在本地 `Clip` 轴非负扩展，再随节点与祖先仿射变换为精确边界，最后与继承凸裁剪求交；非 `Clip` 溢出不扩展。`clip_rect` SHALL 为 `clip_polygon` 的保守 AABB。`visible` SHALL 由精确 `border_polygon` 与 `clip_polygon` 的正面积交集、正本地宽高、非奇异仿射与非负内容尺寸共同决定，不得以旋转后 AABB 相交代替；零缩放轴或零宽高节点不可见。

#### Scenario: 旋转祖先与逐轴裁剪精确求交

- **WHEN** 多层旋转/缩放祖先分别设置 `overflow: hidden`、`overflow: clip`、`overflow-x`/`overflow-y` 与 `overflow-clip-margin`，后代边框位于旋转 AABB 内但在精确裁剪多边形外或反之
- **THEN** `clip_polygon` 为逐层精确凸交集，`clip_rect` 为其保守 AABB，`visible` 按精确边框多边形与裁剪交集的正面积判断，AABB 内的裁剪外区域不可见且不会误判可见

#### Scenario: 边距先本地扩展、Clip 兼容迁移与零缩放

- **WHEN** 节点声明 `overflow: clip`、`overflow-clip-margin: 10px` 并声明旋转与非均匀缩放，或直接调用 `Clip::new(rect)`，或将节点缩放到零轴
- **THEN** 10px 先在本地 Clip 轴扩展再随仿射变换，`Clip::new(rect)` 保持轴对齐矩形裁剪，`Clip` 以 `Clone` 正常复制；零缩放轴节点不可见且 `clip_rect` 不决定可见性

### Requirement: 显示列表、局部空间 SDF 与精确命中（版本 1.16）
`FillRect`/`StrokeRect` SHALL 新增 `affine: Affine2D`，既有 `DisplayList::fill_rect`/`stroke_rect` 辅助方法 SHALL 以单位矩阵保持签名兼容。布局显示命令 SHALL 使用 `local_border_box`、`local_to_final` 与精确继承 `Clip`，不得假设命令矩形等于最终 `border_box`。圆角半径与描边宽度 SHALL 定义在局部空间，随旋转与非均匀缩放一起变形；1.15 “缩放不改变边框宽度/圆角半径”的旧断言 SHALL 迁移为新语义测试。CPU/GPU SHALL 用同一逆仿射把屏幕像素映射回局部形状空间，再计算圆角矩形/描边 SDF。命中测试 SHALL 先检查精确 `clip_polygon`，再以逆仿射映射到局部空间并检查 `local_border_box`；不可逆/奇异矩阵不可命中，不能使用旋转 AABB 作为命中真值。

#### Scenario: 显示命令、局部圆角/描边与反仿射命中一致

- **WHEN** 对包含旋转、非均匀缩放、负缩放、零缩放、局部圆角与描边宽度的布局树执行显示列表与命中测试
- **THEN** 每条命令由局部几何和最终仿射精确生成，圆角/描边随仿射旋转和缩放变形；命中只命中精确裁剪内、逆仿射后位于本地边框盒内的区域，零缩放/奇异节点不可命中，显示顺序与命中优先级由同一 `stacking_order` 决定

#### Scenario: 1.15 显示断言迁移且不退回 AABB

- **WHEN** 核对已有显示列表测试并对旋转矩形的 AABB 角外点、精确多边形内点与边界点执行命中
- **THEN** 测试断言命令矩形经仿射映射等于最终边框多边形而非字面等于最终 `border_box`，AABB 角外点不被误命中，精确裁剪内且局部边框内点按最上层顺序命中

### Requirement: CPU/GPU 精确凸裁剪、局部 SDF 与统一显示契约（版本 1.16）
CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 的局部矩形、`Affine2D` 与精确 `Clip`，并使用同一逆仿射到局部空间的圆角/描边 SDF；不可逆命令不渲染。GPU scissor SHALL 仅作为 `Clip.rect ∩ viewport` 的保守优化，精确旋转裁剪 MUST 由 shader 对 `Clip.polygon` 生成的全部凸半平面判断，不得截断或退回 AABB。GPU uniform 布局与 `UNIFORM_SIZE` SHALL 同步扩展以携带逆仿射与半平面数量，变长半平面 SHALL 通过只读 storage buffer 提供；CPU/GPU 在既有容差内输出一致。

#### Scenario: GPU 半平面精确裁剪与 CPU 一致

- **WHEN** CPU 与 GPU 渲染包含旋转祖先裁剪、非均匀缩放、局部圆角/描边与精确多边形边界的同一 `DisplayList`
- **THEN** GPU 使用扩展 uniform、逆仿射与全部半平面 storage buffer 完成精确裁剪，scissor 仅缩小绘制范围；CPU/GPU 在同一既有容差内产生一致的裁剪边缘、圆角/描边像素与透明区域，不出现 AABB 角外溢出

#### Scenario: 奇异显示命令与无裁剪基线

- **WHEN** 显示列表包含不可逆仿射命令、`clip: None`、`Clip::new(rect)` 或旧无 transform 单位矩阵命令
- **THEN** 不可逆命令在两端均不渲染，无裁剪/旧矩形裁剪按同一保守 scissor 与精确半平面正确处理，旧无变换渲染基线不回归

### Requirement: 数值安全、确定性、兼容性与 1.16 文档证据（版本 1.16）
程序化 transform 与原点 SHALL 对非有限值采用有限安全归一（Translate/原点归零、Scale 归 `1.0`、Rotate 归 `0.0`），有限极端值钳制到安全范围；仿射组合、逆变换、点映射、凸求交与 AABB 计算 SHALL 使用 `f64` 中间精度并保持公开结果有限、负零归零、无 panic。相同输入重复布局 SHALL 逐项产生相同几何、裁剪、可见性、层叠顺序、显示命令与命中结果。实现 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档至 `1.16`，明确记录 rotate、精确仿射、局部 SDF、`Clip` 的 `Copy -> Clone` 迁移与 1.15 断言迁移，同时保留 `skew`/多函数/百分比/`calc`/三维/`clip-path`/文本缩放/grid/文本测量/增量布局等非目标。

#### Scenario: 极端输入、重复布局与旧基线确定

- **WHEN** 样式 API 注入 `NaN`、无穷、极大数值、零矩阵/零缩放、极端原点与多层旋转/裁剪，连续布局两次并比较公开结果；同时运行旧无 transform 与单位仿射场景
- **THEN** 所有公开仿射、多边形、AABB、裁剪与可见字段有限、负零归零且两次结果逐项一致，无 panic；旧无 transform 几何、显示与命中基线不回归

#### Scenario: 文档准确反映 1.16 能力与剩余边界

- **WHEN** 实现完成后对照变更规格检查 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档移除 `rotate` 与通用仿射未实现、边框/圆角不随缩放变形等旧表述，记录 1.16 的精确凸裁剪、局部 SDF、GPU storage buffer、真实验证命令与结果，并保留所有未实现非目标

