## REMOVED Requirements

### Requirement: 布局计算与显示列表生成分层
**Reason**: 版本 `1.14` 需要把有效 `Style.transform` 的包含块、原子层叠上下文、条件固定隔离与最终视觉计算全部固定在布局阶段，显示列表只消费最终结果。
**Migration**: 改用下方“布局计算与显示列表生成保持分层并消费最终几何（版本 1.14）”。

### Requirement: 布局树提供完整的基础几何、关系与稳定标识
**Reason**: 布局树还需公开层叠上下文与最终几何结果，并明确显式零平移与缺省 `transform` 在上下文语义上可区分，同时保持公开 `translate` 仅表示自身归一化平移。
**Migration**: 改用下方“布局树提供完整的最终几何、上下文元数据与稳定标识（版本 1.14）”。

### Requirement: 当前像素盒模型产生可查询的边框盒与内容盒
**Reason**: 新语义要求有效 `transform` 参与绝对与固定包含块候选，固定节点仅在不存在有效 `transform` 祖先时隔离祖先视觉与裁剪，而正常流、尺寸、滚动和粘性输入保持不变。
**Migration**: 改用下方“当前像素盒模型产生可查询的边框盒、内容盒与定位包含块（版本 1.14）”。

### Requirement: 有效裁剪、可见性与层叠顺序由布局树统一表达
**Reason**: 固定裁剪不再无条件重置，且有效 `Style.transform` 在 `z-index: auto` 下建立必须原子的层叠上下文，旧条款未覆盖这些组合。
**Migration**: 改用下方“有效裁剪、可见性与原子层叠顺序由布局树统一表达（版本 1.14）”。

### Requirement: 基础几何类型提供一致、安全的包含与相交查询
**Reason**: 几何查询现在还要支撑有效 `transform` 上下文下的最终视觉、条件固定裁剪与原子层叠命中，需明确其继续复用统一半开包含与正面积相交语义。
**Migration**: 改用下方“基础几何类型提供一致、安全的包含与相交查询（版本 1.14）”。

### Requirement: 命中测试返回最上层可见节点
**Reason**: 命中顺序必须同时尊重由显式整数 `z-index` 与有效 `transform` 建立的原子层叠上下文，并且不得重新推断有效 `transform` 或重算包含块。
**Migration**: 改用下方“命中测试按最终几何与层叠顺序返回最上层可见节点（版本 1.14）”。

### Requirement: 非法或极端数值不会污染布局树与查询结果
**Reason**: 极端数值与确定性边界还需覆盖显式零平移、有效 `transform` 祖先、根与自身候选、条件固定路径以及原子层叠排序。
**Migration**: 改用下方“非法或极端数值不会污染布局树、上下文或查询结果（版本 1.14）”。

### Requirement: 布局与命中改造保持现有渲染与架构兼容
**Reason**: 兼容性基线需纳入有效 `transform`、条件固定隔离与原子层叠场景，同时继续保证 CPU/GPU 消费同一显示列表和既有依赖安全红线。
**Migration**: 改用下方“布局、命中与 transform 上下文保持现有渲染和架构兼容（版本 1.14）”。

### Requirement: 布局真值与限制具备可执行文档和蓝图证据
**Reason**: 文档必须升级至版本 `1.14`，移除 `transform` 不参与包含块或层叠上下文、固定始终逃逸祖先裁剪/滚动以及零平移等同缺省的过期声明。
**Migration**: 改用下方“布局真值与版本 1.14 限制具备可执行文档和验证证据”。

## ADDED Requirements

