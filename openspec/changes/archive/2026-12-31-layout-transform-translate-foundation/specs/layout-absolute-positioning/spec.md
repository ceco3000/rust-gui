# layout-absolute-positioning Specification

## Purpose
定义绝对定位基础：公开 `Position::Absolute` 与编译期 `style!` 语法，以最近定位祖先的正常流内容盒或目标视口作为包含块，让绝对节点脱离父级正常流并按确定规则求解尺寸与 inset，同时保持源树关系、相对偏移与祖先 `translate` 的最终视觉累计、固定边界隔离、裁剪、显示、命中与层叠规则一致。

## MODIFIED Requirements

### Requirement: Position::Absolute 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省 `None` 和 `Default + Clone + PartialEq`，`Style::apply_over` SHALL 继续对五个字段逐字段覆盖，不改变 `Inset`、五变体 `Overflow`、`Style.overflow_x`/`overflow_y`、`Style.overflow_clip_margin`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Absolute

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，构造并匹配 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`
- **THEN** 五个定位变体均可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，五变体 `Overflow` 与裁剪边距缺省值不受影响

#### Scenario: 显式 Absolute 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `position: Some(Position::Absolute)` 与 `Some(Position::Sticky)`，且其余字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 分别覆盖为 `Absolute` 或 `Sticky`，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

#### Scenario: 绝对定位样式不重写逐轴 Overflow 字段

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Auto)`、`overflow_x: Some(Overflow::Clip)`、`overflow_y: Some(Overflow::Visible)` 与 `overflow_clip_margin: Some(6.0)`，覆盖规则只设置 `position: Some(Position::Absolute)` 与四边 inset
- **THEN** 定位字段按自身规则级联，`overflow`、`overflow_x`、`overflow_y` 与 `overflow_clip_margin` 原值保持不变，绝对定位不把逐轴字段合并为单值、覆盖另一轴或重置裁剪边距

### Requirement: style! 编译期接受 position: absolute

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `absolute`、`fixed` 与 `sticky` 分别直接展开为 `rgui_lang::Position::Absolute`、`rgui_lang::Position::Fixed` 与 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断；五变体 `overflow`、`overflow-x`、`overflow-y` 与 `overflow-clip-margin` 的编译期语法、规则内源码顺序折叠与非法输入由 `layout-overflow-clipping`、`layout-per-axis-overflow` 与 `layout-scroll-container` 规格定义。

#### Scenario: 展开绝对定位声明

- **WHEN** 在 `style!` 中声明 `position: absolute`，并依次把同一 `position` 声明为 `relative` 与 `absolute`
- **THEN** 宏成功展开为 `Some(Position::Absolute)`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 展开固定定位声明

- **WHEN** 在 `style!` 中声明 `position: fixed`，并声明合法 `overflow: clip` 与 `overflow-clip-margin: 8px`
- **THEN** `fixed` 展开为 `Some(Position::Fixed)`，`overflow` 展开为 `Some(Overflow::Clip)`，裁剪边距展开为 `Some(8.0)`，各声明按源码顺序独立折叠

#### Scenario: 展开粘性定位声明

- **WHEN** 在 `style!` 中声明 `position: sticky`，并声明合法 `overflow: clip` 与 `overflow-clip-margin: 8px`
- **THEN** `sticky` 展开为 `Some(Position::Sticky)`，`overflow` 展开为 `Some(Overflow::Clip)`，裁剪边距展开为 `Some(8.0)`，各声明按源码顺序独立折叠

#### Scenario: 未支持或畸形 position 编译失败

- **WHEN** `style!` 收到空 `position` 值、错误大小写、附带额外 token 的值或未知关键字
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

#### Scenario: 绝对定位与逐轴 overflow 按源码顺序折叠

- **WHEN** 一条规则依次声明 `position: absolute; overflow: clip; overflow-x: visible`，另一条规则依次声明 `overflow-y: auto; overflow: hidden; position: absolute`
- **THEN** 两条规则均展开 `position: Some(Position::Absolute)`；第一条得到 x=`Visible`、y=`Clip`，第二条两轴均为 `Hidden`，定位、溢出与裁剪边距声明互不重置

### Requirement: 最近定位祖先或视口定义绝对定位包含块

对 `Position::Absolute` 节点，包含块 SHALL 取最近祖先中归一化 `position` 为 `Position::Relative`、`Position::Absolute`、`Position::Fixed` 或 `Position::Sticky` 的节点的正常流 `content_box`。相对祖先使用不含自身相对偏移的正常流 `content_box`；绝对祖先使用完成自身绝对定位求解后的 `content_box`，但不含祖先相对视觉偏移；固定祖先使用完成目标视口固定定位求解后的正常流 `content_box`，但不含祖先相对视觉偏移或固定节点之上祖先的视觉偏移；粘性祖先使用未受粘性视觉位移改写的正常流 `content_box`，也不含其自身相对偏移或祖先视觉位移。`Position::Static` 或 position 缺省的祖先 SHALL NOT 建立包含块，选择 SHALL 继续向上查找；祖先的 `overflow_x`/`overflow_y` 为 `Clip`、`Hidden`、`Scroll` 或 `Auto` 并不单独使祖先成为定位节点，`overflow_clip_margin` 也不改变包含块身份或内容盒尺寸。根节点或不存在定位祖先的节点 SHALL 使用目标视口作为包含块。祖先任一轴的滚动偏移、混合轴裁剪、`Clip` 裁剪边距、可见性、是否位于视口内或 flex 行/列方向 SHALL NOT 改变包含块选择、正常流 `content_box` 数值或百分比参照；求解阶段不得读取任一轴滚动偏移、生效 `Clip` 轴或裁剪边距结果。

#### Scenario: 选择最近相对或绝对定位祖先

- **WHEN** 绝对节点位于多层静态容器内，其上方最近定位祖先分别为 `Relative` 与 `Absolute`，且祖先未移位正常流内容盒均为 `(40, 30, 200, 100)`，节点声明百分比 inset 与百分比尺寸
- **THEN** 两类定位祖先都成为包含块，百分比按 `200 x 100` 解析；静态中间祖先、混合轴 `overflow_x`/`overflow_y` 模式、`Clip` 边距与祖先任一轴滚动偏移本身不改变包含块选择或求解输入

