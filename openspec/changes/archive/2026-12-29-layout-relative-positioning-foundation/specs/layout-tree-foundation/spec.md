# layout-tree-foundation Specification

## Purpose

修订盒模型、有效裁剪、可见性与极端数值要求：最终 `border_box`/`content_box` 表达叠加累计相对偏移后的视觉几何，隐藏祖先使用其最终视觉边框盒裁剪后代，视口固定且层叠顺序不受相对偏移影响，所有最终几何保持有限合法。

## MODIFIED Requirements

### Requirement: 当前像素盒模型产生可查询的边框盒与内容盒

系统 SHALL 在像素兼容基础上扩展受支持盒模型并输出显式几何：根节点使用显式 `Length` 宽高或目标视口尺寸，行/列布局使用像素或百分比的 `width`/`height`、自动尺寸、`box-sizing` 转换、解析后的 `min/max` 以及独立 `row-gap`/`column-gap`（未声明具体轴时回退 `gap`）。系统 SHALL 先按正常流求解节点尺寸与相对排布，再叠加节点自身及全部祖先的相对偏移得到最终视觉几何；相对偏移 SHALL NOT 回写并改变正常流尺寸、父子排布或兄弟位置。`border_box` SHALL 表示节点参与背景绘制与命中的最终视觉几何真值，并在无相对偏移时同时表示正常流布局位置；`content_box` SHALL 由最终 `border_box` 按 `padding` 内缩得到，宽高非负且不越出边框盒。`border_width` 在本轮仍仅作为绘制属性，不缩小内容盒。

#### Scenario: 现有嵌套面板坐标保持不变
- **WHEN** 使用 `320x200` 视口、根 `padding: 16px`、面板 `height: 168px; padding: 16px; gap: 12px` 且包含 `height: 24px` 与 `180x44` 子节点的现有列布局场景执行布局
- **THEN** 根边框盒为 `(0, 0, 320, 200)`，面板边框盒为 `(16, 16, 288, 168)`，第一子节点边框盒为 `(32, 32, 256, 24)`，第二子节点边框盒为 `(32, 68, 180, 44)`，并与现有绘制命令矩形一致

#### Scenario: 内容盒为边框盒的 padding 内缩结果
- **WHEN** 查询设置了 `padding` 的节点，并分别使用缺省 `BorderBox` 与 `ContentBox` 下的显式尺寸或百分比尺寸
- **THEN** 其 `content_box` 始终由最终 `border_box` 按四边 `padding` 内缩得到；行/列子节点的排布基准来自正常流 `content_box`，相邻子节点之间只加入一次对应主轴间距，`ContentBox` 显式边框盒候选为解析值加 `2 * padding` 后再受 `min/max` 约束

#### Scenario: 百分比尺寸与独立间距进入同一布局树
- **WHEN** 行容器内容盒为 `200 x 100`，子项声明 `width: 50%; height: 20px`，容器设置 `column-gap: 10px; row-gap: 5px`
- **THEN** 子项边框盒宽度为 `100px`，子项按容器 `content_box` 起点定位，相邻项主轴间距使用 `column-gap`，布局树查询结果与显示列表、命中共享同一几何

#### Scenario: 过量 padding 不产生负尺寸或越出边框盒的内容盒
- **WHEN** 节点的 padding 输入大于边框盒对应尺寸，包括 `ContentBox` 与 `max-width` 将最终边框盒钳小的组合
- **THEN** 内容盒宽高被钳制为非负值，内容盒的右边界和下边界不越过边框盒对应边界，布局不得 panic 或产生负宽高

#### Scenario: 相对偏移只改变最终视觉几何
- **WHEN** 在既有嵌套列布局上仅给一个子节点设置 `position: relative` 与 `left`/`top` 偏移，并在另一运行中给其父容器添加相对偏移
- **THEN** 正常流尺寸、兄弟间距与容器尺寸不变；子节点及后代的最终 `border_box`/`content_box` 平移自身与祖先累计偏移，`content_box` 仍保持相对最终 `border_box` 的 padding 内缩关系

### Requirement: 有效裁剪、可见性与层叠顺序由布局树统一表达

系统 SHALL 为每个布局节点计算有限、宽高非负的 `clip_rect`，其值 SHALL 为目标视口与路径上全部 `Overflow::Hidden` 祖先最终视觉 `border_box` 的有效交集；目标视口 SHALL 保持固定且不随节点相对偏移移动，无正面积交集时 `clip_rect` SHALL 归一化为确定空矩形。节点 SHALL 仅在最终视觉边框盒与其有效裁剪区域均有正面积且正面积相交时可见。系统 SHALL 为每个节点分配唯一、确定的 `stacking_order`：当不存在显式整数 `z-index` 时，顺序 SHALL 保持根先于子、同父靠后的子节点顺序更大的建树先序；当存在显式整数 `z-index` 时，顺序 SHALL 按 `layout-stacking-contexts` 规格的根与显式整数层叠上下文、负/正常/正分组、同值先序及子上下文原子规则计算。`z-index` SHALL NOT 改变任何节点的有效裁剪、可见性或视觉几何；相对定位 SHALL 仅通过最终视觉几何影响裁剪与可见性，不得改变 `stacking_order`。

