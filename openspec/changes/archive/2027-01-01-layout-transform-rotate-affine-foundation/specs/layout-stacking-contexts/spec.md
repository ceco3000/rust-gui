# layout-stacking-contexts Specification

## REMOVED Requirements

### Requirement: ZIndex 类型与 Style 字段公开并逐字段级联
**Reason**: 1.16 保留公开 ZIndex、Style 字段和级联语义，同时有效 transform 边界扩展至 Rotate 并把最终显示/命中真值升级为精确仿射几何。
**Migration**: 改用下方“ZIndex 公开、编译期语法与稳定层叠排序（版本 1.16）”。

### Requirement: style! 编译期接受 z-index auto 与有符号整数
**Reason**: `style!` 保留 z-index 编译期语法，并新增受限 rotate 与完整拒绝矩阵。
**Migration**: 改用下方“ZIndex 公开、编译期语法与稳定层叠排序（版本 1.16）”及 `compile-time-language` 增量规格。

### Requirement: 层叠排序保持 CPU/GPU 一致与架构红线
**Reason**: CPU/GPU 排序保持一致保持，但显示命令升级为局部几何、仿射与精确 Clip；不新增运行期样式解析、依赖、unsafe、JIT 或 tracing GC。
**Migration**: 改用下方“最终 stacking_order 与精确几何贯通显示命中及双后端（版本 1.16）”。

### Requirement: 层叠上下文内部按负、正常、正三组稳定排序与 Auto 原子化
**Reason**: 三分组稳定排序规则保持不变，并须明确输出唯一最终 `stacking_order` 供精确几何显示与命中共享。
**Migration**: 改用下方“ZIndex 公开、编译期语法与稳定层叠排序（版本 1.16）”。

### Requirement: 子层叠上下文与 Auto 上下文均原子化且后代不逃逸
**Reason**: 原子化规则保持不变，有效 transform 上下文覆盖 `Rotate`（含零角度）并继续阻止后代逃逸。
**Migration**: 改用下方“有效 transform 上下文、未缩放隔离与条件固定（版本 1.16）”。

### Requirement: 根节点、显式整数或有效 transform/Scale 节点建立层叠上下文（版本 1.15）
**Reason**: 有效 transform 判定由原始 `Style.transform.is_some()` 统一覆盖 Translate/Scale/Rotate（含零值），不得由归一化字段反推。
**Migration**: 改用下方“有效 transform 上下文、未缩放隔离与条件固定（版本 1.16）”。

### Requirement: z-index 与有效 transform/Scale 不改变未缩放布局求解（版本 1.15）
**Reason**: 不写回布局规则保持不变，最终几何改为精确仿射凸多边形和保守 AABB。
**Migration**: 改用下方“有效 transform 上下文、未缩放隔离与条件固定（版本 1.16）”。

### Requirement: 显示列表与命中测试共享缩放后最终 stacking_order 与最终几何（版本 1.15）
**Reason**: 最终堆叠顺序仍共享，但几何从缩放后轴对齐矩形升级为局部边框盒、仿射、精确多边形和凸裁剪。
**Migration**: 改用下方“最终 stacking_order 与精确几何贯通显示命中及双后端（版本 1.16）”。

### Requirement: 缺省 transform 与显式零平移/零缩放保持可区分基线（版本 1.15）
**Reason**: 可区分身份扩展至 `rotate(0deg)`，零变换仍建立上下文和包含块候选，同时旧无 transform 像素基线不回归。
**Migration**: 改用下方“有效 transform 上下文、未缩放隔离与条件固定（版本 1.16）”。

### Requirement: 文档与蓝图记录版本 1.15 层叠上下文迭代边界
**Reason**: 规格、蓝图与验证边界升级至 1.16，并须记录精确仿射显示、局部 SDF、`Clip` 迁移和所有非目标。
**Migration**: 改用下方“版本 1.16 数值安全、兼容迁移与文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: ZIndex 公开、编译期语法与稳定层叠排序（版本 1.16）
系统 SHALL 保留公开 `ZIndex::{Auto, Integer(i32)}`、`Style.z_index`、逐字段级联和 `style!` 编译期 `z-index: auto`/有符号整数解析；非法语法 MUST 在编译期失败。每个父级层叠上下文 SHALL 先按负、正常、正三层分组并对组内兄弟按源树顺序稳定排序，`Auto` 节点不得作为独立层叠级逃逸；子上下文和有效 transform 触发的 `Auto` 上下文 SHALL 原子化，其内部正负级后代在父级仍只为单个原子项。系统 SHALL 输出唯一的最终 `stacking_order`，层叠排序不得引入运行期 CSS 解析器、第三方依赖、`unsafe`、JIT 或 tracing GC。

#### Scenario: 三组稳定排序与 Auto 原子化

- **WHEN** 同一上下文包含负、Auto、正 z-index 兄弟，其中 Auto 子上下文内部再有正负级后代
- **THEN** 负、正常、正三组按稳定源序排列，子上下文原子参与父级排序，内部后代不逃逸到外部组

#### Scenario: 编译期 z-index 与非法值拒绝

