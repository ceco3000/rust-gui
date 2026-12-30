# layout-tree-foundation Specification

## Purpose
定义 rgui 下一阶段的基础布局真值契约：独立布局树、当前像素盒模型的几何快照、视口裁剪、确定性层叠顺序、基础几何查询与命中测试，以及非法数值的有限性边界。绘制、命中与后续焦点/滚动/可访问性能力共享同一份布局几何。

## Requirements

### Requirement: 布局计算与显示列表生成分层

系统 SHALL 提供独立的 `compute_layout` 入口，把 `ViewNode`、`StyleSheet` 与 `RenderTarget` 计算为 `LayoutTree`；系统 SHALL 提供从 `LayoutTree` 生成 `DisplayList` 的公开方法，且显示列表生成阶段不得再次解析样式或重新计算节点几何。系统 SHALL 保留原 `build_display_list` 调用签名作为兼容包装，其结果必须等同于先执行 `compute_layout` 再调用 `LayoutTree::display_list`。

#### Scenario: 从同一布局结果生成显示列表
- **WHEN** 调用方对同一视图、样式表和视口执行 `compute_layout` 并调用 `LayoutTree::display_list`
- **THEN** 显示列表中的每条矩形绘制命令都对应布局树中某个可见节点的边框盒与已解析绘制属性，且命令上的裁剪区域与对应节点的有效裁剪区域一致

#### Scenario: 兼容入口与显式两步流程一致
- **WHEN** 分别调用 `build_display_list(root, sheet, target)` 与 `compute_layout(root, sheet, target).display_list()`
- **THEN** 两个 `DisplayList` 的目标、清屏颜色、命令数量、顺序、几何、颜色与裁剪字段完全一致

### Requirement: 布局树提供完整的基础几何、关系与稳定标识

系统 SHALL 提供 `LayoutTree`、`LayoutNode` 与 `LayoutNodeId` 公开模型。`LayoutTree` SHALL 始终包含一个根节点；每个节点 SHALL 可查询唯一标识、父节点、子节点列表、标签、来源视图 ID 快照、从根到自身的子索引路径、边框盒、内容盒、有效裁剪区域、可见性与层叠顺序。节点标识 SHALL 在同一次布局结果内唯一，并在相同视图、样式与视口的重复计算中保持确定一致。

#### Scenario: 查询嵌套布局树的父子和来源关系
- **WHEN** 对包含多层嵌套节点的视图执行布局计算
- **THEN** 根节点没有父节点，每个子节点的父节点指向其直接容器，父节点的子节点列表顺序与视图子节点顺序一致，`source_path` 能从根解析回原视图节点且与布局树父子关系一致

#### Scenario: 重复计算产生确定结果
- **WHEN** 对完全相同的视图、样式表与视口连续执行两次布局计算
- **THEN** 两次结果的节点数量、节点标识、父子和来源路径、全部矩形、可见性、裁剪区域与层叠顺序逐项相同

#### Scenario: 节点标识仅承诺单次布局修订内稳定
- **WHEN** 布局结果被公开给调用方查询并保存节点标识
- **THEN** 文档明确说明该标识只在当前 `LayoutTree` 内有效，不承诺节点增删或重排后仍指向同一视图节点

### Requirement: 当前像素盒模型产生可查询的边框盒与内容盒

系统 SHALL 在像素兼容基础上扩展受支持盒模型并输出显式几何：根节点使用显式 `Length` 宽高、目标视口尺寸或绝对定位求解尺寸，行/列布局使用像素或百分比的 `width`/`height`、自动尺寸、`box-sizing` 转换、解析后的 `min/max` 以及独立 `row-gap`/`column-gap`（未声明具体轴时回退 `gap`）。系统 SHALL 先完成正常流节点尺寸与排布，并对 `Position::Absolute` 节点依据最近定位祖先或视口的包含块完成绝对定位尺寸与位置求解；绝对节点 SHALL NOT 参与父级正常流尺寸与排布。随后系统 SHALL 叠加节点自身及全部祖先的相对偏移得到最终视觉几何；相对偏移 SHALL NOT 回写并改变正常流尺寸、绝对定位求解输入、父子排布或兄弟位置。`border_box` SHALL 表示节点参与背景绘制与命中的最终视觉几何真值；无相对偏移时，正常流节点保持正常流位置，绝对节点保持绝对定位求解位置。`content_box` SHALL 由最终 `border_box` 按 `padding` 内缩得到，宽高非负且不越出边框盒。`border_width` 在本轮仍仅作为绘制属性，不缩小内容盒。

