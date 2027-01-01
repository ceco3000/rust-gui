# layout-transform-axis-functions-foundation Specification

## REMOVED Requirements

### Requirement: 受限编译期 translateX/translateY/scaleX/scaleY 单轴语法与既有模型映射（版本 1.21）
**Reason**: 1.22 扩展 `translateX`/`translateY` 坐标以接受百分比并保留 `Length` 身份，同时保持 `scaleX`/`scaleY` 拒绝百分比。
**Migration**: 改用下方“受限编译期百分比 translateX/translateY 与 scaleX/scaleY 单轴语法及模型映射（版本 1.22）”。

### Requirement: 轴函数等价关系、列表顺序与单一原点仿射（版本 1.21）
**Reason**: 百分比单轴平移需按元素自身最终本地 `border_box` 解析，并与对应双参数 `translate` 保持精确等价。
**Migration**: 改用下方“轴函数等价关系、百分比基准、列表顺序与单一原点仿射（版本 1.22）”。

### Requirement: 轴函数元数据、显式零身份与布局隔离（版本 1.21）
**Reason**: 1.22 需明确 `transform_list` 保留百分比身份、旧 `translate` 像素投影按最终边框盒解析，以及显式零百分比身份。
**Migration**: 改用下方“轴函数元数据、百分比身份、显式零与布局隔离（版本 1.22）”。

### Requirement: 轴函数数值归一、奇异降级、精确几何与双后端不变量（版本 1.21）
**Reason**: 1.22 增加 `Length` signed 载荷归一与最终 `border_box` 的 `f64` 百分比解析，同时保留奇异降级、精确几何与双后端不变量。
**Migration**: 改用下方“轴函数数值归一、百分比解析、奇异降级、精确几何与双后端（版本 1.22）”。

### Requirement: 1.21 回归、夹具复查与文档证据（版本 1.21）
**Reason**: 1.22 起 `translateX(10%)` 合法，需迁移实际 UI 夹具并更新回归矩阵和文档证据。
**Migration**: 改用下方“1.22 回归、夹具迁移与文档证据（版本 1.22）”。

## ADDED Requirements

### Requirement: 受限编译期百分比 translateX/translateY 与 scaleX/scaleY 单轴语法及模型映射（版本 1.22）
`style!` SHALL 在编译期大小写敏感地解析 `translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`：函数名精确且紧邻 `(`，每个函数恰有 1 个无逗号有限参数；`translateX`/`translateY` 的坐标 MUST 接受既有无单位或紧邻 `px` 的像素值以及紧邻 `%` 的有限百分比值，`scaleX`/`scaleY` MUST 继续使用禁止单位的有限十进制规则并拒绝百分比。四个函数 MUST 可作为单函数或 1 至 8 项 ASCII 空白分隔列表的普通项，重复声明整体替换，并展开为既有 `Transform::Translate`/`Scale` 与对应 `TransformFunction`；`Translate` 的 `x`/`y` MUST 为 `Length`，未指定平移轴 MUST 补 `Length::Px(0.0)`，单轴缩放补 `1.0`，不得新增公开变体、重复坐标类型、字段或运行期解析器。

#### Scenario: 合法百分比/px 单轴平移、单轴缩放混合列表在编译期展开

- **WHEN** `style!` 分别声明 `translateX(12px)`、`translateX(50%)`、`translateY(-4.5px)`、`translateY(-25%)`、`translateX(0%)`、`translateY(0px)`、`scaleX(2)`、`scaleY(-0.5)`、`scaleX(0)`、`scaleY(1)`、带既有合法符号/小数/外围空白与 `-0` 的参数、四个函数位于首/中/尾且与百分比 `translate` 及既有函数混合的 2 至 8 项列表，以及同一规则重复声明
- **THEN** 单函数分别展开为既有 `Transform::Translate`/`Scale` 且未指定轴为 `Length::Px(0.0)` 或 `1.0`，平移参数精确保留 `Length::Px`/`Length::Percent`，多函数展开为保序 `Transform::List` 且每项为既有 `TransformFunction`，负零载荷归正零，重复声明只保留最后一次，显式零/百分比零与单位值保持 `Some`，编译产物无运行期字符串解析器

#### Scenario: 轴函数非法语法与缩放百分比在编译期失败

