# layout-per-axis-overflow Specification

## REMOVED Requirements

### Requirement: 公开逐轴 Overflow 字段并保持 1.15 兼容投影与 transform 存在性
**Reason**: 逐轴公开字段与兼容投影保持，但有效 transform 与裁剪真值扩展到 `Rotate`、精确仿射和精确凸多边形。
**Migration**: 改用下方“逐轴 Overflow 公开与级联兼容（版本 1.16）”。

### Requirement: 单条 Style 逐轴解析且边距、transform 与原点独立（版本 1.15）
**Reason**: 单条样式独立解析继续保持，并须与新增 rotate、精确仿射及 overflow-clip-margin 规则协同。
**Migration**: 改用下方“逐轴 Overflow 公开与级联兼容（版本 1.16）”。

### Requirement: 跨规则逐轴级联保持声明顺序与 transform/原点存在性（版本 1.15）
**Reason**: 级联顺序和原始 transform 存在性判定保持，但有效 transform 覆盖 Translate/Scale/Rotate（含零值）。
**Migration**: 改用下方“逐轴 Overflow 公开与级联兼容（版本 1.16）”。

### Requirement: style! 编译期逐轴溢出折叠并映射 Translate/Scale/原点（版本 1.15）
**Reason**: `style!` 还需编译期接受受限 rotate，并保持逐轴 overflow、边距与 transform-origin 的完整拒绝矩阵。
**Migration**: 改用下方“逐轴 overflow 与单函数 transform 编译期映射（版本 1.16）”。

### Requirement: 五变体逐轴语义、有效 transform/Scale 上下文与条件固定隔离（版本 1.15）
**Reason**: 有效 transform 扩展至 Rotate，条件固定隔离继续基于原始存在性，裁剪结果改由精确仿射凸多边形表达。
**Migration**: 改用下方“五变体逐轴语义与未缩放布局隔离（版本 1.16）”及“精确逐轴凸裁剪、条件固定与显示命中（版本 1.16）”。

### Requirement: 逐轴滚动范围、归一化与嵌套累计不读取 transform/Scale（版本 1.15）
**Reason**: 滚动范围和偏移仍只读取未缩放布局，不得读取自身或祖先的 Translate/Scale/Rotate/原点仿射。
**Migration**: 改用下方“五变体逐轴语义与未缩放布局隔离（版本 1.16）”。

### Requirement: 最终逐轴裁剪、条件固定与有效 transform/Scale 祖先合成唯一 clip_rect（版本 1.15）
**Reason**: 最终结果不再以单个轴对齐 `clip_rect` 为精确真值，而由逐轴本地半平面变换后与继承 `ConvexPolygon` 求交，`clip_rect` 仅作保守 AABB。
**Migration**: 改用下方“精确逐轴凸裁剪、条件固定与显示命中（版本 1.16）”。

### Requirement: 滚轮逐轴选择可滚动祖先并消费 1.15 最终缩放几何（版本 1.15）
**Reason**: 滚轮仍逐轴选择可滚动祖先，但须消费 1.16 精确裁剪、逆仿射命中与有效 transform 条件固定结果。
**Migration**: 改用下方“精确逐轴凸裁剪、条件固定与显示命中（版本 1.16）”。

### Requirement: sync 以任一可滚动轴保留 source_path 键并反映 1.15 布局（版本 1.15）
**Reason**: `sync` 以任一可滚动轴保留 `source_path` 键的不变量保持，但结果和裁决须反映 1.16 最终精确几何。
**Migration**: 改用下方“精确逐轴凸裁剪、条件固定与显示命中（版本 1.16）”。

### Requirement: 逐轴溢出数值安全、条件固定与双后端一致（版本 1.15）
**Reason**: 数值安全与双后端一致性扩展到旋转、仿射、凸半平面、局部 SDF 和 GPU storage buffer。
**Migration**: 改用下方“数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

