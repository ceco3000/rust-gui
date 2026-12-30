# layout-absolute-positioning Specification

## Purpose
定义绝对定位基础：公开 `Position::Absolute` 与编译期 `style!` 语法，以最近定位祖先的正常流内容盒或目标视口作为包含块，让绝对节点脱离父级正常流并按确定规则求解尺寸与 inset，同时保持源树关系、相对偏移与粘性视觉位移累计、固定隔离、最终视觉几何、裁剪、显示、命中与层叠规则一致。

## MODIFIED Requirements

### Requirement: Position::Absolute 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省 `None` 和 `Default + Clone + PartialEq`，`Style::apply_over` SHALL 继续对五个字段逐字段覆盖，不改变 `Inset`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Absolute
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky`，与全部五个变体比较并匹配
- **THEN** 五个变体均可复制、比较和按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，现有代码可无歧义地穷举或处理新增变体

#### Scenario: 显式 Absolute 覆盖而 None 保留旧值
- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `position: Some(Position::Absolute)` 与 `Some(Position::Sticky)`，且其余字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 分别覆盖为 `Absolute` 或 `Sticky`，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

### Requirement: style! 编译期接受 position: absolute

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `absolute`、`fixed` 与 `sticky` 分别直接展开为 `rgui_lang::Position::Absolute`、`rgui_lang::Position::Fixed` 与 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断。

#### Scenario: 展开绝对定位声明
- **WHEN** 在 `style!` 中声明 `position: absolute`，并依次把同一 `position` 声明为 `relative` 与 `absolute`
- **THEN** 宏成功展开为 `Some(Position::Absolute)`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 展开固定定位声明
- **WHEN** 在 `style!` 中声明 `position: fixed`，并依次把同一 `position` 声明为 `relative`、`absolute` 与 `fixed`
- **THEN** 宏成功展开为 `Some(Position::Fixed)`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 展开粘性定位声明
- **WHEN** 在 `style!` 中声明 `position: sticky`，并依次把同一 `position` 声明为 `relative`、`sticky` 与 `fixed`
- **THEN** 宏成功展开为对应的 `Some(Position::...)` 字面量，`sticky` 展开为 `Position::Sticky`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 未支持或畸形 position 编译失败
- **WHEN** `style!` 收到空 `position` 值、`position: ABSOLUTE`、`position: absolute extra`、`position: FIXED`、`position: STICKY`、`position: sticky extra`、`position: stickyx` 或未知关键字
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

### Requirement: 最近定位祖先或视口定义绝对定位包含块

对 `Position::Absolute` 节点，包含块 SHALL 取最近祖先中归一化 `position` 为 `Position::Relative`、`Position::Absolute`、`Position::Fixed` 或 `Position::Sticky` 的节点的正常流 `content_box`。相对祖先使用不含自身相对偏移的正常流 `content_box`；绝对祖先使用完成自身绝对定位求解后的 `content_box`，但不含祖先相对视觉偏移；固定祖先使用完成目标视口固定定位求解后的正常流 `content_box`，但不含祖先相对视觉偏移或固定节点之上祖先的相对偏移；粘性祖先使用未受粘性局部视觉位移改写的正常流 `content_box`，也不含其自身相对偏移或祖先视觉位移。`Position::Static` 或 position 缺省的祖先 SHALL NOT 建立包含块，选择 SHALL 继续向上查找。根节点或不存在定位祖先的节点 SHALL 使用目标视口作为包含块；静态根节点 SHALL NOT 仅因位于根位置而成为后代的包含块。固定节点自身作为 `Position::Fixed` 始终以目标视口为包含块，SHALL NOT 反过来使用其祖先包含块，也不因其自身是定位节点而改变这一规则。包含块选择 SHALL NOT 受祖先裁剪、可见性、是否位于视口内或 flex 行/列方向影响。包含块宽高 SHALL 先归一化为有限非负值；零尺寸包含块的百分比 inset 与百分比尺寸 SHALL 解析为零。

#### Scenario: 选择最近相对或绝对定位祖先
- **WHEN** 一个绝对节点位于静态中间容器内，其上方最近定位祖先分别为 `Relative` 与 `Absolute`，且祖先正常流内容盒均为 `(40, 30, 200, 100)`
- **THEN** 两类定位祖先都成为包含块，节点百分比 inset 与百分比尺寸参照该内容盒的 `200 x 100`，静态中间节点不改变参照

#### Scenario: 选择最近粘性祖先且包含块保持未移位
- **WHEN** 一个绝对节点位于静态中间容器内，其上方最近定位祖先是 `Position::Sticky` 且具有非零 inset 与可产生的粘性视觉位移，粘性祖先未移位正常流内容盒为 `(40, 30, 200, 100)`
- **THEN** 粘性祖先成为包含块，节点百分比 inset 与尺寸参照未移位的 `200 x 100` 内容盒求解；粘性视觉位移只在最终视觉阶段传播到绝对后代，不改变绝对定位求解输入

#### Scenario: 跳过静态祖先并回退到视口
- **WHEN** 根节点为静态且其下多层静态容器包含一个绝对节点，另一个场景中根节点自身为 `Absolute`，第三个场景根节点自身为 `Fixed`
- **THEN** 第一个绝对节点跳过全部静态祖先并以其目标视口为包含块，绝对根节点与固定根节点也以同一视口为包含块，静态根内容盒不成为后代包含块

#### Scenario: 隐藏祖先与零尺寸包含块仍保持确定参照
- **WHEN** 最近定位祖先设置 `overflow: hidden`、位于视口外或内容盒宽高为零，其后代绝对节点声明像素和百分比 inset
- **THEN** 祖先仍被选为包含块；像素 inset 保持原值，百分比 inset 与百分比尺寸按零解析，裁剪或可见性不改变包含块身份

#### Scenario: 固定祖先内容盒成为绝对后代包含块
- **WHEN** 固定祖先经视口求解后的内容盒为 `(20, 10, 200, 100)`，其内部绝对节点声明 `left: 25%; top: 50%; width: 50%`
- **THEN** 绝对节点以固定祖先内容盒为包含块，百分比 inset 与尺寸参照 `200 x 100` 求解；固定祖先自身仍以目标视口为包含块，不因祖先包含块改变固定位置

### Requirement: 绝对节点脱离父级正常流并保留源树关系

系统 SHALL 把 `Position::Absolute` 子节点从父级的正常流参与集合中排除：绝对子节点 SHALL NOT 参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、`gap` 计数、父容器自动尺寸或父级固有尺寸汇总。仅有绝对子节点的自动尺寸父容器 SHALL 只保留自身 padding 等正常流尺寸贡献。与此同时，每个绝对节点 SHALL 保留直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序和确定性的 `LayoutNodeId`；混合正常流与绝对子节点时，节点 IDs、父子关系与源路径 SHALL NOT 因绝对节点后置求解而漂移。绝对节点自身的子节点 SHALL 继续保留为直接后代。`Position::Sticky` SHALL 保持完整正常流参与，不适用本节的脱离正常流规则。

#### Scenario: 绝对兄弟不改变正常流分配
- **WHEN** 同一行或列 flex 容器分别包含两个正常流子节点和额外 `Position::Absolute` 子节点，并设置 `grow`、`shrink`、`order`、主轴与交叉轴尺寸及 gap
- **THEN** 正常流兄弟的位置、尺寸、换行、grow/shrink 结果与 gap 数量不变，父容器尺寸不变，绝对子节点的 `order` 不参与父级 flex 分配

#### Scenario: 仅有绝对子节点的自动父尺寸
- **WHEN** 自动尺寸父容器只包含一个或多个绝对子节点，并设置非零 padding
- **THEN** 父容器的候选固有尺寸不包含绝对子节点，只保留父节点 padding 等自身贡献，绝对子节点仍出现在父节点直接 children 中

#### Scenario: 源顺序、路径与节点身份确定
- **WHEN** 对按 `[正常流, 绝对定位, 正常流, 嵌套绝对定位]` 源顺序构造的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、children 顺序与 `source_path` 均与源视图一致，两次结果逐项相同，绝对节点不因脱离正常流而丢失树位置

### Requirement: 绝对定位尺寸按包含块约束求解

系统 SHALL 对横轴和纵轴独立求解绝对节点边框盒，`Inset::Auto` 与缺省 inset SHALL 视为未指定，`Some(Inset::Px(..))` 与 `Some(Inset::Percent(..))` SHALL 视为已指定；百分比 inset、尺寸和 `min/max` 参照包含块对应轴尺寸。两侧都指定且尺寸为自动时，尺寸 SHALL 为先按 `max(0, cb_size - start_inset - end_inset - 2 * margin)` 求拉伸候选，再应用解析后的 `min/max`，该结果直接作为边框盒尺寸且不叠加 padding。两侧都指定且尺寸明确时 SHALL 使用明确尺寸而不拉伸；其余情况 SHALL 沿用既有 `resolve_border_size` 语义，按显式或固有自动尺寸、`box-sizing` 与 `min/max` 求解。根节点为 `Position::Absolute` 时 SHALL 以目标视口为包含块，其未拉伸自动尺寸使用自身固有尺寸而非默认填满视口。粘性祖先的局部视觉位移或相对偏移 SHALL NOT 改变包含块尺寸或绝对定位尺寸求解输入。

#### Scenario: 两侧锚定与自动尺寸拉伸
- **WHEN** 包含块为 `(10, 20, 200, 100)`，一个绝对节点设置 `left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px` 且宽高为自动
- **THEN** 节点边框盒宽为 `160`、高为 `70`，位置为 `(30, 30)`，自动拉伸结果不受 padding 二次加宽

#### Scenario: min/max、box-sizing 与零尺寸包含块
- **WHEN** 拉伸结果被 `min-width`/`max-height` 限制，或明确尺寸使用 `ContentBox`，以及包含块尺寸为零但四边已指定
- **THEN** `min/max` 与 `ContentBox` 按既有盒模型规则约束最终边框盒，零尺寸包含块仍执行两侧已指定与尺寸求解判断，所有百分比贡献为零，宽高保持非负

### Requirement: 绝对定位原点按锚定侧与 margin 求解

系统 SHALL 按包含块区间、已指定侧和归一化后的非负 margin 求解绝对节点起点：起始侧已指定时（包括两侧均指定但尺寸明确的过约束情形）SHALL 使用 `cb_start + start_inset + margin`；仅终点侧指定时 SHALL 使用 `cb_start + cb_size - end_inset - margin - border_size`；两侧都未指定时 SHALL 使用 `cb_start + margin`。横轴起始/终点侧为 `left`/`right`，纵轴起始/终点侧为 `top`/`bottom`。最终 `border_box` 宽高 SHALL 非负，`content_box` SHALL 由 `border_box` 按 padding 内缩钳制得到。粘性视觉位移与祖先视觉位移 SHALL NOT 参与绝对定位原点或 margin 求解，只在最终视觉阶段累计。

#### Scenario: 明确尺寸时起始侧优先
- **WHEN** 同一包含块内的绝对节点设置 `left: 12px; right: 30px; top: 8px; bottom: 20px; width: 50px; height: 30px`
- **THEN** 节点位置由 `left` 和 `top` 决定，边框盒为 `(22, 28, 50, 30)`，而不是由 `right` 或 `bottom` 反推

#### Scenario: 单侧锚定、无侧默认与 Auto 回退
- **WHEN** 包含块为 `(10, 20, 200, 100)` 且 `margin: 4px`，分别测试仅有 `right: 20px` 与 `bottom: 10px`、四边均未指定、以及 `left: auto; right: 20px; top: auto; bottom: 10px` 的固定尺寸控件
- **THEN** 仅终点侧锚定时使用包含块终点边减去 inset、margin 与尺寸，四边未指定时落在 `(14, 24)`，`Auto` 均视为未指定并回退到同轴另一有效侧

### Requirement: 绝对节点后代布局与相对偏移累计分离

`NormalizedStyle::relative_offset` SHALL 只在 `Position::Relative` 时解析；`Position::Static`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky` 的 `relative_offset` SHALL 恒为 `(0, 0)`。绝对节点自身的位置与尺寸 SHALL 只由绝对定位求解表达，固定节点自身的位置与尺寸 SHALL 只由目标视口求解表达，粘性节点自身 SHALL 保持正常流几何并只获得最终视觉粘性位移，均不得通过 `relative_offset` 重复计入。绝对节点的正常流子节点 SHALL 基于该绝对节点解析后的正常流 `content_box` 排布，百分比尺寸、百分比 gap 与相对定位百分比 inset 均参照该内容盒。若绝对、固定或粘性节点自身是定位节点，其解析后的未移位正常流 `content_box` SHALL 成为后代绝对节点的包含块。相对祖先的本地偏移 SHALL NOT 改写任何后代的正常流或绝对定位求解参照，只在最终视觉几何累计阶段应用一次；该累计 SHALL 同时平移正常流后代与绝对定位后代，并传播适用祖先的粘性视觉位移，但固定节点及其固定子树 SHALL 隔离固定节点之上的祖先相对偏移与粘性视觉位移。固定子树内部的正常流、相对、绝对与粘性后代 SHALL 继续按内部规则求解并累计内部相对与粘性视觉位移。