#### Scenario: 选择最近粘性祖先且包含块保持未移位

- **WHEN** 绝对节点位于静态中间容器内，其上方最近定位祖先是 `Position::Sticky` 且具有非零 inset、可产生的粘性视觉位移、祖先 `Clip` 与裁剪边距，粘性祖先未移位正常流内容盒为 `(40, 30, 200, 100)`
- **THEN** 粘性祖先成为包含块，节点百分比 inset 与尺寸参照未移位的 `200 x 100` 内容盒求解；任一轴滚动、`Clip` 裁剪与边距只在最终视觉阶段作用于后代，不改变绝对定位求解输入

#### Scenario: 跳过静态祖先并回退到视口

- **WHEN** 根节点为静态且其下多层静态容器包含绝对节点，或根节点自身为 `Absolute` 或 `Fixed`
- **THEN** 包含块为目标视口，静态根或静态容器内容盒不成为包含块，任意逐轴滚动偏移、`Clip` 或裁剪边距也不改变该选择

#### Scenario: 隐藏祖先与零尺寸包含块仍保持确定参照

- **WHEN** 最近定位祖先的 `overflow_x`/`overflow_y` 为 `Clip`、`Hidden`、`Scroll`、`Auto` 或 `Visible` 的混合组合并设置裁剪边距，位于视口外或内容盒宽高为零，或祖先本身是非定位滚动容器
- **THEN** 定位祖先仍按正常流内容盒成为包含块，非定位滚动容器不被选为包含块；像素 inset 保持原值，百分比按零或实际内容盒解析，任一轴滚动偏移、`Clip` 或裁剪边距不改变求解输入

#### Scenario: 固定祖先内容盒成为绝对后代包含块

- **WHEN** 固定祖先经视口求解后的未移位正常流内容盒为 `(20, 10, 200, 100)`，其内部绝对节点声明 `left: 25%; top: 50%; width: 50%`，且固定祖先位于具有逐轴滚动偏移、`Clip` 边距、相对偏移或粘性位移的祖先内
- **THEN** 绝对节点以固定祖先内容盒为包含块，百分比 inset 与尺寸参照 `200 x 100` 求解；固定祖先自身及该包含块不累计祖先任一轴滚动、相对或粘性视觉位移，仍以目标视口解析固定位置

#### Scenario: 混合轴祖先滚动与裁剪不改变包含块

- **WHEN** 最近定位祖先设置 `overflow_x: clip; overflow_y: visible` 与正裁剪边距，外层祖先设置 `overflow_x: hidden; overflow_y: auto`，并传入两轴非零 `ScrollOffset`；绝对节点声明百分比 inset 与尺寸
- **THEN** 包含块选择、未移位正常流 `content_box` 与百分比求解不使用任一轴滚动偏移、`Clip`、裁剪边距或裁剪区间，非固定绝对后代只在最终视觉阶段按轴累计相应滚动并消费祖先有效裁剪

### Requirement: 绝对节点脱离父级正常流并保留源树关系

系统 SHALL 把 `Position::Absolute` 子节点从父级的正常流参与集合中排除：绝对子节点 SHALL NOT 参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、`gap` 计数、父容器自动尺寸或父级固有尺寸汇总。仅有绝对子节点的自动尺寸父容器 SHALL 只保留自身 padding 等正常流尺寸贡献。与此同时，每个绝对节点 SHALL 保留直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序和确定性的 `LayoutNodeId`；混合正常流与绝对子节点时，节点 IDs、父子关系与源路径 SHALL NOT 因绝对节点后置求解、任一轴滚动偏移、混合轴裁剪或祖先及自身 `translate` 而漂移。绝对节点自身的子节点 SHALL 继续保留为直接后代。`Position::Sticky` SHALL 保持完整正常流参与，不适用本节的脱离正常流规则。

#### Scenario: 绝对兄弟不改变正常流分配

- **WHEN** 行或列 flex 容器包含正常流子节点与额外 `Position::Absolute` 子节点，并设置 `grow`、`shrink`、`order`、主轴与交叉轴尺寸及 gap
- **THEN** 正常流兄弟的位置、尺寸、换行、grow/shrink 结果与 gap 数量不变；设置任意混合 `overflow_x`/`overflow_y` 与逐轴滚动偏移后仍不变

#### Scenario: 仅有绝对子节点的自动父尺寸

- **WHEN** 自动尺寸父容器只包含一个或多个绝对子节点，并设置非零 padding 与非零逐轴滚动偏移
- **THEN** 父容器候选固有尺寸不包含绝对子节点，只保留自身 padding 等正常流贡献，绝对子节点仍出现在直接 `children` 中

#### Scenario: 源顺序、路径与节点身份确定

- **WHEN** 对按源顺序混合正常流、绝对与嵌套绝对节点且祖先具有显式逐轴滚动偏移的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、`children` 顺序、`source_path` 与 `stacking_order` 均与源视图一致，两次结果逐项相同

#### Scenario: 混合轴滚动与裁剪不改变绝对节点源树关系

- **WHEN** 祖先采用 x/y 不同 `Visible`/`Hidden`/`Scroll`/`Auto` 组合并接收非零偏移，父容器含正常流、绝对与嵌套绝对节点
- **THEN** 正常流分配与全部节点 ID、直接父子关系、`children` 顺序和 `source_path` 不变，只有最终视觉位置、逐轴裁剪与可见性发生变化

### Requirement: 绝对定位尺寸按包含块约束求解

