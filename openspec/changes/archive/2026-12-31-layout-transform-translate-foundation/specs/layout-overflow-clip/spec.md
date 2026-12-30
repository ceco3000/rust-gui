# layout-overflow-clip Specification

## Purpose
定义 rgui 的静态溢出裁剪基础：公开 `Overflow::Clip` 与 `overflow-clip-margin`，提供无滚动裁剪身份、仅扩展有效 Clip 轴的裁剪区间、包含受限 `translate` 的最终边框裁剪、嵌套与定位/固定组合、显示命中一致性、数值安全、双后端一致性与版本 `1.13` 文档证据。

## MODIFIED Requirements

### Requirement: Overflow::Clip 与 overflow-clip-margin 公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开并重导出 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}`，支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 新增公开 `overflow_clip_margin: Option<f32>`（缺省 `None`），并保留既有溢出字段、`Style.transform` 与 trait 契约；`Style::apply_over` SHALL 独立按 `other.field.or(self.field)` 级联，任何溢出简写或逐轴声明均 SHALL NOT 重置裁剪边距或 `transform`。`LayoutNode` SHALL 公开归一化权威字段 `overflow_clip_margin: f32`（缺省 `0.0`）；兼容聚合投影 `LayoutNode.overflow` SHALL 按 `Visible < Clip < Hidden < Auto < Scroll` 选择较强值，所有布局、裁剪、显示、命中与运行时逻辑 SHALL 读取逐轴权威字段。

#### Scenario: 根模块构造五变体与边距缺省值

- **WHEN** 调用方从 `rgui_lang` 根模块构造并匹配五个 `Overflow` 变体，查询 `Style::default()` 与默认布局节点
- **THEN** 五个值可复制、比较与匹配，默认 `overflow` 与 `overflow_x`/`overflow_y` 为 `None`，`Style::default().overflow_clip_margin` 为 `None`，默认节点 `overflow_clip_margin` 为 `0.0`

#### Scenario: 边距独立级联且不被溢出简写重置

- **WHEN** 基础样式设置 `overflow_clip_margin: Some(12.0)`、较早溢出模式为 `Hidden`，后规则只声明 `overflow: visible` 与 `overflow_x: clip`；另一规则只把 `overflow_clip_margin` 设为 `Some(4.0)`
- **THEN** 后规则溢出简写与轴属性只更新相应轴，裁剪边距仍为 `12.0`；只声明边距的规则把边距覆盖为 `4.0` 且不改变既有溢出模式，`None` 边距保留接收方旧值

#### Scenario: 五变体兼容聚合投影

- **WHEN** 布局节点两轴分别为 `Clip`/`Visible`、`Clip`/`Hidden`、`Visible`/`Clip` 与 `Clip`/`Scroll`
- **THEN** 权威轴字段精确保存解析结果，兼容 `overflow` 投影依次得到 `Clip`、`Hidden`、`Clip` 与 `Scroll`，内部裁剪和查询行为不反向使用该投影

### Requirement: style! 编译期解析 clip 与 overflow-clip-margin

`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`，并展开为公开 `Style` 字段与 `Some(Overflow::...)` 字面量。新增 `overflow-clip-margin` SHALL 仅接受无符号有限非负像素值：至少一个 ASCII 数字、至多一个小数点、可选小写 `px` 后缀，裸数字按像素解释，并展开为 `Some(f32)`。同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空值、前导符号、负号、百分比、非有限数值、指数记法、错误大小写、额外 token、未知关键字、box 关键字与其他畸形声明 SHALL 编译失败，并在 `overflow-clip-margin` 错误中包含对应属性语境。

#### Scenario: 展开合法 Clip 与裁剪边距声明

- **WHEN** 在 `style!` 中分别声明 `overflow: clip`、`overflow-x: clip`、`overflow-y: clip`、`overflow-clip-margin: 0`、`overflow-clip-margin: 4`、`overflow-clip-margin: 12.5px`，并在同一规则内重复声明这些属性
- **THEN** 宏成功展开对应 `Some(Overflow::Clip)` 与 `Some(0.0)`/`Some(4.0)`/`Some(12.5)` 字面量，重复声明保留最后一次，同规则逐轴溢出仍按源码顺序折叠

#### Scenario: 非法 Clip 与裁剪边距声明编译失败

