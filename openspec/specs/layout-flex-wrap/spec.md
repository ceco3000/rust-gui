# layout-flex-wrap Specification

## Purpose
定义布局系统下一阶段的多行 flex 子集：`flex-wrap` 换行分组、每行独立主轴弹性求解、`align-content` 行盒分布与拉伸、`align-self` 子项交叉轴对齐、`order` 稳定视觉排序及 `wrap-reverse` 反向交叉轴，并明确缺省兼容、数值安全、布局树共享几何与非目标边界。

## Requirements

### Requirement: 样式模型公开新增多行 flex 属性

系统 SHALL 在 `rgui_lang::Style` 增加 `flex_wrap`、`align_content`、`align_self` 与 `order` 字段，并由 `rgui_lang` 重导出 `FlexWrap`、`AlignContent`、`AlignSelf` 公开枚举。`FlexWrap` SHALL 支持 `Nowrap`/`Wrap`/`WrapReverse`，`AlignContent` SHALL 支持 `Stretch`/`FlexStart`/`FlexEnd`/`Center`/`SpaceBetween`/`SpaceAround`/`SpaceEvenly`，`AlignSelf` SHALL 支持 `Auto`/`Stretch`/`FlexStart`/`FlexEnd`/`Center`，`order` 的原始声明类型 SHALL 为 `Option<i32>`。

#### Scenario: 构造带多行 flex 属性的样式
- **WHEN** 调用方使用公开字段与枚举构造 `Style`
- **THEN** 四个新字段均可读写，枚举包含全部规定变体，`Style::default()` 的新字段均为 `None`，且原有字段、派生能力与布局行为保持可用

### Requirement: 样式级联逐字段覆盖多行 flex 属性

系统 SHALL 使 `Style::apply_over` 按“后匹配规则覆盖前匹配规则”逐字段合并四个新字段；显式 `Some(0)` 与 `Some(AlignSelf::Auto)` SHALL 能覆盖先前的非零 `order` 与具体对齐值，未声明字段 SHALL 保留前值。

#### Scenario: 后续规则覆盖排序与交叉轴对齐
- **WHEN** 基础样式设置 `order: Some(5)`、`align_self: Some(AlignSelf::FlexEnd)`、`flex_wrap: Some(FlexWrap::Wrap)`，覆盖规则设置 `order: Some(0)`、`align_self: Some(AlignSelf::Auto)` 与空 `flex_wrap`
- **THEN** 合并结果的 `order` 为 `Some(0)`、`align_self` 为 `Some(AlignSelf::Auto)`、`flex_wrap` 保留 `Some(FlexWrap::Wrap)`，其余新增字段独立保留

### Requirement: style! 编译期接受静态多行 flex 声明

`style!` SHALL 在编译期接受 `flex-wrap` 的 `nowrap`/`wrap`/`wrap-reverse`、`align-content` 的七种规定关键字、`align-self` 的 `auto`/`stretch`/`flex-start`/`flex-end`/`center`，以及可带可选 `+` 或 `-` 的 ASCII 十进制整数 `order`，且整数值必须在 `i32` 范围内。展开结果 SHALL 直接构造对应 `rgui_lang` 枚举与 `Option<i32>` 字面量，同规则重复声明以最后一次为准。

#### Scenario: 展开全部合法多行声明
- **WHEN** 在 `style!` 中声明每一种合法 `flex-wrap`、`align-content`、`align-self` 值，以及 `order: -2147483648`、`order: +2147483647`、`order: 0`
- **THEN** 宏成功展开为对应的公开枚举与 `Some(i32)` 字段，不生成运行期解析路径

### Requirement: style! 编译期拒绝非法多行 flex 声明

`style!` SHALL 在编译期拒绝未知关键字、带单位或小数的 `order`、空 `order`、非法符号组合、超出 `i32` 的正负整数、未知属性、缺值及额外 token，不得生成可执行样式。

#### Scenario: 非法多行声明产生编译失败
- **WHEN** `style!` 收到 `flex-wrap: 1px`、`align-content: baseline`、`align-self: space-between`、`order: 1.5`、`order: 10px`、`order: 2147483648`、`order: -2147483649` 或 `order: +` 之一
- **THEN** 编译失败并给出对应声明错误，不生成可执行的样式规则

