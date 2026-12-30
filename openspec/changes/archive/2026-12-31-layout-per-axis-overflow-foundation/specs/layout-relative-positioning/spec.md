# layout-relative-positioning Specification

## Purpose
定义逐轴溢出基础下的相对定位契约：保留 `Position` 与 `Inset` 的公开类型和逐字段级联、`style!` 编译期语法及相对偏移的方向、同轴优先级与包含块规则，保证相对定位只在最终视觉几何平移且不回写正常流，并让祖先 `overflow_x`/`overflow_y` 的逐轴滚动累计、逐轴有效裁剪合成、单一 `clip_rect`、固定双轴重置、显示列表、命中与层叠规则保持一致。

## MODIFIED Requirements

### Requirement: Position 与 Inset 类型公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`，`Inset` SHALL 支持 `Debug + Clone + Copy + PartialEq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段，五个字段缺省均为 `None`，`Style` 保持 `Default + Clone + PartialEq`。`Style::apply_over` SHALL 对五个字段分别使用 `other.field.or(self.field)` 逐字段覆盖，不改变 `Length` 的非负契约、`Overflow` 的四变体或 `Style.overflow`、`overflow_x`、`overflow_y` 的逐轴语义。

#### Scenario: 从根模块构造与匹配 Position 和 Inset

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 与 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky`、`Inset::Auto`、`Inset::Px(-4.5)` 与 `Inset::Percent(25.0)`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段均为 `None`，`Length::Px(-1.0)` 仍不属于合法非负长度语义

#### Scenario: 显式值覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `Some(Position::Static)`、`Some(Position::Absolute)`、`Some(Position::Fixed)`、`Some(Position::Sticky)`、`Some(Inset::Auto)` 与 `None`
- **THEN** 显式值分别覆盖为 `Static`、`Absolute`、`Fixed`、`Sticky` 或 `Auto`，`None` 保留原字段值，五个字段之间互不串扰且其他样式字段保持不变

#### Scenario: 相对定位样式不改变逐轴 Overflow 字段

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Hidden)`、`overflow_x: Some(Overflow::Visible)` 与 `overflow_y: Some(Overflow::Scroll)`，覆盖规则只设置相对定位字段与 inset
- **THEN** `position`、`top`、`right`、`bottom`、`left` 按自身规则级联，`overflow`、`overflow_x` 与 `overflow_y` 的原值保持不变，定位合并不会把逐轴字段折叠为单值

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

相对定位 SHALL 在正常流布局求解之后仅执行视觉平移，不得改变节点尺寸、兄弟位置、父容器尺寸、flex 换行、对齐、gap、margin、`order`、节点 ID、父子关系、来源路径或正常流求解结果。每个节点的最终视觉平移 SHALL 等于其自身本地偏移、全部相对祖先本地偏移与允许累计的祖先逐轴滚动偏移之和；祖先 `overflow_x`/`overflow_y` 只在对应轴为 `Scroll`/`Auto` 时进入滚动累计，`Visible`/`Hidden` 该轴滚动贡献恒为零。祖先滚动偏移只进入最终视觉累计，不得回写任何节点基础正常流几何。最终 `border_box` 与 `content_box` SHALL 由正常流矩形叠加允许的逐轴滚动、相对与粘性视觉位移得到。非根节点的正常流后代 SHALL 先基于父节点未平移、未滚动的正常流 `content_box` 排布，再继承父级逐轴累计滚动与相对偏移，不得因祖先滚动或偏移而重新分配空间。根节点 `Relative` SHALL 以目标视口为包含块平移根及其全部后代；进入 `Position::Fixed` 节点时 SHALL 同时隔离固定节点之上的祖先两轴滚动偏移与相对偏移，固定子树内部自己的逐轴 overflow 仍按轴生效。

#### Scenario: 仅改变目标节点的最终坐标

