# layout-relative-positioning Specification

## Purpose
定义静态相对定位基础：公开 `Position` 与 `Inset` 类型及其 `Style` 级联，扩展 `style!` 编译期语法，明确相对偏移的方向、覆盖优先级与百分比包含块参照，保证正常流布局不被回写，只在最终视觉几何上平移节点与后代，并让裁剪、可见性、显示列表与命中统一消费该最终几何且与既有 `z-index` 层叠规则独立组合。

## MODIFIED Requirements

### Requirement: Position 与 Inset 类型公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`，`Inset` SHALL 支持 `Debug + Clone + Copy + PartialEq`。`Style` SHALL 保持五个定位字段缺省为 `None`，`Style::apply_over` SHALL 对定位字段分别执行 `other.field.or(self.field)`，不改变 `Length` 的非负契约、五变体 `Overflow`、逐轴溢出字段或 `overflow_clip_margin`。

#### Scenario: 定位与溢出字段独立级联

- **WHEN** 基础样式设置相对定位、四边非 `Auto` inset、`overflow: Some(Overflow::Clip)` 与 `overflow_clip_margin: Some(8.0)`，覆盖规则只设置部分定位字段
- **THEN** 显式定位字段覆盖旧值，`None` 保留旧值，五个定位字段互不串扰，五变体溢出与裁剪边距保持不变

#### Scenario: 从根模块构造与匹配 Position 和 Inset

- **WHEN** 调用方从 crate 根导入 `Position`、`Inset` 并构造 `Style`
- **THEN** 五种 `Position` 与 `Auto`/长度 inset 均可构造、比较和匹配

#### Scenario: 显式值覆盖而 None 保留旧值

- **WHEN** 对已有定位属性的 `Style` 应用新的逐字段声明
- **THEN** `Some` 覆盖对应字段，`None` 保留原值，其余定位字段不受影响

#### Scenario: 相对定位样式不改变逐轴 Overflow 字段

- **WHEN** 在已声明溢出与裁剪边距的样式上应用相对定位声明
- **THEN** `overflow_x`、`overflow_y` 与 `overflow_clip_margin` 保持原值

### Requirement: style! 编译期接受静态 position 与有符号 inset

