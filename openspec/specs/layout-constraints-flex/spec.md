# layout-constraints-flex Specification

## Purpose
定义下一阶段布局系统的像素约束与单行 flex 契约：在保持既有布局树、绘制、命中与组件行为兼容的前提下，补充统一外边距、尺寸约束、主轴增长/收缩、主轴分布与交叉轴对齐的确定性语义。

## Requirements

### Requirement: 样式模型公开新增布局属性

系统 SHALL 在 `rgui_lang::Style` 增加 `margin`、`min_width`、`max_width`、`min_height`、`max_height`、`flex_grow`、`flex_shrink`、`flex_basis`、`justify_content`、`align_items` 字段，并由 `rgui_lang` 重导出 `FlexBasis`、`JustifyContent`、`AlignItems` 公开枚举。

#### Scenario: 构造带约束与弹性属性的样式
- **WHEN** 调用方使用公开字段与枚举构造 `Style`
- **THEN** 新字段可读可写，`FlexBasis` 支持 `Auto`/`Px`，`JustifyContent` 支持六种关键字，`AlignItems` 支持 `Stretch`/`FlexStart`/`FlexEnd`/`Center`，且原有字段与派生能力保持可用

### Requirement: 样式级联逐字段覆盖新布局属性

系统 SHALL 使 `Style::apply_over` 对全部新增字段按“后匹配规则覆盖前匹配规则”逐字段合并；`FlexBasis::Auto` SHALL 能覆盖先前的像素基值，未声明字段继续沿用前值。

#### Scenario: 后续规则覆盖弹性基值与对齐
- **WHEN** 基础样式设置 `flex_basis: Some(FlexBasis::Px(120.0))`、`justify_content: Some(JustifyContent::Center)`，覆盖样式设置 `flex_basis: Some(FlexBasis::Auto)` 与空 `justify_content`
- **THEN** 合并结果的 `flex_basis` 为 `Some(FlexBasis::Auto)`，`justify_content` 保留基础样式的 `Center`，其余新增字段按相同规则独立覆盖

### Requirement: style! 编译期接受静态布局子集

`style!` SHALL 在编译期接受 `margin`、`min-width`/`max-width`/`min-height`/`max-height`、`flex-grow`、`flex-shrink`、`flex-basis`、`justify-content` 与 `align-items`。`margin` 的长度值域仍为非负有限 ASCII 十进制像素且可带 `px`；四向 `min/max` 的值域扩展为非负有限 ASCII 十进制数字，后缀可为空、`px` 或 `%`，分别展开为 `Some(Length::Px(f32))` 与 `Some(Length::Percent(f32))`；权重为非负有限数字且无单位，`flex-basis` 另接受 `auto`，但继续只接受像素值。同规则内重复声明以最后声明为准，宏不得生成运行期解析路径。

#### Scenario: 展开全部合法新增声明
- **WHEN** 在 `style!` 中声明非负像素 `margin`、像素或百分比四向 `min/max`、非负无单位 `flex-grow`/`flex-shrink`、`flex-basis: auto` 或像素值、合法对齐关键字
- **THEN** 宏成功展开为包含对应 `Length`、其他公开枚举与数值的 `Style` 字面量，百分比约束保留 `Length::Percent`，同规则内重复声明以最后声明为准

### Requirement: style! 编译期拒绝非法布局声明

`style!` SHALL 在编译期拒绝新增布局属性中的负数、非有限值、未知单位、单位函数、非法关键字、缺少值、额外 token 与未知属性；`margin`、`flex-basis`、`border-width` 与 `border-radius` 的百分比声明 SHALL 继续编译失败，四向 `min/max` 的 `auto` 与 `calc()` SHALL 编译失败。宏不得为非法声明生成可执行样式或回退到运行期解析。

#### Scenario: 非法声明产生编译失败
- **WHEN** `style!` 收到 `margin: -1px`、`margin: 50%`、`min-width: -5%`、`min-width: auto`、`max-height: calc(50%)`、`flex-grow: 1px`、`flex-basis: 50%`、`justify-content: calc(1px)` 或 `align-items: baseline`
- **THEN** 编译失败并给出对应声明错误，不生成可执行样式

### Requirement: 缺省新增属性保持现有兼容行为

