## REMOVED Requirements

### Requirement: translate 只进入最终视觉几何并保持布局不变量
**Reason**: 1.14 将有效 `Style.transform` 同时纳入层叠上下文和定位包含块判定，旧条款只覆盖最终视觉几何且排除了包含块与层叠语义。
**Migration**: 改用下方“有效 transform 进入最终视觉几何并保持布局与布局树不变量”及 `layout-transform-containment` 能力规格。

### Requirement: 祖先 translate 向非固定后代传播并嵌套累计
**Reason**: 固定节点现在仅在不存在有效 `transform` 祖先时重置祖先视觉累计；存在有效 `transform` 祖先时仍需按路径累计。
**Migration**: 改用下方“祖先 translate 按路径传播并仅在无有效 transform 的固定边界重置”。

### Requirement: 固定定位边界重置 translate 并隔离嵌套固定
**Reason**: 固定定位的包含块改为优先取最近有效 `transform` 祖先的 `content_box`，只有不存在候选时才回退目标视口并执行旧隔离规则。
**Migration**: 改用下方“固定节点按有效 transform 候选选择包含块与视觉边界”。

### Requirement: 裁剪、可见性、显示列表与命中统一消费最终几何
**Reason**: 新语义还要求 `Auto` 层叠上下文原子化，并让固定节点的裁剪随有效 `transform` 祖先条件变化，不能继续无条件固定视口裁剪。
**Migration**: 改用下方“裁剪、可见性、显示列表与命中统一消费最终几何和原子层叠顺序”。

### Requirement: translate 数值安全、确定性与双后端一致
**Reason**: 旧条款未覆盖显式零平移的上下文差异、有效 `transform` 包含块候选和 `Auto` 原子排序的组合数值与确定性场景。
**Migration**: 改用下方“translate 数值安全、1.14 确定性与双后端一致”。

### Requirement: 文档与蓝图记录版本 1.13 的 translate 迭代边界
**Reason**: 文档和验证边界需要升级到版本 `1.14`，并记录有效 `transform` 的层叠上下文、包含块与条件固定隔离语义。
**Migration**: 改用下方“文档与蓝图记录版本 1.14 的 translate 迭代边界”。

### Requirement: 文档保留完整 CSS transform 与平台非目标边界
**Reason**: 受限 `transform` 触发层叠上下文和包含块候选已在 1.14 落地，旧非目标列表仍把“完整 transform 包含块或层叠上下文”笼统列为未实现。
**Migration**: 改用下方“文档保留未实现 transform 函数与平台非目标边界”，明确仅保留完整 CSS 规则与非本迭代能力为后续边界。

## ADDED Requirements

### Requirement: 有效 transform 进入最终视觉几何并保持布局与布局树不变量
系统 SHALL 以 `Style.transform.is_some()` 判定有效 `transform`，包括显式 `Transform::Translate { x: 0.0, y: 0.0 }`。`translate` SHALL 继续只作文本节点自身的归一化最终视觉贡献并写入 `LayoutNode.translate`，但有效 `transform` SHALL 同时参与层叠上下文和绝对/固定定位包含块候选判定；不得用 `LayoutNode.translate == (0.0, 0.0)` 推断 `Style.transform` 缺省。有效 `transform` SHALL NOT 改变正常流、节点尺寸、兄弟分配、父尺寸、flex 布局、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围、滚动偏移或粘性求解输入。

#### Scenario: 显式零平移与缺省 transform 可区分

- **WHEN** 对同一布局分别设置 `Style.transform = None` 与 `Style.transform = Some(Transform::Translate { x: 0.0, y: 0.0 })`
- **THEN** 两者正常流与平移几何均为零，但显式零平移节点参与层叠上下文和包含块候选，缺省节点不参与，内部状态不能仅凭几何零值合并

#### Scenario: 有效 transform 保持布局不变量

- **WHEN** 在同一视图上仅添加或移除有效 `transform`，保持尺寸、margin、padding、flex、定位、`order` 与 `z_index` 不变
- **THEN** 节点数量、ID、父子和 `children` 顺序、`source_path`、正常流几何、滚动范围与偏移、粘性求解输入及 `z_index` 逐项保持不变

### Requirement: 祖先 translate 按路径传播并仅在无有效 transform 的固定边界重置
祖先平移 SHALL 向非固定后代嵌套累计。固定节点 SHALL 仅在不存在有效 `transform` 祖先时重置祖先滚动、相对、粘性视觉位移、继承平移和裁剪基准；存在有效 `transform` 祖先时 SHALL 按普通路径累计祖先滚动、相对/粘性位移、`translate` 与祖先裁剪。根节点自身有效 `transform` SHALL 作为后代候选，固定节点自身有效 `transform` SHALL 作为其内部后代候选但不作为自身包含块。

#### Scenario: 非固定后代累计祖先 translate

- **WHEN** 多层嵌套的非固定祖先分别设置非零或显式零 `translate`，后代没有自身 `transform`
- **THEN** 后代最终视觉几何按根到节点的路径累计所有有效祖先平移，`LayoutNode.translate` 仍只记录后代自身平移

#### Scenario: 固定节点按祖先有效性决定是否累计

- **WHEN** 同一固定节点分别位于无有效 `transform` 祖先路径和带有效 `transform` 祖先路径中
- **THEN** 前者以目标视口为包含块并重置祖先滚动、相对、粘性、平移与裁剪；后者以最近有效 `transform` 祖先的 `content_box` 为包含块并累计该祖先及内部路径的视觉位移与裁剪

