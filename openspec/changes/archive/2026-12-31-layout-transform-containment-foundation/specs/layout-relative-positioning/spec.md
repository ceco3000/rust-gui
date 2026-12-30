## REMOVED Requirements

### Requirement: Position 与 Inset 类型公开并逐字段级联
**Reason**: 公开定位类型与逐字段级联保持不变，但版本 `1.14` 还需保留 `Style.transform` 原始存在性，避免显式零平移在定位级联后被当作缺省。
**Migration**: 改用下方“Position 与 Inset 公开、逐字段级联并保留 transform 存在性（版本 1.14）”。

### Requirement: style! 编译期接受静态 position 与有符号 inset
**Reason**: 宏语法保持兼容，但需明确 `style!` 生成的显式零平移为可区分的 `Some(Transform::Translate { .. })` 并参与 1.14 包含块与层叠判定。
**Migration**: 改用下方“style! 编译期 position/inset 语法与 1.14 有效 transform 映射”。

### Requirement: 相对偏移按方向、同轴优先级与包含块解析
**Reason**: 相对偏移解析不变，但需明确有效 `transform` 不改变相对包含块、正常流内容盒或基础求解输入，且绝对/固定包含块按 1.14 新候选规则独立求解。
**Migration**: 改用下方“相对偏移按方向、同轴优先级与包含块解析（版本 1.14）”。

### Requirement: 相对定位只做视觉平移并保持正常流不变
**Reason**: 相对定位位移仍只进入最终视觉，但有效 `Style.transform` 现在可触发层叠上下文并作为包含块候选；固定隔离仅在无有效 `transform` 祖先时发生。
**Migration**: 改用下方“相对定位仅视觉平移且不回写正常流与有效 transform 上下文（版本 1.14）”。

### Requirement: LayoutNode 公开归一化定位元数据与最终视觉几何
**Reason**: 公开元数据保持兼容，但需明确 `LayoutNode.translate == (0, 0)` 不能推断缺省 `transform`，包含块与条件固定隔离结果必须体现在最终视觉几何中。
**Migration**: 改用下方“LayoutNode 公开定位元数据、自身 translate 与最终视觉几何（版本 1.14）”。

### Requirement: 最终视觉几何驱动固定视口裁剪与可见性
**Reason**: 固定裁剪不再无条件重置视口；存在有效 `transform` 祖先时须以其 `content_box` 为包含块并按普通路径受祖先滚动、视觉累计和裁剪约束。
**Migration**: 改用下方“最终视觉几何驱动逐轴裁剪、条件固定与可见性（版本 1.14）”。

### Requirement: 显示列表与命中统一消费最终视觉几何
**Reason**: 显示与命中还需共享 `Auto` 原子层叠上下文、条件固定路径及有效 `transform` 祖先的最终几何，且不得重新推断零平移是否存在。
**Migration**: 改用下方“显示列表与命中统一消费最终视觉几何与原子层叠顺序（版本 1.14）”。

### Requirement: 相对定位与 z-index 层叠规则独立组合
**Reason**: 相对定位本身仍不建上下文，但有效 `Style.transform`（含显式零平移）必须建立上下文并在 `Auto` 下原子化，旧条款错误地把 `translate` 与层叠完全独立。
**Migration**: 改用下方“相对定位、z-index 与有效 transform 层叠规则组合（版本 1.14）”。

### Requirement: 非有限与极端偏移保持有限确定性
**Reason**: 极端边界现在还需覆盖显式零平移、有效 `transform` 祖先、根/自身候选、条件固定隔离与原子层叠结果。
**Migration**: 改用下方“非有限与极端偏移保持有限确定且不污染有效 transform 判定（版本 1.14）”。

### Requirement: 缺省兼容、双后端一致与架构红线
**Reason**: 旧兼容条款未区分无有效 `transform` 的 1.13 基线与显式零平移、有效 `transform` 祖先和条件固定新路径。
**Migration**: 改用下方“缺省兼容、条件固定、双后端一致与架构红线（版本 1.14）”。

### Requirement: 文档与蓝图记录相对定位迭代边界
**Reason**: 文档必须升级至版本 `1.14`，移除固定无条件逃逸祖先裁剪/滚动与 `transform` 不参与包含块或层叠上下文的过期声明。
**Migration**: 改用下方“文档与蓝图记录版本 1.14 相对定位迭代边界”。