#### Scenario: 绝对节点 local offset 恒为零
- **WHEN** 一个 `Position::Absolute` 节点声明非零 `left`/`top`/`right`/`bottom` inset 并完成布局
- **THEN** 其公开 `position` 为 `Absolute`，`relative_offset` 为 `(0, 0)`，最终位置仅由绝对定位求解与祖先相对及粘性视觉累计产生

#### Scenario: 固定节点 local offset 恒为零且祖先偏移隔离
- **WHEN** 一个 `Position::Fixed` 节点位于具有非零相对偏移与粘性视觉位移的祖先内，声明非零 inset 并完成布局
- **THEN** 其公开 `position` 为 `Fixed`，`relative_offset` 为 `(0, 0)`，最终位置仅由视口求解产生，不累计祖先相对偏移或粘性视觉位移

#### Scenario: 绝对节点后代使用其解析后内容盒
- **WHEN** 一个绝对节点求解后内容盒为 `200 x 100`，其正常流子节点声明 `width: 50%; left: 25%; top: 10%`，并设置包含该内容盒参照的百分比 gap
- **THEN** 后代百分比尺寸、间距和相对 inset 均按 `200 x 100` 解析，正常流子节点从绝对节点内容盒起点排布

#### Scenario: 固定节点后代使用其解析后内容盒
- **WHEN** 一个固定节点求解后内容盒为 `200 x 100`，其正常流子节点声明 `width: 50%; left: 25%; top: 10%`，并设置包含该内容盒参照的百分比 gap
- **THEN** 后代百分比尺寸、间距和相对 inset 均按 `200 x 100` 解析，正常流子节点从固定节点内容盒起点排布

