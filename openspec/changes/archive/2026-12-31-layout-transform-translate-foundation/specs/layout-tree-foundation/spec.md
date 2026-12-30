# layout-tree-foundation Specification

## Purpose
定义 rgui 下一阶段的基础布局真值契约：独立布局树、当前像素盒模型的几何快照、视口裁剪、确定性层叠顺序、基础几何查询与命中测试，以及非法数值的有限性边界。绘制、命中与后续焦点/滚动/可访问性能力共享同一份布局几何。

## MODIFIED Requirements

### Requirement: 布局计算与显示列表生成分层

系统 SHALL 保留 `compute_layout(view, sheet, target)`、`compute_layout_with_scroll_offsets(view, sheet, target, offsets)` 与 `LayoutTree::display_list` 的分层契约。显示列表生成阶段 SHALL NOT 再次解析样式、重算几何、重新求解滚动、定位或 `translate`、重新解析 `Clip` 或重新扩展 `overflow_clip_margin`，且 SHALL 只读取布局树已计算的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`。兼容入口 `build_display_list` SHALL 等同于零偏移布局后调用 `LayoutTree::display_list`。

#### Scenario: 从同一布局结果生成显示列表

- **WHEN** 对包含五变体混合轴、嵌套 `Clip`、裁剪边距、滚动、定位、固定隔离与 `translate` 的视图执行布局后调用 `display_list`
- **THEN** 每个可见节点命令使用布局树中的最终 `border_box` 与 `clip_rect`，显示阶段不再次计算 `translate`、`Clip` 或边距，结果与兼容两步流程一致

#### Scenario: 兼容入口与显式两步流程一致

- **WHEN** 分别调用 `build_display_list(root, sheet, target)`、`compute_layout(root, sheet, target).display_list()` 与空偏移表的显式滚动布局再生成显示列表
- **THEN** 三个 `DisplayList` 的目标、清屏颜色、命令数量、顺序、几何、颜色与裁剪字段完全一致

#### Scenario: 混合轴布局结果直接驱动显示列表

- **WHEN** 对含 x/y 不同溢出模式、单轴滚动、单轴裁剪、`Clip` 扩展边距、逐轴粘性、固定隔离与 `translate` 的视图执行显式滚动布局后调用 `display_list`
- **THEN** 显示列表只读取布局树已计算的 `overflow_x`/`overflow_y` 结果、最终 `border_box`、合成 `clip_rect` 与可见性，不解析样式、重新累计 `translate` 或重新执行逐轴求交

### Requirement: 布局树提供完整的基础几何、关系与稳定标识

系统 SHALL 提供 `LayoutTree`、`LayoutNode` 与 `LayoutNodeId` 公开模型。每个节点 SHALL 可查询唯一标识、父节点、子节点、标签、来源视图 ID 快照、`source_path`、正常流几何、最终视觉 `border_box` 与 `content_box`、有效 `clip_rect`、可见性、层叠顺序、定位与 `translate: Point` 元数据、滚动位移信息以及权威字段 `overflow_x: Overflow`、`overflow_y: Overflow` 与归一化 `overflow_clip_margin: f32`。`LayoutNode.translate` SHALL 只记录节点自身归一化平移而不含祖先累计；`LayoutNode.overflow` SHALL 保留为兼容聚合投影，优先级为 `Visible < Clip < Hidden < Auto < Scroll`。定位、滚动、裁剪、边距或 `translate` SHALL NOT 改变直接父子关系、`children` 顺序、`source_path` 或节点身份。

#### Scenario: LayoutNode 公开逐轴权威字段与聚合投影

- **WHEN** 对含 `Clip`、混合轴溢出、裁剪边距、嵌套滚动与定位节点的视图执行两次相同布局
- **THEN** 两个结果逐项相同，节点公开精确 `overflow_x`/`overflow_y`、归一化 `overflow_clip_margin` 与按五变体优先级得到的 `overflow` 投影，内部裁剪行为只读取逐轴字段

#### Scenario: 查询嵌套布局树的父子和来源关系

- **WHEN** 对含正常流、相对、绝对、固定、粘性、滚动与 `Clip` 祖先的视图计算布局
- **THEN** 每个节点的父节点、子节点顺序、`source_path` 与当前修订内节点身份保持稳定，视觉位移和裁剪不改变源树结构

#### Scenario: LayoutNode 公开自身 translate 与最终几何

- **WHEN** 对同时含自身 `translate`、祖先 `translate`、滚动、相对与粘性视觉位移的嵌套节点执行布局
- **THEN** 每个公开 `LayoutNode.translate` 只等于节点自身归一化平移，最终 `border_box` 与 `content_box` 累计允许的视觉位移及祖先和自身 `translate`，正常流几何与源树关系保持原值

#### Scenario: 重复计算产生确定结果

- **WHEN** 对完全相同的含嵌套逐轴滚动、粘性、相对、绝对、固定、`translate`、`Hidden`/`Clip` 裁剪、裁剪边距与显式 `z-index` 的视图、样式表、视口与偏移映射连续执行两次布局计算
- **THEN** 两次结果的节点数量、节点标识、父子和来源路径、全部正常流与最终视觉矩形、逐轴滚动累计、粘性位移、公开 `translate`、`overflow_x`/`overflow_y`、`overflow` 投影、裁剪边距、可见性、裁剪区域与层叠顺序逐项相同

#### Scenario: 节点标识仅承诺单次布局修订内稳定

- **WHEN** 公开布局结果、保存节点标识，并随后修改滚动偏移或重建视图
- **THEN** 文档明确说明该标识只在当前 `LayoutTree` 内有效，不承诺节点增删、重排或重新滚动后仍指向同一视图节点；运行时滚动状态使用 `source_path` 而非旧 `LayoutNodeId`

### Requirement: 当前像素盒模型产生可查询的边框盒与内容盒

系统 SHALL 在既有像素兼容盒模型上输出显式几何：根节点、行/列 flex、自动尺寸、`box-sizing`、`min/max`、独立 `row-gap`/`column-gap` 与百分比尺寸均保持既有正常流求解。`Position::Sticky` SHALL 与 `Static` 等价参与正常流、flex 分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父容器尺寸与固有尺寸计算；其子节点按未移位正常流 `content_box` 排布。`Position::Absolute` 与 `Fixed` 不参与父级正常流尺寸贡献，分别以最近定位祖先或目标视口为包含块求解。逐轴 `Scroll`/`Auto`、相对、粘性与 `translate` 位移 SHALL 只进入最终视觉阶段；各轴 `Visible` 不裁剪不滚动、`Hidden` 只裁剪不滚动；最终 `content_box` 由最终 `border_box` 按 padding 内缩得到。固定节点及固定子树隔离祖先滚动、相对、粘性视觉位移与继承 `translate`，但保留固定自身 `translate`。

#### Scenario: 现有嵌套面板坐标保持不变

- **WHEN** 使用 `320x200` 视口、根 `padding: 16px`、面板 `height: 168px; padding: 16px; gap: 12px` 且包含 `height: 24px` 与 `180x44` 子节点的现有列布局场景执行布局
- **THEN** 根边框盒为 `(0, 0, 320, 200)`，面板边框盒为 `(16, 16, 288, 168)`，第一子节点边框盒为 `(32, 32, 256, 24)`，第二子节点边框盒为 `(32, 68, 180, 44)`，并与现有绘制命令矩形一致

#### Scenario: 内容盒为边框盒的 padding 内缩结果

- **WHEN** 查询设置了 `padding` 的节点，并分别使用缺省 `BorderBox` 与 `ContentBox` 下的显式尺寸、百分比尺寸、绝对定位拉伸尺寸、固定定位视口拉伸尺寸或产生视觉位移的粘性节点
- **THEN** 其最终 `content_box` 始终由最终视觉 `border_box` 按四边 `padding` 内缩得到；行/列子节点的排布基准来自未移位正常流 `content_box`，粘性子节点按未移位正常流 `content_box` 排布后代，定位拉伸结果直接作为边框盒尺寸，相邻正常流子节点之间只加入一次对应主轴间距，`ContentBox` 显式边框盒候选为解析值加 `2 * padding` 后再受 `min/max` 约束

#### Scenario: 百分比尺寸与独立间距进入同一布局树

- **WHEN** 行容器内容盒为 `200 x 100`，正常流子项声明 `width: 50%; height: 20px`，容器设置 `column-gap: 10px; row-gap: 5px`，并另包含不参与正常流尺寸贡献的绝对与固定子节点以及参与正常流贡献的粘性子节点
- **THEN** 正常流与粘性正常流占位按容器未移位 `content_box` 起点与对应间距定位，百分比尺寸为 `100px`，绝对与固定子节点不改变正常流结果，粘性视觉位移不回写父布局，布局树查询与显示列表、命中共享同一最终几何

#### Scenario: 过量 padding 不产生负尺寸或越出边框盒的内容盒

- **WHEN** 节点的 padding 输入大于边框盒对应尺寸，包括 `ContentBox`、绝对或固定自动拉伸、粘性祖先内容盒过小与 `max-width`/`max-height` 将最终边框盒钳小的组合
- **THEN** 内容盒宽高被钳制为非负值，内容盒的右边界和下边界不越过最终边框盒对应边界，布局不得 panic 或产生负宽高

#### Scenario: 相对偏移只改变最终视觉几何

- **WHEN** 在既有嵌套列布局上仅给一个子节点设置 `position: relative` 与 `left`/`top` 偏移，并在另一运行中给其父容器添加相对偏移
- **THEN** 正常流尺寸、兄弟间距与容器尺寸不变；子节点及后代的最终 `border_box`/`content_box` 平移自身与祖先累计偏移，`content_box` 仍保持相对最终 `border_box` 的 padding 内缩关系

#### Scenario: translate 不改变正常流并更新最终几何

- **WHEN** 对同一行/列 flex 视图仅给节点或其祖先添加有限 `Transform::Translate`，保持尺寸、margin、padding、flex 属性、`order` 与定位字段不变
- **THEN** 节点数量、ID、父子关系、`children` 顺序、`source_path`、正常流几何、尺寸分配与滚动范围不变；节点公开 `translate` 记录自身归一化平移，最终 `border_box`/`content_box` 在滚动、相对和粘性视觉位移之后累计祖先及自身 `translate`

#### Scenario: 固定边界重置祖先 translate 并保留自身平移

- **WHEN** 固定节点位于具有 `translate`、相对位移、粘性位移与滚动偏移的祖先内，固定节点自身也设置 `translate`，并包含非固定后代与嵌套固定节点
- **THEN** 外层固定节点及其非固定后代不累计固定边界之上的祖先位移，但累计固定节点自身 `translate`；嵌套固定节点再次重置外层固定节点传播的 `translate` 并重新以目标视口求解

#### Scenario: 绝对定位与相对偏移分别作用于最终几何

- **WHEN** 在既有嵌套列布局上把子节点设为 `Position::Absolute` 并按包含块求解，同时给其相对或粘性定位祖先添加偏移或视觉位移
- **THEN** 绝对定位求解和正常流尺寸、兄弟间距与容器尺寸不因相对偏移或粘性位移重算；该节点及后代最终 `border_box`/`content_box` 叠加绝对求解结果与允许的祖先相对偏移、粘性视觉位移，`content_box` 仍保持相对最终 `border_box` 的 padding 内缩关系

#### Scenario: 固定定位始终按视口求解且脱离父级正常流

- **WHEN** 目标视口为 `320 x 200`，正常流或粘性容器内容盒为 `(10, 20, 100, 50)`，其中包含设置 `position: fixed; left: 10%; top: 25%; width: 50%; height: 20px` 的节点并另有正常流兄弟
- **THEN** 固定节点以 `320 x 200` 视口为包含块求解，不改变父容器尺寸、正常流兄弟位置或容器间距，`left`、`top` 与宽度分别解析为 `32`、`50` 与 `160`，其 `relative_offset` 为 `(0, 0)`，且不累计祖先滚动或粘性视觉位移

#### Scenario: 固定节点内容盒隔离祖先偏移并作为绝对后代包含块

- **WHEN** 固定节点位于设置非零相对偏移、滚动偏移或粘性视觉位移的祖先内，其内部包含设置相对偏移的正常流后代、粘性子节点与设置绝对定位的后代
- **THEN** 固定节点及其内部正常流、相对、绝对与粘性后代不累计固定节点之上祖先的相对偏移、滚动偏移或粘性视觉位移，固定节点内部的相对偏移、自有逐轴滚动与粘性位移仍按本地规则累计；固定节点自身 `relative_offset` 为 `(0, 0)`，其解析后的正常流 `content_box` 作为内部绝对后代的最近定位祖先包含块，且所有最终 `content_box` 仍为最终 `border_box` 的 padding 内缩

#### Scenario: 粘性节点保持正常流占位而位移只进入最终视觉几何

- **WHEN** 分别对同一行/列布局仅把某子节点的 `position` 从 `Static` 改为 `Sticky` 并设置产生非零位移的 inset，保留 `order`、`grow`、`shrink`、gap、交叉轴尺寸与子节点
- **THEN** 节点数量、ID、直接父子关系、`children` 顺序、`source_path`、父容器尺寸、兄弟位置与全部未移位正常流几何与静态基线相同；粘性节点最终 `border_box`/`content_box` 包含本地粘性位移与允许的祖先滚动、视觉位移，`relative_offset` 为 `(0, 0)`，其子节点按未移位正常流内容盒排布后再在最终视觉阶段继承适用位移

#### Scenario: 粘性祖先提供未移位绝对包含块

- **WHEN** 一个 `Position::Sticky` 祖先因视口与父内容盒约束产生非零视觉位移，其内容盒具有 `padding` 且内部包含 `Position::Absolute` 后代，另有普通相对或粘性祖先视觉偏移
- **THEN** 绝对后代以最近定位祖先中粘性节点的未受粘性位移、祖先滚动或祖先视觉位移改写的正常流 `content_box` 完成绝对定位求解，再在最终视觉阶段继承适用的祖先相对偏移、滚动偏移与粘性位移，最终 `content_box` 仍为最终 `border_box` 的 padding 内缩

#### Scenario: 嵌套粘性位移累计且固定子树隔离

- **WHEN** 一个相对或粘性祖先产生视觉位移，其内部包含未定位后代、相对后代与另一个本地求解位移的粘性后代，并另包含固定节点及其正常流、相对、绝对与粘性后代
- **THEN** 非固定视觉后代累计适用祖先相对偏移、滚动偏移与粘性位移并保留各自本地求解结果，嵌套粘性阈值仍只使用未移位正常流几何；固定节点及其固定子树不累计固定节点之上的祖先相对偏移、滚动偏移或粘性视觉位移，固定子树内部各定位后代仍按本地规则累计

#### Scenario: 滚动不改变正常流尺寸与兄弟位置

- **WHEN** 对同一行/列 flex 视图分别使用零偏移与嵌套非零 `ScrollOffset` 计算布局，或仅将容器从 `Visible` 改为 `Scroll`
- **THEN** 节点数量、ID、父子关系、来源路径、全部正常流尺寸、兄弟位置、flex 分组、主轴推进、gap 计数与固有尺寸贡献逐项相同

#### Scenario: 滚动与定位在最终几何中累计

- **WHEN** 可滚动容器内包含正常流、相对、绝对、粘性与固定后代，并给容器与嵌套滚动容器施加有限偏移
- **THEN** 非固定后代最终 `border_box` 逐层累计祖先滚动偏移及各自相对、绝对、粘性规则，最终 `content_box` 保持 padding 内缩且不越出最终 `border_box`；固定节点与固定子树不累计祖先滚动并保持目标视口求解

#### Scenario: 过量 padding 与空范围保持有限

- **WHEN** padding 大于边框盒尺寸、容器没有可滚动范围、零视口或滚动偏移超出范围
- **THEN** 内容盒宽高非负且不越出最终边框盒，超出范围的滚动偏移归一化为该轴最大值，空范围为零，不出现负尺寸、非有限值或 panic

#### Scenario: 逐轴滚动只更新对应轴最终几何

- **WHEN** 对同一视图仅修改 `overflow_x` 或仅修改 `overflow_y`，并施加有限双轴 `ScrollOffset`，其中另一轴为 `Visible` 或 `Hidden`
- **THEN** 正常流几何和层叠完全不变；仅 `Scroll`/`Auto` 轴累计对应滚动平移，`Visible`/`Hidden` 轴滚偏移归零，最终 `content_box` 始终位于最终 `border_box` 内

### Requirement: 有效裁剪、可见性与层叠顺序由布局树统一表达

布局树 SHALL 在最终视觉阶段统一计算每个节点的 `clip_rect` 与 `visible`。每个祖先轴 SHALL 按解析后的 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto` 独立处理：`Clip` 轴先将含 `translate` 的最终视觉边框盒区间向两端扩展归一化 `overflow_clip_margin` 再求交，其他非 `Visible` 轴使用原区间求交，`Visible` 轴保持继承区间。固定节点重置两轴裁剪基准并隔离祖先 `Clip`、边距与继承 `translate`，固定自身 `translate` 仍更新其最终边框盒，随后在内部应用自身 `Clip` 与边距。节点仅在最终视觉边框盒与 `clip_rect` 两轴均有正面积交集时可见，空交集归一化为确定空矩形。层叠顺序 SHALL 继续只由既有 `z-index` 与树关系确定，`translate`、五变体溢出、裁剪边距、滚动与定位 SHALL NOT 改写层叠元数据。

