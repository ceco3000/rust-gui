# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform::Translate/Scale、公开模型与兼容字段（版本 1.21）
**Reason**: 1.22 将 `Transform::Translate` 与 `TransformFunction::Translate` 的坐标字段迁移为 `Length::{Px, Percent}`，并更新 `transform_list` 身份保留与单平移像素投影规则。
**Migration**: 改用下方“Transform::Translate/Scale、公开 Length 模型与兼容字段（版本 1.22）”。

### Requirement: style! 编译期 translateX/translateY/scaleX/scaleY 与 transform 列表语法（版本 1.21）
**Reason**: 1.22 允许 `translate`/`translateX`/`translateY` 接受百分比和 px/% 混合坐标，需更新语法与拒绝边界，同时继续拒绝缩放百分比。
**Migration**: 改用下方“style! 编译期百分比 translate/translateX/translateY 与 transform 列表语法（版本 1.22）”。

### Requirement: 轴函数、matrix 与旧函数列表的仿射传播和布局隔离（版本 1.21）
**Reason**: 百分比平移需按元素自身最终本地 `border_box` 解析，并在列表、原点、祖先传播与布局隔离中保持同一基准和顺序。
**Migration**: 改用下方“百分比平移、轴函数与列表的仿射传播和布局隔离（版本 1.22）”。

### Requirement: 轴函数与矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.21）
**Reason**: 1.22 百分比平移必须继续复用精确凸几何、逆仿射命中与 CPU/GPU 同一最终几何真值。
**Migration**: 改用下方“百分比平移与矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.22）”。

### Requirement: 版本 1.21 数值安全、夹具复查与文档边界（版本 1.21）
**Reason**: 1.22 增加 signed 百分比载荷归一、最终边框盒 `f64` 解析、实际 UI 夹具迁移和 `1.22` 文档证据要求。
**Migration**: 改用下方“版本 1.22 数值安全、夹具迁移与文档边界（版本 1.22）”。

## ADDED Requirements

### Requirement: Transform::Translate/Scale、公开 Length 模型与兼容字段（版本 1.22）
`rgui_lang` SHALL 复用 `Length::{Px, Percent}`，将 `Transform::Translate`/`TransformFunction::Translate` 的 `x`/`y` 改为 `Length`，`Scale` 保持 `f32`，不得新增专用变体或重复坐标类型；单轴函数 MUST 映射既有变体，未指定轴为 `Length::Px(0.0)`。`transform_list` MUST 保留单位身份与显式零，旧 `translate` 字段仅对单 `Translate` 投影最终解析像素。

#### Scenario: 百分比平移、轴函数、matrix 与旧函数公开模型及旧字段投影

- **WHEN** 分别构造并布局 `Transform::Translate` 的 `Px`/`Percent`/混合坐标、`Scale`、`Rotate`、`Skew`、`Matrix`、含四个轴函数的 `Transform::List` 与其他旧函数组合，以及程序化单元素列表
- **THEN** `Translate` 字段精确保存 `Length::Px`/`Length::Percent` 并保留既有变体；单 `translateX`/`translateY` 的 `transform_list` 为单元素 `Some`、旧 translate 字段为按该轴解析的像素 `(a, 0.0)` 或 `(0.0, b)`；单 `scaleX`/`scaleY` 旧 scale 字段为 `(a, 1.0)` 或 `(1.0, b)`；单矩阵、程序化单元素列表与多函数列表 `transform_list` 保序为 `Some`，其旧标量字段回退既有默认值；局部盒、仿射和多边形反映规范解析后的矩阵与祖先链

#### Scenario: 缺省、显式零、百分比零项与旧单位函数可区分