`style!` SHALL 在编译期接受大小写敏感的 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`；既有有符号 `top`/`right`/`bottom`/`left` 的 `auto` 或可选符号数值长度语法 SHALL 保持不变。数值部分 SHALL 允许可选前导 `+` 或 `-`、至少一个 ASCII 数字、至多一个小数点，并可选以 `px` 或 `%` 结尾；无单位数字 SHALL 按 `px` 解释。合法值 SHALL 直接展开为 `Position`/`Inset` 公开枚举字面量，同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空 `position` 值、错误大小写、附带额外 token 的值与未知关键字 SHALL 编译失败并给出包含 `position` 语境的声明错误；`overflow`、`overflow-x` 与 `overflow-y` 的编译期语法、规则内源码顺序折叠与非法输入诊断由 `layout-per-axis-overflow` 与 `layout-scroll-container` 规格定义。

#### Scenario: 展开合法定位声明

- **WHEN** 在 `style!` 中声明 `position: relative`、`position: static`、`position: absolute`、`position: fixed`、`position: sticky`、`top: auto`、`right: +12px`、`bottom: -1.5`、`left: -25%`、`top: 007px`、`right: .5%`，并在同一规则中重复声明同一属性
- **THEN** 宏成功展开为对应的 `Some(Position::...)` 与 `Some(Inset::...)` 字面量，`absolute` 展开为 `Position::Absolute`，`fixed` 展开为 `Position::Fixed`，`sticky` 展开为 `Position::Sticky`，裸数字按 `Px` 展开，零值按数值零规范化，重复声明以最后一次为准

#### Scenario: 非法定位声明编译失败

- **WHEN** `style!` 收到空 `position` 值、`position: STICKY`、`position: Sticky`、`position: RELATIVE`、`position: ABSOLUTE`、`position: FIXED`、`position: relative extra`、`position: sticky extra`、`position: stickyx`、`position: STICKY-CUSTOM`、未知关键字，或收到空 inset 值、`AUTO`、`calc(10px)`、`1em`、`1rem`、`1vw`、`1e2px`、`1_000px`、`0x10`、`10 px`、`+ 10px`、`1.2.3px`、`NaN`、`infinite`、超出有限 `f32` 的数字与附带额外 token 的值
- **THEN** 编译失败并给出包含对应属性语境的声明错误，不生成可执行样式规则

#### Scenario: 定位与逐轴 overflow 按规则内源码顺序折叠

- **WHEN** 在一条规则中声明 `position: relative; left: 12px; overflow: hidden; overflow-x: visible`，在另一条规则中声明 `overflow-x: scroll; overflow-y: hidden; position: relative; top: -4px`
- **THEN** 两条规则均展开 `position: Some(Position::Relative)` 与对应 inset；第一条得到 x=`Visible`、y=`Hidden`，第二条得到 x=`Scroll`、y=`Hidden`，定位声明与逐轴溢出声明的折叠互不干扰

### Requirement: 相对偏移按方向、同轴优先级与包含块解析

系统 SHALL 在 `Position::Static`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky` 或 position 缺省时忽略全部 inset，并把本地相对偏移解析为零。系统 SHALL 仅在 `Position::Relative` 时逐轴解析相对偏移：`top` 有效值产生向下位移、`bottom` 有效值产生向上位移、`left` 有效值产生向右位移、`right` 有效值产生向左位移，负值反向；同一轴同时存在有效值时 `top` SHALL 优先于 `bottom`，`left` SHALL 优先于 `right`。`Inset::Auto` 与缺省值 SHALL 均视为未指定，使该侧回退到同轴另一侧，两侧都未指定时该轴偏移为零。百分比 inset 的横轴 SHALL 参照包含块宽度、纵轴 SHALL 参照包含块高度；非根相对节点的包含块为父节点未滚动的正常流 `content_box`，根节点的包含块为目标视口，零尺寸包含块 SHALL 解析为零百分比偏移。祖先各轴的 `overflow_x`/`overflow_y` 模式及对应轴滚动偏移 SHALL NOT 改变相对偏移包含块、正常流内容盒或基础求解输入；单轴裁剪不得隐式改写另一轴的百分比参照。绝对定位、固定定位与粘性定位节点对同一组 inset 分别采用独立的绝对定位包含块、目标视口包含块或粘性逐轴求解规则，不得改写为相对偏移；其中粘性节点的 `relative_offset` SHALL 恒为 `(0, 0)`。

#### Scenario: 四方向与负值产生预期平移

- **WHEN** 四个同等尺寸的相对定位节点分别设置 `top: 10px`、`bottom: 10px`、`left: 10px` 与 `right: 10px`，并再测试对应 `-10px`
- **THEN** 本地相对偏移分别为 `(0, 10)`、`(0, -10)`、`(10, 0)` 与 `(-10, 0)`，对应负值则反向为 `(0, -10)`、`(0, 10)`、`(-10, 0)` 与 `(10, 0)`

#### Scenario: 同轴优先级与 Auto 回退

- **WHEN** 一相对节点同时声明 `top: 30px; bottom: 10px; left: 40px; right: 20px`，另一相对节点声明 `top: auto; bottom: 10px; left: auto; right: 20px`，第三节点声明四边均为 `auto` 或未设置
- **THEN** 第一节点本地相对偏移为 `(40, 30)`，第二节点为 `(-20, -10)`，第三节点为 `(0, 0)`，且 `Position::Static`、`Position::Absolute`、`Position::Fixed` 或 `Position::Sticky` 节点即使带有非零 inset 也不产生相对偏移

#### Scenario: 百分比参照父内容盒与根视口

- **WHEN** 一个内容盒为 `200 x 100` 的父节点位于具有非零逐轴滚动偏移的 `Scroll`/`Auto` 祖先内，包含设置 `left: 50%; top: 25%; right: -10%; bottom: -20%` 的 `Relative` 子节点，且根节点设置 `left: 10%; top: 10%`，目标视口为 `320 x 200`
- **THEN** 子节点本地相对偏移按父未滚动正常流内容盒得到 `(100, 25)`，同轴优先级以 `left`/`top` 为准；根节点本地相对偏移按视口得到 `(32, 20)`，父节点相对偏移与祖先任一轴滚动偏移都不改变百分比参照尺寸

#### Scenario: 逐轴滚动与单轴裁剪不改变相对偏移求解输入