#### Scenario: 统一裁剪覆盖五变体与固定重置

- **WHEN** 节点路径包含五变体混合轴、嵌套 `Clip` 与边距、目标视口以及固定子树，路径上同时存在不同 `z-index`
- **THEN** 非固定节点继承扩展后逐轴交集，固定子树重置为目标视口并隔离祖先裁剪与边距，节点 `visible` 与 `clip_rect` 反映统一结果，全部节点 `z_index`、`stacking_context` 与 `stacking_order` 与无裁剪基线一致

#### Scenario: Clip 扩展区间改变可见性但不改变几何

- **WHEN** 正常流后代位于 `Clip` 祖先原始边框盒外但仍位于扩展区间内，另一同位置场景边距为 `0.0`
- **THEN** 后代最终布局几何和父子关系不变，带正边距时在扩展区间内可见，零边距时因无正面积交集而不可见

#### Scenario: 视口外节点不可见

- **WHEN** 正常流、相对、绝对、固定或粘性节点最终视觉边框盒完全位于目标视口之外、宽高为零，或其有效裁剪区域没有正面积
- **THEN** 该节点在布局树中保留来源关系和完整最终视觉几何，但 `visible` 为 `false`，不生成绘制命令且不参与命中

#### Scenario: 部分越界节点保持完整几何并使用视口裁剪

