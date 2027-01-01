# layout-tree-foundation Specification

## REMOVED Requirements

### Requirement: 布局与显示分层输出精确局域/最终几何（版本 1.16）
**Reason**: 分层布局/显示契约需覆盖第四种 `Skew` 变换、精确平行四边形几何与奇异节点不可见/跳过显示。
**Migration**: 改用下方“布局与显示分层输出精确局域/最终几何（版本 1.17）”。

### Requirement: 布局树公开局部、仿射与精确多边形真值（版本 1.16）
**Reason**: `LayoutNode` 新增 `skew_x_degrees`/`skew_y_degrees` 自身元数据，公开真值集合随之扩展。
**Migration**: 改用下方“布局树公开局部、仿射与精确多边形真值（版本 1.17）”。

### Requirement: 未缩放盒模型、精确最终多边形与隔离边界（版本 1.16）
**Reason**: 未缩放基准与布局隔离需明确包含 skew，且最终多边形需覆盖 skew 平行四边形和奇异退化。
**Migration**: 改用下方“未缩放盒模型、精确最终多边形与隔离边界（版本 1.17）”。

### Requirement: 精确裁剪、可见性、层叠与逆仿射命中（版本 1.16）
**Reason**: 精确凸裁剪、可见性、层叠与命中需覆盖双轴奇异 skew 不可逆及倾斜 AABB 角外点。
**Migration**: 改用下方“精确裁剪、可见性、层叠与逆仿射命中（版本 1.17）”。

### Requirement: 公开几何类型与安全确定性查询（版本 1.16）
**Reason**: 公开 `Affine2D` 查询新增 `skew_degrees` 构造及有限钳制、周期角、奇异双轴与极端映射规则。
**Migration**: 改用下方“公开几何类型与安全确定性查询（版本 1.17）”。

### Requirement: 版本 1.16 兼容迁移、双后端与文档证据（版本 1.16）
**Reason**: 1.17 需保留 1.16 的 `Clip`/局部 SDF/GPU 布局并记录 skew 双后端回归、文档与剩余非目标。
**Migration**: 改用下方“版本 1.17 兼容迁移、双后端与文档证据（版本 1.17）”。

## ADDED Requirements