### Requirement: 固定节点按有效 transform 候选选择包含块与视觉边界
固定节点的包含块 SHALL 取最近具有有效 `Style.transform` 的祖先的 `content_box`；不存在候选时 SHALL 继续使用目标视口。候选祖先自身不被自己的 `transform` 视为包含块，根节点和固定节点自身可作为其后代的候选，嵌套固定 SHALL 按最近候选重复判定。包含块 SHALL 继续使用 `content_box`，不得迁移到 padding box。

#### Scenario: 连续 transform 祖先与嵌套固定

- **WHEN** 固定节点路径上存在多个有效 `transform` 祖先，且固定节点自身也有有效 `transform` 并包含嵌套固定后代
- **THEN** 外层固定节点采用最近有效 `transform` 祖先的 `content_box`，其嵌套固定后代采用外层固定节点自身的 `content_box`，不跳过候选祖先

#### Scenario: 根节点自身有效 transform 作为固定后代候选

- **WHEN** 根节点设置显式 `translate(0, 0)` 或非零有效 `transform`，其后代包含固定节点
- **THEN** 固定后代将根节点纳入最近有效 `transform` 候选并使用根节点 `content_box`，而不是无条件回退视口

### Requirement: 裁剪、可见性、显示列表与命中统一消费最终几何和原子层叠顺序
最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` SHALL 作为显示列表和命中测试的唯一真值。`display_list` 与 `hit_test` SHALL NOT 重新读取原始样式或重算 `transform`、包含块、裁剪与层叠。有效 `transform` 且 `z-index: auto` 的节点 SHALL 作为原子上下文参与父级排序，其内部后代不得逃逸。固定节点存在有效 `transform` 祖先时 SHALL 受祖先路径最终裁剪约束；不存在候选时 SHALL 仍使用目标视口裁剪并保持旧隔离规则。

#### Scenario: 显示列表与命中共享最终几何

- **WHEN** 对包含缺省与显式零 `translate`、有效 `transform` 的 `Auto` 上下文、固定节点、重叠兄弟和裁剪祖先的布局树调用 `display_list` 与 `hit_test`
- **THEN** 可见命令矩形等于最终 `border_box`、命令裁剪等于 `clip_rect`，显示与命中均服从最终 `stacking_order`，不可见节点无命令且不可命中，查询不重新累计平移

#### Scenario: 固定节点按 transform 祖先条件裁剪

- **WHEN** 带 `overflow: clip` 的祖先分别不含和包含有效 `transform`，路径中均有固定后代
- **THEN** 无有效 `transform` 祖先的固定子树逃逸祖先裁剪并按视口裁剪；存在有效 `transform` 祖先时固定节点保留祖先最终裁剪，而固定节点自身仍按其最终边框盒裁剪内部非隔离后代

### Requirement: translate 数值安全、1.14 确定性与双后端一致
程序化 `Transform::Translate` 中的非有限分量 SHALL 按既有 `normalize_signed` 规则归零，有限极端值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，累计 SHALL 使用 `f64` 中间精度并输出有限、负零归零且宽高非负的公开值。有效 `transform` 存在性、包含块候选、层叠上下文原子性与最终视觉累计 SHALL 在零视口、极端嵌套、重叠与裁剪组合下无 panic 且重复布局逐项确定。CPU 与 GPU 后端 SHALL 只消费同一 `DisplayList` 并在既有容差内一致，缺省无 `transform` 基线不得回归。

#### Scenario: 零平移、非有限值与极端嵌套重复一致

- **WHEN** 对包含缺省、显式零平移、非有限/极值 `translate`、`Auto` 原子上下文、有效 `transform` 包含块和嵌套固定的视图连续执行两次布局
- **THEN** 两次存在性判定、包含块、最终几何、`clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，全部公开值有限且无 panic

#### Scenario: CPU 与 GPU 消费同一 1.14 显示列表

- **WHEN** 分别使用 CPU 与 GPU 后端渲染包含有效 `transform`、`Auto` 原子上下文、绝对/固定包含块与条件裁剪的同一 `DisplayList`
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，缺省无 `transform` 场景基线不回归

### Requirement: 文档与蓝图记录版本 1.14 的 translate 迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录 `Style.transform.is_some()` 判定、缺省与显式零平移差异、`Auto` 原子层叠上下文、绝对/固定 `content_box` 候选、根/自身候选、固定条件隔离、最终裁剪/显示/命中与版本 `1.14` 的真实命令和结果。文档 SHALL 移除“`transform` 不改变包含块或层叠上下文”“固定始终视口隔离”等过期声明。

#### Scenario: 文档与 1.14 规格一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证文档
- **THEN** 文档一致说明有效 `transform` 的全部 1.14 语义、版本 `1.14`、实际验证命令与双后端结果，且不再保留与之冲突的旧声明

### Requirement: 文档保留未实现 transform 函数与平台非目标边界
文档 SHALL 在记录受限静态 `translate` 已参与包含块与层叠上下文的同时，继续明确 `rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 变换、三维变换、完整 CSS 包含块规则、`clip-path`、grid、文本测量、增量布局、运行期 CSS 解析器、原生窗口、IME、pointer capture 与完整无障碍仍属未实现边界。

#### Scenario: 非目标边界不夸大

- **WHEN** 开发者阅读语言、几何、架构与蓝图文档中的 transform 能力说明
- **THEN** 可以区分已实现的受限静态平移包含块/层叠上下文语义与未实现的完整 CSS transform 函数、三维、布局和平台能力
