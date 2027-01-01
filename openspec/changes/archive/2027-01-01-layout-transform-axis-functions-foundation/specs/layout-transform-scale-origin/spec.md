# layout-transform-scale-origin Specification

## REMOVED Requirements

### Requirement: 受限缩放、matrix 与单一原点公开模型（版本 1.19）
**Reason**: 1.21 将 `scaleX`/`scaleY` 纳入缩放语法并复用既有 `Scale`，同时覆盖 `translateX`/`translateY` 与显式零缩放，需更新公开模型契约。
**Migration**: 改用下方“受限缩放、单轴函数、matrix 与单一原点公开模型（版本 1.21）”。

### Requirement: matrix、旧函数与原点的精确仿射传播和隔离（版本 1.19）
**Reason**: 新轴函数必须与既有 `scale`/`translate`、矩阵和列表共用 `F1 ∘ ... ∘ Fn`、单一原点和 `parent ∘ own` 传播，不得写回布局。
**Migration**: 改用下方“scaleX/scaleY、matrix、旧函数与原点的精确仿射传播和隔离（版本 1.21）”。

### Requirement: 矩阵精确凸裁剪、可见性、显示命中与交互（版本 1.19）
**Reason**: `scaleX(0)`/`scaleY(0)` 及轴函数与矩阵/祖先组合后的精确几何、可见性、显示与不可逆命中规则需统一。
**Migration**: 改用下方“scaleX/scaleY 与矩阵精确凸裁剪、可见性、显示命中与交互（版本 1.21）”。

### Requirement: 版本 1.19 兼容迁移、数值安全与验证边界（版本 1.19）
**Reason**: 1.21 更新缩放归一、等价性、显式零、夹具复查与文档证据，并保持 `1.20` 基线兼容。
**Migration**: 改用下方“版本 1.21 兼容、数值安全、夹具复查与验证边界（版本 1.21）”。

## ADDED Requirements

### Requirement: 受限缩放、单轴函数、matrix 与单一原点公开模型（版本 1.21）
`rgui_lang` SHALL 重导出既有 `Point`、`Transform`、`TransformFunction`、`TransformList`、`MAX_TRANSFORM_FUNCTIONS = 8` 与 `Affine2D`，且不得为轴函数新增公开变体或字段。`scaleX(a)`/`scaleY(b)` MUST 映射为既有 `Scale` 且单参数 `scale(a)` 保持 `(a, a)`，`translateX`/`translateY` 复用 `Translate`。`Style.transform_origin` 独立级联，单独声明不构成有效 transform；缺省取本地未缩放边框盒中心，显式值保持本地有限坐标。`LayoutNode` 公开 `transform_list`、旧字段、局部几何、`local_to_final` 与精确多边形；单个 `Scale`/`Matrix`/旧函数及完整列表仅应用一次原点，单个 `Translate` 保留直接平移路径。

#### Scenario: 缺省与显式原点的单轴缩放、矩阵和混合列表

- **WHEN** 尺寸为 `(100, 60)` 的节点分别声明缺省/显式原点的 `scaleX(2)`、`scaleY(-0.5)`、`scale(2, -0.5)`、`scale(2)`、`matrix(1, 2, 3, 4, 5, 6)`、`translateX(10px) scaleY(2) rotate(30deg)` 并查询公开几何字段
- **THEN** 缺省原点解析为 `(50, 30)`，显式原点保持本地值；`scaleX(2)` 为 `(2, 1)`、`scaleY(-0.5)` 为 `(1, -0.5)`、`scale(2)` 仍为 `(2, 2)`；`transform_list` 保留全部函数及顺序，`local_to_final` 先按列表顺序再应用一次原点并精确映射四角，`border_polygon` 保留矩阵/反射/倾斜/组合后的精确凸形状，`border_box` 仅为保守 AABB

#### Scenario: 仅原点声明与显式零/单位轴函数可区分

