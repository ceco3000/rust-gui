# layout-transform-scale-origin Specification

## REMOVED Requirements

### Requirement: 受限缩放、完整列表与单一原点公开模型（版本 1.18）
**Reason**: 1.19 公开模型新增 `Transform::Matrix`/`TransformFunction::Matrix`，需明确矩阵与含矩阵列表只围绕完整变换应用一次 `transform-origin`。
**Migration**: 改用下方“受限缩放、matrix 与单一原点公开模型（版本 1.19）”。

### Requirement: 列表、skew 与单一原点的精确仿射传播和隔离（版本 1.18）
**Reason**: 原心仿射与祖先传播需覆盖矩阵映射公式、单矩阵一般原点路径及含矩阵列表，并继续证明不写回布局与包含块。
**Migration**: 改用下方“matrix、旧函数与原点的精确仿射传播和隔离（版本 1.19）”。

### Requirement: 精确凸裁剪、可见性、显示命中与交互（版本 1.18）
**Reason**: 矩阵可形成一般反射/切变/非均匀缩放与奇异组合，精确裁剪、可见性、局部显示与命中需覆盖矩阵边界。
**Migration**: 改用下方“矩阵精确凸裁剪、可见性、显示命中与交互（版本 1.19）”。

### Requirement: 版本 1.18 兼容迁移、数值安全与验证边界（版本 1.18）
**Reason**: 1.19 增加矩阵分量归一、元数据兼容和文档证据，同时保留 1.18 基线。
**Migration**: 改用下方“版本 1.19 兼容迁移、数值安全与验证边界（版本 1.19）”。

## ADDED Requirements

### Requirement: 受限缩放、matrix 与单一原点公开模型（版本 1.19）
`rgui_lang` SHALL 重导出 `Point`、`Transform`、`TransformFunction`、`TransformList`、`MAX_TRANSFORM_FUNCTIONS = 8` 与 `Affine2D`，其中 `Transform` 与 `TransformFunction` 均包含旧四函数与 `Matrix { a, b, c, d, tx, ty }`。`Style.transform_origin` 独立级联，单独声明不构成有效 transform；缺省为本地未缩放边框盒中心，显式 `Point` 保持本地有限坐标。`LayoutNode` 公开 `transform_list`、旧标量/原点字段、局部几何、`local_to_final` 与精确多边形，旧 AABB 为保守最终 AABB。单个 `Matrix`、旧 `Scale`/`Rotate`/`Skew` 与完整列表 SHALL 仅围绕该原点执行一次 `T(origin) ∘ M ∘ T(-origin)`，不得逐函数应用；单个 `Translate` 等价路径保持兼容。

#### Scenario: 缺省与显式原点的缩放、矩阵和混合列表

- **WHEN** 尺寸为 `(100, 60)` 的节点分别声明缺省/显式原点的 `scale(2, -0.5)`、`matrix(1, 2, 3, 4, 5, 6)`、`translate(10px, 0px) matrix(1, 0, 0, 1, 20, 0) skew(20deg, -10deg)` 并查询公开几何字段
- **THEN** 缺省原点解析为 `(50, 30)`，显式原点保持本地值；`transform_list` 保留全部函数及顺序，`local_to_final` 先按列表顺序再应用一次原点并精确映射四角，`border_polygon` 保留矩阵/反射/倾斜/组合后的精确凸形状，`border_box` 仅为保守 AABB

#### Scenario: 仅原点声明与显式单位/零矩阵可区分

- **WHEN** 非根节点分别只声明 `transform-origin`、声明 `scale(1)`、`matrix(1, 0, 0, 1, 0, 0)` 与 `translate(0, 0) matrix(0, 0, 0, 0, 0, 0)` 列表
- **THEN** 仅原点节点 `Style.transform` 与 `transform_list` 均为 `None`，不建立层叠上下文或包含块候选；后三者列表为 `Some`，建立原子层叠上下文及包含块候选，单位矩阵最终自身仿射为单位矩阵

### Requirement: matrix、旧函数与原点的精确仿射传播和隔离（版本 1.19）
正常流/定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；单函数与列表均以 `M_own = T(origin) ∘ M ∘ T(-origin)` 计算视觉仿射，其中 `M = F1 ∘ F2 ∘ ... ∘ Fn`，`Matrix` 映射为 `Affine2D { a, b, c, d, tx, ty }` 并作为普通列表项按顺序累积，最右函数先作用于点。祖先链 SHALL 严格按 `parent ∘ own` 传播，祖先矩阵、旧函数、缩放、旋转、非均匀缩放、反射与 skew 精确影响后代位置、形状、裁剪与命中。矩阵/列表/原点变化 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解、相对偏移或绝对/固定未缩放包含块；含显式单位/零矩阵的有效 transform 仍按原始 `Style.transform.is_some()` 建立上下文与候选。

