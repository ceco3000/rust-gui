# layout-fixed-positioning Specification

## Purpose
定义固定定位基础：公开 `Position::Fixed` 与编译期 `style!` 语法，始终以目标视口作为包含块，让固定节点脱离父级正常流并复用确定性单轴 inset 求解，隔离祖先相对偏移与隐藏裁剪，同时保持源树关系、最终视觉几何、固定节点作为绝对定位祖先、显示、命中与层叠规则一致。

## Requirements

### Requirement: Position::Fixed 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省均为 `None`，并保持 `Default + Clone + PartialEq`。`Style::apply_over` SHALL 继续对五个字段分别使用 `other.field.or(self.field)` 逐字段覆盖，不改变 `Inset`、`Overflow`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Fixed
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`，且匹配全部五个变体
- **THEN** `Position::Fixed` 与 `Position::Sticky` 可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，`Inset` 与 `Length` 契约保持不变

#### Scenario: 显式 Fixed 覆盖而 None 保留旧值
- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `position: Some(Position::Fixed)` 与 `Some(Position::Sticky)`，且其余定位字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 覆盖为对应显式变体，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

### Requirement: style! 编译期接受 position: fixed

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `fixed` 与 `sticky` 分别直接展开为 `rgui_lang::Position::Fixed` 与 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断；`overflow: scroll|auto` 的编译期语法由 `layout-scroll-container` 规格定义。

#### Scenario: 展开固定定位声明
- **WHEN** 在 `style!` 中声明 `position: fixed`，并依次把同一 `position` 声明为 `relative`、`absolute`、`sticky` 与 `fixed`
- **THEN** 宏成功展开为 `Some(Position::Fixed)`，重复声明以最后一次为准，`sticky` 展开为 `Position::Sticky`，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 未支持或畸形 position 编译失败
- **WHEN** `style!` 收到 `position: FIXED`、`position: Sticky`、`position: STICKY`、`position: fixed extra`、`position: sticky extra`、`position: fixedx`、`position: stickyx`、未知关键字或空 `position` 值
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

### Requirement: 固定定位始终以目标视口为包含块

对 `Position::Fixed` 节点，包含块 SHALL 始终取目标视口，SHALL NOT 受任何祖先归一化 `position` 为 `Static`、`Relative`、`Absolute`、`Fixed` 或 `Sticky` 影响，也 SHALL NOT 受祖先相对偏移、粘性视觉位移、祖先滚动偏移、绝对求解位置、裁剪、可见性、是否位于视口内或 flex 行/列方向影响。根节点为 `Position::Fixed` 时 SHALL 同样使用目标视口。固定节点的四边 inset、百分比尺寸、百分比 `min/max` 与百分比 margin SHALL 全部参照目标视口对应轴尺寸；目标视口宽高 SHALL 先归一化为有限非负值，零尺寸视口的百分比贡献 SHALL 解析为零，布局仍保持有限且确定。

#### Scenario: 祖先定位不改变固定包含块
- **WHEN** 目标视口为 `(0, 0, 320, 200)`，固定节点分别位于 `Relative`、`Absolute`、`Fixed`、`Sticky`、`Scroll` 与 `Auto` 祖先内且祖先内容盒为 `(10, 20, 100, 50)` 并具有非零滚动偏移，固定节点声明 `left: 10%; top: 25%; width: 50%; height: 20px`
- **THEN** 固定节点每次都以视口为包含块，左右百分比参照 `320`、上下百分比参照 `200`，宽度为 `160`，不参照祖先内容盒、祖先偏移、滚动偏移或粘性位移

#### Scenario: 根节点固定与零尺寸视口
- **WHEN** 根节点自身声明 `position: fixed; left: 12px; top: 8px`，另一运行使用零宽高目标视口并让固定节点声明 50% inset 与 50% 宽高
- **THEN** 根节点固定以目标视口求解而非默认填满视口；零尺寸视口中所有百分比贡献为零，最终几何有限且宽高非负

### Requirement: 固定节点脱离父级正常流并保留源树关系

系统 SHALL 把 `Position::Fixed` 子节点从父级正常流参与集合中排除：固定子节点 SHALL NOT 参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、gap 计数、父容器尺寸或父级固有尺寸计算。系统 SHALL 仍保留固定子节点的直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序与确定性 `LayoutNodeId`；混合正常流、粘性、绝对定位与固定子节点时，节点 IDs、父子关系与源路径 SHALL NOT 因固定节点后置求解或祖先滚动偏移而漂移。固定节点自身的子节点 SHALL 继续保留为直接后代，正常流、相对、绝对与粘性后代均按固定节点完成视口求解后的正常流 `content_box` 与相应定位规则布局。

#### Scenario: 固定兄弟不改变正常流分配
- **WHEN** 同一行或列 flex 容器分别包含两个正常流子节点、一个粘性子节点和额外 `Position::Fixed` 子节点，并设置 `grow`、`shrink`、`order`、主轴与交叉轴尺寸及 gap
- **THEN** 正常流与粘性兄弟的位置、尺寸、换行、grow/shrink 结果与 gap 数量不变，父容器尺寸不变，固定子节点的 `order` 不参与父级 flex 分配

#### Scenario: 仅有固定子节点的自动父尺寸
- **WHEN** 自动尺寸父容器只包含一个或多个固定子节点，并设置非零 padding
- **THEN** 父容器的候选固有尺寸不包含固定子节点，只保留父节点 padding 等自身贡献，固定子节点仍出现在父节点直接 children 中

#### Scenario: 源顺序、路径与节点身份确定
- **WHEN** 对按 `[正常流, 固定定位, 正常流, 粘性定位, 嵌套固定定位, 绝对定位]` 源顺序构造的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、children 顺序与 `source_path` 均与源视图一致，两次结果逐项相同，固定节点不因脱离正常流或滚动偏移而丢失树位置

### Requirement: 固定节点复用确定性单轴 inset 求解

系统 SHALL 对固定节点逐轴复用绝对定位的 inset 求解、明确尺寸、`min/max`、`box-sizing` 与起点锚定规则，所有百分比参照目标视口对应轴；两侧指定且自动尺寸的拉伸候选为 `max(0, viewport_axis - start_inset - end_inset - 2 * margin)`。固定节点自身的 `relative_offset` SHALL 恒为 `(0, 0)`，其基础求解 SHALL NOT 消费任何祖先滚动偏移。

#### Scenario: 两侧锚定与自动尺寸拉伸
- **WHEN** 目标视口为 `(0, 0, 320, 200)`，固定节点设置 `left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px` 且宽高为自动
- **THEN** 节点边框盒宽为 `280`、高为 `170`，位置为 `(15, 10)`，自动拉伸结果不受 padding 二次加宽或祖先滚动影响

#### Scenario: 明确尺寸时起始侧优先
- **WHEN** 目标视口内的固定节点设置 `left: 12px; right: 30px; top: 8px; bottom: 20px; width: 50px; height: 30px`
- **THEN** 节点位置由 `left` 和 `top` 决定，边框盒为 `(12, 8, 50, 30)`，而不是由 `right` 或 `bottom` 反推

#### Scenario: 单侧锚定、无侧默认与 Auto 回退
- **WHEN** 目标视口为 `(0, 0, 320, 200)` 且 `margin: 4px`，分别测试固定节点仅有 `right: 20px` 与 `bottom: 10px`、四边均未指定、以及 `left: auto; right: 20px; top: auto; bottom: 10px` 的固定尺寸控件
- **THEN** 仅终点侧锚定时使用视口终点边减去 inset、margin 与尺寸，四边未指定时落在 `(4, 4)`，`Auto` 均视为未指定并回退到同轴另一有效侧

#### Scenario: min/max、box-sizing 与零尺寸视口
- **WHEN** 固定拉伸结果被 `min-width`/`max-height` 限制，或明确尺寸使用 `ContentBox`，以及视口尺寸为零但四边已指定
- **THEN** `min/max` 与 `ContentBox` 按既有盒模型规则约束最终边框盒，零尺寸视口仍执行两侧已指定与尺寸求解判断，所有百分比贡献为零，宽高保持非负

### Requirement: 固定节点后代布局、相对偏移隔离与嵌套固定定位

固定节点自身 `relative_offset` SHALL 恒为 `(0, 0)`，其正常流子节点 SHALL 基于固定节点完成视口求解后的正常流 `content_box` 排布，百分比尺寸、百分比 gap 与相对定位百分比 inset 均参照该内容盒。固定节点自身是定位节点，其解析后的正常流 `content_box` SHALL 成为后代绝对定位节点的最近定位祖先包含块，但固定节点自身绝不再反过来使用该祖先包含块。固定节点及其固定子树 SHALL NOT 累计位于该固定节点之上的祖先相对偏移、祖先粘性视觉位移或祖先滚动偏移；固定子树内部的正常流、相对、绝对与粘性后代 SHALL 继续按各自本地规则求解并累计固定节点之下的内部滚动、相对与粘性视觉位移。嵌套 `Position::Fixed` 后代 SHALL 始终重新以目标视口为包含块，并忽略中间祖先（包括固定、滚动与粘性祖先）的相对偏移、滚动偏移与粘性视觉位移。固定子树内部若包含自己的 `Scroll`/`Auto` 容器，该容器 SHALL 按统一滚动规则独立平移并裁剪其内部非固定后代，不把固定节点之上的祖先滚动带入固定子树。

#### Scenario: 固定节点 local offset 恒为零
- **WHEN** 一个 `Position::Fixed` 节点声明非零 `left`/`top`/`right`/`bottom` inset 并完成布局
- **THEN** 其公开 `position` 为 `Fixed`，`relative_offset` 为 `(0, 0)`，最终位置仅由视口求解产生，不通过相对偏移或祖先滚动偏移重复计入

#### Scenario: 固定子树内部相对偏移正常累计而祖先偏移被隔离
- **WHEN** 祖先相对定位偏移为 `(30, 20)`、具有非零粘性视觉位移与滚动偏移，其中的固定节点包含相对偏移 `(4, 6)` 的正常流子节点、未定位兄弟、绝对定位后代与产生本地粘性位移的粘性子节点
- **THEN** 固定节点自身最终矩形不包含祖先 `(30, 20)`、祖先粘性位移或祖先滚动偏移；其相对后代只累计固定子树内部的 `(4, 6)`，粘性后代只在固定子树内部按本地规则求解，绝对后代使用固定节点未移位的正常流内容盒，未定位兄弟不继承固定节点之上的祖先偏移、滚动或粘性位移

#### Scenario: 嵌套固定定位重新锚定视口
- **WHEN** 一个固定祖先具有 `left: 40px; top: 30px`，其内部中间相对、滚动或粘性容器具有非零偏移，再嵌套一个声明 `left: 10%; top: 25%` 的固定后代
- **THEN** 内层固定后代以目标视口为包含块，百分比参照视口而非固定祖先或中间容器内容盒，且不累计任何中间祖先或固定祖先的相对偏移、滚动偏移与粘性视觉位移

#### Scenario: 固定节点内容盒成为绝对后代包含块
- **WHEN** 固定节点经视口求解后的内容盒为 `(20, 10, 200, 100)`，其内部绝对定位后代声明 `left: 25%; top: 50%; width: 50%`
- **THEN** 绝对后代以该内容盒为包含块，百分比 inset 与尺寸参照 `200 x 100` 求解，固定节点之上的祖先偏移、滚动偏移、粘性位移与隐藏/滚动裁剪不改变该包含块

#### Scenario: 固定子树自有滚动容器独立生效
- **WHEN** 固定节点位于具有非零滚动偏移的 `Scroll` 或 `Auto` 祖先内，固定节点内部另有一个自有 `Scroll`/`Auto` 容器并接收偏移
- **THEN** 内层容器只平移并裁剪其内部非固定后代，最终几何累计内层滚动而不累计外层祖先滚动；固定节点本身不因任一滚动被移动或裁剪

### Requirement: 固定子树隔离祖先隐藏裁剪但自身仍裁剪内部

固定节点及其固定子树的有效裁剪初始基准 SHALL 重置为目标视口，路径上位于固定节点之上的 `Overflow::Hidden`、`Overflow::Scroll` 与 `Overflow::Auto` 祖先（包括粘性隐藏或滚动祖先）SHALL NOT 裁剪该固定节点或其固定子树，也不得向固定子树传播祖先滚动偏移。固定子树内部存在的隐藏或滚动祖先（包括内部粘性祖先）SHALL 仍按统一规则裁剪其正常流、相对、绝对与粘性后代。固定节点自身设置 `Hidden`/`Scroll`/`Auto` 时 SHALL 继续裁剪其内部非固定后代，但 SHALL NOT 裁剪后续 `Position::Fixed` 后代；后续固定后代重新以目标视口为初始裁剪基准，并继续受自身内部裁剪祖先约束。目标视口 SHALL 保持固定且不随根节点、滚动或粘性节点偏移移动。

#### Scenario: 隐藏祖先不裁剪固定节点
- **WHEN** 一个 `overflow: hidden|scroll|auto` 容器或其内部粘性容器边框盒为 `(0, 0, 100, 100)` 并具有非零滚动偏移，其固定节点位于 `(150, 20, 60, 30)` 且视口包含该位置
- **THEN** 固定节点 `clip_rect` 为目标视口而非祖先隐藏/滚动容器或粘性祖先交集，最终位置不累计祖先滚动，节点 `visible = true`，可生成显示命令并命中

#### Scenario: 固定节点自身隐藏裁剪正常流与绝对后代
- **WHEN** 固定节点自身设置 `overflow: hidden|scroll|auto` 且边框盒为 `(0, 0, 100, 100)`，其正常流、相对与原位置绝对定位后代分别位于容器内 `(50, 20, 80, 40)` 与容器外 `(120, 10, 50, 20)`，滚动模式容器另具有非零内部滚动偏移
- **THEN** 容器内非固定后代的最终几何按适用内部滚动平移，其 `clip_rect` 为视口与容器最终 `(0, 0, 100, 100)` 的正面积交集且可见；容器外后代保留几何但因无正面积交集 `visible = false` 且不命中

#### Scenario: 固定节点自身隐藏裁剪不裁剪后续固定后代
- **WHEN** 一个设置 `Hidden`、`Scroll` 或 `Auto` 且边框盒为 `(0, 0, 100, 100)` 的固定节点内部包含一个位于 `(150, 20, 60, 30)` 的固定后代，祖先滚动偏移非零
- **THEN** 后续固定后代的 `clip_rect` 重新以目标视口为基准，不被固定祖先裁剪或滚动，保持原最终几何并可按视口可见性生成显示与命中

#### Scenario: 嵌套固定后代重复逃逸中间隐藏祖先
- **WHEN** 外层隐藏或滚动容器内有固定节点，固定节点内有隐藏/滚动粘性或相对祖先，该祖先内再嵌套一个固定后代
- **THEN** 该固定后代忽略固定节点之上的隐藏/滚动容器与中间隐藏/滚动粘性或相对祖先的裁剪及滚动偏移，裁剪初始基准为目标视口，但其内部若再包含隐藏或滚动后代则仍按统一规则裁剪与滚动

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中

系统 SHALL 由定位、粘性与滚动求解后的未移位基础 `border_box` 叠加允许的相对偏移、粘性视觉位移与祖先滚动偏移，生成最终 `content_box`、`clip_rect` 与 `visible`，并让显示列表与命中测试只消费这些最终数据。`content_box` 按 padding 内缩且不越出边框盒；`clip_rect` 为目标视口与有效裁剪链的正面积交集，路径上的 `Hidden`、`Scroll` 与 `Auto` 祖先均以其最终视觉 `border_box` 裁剪非固定后代；固定节点及其固定子树不继承固定节点之上的祖先相对偏移、祖先滚动偏移与祖先粘性视觉位移，固定节点完全移出有效裁剪区时保留几何但 `visible = false`。

#### Scenario: 固定节点移出与移回视口
- **WHEN** 相同固定节点位于具有粘性视觉位移与滚动偏移的祖先内，先以 inset 定位到视口外，再修改 inset 使其最终边框盒回到视口内且路径上无固定子树内部裁剪
- **THEN** 固定节点及其子树均不受祖先粘性位移或滚动偏移影响，移出时保留完整最终矩形但 `visible = false` 且不命中，移回后 `visible = true`，显示命令矩形与命中区域均使用同一最终 `border_box` 和 `clip_rect`

#### Scenario: 固定节点部分越界仍使用视口裁剪
- **WHEN** 固定节点部分位于视口内、部分位于视口外且无固定子树内部裁剪，同时位于具有粘性位移与滚动偏移的祖先内
- **THEN** 节点 `visible = true`，`border_box` 保留完整视口求解矩形且不包含祖先粘性位移或滚动偏移，`clip_rect` 为视口矩形，绘制命令携带同一裁剪区域，命中同时检查最终边框盒与裁剪区域

#### Scenario: 显示列表与命中共享最终几何
- **WHEN** 对包含固定定位、粘性定位、相对偏移、绝对定位、隐藏裁剪、滚动容器与重叠节点的同一布局树调用 `display_list` 和 `hit_test`
- **THEN** 每个可见节点的绘制矩形等于其最终 `border_box`、命令裁剪等于最终 `clip_rect`，命中仅检查可见节点并按最终 `stacking_order` 降序返回最上层节点

### Requirement: 固定定位独立组合 z-index 层叠规则

`position: fixed` 与 `position: sticky` SHALL NOT 自动创建层叠上下文，也不得改变节点的 `z_index`、`stacking_context` 或按既有规则计算的 `stacking_order`。根节点 SHALL 继续始终创建层叠上下文，非根节点 SHALL 仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组、同值源先序和子上下文原子规则 SHALL 保持不变。固定或粘性定位与祖先滚动、`z-index` 组合时，绘制顺序与命中优先级 SHALL 由最终 `stacking_order` 决定，而绘制矩形、裁剪与命中范围 SHALL 由滚动与定位后的最终视觉几何决定。

#### Scenario: 固定定位不改变层叠元数据
- **WHEN** 对同一含重叠父子、粘性祖先、滚动祖先与兄弟的视图只把部分节点改为 `Position::Fixed`、设置视口 inset 或修改祖先滚动偏移，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态零偏移基线逐项一致，仅几何、裁剪与可见性按固定定位隔离与滚动规则变化

#### Scenario: 固定节点与正负 z-index 重叠
- **WHEN** 两个最终视觉矩形重叠的固定节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的固定节点按源顺序重叠，它们位于具有粘性位移与滚动偏移的祖先内
- **THEN** 显示按负整数、正常流、正整数分组执行，同值仍按源先序排列，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点，显示和命中使用隔离祖先滚动与位移后的最终几何

### Requirement: 非有限 inset 与极端固定几何保持有限确定

系统 SHALL 把 `Inset::Px` 与 `Inset::Percent` 中的 `NaN` 和正负无穷归一化为数值零，同时为 `Position::Fixed` 保留该侧“已指定”的语义，使其仍参与两侧指定判断、自动拉伸与起始侧优先。固定定位百分比换算、拉伸空间、margin、坐标、padding 内缩、裁剪交集、祖先滚动钳制与允许的相对或粘性视觉累计 SHALL 使用 `f64` 中间精度并钳制到安全有限范围。所有最终坐标、偏移、矩形边界和裁剪矩形 SHALL 有限，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；负坐标 SHALL 允许用于表达位于视口起点左上方或视口外的位置。零视口、极值 inset、极大滚动偏移、极大粘性祖先位移、嵌套固定定位与重复布局 SHALL NOT 导致 panic、非有限矩形或非确定结果。

#### Scenario: 非有限 inset 作为已指定零参与求解
- **WHEN** 程序化样式给固定节点设置 `left: Inset::Px(f32::NAN)`、`right: Inset::Px(f32::INFINITY)`，或给 `top`/`bottom` 设置非有限值，同时宽高为自动
- **THEN** 两侧仍被视为已指定并进入自动拉伸路径，但对应 inset 贡献为零，布局不 panic，最终矩形有限且宽高非负

#### Scenario: 零视口与极端 inset、偏移保持有限
- **WHEN** 固定节点位于零或极小视口中，使用接近或超过安全上限的正负像素/百分比 inset、极大 margin 与 `min/max`，并嵌套在具有极大相对偏移、极大滚动偏移或极大粘性视觉位移的祖先内
- **THEN** 固定节点及其子树隔离那些祖先滚动与视觉位移，其余中间运算与最终累计被钳制到安全有限范围，最终坐标、边界与裁剪不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 复杂固定场景重复布局确定一致
- **WHEN** 对包含嵌套固定定位、粘性祖先、嵌套 `Scroll`/`Auto`、固定节点内粘性或滚动后代、固定节点内绝对定位、非有限 inset、隐藏祖先、隐藏固定祖先、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部几何、裁剪、可见性、层叠顺序及显示结果逐项相同

### Requirement: 缺省兼容、双后端一致与架构红线

position 缺省、`Static`、`Relative`、`Absolute`、`Sticky` 场景、四边 inset 缺省或 `Auto` 以及零滚动偏移的现有布局 SHALL 保持既有几何、裁剪、可见性、显示列表、命中与 CPU/GPU 像素基线。含固定、粘性或两者与滚动组合的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，两个后端 SHALL 在既有容差内产生一致结果。工作区 SHALL NOT 引入新 crate 或第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解释器、JIT 或 tracing GC。

#### Scenario: 缺省与既有定位基线不回归
- **WHEN** 分别运行 `320 x 200` 垂直切片缺省场景与原有相对定位、绝对定位、固定定位、隐藏裁剪、零偏移滚动和层叠场景
- **THEN** 节点几何、命令、裁剪、命中与像素结果与改动前基线一致，缺省节点不因新增滚动容器或固定隔离规则改变归一化结果

#### Scenario: 固定定位场景 CPU/GPU 一致
- **WHEN** 运行包含固定视口拉伸、单侧锚定、嵌套固定定位、固定子树自有滚动、祖先滚动隔离、固定节点内粘性或绝对后代、粘性祖先隔离、裁剪逃逸与相对偏移隔离的集成场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的矩形、裁剪与像素结果

#### Scenario: 依赖与安全红线保持
- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 文档与蓝图记录固定定位迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节及成熟度/版本表、`docs/verification.md`，准确记录五变体 `Position`、固定定位始终使用目标视口包含块、固定节点及其固定子树隔离祖先相对、粘性与滚动视觉位移及 `Hidden`/`Scroll`/`Auto` 裁剪、固定子树内部继续支持正常流、相对、绝对、粘性与自有滚动容器、版本 `1.10` 与实际通过的验证命令。文档 SHALL 明确滚动容器基础已实现，仍不包含滚动条、惯性/吸附、滚动事件、完整 CSS sticky 包含块条件和滚动驱动生命周期、`transform`/`translate`、自动对齐、完整 shrink-to-fit、分轴 `overflow`、`clip-path`、grid 与增量布局；不得把本轮描述为完整 CSS 定位或滚动系统。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明固定节点及其子树对祖先相对、粘性与滚动偏移及裁剪的隔离边界、固定子树内部各定位与滚动行为、固定裁剪重置规则与版本 `1.10`，且所有测试数字和命令均来自实际运行结果