系统 SHALL 采用以下缺省语义：`margin` 与 `min-width`/`min-height` 为 `0px`，`max-width`/`max-height` 无上限，`flex-grow` 为 `0`，`flex-shrink` 为 `0`，`flex-basis` 为 `auto`，`justify-content` 为 `flex-start`，`align-items` 为 `stretch`；其中 `flex-shrink = 0` 是保留当前允许溢出不自动收缩的兼容裁决。

#### Scenario: 未设置新属性时不改变旧布局
- **WHEN** 使用既有样式与现有 `320 x 200` 垂直切片场景执行布局与渲染
- **THEN** 根、面板、标签和按钮的边框坐标保持原基线，默认不触发增长或收缩，`stretch` 仅延续原有的交叉轴占满行为

### Requirement: 非法与极端布局数值有限化

系统 SHALL 将程序化样式中的 `Length::Px`、`Length::Percent`、margin、约束与 flex 权重归一化：`NaN`、正负无穷或负数按 `0.0`，极大有限值钳制到 `MAX_LAYOUT_EXTENT`；百分比解析使用 `f64` 中间量，解析结果同样有限钳制。显式非法 `max-*` SHALL NOT 静默变为无上限。所有布局结果 SHALL 仅含有限坐标与非负宽高。

#### Scenario: 非有限与溢出输入安全完成布局
- **WHEN** 直接构造的 `Style` 向 margin、`Length::Px` 或 `Length::Percent` 的 min/max、flex 权重和尺寸传入 `NaN`、无穷、负值或足以溢出的极大有限值，容器包含零尺寸或空子项
- **THEN** 归一化后布局正常终止，所有节点坐标有限、宽高非负、内容盒不越出边框盒，不出现 panic、无穷或 `NaN`，相同输入重复计算结果一致

### Requirement: min/max 使用闭区间且 min 优先

系统 SHALL 对每个轴的最终边框盒尺寸应用解析后的闭区间约束；四向 `min/max` 接受 `Length::Px` 与 `Length::Percent`，百分比 SHALL 相对包含块同一物理轴解析，根节点相对目标视口解析，解析顺序与 `box-sizing` 转换顺序一致，均为先转换候选边框盒再应用约束。未设置最大值时有效上界为 `MAX_LAYOUT_EXTENT`；当 `max < min` 时 SHALL 以 `min` 为最终下界并令有效上界不小于下界，使结果等于 `min`。约束 SHALL 作用于根尺寸、显式尺寸、固有尺寸与 flex 候选尺寸。

#### Scenario: 最大值小于最小值时最小值获胜
- **WHEN** 节点声明 `min-width: 80px` 与 `max-width: 20px`，并分别使用自动宽度和显式宽度参与布局；另一节点在内容宽 `200px` 的父容器中声明 `min-width: 50%` 与 `max-width: 20px`
- **THEN** 前两场景的边框宽度均为 `80px`；百分比约束场景先解析 `min-width` 为 `100px`，在 `max < min` 时仍以 `100px` 获胜，不会出现空区间、负尺寸或回退到 `20px`

#### Scenario: 百分比约束在 ContentBox 转换后约束边框盒
- **WHEN** 父容器内容宽 `300px`，子项设置 `box-sizing: content-box; width: 100px; padding: 10px; max-width: 50%`
- **THEN** 子项先将显式宽度转换为 `120px` 边框盒候选，再以父内容宽度 `50%` 即 `150px` 作为上界，最终边框宽为 `120px`；将 `max-width` 改为 `30%` 后最终边框宽被钳到 `90px`

### Requirement: margin 占位但不进入内容盒

系统 SHALL 将 `margin` 作为四边统一的外边距：节点外框尺寸为边框尺寸加 `2 * margin`，相邻子项解析后的主轴间距位于外框之间，子项边框盒相对外框四边内缩 `margin`；`margin` SHALL NOT 计入 `content_box` 或作为可伸缩尺寸。百分比尺寸与 `box-sizing` 转换只改变边框盒，不改变 margin 的像素外扩语义。

#### Scenario: 外边距参与占位并隔离绘制内容
- **WHEN** 行容器包含两个各带 `margin: 8px` 的子项并设置 `column-gap: 12px`，其中一个子项还设置 `width: 50%`
- **THEN** 两子项边框盒之间相距 `12 + 8 + 8 = 28px`，百分比宽度只解析为该项边框盒尺寸，内容盒仍仅按自身 `padding` 收缩，背景与边框不覆盖 margin 区域

### Requirement: 根节点应用 margin 与视口尺寸规则