#### Scenario: 矩阵、非均匀缩放、旋转与列表祖先按 parent ∘ own 组合

- **WHEN** 祖先声明 `matrix(1, 0.5, -0.5, 1, 12, 0)`、`scale(2, 0.5) rotate(30deg)` 或含矩阵列表，子节点声明自身矩阵、反向顺序列表与显式/缺省原点
- **THEN** 子节点 `local_to_final` 先应用自身完整变换与单次原点再应用祖先仿射，最终多边形与命中区域精确符合组合结果，正常流尺寸、flex、滚动范围/偏移、粘性输入及绝对/固定包含块保持不变

#### Scenario: 负行列式、零矩阵、列表奇异与固定隔离

- **WHEN** 节点声明负行列式反射矩阵、零矩阵、含奇异矩阵的列表或与祖先组合后奇异，并分别位于有、无有效 transform 祖先的固定路径中
- **THEN** 负行列式保持精确反射多边形，零/奇异最终仿射不可逆且节点不可见；无有效 transform 祖先的固定节点重置祖先矩阵/旧函数链、滚动与裁剪，有候选项时消费未缩放包含块并只作用于最终仿射

### Requirement: 矩阵精确凸裁剪、可见性、显示命中与交互（版本 1.19）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先本地扩展再随矩阵/列表仿射变换并入凸交集，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非奇异最终仿射、边框与裁剪正面积交集，不得用变形 AABB 判定。显示 SHALL 消费局部几何、矩阵/列表最终仿射与精确 `Clip`，圆角/描边在局部空间随矩阵变形；命中按“精确裁剪 → 逆仿射 → 本地边框盒”，奇异矩阵不可命中；显示、CPU/GPU 与交互共享最终真值和 `stacking_order`。

#### Scenario: 矩阵、旋转、skew 与列表的精确裁剪和可见性

- **WHEN** 矩阵/混合列表祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，查询变形 AABB 角外但位于精确凸多边形内的点及反向区域
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中，奇异矩阵不可见且不可命中

#### Scenario: 局部圆角描边与双后端一致

- **WHEN** 含单矩阵、含矩阵有序列表、负行列式反射、旋转、skew、圆角与描边宽度的同一显示列表分别交给 CPU 与 GPU，并执行无窗口命中重放
- **THEN** 圆角与描边随局部最终仿射旋转、切变、缩放或反射变形，CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，零矩阵、奇异矩阵或不可逆命令无可见输出且不可命中

### Requirement: 版本 1.19 兼容迁移、数值安全与验证边界（版本 1.19）
`TransformList` SHALL 拒绝空列表与超过 8 项；矩阵与旧函数归一保持既有规则，矩阵有限分量钳制、`a`/`d` 非有限归 `1.0`、`b`/`c`/`tx`/`ty` 非有限归 `0.0`、负零归正零。单函数与含矩阵列表仿射、逆变换、凸求交与 AABB 使用 `f64` 中间精度，公开结果有限、宽高非负且无 panic，重复布局逐项确定。实现 SHALL 保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF 与 GPU uniform/storage 兼容，更新文档至 `1.19`，并保留 `matrix3d`、三维/透视、百分比/`calc()`、`clip-path`、动画、完整 CSS transform 与其余非目标。

#### Scenario: 非有限值、奇异矩阵、零矩阵与重复布局确定

- **WHEN** 注入非有限/极端矩阵分量/原点/缩放/旋转/skew、异常含矩阵列表、零矩阵、负行列式、零视口与嵌套裁剪并连续布局两次
- **THEN** 所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段有限且负零归零，无 panic，两次布局、显示与命中结果逐项一致

#### Scenario: 旧无变换基线、1.18 兼容与 1.19 文档证据

- **WHEN** 回归无 transform、旧单函数单位仿射、缩放/旋转/skew、有序列表与 `Clip::new(rect)` 场景，并核对语言、几何、架构、蓝图与验证文档
- **THEN** 旧几何、裁剪、显示与像素基线不回归；文档准确记录 1.19 `matrix` 六参数语法/公式、列表单一原点、分量归一、局部 SDF、`Clip` 兼容、真实验证命令结果及全部剩余非目标
