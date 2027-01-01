# layout-transform-skew-foundation Specification

## Purpose
定义版本 `1.17` 的受限静态二维 `skew` 变换基础：新增严格编译期 `skew(<angle>deg[, <angle>deg])`、公开 `Transform::Skew`、`LayoutNode.skew_x_degrees`/`skew_y_degrees` 与 `Affine2D::skew_degrees`，围绕本地未缩放 `transform_origin` 构造 CSS 风格切变仿射，并让祖先传播、精确凸裁剪、奇异节点不可见/不可命中、局部 SDF、显示列表与 CPU/GPU 或交互查询共享同一最终几何真值，同时保持正常流、滚动、粘性与包含块求解不写回。

## ADDED Requirements

### Requirement: 受限静态二维 skew 公开模型与编译期契约（版本 1.17）
`rgui_lang` SHALL 重导出 `Transform::Skew { x_degrees: f32, y_degrees: f32 }`、`Affine2D` 与 `Point`，保持既有变体、字段及 `Debug + Clone + Copy + PartialEq`。`LayoutNode` SHALL 新增仅记录自身规范角的 `skew_x_degrees`/`skew_y_degrees`（否则 `0.0`），不得累计祖先。`style!` SHALL 严格大小写敏感地编译期接受 `skew(<angle>deg)` 或 `skew(<angle>deg, <angle>deg)`：角度仅允许可选符号、ASCII 数字、至多一个小数点与紧邻小写 `deg`，须为有限 `f32`，负零归零；单参数 Y 角为零，双参数按 X/Y，显式零保持 `Some`。非法单位、数值、参数分隔/数量、大小写、`skewX`/`skewY`、多函数、额外 token 与畸形括号 MUST 编译失败并含 `transform`/`skew` 语境，不得生成运行期解析或降级样式。

#### Scenario: 合法 skew 在编译期展开并保留显式零存在性

- **WHEN** `style!` 声明 `skew(20deg)`、`skew(-0.5deg, +30deg)`、`skew(0deg)`、`skew(0deg, 0deg)` 或 `skew(-0.0deg)` 并包含同规则重复声明
- **THEN** 宏展开为对应 `Some(Transform::Skew { x_degrees, y_degrees })`，单参数 Y 角为 `0.0`，重复声明只保留最后一次，负零归零且角度为有限 `f32`，显式零仍为 `Some`

#### Scenario: 非法 skew 语法在编译期失败

- **WHEN** `style!` 尝试编译裸数字 `skew(20)`、百分比 `skew(10%)`、`skew(1rad)`、`skew(1turn)`、`skew(1grad)`、`skew(calc(1deg + 2deg))`、表达式、`skew(1e2deg)`、`skew(NaNdeg)`、`skew(infinitedeg)`、`skew(90DEG)`、`SKEW(10deg)`、`skewX(10deg)`、`skewY(10deg)`、空/缺失/尾随/双逗号、三参数、多函数列表、额外 token 或畸形括号
- **THEN** 编译失败，诊断定位到源码并包含 `transform`/`skew` 语境与具体原因，不生成可执行样式、降级值或运行期解析回退

