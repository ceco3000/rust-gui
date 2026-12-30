# layout-relative-positioning Specification

## Purpose

在既有相对定位契约上纳入 `Position::Sticky` 公开变体：扩展公开类型与编译期语法，保持相对偏移只服务 `Position::Relative`，明确粘性视觉位移与相对偏移在最终几何阶段分离，并更新定位元数据与迭代边界。

## MODIFIED Requirements

### Requirement: Position 与 Inset 类型公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`，`Inset` SHALL 支持 `Debug + Clone + Copy + PartialEq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段，五个字段缺省均为 `None`，`Style` 保持 `Default + Clone + PartialEq`。`Style::apply_over` SHALL 对五个字段分别使用 `other.field.or(self.field)` 逐字段覆盖，不改变 `Length` 的非负契约或其他样式字段。

#### Scenario: 从根模块构造与匹配 Position 和 Inset
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 与 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky`、`Inset::Auto`、`Inset::Px(-4.5)` 与 `Inset::Percent(25.0)`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段均为 `None`，`Length::Px(-1.0)` 仍不属于合法非负长度语义

#### Scenario: 显式值覆盖而 None 保留旧值
- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `Some(Position::Static)`、`Some(Position::Absolute)`、`Some(Position::Fixed)`、`Some(Position::Sticky)`、`Some(Inset::Auto)` 与 `None`
- **THEN** 显式值分别覆盖为 `Static`、`Absolute`、`Fixed`、`Sticky` 或 `Auto`，`None` 保留原字段值，五个字段之间互不串扰且其他样式字段保持不变

### Requirement: style! 编译期接受静态 position 与有符号 inset

`style!` SHALL 在编译期接受大小写敏感的 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`；既有有符号 `top`/`right`/`bottom`/`left` 的 `auto` 或可选符号数值长度语法 SHALL 保持不变。数值部分 SHALL 允许可选前导 `+` 或 `-`、至少一个 ASCII 数字、至多一个小数点，并可选以 `px` 或 `%` 结尾；无单位数字 SHALL 按 `px` 解释。合法值 SHALL 直接展开为 `Position`/`Inset` 公开枚举字面量，同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空 `position` 值、错误大小写、附带额外 token 的值与未知关键字 SHALL 编译失败并给出包含 `position` 语境的声明错误。

#### Scenario: 展开合法定位声明
- **WHEN** 在 `style!` 中声明 `position: relative`、`position: static`、`position: absolute`、`position: fixed`、`position: sticky`、`top: auto`、`right: +12px`、`bottom: -1.5`、`left: -25%`、`top: 007px`、`right: .5%`，并在同一规则中重复声明同一属性
- **THEN** 宏成功展开为对应的 `Some(Position::...)` 与 `Some(Inset::...)` 字面量，`absolute` 展开为 `Position::Absolute`，`fixed` 展开为 `Position::Fixed`，`sticky` 展开为 `Position::Sticky`，裸数字按 `Px` 展开，零值按数值零规范化，重复声明以最后一次为准

#### Scenario: 非法定位声明编译失败
- **WHEN** `style!` 收到空 `position` 值、`position: STICKY`、`position: Sticky`、`position: RELATIVE`、`position: ABSOLUTE`、`position: FIXED`、`position: relative extra`、`position: sticky extra`、`position: stickyx`、`position: STICKY-CUSTOM`、未知关键字，或收到空 inset 值、`AUTO`、`calc(10px)`、`1em`、`1rem`、`1vw`、`1e2px`、`1_000px`、`0x10`、`10 px`、`+ 10px`、`1.2.3px`、`NaN`、`infinite`、超出有限 `f32` 的数字与附带额外 token 的值
- **THEN** 编译失败并给出包含对应属性语境的声明错误，不生成可执行样式规则

### Requirement: 相对偏移按方向、同轴优先级与包含块解析