#### Scenario: 嵌套绝对定位与相对祖先偏移只累计一次
- **WHEN** 相对定位祖先具有偏移 `(12, 8)`，其中绝对定位容器内再嵌套一个绝对定位子节点，且两者都设置定位边；另有一个固定节点位于该相对祖先内，固定节点内再包含绝对后代
- **THEN** 内层绝对节点以绝对容器的解析后内容盒作为最近定位祖先包含块；祖先偏移仅通过最终视觉累计同时平移外层与内层各一次；固定节点及其固定子树不累计该相对祖先偏移，但其内部绝对后代仍以固定节点内容盒为包含块

#### Scenario: 粘性祖先绝对后代随动但包含块不位移
- **WHEN** 粘性祖先具有非零 inset 并在视口与父内容盒约束下产生 `(0, 24)` 视觉位移，其正常流内容盒为 `(40, 30, 200, 100)`，内部绝对后代按该内容盒求解，另有位于固定节点内的绝对后代位于同一粘性子树内
- **THEN** 粘性祖先内部的绝对后代先以未移位 `content_box` 完成绝对求解，再在最终视觉阶段随粘性祖先累计 `(0, 24)`；固定节点及其固定子树不累计该粘性视觉位移，但固定节点内部的绝对后代仍以固定节点内容盒为包含块

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中

