# layout-flex-wrap Specification

## MODIFIED Requirements

### Requirement: 按初始外框主轴尺寸与 gap 贪心换行

系统 SHALL 在 `Wrap` 与 `WrapReverse` 下先按既有规则计算每个子项的初始主轴边框尺寸、外边距、主轴 `min/max` 钳制与外框尺寸，其中显式百分比主轴尺寸 SHALL 相对容器内容盒同一物理轴解析，`ContentBox` 显式尺寸 SHALL 先转换为边框盒候选值。随后系统 SHALL 按稳定视觉顺序单次前向扫描分组，并使用解析后的主轴间距：`Row` 使用 `column_gap`，`Column` 使用 `row_gap`，具体轴未声明时回退 `gap`，均未声明时为 `0`。行已非空且 `current_outer + main_gap + item_outer > content_main_size` 时 SHALL 换行；行内 `main_gap` 只计入相邻子项之间。首个超宽子项 SHALL 无条件进入空行，不得产生空行或死循环。

#### Scenario: 精确贴合不换行、超出后换行
- **WHEN** Row 内容宽 `180px`、`gap: 10px`、`flex-wrap: wrap`，四个子项初始外框宽依次为 `40px`、`40px`、`100px`、`40px` 且 `flex-grow`/`flex-shrink` 均不影响分组
- **THEN** 第一行为前两项（`40 + 10 + 40 = 90 <= 180`，加入第三项将得到 `200 > 180`），第二行为后两项（`100 + 10 + 40 = 150 <= 180`）

#### Scenario: 独立主轴间距参与换行且物理轴映射正确
- **WHEN** Row 内容宽 `180px`、`column-gap: 30px`、`flex-wrap: wrap`，两个初始外框宽均为 `80px` 的子项；另一个 Column 内容高 `180px`、`row-gap: 30px`、`flex-wrap: wrap`，两个初始外框高均为 `80px` 的子项
- **THEN** 两个场景的第二项均因 `80 + 30 + 80 > 180` 换到下一行，且 Row 使用 `column-gap`、Column 使用 `row-gap`；`gap` 未被具体轴字段覆盖时才作为主轴间距回退

#### Scenario: 超宽单项与零尺寸容器安全成行
- **WHEN** 内容主轴尺寸为 `0px` 的换行 Row 包含三个外框宽均为 `50px` 的子项，或单个子项外框宽 `200px` 放入内容宽 `100px` 的 Row
- **THEN** 第一个子项进入空行，后续每个同尺寸子项在各自新行定位；单个超宽项保持完整尺寸并由现有求解/裁剪处理，不 panic 且不产生无穷或 `NaN`

### Requirement: 每行独立执行主轴 grow、shrink 与 justify-content

系统 SHALL 对每个非空行分别以容器内容主轴尺寸和解析后的主轴间距调用既有 `resolve_flex_main`，独立计算该行自由空间、grow/shrink 冻结迭代与子项主轴尺寸；主轴间距在 `Row` 下取 `column_gap`，在 `Column` 下取 `row_gap`，未声明具体轴时回退 `gap`。随后 SHALL 对该行独立应用 `justify-content` 的六种模式、主轴间距叠加、子项数退化与正/非正自由空间回退。一个行的自由空间或收缩不得影响其他行，也不得使用交叉轴间距代替主轴间距。

#### Scenario: 两个行盒拥有不同 grow 结果
- **WHEN** Row 内容宽 `180px`、`gap: 10px`、`flex-wrap: wrap`、`align-content: flex-start`，子项初始宽为 `40px`(grow 1)、`40px`(grow 1)、`100px`(grow 1)、`40px`(grow 0)，高度均为 `20px`
- **THEN** 第一行两项自由空间为 `90px`，各增长 `45px` 后宽均为 `85px`、横坐标为 `0` 与 `95`；第二行自由空间为 `30px`，仅首项增长到 `130px`、横坐标为 `0` 与 `140`

#### Scenario: 每个行盒独立应用 space-between
- **WHEN** Row 内容宽 `180px`、`column-gap: 10px`、`row-gap: 20px`、`flex-wrap: wrap`、`justify-content: space-between`、`align-content: flex-start`，四个宽 `60px`、高 `20px` 的子项
- **THEN** 每行恰有两项，第一行位于横坐标 `0` 与 `120`、纵坐标 `0`，第二行位于横坐标 `0` 与 `120`、纵坐标 `40`，每行保留 `10px` 主轴间距并额外均分 `50px`，行间使用独立的 `20px` 交叉间距

### Requirement: align-content 拉伸或分布行盒交叉尺寸

系统 SHALL 在 `Wrap`/`WrapReverse` 下以每行假设外框交叉尺寸最大值作为初始行高，使用解析后的交叉轴间距计算 `free = content_cross - sum(line_heights) - cross_gap * (line_count - 1)`；`Row` 的 `cross_gap` 为 `row_gap`，`Column` 的 `cross_gap` 为 `column_gap`，具体轴未声明时回退 `gap`，均未声明时为 `0`。`Stretch` SHALL 在 `free > 0` 时把 `free / line_count` 平均加到每行最终交叉尺寸且不增加行间额外间距，在 `free <= 0` 时保持行高并回退起点对齐；其余六种模式 SHALL 保持初始行高并按正自由空间 `flex-start`/`flex-end`/`center`/`space-between`/`space-around`/`space-evenly` 定位行盒，行间基础距离 SHALL 使用同一 `cross_gap`，非正自由空间 SHALL 按既定回退规则处理。

