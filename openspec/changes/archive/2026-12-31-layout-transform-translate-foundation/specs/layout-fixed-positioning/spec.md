# layout-fixed-positioning Specification

## Purpose
定义固定定位基础：公开 `Position::Fixed` 与编译期 `style!` 语法，始终以目标视口作为包含块，让固定节点脱离父级正常流并复用确定性单轴 inset 求解，隔离祖先相对偏移、粘性位移、滚动、继承 `translate` 与隐藏裁剪，保留固定节点自身 `translate`，同时保持源树关系、最终视觉几何、固定节点作为绝对定位祖先、显示、命中与层叠规则一致。

## MODIFIED Requirements

### Requirement: Position::Fixed 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省均为 `None`，并保持 `Default + Clone + PartialEq`。`Style::apply_over` SHALL 继续对五个字段分别使用 `other.field.or(self.field)` 逐字段覆盖，不改变 `Inset`、`Style.transform`、五变体 `Overflow`、`Style.overflow_x`/`overflow_y`、`Style.overflow_clip_margin`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Fixed

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`，且匹配全部五个变体
- **THEN** `Position::Fixed` 与 `Position::Sticky` 可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，五变体 `Overflow` 与裁剪边距缺省值保持不变

#### Scenario: 显式 Fixed 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `position: Some(Position::Fixed)` 与 `Some(Position::Sticky)`，且其余定位字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 覆盖为对应显式变体，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

#### Scenario: 固定定位样式不改变逐轴 Overflow 字段

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Clip)`、`overflow_x: Some(Overflow::Visible)`、`overflow_y: Some(Overflow::Scroll)` 与 `overflow_clip_margin: Some(12.0)`，覆盖规则只设置 `position: Some(Position::Fixed)` 与四边 inset
- **THEN** 定位字段按自身规则级联，五变体溢出、逐轴字段与 `overflow_clip_margin` 原值保持不变，固定定位不把混合轴字段合并、覆盖另一轴或重置裁剪边距

#### Scenario: 固定定位样式不重置 transform

- **WHEN** 基础样式设置非零 `transform: Some(Transform::Translate { x: 12.0, y: -4.0 })`，覆盖规则只设置 `position: Some(Position::Fixed)` 与视口 inset
- **THEN** `transform` 保留原值，固定定位级联不覆盖、归零或重复累计平移

### Requirement: style! 编译期接受 position: fixed

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `fixed` 与 `sticky` 分别直接展开为 `rgui_lang::Position::Fixed` 与 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断；五变体 `overflow`、`overflow-x`、`overflow-y` 与 `overflow-clip-margin` 的编译期语法、源码顺序折叠与非法输入由 `layout-overflow-clipping`、`layout-per-axis-overflow` 与 `layout-scroll-container` 规格定义。

#### Scenario: 展开固定定位声明

- **WHEN** 在 `style!` 中声明 `position: fixed`，并依次把同一 `position` 声明为 `relative`、`absolute`、`sticky` 与 `fixed`
- **THEN** 宏成功展开为 `Some(Position::Fixed)`，重复声明以最后一次为准，`sticky` 展开为 `Position::Sticky`，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 未支持或畸形 position 编译失败

- **WHEN** `style!` 收到 `position: FIXED`、`position: Sticky`、`position: STICKY`、`position: fixed extra`、`position: sticky extra`、`position: fixedx`、`position: stickyx`、未知关键字或空 `position` 值
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

#### Scenario: 固定定位与逐轴 overflow 声明按源码顺序折叠

- **WHEN** 在一条 `style!` 规则中声明 `position: fixed; overflow: clip; overflow-x: hidden; overflow-clip-margin: 6px`，在另一条规则中按相反顺序声明 `overflow-x: hidden; overflow: clip; overflow-clip-margin: 2; position: fixed`
- **THEN** 两条规则均展开 `position: Some(Position::Fixed)`，第一条得到 x=`Hidden`、y=`Clip` 与边距 `6.0`，第二条得到两轴 `Clip` 与边距 `2.0`，定位、溢出与裁剪边距声明互不重置

### Requirement: 固定定位始终以目标视口为包含块

对 `Position::Fixed` 节点，包含块 SHALL 始终取目标视口，SHALL NOT 受任何祖先归一化 `position` 为 `Static`、`Relative`、`Absolute`、`Fixed` 或 `Sticky` 影响，也 SHALL NOT 受祖先相对偏移、粘性视觉位移、祖先任一轴的滚动偏移、继承 `translate`、绝对求解位置、逐轴 `overflow_x`/`overflow_y` 裁剪、可见性、是否位于视口内或 flex 行/列方向影响。根节点为 `Position::Fixed` 时 SHALL 同样使用目标视口。固定节点的四边 inset、百分比尺寸、百分比 `min/max` 与百分比 margin SHALL 全部参照目标视口对应轴尺寸；目标视口宽高 SHALL 先归一化为有限非负值，零尺寸视口的百分比贡献 SHALL 解析为零，布局仍保持有限且确定。