### Requirement: 缺省多行 flex 属性保持既有兼容行为

布局层 SHALL 将未声明新属性解析为 `flex_wrap = Nowrap`、`align_content = Stretch`、`align_self = Auto`、`order = 0`。`Nowrap` SHALL 始终生成单行并忽略 `align_content`；当全部子项 `order == 0` 且 `align_self == Auto` 时，单行几何、显示列表、命中与 CPU/GPU 像素输出 SHALL 与旧实现一致。

#### Scenario: nowrap 下显式 align-content 不改变旧几何
- **WHEN** 对既有 `320 x 200` 垂直切片样式分别使用缺省 `flex-wrap` 与显式 `flex-wrap: nowrap; align-content: flex-end` 执行布局
- **THEN** 根、面板、标签与按钮的边框坐标、显示列表、命中及既有 CPU/GPU 像素基线均不改变

### Requirement: order 稳定决定视觉定位而不重排布局树

系统 SHALL 按 `(order, source_index)` 对子项进行稳定视觉定位排序，其中 `order` 缺省为 `0`；相等 `order` 保持原始子项顺序，`order` 为 `i32::MIN` 或 `i32::MAX` 时不得发生整数溢出。`order` SHALL 只改变 `border_box` 的定位，不得改变 `LayoutTree::children`、`source_path`、`stacking_order`、节点插入顺序、绘制层叠或命中层叠。

#### Scenario: 混合负、零、正 order 稳定排序
- **WHEN** 内容宽 `300px`、`gap: 0` 的 Row 包含原始顺序为 [`A`(宽 40, order 1)、`B`(宽 50, order 0)、`C`(宽 60, order 1)] 的三个子项
- **THEN** 视觉定位顺序为 `B`、`A`、`C`，其边框横坐标分别为 `0`、`50`、`90`；布局树 `children` 仍为 `A`、`B`、`C`，`source_path` 与递增 `stacking_order` 不变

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

### Requirement: align-self 覆盖父级 align-items 并按行盒拉伸

系统 SHALL 对每个子项解析有效交叉轴对齐：`AlignSelf::Auto` 回退到父级 `align_items`，其余值覆盖。未设置显式交叉尺寸且有效对齐为 `Stretch` 的子项 SHALL 拉伸到所在行盒的最终交叉尺寸减两侧 margin 后再应用 `min/max`；显式交叉尺寸项 SHALL NOT 被拉伸。行内 `FlexStart`/`Stretch` 以流向起点对齐，`FlexEnd` 与 `Center` 按外框与最终行盒尺寸之差定位，`max-*` 钳小后仍保持起点对齐。

#### Scenario: 同一行内 align-self 覆盖 align-items
- **WHEN** Row 内容盒 `300 x 100`、`flex-wrap: nowrap`、`align-items: center`，子项 `A` 高 `20px`、`align-self: flex-end`，子项 `B` 高 `20px`、`align-self: auto`
- **THEN** `A` 的边框纵坐标为 `80`，`B` 继承 `center` 后边框纵坐标为 `40`

#### Scenario: 多行下 stretch 使用所在行高度而非容器高度
- **WHEN** `wrap` Row 内容宽 `180px`、高 `200px`、`gap: 10px`、`align-content: flex-start`，第一行含高 `30px`、`align-self: flex-end` 的 `A` 与未设高度、`align-self: stretch` 的 `B`（初始固有高 `20px`）
- **THEN** 第一行最终行高为 `30px`，`A` 位于该行起点偏移 `10px`，`B` 的边框高度被拉伸为 `30px` 而非容器高度 `200px`

### Requirement: wrap-reverse 反转交叉轴堆叠与对齐方向

`WrapReverse` SHALL 保持 `order`、换行分组、行内主轴顺序与 `justify-content` 不变，把交叉轴流向定义为从物理交叉轴终点指向起点。首行 SHALL 靠近物理交叉轴终点、后续行向物理起点堆叠；`align-content` 与 `align-self`/`align-items` 的 `flex-start`/`flex-end` SHALL 按反转后的流向解释，`center` 与 `stretch` SHALL 在对应范围居中/拉伸。

