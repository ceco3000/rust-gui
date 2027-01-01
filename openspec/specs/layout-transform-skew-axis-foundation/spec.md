# layout-transform-skew-axis-foundation Specification

## Purpose
定义版本 `1.20` 的受限静态二维 `skewX(...)`/`skewY(...)` 单轴切变基础：在既有 `style!` 编译期 transform 函数集合中新增严格大小写、恰好一个 `deg` 参数的语法糖，复用公开 `Transform::Skew`/`TransformFunction::Skew` 与 `Affine2D::skew_degrees`，完整继承列表顺序、单一原点、祖先传播、元数据、数值/奇异安全、精确凸裁剪、逆仿射命中与 CPU/GPU 显示契约，同时保持布局与包含块求解不写回。

## Requirements

### Requirement: skewX/skewY 与既有 skew/列表仿射语义等价（版本 1.20）
`skewX(a)` SHALL 与 `skew(a)`、`skew(a, 0)` 完全等价，`skewY(b)` SHALL 与 `skew(0, b)` 完全等价；两者 MUST 使用 `Affine2D::skew_degrees(x, y)` 构造 `a=1`、`b=tan(y)`、`c=tan(x)`、`d=1`、`tx=ty=0` 的切变仿射，不得复制或另写一套几何公式。作为列表项时 SHALL 与其他函数共同从 `Affine2D::IDENTITY` 按顺序执行 `acc = acc.after(function)`，使 `[F1, ..., Fn]` 严格等于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右函数先作用于点；单个 `skewX`/`skewY` 与完整列表 MUST 只应用一次 `T(origin) ∘ M ∘ T(-origin)`，祖先传播继续严格满足 `parent ∘ own`，不得重排、折叠或去重。

#### Scenario: 单轴别名与双轴 skew 仿射精确等价

- **WHEN** 分别解析并布局 `skewX(a)`、`skew(a)`、`skew(a, 0)` 与 `skewY(b)`、`skew(0, b)`，覆盖 `a/b = 0/45/135/225/-30.5/+15` 度、显式原点与缺省原点
- **THEN** 对应 `transform_list` 的 `Skew` 字段与最终 `local_to_final`、三类精确多边形、AABB 和逆变换逐项一致；`skewX` 的 `b=0` 保持精确 `0.0`，`skewY` 的 `c=0` 保持精确 `0.0`

#### Scenario: 单轴别名在列表顺序与祖先传播中保持通用仿射项行为

- **WHEN** 比较 `skewX(20deg) translate(10px, 0px)` 与反序、`skewX(20deg) skewY(-10deg)` 与反序、`rotate(30deg) skewX(20deg) scale(2)` 列表，以及位于 `matrix`/非均匀缩放/反射祖先下的子节点
- **THEN** 每种顺序严格等于各自 `F1 ∘ ... ∘ Fn`，整表仅围绕本地原点应用一次，子节点 `local_to_final` 严格等于 `parent ∘ own`，顺序不同得到符合各自公式的不同结果

### Requirement: skewX/skewY 角度归一、数值安全与奇异降级（版本 1.20）
`skewX`/`skewY` 参数 SHALL 沿用与 `skew` 相同的归一和数值规则：程序化 `TransformList` 与布局归一将有限角钳制到 `±(f32::MAX / 4.0)`、非有限角归 `0.0`、负零归正零且不按模改写存储角；`Affine2D::skew_degrees` MUST 使用 `f64` 中间精度，非有限归零、负零归正、周期角取 `[0,180)`、`0/45/135deg` 返回精确 `0/1/-1`、`90deg` 正向有限钳制。单轴切变与双轴 `skew`、`scale`、`matrix`、列表或祖先组合后行列式为零、落入相对奇异阈值、映射溢出、非有限或几何退化时，`inverse()` MUST 为 `None`、`visible = false`、无显示命令、不可命中、所有公开结果有限确定、重复布局一致且无 panic。

#### Scenario: 周期角、负零与极端角保持有限确定

