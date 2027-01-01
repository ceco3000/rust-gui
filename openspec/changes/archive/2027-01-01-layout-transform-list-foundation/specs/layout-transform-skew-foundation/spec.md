# layout-transform-skew-foundation Specification

## REMOVED Requirements

### Requirement: 受限静态二维 skew 公开模型与编译期契约（版本 1.17）
**Reason**: `skew` 从只能单独出现迁移为可作为 1 至 8 项空白分隔列表中的一项，并新增 `TransformFunction::Skew` 与固定容量 `TransformList` 表达顺序。
**Migration**: 改用下方“受限静态二维 skew 与列表公开模型及编译期契约（版本 1.18）”。

### Requirement: Affine2D::skew_degrees 矩阵构造与数值安全（版本 1.17）
**Reason**: `skew_degrees` 继续作为列表单函数构件参与 `acc = acc.after(Fi)` 组合，需明确列表自身、单项或组合后奇异及新增容量归一的安全边界。
**Migration**: 改用下方“Affine2D::skew_degrees、列表组合与数值安全（版本 1.18）”。

### Requirement: 原心 skew、祖先传播与布局/包含块隔离（版本 1.17）
**Reason**: `skew` 作为列表项时 `transform-origin` 必须仅对完整列表应用一次，而非围绕每个函数逐一执行。
**Migration**: 改用下方“原心 skew、列表单一原点、祖先传播与布局/包含块隔离（版本 1.18）”。

### Requirement: 奇异 skew 的可见性、显示列表与命中不变量（版本 1.17）
**Reason**: 除单个奇异 skew 外，列表中的任一奇异项、零缩放或与祖先组合后不可逆均需统一降级，并覆盖顺序相关非奇异列表的精确几何与命中。
**Migration**: 改用下方“奇异 skew 与列表的可见性、显示列表与命中不变量（版本 1.18）”。

### Requirement: 精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.17）
**Reason**: CPU/GPU 与交互继续消费含 skew 项的完整列表最终仿射，不新增后端特定 skew/列表分支或 GPU 布局字段。
**Migration**: 改用下方“列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.18）”。

### Requirement: 1.17 回归矩阵、文档证据与剩余非目标（版本 1.17）
**Reason**: 1.18 从剩余非目标移除受限多函数列表（含 `skew` 列表项），需新增组合顺序、单一原点、奇异和双后端回归并更新文档证据。
**Migration**: 改用下方“1.18 回归矩阵、文档证据与剩余非目标（版本 1.18）”。

## ADDED Requirements

### Requirement: 受限静态二维 skew 与列表公开模型及编译期契约（版本 1.18）
`rgui_lang` SHALL 保留并重导出 `Transform::Skew`、`Affine2D`、`Point`，新增 `MAX_TRANSFORM_FUNCTIONS = 8`、含 `Skew` 的四变体 `TransformFunction`、固定 `TransformList`、`TransformListError` 与 `Transform::List`，值类型保持 `Debug + Clone + Copy + PartialEq`。`LayoutNode` 旧 skew 字段仅在单函数 `Skew` 时记录自身规范化角，多函数回退 `0.0` 且不累计祖先。`style!` SHALL 编译期接受单函数 skew 或其作为 1 至 8 项空白分隔列表的一项，沿用 1.17 参数、单位、有限性与角度规则，单函数展开旧变体、多函数展开保序列表；非法语法 MUST 编译失败且含 `transform`/`skew` 语境。

#### Scenario: 合法 skew 单函数与列表项在编译期展开并保留显式零

- **WHEN** `style!` 声明 `skew(20deg)`、`skew(-0.5deg, +30deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`translate(10px, 0px) skew(20deg, -10deg)`、8 项含 `skew` 混合列表或同规则重复声明
- **THEN** 单独 `skew` 展开为 `Some(Transform::Skew { x_degrees, y_degrees })`，多函数展开为保持顺序的 `Transform::List` 且 `TransformFunction::Skew` 参数规范，重复声明只保留最后一次，负零归零且角度有限，显式零单函数或单位列表仍为 `Some`

#### Scenario: 非法 skew 或列表分隔在编译期失败

- **WHEN** `style!` 尝试编译裸数字、百分比、其他单位、`calc()`/表达式、科学计数法、非有限值、错误大小写、`skewX`/`skewY`、空/缺失/尾随/双逗号、三参数、非法函数间逗号/无空白/相邻括号、9 项列表、额外 token 或畸形括号
- **THEN** 编译失败，诊断定位到源码并包含 `transform`/`skew` 或列表分隔语境与具体原因，不生成可执行样式、降级值或运行期解析回退

### Requirement: Affine2D::skew_degrees、列表组合与数值安全（版本 1.18）
`Affine2D::skew_degrees(x, y)` SHALL 构造 CSS 切变 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0`，使用 `f64` 中间精度：非有限角归零、负零归正、周期角取 `[0,180)`、精确 `0/45/135deg` 返回 `0/1/-1`、`90deg` 正向有限钳制。程序化 skew 存储角归一非有限与极端值且不按模改写。列表 SHALL 从单位矩阵按序 `acc = acc.after(Fi)` 得 `F1 ∘ ... ∘ Fn`，最右先作用；单项、组合或祖先传播后奇异/近奇异/溢出时 `inverse()` MUST 为 `None`，公开结果有限无 panic。