- **WHEN** 正常流、相对、绝对、固定或粘性节点一部分位于目标视口内、一部分位于视口外，且其有效路径上没有适用的 `Hidden`、`Clip`、`Scroll` 或 `Auto` 祖先裁剪
- **THEN** 节点 `visible` 为 `true`，`border_box` 保留完整最终视觉矩形（包括适用滚动、粘性位移且固定节点不累计祖先位移），`clip_rect` 为视口矩形或其与无法逃逸祖先的有效交集，绘制命令携带同一裁剪区域，命中判定同时检查节点最终边框盒与裁剪区域

#### Scenario: 隐藏祖先裁剪后代而不裁剪自身

- **WHEN** 可见节点设置 `overflow: hidden`、`clip`、`scroll` 或 `auto` 且其最终视觉边框盒位于继承的裁剪区域内，其后代包含正常流、相对、绝对、固定与粘性节点并覆盖边框盒内外
- **THEN** 该节点自身保持 `visible`、可使用继承的 `clip_rect` 绘制与命中；除固定子树外的后代（包括粘性节点）按该节点逐轴模式计算 `clip_rect`，`Clip` 轴使用扩展边距后的最终边框盒区间，交集外后代不可见且不命中

#### Scenario: 嵌套隐藏祖先产生逐层交集或空裁剪

