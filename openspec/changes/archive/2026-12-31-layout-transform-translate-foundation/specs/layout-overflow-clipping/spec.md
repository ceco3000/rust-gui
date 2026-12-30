# layout-overflow-clipping Specification

## Purpose
定义静态溢出裁剪基础：公开 `Overflow` 类型与 `Style.overflow` 级联，扩展 `style!` 静态语法，明确 `overflow: hidden` 只裁剪后代、裁剪盒采用边框盒近似、嵌套隐藏祖先逐层求交、空裁剪归一化、被裁节点保留布局但不可见不可命中，以及绘制与命中共享有效裁剪几何。

## MODIFIED Requirements

### Requirement: Overflow 类型与 Style 字段公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 并由根模块重导出，`Overflow` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保留 `overflow: Option<Overflow>`，并公开 `overflow_x: Option<Overflow>`、`overflow_y: Option<Overflow>` 与 `overflow_clip_margin: Option<f32>`，缺省均为 `None`。单条 `Style` 每轴 SHALL 按轴字段优先于 `overflow` 简写、简写优先于 `Visible` 解析。`Style::apply_over` SHALL 按规则顺序合并溢出，后规则轴字段只覆盖对应轴，后规则简写覆盖两轴并重置较早轴值，同条规则内轴字段优先。`overflow_clip_margin` SHALL 独立执行 `other.overflow_clip_margin.or(self.overflow_clip_margin)`，`overflow`、`overflow-x` 与 `overflow-y` 均不得重置或改写该字段。

#### Scenario: 五变体与裁剪边距默认值

- **WHEN** 调用方从 `rgui_lang` 根模块构造并匹配 `Visible`、`Clip`、`Hidden`、`Scroll` 与 `Auto`，并查询 `Style::default()`
- **THEN** 五个变体可复制、比较与匹配，`Style::default()` 的所有溢出与裁剪边距字段均为 `None`

#### Scenario: 裁剪边距独立级联

- **WHEN** 基础样式设置 `overflow_clip_margin: Some(12.0)` 与 `overflow: Some(Overflow::Hidden)`，后规则只声明 `overflow: Some(Overflow::Visible)` 与 `overflow_x: Some(Overflow::Clip)`，另一规则只设置 `overflow_clip_margin: Some(4.0)`
- **THEN** 溢出简写与轴字段只更新对应溢出结果，第一次合并后裁剪边距仍为 `12.0`，第二次合并后边距覆盖为 `4.0` 且溢出模式保持不变

#### Scenario: 从根模块构造与匹配 Overflow

- **WHEN** 调用方从 crate 根构造并匹配五变体 `Overflow` 与 `Style`
- **THEN** 所有变体均支持 `Debug`、`Clone`、`Copy`、`PartialEq`、`Eq`，缺省溢出与边距为 `None`

#### Scenario: 显式溢出值覆盖而 None 保留旧值

- **WHEN** 对已有溢出字段的 `Style` 应用新的部分声明
- **THEN** `Some` 覆盖旧值，`None` 保留原有轴字段与简写

#### Scenario: 同位轴字段与简写解析顺序

- **WHEN** 同一条样式同时声明 `overflow` 简写与逐轴字段
- **THEN** 每个轴以逐轴字段优先于简写，未声明的轴回退到简写或 `Visible`

#### Scenario: 后规则简写重置早期轴值

- **WHEN** 较早规则只声明轴字段，较晚规则声明溢出简写
- **THEN** 较晚简写覆盖并重置两轴，较早轴值不再保留

### Requirement: style! 编译期接受 overflow 可见与隐藏关键字

`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`，并直接展开为公开 `Style` 字段与 `Some(Overflow::...)` 字面量。`overflow-clip-margin` SHALL 仅接受无符号有限非负像素值，即至少一个 ASCII 数字、至多一个小数点、可选小写 `px` 后缀，裸数字按像素解释，并展开为 `Some(f32)`。同一规则内溢出声明 SHALL 按源码顺序折叠，重复边距声明 SHALL 保留最后一次，且不得引入运行期解析。空值、大小写错误、额外 token、未知关键字、前导符号、负号、百分比、指数、非有限值、box 关键字与畸形输入 SHALL 编译失败，并给出对应属性语境诊断。

