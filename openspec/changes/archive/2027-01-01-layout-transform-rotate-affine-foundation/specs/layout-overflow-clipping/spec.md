# layout-overflow-clipping Specification

## REMOVED Requirements

### Requirement: Overflow 类型与 Style 字段公开并逐字段级联（版本 1.15）
**Reason**: 1.16 保留公开 `Overflow`/`Style` 字段与逐字段级联，但最终隐藏裁剪必须升级为精确凸多边形交集并覆盖新增 `Rotate`。
**Migration**: 改用下方“精确隐藏裁剪与条件固定边界（版本 1.16）”。

### Requirement: style! 编译期接受 overflow 与受限 transform 关键字（版本 1.15）
**Reason**: `style!` 还需接受受限 `rotate(<angle>deg)` 并拒绝完整非法角度矩阵，同时保留五变体 overflow 与 transform-origin 映射。
**Migration**: 改用下方“精确隐藏裁剪与条件固定边界（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: 嵌套隐藏祖先的有效裁剪区按缩放后最终边框逐层求交（版本 1.15）
**Reason**: 逐层求交从轴对齐 `Rect` 升级为精确最终凸多边形交集，AABB 仅作保守 scissor 提示。
**Migration**: 改用下方“overflow 精确裁剪、显示命中与无变换兼容（版本 1.16）”。

### Requirement: overflow hidden 只裁剪符合条件的非固定后代且 overflow/transform_origin 不创建层叠上下文（版本 1.15）
**Reason**: 有效 transform 扩展至 `Rotate` 并继续建立层叠上下文；overflow 与 transform-origin 的独立身份以及固定条件隔离保持不变。
**Migration**: 改用下方“精确隐藏裁剪与条件固定边界（版本 1.16）”。

### Requirement: 隐藏裁剪盒基于缩放后最终视觉边框盒并仅在无有效 transform 祖先时重置固定边界（版本 1.15）
**Reason**: 最终视觉边框改为精确多边形，保守 AABB 不再作为裁剪真值；固定节点仍仅在无有效 transform 祖先时重置祖先滚动、位移、仿射与裁剪。
**Migration**: 改用下方“精确隐藏裁剪与条件固定边界（版本 1.16）”。

### Requirement: 显示列表与命中测试共享缩放后有效裁剪几何与条件固定路径（版本 1.15）
**Reason**: 显示与命中统一消费 `clip_polygon`、保守 `clip_rect`、局部边框盒与逆仿射，禁止使用旋转后 AABB 近似。
**Migration**: 改用下方“overflow 精确裁剪、显示命中与无变换兼容（版本 1.16）”。

### Requirement: 缺省可见兼容、条件固定、数值安全与双后端一致（版本 1.15）
**Reason**: 数值安全、显示契约与双后端一致性扩展到精确仿射、凸裁剪半平面、局部 SDF 与 GPU storage buffer。
**Migration**: 改用下方“overflow 精确裁剪、显示命中与无变换兼容（版本 1.16）”及版本 1.16 数值安全要求。

### Requirement: 文档与验证证据记录版本 1.15 溢出裁剪迭代边界
**Reason**: 规格、实现和文档目标升级至 1.16，并须记录精确凸裁剪、`Clip` 迁移与旧 AABB 断言迁移。
**Migration**: 改用下方“版本 1.16 数值安全、确定性与文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: 精确隐藏裁剪与条件固定边界（版本 1.16）
系统 SHALL 保留 `Overflow` 与 `Style.overflow_x`/`overflow_y` 逐字段级联及 `style!` 五变体映射；单独 `transform_origin` 不构成有效 transform。`overflow: hidden` SHALL 在未缩放布局、滚动、相对/粘性位移及 `parent ∘ own` 仿射之后，只裁剪符合条件的非固定后代；后代 `clip_polygon` 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB。固定子树无有效 transform 祖先时重置祖先滚动、位移、仿射与裁剪，存在有效候选时消费其未缩放包含块与精确视觉结果；`overflow` 与 `transform_origin` 不建立层叠上下文，有效 transform（含零角度）仍建立上下文。

