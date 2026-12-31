# layout-transform-scale-origin Specification

## Purpose
定义版本 `1.15` 的受限静态二维缩放基础：公开 `Transform::Scale`、`Style.transform_origin` 与 `LayoutNode.translate/scale/transform_origin`，编译期接受受限 `scale(...)` 与 `transform-origin` 语法，并以确定的轴对齐顺序参与最终视觉传播、裁剪、显示、命中与交互，同时保持正常流、滚动、粘性和包含块求解不写回缩放。

## ADDED Requirements

### Requirement: Scale、Point 与 Style、LayoutNode 公开字段兼容
`rgui_lang` 根模块 SHALL 公开并重导出 `Point`；`Transform` SHALL 扩展为 `Translate { x, y }` 与 `Scale { x, y }`，保持 `Debug + Clone + Copy + PartialEq` 与既有构造兼容。`Style` SHALL 新增 `transform_origin: Option<Point>` 并与其他字段独立级联。`LayoutNode` SHALL 新增公开归一化字段 `translate: Point`（仅自身 `Translate`，否则 `(0, 0)`）、`scale: Point`（仅自身 `Scale`，否则 `(1, 1)`）与 `transform_origin: Point`（本地边框盒坐标系中的解析原点），并保持既有公开字段与布局入口签名兼容。

#### Scenario: 缺省与显式 Scale 的字段语义独立

- **WHEN** 分别构造无 `transform`、`Transform::Translate { x: 4.0, y: -2.0 }` 与 `Transform::Scale { x: 2.0, y: 0.5 }` 的样式并布局
- **THEN** 对应 `LayoutNode.scale` 分别为 `(1, 1)`、`(1, 1)` 与 `(2, 0.5)`，`LayoutNode.translate` 分别为 `(0, 0)`、`(4, -2)` 与 `(0, 0)`，且 `transform_origin` 均为本地已解析有限坐标

#### Scenario: transform_origin 逐字段独立级联

- **WHEN** 前一条规则声明 `transform-origin: 10px 20px`，后一条规则声明 `transform: scale(2)` 或只声明其他样式字段
- **THEN** 后一条规则没有 `transform_origin` 时保留前一条原点，声明新原点时覆盖前一条；任一规则不改变另一规则已确认的 `transform` 存在性与变换值

### Requirement: style! 编译期接受受限 scale 与 transform-origin 语法
`style!` SHALL 在编译期、大小写敏感地接受 `transform: scale(s)`、`transform: scale(sx, sy)` 与 `transform-origin: <x> <y>`。`scale` 单参数等价于 `(s, s)`；每个缩放参数只允许可选 `+`/`-`、至多一个小数点与至少一个 ASCII 数字，不得带单位。`transform-origin` 必须恰好有两个由 ASCII 空白分隔的坐标，每个坐标允许可选 `+`/`-`、裸数字或小写 `px`。声明内重复属性取最后一次，`-0.0` SHALL 归一化为 `0.0`。编译器 MUST 拒绝 `scale` 的 `%`、`px`、关键字、`calc()`、表达式、科学计数法、`NaN`、`infinite`、超出 `f32`、空参数、额外逗号或 token；MUST 拒绝 `transform-origin` 的单值/三值/四值、百分比、关键字、表达式、科学计数法与非约定单位，并在诊断中包含对应属性语境；不得生成可执行规则或运行期解析路径。

#### Scenario: 合法静态声明展开为公开值

- **WHEN** `style!` 包含 `transform: scale(1.5)`、`transform: scale(+2, -0.25)` 与 `transform-origin: 12px -4.5`，并有重复的 `transform-origin` 声明
- **THEN** 编译期分别展开为对应 `Transform::Scale` 值，单参数同时设置两轴，重复原点以最后一次为准，负零值归一化为 `0.0`，不生成运行期解析代码

#### Scenario: 非约定语法给出属性语境诊断

- **WHEN** 尝试编译 `transform: scale(50%)`、`transform: scale(1px)`、`transform: scale(1e2)`、`transform: scale(calc(1 + 1))`、`transform-origin: center`、`transform-origin: 10% 20px` 或 `transform-origin: 1px 2px 3px`
- **THEN** 编译失败且每条诊断指出 `transform` 或 `transform-origin` 声明错误，不产生可执行样式规则