#### Scenario: 现有嵌套面板坐标保持不变
- **WHEN** 使用 `320x200` 视口、根 `padding: 16px`、面板 `height: 168px; padding: 16px; gap: 12px` 且包含 `height: 24px` 与 `180x44` 子节点的现有列布局场景执行布局
- **THEN** 根边框盒为 `(0, 0, 320, 200)`，面板边框盒为 `(16, 16, 288, 168)`，第一子节点边框盒为 `(32, 32, 256, 24)`，第二子节点边框盒为 `(32, 68, 180, 44)`，并与现有绘制命令矩形一致

#### Scenario: 内容盒为边框盒的 padding 内缩结果
- **WHEN** 查询设置了 `padding` 的节点，并分别使用缺省 `BorderBox` 与 `ContentBox` 下的显式尺寸、百分比尺寸或绝对定位拉伸尺寸
- **THEN** 其 `content_box` 始终由最终 `border_box` 按四边 `padding` 内缩得到；行/列子节点的排布基准来自正常流 `content_box`，绝对拉伸结果直接作为边框盒尺寸，相邻正常流子节点之间只加入一次对应主轴间距，`ContentBox` 显式边框盒候选为解析值加 `2 * padding` 后再受 `min/max` 约束

#### Scenario: 百分比尺寸与独立间距进入同一布局树
- **WHEN** 行容器内容盒为 `200 x 100`，正常流子项声明 `width: 50%; height: 20px`，容器设置 `column-gap: 10px; row-gap: 5px`，并另包含一个不为自动尺寸贡献的绝对子节点
- **THEN** 正常流子项边框盒宽度为 `100px`，按容器 `content_box` 起点与对应间距定位，绝对子节点不改变正常流结果，布局树查询与显示列表、命中共享同一几何

#### Scenario: 过量 padding 不产生负尺寸或越出边框盒的内容盒
- **WHEN** 节点的 padding 输入大于边框盒对应尺寸，包括 `ContentBox`、绝对自动拉伸与 `max-width`/`max-height` 将最终边框盒钳小的组合
- **THEN** 内容盒宽高被钳制为非负值，内容盒的右边界和下边界不越过边框盒对应边界，布局不得 panic 或产生负宽高

#### Scenario: 相对偏移只改变最终视觉几何
- **WHEN** 在既有嵌套列布局上仅给一个子节点设置 `position: relative` 与 `left`/`top` 偏移，并在另一运行中给其父容器添加相对偏移
- **THEN** 正常流尺寸、兄弟间距与容器尺寸不变；子节点及后代的最终 `border_box`/`content_box` 平移自身与祖先累计偏移，`content_box` 仍保持相对最终 `border_box` 的 padding 内缩关系

#### Scenario: 绝对定位与相对偏移分别作用于最终几何
- **WHEN** 在既有嵌套列布局上把子节点设为 `Position::Absolute` 并按包含块求解，同时给其相对定位祖先添加偏移
- **THEN** 绝对定位求解和正常流尺寸、兄弟间距与容器尺寸不因相对偏移重算；该节点及后代最终 `border_box`/`content_box` 叠加绝对求解结果与自身和全部祖先相对偏移，`content_box` 仍保持相对最终 `border_box` 的 padding 内缩关系

### Requirement: 有效裁剪、可见性与层叠顺序由布局树统一表达