- **WHEN** `style!` 尝试编译错误大小写（如 `translatex`/`translatey`/`TRANSLATEX`/`TranslateX`/`scalex`/`SCALEY`/`ScaleY`）、函数名与 `(` 间空白、空参数、逗号参数、额外参数、尾随逗号、双逗号、`translateX`/`translateY` 的 `em`/`rem`/`pt`/`vw` 等其他单位、`scaleX`/`scaleY` 带 `px` 或百分比、`calc()`/表达式、指数、`NaN`/无穷等非有限值、嵌套或畸形括号、缺失/多余括号、无空白相邻函数、逗号分隔函数、额外 token 或第 9 项
- **THEN** 编译失败，诊断定位源码并包含 `transform` 与对应轴函数或列表分隔语境及具体原因，不生成可执行样式、降级值、部分 AST、运行期解析回退或隐式单位转换

### Requirement: 轴函数等价关系、百分比基准、列表顺序与单一原点仿射（版本 1.22）
`translateX`/`translateY` SHALL 与对应双参数 `translate` 完全等价，`scaleX`/`scaleY` SHALL 与对应双参数 `scale` 完全等价且单参数 `scale(a)` 保持 `(a, a)`，轴平移 MUST NOT 误等于另一单参数 `translate`。百分比单轴平移 MUST 按最终本地 `border_box` 宽/高解析；列表 MUST 严格保序、仅应用一次原点且后代满足 `parent ∘ own`。

#### Scenario: 百分比单轴平移与既有函数精确等价

- **WHEN** 分别解析并布局 `translateX(50%)`/`translate(50%, 0px)`、`translateY(-25%)`/`translate(0px, -25%)`、`translateY(12px)`/`translate(0px, 12px)`、`translate(b)`、`scaleX(a)`/`scale(a, 1)`、`scaleY(b)`/`scale(1, b)`、`scale(b)` 与 `scale(b, b)`，覆盖正负/零/小数/负零、不同 border/padding 与缺省/显式原点
- **THEN** 对应 `transform_list` 字段、最终 `local_to_final`、`border_polygon`/`content_polygon`、AABB 与逆变换逐项一致；`translateX(p%)`/`translateY(p%)` 分别只按最终本地 `border_box` 宽/高解析，`translateY(b)` 与 `translate(b)` 在 `b != 0` 时结果不同，`scaleY(b)` 与单参数 `scale(b)` 保持既定区别且单参数 `scale(b)` 继续等于 `scale(b, b)`

#### Scenario: 轴函数在百分比列表顺序、单一原点与祖先传播中复用通用路径

- **WHEN** 比较 `translateX(20%) scaleY(2)` 与反序、`scaleX(2) translateY(10%)` 与反序、含四函数的百分比/px 混合列表，并将节点置于平移/缩放/旋转/切变/矩阵祖先下，分别使用缺省与显式 `transform-origin`
- **THEN** 每种顺序严格等于各自 `F1 ∘ ... ∘ Fn` 且每个平移项使用同一原始最终本地 `border_box`，单个 `Translate` 保持直接平移等价结果，单个 `Scale` 与完整列表仅围绕本地原点应用一次，后代 `local_to_final` 严格等于 `parent ∘ own`，顺序不同按各自公式产生不同结果

### Requirement: 轴函数元数据、百分比身份、显式零与布局隔离（版本 1.22）
单个 `translateX`/`translateY` SHALL 保留既有 `Transform::Translate` 身份与单元素保序 `transform_list`，其中 `x`/`y` 保持 `Length::Px`/`Length::Percent`；旧 `translate` 像素字段 MUST 按该节点最终本地 `border_box` 解析百分比后投影为 `(x, 0.0)` 或 `(0.0, y)`。单个 `scaleX`/`scaleY` SHALL 保留既有 `Transform::Scale` 身份与单元素 `transform_list`，旧 `scale_x`/`scale_y` 投影为 `(a, 1.0)` 或 `(1.0, b)`；多函数列表 MUST 保序且保留平移 `Length` 身份，旧标量字段回退默认值。显式零/百分比零/单位轴函数与仅 `transform-origin` 的存在性区别、布局隔离及上下文/候选规则 MUST 保持既有约定。

#### Scenario: 元数据投影、百分比身份、显式零与单位身份保持兼容

- **WHEN** 分别布局缺省、仅 `transform-origin`、`translateX(12px)`、`translateX(50%)`、`translateY(-4.5px)`、`translateY(-25%)`、`scaleX(2)`、`scaleY(-0.5)`、`translateX(0%)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)`、程序化单元素 `Translate`/`Scale` 列表与 `translateX(10%) scaleY(2) rotate(30deg)` 多函数列表
- **THEN** 缺省与仅原点 `transform_list = None` 且不建立有效 transform；单轴平移旧像素字段按最终本地 `border_box` 解析投影且 `transform_list` 为单元素 `Some` 并保留 `Length` 身份；多函数列表保序、保留百分比身份且旧字段为既定默认值；所有显式零百分比/像素/单位值仍为 `Some` 并建立既有层叠上下文与包含块候选