### Requirement: transform-origin 缺省解析为本地边框盒中心
`Style.transform_origin == None` 时，布局 SHALL 在节点本地、未缩放的边框盒坐标系中把原点解析为 `(width / 2, height / 2)`。`Some(Point { x, y })` SHALL 经有限归一化后保留为本地坐标，不随内边距、祖先平移或祖先缩放改变其本地数值；其最终全局位置随节点基准盒与祖先变换链移动。`transform_origin` SHALL NOT 单独构成有效 `transform`、绝对/固定包含块候选或层叠上下文；它只在存在有效 `transform` 时参与围绕原点的缩放。

#### Scenario: 缺省原点居中缩放

- **WHEN** 尺寸为 `(100, 60)` 的节点无 `transform-origin` 且声明 `transform: scale(2)`，其未缩放边框盒原点为 `(10, 20)`
- **THEN** `LayoutNode.transform_origin` 为 `(50, 30)`，最终边框盒相对中心 `(60, 50)` 向四周各扩展一半，得到尺寸 `(200, 120)` 且中心保持不变

#### Scenario: 单独声明 transform-origin 不建立上下文

- **WHEN** 两个非根节点都使用 `z-index: auto` 且无 `transform`，其中一个只声明 `transform-origin: 10px 20px`
- **THEN** 两个节点都不建立层叠上下文，也不成为绝对或固定定位包含块候选；只声明原点不产生缩放或有效 transform 判定

### Requirement: 轴对齐组合顺序固定为未缩放基准、自身变换、祖先逆序链
系统 SHALL 以未缩放视觉基准 `P_i = B_i + S_i + R_i + Q_i` 为输入，其中 `B_i` 为正常流/定位求解边框盒，`S_i` 为祖先滚动位移，`R_i` 为相对偏移，`Q_i` 为粘性视觉位移。节点自身 `Translate(t)` SHALL 计算 `p + t` 且不读取原点；自身 `Scale(s)` SHALL 计算 `o_i + (p - o_i) * s`，其中 `o_i = P_i.top_left + local_origin_i`。每个节点 SHALL 先完成自身变换，再按直接父到根的逆序消费祖先变换链；父级缩放 SHALL 作用于后代的滚动后位置、相对与粘性视觉位移、自身平移和自身缩放结果。该顺序不可交换，不得把缩放折叠为加法累计或把祖先缩放写回基准盒求解。

#### Scenario: 祖先缩放作用于后代自身平移与缩放

- **WHEN** 父节点围绕自身原点声明 `scale(2)`，子节点位于父内容坐标 `(10, 10)`、尺寸 `(20, 10)` 且声明 `translate(5, 0)` 或 `scale(0.5)`
- **THEN** 父级先给出子节点的未缩放基准位置，子节点先完成自身平移/缩放，再被父级链按父原点反射为最终轴对齐边框；改变平移与缩放的组合结果符合固定逆序链而非错误交换律

#### Scenario: 滚动、相对与粘性先于自身和祖先缩放消费

- **WHEN** 节点路径同时包含滚动偏移、相对定位偏移、粘性视觉位移、自身缩放与父级缩放
- **THEN** 滚动、相对与粘性先组成未缩放视觉基准，自身缩放按其自身解析原点执行，父级缩放再作用于该结果；滚动范围、相对求解和粘性求解输入本身不包含缩放结果

### Requirement: 父级缩放影响后代最终几何但不写回布局
缩放 SHALL 只进入最终视觉阶段，SHALL NOT 改变正常流、节点布局尺寸、兄弟分配、父尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动容器身份、最大滚动范围、归一化滚动偏移或粘性求解输入。父级缩放 SHALL 影响所有非重置后代最终位置与轴对齐尺寸，`Absolute` 后代也消费祖先缩放链；所有绝对/固定包含块与 inset/自动尺寸求解继续使用祖先未缩放 `content_box`。

#### Scenario: 缩放前后正常流与滚动/粘性求解输入相同

- **WHEN** 对同一视图分别移除或添加祖先 `scale(3, 0.5)`，保持所有布局、定位、溢出和粘性字段不变
- **THEN** 节点数量、ID、子树关系、`source_path`、布局盒、滚动范围、滚动偏移结果、粘性活动区间与包含块几何逐项相同，仅最终视觉位置、尺寸与裁剪随缩放变化

#### Scenario: 缩放祖先包含块保持未缩放 content_box

- **WHEN** 一个带 `scale(2)` 的 `Position::Static` 祖先 `content_box` 为 `(10, 20, 100, 60)`，内部绝对定位节点按百分比 inset/宽高求解
- **THEN** 该祖先仍作为最近有效 transform 包含块候选，绝对节点按未缩放的 `(10, 20, 100, 60)` 求解布局盒，之后才消费祖先缩放链得到最终视觉几何

