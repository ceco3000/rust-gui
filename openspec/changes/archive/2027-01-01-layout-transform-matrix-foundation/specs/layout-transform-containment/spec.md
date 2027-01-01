# layout-transform-containment Specification

## REMOVED Requirements

### Requirement: 有效 transform、列表存在性与原子层叠上下文（版本 1.18）
**Reason**: 有效 transform 的公开集合需覆盖新增 `Transform::Matrix`、显式单位/零矩阵及含矩阵列表，同时保留显式单位列表的原子上下文身份。
**Migration**: 改用下方“有效 transform、含矩阵列表存在性与原子层叠上下文（版本 1.19）”。

### Requirement: 未缩放包含块、条件固定与列表精确视觉隔离（版本 1.18）
**Reason**: 绝对/固定包含块候选需覆盖矩阵与含矩阵列表，并明确矩阵分量、顺序和原点仍不写回未缩放布局求解。
**Migration**: 改用下方“未缩放包含块、条件固定与矩阵精确视觉隔离（版本 1.19）”。

### Requirement: 有序列表精确几何、裁剪与查询统一真值（版本 1.18）
**Reason**: 统一最终几何真值需覆盖单矩阵与含矩阵列表的仿射、单一原点、精确凸裁剪、奇异降级及逆仿射命中。
**Migration**: 改用下方“含矩阵有序列表精确几何、裁剪与查询统一真值（版本 1.19）”。

### Requirement: 版本 1.18 数值安全、迁移与文档证据（版本 1.18）
**Reason**: 1.19 增加矩阵分量归一、含矩阵存在性、组合奇异与文档证据，同时保留 1.18 全量基线。
**Migration**: 改用下方“版本 1.19 数值安全、迁移与文档证据（版本 1.19）”。

## ADDED Requirements

### Requirement: 有效 transform、含矩阵列表存在性与原子层叠上下文（版本 1.19）
有效 transform SHALL 严格由原始 `Style.transform.is_some()` 判定并覆盖旧单函数、单矩阵、`Transform::List` 及含矩阵列表，包括 `translate(0, 0) rotate(0deg)`、`matrix(1, 0, 0, 1, 0, 0)`、`matrix(0, 0, 0, 0, 0, 0)` 与含单位/零矩阵的混合列表，不得由 `LayoutNode` 旧字段、矩阵分量、行列式或最终仿射反推。`Style.transform_origin` 单独声明 SHALL NOT 构成有效 transform。根节点、整数 `z-index` 或有效 transform 节点 SHALL 建立层叠上下文；仅由有效 transform 触发的 `ZIndex::Auto` 节点 SHALL 作为原子正常流上下文且后代不逃逸，显式单位/零矩阵及单位列表仍保持上下文身份。最终显示顺序与命中顺序 SHALL 共享同一 `stacking_order`。

#### Scenario: 仅原点、显式单位矩阵、零矩阵与显式单位列表可区分

- **WHEN** 四个 `z-index: auto` 非根节点分别只声明 `transform-origin`、声明 `matrix(1, 0, 0, 1, 0, 0)`、声明 `matrix(0, 0, 0, 0, 0, 0)` 与声明 `translate(0, 0) matrix(1, 0, 0, 1, 0, 0)` 列表
- **THEN** 仅原点节点的 `Style.transform` 与 `transform_list` 为 `None`，不建立层叠上下文或包含块候选；其余节点均为 `Some`、保留全部显式函数并建立原子上下文和包含块候选，单位矩阵自身矩阵等于单位矩阵

#### Scenario: 含矩阵列表原子上下文不逃逸

- **WHEN** 一个含矩阵的有序列表有效 transform 节点包含正负 `z-index` 后代并与外部重叠兄弟相交，同时覆盖顺序相关、显式单位与奇异矩阵列表
- **THEN** 节点作为原子组参与父级排序，内部后代不逃逸，单位或奇异矩阵不改变原子身份；显示与命中在各自精确几何上遵循同一最终层叠顺序

### Requirement: 未缩放包含块、条件固定与矩阵精确视觉隔离（版本 1.19）
绝对定位包含块 SHALL 取最近满足 `Position != Static` 或原始 `Style.transform.is_some()` 祖先的未缩放 `content_box`；固定定位优先取最近有效 transform 祖先（含单矩阵、含矩阵列表与显式单位/零矩阵）的未缩放 `content_box`，否则回退目标视口。`transform_origin` 不作候选，节点自身 transform 不作自身包含块。包含块、inset、百分比尺寸、自动尺寸、margin、正常流、flex、尺寸、节点身份、滚动范围/偏移、粘性求解与相对偏移 MUST NOT 读取祖先或自身矩阵分量、列表顺序、原点、`transform_list` 或最终仿射。固定子树仅在不存在有效 transform 祖先时重置祖先滚动、相对/粘性位移、继承仿射与裁剪；存在候选时消费祖先单一最终仿射和精确凸裁剪，嵌套固定按最近候选重复判定。

#### Scenario: 含矩阵列表祖先提供未缩放包含块且不写回求解