#### Scenario: 祖先定位不改变固定包含块
- **WHEN** 目标视口为 `(0, 0, 320, 200)`，固定节点分别位于 `Relative`、`Absolute`、`Fixed`、`Sticky`、`Scroll` 与 `Auto` 祖先内且祖先内容盒为 `(10, 20, 100, 50)` 并具有非零滚动偏移，固定节点声明 `left: 10%; top: 25%; width: 50%; height: 20px`
- **THEN** 固定节点每次都以视口为包含块，左右百分比参照 `320`、上下百分比参照 `200`，宽度为 `160`，不参照祖先内容盒、祖先偏移、任一轴滚动偏移或粘性位移

#### Scenario: 根节点固定与零尺寸视口
- **WHEN** 根节点自身声明 `position: fixed; left: 12px; top: 8px`，另一运行使用零宽高目标视口并让固定节点声明 50% inset 与 50% 宽高
- **THEN** 根节点固定以目标视口求解而非默认填满视口；零尺寸视口中所有百分比贡献为零，最终几何有限且宽高非负

#### Scenario: 混合轴滚动祖先不改变固定包含块
- **WHEN** 固定节点位于依次嵌套的 `overflow_x: scroll; overflow_y: hidden` 与 `overflow_x: visible; overflow_y: auto` 祖先内，两容器分别具有非零 x/y 滚动偏移且内容盒尺寸不同，固定节点声明四边百分比 inset 与百分比宽高
- **THEN** 固定节点仍以目标视口对应轴尺寸解析全部 inset、尺寸、`min/max` 与 margin，不读取任何祖先轴的内容盒、裁剪或滚动偏移

### Requirement: 固定节点脱离父级正常流并保留源树关系

系统 SHALL 把 `Position::Fixed` 子节点从父级正常流参与集合中排除：固定子节点 SHALL NOT 参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、gap 计数、父容器尺寸或父级固有尺寸计算，且此排除不受父级 `overflow_x`/`overflow_y` 的逐轴模式或滚动偏移影响。系统 SHALL 仍保留固定子节点的直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序与确定性 `LayoutNodeId`；混合正常流、粘性、绝对定位与固定子节点时，节点 IDs、父子关系与源路径 SHALL NOT 因固定节点后置求解或祖先逐轴滚动偏移而漂移。固定节点自身的子节点 SHALL 继续保留为直接后代，正常流、相对、绝对与粘性后代均按固定节点完成视口求解后的正常流 `content_box` 与相应定位规则布局。

#### Scenario: 固定兄弟不改变正常流分配
- **WHEN** 同一行或列 flex 容器分别包含两个正常流子节点、一个粘性子节点和额外 `Position::Fixed` 子节点，并设置 `grow`、`shrink`、`order`、主轴与交叉轴尺寸及 gap
- **THEN** 正常流与粘性兄弟的位置、尺寸、换行、grow/shrink 结果与 gap 数量不变，父容器尺寸不变，固定子节点的 `order` 不参与父级 flex 分配

#### Scenario: 仅有固定子节点的自动父尺寸
- **WHEN** 自动尺寸父容器只包含一个或多个固定子节点，并设置非零 padding
- **THEN** 父容器的候选固有尺寸不包含固定子节点，只保留父节点 padding 等自身贡献，固定子节点仍出现在父节点直接 children 中

#### Scenario: 源顺序、路径与节点身份确定
- **WHEN** 对按 `[正常流, 固定定位, 正常流, 粘性定位, 嵌套固定定位, 绝对定位]` 源顺序构造的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、children 顺序与 `source_path` 均与源视图一致，两次结果逐项相同，固定节点不因脱离正常流或滚动偏移而丢失树位置

#### Scenario: 混合轴滚动祖先不改变固定源树关系
- **WHEN** flex 父容器设置 `overflow_x: scroll; overflow_y: hidden` 并接收非零 `ScrollOffset`，其源顺序中交替包含正常流、固定、粘性和绝对子节点，连续布局两次
- **THEN** 固定与绝对子节点仍从正常流分配排除，粘性正常流位置不因逐轴滚动变化，节点 ID、直接父子关系、`children` 顺序与 `source_path` 两次完全一致

### Requirement: 固定节点复用确定性单轴 inset 求解

系统 SHALL 对固定节点逐轴复用绝对定位的 inset 求解、明确尺寸、`min/max`、`box-sizing` 与起点锚定规则，所有百分比参照目标视口对应轴；两侧指定且自动尺寸的拉伸候选为 `max(0, viewport_axis - start_inset - end_inset - 2 * margin)`。固定节点自身的 `relative_offset` SHALL 恒为 `(0, 0)`，其基础求解 SHALL NOT 消费任何祖先任一轴的滚动偏移。