### Requirement: 负缩放与零缩放按轴归一化并决定可见性与命中
缩放后的轴对齐矩形 SHALL 以变换后四角端点逐轴 `min`/`max` 归一化，公开宽高始终非负且负零归零。负缩放 SHALL 对应轴反射并保持归一化后的非负几何；`scale(0)` 对应轴首尾坐标相等且宽高为 `0`。任一最终宽高为 `0`、有效裁剪无正交集或内容盒宽高为负时，节点 `visible = false`，不得生成显示命令且不得命中；由零或负缩放产生的非零最终覆盖区按归一化边界参与命中。

#### Scenario: 负缩放反射并保持正宽高

- **WHEN** 尺寸为 `(40, 20)`、左上角为 `(10, 10)` 的节点以中心 `(30, 20)` 为原点声明 `scale(-1, 2)`
- **THEN** 最终边框盒宽高分别为 `40` 与 `40`、端点关于原点归一化且非负，落在镜像后覆盖区内的点可命中，原覆盖区不再命中

#### Scenario: 零缩放轴使节点不可见且不可命中

- **WHEN** 节点声明 `scale(2, 0)` 或 `scale(0)`，其最终边框盒在零缩放轴宽或高为 `0`
- **THEN** `visible = false`，`display_list` 不为其或受其裁剪的可见后代生成可见命令，命中测试不返回该节点

### Requirement: Scale 参与包含块与原子层叠上下文但求解保持未缩放
有效 `transform` SHALL 继续严格由原始 `Style.transform.is_some()` 判定，包括 `Scale { x: 0.0, y: 0.0 }` 与负缩放。非根节点在 `ZIndex::Integer(_)` 或有效 `transform` 时建立层叠上下文；仅由 `Scale` 触发且 `ZIndex::Auto` 的上下文 SHALL 作为原子正常流上下文，后代不得逃逸。`Scale` 祖先 SHALL 同时作为绝对与固定包含块候选，固定隔离按最近有效 transform 祖先条件执行；包含块和固定 inset 求解仍使用未缩放 `content_box`，不得使用缩放后的视觉框。

#### Scenario: 零缩放仍是有效 transform

- **WHEN** 两个 `z-index: auto` 节点分别声明 `transform: scale(0)` 与缺省 `transform`，其余结构相同
- **THEN** 零缩放节点的 `stacking_context = true`、保持 `ZIndex::Auto` 并作为原子上下文，缺省节点 `stacking_context = false`；零缩放节点也参与包含块候选

#### Scenario: 固定节点在 Scale 祖先内使用未缩放包含块并消费缩放链

- **WHEN** 带 `scale(2)` 的祖先设置 `overflow: hidden` 且 `content_box` 为 `(20, 30, 100, 80)`，内部固定节点按 inset 求解并部分越出该内容盒
- **THEN** 固定节点按未缩放 `content_box` 求解布局，再消费祖先缩放链并经缩放后的祖先最终裁剪区求交；越出最终裁剪交集部分不可见且不可命中

### Requirement: 缩放最终裁剪与 overflow-clip-margin 先本地扩展再缩放
节点最终 `clip_rect` SHALL 由视口与所有缩放后的祖先最终边框盒按对应溢出轴逐层求交，保持单个 `Rect`。节点自身裁剪非固定后代时，`overflow-clip-margin` SHALL 先仅对 `Clip` 轴扩展节点本地未缩放裁剪几何，再把扩展后的本地几何与节点自身缩放及祖先缩放链一起变换，最后与继承裁剪求交；不得直接在缩放后的最终矩形上相加未缩放边距。固定节点无有效 transform 祖先时仍重置裁剪基准到目标视口；`overflow` 与 `transform-origin` 均不建立层叠上下文。

#### Scenario: 裁剪边距随节点和祖先缩放

- **WHEN** 节点设置 `overflow: clip` 与 `overflow-clip-margin: 10px` 并声明 `scale(2)`，其祖先再声明 `scale(0.5)`，子节点位于本地裁剪边界外但位于扩展区域
- **THEN** 10px 边距先在本地扩展裁剪几何，再依次乘以节点缩放与祖先缩放，最终 `clip_rect` 与 `visible` 按该缩放后交集计算，而非在最终边框上使用未缩放 10px 边距

