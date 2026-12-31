# layout-tree-foundation Specification

## REMOVED Requirements

### Requirement: 布局计算与显示列表生成保持分层并消费缩放后最终几何（版本 1.15）
**Reason**: 布局输出升级为局部未缩放几何、局部到最终仿射、精确凸多边形与保守 AABB；显示阶段消费新真值。
**Migration**: 改用下方“布局与显示分层输出精确局域/最终几何（版本 1.16）”。

### Requirement: 布局树提供完整缩放几何、Translate/Scale/原点元数据与稳定标识（版本 1.15）
**Reason**: `LayoutNode` 新增 `rotate`、局部几何、仿射与多边形字段，并更新 `border_box`/`content_box`/`clip_rect` 为保守 AABB。
**Migration**: 改用下方“布局树公开局部、仿射与精确多边形真值（版本 1.16）”。

### Requirement: 当前像素盒模型输出未缩放含块与缩放后最终边框盒/内容盒（版本 1.15）
**Reason**: 正常流与包含块仍使用未缩放盒模型，但最终盒改为精确仿射多边形的保守 AABB，不能继续假设旋转矩形仍是轴对齐矩形。
**Migration**: 改用下方“未缩放盒模型、精确最终多边形与隔离边界（版本 1.16）”。

### Requirement: 缩放后有效裁剪、可见性与原子层叠顺序由布局树统一表达（版本 1.15）
**Reason**: 有效裁剪升级为精确凸交集，正面积可见性与 `stacking_order` 统一暴露，AABB 仅作保守优化。
**Migration**: 改用下方“精确裁剪、可见性、层叠与逆仿射命中（版本 1.16）”。

### Requirement: 基础几何类型在缩放归一化后提供一致安全的包含与相交查询（版本 1.15）
**Reason**: 新增公开 `Affine2D` 与 `ConvexPolygon`，基础查询需覆盖精确点映射、逆变换、边界、包含与凸求交。
**Migration**: 改用下方“公开几何类型与安全确定性查询（版本 1.16）”。

### Requirement: 命中测试按缩放后最终几何与层叠顺序返回最上层可见节点（版本 1.15）
**Reason**: 命中改为先精确 `clip_polygon`、再逆仿射到局部 `border_box`，不可逆矩阵与零缩放轴不可命中。
**Migration**: 改用下方“精确裁剪、可见性、层叠与逆仿射命中（版本 1.16）”。

### Requirement: 非法或极端 Translate/Scale/原点不会污染布局树、上下文或查询结果（版本 1.15）
**Reason**: 数值安全扩展至旋转角度、仿射组合/逆变换、凸求交和多边形 AABB，并需全程有限、确定、无 panic。
**Migration**: 改用下方“公开几何类型与安全确定性查询（版本 1.16）”。

### Requirement: 布局、命中与 Translate/Scale/原点上下文保持现有渲染和架构兼容（版本 1.15）
**Reason**: 显示契约新增 `Affine2D`、精确 `Clip` 和局部 SDF；`Clip` 从 `Copy` 迁移为 `Clone`，需保留旧无变换基线。
**Migration**: 改用下方“版本 1.16 兼容迁移、双后端与文档证据（版本 1.16）”。