- **WHEN** `style!` 收到 `overflow: Clip`、`overflow-x: CLIP`、`overflow-y: clip extra`、空 `overflow-clip-margin` 值、`-1px`、`+4px`、`10%`、`1e2px`、`NaN`、`infinite`、`4PX`、`content-box`、`padding-box`、`10 px`、`1.2.3px` 或附带额外 token 的边距声明
- **THEN** 编译失败并给出对应属性语境错误，不生成可执行样式规则，宏中不出现任何 `clip` 或裁剪边距运行期解析

### Requirement: overflow clip 静态裁剪且不建立滚动容器

每个轴为 `Clip` 的节点 SHALL 只在该轴裁剪其非固定后代，SHALL NOT 裁剪自身，不施加任何滚动平移，该轴最大滚动范围恒为 `0`，且 SHALL NOT 被当作可滚动容器。`Clip` SHALL NOT 进入滚动范围计算、粘性定位的同轴滚动祖先选择、运行时滚轮祖先选择或 `source_path` 滚动键保留条件；这些能力只接受 `Scroll`/`Auto`。受限 `translate` SHALL NOT 改变 `Clip` 身份、布局、滚动范围或滚动偏移，只在最终视觉边框盒与裁剪交集中生效。`Clip` 与 `Hidden` 均不滚动，但 `Clip` 仍保持独立的公开变体与确定性聚合身份，容器自身永远不因自身溢出裁剪或移动。

#### Scenario: Clip 裁剪后代但忽略偏移且不参与滚轮

- **WHEN** 两个相同尺寸容器分别设置 `overflow: clip` 与 `overflow: hidden`，内部均有越界正常流子节点，并向显式滚动入口传入正偏移，随后向子节点派发有限 `Wheel`
- **THEN** 两者都裁剪越界后代且自身保持可见，滚动范围均为零且忽略输入偏移；`Wheel` 不更新任何滚动状态、不改变布局且返回空消息，`Clip` 节点不会因成为滚动容器而保留运行时键

#### Scenario: Clip 不作为粘性同轴滚动参考

- **WHEN** 一个 `Clip` 祖先包含粘性子节点，粘性节点与该 `Clip` 祖先构成同轴父链且 `Clip` 之外不存在 `Scroll`/`Auto` 同轴祖先
- **THEN** 粘性求解使用目标视口与零滚动，而非 `Clip` 祖先；粘性节点仍受该 `Clip` 祖先及其扩展裁剪区间约束

### Requirement: overflow-clip-margin 仅扩展有效 Clip 轴裁剪区间

`overflow-clip-margin` SHALL 仅对祖先解析后有效溢出为 `Clip` 的轴生效。对每个 `Clip` 轴，祖先最终视觉 `border_box` 的该轴区间 SHALL 向两端各扩展归一化 `overflow_clip_margin`，再与当前继承裁剪区间求交；另一个轴若为 `Visible`、`Hidden`、`Scroll` 或 `Auto`，SHALL 保持该模式原有规则：`Visible` 不裁剪，`Hidden` 与 `Scroll`/`Auto` 使用未扩展的最终边框盒区间。边距为 `0` 时结果 SHALL 与未设置边距的 `Clip` 相同，嵌套 `Clip` 祖先 SHALL 各自扩展后逐轴求交，扩展后仍须与目标视口和其他裁剪祖先求交，任一轴无正长度时 SHALL 归一化为确定空交集。扩展只影响后代有效裁剪，不修改任何 `border_box`、`content_box`、布局或滚动范围。

#### Scenario: 双轴 Clip 边距扩展裁剪区

- **WHEN** `overflow: clip` 容器边框盒为 `(20, 20, 40, 30)`、设置 `overflow-clip-margin: 10px`，非固定子节点位于 `(10, 5, 25, 20)` 且目标视口包含该位置
- **THEN** 容器对后代的 x 裁剪区间扩展为 `[10, 70]`、y 区间为 `[10, 60]`，扩展后与视口求交；子节点在扩展出的边距区域内仍可见且可绘制、可命中，否则其越界部分被裁

#### Scenario: 混合轴仅扩展 Clip 轴

- **WHEN** 容器分别设置 `overflow-x: clip; overflow-y: hidden` 与 `overflow-x: hidden; overflow-y: clip`，并设置同一正值 `overflow-clip-margin`
- **THEN** 前者仅扩展 x 裁剪区间并让 y 保持未扩展的 `Hidden` 边框区间，后者仅扩展 y 裁剪区间并让 x 保持未扩展的 `Hidden` 边框区间；设置 `Visible`、`Scroll` 或 `Auto` 的轴均不因该边距扩展

