# layout-transform-containment Specification

## REMOVED Requirements

### Requirement: 有效 transform 判定与原子层叠上下文（版本 1.16）
**Reason**: 有效 transform 的公开变体集合与显式零存在性需覆盖 `Transform::Skew`、`skew(0deg)` 与 `skew(0deg, 0deg)`。
**Migration**: 改用下方“有效 transform 判定与原子层叠上下文（版本 1.17）”。

### Requirement: 未缩放包含块、条件固定与精确视觉隔离（版本 1.16）
**Reason**: 绝对/固定包含块候选与固定边界条件需明确覆盖 skew（含零角度），同时保持求解不读取仿射。
**Migration**: 改用下方“未缩放包含块、条件固定与精确视觉隔离（版本 1.17）”。

### Requirement: 精确几何、裁剪与查询统一真值（版本 1.16）
**Reason**: 统一最终几何真值需覆盖 skew 平行四边形、奇异不可见/不可命中与精确凸裁剪，不得退回 AABB。
**Migration**: 改用下方“精确几何、裁剪与查询统一真值（版本 1.17）”。

### Requirement: 版本 1.16 数值安全、迁移与文档证据（版本 1.16）
**Reason**: 1.17 增加 skew 安全归一、奇异隔离与文档证据，并把二维 `skew` 从剩余非目标移除。
**Migration**: 改用下方“版本 1.17 数值安全、迁移与文档证据（版本 1.17）”。

## ADDED Requirements

### Requirement: 有效 transform 判定与原子层叠上下文（版本 1.17）
有效 transform SHALL 严格由原始 `Style.transform.is_some()` 判定并覆盖 `Translate`、`Scale`、`Rotate` 与 `Skew`（含 `skew(0deg)`、`skew(0deg, 0deg)` 等显式零平移、零缩放、零角度、负缩放、负角度、非均匀缩放与双轴 skew），不得由 `LayoutNode` 字段反推。`Style.transform_origin` 单独声明 SHALL NOT 构成有效 transform。根节点、整数 `z-index` 或有效 transform 节点 SHALL 建立层叠上下文；仅由有效 transform 触发的 `ZIndex::Auto` 节点 SHALL 作为原子正常流上下文，其后代不逃逸，且零缩放、零角度旋转与零角度 skew 节点仍保持上下文身份。最终显示顺序与命中顺序 SHALL 共享同一 `stacking_order`。

#### Scenario: rotate(0deg)、skew(0deg) 与仅原点声明可区分

- **WHEN** 三个 `z-index: auto` 非根节点分别声明 `rotate(0deg)`、`skew(0deg)` 或 `skew(0deg, 0deg)` 与只声明 `transform-origin`
- **THEN** 前两者组合均建立层叠上下文并保持原子化，零角度 skew 的最终自身矩阵为单位；仅原点节点建立上下文为假且不成为绝对/固定候选；有效节点的显示与命中排序反映最终 `stacking_order`

#### Scenario: 非均匀缩放、旋转与 skew 原子上下文不逃逸

- **WHEN** 有效 transform（含 skew）节点包含正负 `z-index` 后代并与外部重叠兄弟相交
- **THEN** 节点作为原子组参与父级排序，内部后代不逃逸，零角度或极端变形不改变原子身份；显示与命中在精确仿射形状上遵循同一最终层叠顺序

### Requirement: 未缩放包含块、条件固定与精确视觉隔离（版本 1.17）
绝对定位包含块 SHALL 取最近满足 `Position != Static` 或原始 `Style.transform.is_some()` 祖先的未缩放 `content_box`；固定定位优先取最近有效 transform 祖先的未缩放 `content_box`，否则回退目标视口。`Translate`、`Scale`、`Rotate` 与 `Skew`（含零值）同等作为候选，`transform_origin` 不作候选，节点自身 transform 不作自身包含块。包含块、inset、百分比尺寸、自动尺寸、margin、正常流、flex、尺寸、节点身份、滚动范围/偏移、粘性求解输入 MUST NOT 读取祖先或自身最终仿射，包括 skew 切变；`LayoutNode.skew_x_degrees`/`skew_y_degrees` 不得写回这些求解输入。固定子树仅在不存在有效 transform 祖先时重置祖先滚动、相对/粘性位移、继承仿射与裁剪；存在候选时消费祖先精确最终仿射和凸裁剪，嵌套固定按最近候选重复判定。

#### Scenario: skew 祖先提供未缩放包含块且不写回求解

