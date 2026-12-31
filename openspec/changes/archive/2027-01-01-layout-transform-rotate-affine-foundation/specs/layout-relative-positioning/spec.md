# layout-relative-positioning Specification

## REMOVED Requirements

### Requirement: Position 与 Inset 公开、逐字段级联并保留 transform 存在性（版本 1.15）
**Reason**: Position/Inset 与 transform 存在性规则保持，但有效 transform 扩展至 `Rotate`，最终几何升级为局部几何、仿射与凸多边形。
**Migration**: 改用下方“Position、Inset 与原始 transform 存在性兼容（版本 1.16）”。

### Requirement: style! 编译期 position/inset 语法与 1.15 transform 映射
**Reason**: `style!` 保留 position/inset 编译期语法，并新增严格 rotate 与完整 transform-origin/拒绝矩阵。
**Migration**: 改用下方“style! position/inset 与 1.16 单函数 transform 映射（版本 1.16）”。

### Requirement: 相对偏移按方向、同轴优先级与未缩放包含块解析（版本 1.15）
**Reason**: 方向、同轴优先级和未缩放包含块解析规则保持不变，并须明确其发生在所有自身/祖先精确仿射之前。
**Migration**: 改用下方“相对偏移未缩放求解与仿射隔离（版本 1.16）”。

### Requirement: 相对定位视觉位移先于缩放链且不回写正常流与有效 transform 上下文（版本 1.15）
**Reason**: 相对位移升级为进入未缩放基准后参与 `parent ∘ own` 精确仿射链，不得写回正常流、flex、尺寸、滚动、粘性输入或包含块。
**Migration**: 改用下方“相对偏移未缩放求解与仿射隔离（版本 1.16）”。

### Requirement: LayoutNode 公开定位元数据、transform 字段与缩放后最终视觉几何（版本 1.15）
**Reason**: 公开字段保留定位元数据并扩展局部边框盒、仿射、精确多边形与保守 AABB，`border_box` 等不再是精确旋转形状。
**Migration**: 改用下方“精确最终几何、裁剪、显示命中与层叠（版本 1.16）”。

### Requirement: 缩放后最终视觉几何驱动逐轴裁剪、条件固定与可见性（版本 1.15）
**Reason**: 裁剪升级为精确凸多边形交集，可见性要求正面积交集，不可逆/零缩放轴不可见，禁止旋转 AABB 近似。
**Migration**: 改用下方“精确最终几何、裁剪、显示命中与层叠（版本 1.16）”。

### Requirement: 显示列表与命中统一消费缩放后最终几何与原子层叠顺序（版本 1.15）
**Reason**: 显示命令与命中升级为局部几何、仿射、局部空间 SDF、精确裁剪和逆仿射局部命中。
**Migration**: 改用下方“精确最终几何、裁剪、显示命中与层叠（版本 1.16）”。

### Requirement: 相对定位、z-index 与有效 transform/Scale 层叠规则组合（版本 1.15）
**Reason**: 有效 transform 判定覆盖 Translate/Scale/Rotate（含零值），相对定位自身不建立上下文，显示与命中共享最终 stacking_order。
**Migration**: 改用下方“精确最终几何、裁剪、显示命中与层叠（版本 1.16）”。

### Requirement: 非有限与极端偏移/缩放保持有限确定且不污染有效 transform 判定（版本 1.15）
**Reason**: 数值安全扩展到旋转、仿射逆、凸求交与 AABB，并要求公开结果有限、负零归零、无 panic 且重复确定。
**Migration**: 改用下方“数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

### Requirement: 缺省兼容、条件固定、缩放双后端一致与架构红线（版本 1.15）
**Reason**: 缺省兼容与双后端一致保持，但显示契约扩展为 Affine2D、精确 Clip、GPU 扩展 uniform 与只读 storage buffer。
**Migration**: 改用下方“数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

