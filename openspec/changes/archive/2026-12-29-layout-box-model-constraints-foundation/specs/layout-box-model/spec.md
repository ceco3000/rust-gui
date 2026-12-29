# layout-box-model Specification

## Purpose
定义布局系统的像素兼容长度与盒模型基础：公开 `Length` 与 `BoxSizing`、扩展静态样式与级联契约、按包含块解析百分比、区分边框盒与内容盒、支持独立 `row-gap`/`column-gap` 及 `gap` 回退，并固定无包含块固有尺寸、数值安全、共享几何与验证边界。

## ADDED Requirements

### Requirement: 长度与盒模型类型公开可构造并由语言根模块重导出

系统 SHALL 在 `rgui_lang` 公开定义 `Length::{Px(f32), Percent(f32)}` 与 `BoxSizing::{BorderBox, ContentBox}`，并由 `rgui_lang` 根模块重导出。`Length` SHALL 支持 `Debug`、`Clone`、`Copy` 与 `PartialEq`，`BoxSizing` SHALL 支持 `Debug`、`Clone`、`Copy`、`PartialEq` 与 `Eq`；两种枚举不得依赖运行期解析或隐藏单位状态。

#### Scenario: 调用方构造并匹配长度与盒模型枚举
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Length` 与 `BoxSizing`，并构造 `Length::Px`、`Length::Percent`、`BoxSizing::BorderBox` 与 `BoxSizing::ContentBox`
- **THEN** 四种值均可复制、比较并按公开变体匹配，无需访问宏或私有模块

### Requirement: Style 公开长度字段迁移并新增独立间距与盒模型属性

系统 SHALL 将 `Style` 的 `gap`、`width`、`height`、`min_width`、`max_width`、`min_height` 与 `max_height` 七个字段改为 `Option<Length>`，并新增 `row_gap: Option<Length>`、`column_gap: Option<Length>` 与 `box_sizing: Option<BoxSizing>`。`padding`、`margin`、`border_width` 与 `border_radius` SHALL 保持 `Option<f32>`，`flex_basis` SHALL 保持 `Option<FlexBasis>`；`Style` SHALL 继续保持 `Default + Clone + PartialEq`，全部新增字段缺省为 `None`。

#### Scenario: 直接构造迁移后的 Style
- **WHEN** Rust 调用方使用 `Length::Px` 构造宽高、约束与间距，并设置 `box_sizing: Some(BoxSizing::ContentBox)`、`row_gap` 与 `column_gap`
- **THEN** 所有字段均可读写，`Style::default()` 中新增字段均为 `None`，未迁移的 `padding`、`margin`、`border_width`、`border_radius` 与 `flex_basis` 保持原有公开类型

### Requirement: Style 级联逐字段覆盖盒模型与独立间距

`Style::apply_over` SHALL 对新增和迁移后的全部字段继续采用逐字段覆盖：后匹配规则的 `Some(...)` 覆盖前值，`None` 保留前值。显式 `Some(Length::Px(0.0))`、`Some(Length::Percent(0.0))` 与 `Some(BoxSizing::BorderBox)` SHALL 能覆盖先前的非零值或 `ContentBox`；`gap`、`row_gap` 与 `column_gap` SHALL 作为三个独立属性保存，声明其中任一字段不得清除其他字段。

#### Scenario: 零长度与边框盒显式覆盖旧值
- **WHEN** 基础样式设置 `gap: Some(Length::Px(12.0))`、`row_gap: Some(Length::Px(20.0))`、`width: Some(Length::Px(100.0))`、`box_sizing: Some(BoxSizing::ContentBox)`，覆盖规则设置 `gap: Some(Length::Px(0.0))`、`width: Some(Length::Percent(0.0))`、`box_sizing: Some(BoxSizing::BorderBox)` 且不声明 `row_gap`
- **THEN** 合并结果的 `gap` 为 `Px(0.0)`、`width` 为 `Percent(0.0)`、`box_sizing` 为 `BorderBox`，而 `row_gap` 保留 `Px(20.0)`

### Requirement: style! 编译期接受盒模型与像素、百分比长度声明

`style!` SHALL 在编译期接受 `box-sizing` 的 `border-box` 与 `content-box`，并接受 `width`、`height`、`min-width`、`max-width`、`min-height`、`max-height`、`gap`、`row-gap` 与 `column-gap` 的非负 ASCII 十进制数字，后缀可为空、`px` 或 `%`。裸数字与 `px` SHALL 展开为 `Some(Length::Px(f32))`，`%` SHALL 展开为 `Some(Length::Percent(f32))`；同规则内重复属性以最后一次声明为准。宏 SHALL 直接展开为公开类型字面量，不得引入运行期解析。

#### Scenario: 展开全部合法长度与盒模型声明
- **WHEN** 在 `style!` 中声明 `box-sizing: content-box`、`width: 50%`、`height: 120px`、`min-width: 40`、`max-width: 90%`、`gap: 10px`、`row-gap: 5%` 与 `column-gap: 2.5%`
- **THEN** 宏成功展开为对应 `BoxSizing` 与 `Length` 枚举字面量，数值按 `f32` 表达，同规则内同名属性以最后声明为准

### Requirement: style! 编译期拒绝非法长度、百分比与盒模型声明

`style!` SHALL 在编译期拒绝长度与盒模型声明中的负数、空值、未知单位、`em`/`rem`/`calc()`、畸形小数、额外后缀、未知属性和溢出为无穷的数值；`padding`、`margin`、`flex-basis`、`border-width` 与 `border-radius` 的百分比声明 SHALL 继续编译失败，`width: auto` 与 `min-width: auto` SHALL 保持不支持。非法声明不得生成可执行样式规则。

#### Scenario: 非法盒模型值产生编译失败
- **WHEN** `style!` 收到 `box-sizing: padding-box`、`width: -1px`、`width: 50em`、`width: calc(50%)`、`width: 1.2.3%`、`row-gap:`、`padding: 5%`、`margin: 5%`、`flex-basis: 50%` 或溢出 `f32` 的极大数字之一
- **THEN** 编译失败并指出对应非法声明，不生成可执行样式

### Requirement: 独立间距按物理轴解析并保留 gap 回退

布局层 SHALL 分别解析容器的物理行向间距与列向间距：`effective_row_gap = row_gap.or(gap).unwrap_or(0)`，`effective_column_gap = column_gap.or(gap).unwrap_or(0)`。具体轴字段存在时 SHALL 优先于 `gap`，且优先级不受规则声明顺序影响。`row-gap` 与用于垂直间距的 `gap` 百分比 SHALL 相对容器内容盒高度解析；`column-gap` 与用于水平间距的 `gap` 百分比 SHALL 相对容器内容盒宽度解析；未设置 `gap` 时回退为 `0`。

#### Scenario: 具体轴字段覆盖 gap 且百分比按物理轴解析
- **WHEN** 一个内容盒为 `200 x 100` 的容器分别设置 `gap: 10%`、`gap: 10%; row-gap: 8px` 与 `gap: 10%; column-gap: 30%`
- **THEN** 第一种场景得到水平间距 `20px` 与垂直间距 `10px`，第二种得到水平间距 `20px` 与垂直间距 `8px`，第三种得到水平间距 `60px` 与垂直间距 `10px`

### Requirement: 百分比长度按物理包含块解析且保持行、列方向轴不变换

非根节点的 `width`、`height`、四向 `min/max` 百分比 SHALL 相对直接父容器同一物理轴的 `content_box` 尺寸解析；根节点 SHALL 相对目标视口对应物理轴尺寸解析。行方向与列方向 flex 均不得交换宽度百分比与高度百分比的包含块。大于 `100%` 的百分比 SHALL 合法并允许溢出；百分比解析 SHALL 使用 `f64` 中间量并钳制到 `MAX_LAYOUT_EXTENT`。

#### Scenario: 列容器中的宽高百分比仍按物理轴解析
- **WHEN** 列方向父容器内容盒为 `200 x 100`，其子项声明 `width: 50%; height: 50%`
- **THEN** 子项解析后的显式宽度为 `100px`、显式高度为 `50px`，不会因父容器为列方向而交换为 `50px` 与 `100px`

#### Scenario: 根节点百分比与超百分比溢出
- **WHEN** 目标视口为 `320 x 200`，根节点声明 `width: 50%; height: 150%`，另一子项声明 `width: 200%` 且父内容宽为 `100px`
- **THEN** 根显式尺寸为 `160px` 与 `300px`，子项显式宽度为 `200px` 并允许越过父内容盒，不因超过 `100%` 被拒绝

### Requirement: box-sizing 转换显式尺寸且 min/max 始终约束最终边框盒

`box_sizing` 缺省 SHALL 为 `BorderBox`，保持既有像素几何。`BorderBox` 下显式 `width`/`height` 解析值 SHALL 直接作为边框盒候选尺寸；`ContentBox` 下显式值 SHALL 先定义内容盒，再以 `content_size + 2 * padding` 的有限钳制结果作为边框盒候选尺寸。未设置显式尺寸时，两种模式 SHALL 走相同自动尺寸路径。解析后的四向 `min/max` SHALL 始终对最终边框盒应用闭区间约束；`max < min` 时 `min` SHALL 获胜。最终 `content_box` SHALL 仅由最终 `border_box` 按 `padding` 内缩得到，宽高非负且不越出边框盒。`flex-basis: Px` 本轮 SHALL 仍按边框盒基值解释。

#### Scenario: content-box 显式尺寸与边框盒约束顺序
- **WHEN** 节点设置 `box-sizing: content-box; width: 100px; padding: 10px` 且无约束，随后将 `max-width` 改为 `90px`
- **THEN** 无约束时边框盒宽度为 `120px`、内容盒宽度为 `100px`；`max-width: 90px` 后边框盒宽度为 `90px`、内容盒宽度被钳制为 `70px` 且不越出边框盒

#### Scenario: 自动尺寸在两种盒模型下一致且 min 优先
- **WHEN** 两个自动宽度节点使用相同内容尺寸与 `padding`，分别采用缺省 `BorderBox` 与 `ContentBox`；另一节点同时声明 `min-width: 80px` 与 `max-width: 20px`
- **THEN** 前两个节点的边框宽度相同；约束冲突节点最终边框宽度为 `80px`

### Requirement: 无确定包含块的固有尺寸测量采用确定百分比规则

在 `intrinsic_size` 等没有确定包含块的测量上下文中，百分比 `width`/`height` SHALL 贡献 `0` 且不得回退到子项内容尺寸；百分比 `min-*` SHALL 贡献 `0`；百分比 `max-*` SHALL 不施加约束；百分比 `gap`/`row-gap`/`column-gap` SHALL 贡献 `0`。像素间距 SHALL 按物理轴分别使用 `column_gap.or(gap)` 计算宽度方向贡献、使用 `row_gap.or(gap)` 计算高度方向贡献，并保持既有固有尺寸公式形状。实际布局取得根视口或父内容盒包含块后，百分比 SHALL 按本规格正常解析。

#### Scenario: 自动父容器先测量再解析子项百分比
- **WHEN** 自动宽度父容器包含一个 `width: 50%` 的子项，先执行无包含块固有测量，之后在 `200px` 宽的内容盒中执行实际布局
- **THEN** 固有测量不把子项宽度 `50%` 当作内容宽度贡献，实际布局阶段再将子项宽度解析为 `100px`，过程单次确定且不循环迭代

### Requirement: 非法与极端长度有限化并确定性终止

所有 `Length::Px` 与 `Length::Percent` 在进入几何计算前 SHALL 归一化：负数、`NaN` 与正负无穷按 `0`，极大有限值及解析结果钳制到 `MAX_LAYOUT_EXTENT`，百分比乘法产生的非有限结果按 `MAX_LAYOUT_EXTENT` 处理。空容器、零尺寸包含块、过量 padding、超百分比与多个极端值组合 SHALL 在有限步骤内完成，不 panic、不产生非有限坐标或负宽高；相同输入重复计算 SHALL 得到逐项相同的布局结果。

#### Scenario: 非法百分比与极端值安全完成
- **WHEN** 程序化样式的宽高、约束与间距分别传入 `Length::Percent(f32::NAN)`、`Length::Px(f32::INFINITY)`、`Length::Percent(-25.0)` 与 `Length::Percent(f32::MAX)`，容器内容尺寸为零或 padding 大于边框盒
- **THEN** 非法贡献按 `0` 处理、极大贡献被钳制，布局正常终止，所有矩形有限且宽高非负，`content_box` 不越出 `border_box`，重复计算结果一致

### Requirement: 盒模型结果由 LayoutTree 共享并保持跨后端一致

布局求解后的最终 `border_box` SHALL 进入既有 `LayoutTree` 构建链路，`content_box`、`visible`、`clip_rect`、`stacking_order`、`source_path` 与节点顺序 SHALL 保持既有规则；`LayoutTree::display_list` 与 `hit_test` SHALL 只消费同一份布局树几何，不新增第二套盒模型计算。CPU 与 GPU 后端 SHALL 继续消费同一显示列表并产生一致像素输出。

#### Scenario: 新盒模型场景的绘制、命中与双后端一致
- **WHEN** 对包含 `content-box`、百分比宽高与独立行列间距的视图执行 `compute_layout`，从同一布局树生成显示列表并命中一个可见子项
- **THEN** 该子项的绘制命令矩形等于最终 `border_box`，命中返回同一 `LayoutNodeId`，且 CPU 与 GPU 后端渲染结果在既有容差内逐像素一致

### Requirement: 文档与验证证据准确记录盒模型迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`，准确记录公开类型、程序化 `Style` API 迁移、`style!` 静态语法、包含块与复合理算顺序、独立间距回退、无包含块固有尺寸规则及非目标，并只记录实际运行通过的格式、Clippy、测试、依赖策略、OpenSpec、审查与双视口渲染证据。

#### Scenario: 文档限制与真实验证结果一致
- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档与证据一致说明已实现的像素兼容盒模型与尚未实现的 `auto` margin、约束单位、`calc()`、宽高比、grid、滚动、定位、增量布局与文本测量，不宣称完整 GUI 布局系统已经完成