系统 SHALL 对横轴和纵轴独立求解绝对节点边框盒，`Inset::Auto` 与缺省 inset SHALL 视为未指定，`Some(Inset::Px(..))` 与 `Some(Inset::Percent(..))` SHALL 视为已指定；百分比 inset、尺寸和 `min/max` 参照包含块对应轴尺寸。两侧都指定且尺寸为自动时，尺寸 SHALL 为先按 `max(0, cb_size - start_inset - end_inset - 2 * margin)` 求拉伸候选，再应用解析后的 `min/max`，该结果直接作为边框盒尺寸且不叠加 padding。两侧都指定且尺寸明确时 SHALL 使用明确尺寸而不拉伸；其余情况 SHALL 沿用既有 `resolve_border_size` 语义，按显式或固有自动尺寸、`box-sizing` 与 `min/max` 求解。根节点为 `Position::Absolute` 时 SHALL 以目标视口为包含块，其未拉伸自动尺寸使用自身固有尺寸而非默认填满视口。祖先任一轴滚动偏移、粘性祖先视觉位移、混合轴裁剪或相对偏移 SHALL NOT 改变包含块尺寸或绝对定位尺寸求解输入。

#### Scenario: 两侧锚定与自动尺寸拉伸

- **WHEN** 包含块为 `(10, 20, 200, 100)`，绝对节点设置 `left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px` 且宽高为自动
- **THEN** 节点边框盒宽为 `160`、高为 `70`，位置为 `(30, 30)`，自动拉伸结果不受 padding 二次加宽，祖先任一轴滚动偏移不改变尺寸

#### Scenario: min/max、box-sizing 与零尺寸包含块

- **WHEN** 拉伸结果被 `min-width`/`max-height` 限制，明确尺寸使用 `ContentBox`，或包含块尺寸为零但四边已指定，且祖先提供任意有限逐轴滚动偏移与混合轴裁剪
- **THEN** `min/max` 与 `ContentBox` 按既有盒模型规则约束最终边框盒，零尺寸包含块仍执行两侧已指定与尺寸求解判断，百分比贡献为零，任一轴滚动偏移或裁剪不参与尺寸求解

#### Scenario: 逐轴滚动偏移不参与绝对尺寸求解

- **WHEN** 同一绝对节点位于不同 `ScrollOffset` 与不同 `overflow_x`/`overflow_y` 组合的祖先下，使用百分比宽度、左右锚定与 `min/max`
- **THEN** 包含块尺寸与求解后的正常流边框盒尺寸完全相同，任一轴滚动和裁剪只影响最终视觉平移与可见性，不改变绝对尺寸求解结果

### Requirement: 绝对定位原点按锚定侧与 margin 求解

系统 SHALL 按包含块区间、已指定侧和归一化后的非负 margin 求解绝对节点起点：起始侧已指定时（包括两侧均指定但尺寸明确的过约束情形）SHALL 使用 `cb_start + start_inset + margin`；仅终点侧指定时 SHALL 使用 `cb_start + cb_size - end_inset - margin - border_size`；两侧都未指定时 SHALL 使用 `cb_start + margin`。横轴起始/终点侧为 `left`/`right`，纵轴起始/终点侧为 `top`/`bottom`。最终 `border_box` 宽高 SHALL 非负，`content_box` SHALL 由 `border_box` 按 padding 内缩钳制得到。祖先任一轴滚动偏移、粘性视觉位移、混合轴裁剪与祖先视觉位移 SHALL NOT 参与绝对定位原点或 margin 求解，只在最终视觉阶段对非固定绝对后代按轴累计。

#### Scenario: 明确尺寸时起始侧优先

- **WHEN** 同一包含块内的绝对节点设置 `left: 12px; right: 30px; top: 8px; bottom: 20px; width: 50px; height: 30px`，并位于具有非零逐轴滚动偏移的容器内
- **THEN** 节点正常流求解位置由 `left` 和 `top` 决定，边框盒为 `(22, 28, 50, 30)`，随后最终视觉阶段再按轴累计允许的祖先滚动偏移

#### Scenario: 单侧锚定、无侧默认与 Auto 回退

- **WHEN** 包含块为 `(10, 20, 200, 100)` 且 `margin: 4px`，分别测试仅终点侧锚定、四边均未指定，以及同轴一侧为 `Auto` 另一侧有效的情形
- **THEN** 求解按起始侧优先、仅终点侧反推与两侧未指定回退执行，`Auto` 视为未指定，任一轴滚动偏移或裁剪不改变该求解结果

#### Scenario: 混合轴祖先只影响非固定绝对后代最终视觉

- **WHEN** 外层祖先设置 `overflow_x: scroll; overflow_y: hidden` 并传入 `ScrollOffset { x: 20.0, y: 40.0 }`，内层祖先设置 `overflow_x: hidden; overflow_y: auto` 并传入 `ScrollOffset { x: 15.0, y: 30.0 }`，包含单侧锚定的非固定绝对节点与固定绝对节点
- **THEN** 两者的绝对定位原点均在求解阶段保持不变；非固定绝对后代只在最终视觉阶段分别累计可滚动轴的钳制偏移，固定绝对节点隔离祖先两轴滚动与裁剪

### Requirement: 绝对节点后代布局与相对偏移累计分离

