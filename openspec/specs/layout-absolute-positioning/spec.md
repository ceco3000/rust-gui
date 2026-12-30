# layout-absolute-positioning Specification

## Purpose
定义绝对定位基础：公开 `Position::Absolute` 与编译期 `style!` 语法，以最近定位祖先的正常流内容盒或目标视口作为包含块，让绝对节点脱离父级正常流并按确定规则求解尺寸与 inset，同时保持源树关系、相对偏移累计、最终视觉几何、裁剪、显示、命中与层叠规则一致。

## Requirements

### Requirement: Position::Absolute 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省 `None` 和 `Default + Clone + PartialEq`，`Style::apply_over` SHALL 继续对五个字段逐字段覆盖，不改变 `Inset`、五变体 `Overflow`、`Style.overflow_x`/`overflow_y`、`Style.overflow_clip_margin`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Absolute

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，构造并匹配 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`
- **THEN** 五个定位变体均可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，五变体 `Overflow` 与裁剪边距缺省值不受影响

#### Scenario: 显式 Absolute 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `position: Some(Position::Absolute)` 与 `Some(Position::Sticky)`，且其余字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 分别覆盖为 `Absolute` 或 `Sticky`，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

#### Scenario: 绝对定位样式不重写逐轴 Overflow 字段

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Auto)`、`overflow_x: Some(Overflow::Clip)`、`overflow_y: Some(Overflow::Visible)` 与 `overflow_clip_margin: Some(6.0)`，覆盖规则只设置 `position: Some(Position::Absolute)` 与四边 inset
- **THEN** 定位字段按自身规则级联，`overflow`、`overflow_x`、`overflow_y` 与 `overflow_clip_margin` 原值保持不变，绝对定位不把逐轴字段合并为单值、覆盖另一轴或重置裁剪边距

### Requirement: style! 编译期接受 position: absolute

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `absolute`、`fixed` 与 `sticky` 分别直接展开为 `rgui_lang::Position::Absolute`、`rgui_lang::Position::Fixed` 与 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断；五变体 `overflow`、`overflow-x`、`overflow-y` 与 `overflow-clip-margin` 的编译期语法、规则内源码顺序折叠与非法输入由 `layout-overflow-clipping`、`layout-per-axis-overflow` 与 `layout-scroll-container` 规格定义。

#### Scenario: 展开绝对定位声明

- **WHEN** 在 `style!` 中声明 `position: absolute`，并依次把同一 `position` 声明为 `relative` 与 `absolute`
- **THEN** 宏成功展开为 `Some(Position::Absolute)`，重复声明以最后一次为准，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 展开固定定位声明

- **WHEN** 在 `style!` 中声明 `position: fixed`，并声明合法 `overflow: clip` 与 `overflow-clip-margin: 8px`
- **THEN** `fixed` 展开为 `Some(Position::Fixed)`，`overflow` 展开为 `Some(Overflow::Clip)`，裁剪边距展开为 `Some(8.0)`，各声明按源码顺序独立折叠

#### Scenario: 展开粘性定位声明

- **WHEN** 在 `style!` 中声明 `position: sticky`，并声明合法 `overflow: clip` 与 `overflow-clip-margin: 8px`
- **THEN** `sticky` 展开为 `Some(Position::Sticky)`，`overflow` 展开为 `Some(Overflow::Clip)`，裁剪边距展开为 `Some(8.0)`，各声明按源码顺序独立折叠

#### Scenario: 未支持或畸形 position 编译失败

- **WHEN** `style!` 收到空 `position` 值、错误大小写、附带额外 token 的值或未知关键字
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

#### Scenario: 绝对定位与逐轴 overflow 按源码顺序折叠

- **WHEN** 一条规则依次声明 `position: absolute; overflow: clip; overflow-x: visible`，另一条规则依次声明 `overflow-y: auto; overflow: hidden; position: absolute`
- **THEN** 两条规则均展开 `position: Some(Position::Absolute)`；第一条得到 x=`Visible`、y=`Clip`，第二条两轴均为 `Hidden`，定位、溢出与裁剪边距声明互不重置

### Requirement: 绝对节点脱离父级正常流并保留源树关系