#### Scenario: 两侧锚定与自动尺寸拉伸
- **WHEN** 目标视口为 `(0, 0, 320, 200)`，固定节点设置 `left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px` 且宽高为自动
- **THEN** 节点边框盒宽为 `280`、高为 `170`，位置为 `(15, 10)`，自动拉伸结果不受 padding 二次加宽或祖先滚动影响

#### Scenario: 明确尺寸时起始侧优先
- **WHEN** 目标视口内的固定节点设置 `left: 12px; right: 30px; top: 8px; bottom: 20px; width: 50px; height: 30px`
- **THEN** 节点位置由 `left` 和 `top` 决定，边框盒为 `(12, 8, 50, 30)`，而不是由 `right` 或 `bottom` 反推

#### Scenario: 单侧锚定、无侧默认与 Auto 回退
- **WHEN** 目标视口为 `(0, 0, 320, 200)` 且 `margin: 4px`，分别测试固定节点仅有 `right: 20px` 与 `bottom: 10px`、四边均未指定、以及 `left: auto; right: 20px; top: auto; bottom: 10px` 的固定尺寸控件
- **THEN** 仅终点侧锚定时使用视口终点边减去 inset、margin 与尺寸，四边未指定时落在 `(4, 4)`，`Auto` 均视为未指定并回退到同轴另一有效侧

#### Scenario: min/max、box-sizing 与零尺寸视口
- **WHEN** 固定拉伸结果被 `min-width`/`max-height` 限制，或明确尺寸使用 `ContentBox`，以及视口尺寸为零但四边已指定
- **THEN** `min/max` 与 `ContentBox` 按既有盒模型规则约束最终边框盒，零尺寸视口仍执行两侧已指定与尺寸求解判断，所有百分比贡献为零，宽高保持非负

#### Scenario: 逐轴祖先滚动不进入固定 inset 求解
- **WHEN** 固定节点位于 x 轴为 `Scroll`、y 轴为 `Auto` 的祖先内，祖先滚轮状态持有非零 x/y 偏移，固定节点同时声明两侧拉伸、百分比 inset 与 `ContentBox` 明确尺寸
- **THEN** 每个轴的拉伸空间、起点锚定、百分比换算、margin 与 `box-sizing` 只消费目标视口对应轴，所有祖先轴偏移均不参与求解，`relative_offset` 保持 `(0, 0)`

### Requirement: 固定节点后代布局、相对偏移隔离与嵌套固定定位

固定节点自身 `relative_offset` SHALL 恒为 `(0, 0)`，其正常流子节点 SHALL 基于固定节点完成视口求解后的正常流 `content_box` 排布，百分比尺寸、百分比 gap 与相对定位百分比 inset 均参照该内容盒。固定节点自身是定位节点，其解析后的正常流 `content_box` SHALL 成为后代绝对定位节点的最近定位祖先包含块，但固定节点自身绝不再反过来使用该祖先包含块。进入固定节点时 SHALL 重置位于该固定节点之上的祖先相对偏移、祖先粘性视觉位移、祖先任一轴滚动偏移、继承 `translate` 与祖先 `Clip`/裁剪边距基准；固定节点自身的 `translate` SHALL 继续作用于其自身及内部非固定后代。固定子树内部正常流、相对、绝对与粘性后代 SHALL 继续按各自本地规则求解并累计固定节点之下的内部逐轴滚动、相对、粘性视觉位移及祖先与自身 `translate`。嵌套 `Position::Fixed` 后代 SHALL 始终重新以目标视口为包含块，并再次重置中间祖先（包括固定、`Clip`、滚动与粘性祖先）的相对偏移、逐轴滚动偏移、粘性视觉位移、继承 `translate`、`Clip` 与裁剪边距。固定子树内部若包含自己的 `Clip`、`Hidden`、`Scroll` 或 `Auto` 容器，该容器 SHALL 按逐轴 `overflow_x`/`overflow_y` 规则与仅对 `Clip` 轴生效的裁剪边距约束其内部非固定后代，不把固定节点之上的祖先裁剪、滚动或 `translate` 带入固定子树；一轴为 `Visible` 时不因另一轴的滚动、裁剪或边距而被裁剪。

#### Scenario: 固定节点 local offset 恒为零

- **WHEN** 一个 `Position::Fixed` 节点声明非零 `left`/`top`/`right`/`bottom` inset 并完成布局
- **THEN** 其公开 `position` 为 `Fixed`，`relative_offset` 为 `(0, 0)`，最终位置仅由视口求解产生，不通过相对偏移或祖先滚动偏移重复计入

#### Scenario: 固定子树内部相对偏移正常累计而祖先偏移被隔离

