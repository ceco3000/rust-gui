# layout-fixed-positioning Specification

## Purpose
定义固定定位基础：公开 `Position::Fixed` 与编译期 `style!` 语法，始终以目标视口作为包含块，让固定节点脱离父级正常流并复用确定性单轴 inset 求解，隔离祖先相对偏移与隐藏裁剪，同时保持源树关系、最终视觉几何、固定节点作为绝对定位祖先、显示、命中与层叠规则一致。

## Requirements

### Requirement: Position::Fixed 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省均为 `None`，并保持 `Default + Clone + PartialEq`。`Style::apply_over` SHALL 继续对五个字段分别使用 `other.field.or(self.field)` 逐字段覆盖，不改变 `Inset`、`Style.transform`、五变体 `Overflow`、`Style.overflow_x`/`overflow_y`、`Style.overflow_clip_margin`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配 Position::Fixed

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 和 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed` 与 `Position::Sticky`，且匹配全部五个变体
- **THEN** `Position::Fixed` 与 `Position::Sticky` 可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段仍为 `None`，五变体 `Overflow` 与裁剪边距缺省值保持不变

#### Scenario: 显式 Fixed 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `position: Some(Position::Fixed)` 与 `Some(Position::Sticky)`，且其余定位字段一部分设置显式值、一部分为 `None`
- **THEN** `position` 覆盖为对应显式变体，其他显式定位字段覆盖旧值，`None` 字段保留原值，五个定位字段互不串扰且非定位样式保持不变

#### Scenario: 固定定位样式不改变逐轴 Overflow 字段

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Clip)`、`overflow_x: Some(Overflow::Visible)`、`overflow_y: Some(Overflow::Scroll)` 与 `overflow_clip_margin: Some(12.0)`，覆盖规则只设置 `position: Some(Position::Fixed)` 与四边 inset
- **THEN** 定位字段按自身规则级联，五变体溢出、逐轴字段与 `overflow_clip_margin` 原值保持不变，固定定位不把混合轴字段合并、覆盖另一轴或重置裁剪边距

#### Scenario: 固定定位样式不重置 transform

- **WHEN** 基础样式设置非零 `transform: Some(Transform::Translate { x: 12.0, y: -4.0 })`，覆盖规则只设置 `position: Some(Position::Fixed)` 与视口 inset
- **THEN** `transform` 保留原值，固定定位级联不覆盖、归零或重复累计平移

### Requirement: style! 编译期接受 position: fixed

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `fixed` 与 `sticky` 分别直接展开为 `rgui_lang::Position::Fixed` 与 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断；五变体 `overflow`、`overflow-x`、`overflow-y` 与 `overflow-clip-margin` 的编译期语法、源码顺序折叠与非法输入由 `layout-overflow-clipping`、`layout-per-axis-overflow` 与 `layout-scroll-container` 规格定义。

#### Scenario: 展开固定定位声明

- **WHEN** 在 `style!` 中声明 `position: fixed`，并依次把同一 `position` 声明为 `relative`、`absolute`、`sticky` 与 `fixed`
- **THEN** 宏成功展开为 `Some(Position::Fixed)`，重复声明以最后一次为准，`sticky` 展开为 `Position::Sticky`，四边 inset 仍按既有规则展开为 `Some(Inset::...)`

#### Scenario: 未支持或畸形 position 编译失败

- **WHEN** `style!` 收到 `position: FIXED`、`position: Sticky`、`position: STICKY`、`position: fixed extra`、`position: sticky extra`、`position: fixedx`、`position: stickyx`、未知关键字或空 `position` 值
- **THEN** 编译失败并产生包含 `position` 语境的声明错误，不生成可执行样式规则

#### Scenario: 固定定位与逐轴 overflow 声明按源码顺序折叠

- **WHEN** 在一条 `style!` 规则中声明 `position: fixed; overflow: clip; overflow-x: hidden; overflow-clip-margin: 6px`，在另一条规则中按相反顺序声明 `overflow-x: hidden; overflow: clip; overflow-clip-margin: 2; position: fixed`
- **THEN** 两条规则均展开 `position: Some(Position::Fixed)`，第一条得到 x=`Hidden`、y=`Clip` 与边距 `6.0`，第二条得到两轴 `Clip` 与边距 `2.0`，定位、溢出与裁剪边距声明互不重置

### Requirement: 固定节点脱离父级正常流并保留源树关系