#### Scenario: 展开 Clip 与裁剪边距

- **WHEN** 在 `style!` 中声明 `overflow: clip`、`overflow-x: clip`、`overflow-y: clip`、`overflow-clip-margin: 0`、`overflow-clip-margin: 4` 与 `overflow-clip-margin: 12.5px`
- **THEN** 宏展开为对应的 `Some(Overflow::Clip)` 与 `Some(0.0)`、`Some(4.0)`、`Some(12.5)`，不生成运行期解析逻辑

#### Scenario: 拒绝非法 Clip 与裁剪边距

- **WHEN** `style!` 收到 `overflow: Clip`、`overflow-x: CLIP`、`overflow-y: clip extra`、空边距值、`-1px`、`+4px`、`10%`、`1e2px`、`NaN`、`infinite`、`4PX`、`content-box`、`padding-box`、`10 px`、`1.2.3px` 或附带额外 token 的声明
- **THEN** 编译失败并给出对应属性语境错误，不生成可执行样式规则

#### Scenario: 展开合法 overflow 声明

- **WHEN** `style!` 声明合法的五变体溢出与逐轴属性
- **THEN** 宏直接展开为公开 `Style` 字段与 `Some(Overflow::...)`，不引入运行期解析

#### Scenario: 非法 overflow 声明编译失败

- **WHEN** `style!` 收到未知关键字、错误大小写、空值与畸形溢出声明
- **THEN** 编译失败并报告对应溢出属性错误

#### Scenario: 同规则逐轴声明按源码顺序折叠

- **WHEN** 同一 `style!` 规则依次声明简写与逐轴属性
- **THEN** 按源码顺序折叠，轴字段覆盖同轴简写且不被较早声明反向覆盖

### Requirement: overflow hidden 只裁剪后代而不裁剪自身

逐轴解析后，`Clip`、`Hidden`、`Scroll` 与 `Auto` SHALL 只在其对应非 `Visible` 轴裁剪非固定后代，SHALL NOT 裁剪节点自身。`Clip` 与 `Hidden` 该轴不施加滚动偏移，最大滚动范围为 `0`，其中仅 `Clip` 建立静态裁剪身份而 `Hidden` 不参与滚动交互。`Scroll` 与 `Auto` 可施加有限、已钳制的最终视觉滚动偏移并按包含祖先与自身 `translate` 的最终边框盒裁剪。`overflow_clip_margin` SHALL 只对解析后为 `Clip` 的轴生效，`Visible`、`Hidden`、`Scroll` 与 `Auto` 轴不得因该字段扩展裁剪区。祖先与自身 `translate` SHALL NOT 改变布局几何、溢出模式、滚动范围、滚动偏移或父子关系。

#### Scenario: Clip 裁剪后代而不裁剪自身

- **WHEN** 一个可见节点设置 `overflow: clip` 或 `overflow_x: clip`，其最终边框盒位于继承裁剪区内而正常流、相对、绝对与粘性后代跨越容器边界
- **THEN** 容器自身保持按继承裁剪区可见，非固定后代仅在对应 `Clip` 轴被限制，未设 `Clip` 的轴不被误裁，节点的正常流几何与父子关系保持不变

#### Scenario: 边距只扩展 Clip 轴

- **WHEN** 祖先设置 `overflow_x: clip`、`overflow_y: hidden` 与 `overflow_clip_margin: 8.0`，其最终边框盒为 `(10, 20, 100, 50)`，后代分别从扩展区内外穿过
- **THEN** x 轴有效区间扩展为 `[2, 118]`，y 轴仍为 `[20, 70]`，仅 Clip 轴应用边距，扩展区外的后代不可见

#### Scenario: 隐藏容器自身仍绘制并可命中

- **WHEN** 可见容器设置非 `Visible` 轴裁剪且其后代越界
- **THEN** 容器自身使用继承裁剪区绘制并可命中，不被自身溢出裁剪

#### Scenario: 超出隐藏容器的后代被裁剪但保留完整几何

- **WHEN** 非固定后代部分越过祖先裁剪边界
- **THEN** 后代完整几何和树关系保留，仅可见部分绘制且可命中

#### Scenario: 完全超出隐藏容器的后代不可见且不可命中

