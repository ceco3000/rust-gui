# layout-overflow-clipping Specification

## Purpose
定义静态溢出裁剪基础：公开 `Overflow` 类型、`Style.overflow`/`overflow_x`/`overflow_y` 逐轴字段与级联，扩展 `style!` 编译期语法，明确逐轴 `hidden`/`scroll`/`auto` 只裁剪后代、裁剪盒采用边框盒近似、嵌套裁剪祖先逐轴求交并合成单一 `clip_rect`、空裁剪归一化、被裁节点保留布局但不可见不可命中，以及绘制与命中共享逐轴有效裁剪几何。

## MODIFIED Requirements

### Requirement: Overflow 类型与 Style 字段公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Overflow::{Visible, Hidden, Scroll, Auto}` 并由根模块重导出，`Overflow` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保留 `overflow: Option<Overflow>` 且缺省为 `None`，并 SHALL 公开 `overflow_x: Option<Overflow>` 与 `overflow_y: Option<Overflow>`，两者缺省为 `None`。单条 `Style` SHALL 按轴字段优先于 `overflow` 简写、简写优先于 `Visible` 解析每个轴；`Style::apply_over` SHALL 按规则顺序合并：后规则轴字段只覆盖对应轴，后规则 `overflow` 简写覆盖两轴并重置较早的轴值，若后规则同时包含简写与轴字段则轴字段在该规则内优先。级联 SHALL NOT 改变 `Position`、`Inset`、`Length` 的非负契约或其他样式字段。

#### Scenario: 从根模块构造与匹配 Overflow

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Overflow`，分别构造 `Visible`、`Hidden`、`Scroll` 与 `Auto`，并查询 `Style::default().overflow`
- **THEN** 四个值可复制、比较并按公开变体匹配，`Style::default().overflow` 为 `None`，既有 `Visible`/`Hidden` 调用保持兼容

#### Scenario: 显式溢出值覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Hidden)`，覆盖规则分别设置四个显式变体与 `None`
- **THEN** 显式变体逐项覆盖原值，`None` 保留旧的 `Hidden`，且级联不影响其他样式字段

#### Scenario: 同位轴字段与简写解析顺序

- **WHEN** 单条 `Style` 同时设置 `overflow: Some(Overflow::Hidden)` 与 `overflow_x: Some(Overflow::Visible)`，或只设置 `overflow: Some(Overflow::Scroll)`
- **THEN** 前者解析为 x=`Visible`、y=`Hidden`，后者解析为两轴 `Scroll`；全部为 `None` 时两轴均为 `Visible`

#### Scenario: 后规则简写重置早期轴值

- **WHEN** 较早规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`，较晚规则只设置 `overflow = Some(Visible)`；或较晚规则只设置 `overflow_x = Auto`
- **THEN** 后者简写使两轴均为 `Visible` 且不泄漏较早轴值；只设置 `overflow_x = Auto` 时结果为 x=`Auto`、y=`Hidden`

### Requirement: style! 编译期接受 overflow 可见与隐藏关键字

`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`hidden`、`scroll` 与 `auto`，并直接展开为公开的 `Style` 字段与对应 `Some(Overflow::...)` 枚举字面量。同一条规则内 SHALL 按源码顺序折叠：后 `overflow` 简写更新两轴，后 `overflow-x`/`overflow-y` 只更新对应轴，且不得引入运行期解析。空值、`overflow: clip`、错误大小写、附带额外 token、未知关键字与畸形声明 SHALL 继续编译失败并给出包含对应属性语境的诊断。

#### Scenario: 展开合法 overflow 声明

- **WHEN** 在 `style!` 中分别声明 `overflow: visible`、`overflow: hidden`、`overflow: scroll` 与 `overflow: auto`，并在同一规则中连续声明多个值
- **THEN** 宏成功展开为对应的 `Some(Overflow::...)` 字面量，重复声明以最后一次为准，不生成运行期解析逻辑

#### Scenario: 非法 overflow 声明编译失败

