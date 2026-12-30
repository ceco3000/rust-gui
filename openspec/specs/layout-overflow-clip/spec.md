# layout-overflow-clip Specification

## Purpose
定义 rgui 的静态溢出裁剪基础：公开 `Overflow::Clip` 与 `overflow-clip-margin`，提供无滚动裁剪身份、仅扩展有效 Clip 轴的裁剪区间、嵌套与定位/固定组合、显示命中一致性、数值安全、双后端一致性与版本 `1.12` 文档证据。

## Requirements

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

### Requirement: overflow clip 保持静态非滚动身份且不建立层叠上下文
每个轴为 `Clip` 的节点 SHALL 只在该轴裁剪符合条件后代，SHALL NOT 裁剪自身，不施加任何滚动平移，该轴最大滚动范围恒为 `0`，且 SHALL NOT 被当作可滚动容器。固定后代仅在路径上不存在有效 `Style.transform` 祖先时逃逸祖先 `Clip`；存在有效 `Style.transform` 祖先时 SHALL 沿普通累计路径受祖先 `Clip` 约束。`Clip` SHALL NOT 进入滚动范围计算、粘性定位的同轴滚动祖先选择、运行时滚轮祖先选择或 `source_path` 滚动键保留条件；这些能力只接受 `Scroll`/`Auto`。`Clip` 与 `Hidden` 均不滚动，但 `Clip` 保持独立公开变体与确定性聚合身份，容器自身永不因自身溢出裁剪或移动。有效 `Style.transform` 严格由 `Style.transform.is_some()` 判定，包括显式 `translate(0, 0)`，不得由 `LayoutNode.translate == (0.0, 0.0)` 推断；有效 `transform` SHALL NOT 改变 `Clip` 身份、布局、滚动范围、滚动偏移或裁剪边距，只在既定包含块、层叠上下文与最终视觉裁剪中生效。`Clip` 等任何 `overflow` 模式本身 SHALL NOT 创建层叠上下文；非根节点仅在显式整数 `z-index` 或有效 `Style.transform` 时建立上下文，有效 `transform` 且 `z-index: auto` 时为原子正常流上下文。

#### Scenario: 有效 transform 不改变 Clip 静态身份与滚动边界

- **WHEN** 一个节点设置 `overflow_x: clip` 与 `overflow_y: hidden`，分别使用缺省 `transform`、显式 `translate(0, 0)` 和非零有效 `transform`，并对其派发滚轮事件与执行同步
- **THEN** 三种布局中该节点两轴最大滚动范围均为 `0`，滚轮与同步均不选择该节点，`Clip` 身份、裁剪边距与滚动偏移不变，有效 `transform` 只进入最终几何、包含块与层叠上下文判定

#### Scenario: overflow clip 本身不建立层叠上下文而有效 transform 建立原子上下文

- **WHEN** 一个非根节点仅设置 `overflow: clip` 且没有整数 `z-index` 或有效 `transform`，另一个节点设置 `overflow: clip` 并声明显式 `translate(0, 0)`
- **THEN** 前者 `stacking_context = false`，后者 `stacking_context = true` 且作为正常流组中的原子上下文，内部负/正常/正后代不逃逸到外层

#### Scenario: 固定后代按有效 transform 祖先条件选择裁剪路径

- **WHEN** `Clip` 祖先内包含固定节点，分别构造路径上无有效 `transform` 祖先与存在显式零平移静态祖先两种布局
- **THEN** 无候选祖先时固定节点以目标视口裁剪并逃逸祖先 `Clip`，存在候选祖先时固定节点以该祖先 `content_box` 为包含块并按普通路径受祖先 `Clip` 与裁剪边距约束

### Requirement: Clip 按有效 transform 祖先 content_box 组合定位、视口与条件固定隔离
系统 SHALL 按祖先滚动、相对、粘性、祖先与自身 `translate` 的固定顺序得到最终视觉边框盒，再应用 `Clip` 与裁剪边距的逐轴有效裁剪；定位包含块、尺寸与原点求解 SHALL NOT 读取 `Clip`、裁剪边距或 `translate`。绝对定位包含块 SHALL 取最近满足 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先的 `content_box`；固定定位包含块 SHALL 取最近有效 `Style.transform` 祖先的 `content_box`，不存在候选时回退目标视口。根节点或节点自身的有效 `transform` SHALL 仅作为其内部后代候选，不使节点成为自己的包含块。固定节点及其固定子树仅在路径上不存在有效 `Style.transform` 祖先时 SHALL 将两轴裁剪区间重置为目标视口并隔离祖先 `Clip`、裁剪边距、其他裁剪与继承 `translate`；存在最近有效 `transform` 祖先时 SHALL 以该祖先 `content_box` 为包含块并沿普通路径累计祖先滚动、相对、粘性、`translate` 与裁剪，不重置祖先裁剪基准。固定节点自身 `translate` 始终保留，内部自有 `Clip` 与边距继续按最终边框盒裁剪，嵌套固定再次按最近候选判定。`Clip`、扩展区间、有效 `transform` 与条件固定隔离 SHALL NOT 改变 `z_index`、`stacking_order` 或父子关系；`Clip` 不创建层叠上下文，也不成为滚动参考，仅显式整数 `z-index` 或有效 `Style.transform` 按规范创建层叠上下文。

#### Scenario: 固定子树在无有效 transform 祖先时逃逸祖先 Clip 与裁剪边距