系统 SHALL 在 `Position::Static`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky` 或 position 缺省时忽略全部 inset，并把本地相对偏移解析为零。系统 SHALL 仅在 `Position::Relative` 时逐轴解析相对偏移：`top` 有效值产生向下位移、`bottom` 有效值产生向上位移、`left` 有效值产生向右位移、`right` 有效值产生向左位移，负值反向；同一轴同时存在有效值时 `top` SHALL 优先于 `bottom`，`left` SHALL 优先于 `right`。`Inset::Auto` 与缺省值 SHALL 均视为未指定，使该侧回退到同轴另一侧，两侧都未指定时该轴偏移为零。百分比 inset 的横轴 SHALL 参照包含块宽度、纵轴 SHALL 参照包含块高度；非根相对节点的包含块为父节点正常流 `content_box`，根节点的包含块为目标视口，零尺寸包含块 SHALL 解析为零百分比偏移。绝对定位、固定定位与粘性定位节点对同一组 inset 分别采用独立的绝对定位包含块、目标视口包含块或粘性逐轴求解规则，不得改写为相对偏移；其中粘性节点的 `relative_offset` SHALL 恒为 `(0, 0)`。

#### Scenario: 四方向与负值产生预期平移
- **WHEN** 四个同等尺寸的相对定位节点分别设置 `top: 10px`、`bottom: 10px`、`left: 10px` 与 `right: 10px`，并再测试对应 `-10px`
- **THEN** 本地相对偏移分别为 `(0, 10)`、`(0, -10)`、`(10, 0)` 与 `(-10, 0)`，对应负值则反向为 `(0, -10)`、`(0, 10)`、`(-10, 0)` 与 `(10, 0)`

#### Scenario: 同轴优先级与 Auto 回退
- **WHEN** 一相对节点同时声明 `top: 30px; bottom: 10px; left: 40px; right: 20px`，另一相对节点声明 `top: auto; bottom: 10px; left: auto; right: 20px`，第三节点声明四边均为 `auto` 或未设置
- **THEN** 第一节点本地相对偏移为 `(40, 30)`，第二节点为 `(-20, -10)`，第三节点为 `(0, 0)`，且 `Position::Static`、`Position::Absolute`、`Position::Fixed` 或 `Position::Sticky` 节点即使带有非零 inset 也不产生相对偏移

#### Scenario: 百分比参照父内容盒与根视口
- **WHEN** 一个内容盒为 `200 x 100` 的父节点包含设置 `left: 50%; top: 25%; right: -10%; bottom: -20%` 的 `Relative` 子节点，且根节点设置 `left: 10%; top: 10%`，目标视口为 `320 x 200`
- **THEN** 子节点本地相对偏移按父内容盒得到 `(100, 25)`，同轴优先级以 `left`/`top` 为准；根节点本地相对偏移按视口得到 `(32, 20)`，父节点相对偏移不改变该百分比参照尺寸

### Requirement: LayoutNode 公开归一化定位元数据与最终视觉几何

`LayoutNode` SHALL 公开归一化后的 `position: Position` 与本地像素偏移 `relative_offset: Point`。`position` 在缺省或 `None` 时为 `Position::Static`，否则保留有效值，包括 `Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`；`relative_offset` SHALL 只表示 `Position::Relative` 节点自身 inset 解析后的偏移，不包含祖先累计偏移，并在 `Position::Static`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky` 时恒为 `(0, 0)`。`LayoutNode::border_box` 与 `content_box` SHALL 表示应用正常流、绝对定位、固定定位与粘性局部位移求解，并按规则叠加允许的相对偏移与祖先粘性视觉位移后的最终视觉几何；粘性位移不得通过 `relative_offset` 重复计入，固定节点及其固定子树不得累计固定节点之上的祖先相对偏移或粘性视觉位移；`content_box` SHALL 继续由最终 `border_box` 按 padding 内缩得到，宽高非负且不越出边框盒。