- **WHEN** 非固定后代完全位于祖先有效裁剪区外
- **THEN** 后代 `visible = false`，不生成绘制命令且 `hit_test` 不返回该节点

#### Scenario: 固定节点逃逸祖先隐藏裁剪

- **WHEN** 裁剪祖先包含固定节点且固定节点位于祖先裁剪区外但位于视口内
- **THEN** 固定节点重置裁剪基准并逃逸祖先裁剪

#### Scenario: 隐藏固定容器裁剪正常与绝对后代但不裁剪后续固定后代

- **WHEN** 固定容器自身设置非 `Visible` 轴裁剪，内部包含越界非固定后代与嵌套固定后代
- **THEN** 固定容器裁剪非固定后代，嵌套固定后代再次逃逸并把基准重置为目标视口

#### Scenario: 滚动容器裁剪平移后的后代但不裁剪自身

- **WHEN** `Scroll`/`Auto` 容器按轴滚动并裁剪后代
- **THEN** 容器自身不被裁剪，后代最终视觉几何包含滚动位移并受容器最终边框盒约束

#### Scenario: 单轴隐藏不误裁另一轴

- **WHEN** 祖先仅 x 轴设置非 `Visible`，y 轴为 `Visible`
- **THEN** 仅 x 轴裁剪后代，y 轴保留视口与继承区间

#### Scenario: translate 后的最终边框盒驱动裁剪且不改变布局

- **WHEN** 设置 `Clip`、`Hidden`、`Scroll` 或 `Auto` 的容器及其非固定后代分别设置祖先与自身 `translate`，使后代在原边框盒外但在平移后边框盒及其 `Clip` 扩展区间内，再移出该区间
- **THEN** 裁剪基准使用按祖先滚动、相对、粘性、祖先与自身 `translate` 顺序得到的最终视觉边框盒；后代完整布局几何、滚动范围与偏移保持原值，只有最终几何、有效裁剪、可见性、显示与命中随平移变化

### Requirement: 嵌套隐藏祖先的有效裁剪区逐层求交

嵌套裁剪祖先 SHALL 各自先按轴解析 `Clip`、`Hidden`、`Scroll`、`Auto` 与 `Visible`。祖先最终视觉 `border_box` SHALL 已按祖先滚动、相对、粘性及祖先与自身 `translate` 的固定顺序获得；对 `Clip` 轴，系统 SHALL 以该最终边框盒的该轴区间向起点与远端各扩展归一化 `overflow_clip_margin`，再以 `f64` 中间精度与当前继承区间求交。对其他非 `Visible` 轴，系统 SHALL 使用祖先最终边框盒原区间求交且不扩展边距。`Visible` 轴保持当前继承区间。任一轴无正面积时，最终交集 SHALL 归一化为确定空矩形且节点 `visible = false`。

#### Scenario: 嵌套 Clip 扩展后逐轴求交

- **WHEN** 外层 `Clip` 祖先边框盒为 `(0, 0, 100, 100)` 且边距为 `10.0`，内层 `Clip` 祖先边框盒为 `(80, 0, 100, 100)` 且边距为 `5.0`，目标视口为 `(0, 0, 320, 200)`
- **THEN** 外层 x 区间扩展为 `[-10, 110]`，内层 x 区间扩展为 `[75, 185]`，逐层求交后后代 x 有效区间为 `[75, 110]`，y 区间为 `[-10, 110]` 与视口求交后的 `[0, 110]`

#### Scenario: 扩展区间与继承区间无正面积交集

- **WHEN** 多个 `Clip`、`Hidden`、`Scroll` 与 `Auto` 祖先的边框盒或目标视口使某轴扩展后仍仅在边界接触或完全分离
- **THEN** `clip_rect` 为确定的有限零宽高矩形，节点 `visible = false`，不生成绘制命令且不可命中

#### Scenario: 多层隐藏容器与视口共同裁剪

- **WHEN** 非固定后代路径同时经过多个裁剪祖先与目标视口
- **THEN** 有效裁剪为所有适用区间按轴逐层求交，`Clip` 轴先应用各自边距

#### Scenario: 无正面积交集产生确定空裁剪矩形