### Requirement: 文档与验证证据记录版本 1.15 逐轴溢出边界
**Reason**: 文档与验证证据目标升级至 1.16，并须记录精确逐轴凸裁剪和旧轴对齐裁剪断言迁移。
**Migration**: 改用下方“数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: 逐轴 Overflow 公开与级联兼容（版本 1.16）
系统 SHALL 保留公开 `Overflow::{Visible, Hidden, Clip, Scroll, Auto}`、`Style.overflow_x`、`Style.overflow_y`、兼容 `Style.overflow` 投影以及对应 `LayoutNode` 字段。单条样式 SHALL 独立解析逐轴 overflow、`overflow-clip-margin`、`transform` 与 `transform-origin`；跨规则级联 SHALL 保持声明顺序和逐字段语义，兼容简写仅在未被子属性覆盖时投影到两轴，单独声明 `transform-origin` MUST NOT 改变 `Style.transform.is_some()`。有效 transform SHALL 覆盖 `Translate`、`Scale`、`Rotate`（含零平移、零缩放、零角度、负缩放与非均匀缩放），用于层叠上下文、包含块候选和固定条件隔离，且不得由归一化后的 `LayoutNode` 字段反推。

#### Scenario: 逐轴级联与 transform 存在性独立

- **WHEN** 跨多条规则依次声明 overflow 简写、单轴子属性、`transform-origin` 与 `rotate(0deg)`
- **THEN** 最终 x/y 溢出按声明顺序和字段优先级确定，原点独立保留；只有 transform 声明使 `Style.transform.is_some()` 为真，显式零角度仍保持有效身份

#### Scenario: 公开兼容投影与原始字段一致

- **WHEN** 分别以简写和显式两轴声明可见、隐藏、Clip、Scroll、Auto 组合并读取公开字段
- **THEN** 五变体均可独立表达，兼容投影与逐轴字段一致，缺省配置保持 1.15 兼容默认值

### Requirement: 逐轴 overflow 与单函数 transform 编译期映射（版本 1.16）
`style!` SHALL 在编译期保持五个 overflow 关键字、逐轴简写折叠、`overflow-clip-margin`、`transform-origin` 与 `translate`/`scale` 映射，并新增严格 `rotate(<angle>deg)` 编译期解析与 `Transform::Rotate { degrees }` 映射。编译器 MUST 拒绝裸角度数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、非有限值、错误大小写、多函数 transform、额外 token 与畸形声明，诊断 SHALL 包含对应 `overflow`/`transform`/`rotate` 语境。合法角度 SHALL 归一化到 `(-180, 180]`、负零归零，程序化非有限角度归零，0/±90/±180 使用精确矩阵值；编译后 MUST NOT 引入运行期 CSS 解析器。

#### Scenario: 合法逐轴样式与 rotate 编译期展开

- **WHEN** 在一条 `style!` 中声明逐轴 overflow、Clip 边距、显式 `transform-origin` 与 `rotate(+90deg)` 或 `scale(2, -0.5)`
- **THEN** 展开为确定公开字段与 `Transform::Rotate`/`Transform::Scale`，边距、原点与 overflow 互不覆盖；角度落入规范范围且矩阵常量精确

#### Scenario: 非法溢出与变换在编译期失败

- **WHEN** 尝试编译未知 overflow 关键字、非法逐轴值、非法边距、`rotate(45)`、其他角度单位、多函数 transform 或额外 token
- **THEN** 编译失败并给出可测试诊断，不生成降级值、运行期解析回退或不完整布局节点

### Requirement: 五变体逐轴语义与未缩放布局隔离（版本 1.16）
`Visible`、`Hidden`、`Clip`、`Scroll` 与 `Auto` SHALL 在每一轴独立执行既有语义：`Visible` 不在该轴裁剪，`Hidden` 裁剪且不滚动，`Clip` 裁剪且保持静态非滚动，`Scroll`/`Auto` 裁剪并提供该轴滚动身份，`Clip` MUST NOT 成为滚动容器。逐轴滚动范围、归一化、嵌套累计和滚动偏移 SHALL 仅由未缩放布局、容器尺寸与后代几何确定，MUST NOT 读取自身或祖先的 `Translate`、`Scale`、`Rotate`、`transform_origin` 或最终仿射。有效 transform（含零值）SHALL 继续建立原子层叠上下文并作为未缩放包含块候选；`overflow` 与 `transform_origin` 单独声明不建立层叠上下文。无有效 transform 祖先的固定子树 SHALL 重置祖先滚动、位移、仿射与裁剪，有候选时消费未缩放包含块与最终精确视觉结果；正常流、flex、尺寸、包含块、粘性输入和源树关系 MUST NOT 被仿射回写。

#### Scenario: 五变体逐轴身份与滚动隔离