- **WHEN** 对同一行/列 flex 场景仅给一个子节点添加 `position: relative; left: 15%; top: 8px`，并与全部 `Static` 的基线布局比较
- **THEN** 节点数量、ID、关系、来源路径、各节点宽高、父容器矩形、全部兄弟的正常流位置、flex 行分配、`order` 与 `stacking_order` 保持不变，只有目标节点自身的最终 `border_box` 与 `content_box` 按解析偏移平移

#### Scenario: 父子相对偏移累计而正常流排布不重算

- **WHEN** 父节点相对偏移 `(10, 20)` 且位于 x 轴 `Scroll`、y 轴 `Auto` 的祖先内并接收 `ScrollOffset { x: 5.0, y: 30.0 }`，其子节点相对偏移 `(-4, 6)`，且父节点内还包含未定位的兄弟子节点
- **THEN** 父节点最终矩形累计 `(15, 50)`，该子节点最终矩形累计 `(11, 56)`，未定位兄弟子节点继承父级逐轴累计滚动与相对偏移 `(15, 50)`，但所有正常流位置、子节点间隔、父内容盒尺寸、节点 ID 与 `source_path` 不变

#### Scenario: 根节点相对偏移平移整棵树

- **WHEN** 根节点设置 `position: relative; left: 12px; top: -5px`，其后代均未设置定位
- **THEN** 根节点与全部后代最终视觉矩形均平移 `(12, -5)`，根节点仍保留相对于目标视口的原始正常流尺寸与父子关系

#### Scenario: 祖先逐轴滚动只在最终视觉累计

- **WHEN** 祖先设置 `overflow_x: scroll; overflow_y: hidden` 并接收 `ScrollOffset { x: 40.0, y: 60.0 }`，其后代含相对偏移节点与未使用偏移的兄弟节点，另一祖先设置 `overflow_x: visible; overflow_y: auto`
- **THEN** x 轴累计钳制后的滚动偏移，y 轴滚动偏移归零且只裁剪；相对偏移与滚动累计只改变最终视觉 `border_box`/`content_box`，正常流位置、尺寸、兄弟分配、父内容盒与来源路径保持不变

#### Scenario: 固定子树同时隔离祖先两轴滚动

- **WHEN** 具有 x=`Scroll`、y=`Auto` 且接收两轴非零偏移的相对定位祖先包含一个固定节点，固定节点内部再含一个 x=`Visible`、y=`Scroll` 的自有滚动后代
- **THEN** 固定节点及其固定子树不累计固定节点之上的任一轴滚动偏移或相对偏移，固定节点内部自有容器的 y 轴滚动仍独立生效，x 轴保持可见轴语义

### Requirement: LayoutNode 公开归一化定位元数据与最终视觉几何

