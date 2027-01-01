# layout-transform-scale-origin Specification

## REMOVED Requirements

### Requirement: 受限缩放、原点与公开仿射模型（版本 1.17）
**Reason**: 1.18 公开模型新增 `TransformFunction`、`TransformList` 与 `Transform::List`，并明确 `transform-origin` 对整个有序列表只应用一次。
**Migration**: 改用下方“受限缩放、完整列表与单一原点公开模型（版本 1.18）”。

### Requirement: 缩放、skew 与原点的精确仿射传播和隔离（版本 1.17）
**Reason**: 本地原心与 `parent ∘ own` 传播需覆盖完整列表的单一原点语义，并继续证明不写回未缩放基准与包含块。
**Migration**: 改用下方“列表、skew 与单一原点的精确仿射传播和隔离（版本 1.18）”。

### Requirement: 精确凸裁剪、可见性、显示命中与交互（版本 1.17）
**Reason**: 多函数列表会形成更一般的仿射形状和奇异组合，精确裁剪、可见性、显示、局部圆角/描边及命中需明确覆盖。
**Migration**: 改用下方“精确凸裁剪、可见性、显示命中与交互（版本 1.18）”。

### Requirement: 版本 1.17 兼容迁移、数值安全与验证边界（版本 1.17）
**Reason**: 1.18 增加列表容量与归一规则、单/多函数元数据兼容和文档边界，同时保留 1.17 基线。
**Migration**: 改用下方“版本 1.18 兼容迁移、数值安全与验证边界（版本 1.18）”。

## ADDED Requirements

### Requirement: 受限缩放、完整列表与单一原点公开模型（版本 1.18）
`rgui_lang` SHALL 重导出 `Point`、`Transform`、`TransformFunction`、`TransformList`、`MAX_TRANSFORM_FUNCTIONS = 8` 与 `Affine2D`。`Style.transform_origin` 独立级联，单独声明不构成有效 transform；缺省为本地未缩放边框盒中心，显式 `Point` 保持本地有限坐标。`LayoutNode` 公开 `transform_list`、旧标量/原点字段、局部几何、`local_to_final` 与精确多边形，旧 AABB 为保守最终 AABB。完整列表与 `Scale`/`Rotate`/`Skew` SHALL 仅围绕该原点执行一次 `T(origin) ∘ M_list ∘ T(-origin)`，不得逐函数应用或夹成近似。

#### Scenario: 缺省与显式原点的缩放、skew 和混合列表

- **WHEN** 尺寸为 `(100, 60)` 的节点分别声明缺省/显式原点的 `scale(2, -0.5)`、`skew(20deg, -10deg)`、`translate(10px, 0px) rotate(90deg) scale(2, 0.5)` 并查询公开几何字段
- **THEN** 缺省原点解析为 `(50, 30)`，显式原点保持本地值；`transform_list` 保留全部函数及顺序，`local_to_final` 先按列表顺序再应用一次原点并精确映射四角，`border_polygon` 保留反射/倾斜/组合后的精确凸形状，`border_box` 仅为保守 AABB

#### Scenario: 仅原点声明与显式单位列表可区分

- **WHEN** 非根节点分别只声明 `transform-origin`、声明 `scale(1)` 与声明 `translate(0, 0) scale(1)` 列表
- **THEN** 仅原点节点 `Style.transform` 与 `transform_list` 均为 `None`，不建立层叠上下文或包含块候选；后两者列表为 `Some`，建立原子层叠上下文及包含块候选，最终自身矩阵为单位矩阵

### Requirement: 列表、skew 与单一原点的精确仿射传播和隔离（版本 1.18）
正常流/定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；单函数与列表均以 `M_own = T(origin) ∘ M_list ∘ T(-origin)` 计算本地原心视觉仿射，其中 `M_list = F1 ∘ F2 ∘ ... ∘ Fn`，最右侧函数先作用于点。祖先链 SHALL 严格按 `parent ∘ own` 传播 `Affine2D`，使祖先列表、旋转、缩放、非均匀缩放、反射与 skew 精确影响后代最终位置、形状、裁剪与命中。祖先或自身列表、缩放、skew、原点变化 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解输入、相对偏移或绝对/固定未缩放包含块；有效 transform（含零角度 skew、零缩放、显式单位列表）仍按原始 `Style.transform.is_some()` 建立原子层叠上下文与包含块候选，固定边界继续只在无有效 transform 祖先时重置。

