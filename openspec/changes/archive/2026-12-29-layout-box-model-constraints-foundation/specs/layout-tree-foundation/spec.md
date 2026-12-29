# layout-tree-foundation Specification

## MODIFIED Requirements

### Requirement: 当前像素盒模型产生可查询的边框盒与内容盒

系统 SHALL 在像素兼容基础上扩展受支持盒模型并输出显式几何：根节点使用显式 `Length` 宽高或目标视口尺寸，行/列布局使用像素或百分比的 `width`/`height`、自动尺寸、`box-sizing` 转换、解析后的 `min/max` 以及独立 `row-gap`/`column-gap`（未声明具体轴时回退 `gap`）。`border_box` SHALL 表示节点参与背景绘制、布局和命中的几何真值；`content_box` SHALL 由最终 `border_box` 按 `padding` 内缩得到，宽高非负且不越出边框盒。`border_width` 在本轮仍仅作为绘制属性，不缩小内容盒。

#### Scenario: 现有嵌套面板坐标保持不变
- **WHEN** 使用 `320x200` 视口、根 `padding: 16px`、面板 `height: 168px; padding: 16px; gap: 12px` 且包含 `height: 24px` 与 `180x44` 子节点的现有列布局场景执行布局
- **THEN** 根边框盒为 `(0, 0, 320, 200)`，面板边框盒为 `(16, 16, 288, 168)`，第一子节点边框盒为 `(32, 32, 256, 24)`，第二子节点边框盒为 `(32, 68, 180, 44)`，并与现有绘制命令矩形一致

#### Scenario: 内容盒为边框盒的 padding 内缩结果
- **WHEN** 查询设置了 `padding` 的节点，并分别使用缺省 `BorderBox` 与 `ContentBox` 下的显式尺寸或百分比尺寸
- **THEN** 其 `content_box` 始终由最终 `border_box` 按四边 `padding` 内缩得到；行/列子节点的排布基准来自该 `content_box`，相邻子节点之间只加入一次对应主轴间距，`ContentBox` 显式边框盒候选为解析值加 `2 * padding` 后再受 `min/max` 约束

#### Scenario: 百分比尺寸与独立间距进入同一布局树
- **WHEN** 行容器内容盒为 `200 x 100`，子项声明 `width: 50%; height: 20px`，容器设置 `column-gap: 10px; row-gap: 5px`
- **THEN** 子项边框盒宽度为 `100px`，子项按容器 `content_box` 起点定位，相邻项主轴间距使用 `column-gap`，布局树查询结果与显示列表、命中共享同一几何

#### Scenario: 过量 padding 不产生负尺寸或越出边框盒的内容盒
- **WHEN** 节点的 padding 输入大于边框盒对应尺寸，包括 `ContentBox` 与 `max-width` 将最终边框盒钳小的组合
- **THEN** 内容盒宽高被钳制为非负值，内容盒的右边界和下边界不越过边框盒对应边界，布局不得 panic 或产生负宽高

### Requirement: 非法或极端数值不会污染布局树与查询结果

系统 SHALL 在布局计算中把非有限或负的 `Length::Px`、`Length::Percent`、margin、padding、间距与约束值归一化为确定的有效值，对百分比乘法、百分比与 padding 组合及可能导致溢出的几何运算使用受控中间精度并钳制到 `MAX_LAYOUT_EXTENT`；大于 `100%` 的合法百分比允许溢出但结果仍须有限。布局树中的每个矩形 SHALL 仅包含有限坐标且宽高均大于等于零；内容盒 SHALL 不越出边框盒。任何非有限输入、极大有限输入、负尺寸或零尺寸包含块 SHALL NOT 导致 panic，也不得在命中查询中产生未定义排序或非有限几何。

#### Scenario: 非有限与负尺寸被归一化
- **WHEN** 程序化样式向宽、高、min/max、padding 或 gap 传入 `NaN`、正负无穷或负值，包含 `Length::Px` 与 `Length::Percent` 两种形式
- **THEN** 相关贡献按零处理，布局仍完成，所有节点矩形字段有限且宽高非负，`content_box` 不越出 `border_box`

#### Scenario: 极大有限尺寸不产生无穷矩形
- **WHEN** 样式传入足以在累加中溢出的极大有限像素、极大百分比或大于 `100%` 的百分比尺寸，并配合过量 padding 与间距
- **THEN** 解析与累加结果被钳制为有限值，布局树中的坐标、右边界和下边界仍为有限值，节点矩形保持非负尺寸且不出现 `NaN` 或无穷

#### Scenario: 命中测试面对非有限点安全返回
- **WHEN** 调用方向 `hit_test` 传入含 `NaN` 或无穷坐标的 `Point`
- **THEN** 返回 `None`，不 panic，也不命中任意节点