#### Scenario: 查询本地偏移与最终累计几何
- **WHEN** 根、父、子三层均为 `Relative` 并分别具有本地偏移 `(5, 0)`、`(10, 20)` 与 `(-3, 4)`，并另外查询一个位于相对祖先内的 `Absolute` 节点与一个位于相对祖先内的 `Fixed` 节点
- **THEN** 三个相对节点的 `relative_offset` 分别为 `(5, 0)`、`(10, 20)` 与 `(-3, 4)`，不包含祖先累计；最终矩形分别累计对应偏移；绝对节点的 `position` 为 `Absolute`、`relative_offset` 为 `(0, 0)`，最终矩形同时包含绝对定位求解与祖先相对累计；固定节点的 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终矩形由视口求解产生且不累计固定节点之上的祖先偏移

#### Scenario: 静态节点与无 inset 相对节点元数据确定
- **WHEN** 一节点缺省 position 且带有非零 inset，另一节点声明 `position: relative` 但四边均为 `auto`
- **THEN** 两者 `position` 分别为 `Static` 与 `Relative`，`relative_offset` 均为 `(0, 0)`，最终几何与正常流几何一致

#### Scenario: 固定节点元数据确定
- **WHEN** 一节点声明 `position: fixed` 并带有非零 inset，位于具有相对偏移的祖先内
- **THEN** 其 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终几何与视口求解一致且不累计祖先相对偏移

#### Scenario: 绝对定位节点元数据与最终几何
- **WHEN** 一个节点声明 `position: absolute`，不指定 inset 并使用自身固有尺寸，同时位于具有非零相对偏移的祖先内
- **THEN** 其 `position` 为 `Absolute`、`relative_offset` 为 `(0, 0)`，最终几何保留绝对定位求解结果并叠加祖先相对偏移，绝对求解结果不被表示为本地相对偏移

#### Scenario: 固定定位节点元数据与最终几何
- **WHEN** 一个节点声明 `position: fixed` 并使用视口 inset，同时位于具有非零相对偏移的祖先内
- **THEN** 其 `position` 为 `Fixed`、`relative_offset` 为 `(0, 0)`，最终几何保留视口求解结果且不累计祖先相对偏移

#### Scenario: 粘性节点元数据与最终视觉位移
- **WHEN** 一个节点声明 `position: sticky` 并具有非零 inset，在视口与父内容盒约束下产生视觉位移，同时位于具有相对偏移的祖先内
- **THEN** 其 `position` 为 `Sticky`、`relative_offset` 恒为 `(0, 0)`，最终 `border_box`/`content_box` 包含粘性位移与允许的祖先视觉移位，正常流矩形与父级尺寸保持未移位结果

### Requirement: 文档与蓝图记录相对定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录 `position: static|relative|absolute|fixed|sticky` 子集，明确相对定位仍只在最终视觉几何平移节点与后代、相对偏移不参与绝对、固定与粘性定位求解，粘性节点保持正常流参与并由独立规格约束逐轴视觉位移，并记录当前版本推进到 `1.9` 与实际通过的验证命令。文档 SHALL 明确五变体 `Position`、`style!` 的 `sticky` 语法与粘性视觉位移规则，不得再把粘性定位写成未实现；完整 CSS 包含块（含 `transform`/`filter`/`contain` 等粘性条件）、自动对齐/自动外边距与完整 shrink-to-fit、变换、滚动、分轴 `overflow`、grid、文本与增量布局等能力仍未实现，不得把本轮描述为完整 CSS 定位系统。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档一致说明相对定位继续以父节点正常流内容盒/根目标视口为参照且不回写正常流，绝对定位按最近定位祖先包含块独立求解，固定定位始终以目标视口为包含块并隔离祖先偏移与隐藏裁剪，粘性定位保持正常流参与并只在最终视觉几何应用逐轴位移，蓝图成熟度与版本 `1.9`、所有测试数字与命令均来自实际运行结果
