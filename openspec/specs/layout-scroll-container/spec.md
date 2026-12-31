# layout-scroll-container Specification

## Purpose
定义 rgui 确定性滚动容器基础：扩展 `Overflow` 与 `style!` 编译期语法，公开 `ScrollOffset` 与显式滚动布局入口，按稳定 `source_path` 对 `Scroll`/`Auto` 容器施加有限、可钳制的滚动偏移，并让滚动后的最终几何统一驱动粘性求解、固定隔离、裁剪、可见性、显示列表、命中和无窗口运行时滚轮状态。

## Requirements

### Requirement: 五变体 Overflow、style 与 ScrollOffset 公开兼容（版本 1.16）
系统 SHALL 保留公开 `Overflow::{Visible, Hidden, Clip, Scroll, Auto}`、逐轴 Style/LayoutNode 字段、`ScrollOffset` 与兼容投影。`ScrollOffset` SHALL 归一化非有限、负值、极端值并钳制到各轴未缩放滚动范围；`compute_layout` 与 `compute_layout_with_scroll_offsets` SHALL 保持既有公开签名和确定性，统一输出局部未缩放几何、`local_to_final`、精确多边形、保守 AABB、裁剪、可见与最终层叠顺序，空偏移入口与显式零偏移结果一致。`style!` SHALL 在编译期解析五关键字 overflow、逐轴简写、`overflow-clip-margin`、translate/scale/transform-origin 并严格接受 `rotate(<angle>deg)`；非法溢出、角度单位和多函数 transform MUST 在编译期失败，无运行期解析路径。

#### Scenario: 两个布局入口与显式/默认滚动偏移一致

- **WHEN** 分别调用 `compute_layout`、`compute_layout_with_scroll_offsets` 与显式零偏移，再注入合法逐轴滚动偏移
- **THEN** 两个兼容入口和显式零偏移输出逐项一致；非零偏移按轴归一化并只改变最终滚动视觉几何，不改变未缩放布局与滚动范围

#### Scenario: 五变体与 rotate 样式编译期展开

- **WHEN** 在 `style!` 中声明五变体 overflow 组合、Clip 边距与 `translate`/`scale`/`rotate(90deg)`/`transform-origin`
- **THEN** 各字段独立展开为确定公开值，角度规范化为精确矩阵输入；非法 overflow 或 transform 语法在编译期失败

### Requirement: 滚动身份、范围与未缩放布局隔离（版本 1.16）
`Scroll`/`Auto` 任一轴 SHALL 赋予可滚动身份，`Clip` 保持静态非滚动且不建立层叠上下文，`Visible` 不裁剪，`Hidden` 裁剪不滚动。滚动范围、归一化与嵌套累计 SHALL 仅由未缩放布局与几何确定，不得读取 `Translate`/`Scale`/`Rotate`/`transform_origin` 或最终仿射；滚动偏移只进入最终几何。有效 transform 由原始 `Style.transform.is_some()` 判定并覆盖 `Rotate`（含零角度），保持上下文与包含块候选；粘性求解保持未缩放。固定子树仅在无有效 transform 祖先时重置滚动、位移、仿射与裁剪，存在候选时消费祖先未缩放包含块及精确视觉结果；仿射不得回写正常流、滚动或粘性输入。

#### Scenario: 滚动偏移与仿射双向隔离

- **WHEN** 可滚动祖先叠加非零滚动偏移、旋转、非均匀缩放和 Clip 边距，后代包含粘性节点及固定节点
- **THEN** 滚动范围与偏移归一化不读取任何仿射，粘性位移按未缩放输入求解并进入最终基准；祖先仿射与滚动只影响最终精确几何，不写回布局或包含块

#### Scenario: 条件固定与 Clip 非滚动

- **WHEN** 固定节点分别位于纯滚动/Clip 祖先链与含 `rotate(0deg)` 的祖先内，且 Clip 容器处于可滚动嵌套结构中
- **THEN** 无有效 transform 祖先的固定节点重置祖先滚动、位移、仿射和裁剪；有候选时消费最终结果；Clip 节点不被选为可滚动容器且不建立层叠上下文

### Requirement: 精确最终几何驱动滚轮、sync、显示命中与条件固定（版本 1.16）
滚动后代几何 SHALL 由局部未缩放边框盒、`parent ∘ own` 仿射、滚动基准与精确凸裁剪生成；`clip_polygon` 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor。`visible` 要求正宽高、非奇异仿射及精确边框与裁剪的正面积交集。显示 SHALL 消费局部几何、仿射与精确 `Clip`；命中与滚轮逐轴选择按最终 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒，奇异或零缩放轴不可命中。滚轮选择最近合法可滚动祖先，`sync` 在任一轴可滚动时保留 `source_path` 键，重放与实时运行时消费同一结果。

#### Scenario: 旋转滚动容器中的滚轮与精确裁剪

- **WHEN** 旋转且逐轴可滚动的嵌套容器包含被精确裁剪的滚动后代、固定节点和 Clip 节点，并在旋转 AABB 角外与精确区域内执行滚轮/指针命中
- **THEN** 命中和滚轮目标按精确 `clip_polygon`、逆仿射与最终 stacking_order 确定，角外区域不命中，Clip 不被选为可滚动祖先，固定节点按有效 transform 条件隔离或消费结果

#### Scenario: sync 与显示命中一致

- **WHEN** 对含任一可滚动轴的旋转/非均匀缩放子树执行 `sync`、显示与事件重放
- **THEN** `sync` 在任一可滚动轴存在时保留 `source_path` 键并反映 1.16 最终布局，显示、命中与重放顺序和裁剪结果一致

### Requirement: 版本 1.16 数值安全、双后端与文档证据（版本 1.16）
滚动布局 SHALL 对非有限/极端滚动偏移、inset、transform、原点与极端包含块执行安全归一、有限值钳制和 `f64` 中间精度，公开几何、AABB、凸求交、裁剪、可见、层叠与命中 SHALL 有限、负零归零、宽高非负且无 panic；重复布局、滚轮与事件重放 SHALL 逐项确定。CPU 与 GPU SHALL 消费同一显示契约并使用共享逆仿射局部 SDF 与精确凸半平面，GPU `DrawUniforms`/`UNIFORM_SIZE` 与只读 storage buffer 同步扩展，scissor 仅作 `clip_rect` 保守优化，不可逆命令跳过。实现 SHALL 明确迁移 `Clip` 的 `Copy -> Clone`、保留 `Clip::new(rect)`、`LayoutNode` 局部/仿射/多边形字段及 1.15 显示与屏幕恒定描边/圆角断言，确保旧无 transform 基线不回归；完成 ECC Rust 与安全审查，更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 1.16，记录真实命令结果与全部剩余非目标。

#### Scenario: 极端滚动几何、重复布局与双后端

- **WHEN** 注入非有限/极端滚动偏移、transform、原点、零/负缩放、奇异矩阵、零视口与深层嵌套滚动裁剪并连续布局两次，再交给 CPU/GPU
- **THEN** 所有公开值有限、负零归零且两次一致，无 panic；两后端在既有容差内一致，奇异命令不渲染也不命中

#### Scenario: 1.16 文档与迁移证据

- **WHEN** 对照规格检查滚动测试迁移与语言、几何、架构、蓝图和验证文档
- **THEN** 文档准确记录精确仿射滚动、凸裁剪、局部 SDF、GPU storage buffer、`Clip`/显示迁移、真实命令结果与全部剩余非目标