### Requirement: 布局计算与显示列表生成保持分层并消费最终几何（版本 1.14）
系统 SHALL 保留 `compute_layout(view, sheet, target)`、`compute_layout_with_scroll_offsets(view, sheet, target, offsets)` 与 `LayoutTree::display_list` 的分层契约。布局阶段 SHALL 从原始 `Style` 读取有效 `transform` 存在性，即 `Style.transform.is_some()`，包括显式 `Transform::Translate { x: 0.0, y: 0.0 }`，并据此统一求解包含块、层叠上下文、最终视觉累计、裁剪、可见性与 `stacking_order`；不得用 `LayoutNode.translate` 的零值推断 `transform` 缺省。显示列表生成阶段 SHALL NOT 再次解析样式、重算几何、重新求解滚动、定位、粘性、`translate`、`Clip`、`overflow_clip_margin`、包含块或层叠分组，且 SHALL 只读取布局树已计算的最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order` 与显示命令字段。兼容入口 `build_display_list` SHALL 等同于零偏移布局后调用 `LayoutTree::display_list`，CPU 与 GPU SHALL 共同消费同一 `DisplayList`。

#### Scenario: 从同一布局结果生成显示列表

- **WHEN** 对包含五变体混合轴、嵌套 `Clip`、裁剪边距、滚动、五类 `Position`、缺省/显式零/非零 `transform` 与条件固定隔离的视图执行布局后调用 `display_list`
- **THEN** 每个可见节点命令只使用布局树中的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，显示阶段不重新解析样式、包含块、层叠分组、`translate`、`Clip` 或边距

#### Scenario: 兼容入口与显式两步流程一致

- **WHEN** 分别调用 `build_display_list(root, sheet, target)`、`compute_layout(root, sheet, target).display_list()` 与空偏移表的显式滚动布局再生成显示列表
- **THEN** 三个 `DisplayList` 的目标、清屏颜色、命令数量、顺序、几何、颜色与裁剪字段完全一致

#### Scenario: 变换上下文和混合轴布局结果直接驱动显示列表

- **WHEN** 对含 x/y 不同溢出模式、单轴滚动、单轴裁剪、`Clip` 扩展边距、逐轴粘性、有效 `transform`、显式零平移、原子 `Auto` 上下文与条件固定的视图执行显式滚动布局后调用 `display_list`
- **THEN** 显示列表只读取布局树已计算的逐轴溢出、最终边框盒/内容盒、合成 `clip_rect`、可见性与原子层叠顺序，不解析样式、重新累计 `translate` 或重新执行逐轴求交

### Requirement: 布局树提供完整的最终几何、上下文元数据与稳定标识（版本 1.14）
系统 SHALL 提供 `LayoutTree`、`LayoutNode` 与 `LayoutNodeId` 公开模型。每个节点 SHALL 可查询唯一标识、父节点、子节点、标签、来源视图 ID 快照、`source_path`、正常流几何、最终视觉 `border_box` 与 `content_box`、有效 `clip_rect`、可见性、层叠上下文标志、层叠顺序、定位与 `translate: Point` 元数据、滚动位移信息以及权威字段 `overflow_x: Overflow`、`overflow_y: Overflow` 与归一化 `overflow_clip_margin: f32`。`LayoutNode.translate` SHALL 只记录节点自身归一化平移而不含祖先累计，且 SHALL NOT 被用作有效 `Style.transform` 存在性的事实源；显式零平移与缺省 `transform` 的内部存在性区别 SHALL 在包含块与层叠上下文结果中确定体现。`LayoutNode.overflow` SHALL 保留为兼容聚合投影，优先级为 `Visible < Clip < Hidden < Auto < Scroll`。定位、滚动、裁剪、边距、`translate` 或有效 `transform` SHALL NOT 改变直接父子关系、`children` 顺序、`source_path`、`z_index` 或节点身份；同一视图、样式、视口与偏移映射的重复布局 SHALL 逐项确定。

#### Scenario: LayoutNode 公开逐轴权威字段、自身平移与上下文结果

- **WHEN** 对含 `Clip`、混合轴溢出、裁剪边距、嵌套滚动、五类定位、祖先/自身 `translate` 与显式零/非零 `transform` 的视图执行两次相同布局
- **THEN** 两个结果逐项相同，节点公开精确 `overflow_x`/`overflow_y`、归一化 `overflow_clip_margin`、按五变体优先级得到的 `overflow` 投影、只含自身归一化平移的 `translate`、最终几何、层叠上下文标志与最终层叠顺序

#### Scenario: 查询嵌套布局树的父子、来源与稳定身份

- **WHEN** 对含正常流、相对、绝对、固定、粘性、滚动、`Clip` 与有效 `transform` 祖先的视图计算布局
- **THEN** 每个节点的父节点、子节点顺序、`source_path`、`z_index` 与当前修订内节点身份保持稳定，视觉位移、包含块切换、层叠原子化与裁剪不改变源树结构

#### Scenario: 重复计算产生确定结果

- **WHEN** 对完全相同的含嵌套逐轴滚动、粘性、相对、绝对、固定、缺省/显式零/非零 `transform`、`Hidden`/`Clip` 裁剪、裁剪边距、显式整数 `z-index` 与原子 `Auto` 上下文的视图、样式表、视口与偏移映射连续执行两次布局计算
- **THEN** 两次结果的节点数量、节点标识、父子和来源路径、正常流与最终视觉矩形、逐轴滚动累计、粘性位移、公开 `translate`、逐轴溢出、裁剪边距、可见性、裁剪区域、层叠上下文与层叠顺序逐项相同

#### Scenario: 节点标识仅承诺单次布局修订内稳定

- **WHEN** 公开布局结果后重新执行相同或不同的布局，并分别比较单次结果内部与跨修订节点标识
- **THEN** 单次修订内的节点标识唯一且稳定可查询，跨修订不承诺标识数值相同，但源树关系、`source_path` 与确定性规则保持一致

### Requirement: 当前像素盒模型产生可查询的边框盒、内容盒与定位包含块（版本 1.14）
系统 SHALL 在既有像素兼容盒模型上输出显式几何：根节点、行/列 flex、自动尺寸、`box-sizing`、`min/max`、独立 `row-gap`/`column-gap` 与百分比尺寸均保持既有正常流求解。`Position::Sticky` SHALL 与 `Static` 等价参与正常流、flex 分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父容器尺寸与固有尺寸计算，其子节点按未移位正常流 `content_box` 排布。`Position::Absolute` 与 `Fixed` 不参与父级正常流尺寸贡献。绝对包含块 SHALL 为最近满足归一化 `Position != Static` 或有效 `Style.transform` 的祖先 `content_box`，固定包含块 SHALL 为最近有效 `Style.transform` 祖先的 `content_box`，不存在时为目标视口；节点自身有效 `transform` 仅作为其后代候选，绝不使节点成为自身包含块。有效 `transform` 严格等于 `Style.transform.is_some()`，包括显式零平移，并 SHALL NOT 改写正常流位置、尺寸、flex、margin、padding、节点关系、`children`、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。逐轴 `Scroll`/`Auto`、相对、粘性、祖先及自身 `translate` 与有效 `transform` 的归一化平移只进入最终视觉阶段；各轴 `Visible` 不裁剪不滚动，`Hidden` 只裁剪不滚动；最终 `content_box` 由最终 `border_box` 按 padding 内缩得到且不越出 `border_box`。固定节点及子树 SHALL 仅在不存在有效 `transform` 祖先时隔离祖先滚动、相对/粘性视觉位移、继承 `translate` 与裁剪基准；存在有效 `transform` 祖先时按普通路径累计并保留自身 `translate`。

#### Scenario: 正常流盒模型与粘性等价保持

- **WHEN** 对同一行/列 flex 视图仅把子节点从 `Static` 改为 `Sticky`，并分别添加缺省、显式 `translate(0, 0)` 与非零有限 `transform` 及祖先滚动
- **THEN** 节点数量、ID、父子关系、来源路径、父尺寸、兄弟正常流位置、flex 分组、主轴推进、gap、滚动范围与粘性求解输入逐项保持不变，显式零平移仍被识别为有效 `transform`

#### Scenario: 有效 transform 上下文与包含块候选分离正常流和最终视觉

- **WHEN** 对含根节点、祖先、节点自身显式零平移与非零 `transform`、相对/绝对/固定/粘性节点及嵌套定位的视图执行布局
- **THEN** 节点自身 `transform` 不作为自身包含块但作为后代候选；绝对与固定包含块均取最近候选的 `content_box`，固定无有效 `transform` 祖先时回退目标视口；正常流几何、尺寸、flex、margin、padding、滚动与粘性输入不受有效 `transform` 影响

#### Scenario: 条件固定隔离取决于有效 transform 祖先

- **WHEN** 两个相同滚动、相对与粘性视图分别移除和保留祖先的显式 `translate(0, 0)`，内部均包含固定节点及固定自身 `translate`
- **THEN** 无有效 `transform` 祖先时固定节点重置祖先滚动、相对/粘性视觉位移、继承 `translate` 与裁剪基准；存在有效 `transform` 祖先时固定节点以最近候选 `content_box` 为包含块并沿普通路径累计这些视觉位移，同时始终保留自身 `translate`

### Requirement: 有效裁剪、可见性与原子层叠顺序由布局树统一表达（版本 1.14）
布局树 SHALL 在最终视觉阶段统一计算每个节点的 `clip_rect`、`visible`、层叠上下文与 `stacking_order`。每个祖先轴 SHALL 按解析后的 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto` 独立处理：`Clip` 轴先将含 `translate` 的最终视觉边框盒区间向两端扩展归一化 `overflow_clip_margin` 再求交，其他非 `Visible` 轴使用原区间求交，`Visible` 轴保持继承区间；仅 `Clip` 轴扩展边距，祖先 `Clip` 与边距 SHALL NOT 改变滚动范围或粘性求解。粘性节点自身任一轴设置 `Clip`、`Hidden`、`Scroll` 或 `Auto` 时 SHALL 不裁剪自身，而用自身含 `translate` 的最终边框盒裁剪符合条件的后代，自身 `Clip` 轴按边距扩展。固定节点 SHALL 仅在路径上不存在有效 `Style.transform` 祖先时重置两轴裁剪基准并隔离祖先 `Clip`、边距、滚动、继承 `translate`、相对与粘性位移；存在有效 `transform` 祖先时沿普通路径受祖先裁剪并以内含块为参考。节点仅在最终视觉边框盒与 `clip_rect` 两轴均有正面积交集时可见，空交集归一化为确定空矩形。根节点 SHALL 始终建立层叠上下文；非根节点 SHALL 仅在归一化显式整数 `z-index` 或有效 `Style.transform` 时建立独立层叠上下文，单独的固定、粘性、相对定位或溢出 SHALL NOT 建立上下文。有效 `transform` 且 `z-index: auto` 的上下文 SHALL 作为正常流组中的原子上下文整体参与父层排序，其内部后代的负、正常与正分组不得逃逸到外层；显式整数上下文保持既有限定分组、同值源先序与原子性。`translate`、溢出、裁剪边距、滚动、粘性位移与定位 SHALL NOT 改写 `z_index`、上下文判定或源先序，显示列表与命中测试 SHALL 共同消费同一最终层叠顺序。