- **WHEN** `style!` 收到 `overflow:`、`overflow: clip`、`overflow: SCROLL`、`overflow: Auto`、`overflow: scroll extra`、`overflow-x: clip`、`overflow-y: Auto` 或 `overflow-x: hidden extra` 之一
- **THEN** 编译失败并给出对应声明错误，不生成可执行样式规则

#### Scenario: 同规则逐轴声明按源码顺序折叠

- **WHEN** 一条规则依次声明 `overflow: hidden`、`overflow-x: visible`，另一条规则依次声明 `overflow-x: visible`、`overflow: hidden`，第三条规则依次声明 `overflow-x: scroll`、`overflow-y: auto`
- **THEN** 第一条展开为 x=`Visible`、y=`Hidden`，第二条展开为两轴 `Hidden`，第三条展开为 x=`Scroll`、y=`Auto`；结果完全来自编译期折叠

### Requirement: overflow hidden 只裁剪后代而不裁剪自身

逐轴解析后，某轴为 `Hidden` 的节点 SHALL 只在该轴裁剪其非固定后代，不裁剪自身，且该轴不施加滚动偏移；`Visible` 轴不裁剪后代也不施加滚动偏移。某轴为 `Scroll` 或 `Auto` 的容器 SHALL 在向非固定后代施加该轴有限、已钳制的最终视觉滚动偏移后，以容器最终视觉 `border_box` 在该轴裁剪这些后代；容器自身 SHALL NOT 因自身任一轴的溢出或滚动偏移被裁剪。一个轴为 `Visible` 时 SHALL 保留该轴的祖先裁剪区间，不得用普通二维交集把后代在该轴误裁到容器边框盒。路径遇到 `Position::Sticky` 不重置单个轴的裁剪基准；路径遇到 `Position::Fixed` SHALL 同时把两轴裁剪基准重置为目标视口，并隔离固定节点及其固定子树上的祖先滚动偏移与祖先裁剪。固定节点自身任一轴设置 `Hidden`/`Scroll`/`Auto` 时仍只在其裁剪轴裁剪内部非固定后代，后续固定后代再次重置两轴基准。

#### Scenario: 隐藏容器自身仍绘制并可命中

- **WHEN** 一个位于视口内且背景与边框非透明的容器设置 `overflow: hidden`，目标点位于容器边框盒内的继承裁剪区域中
- **THEN** 容器自身 `visible` 为 `true`，背景与边框命令保留，命中测试可返回容器，且其自身不因 `overflow: hidden` 被裁剪

#### Scenario: 超出隐藏容器的后代被裁剪但保留完整几何

- **WHEN** 隐藏或滚动容器最终边框盒为 `(0, 0, 100, 100)`，非固定后代最终边框盒为 `(50, 20, 100, 40)` 且无其他裁剪祖先
- **THEN** 后代仍保持完整最终 `border_box` 与布局关系，`visible` 为 `true`，`clip_rect` 为 `(0, 0, 100, 100)`，其绘制命令使用同一裁剪区域；命中点落在 `(110, 30)` 时不得命中该后代，落在 `(60, 30)` 时可命中

#### Scenario: 完全超出隐藏容器的后代不可见且不可命中

- **WHEN** 隐藏或滚动容器最终边框盒为 `(0, 0, 100, 100)`，非固定后代最终边框盒完全位于其右侧，例如 `(120, 10, 50, 20)`
- **THEN** 后代保留完整布局几何、父子关系、来源路径与层叠顺序，但 `visible` 为 `false`，不生成绘制命令，任何命中查询都不返回该后代

#### Scenario: 固定节点逃逸祖先隐藏裁剪

- **WHEN** 多层隐藏或滚动容器的边框盒均位于 `(0, 0, 100, 100)`，其中包含设置 `position: fixed` 与视口 inset 的节点及其正常流、粘性与相对后代，固定节点最终视觉矩形位于这些祖先边框盒之外但仍在目标视口内
- **THEN** 固定节点及其内部正常流、相对、绝对与粘性后代不继承祖先滚动偏移，有效裁剪基准在固定节点处重置为目标视口，因此保持 `visible`、生成绘制命令并可命中，不被固定节点之上的隐藏或滚动容器裁剪