- **WHEN** 解析 `skewX(-0.0deg)`、`skewY(+0.0deg)`、`skewX(225deg)`、`skewY(405deg)`、极大有限角度、缺失轴零值，并对程序化列表注入 `NaN`、无穷、负零和极端有限角
- **THEN** 宏层与归一后负零均归正零，有限极端值被钳制、非有限值归零，存储角不按周期改写；`Affine2D::skew_degrees` 按既定周期与 `0/45/135/90deg` 规则输出有限矩阵，重复计算逐项一致且无 panic

#### Scenario: 奇异组合与映射溢出统一不可见、无命令且不可命中

- **WHEN** `skewX`/`skewY` 与 `skew(45deg, 45deg)`、`skew(30deg, 60deg)`、`scale(0)`、零/奇异 `matrix`、其他列表项或祖先组合后不可逆，或极端有限角导致映射溢出，并与可见节点重叠
- **THEN** 节点公开几何有限确定、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回下方可见节点或空，连续布局/命中两次逐项一致且无 panic

### Requirement: skewX/skewY 元数据、精确几何、显示命中与双后端一致（版本 1.20）
单个 `skewX(a)`/`skewY(b)` SHALL 保留既有 `Style.transform` 与 `Transform::Skew` 身份，`transform_list` 为保序单元素，旧 `skew_x_degrees`/`skew_y_degrees` 为 `a/0.0` 或 `0.0/b`；多函数列表 MUST 保序且旧字段回退默认值；显式零仍为 `Some` 并保留有效 transform 身份，仅 `transform-origin` 不构成有效 transform。非奇异结果 SHALL 复用精确凸多边形、裁剪、保守 AABB、`visible`、`stacking_order`、显示命令、逆仿射命中与局部 SDF；布局、滚动、粘性、相对偏移与未缩放包含块 MUST NOT 读取该语法或最终仿射。CPU/GPU 与无窗口交互 SHALL 消费同一显示契约，不新增后端分支、GPU 字段或 shader 布局变化。

#### Scenario: 元数据投影与显式零存在性保持兼容

- **WHEN** 分别布局缺省、仅 `transform-origin`、`skewX(12deg)`、`skewY(-7.5deg)`、`skewX(0deg)`、`skewY(0deg)`、程序化单元素 `Skew` 列表与 `translate(10px, 0px) skewX(20deg) skewY(-10deg)`，并比较 `matrix`/缩放/滚动/粘性/相对/绝对/固定子节点
- **THEN** 缺省与仅原点 `transform_list = None` 且不建立有效 transform；单 `skewX`/`skewY` 的旧字段按对应轴投影且 `transform_list` 为单元素 `Some`；多函数列表保序且旧字段为默认值；显式零仍为 `Some`；正常流、尺寸、定位、滚动、粘性与包含块输入逐项不变

#### Scenario: 精确几何、逆仿射命中与 CPU/GPU 一致

- **WHEN** 对非奇异 `skewX`/`skewY` 单函数、混合列表及其裁剪祖先查询精确多边形、AABB 角外点、裁剪边界内外点与反仿射本地边框边界，并将含局部圆角/描边、精确裁剪和奇异命令的同一 `DisplayList` 交由 CPU/GPU 渲染和无窗口命中
- **THEN** `border_polygon`/`content_polygon`/`clip_polygon` 为精确凸变换与凸交，AABB 仅保守；仅精确裁剪内且逆仿射后位于本地边框盒的点可命中，AABB 角外不误命中；圆角/描边随切变变形，CPU/GPU 在既有容差内一致，奇异命令被两端跳过

### Requirement: 受限编译期 skewX/skewY 单轴角度单位语法与既有模型映射（版本 1.25）
`style!` SHALL 在编译期大小写敏感地解析 `skewX(<angle><unit>)` 与 `skewY(<angle><unit>)`：函数名 MUST 精确小写且紧邻 `(`，恰有 1 个无逗号角度参数；数值仅允许可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点且有限，单位 MUST 紧邻数值且只接受严格小写 `deg`、`rad`、`grad`、`turn`。宏 MUST 用 `f64` 按 `deg = n`、`rad = n * 180.0 / PI`、`grad = n * 0.9`、`turn = n * 360.0` 换算，转为有限可表示的 `f32` 度值并将负零归 `+0.0`，不可表示则编译失败。两者 MUST 可作为单函数或 1 至 8 项列表普通项，重复声明整体替换；`skewX(a)`/`skewY(b)` SHALL 展开为既有 `Transform::Skew`/`TransformFunction::Skew`，未指定轴为 `0.0`，MUST NOT 新增变体、字段、单位身份或运行期解析器。