- **WHEN** 一个 `skew(20deg, -10deg)` 且含旋转/非均匀缩放的祖先未缩放 `content_box` 为 `(20, 30, 120, 80)`，内部绝对与固定节点按 inset/百分比求解
- **THEN** 两个节点先按未缩放 `(20, 30, 120, 80)` 求包含块和尺寸，正常流/flex/滚动/粘性字段逐项不变，再在最终视觉阶段消费祖先精确仿射、凸裁剪与原子层叠结果

#### Scenario: 无有效 transform 祖先固定节点隔离

- **WHEN** 固定路径上只有滚动、相对/粘性位移、`overflow: clip`/`overflow-clip-margin`、变换原点或其他非 transform 祖先；另有路径含 `skew(0deg)` 或 skew 祖先
- **THEN** 仅无有效 transform 祖先时固定节点以目标视口求解与裁剪，重置祖先滚动、位移、继承仿射和裁剪；存在有效 skew 候选时使用最近候选未缩放包含块并在最终视觉阶段消费 skew 仿射与裁剪；其内部普通后代仍受固定节点自身 overflow 约束

### Requirement: 精确几何、裁剪与查询统一真值（版本 1.17）
有效 transform 与包含块/层叠扩展 MUST NOT 写回未缩放正常流、尺寸、flex、margin、padding、`order`、树关系、`source_path`、滚动范围/偏移或粘性输入。布局阶段 SHALL 输出精确 `Affine2D`、`ConvexPolygon` 与保守 AABB；显示列表 SHALL 从局部几何和仿射生成，不再假设命令矩形等于最终 `border_box`，圆角与描边宽度在局部空间随仿射（含 skew）变形。命中、显示、滚轮目标和事件重放 SHALL 只消费最终 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible` 与 `stacking_order`，不得重新解析样式、包含块、仿射链或裁剪；命中严格按“精确裁剪 → 逆仿射 → 局部边框盒”，奇异或近奇异 skew 矩阵不可逆时节点不可见、无显示命令且不可命中。

#### Scenario: skew 包含块后布局输入与视觉输出分层

- **WHEN** 仅给祖先添加或移除 `skew`、`rotate`、非均匀 `scale` 或改变 `transform_origin`，保持尺寸、定位、溢出、flex、滚动与粘性字段不变
- **THEN** 布局尺寸、树关系、来源路径、包含块、滚动与粘性输入逐项不变，只有最终仿射、多边形、裁剪、显示和命中变化；双轴奇异 skew 节点 `visible = false`

#### Scenario: 精确裁剪与 AABB 角外区域

- **WHEN** 有效 skew 或旋转祖先使用精确凸裁剪，后代边框位于倾斜/旋转 AABB 内但精确裁剪多边形外
- **THEN** `clip_rect` 仅作保守 scissor，显示与命中按 `clip_polygon` 拒绝该区域，AABB 角外区域不错误可见或可命中

### Requirement: 版本 1.17 数值安全、迁移与文档证据（版本 1.17）
有效 transform 包含块、上下文与仿射传播 SHALL 有限、确定、无 panic；程序化非有限值按既有安全归一规则处理（含 skew 角度归 `0.0`、极端有限角钳制），仿射、逆变换、凸求交与 AABB 使用 `f64` 中间精度并保持公开结果有限、负零归零、宽高非负。实现 SHALL 保留 1.16 的 `Clip` 仅 `Clone` 与 `Clip::new(rect)` 兼容、`LayoutNode` 局部几何/仿射/多边形字段、显示/圆角/描边断言迁移与无变换基线；重复布局逐项一致，CPU/GPU 使用同一显示契约和精确半平面，在既有容差内一致。实现 SHALL 完成 ECC Rust/安全审查并更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 `1.17`，记录真实命令结果与全部剩余非目标（`skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局、新依赖、`unsafe`、JIT、tracing GC）。

#### Scenario: 极端包含块、奇异 skew 与重复布局确定

- **WHEN** 对含非有限/极端 transform、零/负缩放、极端原点、旋转或 skew 候选包含块、嵌套固定与零视口的视图连续布局两次
- **THEN** 两次上下文、包含块、局部/最终几何、裁剪、可见、层叠、显示与命中原语逐项一致且全部公开值有限、无 panic，奇异 skew 节点不可见且无命令/命中

#### Scenario: 双后端与 1.17 文档边界一致

- **WHEN** CPU 与 GPU 渲染含有效 transform（含 skew）包含块、条件固定、精确凸裁剪和局部圆角的同一显示列表，并核对文档
- **THEN** 两后端在既有容差内一致，旧无 transform 基线不回归；文档准确记录 1.17 包含块/层叠边界、`Clip` 与断言兼容、skew 限制、真实验证证据及剩余非目标