- **WHEN** 祖先设置 `overflow_x: visible; overflow_y: scroll` 并接收 `ScrollOffset { x: 60.0, y: 80.0 }`，其内容盒为 `200 x 100`，内部相对节点声明 `left: 50%; top: 25%`，另一祖先设置 `overflow_x: hidden; overflow_y: visible`
- **THEN** 相对偏移仍以未滚动父内容盒解析为 `(100, 25)`，x 轴滚动不生效且 x 轴不裁剪，y 轴滚动与裁剪只在最终视觉阶段应用，任何单轴 overflow 都不改变相对偏移求解输入

### Requirement: 相对定位只做视觉平移并保持正常流不变

相对定位 SHALL 在正常流布局与定位求解完成后仅执行视觉平移，不得改变尺寸、兄弟位置、父容器尺寸、flex 分配、margin、`order`、节点 ID、父子关系、`source_path` 或正常流求解结果。最终视觉平移 SHALL 由节点自身相对偏移、相对祖先累计偏移、允许累计的祖先 `Scroll`/`Auto` 滚动偏移、粘性视觉位移以及祖先与自身 `translate` 按确定顺序组成。`translate` SHALL NOT 改变相对偏移求解输入或正常流参照；`Visible`、`Clip`、`Hidden` 轴的滚动贡献恒为零。进入固定节点时 SHALL 隔离固定节点之上的滚动、相对偏移、粘性视觉位移、继承 `translate`、`Clip` 与裁剪边距。

#### Scenario: Clip 与混合轴不改变相对偏移求解

- **WHEN** 祖先设置 `overflow_x: clip`、`overflow_y: scroll` 与裁剪边距，父节点内容盒为 `200 x 100`，相对子节点声明 `left: 50%; top: 25%`
- **THEN** 相对偏移仍按未滚动正常流内容盒解析为 `(100, 25)`，`Clip` 与边距不参与平移计算，只有允许的 y 轴滚动在最终视觉阶段累计

#### Scenario: 相对位移仅影响最终几何

- **WHEN** 同一 flex 视图仅给一个子节点添加相对偏移，并与全部静态基线比较
- **THEN** 节点数量、ID、关系、来源路径、全部宽高、父尺寸、兄弟正常流位置与层叠元数据保持不变，只有目标最终边框与内容盒平移

#### Scenario: 仅改变目标节点的最终坐标

- **WHEN** 父节点包含多个兄弟且仅一个子节点设置相对偏移
- **THEN** 仅该子节点及其后代的最终视觉几何平移，兄弟的正常流与最终坐标不变

#### Scenario: 父子相对偏移累计而正常流排布不重算

- **WHEN** 父节点与子节点都设置相对偏移
- **THEN** 后代累计祖先视觉位移，正常流尺寸和后续兄弟位置不因相对偏移重排

#### Scenario: 根节点相对偏移平移整棵树

- **WHEN** 根节点设置有限相对 inset
- **THEN** 根节点及全部后代的最终视觉几何累计该偏移，视口裁剪基准保持不变

#### Scenario: 祖先逐轴滚动只在最终视觉累计

- **WHEN** 祖先存在逐轴滚动偏移且后代设置相对偏移
- **THEN** 正常流几何不受影响，最终视觉几何按轴累计滚动与相对位移

#### Scenario: 固定子树同时隔离祖先两轴滚动

- **WHEN** 可滚动祖先包含固定节点及其后代
- **THEN** 固定子树不累计祖先两轴滚动或相对偏移，内部自身滚动仍按轴生效

#### Scenario: 相对位移与祖先 translate 按顺序累计

- **WHEN** 相对节点位于含祖先滚动、粘性视觉位移与自身 `translate` 的嵌套祖先内，且祖先及节点均设置有限 `translate`
- **THEN** 正常流与相对偏移求解不变，最终视觉几何按祖先滚动、相对位移、粘性视觉位移、祖先及自身 `translate` 的顺序累计，固定节点则重置祖先位移并保留自身 `translate`

### Requirement: LayoutNode 公开归一化定位元数据与最终视觉几何

