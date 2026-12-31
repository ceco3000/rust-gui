## REMOVED Requirements

### Requirement: 有效 transform 以原始 Style 存在性判定
**Reason**: 版本 `1.15` 的有效 transform 集合扩展为 `Translate` 与 `Scale`（包括零缩放和负缩放），并需明确 `transform_origin` 单独声明不构成有效 transform。
**Migration**: 改用下方“有效 transform 以原始 Style 存在性判定并覆盖 Scale（版本 1.15）”。

### Requirement: 有效 transform 建立层叠上下文并原子化 Auto 节点
**Reason**: 有效 `Scale` 与 `Translate` 同样建立原子层叠上下文，且需保持原点声明不触发上下文。
**Migration**: 改用下方“有效 transform 与 Scale 建立层叠上下文并原子化 Auto 节点（版本 1.15）”。

### Requirement: 有效 transform 成为绝对定位包含块候选
**Reason**: 有效 `Scale` 祖先也加入候选，但候选几何必须保持未缩放 `content_box`，不能使用缩放后的最终视觉框求解 inset。
**Migration**: 改用下方“有效 transform 与 Scale 成为绝对定位包含块候选且使用未缩放 content_box（版本 1.15）”。

### Requirement: 固定定位按有效 transform 祖先选择包含块与隔离
**Reason**: 最近有效 `Scale`/`Translate` 祖先使用未缩放 `content_box` 求解固定 box，之后才消费祖先缩放链与缩放后裁剪。
**Migration**: 改用下方“固定定位按有效 transform 与 Scale 祖先选择未缩放包含块与隔离（版本 1.15）”。

### Requirement: 包含块与层叠扩展保持布局、裁剪和查询不变量
**Reason**: 缩放新增后必须明确布局/滚动/包含块求解仍未缩放，而最终裁剪/显示/命中消费缩放后的统一几何。
**Migration**: 改用下方“包含块与层叠扩展保持未缩放布局、缩放裁剪和查询不变量（版本 1.15）”。

### Requirement: 有效 transform 层叠与包含块结果保持有限确定和双后端一致
**Reason**: 数值安全与双后端一致性需同时覆盖 `Scale`、负缩放、零缩放、`transform_origin` 和缩放裁剪。
**Migration**: 改用下方“有效 transform 层叠与包含块结果保持有限确定和双后端一致（版本 1.15）”。

### Requirement: 文档与验证证据记录 1.14 的 transform 包含块边界
**Reason**: 版本边界需升级到 `1.15`，并补充缩放与原点语义、剩余非目标和真实验证证据。
**Migration**: 改用下方“文档与验证证据记录版本 1.15 transform 包含块边界”。

## ADDED Requirements

### Requirement: 有效 transform 以原始 Style 存在性判定并覆盖 Scale（版本 1.15）
系统 SHALL 将有效 `transform` 定义为 `Style.transform.is_some()`，覆盖 `Transform::Translate`、`Transform::Scale`、显式零平移、零缩放和负缩放。布局内部 SHALL 从原始 `Style` 读取有效性，不得以 `LayoutNode.translate == (0, 0)`、`LayoutNode.scale == (1, 1)` 或最终几何非零推断缺省。单独声明 `Style.transform_origin` SHALL NOT 构成有效 transform；`LayoutNode.translate`、`scale`、`transform_origin` 只记录已归一化的自身贡献或解析原点。

#### Scenario: 零缩放与缺省可区分

- **WHEN** 同一非根节点分别使用缺省 `transform` 与 `Some(Transform::Scale { x: 0.0, y: 0.0 })`，其余样式和树相同
- **THEN** 两者均无缩放可见面积，但零缩放节点仍进入有效 transform 的包含块与层叠上下文判定，缺省节点不进入

#### Scenario: 仅 transform_origin 不产生有效 transform

- **WHEN** 一个静态节点只声明 `Style.transform_origin = Some(Point { x: 10.0, y: 20.0 })` 而没有 `Style.transform`
- **THEN** 它不建立层叠上下文、不作为绝对/固定包含块候选，也不产生缩放或平移

### Requirement: 有效 transform 与 Scale 建立层叠上下文并原子化 Auto 节点（版本 1.15）
根节点 SHALL 始终建立根层叠上下文。非根节点 SHALL 在归一化 `z_index` 为 `ZIndex::Integer(_)` 或存在有效 `Style.transform`（`Translate` 或 `Scale`，包括零/负值）时建立上下文。仅由有效 transform 触发且 `ZIndex::Auto` 的上下文 SHALL 作为正常流组中的原子上下文；其后代不得逃逸到外层排序。`transform_origin`、溢出裁剪和 `Position::Sticky` 本身不额外建立上下文。

#### Scenario: 负缩放或零缩放建立原子 Auto 上下文

- **WHEN** 一个 `z-index: auto` 节点声明 `scale(-1, 2)` 或 `scale(0)`，内部包含负整数、正常流、正整数后代，外层存在重叠兄弟
- **THEN** 节点 `stacking_context = true` 并整体作为正常流原子成员排序，内部后代不得逃逸到根上下文重新排序

#### Scenario: 原点不触发上下文

- **WHEN** 一个非根节点无整数 z-index 与 `transform`，仅声明 `transform-origin: 10px 20px`
- **THEN** 其 `stacking_context = false`，层叠顺序与缺省基线一致

### Requirement: 有效 transform 与 Scale 成为绝对定位包含块候选且使用未缩放 content_box（版本 1.15）
绝对定位包含块 SHALL 取最近满足 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先的未缩放 `content_box`。`Scale` 祖先与 `Translate` 祖先同等作为候选，节点自身有效 transform 不使自己成为自身包含块，`transform_origin` 单独不使节点成为候选。祖先或自身缩放 SHALL NOT 把包含块迁移到缩放后的 padding box，也不得改变 inset、百分比尺寸与自动尺寸求解输入。