系统 SHALL 使根节点 margin 为 `m` 时边框盒原点位于 `(m, m)`；未显式设置某轴尺寸时自动边框尺寸为该轴 `max(0, target_axis - 2 * m)` 再应用该轴解析后的 `min/max`；显式 `Length` 尺寸 SHALL 相对目标视口对应物理轴解析，再按 `box_sizing` 转换为边框盒候选并应用 `min/max`，且不再扣减 margin。`clip_rect` 与目标视口 SHALL 保持 `(0, 0, target_width, target_height)`。

#### Scenario: 根外边距与显式百分比尺寸并存
- **WHEN** 目标视口为 `320x200` 且根节点设置 `margin: 16px`，分别使用自动尺寸与 `width: 50%` 显式宽度
- **THEN** 根边框原点均为 `(16, 16)`，自动宽度为 `288px`，显式百分比宽度为视口 `320px` 的 `50%` 即 `160px` 且不减去两侧 margin，裁剪区域仍为完整视口

#### Scenario: 根外边距与显式尺寸并存
- **WHEN** 目标视口为 `320x200` 且根节点分别使用自动尺寸与显式宽度并设置 `margin: 16px`
- **THEN** 根边框原点均为 `(16, 16)`，自动宽度为 `288px`，显式宽度仅受 min/max 约束而不减去两侧 margin，裁剪区域仍为完整视口

### Requirement: 固有尺寸纳入 margin、约束与 flex-basis

系统 SHALL 保留现有固有尺寸递归形状，并将子项 margin 与 `min/max` 纳入贡献。父主轴固有贡献按 `flex-basis: Px`、显式主轴 `Length`、递归固有尺寸的优先级取值；交叉轴贡献取显式交叉 `Length` 或递归固有尺寸并忽略 flex-basis 与 stretch。无确定包含块时，百分比宽高与百分比 `min-*` SHALL 按 `0` 贡献，百分比 `max-*` SHALL 不施加约束，百分比间距 SHALL 贡献 `0`；像素间距按物理轴分别以 `column_gap.or(gap)` 参与宽度、以 `row_gap.or(gap)` 参与高度，既有自身 `2 * padding` 与显式 `ContentBox` 转换规则保持不变。

#### Scenario: 带外边距和基值的子项增大父固有尺寸
- **WHEN** 父容器未显式设置主轴尺寸，子项设置像素 `flex-basis`、`margin` 或 `min/max`；另有自动父容器包含百分比宽度、百分比 `min-width`、百分比 `max-width` 与百分比间距的子项
- **THEN** 像素场景的父主轴固有尺寸反映经约束后的边框尺寸加两侧 margin；百分比场景在无包含块测量中按零贡献且不因百分比 `max-*` 收缩，取得确定包含块后再正常解析百分比

### Requirement: flex 主轴基准按确定优先级求解

系统 SHALL 对每个子项按 `flex-basis` 求主轴基础值：`Px` 直接使用归一化像素值并继续按边框盒基值解释；`Auto` 优先使用显式主轴 `Length`（百分比相对容器内容盒解析，`ContentBox` 先转换为边框盒候选），否则使用递归固有主轴尺寸；随后应用子项主轴解析后的 `min/max` 得到初始假设边框尺寸。`flex-basis: Px` SHALL 覆盖主轴 `width`/`height`，且不覆盖交叉轴尺寸；`box_sizing` SHALL NOT 改变本轮 `flex-basis: Px` 的边框盒基值语义。

#### Scenario: 像素基值覆盖显式主轴尺寸
- **WHEN** 行容器子项同时设置 `width: 100px` 与 `flex-basis: 60px`；另一子项设置 `box-sizing: content-box; width: 100px; padding: 10px; flex-basis: auto`
- **THEN** 前者的主轴基准为 `60px` 而非 `100px`，交叉轴仍读取该子项的高度或递归固有高度；后者 `flex-basis: auto` 回退到转换后的 `120px` 边框盒候选，再应用主轴 `min/max`

### Requirement: 主轴自由空间扣除 margin 与 gap

系统 SHALL 以容器内容盒主轴尺寸减去相邻项解析后的主轴间距与所有子项外框主轴尺寸计算自由空间；`Row` 使用 `column_gap`，`Column` 使用 `row_gap`，具体轴未声明时回退 `gap`，均未声明时为 `0`。零子项不消耗间距，`margin` 与任何行列间距 SHALL NOT 参与 grow/shrink 权重。