- **WHEN** 同一容器的 x 轴设为 `scroll`/`auto`、y 轴设为 `hidden`/`clip`/`visible`，并叠加祖先旋转、非均匀缩放与滚动偏移
- **THEN** 仅可滚动轴具有滚动身份和归一化范围，Clip 轴不滚动；滚动范围、偏移和嵌套累计逐项不受任何仿射影响

#### Scenario: 逐轴溢出与粘性/固定条件组合

- **WHEN** 粘性节点或无有效 transform 祖先的固定节点位于逐轴滚动与 Clip 容器内，并叠加上方旋转祖先
- **THEN** 粘性位移仍在未缩放输入求解；固定节点在无有效 transform 祖先时重置滚动、位移、仿射与裁剪，有候选时按未缩放包含块求解并消费精确最终仿射

### Requirement: 精确逐轴凸裁剪、条件固定与显示命中（版本 1.16）
对每个非 `Visible` 轴，系统 SHALL 在节点本地未缩放坐标系构造相应裁剪边半平面或 Clip 扩展轴，再通过节点自身与祖先 `Affine2D` 变换为最终世界空间凸约束，并与视口及所有有效祖先裁剪的精确 `ConvexPolygon` 求交得到唯一 `clip_polygon`；节点自身 overflow 只裁剪后代。`clip_rect` SHALL 是 `clip_polygon` 的保守最终 AABB/scissor，不得作为精确裁剪真值。`visible` SHALL 要求本地宽高为正、仿射非奇异且边框与精确裁剪交集具有正面积；命中 SHALL 先查精确 `clip_polygon` 再逆仿射到局部边框盒，奇异矩阵与零缩放轴不可命中。滚轮逐轴选择可滚动祖先、`sync` 以任一可滚动轴保留 `source_path` 键以及显示/交互重放 SHALL 统一消费 1.16 的最终精确几何、`visible` 与 `stacking_order`，不得使用旋转 AABB 近似。

#### Scenario: 逐轴本地裁剪随旋转求交

- **WHEN** 节点 x 轴 `clip`、y 轴 `hidden`，祖先与非均匀缩放叠加并包含越界后代
- **THEN** 两轴本地半平面随精确仿射映射后与继承凸多边形求交，后代 `clip_polygon` 精确反映交集，`clip_rect` 为保守 AABB；旋转 AABB 角外区域不显示也不命中

#### Scenario: 滚轮、sync 与条件固定消费最终真值

- **WHEN** 在旋转且逐轴可滚动的嵌套容器内执行滚轮、查询和 `sync`，其中包含固定节点和 Clip 节点
- **THEN** 滚轮按轴与最终精确命中/裁剪选择可滚动祖先，Clip 不被选中滚动，`sync` 对任一可滚动轴保留 `source_path` 键；固定节点按有效 transform 祖先存在性重置或消费精确结果

### Requirement: 数值安全、双后端与版本 1.16 文档证据（版本 1.16）
非有限 `Translate`/原点 SHALL 归零、`Scale` SHALL 归 `1.0`、`Rotate` SHALL 归 `0.0`，有限极端值 SHALL 钳制到安全范围；逐轴裁剪、仿射组合、逆变换、凸求交与 AABB SHALL 使用 `f64` 中间精度，公开结果有限、负零归零、宽高非负且无 panic。相同输入重复布局 SHALL 对逐轴溢出、滚动、粘性、固定、精确几何、显示与命中逐项确定。CPU 与 GPU SHALL 使用同一精确半平面与逆仿射局部 SDF，GPU scissor 仅作保守优化，变长半平面由只读 storage buffer 提供，不可逆命令跳过。实现 SHALL 迁移 1.15 单一 `clip_rect` 真值与轴对齐缩放断言，确保旧无 transform/单位仿射基线不回归，更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 1.16，完成 ECC Rust/安全审查并保留全部剩余非目标。

#### Scenario: 极端逐轴溢出重复布局与双后端

- **WHEN** 注入非有限/极端 transform、零/负缩放、零视口、极端边距与五变体逐轴组合，连续布局两次并交给 CPU/GPU
- **THEN** 所有公开值有限、负零归零且两次结果一致，无 panic；两后端在既有容差内一致，奇异命令不渲染也不命中

#### Scenario: 1.16 迁移与文档边界

- **WHEN** 核对逐轴溢出测试迁移与语言、几何、架构、蓝图、验证文档
- **THEN** 旧单一轴对齐 `clip_rect` 精确真值断言已迁移为精确凸交集与保守 AABB 区分，旧无变换基线不回归，文档记录真实命令结果与全部非目标