#### Scenario: 合法四单位 skewX/skewY 单函数与混合列表在编译期展开

- **WHEN** `style!` 声明 `skewX(20deg)`、`skewX(100grad)`、`skewY(1rad)`、`skewY(0.5turn)`、`skewX( 50grad )`、`skewY(-0.0rad)`、`skewX(0deg)`、`skewX(50grad) skewY(0.5turn)`、`skewX`/`skewY` 位于首/中/尾且与 `translate`/`scale`/`rotate`/`skew`/`matrix` 混合的 2 至 8 项列表，以及同规则重复声明
- **THEN** 单独 `skewX`/`skewY` 展开为对应既有 `Transform::Skew` 且未指定轴为 `0.0`，四单位按公式换算为有限 `f32` 度值且不保留单位源码身份，多函数展开为保序 `Transform::List` 且各项为既有 `TransformFunction`（含对应 `Skew` 字段），负零归正零，重复声明只保留最后一次，显式零仍保持 `Some`，编译产物无运行期字符串解析器

#### Scenario: 非法 skewX/skewY 角度单位与语法在编译期失败

- **WHEN** `style!` 尝试编译 `skewx`/`skewy`/`SKEWX`/`SkewX`/`SkewY`、`skew_X`、`skewX`/`skewY` 缺参数、多于 1 个参数、空项、尾随/双逗号、裸数字、`10DEG`、`10Rad`、`10RAD`、数值与单位间空白、`10 %`、`10px`、`calc()`/表达式/嵌套括号、`1e2rad`、`NaN`/`infinity`、缺失/多余括号、函数间逗号、无空白相邻函数、额外 token 或第 9 项，以及 `scaleX(180deg)`/`scaleY(0.5turn)`/`translateX(1rad)`
- **THEN** 编译失败，诊断定位源码并包含 `transform` 与 `skewX`/`skewY` 或列表分隔语境及具体原因，不生成可执行样式、降级值、部分 AST 或运行期解析回退

### Requirement: 1.25 回归矩阵、夹具迁移、文档证据与非目标（版本 1.25）
实现 SHALL 完成 `skewX`/`skewY` 四角度单位与等价 `skew` 语义、列表、原点、奇异、精确几何命中及双后端回归，并保持 `1.24` 基线兼容。`style_transform_skew_axis_units.rs` 中确认变为合法的角度行 MUST 按实际复查迁移或拆分并同步 `.stderr`，其余非法样例继续失败。实现 SHALL 完成 ECC 审查、成熟库评估、真实命令验证及 `1.25` 文档；裸数字、`%`、错误单位/大小写/空白、`calc()`、运行期解析、新依赖、`unsafe`、JIT 与 GC 继续排除。

#### Scenario: 1.24 基线与 1.25 单轴切变角度单位完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端、格式/lint、metadata、diff 与目标体积检查，并回归旧 `skew`/`skewX`/`skewY`/`matrix`/列表夹具和新增/迁移的角度单位夹具
- **THEN** 旧单/双轴 `skew`、`matrix`、列表、`Clip`、GPU uniform/storage 与像素基线不回归；四单位编译、换算、别名等价、顺序、原点、元数据、奇异、精确几何/命中与双后端测试全部通过，目标目录未超过 5 GB，实际夹具清单与仓库改动一致

#### Scenario: 文档准确记录 1.25 单轴切变角度单位边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 及迁移后的失效夹具
- **THEN** 文档准确说明 `skewX`/`skewY` 的角度单位严格语法与 `f64` 到 `f32` 换算、与 `skew` 等价、未指定轴为 `0.0`、不保留单位源码身份、列表/单一原点、旧字段/存在性、存储角沿用既有有限钳制与 `Affine2D::skew_degrees` 周期规则、数值/奇异不变量、成熟库评估、实际夹具迁移、真实命令结果与全部剩余非目标
