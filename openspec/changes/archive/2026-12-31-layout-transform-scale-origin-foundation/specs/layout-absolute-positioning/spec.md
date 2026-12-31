## REMOVED Requirements

### Requirement: 最近定位祖先或有效 transform 祖先或视口定义绝对定位包含块
**Reason**: 有效 transform 集合新增 Scale，但包含块求解必须继续使用未缩放 `content_box`，原点单独不构成候选。
**Migration**: 改用下方“最近定位祖先或有效 transform/Scale 祖先或视口定义未缩放绝对包含块（版本 1.15）”。

### Requirement: 绝对节点后代布局与条件固定隔离保持累计不变量
**Reason**: 缩放链只影响最终视觉，必须明确不写回绝对后代布局、滚动与包含块累计不变量。
**Migration**: 改用下方“绝对节点后代布局与条件隔离保持未缩放累计不变量（版本 1.15）”。

### Requirement: 最终几何统一驱动裁剪、可见性、显示与原子层叠命中
**Reason**: 最终几何需消费缩放/原点归一化，裁剪边距先本地扩展再缩放，负/零缩放影响显示命中。
**Migration**: 改用下方“缩放后最终几何统一驱动裁剪、可见性、显示与原子层叠命中（版本 1.15）”。

### Requirement: 绝对定位按 z-index 与有效 transform 条件建立或参与层叠上下文
**Reason**: 有效 Scale（含零/负）建立原子上下文，仅原点声明不建立。
**Migration**: 改用下方“绝对定位按 z-index 与有效 transform/Scale 条件建立或参与层叠上下文（版本 1.15）”。

### Requirement: 文档与蓝图记录版本 1.14 绝对定位迭代边界
**Reason**: 绝对定位文档与验证需升级至 1.15 并记录 Scale/origin 边界。
**Migration**: 改用下方“文档与蓝图记录版本 1.15 绝对定位迭代边界”。

## ADDED Requirements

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