- **WHEN** 祖先相对定位偏移为 `(30, 20)`、具有非零粘性视觉位移、滚动偏移、`Clip` 与裁剪边距，其中的固定节点包含相对偏移 `(4, 6)` 的正常流子节点、绝对定位后代、本地粘性子节点以及设置 `Clip` 与裁剪边距的内部容器
- **THEN** 固定节点自身最终矩形不包含祖先 `(30, 20)`、祖先粘性位移、祖先滚动偏移或祖先 `Clip` 边距；其相对后代只累计固定子树内部的 `(4, 6)`，粘性后代只在固定子树内部求解，内部 `Clip` 容器按自身边距裁剪非固定后代

#### Scenario: 嵌套固定定位重新锚定视口

- **WHEN** 一个固定祖先具有 `left: 40px; top: 30px` 并设置 `Clip` 与正裁剪边距，其内部中间相对、滚动或粘性容器具有非零偏移，再嵌套一个声明 `left: 10%; top: 25%` 的固定后代
- **THEN** 内层固定后代以目标视口为包含块，百分比参照视口而非固定祖先或中间容器内容盒，不累计中间祖先偏移且不继承中间祖先 `Clip` 与裁剪边距

#### Scenario: 固定节点内容盒成为绝对后代包含块

- **WHEN** 固定节点经视口求解后的内容盒为 `(20, 10, 200, 100)`，其内部绝对定位后代声明 `left: 25%; top: 50%; width: 50%`，且外层祖先具有 `Clip` 与裁剪边距
- **THEN** 绝对后代以该内容盒为包含块，百分比 inset 与尺寸参照 `200 x 100` 求解，固定节点之上的祖先偏移、滚动、粘性位移、`Clip` 与裁剪边距不改变该包含块

#### Scenario: 固定子树自有滚动容器独立生效

- **WHEN** 固定节点位于具有非零滚动偏移、`Clip` 与裁剪边距的祖先内，固定节点内部另有 `overflow: clip` 的自有容器和 `Scroll`/`Auto` 容器，并分别设置裁剪边距或接收偏移
- **THEN** 内层 `Clip` 容器仅按自身最终边框盒与边距裁剪内部非固定后代且不滚动，内层 `Scroll`/`Auto` 容器只平移并裁剪其内部非固定后代；最终几何不累计外层祖先滚动或裁剪

#### Scenario: 固定子树混合轴滚动隔离祖先并独立作用于内部

- **WHEN** 固定节点位于 x 轴 `Scroll`、y 轴 `Auto` 且两轴都有偏移的祖先内，固定子树内部另有 `overflow_x: visible; overflow_y: auto` 的容器并接收非零 y 偏移，同时路径上存在 `Clip` 与裁剪边距祖先，其内部子节点同时沿 x 与 y 超出容器
- **THEN** 外层祖先的 x/y 滚动、`Clip` 与裁剪边距均不进入固定子树，内部容器只沿 y 轴滚动并裁剪非固定后代，x 轴保持 `Visible` 不滚动不裁剪；相对、绝对与粘性后代仍在固定子树内部按规则求解

#### Scenario: 固定节点重置祖先 translate 并保留自身平移

- **WHEN** 具有非零 `translate`、相对偏移、粘性视觉位移、滚动与 `Clip` 的祖先内包含设置自身 `translate` 的固定节点，固定节点内部又有相对、绝对与粘性后代
- **THEN** 固定节点最终几何只累计目标视口求解、自身定位与自身 `translate`，不包含祖先 `translate`、相对、粘性、滚动或裁剪；其内部非固定后代累计固定节点自身 `translate` 及固定子树内部允许位移，外层祖先平移不泄漏

#### Scenario: 嵌套固定节点再次重置 translate

- **WHEN** 固定节点自身设置 `translate` 且内部嵌套另一个设置不同 `translate` 的固定节点，中间包含相对与滚动容器
- **THEN** 内层固定节点再次以目标视口求解并重置外层固定节点及其内部祖先的 `translate` 与裁剪，只累计自身定位与自身 `translate`，两层固定节点不互相累计平移

### Requirement: 固定子树隔离祖先隐藏裁剪但自身仍裁剪内部

固定节点及其固定子树的有效裁剪初始基准 SHALL 重置为目标视口，路径上位于固定节点之上的 `Overflow::Clip`、`Overflow::Hidden`、`Overflow::Scroll` 与 `Overflow::Auto` 祖先（包括粘性裁剪或滚动祖先）SHALL NOT 在该祖先处于裁剪模式的任一轴上裁剪该固定节点或其固定子树，也不得向固定子树传播祖先任一轴滚动偏移、继承 `translate` 或 `overflow-clip-margin`。固定子树内部存在的 `Clip`、`Hidden`、`Scroll` 或 `Auto` 祖先（包括内部粘性祖先）SHALL 仍按逐轴 `overflow_x`/`overflow_y` 规则裁剪其正常流、相对、绝对与粘性后代，其中仅 `Clip` 轴先以该祖先包含自身 `translate` 的最终视觉边框盒向两端扩展自身归一化 `overflow_clip_margin` 再求交，其余非 `Visible` 轴不扩展；`Visible` 轴保持当前继承区间。固定节点自身设置的 `Clip` 与裁剪边距 SHALL 按包含自身 `translate` 的最终视觉边框盒只约束内部非固定后代且不裁剪固定节点自身，也不裁剪后续嵌套固定后代。固定节点自身 `translate` 不改变祖先裁剪基准或其自身视口裁剪结果，固定子树内部非固定后代仍受固定节点最终边框盒裁剪。任一轴交集无正面积时 `clip_rect` 归一化为确定空矩形且 `visible = false`。

