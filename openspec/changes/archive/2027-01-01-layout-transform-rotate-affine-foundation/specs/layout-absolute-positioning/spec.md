# layout-absolute-positioning Specification

## REMOVED Requirements

### Requirement: Position::Absolute 公开并保持样式级联
**Reason**: 1.16 保留 Position 与样式级联，同时将有效 transform、精确几何、凸裁剪和显示命中的接口与语义升级至受限仿射。
**Migration**: 改用下方“Position::Absolute 公开、流外布局与源树不变量（版本 1.16）”。

### Requirement: style! 编译期接受 position: absolute
**Reason**: `style!` 保留 position: absolute 编译期解析，并补充 rotate 与精确 transform-origin 映射及完整拒绝矩阵。
**Migration**: 改用下方“Position::Absolute 公开、流外布局与源树不变量（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: 绝对节点脱离父级正常流并保留源树关系
**Reason**: 流外身份与源树关系保持，最终仿射不得回写流布局、树关系或稳定标识。
**Migration**: 改用下方“Position::Absolute 公开、流外布局与源树不变量（版本 1.16）”。

### Requirement: 绝对定位尺寸按包含块约束求解
**Reason**: 尺寸求解继续保持未缩放规则，包含块候选覆盖 Translate/Scale/Rotate，但其最终视觉形状改由精确仿射产生。
**Migration**: 改用下方“绝对包含块、尺寸与未缩放 inset/margin 求解（版本 1.16）”。

### Requirement: 绝对定位原点按锚定侧与 margin 求解
**Reason**: 锚定侧、margin 与确定性单轴原点求解保持未缩放，不读取祖先或自身最终仿射。
**Migration**: 改用下方“绝对包含块、尺寸与未缩放 inset/margin 求解（版本 1.16）”。

### Requirement: 非有限 inset 与极端绝对包含块几何保持有限确定
**Reason**: 数值安全扩展到非有限/极端 transform、旋转、仿射逆、凸求交与 AABB，公开结果必须有限且确定。
**Migration**: 改用下方“数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

### Requirement: 缺省绝对定位兼容、双后端一致与架构红线
**Reason**: 缺省绝对定位兼容与双后端一致保持，但显示契约新增 Affine2D、精确 Clip 与 GPU 精确半平面/storage buffer。
**Migration**: 改用下方“精确显示命中、层叠、数值安全与双后端（版本 1.16）”。

### Requirement: 最近定位祖先或有效 transform/Scale 祖先或视口定义未缩放绝对包含块（版本 1.15）
**Reason**: 候选扩展至 Rotate（含零角度），并明确节点自身与 transform-origin 非候选，同时沿用最近定位祖先优先规则。
**Migration**: 改用下方“绝对包含块、尺寸与未缩放 inset/margin 求解（版本 1.16）”。

### Requirement: 绝对节点后代布局与条件隔离保持未缩放累计不变量（版本 1.15）
**Reason**: 绝对子树不享受固定节点的祖先重置；其最终视觉沿有效 transform 祖先精确仿射链传播，未缩放布局和树不变量保持。
**Migration**: 改用下方“绝对包含块、尺寸与未缩放 inset/margin 求解（版本 1.16）”。

### Requirement: 缩放后最终几何统一驱动裁剪、可见性、显示与原子层叠命中（版本 1.15）
**Reason**: 最终真值改为局部几何、精确仿射、凸多边形与精确凸裁剪，可见性要求正面积交集，命中逆仿射到局部边框盒。
**Migration**: 改用下方“精确显示命中、层叠、数值安全与双后端（版本 1.16）”。

### Requirement: 绝对定位按 z-index 与有效 transform/Scale 条件建立或参与层叠上下文（版本 1.15）
**Reason**: 有效 transform 判定统一覆盖 Translate/Scale/Rotate（含零值），绝对定位自身不自动建立上下文，显示与命中共享最终顺序。
**Migration**: 改用下方“精确显示命中、层叠、数值安全与双后端（版本 1.16）”。

