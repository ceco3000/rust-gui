# layout-transform-scale-origin Specification

## REMOVED Requirements

### Requirement: 受限缩放、原点与公开仿射模型（版本 1.16）
**Reason**: 1.17 公开模型新增 `Transform::Skew` 与节点自身 skew 角度，同时继续由 `transform_origin` 控制缩放、旋转与 skew 原点。
**Migration**: 改用下方“受限缩放、原点与公开仿射模型（版本 1.17）”。

### Requirement: 缩放与原点的精确仿射传播和隔离（版本 1.16）
**Reason**: 本地原心与 `parent ∘ own` 传播需覆盖 skew，并验证不写回未缩放基准与包含块。
**Migration**: 改用下方“缩放、skew 与原点的精确仿射传播和隔离（版本 1.17）”。

### Requirement: 精确凸裁剪、可见性、显示命中与交互（版本 1.16）
**Reason**: skew 会产生倾斜平行四边形与可能奇异矩阵，精确裁剪、可见性、显示、局部圆角/描边及命中需明确覆盖这些形状。
**Migration**: 改用下方“精确凸裁剪、可见性、显示命中与交互（版本 1.17）”。

### Requirement: 版本 1.16 兼容迁移、数值安全与验证边界（版本 1.16）
**Reason**: 1.17 增加 skew 数值安全规则并把二维 `skew` 从剩余非目标移除，同时保留 `Clip` 与 1.16 基线。
**Migration**: 改用下方“版本 1.17 兼容迁移、数值安全与验证边界（版本 1.17）”。

## ADDED Requirements

### Requirement: 受限缩放、原点与公开仿射模型（版本 1.17）
`rgui_lang` SHALL 重导出 `Point`、四变体 `Transform` 与含 `skew_degrees` 的 `Affine2D`。`Style.transform_origin` 独立级联且单独声明不构成有效 transform；缺省原点解析为本地未缩放边框盒中心，显式 `Point` 保持本地有限坐标。`LayoutNode` SHALL 公开 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees`/`transform_origin` 及局部几何、`local_to_final`、精确多边形字段；旧 AABB 为对应多边形的保守最终 AABB。`Scale`、`Rotate` 与 `Skew` SHALL 围绕该本地未缩放原点执行，负缩放与零缩放不得夹成轴对齐近似。

#### Scenario: 缺省与显式原点的精确缩放和 skew

- **WHEN** 尺寸为 `(100, 60)` 的节点分别声明缺省原点与显式原点的 `scale(2, -0.5)`、`rotate(30deg)` 与 `skew(20deg, -10deg)`，并查询公开几何字段
- **THEN** 缺省原点解析为 `(50, 30)`，显式原点保持本地值；`local_to_final` 精确映射局部边框四角，`border_polygon` 保留反射/倾斜后的精确凸形状，`border_box` 为该多边形的保守 AABB，skew 自身角度字段仅记录规范值

#### Scenario: 仅原点声明保持非有效 transform

- **WHEN** 非根节点只声明 `transform-origin` 且无 `transform`、整数 `z-index` 或其他上下文条件
- **THEN** `Style.transform` 仍为 `None`，节点不建立层叠上下文、不成为绝对或固定包含块候选，缩放、旋转、skew 与裁剪几何保持无变换基线

### Requirement: 缩放、skew 与原点的精确仿射传播和隔离（版本 1.17）
正常流/定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；`Translate` 不移动原点，`Scale`、`Rotate` 与 `Skew` SHALL 围绕节点本地未缩放原点执行，其中 skew 自身矩阵为 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`。祖先链 SHALL 严格按 `parent ∘ own` 传播 `Affine2D`，使祖先旋转、缩放、非均匀缩放、反射与 skew 精确影响后代最终位置、形状、裁剪与命中。祖先或自身缩放、skew、原点变化 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解输入或绝对/固定未缩放包含块；有效 transform（含零角度 skew、`skew(0deg, 0deg)` 与零缩放）仍按原始 `Style.transform.is_some()` 建立原子层叠上下文与包含块候选，固定边界继续只在无有效 transform 祖先时重置。