系统 SHALL 以“正常流、绝对、固定或粘性定位求解后的边框盒 + 允许累计的 `relative_offset` 与祖先粘性视觉位移”生成最终 `border_box`，并据此生成最终 `content_box`、`clip_rect` 与 `visible`。目标视口 SHALL 保持固定；每个节点的 `clip_rect` SHALL 为目标视口与有效裁剪链上全部 `Overflow::Hidden` 祖先最终视觉 `border_box` 的正面积交集，但遇到 `Position::Fixed` 节点时裁剪初始基准重置为目标视口，固定节点之上的祖先隐藏裁剪不再作用于该固定节点及其固定子树；固定节点自身 `overflow: hidden` 仍裁剪其正常流、相对、绝对与粘性后代，但不裁剪后续固定定位后代；粘性节点不重置有效裁剪基准，并继续受祖先隐藏裁剪约束。绝对节点最终 `border_box` 完全位于视口或有效裁剪区之外时 SHALL 保留完整最终几何与树关系但 `visible = false`。`LayoutTree::display_list` 与 `hit_test` SHALL 只消费最终几何、裁剪、可见性与 `stacking_order`，不得重新解析或再次应用绝对、固定、粘性位置与相对偏移。

#### Scenario: 隐藏祖先裁剪绝对后代
- **WHEN** 一个可见的 `overflow: hidden` 容器拥有绝对定位子节点，其中一子节点部分越出容器最终边框盒，另一子节点完全越出
- **THEN** 部分越界后代的 `clip_rect` 被限制为容器最终边框盒与继承裁剪的有效交集且保持可见，完全越界后代保留几何但 `visible = false`，两者显示与命中均不得越过裁剪

