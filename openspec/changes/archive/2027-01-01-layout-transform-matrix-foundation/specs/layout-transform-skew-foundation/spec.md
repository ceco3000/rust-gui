# layout-transform-skew-foundation Specification

## REMOVED Requirements

### Requirement: 受限静态二维 skew 与列表公开模型及编译期契约（版本 1.18）
**Reason**: 列表函数集合新增 `TransformFunction::Matrix` 与 `Transform::Matrix`，需保留 skew 单函数/列表语义并覆盖 skew 与矩阵混合编译期语法。
**Migration**: 改用下方“受限静态二维 skew、matrix 与列表公开模型及编译期契约（版本 1.19）”。

### Requirement: Affine2D::skew_degrees、列表组合与数值安全（版本 1.18）
**Reason**: 矩阵作为普通仿射项参与 `acc = acc.after(Fi)`，需验证 skew 与矩阵混合顺序、矩阵分量归一、奇异及极端组合安全。
**Migration**: 改用下方“Affine2D::skew_degrees、含矩阵列表组合与数值安全（版本 1.19）”。

### Requirement: 原心 skew、列表单一原点、祖先传播与布局/包含块隔离（版本 1.18）
**Reason**: 单矩阵与含 skew/矩阵列表均须仅对完整变换应用一次原点并传播 `parent ∘ own`，布局与包含块求解继续保持未缩放隔离。
**Migration**: 改用下方“原心 skew、矩阵、列表单一原点、祖先传播与布局/包含块隔离（版本 1.19）”。

### Requirement: 奇异 skew 与列表的可见性、显示列表与命中不变量（版本 1.18）
**Reason**: 除奇异 skew 外，零矩阵、零行列式矩阵、含矩阵组合奇异及与祖先组合后不可逆均需统一不可见、无命令与不可命中。
**Migration**: 改用下方“奇异 skew、矩阵与列表的可见性、显示列表与命中不变量（版本 1.19）”。

### Requirement: 列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.18）
**Reason**: 含 skew 与矩阵的列表继续消费同一精确凸裁剪、局部空间 SDF 与紧凑 GPU 契约，不新增后端分支或字段。
**Migration**: 改用下方“含 skew、矩阵列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.19）”。

### Requirement: 1.18 回归矩阵、文档证据与剩余非目标（版本 1.18）
**Reason**: 1.19 从剩余非目标移除受限二维 `matrix(...)`，需增加 skew/矩阵混合回归并更新成熟库评估、真实验证证据与文档。
**Migration**: 改用下方“1.19 回归矩阵、文档证据与剩余非目标（版本 1.19）”。

## ADDED Requirements

### Requirement: 受限静态二维 skew、matrix 与列表公开模型及编译期契约（版本 1.19）
`rgui_lang` SHALL 保留并重导出 `Transform::Skew`、`Affine2D`、`Point`，并提供 `MAX_TRANSFORM_FUNCTIONS = 8`、含 `Skew` 与 `Matrix` 的五变体 `TransformFunction`、`TransformList`、`TransformListError`、`Transform::List` 与 `Transform::Matrix { a, b, c, d, tx, ty }`，值类型保持 `Debug + Clone + Copy + PartialEq`。`LayoutNode` 旧 skew 字段仅在单函数 `Skew` 时记录，单矩阵与任意列表回退默认值。`style!` SHALL 在编译期接受单函数 skew、单函数 `matrix(...)` 及其作为 1 至 8 项列表普通项；matrix 严格小写且恰有六个有限十进制参数，非法语法 MUST 编译失败并保留 `transform` 与函数或分隔语境。

#### Scenario: 合法 skew 与 matrix 单函数及混合列表在编译期展开并保留显式零