#### Scenario: 旋转与非均匀缩放祖先的嵌套隐藏裁剪

- **WHEN** 两层旋转或非均匀缩放祖先声明 `overflow: hidden` 并包含越界后代
- **THEN** 后代 `clip_polygon` 是双层精确最终边框凸多边形与视口的逐层交集，`clip_rect` 只是保守 AABB；旋转 AABB 的角外区域不进入可见或可命中区域

#### Scenario: 条件固定与 overflow 上下文身份

- **WHEN** 一个固定节点位于仅含 overflow、滚动、相对/粘性位移或 transform-origin 的祖先链中，另一个固定节点位于含 `rotate(0deg)` 或 `scale(0, 1)` 的有效 transform 祖先内
- **THEN** 前者重置祖先滚动、位移、仿射与隐藏裁剪，后者消费有效 transform 祖先的未缩放包含块、精确最终仿射与凸裁剪；overflow 与 transform-origin 均不创建层叠上下文

### Requirement: overflow 精确裁剪、显示命中与无变换兼容（版本 1.16）
`visible` SHALL 由精确本地边框多边形与精确 `clip_polygon` 的正面积交集决定，不得以旋转后 AABB 相交代替。显示列表 SHALL 消费 `local_border_box`、`local_to_final` 与精确继承 `Clip`；命中测试 SHALL 按最终 `stacking_order` 逆序，先检查精确 `clip_polygon`，再通过逆仿射映射到本地 `local_border_box`，不可逆矩阵、零宽高或零缩放轴节点不可命中。CPU 与 GPU SHALL 对同一凸裁剪半平面执行精确裁剪，GPU scissor SHALL 仅作 `clip_rect` 保守优化；无 transform、单位仿射和既有可见溢出基线 MUST NOT 回归。

#### Scenario: AABB 角外点不误可见或误命中

- **WHEN** 旋转祖先隐藏裁剪一个位于旋转 AABB 内但位于精确凸裁剪外的区域，并查询该区域与精确多边形内点
- **THEN** 角外区域不显示且不命中，精确裁剪内且反仿射后位于本地边框盒内的点按最终层叠顺序命中

#### Scenario: 双后端精确隐藏裁剪与旧基线

- **WHEN** CPU 与 GPU 渲染含旋转祖先隐藏裁剪、非均匀缩放和局部圆角描边的同一显示列表，并回归旧无 transform 隐藏裁剪场景
- **THEN** 两后端在既有容差内一致且不出现 AABB 角外溢出，旧无 transform/单位仿射显示与像素基线不回归

### Requirement: 版本 1.16 数值安全、确定性与文档证据（版本 1.16）
隐藏裁剪计算 SHALL 使用 `f64` 中间精度处理仿射、凸求交和 AABB，并遵守非有限 transform/原点安全归一、有限极端值钳制、负零归零与无 panic 规则。极端旋转、非均匀缩放、零缩放、奇异矩阵、零视口与深层嵌套下，公开几何、裁剪和可见性 SHALL 保持有限；相同输入重复布局 SHALL 逐项确定。实现 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 1.16，记录精确凸裁剪、`Clip` 从 `Copy` 迁移为 `Clone`、旧 AABB/显示断言迁移、真实命令结果及 `skew`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局等剩余非目标。

#### Scenario: 极端隐藏裁剪重复布局确定

- **WHEN** 对含非有限/极端 transform、零/负缩放、旋转原点、零视口和深层嵌套隐藏裁剪的视图连续布局两次
- **THEN** 所有公开仿射、多边形、AABB、裁剪与可见字段有限、负零归零且两次结果逐项一致，无 panic

#### Scenario: 文档准确记录 1.16 裁剪边界

- **WHEN** 对照变更规格核对语言、几何、架构、蓝图和验证文档
- **THEN** 文档移除隐藏裁剪以单一轴对齐 `Rect` 为真值及旋转 AABB 近似的旧表述，准确记录精确凸裁剪、局部空间 SDF 与全部剩余非目标
