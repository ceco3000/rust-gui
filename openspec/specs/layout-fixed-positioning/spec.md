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

### Requirement: 固定节点在选定包含块内复用确定性单轴 inset 求解
固定节点 SHALL 在选定包含块内逐轴复用确定性 inset 求解：同时提供对应方向边界时在可用区间内求解，只提供单侧时按既有规则定位，其余冲突保持既有优先级。有效 `transform` 改变包含块候选时 SHALL 仅改变求解参照与后续允许的视觉累计，不改变单轴求解公式、树关系或正常流求解。

#### Scenario: Transform 祖先包含块与视口回退分别求解

- **WHEN** 同一固定节点的四边 inset 在“最近有效 `transform` 祖先 `content_box`”和“无视口外 transform 祖先的目标视口”两种布局中分别求解
- **THEN** 两轴分别在各自包含块尺寸内按同一确定性规则得到位置与尺寸，不将祖先 `transform` 的位移改写为 inset 零点

#### Scenario: 固定节点自身 transform 不参与自身求解

- **WHEN** 固定节点自身设置非零或显式零 `transform` 并位于普通定位祖先或视口路径中
- **THEN** 该节点自身不作为自己的包含块，其 inset 求解不读取自身 `content_box`，但自身 `transform` 仍作用于最终视觉并成为其后代的候选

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

### Requirement: 固定定位优先取最近有效 transform/Scale 祖先未缩放 content_box 并回退目标视口（版本 1.15）
固定节点 SHALL 在路径存在最近有效 `Style.transform` 祖先（Translate 或 Scale，包括零/负值）时，以该祖先未缩放 `content_box` 作为 inset、百分比和自动尺寸求解包含块；仅当不存在任何有效 transform 祖先时回退目标视口。`transform_origin` 单独声明不使祖先成为候选；节点自身 transform 不成为自身包含块。祖先缩放后的最终视觉内容盒 SHALL NOT 替代未缩放求解包含块。

#### Scenario: Scale 祖先提供未缩放固定包含块

- **WHEN** 一个带 `scale(2, 0.5)` 的静态祖先未缩放 `content_box` 为 `(20, 30, 120, 80)`，内部固定节点使用 left/right 与 top/bottom
- **THEN** 固定节点按 `(20, 30, 120, 80)` 求解布局盒，最终视觉再消费祖先缩放链

#### Scenario: 仅原点祖先不成为候选

- **WHEN** 路径上只有声明 `transform-origin` 但没有 `transform` 的静态祖先
- **THEN** 该祖先不成为固定包含块候选，固定节点继续向上查找或回退视口

### Requirement: 固定节点后代布局与条件隔离保持未缩放正常流和树不变量（版本 1.15）
固定节点及其后代 SHALL 保持既有脱流、源树、`children` 顺序、`source_path` 与正常流布局不变量；祖先或自身 Translate/Scale/transform-origin SHALL NOT 改变固定后代布局尺寸、滚动范围/偏移、粘性求解输入或未缩放包含块。所有缩放/原点效果只进入最终视觉阶段，并由最终布局树字段供查询消费。

#### Scenario: 缩放不写回固定后代求解

- **WHEN** 对含固定节点和嵌套固定的视图仅添加祖先 `scale(-2, 3)` 或改变原点
- **THEN** 固定节点布局盒、包含块求解、正常流、树关系、滚动与粘性输入逐项不变，仅最终视觉几何和裁剪变化

#### Scenario: 固定自身缩放不泄漏到包含块

- **WHEN** 固定节点声明 `scale(0.5)` 且包含绝对与嵌套固定后代
- **THEN** 该固定节点成为后代未缩放包含块候选，后代仍按未缩放 content_box 求解，再消费固定节点缩放链

### Requirement: 固定子树仅在无有效 transform 祖先时重置缩放后的祖先隐藏裁剪（版本 1.15）
不存在有效 transform 祖先时，固定节点及其固定子树 SHALL 继续以目标视口为裁剪基准并重置祖先滚动、相对/粘性、继承变换链与隐藏裁剪。存在有效 Transform/Scale 祖先时，固定节点 SHALL 按普通最终视觉路径消费祖先的平移/缩放变换链与缩放后的最终边框裁剪，祖先 `overflow: clip/hidden`、裁剪边距按先本地扩展再缩放规则生成唯一裁剪。

#### Scenario: Scale 祖先内固定子树受缩放后裁剪

- **WHEN** 带 `scale(2)` 与 `overflow: hidden` 的祖先包含部分越界固定节点
- **THEN** 固定节点受祖先缩放后隐藏裁剪约束，越出最终裁剪交集部分不可见且不可命中，不再重置为目标视口

#### Scenario: 无有效 transform 祖先仍逃逸裁剪

- **WHEN** 祖先有滚动或 `overflow: hidden` 但没有 Translate/Scale，固定节点位于视口内裁剪区外
- **THEN** 固定节点重置祖先裁剪并保持视口裁剪、可见性和命中，固定子树再次进入嵌套固定时重复判定

### Requirement: 最终几何统一驱动缩放裁剪、可见性、显示与原子层叠命中（版本 1.15）
固定节点最终 `border_box`、`content_box`、`clip_rect`、`visible`、`scale`、`transform_origin` 与 `stacking_order` SHALL 统一驱动显示列表、命中测试与无窗口交互。负缩放按轴归一化覆盖区命中；零缩放轴使节点不可见不可命中；`overflow-clip-margin` 在本地先扩展再随节点/祖先缩放。查询不得重新解析样式或重算包含块、变换链与裁剪。

#### Scenario: 缩放固定节点显示命中一致

- **WHEN** 固定节点带负缩放、祖先裁剪和重叠兄弟并调用显示/命中/交互重放
- **THEN** 命令矩形与裁剪等于最终缩放字段，命中与重放按同一 `stacking_order` 选取最上层可见节点，不可见后代无命令且不可命中

#### Scenario: 零缩放固定节点不命中

- **WHEN** 固定节点或祖先具有零缩放轴
- **THEN** 对应固定节点最终 `visible = false`、无显示命令且命中跳过，不产生 panic

### Requirement: 固定节点按 z-index 与有效 transform/Scale 条件建立层叠上下文（版本 1.15）
固定节点 SHALL 仅在根身份、整数 `z-index` 或有效 Translate/Scale 时建立层叠上下文；`Position::Fixed` 与 `transform_origin` 本身不额外建立上下文。由有效 transform 触发且 `z-index: auto` 的固定节点作为原子正常流上下文；内部后代不逃逸，固定脱离正常流但保持排序与命中一致。

#### Scenario: 零缩放固定节点仍为原子上下文

- **WHEN** 一个 `Position::Fixed`、`z-index: auto` 节点声明 `scale(0)`，内部有正负 z-index 后代
- **THEN** 节点 `stacking_context = true`、`visible = false`，内部后代不逃逸且不生成可见命中，缺省 transform 的固定节点保持无上下文基线

#### Scenario: 原点不建立固定上下文

- **WHEN** 固定节点无整数 z-index 与 transform，仅声明原点
- **THEN** 其层叠上下文和排序与缺省固定基线一致

### Requirement: 文档与蓝图记录版本 1.15 固定定位迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档，记录 Translate/Scale/transform-origin 对固定包含块、条件隔离、缩放裁剪、负/零缩放可见命中与 `1.15` 真实验证结果，并保留未实现边界。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对固定定位、几何和验证文档
- **THEN** 文档一致说明未缩放包含块、条件缩放链/裁剪与版本 `1.15` 实测结果，无“Scale 不支持”或“固定始终视口裁剪”的过期声明