- **WHEN** `style!` 声明 `skew(20deg)`、`matrix(1, 2, 3, 4, 5, 6)`、`skew(0deg, 0deg)`、`matrix(1, 0, 0, 1, 0, 0)`、`translate(10px, 0px) skew(20deg, -10deg) matrix(1, 2, 3, 4, 5, 6) rotate(30deg)`、8 项含 skew/矩阵列表或同规则重复声明
- **THEN** 单独 `skew`/`matrix` 分别展开为 `Transform::Skew`/`Transform::Matrix`，多函数展开为保持顺序的 `Transform::List` 且对应 `TransformFunction::Skew`/`Matrix` 参数规范，重复声明只保留最后一次，负零归零且角度/矩阵参数有限，显式零 skew/单位或零矩阵仍为 `Some`

#### Scenario: 非法 skew、matrix 或列表分隔在编译期失败

- **WHEN** `style!` 尝试编译裸数字、百分比、其他单位、`calc()`/表达式、科学计数法、非有限值、错误大小写、`skewX`/`skewY`/`matrix3d`、空/缺失/尾随/双逗号、错误参数数量、非法函数间逗号/无空白/相邻括号、9 项列表、额外 token 或畸形括号
- **THEN** 编译失败，诊断定位到源码并包含 `transform` 与 `skew`/`matrix` 或列表分隔语境与具体原因，不生成可执行样式、降级值或运行期解析回退

