# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform::Skew/Matrix/List、公开模型与兼容字段（版本 1.20）
**Reason**: 1.21 的四个轴函数复用既有 `Translate`/`Scale`，需锁定 `translateX`/`translateY` 映射为 `Translate`、`scaleX`/`scaleY` 映射为 `Scale` 以及无新变体、旧字段投影和显式零存在性。
**Migration**: 改用下方“Transform::Translate/Scale、公开模型与兼容字段（版本 1.21）”。

### Requirement: style! 编译期 skewX/skewY、matrix 与 transform 列表语法（版本 1.20）
**Reason**: 编译期 transform 函数集合新增 `translateX`/`translateY`/`scaleX`/`scaleY` 单轴语法糖，并须与 `translate`、`scale`、矩阵和列表规则共同保持严格边界。
**Migration**: 改用下方“style! 编译期 translateX/translateY/scaleX/scaleY 与 transform 列表语法（版本 1.21）”。

### Requirement: 单轴切变、matrix 与旧函数列表的仿射传播和布局隔离（版本 1.20）
**Reason**: 新轴函数作为既有平移/缩放普通项参与列表顺序、单一原点和祖先传播，同时继续隔离流布局与包含块求解。
**Migration**: 改用下方“轴函数、matrix 与旧函数列表的仿射传播和布局隔离（版本 1.21）”。

### Requirement: 单轴切变、矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.20）
**Reason**: 含新轴函数的平移、缩放、精确凸几何、局部 SDF、逆仿射命中、奇异降级与 CPU/GPU 显示契约需纳入同一回归。
**Migration**: 改用下方“轴函数与矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.21）”。

### Requirement: 版本 1.20 数值安全、兼容迁移与文档边界（版本 1.20）
**Reason**: 1.21 增加轴函数归一、等价性、夹具复查与文档证据，并保持零新增公开模型和后端字段。
**Migration**: 改用下方“版本 1.21 数值安全、夹具复查与文档边界（版本 1.21）”。

## ADDED Requirements

### Requirement: Transform::Translate/Scale、公开模型与兼容字段（版本 1.21）
`rgui_lang` SHALL 保留既有 `Transform`、`TransformFunction`、`TransformList` 与 `Scale` 公开模型，不得为四个轴函数新增变体或字段。`translateX(a)`/`translateY(b)` MUST 映射为既有 `Transform::Translate` 的对应单轴字段，`scaleX(a)`/`scaleY(b)` MUST 映射为既有 `Transform::Scale` 的对应单轴字段；`Style.transform` 保持 `Option` 与最后声明覆盖。`LayoutNode.transform_list` 记录自身列表，单 `Translate`/`Scale` 保留对应旧字段投影，多函数列表及单矩阵旧标量字段回退默认值。

#### Scenario: 轴函数、matrix、混合列表与旧函数公开模型及旧字段投影

- **WHEN** 分别构造并布局 `Transform::Translate`、`Scale`、`Rotate`、`Skew`、`Matrix`、含四个轴函数的 `Transform::List` 与其他旧函数组合
- **THEN** 单旧函数保留既有变体与对应字段投影；单 `translateX`/`translateY` 的 `transform_list` 为单元素 `Some`、旧 translate 字段为 `(a, 0.0)` 或 `(0.0, b)`；单 `scaleX`/`scaleY` 的旧 scale 字段为 `(a, 1.0)` 或 `(1.0, b)`；单矩阵与多函数列表 `transform_list` 保序为 `Some`，其旧标量字段回退既有默认值；局部盒、仿射和多边形反映规范矩阵与祖先链

#### Scenario: 缺省、显式零轴函数、单位矩阵与旧单位函数可区分