系统 SHALL 把 `Position::Absolute` 子节点从父级的正常流参与集合中排除：绝对子节点 SHALL NOT 参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、`gap` 计数、父容器自动尺寸或父级固有尺寸汇总。仅有绝对子节点的自动尺寸父容器 SHALL 只保留自身 padding 等正常流尺寸贡献。与此同时，每个绝对节点 SHALL 保留直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序和确定性的 `LayoutNodeId`；混合正常流与绝对子节点时，节点 IDs、父子关系与源路径 SHALL NOT 因绝对节点后置求解、任一轴滚动偏移、混合轴裁剪或祖先及自身 `translate` 而漂移。绝对节点自身的子节点 SHALL 继续保留为直接后代。`Position::Sticky` SHALL 保持完整正常流参与，不适用本节的脱离正常流规则。

#### Scenario: 绝对兄弟不改变正常流分配

- **WHEN** 行或列 flex 容器包含正常流子节点与额外 `Position::Absolute` 子节点，并设置 `grow`、`shrink`、`order`、主轴与交叉轴尺寸及 gap
- **THEN** 正常流兄弟的位置、尺寸、换行、grow/shrink 结果与 gap 数量不变；设置任意混合 `overflow_x`/`overflow_y` 与逐轴滚动偏移后仍不变

#### Scenario: 仅有绝对子节点的自动父尺寸

- **WHEN** 自动尺寸父容器只包含一个或多个绝对子节点，并设置非零 padding 与非零逐轴滚动偏移
- **THEN** 父容器候选固有尺寸不包含绝对子节点，只保留自身 padding 等正常流贡献，绝对子节点仍出现在直接 `children` 中

#### Scenario: 源顺序、路径与节点身份确定

- **WHEN** 对按源顺序混合正常流、绝对与嵌套绝对节点且祖先具有显式逐轴滚动偏移的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、`children` 顺序、`source_path` 与 `stacking_order` 均与源视图一致，两次结果逐项相同

#### Scenario: 混合轴滚动与裁剪不改变绝对节点源树关系

- **WHEN** 祖先采用 x/y 不同 `Visible`/`Hidden`/`Scroll`/`Auto` 组合并接收非零偏移，父容器含正常流、绝对与嵌套绝对节点
- **THEN** 正常流分配与全部节点 ID、直接父子关系、`children` 顺序和 `source_path` 不变，只有最终视觉位置、逐轴裁剪与可见性发生变化

### Requirement: 绝对定位尺寸按包含块约束求解

系统 SHALL 对横轴和纵轴独立求解绝对节点边框盒，`Inset::Auto` 与缺省 inset SHALL 视为未指定，`Some(Inset::Px(..))` 与 `Some(Inset::Percent(..))` SHALL 视为已指定；百分比 inset、尺寸和 `min/max` 参照包含块对应轴尺寸。两侧都指定且尺寸为自动时，尺寸 SHALL 为先按 `max(0, cb_size - start_inset - end_inset - 2 * margin)` 求拉伸候选，再应用解析后的 `min/max`，该结果直接作为边框盒尺寸且不叠加 padding。两侧都指定且尺寸明确时 SHALL 使用明确尺寸而不拉伸；其余情况 SHALL 沿用既有 `resolve_border_size` 语义，按显式或固有自动尺寸、`box-sizing` 与 `min/max` 求解。根节点为 `Position::Absolute` 时 SHALL 以目标视口为包含块，其未拉伸自动尺寸使用自身固有尺寸而非默认填满视口。祖先任一轴滚动偏移、粘性祖先视觉位移、混合轴裁剪或相对偏移 SHALL NOT 改变包含块尺寸或绝对定位尺寸求解输入。

#### Scenario: 两侧锚定与自动尺寸拉伸

- **WHEN** 包含块为 `(10, 20, 200, 100)`，绝对节点设置 `left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px` 且宽高为自动
- **THEN** 节点边框盒宽为 `160`、高为 `70`，位置为 `(30, 30)`，自动拉伸结果不受 padding 二次加宽，祖先任一轴滚动偏移不改变尺寸