#### Scenario: 嵌套扩展与视口交集

- **WHEN** 两层 `Clip` 祖先分别设置不同有效边距且嵌套在目标视口内，后代同时跨越两者扩展后的边界，另一场景使扩展后的有效交集在任一轴无正长度
- **THEN** 前者按各祖先扩展后的最终边框盒区间逐轴求交并与视口求交，合成唯一 `clip_rect`；后者归一化为确定空交集 `(0, 0, 0, 0)`、节点 `visible = false`

### Requirement: Clip 与定位、视口及固定子树组合

系统 SHALL 按祖先滚动、相对、粘性、祖先与自身 `translate` 的固定顺序得到最终视觉边框盒，再应用 `Clip` 与裁剪边距的逐轴有效裁剪，且定位包含块、尺寸与原点求解 SHALL NOT 读取 `Clip`、裁剪边距或 `translate`。固定节点及其固定子树进入固定边界时 SHALL 同时将 x、y 裁剪区间重置为目标视口，隔离固定节点之上祖先的 `Clip`、裁剪边距、全部既有裁剪模式与继承 `translate`，保留固定自身 `translate`；固定子树内部自身的 `Clip` 与边距仍按轴裁剪其非固定后代并使用包含 `translate` 的最终边框盒，后续嵌套固定节点再次重置。`Clip`、扩展区间与受限 `translate` SHALL NOT 改变 `stacking_order`、`z_index`、`stacking_context` 或父子关系。

#### Scenario: 非固定定位后代消费扩展裁剪区间

- **WHEN** 设置 `overflow: clip` 与正值边距的祖先包含正常流、相对、绝对与粘性后代，后代经各自视觉位移后部分位于扩展区间外、部分位于扩展区间内
- **THEN** 后代保留完整最终几何，有效 `clip_rect` 包含扩展区间且仅在其内可见和可命中；定位包含块、正常流尺寸和 `stacking_order` 与无边距基线一致

#### Scenario: 固定子树逃逸祖先 Clip 与裁剪边距

- **WHEN** 具有 `overflow: clip`、非零裁剪边距与祖先滚动/视觉偏移的容器包含固定节点及固定子树，固定节点位于祖先扩展裁剪区外但目标视口内；固定节点自身设置 `overflow: clip` 与边距并包含越界非固定后代和嵌套固定后代
- **THEN** 固定节点及其固定子树逃逸固定节点之上的 `Clip`、裁剪边距和所有祖先偏移，重新以目标视口裁剪；固定内部非固定后代仅受固定节点自身 Clip 扩展区间约束，嵌套固定后代再次逃逸该固定裁剪

#### Scenario: 最终边框 translate 参与 Clip 与裁剪边距且固定边界重置

- **WHEN** `Clip` 容器及其非固定后代分别设置祖先与自身 `translate`，另有固定后代与嵌套固定后代设置各自 `translate`，并同时使用 `overflow-clip-margin`
- **THEN** 非固定裁剪使用包含各自 `translate` 的最终视觉边框盒及扩展边距；固定节点重置继承 `translate` 与裁剪边界、仅保留自身 `translate`，嵌套固定再次重置，所有布局、滚动范围与层叠元数据保持不变

### Requirement: Clip 保留完整布局几何并统一驱动显示与命中

被 `Clip` 或其裁剪边距裁剪的后代 SHALL 保留完整正常流布局、最终 `border_box`、`content_box`、父子关系、`source_path`、节点身份与层叠顺序。系统 SHALL 将包含祖先与自身 `translate` 的最终视觉边框盒逐轴扩展求交结果合成公开唯一的 `Rect` 型 `clip_rect`；节点 SHALL 仅在最终视觉 `border_box` 与有效 `clip_rect` 在 x、y 两轴均有正面积交集时 `visible = true`，任一轴无正面积时 `clip_rect` SHALL 为确定空矩形且 `visible = false`。`display_list` 与 `hit_test` SHALL 只消费最终几何、`clip_rect`、`visible` 与 `stacking_order`，不得重新解析 `Clip`、重新扩展边距、重新累计 `translate` 或再次执行定位求解；被裁节点不可见时不生成绘制命令且不可命中。

#### Scenario: 被裁后代保持完整布局与最终几何