### Requirement: 文档与蓝图记录版本 1.15 绝对定位迭代边界
**Reason**: 文档、蓝图、验证与归档目标升级至 1.16，并须记录精确仿射、凸裁剪、局部 SDF、Clip 和陈述迁移。
**Migration**: 改用下方“版本 1.16 数值安全、迁移与文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: Position::Absolute 公开、流外布局与源树不变量（版本 1.16）
系统 SHALL 保留公开 `Position::Absolute`、逐字段样式级联和 `style!` 编译期 `position: absolute` 解析。绝对节点 SHALL 脱离父级正常流，不影响普通兄弟分配，同时保留稳定 ID、源树父子关系、`source_path` 与显式定位元数据。`style!` SHALL 保持 position/inset/margin 与 translate/scale/transform-origin 编译期映射，并接受严格 `rotate(<angle>deg)`；非法 position/inset/角度单位/多函数 transform 必须在编译期失败，不得引入运行期 CSS 解析器。自身或祖先最终仿射 MUST NOT 写回正常流、尺寸、树关系、来源路径、滚动范围/偏移或粘性求解输入。

#### Scenario: 绝对节点脱离流但保留源树

- **WHEN** 父容器同时包含普通流兄弟和 `position: absolute` 节点，并改变该节点或祖先的 translate/scale/rotate
- **THEN** 绝对节点不占据普通流空间，源树关系与稳定标识保持不变，普通兄弟布局和节尺寸不因最终仿射改变

#### Scenario: 编译期绝对定位样式

- **WHEN** `style!` 声明合法 absolute、inset、margin 与 `rotate(-0.5deg)`，或尝试非法位置/变换语法
- **THEN** 合法声明展开为确定公开样式和 `Transform::Rotate`，非法声明在编译期失败并给出 position/inset/transform 诊断

### Requirement: 绝对包含块、尺寸与未缩放 inset/margin 求解（版本 1.16）
绝对定位包含块 SHALL 取最近满足 `Position != Static` 或原始 `Style.transform.is_some()` 的祖先的未缩放 `content_box`，无此类祖先时回退目标视口；有效 transform 覆盖 `Translate`、`Scale`、`Rotate`（含零平移、零缩放和 `rotate(0deg)`），不得由归一化字段反推。节点自身 transform MUST NOT 作为自身包含块，单独 `transform-origin` 不是候选，自身 `Position::Absolute` 不改变自身包含块选择。系统 SHALL 继续按未缩放包含块、inset、百分比尺寸、自动尺寸、宽高与 margin 的确定性单轴规则求解尺寸和原点，随后才在最终视觉阶段叠加节点与祖先的 `parent ∘ own` 精确仿射。包含块、inset、尺寸、margin、正常流、flex、滚动/粘性输入与绝对后代未缩放累计 MUST NOT 读取任何最终仿射。

#### Scenario: 最近定位祖先与有效 transform 祖先优先

- **WHEN** 绝对节点位于普通流父级内，外层祖先是 `Position::Relative`、内层祖先是 `rotate(90deg)`，另有仅 `transform-origin` 的祖先
- **THEN** 取最近满足定位或有效 transform 的祖先未缩放 `content_box`，transform-origin 祖先不成为候选；尺寸和锚定侧按该未缩放盒求解

#### Scenario: 旋转/非均匀缩放祖先不影响尺寸求解

- **WHEN** 仅修改包含块祖先的 rotate、非均匀 scale、translate 或 origin，保持其未缩放尺寸和其他样式不变
- **THEN** 绝对节点的包含块尺寸、inset 解、margin、自动尺寸和源树不变量逐项不变，只有最终仿射、精确多边形、裁剪、显示与命中结果变化

### Requirement: 绝对子树传播、条件隔离与精确裁剪（版本 1.16）
绝对节点及其普通/绝对后代 SHALL 沿节点自身与祖先精确 `Affine2D` 链传播，满足 `parent ∘ own`；与固定节点不同，绝对子树 MUST NOT 因祖先缺少 transform 而重置滚动、相对/粘性位移、仿射或裁剪，其视觉结果继续受有效祖先裁剪与滚动基准影响。`overflow-clip-margin` SHALL 先在本地 Clip 轴扩展再随仿射变换并与继承凸多边形求交；每个节点 `clip_polygon` SHALL 为视口与所有有效祖先裁剪的精确凸交集，节点自身 overflow 只裁剪后代，`clip_rect` 仅作保守最终 AABB/scissor。`visible` SHALL 要求本地宽高为正、仿射非奇异且边框与精确裁剪交集具有正面积，禁止使用旋转 AABB 代替。绝对节点 SHALL 在显式整数 `z-index` 或原始有效 transform 条件下建立或参与层叠上下文，`position: absolute` 自身不自动建立；原子上下文中后代不得逃逸。