- **WHEN** `style!` 分别声明 `auto`、负数、零、正数和非法浮点/表达式/未知关键字
- **THEN** 合法值在编译期展开为 `ZIndex`，重复声明取最后值；非法值编译失败并给出 `z-index` 诊断

### Requirement: 有效 transform 上下文、未缩放隔离与条件固定（版本 1.16）
根节点、显式整数 `z-index` 节点及原始 `Style.transform.is_some()` 为真的节点 SHALL 建立层叠上下文；有效 transform 覆盖 `Translate`、`Scale`、`Rotate`（含零值与负缩放），不得由归一化字段反推，单独 `transform_origin` 不建立上下文。有效 transform 触发的 `z-index: auto` 节点 SHALL 原子化，零缩放或零角度仍保留身份。`z-index` 与有效 transform MUST NOT 写回正常流、flex、尺寸、margin/padding、`order`、树关系、`source_path`、滚动或粘性输入。有效 transform 节点的未缩放 `content_box` 作为绝对/固定包含块候选，固定子树按是否存在有效 transform 祖先决定重置或消费。

#### Scenario: rotate(0deg)、显式零变换与仅原点声明

- **WHEN** 三个 `z-index: auto` 非根节点分别声明 `rotate(0deg)`、`translate(0, 0)`/`scale(1, 1)` 与仅 `transform-origin`
- **THEN** 前两者建立层叠上下文、成为包含块候选并原子化，后者不建立上下文也不成为候选；旧缺省 transform 基线可区分

#### Scenario: 上下文与包含块变化不写回布局

- **WHEN** 仅改变祖先的 `z-index`、translate/scale/rotate 或 transform-origin，同时保持尺寸、定位、overflow、滚动和粘性样式不变
- **THEN** 未缩放布局、树关系、来源路径、滚动范围/偏移、粘性输入及包含块求解逐项不变，只有层叠上下文、最终精确几何和显示/命中顺序变化

### Requirement: 最终 stacking_order 与精确几何贯通显示命中及双后端（版本 1.16）
显示列表、命中测试、无窗口交互、焦点可见性与滚轮目标选择 SHALL 共享同一最终 `stacking_order`、`visible`、`local_border_box`、`local_to_final` 与精确 `clip_polygon`，不得各自重算层叠或使用旋转 AABB 近似。命中 SHALL 按最终顺序逆序执行“精确 `clip_polygon` → `local_to_final.inverse()` → 本地边框盒”，不可逆或零缩放轴节点不可命中。显示命令 SHALL 携带局部几何、仿射与精确 `Clip`；圆角半径与描边宽度在局部空间定义并随旋转、非均匀缩放变形，1.15 显示矩形与屏幕恒定描边/圆角断言 SHALL 迁移。CPU 与 GPU SHALL 消费同一显示契约且顺序一致，GPU 用精确凸半平面与共享逆仿射 SDF，GPU scissor 仅作保守优化；变长半平面通过只读 storage buffer 提供。

#### Scenario: 原子上下文内重叠精确几何的显示与命中排序

- **WHEN** 旋转与非均匀缩放的原子上下文内有负/正 z-index 后代，并与外部正 z-index 兄弟在精确裁剪区域重叠
- **THEN** 外部排序按原子上下文组执行，内部显示与命中按内部最终顺序执行；显示、命中和事件目标顺序一致，AABB 角外区域不误命中

#### Scenario: 双后端层叠顺序与局部圆角描边一致

- **WHEN** CPU 与 GPU 渲染同一含嵌套原子上下文、旋转裁剪、非均匀缩放和局部圆角描边的显示列表
- **THEN** 命令顺序与像素结果在既有容差内一致，奇异命令跳过，局部圆角和描边随仿射精确变形

### Requirement: 版本 1.16 数值安全、兼容迁移与文档证据（版本 1.16）
层叠、上下文与仿射传播 SHALL 对非有限/极端输入执行安全归一、有限值钳制、`f64` 中间精度与负零归零，公开几何、裁剪、可见和 `stacking_order` 有限、无 panic，相同输入重复布局逐项确定。`Clip` 从 `Copy` 迁移为 `Clone` 并保留 `Clip::new(rect)`，`LayoutNode` 新增局部几何、仿射与精确多边形，显示命令不再假设矩形等于最终 `border_box`，这些兼容迁移 SHALL 明确记录且旧无 transform 基线不回归。实现 SHALL 完成 ECC Rust 与安全审查，更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 1.16，记录真实命令结果与全部非目标（`skew`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局、新依赖、`unsafe`、JIT、tracing GC）。

#### Scenario: 极端上下文与重复布局确定

- **WHEN** 注入非有限/极端 transform 与 z-index 组合、零/负缩放、零角度、零视口和深层嵌套上下文并连续布局两次
- **THEN** 上下文判定、未缩放布局、最终顺序、精确几何、裁剪、显示与命中逐项一致且有限、无 panic

#### Scenario: 1.16 文档与迁移证据

- **WHEN** 对照规格检查层叠测试迁移与语言、几何、架构、蓝图和验证文档
- **THEN** 文档准确记录 rotate 上下文、精确仿射真值、`Clip` 和显示断言迁移、双后端半平面结果与全部剩余非目标