- **WHEN** 正常流、相对、绝对或粘性节点路径上存在多个 `Hidden`、`Clip`、`Scroll` 或 `Auto` 祖先，或任一祖先最终视觉边框盒与继承裁剪仅在边界接触、零面积或不相交
- **THEN** 有效裁剪区为全部正面积逐轴交集的逐层结果，粘性节点不重置该交集，嵌套 `Clip` 边距各自扩展后求交，嵌套滚动偏移逐轴累计；任一轴无正面积交集时为确定的有限零宽高矩形，节点不可见，最终视觉几何与父子关系保持不变

#### Scenario: 相对偏移更新最终裁剪但不改变层叠

- **WHEN** 隐藏、裁剪或滚动祖先与后代各自设置相对偏移，同时视图中存在显式整数 `z-index` 节点与粘性节点
- **THEN** 祖先使用偏移后的最终边框盒（`Clip` 轴含裁剪边距扩展）裁剪无法逃逸的后代，视口保持固定；节点 `stacking_order` 仍只按 `z-index` 与树关系确定，不因偏移、滚动或粘性定位变化

#### Scenario: translate 更新最终边框裁剪且不改变层叠

- **WHEN** 隐藏、裁剪或滚动祖先与后代分别设置正负 `translate`，并存在显式整数 `z-index` 节点
- **THEN** 裁剪使用含各自 `translate` 的最终视觉边框盒，平移后无正面积交集的后代 `visible = false` 且不生成命令，移回有正面积交集时恢复可见；所有节点的 `z_index`、`stacking_context` 与 `stacking_order` 与零平移基线一致