#### Scenario: 单轴与双轴切变矩阵精确且可逆

- **WHEN** 分别构造 `skew_degrees(0.0, 0.0)`、`skew_degrees(45.0, 0.0)`、`skew_degrees(0.0, 45.0)`、`skew_degrees(45.0, 20.0)`、`skew_degrees(135.0, 0.0)` 与周期角 `skew_degrees(225.0, 0.0)`
- **THEN** 矩阵字段符合规定公式，`0/45/135deg` 使用精确系数，周期角得到等价矩阵，非奇异矩阵的 `inverse()` 可回映原点且 `after` 组合保持先内后外

#### Scenario: 含 skew 列表的顺序组合与奇异、极端输入

- **WHEN** 计算 `rotate(30deg) skew(20deg, 10deg)`、`skew(20deg, 10deg) rotate(30deg)`、`translate(10px, 0px) skew(20deg)` 等列表的累积仿射，并构造 `skew(45deg, 45deg)`、零缩放组合、`skew(90deg, 0deg)`、注入 `NaN`/无穷角度与极大有限角
- **THEN** 顺序不同产生符合各自 `F1 ∘ ... ∘ Fn` 的不同矩阵，逆矩阵仅在最终可逆时存在并可回映原点；奇异或近奇异列表 `inverse()` 为 `None`，公开矩阵及映射始终有限且负零归零，极端映射溢出安全退化而不 panic，重复结果逐项一致

### Requirement: 原心 skew、列表单一原点、祖先传播与布局/包含块隔离（版本 1.18）
`skew` 单项或列表 `[F1,...,Fn]` SHALL 先形成 `M_list = F1 ∘ ... ∘ Fn`，再对整个列表仅一次应用 `T(origin) ∘ M_list ∘ T(-origin)`；缺省原点为中心，显式原点为本地有限坐标。`local_to_final` SHALL 按 `parent ∘ own` 传播，使含 skew 的祖先与列表影响后代精确几何、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、margin/padding、滚动、粘性、相对偏移或未缩放包含块。有效 transform 按原始 `Style.transform.is_some()` 判定，显式零/单位列表仍建立原子上下文与包含块候选，固定边界仅无有效祖先时重置。

#### Scenario: skew 列表单一原点与祖先精确传播

- **WHEN** 节点声明含 `translate`、线性缩放/旋转与 `skew` 的多个顺序列表，分别使用缺省和显式原点，并位于声明含 `skew` 列表或非均匀缩放/旋转的祖先之下
- **THEN** 每层自身仿射等于 `T(origin) ∘ (F1 ∘ ... ∘ Fn) ∘ T(-origin)`，最右函数先作用且原点仅应用一次；后代 `local_to_final` 严格按 `parent ∘ own` 组合，最终凸多边形、裁剪与命中符合完整列表，而正常流、滚动、粘性与包含块输入保持不变

#### Scenario: 显式零 skew、单位列表与固定边界

- **WHEN** 比较仅 `transform-origin`、`skew(0deg)`、`skew(0deg, 0deg)`、`translate(0, 0) skew(0deg)`，并将固定节点置于无有效 transform 祖先或含单位/混合 skew 列表祖先的路径下
- **THEN** 仅原点节点不建立上下文或包含块候选；其余显式零/单位列表为 `Some`、建立原子上下文与候选且自身矩阵为单位；无有效祖先时固定节点重置祖先滚动、位移、仿射与裁剪，有候选时使用最近候选未缩放 `content_box` 并在最终视觉阶段消费完整列表

### Requirement: 奇异 skew 与列表的可见性、显示列表与命中不变量（版本 1.18）
当单个 skew、含零缩放/奇异 skew 的列表、列表组合后或与祖先组合后 `local_to_final.inverse()` 为 `None`、落入相对奇异阈值、点映射溢出或最终多边形退化时，节点 SHALL 令 `visible = false`，显示列表 MUST 跳过且不生成填充/描边命令，`hit_test` MUST 不可命中；布局仍输出有限、确定的公开列表元数据、仿射、AABB 与安全退化多边形，不得 panic。非奇异单独 skew 或含 skew 列表的边框/内容多边形 MUST 为局部盒经完整列表与单次原点后的仿射映射的精确凸多边形，AABB 仅为保守边界，不得替代裁剪、可见性或命中真值；列表顺序必须真实影响最终形状与命中区域。命中 SHALL 按 `stacking_order` 逆序执行“精确 `clip_polygon` → 逆仿射 → 本地边框盒”，不得误命中变形 AABB 角外区域。