### Requirement: 布局与显示分层输出精确局域/最终几何（版本 1.17）
`compute_layout`、`compute_layout_with_scroll_offsets` 与 `LayoutTree::display_list` SHALL 保持分层契约和既有签名。布局阶段 SHALL 从原始 `Style.transform.is_some()` 判定有效 transform，独立解析本地 `transform_origin`，统一求解未缩放布局、单函数受限仿射（Translate/Scale/Rotate/Skew）、精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible` 与 `stacking_order`。显示阶段 MUST NOT 重新解析样式、几何、包含块、仿射链、裁剪或层叠，只消费最终节点字段与局部几何，跳过 `visible = false` 或 `local_to_final.inverse().is_none()` 的节点，并由 CPU/GPU 及无窗口交互消费同一 `DisplayList`。

#### Scenario: 布局输出直接驱动显示与命中

- **WHEN** 对含 Translate/Scale/Rotate/Skew、显式原点、五类定位、混合轴溢出、滚动、粘性、裁剪边距与条件固定的视图布局后调用显示与命中
- **THEN** 显示命令只消费 `local_border_box`、`local_content_box`、`local_to_final`、精确 `Clip`、`visible` 与 `stacking_order`，不重新读取样式或重算几何/祖先链，奇异 skew 节点不产生显示命令

#### Scenario: 兼容入口一致

- **WHEN** 分别调用 `build_display_list`、`compute_layout(...).display_list()` 与空偏移显式滚动布局再生成显示列表，包含普通与奇异 skew 节点
- **THEN** 三者的目标、清屏颜色、命令数量、顺序、局部几何、仿射、颜色与精确裁剪字段完全一致，奇异命令均被跳过

### Requirement: 布局树公开局部、仿射与精确多边形真值（版本 1.17）
系统 SHALL 提供公开 `LayoutTree`、`LayoutNode` 与稳定 `LayoutNodeId`。每个节点 SHALL 保留树关系、来源路径与既有布局字段，并公开 `translate`、`scale`、`rotate`、`skew_x_degrees`、`skew_y_degrees`、已解析 `transform_origin`、`local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon` 与 `clip_polygon`。`border_box`、`content_box`、`clip_rect` SHALL 为对应精确多边形的保守最终 AABB；自身元数据缺省为 `(0, 0)`、`(1, 1)`、`0.0`，其中 `skew_x_degrees`/`skew_y_degrees` 仅记录节点自身有限规范角，否则为 `0.0`。布局与仿射不得改变节点身份、父子关系、`children` 顺序或 `source_path`。

#### Scenario: 公开局部与最终几何字段自洽

- **WHEN** 对无变换、平移、缩放、旋转、skew、负缩放、非均匀缩放与奇异双轴 skew 节点完成布局，并比较局部几何、仿射与最终多边形
- **THEN** `local_border_box` 宽高等于未缩放布局边框尺寸，`local_content_box` 由本地 padding 派生，非奇异节点 `local_to_final` 映射局部四角精确等于 `border_polygon` 顶点（skew 形成平行四边形），三个 AABB 为对应多边形的保守边界；奇异节点公开几何有限且安全退化

#### Scenario: 树身份与自身元数据稳定

- **WHEN** 对含嵌套 translate/scale/rotate/skew、五类定位、滚动与混合轴溢出的视图连续布局两次
- **THEN** 两次节点数量、ID、父子关系、来源路径、子序列与全部公开元数据逐项一致，自身 transform 分量与 skew 角度不包含祖先累计

### Requirement: 未缩放盒模型、精确最终多边形与隔离边界（版本 1.17）
既有像素盒模型、flex、自动尺寸、`box-sizing`、`min/max`、gap 与百分比求解 SHALL 保持未缩放语义；`Sticky` 与 `Static` 等价参与正常流，`Absolute`/`Fixed` 不贡献父级流尺寸。正常流、滚动范围/偏移、粘性求解、相对偏移与绝对/固定包含块 MUST 使用未缩放基准，父级仿射（含 skew）不得写回这些输入。最终 `border_polygon` SHALL 是局部边框盒经 `local_to_final` 映射的精确凸多边形，`content_polygon` 对应本地内容盒；旋转、skew、非均匀缩放、负缩放与零缩放不得被替换为 AABB 归一化近似。固定节点无有效 transform 祖先时 SHALL 重置祖先滚动、位移、仿射与裁剪到目标视口；`skew(0deg)`/`skew(0deg, 0deg)` 仍作为有效 transform 候选。

#### Scenario: 变换（含 skew）不写回布局与未缩放包含块

- **WHEN** 对同一视图分别应用 Translate、Scale、Rotate、Skew、负缩放、零缩放与非均匀缩放，并包含 Absolute/Fixed/Sticky 后代和滚动
- **THEN** 正常流、父尺寸、flex、margin/padding、滚动范围/偏移、粘性输入、绝对/固定包含块逐项不变，只有最终仿射、多边形、裁剪与层叠结果变化

#### Scenario: 固定边界、零缩放与奇异 skew 精确多边形

- **WHEN** 固定节点位于含 skew/矩阵仿射与滚动/裁剪祖先内，且另有节点声明零缩放轴或 `skew(45deg, 45deg)`/`skew(30deg, 60deg)`
- **THEN** 无有效 transform 祖先的固定节点隔离祖先仿射与裁剪；零缩放与奇异 skew 节点 `local_to_final` 奇异、`visible = false`，非奇异多边形退化为零面积时同样不可见且公开结果有限

### Requirement: 精确裁剪、可见性、层叠与逆仿射命中（版本 1.17）
系统 SHALL 在布局树中统一表达每个节点的精确继承 `clip_polygon`、保守 `clip_rect`、`visible`、`border_polygon`、`content_polygon` 与最终 `stacking_order`。`clip_polygon` 为视口与有效祖先裁剪的精确凸交集；`overflow-clip-margin` 先在本地 Clip 轴扩展再随节点/祖先仿射变换。`visible` SHALL 要求本地绝对面积为正、仿射非奇异（含 skew 相对奇异阈值）、`border_polygon` 与裁剪交集正面积；不得以旋转或倾斜 AABB 相交代替。`hit_test` SHALL 按最终 `stacking_order` 逆序检查可见节点，严格执行“精确 `clip_polygon` → `local_to_final.inverse()` → 本地 `local_border_box`”，不可逆/奇异矩阵、点映射溢出降级、零宽高或零缩放轴不可命中。

#### Scenario: 旋转/倾斜 AABB 角外误命中回归

- **WHEN** 对旋转、单轴/双轴 skew 与非均匀缩放节点查询倾斜 AABB 角外点、精确裁剪内但局部边框外点以及精确多边形内点
- **THEN** 仅精确裁剪内且反仿射后位于本地边框盒内的点可命中，最上层可见节点按 `stacking_order` 返回，AABB 角外区域不误命中

#### Scenario: 嵌套 skew/旋转裁剪与正面积可见

- **WHEN** 多层旋转、skew 或非均匀缩放祖先设置 `overflow: clip` 与边距并裁剪部分越界后代，且节点包含奇异双轴 skew
- **THEN** 非奇异后代 `clip_polygon` 为逐层凸交集，`clip_rect` 是保守 AABB；仅精确交集正面积时 `visible = true`，奇异 skew、无正面积或不可映射节点 `visible = false`、无显示命令且不命中

### Requirement: 公开几何类型与安全确定性查询（版本 1.17）
`rgui_graphics_core` SHALL 公开 `Affine2D`（2×3、`IDENTITY`、平移/缩放/旋转/`skew_degrees`、映射、`after`、`inverse`）与 `ConvexPolygon`（规范顶点、`bounds`、`contains`、`transformed`、精确凸求交）。`skew_degrees(x,y)` MUST 生成 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0` 的 CSS 切变：非有限角按零，有限角用 `[0,180)` 等价角计算正切，精确 `0/45/135deg` 返回 `0/1/-1`，精确 `90deg` 正向钳制到 `MAX_AFFINE_COMPONENT`，结果有限且负零归零。计算使用 `f64` 中间精度并检查有限性与相对奇异阈值；奇异、非有限或逆结果非有限时 `inverse` 为 `None`。非有限程序化值按类型归一并钳制；极端映射、退化多边形、零视口与重复布局 MUST NOT 产生 `NaN`/无穷/panic。