#### Scenario: 隐藏固定容器裁剪正常与绝对后代但不裁剪后续固定后代

- **WHEN** 设置 `overflow: hidden` 的固定容器边框盒为 `(20, 20, 100, 80)`，其正常流、相对、绝对与粘性后代部分越过该边框盒，另一个嵌套固定后代设置视口 inset 并位于该边框盒外
- **THEN** 固定容器自身保持可见并可使用重置后的继承裁剪绘制与命中；正常流、相对、绝对与粘性后代的有效裁剪区与固定容器最终视觉 `(20, 20, 100, 80)` 求交，交集外不可见且不可命中；嵌套固定后代重新以目标视口为裁剪基准，保持可见、可绘制并可命中

#### Scenario: 滚动容器裁剪平移后的后代但不裁剪自身

- **WHEN** `Scroll` 或 `Auto` 容器具有有效滚动范围并接收正滚动偏移，内部正常流、相对、绝对与粘性非固定后代随滚动平移，固定后代逃逸祖先滚动与裁剪
- **THEN** 容器自身不因自身滚动偏移移动或被自身裁剪；非固定后代的最终视觉 `border_box` 包含累计滚动偏移，其 `clip_rect` 被限制为容器最终视觉 `border_box` 与继承裁剪的交集；固定后代不累计祖先滚动并仍以目标视口为裁剪基准

#### Scenario: 单轴隐藏不误裁另一轴

- **WHEN** 容器设置 `overflow_x: hidden`、`overflow_y: visible`，容器边框盒为 `(0, 0, 100, 100)`，后代最终视觉边框盒为 `(50, 80, 100, 80)` 且视口为 `(0, 0, 320, 200)`
- **THEN** 后代 x 轴裁剪到 `[0, 100]`，y 轴保持视口范围 `[0, 200]`，最终 `clip_rect` 为 x 裁剪与 y 视口的组合 `(0, 0, 100, 200)`；后代保持 `visible = true`，即使其高度越过容器底部也不在 y 轴被裁剪

### Requirement: 嵌套隐藏祖先的有效裁剪区逐层求交

有效裁剪 SHALL 从目标视口开始，在内部以 x、y 两个区间逐轴累计：每个祖先仅在其对应轴非 `Visible` 时，才把该轴区间与该祖先最终视觉 `border_box` 的该轴区间求交；`Visible` 轴 SHALL 保留当前区间，不能对两轴做普通二维 `Rect::intersection`。祖先最终 `border_box` SHALL 包含其允许的定位偏移、滚动平移所导致的祖先位置变化与粘性位移；嵌套滚动偏移逐轴累计但不改变该裁剪顺序。任一轴交集长度非正 SHALL 归一化为有限零宽高矩形并使节点 `visible = false`；仅当两轴均有正面积交集时 `visible = true`。`Position::Sticky` 不重置继承裁剪；`Position::Fixed` 节点同时重置 x、y 两轴裁剪基准为目标视口，并在固定边界隔离祖先两轴滚动偏移。

#### Scenario: 多层隐藏容器与视口共同裁剪

- **WHEN** 目标视口为 `(0, 0, 320, 200)`，祖孙两个隐藏或滚动容器的最终边框盒分别为 `(10, 10, 200, 150)` 与 `(50, 40, 100, 80)`，查询其内部非固定子节点的 `clip_rect`
- **THEN** 子节点 `clip_rect` 为三层矩形的交集 `(50, 40, 100, 80)`，其可见性与绘制命令均使用该交集

#### Scenario: 无正面积交集产生确定空裁剪矩形

- **WHEN** 隐藏或滚动祖先的最终边框盒与继承裁剪区域完全分离、仅边界接触、宽高为零，或目标视口的宽或高为零
- **THEN** 后续节点的 `clip_rect` 为有限的确定空矩形，宽高均为零，`visible` 为 `false`，不产生负宽高、`NaN`、无穷或 panic

#### Scenario: 隐藏容器越出视口时仍与视口求交

