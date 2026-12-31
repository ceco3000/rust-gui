# layout-overflow-clip Specification

## REMOVED Requirements

### Requirement: Overflow::Clip 与 overflow-clip-margin 公开并逐字段级联（版本 1.15）
**Reason**: `Overflow::Clip` 与 `overflow-clip-margin` 继续公开级联，但 `Clip` 升级为携带保守 AABB 与精确凸多边形的仅 `Clone` 类型。
**Migration**: 改用下方“Clip 公开精确凸多边形模型与构造兼容（版本 1.16）”。

### Requirement: style! 编译期解析 clip、overflow-clip-margin 与受限 transform（版本 1.15）
**Reason**: 编译期语法需同时支持受限 `rotate(<angle>deg)` 并保留 overflow/overflow-clip-margin/translate/scale/origin 的完整解析与拒绝矩阵。
**Migration**: 改用下方“overflow-clip-margin 与精确 Clip 裁剪语义（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: overflow-clip-margin 仅扩展有效 Clip 轴并先本地扩展再缩放（版本 1.15）
**Reason**: 本地轴向扩展后不再只做轴对齐缩放，而须随节点与祖先仿射变换，再与继承凸多边形精确求交。
**Migration**: 改用下方“overflow-clip-margin 与精确 Clip 裁剪语义（版本 1.16）”。

### Requirement: Clip 保留完整布局几何并以缩放后最终几何统一驱动显示与命中（版本 1.15）
**Reason**: `Clip` 现在显式保存 `rect` 与 `polygon`，完整布局几何继续保留在 `LayoutNode` 局部字段，显示与命中统一消费精确多边形与逆仿射。
**Migration**: 改用下方“Clip 公开精确凸多边形模型与构造兼容（版本 1.16）”及“精确几何驱动显示命中、数值安全与双后端（版本 1.16）”。

### Requirement: overflow clip 保持静态非滚动身份且不建立层叠上下文（版本 1.15）
**Reason**: 静态非滚动身份与独立上下文规则保持不变，并须明确有效 transform 包含 `Rotate`（含零角度）。
**Migration**: 改用下方“overflow-clip-margin 与精确 Clip 裁剪语义（版本 1.16）”。

### Requirement: Clip 按有效 transform/Scale 祖先未缩放 content_box 组合定位、视口与条件固定隔离（版本 1.15）
**Reason**: 有效 transform 候选扩展至 `Rotate`，祖先仍提供未缩放 `content_box`，但其最终视觉改为精确仿射与凸裁剪；固定重置规则保持不变。
**Migration**: 改用下方“overflow-clip-margin 与精确 Clip 裁剪语义（版本 1.16）”。

### Requirement: 五变体兼容、条件固定、数值安全与双后端一致（版本 1.15）
**Reason**: 五变体与条件固定兼容保持，数值安全和双后端一致性扩展至精确半平面裁剪、局部 SDF、扩展 uniform 与只读 storage buffer。
**Migration**: 改用下方“精确几何驱动显示命中、数值安全与双后端（版本 1.16）”。

### Requirement: 文档与验证证据记录版本 1.15 overflow clip 迭代边界
**Reason**: 文档与验证目标升级至 1.16，并须记录 `Clip` 的 `Copy -> Clone`、显示命令局部几何/仿射与 GPU storage buffer 变化。
**Migration**: 改用下方“版本 1.16 数值安全、迁移与文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: Clip 公开精确凸多边形模型与构造兼容（版本 1.16）
`rgui_graphics_core` SHALL 将 `Clip` 定义为 `{ rect: Rect, polygon: ConvexPolygon }` 并刻意从 `Copy` 迁移为仅 `Clone`，保留 `Debug + Clone + PartialEq`。`rect` SHALL 是精确裁剪多边形的保守最终 AABB/scissor 提示，`polygon` SHALL 是精确凸裁剪真值；任何显示、命中或可见性路径 MUST NOT 以 `rect` 代替 `polygon`。`Clip::new(rect)` SHALL 保持构造调用兼容并由矩形生成精确多边形，`Clip::from_polygon(rect, polygon)` SHALL 供布局与变换管线构造并校验保守 AABB 语义；既有按值复制调用点 SHALL 迁移为 `.clone()`，`FillRect`/`StrokeRect` 与显示列表辅助方法保持可用。

#### Scenario: 矩形构造与精确多边形构造

- **WHEN** 分别调用 `Clip::new(rect)` 与 `Clip::from_polygon(rect, polygon)`，并读取 `rect` 与 `polygon`
- **THEN** 前者生成与矩形等价的精确凸多边形，后者的 `rect` 为多边形保守 AABB/scissor；裁剪真值由 `polygon` 表达

#### Scenario: 调用点按 Clone 迁移

- **WHEN** 编译传递 `Clip` 或克隆后同时用于显示命令与命中查询的调用点
- **THEN** 调用点显式使用 `.clone()` 且保留 `PartialEq` 比较；不再依赖 `Copy` 或 `const` 构造