`LayoutNode` SHALL 公开归一化后的 `position: Position`、本地像素偏移 `relative_offset: Point` 与自身 `translate: Point`。`position` 在缺省或 `None` 时为 `Position::Static`，否则保留有效值；`relative_offset` SHALL 只表示 `Position::Relative` 节点自身 inset 解析后的偏移，不包含祖先累计、滚动、粘性位移或 `translate`，非相对定位时恒为 `(0, 0)`。`LayoutNode.translate` SHALL 只表示节点自身归一化平移，不含祖先累计。`border_box` 与 `content_box` SHALL 表示正常流、定位与粘性求解后，叠加允许的相对偏移、粘性视觉位移、逐轴滚动及祖先与自身 `translate` 的最终视觉几何；固定子树 SHALL 不累计固定节点之上的祖先相对、滚动、粘性位移或继承 `translate`。`content_box` 由最终 `border_box` 按 padding 内缩得到，宽高非负且不越出边框盒。

#### Scenario: 查询本地偏移与最终累计几何

- **WHEN** 根、父、子三层均为 `Relative` 并分别具有本地偏移 `(5, 0)`、`(10, 20)` 与 `(-3, 4)`，整体位于具有非零逐轴滚动偏移的 `Scroll`/`Auto` 容器内，并另外查询一个位于相对与滚动祖先内的 `Absolute` 节点与一个 `Fixed` 节点
- **THEN** 三个相对节点的 `relative_offset` 分别为 `(5, 0)`、`(10, 20)` 与 `(-3, 4)`，不包含祖先累计或任一轴滚动；最终矩形分别累计对应相对偏移与允许的祖先逐轴滚动；绝对节点的 `position` 为 `Absolute`、`relative_offset` 为 `(0, 0)`，最终矩形同时包含绝对定位求解与允许的祖先逐轴滚动及相对累计；固定节点的 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终矩形由视口求解产生且不累计固定节点之上的祖先偏移或任一轴滚动

#### Scenario: translate 独立于 relative_offset 并累计到最终几何

- **WHEN** 相对节点及其祖先分别设置 `transform: translate(...)`，同时祖先具有滚动与粘性视觉位移
- **THEN** 节点 `relative_offset` 只含自身 inset 解析结果、不包含 `translate`，`LayoutNode.translate` 只含自身归一化平移，最终 `border_box`/`content_box` 按顺序累计允许的滚动、相对、粘性视觉位移及祖先和自身 `translate`，固定边界重置祖先 `translate`

#### Scenario: 静态节点与无 inset 相对节点元数据确定

- **WHEN** 一节点缺省 position 且带有非零 inset，另一节点声明 `position: relative` 但四边均为 `auto`
- **THEN** 两者 `position` 分别为 `Static` 与 `Relative`，`relative_offset` 均为 `(0, 0)`，最终几何与正常流几何一致

#### Scenario: 固定节点元数据确定

- **WHEN** 一节点声明 `position: fixed` 并带有非零 inset，位于具有相对偏移与逐轴滚动偏移的祖先内
- **THEN** 其 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终几何与视口求解一致且不累计祖先相对偏移或任一轴滚动偏移

#### Scenario: 绝对定位节点元数据与最终几何

- **WHEN** 一个节点声明 `position: absolute`，不指定 inset 并使用自身固有尺寸，同时位于具有非零相对偏移与逐轴滚动偏移的祖先内
- **THEN** 其 `position` 为 `Absolute`、`relative_offset` 为 `(0, 0)`，最终几何保留绝对定位求解结果并叠加允许的祖先逐轴滚动与相对偏移，绝对求解结果不被表示为本地相对偏移

#### Scenario: 固定定位节点元数据与最终几何

- **WHEN** 一个节点声明 `position: fixed` 并使用视口 inset，同时位于具有非零相对偏移与逐轴滚动偏移的祖先内
- **THEN** 其 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终几何保留视口求解结果且不累计祖先相对偏移或任一轴滚动偏移

#### Scenario: 粘性节点元数据与最终视觉位移

- **WHEN** 一个节点声明 `position: sticky` 并具有非零 inset，在视口、逐轴滚动容器与父内容盒约束下产生视觉位移，同时位于具有相对偏移的祖先内
- **THEN** 其 `position` 为 `Sticky`、`relative_offset` 恒为 `(0, 0)`，最终 `border_box`/`content_box` 包含允许的祖先逐轴滚动、粘性位移与相对移位，正常流矩形、父级尺寸与 `relative_offset` 保持未移位结果

#### Scenario: 混合轴滚动累计保持最终视觉几何确定