#### Scenario: 非均匀缩放、旋转、skew 与列表祖先按 parent ∘ own 组合

- **WHEN** 祖先声明 `scale(2, 0.5) rotate(30deg)` 或 `translate(12px, 0px) skew(20deg)` 等列表，子节点声明自身缩放、skew、反向顺序列表与显式/缺省原点
- **THEN** 子节点 `local_to_final` 先应用自身整个列表与单次原点再应用祖先仿射，最终多边形与命中区域精确符合组合结果，且正常流尺寸、flex、滚动范围/偏移、粘性输入及绝对/固定包含块均保持不变

#### Scenario: 负缩放、零缩放、列表奇异与固定隔离

- **WHEN** 节点声明负缩放、任一轴零缩放、含零缩放/奇异 skew 的列表或与祖先组合后奇异，并分别位于有、无有效 transform 祖先的固定路径中
- **THEN** 负缩放保持精确反射多边形，零缩放与奇异列表形成不可逆仿射且节点不可见；无有效 transform 祖先的固定节点重置祖先列表/缩放/skew 链、滚动与裁剪，有候选项时消费未缩放包含块并只作用于最终仿射

### Requirement: 精确凸裁剪、可见性、显示命中与交互（版本 1.18）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先本地扩展再随完整列表仿射变换并入凸交集，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非奇异最终仿射、边框与裁剪正面积交集，不得用变形 AABB 判定。显示 SHALL 消费局部几何、完整列表最终仿射与精确 `Clip`，圆角/描边在局部空间随列表仿射变形；命中按“精确裁剪 → 逆仿射 → 本地边框盒”，奇异列表不可命中；显示、CPU/GPU 与交互共享最终真值和 `stacking_order`。

#### Scenario: 旋转、skew 与列表的精确裁剪和可见性

- **WHEN** 旋转/skew 或混合列表祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，查询变形 AABB 角外但位于精确凸多边形内的点及反向区域
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中，奇异列表不可见且不可命中

#### Scenario: 局部圆角描边与双后端一致

- **WHEN** 含单函数及有序列表、负缩放、旋转、skew、圆角与描边宽度的同一显示列表分别交给 CPU 与 GPU，并执行无窗口命中重放
- **THEN** 圆角与描边随局部最终仿射旋转、倾斜、缩放或反射变形，CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，零缩放、奇异列表或不可逆命令无可见输出且不可命中

### Requirement: 版本 1.18 兼容迁移、数值安全与验证边界（版本 1.18）
`TransformList` SHALL 拒绝空列表与超过 8 项，并按既有类型规则归一项和原点：Translate/原点非有限归零、Scale 非有限归 `1.0`、Rotate 与 Skew 角度非有限归 `0.0`，有限极端值钳制、负零归一；单函数与列表仿射、逆变换、凸求交与 AABB 使用 `f64` 中间精度，公开结果有限、宽高非负且无 panic，重复布局逐项确定。实现 SHALL 保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF 与 GPU uniform/storage 兼容，更新文档至 `1.18`，并保留 `skewX`/`skewY`、百分比/`calc()`、三维、`clip-path`、动画、完整 CSS transform 与其余非目标。

#### Scenario: 非有限值、奇异列表、零缩放与重复布局确定

- **WHEN** 注入非有限或极端缩放/原点/旋转/skew、异常项列表、零缩放、负缩放、奇异列表、零视口与嵌套裁剪并连续布局两次
- **THEN** 所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段有限且负零归零，无 panic，两次布局、显示与命中结果逐项一致

#### Scenario: 旧无变换基线、1.17 兼容与 1.18 文档证据

- **WHEN** 回归无 transform、单函数单位仿射、缩放/旋转/skew 与 `Clip::new(rect)` 场景，并核对语言、几何、架构、蓝图与验证文档
- **THEN** 旧几何、裁剪、显示与像素基线不回归；文档准确记录 1.18 列表单一原点/仿射/局部 SDF、8 项上限、`Clip` 兼容、旧断言迁移、真实验证命令结果及全部剩余非目标