- **WHEN** 任一祖先或视口与继承裁剪在某轴零面积或不相交
- **THEN** `clip_rect` 归一化为有限空矩形且节点不可见

#### Scenario: 隐藏容器越出视口时仍与视口求交

- **WHEN** 裁剪容器自身部分或完全越出视口
- **THEN** 其后代有效裁剪仍与目标视口求交，不能绘制到视口外

#### Scenario: 固定节点重置多层祖先裁剪基准

- **WHEN** 固定节点位于多层 `Clip`、`Hidden`、`Scroll` 或 `Auto` 祖先内部
- **THEN** 固定节点同时重置两轴裁剪基准为目标视口并隔离全部祖先裁剪与边距

#### Scenario: 固定子树内部隐藏祖先继续逐层求交

- **WHEN** 固定子树内部再次出现裁剪祖先
- **THEN** 该子树从目标视口开始，内部裁剪祖先继续按轴逐层求交与扩展 `Clip` 边距

#### Scenario: 粘性节点持续受祖先隐藏裁剪且不重置基准

- **WHEN** 粘性节点在裁剪祖先内部产生视觉位移
- **THEN** 粘性节点仍受祖先裁剪与 `Clip` 边距约束，不重置裁剪基准

#### Scenario: 滚动后裁剪与固定逃逸

- **WHEN** 裁剪滚动祖先包含滚动后后代和固定节点
- **THEN** 非固定后代使用滚动后最终几何受裁剪，固定节点逃逸祖先滚动与裁剪

#### Scenario: 不同裁剪祖先分别约束两个轴

- **WHEN** 一个祖先仅约束 x 轴，另一个祖先仅约束 y 轴
- **THEN** 两轴分别计算交集并合成为单一 `clip_rect`

#### Scenario: 单轴空交集归一化不影响另一轴记录

- **WHEN** 某轴交集为空而另一轴仍有正面积区间
- **THEN** 最终 `clip_rect` 为空且 `visible = false`，另一轴区间计算仍保持有限确定

#### Scenario: 嵌套 translate 后各层最终边框裁剪逐轴求交

- **WHEN** 外层与内层裁剪容器分别具有非零祖先或自身 `translate`、不同逐轴溢出模式与裁剪边距，后代再叠加自身 `translate` 并跨越两层最终边界
- **THEN** 每层只按包含自身 `translate` 的最终视觉边框盒在对应裁剪轴求交，`Clip` 轴扩展、其他非 `Visible` 轴不扩展，结果与直接以这些最终边框盒计算的交集一致；任一轴无正面积时产生确定空 `clip_rect` 且 `visible = false`

### Requirement: 隐藏裁剪盒采用边框盒近似且不改变布局

`Clip`、`Hidden`、`Scroll` 与 `Auto` 的裁剪盒 SHALL 以祖先包含自身 `translate` 的最终视觉 `border_box` 为基准，`overflow_clip_margin` SHALL 仅扩展有效 `Clip` 轴的该基准区间，不改变边框盒、内容盒、正常流尺寸、兄弟分配、滚动范围、滚动偏移或父子关系。被祖先裁剪的节点 SHALL 保留完整最终布局几何，只有有效 `clip_rect` 与可见性反映裁剪结果。固定节点及其固定子树 SHALL 在固定边界重置两轴裁剪基准为目标视口，隔离固定节点之上的 `Clip`、裁剪边距、其他裁剪、滚动与继承 `translate`，保留固定自身 `translate`，并在内部继续应用自身 `Clip` 与边距；嵌套固定后代再次重置。

#### Scenario: 裁剪与边距不改变布局

- **WHEN** 正常流容器设置 `overflow: clip` 与正裁剪边距，其子节点部分或完全位于边框盒外但仍位于目标视口内
- **THEN** 子节点宽度、高度、正常流位置、最终边框与内容盒及来源关系保持不变，兄弟与父容器布局不受影响，仅有效裁剪区与可见性变化

#### Scenario: 固定子树逃逸祖先 Clip 与边距

- **WHEN** 具有 `Clip`、裁剪边距与不同轴溢出模式的祖先包含一个固定节点，固定节点位于祖先裁剪区外但在目标视口内，固定节点内部另含越界非固定后代
- **THEN** 固定节点及其固定子树不继承固定节点之上的 `Clip` 或裁剪边距，重新以目标视口裁剪，固定节点自身的 `Clip` 与边距仍作用于其内部非固定后代