- **WHEN** 一个正常流节点在 `Clip` 祖先扩展区间外但仍位于目标视口内，或被扩展区间部分裁剪，经布局后查询树
- **THEN** 节点仍保留原有宽度、高度、正常流位置、最终边框与内容盒及来源关系，只有有效 `clip_rect` 与 `visible` 反映裁剪结果，不影响兄弟与父容器布局

#### Scenario: 显示命令与命中共享同一边距扩展 clip_rect

- **WHEN** 对包含 `overflow: clip`、裁剪边距、嵌套混合轴裁剪与定位后代的布局树执行 `display_list` 和 `hit_test`，分别查询扩展区间内与区间外点
- **THEN** 每个可见节点命令矩形等于最终 `border_box`、命令裁剪等于节点 `clip_rect`；区间内且位于最终边框盒的点可命中，区间外点不可命中，空裁剪节点无命令且不命中

#### Scenario: translate 移出与移回扩展裁剪区时显示命中同步

- **WHEN** 对含 `Clip`、裁剪边距、定位与祖先及自身 `translate` 的布局树，将后代沿平移方向移出扩展区间后再移回，并分别查询原位置与最终位置
- **THEN** 最终 `border_box`、`clip_rect`、可见性、绘制命令与命中随平移同步更新，移出时不可见且不可命中，移回时恢复；查询不重新扩展边距或累计 `translate`

### Requirement: 五变体兼容、数值安全与双后端一致

系统 SHALL 对 `Transform::Translate` 归一化、最终边框累计、裁剪边距归一化、最终边框区间两端扩展、视口与其他祖先逐轴求交、空交集与可见性使用有限、确定、无 panic 的算法。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零、有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；非有限或负 `overflow_clip_margin` SHALL 归一化为 `0.0`，正有限值 SHALL 安全钳制到 `MAX_LAYOUT_EXTENT`，中间累计、扩展与交集 SHALL 使用 `f64` 且所有公开坐标、边界、平移与裁剪保持有限、负零归零、宽高非负。既有溢出兼容语义、缺省样式、零滚动偏移、零边距与零 `translate` 布局的几何、显示、命中与 CPU/GPU 像素基线 SHALL 保持兼容；含 `Clip`、裁剪边距、混合轴与受限 `translate` 的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端裁剪边距确定且有限

- **WHEN** 对包含零视口、负值/`NaN`/正负无穷/极大有限裁剪边距、五变体混合轴、嵌套 `Clip`、粘性、固定子树与极大 padding/min/max 的视图连续执行两次布局
- **THEN** 边距按规则归一化并钳制，两次节点、ID、关系、来源路径、正常流与最终几何、溢出字段、裁剪边距、`clip_rect`、可见性、层叠顺序与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 非有限与极端 translate 归一化且重复布局一致

- **WHEN** `Clip` 容器及其祖先和后代设置包含 `NaN`、正负无穷、`-0.0` 与 `f32` 极值的 `Transform::Translate`，连续执行两次布局
- **THEN** 非有限分量通过 `normalize_signed` 归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`、负零归零，公开 `translate`、最终几何、裁剪与显示保持有限，重复布局逐项一致且无 panic

#### Scenario: Clip 与旧模式双后端一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含 `overflow: clip`、裁剪边距、嵌套混合轴裁剪、定位、固定逃逸与受限 `translate` 的同一显示列表，并回归既有溢出兼容语义、默认样式与零平移基线
- **THEN** 两后端消费同一 `DisplayList` 并在既有容差内产生一致的矩形、裁剪与像素结果，既有溢出语义、默认样式、零偏移与零平移结果不回归

### Requirement: 文档与验证证据记录 overflow clip 迭代边界

实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础语法与级联、仅 Clip 轴扩展、五变体聚合优先级、嵌套/定位/固定组合、包含受限 `translate` 的最终边框裁剪与固定边界重置、版本 `1.13`、实际验证命令与结果。文档 SHALL NOT 再把 `overflow: clip`、基础裁剪边距或基础静态 `translate` 描述为未实现，也不得把本轮描述为完整 CSS 溢出或 transform 系统，或声称已实现 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`/scroll coupling、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform 包含块或层叠上下文、grid 或增量布局。

#### Scenario: 文档与真实验证一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明 `Overflow::Clip`、`overflow-clip-margin` 基础子集、受限 `translate` 最终裁剪、静态裁剪与非滚动身份、固定逃逸和混合轴裁剪规则，版本为 `1.13`，所有测试数字、双后端结果与命令均来自实际运行结果，非目标边界准确且无过期未实现声明