系统 SHALL 把 `Position::Fixed` 子节点从父级正常流参与集合中排除：固定子节点 SHALL NOT 参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、gap 计数、父容器尺寸或父级固有尺寸计算，且此排除不受父级 `overflow_x`/`overflow_y` 的逐轴模式或滚动偏移影响。系统 SHALL 仍保留固定子节点的直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序与确定性 `LayoutNodeId`；混合正常流、粘性、绝对定位与固定子节点时，节点 IDs、父子关系与源路径 SHALL NOT 因固定节点后置求解或祖先逐轴滚动偏移而漂移。固定节点自身的子节点 SHALL 继续保留为直接后代，正常流、相对、绝对与粘性后代均按固定节点完成视口求解后的正常流 `content_box` 与相应定位规则布局。

#### Scenario: 固定兄弟不改变正常流分配
- **WHEN** 同一行或列 flex 容器分别包含两个正常流子节点、一个粘性子节点和额外 `Position::Fixed` 子节点，并设置 `grow`、`shrink`、`order`、主轴与交叉轴尺寸及 gap
- **THEN** 正常流与粘性兄弟的位置、尺寸、换行、grow/shrink 结果与 gap 数量不变，父容器尺寸不变，固定子节点的 `order` 不参与父级 flex 分配

#### Scenario: 仅有固定子节点的自动父尺寸
- **WHEN** 自动尺寸父容器只包含一个或多个固定子节点，并设置非零 padding
- **THEN** 父容器的候选固有尺寸不包含固定子节点，只保留父节点 padding 等自身贡献，固定子节点仍出现在父节点直接 children 中

#### Scenario: 源顺序、路径与节点身份确定
- **WHEN** 对按 `[正常流, 固定定位, 正常流, 粘性定位, 嵌套固定定位, 绝对定位]` 源顺序构造的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、children 顺序与 `source_path` 均与源视图一致，两次结果逐项相同，固定节点不因脱离正常流或滚动偏移而丢失树位置

#### Scenario: 混合轴滚动祖先不改变固定源树关系
- **WHEN** flex 父容器设置 `overflow_x: scroll; overflow_y: hidden` 并接收非零 `ScrollOffset`，其源顺序中交替包含正常流、固定、粘性和绝对子节点，连续布局两次
- **THEN** 固定与绝对子节点仍从正常流分配排除，粘性正常流位置不因逐轴滚动变化，节点 ID、直接父子关系、`children` 顺序与 `source_path` 两次完全一致

### Requirement: 固定定位优先取最近有效 transform 祖先 content_box 并回退目标视口
固定节点的包含块 SHALL 取从其父链向上最近的、具有有效 `Style.transform` 的祖先的 `content_box`；不存在任何有效 `transform` 祖先时 SHALL 回退目标视口。节点自身的 `transform` SHALL NOT 使其成为自己的包含块，但根节点或固定节点自身的有效 `transform` SHALL 可作为其内部后代的候选。包含块 SHALL 保持 `content_box`，不得迁移到 padding box；正常定位祖先或静态定位祖先的 `transform` 参与候选，路径顺序以最近祖先为准。

#### Scenario: 最近 transform 祖先定义固定包含块

- **WHEN** 固定节点位于多个有效 `transform` 祖先内，最近候选的 `content_box` 为 `(10, 20, 120, 80)`，固定节点使用百分比 inset 与尺寸
- **THEN** 固定节点以该最近候选的 `content_box` 求解百分比和尺寸，不跳过候选祖先回退视口，也不使用候选的 padding box

#### Scenario: 无有效 transform 祖先时回退视口

- **WHEN** 固定节点路径上只有 `Static`/`Relative`/`Absolute`/`Sticky` 定位祖先但没有有效 `transform`
- **THEN** 固定节点继续以目标视口为包含块，保持旧视口求解结果

### Requirement: 固定节点在选定包含块内复用确定性单轴 inset 求解
固定节点 SHALL 在选定包含块内逐轴复用确定性 inset 求解：同时提供对应方向边界时在可用区间内求解，只提供单侧时按既有规则定位，其余冲突保持既有优先级。有效 `transform` 改变包含块候选时 SHALL 仅改变求解参照与后续允许的视觉累计，不改变单轴求解公式、树关系或正常流求解。

#### Scenario: Transform 祖先包含块与视口回退分别求解

- **WHEN** 同一固定节点的四边 inset 在“最近有效 `transform` 祖先 `content_box`”和“无视口外 transform 祖先的目标视口”两种布局中分别求解
- **THEN** 两轴分别在各自包含块尺寸内按同一确定性规则得到位置与尺寸，不将祖先 `transform` 的位移改写为 inset 零点

#### Scenario: 固定节点自身 transform 不参与自身求解