### Requirement: Affine2D::skew_degrees 矩阵构造与数值安全（版本 1.17）
`rgui_graphics_core` 的 `Affine2D` SHALL 新增 `skew_degrees(x_degrees: f32, y_degrees: f32) -> Self`，构造 CSS 切变：`x' = x + tan(x)*y`、`y' = y + tan(y)*x`，字段为 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0`。构造 MUST 使用 `f64` 中间精度：非有限角按零、负零归正；有限角取对 `180` 的欧几里得余数得到 `[0,180)`，精确 `0/45/135deg` 返回 `0/1/-1`，精确 `90deg` 正向钳制到 `MAX_AFFINE_COMPONENT`，全部输出有限。程序化 `Transform::Skew` 归一非有限角为零、极端角钳制到 `±MAX_LAYOUT_EXTENT`，不按模 `180` 改写存储角；组合、映射、逆与凸运算沿用既有 `f64`、有限检查、相对奇异阈值及零新增依赖/`unsafe` 约束。

#### Scenario: 单轴与双轴切变矩阵精确且可逆

- **WHEN** 分别构造 `skew_degrees(0.0, 0.0)`、`skew_degrees(45.0, 0.0)`、`skew_degrees(0.0, 45.0)`、`skew_degrees(45.0, 20.0)`、`skew_degrees(135.0, 0.0)` 与周期角 `skew_degrees(225.0, 0.0)`
- **THEN** 矩阵字段符合规定公式，`0/45/135deg` 使用精确系数，周期角得到等价矩阵，非奇异矩阵的 `inverse()` 可回映原点且 `after` 组合保持先内后外

#### Scenario: 奇异、极端与非有限输入的有限确定结果

- **WHEN** 构造 `skew_degrees(45.0, 45.0)`、`skew_degrees(30.0, 60.0)`、`skew_degrees(90.0, 0.0)`、注入 `NaN`/无穷角度与极大有限角，并重复计算矩阵、点映射与逆变换
- **THEN** 公开矩阵始终有限且负零归零，奇异或近奇异矩阵逆变换为 `None`，极端映射溢出安全退化为无结果/空多边形而不 panic，重复结果逐项一致

### Requirement: 原心 skew、祖先传播与布局/包含块隔离（版本 1.17）
`Skew` SHALL 围绕本地未缩放 `transform_origin` 执行，自身矩阵为 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`，缺省原点为中心，显式原点保持本地有限坐标。`local_to_final` SHALL 先自身后祖先，严格满足 `parent ∘ own`，使 skew 祖先影响后代最终几何、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动、粘性输入或绝对/固定未缩放包含块。有效 transform 按 `Style.transform.is_some()` 判定；`skew(0deg)`/`skew(0deg, 0deg)` 同等建立原子层叠上下文与包含块候选，仅 `transform-origin` 不构成有效 transform；固定边界仅在无有效 transform 祖先时重置。

#### Scenario: skew 围绕原点并沿祖先链精确传播