#### Scenario: 奇异 skew、列表奇异与组合后不可逆跳过显示且不可命中

- **WHEN** 节点声明 `skew(45deg, 45deg)`、`skew(30deg, 60deg)`、接近奇异阈值的 skew、`skew(20deg) scale(0)`、其他列表自身奇异或与祖先组合后不可逆，并与普通可见节点重叠
- **THEN** 该节点公开几何与列表元数据有限、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回其下方可见节点或不命中，重复布局与命中结果逐项一致

#### Scenario: 非奇异 skew 与顺序列表精确裁剪和 AABB 角外命中回归

- **WHEN** 对单轴/非奇异双轴 skew、`translate rotate skew` 与反向顺序列表节点及其裁剪祖先，查询平行四边形/组合凸形外但位于保守 AABB 内外的点、裁剪边界内外点与精确多边形内点
- **THEN** 顺序不同得到各自精确凸形与命中区域，仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中，`overflow-clip-margin` 先本地扩展再随完整列表仿射变换并参与精确凸交集

### Requirement: 列表精确凸裁剪、局部 SDF 与 CPU/GPU 双后端一致（版本 1.18）
CPU/GPU SHALL 消费同一 `DisplayList` 的局部边框盒、完整含 skew 列表的单一最终 `Affine2D` 与精确 `Clip`，用既有逆仿射局部圆角/描边 SDF 与全部凸半平面裁剪，不可逆命令不渲染。GPU scissor 仅作 `Clip.rect` 与视口保守优化，不得退回 AABB；不得新增后端特定列表分支、uniform/storage 字段或 shader 布局变化。圆角与描边定义于局部空间并随列表变形；无窗口交互、滚轮与事件重放 SHALL 只消费最终几何、`visible`、`Clip` 与 `stacking_order`，不重解析样式或仿射链，两端在既有容差内一致。

#### Scenario: CPU/GPU 渲染同一含 skew 列表显示列表

- **WHEN** 同一含单轴/双轴 skew 项、非均匀缩放、旋转、顺序相关列表、局部圆角/描边与精确凸裁剪祖先的 `DisplayList` 分别交由 CPU 与 GPU 渲染，并同时包含奇异 skew 或组合奇异列表命令
- **THEN** 两端跳过奇异/不可逆命令，在既有容差内输出一致的含 skew 列表凸形、局部变形圆角/描边与精确裁剪边界，不出现 AABB 角外溢出

#### Scenario: 无窗口交互消费同一含 skew 列表最终几何

- **WHEN** 对含 skew 单函数与多函数列表节点、显式单位列表和层叠重叠兄弟的布局执行无窗口命中、滚轮目标与事件重放
- **THEN** 交互目标、显示顺序与 `hit_test` 共享同一 `stacking_order`、精确凸裁剪与逆仿射本地边框真值，不读取原始样式、不重排或折叠列表，奇异节点不可命中

### Requirement: 1.18 回归矩阵、文档证据与剩余非目标（版本 1.18）
实现 SHALL 覆盖含 `skew` 项的列表 API、单函数及 1/2/8/9 项与非法列表语法、顺序差异、单一原点、祖先传播、列表与组合奇异可见性、精确裁剪/命中与 CPU/GPU 回归，并保持 1.17 无变换及单函数 translate/scale/rotate/skew、局部 SDF、`Clip` 仅 `Clone`、GPU uniform/storage buffer 与旧字段兼容基线不回归。实现 SHALL 完成 ECC Rust/安全审查，更新语言、几何、架构、蓝图与验证文档至 `1.18`，记录列表成熟库评估、真实命令结果、夹具迁移与双后端证据。受限多函数列表（包括 `skew` 作为其中一项）已由本能力支持，不得继续列为非目标；`skewX`/`skewY`、百分比/`calc()`、三维、`clip-path`、动画、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe`、JIT 与 tracing GC 仍为非目标。

#### Scenario: 1.17 单函数基线与 1.18 含 skew 列表矩阵均通过

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata 与 diff 检查，并回归旧单函数 skew 与新含 skew 列表夹具
- **THEN** 1.17 无变换及单函数 translate/scale/rotate/skew 几何、裁剪、显示、命中与 `Clip`/GPU 兼容行为不回归，全部新增含 skew 列表编译期、顺序、原点、布局、奇异、显示与双后端测试通过

#### Scenario: 文档准确记录 1.18 skew 列表边界

- **WHEN** 核对语言、布局几何、架构、框架蓝图与验证文档
- **THEN** 文档准确说明 `skew` 可作为 1 至 8 项空白分隔列表项、`TransformFunction::Skew`/`TransformList`/`Transform::List`、列表顺序和单一原点、`LayoutNode.transform_list` 与旧字段投影、奇异不变量、CPU/GPU 兼容、真实命令结果与剩余非目标，不再把受限多函数列表列为未实现