- **WHEN** 固定节点自身设置非零或显式零 `transform` 并位于普通定位祖先或视口路径中
- **THEN** 该节点自身不作为自己的包含块，其 inset 求解不读取自身 `content_box`，但自身 `transform` 仍作用于最终视觉并成为其后代的候选

### Requirement: 固定节点后代布局与条件视觉隔离保持正常流和树不变量
`Position::Fixed` SHALL 继续脱离正常流并保持自身与兄弟的既有正常流布局不变量；固定节点内部正常流、绝对与嵌套固定后代 SHALL 按各自规则布局。存在有效 `transform` 祖先时，固定节点 SHALL 累计祖先滚动、相对/粘性位移、`translate` 和祖先裁剪；不存在有效 `transform` 祖先时 SHALL 在这些方面重置并隔离祖先视觉状态。固定节点与 `transform` SHALL NOT 改变节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。

#### Scenario: 有候选祖先时累计、无候选时重置

- **WHEN** 同一固定子树分别位于带祖先滚动、相对/粘性位移、非零 `translate` 和裁剪但无有效 `transform` 祖先的路径，以及带有效 `transform` 祖先的路径
- **THEN** 前者按旧规则以视口重置这些祖先视觉状态；后者按普通路径累计祖先位移与裁剪，同时两场景的节点树、`source_path`、`z_index` 与滚动输入保持一致

#### Scenario: 嵌套固定与自身 transform

- **WHEN** 固定节点自身具有有效 `transform`，内部包含正常流、绝对与嵌套固定后代
- **THEN** 外层固定节点作为内部绝对与嵌套固定后代的候选，嵌套固定继续以最近有效 `transform` 祖先的 `content_box` 求解，内部后代不泄漏外层祖先位移

### Requirement: 固定子树仅在无有效 transform 祖先时重置祖先隐藏裁剪
不存在有效 `transform` 祖先的固定节点及其固定子树 SHALL 继续逃逸祖先隐藏裁剪、滚动裁剪和继承平移并采用目标视口裁剪，保持 1.13 隔离结果。存在有效 `transform` 祖先时，固定节点 SHALL NOT 无条件重置祖先裁剪，其最终有效裁剪 SHALL 与祖先滚动、相对/粘性位移、`translate` 及祖先 `Clip`/隐藏裁剪求交。固定节点自身的裁剪规则 SHALL 继续裁剪其内部非隔离后代，嵌套固定节点按自身路径是否具有有效 `transform` 祖先重新判定。

#### Scenario: transform 祖先固定节点仍受祖先裁剪

- **WHEN** 带 `overflow: hidden` 或 `overflow: clip` 的祖先同时具有有效 `transform`，其固定后代位于祖先最终裁剪区之外但位于目标视口内
- **THEN** 固定节点不可见且不可命中，其 `clip_rect` 体现祖先最终有效裁剪，而不再无条件重置到视口

#### Scenario: 无 transform 祖先固定子树保持逃逸

- **WHEN** 固定子树位于无有效 `transform` 的裁剪/平移/滚动祖先中，且固定容器自身裁剪其内部非固定后代
- **THEN** 固定节点及固定子树重置祖先视觉累计与裁剪并使用视口裁剪，固定容器自身的内部越界非固定后代仍被固定容器裁剪