系统 SHALL 为每个布局节点计算有限、宽高非负的 `clip_rect`，其值 SHALL 为目标视口与路径上全部 `Overflow::Hidden` 祖先最终视觉 `border_box` 的有效交集；正常流、绝对定位和相对偏移节点的隐藏祖先 SHALL 均使用其最终视觉边框盒裁剪后代，目标视口 SHALL 保持固定且不随根节点偏移移动，无正面积交集时 `clip_rect` SHALL 归一化为确定空矩形。节点 SHALL 仅在最终视觉边框盒与其有效裁剪区域均有正面积且正面积相交时可见。系统 SHALL 为每个节点分配唯一、确定的 `stacking_order`：当不存在显式整数 `z-index` 时，顺序 SHALL 保持根先于子、同父靠后的子节点顺序更大的建树先序；当存在显式整数 `z-index` 时，顺序 SHALL 按 `layout-stacking-contexts` 规格的根与显式整数层叠上下文、负/正常/正分组、同值先序及子上下文原子规则计算。`z-index` SHALL NOT 改变任何节点的有效裁剪、可见性或视觉几何；`Position::Relative` 与 `Position::Absolute` SHALL 仅通过最终视觉几何影响裁剪与可见性，SHALL NOT 自动创建层叠上下文或改变 `stacking_order`。

#### Scenario: 视口外节点不可见
- **WHEN** 正常流或绝对定位节点最终视觉边框盒完全位于目标视口之外、宽高为零，或其有效裁剪区域没有正面积
- **THEN** 该节点在布局树中保留来源关系和完整最终视觉几何，但 `visible` 为 `false`，不生成绘制命令且不参与命中

#### Scenario: 部分越界节点保持完整几何并使用视口裁剪
- **WHEN** 正常流或绝对定位节点一部分位于目标视口内、一部分位于视口外，且路径上没有隐藏祖先
- **THEN** 节点 `visible` 为 `true`，`border_box` 保留完整最终视觉矩形，`clip_rect` 为视口矩形，绘制命令携带同一裁剪区域，命中判定同时检查节点最终边框盒与裁剪区域

#### Scenario: 隐藏祖先裁剪后代而不裁剪自身
- **WHEN** 可见节点设置 `overflow: hidden` 且其最终视觉边框盒位于继承的裁剪区域内，其后代包含正常流节点与绝对定位节点并覆盖边框盒内外
- **THEN** 该节点自身保持 `visible`、可使用继承的 `clip_rect` 绘制与命中；所有后代 `clip_rect` 被限制为继承裁剪与该节点最终视觉边框盒的有效交集，交集外后代不可见且不命中

#### Scenario: 嵌套隐藏祖先产生逐层交集或空裁剪
- **WHEN** 正常流或绝对节点路径上存在多个隐藏祖先，或任一隐藏祖先最终视觉边框盒与继承裁剪仅在边界接触、零面积或不相交
- **THEN** 有效裁剪区为全部正面积交集的逐层结果；无正面积交集时为确定的有限零宽高矩形，节点不可见，最终视觉几何与父子关系保持不变

#### Scenario: 相对偏移更新最终裁剪但不改变层叠
- **WHEN** 隐藏祖先与后代各自设置相对偏移，同时视图中存在显式整数 `z-index` 节点
- **THEN** 隐藏祖先使用偏移后的最终边框盒裁剪后代，视口保持固定；节点 `stacking_order` 仍只按 `z-index` 与树关系确定，不因偏移变化

#### Scenario: 绝对定位更新最终裁剪但不改变层叠
- **WHEN** 隐藏祖先包含绝对定位后代，同时视图中存在显式整数 `z-index` 节点
- **THEN** 隐藏祖先使用其最终边框盒裁剪绝对后代，视口保持固定；节点 `stacking_order` 仍只按 `z-index` 与树关系确定，不因 `Position::Absolute` 自动变化

#### Scenario: 重叠节点的顺序确定
- **WHEN** 父节点与其子节点重叠，同一父节点下两个正常流或绝对定位兄弟重叠，且视图不存在显式整数 `z-index`
- **THEN** 子节点的 `stacking_order` 大于父节点，按源视图靠后的兄弟节点 `stacking_order` 大于靠前的兄弟节点，绘制按顺序升序执行，命中按顺序降序检查