#### Scenario: 绝对定位更新最终裁剪但不改变层叠

- **WHEN** 隐藏、裁剪或滚动祖先包含绝对定位后代，同时视图中存在显式整数 `z-index` 节点与粘性节点
- **THEN** 祖先使用其最终边框盒裁剪绝对后代，`Clip` 轴按边距扩展，视口保持固定；节点 `stacking_order` 仍只按 `z-index` 与树关系确定，不因 `Position::Absolute`、滚动或 `Position::Sticky` 自动变化

#### Scenario: 固定节点逃逸祖先隐藏裁剪并保持视口约束

- **WHEN** 目标视口为 `(0, 0, 320, 200)`，多层 `Hidden`、`Clip`、`Scroll` 或 `Auto` 祖先（包括粘性隐藏祖先）边框盒均位于视口一角，其内部包含设置视口 inset 的固定节点及其正常流、相对、绝对与粘性后代
- **THEN** 固定节点及其内部正常流、相对、绝对与粘性后代不继承祖先滚动偏移、裁剪或裁剪边距，有效裁剪基准在固定节点处重置为目标视口，不被固定节点之上的祖先裁剪；它们仍受目标视口约束，部分越出视口时保留完整几何但只在视口交集内绘制和命中

#### Scenario: 隐藏固定容器裁剪正常与绝对后代但不裁剪后续固定后代

- **WHEN** 固定容器自身设置 `overflow: hidden`、`clip`、`scroll` 或 `auto`，内部包含越出其边框盒的正常流、相对、绝对与粘性后代，并另包含一个设置视口 inset 的嵌套固定后代
- **THEN** 固定容器自身不被自身裁剪；除后续固定子树外的后代有效裁剪区与固定容器最终边框盒（`Clip` 轴含裁剪边距扩展）求交，交集外不可见且不可命中；嵌套固定后代重新以目标视口为裁剪基准，可逃逸该固定容器的裁剪

#### Scenario: 粘性节点受祖先隐藏裁剪且自身裁剪使用最终视觉边框盒

- **WHEN** 隐藏、裁剪或滚动祖先边框盒位于视口一角，其非固定粘性后代产生视觉位移并部分或完全越出祖先边框盒；另一粘性容器自身设置 `overflow: hidden`、`clip`、`scroll` 或 `auto` 且产生视觉位移，内部包含正常流、绝对与粘性后代
- **THEN** 前一个粘性节点不重置裁剪基准，仍以祖先最终视觉边框盒（`Clip` 轴含扩展边距）与视口交集决定可见性和命中；后一个粘性容器的自身最终视觉边框盒裁剪其后代，`Clip` 轴使用扩展边距，后代完整几何保留但交集外不可见、不可命中

#### Scenario: 重叠节点的顺序确定

- **WHEN** 父节点与其子节点重叠，同一父节点下两个正常流、绝对定位、固定定位或粘性定位兄弟重叠，且视图不存在显式整数 `z-index`
- **THEN** 子节点的 `stacking_order` 大于父节点，按源视图靠后的兄弟节点 `stacking_order` 大于靠前的兄弟节点，绘制按顺序升序执行，命中按顺序降序检查，滚动与粘性位移不改变该先序

#### Scenario: 显式整数 z-index 参与层叠排序但保留裁剪与可见性

- **WHEN** 根节点下包含重叠的 `Auto`、`Integer(-1)` 与 `Integer(1)` 子节点，其中包含绝对、固定或粘性定位节点，且一个正常流、粘性或固定子树内部节点被隐藏、裁剪或滚动祖先部分裁剪
- **THEN** 最终 `stacking_order` 按负整数、正常流、正整数分组确定，高 `z-index` 不越过适用的祖先或视口裁剪，所有节点仍按最终裁剪规则决定 `visible`、绘制区域与命中资格

#### Scenario: 视口与滚动容器共同裁剪

- **WHEN** 节点最终位于视口内但部分或完全越出 `Hidden`、`Clip`、`Scroll` 或 `Auto` 祖先的最终边框盒
- **THEN** 完整最终几何与树关系保留，部分交集节点 `visible = true` 且 `clip_rect` 为逐层有效交集，`Clip` 轴使用裁剪边距扩展，无正面积交集节点 `visible = false` 且不生成命令或命中

#### Scenario: 固定节点逃逸祖先滚动与裁剪

- **WHEN** 可滚动且隐藏或裁剪的祖先中包含固定节点，固定节点的正常流、相对、绝对与粘性后代越出祖先边框盒但位于目标视口内
- **THEN** 固定节点及其固定子树不继承祖先滚动偏移、裁剪或裁剪边距，裁剪基准重置为目标视口；固定子树内部自有滚动容器与 `Clip` 仍独立裁剪其非固定后代

#### Scenario: 滚动不改变层叠元数据

- **WHEN** 对同一含重叠父子与兄弟的视图只改变 `overflow`、裁剪边距、滚动偏移或粘性视觉位移，不修改 `z-index`
- **THEN** 节点 `z_index`、`stacking_context` 与 `stacking_order` 与零偏移基线逐项一致，滚动后的显示顺序与命中优先级仍只由最终 `stacking_order` 决定

#### Scenario: 混合轴裁剪合成单一 clip_rect