#### Scenario: 仿射、skew 与凸多边形基础查询

- **WHEN** 构造平移、缩放、旋转、单轴/双轴 skew 并计算 `outer.after(inner)`、点映射、逆矩阵、多边形 `bounds`/`contains`/`transformed` 与凸求交
- **THEN** 组合顺序先 `inner` 后 `outer`，skew 矩阵字段符合 CSS 切变公式，逆矩阵可回映原点，凸多边形保持规范绕序与保守 AABB，奇异或非有限矩阵逆变换返回 `None`

#### Scenario: 极端输入可重复且无 panic

- **WHEN** 对零缩放、奇异/极端 skew、非有限/极端 transform、极端原点、零视口和多层旋转/倾斜裁剪连续布局并查询两次
- **THEN** 所有公开仿射、多边形、AABB、裁剪、可见与命中结果有限、负零归零且逐项一致，无 panic

### Requirement: 版本 1.17 兼容迁移、双后端与文档证据（版本 1.17）
`Clip` SHALL 保持 1.16 的 `{ rect, polygon }`、`Debug + Clone + PartialEq`（仅 `Clone`）、`Clip::new(rect)` 与 `Clip::from_polygon`，调用点继续 `.clone()`。矩形显示命令保持 `affine`，命令不假设矩形等于最终 `border_box`，圆角与描边在局部空间随仿射（含 skew）变形；旧无 transform、单位仿射与 `Clip::new(rect)` 基线不回归。CPU/GPU 共享逆仿射局部 SDF、精确凸半平面与保守 scissor，保持 1.16 扩展的 `UNIFORM_SIZE` 与只读 storage buffer，不新增后端特定 skew 分支或布局字段。实现 SHALL 覆盖 skew 编译期/矩阵/布局/奇异/精确裁剪/命中/双后端测试，完成 ECC 审查，更新 1.17 文档与真实命令证据，并保留 `skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path` 等全部剩余非目标。

#### Scenario: 旧无变换基线与 Clip 兼容

- **WHEN** 回归旧无 transform、单位仿射、`Clip::new(rect)`、`DisplayList::fill_rect`/`stroke_rect` 与显式 `affine` 场景
- **THEN** 旧签名与轴对齐裁剪继续可用，旧几何/显示/像素基线不回归，`Clip` 复制调用点经 `.clone()` 正常编译

#### Scenario: 双后端与 1.17 文档证据

- **WHEN** CPU 与 GPU 渲染含旋转、skew、非均匀缩放、精确凸裁剪、局部圆角/描边和奇异命令的同一 `DisplayList`，并核对文档
- **THEN** 两端在既有容差内一致且奇异命令跳过，文档准确记录 1.17 skew 几何真值、断言迁移、GPU uniform/storage 兼容、真实命令结果与剩余非目标