#### Scenario: 缩放祖先逐层求交保留完整节点几何

- **WHEN** 多层缩放祖先设置不同逐轴 `overflow` 并裁剪一个部分越界后代
- **THEN** 后代仍保留完整最终 `border_box`/`content_box`，仅 `clip_rect` 为逐轴缩放后裁剪区交集，`visible` 由正宽高与正交集决定，原点与缩放不写回布局几何

### Requirement: 显示列表、命中与交互统一消费最终缩放几何
`display_list`、`hit_test` 与无窗口交互运行时 SHALL 只消费同一份最终 `LayoutNode.border_box`、`content_box`、`clip_rect`、`visible`、`scale`、`transform_origin` 与 `stacking_order`；不得重新解析 `scale`/`transform-origin`、重算祖先链或重新求交裁剪。显示顺序与命中优先级 SHALL 一致，缩放后的可见/裁剪/层叠结果驱动指针目标、焦点可见性、点击与事件重放。显示列表 SHALL NOT 新增通用 `Affine` 绘制命令；边框宽度、圆角半径、文本与描边不随缩放做各向异性变形。

#### Scenario: 缩放裁剪显示与命中结果一致

- **WHEN** 对包含居中缩放、负缩放、零缩放、祖先裁剪边距与重叠兄弟的布局树调用 `display_list`、`hit_test` 和交互重放
- **THEN** 显示命令矩形等于最终 `border_box`、裁剪等于最终 `clip_rect`，命中按同一 `stacking_order` 返回最上层可见节点，交互事件目标与重放结果一致，不可见节点无命令且不可命中

#### Scenario: 双后端消费同一缩放后显示列表

- **WHEN** CPU 与 GPU 后端渲染同一包含 `scale`、`transform-origin`、相对/滚动/粘性/固定组合及缩放裁剪的 `DisplayList`
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，且不存在后端特异的缩放解释或通用仿射命令

### Requirement: 缩放与原点数值安全、确定性和有界输出
程序化 `Transform::Translate` 非有限分量 SHALL 沿用 `normalize_signed` 归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`。程序化 `Transform::Scale` 非有限分量 SHALL 归一化为 `1.0`，有限极端值 SHALL 钳制到安全上限；`transform_origin` 非有限分量 SHALL 归一化为 `0.0`，有限极端值 SHALL 钳制到安全上限。缩放、原点、传播、裁剪和归一化 SHALL 使用 `f64` 中间精度并完成有限检查/钳制，公开坐标、尺寸、缩放、原点与裁剪保持有限、负零归零、宽高非负；零视口、极大嵌套、负缩放和零缩放不得产生 `NaN`、无穷或 panic，相同输入重复布局 SHALL 逐项一致。

#### Scenario: 非有限与极端程序化值被安全归一化

- **WHEN** 通过样式 API 构造 `Scale { x: NaN, y: inf }`、`Scale { x: -inf, y: 1.0e38 }`、包含极端/非有限分量的 `transform_origin` 与极端 `translate`
- **THEN** `scale` 非有限分量归一化为 `1.0`、`translate` 非有限分量归零、`transform_origin` 非有限分量归零，有限极端值钳制到安全上限，全部公开字段有限且负零归零

#### Scenario: 极端嵌套与重复布局确定

- **WHEN** 对包含多层正负/零缩放、极端原点、缩放裁剪、条件固定、滚动与粘性的视图连续执行两次布局并查询显示与命中
- **THEN** 两次布局的全部节点、最终几何、裁剪、可见性、层叠顺序、显示命令与命中结果逐项相同且全程无 panic

### Requirement: 文档与验证证据记录版本 1.15 的缩放原点边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录 `Transform::Scale`、`transform_origin`、`style!` 语法、中心原点解析、非交换组合顺序、未缩放布局/滚动/包含块、负/零缩放、裁剪边距先扩展后缩放、显示命中/双后端结果与版本 `1.15`。文档 SHALL 移除把 `scale`/`transform-origin` 笼统列为完全未实现的旧表述，并保留 `rotate`、`skew`、多函数列表、百分比/`calc`、三维、边框/圆角/文本/描边缩放等剩余非目标。

#### Scenario: 文档与 1.15 规格和实测一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图版本表、验证文档与变更规格
- **THEN** 文档一致说明 1.15 的缩放/原点全部契约、实际执行的验证命令与结果、版本号 `1.15` 及剩余非目标，不存在与新语义冲突的过期声明