#### Scenario: 视口外节点不可见
- **WHEN** 节点最终视觉边框盒完全位于目标视口之外、宽高为零，或其有效裁剪区域没有正面积
- **THEN** 该节点在布局树中保留来源关系和完整最终视觉几何，但 `visible` 为 `false`，不生成绘制命令且不参与命中

#### Scenario: 部分越界节点保持完整几何并使用视口裁剪
- **WHEN** 节点一部分位于目标视口内、一部分位于视口外，且路径上没有隐藏祖先
- **THEN** 节点 `visible` 为 `true`，`border_box` 保留完整最终视觉矩形，`clip_rect` 为视口矩形，绘制命令携带同一裁剪区域，命中判定同时检查节点最终边框盒与裁剪区域

#### Scenario: 隐藏祖先裁剪后代而不裁剪自身
- **WHEN** 可见节点设置 `overflow: hidden` 且其最终视觉边框盒位于继承的裁剪区域内，其后代覆盖边框盒内外
- **THEN** 该节点自身保持 `visible`、可使用继承的 `clip_rect` 绘制与命中；后代 `clip_rect` 被限制为继承裁剪与该节点最终视觉边框盒的有效交集，交集外后代不可见且不命中

#### Scenario: 嵌套隐藏祖先产生逐层交集或空裁剪
- **WHEN** 节点路径上存在多个隐藏祖先，或任一隐藏祖先最终视觉边框盒与继承裁剪仅在边界接触、零面积或不相交
- **THEN** 有效裁剪区为全部正面积交集的逐层结果；无正面积交集时为确定的有限零宽高矩形，节点不可见，最终视觉几何与父子关系保持不变

#### Scenario: 相对偏移更新最终裁剪但不改变层叠
- **WHEN** 隐藏祖先与后代各自设置相对偏移，同时视图中存在显式整数 `z-index` 节点
- **THEN** 隐藏祖先使用偏移后的最终边框盒裁剪后代，视口保持固定；节点 `stacking_order` 仍只按 `z-index` 与树关系确定，不因偏移变化

#### Scenario: 重叠节点的顺序确定
- **WHEN** 父节点与其子节点重叠，或同一父节点下两个兄弟节点重叠，且视图不存在显式整数 `z-index`
- **THEN** 子节点的 `stacking_order` 大于父节点，靠后的兄弟节点 `stacking_order` 大于靠前的兄弟节点，绘制按顺序升序执行，命中按顺序降序检查

#### Scenario: 显式整数 z-index 参与层叠排序但保留裁剪与可见性
- **WHEN** 根节点下包含重叠的 `Auto`、`Integer(-1)` 与 `Integer(1)` 子节点，且其中一个节点被隐藏祖先部分裁剪
- **THEN** 最终 `stacking_order` 按负整数、正常流、正整数分组确定，高 `z-index` 不越过隐藏祖先裁剪，所有节点仍按最终裁剪规则决定 `visible`、绘制区域与命中资格

### Requirement: 非法或极端数值不会污染布局树与查询结果

系统 SHALL 在布局计算中把非有限或负的 `Length::Px`、`Length::Percent`、margin、padding、间距与约束值归一化为确定的有效值，把非有限 `Inset::Px` 与 `Inset::Percent` 归一化为零偏移，并对百分比乘法、百分比与 padding 组合、相对偏移百分比换算、偏移累计及可能导致溢出的几何运算使用受控中间精度并钳制到 `MAX_LAYOUT_EXTENT`；大于 `100%` 的合法百分比允许溢出但结果仍须有限。布局树中的每个最终矩形 SHALL 仅包含有限坐标且宽高均大于等于零；相对偏移后的负坐标合法但不得超出安全有限范围，内容盒 SHALL 不越出边框盒。任何非有限输入、极大有限输入、负尺寸或零尺寸包含块 SHALL NOT 导致 panic，也不得在命中查询中产生未定义排序或非有限几何。

#### Scenario: 非有限与负尺寸被归一化
- **WHEN** 程序化样式向宽、高、min/max、padding 或 gap 传入 `NaN`、正负无穷或负值，包含 `Length::Px` 与 `Length::Percent` 两种形式，并向相对定位 inset 传入非有限值
- **THEN** 宽高与间距的相关贡献按零处理，非有限 inset 解析为零偏移，布局仍完成，所有节点矩形字段有限且宽高非负，`content_box` 不越出 `border_box`

#### Scenario: 极大有限尺寸不产生无穷矩形
- **WHEN** 样式传入足以在累加中溢出的极大有限像素、极大百分比或大于 `100%` 的百分比尺寸，并配合过量 padding、间距以及极大相对偏移
- **THEN** 解析、百分比换算与偏移累计结果被钳制为有限值，布局树中的坐标、右边界、下边界与偏移仍为有限值，节点矩形保持非负尺寸且不出现 `NaN` 或无穷

#### Scenario: 命中测试面对非有限点安全返回
- **WHEN** 调用方向 `hit_test` 传入含 `NaN` 或无穷坐标的 `Point`
- **THEN** 返回 `None`，不 panic，也不命中任意节点