## ADDED Requirements

### Requirement: Position 与 Inset 公开、逐字段级联并保留 transform 存在性（版本 1.14）
系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`，`Inset` SHALL 支持 `Debug + Clone + Copy + PartialEq`。`Style` SHALL 保持五个定位字段缺省为 `None`，`Style::apply_over` SHALL 对定位字段分别执行 `other.field.or(self.field)`，不改变 `Length` 的非负契约、五变体 `Overflow`、逐轴溢出字段或 `overflow_clip_margin`。`Style.transform` SHALL 独立保留其原始 `Option`；显式 `Transform::Translate { x: 0.0, y: 0.0 }` 与 `None` 在定位、溢出与边距级联后仍可区分，不得因归一化平移为零而折叠。

#### Scenario: 定位、溢出与 transform 独立级联

- **WHEN** 基础样式设置 `Relative`、四边非 `Auto` inset、`overflow: Some(Clip)`、`overflow_clip_margin: Some(8.0)` 与显式 `translate(0, 0)`，覆盖规则只设置部分定位字段
- **THEN** 显式定位字段覆盖旧值，`None` 保留旧值，五个定位字段互不串扰，溢出与边距保持不变，`transform` 仍为 `Some(Translate { x: 0.0, y: 0.0 })` 而非 `None`

#### Scenario: 从根模块构造与匹配定位类型

- **WHEN** 调用方从 crate 根导入 `Position`、`Inset` 并构造 `Style`
- **THEN** 五种 `Position` 与 `Auto`/像素/百分比 inset 均可构造、比较和匹配，定位声明不覆盖其他样式字段或 `transform` 存在性

### Requirement: style! 编译期 position/inset 语法与 1.14 有效 transform 映射
`style!` SHALL 在编译期接受大小写敏感的 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`；既有有符号 `top`/`right`/`bottom`/`left` 的 `auto` 或可选符号数值长度语法 SHALL 保持不变。数值部分 SHALL 允许可选前导 `+` 或 `-`、至少一个 ASCII 数字、至多一个小数点，并可选以 `px` 或 `%` 结尾；无单位数字 SHALL 按 `px` 解释。合法值 SHALL 直接展开为 `Position`/`Inset` 公开枚举字面量，同规则重复声明 SHALL 以最后一次为准，不得引入运行期解析。`style!` 的合法 `transform: translate(...)` SHALL 展开为 `Some(Transform::Translate { .. })`，显式 `translate(0, 0)`、单参数零平移与 `-0.0` 归一化不得折叠为 `None`。空定位值、错误大小写、额外 token、未知关键字、畸形 inset 与非法 `transform` SHALL 编译失败并给出对应属性语境诊断。

#### Scenario: 展开合法定位、inset 与零平移

- **WHEN** 在 `style!` 中声明 `position: relative|static|absolute|fixed|sticky`、`top: auto`、`right: +12px`、`bottom: -1.5`、`left: -25%`、重复定位或 inset，以及 `transform: translate(0, 0)`
- **THEN** 宏展开为对应 `Some(Position::...)` 与 `Some(Inset::...)` 字面量，裸数字按 `Px`、零值规范化并按最后声明覆盖，`transform` 展开为 `Some(Translate { x: 0.0, y: 0.0 })`，不生成运行期解析

#### Scenario: 非法定位、inset 或 transform 编译失败

- **WHEN** `style!` 收到空 `position`、`position: STICKY`、`position: Sticky`、额外 token、未知关键字、空 inset、`AUTO`、`calc(10px)`、`1rem`、`1e2px`、`NaN`、非有限值，或收到非法 `transform`
- **THEN** 编译失败并给出对应 `position`、inset 或 `transform` 属性语境诊断，不生成可执行规则