#### Scenario: Clip 边距与粘性自身最终边框盒统一裁剪

- **WHEN** 粘性节点带有效 `translate(0, 0)` 与自身 `overflow_x: clip`、`overflow_y: hidden`、裁剪边距，位于祖先 `Clip` 区域内并滚动到部分越界位置
- **THEN** 粘性节点最终位置受祖先裁剪且不裁剪自身；其含 `translate` 的最终边框盒按 x 轴 `Clip` 扩展区间裁剪符合条件的后代，y 轴使用未扩展区间，空交集后代不可见

#### Scenario: 有效 transform 建立原子 Auto 上下文且后代不逃逸

- **WHEN** 非根节点分别仅带有效 `transform`、仅带显式整数 `z-index`、同时带二者、仅带粘性/固定/相对/溢出，并在子树内含负、正常与正 `z-index` 后代
- **THEN** 仅 `transform` 建立原子 `Auto` 上下文并留在正常流组，显式整数建立整数上下文，单独定位或溢出不建上下文；整数与 `transform` 并存时按整数上下文分组和源先序，所有原子上下文内部后代不得逃逸到外层重新排序

#### Scenario: 条件固定隔离与祖先裁剪、滚动组合

- **WHEN** 粘性/滚动/`Clip`/边距路径中移除或插入显式 `translate(0, 0)` 静态祖先，内部固定节点部分或全部位于祖先裁剪区外且在视口内
- **THEN** 无有效 `transform` 祖先时固定节点逃逸祖先裁剪、滚动与继承 `translate` 并按视口基准处理；有有效 `transform` 祖先时固定节点受祖先裁剪并按普通路径累计，仍保留自身 `translate` 与内部 `Clip` 规则

