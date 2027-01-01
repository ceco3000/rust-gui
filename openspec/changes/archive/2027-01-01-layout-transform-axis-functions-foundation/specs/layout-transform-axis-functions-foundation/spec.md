# layout-transform-axis-functions-foundation Specification

## Purpose
定义版本 `1.21` 的受限静态二维单轴 translate/scale 函数基础：在既有 `style!` 编译期 transform 函数集合中新增严格大小写、紧邻左括号且恰好一个参数的 `translateX(...)`、`translateY(...)`、`scaleX(...)`、`scaleY(...)`，复用公开 `Transform::Translate`/`Scale`、`TransformFunction::Translate`/`Scale`、既有列表和仿射路径，完整继承列表顺序、单一原点、祖先传播、元数据、数值与奇异安全、精确凸裁剪、逆仿射命中及 CPU/GPU 显示契约，同时保持布局与包含块求解不写回。

## ADDED Requirements

### Requirement: 受限编译期 translateX/translateY/scaleX/scaleY 单轴语法与既有模型映射（版本 1.21）
`style!` SHALL 在编译期大小写敏感地解析 `translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`：函数名精确且紧邻 `(`，每个函数恰有 1 个无逗号有限 `f32` 参数；平移复用可选 `px` 坐标规则，缩放复用无单位十进制规则。四个函数 MUST 可作为单函数或 1 至 8 项 ASCII 空白分隔列表的普通项，重复声明整体替换，并展开为既有 `Transform::Translate`/`Scale` 与对应 `TransformFunction`；单轴平移补 `0.0`、单轴缩放补 `1.0`，不得新增公开变体、字段或运行期解析器。

#### Scenario: 合法轴函数单函数与混合列表在编译期展开

- **WHEN** `style!` 分别声明 `translateX(12px)`、`translateY(-4.5px)`、`translateX(0px)`、`translateY(0px)`、`scaleX(2)`、`scaleY(-0.5)`、`scaleX(0)`、`scaleY(1)`、带符号/小数/外围空白与 `-0` 的合法参数、四个函数位于首/中/尾且与既有函数混合的 2 至 8 项列表，以及同一规则重复声明
- **THEN** 单函数分别展开为既有 `Transform::Translate`/`Scale` 且未指定轴为 `0.0` 或 `1.0`，多函数展开为保序 `Transform::List` 且每项为既有 `TransformFunction`，负零归正零，重复声明只保留最后一次，显式零与单位值保持 `Some`，编译产物无运行期字符串解析器

#### Scenario: 轴函数非法语法在编译期失败

- **WHEN** `style!` 尝试编译错误大小写（如 `translatex`/`translatey`/`TRANSLATEX`/`TranslateX`/`scalex`/`SCALEY`/`ScaleY`）、函数名与 `(` 间空白、空参数、逗号参数、额外参数、尾随逗号、双逗号、`translateX`/`translateY` 使用 `%` 或其他非 `px` 单位、`scaleX`/`scaleY` 带 `px` 或百分比、`calc()`/表达式、指数、`NaN`/无穷等非有限值、嵌套或畸形括号、缺失/多余括号、无空白相邻函数、逗号分隔函数、额外 token 或第 9 项
- **THEN** 编译失败，诊断定位源码并包含 `transform` 与对应轴函数或列表分隔语境及具体原因，不生成可执行样式、降级值、部分 AST、运行期解析回退或隐式单位转换