#### Scenario: 百分比轴函数不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排四个轴函数，在像素与百分比之间改变平移参数或改变 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 轴函数数值归一、百分比解析、奇异降级、精确几何与双后端（版本 1.22）
轴函数参数 SHALL 沿用 signed 归一与单位/线性部分规则，百分比 MUST 按最终本地 `border_box` 以 `f64` 解析并安全钳制；仿射与几何结果有限、确定、无 panic。奇异或退化最终仿射 SHALL `inverse() = None`、`visible = false` 且无命令不可命中；非奇异结果 SHALL 复用精确几何、局部 SDF、逆序命中与 CPU/GPU 同一真值。

#### Scenario: 百分比/像素极端参数归一、显式零缩放与组合奇异一致降级

- **WHEN** 向程序化与宏路径注入非有限、负零和极端有限 `Px`/`Percent` 平移及缩放值，构造负百分比/零尺寸、`scaleX(0)`、`scaleY(0)`、`scaleX(0) rotate(30deg)`、`translateX(10%) scaleY(0)`、`scaleX(2) matrix(0, 0, 0, 0, 0, 0)`、非奇异百分比轴函数与奇异祖先组合，以及重叠可见节点，连续布局与命中两次
- **THEN** 宏与归一结果中负零归正零、非有限平移载荷归 `Percent(0.0)`/`Px(0.0)` 且保留单位、缩放非有限归 `1.0`、有限值按既有范围钳制；百分比按最终边框盒以 `f64` 解析后安全钳制；奇异节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示列表跳过其命令，命中返回下方可见节点或空，两次结果逐项一致且无 panic

#### Scenario: 非奇异百分比轴函数精确裁剪、AABB 角外命中与 CPU/GPU 一致

- **WHEN** 对含百分比/px 四函数单函数、混合列表与轴函数祖先裁剪的节点查询变形 AABB 角外点、精确凸多边形内点、裁剪边界内外点与逆仿射后本地边框边界点，并将含局部圆角/描边、精确裁剪与奇异命令的同一 `DisplayList` 交给 CPU、GPU 与无窗口交互
- **THEN** `border_polygon`/`content_polygon`/`clip_polygon` 为精确凸变换与凸交，AABB 仅保守；仅精确裁剪内且逆仿射后位于本地边框盒的点可命中，AABB 角外不误命中；圆角/描边随最终仿射变形，CPU/GPU 在既有容差内一致，不可逆命令在两端均跳过

### Requirement: 1.22 回归、夹具迁移与文档证据（版本 1.22）
实现 SHALL 覆盖百分比/像素四函数编译期、`Length` 模型、映射、等价性、最终边框盒解析、顺序/原点/祖先、元数据与显式零、数值/奇异、精确几何/命中与 CPU/GPU 回归，并保持 `1.21` 及既有基线兼容。实现前 MUST 复查 `rgui-lang/tests/ui/`：`style_transform_axis_functions_units.rs` 中 `translateX(10%)` 在 1.22 起合法，MUST 从失败断言迁移或拆分并同步 `.stderr`；同文件 `translateY(10em)`、`scaleX(2px)`、`scaleY(50%)` 及其他非法单位 MUST 继续失败，MUST NOT 虚构其他夹具迁移。实现 SHALL 完成 ECC Rust/安全审查与成熟库评估，验证后更新语言、几何、架构、蓝图与验证文档至 `1.22`，记录真实命令、夹具迁移与双后端证据，并保留全部非目标边界。

#### Scenario: 1.21 基线回归与 1.22 完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端、格式/lint、metadata、diff 与目标体积检查，并回归旧 `translate`/`scale`/`skewX`/`skewY`/`matrix`/列表/`Clip`/GPU uniform-storage 基线及新增百分比轴函数夹具
- **THEN** `1.21` 基线与像素结果不回归；新增编译期、`Length` 模型、百分比基准、映射、等价性、顺序、原点、元数据、布局隔离、数值/奇异、精确几何/命中与双后端测试全部通过，目标目录未超过 5 GB，夹具报告与仓库实际内容一致

#### Scenario: 文档准确记录 1.22 百分比轴函数边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明 `translateX`/`translateY` 的 px/% 严格语法、到既有 `Translate` `Length` 字段的映射、百分比按自身最终 `border_box` 宽/高解析、与双参数 `translate` 的等价关系、单参数 `scale(a)` 不变、缩放百分比仍非法、列表/单一原点、元数据/显式零、数值/奇异、精确几何/局部 SDF/双后端、成熟库评估、实际夹具迁移结论、真实命令结果与全部剩余非目标，且不再把平移百分比列为未实现或非法