- **WHEN** 一个设置 `overflow: clip`、非零 `overflow-clip-margin` 与受限 `translate` 的祖先包含固定节点，固定节点位于祖先裁剪区外但在目标视口内，且路径上没有有效 `Style.transform` 祖先
- **THEN** 固定节点及其固定子树不继承祖先 `Clip` 或裁剪边距、不累计祖先 `translate`，保留自身 `translate` 并以目标视口裁剪，固定子树内部自有 `Clip` 与边距仍按本地规则生效

#### Scenario: 固定节点在有效 transform 祖先内使用其 content_box 并受 Clip 约束

- **WHEN** 一个 `Position::Static` 且声明显式 `translate(0, 0)` 的祖先设置 `overflow: clip` 与非零裁剪边距，其 `content_box` 为 `(10, 20, 120, 80)`，内部固定节点使用百分比 inset 并部分越出扩展裁剪区
- **THEN** 固定节点以该祖先 `content_box` 求解定位并沿普通累计路径受其 `Clip` 扩展区间裁剪，越出部分不可见且不可命中，不以目标视口重置裁剪或跳过候选祖先

#### Scenario: Clip 与有效 transform 独立于层叠顺序

- **WHEN** 对比两个仅具有相同 `Clip`、滚动与受限 `translate` 的节点，其中一个声明显式 `translate(0, 0)`，另一个不声明 `transform`，并组合显式整数 `z-index`
- **THEN** `Clip` 与裁剪边距不改变任何节点的 `z_index` 或 `stacking_context`，仅有效 `transform` 在 `z-index: auto` 时建立原子上下文，显式整数所在负/正常/正组及同值源先序保持不变

### Requirement: 五变体兼容、条件固定、数值安全与双后端一致（版本 1.14）
系统 SHALL 对有效 `Style.transform` 判定、包含块选择、`Auto` 原子排序、`Transform::Translate` 归一化、最终边框累计、裁剪边距归一化、最终边框区间两端扩展、视口与其他祖先逐轴求交、空交集与可见性使用有限、确定、无 panic 的算法。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零、有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；非有限或负 `overflow_clip_margin` SHALL 归一化为 `0.0`，正有限值 SHALL 安全钳制到 `MAX_LAYOUT_EXTENT`，中间累计、扩展与交集 SHALL 使用 `f64` 且所有公开坐标、边界、平移与裁剪保持有限、负零归零、宽高非负。无有效 `transform` 祖先的既有溢出兼容语义、缺省样式、零滚动偏移、零边距与零 `translate` 布局的几何、显示、命中与 CPU/GPU 像素基线 SHALL 保持兼容；存在有效 `transform` 祖先、根/自身候选、显式零平移、`Auto` 原子上下文与条件固定隔离的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端裁剪边距与条件固定重复布局确定有限

- **WHEN** 对包含零视口、负值/`NaN`/无穷/极大裁剪边距、五变体混合轴、嵌套 `Clip`、有效 `transform` 祖先、根/自身候选、条件固定与极大 padding/min/max 的视图连续执行两次布局
- **THEN** 边距与平移按规则归一化并钳制，两次节点、ID、关系、正常流与最终几何、`clip_rect`、可见性、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 非有限与极端 translate 归一化且决定条件固定路径

- **WHEN** `Clip` 容器、固定节点及其祖先分别设置含 `NaN`、正负无穷、`-0.0`、显式零平移与 `f32` 极值的 `Transform::Translate`，并连续执行两次布局
- **THEN** 非有限分量归零、有限极值钳制、负零归零；`Style.transform = Some(Translate { x: 0.0, y: 0.0 })` 仍触发有效 `transform` 包含块与上下文路径而 `None` 不触发，两次公开几何、裁剪与显示逐项一致且无 panic

#### Scenario: Clip 与条件固定双后端一致且无 transform 基线不回归

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含 `overflow: clip`、裁剪边距、嵌套混合轴裁剪、有效 `transform` 祖先、显式零平移、`Auto` 原子上下文与条件固定隔离的同一 `DisplayList`，并回归无 `transform` 的既有溢出、缺省样式与零平移基线
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，旧基线不回归，依赖拓扑与安全红线保持不变

### Requirement: 文档与验证证据记录版本 1.14 overflow clip 迭代边界
实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础语法与级联、仅 `Clip` 轴扩展、五变体聚合优先级、有效 `Style.transform.is_some()` 判定与显式零平移差异、`Auto` 原子上下文、绝对/固定 `content_box` 候选、条件固定裁剪隔离、包含受限 `translate` 的最终边框裁剪、版本 `1.14`、实际验证命令与结果。文档 SHALL 移除固定始终以视口为包含块、固定始终逃逸祖先 `Clip` 以及 `transform` 不参与包含块或层叠上下文的过期声明，不得把本轮描述为完整 CSS 溢出或 transform 系统，并保留 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`/scroll coupling、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform、grid 或增量布局等非目标。

#### Scenario: 文档与真实验证一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明 `Overflow::Clip`、`overflow-clip-margin` 基础子集、受限 `translate` 最终裁剪、静态裁剪与非滚动身份、有效 `transform` 包含块与原子上下文、条件固定隔离和混合轴裁剪规则，版本为 `1.14`，所有测试数字、双后端结果与命令均来自实际运行结果，非目标边界准确且无过期声明