### Requirement: 相对偏移按方向、同轴优先级与包含块解析（版本 1.14）
系统 SHALL 在 `Position::Static`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky` 或 position 缺省时忽略全部 inset，并把本地相对偏移解析为零。系统 SHALL 仅在 `Position::Relative` 时逐轴解析相对偏移：`top` 有效值产生向下位移、`bottom` 有效值产生向上位移、`left` 有效值产生向右位移、`right` 有效值产生向左位移，负值反向；同一轴同时存在有效值时 `top` SHALL 优先于 `bottom`，`left` SHALL 优先于 `right`。`Inset::Auto` 与缺省值均视为未指定，使该侧回退到同轴另一侧，两侧都未指定时该轴偏移为零。百分比 inset 的横轴 SHALL 参照包含块宽度、纵轴参照包含块高度；非根相对节点的包含块为父节点未滚动的正常流 `content_box`，根节点的包含块为目标视口，零尺寸包含块解析为零百分比偏移。祖先各轴的 `overflow_x`/`overflow_y`、对应轴滚动偏移与有效 `Style.transform` SHALL NOT 改变相对偏移包含块、正常流内容盒或基础求解输入；单轴裁剪不得改写另一轴百分比参照。绝对定位、固定定位与粘性定位节点对同一组 inset 分别采用最近定位或有效 `transform` 祖先的绝对包含块、最近有效 `transform` 祖先 `content_box` 或视口回退的固定包含块、以及粘性逐轴求解规则，不得改写为相对偏移；粘性节点的 `relative_offset` 恒为 `(0, 0)`。

#### Scenario: 方向、同轴优先级与百分比参照不受 transform 影响

- **WHEN** 相对节点同时设置 `top`/`bottom`、`left`/`right`、`Auto` 与百分比 inset，祖先同时包含滚动、溢出模式与显式 `translate(0, 0)`，并与缺省 `transform` 对照
- **THEN** 横轴优先 `left`、纵轴优先 `top`，负值反向，`Auto` 回退到另一侧；百分比参照父未滚动正常流 `content_box`（根参照视口），有效 `transform` 与溢出不改变参照或偏移结果

#### Scenario: 非相对定位不使用相对偏移

- **WHEN** 同一组四边 inset 分别应用于 `Static`、`Absolute`、`Fixed`、`Sticky` 与缺省 position
- **THEN** `Static` 与缺省获得零相对偏移，`Absolute`/`Fixed` 使用各自 1.14 包含块求解，`Sticky` 使用逐轴滚动求解且 `relative_offset = (0, 0)`，均不改写为相对偏移

### Requirement: 相对定位仅视觉平移且不回写正常流与有效 transform 上下文（版本 1.14）
相对定位 SHALL 在正常流布局与定位求解完成后仅执行视觉平移，不得改变尺寸、兄弟位置、父容器尺寸、flex 分配、margin、`order`、节点 ID、父子关系、`source_path` 或正常流求解结果。最终视觉平移 SHALL 由节点自身相对偏移、相对祖先累计偏移、允许累计的祖先 `Scroll`/`Auto` 滚动偏移、粘性视觉位移以及祖先与自身 `translate` 按确定顺序组成。有效 `Style.transform` 存在性 SHALL NOT 改变相对偏移求解输入或正常流参照，只按 1.14 规则参与层叠上下文与绝对/固定包含块候选；其归一化平移仍按固定顺序进入最终视觉。`Visible`、`Clip`、`Hidden` 轴的滚动贡献恒为零。固定节点仅在路径上不存在有效 `transform` 祖先时隔离固定节点之上的滚动、相对偏移、粘性视觉位移、继承 `translate`、裁剪与裁剪边距；存在有效 `transform` 祖先时以最近候选 `content_box` 为包含块并沿普通路径累计，保留固定节点自身 `translate`。

#### Scenario: 相对平移不改变正常流与 transform 判定

- **WHEN** 对同一视图分别改变相对偏移与祖先滚动，同时对比缺省 `transform`、显式 `translate(0, 0)` 与非零有限 `transform`
- **THEN** 尺寸、兄弟位置、父容器、flex、节点关系、正常流几何、滚动范围与相对求解输入保持不变；三种 `transform` 仅按规则改变包含块、层叠上下文和最终视觉累计

#### Scenario: 固定节点条件隔离

- **WHEN** 两个相同相对/滚动视图分别包含与不包含有效 `transform` 祖先（包括仅显式 `translate(0, 0)` 的静态祖先），内部固定节点部分越出祖先裁剪区但在视口内
- **THEN** 无候选祖先时固定节点重置祖先滚动、相对/粘性位移、继承 `translate` 与裁剪，以视口为包含块；存在候选祖先时固定节点以最近候选 `content_box` 为包含块并沿普通路径累计与受裁剪

### Requirement: LayoutNode 公开定位元数据、自身 translate 与最终视觉几何（版本 1.14）
`LayoutNode` SHALL 公开归一化后的 `position: Position`、本地像素偏移 `relative_offset: Point` 与自身 `translate: Point`。`position` 在缺省或 `None` 时归一化为 `Position::Static`；`relative_offset` 为 `Position::Relative` 节点自身 inset 解析后的偏移，不包含祖先累计、滚动、粘性位移或 `translate`，非相对定位时恒为 `(0, 0)`。`LayoutNode.translate` SHALL 只表示节点自身归一化平移，不含祖先累计；系统 SHALL NOT 通过 `LayoutNode.translate == (0.0, 0.0)` 推断 `Style.transform` 缺省，最近有效 `transform` 祖先信息须在布局内部从原始样式传递并据以生成包含块、上下文与最终几何。`border_box` 与 `content_box` SHALL 表示正常流、定位与粘性求解后，叠加允许的相对偏移、粘性视觉位移、逐轴滚动及祖先与自身 `translate` 的最终视觉几何；条件固定路径按是否存在有效 `transform` 祖先决定是否累计这些祖先位移。`content_box` 由最终 `border_box` 按 padding 内缩得到，宽高非负且不越出 `border_box`。

#### Scenario: 公开元数据与最终几何分层

- **WHEN** 对同时含自身与祖先 `translate`、显式零平移、相对偏移、滚动、粘性与条件固定的嵌套节点执行布局
- **THEN** 每个 `LayoutNode.position`、`relative_offset` 与 `translate` 保持本地归一化含义，`translate` 为零的节点仍可由内部有效 `transform` 判定参与包含块/上下文；最终 `border_box` 与 `content_box` 按允许位移累计且 `content_box` 不越出边框盒

#### Scenario: 相对祖先偏移传播与固定重置

- **WHEN** 相对祖先具有非零偏移并包含正常流子节点与固定子节点，分别测试无有效 `transform` 与有有效 `transform` 祖先
- **THEN** 正常流后代最终几何累计祖先相对偏移；无有效 `transform` 时固定节点不累计祖先相对偏移，有有效 `transform` 祖先时固定节点沿普通路径累计相对偏移并保持自身相对偏移为零

### Requirement: 最终视觉几何驱动逐轴裁剪、条件固定与可见性（版本 1.14）
相对定位节点的最终 `border_box`、`content_box`、`clip_rect` 与 `visible` SHALL 在最终视觉阶段统一计算，并包含允许的相对、粘性视觉位移、滚动与 `translate`。祖先每个轴 SHALL 按 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto` 应用裁剪；`Clip` 轴先基于含 `translate` 的最终视觉边框盒扩展归一化 `overflow_clip_margin` 再求交，其他非 `Visible` 轴不扩展。`overflow` 本身不创建层叠上下文。固定节点及其固定子树 SHALL 仅在路径上不存在有效 `Style.transform` 祖先时于固定边界同时重置两轴裁剪基准为目标视口并隔离祖先滚动、相对/粘性视觉位移、继承 `translate` 与裁剪；存在有效 `transform` 祖先时 SHALL 以最近有效 `transform` 祖先 `content_box` 为包含块并沿普通路径累计视觉位移及受祖先裁剪。固定节点始终保留自身 `translate` 与逐轴溢出，并在内部继续应用自身 `Clip` 与边距；绝对包含块统一取最近 `Position != Static` 或有效 `transform` 祖先的 `content_box`。节点仅在两轴最终可见区域均有正面积时可见。