- **WHEN** 隐藏或滚动容器最终边框盒为 `(-50, -20, 200, 120)` 且目标视口为 `(0, 0, 320, 200)`，其后代覆盖容器内的大范围区域
- **THEN** 后代的有效裁剪区域被限制在 `(0, 0, 150, 100)` 与容器边框盒的正面积交集中，不会绘制到视口外

#### Scenario: 固定节点重置多层祖先裁剪基准

- **WHEN** 目标视口为 `(0, 0, 320, 200)`，祖孙隐藏或滚动容器分别裁剪到 `(10, 10, 100, 100)` 与 `(20, 20, 60, 60)`，其中的固定节点解析到视口位置 `(150, 40, 80, 40)`
- **THEN** 固定节点及其内部正常流、相对、绝对与粘性后代不继承祖先滚动偏移，有效裁剪区从目标视口开始，不被上述祖先交集裁剪；若固定节点自身为 `overflow: hidden`，其内部正常流、相对、绝对与粘性后代仍与该固定节点最终视觉边框盒求交，而内部嵌套固定后代再次重置为目标视口基准

#### Scenario: 固定子树内部隐藏祖先继续逐层求交

- **WHEN** 一个固定容器内部包含隐藏或滚动中间容器（可为粘性节点）及其非固定后代，固定容器与中间容器的最终边框盒分别为 `(20, 20, 200, 120)` 与 `(50, 40, 80, 50)`
- **THEN** 非固定后代的有效裁剪区以目标视口为初始基准，并在固定子树内部依次与固定容器（若其设置裁剪或滚动）及中间容器边框盒求交，得到 `(50, 40, 80, 50)`；若交集无正面积则归一化为确定空矩形

#### Scenario: 粘性节点持续受祖先隐藏裁剪且不重置基准

- **WHEN** 隐藏或滚动祖先最终边框盒为 `(0, 0, 100, 100)`，其非固定粘性后代因滚动或视口 inset 产生视觉位移后边框盒为 `(80, 20, 60, 30)`，且祖先自身具有非零相对或粘性位移
- **THEN** 粘性后代的有效裁剪仍继承祖先经过视觉位移后的最终边框盒，不因粘性定位重置裁剪基准，也不因自身视觉位移调整裁剪基准；相交区域外不可见且不可命中，完整最终几何仍保留在布局树中

#### Scenario: 滚动后裁剪与固定逃逸

- **WHEN** 可滚动祖先中的粘性节点被滚动平移后越出容器边框盒，同一子树内另有固定节点位于容器边框盒外但目标视口内
- **THEN** 粘性节点仍受滚动容器最终边框盒裁剪且不可在其外命中；固定节点及其固定子树不继承祖先滚动偏移或裁剪，按视口有效裁剪决定可见、绘制与命中

#### Scenario: 不同裁剪祖先分别约束两个轴

- **WHEN** 目标视口为 `(0, 0, 320, 200)`，祖先 A 仅 x 轴裁剪到 `[10, 110]`，其内部祖先 B 仅 y 轴裁剪到 `[20, 90]`，后代完整最终边框盒为 `(60, 50, 100, 80)`
- **THEN** 有效 x 区间来自 A、y 区间来自 B，最终 `clip_rect` 为 `(10, 20, 100, 70)`，可见性及绘制命令均使用该组合矩形

#### Scenario: 单轴空交集归一化不影响另一轴记录

- **WHEN** 某轴裁剪区间与祖先最终边框盒无正面积交集，而另一轴仍有正交集
- **THEN** 节点保留完整最终几何与树关系，但 `clip_rect` 归一化为确定的零宽或零高空矩形且 `visible = false`，不生成绘制命令、不可命中

### Requirement: 隐藏裁剪盒采用边框盒近似且不改变布局