#### Scenario: 固定节点逃逸隐藏祖先裁剪
- **WHEN** 一个可见的 `overflow: hidden` 容器同时拥有绝对定位子节点与固定定位子节点，其中固定子节点位于容器边框盒之外但位于视口内
- **THEN** 绝对后代仍被限制为容器最终边框盒与继承裁剪的有效交集，越界后不可见且不命中；固定子节点及其固定子树以目标视口为裁剪基准，不被该隐藏容器裁剪并可按视口可见性绘制与命中

#### Scenario: 绝对节点移出与移回视口
- **WHEN** 相同绝对节点先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无隐藏裁剪
- **THEN** 移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 固定节点移出与移回视口
- **WHEN** 相同固定节点先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无隐藏固定祖先
- **THEN** 移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 粘性视觉位移更新最终显示与命中几何
- **WHEN** 粘性节点及其绝对后代在最终视觉阶段产生粘性位移，路径上存在隐藏祖先，且固定子树内另有绝对后代
- **THEN** 粘性节点及其绝对后代的最终边框盒和裁剪交集按允许累计的粘性视觉位移更新，显示命令与命中共享该最终几何；固定子树内的绝对后代隔离固定节点之上的粘性视觉位移

#### Scenario: 显示列表与命中共享最终几何
- **WHEN** 对包含绝对定位、固定定位、相对偏移、粘性视觉位移、隐藏裁剪与重叠节点的同一布局树调用 `display_list` 和 `hit_test`
- **THEN** 每个可见节点的绘制矩形等于其最终 `border_box`、命令裁剪等于最终 `clip_rect`，命中仅检查可见节点并按最终 `stacking_order` 降序返回最上层节点

