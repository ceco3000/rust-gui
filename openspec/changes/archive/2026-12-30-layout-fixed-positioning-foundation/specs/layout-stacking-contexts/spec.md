# layout-stacking-contexts Specification

## MODIFIED Requirements

### Requirement: 根节点与显式整数节点建立层叠上下文

根节点 SHALL 始终建立根层叠上下文，且根节点的 `z-index` SHALL NOT 参与父级排序或向上逃逸。非根节点 SHALL 当且仅当其归一化 `z_index` 为 `ZIndex::Integer(_)` 时建立独立层叠上下文；负整数、`0` 与正整数均创建上下文，`ZIndex::Auto` 与缺省值不创建。`Position::Fixed` SHALL NOT 自动创建层叠上下文，也不得改变该判定；非根固定节点仅在其 `z_index` 为显式整数时创建上下文，固定节点使用缺省或 `ZIndex::Auto` 时 `stacking_context` 为 `false`，根节点即使为 `Position::Fixed` 仍因根身份令 `stacking_context` 为 `true`。`LayoutNode` SHALL 公开归一化后的 `pub z_index: ZIndex` 与 `pub stacking_context: bool`，其中根节点 `stacking_context` 恒为 `true`，非根节点等于其 `z_index` 是否为显式整数。

#### Scenario: 根节点始终为上下文且自身值不改变排序
- **WHEN** 根节点分别使用缺省 `z-index`、`z-index: auto`、`z-index: -10` 与 `z-index: 10`，其子节点均未设置显式整数，并分别测试静态根节点与 `position: fixed` 根节点
- **THEN** 所有布局的根节点 `stacking_context` 均为 `true` 且 `z_index` 保留对应归一化值，子节点顺序与缺省情况完全一致，固定根节点不因 `Position::Fixed` 额外改变上下文规则

#### Scenario: 非根显式整数创建上下文而 Auto 不创建
- **WHEN** 根节点下的节点分别使用 `z-index: auto`、缺省值、`z-index: -1`、`z-index: 0` 与 `z-index: 1`，并分别覆盖静态、相对、绝对与固定定位
- **THEN** 所有缺省或 `Auto` 节点 `stacking_context` 为 `false` 且 `z_index == ZIndex::Auto`，所有显式整数节点 `stacking_context` 为 `true` 且 `z_index` 为对应的 `Integer` 值，`Position::Fixed` 不改变这一对应关系

#### Scenario: 固定定位不自动建立层叠上下文
- **WHEN** 根节点下同一父节点的两个固定子节点分别使用缺省 `z-index` 与显式 `z-index: auto`，另有第三个固定子节点使用 `z-index: 0`
- **THEN** 前两个固定子节点的 `stacking_context` 均为 `false` 且 `z_index == ZIndex::Auto`，第三个固定子节点的 `stacking_context` 为 `true` 且 `z_index == ZIndex::Integer(0)`

#### Scenario: 极值整数与不可见节点保留确定元数据
- **WHEN** 程序化样式为正常流、绝对或固定节点设置 `ZIndex::Integer(i32::MIN)` 或 `ZIndex::Integer(i32::MAX)`，并将节点置于隐藏祖先裁剪之外或移出目标视口
- **THEN** 布局不 panic，节点保留对应 `z_index`、`stacking_context = true` 与确定排序位置，只因 `visible = false` 不进入显示列表和命中结果

### Requirement: z-index 不改变布局几何、裁剪、可见性、树关系与 flex order

`z-index` SHALL 只影响节点的 `z_index`、`stacking_context` 与最终 `stacking_order`，SHALL NOT 改变任何节点的 `border_box`、`content_box`、`clip_rect`、`visible`、`parent`、`children`、`source_id`、`source_path`、节点 ID、flex 布局求解或 `order` 定位结果。`z-index` SHALL NOT 改变 `Position::Fixed` 的目标视口包含块、固定节点脱离正常流的规则、固定节点及其内部后代的相对偏移隔离，或固定子树遇到 `Position::Fixed` 时重置有效裁剪基准的规则。高 `z-index` SHALL NOT 使节点越过目标视口或其固定子树内适用的隐藏祖先裁剪；固定节点按照固定定位规则逃逸其上方祖先隐藏裁剪的行为 SHALL 与 `z-index` 取值无关，而固定节点内部的高 `z-index` 正常流或绝对后代仍受该固定节点自身隐藏 `overflow` 约束。不可见节点 SHALL 继续不生成绘制命令且不参与命中。裁剪上下文与层叠上下文 SHALL 相互独立：`overflow: hidden` 不创建层叠上下文，显式整数 `z-index` 不创建裁剪区。flex `order` SHALL NOT 改变根先序或相同 `z-index` 的决胜顺序。

#### Scenario: 仅改变 z-index 保持全部布局与树字段
- **WHEN** 对同一含嵌套节点、固定节点、固定子树内部绝对节点、隐藏祖先、隐藏固定祖先与 flex `order` 的视图，仅在缺省、负数、零、正数及不同上下文嵌套之间改变 `z-index` 并重复执行 `compute_layout`
- **THEN** 各次结果的节点数量、节点 ID、父子关系、来源 ID/路径、全部几何矩形、裁剪矩形、可见性与 flex 定位坐标逐项相同，仅 `z_index`、`stacking_context`、`stacking_order` 按规则变化，固定定位的视口求解与裁剪重置结果保持一致