- **WHEN** 尺寸为 `(100, 60)` 的节点分别使用缺省原点与显式原点声明 `skew(20deg)` 或 `skew(-15deg, 25deg)`，并置于含 translate、scale、rotate 与 skew 的祖先链下
- **THEN** 自身矩阵等于 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`，后代 `local_to_final` 严格按 `parent ∘ own` 组合，最终多边形与裁剪随之变化，而正常流、尺寸、flex、滚动、粘性与未缩放包含块输入逐项不变

#### Scenario: 显式零 skew 与仅原点声明可区分

- **WHEN** 两个非根节点分别声明 `skew(0deg)` 或 `skew(0deg, 0deg)` 与仅声明 `transform-origin`
- **THEN** 前者 `Style.transform` 为 `Some`，建立原子层叠上下文和包含块候选且最终自身矩阵为单位；后者 `Style.transform` 为 `None`，不建立上下文或候选

### Requirement: 奇异 skew 的可见性、显示列表与命中不变量（版本 1.17）
当 `local_to_final.inverse()` 为 `None`、点映射溢出或最终多边形退化时，skew 节点 SHALL 令 `visible = false`，显示列表 MUST 跳过且不生成填充/描边命令，`hit_test` MUST 不可命中；布局仍输出有限、确定的公开仿射、AABB 与安全退化多边形，不得 panic。非奇异 skew 的边框/内容多边形 MUST 为局部盒经仿射映射的精确凸多边形，AABB 仅为保守边界，不得替代裁剪、可见性或命中真值。命中 SHALL 按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”，不得误命中 AABB 角外区域。

#### Scenario: 奇异双轴 skew 跳过显示且不可命中

- **WHEN** 节点声明 `skew(45deg, 45deg)`、`skew(30deg, 60deg)`、接近奇异阈值的双轴角度或与祖先组合后不可逆，并与普通可见节点重叠
- **THEN** 该节点公开几何有限、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回其下方可见节点或不命中，重复布局结果一致

#### Scenario: 非奇异 skew 的精确裁剪与 AABB 角外命中回归

- **WHEN** 对单轴或非奇异双轴 skew 节点及其裁剪祖先查询平行四边形外但在保守 AABB 内/外的点、裁剪边界内外点与精确多边形内点
- **THEN** 仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中，`overflow-clip-margin` 先本地扩展再随仿射变换并参与精确凸交集

### Requirement: 精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.17）
CPU 与 GPU 后端 SHALL 继续消费同一 `DisplayList` 中的局部 `local_border_box`、`Affine2D` 与精确 `Clip`，并通过既有逆仿射局部空间圆角/描边 SDF 和全部凸半平面执行裁剪；不可逆命令在两端均不渲染。GPU scissor SHALL 仅作为 `Clip.rect` 与视口的保守优化，精确裁剪 MUST 由 shader 使用 `Clip.polygon` 全部凸半平面完成，不得退回 AABB。实现 MUST NOT 新增后端特异的 skew 分支、GPU uniform 字段、storage buffer 字段或 shader 布局变化；圆角半径与描边宽度继续定义在局部空间并随 skew 仿射变形。无窗口交互、滚轮目标与事件重放 SHALL 只消费最终几何、`visible`、`Clip` 与 `stacking_order`，不得重新解析样式或重算仿射链。CPU/GPU SHALL 在既有像素容差内输出一致的倾斜平行四边形、局部圆角/描边、准确裁剪边缘与透明区域。

#### Scenario: CPU/GPU 渲染同一 skew 显示列表

- **WHEN** 同一含非均匀缩放、旋转、skew、局部圆角/描边与精确凸裁剪祖先的 `DisplayList` 分别交由 CPU 与 GPU 渲染，并同时包含奇异 skew 命令
- **THEN** 两端跳过奇异命令，在既有容差内输出一致的倾斜形状、局部变形圆角/描边与精确裁剪边界，不出现 AABB 角外溢出

#### Scenario: 无窗口交互消费同一最终几何

- **WHEN** 对含 skew 节点与层叠重叠兄弟的布局执行无窗口命中、滚轮目标与事件重放
- **THEN** 交互目标、显示顺序与 `hit_test` 共享同一 `stacking_order`、精确凸裁剪与逆仿射本地边框真值，不读取原始样式重算

### Requirement: 1.17 回归矩阵、文档证据与剩余非目标（版本 1.17）
实现 SHALL 覆盖 skew 编译期、矩阵数值、原点、祖先传播、奇异可见性、精确裁剪/命中与 CPU/GPU 回归，并保持 1.16 无变换及 translate/scale/rotate、局部 SDF、`Clip` 仅 `Clone`、GPU storage buffer 基线不回归。实现 SHALL 更新语言、几何、架构、蓝图与验证文档至 `1.17`，记录成熟库评估、真实命令结果和夹具迁移。`skewX`/`skewY`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe`、JIT 与 tracing GC 仍为非目标。

#### Scenario: 1.16 基线不回归且新矩阵通过

- **WHEN** 运行完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查与格式/lint/OpenSpec 校验
- **THEN** 既有无变换及 translate/scale/rotate 几何、裁剪、显示、命中与 `Clip` 兼容行为不回归，全部新增 skew 编译期、布局、奇异、显示与双后端测试通过

#### Scenario: 文档准确记录 1.17 边界

- **WHEN** 核对语言、布局几何、架构、框架蓝图与验证文档
- **THEN** 文档准确说明 `skew` 受限语法、`Transform::Skew`、`Affine2D::skew_degrees`、原心与奇异不变量、非目标与真实命令结果，不再把二维 `skew` 列为未实现
