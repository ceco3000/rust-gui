# layout-transform-skew-foundation Specification

## REMOVED Requirements

### Requirement: 受限静态二维 skew、matrix 与列表公开模型及编译期契约（版本 1.19）
**Reason**: 1.20 在既有 `skew`/`matrix` 与列表模型上新增严格编译期 `skewX`/`skewY` 语法糖，并保持无新枚举变体和有损兼容。
**Migration**: 改用下方“受限静态二维 skew、skewX/skewY、matrix 与列表公开模型及编译期契约（版本 1.20）”。

### Requirement: Affine2D::skew_degrees、含矩阵列表组合与数值安全（版本 1.19）
**Reason**: 需锁定 `skewX(a)` 等价 `skew(a)`/`skew(a, 0)`、`skewY(b)` 等价 `skew(0, b)` 及单轴切变与矩阵/缩放/列表/祖先组合后的统一数学与奇异规则。
**Migration**: 改用下方“Affine2D::skew_degrees、skewX/skewY 与含矩阵列表组合及数值安全（版本 1.20）”。

### Requirement: 原心 skew、矩阵、列表单一原点、祖先传播与布局/包含块隔离（版本 1.19）
**Reason**: `skewX`/`skewY` 展开后的既有 `Skew` 必须继承单一原点、`parent ∘ own` 传播、显式零存在性与布局/包含块隔离。
**Migration**: 改用下方“原心 skew、skewX/skewY、矩阵、列表单一原点、祖先传播与布局/包含块隔离（版本 1.20）”。

### Requirement: 奇异 skew、矩阵与列表的可见性、显示列表与命中不变量（版本 1.19）
**Reason**: 单轴切变与双轴 skew、缩放、矩阵、列表或祖先组合后仍可能奇异、近奇异、溢出或退化，必须共享既有降级和精确命中真值。
**Migration**: 改用下方“奇异 skew、skewX/skewY、矩阵与列表的可见性、显示列表与命中不变量（版本 1.20）”。

### Requirement: 含 skew、矩阵列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.19）
**Reason**: `skewX`/`skewY` 只改变编译期语法，必须验证精确凸裁剪、局部空间 SDF、显示和双后端继续消费同一最终仿射且无新字段。
**Migration**: 改用下方“含 skew、skewX/skewY、矩阵列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.20）”。

### Requirement: 1.19 回归矩阵、文档证据与剩余非目标（版本 1.19）
**Reason**: 1.20 从剩余非目标移除 `skewX`/`skewY`，迁移三组失效夹具并更新语言、几何、架构、蓝图与验证证据。
**Migration**: 改用下方“1.20 回归矩阵、夹具迁移、文档证据与剩余非目标（版本 1.20）”。

## ADDED Requirements

### Requirement: 受限静态二维 skew、skewX/skewY、matrix 与列表公开模型及编译期契约（版本 1.20）
`rgui_lang` SHALL 保留既有的 `Skew`、矩阵与列表公开模型，不得为 `skewX`/`skewY` 新增变体或字段；单轴语法 SHALL 映射到既有 `Skew` 单轴字段，单轴/矩阵单函数与混合列表 SHALL 显式保留零值和单位矩阵。`style!` MUST 在编译期严格校验单轴与矩阵语法，非法输入 SHALL 报含 `transform` 与函数语境的诊断。

#### Scenario: 合法 skew、skewX/skewY 与 matrix 单函数及混合列表在编译期展开并保留显式零

- **WHEN** `style!` 声明 `skew(20deg)`、`skewX(20deg)`、`skewY(-30.5deg)`、`matrix(1, 2, 3, 4, 5, 6)`、`skew(0deg, 0deg)`、`skewX(0deg)`、`skewY(0deg)`、`matrix(1, 0, 0, 1, 0, 0)`、`translate(10px, 0px) skewX(20deg) skew(20deg, -10deg) skewY(-10deg) matrix(1, 2, 3, 4, 5, 6) rotate(30deg)`、8 项混合列表或同规则重复声明
- **THEN** 单函数分别展开为既有 `Transform::Skew`/`Transform::Matrix`，其中 `skewX(a)` 得到 `Skew { x_degrees: a, y_degrees: 0.0 }`、`skewY(b)` 得到 `Skew { x_degrees: 0.0, y_degrees: b }`；多函数展开为保持顺序的 `Transform::List` 且对应项为既有 `TransformFunction::Skew`/`Matrix`；重复声明只保留最后一次，负零归正零且参数有限，显式零/单位矩阵仍为 `Some`