#### Scenario: 有效 transform 祖先裁剪固定节点

- **WHEN** 一个设置 `overflow: clip` 与裁剪边距且具有显式 `translate(0, 0)` 的静态祖先包含相对与固定后代，固定节点部分越出祖先扩展后的裁剪区
- **THEN** 固定节点以该祖先 `content_box` 为包含块并沿普通路径受祖先 `Clip` 与边距裁剪，祖先外部分 `visible = false`、无命令且不可命中；祖先自身不受裁剪

#### Scenario: 无有效 transform 时固定边界重置

- **WHEN** 固定节点位于层叠相对、滚动与 `Clip` 祖先内，但父链不存在任何有效 `Style.transform`
- **THEN** 进入固定节点时祖先两轴裁剪与视觉累计重置至目标视口，保留固定自身 `translate` 与溢出，并在内部继续应用自身裁剪与边距，符合 1.13 固定逃逸基线

### Requirement: 显示列表与命中统一消费最终视觉几何与原子层叠顺序（版本 1.14）
`LayoutTree::display_list` SHALL 按最终 `stacking_order` 升序仅消费最终 `border_box`、`content_box`、`clip_rect` 与 `visible`；`LayoutTree::hit_test` SHALL 按最终 `stacking_order` 降序仅检查可见节点，且查询点同时位于最终 `clip_rect` 与含 `translate` 的最终 `border_box` 内。显示与命中 SHALL NOT 重新读取原始样式、推断 `transform` 缺省、重算包含块、相对偏移、滚动、定位、`translate`、`Clip`、裁剪边距或原子层叠顺序。有效 `transform` 且 `z-index: auto` 的上下文作为原子正常流上下文，内部相对、绝对、固定与粘性后代排序不得逃逸到外层。`clip_rect` SHALL 已包含最终平移、`Clip` 轴扩展、逐轴交集与条件固定路径结果。