#### Scenario: min/max、box-sizing 与零尺寸包含块

- **WHEN** 拉伸结果被 `min-width`/`max-height` 限制，明确尺寸使用 `ContentBox`，或包含块尺寸为零但四边已指定，且祖先提供任意有限逐轴滚动偏移与混合轴裁剪
- **THEN** `min/max` 与 `ContentBox` 按既有盒模型规则约束最终边框盒，零尺寸包含块仍执行两侧已指定与尺寸求解判断，百分比贡献为零，任一轴滚动偏移或裁剪不参与尺寸求解

#### Scenario: 逐轴滚动偏移不参与绝对尺寸求解

- **WHEN** 同一绝对节点位于不同 `ScrollOffset` 与不同 `overflow_x`/`overflow_y` 组合的祖先下，使用百分比宽度、左右锚定与 `min/max`
- **THEN** 包含块尺寸与求解后的正常流边框盒尺寸完全相同，任一轴滚动和裁剪只影响最终视觉平移与可见性，不改变绝对尺寸求解结果

### Requirement: 绝对定位原点按锚定侧与 margin 求解

系统 SHALL 按包含块区间、已指定侧和归一化后的非负 margin 求解绝对节点起点：起始侧已指定时（包括两侧均指定但尺寸明确的过约束情形）SHALL 使用 `cb_start + start_inset + margin`；仅终点侧指定时 SHALL 使用 `cb_start + cb_size - end_inset - margin - border_size`；两侧都未指定时 SHALL 使用 `cb_start + margin`。横轴起始/终点侧为 `left`/`right`，纵轴起始/终点侧为 `top`/`bottom`。最终 `border_box` 宽高 SHALL 非负，`content_box` SHALL 由 `border_box` 按 padding 内缩钳制得到。祖先任一轴滚动偏移、粘性视觉位移、混合轴裁剪与祖先视觉位移 SHALL NOT 参与绝对定位原点或 margin 求解，只在最终视觉阶段对非固定绝对后代按轴累计。

#### Scenario: 明确尺寸时起始侧优先

- **WHEN** 同一包含块内的绝对节点设置 `left: 12px; right: 30px; top: 8px; bottom: 20px; width: 50px; height: 30px`，并位于具有非零逐轴滚动偏移的容器内
- **THEN** 节点正常流求解位置由 `left` 和 `top` 决定，边框盒为 `(22, 28, 50, 30)`，随后最终视觉阶段再按轴累计允许的祖先滚动偏移

#### Scenario: 单侧锚定、无侧默认与 Auto 回退

- **WHEN** 包含块为 `(10, 20, 200, 100)` 且 `margin: 4px`，分别测试仅终点侧锚定、四边均未指定，以及同轴一侧为 `Auto` 另一侧有效的情形
- **THEN** 求解按起始侧优先、仅终点侧反推与两侧未指定回退执行，`Auto` 视为未指定，任一轴滚动偏移或裁剪不改变该求解结果

#### Scenario: 混合轴祖先只影响非固定绝对后代最终视觉

- **WHEN** 外层祖先设置 `overflow_x: scroll; overflow_y: hidden` 并传入 `ScrollOffset { x: 20.0, y: 40.0 }`，内层祖先设置 `overflow_x: hidden; overflow_y: auto` 并传入 `ScrollOffset { x: 15.0, y: 30.0 }`，包含单侧锚定的非固定绝对节点与固定绝对节点
- **THEN** 两者的绝对定位原点均在求解阶段保持不变；非固定绝对后代只在最终视觉阶段分别累计可滚动轴的钳制偏移，固定绝对节点隔离祖先两轴滚动与裁剪

### Requirement: 最近定位祖先或有效 transform 祖先或视口定义绝对定位包含块
绝对定位节点的包含块 SHALL 取从父链向上最近的满足 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先的 `content_box`。节点自身的有效 `transform` SHALL NOT 使其成为自己的包含块，根节点及节点的有效 `transform` 可作为后代候选；不存在候选祖先时 SHALL 继续使用目标视口。命中同一祖先时仍使用其 `content_box`，不得迁移到 padding box。

#### Scenario: 静态 transform 祖先先于更外层定位祖先