### Requirement: 绝对定位独立组合 z-index 层叠规则

`position: absolute`、`position: fixed` 与 `position: sticky` SHALL NOT 自动创建层叠上下文，也不得改变节点的 `z_index`、`stacking_context` 或按既有规则计算的 `stacking_order`。根节点 SHALL 继续始终创建层叠上下文，非根节点 SHALL 仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组、同值源先序和子上下文原子规则 SHALL 保持不变。绝对、固定或粘性定位与 `z-index` 组合时，绘制顺序与命中优先级 SHALL 由最终 `stacking_order` 决定，而绘制矩形、裁剪、粘性求解与命中范围 SHALL 由最终视觉几何及各自定位规则决定。

#### Scenario: 绝对定位不改变层叠元数据
- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Absolute` 并设置 inset，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态定位基线逐项一致，仅几何、裁剪与可见性按绝对定位规则变化

#### Scenario: 绝对节点与正负 z-index 重叠
- **WHEN** 两个最终视觉矩形重叠的绝对节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的绝对节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点

#### Scenario: 固定定位不改变层叠元数据
- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Fixed` 并设置视口 inset，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态定位基线逐项一致，仅几何、裁剪与可见性按固定定位规则变化

#### Scenario: 固定节点与正负 z-index 重叠
- **WHEN** 两个最终视觉矩形重叠的固定节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的固定节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点