#### Scenario: Row wrap-reverse 的行堆叠与行内反向起点
- **WHEN** Row 内容盒 `180 x 100`、`gap: 10px`、`flex-wrap: wrap-reverse`、`align-content: flex-start`、`align-items: flex-start`，三个宽 `60px` 的子项依次高 `30px`、`10px`、`10px`
- **THEN** 第一行含前两项且位于物理纵坐标 `70..100`，第二行含第三项且位于 `50..60`，剩余 `50px` 留在物理顶部；第一行内高 `30px` 项纵坐标为 `70`、高 `10px` 项贴近物理底端为 `90`，第二行高 `10px` 项纵坐标为 `50`

#### Scenario: wrap-reverse 在 Column 下从物理右侧向左侧堆叠
- **WHEN** `FlexDirection::Column` 且宽度足够的容器启用 `flex-wrap: wrap-reverse` 与 `align-content: flex-start`，子项按行形成两个行盒
- **THEN** 第一行靠近容器内容盒物理右边界，第二行位于其左侧，剩余交叉空间留在物理左边界侧

### Requirement: gap 同时作为主轴项间距与行盒交叉间距

系统 SHALL 分别解析物理行向间距与物理列向间距：`effective_row_gap = row_gap.or(gap).unwrap_or(0)`，`effective_column_gap = column_gap.or(gap).unwrap_or(0)`；具体轴字段存在时 SHALL 优先于 `gap`，不受规则声明顺序影响。`Row` 下同一行相邻子项的主轴间距 SHALL 使用 `effective_column_gap`、相邻行盒的基础交叉间距 SHALL 使用 `effective_row_gap`；`Column` 下主轴项间距 SHALL 使用 `effective_row_gap`、行盒交叉间距 SHALL 使用 `effective_column_gap`。用于水平间距的百分比 SHALL 相对容器内容宽度解析，用于垂直间距的百分比 SHALL 相对容器内容高度解析。行首、行尾及容器端点 SHALL NOT 注入间距；`space-between`、`space-around`、`space-evenly` 的额外主轴余量 SHALL 叠加在各行基础主轴间距上，行盒分布余量 SHALL 叠加在行间基础交叉间距上。

#### Scenario: 同时观察主轴 gap 与行间距
- **WHEN** Row 内容盒 `180 x 100`、`gap: 10px`、`flex-wrap: wrap`、`justify-content: flex-start`、`align-content: flex-start`，三个宽 `60px`、高 `20px` 的子项
- **THEN** 第一行两个子项的横坐标为 `0` 与 `70`，第二行首项横坐标为 `0`；第二行纵坐标为 `30`，相邻行之间恰保留 `10px` 交叉间距

#### Scenario: Column 方向交换物理间距映射且 gap 百分比分轴解析
- **WHEN** Column 内容盒 `100 x 200`、`gap: 10%`、`flex-wrap: wrap`，三个高 `60px`、宽 `20px` 的子项形成两个行盒
- **THEN** 同列相邻子项的主轴间距为内容高度 `10%` 即 `20px`，相邻行盒的交叉间距为内容宽度 `10%` 即 `10px`，物理行距与列距不因 flex 方向而交换百分比基准

### Requirement: 多行布局在极端与非法输入下有限且确定终止

系统 SHALL 将程序化样式中的非有限或负长度/权重归一化为 `0.0`、极大有限长度钳制到 `MAX_LAYOUT_EXTENT`，并在行分组、增长/收缩、行盒分布与坐标映射中使用无整数溢出、无除零、可确定终止的计算。所有结果 SHALL 仅含有限坐标、非负宽高，且 `content_box` 不越出 `border_box`。

#### Scenario: 极端 order、巨大 gap 与非法长度安全完成
- **WHEN** 含 `i32::MIN`/`i32::MAX` 的 `order`、大于容器的 `gap`、零尺寸容器、空子项以及程序化 `NaN`/无穷/负长度参与多行布局
- **THEN** 布局在有限步骤内完成，不 panic、不产生 `NaN` 或无穷，所有节点宽高非负且坐标有限，排序与几何结果在相同输入下可重复