### Requirement: overflow-clip-margin 与精确 Clip 裁剪语义（版本 1.16）
`Overflow::Clip`、`Style.overflow_clip_margin` 与 `style!` 编译期五个 overflow 关键字 SHALL 保持公开、逐字段级联和完整非法语法拒绝；`overflow-clip-margin` SHALL 只作用于有效 `Clip` 轴。实际裁剪边距 SHALL 先在节点本地未缩放 Clip 轴扩展，再随节点自身与祖先 `Affine2D` 变换，最后与视口及有效祖先凸裁剪多边形精确求交；负值或非法边距 SHALL 沿用既有安全归一规则且不污染布局。`overflow: clip` SHALL 保持静态非滚动身份且不建立层叠上下文；有效 transform（含 `Translate`、`Scale`、`Rotate` 与零值）继续参与未缩放包含块候选和原子层叠上下文。固定子树在无有效 transform 祖先时 SHALL 重置祖先滚动、相对/粘性位移、继承仿射和裁剪；有候选时 SHALL 消费祖先精确仿射与凸裁剪。

#### Scenario: 本地扩展后旋转与裁剪交集

- **WHEN** 旋转祖先声明 `overflow: clip` 和非零 `overflow-clip-margin`，后代部分越界
- **THEN** 先沿祖先本地 Clip 轴扩展，再映射到最终世界并与其他裁剪多边形精确求交；后代 `clip_polygon` 符合扩展后的旋转凸区域，`clip_rect` 仅作保守 AABB

#### Scenario: Clip 非滚动、条件固定与包含块

- **WHEN** Clip 节点处于滚动布局、固定节点路径或带 `rotate(0deg)` 的祖先链中
- **THEN** Clip 节点不被视为滚动容器或层叠上下文；其未缩放 `content_box` 可作为有效 transform 候选，固定节点按是否存在有效 transform 祖先决定重置或消费精确最终仿射与裁剪

### Requirement: 精确几何驱动显示命中、数值安全与双后端（版本 1.16）
节点 `clip_polygon` SHALL 统一驱动 `visible`、显示列表、命中测试、无窗口交互与滚轮目标判定；`visible` SHALL 要求精确边框与精确裁剪交集具有正面积。命中测试 SHALL 先检查精确 `clip_polygon`，再用 `local_to_final.inverse()` 映射到本地 `local_border_box`，奇异矩阵或零缩放轴不可命中。显示命令 SHALL 使用 `local_border_box`、`local_to_final`、局部圆角/描边和精确 `Clip`，旧 `DisplayList` 辅助方法以单位矩阵保持签名兼容。CPU 与 GPU SHALL 从完整 `Clip.polygon` 生成精确半平面并在局部空间执行共享逆仿射 SDF，GPU scissor 仅作保守优化，变长半平面通过只读 storage buffer 提供；不可逆命令跳过渲染。数值计算 SHALL 使用 `f64` 中间精度、负零归零、有限极端值钳制，极端嵌套与重复布局无 panic 且逐项确定。

#### Scenario: 旋转 Clip 显示命中与双后端

- **WHEN** 对含旋转、非均匀缩放、局部扩展边距与精确多边形裁剪的显示列表执行 CPU/GPU 渲染和无窗口命中
- **THEN** AABB 角外区域不渲染也不命中，两后端在既有容差内一致，奇异或零缩放命令无输出且不可命中

#### Scenario: 极端 Clip 与重复布局

- **WHEN** 注入非有限/极端边距、零/负缩放、奇异仿射、零视口和嵌套旋转裁剪并连续布局两次
- **THEN** 所有公开 `Clip`、多边形、AABB、可见字段有限、负零归零且两次结果一致，无 panic

### Requirement: 版本 1.16 数值安全、迁移与文档证据（版本 1.16）
实现 SHALL 明确记录 `Clip` 失去 `Copy`、保留 `Clip::new(rect)` 与 `from_polygon` 的兼容迁移，以及 1.15“裁剪使用单个轴对齐矩形”和“缩放保持圆角/描边不变”断言向精确多边形、局部几何与局部 SDF 的迁移；旧无 transform、单位仿射和 `Clip::new(rect)` 场景 MUST NOT 回归。文档 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 6.1/6.4 与成熟度/版本表、`docs/verification.md` 至 1.16，记录真实验证命令结果、GPU uniform/storage 变更与全部剩余非目标，包括 `skew`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局、新依赖、`unsafe`、JIT 与 tracing GC。

#### Scenario: 旧 Clip 基线与迁移文档

- **WHEN** 回归无 transform、单位仿射与 `Clip::new(rect)` 旧场景并核对迁移说明
- **THEN** 旧裁剪、显示与像素基线不回归，文档明确说明 `Clone` 迁移、精确多边形真值与 1.15 旧断言变化

#### Scenario: 1.16 文档记录真实验证

- **WHEN** 实现完成后对照规格检查语言、几何、架构、蓝图与验证文档
- **THEN** 文档准确记录精确 `Clip`、本地扩展后仿射、显示/命中真值、双后端半平面结果与真实命令证据，同时保留所有非目标