`NormalizedStyle::relative_offset` SHALL 只在 `Position::Relative` 时解析；`Position::Static`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky` 的 `relative_offset` SHALL 恒为 `(0, 0)`。绝对节点自身的位置与尺寸 SHALL 只由绝对定位求解表达，固定节点自身的位置与尺寸 SHALL 只由目标视口求解表达，粘性节点自身 SHALL 保持正常流几何并只获得最终视觉粘性位移，均不得通过 `relative_offset` 重复计入。绝对节点的正常流子节点 SHALL 基于该绝对节点解析后的正常流 `content_box` 排布，百分比尺寸、百分比 gap 与相对定位百分比 inset 均参照该内容盒。若绝对、固定或粘性节点自身是定位节点，其解析后的未移位正常流 `content_box` SHALL 成为后代绝对节点的包含块。相对祖先、滚动容器与祖先 `translate` SHALL NOT 改写任何后代的正常流或绝对定位求解参照，只在最终视觉几何累计阶段应用一次；非固定绝对后代 SHALL 在最终视觉阶段分别按 x、y 累计适用祖先该轴的 `Scroll`/`Auto` 滚动偏移，并依次叠加相对偏移、粘性视觉位移与祖先及自身 `translate`，再按路径上 `Clip` 与 `overflow-clip-margin` 生成最终有效裁剪；嵌套滚动偏移逐轴累计。固定节点及其固定子树 SHALL 同时隔离固定节点之上的祖先两轴滚动偏移、相对偏移、粘性视觉位移、继承的祖先 `translate`、`Clip`、`overflow-clip-margin` 及其对应轴裁剪，固定节点自身 `translate` SHALL 保留作用于自身及后代，嵌套固定节点再次重置并隔离外层固定节点 `translate`；固定子树内部自己的逐轴 `Clip`、`Hidden`、`Scroll`/`Auto` 容器以及相对、绝对与粘性后代仍继续按内部规则求解并累计内部偏移与内部裁剪边距。

#### Scenario: 绝对节点 local offset 恒为零

- **WHEN** 一个 `Position::Absolute` 节点声明非零 inset，祖先为混合 `Scroll`/`Auto`/`Clip` 轴组合、具有裁剪边距并传入非零逐轴滚动偏移
- **THEN** 其公开 `position` 为 `Absolute`，`relative_offset` 为 `(0, 0)`，正常流求解位置只由绝对定位求解产生，最终视觉位置再按轴累计适用祖先滚动偏移并按最终裁剪规则决定可见性

#### Scenario: 固定节点 local offset 恒为零且祖先偏移隔离

- **WHEN** 一个 `Position::Fixed` 节点位于具有非零两轴滚动偏移、相对偏移、粘性视觉位移、`Clip` 与裁剪边距的祖先内，声明非零 inset 并包含一个绝对后代
- **THEN** 其公开 `position` 为 `Fixed`，`relative_offset` 为 `(0, 0)`，最终位置仅由视口求解产生；固定节点及该固定子树不累计祖先任一轴滚动、相对或粘性位移，也不继承祖先 `Clip` 或裁剪边距，固定子树内的绝对后代以固定节点内容盒为包含块，内部逐轴裁剪与滚动容器仍独立工作

#### Scenario: 绝对节点后代使用其解析后内容盒

- **WHEN** 绝对节点求解后内容盒为 `200 x 100`，其正常流子节点声明百分比尺寸、百分比 gap 与相对 inset，同时祖先存在非零逐轴滚动偏移、`Clip`、裁剪边距与混合轴裁剪
- **THEN** 后代正常流尺寸、间距与相对 inset 仍按 `200 x 100` 解析，任一轴滚动、`Clip` 与裁剪边距只在最终视觉阶段生效且不改变包含块与求解输入

#### Scenario: 固定节点后代使用其解析后内容盒

- **WHEN** 一个固定节点求解后内容盒为 `200 x 100`，其正常流子节点声明 `width: 50%; left: 25%; top: 10%`，并设置包含该内容盒参照的百分比 gap，同时祖先具有非零逐轴滚动偏移、`Clip`、裁剪边距与粘性视觉位移
- **THEN** 后代百分比尺寸、间距与相对 inset 均按 `200 x 100` 解析并从固定节点内容盒起点排布，祖先任一轴滚动、`Clip`、裁剪边距或视觉位移不改变求解输入且只按固定子树隔离规则处理

#### Scenario: 嵌套绝对定位与相对祖先偏移只累计一次

- **WHEN** 相对定位祖先具有偏移 `(12, 8)`，其中绝对定位容器内再嵌套一个绝对定位子节点，路径上存在多层混合 `Scroll`/`Auto` 与 `Clip` 容器并设置裁剪边距；另有一个固定节点位于该相对祖先内，固定节点内再包含绝对后代
- **THEN** 内层绝对节点以绝对容器的解析后正常流内容盒作为最近定位祖先包含块；嵌套逐轴滚动、祖先相对偏移、`Clip` 与裁剪边距只作用于最终视觉几何，节点关系与求解参照不变；固定节点及固定子树同时隔离固定节点之上的偏移、滚动、`Clip` 与边距，内部绝对后代仍以固定节点内容盒为包含块

#### Scenario: 粘性祖先绝对后代随动但包含块不位移

- **WHEN** 粘性祖先具有非零 inset，在视口、父内容盒与逐轴滚动状态下产生 `(0, 24)` 视觉位移，其未移位正常流内容盒为 `(40, 30, 200, 100)`，祖先设置 `Clip` 与裁剪边距，内部绝对后代按该内容盒求解，另有位于固定节点内的绝对后代位于同一粘性子树内
- **THEN** 粘性祖先内部的绝对后代先以未移位 `content_box` 完成绝对求解，再在最终视觉阶段随粘性祖先按轴累计 `(0, 24)` 与适用滚动偏移并受祖先 `Clip` 扩展区间约束；固定节点及其固定子树隔离该粘性视觉位移、祖先滚动与祖先 `Clip` 边距，固定节点内部的绝对后代仍以固定节点内容盒为包含块

#### Scenario: 非固定绝对后代按轴累计不同滚动祖先

- **WHEN** 非固定绝对节点位于两个祖先内：外层设置 `overflow_x: scroll; overflow_y: hidden` 并接收 `(35, 50)`，内层设置 `overflow_x: clip; overflow_y: auto` 并接收 `(20, 45)` 且设置正裁剪边距，旁边另有固定绝对节点
- **THEN** 非固定绝对后代仅在最终视觉阶段累计 x=`35` 与 y=`45`，两轴互不串扰，其 x 轴按 `Clip` 扩展区间裁剪、y 轴按 `Auto` 原始区间裁剪；固定绝对节点同时隔离外层与内层祖先两轴滚动、`Clip`、裁剪边距及对应轴裁剪

#### Scenario: 非固定绝对后代累计祖先 translate 而不改变求解输入

- **WHEN** 绝对包含块与绝对节点自身均带正负 `translate`，路径上同时存在相对偏移、粘性视觉位移、逐轴滚动偏移、`Clip` 与裁剪边距；另一相同结构不含 `translate` 作为对照
- **THEN** 两个布局中的正常流尺寸、绝对包含块、尺寸与 inset 求解输入、节点 ID、关系及 `source_path` 逐项相同；实验组只在最终视觉阶段依次累计祖先滚动、相对偏移、粘性位移与祖先及自身 `translate`，其中 `Clip` 与裁剪边距按平移后的最终视觉边框盒和有效区间生成单一 `clip_rect`

#### Scenario: 固定边界重置继承 translate 并保留自身平移

- **WHEN** 具有 `translate`、滚动偏移、相对偏移、粘性视觉位移、`Clip` 与裁剪边距的祖先包含固定节点，固定节点自身与内部绝对后代声明非零 `translate`，其内部再嵌套一个固定后代
- **THEN** 固定节点及固定子树不继承祖先 `translate`、滚动、相对或粘性位移，也不继承祖先 `Clip` 与裁剪基准；固定节点自身 `translate` 作用于自身及内部非固定后代，嵌套固定节点再次重置祖先平移与裁剪基准并只保留自身 `translate`，所有绝对包含块与求解输入保持未平移值

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中

系统 SHALL 由定位、粘性与逐轴滚动求解后的未移位基础 `border_box` 叠加允许的祖先逐轴滚动偏移、相对偏移、粘性视觉位移与祖先及自身 `translate`，生成最终 `content_box`、单个 `clip_rect` 与 `visible`，并让显示列表与命中测试只消费这些最终数据。`content_box` 按 padding 内缩且不越出边框盒；祖先 `translate` SHALL 更新其最终视觉 `border_box` 并以该平移后边框盒参与裁剪，被裁剪非固定后代仍保留完整最终几何。有效裁剪内部 SHALL 分别维护 x、y 区间，初始为目标视口区间。路径上的祖先每轴 SHALL 按该轴五变体模式更新区间：`Visible` 不裁剪；`Clip` 先将该轴最终视觉 `border_box` 区间向两端各扩展归一化 `overflow_clip_margin`，再与当前轴区间求交；`Hidden`、`Scroll` 与 `Auto` 使用该轴最终视觉 `border_box` 原区间求交且不扩展。任一轴无正面积交集时 SHALL 归一化为确定空矩形且 `visible = false`。固定节点及其固定子树 SHALL 隔离固定节点之上祖先的相对偏移、任一轴滚动偏移、粘性视觉位移、继承的祖先 `translate`、`Clip`、裁剪边距与对应轴裁剪，进入固定节点同时重置两轴裁剪区间为目标视口；固定节点自身或其固定子树内祖先的 `Clip` 与裁剪边距 SHALL 仍作用于内部非固定后代，嵌套固定后代再次同时重置两轴。显示列表与命中测试 SHALL NOT 重新解释 `Clip`、重新扩展裁剪边距或再次求解定位。

#### Scenario: 隐藏祖先裁剪绝对后代

- **WHEN** 祖先边框盒为 `(0, 0, 100, 100)`，设置 `overflow: clip` 与 `overflow-clip-margin: 8px`，内部非固定绝对节点分别部分越出原始边框盒、完全位于扩展区间内、以及完全越过扩展区间
- **THEN** 有效裁剪轴区间扩展为 `[-8, 108]` 并与视口求交；完全位于扩展区间内的后代保留完整几何且可见，部分越界者按扩展交集裁剪，完全越界者保留完整几何但 `visible = false` 且不命中，显示命令裁剪等于节点 `clip_rect`

#### Scenario: 混合轴祖先只按 Clip 轴扩展

- **WHEN** 绝对节点位于边框盒 `(0, 0, 100, 100)`、设置 `overflow_x: clip; overflow_y: hidden` 与 `overflow_clip_margin: 10px` 的祖先内，其最终边框盒在 x 轴越出原始边框盒但在 `[-10, 110]` 内，并在 y 轴越出原始边框盒
- **THEN** x 轴有效区间为与视口求交后的 `[-10, 110]`，y 轴保持 `[0, 100]` 且不扩展；后代仅因 y 轴无正面积交集而不可见时保留完整几何与树关系

#### Scenario: 滚动祖先平移并裁剪非固定绝对后代

- **WHEN** `Scroll`/`Auto` 容器内绝对节点具有固定 inset，容器设置裁剪边距且逐轴滚动偏移使该绝对节点的最终视觉边框盒部分或完全离开容器最终边框盒
- **THEN** 非固定绝对后代的最终 `border_box` 按轴包含累计滚动偏移，`clip_rect` 按该轴非 `Clip` 模式使用容器原始最终边框盒与继承区间求交，容器设置的裁剪边距不扩展该轴；任一轴完全越界时保留几何但 `visible = false`

#### Scenario: translate 祖先裁剪非固定绝对后代而固定子树逃逸

- **WHEN** 设置 `overflow: clip` 与正裁剪边距的祖先通过 `translate` 移出其原位置，内部包含非固定绝对后代与位于平移后裁剪区外但位于视口内的固定子树，固定节点自身另声明 `translate`
- **THEN** 祖先使用包含自身 `translate` 的最终视觉边框盒和裁剪边距裁剪非固定绝对后代；固定节点及其固定子树重置祖先裁剪与平移，逃逸该裁剪并继续以目标视口为裁剪基准，固定节点自身 `translate` 仅作用于自身及固定子树

#### Scenario: translate 移出与移回裁剪区时显示命中同步

- **WHEN** 同一绝对节点及其祖先具有 `translate`，先通过祖先或自身平移使有效裁剪交集仍为正面积，再移出为无正面积，最后移回
- **THEN** 移出时节点保留完整最终 `border_box` 与 `content_box`，`clip_rect` 归一化为确定空矩形且 `visible = false`，无显示命令且命中跳过；移回后恢复 `visible = true`，显示命令矩形、命令裁剪与命中判定均只消费同一最终几何和 `stacking_order`

#### Scenario: 固定节点逃逸隐藏祖先裁剪

- **WHEN** 可见祖先设置 `overflow: clip`、正裁剪边距并拥有非固定绝对子节点与固定定位子树，固定子树中包含绝对后代，且固定节点位于祖先扩展裁剪区之外但位于视口内
- **THEN** 非固定绝对后代继续受祖先 `Clip` 扩展区间约束；固定节点及其固定子树不继承祖先 `Clip` 或裁剪边距，以目标视口裁剪，其内部绝对后代以固定节点内容盒为包含块并仅在固定子树内部应用自身裁剪

#### Scenario: 嵌套固定后代重置两轴裁剪并逃逸中间 Clip

- **WHEN** 外层 `Clip` 容器内包含固定节点，固定节点自身设置 `Clip`、裁剪边距与混合轴模式，并包含非固定后代和位于固定容器裁剪区之外的嵌套固定后代
- **THEN** 固定节点及固定子树不受外层 `Clip` 与边距裁剪；固定节点自身 `Clip` 与边距仅约束内部非固定后代；嵌套固定后代再次重置两轴裁剪基准至目标视口，逃逸中间固定容器的裁剪与边距

#### Scenario: 绝对节点移出与移回视口

- **WHEN** 同一非固定绝对节点在零偏移时位于祖先 `Clip` 与扩展边距交集内，随后通过逐轴滚动偏移移出，再通过另一滚动偏移移回
- **THEN** 移出时保留完整最终矩形但任一轴无正面积交集时 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 固定节点移出与移回视口

- **WHEN** 相同固定节点位于具有粘性视觉位移、逐轴滚动偏移、`Clip` 与裁剪边距的祖先内，先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无固定子树内部裁剪
- **THEN** 移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，固定节点及其固定子树不累计祖先任一轴滚动、视觉位移、`Clip` 或裁剪边距，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 显示列表与命中共享最终几何

- **WHEN** 对包含绝对定位、固定定位、相对偏移、粘性视觉位移、逐轴滚动偏移、祖先及自身 `translate`、五变体混合轴裁剪、裁剪边距与重叠节点的同一布局树调用 `display_list` 和 `hit_test`
- **THEN** 每个可见节点的绘制矩形等于其最终 `border_box`、命令裁剪等于最终生效的 `clip_rect`，命中仅检查可见节点并按最终 `stacking_order` 降序返回最上层节点

#### Scenario: 粘性视觉位移更新最终显示与命中几何

- **WHEN** 粘性节点及其绝对后代在最终视觉阶段产生粘性位移与逐轴滚动累计，路径上存在混合 `Clip` 轴、隐藏或滚动祖先并设置裁剪边距，且固定子树内另有绝对后代
- **THEN** 粘性节点及其绝对后代的最终边框盒和逐轴裁剪交集按允许累计的粘性视觉位移与滚动偏移更新，`Clip` 轴按扩展区间求交，显示命令与命中共享该最终几何；固定子树内的绝对后代隔离固定节点之上的两轴滚动、粘性视觉位移、`Clip` 与裁剪边距

#### Scenario: 逐轴有效裁剪合成单个 clip_rect 且不误裁可见轴

- **WHEN** 绝对节点位于祖先边框盒 `(0, 0, 100, 100)` 内，祖先设置 `overflow_x: clip; overflow_y: visible` 与 `overflow_clip_margin: 8px`，目标视口为 `(0, 0, 320, 200)`，绝对节点最终边框盒为 `(50, 80, 100, 80)`
- **THEN** 有效裁剪按 x 的 `[-8, 108]` 与 y 的视口 `[0, 200]` 逐轴求交并合成单一 `clip_rect = (-8, 0, 116, 200)`，绝对节点保持 `visible = true`；x 轴按 `Clip` 扩展而 y 轴保持可见，不因 y 越出祖先边框盒而被普通二维交集误裁

#### Scenario: 固定绝对子树同时隔离祖先两轴滚动与裁剪

- **WHEN** 外层祖先设置 `overflow_x: scroll; overflow_y: hidden` 并具有非零两轴滚动，内部固定节点位于其边框盒外但在视口内，固定节点自身设置 `overflow_x: visible; overflow_y: hidden`、正裁剪边距并包含非固定绝对后代与嵌套固定绝对后代
- **THEN** 固定节点及其固定子树同时重置两轴裁剪与滚动基准；其内部非固定绝对后代仅受固定节点 y 轴裁剪，x 轴保持可见且不扩展 y 轴，外层祖先任一轴滚动、裁剪与裁剪边距均不生效，嵌套固定绝对后代再次同时重置两轴并以目标视口裁剪

#### Scenario: 任一轴无正面积交集归一化为空裁剪

- **WHEN** 非固定绝对节点位于两个混合轴裁剪祖先内，其中一个 `Clip` 祖先设置正裁剪边距，x 轴扩展区间仍有交集但 y 轴交集长度为负或零，或相反
- **THEN** 有效裁剪归一化为确定的空 `clip_rect`，节点保留完整最终 `border_box`、`content_box`、父子关系和来源路径但 `visible = false`，不生成显示命令也不参与命中

### Requirement: 绝对定位独立组合 z-index 层叠规则

`position: absolute`、`position: fixed` 与 `position: sticky` SHALL NOT 自动创建层叠上下文，也不得改变节点的 `z_index`、`stacking_context` 或按既有规则计算的 `stacking_order`。祖先 `overflow_x`/`overflow_y` 的任意混合模式与逐轴滚动偏移 SHALL NOT 改变 `z_index`、`stacking_context`、源先序或 `stacking_order`。根节点 SHALL 继续始终创建层叠上下文，非根节点 SHALL 仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组、同值源先序和子上下文原子规则 SHALL 保持不变。绝对、固定或粘性定位与 `z-index` 及逐轴滚动组合时，绘制顺序与命中优先级 SHALL 由最终 `stacking_order` 决定，而绘制矩形、逐轴合成裁剪、粘性求解与命中范围 SHALL 由最终视觉几何及各自定位与逐轴滚动规则决定。

#### Scenario: 绝对定位不改变层叠元数据

- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Absolute` 并设置 inset，同时修改祖先 `overflow_x`/`overflow_y` 混合模式或逐轴滚动偏移，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态零偏移基线逐项一致，仅最终几何、逐轴裁剪与可见性按绝对定位和滚动规则变化

