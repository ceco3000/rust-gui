# layout-transform-scale-origin Specification

## REMOVED Requirements

### Requirement: Scale、Point 与 Style、LayoutNode 公开字段兼容
**Reason**: 公开模型扩展为单函数 `Translate`/`Scale`/`Rotate` 与 2×3 `Affine2D`，需要把轴对齐缩放归一化迁移为精确仿射几何。
**Migration**: 改用下方“受限缩放、原点与公开仿射模型（版本 1.16）”。

### Requirement: style! 编译期接受受限 scale 与 transform-origin 语法
**Reason**: 1.16 还须接受受限 `rotate(<angle>deg)`，并保持原有 `scale`/`transform-origin` 与完整拒绝矩阵。
**Migration**: 改用下方“版本 1.16 兼容迁移、数值安全与验证边界（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: transform-origin 缺省解析为本地边框盒中心
**Reason**: 原点继续以本地未缩放边框盒中心解析，但缩放与旋转统一围绕该原点构造 `Affine2D`，不再生成轴对齐近似。
**Migration**: 改用下方“受限缩放、原点与公开仿射模型（版本 1.16）”。

### Requirement: 轴对齐组合顺序固定为未缩放基准、自身变换、祖先逆序链
**Reason**: 最终传播改为精确保留旋转、非均匀缩放与反射的 `parent ∘ own` 仿射链。
**Migration**: 改用下方“缩放与原点的精确仿射传播和隔离（版本 1.16）”。

### Requirement: 父级缩放影响后代最终几何但不写回布局
**Reason**: 父级仿射影响范围扩展为位置、形状、裁剪与命中，同时继续禁止写回未缩放布局输入。
**Migration**: 改用下方“缩放与原点的精确仿射传播和隔离（版本 1.16）”。

### Requirement: 负缩放与零缩放按轴归一化并决定可见性与命中
**Reason**: 负缩放与零缩放改由凸多边形绕序、精确面积和仿射奇异性判定，不能用 AABB 归一化代替。
**Migration**: 改用下方“精确凸裁剪、可见性、显示命中与交互（版本 1.16）”。

### Requirement: Scale 参与包含块与原子层叠上下文但求解保持未缩放
**Reason**: 有效 transform 扩展至 `Rotate`（含零角度），并继续以未缩放 `content_box` 与原始存在性判定。
**Migration**: 改用下方“缩放与原点的精确仿射传播和隔离（版本 1.16）”及 `layout-transform-containment` 增量规格。

### Requirement: 缩放最终裁剪与 overflow-clip-margin 先本地扩展再缩放
**Reason**: 裁剪由 AABB 求交升级为本地轴向扩展后半平面随仿射变换并与祖先凸多边形精确求交。
**Migration**: 改用下方“精确凸裁剪、可见性、显示命中与交互（版本 1.16）”。

### Requirement: 显示列表、命中与交互统一消费最终缩放几何
**Reason**: 显示命令改为携带局部几何与仿射，圆角/描边在局部空间随仿射变形，命中反向映射到局部边框盒。
**Migration**: 改用下方“精确凸裁剪、可见性、显示命中与交互（版本 1.16）”。

### Requirement: 缩放与原点数值安全、确定性和有界输出
**Reason**: 安全计算覆盖新增 `Affine2D`、旋转角度、凸求交和逆仿射失败路径。
**Migration**: 改用下方“版本 1.16 兼容迁移、数值安全与验证边界（版本 1.16）”。

### Requirement: 文档与验证证据记录版本 1.15 的缩放原点边界
**Reason**: 规格、实现与文档目标升级至版本 `1.16`，并须记录 1.15 轴对齐断言迁移。
**Migration**: 改用下方“版本 1.16 兼容迁移、数值安全与验证边界（版本 1.16）”。

## ADDED Requirements

### Requirement: 受限缩放、原点与公开仿射模型（版本 1.16）
`rgui_lang` SHALL 继续公开并重导出 `Point`、`Transform::{Translate, Scale, Rotate}` 与 `Affine2D`。`Style.transform_origin` SHALL 独立级联，单独声明不构成有效 transform；缺省原点在本地未缩放边框盒坐标系解析为 `(width / 2, height / 2)`，显式 `Point` 保留为本地有限坐标。`LayoutNode` SHALL 继续公开 `translate`、`scale`、`transform_origin`、`rotate`，并新增局部边框/内容盒、`local_to_final`、边框/内容/裁剪多边形字段；旧 AABB 字段改为对应精确多边形的保守最终 AABB。`Scale` SHALL 通过 `T(origin) * S(sx, sy) * T(-origin)` 构造精确仿射，负缩放与零缩放不得夹成轴对齐近似。

#### Scenario: 缺省与显式原点的精确缩放

- **WHEN** 尺寸为 `(100, 60)` 的节点分别声明缺省原点与显式原点的 `scale(2, -0.5)`，并查询公开几何字段
- **THEN** 缺省原点解析为 `(50, 30)`，显式原点保持本地值；`local_to_final` 精确映射局部边框四角，`border_polygon` 保留反射后的精确凸形状，`border_box` 为该多边形的保守 AABB

#### Scenario: 仅原点声明保持非有效 transform

- **WHEN** 非根节点只声明 `transform-origin` 且无 `transform`、整数 `z-index` 或其他上下文条件
- **THEN** `Style.transform` 仍为 `None`，节点不建立层叠上下文、不成为绝对或固定包含块候选，缩放与裁剪几何保持无变换基线