#### Scenario: 隐藏祖先不裁剪固定节点

- **WHEN** 祖先边框盒为 `(0, 0, 100, 100)`，设置 `overflow: clip` 与 `overflow-clip-margin: 8px`，其中固定节点位于 `(150, 20, 60, 30)` 且目标视口为 `(0, 0, 320, 200)`
- **THEN** 固定节点 `clip_rect` 以目标视口为基准而非祖先扩展区间 `[-8, 108]`，固定节点保持原最终几何并按视口生成显示与命中

#### Scenario: 固定节点自身隐藏裁剪正常流与绝对后代

- **WHEN** 固定节点边框盒为 `(0, 0, 100, 100)`，设置 `overflow: clip` 与 `overflow-clip-margin: 8px`，其正常流子节点位于 `(104, 20, 20, 20)`，非固定绝对后代位于 `(120, 20, 20, 20)`
- **THEN** 固定节点自身不被裁剪；有效裁剪区间为 x、y 各扩展后的 `[-8, 108]` 与目标视口交集，正常流子节点可见且部分受扩展区间裁剪，非固定绝对后代保留完整几何但 `visible = false` 且不命中

#### Scenario: 固定节点混合轴裁剪只约束非 Visible 轴

- **WHEN** 固定节点设置 `overflow_x: clip; overflow_y: hidden` 与 `overflow_clip_margin: 10px`，一个非固定子节点只在 y 轴超出到 `(20, 104, 20, 20)`，另一个在 x 与 y 两轴均越过扩展区
- **THEN** x 轴有效区间扩展并求交，y 轴保持固定节点原始最终边框盒区间且不扩展；只在 y 轴越界者不可见，两轴越界者同样归一化为空裁剪，固定节点自身不因自身溢出被裁剪

#### Scenario: 固定节点自身隐藏裁剪不裁剪后续固定后代

- **WHEN** 一个设置 `Clip`、`Hidden`、`Scroll` 或 `Auto` 且具有正裁剪边距、边框盒为 `(0, 0, 100, 100)` 的固定节点内部包含一个位于 `(150, 20, 60, 30)` 的固定后代，祖先滚动偏移非零
- **THEN** 后续固定后代的 `clip_rect` 重新以目标视口为基准，不被固定祖先裁剪、边距或滚动，保持原最终几何并可按视口可见性生成显示与命中

#### Scenario: 嵌套固定后代重复逃逸中间隐藏祖先

- **WHEN** 外层 `Clip` 容器内有固定节点，固定节点内有 `Clip` 粘性或相对祖先并设置裁剪边距，该祖先内再嵌套一个固定后代
- **THEN** 该固定后代忽略固定节点之上的 `Clip` 容器与中间 `Clip` 祖先的裁剪、边距及滚动偏移，裁剪初始基准为目标视口，但其内部若再包含 `Clip`、`Hidden` 或滚动后代则仍按统一规则裁剪与滚动

#### Scenario: 固定节点自身 translate 更新内部裁剪但不裁剪固定子树

- **WHEN** 固定节点自身设置正 `translate` 并设置 `overflow: clip` 与正裁剪边距，其内部包含非固定后代与位于原边框盒外但位于平移后扩展区间内的固定后代
- **THEN** 固定节点最终边框盒包含自身 `translate`，非固定后代按该最终边框盒与边距裁剪并可显示命中；固定后代重置固定节点传播的 `translate` 与裁剪基准，只以目标视口及自身 `translate` 判断可见性与命中

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中

系统 SHALL 由定位、粘性与逐轴滚动求解后的未移位基础 `border_box` 按祖先滚动、相对位移、粘性视觉位移、祖先与自身 `translate` 的确定顺序生成最终 `content_box`、单个 `clip_rect` 与 `visible`，并让显示列表与命中测试只消费这些最终数据。`content_box` 按 padding 内缩且不越出边框盒；有效裁剪内部 SHALL 分别维护 x、y 区间，初始为目标视口区间。路径上的祖先每轴 SHALL 按该轴溢出模式更新：`Visible` 保留当前轴区间；`Clip` 先将包含自身 `translate` 的该轴最终视觉 `border_box` 向两端各扩展归一化 `overflow_clip_margin` 再求交；`Hidden`、`Scroll` 与 `Auto` 使用包含自身 `translate` 的该轴最终视觉 `border_box` 原区间求交且不扩展。任一轴无正面积交集时 SHALL 归一化为确定空矩形且 `visible = false`。固定节点及其固定子树不继承固定节点之上的祖先相对偏移、任一轴滚动偏移、粘性视觉位移、继承 `translate`、`Clip`、裁剪边距与其对应轴裁剪，进入固定节点同时重置两轴裁剪区间为目标视口但保留固定节点自身 `translate`；固定节点自身或其内部祖先的 `Clip` 与裁剪边距仍按逐轴规则约束内部非固定后代，后续嵌套固定后代再次重置两轴及继承 `translate`。显示列表与命中测试 SHALL NOT 重新解析 `Clip`、重新扩展裁剪边距、重新累计 `translate` 或再次求解定位。