- **WHEN** 绝对节点位于一个 `Position::Static` 且具有有效 `transform` 的祖先内，该祖先 `content_box` 为 `(10, 20, 120, 80)`，更外层还存在定位祖先
- **THEN** 绝对节点选择最近的静态定位 `transform` 祖先作为包含块并按该 `content_box` 求解 inset、百分比尺寸和自动尺寸

#### Scenario: 最近定位祖先与最近 transform 祖先按路径顺序选择

- **WHEN** 绝对节点路径上在不同深度分别存在 `Position::Relative` 祖先和带有效 `transform` 的 `Position::Static` 祖先
- **THEN** 系统选择距离节点最近的任一条件命中祖先，不固定优先定位类型或 `transform` 类型

#### Scenario: 节点自身与根节点候选边界

- **WHEN** 绝对节点自身具有有效 `transform`，且路径上可能只有根节点具有有效 `transform`
- **THEN** 绝对节点自身不成为自己的包含块，根节点有效 `transform` 可作为其祖先候选，无任何候选时才回退目标视口

### Requirement: 绝对节点后代布局与条件固定隔离保持累计不变量
绝对定位节点 SHALL 继续脱离正常流，其正常流/绝对/固定后代按各自规则布局；祖先相对偏移、滚动、粘性与 `translate` SHALL 按允许路径累计到最终视觉几何。绝对节点后代中的固定子树 SHALL 仅在不存在有效 `transform` 祖先时隔离祖先视觉累计与裁剪，存在有效 `transform` 祖先时 SHALL 按普通路径累计。包含块选择与 `transform` SHALL NOT 改变节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。

#### Scenario: 绝对节点后代中固定子树的两种路径

- **WHEN** 绝对节点内部包含固定后代，分别位于无有效 `transform` 祖先与有有效 `transform` 祖先的路径
- **THEN** 前者固定子树重置祖先视觉状态并视口隔离，后者累计祖先滚动、相对/粘性、`translate` 与裁剪，两场景的正常流与树关系不变

#### Scenario: 绝对包含块不影响兄弟正常流

- **WHEN** 向容器加入或移除一个有效 `transform` 的祖先，从而改变内部绝对节点包含块，同时保持其他正常流样式不变
- **THEN** 绝对节点及其固定后代之外的正常流位置、父尺寸、flex 分配和树关系保持不变，仅允许的包含块与视觉结果变化