- **WHEN** 非根节点分别只声明 `transform-origin`、声明 `scale(1)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、`matrix(1, 0, 0, 1, 0, 0)` 与 `translateX(0px) scaleY(0)` 列表
- **THEN** 仅原点节点 `Style.transform` 与 `transform_list` 均为 `None`，不建立层叠上下文或包含块候选；其余列表为 `Some` 并建立原子层叠上下文及包含块候选，单位缩放自身仿射为单位矩阵，零轴缩放保持显式奇异身份

### Requirement: scaleX/scaleY、matrix、旧函数与原点的精确仿射传播和隔离（版本 1.21）
正常流/定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；单函数与列表均以 `M_own = T(origin) ∘ M ∘ T(-origin)` 计算视觉仿射，单个 `Translate` 保留直接平移路径，其中 `M = F1 ∘ F2 ∘ ... ∘ Fn`。`scaleX(a)`/`scaleY(b)` SHALL 等价于 `scale(a, 1)`/`scale(1, b)`，`translateX(a)`/`translateY(b)` 等价于 `translate(a, 0)`/`translate(0, b)`，单参数 `scale(a)` 保持 `(a, a)`；`Matrix` 作为普通列表项累积，最右函数先作用于点，祖先链严格按 `parent ∘ own` 传播。轴函数、矩阵、列表与原点变化 MUST NOT 写回正常流、尺寸、flex、滚动、粘性、相对偏移或未缩放包含块；有效显式单位/零/奇异转换仍按 `Style.transform.is_some()` 建立上下文与候选。

#### Scenario: 单轴缩放、非均匀缩放、旋转与列表祖先按 parent ∘ own 组合

- **WHEN** 祖先声明 `scaleX(2)`、`scaleY(0.5)`、`matrix(1, 0.5, -0.5, 1, 12, 0)`、`scale(2, 0.5) rotate(30deg)` 或含轴函数列表，子节点声明自身轴函数、反向顺序列表与显式/缺省原点
- **THEN** 子节点 `local_to_final` 先应用自身完整变换与单次原点再应用祖先仿射，最终多边形与命中区域精确符合组合结果，正常流尺寸、flex、滚动范围/偏移、粘性输入及绝对/固定包含块保持不变

#### Scenario: 负行列式、零轴缩放、零矩阵、列表奇异与固定隔离

- **WHEN** 节点声明 `scaleY(-1)` 负行列式反射、`scaleX(0)`、`scaleY(0)`、零矩阵、含奇异矩阵或零轴缩放的列表，或与祖先组合后奇异，并分别位于有、无有效 transform 祖先的固定路径中
- **THEN** 负行列式保持精确反射多边形，零轴缩放/零/奇异最终仿射不可逆且节点不可见；无有效 transform 祖先的固定节点重置祖先矩阵/旧函数链、滚动与裁剪，有候选项时消费未缩放包含块并只作用于最终仿射

### Requirement: scaleX/scaleY 与矩阵精确凸裁剪、可见性、显示命中与交互（版本 1.21）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先本地扩展再随轴函数/矩阵/列表仿射变换并入凸交集，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非奇异最终仿射、边框与裁剪正面积交集，不得用变形 AABB 判定。显示 SHALL 消费局部几何、轴函数/矩阵/列表最终仿射与精确 `Clip`，圆角/描边在局部空间随最终仿射变形；命中按“精确裁剪 → 逆仿射 → 本地边框盒”，奇异组合不可命中；显示、CPU/GPU 与交互共享最终真值和 `stacking_order`。`translateX`/`translateY` 不改变线性部分，`scaleX(0)`/`scaleY(0)` 或组合后达到奇异/溢出/退化阈值时统一不可见、无命令且不可命中。

#### Scenario: 单轴缩放、矩阵、旋转、skew 与列表的精确裁剪和可见性

- **WHEN** 轴函数/矩阵/混合列表祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，查询变形 AABB 角外但位于精确凸多边形内的点及反向区域，并包含 `scaleX(0)`/`scaleY(0)` 节点
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中，奇异轴缩放节点不可见且不可命中

#### Scenario: 局部圆角描边与双后端一致

- **WHEN** 含单轴/双轴缩放、单矩阵、含轴函数有序列表、负行列式反射、旋转、skew、圆角与描边宽度的同一显示列表分别交给 CPU 与 GPU，并执行无窗口命中重放
- **THEN** 圆角与描边随局部最终仿射旋转、切变、缩放或反射变形，CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，零轴缩放/奇异矩阵或不可逆命令无可见输出且不可命中

### Requirement: 版本 1.21 兼容、数值安全、夹具复查与验证边界（版本 1.21）
`TransformList` SHALL 拒绝空列表与超过 8 项；轴函数、矩阵与旧函数归一保持既有规则：平移非有限归 `0.0`、有限值钳制到 `f32::MAX / 4.0`、负零归正零；缩放非有限归 `1.0`、有限值钳制到 `±1_000_000.0`、负零归正零；矩阵按既有分量规则归一。单函数与含轴函数/矩阵列表的仿射、逆变换、凸求交与 AABB 使用 `f64` 中间精度，公开结果有限、宽高非负且无 panic，重复布局逐项确定。实现 SHALL 复查旧 UI 夹具并仅在确认存在时迁移，不得虚构迁移；保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF 与 GPU uniform/storage 兼容，更新文档至 `1.21`，并保留 `matrix3d`、三维/透视、错误大小写、其他单位、百分比/`calc()`、`clip-path`、动画、完整 CSS transform 与其余非目标。

#### Scenario: 轴函数/矩阵非有限、奇异、容量边界与重复布局确定

- **WHEN** 注入非有限/极端平移、缩放、矩阵分量/原点并构造零轴缩放、零矩阵、负行列式、零视口与嵌套裁剪列表，连续布局两次并复查实际 UI 夹具
- **THEN** 非法容量拒绝；所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段按规则归一且负零归零，有限、无 panic，两次布局、显示与命中结果逐项一致，夹具报告与实际一致

#### Scenario: 旧无变换基线、1.20 兼容与 1.21 文档证据

- **WHEN** 回归无 transform、旧单函数、指数/缩放/旋转/skew、有序列表、`Clip::new(rect)` 与 `1.20` 基线，并核对语言、几何、架构、蓝图与验证文档
- **THEN** 旧几何、裁剪、显示与像素基线不回归；文档准确记录 1.21 轴函数语法/映射/等价关系、单参数 `scale(a)` 不变、列表单一原点、归一、局部 SDF、`Clip` 兼容、成熟库评估、夹具复查结论、真实验证命令结果及全部剩余非目标