### Requirement: 缩放与原点的精确仿射传播和隔离（版本 1.16）
正常流/定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；`Translate` 不移动原点，`Scale` 与 `Rotate` SHALL 围绕节点本地未缩放原点执行。祖先链 SHALL 严格按 `parent ∘ own` 传播 `Affine2D`，使祖先旋转、缩放、非均匀缩放与反射精确影响后代最终位置、形状、裁剪与命中。祖先或自身缩放、原点变化 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解输入或绝对/固定未缩放包含块；有效 transform（含零角度与零缩放）仍按原始 `Style.transform.is_some()` 建立原子层叠上下文与包含块候选，固定边界继续只在无有效 transform 祖先时重置。

#### Scenario: 非均匀缩放与旋转祖先按 parent ∘ own 组合

- **WHEN** 祖先声明 `scale(2, 0.5)` 或 `rotate(90deg)`，子节点声明自身缩放与显式/缺省原点
- **THEN** 子节点 `local_to_final` 先应用自身变换再应用祖先仿射，最终多边形与命中区域精确符合组合结果，且正常流尺寸、flex、滚动范围/偏移、粘性输入及绝对/固定包含块均保持不变

#### Scenario: 负缩放、零缩放与固定隔离

- **WHEN** 节点声明负缩放或任一轴零缩放，并分别位于有、无有效 transform 祖先的固定路径中
- **THEN** 负缩放保持精确反射多边形，零缩放形成奇异仿射；无有效 transform 祖先的固定节点重置祖先缩放链、滚动与裁剪，有候选项时消费未缩放包含块并只作用于最终仿射

### Requirement: 精确凸裁剪、可见性、显示命中与交互（版本 1.16）
节点 `clip_polygon` SHALL 为视口与所有有效祖先裁剪的精确凸交集，节点自身 overflow 只裁剪后代；`overflow-clip-margin` SHALL 先在本地 Clip 轴扩展，再随节点/祖先 `Affine2D` 变换并与继承凸多边形精确求交。`clip_rect` SHALL 始终是 `clip_polygon` 的保守 AABB/scissor，不得代替裁剪真值。`visible` SHALL 要求本地宽高为正、仿射非奇异、`border_polygon` 与 `clip_polygon` 的交集具有正面积，不得以旋转后 AABB 相交判定。显示列表 SHALL 消费 `local_border_box`、`local_to_final` 和精确 `Clip`，圆角半径与描边宽度在局部空间定义并随缩放和旋转变形；命中测试 SHALL 先检查精确 `clip_polygon`，再通过逆仿射映射到局部 `border_box`，奇异矩阵不可命中。CPU/GPU、显示与无窗口交互 SHALL 消费同一最终真值和 `stacking_order`。

#### Scenario: 旋转与非均匀缩放的精确裁剪和可见性

- **WHEN** 旋转祖先以 `overflow: clip`、局部裁剪边距和非均匀缩放裁剪后代，查询 AABB 角外但位于旋转多边形内的点及反向区域
- **THEN** `clip_polygon` 与祖先凸多边形精确相交，`clip_rect` 仅为保守 AABB；`visible`、显示命令与命中仅接受精确裁剪内且反仿射后位于本地边框盒内的区域，AABB 角外点不误命中

#### Scenario: 局部圆角描边与双后端一致

- **WHEN** 含缩放、负缩放、旋转、圆角与描边宽度的同一显示列表分别交给 CPU 与 GPU，并执行无窗口命中重放
- **THEN** 圆角与描边随局部仿射旋转或非均匀变形，CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，零缩放或不可逆命令无可见输出且不可命中

### Requirement: 版本 1.16 兼容迁移、数值安全与验证边界（版本 1.16）
程序化 `Translate` 与原点非有限分量 SHALL 归零、`Scale` 非有限分量 SHALL 归 `1.0`、`Rotate` 非有限角度 SHALL 归 `0.0`，有限极端值 SHALL 钳制到安全范围；仿射组合、逆变换、点映射、凸求交与 AABB SHALL 使用 `f64` 中间精度，公开结果有限、负零归零、宽高非负且无 panic。相同输入重复布局 SHALL 产生相同几何、裁剪、可见性、层叠、显示命令与命中。`Clip` 的 `Copy -> Clone` 迁移、`Clip::new(rect)` 兼容、`LayoutNode` 局部/仿射/多边形字段以及“显示命令不等于最终 `border_box`、圆角/描边随仿射变形”的 1.15 断言迁移 SHALL 明确记录。实现 SHALL 更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 `1.16`，保留 `skew`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局、新依赖、`unsafe`、JIT 与 tracing GC 为非目标。

#### Scenario: 非有限值、零缩放与重复布局确定

- **WHEN** 注入非有限或极端缩放/原点/旋转值、零缩放、负缩放、零视口与嵌套裁剪并连续布局两次
- **THEN** 所有公开仿射、多边形、AABB、裁剪与可见字段有限且负零归零，无 panic，两次布局、显示与命中结果逐项一致

#### Scenario: 旧无变换基线与 1.16 文档证据

- **WHEN** 回归无 transform、单位仿射和 `Clip::new(rect)` 场景，并核对语言、几何、架构、蓝图与验证文档
- **THEN** 旧几何、裁剪、显示与像素基线不回归；文档准确记录 1.16 仿射/旋转/局部 SDF、旧断言迁移、真实验证命令结果及全部剩余非目标