### Requirement: Affine2D::skew_degrees、含矩阵列表组合与数值安全（版本 1.19）
`Affine2D::skew_degrees(x, y)` SHALL 继续构造 CSS 切变 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0`，使用 `f64` 中间精度：非有限角归零、负零归正、周期角取 `[0,180)`、精确 `0/45/135deg` 返回 `0/1/-1`、`90deg` 正向有限钳制；程序化 skew 存储角归一非有限与极端值且不按模改写。矩阵 SHALL 按 `Affine2D` 字段直接映射并归一：有限分量钳制到 `±(f32::MAX / 4.0)`、`a`/`d` 非有限归 `1.0`、`b`/`c`/`tx`/`ty` 非有限归 `0.0`、负零归正零。列表 SHALL 从单位矩阵按顺序 `acc = acc.after(Fi)` 得 `F1 ∘ ... ∘ Fn`，skew、matrix 与旧函数均为普通项且最右先作用；单项、组合或祖先传播后奇异/近奇异/溢出时 `inverse()` MUST 为 `None`，公开结果有限无 panic。

#### Scenario: 单轴与双轴切变矩阵精确且可逆

- **WHEN** 分别构造 `skew_degrees(0.0, 0.0)`、`skew_degrees(45.0, 0.0)`、`skew_degrees(0.0, 45.0)`、`skew_degrees(45.0, 20.0)`、`skew_degrees(135.0, 0.0)` 与周期角 `skew_degrees(225.0, 0.0)`
- **THEN** 矩阵字段符合规定公式，`0/45/135deg` 使用精确系数，周期角得到等价矩阵，非奇异矩阵的 `inverse()` 可回映原点且 `after` 组合保持先内后外，1.18 skew 结果不回归

#### Scenario: 含 skew/matrix 列表的顺序组合与奇异、极端输入

- **WHEN** 计算 `rotate(30deg) skew(20deg, 10deg)`、`skew(20deg, 10deg) rotate(30deg)`、`translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) skew(20deg)` 与其反序列表的累积仿射，并构造奇异矩阵、零矩阵、零缩放组合、奇异双轴 skew、注入 `NaN`/无穷极端分量与极大有限角
- **THEN** 顺序不同产生符合各自 `F1 ∘ ... ∘ Fn` 的不同矩阵，逆矩阵仅在最终可逆时存在并可回映原点；奇异或近奇异列表 `inverse()` 为 `None`，公开矩阵及映射始终有限且负零归零，极端映射溢出安全退化而不 panic，重复结果逐项一致

### Requirement: 原心 skew、矩阵、列表单一原点、祖先传播与布局/包含块隔离（版本 1.19）
单个 `Skew`、单个 `Matrix` 或含 skew/matrix 列表 `[F1,...,Fn]` SHALL 先形成 `M = F1 ∘ ... ∘ Fn`（单函数即其自身），再对整个变换仅一次应用 `T(origin) ∘ M ∘ T(-origin)`；单个 `Translate` 保留直接平移等价路径，单个矩阵 MUST 走一般原点路径。缺省原点为中心，显式原点为本地有限坐标。`local_to_final` SHALL 按 `parent ∘ own` 传播，使含 skew/矩阵的祖先与列表影响后代精确几何、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、margin/padding、滚动、粘性、相对偏移或未缩放包含块。有效 transform 按原始 `Style.transform.is_some()` 判定，显式零 skew、单位/零矩阵与含矩阵列表仍建立原子上下文与包含块候选，固定边界仅无有效祖先时重置。

#### Scenario: skew/matrix 列表单一原点与祖先精确传播

- **WHEN** 节点声明含 `translate`、线性缩放/旋转、`skew` 与 `matrix` 的多个顺序列表，分别使用缺省和显式原点，并位于声明含 skew/矩阵列表或非均匀缩放/旋转的祖先之下
- **THEN** 每层自身仿射等于 `T(origin) ∘ (F1 ∘ ... ∘ Fn) ∘ T(-origin)`，最右函数先作用且原点仅应用一次；后代 `local_to_final` 严格按 `parent ∘ own` 组合，最终凸多边形、裁剪与命中符合完整列表，而正常流、滚动、粘性与包含块输入保持不变

#### Scenario: 显式零 skew、单位/零矩阵与固定边界

- **WHEN** 比较仅 `transform-origin`、`skew(0deg)`、`matrix(0, 0, 0, 0, 0, 0)`、`matrix(1, 0, 0, 1, 0, 0)`、`translate(0, 0) skew(0deg)`、`translate(0, 0) matrix(1, 0, 0, 1, 0, 0)`，并将固定节点置于无有效 transform 祖先或含单位/混合 skew/矩阵列表祖先的路径下
- **THEN** 仅原点节点不建立上下文或包含块候选；其余显式零/单位矩阵或列表为 `Some`、建立原子上下文与候选且单位变换矩阵为单位；无有效祖先时固定节点重置祖先滚动、位移、仿射与裁剪，有候选时使用最近候选未缩放 `content_box` 并在最终视觉阶段消费完整变换

### Requirement: 奇异 skew、矩阵与列表的可见性、显示列表与命中不变量（版本 1.19）
当单个 skew、单个矩阵、含零缩放/奇异 skew/零矩阵/奇异矩阵的列表、列表组合后或与祖先组合后 `local_to_final.inverse()` 为 `None`、落入相对奇异阈值、点映射溢出或最终多边形退化时，节点 SHALL 令 `visible = false`，显示列表 MUST 跳过且不生成填充/描边命令，`hit_test` MUST 不可命中；布局仍输出有限、确定的公开列表元数据、仿射、AABB 与安全退化多边形，不得 panic。非奇异 skew、矩阵或含二者列表的边框/内容多边形 MUST 为局部盒经完整变换与单次原点后的仿射映射的精确凸多边形，AABB 仅为保守边界，不得替代裁剪、可见性或命中真值；列表顺序必须真实影响最终形状与命中区域。命中 SHALL 按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”，不得误命中变形 AABB 角外区域。

#### Scenario: 奇异 skew/matrix、列表奇异与组合后不可逆跳过显示且不可命中

- **WHEN** 节点声明 `skew(45deg, 45deg)`、`skew(30deg, 60deg)`、接近奇异阈值的 skew、零/奇异矩阵、`matrix(1, 2, 3, 4, 5, 6) scale(0)`、其他列表自身奇异或与祖先组合后不可逆，并与普通可见节点重叠
- **THEN** 该节点公开几何与列表元数据有限、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回其下方可见节点或不命中，重复布局与命中结果逐项一致

#### Scenario: 非奇异 skew/矩阵与顺序列表精确裁剪和 AABB 角外命中回归

- **WHEN** 对单轴/非奇异双轴 skew、非奇异矩阵、`translate rotate skew matrix` 与反向顺序列表节点及其裁剪祖先，查询平行四边形/矩阵组合凸形外但位于保守 AABB 内外的点、裁剪边界内外点与精确多边形内点
- **THEN** 顺序不同得到各自精确凸形与命中区域，仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中，`overflow-clip-margin` 先本地扩展再随完整列表仿射变换并参与精确凸交集

### Requirement: 含 skew、矩阵列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.19）
CPU/GPU SHALL 消费同一 `DisplayList` 的局部边框盒、含 skew/matrix 列表的单一最终 `Affine2D` 与精确 `Clip`，用既有逆仿射局部圆角/描边 SDF 与全部凸半平面裁剪，不可逆命令不渲染。GPU scissor 仅作 `Clip.rect` 与视口保守优化，不得退回 AABB；不得新增后端特定 skew/matrix/列表分支、uniform/storage 字段或 shader 布局变化。圆角与描边定义于局部空间并随列表变形；无窗口交互、滚轮与事件重放 SHALL 只消费最终几何、`visible`、`Clip` 与 `stacking_order`，不重解析样式或仿射链，两端在既有容差内一致。

#### Scenario: CPU/GPU 渲染同一含 skew/matrix 列表显示列表

- **WHEN** 同一含单轴/双轴 skew、矩阵、非均匀缩放、旋转、顺序相关列表、局部圆角/描边与精确凸裁剪祖先的 `DisplayList` 分别交由 CPU 与 GPU 渲染，并同时包含奇异 skew、奇异矩阵或组合奇异列表命令
- **THEN** 两端跳过奇异/不可逆命令，在既有容差内输出一致的含 skew/矩阵列表凸形、局部变形圆角/描边与精确裁剪边界，不出现 AABB 角外溢出

#### Scenario: 无窗口交互消费同一含 skew/matrix 列表最终几何

- **WHEN** 对含 skew 单函数、矩阵单函数、含两者多函数列表、显式单位/零矩阵列表和层叠重叠兄弟的布局执行无窗口命中、滚轮目标与事件重放
- **THEN** 交互目标、显示顺序与 `hit_test` 共享同一 `stacking_order`、精确凸裁剪与逆仿射本地边框真值，不读取原始样式、不重排或折叠列表，奇异节点不可命中

### Requirement: 1.19 回归矩阵、文档证据与剩余非目标（版本 1.19）
实现 SHALL 覆盖含 `skew` 与 `matrix` 的列表 API、单函数及容量边界、非法语法、顺序差异、单一原点、祖先传播、组合奇异、精确裁剪/命中与 CPU/GPU 回归，并保持 1.18 既有基线兼容。实现 SHALL 完成 ECC Rust/安全审查与成熟库评估，更新语言、几何、架构、蓝图与验证文档至 `1.19`，记录真实命令、夹具迁移与双后端证据。受限二维 `matrix(...)`（含在 skew 列表中）已支持，不得继续列为非目标；`matrix3d`、三维/透视、单位/百分比/`calc()`、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 GC 仍为非目标。

#### Scenario: 1.18 基线与 1.19 含 skew/matrix 列表矩阵均通过

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata 与 diff 检查，并回归旧单函数 skew、1.18 列表与新含 skew/matrix 列表夹具
- **THEN** 1.18 无变换及单函数/旧列表 skew 几何、裁剪、显示、命中与 `Clip`/GPU 兼容行为不回归，全部新增含 skew/matrix 列表编译期、归一、顺序、原点、布局、奇异、显示与双后端测试通过

#### Scenario: 文档准确记录 1.19 skew/matrix 列表边界

- **WHEN** 核对语言、布局几何、架构、框架蓝图与验证文档
- **THEN** 文档准确说明 `skew` 与 `matrix(...)` 可作为 1 至 8 项空白分隔列表普通项、`TransformFunction::Skew`/`Matrix`/`TransformList`/`Transform::List`/`Transform::Matrix`、列表顺序和单一原点、`LayoutNode.transform_list` 与旧字段投影、奇异不变量、CPU/GPU 兼容、成熟库评估、真实命令结果与剩余非目标，不再把受限二维矩阵列为未实现
