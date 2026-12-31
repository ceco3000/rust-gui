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

### Requirement: 最近定位祖先或有效 transform/Scale 祖先或视口定义未缩放绝对包含块（版本 1.15）
绝对定位包含块 SHALL 取最近满足 `Position != Position::Static` 或原始 `Style.transform.is_some()` 祖先的未缩放 `content_box`；Translate 与 Scale（含零/负缩放）同等作为候选，`transform_origin` 单独声明不成为候选。节点自身 transform 不成为自身包含块。祖先/自身缩放 SHALL NOT 改变 inset、百分比尺寸、自动尺寸、margin 或包含块几何求解，只作用于最终视觉阶段。

#### Scenario: Scale 祖先的未缩放内容盒

- **WHEN** 静态 Scale 祖先未缩放 `content_box` 为 `(12, 18, 100, 60)`，绝对节点按百分比 inset 与宽高求解
- **THEN** 绝对节点先按该内容盒求解布局，最终视觉再消费祖先缩放链

#### Scenario: 原点声明不改变候选顺序

- **WHEN** 路径上有一个只声明 `transform-origin` 的近祖先和一个更外层定位或 Scale 祖先
- **THEN** 仅原点祖先被跳过，仍按最近有效定位或 transform 祖先选择未缩放内容盒

### Requirement: 绝对节点后代布局与条件隔离保持未缩放累计不变量（版本 1.15）
绝对节点 SHALL 保持脱流、源树、`children` 顺序、`source_path` 与既有累计不变量；祖先滚动、相对/粘性位移和 Translate/Scale 只进入最终视觉链，不得写回绝对后代布局尺寸、绝对包含块、滚动范围/偏移、粘性求解输入或固定条件隔离判定。除自身或祖先有效 transform 改变文本/包含块候选和最终视觉外，其余树与布局输入逐项不变。

#### Scenario: 缩放不改变绝对后代布局

- **WHEN** 对包含绝对节点和嵌套固定的视图仅添加或移除祖先 `scale(2, -0.5)` 或改变原点
- **THEN** 节点数量、树关系、布局盒、包含块、滚动和粘性输入逐项不变，仅最终缩放几何、裁剪、可见和查询变化

#### Scenario: 条件固定按原始有效 transform 判定

- **WHEN** 绝对后代的固定子节点路径上分别只有 `transform_origin` 或存在有效 Scale
- **THEN** 只有原点时不视为有效 transform 祖先，固定继续隔离；存在 Scale 时按未缩放内容盒求解并消费缩放链

### Requirement: 缩放后最终几何统一驱动裁剪、可见性、显示与原子层叠命中（版本 1.15）
绝对节点最终缩放/原点归一化后的 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` SHALL 统一驱动显示列表、命中与交互。裁剪由缩放后祖先最终边框逐轴求交，`overflow-clip-margin` 先本地扩展再随缩放消费；负缩放按最终覆盖区命中，零缩放轴不可见不可命中；查询不得重算包含块/缩放链。

#### Scenario: 缩放绝对节点的裁剪与命中

- **WHEN** 绝对节点带负缩放并位于缩放裁剪祖先内，调用显示列表与命中测试
- **THEN** 命令和命中使用同一最终边框/裁剪与归一化覆盖区，越界或零面积节点无命令且不可命中

#### Scenario: 裁剪边距先扩展再缩放

- **WHEN** 绝对节点设置 `overflow: clip`、裁剪边距与缩放，祖先也缩放
- **THEN** 边距在本地裁剪几何扩展后再乘缩放，最终 `clip_rect` 与可见性按缩放后交集决定

### Requirement: 绝对定位按 z-index 与有效 transform/Scale 条件建立或参与层叠上下文（版本 1.15）
`Position::Absolute` 与 `transform_origin` 本身 SHALL NOT 建立上下文；根、整数 z-index 或有效 Translate/Scale（含零/负缩放）SHALL 建立上下文。仅 transform 触发的 `ZIndex::Auto` 上下文为原子正常流上下文，内部后代不逃逸；绝对定位源树先序与 z-index 决胜保持不变。

#### Scenario: 负缩放绝对节点为原子上下文

- **WHEN** 绝对节点 `z-index: auto` 声明 `scale(-1, 1)`，内部包含正负 z-index 后代，外层有重叠兄弟
- **THEN** 该节点建立原子上下文，内部排序只在自身上下文内生效，外层顺序和命中一致

#### Scenario: 原点不建立绝对上下文

- **WHEN** 绝对节点只有 `transform-origin` 而没有 transform 或整数 z-index
- **THEN** 其 `stacking_context = false`，排序与缺省绝对基线一致

### Requirement: 文档与蓝图记录版本 1.15 绝对定位迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档，记录未缩放绝对包含块、Scale/origin 有效判定、条件固定、缩放裁剪/显示/命中与 `1.15` 真实验证结果，并保留完整 CSS transform 等非目标。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对绝对定位、几何与验证文档
- **THEN** 文档一致说明 1.15 绝对定位与缩放边界、实测命令和剩余非目标，无“Scale 未实现”等过期声明