#### Scenario: 绝对节点与正负 z-index 重叠

- **WHEN** 两个经逐轴滚动平移后最终视觉矩形重叠的绝对节点分别设置 `z-index: -1` 与 `z-index: 1`，另有两个同值显式 `z-index` 的绝对节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点，绘制与命中均使用最终逐轴滚动几何

#### Scenario: 固定定位不改变层叠元数据

- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Fixed` 并设置视口 inset，同时修改祖先逐轴滚动偏移或相对位移，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态定位基线逐项一致，仅最终几何、逐轴裁剪与可见性按固定定位及祖先双轴滚动隔离规则变化

#### Scenario: 固定节点与正负 z-index 重叠

- **WHEN** 两个最终视觉矩形重叠的固定节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的固定节点按源顺序重叠，同时祖先存在逐轴滚动与混合轴裁剪
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点，固定子树同时隔离祖先两轴滚动与裁剪

#### Scenario: 粘性定位不改变层叠元数据且可与 z-index 组合

- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Sticky` 并设置 inset，分别测试不修改 `z-index` 以及为粘性节点设置 `-1`、`0`、`1`，同时存在逐轴滚动偏移与混合轴裁剪
- **THEN** 无显式整数时粘性节点与非粘性基线保持相同 `z_index`、`stacking_context` 与 `stacking_order`；显式整数仅按既有上下文规则参与排序，不改变粘性逐轴位移求解与滚动累计，显示与命中使用最终 `stacking_order` 与最终视觉几何

