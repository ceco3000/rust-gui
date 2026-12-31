## REMOVED Requirements

### Requirement: 固定定位优先取最近有效 transform 祖先 content_box 并回退目标视口
**Reason**: 有效 transform 现包含 Scale，且包含块求解必须明确使用未缩放 content_box，最终视觉后再消费缩放链。
**Migration**: 改用下方“固定定位优先取最近有效 transform/Scale 祖先未缩放 content_box 并回退目标视口（版本 1.15）”。

### Requirement: 固定节点后代布局与条件视觉隔离保持正常流和树不变量
**Reason**: 缩放与原点会改变后代的最终视觉，但不得写回固定后代布局、滚动或粘性求解。
**Migration**: 改用下方“固定节点后代布局与条件隔离保持未缩放正常流和树不变量（版本 1.15）”。

### Requirement: 固定子树仅在无有效 transform 祖先时重置祖先隐藏裁剪
**Reason**: 祖先裁剪区会随 Translate/Scale 后的最终边框生成，有有效 transform 祖先时固定子树必须消费缩放后裁剪。
**Migration**: 改用下方“固定子树仅在无有效 transform 祖先时重置缩放后的祖先隐藏裁剪（版本 1.15）”。

### Requirement: 最终几何统一驱动裁剪、可见性、显示与原子层叠命中
**Reason**: 最终几何、可见性与命中需消费缩放/原点归一化结果，零缩放轴不可见不可命中，负缩放按归一化覆盖区命中。
**Migration**: 改用下方“最终几何统一驱动缩放裁剪、可见性、显示与原子层叠命中（版本 1.15）”。

### Requirement: 固定节点按 z-index 与有效 transform 条件建立层叠上下文
**Reason**: 有效 Scale（含零/负缩放）同样建立上下文，而仅原点声明不建立。
**Migration**: 改用下方“固定节点按 z-index 与有效 transform/Scale 条件建立层叠上下文（版本 1.15）”。

### Requirement: 文档与蓝图记录版本 1.14 固定定位迭代边界
**Reason**: 固定定位文档与验证边界需升级至 1.15 并覆盖缩放、原点与条件隔离。
**Migration**: 改用下方“文档与蓝图记录版本 1.15 固定定位迭代边界”。

## ADDED Requirements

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