#### Scenario: 固定节点移出与移回视口

- **WHEN** 相同固定节点位于具有粘性视觉位移、滚动偏移、`Clip` 与裁剪边距的祖先内，先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无固定子树内部裁剪
- **THEN** 固定节点及其子树均不受祖先 `Clip`、边距、粘性位移或滚动偏移影响，移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 固定节点部分越界仍使用视口裁剪

- **WHEN** 固定节点部分位于视口内、部分位于视口外且无固定子树内部裁剪，同时位于具有粘性位移、滚动偏移、`Clip` 与裁剪边距的祖先内
- **THEN** 节点 `visible = true`，`border_box` 保留完整视口求解矩形且不包含祖先偏移或 `Clip` 扩展，`clip_rect` 为视口矩形，绘制命令携带同一裁剪区域，命中同时检查最终边框盒与裁剪区域

#### Scenario: 固定节点内部扩展裁剪、显示与命中一致

- **WHEN** 固定节点设置 `Clip` 与非零裁剪边距，内部非固定后代部分位于原始边框盒外但位于扩展区间内，另有一个嵌套固定后代位于该扩展区间外但在目标视口内
- **THEN** 非固定后代的命令裁剪等于受边距扩展后的最终 `clip_rect`，扩展区间内点可命中、区间外点不可命中；嵌套固定后代重新以目标视口裁剪并可显示与命中

#### Scenario: 固定节点单轴空交集产生确定空裁剪

- **WHEN** 固定节点内部设置 `overflow_x: clip; overflow_y: hidden` 与非零裁剪边距，非固定后代只沿 y 轴完全移出且超出 y 轴不扩展的区间；另一固定节点自身只沿 y 轴移出视口
- **THEN** 内部后代在 y 轴无正面积交集，`clip_rect` 归一化为确定空矩形且 `visible = false`，不因 x 轴扩展而显示或命中；移出视口的固定节点同样保留最终几何但不可见，回到视口后 `visible = true` 且显示与命中一致

#### Scenario: 显示列表与命中共享最终几何

- **WHEN** 对包含固定定位、粘性定位、相对偏移、绝对定位、祖先及自身 `translate`、五变体混合轴裁剪、裁剪边距、滚动容器与重叠节点的同一布局树调用 `display_list` 和 `hit_test`
- **THEN** 每个可见节点的绘制矩形等于其最终 `border_box`、命令裁剪等于最终 `clip_rect`，命中仅检查可见节点并按最终 `stacking_order` 降序返回最上层节点，查询不重新累计 `translate`

#### Scenario: 固定节点 translate 移出与移回视口时显示命中同步

- **WHEN** 固定节点自身设置 `translate`，先移出视口使有效交集无正面积，再改回使最终边框盒进入视口，同时祖先具有不同 `translate` 与 `Clip`
- **THEN** 固定节点最终几何始终只包含自身平移；移出时保留完整几何但 `clip_rect` 为空且 `visible = false`，无命令且不可命中；移回后恢复可见，命令矩形、命令裁剪与命中均消费同一最终几何，不累计祖先平移

### Requirement: 固定定位独立组合 z-index 层叠规则

`position: fixed` 与 `position: sticky` SHALL NOT 自动创建层叠上下文，也不得改变节点的 `z_index`、`stacking_context` 或按既有规则计算的 `stacking_order`。祖先逐轴 `overflow_x`/`overflow_y` 模式、滚动偏移、固定节点的轴级裁剪隔离与祖先或自身受限 `translate` SHALL NOT 改变 `z_index`、`stacking_context`、`stacking_order` 或节点树关系。根节点 SHALL 继续始终创建层叠上下文，非根节点 SHALL 仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组、同值源先序和子上下文原子规则 SHALL 保持不变。固定或粘性定位、受限 `translate`、祖先逐轴滚动与 `z-index` 组合时，绘制顺序与命中优先级 SHALL 由最终 `stacking_order` 决定，而绘制矩形、裁剪与命中范围 SHALL 由逐轴滚动、定位与平移后的最终视觉几何决定。