#### Scenario: 两个带 margin 的子项计算自由空间
- **WHEN** Row 内容主轴宽为 `300px`，两个子项的初始边框宽均为 `80px`、margin 均为 `10px`，容器设置 `column-gap: 20px` 且另设不影响主轴的 `row-gap: 50px`
- **THEN** 初始自由空间为 `300 - 20 - 2 * (80 + 20) = 80px`，`row-gap` 不参与 Row 主轴自由空间，margin 不从任何子项尺寸中扣除

### Requirement: flex-grow 按比例增长并冻结上限项

系统 SHALL 仅在正自由空间且存在未冻结的正 `flex-grow` 子项时按权重比例分配剩余空间，候选尺寸随后应用主轴 min/max；命中最大值或无法继续增长的项 SHALL 冻结，剩余空间只重分配给未冻结项，并在存在未分配剩余时留给 `justify-content`。

#### Scenario: 一个子项触及 max 后其余子项继续增长
- **WHEN** 正自由空间充足，两个子项 `flex-grow` 相同，其中第一个 `max-width` 只能再增长 `20px`
- **THEN** 第一子项增长到 `max-width` 后冻结，剩余正空间继续分配给第二子项，第一子项不突破约束

### Requirement: flex-shrink 按缩放权重收缩并冻结下限项

系统 SHALL 仅在负自由空间且存在未冻结的正 `flex-shrink`、初始假设主轴边框尺寸大于零的子项时收缩；每轮权重为 `flex_shrink * 初始假设主轴边框尺寸`，候选尺寸应用主轴 min/max，命中最小值的项冻结并把剩余负空间重分配给未冻结项；零权重项不收缩。

#### Scenario: 显式启用收缩并触及 min-width
- **WHEN** 行容器空间不足，两个子项初始宽为 `120px` 和 `80px`，`flex-shrink` 均大于零且第一子项 `min-width: 100px`
- **THEN** 第一子项最多收缩到 `100px` 后冻结，剩余负空间由第二子项承担，未启用收缩的子项保持原尺寸并允许溢出

### Requirement: 弹性分配迭代有界且保留溢出

系统 SHALL 使用确定顺序与 `f64` 中间计算执行增长或收缩迭代，最多按子项数量终止，并将最终尺寸保存为有限 `f32`；当全部可伸缩项权重为零或全部冻结后仍存在负自由空间时，系统 SHALL 保留溢出并继续布局，不得产生负宽高、死循环或非有限值。

#### Scenario: 全部权重为零或全部触底后溢出
- **WHEN** 容器小于子项总外框且所有 `flex-shrink` 为 `0`，或所有正收缩项均触及 `min` 约束
- **THEN** 分配循环有限次结束，子项保持合法尺寸并允许越过内容盒末端，最终自由空间为负值供后续对齐使用

### Requirement: justify-content 计算正自由空间分布

系统 SHALL 在主轴自由空间为正时按 `justify-content` 定位外框：`flex-start` 从起点开始，`flex-end` 起始偏移为自由空间，`center` 为一半；`space-between` 将余量放入相邻项间，`space-around` 为每项两侧均分槽位余量，`space-evenly` 均分所有间隙；相邻项始终保留解析后的主轴间距并叠加额外余量。`Row` 的基础主轴间距取 `column_gap`，`Column` 取 `row_gap`，具体轴未声明时回退 `gap`。

#### Scenario: 多子项使用 space-between 与 space-evenly
- **WHEN** Row 内容盒宽 `300px`，三个外框宽均为 `50px` 的子项、`column-gap: 10px`，分别设置 `space-between` 与 `space-evenly`
- **THEN** `space-between` 的首尾贴边且每对相邻外框额外间距为 `35px`，`space-evenly` 的首端、项间和末端额外间距均为 `12.5px`，两者相邻基础间距均保留 `10px`

### Requirement: justify-content 处理非正自由空间与少子项退化

系统 SHALL 在自由空间小于等于零时对 `flex-start` 使用零偏移、`flex-end` 使用原始自由空间、`center` 使用一半自由空间，并将 `space-between` 回退为 `flex-start`、`space-around`/`space-evenly` 回退为 `center`；单子项的 `space-between` 等价 `flex-start`，`space-around`/`space-evenly` 等价居中。

