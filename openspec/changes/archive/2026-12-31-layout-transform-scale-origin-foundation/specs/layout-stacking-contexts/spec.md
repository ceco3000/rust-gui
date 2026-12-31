## REMOVED Requirements

### Requirement: 根节点、显式整数或有效 transform 节点建立层叠上下文
**Reason**: 有效 transform 现包含 `Scale`（零/负缩放亦有效），而单独 `transform_origin` 不触发上下文；需统一 1.15 判定。
**Migration**: 改用下方“根节点、显式整数或有效 transform/Scale 节点建立层叠上下文（版本 1.15）”。

### Requirement: z-index 与有效 transform 不改变布局、滚动、粘性、裁剪和树关系
**Reason**: Scale 同样不得写回布局/滚动/粘性输入，而最终裁剪会消费缩放后几何。
**Migration**: 改用下方“z-index 与有效 transform/Scale 不改变未缩放布局求解（版本 1.15）”。

### Requirement: 显示列表与命中测试共享最终 stacking_order 与最终几何
**Reason**: 最终几何扩展为缩放与原点归一化后的矩形，负/零缩放需决定显示与命中。
**Migration**: 改用下方“显示列表与命中测试共享缩放后最终 stacking_order 与最终几何（版本 1.15）”。

### Requirement: 缺省 transform 与显式零平移保持可区分的先序基线
**Reason**: 1.15 还需把零缩放、负缩放与仅 `transform-origin` 纳入与缺省的差异判定。
**Migration**: 改用下方“缺省 transform 与显式零平移/零缩放保持可区分基线（版本 1.15）”。

### Requirement: 文档与蓝图记录版本 1.14 层叠上下文迭代边界
**Reason**: 层叠文档需升级到 1.15，记录 Scale/原点与缩放后查询。
**Migration**: 改用下方“文档与蓝图记录版本 1.15 层叠上下文迭代边界”。

## ADDED Requirements

### Requirement: 根节点、显式整数或有效 transform/Scale 节点建立层叠上下文（版本 1.15）
根节点 SHALL 始终建立层叠上下文。非根节点在归一化 `z_index == ZIndex::Integer(_)` 或原始 `Style.transform.is_some()` 时建立上下文，后者包含 `Translate`、`Scale`、显式零值、负缩放和零缩放。仅设置 `Style.transform_origin`、`Position::Sticky` 或任意 `overflow` 不建立层叠上下文；缩放是否可见不改变上下文判定。

#### Scenario: 零缩放和负缩放建立上下文

- **WHEN** 两个 `z-index: auto` 非根节点分别声明 `scale(0)` 与 `scale(-2, 1)`，另一个只声明 `transform-origin`
- **THEN** 前两者 `stacking_context = true`，后者 `stacking_context = false`；三者 `z_index` 均保持 `Auto`

#### Scenario: 有效 Scale 与整数 z-index 组合

- **WHEN** 缩放节点同时声明整数 `z-index` 并与同值兄弟重叠
- **THEN** 上下文按该整数进入负/正常/正组，同值按源树先序，缩放不改变组别或决胜顺序

### Requirement: z-index 与有效 transform/Scale 不改变未缩放布局求解（版本 1.15）
`z_index` 与有效 Translate/Scale SHALL NOT 改变正常流、尺寸、flex、margin、padding、节点关系、`children` 顺序、`source_path`、滚动范围/偏移、粘性求解输入、绝对/固定未缩放包含块或布局入口。缩放只改变最终视觉几何与裁剪，包含块仍取未缩放 `content_box`；`transform_origin` 单独存在不得改变层叠或布局。

#### Scenario: 缩放与层叠变化不扰动未缩放输入

- **WHEN** 仅修改节点的 `z-index`、`transform` 为 Scale 或改变 `transform_origin`
- **THEN** 正常流、布局尺寸、滚动/粘性求解输入和包含块逐项不变，层叠与最终缩放结果按规则更新

#### Scenario: 原点声明基线保持普通流

- **WHEN** 非根节点只添加 `transform-origin` 且无其他层叠上下文条件
- **THEN** 上下文、布局、滚动、粘性和树关系均与缺省一致

### Requirement: 显示列表与命中测试共享缩放后最终 stacking_order 与最终几何（版本 1.15）
`display_list` 与 `hit_test` SHALL 只消费最终 `stacking_order`、缩放/原点归一化后的 `border_box`/`content_box`、缩放祖先求交后的 `clip_rect` 与 `visible`。零缩放轴节点不可见且不可命中；负缩放按归一化覆盖区参与；裁剪边距按先本地扩展再缩放消费。两查询不得重新解析 transform/origin 或重算祖先链。

#### Scenario: 负缩放原子上下文内显示与命中一致

- **WHEN** 一个负缩放 `Auto` 原子上下文包含正负 z-index 后代与裁剪区，外层有重叠兄弟
- **THEN** 显示顺序与命中优先级共同遵循最终 `stacking_order`，覆盖区使用归一化缩放几何，内部后代不逃逸

#### Scenario: 零缩放节点不参与显示和命中

- **WHEN** 后代节点自身或父级具有零缩放轴
- **THEN** 对应节点最终 `visible = false`、无可见显示命令且命中测试跳过，不因零面积产生 panic 或错误命中

### Requirement: 缺省 transform 与显式零平移/零缩放保持可区分基线（版本 1.15）
`Style.transform = None` 与显式 `Translate { x: 0.0, y: 0.0 }`、`Scale { x: 0.0, y: 0.0 }`、负缩放及非单位缩放 SHALL 保持可区分内部语义；仅前者的 `z-index: auto` 不触发上下文，后四者按有效 transform 处理。缺省节点源码先序与既有负/正常/正稳定排序不得回归。

#### Scenario: 显式零缩放区别于缺省

- **WHEN** 两个重叠兄弟结构相同，其中一方 `scale(0)`，另一方 `transform: None`
- **THEN** 二者正常流相同，但零缩放节点建立原子上下文、无可见面积且不命中，缺省节点保持普通先序基线

#### Scenario: 负缩放改变覆盖区但不改变先序决胜

- **WHEN** 两个同 z-index 兄弟分别缺省与负缩放并重叠
- **THEN** 排序决胜仍依据源树先序，命中仅在缩放后有效覆盖区按该顺序返回最上层可见节点

### Requirement: 文档与蓝图记录版本 1.15 层叠上下文迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档，记录 Scale 与零/负缩放进入层叠上下文、`transform_origin` 不触发上下文、缺省与显式零值差异、缩放后显示/命中一致与版本 `1.15` 的真实结果，并保留完整 CSS transform 等非目标。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对层叠、几何与验证文档
- **THEN** 文档一致说明 1.15 上下文判定、缩放查询与实测结果，无过期的“Scale 未实现”声明