### Requirement: 轴函数等价关系、列表顺序与单一原点仿射（版本 1.21）
`translateX(a)` SHALL 与 `translate(a)`、`translate(a, 0)` 完全等价；`translateY(b)` SHALL 与 `translate(0, b)` 完全等价且不得等于单参数 `translate(b)`；`scaleX(a)` SHALL 与 `scale(a, 1)` 完全等价；`scaleY(b)` SHALL 与 `scale(1, b)` 完全等价且不得等于单参数 `scale(b)`；单参数 `scale(a)` MUST 保持 `(a, a)`。四个轴函数作为列表项 SHALL 与旧函数共用同一 `F1 ∘ F2 ∘ ... ∘ Fn` 累积路径，最右函数先作用于点，不得重排、折叠或去重。单个 `Translate` 沿用既有直接平移等价路径；单个 `Scale` 与任一完整列表 MUST 只应用一次 `T(origin) ∘ M ∘ T(-origin)`，后代仿射继续严格满足 `parent ∘ own`。

#### Scenario: 四个轴函数与既有函数精确等价

- **WHEN** 分别解析并布局 `translateX(a)`/`translate(a)`/`translate(a, 0)`、`translateY(b)`/`translate(0, b)`、`translate(b)`、`scaleX(a)`/`scale(a, 1)`、`scaleY(b)`/`scale(1, b)`、`scale(b)` 与 `scale(b, b)`，覆盖正负/零/小数/负零、缺省与显式原点
- **THEN** 对应 `transform_list` 字段、最终 `local_to_final`、`border_polygon`/`content_polygon`、AABB 与逆变换逐项一致；`translateY(b)` 与 `translate(b)` 在 `b != 0` 时结果不同，`scaleY(b)` 与单参数 `scale(b)` 保持既定区别且单参数 `scale(b)` 继续等于 `scale(b, b)`

#### Scenario: 轴函数在列表顺序、单一原点与祖先传播中复用通用路径

- **WHEN** 比较 `translateX(20px) scaleY(2)` 与反序、`scaleX(2) translateY(10px)` 与反序、含四函数的混合列表，并将节点置于平移/缩放/旋转/切变/矩阵祖先下，分别使用缺省与显式 `transform-origin`
- **THEN** 每种顺序严格等于各自 `F1 ∘ ... ∘ Fn`，单个 `Translate` 保持直接平移等价结果，单个 `Scale` 与完整列表仅围绕本地原点应用一次，后代 `local_to_final` 严格等于 `parent ∘ own`，顺序不同按各自公式产生不同结果

### Requirement: 轴函数元数据、显式零身份与布局隔离（版本 1.21）
单个 `translateX`/`translateY` SHALL 保留既有 `Transform::Translate` 身份与单元素保序 `transform_list`，旧 `translate_x`/`translate_y` 投影为 `(a, 0.0)` 或 `(0.0, b)`；单个 `scaleX`/`scaleY` SHALL 保留 `Transform::Scale` 身份与单元素 `transform_list`，旧 `scale_x`/`scale_y` 投影为 `(a, 1.0)` 或 `(1.0, b)`；多函数列表 MUST 保序且旧标量字段回退默认值。显式零/单位轴函数与仅 `transform-origin` 的存在性区别、布局隔离及上下文/候选规则 MUST 保持既有约定。

#### Scenario: 元数据投影、显式零与单位身份保持兼容

- **WHEN** 分别布局缺省、仅 `transform-origin`、`translateX(12px)`、`translateY(-4.5px)`、`scaleX(2)`、`scaleY(-0.5)`、`translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)`、程序化单元素 `Translate`/`Scale` 列表与 `translateX(10px) scaleY(2) rotate(30deg)` 多函数列表
- **THEN** 缺省与仅原点 `transform_list = None` 且不建立有效 transform；单轴函数旧字段按对应轴投影且 `transform_list` 为单元素 `Some`；多函数列表保序且旧字段为既定默认值；所有显式零/单位值仍为 `Some` 并建立既有层叠上下文与包含块候选