每个轴的 `Hidden`、`Scroll` 与 `Auto` 裁剪 SHALL 采用容器最终视觉 `border_box` 在该轴的近似，不扣除滚动条尺寸或占位，本轮不绘制滚动条。逐轴 `Overflow` 模式与 `ScrollOffset` SHALL NOT 改变正常流输入、父子关系、`children`、`source_path`、节点身份、`stacking_order`、正常流尺寸或兄弟位置；滚动偏移只进入最终视觉阶段并影响最终几何、逐轴裁剪、可见性与显示/命中。`LayoutNode.overflow` 仅为兼容聚合投影，混合轴行为 SHALL 只由 `overflow_x`/`overflow_y` 决定。

#### Scenario: padding 与 border_width 不缩小隐藏裁剪盒

- **WHEN** 隐藏、滚动或自动溢出容器设置非零 `padding` 与 `border_width`，其后代覆盖容器边框盒的内侧边缘区域
- **THEN** 后代的裁剪边界仍为最终 `border_box`，不按 `padding` 或 `border_width` 收紧，且所有正常流布局矩形与未设置 `overflow` 时一致

#### Scenario: 仅改变 overflow 不改变布局几何与层叠

- **WHEN** 对同一含固定与粘性节点的非空视图与样式分别将某容器的 `overflow` 从 `Visible` 改为 `Hidden`、`Scroll` 或 `Auto` 且滚动偏移为零，或仅修改显式滚动偏移后重复执行布局
- **THEN** 两次结果的节点数量、标识、父子与来源路径、全部正常流尺寸、兄弟位置、粘性基础几何、固定隔离结果与 `stacking_order` 逐项相同，仅有效裁剪区域、最终视觉位置与可见性按滚动或隐藏规则变化

#### Scenario: 无滚动范围或非滚动模式不产生偏移

- **WHEN** 向 `Visible`、`Hidden`、空范围、零视口容器、未知 `source_path` 或非滚动容器传入非零 `ScrollOffset`
- **THEN** 对应偏移归一化为零且不影响布局，不出现滚动条或额外布局占位

#### Scenario: 混合轴只改变对应轴裁剪

- **WHEN** 仅把容器的 `overflow_y` 从 `Visible` 改为 `Hidden`，保持 `overflow_x: Visible` 且零滚动偏移，比较两次布局
- **THEN** 正常流几何、父子关系、层叠顺序与兼容投影之外的节点字段保持对应，只有 y 轴裁剪和因 y 轴无正交集产生的可见性发生变化，x 轴裁剪仍来自祖先与视口

### Requirement: 显示列表与命中测试共享有效裁剪几何

`LayoutTree::display_list` SHALL 仅为 `visible = true` 的节点生成命令，命令的 `Clip` SHALL 等于节点最终 `clip_rect`；`LayoutTree::hit_test` SHALL 忽略 `visible = false` 的节点，仅当查询点同时位于节点最终视觉 `border_box` 与 `clip_rect` 内时返回节点。两者 SHALL 只读取布局树写入的最终滚动几何、逐轴合成的最终有效裁剪与 `stacking_order`，不得在显示或命中阶段重新求解滚动偏移、定位或祖先交集；混合轴场景 SHALL 读取 `overflow_x`/`overflow_y` 而不依赖 `overflow` 聚合投影。

#### Scenario: 命令裁剪与节点有效裁剪逐项一致

- **WHEN** 对含 `Hidden`、`Scroll`、`Auto`、隐藏祖先、嵌套滚动、粘性节点、固定节点、隐藏固定容器、嵌套固定后代与部分越界后代的布局树调用 `display_list` 并比对每个可见后代生成命令的裁剪字段
- **THEN** 每条对应命令的 `Clip` 与节点最终 `clip_rect` 完全一致，背景与边框命令都不超出有效裁剪区域

#### Scenario: 裁剪区外的祖先或后代不可命中

- **WHEN** 目标点位于某滚动平移后、粘性或其他节点完整最终 `border_box` 内但位于其有效 `clip_rect` 外，且不存在更高层可见节点覆盖该点
- **THEN** `hit_test` 不返回该节点，返回 `None` 或其他合法可见节点；被裁到 `visible = false` 的节点永远不参与命中排序

#### Scenario: 固定节点逃逸祖先裁剪后的显示与命中一致

