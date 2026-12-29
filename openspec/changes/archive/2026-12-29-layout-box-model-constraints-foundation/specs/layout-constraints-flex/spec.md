# layout-constraints-flex Specification

## MODIFIED Requirements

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

### Requirement: justify-content 计算正自由空间分布

系统 SHALL 在主轴自由空间为正时按 `justify-content` 定位外框：`flex-start` 从起点开始，`flex-end` 起始偏移为自由空间，`center` 为一半；`space-between` 将余量放入相邻项间，`space-around` 为每项两侧均分槽位余量，`space-evenly` 均分所有间隙；相邻项始终保留解析后的主轴间距并叠加额外余量。`Row` 的基础主轴间距取 `column_gap`，`Column` 取 `row_gap`，具体轴未声明时回退 `gap`。

#### Scenario: 多子项使用 space-between 与 space-evenly
- **WHEN** Row 内容盒宽 `300px`，三个外框宽均为 `50px` 的子项、`column-gap: 10px`，分别设置 `space-between` 与 `space-evenly`
- **THEN** `space-between` 的首尾贴边且每对相邻外框额外间距为 `35px`，`space-evenly` 的首端、项间和末端额外间距均为 `12.5px`，两者相邻基础间距均保留 `10px`

### Requirement: 文档与验证证据记录迭代边界

系统 SHALL 更新语言子集、布局几何、架构、蓝图第 6.1 与 6.4 节及验证记录，明确新增 `Length` 百分比约束、`box-sizing` 转换、独立行列间距与 `gap` 回退、程序化 `Style` API 迁移、固有尺寸无包含块限制、`flex-shrink = 0` 兼容差异及剩余差距，并记录格式、Clippy、测试、依赖策略、OpenSpec 校验、安全/代码审查及桌面与移动视口渲染证据；未实际运行通过的结论不得记为已完成。

#### Scenario: 文档与真实验证结果一致
- **WHEN** 本轮实现完成后检查文档、蓝图与验证记录
- **THEN** 文档描述的能力、API 迁移和限制与通过的命令、测试结果、像素基线和视口截图证据一致，不宣称已经完成完整 flex、`calc()`、`auto` 约束、grid、滚动或增量布局