#### Scenario: 相对偏移、条件固定与原子上下文显示命中一致

- **WHEN** 一个显式 `translate(0, 0)` 且 `z-index: auto` 的原子上下文包含相对节点、条件固定节点与负/正 `z-index` 后代，外部存在重叠兄弟，并调用 `display_list` 与 `hit_test`
- **THEN** 显示顺序与命中优先级共同遵循最终 `stacking_order`；查询点只命中同时位于最终 `clip_rect` 与 `border_box` 的最上层可见节点，外部兄弟不能使内部后代逃逸，不可见后代无命令且不可命中

#### Scenario: 最终阶段不重新计算定位或 transform

- **WHEN** 布局完成后修改查询或调用 `hit_test` 传入非有限或边界点
- **THEN** 显示与命中只消费布局树快照，不重新解析样式、推断零平移或重算相对/固定/裁剪；非有限查询返回 `None` 且无 panic

### Requirement: 相对定位、z-index 与有效 transform 层叠规则组合（版本 1.14）
`position: relative` SHALL NOT 创建层叠上下文，也不得改变任何节点的 `z_index`；`overflow`、`Position::Fixed` 与 `Position::Sticky` 本身同样不建立上下文。根节点始终建立上下文；非根节点 SHALL 在归一化 `z_index == ZIndex::Integer(_)` 或有效 `Style.transform` 时建立独立上下文。仅有效 `transform` 触发且 `z-index: auto` 的节点 SHALL 作为正常流组中的原子上下文；同时具有显式整数 `z-index` 与有效 `transform` 时仍按该整数所在负、正常、正组及同值源树先序排序，不转为普通 `Auto` 原子组。显式 `translate(0, 0)` 与缺省 `transform` 可保持相同几何但层叠上下文与组合排序不同。五变体溢出、`Clip`、裁剪边距、滚动、相对偏移与 `translate` SHALL NOT 改变 `z_index` 或整数上下文的既有顺序；显示与命中优先级由最终 `stacking_order` 与最终几何共同决定。

#### Scenario: 相对与 overflow 不建上下文而有效 transform 建立原子上下文

- **WHEN** 三个非根节点均无整数 `z-index`，分别仅设置 `position: relative`、`overflow: clip|hidden|scroll|auto`，以及 `position: relative` 加显式 `translate(0, 0)`
- **THEN** 前两者 `stacking_context = false`；有效 `transform` 节点 `stacking_context = true` 并作为正常流原子上下文，内部负/正常/正后代不逃逸外层排序

#### Scenario: 整数 z-index 与有效 transform 组合保持顺序

- **WHEN** 相对节点同时具有有效 `transform` 与显式整数 `z-index`，与相同整数及不同整数兄弟重叠
- **THEN** 节点按显式整数所在负、正常、正组排序，同值按源树先序决胜；`transform` 不把其改为普通 `Auto` 组，也不改变相对偏移与正常流几何