- **WHEN** 固定节点及其正常流、相对、绝对与粘性后代最终位于祖先隐藏或滚动边框盒外但仍在目标视口内，另一嵌套固定后代位于隐藏固定容器的边框盒外
- **THEN** 两者的显示命令使用各自重置后的目标视口有效裁剪，命中测试在其最终边框盒与该裁剪的交集内可返回节点；隐藏固定容器内部越界的正常流、相对、绝对与粘性后代仍不可见且不可命中

#### Scenario: 滚动场景命令裁剪与节点有效裁剪一致

- **WHEN** 对含 `Scroll`、`Auto`、嵌套滚动与滚动中粘性的布局树调用 `display_list` 并逐项比对可见节点
- **THEN** 每条对应命令的 `Clip` 与节点最终 `clip_rect` 完全一致，滚动平移后的背景与边框命令保持在有效裁剪区内

#### Scenario: 单轴裁剪的显示与命中一致

- **WHEN** 混合轴场景中容器仅 x 轴裁剪，后代在 y 轴越过容器边框盒但仍在视口内，且 x 坐标位于容器范围之外
- **THEN** 显示命令使用同一单轴合成 `clip_rect`；y 轴范围内的可见点不被误拒绝，x 轴线外的点不可命中该后代

### Requirement: 缺省可见保持兼容且新裁剪场景跨后端一致

`overflow: None`、`Some(Overflow::Visible)`、只设置单值 `overflow` 与所有零滚动偏移场景 SHALL 保持既有视口裁剪、可见性、布局坐标、显示列表、命中与 CPU/GPU 像素结果不变；逐轴 `Hidden` SHALL 保持只裁剪不滚动。含混合轴 `Visible`/`Hidden`/`Scroll`/`Auto`、单轴与嵌套滚动、滚动中粘性、固定逃逸与裁剪的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe` 或运行期动态引擎。

#### Scenario: 缺省与显式 Visible 结果一致

- **WHEN** 分别使用缺省 `overflow`、显式 `overflow: visible`、`Hidden` 与零偏移的 `Scroll`/`Auto` 对既有 `320 x 200` 垂直切片及扩展定位场景执行布局、显示、命中与 CPU/GPU 渲染
- **THEN** 节点正常流几何、零偏移最终几何、裁剪、可见性、命令、命中与像素输出与改动前基线一致

#### Scenario: 滚动场景双后端一致

- **WHEN** 运行包含正常流滚动、嵌套滚动、滚动中粘性、固定逃逸、裁剪与 `z-index` 组合的场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果

#### Scenario: 混合轴裁剪与逐轴滚动双后端一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含 x/y 不同溢出模式、单轴裁剪、逐轴滚动、逐轴粘性与固定隔离的同一布局
- **THEN** 两后端消费同一显示列表，在既有容差内产生一致的矩形、裁剪与像素结果，且旧单值 `overflow` 与零偏移基线不回归

### Requirement: 文档与验证证据记录溢出裁剪迭代边界

系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表与 `docs/verification.md`，准确记录四变体 `Overflow`、逐轴 `overflow_x`/`overflow_y` 与简写级联、兼容聚合投影、逐轴 `Visible`/`Hidden`/`Scroll`/`Auto` 裁剪与滚动语义、逐轴嵌套求交、粘性/固定组合、版本 `1.11`、实际验证命令结果与仍未实现的能力。文档 SHALL NOT 再声称滚动容器、滚动偏移或逐轴溢出尚未实现，也不得把本轮描述为完整 CSS 滚动系统或声称已实现滚动条、惯性、逐轴滚动事件、`clip-path`、`transform`/`translate`、grid 或增量布局。

#### Scenario: 文档能力与真实证据一致

- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档一致说明 `overflow` 简写与 `overflow-x`/`overflow-y` 的编译期和逐轴语义、边框盒近似及固定/粘性交互，明确滚动条、惯性/吸附、滚动事件、完整 CSS 滚动包含块、`transform`/`translate`、grid 与增量布局仍未实现，版本为 `1.11`，所有测试数字与命令均来自实际运行结果