#### Scenario: 缩放祖先以未缩放内容盒定义包含块

- **WHEN** 一个 `Position::Static` 祖先的未缩放 `content_box` 为 `(10, 20, 120, 80)` 并声明 `scale(2)`，绝对节点使用百分比 inset 与宽高
- **THEN** 绝对节点按 `(10, 20, 120, 80)` 求解布局盒，仅最终视觉几何再消费祖先缩放链

#### Scenario: 最近候选顺序保持不变

- **WHEN** 绝对节点路径上同时存在最近定位祖先与更外层有效 `Scale` 祖先
- **THEN** 仍选择距节点最近的满足定位或有效 transform 条件的祖先，且用其未缩放 `content_box`

### Requirement: 固定定位按有效 transform 与 Scale 祖先选择未缩放包含块与隔离（版本 1.15）
固定节点存在最近有效 `transform` 祖先（包括 `Scale` 与 `Translate`）时 SHALL 使用该祖先未缩放 `content_box` 作为 inset 求解包含块，并按普通路径消费祖先滚动、相对/粘性位移、平移/缩放链及继承裁剪；不存在有效 transform 祖先时 SHALL 回退目标视口并重置祖先滚动、视觉位移、继承变换链与继承裁剪基准。固定节点自身有效 transform 不成为自身包含块，但成为其内部后代的候选；嵌套固定按最近候选重复判定。

#### Scenario: Scale 祖先使固定节点使用其未缩放 content_box

- **WHEN** 一个静态 `Scale` 祖先 `content_box` 为 `(30, 40, 160, 100)`，内部固定节点使用 left/right 与 top/bottom
- **THEN** 固定节点在 `(30, 40, 160, 100)` 内求解未缩放布局盒，再消费祖先缩放链得到最终视觉框与裁剪

#### Scenario: 无有效 transform 祖先仍视口隔离

- **WHEN** 固定节点路径上不存在 Translate/Scale，只有滚动、相对、粘性祖先及祖先 `overflow: hidden`
- **THEN** 固定节点以目标视口为包含块，重置祖先滚动/相对/粘性位移、继承 transform 链与裁剪基准

### Requirement: 包含块与层叠扩展保持未缩放布局、缩放裁剪和查询不变量（版本 1.15）
有效 transform（含 `Scale`）SHALL NOT 改变正常流、节点布局尺寸、兄弟分配、父尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。包含块选择与缩放 SHALL 分层：包含块、inset 和布局求解读取未缩放几何，最终视觉阶段生成缩放后的 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 供显示和命中统一消费；显示/命中不得重新读取样式、重算包含块、缩放链或裁剪。

#### Scenario: Scale 不改变布局和滚动/粘性输入

- **WHEN** 仅添加或移除祖先后代的有效 `Scale`，保持尺寸、定位、溢出、粘性和 flex 字段不变
- **THEN** 所有节点布局尺寸、树关系、`source_path`、滚动范围/偏移、粘性求解输入和包含块几何逐项不变，仅最终视觉几何/裁剪按缩放规则变化

#### Scenario: 缩放裁剪与显示命中一致

- **WHEN** 一个带 `scale` 与 `overflow: clip` 的原子上下文包含裁剪边距和重叠后代，并调用显示列表与命中测试
- **THEN** 命令矩形与裁剪采用同一最终缩放几何，命中顺序服从最终 `stacking_order`，不可见节点无命令且不可命中

### Requirement: 有效 transform 层叠与包含块结果保持有限确定和双后端一致（版本 1.15）
有效 transform 存在性、包含块、上下文、缩放/原点传播与裁剪 SHALL 有限、确定、无 panic。程序化 `Translate` 非有限值按 `normalize_signed` 归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`；程序化 `Scale` 非有限分量归 `1.0`、有限极端值钳制到安全上限；`transform_origin` 非有限分量归 `0.0`、有限极端值钳制到安全上限。公开坐标、尺寸和裁剪有限、负零归零、宽高非负。重复布局逐项一致，CPU 与 GPU 只消费同一 `DisplayList` 并在既有容差内一致。

#### Scenario: 零缩放/负缩放与极端值重复确定

- **WHEN** 对包含 `scale(0)`、负缩放、非有限/极端 `scale` 与原点、有效 transform 包含块和嵌套固定的视图连续布局两次
- **THEN** 两次的上下文、包含块、最终几何、裁剪、可见性、层叠顺序和显示命令逐项一致，所有公开值有限且无 panic

#### Scenario: CPU/GPU 消费同一缩放后显示列表

- **WHEN** CPU 与 GPU 后端渲染同一包含 Translate/Scale、原点、原子上下文和缩放裁剪的 `DisplayList`
- **THEN** 两后端在既有容差内产生一致结果，无后端特异 transform 分支

### Requirement: 文档与验证证据记录版本 1.15 transform 包含块边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录 Translate/Scale 原始存在性、零缩放/负缩放、`transform_origin` 不触发有效 transform、未缩放 `content_box` 候选、条件固定、缩放裁剪/显示/命中、真实命令结果与版本 `1.15`；文档 SHALL 移除把 Scale/transform-origin 列为完全未实现或把缩放后几何作为包含块输入的过期表述，并保留完整 CSS transform 等剩余非目标。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对语言、几何、架构、蓝图版本表与验证记录
- **THEN** 文档一致说明有效 transform/Scale 的包含块、层叠、未缩放求解与缩放后消费边界，版本为 `1.15` 且命令和结果来自实际执行