- **WHEN** 一个声明 `translate(10px, 0px) matrix(1, 0.5, -0.25, 1, 12, -4) rotate(30deg)`、原点与有效列表的祖先未缩放 `content_box` 为 `(20, 30, 120, 80)`，内部绝对与固定节点按 inset/百分比求解
- **THEN** 两个节点先按未缩放 `(20, 30, 120, 80)` 求包含块和尺寸，正常流/flex/滚动/粘性/相对偏移字段逐项不变，再在最终视觉阶段消费完整含矩阵列表的精确仿射、凸裁剪与原子层叠结果

#### Scenario: 无有效 transform 祖先固定节点隔离

- **WHEN** 固定路径上只有滚动、相对/粘性位移、`overflow: clip`/`overflow-clip-margin`、变换原点或其他非 transform 祖先，另有路径含单矩阵、零矩阵、显式单位列表或混合矩阵列表祖先
- **THEN** 仅无有效 transform 祖先时固定节点以目标视口求解与裁剪并重置祖先滚动、位移、继承仿射和裁剪；存在有效矩阵候选时使用最近候选未缩放包含块并在最终视觉阶段消费矩阵仿射与裁剪；内部普通后代仍受固定节点自身 overflow 约束

### Requirement: 含矩阵有序列表精确几何、裁剪与查询统一真值（版本 1.19）
有效矩阵 transform、含矩阵列表与包含块/层叠扩展 MUST NOT 写回未缩放正常流、尺寸、flex、margin/padding、树关系、`source_path`、滚动或粘性输入。布局 SHALL 输出精确 `Affine2D`、保序 `transform_list`、`ConvexPolygon` 与保守 AABB；矩阵按普通列表项参与 `F1 ∘ ... ∘ Fn`，完整变换仅应用一次 `transform-origin`，最右函数先作用。显示列表 SHALL 从局部几何与单一最终仿射生成；命中、显示与交互 SHALL 只消费最终多边形、AABB、`visible` 与 `stacking_order`，按“精确裁剪 → 逆仿射 → 本地边框盒”判定，奇异或组合后不可逆时不可见、无显示命令且不可命中。

#### Scenario: 矩阵包含块后布局输入与视觉输出分层

- **WHEN** 仅给祖先添加、移除、重排或替换矩阵函数、切换单位/奇异矩阵或改变 `transform_origin`，保持尺寸、定位、溢出、flex、滚动与粘性字段不变
- **THEN** 布局尺寸、树关系、来源路径、包含块、滚动与粘性输入逐项不变，只有最终仿射、精确多边形、裁剪、显示和命中变化；矩阵与平移的不同顺序得到各自精确矩阵组合，奇异矩阵 `visible = false`

#### Scenario: 精确矩阵裁剪与 AABB 角外区域

- **WHEN** 含矩阵或顺序相关矩阵列表的祖先使用精确凸裁剪，后代边框位于变形 AABB 内但精确裁剪多边形外
- **THEN** `clip_rect` 仅作保守 scissor，显示与命中按 `clip_polygon` 拒绝该区域，AABB 角外区域不错误可见或可命中

### Requirement: 版本 1.19 数值安全、迁移与文档证据（版本 1.19）
矩阵有效 transform、上下文、包含块与仿射传播 SHALL 有限、确定、无 panic；`TransformList::new` 拒绝空与超过 8 项，并按既有矩阵规则归一（有限分量钳制、`a`/`d` 非有限归 `1.0`、其余非有限归 `0.0`、负零归正零）。仿射、逆、凸交与 AABB MUST 使用 `f64` 中间精度，公开宽高非负。实现 SHALL 保留 1.18 的 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部几何/断言兼容与基线，确保 CPU/GPU 同一精确显示契约，完成 ECC Rust/安全审查并更新 1.19 文档与真实证据，保持 `matrix3d`、三维/透视、矩阵单位/百分比/`calc()` 参数、`clip-path`、动画与完整 CSS transform 等非目标不扩张。

#### Scenario: 极端矩阵包含块、组合奇异与重复布局确定

- **WHEN** 对含空/超限列表构造、含 `NaN`/无穷/极端矩阵分量的有效 transform、零行列式、负行列式、混合矩阵候选包含块、嵌套固定与零视口的视图连续布局两次
- **THEN** 非法容量构造返回错误；合法场景两次上下文、包含块、列表元数据、局部/最终几何、裁剪、可见、层叠、显示与命中原语逐项一致且公开值有限、无 panic，矩阵自身或组合后奇异节点不可见且无命令/命中

#### Scenario: 双后端与 1.19 文档边界一致

- **WHEN** CPU 与 GPU 渲染含矩阵有效 transform 包含块、条件固定、精确凸裁剪和局部圆角的同一显示列表，并核对文档
- **THEN** 两后端在既有容差内一致，1.18 无变换/旧函数/列表基线不回归；文档准确记录 1.19 矩阵包含块/层叠边界、分量与顺序规则、`Clip` 与断言兼容、真实验证证据及剩余非目标