#### Scenario: 行盒七种 align-content 定位
- **WHEN** Row 内容盒 `180 x 200`、`gap: 10px`、`flex-wrap: wrap`、`align-items: flex-start`，三个宽 `60px`、高 `20px` 的子项形成两个行盒，两行初始行高均为 `20px`、交叉自由空间为 `150px`
- **THEN** 在 `stretch` 下两行最终高均为 `95px` 且第二行纵坐标为 `105`；在 `flex-start`、`flex-end`、`center` 下第二行纵坐标分别为 `30`、`180`、`105`；在 `space-between`、`space-around`、`space-evenly` 下第二行纵坐标分别为 `180`、`142.5`、`130`

#### Scenario: 独立交叉间距只改变行间分布
- **WHEN** Row 内容盒 `180 x 100`、`row-gap: 20px`、`column-gap: 10px`、`flex-wrap: wrap`、`align-content: flex-start`，三个宽 `60px`、高 `20px` 的子项形成两行
- **THEN** 第一行两项横坐标为 `0` 与 `70`，第二行首项横坐标为 `0`、纵坐标为 `40`，交叉自由空间相对 `row-gap: 20px` 计算，未被 `column-gap` 替代

#### Scenario: 非正交叉自由空间与单行退化
- **WHEN** Row 内容高 `40px`、`gap: 10px`、两个行盒各高 `20px`，分别设置 `align-content: center` 与 `space-between`；以及只有一个行盒且内容高 `100px`、`space-around`
- **THEN** 两行场景自由空间为 `-10px`，`center` 首行为 `-5px`、`space-between` 回退起点为 `0px`；单行 `space-around` 的行高保持初始值并整体居中

### Requirement: gap 同时作为主轴项间距与行盒交叉间距

系统 SHALL 分别解析物理行向间距与物理列向间距：`effective_row_gap = row_gap.or(gap).unwrap_or(0)`，`effective_column_gap = column_gap.or(gap).unwrap_or(0)`；具体轴字段存在时 SHALL 优先于 `gap`，不受规则声明顺序影响。`Row` 下同一行相邻子项的主轴间距 SHALL 使用 `effective_column_gap`、相邻行盒的基础交叉间距 SHALL 使用 `effective_row_gap`；`Column` 下主轴项间距 SHALL 使用 `effective_row_gap`、行盒交叉间距 SHALL 使用 `effective_column_gap`。用于水平间距的百分比 SHALL 相对容器内容宽度解析，用于垂直间距的百分比 SHALL 相对容器内容高度解析。行首、行尾及容器端点 SHALL NOT 注入间距；`space-between`、`space-around`、`space-evenly` 的额外主轴余量 SHALL 叠加在各行基础主轴间距上，行盒分布余量 SHALL 叠加在行间基础交叉间距上。

#### Scenario: 同时观察主轴 gap 与行间距
- **WHEN** Row 内容盒 `180 x 100`、`gap: 10px`、`flex-wrap: wrap`、`justify-content: flex-start`、`align-content: flex-start`，三个宽 `60px`、高 `20px` 的子项
- **THEN** 第一行两个子项的横坐标为 `0` 与 `70`，第二行首项横坐标为 `0`；第二行纵坐标为 `30`，相邻行之间恰保留 `10px` 交叉间距

#### Scenario: Column 方向交换物理间距映射且 gap 百分比分轴解析
- **WHEN** Column 内容盒 `100 x 200`、`gap: 10%`、`flex-wrap: wrap`，三个高 `60px`、宽 `20px` 的子项形成两个行盒
- **THEN** 同列相邻子项的主轴间距为内容高度 `10%` 即 `20px`，相邻行盒的交叉间距为内容宽度 `10%` 即 `10px`，物理行距与列距不因 flex 方向而交换百分比基准

### Requirement: 多行 flex 不改变既有固有尺寸公式

系统 SHALL 保持 `intrinsic_size` 的现有单行公式形状：主轴累加各子项贡献与像素主轴间距，交叉轴取最大值，再纳入 `padding` 与 `min/max`。在没有确定包含块的固有测量中，百分比 `width`/`height` 与百分比 `min-*` SHALL 贡献 `0`，百分比 `max-*` SHALL 不施加约束，百分比 `gap`/`row-gap`/`column-gap` SHALL 贡献 `0`；像素间距按物理轴分别以 `column_gap.or(gap)` 参与宽度贡献、以 `row_gap.or(gap)` 参与高度贡献。`flex-wrap`、`align-content`、`align-self` 与 `order` SHALL NOT 在本轮改变固有尺寸推断；换行只在实际布局容器取得确定内容主轴尺寸、并正常解析百分比后发生。

#### Scenario: 自动尺寸容器的固有尺寸不因 wrap 宣称完成内容拟合
- **WHEN** 一个启用 `flex-wrap: wrap` 的自动宽度容器在给定父级可用宽度前被测量固有宽度，且其子项包含像素间距、百分比宽度或百分比间距
- **THEN** 其固有宽度仍按单行主轴累加与像素物理轴间距公式计算，百分比贡献按 `0` 处理，不承诺按行压缩到父级较窄宽度；取得确定父级内容盒后再解析百分比并实际换行

### Requirement: 文档与验证证据记录本轮迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`，准确记录多行 flex 已支持解析后的独立主轴/交叉轴间距、`Row`/`Column` 物理轴映射、`gap` 回退、百分比固有尺寸限制，以及尚未完成的 wrap-aware 固有尺寸、完整 flex 盒模型、grid、滚动、定位与增量布局，并仅记录实际运行通过的格式、Clippy、测试、依赖策略、OpenSpec 校验、审查与双视口渲染证据。

#### Scenario: 文档与真实验证结果一致
- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档能力、限制和命令结果与实际通过证据一致，不宣称 wrap-aware 固有尺寸、完整 flex、grid、滚动、定位或增量布局已经完成