#### Scenario: 显式整数 z-index 参与层叠排序但保留裁剪与可见性
- **WHEN** 根节点下包含重叠的 `Auto`、`Integer(-1)` 与 `Integer(1)` 子节点，其中包含绝对定位节点，且一个节点被隐藏祖先部分裁剪
- **THEN** 最终 `stacking_order` 按负整数、正常流、正整数分组确定，高 `z-index` 不越过隐藏祖先裁剪，所有节点仍按最终裁剪规则决定 `visible`、绘制区域与命中资格

### Requirement: 基础几何类型提供一致、安全的包含与相交查询

`rgui-graphics-core` SHALL 提供 `Point` 类型，并为 `Rect` 提供点包含与矩形相交查询。`Rect::contains(Point)` SHALL 使用左/上包含、右/下不包含的半开区间；`Rect::intersection(Rect)` SHALL 仅在两矩形具有正面积重叠时返回交集，不得以边界接触视为相交。两个查询 SHALL 在非法或非有限输入下安全返回 `false` 或 `None`。

#### Scenario: 半开边界点判定
- **WHEN** 使用 `(10, 20, 30, 40)` 的矩形查询四个角及边界点
- **THEN** `(10, 20)` 与矩形内部点返回包含，`(40, 20)`、`(10, 60)` 与更右/更下边界点不包含，结果为 `false`

#### Scenario: 正面积交集
- **WHEN** 两个矩形具有正面积重叠
- **THEN** `intersection` 返回重叠区域矩形；当两个矩形仅共享一条边或一个角，或任一矩形宽高非正、含非有限值时，返回 `None`

#### Scenario: 非有限点不命中
- **WHEN** 向 `Rect::contains` 传入含 `NaN` 或无穷坐标的点
- **THEN** 返回 `false`，不发生 panic 或产生不确定比较结果

### Requirement: 命中测试返回最上层可见节点

系统 SHALL 提供 `LayoutTree::hit_test(Point) -> Option<LayoutNodeId>`。命中测试 SHALL 忽略非有限查询点与不可见节点，按 `stacking_order` 从高到低检查；仅当点同时被节点有效 `clip_rect` 和节点 `border_box` 包含时返回该节点 ID，并立即停止。背景色、边框是否存在 SHALL NOT 影响节点的可命中资格。

#### Scenario: 重叠兄弟节点由上层节点获胜
- **WHEN** 两个可见兄弟节点在目标点处重叠且后者按绘制顺序位于上层
- **THEN** `hit_test` 返回靠后兄弟节点的 ID，而不是靠前兄弟节点

#### Scenario: 子节点覆盖父节点时子节点获胜
- **WHEN** 一个可见子节点的边框盒包含目标点，且父节点边框盒也包含该点
- **THEN** `hit_test` 返回子节点 ID，因为子节点具有更大的 `stacking_order`

#### Scenario: 透明节点仍可参与命中
- **WHEN** 一个可见节点未设置背景色与边框，但其边框盒和裁剪区域包含目标点，且没有更高层节点覆盖
- **THEN** `hit_test` 返回该节点的 ID

#### Scenario: 边界与裁剪共同约束命中
- **WHEN** 目标点位于节点左/上边界或位于裁剪区域内，或位于节点右/下边界/视口外
- **THEN** 前者按对应节点与裁剪条件命中，后者返回 `None` 或不返回该节点

### Requirement: 非法或极端数值不会污染布局树与查询结果

系统 SHALL 在布局计算中把非有限或负的 `Length::Px`、`Length::Percent`、margin、padding、间距与约束值归一化为确定的有效值，把非有限 `Inset::Px` 与 `Inset::Percent` 归一化为数值零；对绝对定位 inset，归一化 SHALL 保留该侧“已指定”的语义，对相对定位则按零偏移处理。系统 SHALL 对百分比乘法、绝对定位拉伸与坐标求解、百分比与 padding 组合、相对偏移百分比换算、偏移累计及可能导致溢出的几何运算使用 `f64` 受控中间精度并钳制到 `MAX_LAYOUT_EXTENT`；大于 `100%` 的合法百分比允许溢出但结果仍须有限。布局树中的每个最终矩形 SHALL 仅包含有限坐标且宽高均大于等于零；绝对定位与相对偏移后的负坐标合法但不得超出安全有限范围，内容盒 SHALL 不越出边框盒。任何非有限输入、极大有限输入、负尺寸或零尺寸包含块 SHALL NOT 导致 panic，也不得在命中查询中产生未定义排序或非有限几何。