#### Scenario: 负自由空间 center 产生首端溢出
- **WHEN** 容器内容主轴宽 `100px`，两个子项外框总宽 `140px` 且 `justify-content: center`
- **THEN** 两个子项整体向首端偏移 `20px`，首个外框起点为内容起点减 `20px`，仍允许有限负坐标并由视口裁剪决定可见性

### Requirement: align-items stretch 拉伸未设显式交叉尺寸项

系统 SHALL 在解析后的 `align-items` 为 `stretch` 且子项未设置显式交叉轴尺寸时，将交叉边框尺寸设为 `max(0, container_content_cross - 2 * margin)` 后再应用交叉轴 min/max；若最大值将该拉伸结果钳小，子项 SHALL 保持交叉轴起点对齐，显式交叉尺寸项不得被拉伸。

#### Scenario: stretch 项被 max-height 钳制
- **WHEN** 行内容盒高 `200px`，未设置高度的子项 `margin: 10px`、`max-height: 60px`，父级 `align-items: stretch`
- **THEN** 子项高度被钳制为 `60px`，边框盒交叉轴起点仍为内容起点加 `10px`，不会因剩余空间而自动居中

### Requirement: align-items 非拉伸模式按外框定位

系统 SHALL 对非 stretch 项及 stretch 下显式尺寸项按外框尺寸定位：`flex-start` 对齐内容起点，`flex-end` 使外框终点贴合内容终点，`center` 使用内容交叉空间与外框差值的一半；边框盒起点再加 margin，允许有限负坐标但不得产生负宽高或父容器裁剪。

#### Scenario: 超尺寸子项使用 center 溢出
- **WHEN** 列内容盒宽 `100px`，子项显式宽 `160px`、`margin: 0`，父级 `align-items: center`
- **THEN** 子项边框起点为内容起点减 `30px`，宽度保持 `160px`，子项不被父容器裁剪，仅受视口裁剪约束

### Requirement: 布局树、绘制与命中共用最终几何

系统 SHALL 将主轴与交叉轴求解后的最终 `border_box` 交给现有递归建树链路；`content_box` 继续由最终边框盒和 `padding` 经有限钳制得到，可见性、`clip_rect`、层叠顺序、来源路径与节点顺序 SHALL 保持不变；显示列表与 `hit_test` SHALL 继续共享同一份布局树几何且不新增父容器裁剪。

#### Scenario: 带约束与对齐的节点绘制和命中一致
- **WHEN** 对包含 margin、flex 增长和交叉轴对齐的视图执行 `compute_layout`，再由同一布局树生成显示列表并测试子项中心点
- **THEN** 绘制命令矩形等于节点 `border_box`，裁剪区域等于节点有效 `clip_rect`，命中测试返回该子项且不使用另一套几何

### Requirement: 保持依赖边界与旧渲染行为兼容

系统 SHALL 不增加第三方依赖、反向边、循环依赖、`unsafe`、运行期 CSS/HTML/JS 解析器、JIT 或 tracing GC；缺省新属性时现有布局坐标、显示列表、命中、组件与运行期行为 SHALL 保持不变，CPU 与 GPU 垂直切片 `320x200` 输出 SHALL 继续逐像素一致且匹配既有 PNG 基线。

#### Scenario: 回归基线与依赖策略通过
- **WHEN** 运行现有布局、显示列表、命中、组件、运行期、依赖策略与 CPU/GPU 垂直切片测试
- **THEN** 旧场景无坐标、命令、命中或像素回归，工作区 DAG 与后端口隔离不变，新属性场景也不产生后端差异

### Requirement: 文档与验证证据记录迭代边界

系统 SHALL 更新语言子集、布局几何、架构、蓝图第 6.1 与 6.4 节及验证记录，明确新增 `Length` 百分比约束、`box-sizing` 转换、独立行列间距与 `gap` 回退、程序化 `Style` API 迁移、固有尺寸无包含块限制、`flex-shrink = 0` 兼容差异及剩余差距，并记录格式、Clippy、测试、依赖策略、OpenSpec 校验、安全/代码审查及桌面与移动视口渲染证据；未实际运行通过的结论不得记为已完成。

#### Scenario: 文档与真实验证结果一致
- **WHEN** 本轮实现完成后检查文档、蓝图与验证记录
- **THEN** 文档描述的能力、API 迁移和限制与通过的命令、测试结果、像素基线和视口截图证据一致，不宣称已经完成完整 flex、`calc()`、`auto` 约束、grid、滚动或增量布局