- **WHEN** 分别声明缺省、`translate(0px, 0px)`、`translate(0%, 0%)`、`translateX(0%)`、`translateY(0px)`、`scale(1)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、`matrix(1, 0, 0, 1, 0, 0)`、`matrix(0, 0, 0, 0, 0, 0)` 与含轴函数及百分比平移单位/零项的列表
- **THEN** 缺省 `Style.transform` 与 `transform_list` 为 `None`；其余均为 `Some` 并保留有效 transform 存在性，列表不折叠显式函数，百分比零项仍保留 `Length::Percent`，单位矩阵与零/单位轴函数按各自仿射规则计算，仅 `transform-origin` 不构成有效 transform

### Requirement: style! 编译期百分比 translate/translateX/translateY 与 transform 列表语法（版本 1.22）
`style!` SHALL 在编译期严格解析 1 至 8 个空白分隔的既有函数、`translateX`、`translateY`、`scaleX`、`scaleY` 与 `matrix`；四个轴函数 MUST 大小写精确且紧邻 `(`，恰有一个无逗号有限参数，`translateX`/`translateY` 的坐标 MUST 接受既有无单位或紧邻 `px` 的像素值以及紧邻 `%` 的百分比值，`translate` 的双参数槽位 MUST 支持独立的 `px`/`%` 混合，`scaleX`/`scaleY` 复用禁止单位的缩放十进制规则并拒绝百分比，矩阵仅接受六个有限十进制参数；非法语法 MUST 编译失败且不得生成运行期解析或降级。单函数 SHALL 展开既有变体并使用 `Length::Px`/`Length::Percent`，多函数 SHALL 展开保序 `Transform::List`，重复声明仅保留最后一次。

#### Scenario: 合法百分比平移、轴函数、单矩阵与混合列表声明展开

- **WHEN** `style!` 声明 `translate(10%, 20px)`、`translate(-25%)`、`translateX(50%)`、`translateY(-25%)`、`translateY(-4.5px)`、`scaleX(2)`、`scaleY(-0.5)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translateX(10%) scaleY(2) matrix(1, 2, 3, 4, 5, 6) translateY(-10px) rotate(+90deg)`、8 项含四函数、百分比与矩阵的列表及重复 `transform` 声明
- **THEN** 单旧函数、轴函数和单矩阵分别展开对应旧变体或 `Transform::Translate`/`Scale`/`Matrix`，翻译坐标精确保留 `Length::Px`/`Length::Percent`，多函数展开有序 `TransformList`，重复声明只保留最后一次且不追加旧列表，负零归正零、参数有限，编译产物无运行期源码解析

#### Scenario: 非法平移百分比、轴函数、矩阵、分隔、参数与超限编译期失败

- **WHEN** 尝试编译错误大小写、`translateX (10%)`/`scaleX (2)`、`translateX()`/`scaleY()`、逗号/额外/尾随/双逗号参数、`translateX(10em)`/`translateY(10vw)`、`translate(10pt, 20%)`、`scaleX(2px)`/`scaleY(50%)`、`rotate(10%)`/`skew(10%)`/`matrix` 百分比、`calc()`/表达式/指数、`NaN`/无穷、嵌套/畸形括号、无空白相邻函数、`rotate(10deg), translateX(10%)`、错误列表分隔、额外 token 或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与对应轴函数或列表分隔语境及具体原因，不生成运行期解析或降级样式

### Requirement: 百分比平移、轴函数与列表的仿射传播和布局隔离（版本 1.22）
轴函数 SHALL 与对应 `translate`/`scale` 形式完全等价且单参数 `scale(a)` 保持 `(a, a)`。每个 `Translate` 项 MUST 在最终本地 `border_box` 确定后按原始列表位置以同一盒子解析，列表严格按 `F1 ∘ ... ∘ Fn` 组合并仅应用一次原点，后代仿射满足 `parent ∘ own`；MUST NOT 改写正常流、flex、定位、滚动或包含块输入。

#### Scenario: 百分比平移与轴函数/matrix 顺序、原点、祖先链精确传播

- **WHEN** 比较 `translate(10%, 20px) scaleY(2)` 与反序、`translateX(50%) translateY(-10%)` 与反序、`matrix(1, 2, 3, 4, 5, 6) translateY(-10%)` 与反序、`translateX(25%)` 与 `translate(25%, 0px)`，并将混合列表置于百分比平移/旋转/缩放祖先下且使用缺省或显式原点
- **THEN** 各顺序严格等于其 `F1 ∘ F2` 结果，每个平移项使用同一原始最终本地 `border_box` 解析，自身先按列表顺序再围绕原点应用一次，后代 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射，布局输入逐项不变

#### Scenario: 百分比平移存在性、固定边界与布局隔离保持

- **WHEN** 在固定路径上切换仅原点、`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)`、`translate(0%, 10px)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、单位矩阵、零矩阵、单旧函数与含百分比平移/矩阵混合列表祖先，并同时包含 flex、滚动、粘性、相对/绝对定位
- **THEN** 仅原点不构成有效 transform；显式零百分比、混合零项、单位/零轴函数与矩阵均建立候选并按未缩放 `content_box` 与最终仿射参与固定边界，无候选时才重置祖先滚动、位移、仿射与裁剪；正常流、尺寸、子节点顺序、滚动/粘性/定位结果、包含块尺寸与 `source_path` 逐项不变

