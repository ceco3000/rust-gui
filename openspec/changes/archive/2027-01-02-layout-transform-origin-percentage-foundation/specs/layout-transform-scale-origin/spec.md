# layout-transform-scale-origin Specification

## REMOVED Requirements

### Requirement: 受限缩放、单轴函数、matrix 与单一原点公开模型（版本 1.21）
**Reason**: `1.23` 将 `Style.transform_origin` 从像素 `Point` 迁移为 `TransformOrigin { x: Length, y: Length }` 并支持百分比，需更新公开原点模型与解析描述。
**Migration**: 改用下方“受限缩放、单轴函数、matrix 与百分比原点公开模型（版本 1.23）”。

### Requirement: scaleX/scaleY、matrix、旧函数与原点的精确仿射传播和隔离（版本 1.21）
**Reason**: 百分比/像素原点均可解析为单一本地像素 `Point` 参与既有仿射公式，需明确最终 `border_box` 解析、显式零与单 Translate 直接路径。
**Migration**: 改用下方“scaleX/scaleY、matrix、旧函数与百分比原点的精确仿射传播和隔离（版本 1.23）”。

### Requirement: scaleX/scaleY 与矩阵精确凸裁剪、可见性、显示命中与交互（版本 1.21）
**Reason**: 百分比原点与越界/负原点解析后的最终仿射须纳入既有精确几何、命中与双后端不变量。
**Migration**: 改用下方“scaleX/scaleY 等变换与百分比原点精确凸裁剪、可见性、显示命中与交互（版本 1.23）”。

### Requirement: 版本 1.21 兼容、数值安全、夹具复查与验证边界（版本 1.21）
**Reason**: `1.23` 新增原点两轴 signed 归一、`f64` 比例解析、公开模型源码迁移与原点夹具迁移。
**Migration**: 改用下方“版本 1.23 兼容、数值安全、夹具复查与验证边界（版本 1.23）”。

## ADDED Requirements

### Requirement: 受限缩放、单轴函数、matrix 与百分比原点公开模型（版本 1.23）
`rgui_lang` SHALL 重导出既有变换、`Length`、`Point`、`TransformOrigin` 与 `Affine2D`，且不得为轴函数新增公开变体。`TransformOrigin` MUST 公开 `x: Length`、`y: Length`；`Style.transform_origin` MUST 为 `Option<TransformOrigin>` 并独立级联，单独声明不构成有效 transform。缺省原点取未缩放边框盒中心，显式值在最终本地 `border_box` 确定后解析为 `LayoutNode.transform_origin: Point`，其余列表、几何元数据及单次原点约定保持不变。

#### Scenario: 缺省、像素、百分比与混合原点的单轴缩放、矩阵和混合列表

- **WHEN** 尺寸为 `(100, 60)` 且带不同 border/padding 的节点分别声明缺省、`10px 20px`、`10% 20px`、`0% 50%`、`100% 100%`、负/越界原点及 `scaleX(2)`、`scaleY(-0.5)`、`scale(2, -0.5)`、`scale(2)`、`matrix(1, 2, 3, 4, 5, 6)`、`translateX(10px) scaleY(2) rotate(30deg)` 并查询公开几何字段
- **THEN** 缺省原点解析为最终本地边框盒中心 `(50, 30)`，像素/百分比原点按自身 `border_box` 对应轴解析并保持有限，`TransformOrigin` 保留 `Px`/`Percent` 身份；`scaleX(2)` 为 `(2, 1)`、`scaleY(-0.5)` 为 `(1, -0.5)`、`scale(2)` 仍为 `(2, 2)`；`transform_list` 保留全部函数及顺序，`local_to_final` 先按列表顺序再应用一次原点并精确映射四角，`border_polygon` 保留矩阵/反射/倾斜/组合后的精确凸形状，`border_box` 仅为保守 AABB

#### Scenario: 仅原点声明与显式零/单位轴函数可区分