#### Scenario: 固定定位不改变层叠元数据
- **WHEN** 对同一含重叠父子、粘性祖先、滚动祖先与兄弟的视图只把部分节点改为 `Position::Fixed`、设置视口 inset、修改祖先滚动偏移或设置祖先与自身 `translate`，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态零偏移零平移基线逐项一致，仅最终几何、裁剪与可见性按固定定位隔离、滚动与平移规则变化

#### Scenario: 固定节点与正负 z-index 重叠
- **WHEN** 两个最终视觉矩形重叠的固定节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的固定节点按源顺序重叠，它们位于具有粘性位移与滚动偏移的祖先内
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点，显示和命中使用隔离祖先滚动与位移后的最终几何

#### Scenario: 混合轴溢出隔离不改变固定层叠顺序
- **WHEN** 祖先分别设置 `overflow_x: scroll; overflow_y: hidden` 与 `overflow_x: visible; overflow_y: auto` 并具有非零滚动偏移，其内固定节点与同值或不同值显式 `z-index` 的固定兄弟按源顺序重叠
- **THEN** 每个节点的 `z_index`、`stacking_context` 与 `stacking_order` 与零偏移基线一致，逐轴裁剪只通过最终可见性与裁剪几何影响命中，不参与层叠排序

### Requirement: 非有限 inset 与极端固定几何保持有限确定