#### Scenario: 非有限与负尺寸被归一化
- **WHEN** 程序化样式向宽、高、min/max、padding 或 gap 传入 `NaN`、正负无穷或负值，包含 `Length::Px` 与 `Length::Percent` 两种形式，并向相对与绝对定位 inset 传入非有限值
- **THEN** 宽高与间距的相关贡献按零处理，相对 inset 按零偏移处理，绝对 inset 以零贡献保留已指定侧语义，布局仍完成，所有节点矩形字段有限且宽高非负，`content_box` 不越出 `border_box`

#### Scenario: 极大有限尺寸不产生无穷矩形
- **WHEN** 样式传入足以在累加中溢出的极大有限像素、极大百分比或大于 `100%` 的百分比尺寸，并配合过量 padding、间距、绝对拉伸、极大绝对或相对偏移
- **THEN** 解析、百分比换算、绝对求解与偏移累计结果被钳制为有限值，布局树中的坐标、右边界、下边界与偏移仍为有限值，节点矩形保持非负尺寸且不出现 `NaN` 或无穷

#### Scenario: 命中测试面对非有限点安全返回
- **WHEN** 调用方向 `hit_test` 传入含 `NaN` 或无穷坐标的 `Point`
- **THEN** 返回 `None`，不 panic，也不命中任意节点

### Requirement: 布局与命中改造保持现有渲染与架构兼容

系统 SHALL 保持现有组件包、垂直切片、CPU/GPU 渲染契约与依赖方向不变。对不含非法数值的现有受支持场景，布局树派生绘制与命中不得改变原有矩形坐标、绘制顺序或可见像素结果；命中的节点几何必须与绘制使用的几何一致。`rgui-graphics-core` SHALL 继续不依赖语言层或上层包，组件 SHALL 继续只直接依赖 `rgui-lang` 与 `rgui-graphics-core`，工作区不得出现反向边、循环依赖、`unsafe` 或运行期动态解释器。

#### Scenario: 现有布局与垂直切片回归通过
- **WHEN** 运行现有布局测试、组件测试、垂直切片集成测试和 CPU/GPU 一致性测试
- **THEN** 布局坐标、状态更新后的显示结果、CPU/GPU 目标尺寸与像素结果保持在既有契约与容差内

#### Scenario: 命中几何与绘制几何一致
- **WHEN** 对同一布局树分别执行 `display_list` 与 `hit_test` 并命中一个带背景或边框的节点
- **THEN** 命中节点的 `border_box` 等于对应绘制命令的矩形，节点与命令的裁剪区域一致

#### Scenario: 依赖与安全红线保持
- **WHEN** 执行工作区依赖策略、运行期依赖审计与源码静态检查
- **THEN** 依赖拓扑仍为向下无环，组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 布局真值与限制具备可执行文档和蓝图证据

系统 SHALL 提供布局与几何查询文档，说明公开 API、当前盒模型、半开命中语义、视口裁剪、层叠顺序、节点标识有效期、确定性归一化以及尚未支持的布局能力。迭代完成后 SHALL 更新蓝图中的布局与几何查询成熟度、剩余差距和可复现验证证据，不把本轮描述为完整布局系统。

#### Scenario: 文档解释当前能力与限制
- **WHEN** 开发者只阅读布局/几何文档与蓝图
- **THEN** 能确认如何计算布局、查询节点、生成显示列表、执行命中测试，并明确 margin/flex/grid/overflow/滚动/z-index/增量布局/文本测量仍属于后续工作

#### Scenario: 蓝图记录迭代证据
- **WHEN** 本轮验证完成后检查蓝图第 6.1 与 6.4 节及验证记录
- **THEN** 成熟度、已覆盖能力、剩余差距和测试/审查证据与实际验证结果一致，且不包含未经验证的“已完成完整布局”声明