#### Scenario: 高 z-index 仍被隐藏祖先与视口裁剪
- **WHEN** 一个设置 `z-index: 2147483647` 的后代部分或完全越出隐藏祖先边框盒或目标视口
- **THEN** 其有效 `clip_rect` 仍按原隐藏祖先与视口规则计算，越出裁剪区域不绘制且不可命中，完全被裁掉时 `visible = false`

#### Scenario: 高 z-index 固定节点逃逸普通隐藏祖先但受视口约束
- **WHEN** 一个设置 `z-index: 2147483647` 的固定节点位于普通隐藏祖先边框盒外但仍在目标视口内，另一个高 `z-index` 正常流或绝对后代部分或完全越出隐藏固定节点边框盒或目标视口
- **THEN** 固定节点按固定定位规则逃逸普通隐藏祖先裁剪但仍受目标视口约束，且该行为在低 `z-index` 时相同；固定节点内部的正常流或绝对后代仍按固定节点自身隐藏边框盒与视口规则求交，越界不绘制且不可命中，完全被裁掉时 `visible = false`

#### Scenario: flex order 只改变坐标而不改变先序决胜
- **WHEN** 两个同 `z-index` 兄弟通过 flex `order` 交换视觉位置，分别将两者设为 `Integer(2)` 或保持 `Auto`，并将其中一个改为固定定位
- **THEN** 固定节点脱离 flex 正常流且不再参与 `order` 排布，剩余正常流兄弟的边框盒坐标随 `order` 改变，但所有节点最终 `stacking_order` 仍按源树先序决定，不把 flex 视觉位置当作层叠先序

### Requirement: 缺省与显式 Auto 保持既有先序和渲染基线

在无任何显式整数 `z-index` 时，根节点 SHALL 是唯一层叠上下文，所有其他节点 SHALL 作为正常流 `Auto` 成员按建树先序输出，最终 `stacking_order` SHALL 与原建树先序（根为 `0`、其余按先序递增）逐项一致。缺省 `None` 与显式 `Some(ZIndex::Auto)` SHALL 产生相同布局、显示列表、命中与像素结果；根节点单独设置整数 `z-index` 时子节点顺序 SHALL 仍保持先序。`Position::Fixed` 节点在使用缺省或 `Auto` `z-index` 时 SHALL 保持其在源树先序中的确定位置，不因固定定位脱离正常流或被移动至另一个视觉位置而改变 `stacking_order`。既有 `320 x 200`、盒模型、多行 flex、`overflow`、相对定位、绝对定位与固定定位适例 SHALL 保持几何、裁剪、命令与 CPU/GPU 像素基线不变。

#### Scenario: 缺省与显式 Auto 结果完全一致
- **WHEN** 分别使用缺省 `z-index` 与显式 `z-index: auto` 对既有 `320 x 200` 垂直切片场景以及包含固定节点的扩展场景执行布局、显示列表生成、命中与 CPU/GPU 渲染
- **THEN** 两次结果的节点字段、先序 `stacking_order`、裁剪、可见性、命令、命中与像素输出完全一致，并与改动前基线一致

#### Scenario: 固定节点在 Auto 下保持源先序
- **WHEN** 一个父节点的源子节点顺序为正常流节点、固定节点、另一个正常流节点，三者均未设置显式整数 `z-index`，且固定节点的视口位置与兄弟重叠
- **THEN** 最终 `stacking_order` 仍按源树先序递增，固定节点位于两个正常流节点之间的层叠位置，其 `stacking_context` 为 `false`，不因脱离 flex 正常流而被重排到末尾

#### Scenario: 重复计算产生确定的层叠顺序
- **WHEN** 对含嵌套层叠上下文、固定节点、相同 `z-index` 与 flex `order` 的视图连续执行两次布局计算
- **THEN** 两次结果的 `z_index`、`stacking_context`、`stacking_order` 及全部既有布局字段逐项相同

### Requirement: 文档与蓝图记录层叠上下文迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表与 `docs/verification.md`，准确记录静态 `ZIndex`/`z-index` 子集、根与显式整数上下文、负/正常/正三组排序、原子性、化简边界、`Position::Fixed` 不自动创建层叠上下文并与显式整数 `z-index` 独立组合、版本 `1.8`、实际通过的验证命令与仍未实现的高级定位/滚动/完整 CSS 层叠能力。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档一致说明已实现静态 `z-index: auto|<integer>` 与层叠上下文基础，以及相对、绝对、固定定位如何独立参与最终排序，明确固定定位不自动创建层叠上下文、粘性定位仍未实现，并标明滚动、分轴溢出、完整 CSS 绘制阶段、`opacity`/`transform`/`isolation`/`filter`/`contain` 上下文、grid、文本与增量布局仍未实现，且所有测试数字与命令来自实际运行结果