#### Scenario: 混合轴绝对与固定层叠顺序不变

- **WHEN** 对同一重叠视图分别把祖先设置为 `overflow_x: hidden; overflow_y: scroll`、`overflow_x: auto; overflow_y: visible` 并传入不同轴偏移，同时包含绝对与固定节点且不修改 `z-index`
- **THEN** 所有节点的 `z_index`、`stacking_context` 与 `stacking_order` 逐项不变，仅非固定绝对节点与固定节点的最终视觉几何、逐轴裁剪和可见性按各自规则变化

### Requirement: 非有限 inset 与极端绝对几何保持有限确定

系统 SHALL 把 `Inset::Px` 与 `Inset::Percent` 中的 `NaN` 和正负无穷归一化为数值零，同时为 `Position::Absolute`、`Position::Fixed` 与 `Position::Sticky` 保留该侧“已指定”的语义，使其仍参与两侧指定判断、自动拉伸、起始侧优先或粘性合法区间判断。程序化 `Transform::Translate` 的 `NaN` 与正负无穷 SHALL 按既有 `normalize_signed` 规则归一化为零，有限极端值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，祖先与自身平移累计 SHALL 使用 `f64` 中间精度并安全转换为公开有限值。百分比换算、拉伸空间、margin、坐标、padding 内缩、逐轴滚动范围与偏移归一化、按轴累计、逐轴裁剪区间扩展与求交、绝对与相对视觉累计及粘性视觉位移累计 SHALL 使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT` 安全有限范围；`overflow_clip_margin` 中的负值与非有限值 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到安全上限。所有最终坐标、偏移、矩形边界和裁剪矩形 SHALL 有限，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；负坐标 SHALL 允许用于表达位于包含块起点、视口起点左上方、视口外或滚动平移后的位置。零视口、零尺寸包含块、极值 inset、极大有限或非有限裁剪边距、极大有限或非有限逐轴滚动偏移、极大粘性祖先位移、极端或非有限 `translate`、混合轴嵌套 `Clip` 与滚动和重复布局 SHALL NOT 导致 panic、非有限矩形或非确定结果。

#### Scenario: 非有限 inset 作为已指定零参与求解

- **WHEN** 程序化样式给绝对、固定或粘性节点设置 `left: Inset::Px(f32::NAN)`、`right: Inset::Px(f32::INFINITY)`，或给 `top`/`bottom` 设置非有限值，同时宽高为自动
- **THEN** 两侧仍被视为已指定并参与对应求解路径，但对应 inset 贡献为零，布局不 panic，最终矩形有限且宽高非负

#### Scenario: 极端 inset、百分比与祖先累计保持有限

- **WHEN** 非固定绝对节点位于多层混合 `Scroll`/`Auto`/`Clip` 容器内，使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，并叠加极大、负值、非有限或超范围裁剪边距与逐轴 `ScrollOffset`，以及极大相对或粘性祖先位移
- **THEN** 各轴滚动偏移先独立归一化并按对应范围钳制，裁剪边距归一化并钳制后仅扩展 `Clip` 轴，所有中间运算与最终按轴累计被钳制到安全有限范围，最终坐标、偏移与边界不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 零视口与固定极端几何保持有限

- **WHEN** 固定节点位于零尺寸视口中并使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，同时位于具有极大逐轴滚动偏移、裁剪边距、相对偏移或粘性视觉位移的 `Clip` 祖先内
- **THEN** 所有百分比贡献为零，祖先任一轴滚动、视觉位移、`Clip` 与裁剪边距不进入固定节点求解，所有中间运算与最终累计被钳制到安全有限范围，最终坐标与边界不含 `NaN` 或无穷

#### Scenario: 非有限与极端 translate 在绝对链中归一化

- **WHEN** 程序化设置 `Transform::Translate { x: f32::NAN, y: f32::INFINITY }`、负无穷、负零与接近或超过 `MAX_LAYOUT_EXTENT` 的有限平移，覆盖非固定绝对节点、其祖先与固定子树，并连续布局两次
- **THEN** 非有限平移归一化为零、负零归零、有限极值被钳制，固定边界按重置规则处理继承平移，所有公开坐标、矩形与裁剪有限且宽高非负，两次结果逐项一致且无 panic

#### Scenario: 复杂绝对场景重复布局确定一致

- **WHEN** 对包含嵌套绝对定位、嵌套混合 `Scroll`/`Auto`、`Clip`、非有限裁剪边距、固定子树隔离、粘性祖先、非有限 inset、混合轴裁剪、层叠冲突和极端数值的视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、正常流与最终几何、逐轴裁剪、可见性、层叠顺序及显示结果逐项相同

#### Scenario: 复杂固定场景重复布局确定一致

- **WHEN** 对包含嵌套固定定位、粘性视觉位移、祖先逐轴滚动偏移、`Clip` 与裁剪边距、非有限 inset、混合轴裁剪祖先、层叠冲突和极端数值的视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、逐轴裁剪、可见性、层叠顺序及显示结果逐项相同

#### Scenario: 混合轴极端绝对场景逐轴有限且确定

- **WHEN** 绝对节点位于多层 x/y 模式不同、包含 `Clip` 与极大或非有限裁剪边距、非有限与超范围偏移的祖先内，目标视口为零或极端组合，并存在固定绝对子树与极端 inset
- **THEN** 每轴独立归一化、扩展、累计和求交，任一轴空交集产生确定空 `clip_rect`，固定子树同时隔离祖先两轴滚动、`Clip` 与边距；所有公开几何有限、宽高非负且两次布局逐项一致

### Requirement: 缺省兼容、双后端一致与架构红线

position 缺省、`Static`、既有 `Relative`、`Absolute`、`Fixed`、`Sticky` 场景、四边 inset 缺省或 `Auto`、`Visible`/`Hidden`/`Scroll`/`Auto` 组合、零滚动偏移、零裁剪边距与零 `translate` 的现有布局 SHALL 保持既有几何、裁剪、可见性、显示列表、命中与 CPU/GPU 像素基线。含绝对、固定或粘性定位、受限静态 `translate`、五变体溢出、`Clip`、非零裁剪边距、逐轴滚动或混合轴裁剪组合的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，两个后端 SHALL 在既有容差内产生一致结果，单轴裁剪与非 `Clip` 轴不得误裁。工作区 SHALL NOT 引入新 crate 或第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解释器、JIT 或 tracing GC。

#### Scenario: 缺省与相对定位基线不回归

- **WHEN** 运行 `320 x 200` 垂直切片缺省场景及原有相对偏移、绝对锚定、固定视口、粘性位移、隐藏裁剪、零偏移滚动、零裁剪边距和层叠场景
- **THEN** 节点几何、正常流尺寸、命令、裁剪、命中与像素结果与改动前基线一致，缺省节点不因新增 `Clip` 与裁剪边距规则改变结果

#### Scenario: 绝对定位场景 CPU/GPU 一致

- **WHEN** 运行包含绝对定位拉伸、嵌套绝对节点、`Clip` 与裁剪边距、嵌套逐轴滚动平移、粘性祖先包含块、固定子树逃逸与五变体混合轴裁剪的集成场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的矩形、逐轴裁剪与像素结果

#### Scenario: 绝对定位与 translate 场景 CPU/GPU 一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染包含非固定绝对后代祖先 `translate` 累计、固定边界重置与固定节点自身 `translate`、且叠加滚动、裁剪边距和混合轴裁剪的同一 `DisplayList`
- **THEN** 两个后端在既有容差内产生一致的最终矩形、单一 `clip_rect`、可见性与像素结果，零平移旧基线保持不变

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

#### Scenario: 混合轴绝对定位场景双后端一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染非固定绝对后代位于混合 `Clip`/`Hidden`/`Scroll`/`Auto` 祖先与正裁剪边距下、并包含固定双轴重置的同一显示列表
- **THEN** 两个后端消费同一 `DisplayList` 并在既有容差内产生一致的矩形、单一 `clip_rect`、可见性与像素结果，五变体兼容与零平移基线保持不变

### Requirement: 文档与蓝图记录绝对定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节及成熟度/版本表、`docs/verification.md`，准确记录 `position: static|relative|absolute|fixed|sticky` 子集、最近定位祖先（含固定与粘性节点）正常流内容盒包含块规则、五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow_clip_margin` 基础语法与仅扩展 `Clip` 轴的规则、非固定绝对后代在最终视觉阶段累计祖先滚动、相对、粘性位移与祖先及自身 `translate` 并消费 `Clip` 与裁剪边距、固定边界重置祖先滚动/相对/粘性位移/继承 `translate` 与裁剪基准并保留固定节点自身 `translate`、有效裁剪合成单一 `clip_rect`、版本 `1.13` 和实际验证命令。文档 SHALL 明确 `overflow_x`/`overflow_y`、`Clip`、基础裁剪边距、`ScrollOffset`、滚动容器与受限静态 `translate` 已实现，仍不包含滚动条绘制或占位、惯性/吸附、滚动事件消息、完整 CSS 滚动包含块（含 `transform`/`filter`/`contain`）、完整 CSS transform 包含块或层叠上下文、完整 CSS `overflow-clip-margin` 或 scroll coupling、`clip-path`、圆角精确裁剪、自动对齐、完整 shrink-to-fit、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份与完整输入系统；不得把本轮描述为完整 CSS 定位、溢出、滚动或 transform 系统，也不得继续声称 `overflow: clip`、基础裁剪边距或基础静态 `translate` 尚未实现。