### Requirement: 百分比平移与矩阵精确裁剪、局部显示、逆仿射命中与双后端（版本 1.22）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随百分比平移/轴函数/矩阵/列表最终仿射映射。`visible` SHALL 依据精确边框与裁剪正面积交集、正本地宽高及有效非奇异最终仿射判定，不得使用变形 AABB。显示命令 SHALL 保持局部几何与单一最终 `Affine2D`，圆角/描边通过既有逆仿射局部 SDF 随百分比平移等变换变形；命中 SHALL 按 `stacking_order` 逆序先查精确裁剪再逆仿射到本地边框盒。百分比平移本身不改变线性部分；`scaleX(0)`/`scaleY(0)`、单轴/非均匀缩放、矩阵、列表或祖先组合后行列式为零、近奇异、溢出或不可逆时，节点不可见、无显示命令、不可命中；CPU/GPU 与无窗口交互共享同一最终真值且不新增后端字段、分支或 shader 布局。

#### Scenario: 百分比平移显示与 AABB 角外误命中回归

- **WHEN** 对含独立 px/% 混合 `translate`、百分比 `translateX`/`translateY`、反射/切变/非均匀缩放的矩阵与含百分比平移混合列表生成显示列表，并查询变形 AABB 角外点、精确多边形内点、裁剪边界外点与奇异点
- **THEN** 命令映射精确等于 `border_polygon` 而非 `border_box`；仅精确裁剪内且反仿射后位于本地边框内的点可命中，AABB 角外不误命中，百分比平移与等价像素解析结果一致，奇异组合无命令且不可命中

#### Scenario: 局部圆角描边与 CPU/GPU 双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含单百分比平移、单轴百分比平移、混合 px/% 列表、单矩阵、含百分比平移/矩阵列表、矩阵/百分比平移祖先裁剪、局部圆角/描边与奇异命令的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面与逆仿射 SDF；两端在既有容差内一致，不可逆命令跳过，旧单函数、双轴函数、`1.21` 像素平移与无变换基线不回归

### Requirement: 版本 1.22 数值安全、夹具迁移与文档边界（版本 1.22）
构造 MUST 拒绝空与超 8 项并执行 signed 归一且保留平移单位；百分比 MUST 在最终本地 `border_box` 确定后以 `f64` 解析并安全钳制，几何结果有限、确定、无 panic。实现 MUST 迁移确认变为合法的 UI 夹具、保持其他非法夹具失败、兼容 `Clip`/GPU 并更新 `1.22` 文档。

#### Scenario: 非有限、负百分比、极端值、容量边界、重复布局与夹具复查

- **WHEN** 用空/9 项构造列表、注入非有限/极端/负零 `Px`/`Percent` 与缩放值、构造负百分比、零尺寸、混合列表、奇异矩阵/近奇异/溢出及组合奇异并连续布局两次，同时复查 `rgui-lang/tests/ui/` 与迁移后的实际夹具
- **THEN** 非法容量在构造边界返回错误；合法列表与解析的行列式结果、公开矩阵/元数据/`Length` 身份/多边形/AABB/裁剪与命中有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均跳过，夹具事实与仓库内容一致

#### Scenario: 1.22 文档与实际证据一致

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明百分比 `translate`/`translateX`/`translateY` 单参数与混合坐标语法、公开 `Length` 字段迁移、自身最终本地 `border_box` 基准、signed 归一与 `f64` 解析、列表顺序/单一原点、`transform_list` 与旧像素字段投影、显式零、布局隔离、局部 SDF、GPU 兼容、实际夹具迁移、成熟库评估及全部剩余非目标，测试与命令结果来自实际执行