#### Scenario: 非均匀缩放、旋转与 skew 祖先按 parent ∘ own 组合

- **WHEN** 祖先声明 `scale(2, 0.5)`、`rotate(90deg)` 或 `skew(20deg)`，子节点声明自身缩放、skew 与显式/缺省原点
- **THEN** 子节点 `local_to_final` 先应用自身变换再应用祖先仿射，最终多边形与命中区域精确符合组合结果，且正常流尺寸、flex、滚动范围/偏移、粘性输入及绝对/固定包含块均保持不变

#### Scenario: 负缩放、零缩放、奇异 skew 与固定隔离

- **WHEN** 节点声明负缩放、任一轴零缩放或双轴奇异 `skew(45deg, 45deg)`，并分别位于有、无有效 transform 祖先的固定路径中
- **THEN** 负缩放保持精确反射多边形，零缩放与奇异 skew 形成不可逆仿射且节点不可见；无有效 transform 祖先的固定节点重置祖先缩放/skew 链、滚动与裁剪，有候选项时消费未缩放包含块并只作用于最终仿射

### Requirement: 精确凸裁剪、可见性、显示命中与交互（版本 1.17）
节点 `clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，自身 overflow 只裁剪后代；`overflow-clip-margin` 先本地扩展再随仿射变换并入凸交集，`clip_rect` 仅为保守 AABB。`visible` SHALL 要求正本地宽高、非奇异仿射、边框与裁剪正面积交集，不得用倾斜 AABB 判定。显示 SHALL 消费局部几何与精确 `Clip`，圆角/描边在局部空间随仿射（含 skew）变形；命中按“精确裁剪 → 逆仿射 → 本地边框盒”，奇异矩阵不可命中；显示、CPU/GPU 与交互共享最终真值和 `stacking_order`。

#### Scenario: 旋转、skew 与非均匀缩放的精确裁剪和可见性

- **WHEN** 旋转或 skew 祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，查询 AABB 角外但位于精确凸多边形内的点及反向区域
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中，奇异 skew 不可见且不可命中

#### Scenario: 局部圆角描边与双后端一致

- **WHEN** 含缩放、负缩放、旋转、skew、圆角与描边宽度的同一显示列表分别交给 CPU 与 GPU，并执行无窗口命中重放
- **THEN** 圆角与描边随局部仿射旋转、倾斜或非均匀变形，CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，零缩放、奇异 skew 或不可逆命令无可见输出且不可命中

### Requirement: 版本 1.17 兼容迁移、数值安全与验证边界（版本 1.17）
程序化 transform/原点 SHALL 按类型归一非有限值：Translate/原点归零、Scale 归 `1.0`、Rotate 与 Skew 角度归 `0.0`，有限极端值钳制；仿射、逆变换、凸求交与 AABB 使用 `f64` 中间精度，公开结果有限、负零归零、宽高非负且无 panic，重复布局逐项确定。实现 SHALL 保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF 与 GPU storage buffer 兼容，更新文档至 `1.17`，并保留 `skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path` 与其余非目标。

#### Scenario: 非有限值、奇异 skew、零缩放与重复布局确定

- **WHEN** 注入非有限或极端缩放/原点/旋转/skew 值、零缩放、负缩放、`skew(45deg, 45deg)`、零视口与嵌套裁剪并连续布局两次
- **THEN** 所有公开仿射、多边形、AABB、裁剪与可见字段有限且负零归零，无 panic，两次布局、显示与命中结果逐项一致

#### Scenario: 旧无变换基线、1.16 兼容与 1.17 文档证据

- **WHEN** 回归无 transform、单位仿射、缩放/旋转与 `Clip::new(rect)` 场景，并核对语言、几何、架构、蓝图与验证文档
- **THEN** 旧几何、裁剪、显示与像素基线不回归；文档准确记录 1.17 skew 原点/仿射/局部 SDF、`Clip` 兼容、旧断言迁移、真实验证命令结果及全部剩余非目标