#### Scenario: 非法 skew、skewX/skewY、matrix 或列表分隔在编译期失败

- **WHEN** `style!` 尝试编译裸数字、百分比、其他单位、`calc()`/表达式、科学计数法、非有限值、错误大小写（含 `skewx`/`skewy`/`SKEWX`/`SkewX`）、`skew_X`、单轴多参数或逗号、函数名与括号间空白、`matrix3d`、空/缺失/尾随/双逗号、错误参数数量、非法函数间逗号/无空白/相邻括号、9 项列表、额外 token 或畸形括号
- **THEN** 编译失败，诊断定位到源码并包含 `transform` 与 `skew`/`skewX`/`skewY`/`matrix` 或列表分隔语境与具体原因，不生成可执行样式、降级值或运行期解析回退

### Requirement: Affine2D::skew_degrees、skewX/skewY 与含矩阵列表组合及数值安全（版本 1.20）
`skewX(a)` SHALL 等价于 `skew(a)`/`skew(a, 0)`，`skewY(b)` SHALL 等价于 `skew(0, b)`；两者 MUST 复用 `Affine2D::skew_degrees(x, y)` 构造 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0` 的切变仿射。`skew_degrees` MUST 使用 `f64` 中间精度：非有限角归零、负零归正、周期角取 `[0,180)`、精确 `0/45/135deg` 返回 `0/1/-1`、`90deg` 正向有限钳制；存储角只归一非有限与极端值，不按模改写。矩阵 SHALL 按 `Affine2D` 字段映射并归一；列表 SHALL 从单位矩阵按 `acc = acc.after(Fi)` 得 `F1 ∘ ... ∘ Fn`，奇异、近奇异或溢出时 `inverse()` MUST 为 `None`，公开结果有限无 panic。

#### Scenario: 单轴别名、双轴切变矩阵精确且可逆

- **WHEN** 分别比较并构造 `skewX(a)`/`skew(a)`/`skew(a, 0)` 与 `skewY(b)`/`skew(0, b)`，以及 `skew_degrees(0.0, 0.0)`、`skew_degrees(45.0, 0.0)`、`skew_degrees(0.0, 45.0)`、`skew_degrees(45.0, 20.0)`、`skew_degrees(135.0, 0.0)` 与周期角 `skew_degrees(225.0, 0.0)`，覆盖 `a/b = 0/45/135/225/-30.5/+15`
- **THEN** 对应 `Skew` 字段、矩阵分量与最终仿射逐项一致，`skewX` 的 `b` 与 `skewY` 的 `c` 为精确 `0.0`；`0/45/135deg` 使用精确系数，周期角得到等价矩阵，非奇异矩阵的 `inverse()` 可回映原点且 `after` 组合保持先内后外，既有单/双轴 skew 结果不回归

#### Scenario: 含单轴切变与矩阵列表的顺序组合和奇异、极端输入

- **WHEN** 计算 `rotate(30deg) skewX(20deg)`、`skewX(20deg) rotate(30deg)`、`skewY(10deg) skew(20deg, 10deg)`、`translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) skewX(20deg)` 与其反序列表的累积仿射，并构造单轴切变与双轴 skew、零缩放、奇异矩阵/零矩阵组合、注入 `NaN`/无穷极端分量与极大有限角
- **THEN** 顺序不同产生符合各自 `F1 ∘ ... ∘ Fn` 的不同矩阵，逆矩阵仅在最终可逆时存在并可回映原点；奇异或近奇异列表 `inverse()` 为 `None`，公开矩阵及映射始终有限且负零归零，极端映射溢出安全退化而不 panic，重复结果逐项一致

### Requirement: 原心 skew、skewX/skewY、矩阵、列表单一原点、祖先传播与布局/包含块隔离（版本 1.20）
单个 `Skew`（含 `skewX`/`skewY`）、单个 `Matrix` 或任意列表 SHALL 先形成 `M = F1 ∘ ... ∘ Fn`，再对整个变换仅一次应用 `T(origin) ∘ M ∘ T(-origin)`；单个 `Translate` 保留直接平移等价路径，单个矩阵 MUST 走一般原点路径。缺省原点为本地未缩放边框盒中心，显式原点保持本地有限坐标。`local_to_final` SHALL 按 `parent ∘ own` 传播；祖先与列表影响后代几何、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、margin/padding、滚动、粘性、相对偏移或未缩放包含块。有效 transform 按 `Style.transform.is_some()` 判定，显式零单轴切变、单位/零矩阵与含零项列表仍建立原子上下文与包含块候选，固定边界仅无有效祖先时重置。

#### Scenario: 单轴切变列表单一原点与祖先精确传播

- **WHEN** 节点声明含 `translate`、线性缩放/旋转、`skew`、`skewX`、`skewY` 与 `matrix` 的多个顺序列表，分别使用缺省和显式原点，并位于声明含单轴切变/双轴 skew/矩阵列表或非均匀缩放/旋转的祖先之下
- **THEN** 每层自身仿射等于 `T(origin) ∘ (F1 ∘ ... ∘ Fn) ∘ T(-origin)`，`skewX`/`skewY` 仅作为既有 `Skew` 普通项参与，最右函数先作用且整表原点仅应用一次；后代 `local_to_final` 严格按 `parent ∘ own` 组合，最终凸多边形、裁剪与命中符合完整列表，而正常流、尺寸、定位、滚动、粘性与包含块输入保持不变

#### Scenario: 显式零单轴切变、单位/零矩阵与固定边界

- **WHEN** 比较仅 `transform-origin`、`skewX(0deg)`、`skewY(0deg)`、`skew(0deg)`、`matrix(0, 0, 0, 0, 0, 0)`、`matrix(1, 0, 0, 1, 0, 0)`、`translate(0, 0) skewX(0deg)`、`translate(0, 0) matrix(1, 0, 0, 1, 0, 0)`，并将固定节点置于无有效 transform 祖先或含单轴切变单位/混合矩阵列表祖先的路径下
- **THEN** 仅原点节点不建立上下文或包含块候选；其余显式零/单位或列表为 `Some`、建立原子上下文与候选且单位变换矩阵为单位；无有效祖先时固定节点重置祖先滚动、位移、仿射与裁剪，有候选时使用最近候选未缩放 `content_box` 并在最终视觉阶段消费完整变换

### Requirement: 奇异 skew、skewX/skewY、矩阵与列表的可见性、显示列表与命中不变量（版本 1.20）
当单个 skew（含 `skewX`/`skewY` 展开结果）、单个矩阵、含零缩放/奇异双轴 skew/零矩阵/奇异矩阵的列表、列表组合后或与祖先组合后 `local_to_final.inverse()` 为 `None`、落入相对奇异阈值、点映射溢出或最终多边形退化时，节点 SHALL 令 `visible = false`，显示列表 MUST 跳过且不生成填充/描边命令，`hit_test` MUST 不可命中；布局仍输出有限、确定的公开列表元数据、仿射、AABB 与安全退化多边形，不得 panic。非奇异单轴/双轴 skew、矩阵或混合列表的边框/内容多边形 MUST 为局部盒经完整变换与单次原点后的仿射映射的精确凸多边形，AABB 仅为保守边界，不得替代裁剪、可见性或命中真值；列表顺序必须真实影响最终形状与命中区域。命中 SHALL 按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”，不得误命中变形 AABB 角外区域。

#### Scenario: 奇异 skew、单轴组合、列表奇异与组合后不可逆跳过显示且不可命中

- **WHEN** 节点声明 `skew(45deg, 45deg)`、`skew(30deg, 60deg)`、接近奇异阈值的 skew、`skewX(30deg) skewY(60deg)`、与祖先组合后不可逆的单轴切变、零/奇异矩阵、`skewX(20deg) scale(0)`、`matrix(1, 2, 3, 4, 5, 6) skewY(20deg)`、其他列表自身奇异或与祖先组合后不可逆，并与普通可见节点重叠
- **THEN** 该节点公开几何与列表元数据有限、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回其下方可见节点或不命中，重复布局与命中结果逐项一致且无 panic

#### Scenario: 非奇异单轴/双轴 skew、矩阵与顺序列表精确裁剪和 AABB 角外命中回归

- **WHEN** 对单轴切变 `skewX`/`skewY`、双轴 skew、非奇异矩阵、`skewX(20deg) translate(10px, 0px)` 与反序、`skewX(20deg) skewY(-10deg)` 与反序、`translate rotate skew matrix` 列表节点及其裁剪祖先，查询平行四边形/凸形外但位于保守 AABB 内外的点、裁剪边界内外点与精确多边形内点
- **THEN** 别名与等价 `skew` 形式多边形/命中一致，顺序不同得到各自精确凸形与命中区域，仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中，`overflow-clip-margin` 先本地扩展再随完整列表仿射变换并参与精确凸交集

### Requirement: 含 skew、skewX/skewY、矩阵列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.20）
CPU/GPU SHALL 消费同一 `DisplayList` 的局部边框盒、含 `skewX`/`skewY`/skew/矩阵列表的单一最终 `Affine2D` 与精确 `Clip`，用既有逆仿射局部圆角/描边 SDF 与全部凸半平面裁剪，不可逆命令不渲染。GPU scissor 仅作 `Clip.rect` 与视口保守优化，不得退回 AABB；不得新增后端特定单轴切变/skew/矩阵/列表分支、uniform/storage 字段、上传格式或 shader 布局变化。圆角与描边定义于局部空间并随列表变形；无窗口交互、滚轮与事件重放 SHALL 只消费最终几何、`visible`、`Clip` 与 `stacking_order`，不重解析样式或仿射链，两端在既有容差内一致。

#### Scenario: CPU/GPU 渲染同一含单轴切变与矩阵列表显示列表

- **WHEN** 同一含 `skewX`/`skewY`、单轴/双轴 skew、矩阵、非均匀缩放、旋转、顺序相关列表、局部圆角/描边与精确凸裁剪祖先的 `DisplayList` 分别交由 CPU 与 GPU 渲染，并同时包含 `skewX`/`skewY` 与缩放/矩阵/祖先组合奇异命令
- **THEN** 两端跳过奇异/不可逆命令，在既有容差内输出一致的含单轴切变/矩阵列表凸形、局部变形圆角/描边与精确裁剪边界，不出现 AABB 角外溢出，CPU/GPU 与无窗口交互共享同一真值

#### Scenario: 无窗口交互消费同一含单轴切变/矩阵列表最终几何

- **WHEN** 对含 `skewX`/`skewY` 单函数、矩阵单函数、含两者多函数列表、显式 `skewX(0deg)`/`skewY(0deg)` 与单位/零矩阵列表及层叠重叠兄弟的布局执行无窗口命中、滚轮目标与事件重放
- **THEN** 交互目标、显示顺序与 `hit_test` 共享同一 `stacking_order`、精确凸裁剪与逆仿射本地边框真值，不读取原始样式、不重排或折叠列表，奇异节点不可命中

### Requirement: 1.20 回归矩阵、夹具迁移、文档证据与剩余非目标（版本 1.20）
实现 SHALL 覆盖 `skewX`/`skewY` 单函数与列表、编译诊断、与 `skew` 等价、顺序/原点/祖先传播、元数据、显式零、奇异/极端、精确裁剪/命中与双后端回归，并保持 1.19 基线兼容。三组旧 `skew_x`/`skew_y`/列表非法函数夹具 MUST 迁移为真正不支持的函数样本。实现 SHALL 完成 ECC Rust/安全审查与成熟库评估，验证后更新语言、几何、架构、蓝图与验证文档至 `1.20`，记录真实命令、夹具迁移与双后端证据。`skewX`/`skewY` 不得再列为非法或非目标；`matrix3d`、三维/透视、错误大小写、其他单位、`calc()`、`clip-path`、动画、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT 与 GC 仍为非目标。

#### Scenario: 1.19 基线与 1.20 单轴切变完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端、格式/lint、metadata、diff 与目标体积检查，并回归旧 `skew`/`matrix`/列表夹具和新增/迁移的 `skewX`/`skewY` 夹具
- **THEN** 旧单/双轴 `skew`、`matrix`、列表、`Clip`、GPU uniform/storage 与像素基线不回归；新增编译期、别名等价、顺序、原点、元数据、奇异、精确几何/命中与双后端测试全部通过，目标目录未超过 5 GB

#### Scenario: 文档准确记录 1.20 单轴切变边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 及迁移后的失效夹具
- **THEN** 文档准确说明 `skewX`/`skewY` 严格语法与 `Skew` 映射、与 `skew` 等价、列表/单一原点、旧字段/存在性、数值/奇异不变量、成熟库评估、夹具迁移、真实命令结果与全部剩余非目标，且不再把 `skewX`/`skewY` 列为未实现或非法别名