系统 SHALL 把 `Inset::Px` 与 `Inset::Percent` 中的 `NaN` 和正负无穷归一化为数值零，同时为 `Position::Fixed` 保留该侧“已指定”的语义，使其仍参与两侧指定判断、自动拉伸与起始侧优先。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`。固定定位百分比换算、拉伸空间、margin、坐标、padding 内缩、逐轴裁剪区间扩展与求交、祖先任一轴滚动钳制、`overflow_clip_margin` 归一化与允许的相对、粘性视觉位移和 `translate` 累计 SHALL 使用 `f64` 中间精度并钳制到安全有限范围；负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到安全上限。所有最终坐标、偏移、矩形边界和裁剪矩形 SHALL 有限且负零归零，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；负坐标 SHALL 允许用于表达位于视口起点左上方或视口外的位置。零视口、极值 inset、极大或非有限裁剪边距、极大逐轴滚动偏移、极大粘性祖先位移、极端或非有限 `translate`、嵌套 `Clip` 与固定定位和重复布局 SHALL NOT 导致 panic、非有限矩形或非确定结果。

#### Scenario: 非有限 inset 作为已指定零参与求解

- **WHEN** 程序化样式给固定节点设置 `left: Inset::Px(f32::NAN)`、`right: Inset::Px(f32::INFINITY)`，或给 `top`/`bottom` 设置非有限值，同时宽高为自动
- **THEN** 两侧仍被视为已指定并进入自动拉伸路径，但对应 inset 贡献为零，布局不 panic，最终矩形有限且宽高非负

#### Scenario: 零视口与极端 inset、偏移保持有限

- **WHEN** 固定节点位于零或极小视口中，使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，并嵌套在具有极大相对偏移、滚动偏移、粘性视觉位移、`Clip` 以及负值、非有限或超范围裁剪边距的祖先内
- **THEN** 固定节点及其子树隔离祖先滚动、视觉位移、`Clip` 与裁剪边距，其余中间运算与自身裁剪边距被归一化或钳制到安全有限范围，最终坐标、边界与裁剪不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 复杂固定场景重复布局确定一致

- **WHEN** 对包含嵌套固定定位、粘性祖先、嵌套 `Clip`/`Scroll`/`Auto`、固定节点内粘性或滚动后代、固定节点内绝对定位、非有限 inset、非有限裁剪边距、祖先混合裁剪、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、裁剪、可见性、层叠顺序及显示结果逐项相同

#### Scenario: 非有限与极端固定 translate 归一化且重复布局一致

- **WHEN** 固定节点及其祖先程序化设置包含 `NaN`、正负无穷、`-0.0`、`f32::MAX` 与 `f32::MIN` 的 `Transform::Translate`，并位于含极端滚动、粘性与裁剪的路径中，连续执行两次布局
- **THEN** 非有限分量通过 `normalize_signed` 归零，有限极值钳制到 `±MAX_LAYOUT_EXTENT`，负零归零，公开 `translate` 与所有最终几何、裁剪保持有限且 `content_box` 不越出 `border_box`，两次结果逐项一致且无 panic

#### Scenario: 极端混合轴固定场景有限且可重复

- **WHEN** 固定节点设置 `overflow_x: clip; overflow_y: hidden` 与极端裁剪边距，内部包含极端相对与粘性后代，所在祖先同时具有 `Visible`/`Clip`/`Hidden`/`Scroll`/`Auto` 的不同轴组合、零视口与极大或非有限 x/y 滚动偏移，连续布局两次
- **THEN** 两轴扩展、求交与滚动均独立归一化并钳制，任一无正面积交集的轴产生确定空裁剪，两次节点、几何、裁剪、可见性与显示命令逐项一致且所有数值有限

### Requirement: 缺省兼容、双后端一致与架构红线

position 缺省、`Static`、`Relative`、`Absolute`、`Sticky` 场景、四边 inset 缺省或 `Auto`、零滚动偏移、零裁剪边距与零 `translate` 的现有布局 SHALL 保持既有几何、裁剪、可见性、显示列表、命中与 CPU/GPU 像素基线。含固定、粘性或两者与五变体溢出、`Clip`、非零裁剪边距、逐轴滚动和受限 `translate` 组合的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，两个后端 SHALL 在既有容差内产生一致结果，混合轴场景不得误裁 `Visible` 轴或非 `Clip` 轴。工作区 SHALL NOT 引入新 crate 或第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解释器、JIT 或 tracing GC。

#### Scenario: 缺省与既有定位基线不回归

- **WHEN** 分别运行 `320 x 200` 垂直切片缺省场景与原有相对定位、绝对定位、固定定位、粘性定位、隐藏裁剪、零偏移滚动、零裁剪边距、零 `translate` 和层叠场景
- **THEN** 节点几何、命令、裁剪、命中与像素结果与改动前基线一致，缺省节点不因新增 `Clip`、裁剪边距或 `translate` 规则改变归一化结果

#### Scenario: 固定定位场景 CPU/GPU 一致

- **WHEN** 运行包含固定视口拉伸、嵌套固定定位、固定子树自有 `Clip` 与滚动、祖先 `Clip` 与滚动隔离、固定节点内粘性或绝对后代、五变体混合轴裁剪、裁剪边距以及祖先与自身 `translate` 的集成场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的矩形、裁剪与像素结果

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

#### Scenario: 固定混合轴场景 CPU/GPU 一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染固定节点内部含 `Clip` 与裁剪边距、混合轴裁剪、嵌套固定重置、祖先 `Clip`/滚动隔离、嵌套 `translate` 累计与固定边界平移重置的同一显示列表
- **THEN** 两后端消费同一 `DisplayList` 并在既有容差内产生一致的矩形、逐轴裁剪交集与像素结果，零边距与零平移基线保持不变

### Requirement: 文档与蓝图记录固定定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节及成熟度/版本表、`docs/verification.md`，准确记录五变体 `Position`、五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow_clip_margin` 基础子集、固定定位始终使用目标视口包含块、固定节点及其固定子树隔离祖先相对/粘性视觉位移、逐轴滚动、继承 `translate` 与 `Clip`/`Hidden`/`Scroll`/`Auto` 裁剪及裁剪边距、进入固定节点同时重置两轴裁剪基准与继承 `translate` 但保留自身 `translate`、嵌套固定再次重置、固定子树内部支持正常流、相对、绝对、粘性、受限 `translate`、`Clip`、裁剪边距与自有逐轴滚动容器、版本 `1.13` 与实际通过的验证命令。文档 SHALL 明确逐轴溢出、`Clip`、基础裁剪边距与受限静态 `transform: translate(...)` 已实现，仍不包含滚动条、惯性/吸附、滚动事件、完整 CSS sticky 包含块条件和滚动驱动生命周期、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform 包含块或层叠上下文、自动对齐、完整 shrink-to-fit、`clip-path`、圆角精确裁剪、完整 CSS `overflow-clip-margin` 或 scroll coupling、grid 与增量布局；不得把本轮描述为完整 CSS 定位、transform 或滚动系统，也不得继续声称 `overflow: clip`、基础裁剪边距或基础静态 `translate` 尚未实现。

#### Scenario: 文档能力与真实证据一致

- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明固定节点及其子树对祖先偏移、滚动、继承 `translate`、`Clip`、裁剪边距与裁剪的隔离边界、固定自身 `translate` 的保留与嵌套重置、固定子树内部 `Clip` 扩展裁剪、各定位及滚动行为、固定裁剪双轴重置规则与版本 `1.13`，且所有测试数字和命令均来自实际运行结果

#### Scenario: 固定定位文档记录逐轴边界且无过期声明

- **WHEN** 核对语言、几何、架构、蓝图与验证文档中的固定定位和溢出能力声明
- **THEN** 文档明确固定节点自身 `overflow_x`/`overflow_y` 五变体按轴裁剪与滚动、`Clip` 与边距仅作用于内部非固定后代、嵌套固定重置两轴裁剪、祖先 `Clip` 与滚动不向固定子树传播、固定节点隔离祖先 `translate` 但保留自身 `translate`，版本为 `1.13`；仍列明滚动条、惯性/吸附、滚动事件、完整 CSS 溢出与定位耦合、完整 CSS transform 的非目标、`clip-path`、grid 与增量布局未实现，且不再把 `overflow: clip`、基础裁剪边距或基础静态 `translate` 列入未实现能力