#### Scenario: padding 与 border_width 不缩小隐藏裁剪盒

- **WHEN** 容器设置 padding、border 宽度和非 `Visible` 溢出
- **THEN** 裁剪基准仍为最终视觉边框盒，内容盒不替代裁剪盒

#### Scenario: 仅改变 overflow 不改变布局几何与层叠

- **WHEN** 同一视图仅将溢出改为 `Clip`、`Hidden`、`Scroll`、`Auto` 或 `Visible`
- **THEN** 正常流几何、父子关系、节点标识与层叠元数据保持不变

#### Scenario: 无滚动范围或非滚动模式不产生偏移

- **WHEN** 容器内容未溢出或该轴为 `Visible`、`Clip`、`Hidden`
- **THEN** 最大滚动范围为零且不产生滚动偏移

#### Scenario: 混合轴只改变对应轴裁剪

- **WHEN** 容器一个轴设置为裁剪或滚动，另一轴为 `Visible`
- **THEN** 仅非 `Visible` 轴影响后代裁剪，另一轴不被误裁

#### Scenario: translate 只改变最终裁剪盒而不改布局与滚动

- **WHEN** 对同一五变体混合轴视图仅设置祖先或自身 `translate`，同时记录正常流几何、滚动范围、滚动偏移与层叠元数据
- **THEN** 布局、滚动与层叠结果逐项不变，裁剪与可见性依据包含 `translate` 的最终视觉边框盒更新；固定子树隔离祖先 `translate` 并保留自身 `translate`

### Requirement: 显示列表与命中测试共享有效裁剪几何

系统 SHALL 将逐轴裁剪与边距扩展后的交集合成为公开唯一的 `Rect` 型 `clip_rect`。节点 SHALL 仅在包含祖先与自身 `translate` 的最终视觉 `border_box` 与有效 `clip_rect` 在 x、y 两轴均有正面积交集时 `visible = true`。`LayoutTree::display_list` SHALL 按最终 `stacking_order` 升序为可见节点输出命令，命令矩形使用最终 `border_box` 且裁剪等于节点 `clip_rect`。`LayoutTree::hit_test` SHALL 按最终 `stacking_order` 降序仅检查 `visible = true` 且查询点同时位于最终 `border_box` 与 `clip_rect` 内的节点。显示与命中 SHALL NOT 重新解析 `Clip`、重新扩展边距、重新累计 `translate` 或再次执行定位求解。

#### Scenario: 扩展裁剪区、显示命令与命中一致

- **WHEN** 对包含 `Clip`、裁剪边距、嵌套混合轴裁剪与定位后代的布局树分别调用 `display_list` 和 `hit_test`
- **THEN** 每个可见节点命令的矩形等于最终 `border_box`，命令裁剪等于节点 `clip_rect`，位于扩展区间内且位于最终边框盒内的点可命中，区间外点不可命中，不可见节点无命令且不可命中

#### Scenario: 固定节点逃逸祖先裁剪后的显示与命中一致

- **WHEN** 固定节点及固定子树位于祖先 `Clip` 或裁剪边距区间外但在目标视口内，嵌套固定后代位于固定容器自身 `Clip` 区间外
- **THEN** 固定节点及其固定子树使用重置后的目标视口有效裁剪，嵌套固定后代再次逃逸中间固定容器的裁剪，固定容器内部越界非固定后代仍不可见且不可命中

#### Scenario: 命令裁剪与节点有效裁剪逐项一致

- **WHEN** 对含 `Clip`、边距、滚动与定位的布局树生成显示列表
- **THEN** 每条可见命令的矩形等于节点最终 `border_box`，命令裁剪等于节点 `clip_rect`

#### Scenario: 裁剪区外的祖先或后代不可命中

- **WHEN** 查询点位于节点有效裁剪之外，或节点不可见
- **THEN** 命中测试忽略该节点，不返回被裁剪掉的祖先或后代

#### Scenario: 滚动场景命令裁剪与节点有效裁剪一致

- **WHEN** 对含逐轴滚动、定位与裁剪的布局树执行显示与命中
- **THEN** 两者共享滚动后的最终几何与同一合成 `clip_rect`