### Requirement: 最终几何统一驱动裁剪、可见性、显示与原子层叠命中
绝对定位节点及其后代的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` SHALL 由布局树统一写入并供 `display_list` 与 `hit_test` 消费，不得在查询阶段重新读取样式或重算包含块、层叠、裁剪与位移。有效 `transform` 且 `z-index: auto` 的绝对节点 SHALL 作为正常流组中的原子上下文，内部正负后代不得逃逸；固定后代的裁剪则按最近有效 `transform` 祖先条件消费。

#### Scenario: 绝对定位显示与命中共享最终几何

- **WHEN** 对包含有效 `transform` 包含块、重叠绝对节点、原子上下文与可选固定后代的布局树执行布局、显示和命中
- **THEN** 命令矩形和裁剪与节点最终 `border_box`、`clip_rect` 一致，命中遵循最终可见性与 `stacking_order`，且不重新计算祖先包含块

#### Scenario: 绝对 Auto 上下文不逃逸

- **WHEN** 绝对节点使用 `z-index: auto` 且具有有效 `transform`，内部包含负整数与正整数后代，外层存在重叠节点
- **THEN** 绝对节点作为原子上下文整体按正常流组排序，内部后代仅在内部排序，不能逃逸到根上下文

### Requirement: 绝对定位按 z-index 与有效 transform 条件建立或参与层叠上下文
绝对定位本身 SHALL NOT 自动创建层叠上下文。非根绝对节点 SHALL 在显式整数 `z_index` 或有效 `Style.transform` 时建立独立上下文；有效 `transform` 且 `z-index: auto` 时形成正常流组原子上下文；同时具有整数 `z-index` 与有效 `transform` 时按整数组和同值源先序排序。根节点始终为根上下文，节点 `transform` 不改变自身 `z_index` 或树顺序。

#### Scenario: 绝对定位上下文条件组合

- **WHEN** 分别测试无 `z-index` 且无 `transform`、仅 `z-index: auto`、仅有效 `transform`、显式整数 `z-index`、以及两者并存的非根绝对节点
- **THEN** 前两者不建立上下文，仅有效 `transform` 建立原子 `Auto` 上下文，显式整数建立整数上下文，两者并存时仍按该整数与同值先序参与父级排序

#### Scenario: 根绝对节点与后代候选

- **WHEN** 根节点为 `Position::Absolute` 或具有有效 `transform`，并包含绝对节点
- **THEN** 根节点始终为根层叠上下文且自身整数不参与父级排序，其有效 `transform` 仅作为后代包含块候选而不改变根身份

### Requirement: 非有限 inset 与极端绝对包含块几何保持有限确定
绝对节点 inset、选定 `content_box`、相对偏移、滚动、粘性、`translate` 与裁剪累计 SHALL 使用有限、确定、无 panic 算法。非有限程序化 `Inset` 与 `Transform` 分量 SHALL 按既有规则归零，有限极端值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，中间累计 SHALL 使用 `f64`；公开几何与裁剪 SHALL 有限、负零归零、宽高非负且 `content_box` 不越出 `border_box`。零视口、零尺寸候选、极端 inset、多层 `transform` 与裁剪空交集 SHALL 重复布局逐项一致。

#### Scenario: 极端绝对包含块重复布局一致

- **WHEN** 对含零视口、零尺寸有效 `transform` 祖先、根/自身候选、非有限/极值 inset 与 `translate`、滚动裁剪和固定后代的视图连续执行两次布局
- **THEN** 两次包含块、正常流/最终几何、`clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，全部公开值有限且无 panic

#### Scenario: 空候选几何安全

- **WHEN** 最近有效 `transform` 或定位祖先的 `content_box` 为零尺寸，且更外层存在非空候选或视口
- **THEN** 绝对节点按最近候选的有限零尺寸几何完成确定性求解，不跳过候选，不产生非有限值或 panic

### Requirement: 缺省绝对定位兼容、双后端一致与架构红线
无有效 `transform` 的既有绝对定位、定位祖先、视口回退、固定后代隔离、显示、命中与 CPU/GPU 像素基线 SHALL 保持兼容。包含有效 `transform` 祖先包含块、根/自身候选、条件固定隔离与 `Auto` 原子上下文的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端在既有容差内一致消费，命中几何与绘制几何一致。工作区 SHALL 保持无环向下依赖，不引入新 crate、第三方依赖、反向边、`unsafe`、运行期动态解释器、JIT 或 tracing GC。

#### Scenario: 无 transform 绝对基线不回归

- **WHEN** 对无 `transform` 的既有定位祖先、视口回退、固定子树隔离、滚动裁剪与层叠场景执行回归和 CPU/GPU 渲染
- **THEN** 包含块、最终几何、裁剪、显示、命中与像素结果与 1.13 基线一致

#### Scenario: 新绝对包含块场景双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含静态 `transform` 祖先、最近候选、根候选、条件固定裁剪与 `Auto` 原子上下文的同一 `DisplayList`
- **THEN** 两个后端在既有容差内产生一致的矩形、裁剪与像素结果，依赖与安全红线检查通过

### Requirement: 文档与蓝图记录版本 1.14 绝对定位迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录绝对定位包含块候选扩展为最近定位祖先或有效 `transform` 祖先的 `content_box`、无视口外候选时回退视口、根/自身边界、条件固定隔离、层叠上下文组合、版本 `1.14` 和真实命令结果。文档 SHALL 移除“`transform` 不参与绝对定位包含块或层叠上下文”“固定子树始终逃逸祖先裁剪”的过期声明，并保留完整 CSS 定位、完整 `transform` 与平台能力等非目标。

#### Scenario: 绝对定位文档与 1.14 证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明最近定位/`transform` 候选、`content_box`、视口回退、条件隔离、层叠组合、版本 `1.14` 和真实双后端结果，且无过期声明