- **WHEN** 非根节点分别只声明 `transform-origin: 10% 20px`、`0% 0%` 或 `100% 100%`，以及声明 `scale(1)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、`matrix(1, 0, 0, 1, 0, 0)`、`translateX(0%) scaleY(0)` 列表
- **THEN** 仅原点节点 `Style.transform_origin = Some(TransformOrigin)`、`Style.transform` 与 `transform_list` 均为 `None`，不建立层叠上下文或包含块候选；其余列表 `Style.transform` 与 `transform_list` 为 `Some`，显式百分比/像素零原点保持 `Some`，单位缩放自身仿射为单位矩阵，零轴缩放保持显式奇异身份

### Requirement: scaleX/scaleY、matrix、旧函数与百分比原点的精确仿射传播和隔离（版本 1.23）
正常流、定位、滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；单函数与列表以 `M_own = T(origin) ∘ M ∘ T(-origin)` 计算最终视觉仿射，单个 `Translate` 保留不受原点影响的直接路径，列表与后代 SHALL 保持 `F1 ∘ ... ∘ Fn` 和 `parent ∘ own`。百分比平移与原点 MUST 使用同一节点最终本地 `border_box`。原点与变换变化 MUST NOT 写回布局求解；有效 transform 仍按 `Style.transform.is_some()` 建立上下文，仅原点声明不建立。

#### Scenario: 百分比/像素/缺省原点的单轴缩放、非均匀缩放、旋转与列表祖先按 parent ∘ own 组合

- **WHEN** 祖先声明 `scaleX(2)`、`scaleY(0.5)`、`matrix(1, 0.5, -0.5, 1, 12, 0)`、`scale(2, 0.5) rotate(30deg)` 或含轴函数/百分比平移列表，子节点声明自身轴函数、反向顺序列表、`translate` 单函数与显式/缺省/百分比/越界原点
- **THEN** 子节点 `local_to_final` 先按自身完整变换与单次解析原点再应用祖先仿射，单个 `Translate` 的视觉平移无论原点如何均等于其平移矩阵，最终多边形与命中区域精确符合组合结果，正常流尺寸、flex、滚动范围/偏移、粘性输入及绝对/固定包含块保持不变

#### Scenario: 负行列式、零轴缩放、零矩阵、列表奇异与固定隔离

- **WHEN** 节点声明 `scaleY(-1)` 负行列式反射、`scaleX(0)`、`scaleY(0)`、零矩阵、含奇异矩阵或零轴缩放的列表，或与祖先组合后奇异，并分别位于有、无有效 transform 祖先的固定路径中，同时使用百分比原点
- **THEN** 负行列式保持精确反射多边形，零轴缩放/零/奇异最终仿射不可逆且节点不可见；无有效 transform 祖先的固定节点重置祖先矩阵/旧函数链、滚动与裁剪，有候选项时消费未缩放包含块并只作用于最终仿射

### Requirement: scaleX/scaleY 等变换与百分比原点精确凸裁剪、可见性、显示命中与交互（版本 1.23）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先本地扩展再随轴函数/矩阵/列表与解析原点形成的最终仿射变换并入凸交集，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非奇异最终仿射、边框与裁剪正面积交集，不得用变形 AABB 判定。显示 SHALL 消费局部几何、轴函数/矩阵/列表最终仿射与精确 `Clip`，圆角/描边在局部空间随最终仿射变形；命中按“精确裁剪 → 逆仿射 → 本地边框盒”，奇异组合不可命中；显示、CPU/GPU 与交互共享最终真值和 `stacking_order`。`translateX`/`translateY` 不改变线性部分，`scaleX(0)`/`scaleY(0)` 或组合后达到奇异/溢出/退化阈值时统一不可见、无命令且不可命中。

#### Scenario: 百分比/越界原点的单轴缩放、矩阵、旋转、skew 与列表精确裁剪和可见性

- **WHEN** 轴函数/矩阵/混合列表祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，节点使用 `0% 0%`、`50% 50%`、`100% 100%`、负百分比或越界原点，查询变形 AABB 角外但位于精确凸多边形内的点及反向区域，并包含 `scaleX(0)`/`scaleY(0)` 节点
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中，奇异轴缩放节点不可见且不可命中

#### Scenario: 局部圆角描边与双后端一致

- **WHEN** 含百分比/像素/缺省原点、单轴/双轴缩放、单矩阵、含轴函数有序列表、负行列式反射、旋转、skew、圆角与描边宽度的同一显示列表分别交给 CPU 与 GPU，并执行无窗口命中重放
- **THEN** 圆角与描边随局部最终仿射旋转、切变、缩放或反射变形，CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，零轴缩放/奇异矩阵或不可逆命令无可见输出且不可命中，不新增后端字段、分支或 shader 布局

### Requirement: 版本 1.23 兼容、数值安全、夹具复查与验证边界（版本 1.23）
`TransformList` 与既有变换归一 SHALL 保持既有容量、数值规则；`TransformOrigin` 两轴 MUST 执行 signed 归一并在最终本地 `border_box` 后以 `f64` 解析。全部仿射、逆、凸交与 AABB MUST 保持有限、确定且无 panic。实现 SHALL 仅迁移确认冲突的夹具，保留 `Clip`、局部 SDF 与 GPU uniform/storage 兼容，更新 `1.23` 文档并明确全部剩余非目标，不得虚构迁移或验证结果。

#### Scenario: 百分比原点非有限、越界、奇异、容量边界与重复布局确定

- **WHEN** 注入非有限/极端平移、缩放、矩阵分量/原点并构造负/越界百分比原点、零轴缩放、零矩阵、负行列式、零视口与嵌套裁剪列表，连续布局两次并复查实际 UI 夹具
- **THEN** 非法容量拒绝；所有公开列表元数据、原点载荷、仿射、多边形、AABB、裁剪与可见字段按规则归一且负零归零，有限、无 panic，两次布局、显示与命中结果逐项一致，实际迁移仅涉及变为合法的 `transform-origin: 10% 20px` 夹具，其余原点非法夹具继续失败

#### Scenario: 旧无变换基线、1.22 兼容与 1.23 文档证据

- **WHEN** 回归无 transform、仅百分比原点、旧单函数、指数/缩放/旋转/skew、百分比平移、有序列表、`Clip::new(rect)` 与 `1.22` 基线，并核对语言、几何、架构、蓝图与验证文档
- **THEN** 旧几何、裁剪、显示与像素基线不回归；文档准确记录 `1.23` 百分比原点语法、`TransformOrigin` 公开模型迁移、最终边框盒解析、归一与数值安全、显式零/缺省中心、单 Translate/单次原点/列表/祖先、局部 SDF、`Clip` 兼容、成熟库评估、实际夹具复查结论、真实验证命令结果及全部剩余非目标
