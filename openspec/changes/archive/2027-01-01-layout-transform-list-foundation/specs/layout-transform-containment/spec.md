# layout-transform-containment Specification

## REMOVED Requirements

### Requirement: 有效 transform 判定与原子层叠上下文（版本 1.17）
**Reason**: 有效 transform 的公开集合与显式单位存在性需覆盖 `Transform::List` 及全零/单位多函数列表。
**Migration**: 改用下方“有效 transform、列表存在性与原子层叠上下文（版本 1.18）”。

### Requirement: 未缩放包含块、条件固定与精确视觉隔离（版本 1.17）
**Reason**: 绝对/固定包含块候选与固定边界条件需覆盖 `Transform::List`，同时继续保证列表不写回未缩放求解输入。
**Migration**: 改用下方“未缩放包含块、条件固定与列表精确视觉隔离（版本 1.18）”。

### Requirement: 精确几何、裁剪与查询统一真值（版本 1.17）
**Reason**: 统一最终几何真值需覆盖有序列表、单一原点、列表或多层组合后奇异与精确凸裁剪，不得退回 AABB。
**Migration**: 改用下方“有序列表精确几何、裁剪与查询统一真值（版本 1.18）”。

### Requirement: 版本 1.17 数值安全、迁移与文档证据（版本 1.17）
**Reason**: 1.18 增加列表容量/归一安全、奇异隔离、兼容迁移与文档证据，并从剩余非目标移除多函数列表。
**Migration**: 改用下方“版本 1.18 数值安全、迁移与文档证据（版本 1.18）”。

## ADDED Requirements

### Requirement: 有效 transform、列表存在性与原子层叠上下文（版本 1.18）
有效 transform SHALL 严格由原始 `Style.transform.is_some()` 判定并覆盖所有旧单函数与 `Transform::List`，包括 `translate(0, 0) rotate(0deg)`、`scale(1) skew(0deg, 0deg)` 等显式单位列表以及零平移、零缩放、零角度、负缩放、负角度、非均匀缩放与奇异列表，不得由 `LayoutNode` 旧字段或最终仿射反推。`Style.transform_origin` 单独声明 SHALL NOT 构成有效 transform。根节点、整数 `z-index` 或有效 transform 节点 SHALL 建立层叠上下文；仅由有效 transform 触发的 `ZIndex::Auto` 节点 SHALL 作为原子正常流上下文且后代不逃逸，显式单位/全零列表仍保持上下文身份。最终显示顺序与命中顺序 SHALL 共享同一 `stacking_order`。

#### Scenario: 显式单位列表与仅原点声明可区分

- **WHEN** 三个 `z-index: auto` 非根节点分别声明 `translate(0, 0) rotate(0deg)`、`scale(1) skew(0deg, 0deg)` 与仅 `transform-origin`
- **THEN** 前两者原始 `Style.transform` 为 `Some`、`transform_list` 保留全部单位函数，建立原子层叠上下文和包含块候选且最终自身矩阵为单位；仅原点节点不建立上下文或候选

#### Scenario: 混合列表原子上下文不逃逸

- **WHEN** 混合列表有效 transform 节点包含正负 `z-index` 后代并与外部重叠兄弟相交，同时包含顺序相关与奇异列表
- **THEN** 节点作为原子组参与父级排序，内部后代不逃逸，单位或奇异列表不改变原子身份；显示与命中在各自精确几何上遵循同一最终层叠顺序

### Requirement: 未缩放包含块、条件固定与列表精确视觉隔离（版本 1.18）
绝对定位包含块 SHALL 取最近满足 `Position != Static` 或原始 `Style.transform.is_some()` 祖先的未缩放 `content_box`；固定定位优先取最近有效 transform 祖先（含 `Transform::List` 与显式单位列表）的未缩放 `content_box`，否则回退目标视口。`transform_origin` 不作候选，节点自身 transform 不作自身包含块。包含块、inset、百分比尺寸、自动尺寸、margin、正常流、flex、尺寸、节点身份、滚动范围/偏移、粘性求解与相对偏移 MUST NOT 读取祖先或自身列表顺序、原点、`transform_list` 或最终仿射。固定子树仅在不存在有效 transform 祖先时重置祖先滚动、相对/粘性位移、继承仿射与裁剪；存在候选时消费祖先单一最终仿射和精确凸裁剪，嵌套固定按最近候选重复判定。

#### Scenario: 混合列表祖先提供未缩放包含块且不写回求解