### Requirement: 文档与蓝图记录版本 1.15 相对定位迭代边界
**Reason**: 文档、蓝图、验证与归档目标升级至 1.16，并须记录精确仿射传播、凸裁剪、局部 SDF 与旧断言迁移。
**Migration**: 改用下方“数值安全、双后端与版本 1.16 文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: Position、Inset 与原始 transform 存在性兼容（版本 1.16）
系统 SHALL 保留公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}`、`Inset`、`Style.position`、四方向 inset 与 margin 字段及逐字段级联顺序。单独声明 `Inset`/`transform_origin` SHALL NOT 改变 `Style.transform.is_some()`；有效 transform SHALL 覆盖 `Translate`、`Scale`、`Rotate`（含零平移、零缩放、零角度、负缩放与非均匀缩放），且必须由原始 `Style.transform` 存在性判定，禁止从归一化 `LayoutNode` 字段反推。相对定位节点 SHALL 继续保留在正常流中、保持源树关系与稳定标识，其偏移身份不自动建立层叠上下文，也不覆盖显式 `z-index` 或有效 transform 的上下文规则。

#### Scenario: Position/Inset 独立级联与 transform 身份

- **WHEN** 跨规则声明相对位置、四方向 inset、`transform-origin` 与 `rotate(0deg)`，再单独移除 transform
- **THEN** position/inset/原点按独立字段级联；存在显式零角度时 transform 身份为真，仅 inset 或原点时为假

#### Scenario: 相对节点保持正常流与树身份

- **WHEN** 相对节点位于普通流兄弟之间并应用非零 inset 与旋转
- **THEN** 节点仍占据原正常流空间，兄弟分配、源树关系、稳定 ID 与 `source_path` 不变

### Requirement: style! position/inset 与 1.16 单函数 transform 映射（版本 1.16）
`style!` SHALL 在编译期保留 position 五值、四方向 inset、margin 与 `transform-origin` 解析，将 `translate`/`scale` 映射到对应 `Transform` 变体，并严格接受 `rotate(<angle>deg)` 映射到 `Transform::Rotate { degrees }`。编译器 MUST 拒绝裸角度数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、非有限值、错误大小写、多函数 transform 列表、畸形 position/inset 与额外 token，诊断 SHALL 包含相应声明语境。合法角度 SHALL 归一化到 `(-180, 180]`、负零归零、程序化非有限角度归零、0/±90/±180 使用精确值；编译后 MUST NOT 存在运行期 CSS 解析路径。

#### Scenario: 合法相对定位样式编译期展开

- **WHEN** `style!` 声明 `position: relative`、inset、显式原点和 `rotate(-0.5deg)` 或 `translate`/`scale`
- **THEN** 声明展开为确定公开字段、单个 `Transform` 与规范角度，重复 transform 声明取最后值，inset 与原点互不覆盖

#### Scenario: 非法语法编译期失败

- **WHEN** 尝试编译非法 position/inset、多函数 transform、`rotate(45)`、其他角度单位、表达式或额外 token
- **THEN** 编译失败并给出可测试诊断，不生成降级样式、运行期解析回退或部分布局节点

### Requirement: 相对偏移未缩放求解与仿射隔离（版本 1.16）
相对偏移 SHALL 沿用既有方向、同轴优先级和未缩放包含块规则，由左右/上下冲突优先级与 margin 安全求解，且 MUST NOT 读取节点自身或祖先的最终 `Affine2D`。相对视觉位移 SHALL 先进入未缩放基准，再依次应用自身 `translate`/`scale`/`rotate` 与祖先逆序 `parent ∘ own` 精确仿射；`Translate` 不移动变换原点，`Scale`/`Rotate` 围绕本地未缩放边框盒坐标系中的 `transform_origin`。相对偏移与最终仿射 MUST NOT 写回正常流、flex、尺寸、margin/padding、滚动范围/偏移、粘性求解输入、源树关系或绝对/固定包含块求解；父级仿射只影响最终位置、形状、后代视觉、裁剪与命中。

#### Scenario: 相对偏移先于自身与祖先仿射

- **WHEN** 相对节点声明同轴冲突 inset、显式原点与 `rotate(90deg)`，其祖先再声明非均匀缩放
- **THEN** 相对偏移先按未缩放规则求值并进入基准，随后围绕原点应用自身旋转再应用祖先仿射；最终位置顺序为 `parent ∘ own`

#### Scenario: 相对偏移与仿射不写回布局

- **WHEN** 仅改变相对节点或祖先的 inset/translate/scale/rotate/origin，保持尺寸、overflow、滚动和粘性样式不变
- **THEN** 正常流、flex、尺寸、滚动范围/偏移、粘性输入、源树与未缩放包含块逐项不变，仅最终几何、裁剪、显示和命中变化

### Requirement: 精确最终几何、裁剪、显示命中与层叠（版本 1.16）
`LayoutNode` SHALL 保留定位元数据并公开局部边框/内容盒、`local_to_final`、`rotate`、精确多边形、`clip_polygon` 与保守 AABB。精确裁剪为视口与有效祖先凸交集，`overflow-clip-margin` 先本地扩展再变换，节点自身 overflow 只裁剪后代。`visible` 要求正宽高、非奇异仿射与正面积交集；命中按最终 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒。显示消费局部几何、仿射与精确 `Clip`；有效 transform 作为包含块候选，固定隔离与层叠按规格执行。

#### Scenario: 相对偏移、旋转裁剪与精确命中

- **WHEN** 相对节点带偏移与旋转，位于非均匀缩放且声明逐轴 overflow/Clip 边距的祖先内
- **THEN** 偏移进入最终仿射，裁剪为精确凸交集，旋转 AABB 角外区域不显示也不命中；精确裁剪内且反仿射后位于本地边框盒内的点按最终层叠顺序命中

#### Scenario: 相对定位与固定条件隔离、上下文组合

- **WHEN** 相对节点包含固定后代，另有显式 z-index 与 `rotate(0deg)` 上下文节点重叠
- **THEN** 固定后代在相对/滚动等非 transform 祖先链中重置滚动、位移、仿射和裁剪；显式整数和有效 transform 建立原子上下文，相对定位自身不建上下文，后代不逃逸且显示与命中顺序一致

### Requirement: 数值安全、双后端与版本 1.16 文档证据（版本 1.16）
非有限 inset、transform 与原点 SHALL 按 Translate/原点归零、Scale 归 `1.0`、Rotate 归 `0.0` 和有限值钳制归一；仿射组合、逆、凸求交与 AABB SHALL 使用 `f64` 中间精度并保持公开结果有限、负零归零、宽高非负、无 panic。极端偏移、零/负缩放、奇异矩阵、零视口与重复布局下，布局、几何、裁剪、可见、层叠、显示与命中 SHALL 逐项确定。CPU 与 GPU SHALL 消费同一显示契约并使用共享逆仿射局部 SDF 与精确凸半平面，GPU 扩展 `DrawUniforms`/`UNIFORM_SIZE` 并通过只读 storage buffer 传递变长半平面，scissor 仅作保守优化，不可逆命令跳过。实现 SHALL 迁移 1.15 缩放 AABB 与屏幕恒定描边/圆角断言，确保旧无 transform 基线不回归，更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 1.16，完成 ECC Rust/安全审查并保留全部剩余非目标。

#### Scenario: 极端相对样式重复布局与双后端

- **WHEN** 注入非有限/极端 inset、原点、零/负缩放、旋转、零视口和嵌套裁剪，连续布局两次并交给 CPU/GPU
- **THEN** 所有公开值有限、负零归零且两次结果逐项一致，无 panic；两后端在既有容差内一致且奇异命令不渲染

#### Scenario: 1.16 文档与旧断言迁移证据

- **WHEN** 核对相对定位测试迁移以及语言、几何、架构、蓝图和验证文档
- **THEN** 文档记录精确仿射传播、局部 SDF、凸裁剪、`Clip`/显示旧断言迁移、真实命令结果与全部剩余非目标