- **WHEN** 路径上的祖先 A 仅裁剪 x 轴、祖先 B 仅裁剪 y 轴，其中 `Clip` 轴带非零裁剪边距，且目标节点的最终视觉边框盒跨过两个祖先边框
- **THEN** 内部先分别计算 x、y 区间交集再合成为唯一的 `clip_rect`，不把 `Visible` 轴误裁到祖先边框盒；两轴均有正面积时 `visible = true`，任一轴无正面积时归一化为确定空矩形且节点不可见

### Requirement: 基础几何类型提供一致、安全的包含与相交查询

`rgui-graphics-core` SHALL 提供 `Point` 类型，并为 `Rect` 提供点包含与矩形相交查询。`Rect::contains(Point)` SHALL 使用左/上包含、右/下不包含的半开区间；`Rect::intersection(Rect)` SHALL 仅在两矩形具有正面积重叠时返回交集，不得以边界接触视为相交。逐轴滚动容器裁剪、内部区间求交与合成后的最终 `clip_rect`、命中与显示命令 SHALL 复用同一几何语义；两个查询在非法或非有限输入下 SHALL 安全返回 `false` 或 `None`。实现逐轴裁剪时 SHALL 通过条件区间求交保留 `Visible` 轴，不得直接对两轴均调用 `Rect::intersection` 造成误裁。

#### Scenario: 半开边界点判定

- **WHEN** 使用 `(10, 20, 30, 40)` 的矩形及滚动平移后的节点 `border_box` 查询四个角、裁剪边界与内部点
- **THEN** `(10, 20)` 与矩形内部点返回包含，`(40, 20)`、`(10, 60)` 与更右/更下边界点不包含，结果为 `false`；裁剪交集仅保留正面积部分

#### Scenario: 正面积交集

- **WHEN** 两个矩形具有正面积重叠
- **THEN** `intersection` 返回重叠区域矩形；当两个矩形仅共享一条边或一个角，或任一矩形宽高非正、含非有限值时，返回 `None`

#### Scenario: 非有限点不命中

- **WHEN** 向 `Rect::contains` 传入含 `NaN` 或无穷坐标的点，或向 `intersection` 传入宽高非正、含非有限边界的矩形
- **THEN** 返回 `false` 或 `None`，不发生 panic 或产生不确定结果

#### Scenario: 单轴裁剪不依赖普通二维交集

- **WHEN** 继承视口 x 区间为 `[0, 320]`、y 区间为 `[0, 200]`，祖先设置 `overflow_x: hidden`、`overflow_y: visible` 且边框盒为 `(0, 0, 100, 50)`
- **THEN** x 区间与 `[0, 100]` 求交、y 区间保持 `[0, 200]`，合成 `clip_rect` 为 `(0, 0, 100, 200)`，不会因调用二维 `Rect::intersection` 被误裁成高度 `50`

### Requirement: 命中测试返回最上层可见节点

系统 SHALL 提供 `LayoutTree::hit_test(Point) -> Option<LayoutNodeId>`。命中测试 SHALL 忽略非有限查询点与不可见节点，按最终 `stacking_order` 从高到低检查，仅当查询点同时位于节点最终有效 `clip_rect` 与含 `translate` 的最终视觉 `border_box` 内时返回该节点。`clip_rect` SHALL 已包含最终平移、`Clip` 轴裁剪边距与祖先裁剪后的交集，命中阶段 SHALL NOT 重新解析 `transform`、累计 `translate`、解释 `Clip` 或边距。背景色与边框存在与否不得影响命中资格。

#### Scenario: 扩展区间内外命中一致

- **WHEN** 一个可见后代的最终边框盒位于祖先 `Clip` 扩展区间内但部分或全部位于原始边框盒外，分别查询扩展区间内与区间外点
- **THEN** 扩展区间内且属于最终边框盒的点可命中该节点，区间外点不可命中，不可见节点永不参与排序

#### Scenario: 最上层可见节点优先

- **WHEN** 两个可见节点的最终 `clip_rect` 与最终边框盒在查询点重叠且二者 `stacking_order` 不同
- **THEN** 命中测试返回 `stacking_order` 较高的节点，与显示列表顺序一致

#### Scenario: 重叠兄弟节点由上层节点获胜

- **WHEN** 两个可见兄弟节点经滚动或粘性位移后在目标点处重叠且后者按绘制顺序位于上层
- **THEN** `hit_test` 返回靠后兄弟节点的 ID，而不是靠前兄弟节点，命中使用两者最终视觉矩形与有效裁剪区域

#### Scenario: translate 后命中随最终几何移动

- **WHEN** 节点或祖先设置有限 `translate`，分别查询原位置点、平移后最终边框盒内点，以及移出裁剪区后移回的场景
- **THEN** 原位置点不再命中平移后的节点，最终边框盒与 `clip_rect` 交集内的点命中对应上层节点，移出有效裁剪区后不可见且不命中，移回后恢复命中且与显示列表命令几何一致

#### Scenario: 子节点覆盖父节点时子节点获胜

- **WHEN** 一个可见子节点（可产生滚动或粘性位移）的最终边框盒包含目标点，且父节点最终边框盒也包含该点
- **THEN** `hit_test` 返回子节点 ID，因为子节点具有更大的 `stacking_order`

#### Scenario: 透明节点仍可参与命中