#### Scenario: 绝对子树消费祖先滚动与精确仿射

- **WHEN** 可滚动且旋转的祖先包含绝对节点，绝对节点内部再包含绝对后代，且祖先声明 overflow 与 Clip 边距
- **THEN** 滚动偏移先进入未缩放基准，祖先仿射和本地扩展的 Clip 边距随后进入最终凸裁剪；绝对节点不重置祖先滚动、位移、仿射或裁剪，后代逐层求交得到精确 `clip_polygon`

#### Scenario: 绝对节点的层叠身份

- **WHEN** 两个重叠绝对节点分别为 `z-index: auto` 与显式整数，第三节点由 `rotate(0deg)` 触发原子上下文并包含正负 z-index 后代
- **THEN** Auto 绝对节点不自动建立上下文，显式整数与有效 transform 建立上下文；第三节点原子参与父级排序，其内部后代不逃逸，显示与命中共享最终顺序

### Requirement: 精确显示命中、层叠、数值安全与双后端（版本 1.16）
绝对节点的显示列表 SHALL 消费 `local_border_box`、`local_to_final`、局部空间圆角/描边与精确继承 `Clip`，不得假设命令矩形等于最终 `border_box`；`DisplayList` 既有辅助方法以单位矩阵保持签名兼容。命中 SHALL 按最终 `stacking_order` 逆序先检查精确 `clip_polygon`，再用逆仿射映射到本地边框盒，不可逆矩阵、零宽高或零缩放轴不可命中。CPU 与 GPU SHALL 消费同一显示契约并使用共享逆仿射局部 SDF 与精确凸半平面，GPU scissor 仅作保守优化，变长半平面通过只读 storage buffer 提供，不可逆命令跳过。仿射、逆、凸求交与 AABB SHALL 使用 `f64` 中间精度、有限检查与安全归一，公开结果有限、负零归零且无 panic；重复布局、显示与命中 SHALL 逐项确定。

#### Scenario: 旋转绝对节点精确显示与命中

- **WHEN** 对含旋转、非均匀缩放、负缩放和精确裁剪的绝对子树查询旋转 AABB 角外点及精确多边形内点
- **THEN** 显示不溢出精确裁剪，角外点不误命中，精确裁剪内且反仿射后位于本地边框盒内的点按最终层叠顺序命中

#### Scenario: CPU/GPU 与奇异命令一致

- **WHEN** CPU 与 GPU 渲染同一含绝对子树、旋转凸裁剪、局部圆角描边、零缩放和不可逆命令的显示列表
- **THEN** 两后端在既有容差内一致且顺序相同，不可逆或奇异命令不渲染也不可命中，旧无 transform 基线不回归

### Requirement: 版本 1.16 数值安全、迁移与文档证据（版本 1.16）
绝对定位 SHALL 对非有限/极端 transform 与原点采用 Translate/原点归零、Scale 归 `1.0`、Rotate 归 `0.0` 与有限值钳制，并以 `f64` 中间精度计算尺寸、锚定侧、仿射、逆、凸求交和 AABB；零视口、奇异矩阵、零/负缩放、极端嵌套与重复布局 MUST NOT 产生 `NaN`/无穷/panic，公开结果负零归零且确定。`Clip` 从 `Copy` 迁移为仅 `Clone`、保留 `Clip::new(rect)`，`LayoutNode` 公开局部几何/仿射/多边形字段，1.15 绝对定位的缩放 AABB 与屏幕恒定描边/圆角断言 SHALL 显式迁移，旧无 transform 基线 MUST NOT 回归。实现 SHALL 完成 ECC Rust 与安全审查，更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 1.16，记录真实命令结果与全部剩余非目标。

#### Scenario: 极端绝对几何确定且无 panic

- **WHEN** 注入非有限/极端 inset、包含块、原点、零/负缩放、旋转、奇异矩阵和零视口并连续布局两次
- **THEN** 包含块、尺寸、仿射、多边形、AABB、裁剪、可见和命中结果有限、负零归零且两次逐项一致，无 panic

#### Scenario: 1.16 文档与迁移证据

- **WHEN** 对照规格检查绝对定位测试迁移与语言、几何、架构、蓝图和验证文档
- **THEN** 文档准确记录精确仿射传播、未缩放包含块、凸裁剪、局部 SDF、`Clip`/显示迁移、双后端结果与全部剩余非目标