- **WHEN** 一个声明 `translate(10px, 0px) rotate(30deg) scale(1.5, 0.5)`、原点与有效列表的祖先未缩放 `content_box` 为 `(20, 30, 120, 80)`，内部绝对与固定节点按 inset/百分比求解
- **THEN** 两个节点先按未缩放 `(20, 30, 120, 80)` 求包含块和尺寸，正常流/flex/滚动/粘性/相对偏移字段逐项不变，再在最终视觉阶段消费祖先完整列表的精确仿射、凸裁剪与原子层叠结果

#### Scenario: 无有效 transform 祖先固定节点隔离

- **WHEN** 固定路径上只有滚动、相对/粘性位移、`overflow: clip`/`overflow-clip-margin`、变换原点或其他非 transform 祖先，另有路径含显式单位列表或混合列表祖先
- **THEN** 仅无有效 transform 祖先时固定节点以目标视口求解与裁剪并重置祖先滚动、位移、继承仿射和裁剪；存在有效列表候选时使用最近候选未缩放包含块并在最终视觉阶段消费列表仿射与裁剪；内部普通后代仍受固定节点自身 overflow 约束

### Requirement: 有序列表精确几何、裁剪与查询统一真值（版本 1.18）
有效 transform 列表与包含块/层叠扩展 MUST NOT 写回未缩放正常流、尺寸、flex、margin、padding、`order`、树关系、`source_path`、滚动范围/偏移或粘性输入。布局阶段 SHALL 输出精确 `Affine2D`、有序 `transform_list`、`ConvexPolygon` 与保守 AABB；自身列表仿射 SHALL 为 `T(origin) ∘ (F1 ∘ ... ∘ Fn) ∘ T(-origin)`，最右函数先作用且原点只应用一次。显示列表 SHALL 从局部几何与单一最终仿射生成，圆角/描边在局部空间随列表变形。命中、显示、滚轮目标和事件重放 SHALL 只消费最终 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible` 与 `stacking_order`，不得重解析样式、包含块、列表或仿射链；命中严格按“精确裁剪 → 逆仿射 → 本地边框盒”，列表自身或组合后奇异/近奇异时节点不可见、无显示命令且不可命中。

#### Scenario: 列表包含块后布局输入与视觉输出分层

- **WHEN** 仅给祖先添加、移除或重排列表函数、在单位与混合列表间切换或改变 `transform_origin`，保持尺寸、定位、溢出、flex、滚动与粘性字段不变
- **THEN** 布局尺寸、树关系、来源路径、包含块、滚动与粘性输入逐项不变，只有最终仿射、精确多边形、裁剪、显示和命中变化；非奇异顺序结果不同且符合列表矩阵语义，奇异列表 `visible = false`

#### Scenario: 精确列表裁剪与 AABB 角外区域

- **WHEN** 含顺序相关列表的祖先使用精确凸裁剪，后代边框位于变形 AABB 内但精确裁剪多边形外
- **THEN** `clip_rect` 仅作保守 scissor，显示与命中按 `clip_polygon` 拒绝该区域，AABB 角外区域不错误可见或可命中

### Requirement: 版本 1.18 数值安全、迁移与文档证据（版本 1.18）
列表有效 transform、上下文、包含块与仿射传播 SHALL 有限、确定、无 panic；`TransformList::new` 拒绝空与超过 8 项并按既有规则归一各项。仿射、逆、凸交与 AABB 使用 `f64` 中间精度，公开宽高非负。实现 SHALL 保留 1.17 的 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部几何/断言兼容与基线，确保 CPU/GPU 同一精确显示契约，完成 ECC Rust/安全审查并更新 1.18 文档与真实证据，保持既定非目标不再扩张。

#### Scenario: 极端列表包含块、组合奇异与重复布局确定

- **WHEN** 对含空/超限列表构造、非有限/极端函数、零/负缩放、极端原点、混合列表候选包含块、嵌套固定与零视口的视图连续布局两次
- **THEN** 非法容量构造返回错误；合法场景两次上下文、包含块、列表元数据、局部/最终几何、裁剪、可见、层叠、显示与命中原语逐项一致且公开值有限、无 panic，列表自身或组合后奇异节点不可见且无命令/命中

#### Scenario: 双后端与 1.18 文档边界一致

- **WHEN** CPU 与 GPU 渲染含有效列表 transform 包含块、条件固定、精确凸裁剪和局部圆角的同一显示列表，并核对文档
- **THEN** 两后端在既有容差内一致，1.17 无变换/单函数基线不回归；文档准确记录 1.18 列表包含块/层叠边界、容量与顺序规则、`Clip` 与断言兼容、真实验证证据及剩余非目标