#### Scenario: 轴函数不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排四个轴函数，改变参数或 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 轴函数数值归一、奇异降级、精确几何与双后端不变量（版本 1.21）
轴函数参数 SHALL 沿用既有归一规则：平移非有限归 `0.0`、缩放非有限归 `1.0`、负零归正零，有限值按既有范围钳制。仿射组合、逆、映射、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果有限、确定、无 panic。`translateX`/`translateY` 不改变线性部分；奇异、溢出或退化最终仿射 SHALL 有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中。非奇异结果 SHALL 复用精确凸多边形、保守 AABB、本地裁剪边距扩展、局部 SDF 与逆序精确裁剪 → 逆仿射 → 本地边框盒命中；CPU/GPU 与无窗口交互 MUST 消费同一真值且不新增后端分支、字段或 shader 布局变化。

#### Scenario: 极端参数归一、显式零缩放与组合奇异一致降级

- **WHEN** 向程序化与宏路径注入非有限、负零和极端有限平移/缩放值，并构造 `scaleX(0)`、`scaleY(0)`、`scaleX(0) rotate(30deg)`、`translateX(10px) scaleY(0)`、`scaleX(2) matrix(0, 0, 0, 0, 0, 0)`、非奇异轴函数与奇异祖先组合，以及重叠可见节点，连续布局与命中两次
- **THEN** 宏与归一结果中负零归正零、非有限值分别归 `0.0`/`1.0`、有限值按既有范围钳制；奇异节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回下方可见节点或空，两次结果逐项一致且无 panic

#### Scenario: 非奇异精确裁剪、AABB 角外命中与 CPU/GPU 一致

- **WHEN** 对含四函数单函数、混合列表与轴函数祖先裁剪的节点查询变形 AABB 角外点、精确凸多边形内点、裁剪边界内外点与逆仿射后本地边框边界点，并将含局部圆角/描边、精确裁剪与奇异命令的同一 `DisplayList` 交给 CPU、GPU 与无窗口交互
- **THEN** `border_polygon`/`content_polygon`/`clip_polygon` 为精确凸变换与凸交，AABB 仅保守；仅精确裁剪内且逆仿射后位于本地边框盒的点可命中，AABB 角外不误命中；圆角/描边随最终仿射变形，CPU/GPU 在既有容差内一致，不可逆命令在两端均跳过

### Requirement: 1.21 回归、夹具复查与文档证据（版本 1.21）
实现 SHALL 覆盖四函数编译期、映射、等价性、顺序/原点/祖先、元数据、显式零、数值/奇异、精确几何/命中与 CPU/GPU 回归，并保持 `1.20` 及既有基线兼容。实现前 MUST 复查 `rgui-lang/tests/ui/` 是否存在将 `translateX`/`translateY`/`scaleX`/`scaleY` 断言为非法的旧夹具；初始检查未发现可确认旧夹具，仅在复查确认存在时才迁移并同步 `.stderr`，MUST NOT 虚构夹具迁移。实现 SHALL 完成 ECC Rust/安全审查与成熟库评估，验证后更新语言、几何、架构、蓝图与验证文档至 `1.21`，记录真实命令、夹具复查结论与双后端证据，并保留全部非目标边界。

#### Scenario: 1.20 基线回归与 1.21 完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端、格式/lint、metadata、diff 与目标体积检查，并回归旧 `translate`/`scale`/`skewX`/`skewY`/`matrix`/列表/`Clip`/GPU uniform-storage 基线及新增轴函数夹具
- **THEN** 旧基线与像素结果不回归；新增编译期、映射、等价性、顺序、原点、元数据、布局隔离、数值/奇异、精确几何/命中与双后端测试全部通过，目标目录未超过 5 GB，夹具报告与仓库实际内容一致

#### Scenario: 文档准确记录 1.21 轴函数边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明 `translateX`/`translateY`/`scaleX`/`scaleY` 严格语法、到既有 `Translate`/`Scale` 的映射、等价关系、单参数 `scale(a)` 不变、列表/单一原点、元数据/显式零、数值/奇异、精确几何/局部 SDF/双后端、成熟库评估、夹具复查结论、真实命令结果与全部剩余非目标，且不再把四函数列为未实现或非法
