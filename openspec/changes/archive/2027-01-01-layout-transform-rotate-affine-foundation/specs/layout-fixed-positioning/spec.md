# layout-fixed-positioning Specification

## REMOVED Requirements

### Requirement: Position::Fixed 公开并保持样式级联
**Reason**: 1.16 保留 Position 与样式级联，但有效 transform、最终几何与显示命中的真值升级为受限二维仿射、凸多边形与局部空间 SDF。
**Migration**: 改用下方“Position::Fixed 公开、流外布局与未缩放 inset 求解（版本 1.16）”。

### Requirement: style! 编译期接受 position: fixed
**Reason**: `style!` 保持 position: fixed 编译期语法，并补充受限 rotate 与完整 transform/origin 映射与拒绝矩阵。
**Migration**: 改用下方“Position::Fixed 公开、流外布局与未缩放 inset 求解（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: 固定节点脱离父级正常流并保留源树关系
**Reason**: 固定节点继续脱离正常流并保留源树关系，但祖先仿射只进入最终视觉，不得写回布局或包含块求解。
**Migration**: 改用下方“Position::Fixed 公开、流外布局与未缩放 inset 求解（版本 1.16）”。

### Requirement: 固定节点在选定包含块内复用确定性单轴 inset 求解
**Reason**: 单轴 inset 求解规则保持确定，但候选包含块现覆盖 Translate/Scale/Rotate，最终视觉由精确仿射产生。
**Migration**: 改用下方“固定包含块候选、条件重置与仿射隔离（版本 1.16）”。

### Requirement: 非有限 inset 与极端固定包含块几何保持有限确定
**Reason**: 数值安全扩展到非有限/极端 transform、旋转弧度、仿射逆、凸求交与 AABB，并要求公开结果有限、负零归零、无 panic。
**Migration**: 改用下方“版本 1.16 数值安全、迁移与文档证据（版本 1.16）”。

### Requirement: 缺省固定兼容、双后端一致与架构红线
**Reason**: 缺省固定兼容与双后端一致性保持，但显示契约扩展为 Affine2D、精确 Clip、扩展 GPU uniform 与只读 storage buffer。
**Migration**: 改用下方“精确几何驱动裁剪可见显示命中与层叠（版本 1.16）”。

### Requirement: 固定定位优先取最近有效 transform/Scale 祖先未缩放 content_box 并回退目标视口（版本 1.15）
**Reason**: 有效 transform 候选扩展至 Rotate（含零角度），并明确原候选、节点自身、transform-origin 与嵌套固定的判定规则。
**Migration**: 改用下方“固定包含块候选、条件重置与仿射隔离（版本 1.16）”。

### Requirement: 固定节点后代布局与条件隔离保持未缩放正常流和树不变量（版本 1.15）
**Reason**: 布局与树不变量保持，仿射隔离明确为正常流、flex、尺寸、滚动/粘性输入和包含块求解均不读取最终仿射。
**Migration**: 改用下方“固定包含块候选、条件重置与仿射隔离（版本 1.16）”。

### Requirement: 固定子树仅在无有效 transform 祖先时重置缩放后的祖先隐藏裁剪（版本 1.15）
**Reason**: 隐藏裁剪升级为精确凸多边形；重置规则仍严格取决于是否存在有效 transform 祖先，禁止使用归一化字段反推。
**Migration**: 改用下方“固定包含块候选、条件重置与仿射隔离（版本 1.16）”。

### Requirement: 最终几何统一驱动缩放裁剪、可见性、显示与原子层叠命中（版本 1.15）
**Reason**: 最终几何改为局部边框盒、仿射、精确多边形与精确凸裁剪，可见性要求正面积交集，命中先裁剪再逆仿射到局部盒。
**Migration**: 改用下方“精确几何驱动裁剪可见显示命中与层叠（版本 1.16）”。

### Requirement: 固定节点按 z-index 与有效 transform/Scale 条件建立层叠上下文（版本 1.15）
**Reason**: 有效 transform 判定覆盖 Rotate（含 rotate(0deg)），固定定位自身不建立上下文，显示与命中共享最终 stacking_order。
**Migration**: 改用下方“精确几何驱动裁剪可见显示命中与层叠（版本 1.16）”。

### Requirement: 文档与蓝图记录版本 1.15 固定定位迭代边界
**Reason**: 文档、蓝图、验证与归档目标升级至 1.16，并须记录精确仿射、凸裁剪、局部 SDF、Clip 与显示迁移。
**Migration**: 改用下方“版本 1.16 数值安全、迁移与文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: Position::Fixed 公开、流外布局与未缩放 inset 求解（版本 1.16）
系统 SHALL 保留公开 `Position::Fixed`、样式逐字段级联和 `style!` 编译期 `position: fixed` 解析；固定节点 SHALL 脱离父级正常流，按未缩放目标包含块复用确定性的单轴 inset/margin 求解，并保留源树关系、稳定标识、`source_path`、兄弟流外身份与布局查询不变量。`style!` SHALL 同时保持 `translate`/`scale`/`transform-origin` 映射并接受严格 `rotate(<angle>deg)`；非法 position/inset/transform 必须在编译期失败，不得降级为运行期 CSS 解析器。固定节点自身 transform、祖先精确仿射与 origin MUST NOT 改变正常流、flex、尺寸、内容盒、滚动范围/偏移或粘性求解输入。

#### Scenario: 固定节点流外与源树保留