#### Scenario: 文档能力与非目标一致

- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明绝对包含块与求解输入不因滚动、`Clip`、裁剪边距或 `translate` 改变、非固定绝对后代的最终视觉平移与 `Clip` 扩展区间、固定边界重置继承 `translate`/裁剪基准并保留自身 `translate`、单一 `clip_rect` 与命中一致性及版本 `1.13`，不包含已实现滚动条、完整 CSS 溢出系统、完整定位系统或完整 CSS transform 系统的错误声明

#### Scenario: 验证证据来自实际结果

- **WHEN** 核对蓝图和验证记录中的命令、测试数量、后端一致性与版本 `1.13` 声明
- **THEN** 每项数字与结论均来自实际执行的验证命令和产物，失败或未运行项被如实标明且不得写成通过

#### Scenario: 绝对定位文档记录逐轴边界且无过期声明

- **WHEN** 核对语言、几何、架构、蓝图与验证文档中的绝对定位和溢出能力声明
- **THEN** 文档明确五变体 `Overflow`、基础裁剪边距与受限静态 `translate` 已实现、非固定绝对后代消费祖先平移后的 `Clip` 与边距、固定边界重置继承平移与裁剪基准、固定子树逃逸并保留内部裁剪、最终 `clip_rect` 为条件求交结果且版本为 `1.13`；仍列明滚动条、惯性/吸附、滚动事件、完整 CSS 溢出与定位耦合、完整 CSS transform 包含块或层叠上下文、`clip-path`、grid 与增量布局未实现，且不再把 `overflow: clip`、基础裁剪边距或基础静态 `translate` 列入未实现能力