#### Scenario: 粘性定位不改变层叠元数据且可与 z-index 组合
- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Sticky` 并设置 inset，分别测试不修改 `z-index` 以及为粘性节点设置 `-1`、`0`、`1`
- **THEN** 无显式整数时粘性节点与非粘性基线保持相同 `z_index`、`stacking_context` 与 `stacking_order`；显式整数仅按既有上下文规则参与排序，不改变粘性位移求解或裁剪，显示与命中使用最终 `stacking_order` 与最终视觉几何

### Requirement: 非有限 inset 与极端绝对几何保持有限确定

系统 SHALL 把 `Inset::Px` 与 `Inset::Percent` 中的 `NaN` 和正负无穷归一化为数值零，同时为 `Position::Absolute`、`Position::Fixed` 与 `Position::Sticky` 保留该侧“已指定”的语义，使其仍参与两侧指定判断、自动拉伸、起始侧优先或粘性合法区间判断。百分比换算、拉伸空间、margin、坐标、padding 内缩、裁剪交集、绝对与相对视觉累计及粘性视觉位移累计 SHALL 使用 `f64` 中间精度并钳制到安全有限范围。所有最终坐标、偏移、矩形边界和裁剪矩形 SHALL 有限，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；负坐标 SHALL 允许用于表达位于包含块起点或视口起点左上方或视口外的位置。极值、零尺寸包含块、零视口、父内容盒小于粘性节点与重复布局 SHALL NOT 导致 panic、非有限矩形或非确定结果。

#### Scenario: 非有限 inset 作为已指定零参与求解
- **WHEN** 程序化样式给绝对、固定或粘性节点设置 `left: Inset::Px(f32::NAN)`、`right: Inset::Px(f32::INFINITY)`，或给 `top`/`bottom` 设置非有限值，同时宽高为自动
- **THEN** 两侧仍被视为已指定；绝对或固定节点进入自动拉伸路径，粘性节点保留已指定语义并参与合法位移区间判断，但对应 inset 贡献为零，布局不 panic，最终矩形有限且宽高非负

#### Scenario: 极端 inset、百分比与祖先累计保持有限
- **WHEN** 绝对节点使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，并位于具有极大相对偏移或粘性视觉位移的祖先内
- **THEN** 所有中间运算与最终累计被钳制到安全有限范围，最终坐标与边界不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 零视口与固定极端几何保持有限
- **WHEN** 固定节点位于零尺寸视口中并使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 min/max，同时位于具有极大相对偏移或粘性视觉位移的祖先内
- **THEN** 所有百分比贡献为零，所有中间运算与最终累计被钳制到安全有限范围，最终坐标与边界不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 复杂绝对场景重复布局确定一致
- **WHEN** 对包含嵌套绝对定位、粘性祖先、非有限 inset、隐藏祖先、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、裁剪、可见性、层叠顺序及显示结果逐项相同

#### Scenario: 复杂固定场景重复布局确定一致
- **WHEN** 对包含嵌套绝对定位、嵌套固定定位、粘性视觉位移、非有限 inset、隐藏祖先、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、裁剪、可见性、层叠顺序及显示结果逐项相同

### Requirement: 缺省兼容、双后端一致与架构红线

position 缺省、`Static`、既有 `Relative` 场景以及四边 inset 缺省或 `Auto` 的现有布局 SHALL 保持既有几何、裁剪、可见性、显示列表、命中与 CPU/GPU 像素基线。含绝对、固定或粘性定位的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，两个后端 SHALL 在既有容差内产生一致结果。工作区 SHALL NOT 引入新 crate 或第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解释器、JIT 或 tracing GC。

#### Scenario: 缺省与相对定位基线不回归
- **WHEN** 分别运行 `320 x 200` 垂直切片缺省场景与原有正负相对偏移、祖先累计、隐藏裁剪和层叠场景
- **THEN** 节点几何、命令、裁剪、命中与像素结果与改动前基线一致，缺省节点不因新增 `Position::Absolute` 或 `Position::Sticky` 改变归一化结果

#### Scenario: 绝对定位场景 CPU/GPU 一致
- **WHEN** 运行包含绝对定位拉伸、单侧锚定、嵌套绝对节点、粘性祖先包含块、相对祖先累计与隐藏裁剪的集成场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的矩形、裁剪与像素结果

#### Scenario: 依赖与安全红线保持
- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 文档与蓝图记录绝对定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.4 节及成熟度/版本表、`docs/verification.md`，准确记录 `position: static|relative|absolute|fixed|sticky` 子集、最近定位祖先（含固定与粘性节点）包含块规则、粘性祖先始终提供未移位正常流 `content_box`、简化 inset 求解、脱离或参与正常流的定位差异、后代排布与最终视觉真值关系、固定节点隔离祖先相对与粘性视觉位移、版本 `1.9` 和实际验证命令。文档 SHALL 明确固定定位已实现目标视口包含块基础、粘性定位已建立静态最终视觉位移基础，仍不包含滚动偏移、滚动容器、完整 CSS sticky 包含块条件和滚动驱动生命周期、完整 CSS 固定定位包含块选择（如 `transform`、`filter`、`contain` 或滚动容器）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、`transform`/`translate`、滚动、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由与焦点系统；不得把本轮描述为完整 CSS 定位系统。

#### Scenario: 文档能力与非目标一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明相对定位、绝对定位、固定定位与粘性定位各自职责、当前简化包含块和求解边界，包含固定定位目标视口包含块与裁剪隔离、粘性祖先未移位包含块与最终视觉传播说明，不包含已实现完整 CSS sticky、滚动或 transform 的错误声明

#### Scenario: 验证证据来自实际结果
- **WHEN** 核对蓝图和验证记录中的命令、测试数量、后端一致性与版本 `1.9` 声明
- **THEN** 每项数字与结论均来自实际执行的验证命令和产物，失败或未运行项被如实标明且不得写成通过