#### Scenario: 滚动、粘性与 transform 不改写最终层叠优先级

- **WHEN** 滚动、粘性和视觉位移后，带原子 `Auto` 上下文、显式整数上下文和同值 `z-index` 的节点与外部兄弟重叠
- **THEN** 最终 `stacking_order` 只由源树、归一化 `z_index`、根上下文及有效 `transform` 上下文原子性确定，滚动、粘性、`translate` 与裁剪不改写排序

### Requirement: 基础几何类型提供一致、安全的包含与相交查询（版本 1.14）
`rgui-graphics-core` SHALL 提供 `Point` 类型，并为 `Rect` 提供点包含与矩形相交查询。`Rect::contains(Point)` SHALL 使用左/上包含、右/下不包含的半开区间；`Rect::intersection(Rect)` SHALL 仅在两矩形具有正面积重叠时返回交集，不得以边界接触视为相交。逐轴滚动容器裁剪、内部区间求交、条件固定与有效 `transform` 上下文下合成后的最终 `clip_rect`、命中与显示命令 SHALL 复用同一几何语义；两个查询在非法或非有限输入下 SHALL 安全返回 `false` 或 `None`。实现逐轴裁剪时 SHALL 通过条件区间求交保留 `Visible` 轴，不得直接对两轴均调用 `Rect::intersection` 造成误裁；所有公开矩形 SHALL 保持有限、宽高非负且 `-0.0` 归零。