### Requirement: 非有限与极端偏移保持有限确定且不污染有效 transform 判定（版本 1.14）
系统 SHALL 将非有限 `Inset` 归一化为零，并以 `f64` 与 `MAX_LAYOUT_EXTENT` 安全钳制极端像素、百分比、相对、滚动、粘性与 `translate` 累计以及 `Clip` 边距扩展。`Transform::Translate` 非有限分量按 `normalize_signed` 归零，有限极值钳制到 `±MAX_LAYOUT_EXTENT`；负值或非有限裁剪边距归一化为 `0.0`。所有最终坐标、边界与裁剪 SHALL 有限且 `-0.0` 归零，宽高非负且 `content_box` 不越出 `border_box`，空交集归一化为确定空矩形且 `visible = false`。归一化后的零平移 SHALL NOT 抹除 `Style.transform` 的存在性；有效 `transform` 判定必须继续使用原始 `Option`，使极端/非有限程序化平移与显式零平移仍能保持确定的上下文与包含块路径。

#### Scenario: 极端 inset 与程序化零平移保留有效 transform 路径

- **WHEN** 对含 `NaN`、正负无穷、负零、有限极值与显式零平移 `Inset`/`Translate`、有效 `transform` 祖先、条件固定与相对节点的视图连续执行两次布局
- **THEN** 非有限 inset 与平移分量归零、有限极值钳制、负零归零，全部公开几何有限；显式零平移仍按有效 `transform` 参与包含块/层叠判定，两次结果逐项一致且无 panic

#### Scenario: 极端累计不产生非法裁剪

- **WHEN** 相对百分比、祖先滚动、粘性位移与极端 `translate` 同时出现，导致祖先或视口裁剪交集为空
- **THEN** 最终 `clip_rect` 为有限确定空矩形、`visible = false`，宽高非负，重复布局一致且不 panic

### Requirement: 缺省兼容、条件固定、双后端一致与架构红线（版本 1.14）
缺省定位、`Static` 与无 inset 的 `Relative` 场景 SHALL 保持既有零偏移、零 `translate`、无有效 `transform` 几何、裁剪、可见性、显示、命中与 CPU/GPU 像素基线。单值 `overflow` 与零偏移相对定位场景 SHALL 保持兼容；显式 `translate(0, 0)` 允许在几何不变时按 1.14 规则改变层叠上下文，但不得改变正常流、滚动或相对偏移。含相对定位、五变体混合轴、`Clip`、裁剪边距、滚动、有效 `transform` 祖先、根/自身候选、条件固定与原子上下文的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 在既有容差内一致消费，命中几何与绘制几何一致。工作区 SHALL 不引入新 crate、第三方依赖、反向边或循环依赖，不引入 `unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 无有效 transform 旧基线与显式零平移分层

- **WHEN** 分别对无有效 `transform` 的既有缺省/`Static`/无 inset `Relative` 场景与新增显式 `translate(0, 0)` 场景执行布局、显示、命中与 CPU/GPU 渲染
- **THEN** 无有效 `transform` 的几何、裁剪、显示、命中与像素基线与 1.13 一致；显式零平移保持正常流与最终几何不变，仅按 1.14 规则改变上下文与组合排序

#### Scenario: 相对定位与条件固定场景双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含相对偏移、`translate`、有效 `transform` 祖先、显式零平移、`Auto` 原子上下文、混合轴裁剪、滚动与条件固定的同一 `DisplayList`
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，无有效 `transform` 基线不回归，依赖与安全红线检查通过

### Requirement: 文档与蓝图记录版本 1.14 相对定位迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录相对定位最终视觉平移、受限 `translate` 累计、逐轴 `Clip` 与扩展区间裁剪、有效 `Style.transform.is_some()`（含显式零平移）、`Auto` 原子上下文、绝对/固定 `content_box` 候选、固定条件隔离、版本 `1.14`、实际验证命令与结果。文档 SHALL 移除“固定无条件逃逸祖先裁剪/滚动”和“`transform` 不参与包含块或层叠上下文”等过期声明，不得把本轮描述为完整 CSS 定位、溢出或 `transform` 系统，并继续明确旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc` 平移、三维变换、`clip-path`、grid、文本测量与增量布局等非目标。

#### Scenario: 相对定位文档与 1.14 证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本与验证记录
- **THEN** 文档一致说明相对视觉平移、有效 `transform` 上下文/包含块、条件固定隔离、逐轴裁剪、版本 `1.14`，所有测试数字、双后端结果与命令均来自实际运行结果且无过期声明