### Requirement: 多行布局树、绘制与命中共用同一几何

系统 SHALL 将多行求解后的最终 `border_box` 交给现有布局树构建链路；`content_box`、`visible`、`clip_rect`、`stacking_order`、`source_path` 与节点顺序保持既有规则；`LayoutTree::display_list` 与 `hit_test` SHALL 继续只消费同一份布局树几何，不新增父容器裁剪或第二套命中推算。

#### Scenario: 多行节点的绘制命令与命中一致
- **WHEN** 对启用 `wrap`、`align-content`、`align-self` 与 `order` 的视图执行 `compute_layout`，随后从同一布局树生成显示列表并查询某个可见子项边框盒内的有限点
- **THEN** 该子项绘制命令矩形等于其 `border_box`、裁剪为有效 `clip_rect`，命中测试返回该子项对应的 `LayoutNodeId`，且 `order` 未改变节点的 `stacking_order`

### Requirement: 多行 flex 不改变既有固有尺寸公式

系统 SHALL 保持 `intrinsic_size` 的现有单行公式形状：主轴累加各子项贡献与像素主轴间距，交叉轴取最大值，再纳入 `padding` 与 `min/max`。在没有确定包含块的固有测量中，百分比 `width`/`height` 与百分比 `min-*` SHALL 贡献 `0`，百分比 `max-*` SHALL 不施加约束，百分比 `gap`/`row-gap`/`column-gap` SHALL 贡献 `0`；像素间距按物理轴分别以 `column_gap.or(gap)` 参与宽度贡献、以 `row_gap.or(gap)` 参与高度贡献。`flex-wrap`、`align-content`、`align-self` 与 `order` SHALL NOT 在本轮改变固有尺寸推断；换行只在实际布局容器取得确定内容主轴尺寸、并正常解析百分比后发生。

#### Scenario: 自动尺寸容器的固有尺寸不因 wrap 宣称完成内容拟合
- **WHEN** 一个启用 `flex-wrap: wrap` 的自动宽度容器在给定父级可用宽度前被测量固有宽度，且其子项包含像素间距、百分比宽度或百分比间距
- **THEN** 其固有宽度仍按单行主轴累加与像素物理轴间距公式计算，百分比贡献按 `0` 处理，不承诺按行压缩到父级较窄宽度；取得确定父级内容盒后再解析百分比并实际换行

### Requirement: 保持依赖边界与旧渲染行为兼容

系统 SHALL 不增加第三方依赖、反向边、循环依赖、`unsafe`、运行期 CSS/HTML/JS 解析器、JIT 或 tracing GC；缺省新属性与 `nowrap` 兼容路径下，现有布局坐标、显示列表、命中、组件、运行期与 CPU/GPU 垂直切片 `320 x 200` 输出 SHALL 保持不变且跨后端一致。

#### Scenario: 旧基线与依赖策略通过
- **WHEN** 运行现有布局、显示列表、命中、组件、运行期、依赖策略、工作区 DAG 与 CPU/GPU 垂直切片测试
- **THEN** 旧场景无坐标、命令、命中或像素回归，工作区依赖边界与后端口隔离不变，新多行场景在 CPU/GPU 上消费同一显示列表

### Requirement: 文档与验证证据记录本轮迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`，准确记录多行 flex 已支持解析后的独立主轴/交叉轴间距、`Row`/`Column` 物理轴映射、`gap` 回退、百分比固有尺寸限制，以及尚未完成的 wrap-aware 固有尺寸、完整 flex 盒模型、grid、滚动、定位与增量布局，并仅记录实际运行通过的格式、Clippy、测试、依赖策略、OpenSpec 校验、审查与双视口渲染证据。

#### Scenario: 文档与真实验证结果一致
- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档能力、限制和命令结果与实际通过证据一致，不宣称 wrap-aware 固有尺寸、完整 flex、grid、滚动、定位或增量布局已经完成