- **WHEN** 分别声明缺省、`translate(0px, 0px)`、`translateX(0px)`、`translateY(0px)`、`scale(1)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、`matrix(1, 0, 0, 1, 0, 0)`、`matrix(0, 0, 0, 0, 0, 0)` 与含轴函数单位/零项的列表
- **THEN** 缺省 `Style.transform` 与 `transform_list` 为 `None`；其余均为 `Some` 并保留有效 transform 存在性，列表不折叠显式函数，单位矩阵与零/单位轴函数按各自仿射规则计算，仅 `transform-origin` 不构成有效 transform

### Requirement: style! 编译期 translateX/translateY/scaleX/scaleY 与 transform 列表语法（版本 1.21）
`style!` SHALL 在编译期严格解析 1 至 8 个空白分隔的既有函数、`translateX`、`translateY`、`scaleX`、`scaleY` 与 `matrix`；四个轴函数 MUST 大小写精确且紧邻 `(`，恰有一个无逗号有限参数，`translateX`/`translateY` 复用可选 `px` 的平移坐标规则，`scaleX`/`scaleY` 复用禁止单位的缩放十进制规则，矩阵仅接受六个有限十进制参数；非法语法 MUST 编译失败且不得生成运行期解析或降级。单函数 SHALL 展开既有变体，多函数 SHALL 展开保序 `Transform::List`，重复声明仅保留最后一次。

#### Scenario: 合法轴函数、单矩阵与混合列表声明展开

- **WHEN** `style!` 声明 `translateX(12px)`、`translateY(-4.5px)`、`scaleX(2)`、`scaleY(-0.5)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translateX(10px) scaleY(2) matrix(1, 2, 3, 4, 5, 6) translateY(-10px) rotate(+90deg)`、8 项含四函数与矩阵的列表及重复 `transform` 声明
- **THEN** 单旧函数、轴函数和单矩阵分别展开对应旧变体或 `Transform::Translate`/`Scale`/`Matrix`，多函数展开有序 `TransformList`，重复声明只保留最后一次且不追加旧列表，负零归正零、参数有限，编译产物无运行期源码解析

#### Scenario: 非法轴函数、矩阵、分隔、参数与超限编译期失败

- **WHEN** 尝试编译错误大小写、`translateX (10px)`/`scaleX (2)`、`translateX()`/`scaleY()`、逗号/额外/尾随/双逗号参数、`translateX(10%)`/`translateY(10em)`、`scaleX(2px)`/`scaleY(50%)`、`calc()`/表达式/指数、`NaN`/无穷、嵌套/畸形括号、无空白相邻函数、`rotate(10deg), translateX(10px)`、错误列表分隔、额外 token 或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与对应轴函数或列表分隔语境及具体原因，不生成运行期解析或降级样式

### Requirement: 轴函数、matrix 与旧函数列表的仿射传播和布局隔离（版本 1.21）
`translateX(a)` SHALL 等价于 `translate(a)`/`translate(a, 0)`，`translateY(b)` SHALL 等价于 `translate(0, b)` 且不等于单参数 `translate(b)`；`scaleX(a)` SHALL 等价于 `scale(a, 1)`，`scaleY(b)` SHALL 等价于 `scale(1, b)` 且不等于单参数 `scale(b)`，单参数 `scale(a)` MUST 保持 `(a, a)`。四个轴函数作为列表普通项严格按 `F1 ∘ ... ∘ Fn` 组合，最右函数先作用；单个 `Translate` 沿用直接平移等价路径，单个 `Scale` 与完整列表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`；后代仿射满足 `parent ∘ own`。这些变化 MUST NOT 写回正常流、定位、滚动、粘性或未缩放包含块输入，存在性仍依 `Style.transform.is_some()` 判定。

#### Scenario: 轴函数与矩阵顺序、原点、祖先链精确传播

- **WHEN** 比较 `translateX(20px) scaleY(2)` 与反序、`scaleX(2) translateY(10px)` 与反序、`matrix(1, 2, 3, 4, 5, 6) translateY(-10px)` 与反序，并将含轴函数/矩阵列表置于旋转/缩放祖先下且使用缺省或显式原点
- **THEN** 各顺序严格等于其 `F1 ∘ F2` 结果，自身先按列表顺序再围绕原点应用一次，后代 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射，布局输入逐项不变

#### Scenario: 轴函数存在性、固定边界保持

- **WHEN** 在固定路径上切换仅原点、`translateX(0px)`、`translateY(0px)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、单位矩阵、零矩阵、单旧函数与含轴函数/矩阵混合列表祖先
- **THEN** 仅原点不构成有效 transform；显式零/单位轴函数、单位/零/混合矩阵均建立候选并按未缩放 `content_box` 与最终仿射参与固定边界，无候选时才重置祖先滚动、位移、仿射与裁剪

### Requirement: 轴函数与矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.21）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随轴函数/矩阵/列表最终仿射映射。`visible` SHALL 依据精确边框与裁剪正面积交集、正本地宽高及有效非奇异最终仿射判定，不得使用变形 AABB。显示命令 SHALL 保持局部几何与单一最终 `Affine2D`，圆角/描边通过既有逆仿射局部 SDF 随轴函数/矩阵变形；命中 SHALL 按 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒。`translateX`/`translateY` 不改变线性部分；`scaleX(0)`/`scaleY(0)`、单轴/非均匀缩放、矩阵、列表或祖先组合后行列式为零、近奇异、溢出或不可逆时，节点不可见、无显示命令、不可命中；CPU/GPU 与无窗口交互共享同一最终真值且不新增后端字段、分支或 shader 布局。

#### Scenario: 轴函数/矩阵显示与 AABB 角外误命中回归

- **WHEN** 对含 `translateX`/`translateY`/`scaleX`/`scaleY`、反射/切变/非均匀缩放的矩阵与含轴函数混合列表生成显示列表，并查询变形 AABB 角外点、精确多边形内点、裁剪边界外点与 `scaleX(0)`/`scaleY(0)` 奇异点
- **THEN** 命令映射精确等于 `border_polygon` 而非 `border_box`；仅精确裁剪内且反仿射后位于本地边框内的点可命中，AABB 角外不误命中，轴函数与等价 `translate`/`scale` 结果一致，奇异组合无命令且不可命中

#### Scenario: 局部圆角描边与双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含四轴函数单函数、单矩阵、含轴函数/矩阵列表、矩阵/轴函数祖先裁剪、局部圆角/描边与奇异命令的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面与逆仿射 SDF；两端在既有容差内一致，不可逆命令跳过，旧单函数、双轴函数与无变换基线不回归

### Requirement: 版本 1.21 数值安全、夹具复查与文档边界（版本 1.21）
列表构造 SHALL 拒绝空与超 8 项并按既有规则安全归一轴函数、矩阵与旧函数：平移非有限归 `0.0`、有限值钳制到 `f32::MAX / 4.0`、负零归正零；缩放非有限归 `1.0`、有限值钳制到 `±1_000_000.0`、负零归正零。仿射与几何 MUST 使用 `f64` 中间精度，结果有限、确定、无 panic。实现 MUST 复查旧 UI 夹具并仅在确认存在将四个新合法函数断言为非法的夹具时迁移，不得虚构迁移；保持 `Clip` 与 GPU 布局兼容，完成成熟库评估并更新文档至 `1.21`，同时明确列出剩余非目标。

#### Scenario: 轴函数非有限、奇异、容量边界、重复布局与夹具复查

- **WHEN** 用空/9 项构造列表、注入非有限/极端/负零平移与缩放值、构造 `scaleX(0)`/`scaleY(0)`/奇异矩阵/近奇异/溢出及组合奇异并连续布局两次，同时复查 `rgui-lang/tests/ui/` 与迁移后的实际夹具
- **THEN** 非法容量在构造边界返回错误；合法列表的行列式结果、公开矩阵/元数据/多边形/AABB/裁剪与命中有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均跳过，夹具事实与仓库内容一致

#### Scenario: 1.21 文档与实际证据一致

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明四轴函数单参数语法、到既有 `Translate`/`Scale` 的映射、等价关系、单参数 `scale(a)` 不变、公开模型、列表顺序/单一原点、`transform_list` 与旧字段投影、布局隔离、局部 SDF、GPU 兼容、夹具复查结论及全部剩余非目标，测试与命令结果来自实际执行