- **WHEN** 父容器包含普通流兄弟和一个 `position: fixed` 节点，并声明合法固定 inset、margin 与 transform
- **THEN** 固定节点不占据父级正常流空间，仍保留稳定 ID 与源树父子关系，正常流兄弟位置和尺寸不受影响；布局输入不读取最终仿射

#### Scenario: 固定样式编译期拒绝非法语法

- **WHEN** `style!` 声明合法 `position: fixed`、inset 与 `rotate(90deg)`，或尝试非法 position/inset/角度单位/多函数 transform
- **THEN** 合法声明生成确定 Style/Transform，非法声明在编译期失败并给出对应诊断，无运行期降级路径

### Requirement: 固定包含块候选、条件重置与仿射隔离（版本 1.16）
固定节点 SHALL 优先选择最近满足原始 `Style.transform.is_some()` 的祖先，以其未缩放 `content_box` 作为包含块；有效 transform 覆盖 `Translate`、`Scale`、`Rotate`（含零平移、零缩放和 `rotate(0deg)`），不得由归一化 `LayoutNode` 字段反推。节点自身 transform MUST NOT 作为自身包含块；单独 `transform-origin` 不是候选；不存在有效 transform 祖先时 SHALL 回退到目标视口。无有效 transform 祖先的固定子树 SHALL 重置祖先滚动偏移、相对/粘性视觉位移、继承仿射与所有祖先裁剪，并以固定节点自身及后代正常流为基础计算最终几何；存在候选祖先时 MUST NOT 重置，而 SHALL 消费候选祖先及其链上的未缩放包含块、精确最终仿射与凸裁剪。嵌套固定节点 SHALL 按最近候选重复上述判定。

#### Scenario: 旋转/非均匀缩放候选包含块

- **WHEN** 固定节点位于 `rotate(90deg)` 或非均匀缩放祖先内，inset 与百分比尺寸引用祖先未缩放 `content_box`
- **THEN** 尺寸与位置先用未缩放 `content_box` 求解，再在最终视觉阶段叠加祖先精确仿射；祖先仿射不写回 inset、尺寸、滚动或粘性求解

#### Scenario: 无有效 transform 祖先重置与嵌套固定

- **WHEN** 固定路径上仅有滚动、相对/粘性位移、overflow/overflow-clip-margin、transform-origin 或普通定位祖先，且嵌套另一固定节点
- **THEN** 固定子树重置祖先滚动、位移、仿射和裁剪并以视口为候选；内部固定节点按最近有效 transform 祖先重复判定，未经候选的普通祖先不泄漏滚动或仿射

### Requirement: 精确几何驱动裁剪可见显示命中与层叠（版本 1.16）
固定节点 SHALL 公开精确局部边框/内容盒、`local_to_final`、精确多边形、`clip_polygon` 与保守 AABB，其中 `clip_polygon` 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 scissor。`visible` SHALL 要求本地宽高为正、仿射非奇异且精确边框与裁剪交集正面积；命中按最终 `stacking_order` 逆序执行精确裁剪与逆仿射局部检测，奇异矩阵不可命中。固定节点仅在显式整数 `z-index` 或有效 transform 时建立原子层叠上下文；显示、命中、滚轮与重放 SHALL 共享最终层叠顺序与精确几何，CPU/GPU 共享局部 SDF 与凸半平面。

#### Scenario: 固定节点旋转后的裁剪与命中

- **WHEN** 候选旋转祖先裁剪固定子树，固定节点或其旋转后代在旋转 AABB 角外与精确多边形内各有一个查询点
- **THEN** 角外点不可见且不命中，精确裁剪内且逆仿射后位于本地边框盒内的点按最终层叠顺序命中，显示不溢出精确裁剪

#### Scenario: 原子层叠与双后端一致

- **WHEN** 两个固定节点分别由显式 z-index 与 `rotate(0deg)` 建立上下文，其内部含正负 z-index 后代并与普通兄弟重叠
- **THEN** 上下文原子参与父级排序且后代不逃逸；CPU/GPU 显示顺序与精确裁剪结果在既有容差内一致

### Requirement: 版本 1.16 数值安全、迁移与文档证据（版本 1.16）
固定定位的 inset、包含块、仿射、逆矩阵、凸求交与 AABB SHALL 使用 `f64` 中间精度、有限性检查、奇异阈值与极端值钳制；公开结果须有限、负零归零且无 panic，相同输入重复布局确定。`Clip` 迁移为 `Clone` 并保留 `Clip::new(rect)`，`LayoutNode` 公开局部/仿射/多边形字段，旧显示与屏幕恒定圆角/描边断言须显式迁移且无 transform 基线不回归。实现 SHALL 完成 ECC Rust/安全审查并更新语言、几何、架构、蓝图 6.1/6.4、成熟度/版本表与验证文档至 1.16，记录真实命令结果和剩余非目标。

#### Scenario: 极端固定几何与重复布局

- **WHEN** 注入非有限/极端 inset、固定包含块、变换原点、零/负缩放、旋转和零视口并连续布局两次
- **THEN** 所有公开包含块、仿射、多边形、AABB、裁剪、可见与命中结果有限、负零归零且两次一致，无 panic

#### Scenario: 1.16 文档记录固定迁移与边界

- **WHEN** 对照规格检查固定定位测试与语言、几何、架构、蓝图和验证文档
- **THEN** 文档准确记录精确仿射固定路径、条件重置、局部 SDF、`Clip` 与显示断言迁移、双后端结果和全部剩余非目标