#### Scenario: 单轴裁剪的显示与命中一致

- **WHEN** 节点仅受一个轴裁剪而另一轴保持可见
- **THEN** 显示命令和命中均保留另一轴范围，仅裁剪对应轴

#### Scenario: translate 后显示、命中与裁剪同步移动

- **WHEN** 对含嵌套 `Clip`、混合轴裁剪、固定边界与祖先及自身 `translate` 的布局树先查询原位置点与最终边框盒内点，再将节点移入或移出有效裁剪区后重复查询
- **THEN** 每条可见命令矩形等于包含 `translate` 的最终 `border_box` 且裁剪等于最终 `clip_rect`，命中只按最终几何与 `stacking_order` 判断；移出后无命令不可命中，移回后恢复，查询不重新累计平移

### Requirement: 缺省可见保持兼容且新裁剪场景跨后端一致

缺省 `overflow`、显式 `Visible`、既有 `Hidden`、`Scroll`、`Auto`、零滚动偏移、零裁剪边距与零 `translate` 场景 SHALL 保持既有布局坐标、显示列表、命中与 CPU/GPU 像素基线。含五变体混合轴、嵌套 `Clip` 与边距、定位组合、固定逃逸和受限 `translate` 的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致。系统 SHALL 对负值、非有限或极大裁剪边距完成归一化与安全钳制，程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`，全部公开几何、平移与裁剪保持有限、负零归零、宽高非负且无 panic。工作区 SHALL NOT 引入新 crate、第三方依赖、反向边、循环依赖、`unsafe`、运行期动态引擎、JIT 或 tracing GC。

#### Scenario: 缺省与旧四变体基线不回归

- **WHEN** 分别以缺省溢出、显式 `Visible` 以及既有 `Hidden`、`Scroll`、`Auto` 零偏移、零边距和零 `translate` 场景执行布局、显示、命中与 CPU/GPU 渲染
- **THEN** 几何、裁剪、可见性、命令、命中与像素输出与改动前基线一致

#### Scenario: Clip 与混合轴场景双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含 `Clip`、裁剪边距、嵌套混合轴裁剪、定位、固定逃逸与祖先及自身 `translate` 的同一显示列表
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，极端边距重复布局结果逐项相同且全部有限

#### Scenario: 缺省与显式 Visible 结果一致

- **WHEN** 比较缺省溢出与显式 `Visible` 的布局、显示与渲染输出
- **THEN** 几何、裁剪、命令与像素结果完全一致

#### Scenario: 滚动场景双后端一致

- **WHEN** CPU 与 GPU 渲染含滚动、定位与裁剪的同一显示列表
- **THEN** 两后端在既有容差内产生一致结果

#### Scenario: 混合轴裁剪与逐轴滚动双后端一致

- **WHEN** 对混合轴溢出与逐轴滚动场景运行 CPU/GPU 一致性测试
- **THEN** 两后端消费同一显示列表并保持旧基线不回归

### Requirement: 文档与验证证据记录溢出裁剪迭代边界

实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础语法与级联、仅 `Clip` 轴扩展、五变体聚合优先级、嵌套与定位及固定组合、包含受限 `translate` 的最终边框盒裁剪与固定边界重置、版本 `1.13`、实际验证命令与结果。文档 SHALL NOT 再把 `overflow: clip`、基础裁剪边距或基础静态 `translate` 描述为未实现，也不得把本轮描述为完整 CSS 溢出或 transform 系统，或声称已实现 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`、scroll coupling、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform 包含块或层叠上下文、grid 或增量布局。

#### Scenario: 文档与真实验证一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明五变体、静态裁剪与非滚动身份、裁剪边距基础子集、固定逃逸、混合轴规则与受限 `translate` 最终裁剪契约，版本为 `1.13`，所有测试数字、双后端结果与命令均来自实际运行结果且无过期未实现声明

#### Scenario: 文档能力与真实证据一致

- **WHEN** 开发者阅读语言、几何、架构、蓝图与验证文档
- **THEN** 能确认 `Overflow::Clip`、`overflow-clip-margin`、逐轴解析、受限 `translate` 与固定逃逸的真实能力和未实现限制，且不存在过期未实现声明