### Requirement: 布局真值与版本 1.15 限制具备可执行文档和验证证据
**Reason**: 真值升级为 1.16 精确仿射与凸裁剪，文档与验证证据须同步更新并记录旧断言迁移。
**Migration**: 改用下方“版本 1.16 兼容迁移、双后端与文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: 布局与显示分层输出精确局域/最终几何（版本 1.16）
`compute_layout`、`compute_layout_with_scroll_offsets` 与 `LayoutTree::display_list` SHALL 保持分层契约和既有签名。布局阶段 SHALL 从原始 `Style.transform.is_some()` 判定有效 transform，独立解析本地 `transform_origin`，统一求解未缩放布局、单函数受限仿射、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible` 与 `stacking_order`。显示阶段 MUST NOT 重新解析样式、几何、包含块、仿射链、裁剪或层叠，只消费最终节点字段与局部几何，并由 CPU/GPU 消费同一 `DisplayList`。

#### Scenario: 布局输出直接驱动显示与命中

- **WHEN** 对含 Translate/Scale/Rotate、显式原点、五类定位、混合轴溢出、滚动、粘性、裁剪边距与条件固定的视图布局后调用显示与命中
- **THEN** 显示命令只消费 `local_border_box`、`local_content_box`、`local_to_final`、精确 `Clip`、`visible` 与 `stacking_order`，不重新读取样式或重算几何/祖先链

#### Scenario: 兼容入口一致

- **WHEN** 分别调用 `build_display_list`、`compute_layout(...).display_list()` 与空偏移显式滚动布局再生成显示列表
- **THEN** 三者的目标、清屏颜色、命令数量、顺序、局部几何、仿射、颜色与精确裁剪字段完全一致

### Requirement: 布局树公开局部、仿射与精确多边形真值（版本 1.16）
系统 SHALL 提供公开 `LayoutTree`、`LayoutNode` 与稳定 `LayoutNodeId`。每个节点 SHALL 保留树关系、来源路径与既有布局字段，并公开 `translate`、`scale`、`rotate`、已解析 `transform_origin`、`local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon` 与 `clip_polygon`。`border_box`、`content_box`、`clip_rect` SHALL 为对应精确多边形的保守最终 AABB；自身元数据缺省为 `(0, 0)`、`(1, 1)`、`0.0`。布局与仿射不得改变节点身份、父子关系、`children` 顺序或 `source_path`。

#### Scenario: 公开局部与最终几何字段自洽

- **WHEN** 对无变换、平移、缩放、旋转、负缩放与非均匀缩放节点完成布局，并比较局部几何、仿射与最终多边形
- **THEN** `local_border_box` 宽高等于未缩放布局边框尺寸，`local_content_box` 由本地 padding 派生，`local_to_final` 映射局部四角精确等于 `border_polygon` 顶点，三个 AABB 为对应多边形的保守边界

#### Scenario: 树身份与自身元数据稳定

- **WHEN** 对含嵌套变换、五类定位、滚动与混合轴溢出的视图连续布局两次
- **THEN** 两次节点数量、ID、父子关系、来源路径、子序列与全部公开元数据逐项一致，自身 transform 分量不含祖先累计

### Requirement: 未缩放盒模型、精确最终多边形与隔离边界（版本 1.16）
既有像素盒模型、flex、自动尺寸、`box-sizing`、`min/max`、gap 与百分比求解 SHALL 保持未缩放语义；`Sticky` 与 `Static` 等价参与正常流，`Absolute`/`Fixed` 不贡献父级流尺寸。正常流、滚动范围/偏移、粘性求解、相对偏移与绝对/固定包含块 MUST 使用未缩放基准，父级仿射不得写回这些输入。最终 `border_polygon` SHALL 是局部边框盒经 `local_to_final` 映射的精确凸多边形，`content_polygon` 对应本地内容盒；旋转、非均匀缩放、负缩放与零缩放不得被替换为 AABB 归一化近似。固定节点无有效 transform 祖先时 SHALL 重置祖先滚动、位移、仿射与裁剪到目标视口。

#### Scenario: 变换不写回布局与未缩放包含块

- **WHEN** 对同一视图分别应用 Translate、Scale、Rotate、负缩放、零缩放与非均匀缩放，并包含 Absolute/Fixed/Sticky 后代和滚动
- **THEN** 正常流、父尺寸、flex、margin/padding、滚动范围/偏移、粘性输入、绝对/固定包含块逐项不变，只有最终仿射、多边形、裁剪与层叠结果变化

#### Scenario: 固定边界和零缩放精确多边形

- **WHEN** 固定节点位于含矩阵仿射与滚动/裁剪祖先内，且另有节点声明零缩放轴
- **THEN** 无有效 transform 祖先的固定节点隔离祖先仿射与裁剪；零缩放节点 `border_polygon` 退化为零面积、`local_to_final` 奇异、`visible = false`

### Requirement: 精确裁剪、可见性、层叠与逆仿射命中（版本 1.16）
系统 SHALL 在布局树中统一表达每个节点的精确继承 `clip_polygon`、保守 `clip_rect`、`visible`、`border_polygon`、`content_polygon` 与最终 `stacking_order`。`clip_polygon` 为视口与有效祖先裁剪的精确凸交集；`overflow-clip-margin` 先在本地 Clip 轴扩展再随节点/祖先仿射变换。`visible` SHALL 要求本地绝对面积为正、仿射非奇异且边框与裁剪交集正面积；不得以旋转 AABB 相交代替。`hit_test` SHALL 按最终 `stacking_order` 逆序检查可见节点，严格执行“精确 `clip_polygon` → `local_to_final.inverse()` → 本地 `local_border_box`”，不可逆/奇异矩阵、零宽高或零缩放轴不可命中。

#### Scenario: 旋转 AABB 角外误命中回归

- **WHEN** 对旋转与非均匀缩放节点查询旋转 AABB 角外点、精确裁剪内但局部边框外点以及精确多边形内点
- **THEN** 仅精确裁剪内且反仿射后位于本地边框盒内的点可命中，最上层可见节点按 `stacking_order` 返回，AABB 角外区域不误命中

#### Scenario: 嵌套旋转裁剪与正面积可见

- **WHEN** 多层旋转/非均匀缩放祖先设置 `overflow: clip` 与边距并裁剪部分越界后代
- **THEN** 后代 `clip_polygon` 为逐层凸交集，`clip_rect` 是保守 AABB；仅精确交集正面积时 `visible = true`，无正面积时无显示命令且不命中

### Requirement: 公开几何类型与安全确定性查询（版本 1.16）
`rgui_graphics_core` SHALL 公开 `Affine2D`（`a, b, c, d, tx, ty` 为 `f32`，2×3 映射，`IDENTITY`、平移/缩放/旋转、点映射、`outer.after(inner)`、`inverse`）与 `ConvexPolygon`（规范逆时针顶点、`bounds`、`contains`、`transformed`、精确凸求交）。计算 SHALL 使用 `f64` 中间精度并检查有限性与相对奇异阈值，公开结果负零归零；非有限输入、奇异矩阵或逆结果非有限时 `inverse` 返回 `None`。非有限程序化 transform/原点按类型安全归一，有限极端值钳制；零视口、极端嵌套、退化多边形和重复布局 MUST NOT 产生 `NaN`/无穷/panic，相同输入逐项确定。

#### Scenario: 仿射与凸多边形基础查询

- **WHEN** 构造平移、缩放、旋转并计算 `outer.after(inner)`、点映射、逆矩阵、多边形 `bounds`/`contains`/`transformed` 与凸求交
- **THEN** 组合顺序先 `inner` 后 `outer`，逆矩阵可回映原点，凸多边形保持规范绕序与保守 AABB，奇异或非有限矩阵逆变换返回 `None`

#### Scenario: 极端输入可重复且无 panic

- **WHEN** 对零缩放、非有限/极端 transform、极端原点、零视口和多层旋转裁剪连续布局并查询两次
- **THEN** 所有公开仿射、多边形、AABB、裁剪、可见与命中结果有限、负零归零且逐项一致，无 panic

### Requirement: 版本 1.16 兼容迁移、双后端与文档证据（版本 1.16）
`Clip` SHALL 升级为 `{ rect, polygon }` 并从 `Copy` 迁移为仅 `Clone`，保留 `Debug + Clone + PartialEq`、`Clip::new(rect)` 与 `Clip::from_polygon`，调用点迁移为 `.clone()`。矩形显示命令新增 `affine`，命令不再假设矩形等于最终 `border_box`，圆角与描边在局部空间随仿射变形；旧无 transform、单位仿射与 `Clip::new(rect)` 基线不回归。CPU/GPU 共享逆仿射局部 SDF、精确凸半平面与保守 scissor，同步扩展 `UNIFORM_SIZE` 与 storage buffer。实现 SHALL 迁移旧断言、完成 ECC 审查并更新 1.16 文档与真实命令证据，保留全部剩余非目标。

#### Scenario: 旧无变换基线与 Clip 兼容

- **WHEN** 回归旧无 transform、单位仿射、`Clip::new(rect)`、`DisplayList::fill_rect`/`stroke_rect` 与显式 `affine` 场景
- **THEN** 旧签名与轴对齐裁剪继续可用，旧几何/显示/像素基线不回归，`Clip` 复制调用点经 `.clone()` 正常编译

#### Scenario: 双后端与 1.16 文档证据

- **WHEN** CPU 与 GPU 渲染含旋转、非均匀缩放、精确凸裁剪、局部圆角/描边和奇异命令的同一 `DisplayList`，并核对文档
- **THEN** 两端在既有容差内一致且奇异命令跳过，文档准确记录 1.16 几何真值、断言迁移、GPU uniform/storage 变更、真实命令结果与剩余非目标