`LayoutNode` SHALL 公开归一化后的 `position: Position` 与本地像素偏移 `relative_offset: Point`。`position` 在缺省或 `None` 时为 `Position::Static`，否则保留有效值，包括 `Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`；`relative_offset` SHALL 只表示 `Position::Relative` 节点自身 inset 解析后的偏移，不包含祖先累计偏移、任一轴滚动偏移或粘性位移，并在 `Position::Static`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky` 时恒为 `(0, 0)`。`LayoutNode::border_box` 与 `content_box` SHALL 表示应用正常流、绝对定位、固定定位与粘性局部位移求解，并按规则叠加允许的相对偏移、祖先粘性视觉位移与祖先逐轴滚动偏移后的最终视觉几何；滚动或粘性位移不得通过 `relative_offset` 重复计入，固定节点及其固定子树不得累计固定节点之上的祖先相对偏移、任一轴滚动偏移、粘性视觉位移或祖先裁剪；固定子树的内部 overflow 仍按 `overflow_x`/`overflow_y` 权威字段生效。`content_box` SHALL 继续由最终 `border_box` 按 padding 内缩得到，宽高非负且不越出边框盒。

#### Scenario: 查询本地偏移与最终累计几何

- **WHEN** 根、父、子三层均为 `Relative` 并分别具有本地偏移 `(5, 0)`、`(10, 20)` 与 `(-3, 4)`，整体位于具有非零逐轴滚动偏移的 `Scroll`/`Auto` 容器内，并另外查询一个位于相对与滚动祖先内的 `Absolute` 节点与一个 `Fixed` 节点
- **THEN** 三个相对节点的 `relative_offset` 分别为 `(5, 0)`、`(10, 20)` 与 `(-3, 4)`，不包含祖先累计或任一轴滚动；最终矩形分别累计对应相对偏移与允许的祖先逐轴滚动；绝对节点的 `position` 为 `Absolute`、`relative_offset` 为 `(0, 0)`，最终矩形同时包含绝对定位求解与允许的祖先逐轴滚动及相对累计；固定节点的 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终矩形由视口求解产生且不累计固定节点之上的祖先偏移或任一轴滚动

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

系统 SHALL 在应用允许累计的逐轴滚动、相对与粘性视觉位移后的最终视觉几何上重算 `clip_rect` 与 `visible`。目标视口 SHALL 保持固定且不随根节点、滚动或相对偏移移动。有效裁剪内部 SHALL 以 x、y 两个区间分别累计：初始均为目标视口区间；路径上每个祖先仅在其 x 轴为 `Hidden`/`Scroll`/`Auto` 时，才把 x 区间与该祖先最终视觉 `border_box` 的 x 区间求交；仅在其 y 轴为 `Hidden`/`Scroll`/`Auto` 时，才把 y 区间与该祖先最终视觉 `border_box` 的 y 区间求交；`Visible` 轴 SHALL 保留当前区间，不得使用普通二维 `Rect::intersection` 让单轴裁剪误裁另一轴。最终 `clip_rect` SHALL 由逐轴区间求交结果合成单个 `Rect`，任一轴交集长度非正时归一化为确定空矩形并使节点 `visible = false`，仅当两轴均有正面积交集时 `visible = true`。裁剪容器 SHALL 仍只裁剪后代而不裁剪自身；路径遇到 `Position::Fixed` SHALL 同时把两轴裁剪基准重置为目标视口，固定节点及其固定子树隔离祖先两轴滚动偏移与对应轴裁剪；固定子树内部 `overflow_x`/`overflow_y` 仍按轴生效并在嵌套固定节点处再次重置。节点最终 `border_box` 完全移出视口或任一轴有效裁剪区时 SHALL 保留完整最终几何与树关系，但 `visible = false`。

#### Scenario: 偏移移出与移回视口

- **WHEN** 一个位于视口内的节点被相对偏移到完全位于视口外，随后再把偏移改回使最终水平/垂直边界落入视口内
- **THEN** 移出后的节点保留完整最终 `border_box`/`content_box`，`visible = false`，不生成绘制命令且命中不返回该节点；移回后 `visible = true`，显示命令矩形与命中几何使用同一最终视觉盒与视口裁剪

#### Scenario: 隐藏祖先平移后裁剪后代

- **WHEN** 一个 `Hidden`、`Scroll` 或 `Auto` 容器相对偏移 `(30, 10)`，其边框盒为 `(0, 0, 100, 80)`；滚动容器另具有非零内部逐轴滚动偏移，一个后代设置相对偏移使最终矩形部分越过容器最终边框盒，另一后代完全越过
- **THEN** 容器的最终边框盒为 `(30, 10, 100, 80)` 且自身不因自身溢出被裁剪；非固定后代的最终几何包含祖先逐轴滚动与相对平移，部分越界后代在非 `Visible` 轴的 `clip_rect` 被限制为视口与 `(30, 10, 100, 80)` 的对应轴交集，完全越界后代在任一轴交集无正面积时保留几何但 `visible = false`，显示与命中都不得超出该裁剪区

#### Scenario: 视口外祖先与视口内后代独立判断可见性

- **WHEN** 一个未设置裁剪的祖先被相对偏移或祖先滚动移到视口外，其一个后代又通过相对偏移或滚动回到视口内且无隐藏/滚动裁剪
- **THEN** 祖先自身 `visible = false` 且不参与命中，但后代依据自身最终视觉几何与固定视口裁剪得到 `visible = true`，生成对应显示命令并可被命中

#### Scenario: 固定后代隔离祖先滚动与裁剪

- **WHEN** 具有逐轴 `Scroll`/`Auto` 及非零滚动偏移的相对定位祖先包含一个固定节点，固定节点位于滚动容器边框盒之外但在目标视口内
- **THEN** 固定节点及固定子树不累计祖先任一轴滚动或相对偏移，x/y 裁剪基准同时重置为目标视口，保持 `visible = true` 并可生成显示与命中

#### Scenario: 逐轴裁剪只约束对应轴并合成单个 clip_rect

- **WHEN** 祖先边框盒为 `(0, 0, 100, 100)`，设置 `overflow_x: hidden; overflow_y: visible`，目标视口为 `(0, 0, 320, 200)`，其后代最终边框盒为 `(50, 80, 100, 80)`
- **THEN** x 区间裁剪为 `[0, 100]`，y 区间保持视口 `[0, 200]`，单一 `clip_rect` 为 `(0, 0, 100, 200)`，后代在两轴均有正面积交集且 `visible = true`，其越过祖先底部的部分不在 y 轴被误裁

#### Scenario: 固定节点同时重置两轴裁剪基准

- **WHEN** 外层祖先同时设置 `overflow_x: hidden; overflow_y: scroll` 且有非零两轴滚动，内部固定节点位于该祖先边框盒外但在视口内，并自身设置 `overflow_x: visible; overflow_y: hidden` 包含一个越界后代与一个嵌套固定后代
- **THEN** 固定节点自身的继承裁剪同时重置为目标视口两轴，不受外层任一轴裁剪；其内部后代仅被自身 y 轴裁剪而 x 轴可见，嵌套固定后代再次同时重置两轴裁剪基准

### Requirement: 显示列表与命中统一消费最终视觉几何

`LayoutTree::display_list` SHALL 按最终 `stacking_order` 升序使用最终 `border_box` 与逐轴求交合成的最终 `clip_rect` 输出可见节点。`LayoutTree::hit_test` SHALL 按最终 `stacking_order` 降序仅检查 `visible = true` 且查询点同时位于最终 `clip_rect` 与最终 `border_box` 内的节点。两者 SHALL NOT 在显示或命中阶段重新求解逐轴滚动、相对、粘性、绝对或固定定位，也不得重新计算 `overflow_x`/`overflow_y` 裁剪。

#### Scenario: 显示列表与命中共享最终几何

- **WHEN** 对含多组相对偏移、祖先逐轴滚动偏移与混合轴裁剪祖先的布局树调用 `display_list` 与 `hit_test`
- **THEN** 每个可见节点的绘制命令矩形和裁剪区域分别等于其最终 `border_box` 与逐轴合成的 `clip_rect`，重叠点命中按最终 `stacking_order` 降序返回最上层且几何与显示一致

#### Scenario: 显示与命中共享逐轴合成裁剪

- **WHEN** 祖先设置 `overflow_x: hidden; overflow_y: visible`，其后代在 x 越界但在 y 的视口范围内，另一后代仅 y 越界而 x 在祖先内
- **THEN** 前一后代被 x 裁剪且仅在裁剪外不可命中，y 越界部分仍可显示与命中；后一后代不被该祖先 y 轴误裁，显示列表与命中均使用同一个逐轴合成的最终 `clip_rect`

### Requirement: 相对定位与 z-index 层叠规则独立组合

`position: relative` SHALL NOT 创建层叠上下文，也不得改变任何节点的 `z_index`、`stacking_context` 或 `stacking_order`。显式整数 `z-index` SHALL 继续按既有 `layout-stacking-contexts` 规格创建上下文并参与负/正常/正分组排序；相对偏移、祖先 `overflow_x`/`overflow_y` 的混合模式与逐轴滚动偏移 SHALL ONLY 改变最终视觉几何及对应轴裁剪，不得改变层叠排序。相对偏移、逐轴滚动与 `z-index` 组合时，显示顺序和命中优先级 SHALL 由最终 `stacking_order` 决定，绘制矩形、逐轴合成裁剪与命中范围 SHALL 由最终视觉几何决定。

#### Scenario: 相对定位不改变层叠元数据与顺序

- **WHEN** 对同一含重叠兄弟与嵌套节点的视图仅添加 `position: relative`、各轴 inset 或祖先逐轴滚动偏移，不改变任何 `z-index`
- **THEN** 每个节点的 `z_index`、`stacking_context` 与 `stacking_order` 与无定位零偏移基线逐项一致，仅最终视觉矩形、逐轴裁剪与可见性可能变化

#### Scenario: 偏移与正负 z-index 组合

- **WHEN** 两个位于逐轴滚动祖先内的重叠节点分别使用 `z-index: -1` 与 `z-index: 1`，且各自进行相对偏移，使滚动后的交点位于两者最终矩形内
- **THEN** 显示列表仍按既有负/正常/正分组顺序输出，命中对交点返回 `z-index: 1` 的可见节点，两者绘制和命中分别使用逐轴滚动与相对偏移后的最终矩形与裁剪

#### Scenario: 混合轴裁剪与滚动不改变层叠顺序

- **WHEN** 对同一重叠视图分别将祖先设置为 `overflow_x: hidden; overflow_y: visible`、`overflow_x: visible; overflow_y: scroll` 并传入两轴偏移，不改变任何 `z-index`
- **THEN** 所有节点的 `z_index`、`stacking_context` 与 `stacking_order` 逐项不变，只有对应轴的最终滚动累计、裁剪与可见性发生变化

### Requirement: 非有限与极端偏移保持有限确定性

系统 SHALL 将 `Inset::Px` 与 `Inset::Percent` 中的 `NaN`、正负无穷等非有限值归一化为零偏移，并使用 `f64` 受控中间精度与 `MAX_LAYOUT_EXTENT` 安全上限处理极大有限像素、极大百分比、百分比乘法、祖先逐轴滚动范围、偏移归一化、滚动累计、相对偏移累计与逐轴裁剪区间求交。平移后的矩形坐标 SHALL 允许为负以表达向左/向上位移，但所有最终坐标、边界与偏移 SHALL 保持有限且不超过安全范围，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；任一轴交集无正面积时合成为确定空 `clip_rect` 且 `visible = false`。任何非有限或极端滚动、相对偏移、混合轴裁剪 SHALL NOT 导致 panic、产生无穷/`NaN` 矩形或使重复布局结果不确定。

#### Scenario: 非有限 inset 归一化为零

- **WHEN** 程序化样式对 `Position::Relative` 节点设置 `Inset::Px(f32::NAN)`、`Inset::Px(f32::INFINITY)`、`Inset::Px(f32::NEG_INFINITY)` 或 `Inset::Percent(f32::NAN)` 等非有限值
- **THEN** 对应偏移按零处理，布局不 panic，`relative_offset` 与最终矩形有限，宽高保持非负且 `content_box` 不越出 `border_box`

#### Scenario: 极大有限偏移与百分比安全钳制

- **WHEN** 样式设置接近或超过安全上限的有限 px 偏移、极大正负百分比、多个祖先各自的极大相对偏移，并叠加极大或非有限的逐轴 `ScrollOffset`
- **THEN** 每轴滚动偏移先独立归一化并钳制，解析与累计结果被钳制到安全有限范围，所有最终坐标、偏移与矩形边界保持有限，不出现 `NaN`/无穷、负尺寸或越界内容盒，连续两次布局的偏移、逐轴裁剪、可见性与显示结果逐项相同

#### Scenario: 混合轴极端累计与裁剪保持有限确定

- **WHEN** 相对节点位于多层混合轴 `Visible`/`Hidden`/`Scroll`/`Auto` 祖先内，使用极大或非有限双轴滚动偏移、极端 inset 与零视口，并存在固定子树
- **THEN** 各轴独立归一化、钳制并求交，任一轴空交集产生确定空裁剪，固定子树同时隔离两轴滚动与裁剪；两次布局的节点、几何、裁剪、可见性与显示命令逐项一致且全部有限

### Requirement: 缺省兼容、双后端一致与架构红线

在 position 缺省或 `Static` 且全部 inset 缺省或 `Auto` 时，系统 SHALL 产生零本地与零累计偏移，并保持既有布局几何、裁剪、可见性、显示列表、命中与 CPU/GPU 像素基线不变；单值 `overflow` 与零滚动偏移的既有相对定位场景 SHALL 保持既有 `1.9` 基线。含相对定位与逐轴滚动或混合轴裁剪组合的布局 SHALL 仍生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，两个后端 SHALL 在既有容差内产生一致结果，且单轴裁剪不得误裁另一轴。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 CSS/HTML/JS 解释器、JIT 或 tracing GC。

#### Scenario: 缺省与显式 Static/Auto 基线一致

- **WHEN** 分别使用缺省定位字段、显式 `position: static`、显式 `position: relative` 且四边 `auto` 对既有 `320 x 200` 垂直切片场景执行布局、显示列表、命中与 CPU/GPU 渲染
- **THEN** 全部节点偏移为零，几何、裁剪、可见性、命令、命中与像素输出与改动前基线一致，且 `Static` 与无 inset `Relative` 的最终几何相同

#### Scenario: 相对定位场景双后端一致

- **WHEN** 运行包含正负偏移、祖先逐轴滚动累计、混合轴裁剪与 `z-index` 组合的垂直切片或集成渲染场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的偏移、逐轴裁剪与像素结果，既有缺省与零偏移场景基线不回归

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

#### Scenario: 混合轴相对定位场景 CPU/GPU 一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染相对节点位于混合轴裁剪、逐轴滚动、固定双轴重置与极端偏移场景的同一显示列表
- **THEN** 两后端消费同一 `DisplayList` 并在既有容差内产生一致的最终矩形、单一 `clip_rect`、可见性与像素结果，零偏移基线保持不变

### Requirement: 文档与蓝图记录相对定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录 `position: static|relative|absolute|fixed|sticky` 子集，明确相对定位仍只在最终视觉几何平移节点与后代、相对偏移包含块不因祖先任一轴滚动改变、相对偏移与祖先逐轴滚动偏移共同累计且不回写正常流、单轴裁剪不得误裁另一轴、最终 `clip_rect` 由逐轴条件求交合成、固定节点同时隔离祖先两轴滚动与裁剪，并记录当前版本推进到 `1.11` 与实际通过的验证命令。文档 SHALL 明确四变体 `Overflow`、`overflow_x`/`overflow_y` 逐轴字段、`ScrollOffset` 与滚动容器基础已经实现，仍不包含滚动条、惯性/吸附、滚动事件、完整 CSS 包含块（含 `transform`/`filter`/`contain` 等粘性条件）、自动对齐/自动外边距、完整 shrink-to-fit、变换、`clip-path`、grid、文本与增量布局；不得把本轮描述为完整 CSS 定位或滚动系统，也不得继续声称分轴 `overflow` 尚未实现。

#### Scenario: 文档能力与真实证据一致

- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档一致说明相对定位以未滚动父节点正常流内容盒/根目标视口为参照、只在最终视觉几何累计逐轴滚动与相对偏移、逐轴裁剪合成单一 `clip_rect`、绝对与固定及粘性定位各自独立求解、固定节点同时隔离祖先两轴滚动与裁剪，蓝图成熟度与版本为 `1.11`，所有测试数字与命令均来自实际运行结果

#### Scenario: 相对定位文档记录逐轴溢出边界且无过期声明

- **WHEN** 核对语言、几何、架构、蓝图与验证文档中的相对定位和溢出能力声明
- **THEN** 文档明确 `overflow_x`/`overflow_y` 已实现、相对定位不回写正常流、祖先逐轴滚动只在最终视觉累计、单轴裁剪不误裁另一轴、固定双轴重置与 `1.11` 版本；仍列明滚动条、惯性/吸附、滚动事件、完整 CSS 定位与滚动耦合、`clip-path`、grid 与增量布局未实现，且不再把分轴溢出列入未实现能力