- **WHEN** 一个可见节点（包括透明或经滚动平移的粘性节点）未设置背景色与边框，但其最终边框盒和裁剪区域包含目标点，且没有更高层节点覆盖
- **THEN** `hit_test` 返回该节点的 ID

#### Scenario: 边界与裁剪共同约束命中

- **WHEN** 目标点位于节点最终视觉左/上边界或位于裁剪区域内，或位于节点最终视觉右/下边界、有效裁剪之外、视口外，或者节点经滚动、粘性位移后原位置点位于最终边框盒之外
- **THEN** 前者按对应节点与裁剪条件命中，后者返回 `None` 或不返回该节点，滚动或粘性位移前的位置不得继续命中

#### Scenario: 单轴裁剪下的命中区域

- **WHEN** 节点位于仅 x 轴裁剪的祖先内，且祖先 y 轴为 `Visible`；查询点位于节点最终边框盒内、祖先 y 范围外但视口内，或位于祖先 x 范围外
- **THEN** 前者在该轴裁剪与视口有效合成区域内可命中节点，后者被 `clip_rect` 排除而不可命中；命中不再以某一轴的二维交集误裁另一轴

### Requirement: 非法或极端数值不会污染布局树与查询结果

系统 SHALL 对 `overflow_clip_margin`、固定、滚动、视觉与 `translate` 偏移、定位 inset、尺寸约束、区间扩展与裁剪交集使用有限、确定且无 panic 的算法。非有限或负裁剪边距 SHALL 归一化为 `0.0`，正有限值钳制到 `MAX_LAYOUT_EXTENT`；`Transform::Translate` 的非有限分量按 `normalize_signed` 归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`，中间运算使用 `f64`。全部公开坐标、矩形边界与裁剪 SHALL 保持有限且 `-0.0` 归零，宽高非负且 `content_box` 不越出 `border_box`。零视口、极端嵌套与非法输入不得产生 `NaN`、无穷或不确定结果。

#### Scenario: 极端边距与嵌套裁剪保持有限

- **WHEN** 对含零视口、负值、`NaN`、正负无穷或极大裁剪边距、五变体混合轴、嵌套 `Clip`、定位与滚动极端值的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、来源路径、几何、裁剪、可见性、层叠顺序与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 非法命中点与极端矩形安全返回

- **WHEN** 命中查询点含非有限坐标，或基础相交查询收到非有限、负宽高矩形
- **THEN** 命中返回 `None`，相交返回 `None`，不发生 panic 或污染布局树

#### Scenario: 非有限与负尺寸被归一化

- **WHEN** 程序化样式向宽、高、min/max、padding 或 gap 传入 `NaN`、正负无穷或负值，并向定位 inset 与裁剪边距传入非有限或负值
- **THEN** 宽高、间距与裁剪边距的相关非法值按零处理，相对 inset 按零偏移处理，绝对、固定与粘性 inset 以零贡献保留已指定侧语义并继续参与求解，布局仍完成，所有节点最终矩形字段有限且宽高非负，`content_box` 不越出 `border_box`

#### Scenario: 极大有限尺寸不产生无穷矩形

- **WHEN** 样式传入足以在累加中溢出的极大有限像素、极大百分比或大于 `100%` 的百分比尺寸，并配合过量 padding、间距、绝对或固定拉伸、极大粘性 inset、裁剪边距、滚动偏移与视觉偏移
- **THEN** 解析、百分比换算、滚动累计、粘性求解、定位求解、裁剪边距扩展、裁剪交集与偏移累计结果被钳制为有限值，布局树中的坐标、右边界、下边界、滚动位移、粘性位移与偏移仍为有限值，节点矩形保持非负尺寸且不出现 `NaN` 或无穷

#### Scenario: 非有限与极端 translate 归一化且重复布局一致

- **WHEN** 程序化设置 `Transform::Translate` 含 `NaN`、正负无穷、负零或接近及超过 `MAX_LAYOUT_EXTENT` 的有限值，并与其他极端定位、滚动和裁剪组合连续布局两次
- **THEN** 非有限分量归零，有限极值被钳制，公开 `translate` 与所有几何有限且负零归零，两次节点、几何、裁剪、可见性、层叠与显示命令逐项相同且无 panic

#### Scenario: 零视口与极端固定输入保持有限

- **WHEN** 零宽高视口包含使用百分比 inset、百分比宽高、非有限 inset、极大像素或百分比 offset、过量 margin 与 `min/max` 的固定节点或粘性节点，或者固定节点嵌套在具有极大相对偏移、滚动偏移、裁剪边距或粘性视觉位移的祖先内
- **THEN** 零视口百分比贡献解析为零，粘性合法区间按空区间安全得到零位移，固定节点隔离祖先视觉位移、滚动与裁剪；其余极端运算经中间精度与安全钳制产生有限结果，布局不 panic，所有最终坐标、边界与裁剪不含 `NaN` 或无穷，宽高非负且 `content_box` 不越出 `border_box`

#### Scenario: 复杂固定场景重复布局确定一致

- **WHEN** 对包含嵌套固定定位、嵌套粘性定位、嵌套滚动、固定节点内粘性或绝对定位、非有限 inset、`Hidden`/`Clip` 祖先、裁剪边距、层叠冲突和极端数值的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、位置、全部正常流与最终几何、滚动累计、粘性位移、裁剪、可见性、层叠顺序及显示结果逐项相同

#### Scenario: 边缘粘性约束与空区间保持确定

- **WHEN** 粘性节点分别位于零视口、父内容盒尺寸小于自身、视口无法容纳 inset 与节点尺寸、同轴两侧同时指定、非有限 inset 已指定零、父内容盒不足、嵌套滚动和嵌套多祖先位移的极端场景
- **THEN** 合法区间为空时局部位移为零，活动 inset 优先级与非有限已指定零语义确定，全部累计结果有限且不 panic，重复布局一致

#### Scenario: 非有限与越界滚动偏移安全归一化

- **WHEN** 显式滚动映射包含 `NaN`、正负无穷、负值、大于 `MAX_LAYOUT_EXTENT` 的值、超过容器 `max_scroll` 的值、未知路径与指向非滚动容器的键
- **THEN** 非有限与负值按零处理，过大值钳制到安全上限与范围较小值，未知或非滚动键被忽略，所有最终坐标与矩形有限且宽高非负，不 panic

#### Scenario: 极端嵌套滚动场景重复布局一致

- **WHEN** 对包含零视口、极大尺寸、过量 padding、多层滚动、滚动中粘性、固定逃逸、`Hidden`/`Clip` 裁剪、非有限 inset 与显式 `z-index` 的视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、位置、最终几何、裁剪、可见性、层叠顺序与显示命令逐项相同，不含 `NaN` 或无穷

#### Scenario: 命中测试面对非有限点安全返回

- **WHEN** 调用方向 `hit_test` 传入含 `NaN` 或无穷坐标的 `Point`
- **THEN** 返回 `None`，不 panic，也不命中任意节点

#### Scenario: 逐轴非有限偏移与裁剪区间互不污染

- **WHEN** 混合轴容器输入 `ScrollOffset { x: NaN, y: 50.0 }`、极端负数或超过对应轴范围的值，且祖先路径同时含单轴裁剪
- **THEN** 每个轴独立归一化并钳制，`Visible` 轴不产生平移或额外裁剪，任一轴无正交集时 `clip_rect` 为有限空矩形，另一轴记录仍不泄漏为非法值，重复布局逐项一致

### Requirement: 布局与命中改造保持现有渲染与架构兼容

系统 SHALL 保持现有组件包、垂直切片、CPU/GPU 渲染契约与依赖方向不变。五变体 `Overflow` 的既有兼容语义、缺省样式、零滚动偏移、零裁剪边距与零 `translate` 场景的布局、显示、命中与像素基线 SHALL 保持兼容。含 `Clip`、裁剪边距、混合轴、滚动、定位、固定逃逸与受限 `translate` 的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 共同消费，在既有容差内一致；命中几何与绘制使用的最终视觉几何一致。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、运行期动态解释器、JIT 或 tracing GC。

#### Scenario: 现有布局与垂直切片回归通过

- **WHEN** 运行既有布局、组件、垂直切片与 CPU/GPU 测试，并加入包含 `Clip`、裁剪边距、混合轴、嵌套滚动、定位与固定逃逸的场景
- **THEN** 既有布局语义、缺省样式与零偏移零平移像素基线不变，新场景生成单一显示列表并在 CPU/GPU 后端既有容差内产生一致结果

#### Scenario: 命中几何与绘制几何一致

- **WHEN** 对含 `Clip` 扩展区间、定位后代与 `translate` 的同一布局树执行 `display_list` 与 `hit_test`
- **THEN** 被命中节点的最终 `border_box` 与对应命令矩形一致，节点 `clip_rect` 与命令裁剪一致，查询不重新解析样式或重算平移

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、运行期依赖审计与源码静态检查
- **THEN** 依赖拓扑仍为向下无环，组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

#### Scenario: 混合轴布局与旧 API 兼容

- **WHEN** 对既有只使用单个 `overflow` 字段的程序与新增使用 `overflow_x`/`overflow_y`、`Clip` 与 `overflow_clip_margin` 的程序分别执行布局、显示、命中与双后端渲染
- **THEN** 旧程序结果与基线逐项一致，新混合轴程序在同一布局树中正确表达并渲染逐轴裁剪、边距与滚动，两个后端消费同一显示列表且依赖红线保持不变

### Requirement: 布局真值与限制具备可执行文档和蓝图证据

系统 SHALL 提供布局与几何查询文档，说明五变体 `Overflow`、`overflow_clip_margin`、逐轴裁剪与滚动、`Clip` 静态非滚动身份、仅 `Clip` 轴边距扩展、嵌套与固定组合、受限 `transform: translate(...)`、最终视觉累计、单一 `clip_rect`、半开命中、层叠顺序、节点标识有效期、确定性规则与限制。实现完成后 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录版本 `1.13`、实际验证命令、双后端结果与剩余差距。

#### Scenario: 文档解释当前能力与限制

- **WHEN** 开发者只阅读布局、几何、语言子集、架构与蓝图文档
- **THEN** 能确认如何声明五变体、裁剪边距与受限 `translate`、查询含平移的最终裁剪与命中、理解固定隔离，版本记录为 `1.13`，不再声称基础静态 `translate` 未实现，并明确旋转、缩放、矩阵、百分比、`calc`、完整 CSS transform 包含块/层叠上下文、`clip-path`、grid、文本测量与增量布局仍未实现

#### Scenario: 蓝图记录迭代证据

- **WHEN** 验证完成后检查蓝图第 6.1 与 6.4 节、成熟度/版本表与验证记录
- **THEN** 成熟度、覆盖能力、剩余差距、版本 `1.13`、测试数量、CPU/GPU 一致性与审查证据均与实际执行结果一致