### Requirement: 最终几何统一驱动裁剪、可见性、显示与原子层叠命中
固定节点最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` SHALL 统一由布局树写入，并由 `display_list`、`hit_test` 与后续运行时消费，不得在这些阶段重新解析样式或重算包含块/层叠/裁剪。有效 `transform` 且 `z-index: auto` 的固定节点 SHALL 作为正常流组中的原子上下文，其内部正负后代不得逃逸；固定节点自身 `transform`、祖先 `transform` 与显式整数 `z-index` 的组合结果 SHALL 与显示、命中和滚动查询一致。

#### Scenario: 固定节点显示与命中共享最终结果

- **WHEN** 对有/无有效 `transform` 祖先的固定节点执行布局后调用 `display_list` 与 `hit_test`
- **THEN** 命令矩形等于最终 `border_box`、命令裁剪等于最终 `clip_rect`，命中遵循同一最终验证可见性与 `stacking_order`，查询不重新计算视口回退或祖先累计

#### Scenario: 固定 Auto 上下文原子排序

- **WHEN** 固定节点使用 `z-index: auto` 且具有有效 `transform`，内部包含负整数与正整数后代并与外部兄弟重叠
- **THEN** 固定节点作为正常流原子上下文参与排序，内部后代不逃逸，外部兄弟不能插队到其内部层叠顺序

### Requirement: 固定节点按 z-index 与有效 transform 条件建立层叠上下文
固定定位本身 SHALL NOT 自动建立层叠上下文。非根固定节点 SHALL 仅在归一化 `z_index` 为 `ZIndex::Integer(_)` 或存在有效 `Style.transform` 时建立独立层叠上下文；两者同时存在时按整数所在负、正常、正组参与父级排序，同值按源树先序。有效 `transform` 且 `z-index: auto` 的固定节点 SHALL 作为正常流组原子上下文；根节点始终为根上下文。

#### Scenario: 固定定位的上下文组合

- **WHEN** 分别测试无 `z-index` 且无 `transform`、仅 `z-index: auto`、仅有效 `transform`、显式整数 `z-index` 且无 `transform`、以及显式整数与有效 `transform` 并存的固定节点
- **THEN** 前两者不为非根节点建立上下文，仅有效 `transform` 建立原子 `Auto` 上下文，显式整数建立整数上下文，二者并存时保持整数组与同值先序

#### Scenario: 根固定节点保持根上下文

- **WHEN** 根节点自身为 `Position::Fixed` 并分别设置缺省 `z-index` 与不同整数
- **THEN** 根节点 `stacking_context` 始终为 `true`，自身 `z-index` 不参与父级排序，子级与后代按根上下文规则稳定排序

### Requirement: 非有限 inset 与极端固定包含块几何保持有限确定
固定节点 inset、选定包含块、祖先视觉累计与裁剪 SHALL 使用有限、确定、无 panic 算法。程序化 `Inset` 与 `Transform::Translate` 的非有限值 SHALL 按既有归一化规则归零，有限极端值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，中间累计 SHALL 使用 `f64`；公开坐标与裁剪 SHALL 有限、负零归零、宽高非负且 `content_box` 不越出 `border_box`。零视口、极端 inset、多层有效 `transform` 候选、嵌套固定与空裁剪交集 SHALL 逐项确定且重复布局一致。

#### Scenario: 极端固定包含块重复布局一致

- **WHEN** 对包含零视口、非有限/极值 inset、非有限/极值 `translate`、多层有效 `transform` 候选、嵌套固定与裁剪组合的视图连续执行两次布局
- **THEN** 两次包含块、几何、`clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 缺失与零尺寸包含块安全

- **WHEN** 最近有效 `transform` 祖先的 `content_box` 为零尺寸或空裁剪，而目标视口仍有面积
- **THEN** 固定节点按已选定的空/零尺寸 `content_box` 得到确定有限结果与可见性，不私自回退视口或产生非有限坐标

### Requirement: 缺省固定兼容、双后端一致与架构红线
不存在有效 `transform` 的既有固定场景 SHALL 保持 `1.13` 的视口包含块、祖先视觉隔离、裁剪逃逸、显示、命中与 CPU/GPU 像素基线。包含有效 `transform` 祖先、根/自身候选、条件隔离与 `Auto` 原子上下文的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端在既有容差内一致消费，命中几何与绘制几何一致。工作区 SHALL 保持无环向下依赖，不引入新 crate、第三方依赖、反向边、`unsafe`、运行期动态解释器、JIT 或 tracing GC。

#### Scenario: 无 transform 固定基线不回归

- **WHEN** 对无 `transform` 的既有固定定位、滚动、裁剪、粘性、层叠与显示命中场景运行回归测试和 CPU/GPU 渲染
- **THEN** 包含块、祖先视觉隔离、视口裁剪、命令、命中与像素输出与 1.13 基线一致

#### Scenario: 新固定组合双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含有效 `transform` 祖先、嵌套固定、条件裁剪、显式/自动 `z-index` 与滚动粘性的同一 `DisplayList`
- **THEN** 两个后端在既有容差内产生一致的矩形、裁剪与像素结果，依赖与安全红线检查通过

### Requirement: 文档与蓝图记录版本 1.14 固定定位迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录固定定位脱离正常流、最近有效 `transform` 祖先 `content_box` 候选、无视口外候选时回退目标视口、根/自身候选、条件视觉累计与裁剪隔离、嵌套固定、层叠上下文组合、版本 `1.14` 和真实命令结果。文档 SHALL 移除“固定定位始终以视口为包含块”和“固定子树始终逃逸祖先裁剪”的过期声明，并保留完整 CSS 固定定位、完整 `transform` 与滚动系统等非目标。

#### Scenario: 固定定位文档与 1.14 证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明有效 `transform` 候选优先、无候选视口回退、条件隔离、嵌套固定、层叠组合、版本 `1.14` 和真实双后端结果，且无过期声明