- **WHEN** 相对节点位于 x=`Scroll`、y=`Hidden` 祖先和 x=`Auto`、y=`Visible` 嵌套祖先内，输入混合极端值的 `ScrollOffset`，并同时存在相对偏移
- **THEN** 最终视觉几何按轴分别累计可滚动轴的钳制偏移，不可滚动轴归零；`relative_offset` 只含节点自身偏移，`border_box`/`content_box` 有限、宽高非负且 `content_box` 不越出 `border_box`

### Requirement: 最终视觉几何驱动固定视口裁剪与可见性

相对定位节点的最终 `border_box`、`content_box`、`clip_rect` 与 `visible` SHALL 在最终视觉阶段统一计算，并包含允许的相对、粘性视觉位移、滚动与 `translate`。祖先每个轴 SHALL 按 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto` 应用裁剪；`Clip` 轴先基于含 `translate` 的最终视觉边框盒扩展归一化 `overflow_clip_margin` 再求交，其他非 `Visible` 轴不扩展。固定节点及其固定子树 SHALL 在固定边界同时重置两轴裁剪基准为目标视口，隔离祖先 `Clip`、裁剪边距、滚动、相对、粘性视觉位移与继承 `translate`，保留固定自身 `translate`，并在内部继续应用自身 `Clip` 与边距。

#### Scenario: 相对偏移后的 Clip 扩展区间裁剪

- **WHEN** 相对后代部分或完全位于 `Clip` 祖先原始边框盒外但仍位于其裁剪边距扩展区间内，且目标视口包含该位置
- **THEN** 后代保留相对平移后的完整最终几何，正边距时在扩展区间内可见，零边距或扩展交集无正面积时不可见，显示和命中使用同一 `clip_rect`

#### Scenario: 固定子树逃逸相对祖先的 Clip

- **WHEN** 具有相对偏移、`Clip`、裁剪边距与混合轴裁剪的祖先包含固定节点，固定节点位于祖先裁剪区外但在目标视口内
- **THEN** 固定节点及固定子树不累计祖先相对偏移与滚动、不继承祖先 `Clip` 或边距，以目标视口裁剪，固定节点自身 `Clip` 与边距仍作用于内部非固定后代

#### Scenario: 偏移移出与移回视口

- **WHEN** 节点通过相对偏移移出目标视口，再移回视口并产生正面积交集
- **THEN** 前一状态 `visible = false` 且不绘制不命中，后一状态 `visible = true` 并恢复显示与命中

#### Scenario: 隐藏祖先平移后裁剪后代

- **WHEN** `Hidden`/`Clip` 祖先设置相对偏移，其后代部分越出其最终视觉边框盒
- **THEN** 祖先按最终视觉边框盒及 `Clip` 边距裁剪后代的最终几何

#### Scenario: 视口外祖先与视口内后代独立判断可见性

- **WHEN** 祖先最终视觉边框盒位于视口外但其后代通过相对偏移或定位进入视口
- **THEN** 是否可见由每个节点自己的最终边框盒与有效裁剪交集分别判断

#### Scenario: 固定后代隔离祖先滚动与裁剪

- **WHEN** 可滚动且裁剪的祖先包含固定节点
- **THEN** 固定节点及其子树隔离祖先滚动、`Clip` 和裁剪边距，以视口作为新的裁剪基准

#### Scenario: 逐轴裁剪只约束对应轴并合成单个 clip_rect

- **WHEN** 祖先不同轴分别设置 `Clip`、`Hidden`、`Scroll` 或 `Auto`
- **THEN** 只约束对应轴并合成为一个 `clip_rect`，`Visible` 轴与 `Clip` 轴扩展边距互不污染

#### Scenario: 固定节点同时重置两轴裁剪基准

- **WHEN** 混合轴裁剪祖先包含固定节点
- **THEN** 固定节点将 x、y 两轴裁剪基准同时重置为目标视口

### Requirement: 显示列表与命中统一消费最终视觉几何

`LayoutTree::display_list` SHALL 按最终 `stacking_order` 升序仅消费最终 `border_box`、`content_box`、`clip_rect` 与 `visible`；`LayoutTree::hit_test` SHALL 按最终 `stacking_order` 降序仅检查可见节点，且查询点同时位于最终 `clip_rect` 与含 `translate` 的最终 `border_box` 内。显示与命中 SHALL NOT 重新求解相对偏移、滚动、定位、`translate`、`Clip` 或裁剪边距。`clip_rect` SHALL 已包含最终平移、`Clip` 轴扩展与逐轴交集。

#### Scenario: 显示与命中共享扩展后的最终裁剪

- **WHEN** 对含相对偏移、`translate`、`Clip` 祖先与裁剪边距的布局树执行 `display_list` 与 `hit_test`
- **THEN** 每个可见命令矩形等于含平移的最终 `border_box` 且裁剪等于节点 `clip_rect`，扩展区间内且位于最终边框盒的点可命中，区间外点或平移前位置不可命中

#### Scenario: 显示列表与命中共享最终几何

- **WHEN** 对含相对偏移与 `translate` 的布局树生成显示列表并测试原位置及最终边框盒内外点
- **THEN** 命令矩形、裁剪与命中判定共享同一最终视觉几何，移动后原位置不再命中，查询不重新累计平移

#### Scenario: 显示与命中共享逐轴合成裁剪

- **WHEN** 节点同时受到不同轴的祖先裁剪与 `Clip` 边距扩展
- **THEN** 显示命令裁剪、节点 `clip_rect` 与命中区域使用同一个逐轴合成结果

### Requirement: 相对定位与 z-index 层叠规则独立组合

`position: relative` SHALL NOT 创建层叠上下文，也不得改变任何节点的 `z_index`、`stacking_context` 或 `stacking_order`。五变体溢出、`Clip` 静态裁剪、裁剪边距、滚动、相对偏移与 `translate` SHALL ONLY 改变最终视觉几何及对应轴裁剪与可见性，不得改变层叠排序。显示顺序与命中优先级 SHALL 仍由最终 `stacking_order` 决定。

#### Scenario: Clip 与相对偏移不改变层叠元数据

- **WHEN** 对同一含重叠兄弟与嵌套节点的视图仅添加相对偏移、五变体混合轴、`Clip` 裁剪边距或滚动偏移，不改变任何 `z-index`
- **THEN** 每个节点的 `z_index`、`stacking_context` 与 `stacking_order` 与无偏移基线逐项一致，仅最终几何、裁剪与可见性可能变化

#### Scenario: translate 不改变层叠元数据

- **WHEN** 对同一视图仅添加祖先或节点 `translate`，不修改 `z-index`、定位与树关系
- **THEN** 所有节点 `z_index`、`stacking_context`、`stacking_order`、显示顺序与命中优先级保持不变，仅最终视觉几何与裁剪可见性变化

#### Scenario: 相对定位不改变层叠元数据与顺序

- **WHEN** 同一视图仅增加或改变相对 inset
- **THEN** 所有节点层叠元数据、显示顺序与命中优先级保持不变

#### Scenario: 偏移与正负 z-index 组合

- **WHEN** 带相对偏移的兄弟节点分别具有负、零和正 `z-index`
- **THEN** 绘制与命中仍按既有负/正常/正分组和源顺序确定

#### Scenario: 混合轴裁剪与滚动不改变层叠顺序

- **WHEN** 在层叠视图中加入混合轴溢出、滚动与 `Clip` 边距
- **THEN** 最终 `stacking_order` 与无裁剪基线完全一致

### Requirement: 非有限与极端偏移保持有限确定性

系统 SHALL 将非有限 `Inset` 归一化为零，并以 `f64` 与 `MAX_LAYOUT_EXTENT` 安全钳制极端像素、百分比、相对、滚动、粘性与 `translate` 累计以及 `Clip` 边距扩展。`Transform::Translate` 非有限分量按 `normalize_signed` 归零，有限极值钳制到 `±MAX_LAYOUT_EXTENT`；负值或非有限裁剪边距归一化为 `0.0`。所有最终坐标、边界与裁剪 SHALL 有限且 `-0.0` 归零，宽高非负且 `content_box` 不越出 `border_box`，空交集归一化为确定空矩形且 `visible = false`。

#### Scenario: 极端相对偏移与 Clip 边距有限确定

- **WHEN** 相对节点位于五变体混合轴与嵌套 `Clip` 祖先内，使用极大或非有限 inset、滚动偏移与裁剪边距，并连续执行两次布局
- **THEN** 两次偏移、几何、裁剪、可见性与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 非有限 inset 归一化为零

- **WHEN** 相对定位 inset 为 `NaN`、正负无穷或负长度
- **THEN** 对应相对偏移贡献归一化为零，布局不 panic 且不产生非有限几何

#### Scenario: 极大有限偏移与百分比安全钳制

- **WHEN** 相对 inset 使用极大有限像素或极大百分比
- **THEN** 百分比换算与累计结果钳制在有限范围内，矩形宽高保持非负

#### Scenario: 混合轴极端累计与裁剪保持有限确定

- **WHEN** 混合轴滚动、相对偏移、嵌套 `Clip` 与极端边距同时出现
- **THEN** 所有轴独立归一化，交集空时返回确定空矩形，重复布局逐项一致

#### Scenario: 非有限与极端 translate 归一化

- **WHEN** 相对节点及其祖先设置含 `NaN`、正负无穷、负零或超限有限值的 `Transform::Translate`，并连续执行两次布局
- **THEN** 非有限分量归零、有限极值钳制、公开 `translate` 与全部最终几何有限且负零归零，两次布局、裁剪、可见性与显示结果逐项相同且无 panic

### Requirement: 缺省兼容、双后端一致与架构红线

缺省定位、`Static` 与无 inset 的 `Relative` 场景 SHALL 保持既有零偏移、零 `translate` 几何、裁剪、可见性、显示、命中与 CPU/GPU 像素基线。单值 `overflow` 与零偏移的既有相对定位场景 SHALL 保持兼容。含相对定位、五变体混合轴、`Clip`、裁剪边距、滚动与 `translate` 组合的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 在既有容差内一致消费。工作区 SHALL 不引入新 crate、第三方依赖、反向边、循环依赖、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 旧相对定位基线不回归

- **WHEN** 分别以缺省定位、显式 `Static` 与无 inset `Relative` 对既有垂直切片执行布局、显示、命中与 CPU/GPU 渲染
- **THEN** 全部偏移为零，几何、裁剪、可见性、命令、命中与像素输出与改动前基线一致

#### Scenario: 相对定位场景双后端一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含相对偏移、`translate`、五变体混合轴、嵌套 `Clip`、裁剪边距、滚动与固定隔离的同一显示列表
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，旧缺省与零偏移基线不回归

#### Scenario: 缺省与显式 Static/Auto 基线一致

- **WHEN** 比较缺省样式与显式 `Position::Static`、`Inset::Auto` 的布局与像素结果
- **THEN** 两者最终几何、显示列表与渲染结果完全一致

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行依赖策略、静态检查与安全审计
- **THEN** 依赖保持向下无环，不引入 `unsafe`、动态解释器、JIT 或 tracing GC

#### Scenario: 混合轴相对定位场景 CPU/GPU 一致

- **WHEN** 对混合轴溢出祖先中的相对定位场景运行双后端渲染
- **THEN** CPU 与 GPU 消费同一显示列表并在既有容差内一致

### Requirement: 文档与蓝图记录相对定位迭代边界

实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录相对定位最终视觉平移、`translate` 累计、`Clip` 与扩展区间裁剪、固定隔离、版本 `1.13`、实际验证命令与结果。文档 SHALL NOT 再把相对定位、`overflow: clip`、基础裁剪边距或基础静态 `translate` 描述为未实现，并继续明确旋转、缩放、矩阵、百分比、`calc`、完整 CSS transform 包含块/层叠上下文、`clip-path`、grid、文本测量与增量布局等非目标。

#### Scenario: 相对定位文档与真实证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图、成熟度、版本与验证文档
- **THEN** 文档一致说明相对定位只在最终视觉平移、`translate` 累计、`Clip` 轴扩展区间参与最终裁剪、固定子树隔离祖先裁剪与边距、版本 `1.13`，所有测试数字与命令均来自实际运行结果

#### Scenario: 文档能力与真实证据一致

- **WHEN** 开发者阅读布局、语言、架构、蓝图和验证文档
- **THEN** 能确认相对定位、逐轴溢出、`Clip` 边距、固定逃逸与基础静态 `translate` 的真实能力，并区分旋转、缩放、矩阵、百分比及完整 CSS transform 等未实现限制

#### Scenario: 相对定位文档记录逐轴溢出边界且无过期声明

- **WHEN** 完成迭代后检查文档与变更状态
- **THEN** 不得遗留相对定位、逐轴溢出或基础静态 `translate` 未实现声明，并保留完整 CSS 裁剪、滚动耦合与完整 transform 等非目标说明