#### Scenario: 半开包含与正面积相交

- **WHEN** 对左/上/右/下边界点调用 `Rect::contains(Point)`，并对边界接触、零面积重叠和正面积重叠的矩形调用 `Rect::intersection(Rect)`
- **THEN** 仅左/上边界点被包含，右/下边界点不包含；边界接触与零面积重叠返回 `None`，仅正面积重叠返回有限交集

#### Scenario: 非法或非有限几何安全返回

- **WHEN** 对含 `NaN`、无穷或非法宽高的矩形与查询点执行包含、相交或最终裁剪
- **THEN** 查询返回 `false` 或 `None`，不 panic、不产生非有限公开几何，并保持宽高非负与负零归零

#### Scenario: 逐轴裁剪保留 Visible 轴

- **WHEN** 祖先分别沿 x、y 轴使用 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto` 组合并带裁剪边距，节点同时含滚动、粘性、固定条件隔离与有效 `transform`
- **THEN** 每个非 `Visible` 轴独立求交，仅 `Clip` 轴扩展边距，`Visible` 轴保留继承区间，最终 `clip_rect` 与命中、显示使用同一语义

### Requirement: 命中测试按最终几何与层叠顺序返回最上层可见节点（版本 1.14）
系统 SHALL 提供 `LayoutTree::hit_test(Point) -> Option<LayoutNodeId>`。命中测试 SHALL 忽略非有限查询点与不可见节点，按最终 `stacking_order` 从高到低检查，仅当查询点同时位于节点最终有效 `clip_rect` 与含 `translate` 的最终视觉 `border_box` 内时返回该节点；同一层叠层级和原子上下文内部按最终层叠顺序及源树先序选择唯一最上层可见节点。`clip_rect` SHALL 已包含最终平移、`Clip` 轴裁剪边距、祖先裁剪、条件固定隔离与有效 `transform` 上下文下的最终求交结果，命中阶段 SHALL NOT 重新解析 `transform`、推断有效 `transform` 存在性、重算包含块、累计 `translate`、解释 `Clip`/边距或重建层叠顺序。背景色与边框存在与否不得影响命中资格；命中几何 SHALL 与 `display_list` 使用的最终视觉几何逐项一致。

#### Scenario: 重叠可见节点按最终层叠返回唯一节点

- **WHEN** 多个带显式整数 `z-index`、原子 `Auto` 上下文、同值源先序节点与不可见节点在查询点重叠，且包含有效 `transform` 与滚动/粘性视觉位移
- **THEN** 命中测试按最终 `stacking_order` 从高到低返回唯一最上层可见节点，原子上下文内部后代不逃逸，背景色和边框存在性不影响结果

#### Scenario: 裁剪、条件固定与命中几何一致

- **WHEN** 对含 `Clip` 扩展区间、祖先裁剪、有效 `transform` 祖先路径内外固定节点、显式零平移与受限 `translate` 的同一布局树执行 `display_list` 与 `hit_test`
- **THEN** 被命中节点的最终 `border_box` 与对应命令矩形一致，节点 `clip_rect` 与命令裁剪一致，命中不重新解析样式、包含块、平移或层叠顺序

#### Scenario: 非有限查询点与空交集节点安全返回

- **WHEN** 调用 `hit_test` 传入含 `NaN` 或无穷坐标的 `Point`，或查询点仅位于不可见节点的空 `clip_rect` 内
- **THEN** 返回 `None`，不 panic，也不命中任何不可见或裁剪为空节点

### Requirement: 非法或极端数值不会污染布局树、上下文或查询结果（版本 1.14）
系统 SHALL 对逐轴滚动范围、偏移钳制、滚动累计、粘性 inset 与合法区间、视觉与 `translate` 累计、padding 内缩、`overflow_clip_margin` 归一化、逐轴裁剪、有效 `transform` 存在性传递、包含块候选、条件固定路径、层叠上下文原子排序、几何查询与命中使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限边距 SHALL 钳制到安全上限；仅 `Clip` 轴扩展。全部公开坐标、矩形边界与裁剪 SHALL 有限且 `-0.0` 归零，宽高非负，`content_box` 不越出 `border_box`；任一轴最终交集无正面积时合成确定空 `clip_rect` 并令 `visible = false`。零视口、零滚动范围、极端/非有限偏移、极端/非有限 inset 与 `translate`、显式零平移、有效 `transform` 祖先、根与自身候选、嵌套滚动与粘性、条件固定及重复布局 SHALL NOT 导致 panic、非有限几何或不确定结果。

#### Scenario: 极端嵌套与重复布局确定

- **WHEN** 对包含零视口、极大尺寸、过量 padding、多层滚动、滚动中粘性、缺省/显式零/非零及极值 `transform`、固定条件隔离、`Hidden`/`Clip` 裁剪、非有限 inset 与显式 `z-index` 的视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、位置、最终几何、裁剪、可见性、层叠上下文、层叠顺序与显示命令逐项相同，全部公开数值有限且无 panic

#### Scenario: 非有限命中与几何查询安全返回

- **WHEN** 调用 `hit_test`、`Rect::contains` 或 `Rect::intersection` 传入含 `NaN`、无穷或极值坐标的输入
- **THEN** 分别安全返回 `None`、`false` 或 `None`，不 panic，不命中任意节点，也不污染布局树或查询结果

#### Scenario: 逐轴非有限偏移与有效 transform 上下文互不污染

- **WHEN** 混合轴容器输入含 `NaN`、极端负数或超过对应轴范围的偏移，祖先路径同时含单轴裁剪、显式零/非零 `transform` 与根或自身候选
- **THEN** 每个轴独立归一化并钳制，`Visible` 轴不产生平移或额外裁剪，有效 `transform` 的存在性不被零值折叠，包含块与层叠排序确定，任一轴空交集时 `clip_rect` 为有限空矩形且重复布局逐项一致

### Requirement: 布局、命中与 transform 上下文保持现有渲染和架构兼容（版本 1.14）
系统 SHALL 保持现有组件包、垂直切片、CPU/GPU 渲染契约与依赖方向不变。五变体 `Overflow` 的既有兼容语义、缺省样式、零滚动偏移、零裁剪边距与无有效 `transform` 场景的布局、显示、命中与像素基线 SHALL 保持兼容；显式 `translate(0, 0)` 与缺省 `transform` 的上下文差异 SHALL 只在版本 `1.14` 契约定义的包含块与原子层叠结果中体现，不改变正常流。含 `Clip`、裁剪边距、混合轴、嵌套滚动、五类定位、固定条件隔离、有效 `transform`、原子 `Auto` 上下文与受限 `translate` 的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 共同消费，在既有容差内一致；命中几何与绘制使用的最终视觉几何一致。工作区 SHALL 保持向下无环依赖，不引入新 crate/第三方依赖、反向边、循环依赖、运行期 HTML/CSS/JS 解析器、`unsafe`、JIT 或 tracing GC。

#### Scenario: 现有布局与垂直切片回归通过

- **WHEN** 运行既有布局、组件、垂直切片与 CPU/GPU 测试，并加入包含 `Clip`、裁剪边距、混合轴、嵌套滚动、五类定位、有效 `transform`、显式零平移与固定条件隔离的场景
- **THEN** 既有布局语义、缺省样式、无 `transform` 零偏移基线不变，新场景生成单一显示列表并在 CPU/GPU 后端既有容差内产生一致结果

#### Scenario: 命中几何与绘制几何一致

- **WHEN** 对含 `Clip` 扩展区间、有效 `transform` 上下文、条件固定后代与受限 `translate` 的同一布局树执行 `display_list` 与 `hit_test`
- **THEN** 被命中节点的最终 `border_box` 与对应命令矩形一致，节点 `clip_rect` 与命令裁剪一致，查询不重新解析样式、包含块、层叠上下文或平移

#### Scenario: 变换上下文的双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含正常流滚动、逐轴粘性、`Clip` 边距、显式零/非零 `transform`、原子 `Auto` 上下文、根/自身包含块候选、条件固定与无 `transform` 固定逃逸的同一 `DisplayList`
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，无 `transform` 的旧基线不回归

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、运行期依赖审计与源码静态检查
- **THEN** 依赖拓扑仍为向下无环，组件直接依赖集合未扩张，不出现新 crate、`unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 布局真值与版本 1.14 限制具备可执行文档和验证证据
系统 SHALL 提供布局与几何查询文档，说明有效 `Style.transform.is_some()`（含显式零平移）、根与非根层叠上下文、`Auto` 原子排序、绝对与固定 `content_box` 包含块候选、固定条件隔离、五变体 `Overflow`、`overflow_clip_margin`、逐轴裁剪与滚动、`Clip` 静态非滚动身份、粘性同轴参考与自身最终边框盒裁剪、最终视觉累计、单一 `clip_rect`、半开命中、节点标识有效期、确定性规则与限制。实现完成后 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录版本 `1.14`、实际验证命令、测试结果、CPU/GPU 一致性与剩余差距。文档 SHALL 移除“`transform` 不参与包含块或层叠上下文”“固定无条件逃逸祖先裁剪/滚动”以及“显式零平移与缺省 `transform` 完全等价”等过期声明，并明确完整 CSS sticky 条件、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`/scroll coupling、`clip-path`、圆角精确裁剪、完整 CSS `transform`（旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc`、三维）、完整 CSS 包含块规则、grid、文本测量与增量布局仍未实现。

#### Scenario: 文档解释版本 1.14 能力、不变量与限制

- **WHEN** 开发者只阅读布局、几何、语言子集、架构与蓝图文档
- **THEN** 能确认如何声明与区分缺省和显式零 `transform`、理解绝对/固定包含块和原子层叠、查询含平移与条件裁剪的最终几何与命中，版本记录为 `1.14`，且剩余能力限制表述准确无过期声明

#### Scenario: 蓝图与验证证据一致

- **WHEN** 验证完成后检查蓝图第 6.1 与 6.4 节、成熟度/版本表、验证记录和实际命令输出
- **THEN** 成熟度、覆盖能力、剩余差距、版本 `1.14`、测试数量、CPU/GPU 一致性、审查与安全红线证据均与实际执行结果一致
