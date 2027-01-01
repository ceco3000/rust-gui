# layout-transform-list-foundation Specification

## REMOVED Requirements

### Requirement: 受限二维含 translateX/translateY/scaleX/scaleY/矩阵 transform 列表公开模型与容量不变量（版本 1.21）
**Reason**: 1.22 将列表中 `Translate` 项坐标迁移为 `Length::{Px, Percent}`，需更新公开模型、归一与容量不变量且保留单位身份。
**Migration**: 改用下方“受限二维含百分比平移/轴函数/矩阵 transform 列表公开模型与容量不变量（版本 1.22）”。

### Requirement: 受限编译期含轴函数/matrix transform 列表语法与诊断（版本 1.21）
**Reason**: 1.22 允许 `translate`/`translateX`/`translateY` 的 px/% 混合坐标并更新拒绝矩阵，同时继续拒绝其他函数百分比。
**Migration**: 改用下方“受限编译期含百分比平移/轴函数/matrix transform 列表语法与诊断（版本 1.22）”。

### Requirement: 轴函数/矩阵列表组合顺序与单一原点仿射（版本 1.21）
**Reason**: 百分比平移列表项需使用同一元素本地最终 `border_box` 解析，并保持顺序、单一原点与祖先组合不变量。
**Migration**: 改用下方“百分比平移/轴函数/矩阵列表组合顺序与单一原点仿射（版本 1.22）”。

### Requirement: transform_list 轴函数/矩阵元数据、存在性与布局隔离（版本 1.21）
**Reason**: 1.22 需明确 `transform_list` 保留百分比身份、单 `Transform::Translate` 旧字段经最终边框盒解析投影，以及显式零百分比身份。
**Migration**: 改用下方“transform_list 百分比平移/轴函数/矩阵元数据、存在性与布局隔离（版本 1.22）”。

### Requirement: 含轴函数/矩阵精确几何、奇异列表与显示命中不变量（版本 1.21）
**Reason**: 含百分比平移的列表必须继续共享精确凸几何、逆仿射命中与 CPU/GPU 同一最终真值。
**Migration**: 改用下方“含百分比平移/轴函数/矩阵精确几何、奇异列表与显示命中不变量（版本 1.22）”。

### Requirement: 1.21 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.21）
**Reason**: 1.22 增加 `Length` signed 归一、最终边框盒 `f64` 解析、实际 UI 夹具迁移与 `1.22` 文档证据。
**Migration**: 改用下方“1.22 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.22）”。

## ADDED Requirements

### Requirement: 受限二维含百分比平移/轴函数/矩阵 transform 列表公开模型与容量不变量（版本 1.22）
`rgui_lang` SHALL 公开固定 8 项容量的 `TransformList` 与既有 `TransformFunction`/`Transform`/`Length` 模型，不得新增百分比专用变体或字段；`TransformFunction::Translate` MUST 使用 `Length`，`Scale` 保持 `f32`。`TransformList::new` MUST 拒绝空与超限、保序并执行 signed 归一，保留单位身份及显式零/单位矩阵，`Style.transform` 保持 `Option` 与最后声明覆盖。

#### Scenario: 安全构造含百分比平移与矩阵的 1、2、8 项列表并保序归一

- **WHEN** 使用 `TransformList::new` 分别传入 1、2、8 个含 `Translate`（`Px`、`Percent`、混合坐标及四个轴函数展开值）、`Scale`、`Matrix`、`Rotate`、`Skew` 的混合项，并注入 `NaN`、无穷、负零、负百分比、极端有限值与显式零/单位函数
- **THEN** 构造成功，长度为对应项数，`as_slice` 逐项等于按输入顺序规范化的函数；平移项保留 `Length::Px`/`Percent`，非有限载荷归 `0.0`、有限钳制、负零归正零且单位不折叠为像素；缩放非有限归 `1.0`/有限钳制/负零归正零，矩阵按既定规则归一，显式零百分比/轴函数、单位/零矩阵仍作为显式函数存在，`Copy` 与 `PartialEq` 结果稳定

#### Scenario: 拒绝空列表与第 9 项并保持单函数及百分比模型兼容

- **WHEN** 传入空切片或 9 个含百分比平移、四个轴函数与矩阵的列表构造 `TransformList`，并分别构造 `Transform::Translate` 的 `Px`/`Percent`/混合坐标、`Transform::Scale`、旧单函数、`Transform::Matrix` 与程序化单元素 `TransformList`
- **THEN** 空切片返回 `Empty`、9 项返回 `TooMany`；既有变体、字段名、派生与单函数宏展开保持兼容，平移字段类型为 `Length`，程序化单元素含百分比平移/轴函数/矩阵列表仍合法且保留原身份

### Requirement: 受限编译期含百分比平移/轴函数/matrix transform 列表语法与诊断（版本 1.22）
`style!` SHALL 在编译期严格解析 1 至 8 个 ASCII 空白分隔的既有函数、`translateX(a)`、`translateY(b)`、`scaleX(a)`、`scaleY(b)`、`matrix(a, b, c, d, tx, ty)`；四个轴函数 MUST 大小写精确、紧邻 `(` 且仅含一个无逗号有限参数，`translateX`/`translateY` MUST 接受既有无单位/紧邻 `px` 的像素值及紧邻 `%` 的百分比值，`translate` 的双坐标 MUST 支持 px/% 混合，`scaleX`/`scaleY` 复用禁止单位的缩放十进制规则并拒绝百分比，矩阵 MUST 严格小写且仅含六个有限十进制参数；其他函数百分比与其他单位 MUST 继续拒绝。任何非法语法 MUST 编译失败并给出含 `transform` 与出错函数或分隔语境的诊断；不得生成运行期解析与降级样式。

#### Scenario: 合法百分比平移、轴函数、矩阵与混合列表在编译期展开

- **WHEN** `style!` 分别声明 `translate(10%, 20px)`、`translate(-25%)`、`translateX(50%)`、`translateY(-25%)`、`scaleX(2)`、`scaleY(-0.5)`、`matrix(1, 0, 0, 1, 10, -4.5)`、百分比/px 平移与四函数位于首/中/尾且与 `translate`/`scale`/`rotate`/`skewX`/`skewY`/矩阵混合的 2 至 8 项列表、显式零/百分比零/单位轴函数与重复声明
- **THEN** 单函数展开为对应既有变体并使用 `Length::Px`/`Length::Percent`，多函数展开为有序 `Transform::List` 且各项为既有 `TransformFunction`，轴函数与单参数 `translate` 未指定轴为 `Length::Px(0.0)`/`1.0`，参数规范化符合规则，重复声明只保留最后一次，显式零/单位值仍为 `Some`，编译产物不含运行期字符串解析器

#### Scenario: 非法百分比/单位/矩阵列表分隔、层级、单位与数量在编译期失败

- **WHEN** 编译 `rotate(10deg), translateX(10px)`、`translateX(10px)scaleY(2)`、`translateY(10px) scaleX(2),`、`translateX(10px, 20px)`、`scaleY(2,)`、`translateX(10em)`、`translateY(10vw)`、`translate(10pt, 20%)`、`scale(50%)`、`scaleX(2px)`、`scaleY(50%)`、`rotate(10%)`、`skew(10%)`、`matrix` 百分比、`translatex(10px)`、`SCALEY(2)`、`scaleX (2)`、`calc()`/表达式/指数/非有限值、畸形括号、`matrix3d(...)`、额外 token 或 9 个含平移/轴函数/矩阵的列表
- **THEN** 编译失败，诊断包含 `transform` 与对应平移/轴函数/矩阵或列表分隔原因，不生成可执行规则、部分 AST 或运行期回退

### Requirement: 百分比平移/轴函数/矩阵列表组合顺序与单一原点仿射（版本 1.22）
含百分比/像素平移、轴函数、矩阵或旧函数的列表 SHALL 严格保序组合，不得重排、折叠或去重；每个 `Translate` 项 MUST 按原始位置使用元素自身最终本地 `border_box` 解析百分比，不得使用 `content_box`、祖先或中间盒。轴函数 SHALL 与对应 `translate`/`scale` 等价，`transform-origin` 仅应用一次，后代仿射满足 `parent ∘ own`。

#### Scenario: 百分比平移与 translate/rotate/scale/matrix 顺序相关组合

- **WHEN** 比较 `translate(10%, 20px) translateX(5%) scaleY(2) rotate(30deg)` 与反序、`scaleX(2) translateY(10%) matrix(1, 0, 0, 1, 5, 0)` 与反序，使用缺省与显式原点并置于百分比平移/旋转/矩阵祖先下
- **THEN** 每种顺序严格等于其 `F1 ∘ F2 ∘ F3` 结果且最右项先作用，每个平移项按原始位置以同一最终本地 `border_box` 解析，整表仅围绕本地原点应用一次，子节点 `local_to_final = parent ∘ own`，顺序不同得到符合各自公式的不同结果

#### Scenario: 显式零/百分比零/单位轴函数列表不折叠且保持单函数兼容

- **WHEN** 声明 `translateX(0%)`、`translateY(0px)`、`translate(0%, 0px)`、`scaleX(1)`、`scaleY(1)`、`scaleX(0)`、`scaleY(0)`、`translateX(0%) scaleY(1)`、`scaleX(1) translateY(0%)` 与程序化单元素列表
- **THEN** 单函数仍展开既有单函数变体，多函数保留原顺序与所有显式项，零项保留 `Length::Percent`/`Length::Px` 身份，单位项不折叠，零轴缩放保持奇异身份

### Requirement: transform_list 百分比平移/轴函数/矩阵元数据、存在性与布局隔离（版本 1.22）
缺省与仅 `transform-origin` 节点的 `transform_list` SHALL 为 `None` 且不建立有效 transform；单 `translateX`/`translateY` 与单 `Transform::Translate` SHALL 为保序单元素 `Some`，其中 `Length::Px`/`Length::Percent` 身份保留且旧 translate 像素字段 MUST 按最终本地 `border_box` 解析后投影；单 `scaleX`/`scaleY` SHALL 为保序单元素 `Some` 且旧 scale 字段按对应轴投影；单旧函数保持既有投影，单矩阵与任意 `Transform::List` 保留原顺序和百分比身份且旧标量字段回退默认值；显式零/百分比零/单位轴函数仍为 `Some` 并建立原子层叠上下文与包含块候选。列表、单位、参数与原点变化 MUST NOT 改变正常流、尺寸、定位、滚动、粘性、包含块求解或 `source_path`。

#### Scenario: 百分比/轴函数/多函数列表元数据、显式零身份

- **WHEN** 布局缺省、仅原点、单 `translateX`/`translateY`、单 `Transform::Translate` 的 Px/Percent/混合值、显式零百分比/单位轴函数、单矩阵、程序化单元素列表、含百分比平移混合多函数列表节点
- **THEN** 缺省与仅原点节点 `transform_list = None`；单 `Transform::Translate` 与单轴函数为单元素 `Some`，`transform_list` 保留 `Length` 身份且旧像素字段按最终边框盒解析投影；矩阵与多函数列表保序、保留百分比且旧字段为默认值；显式零/单位仍为 `Some` 并建立有效 transform 身份

#### Scenario: 含百分比平移列表不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排百分比/pixel 平移/轴函数/矩阵/旧函数，改变平移单位、百分比值或矩阵分量与 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 含百分比平移/轴函数/矩阵精确几何、奇异列表与显示命中不变量（版本 1.22）
非奇异含百分比/像素平移、四个轴函数、双轴函数、矩阵或旧函数列表 SHALL 输出有限精确 `local_to_final`、由本地盒映射的 `border_polygon`/`content_polygon`、视口与有效祖先裁剪精确凸交的 `clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随完整列表最终仿射变换。`scaleX(0)`/`scaleY(0)` 与矩阵/缩放/切变项组合、列表组合或祖先传播后行列式为零、落入相对奇异阈值、溢出、非有限或退化时，公开几何 SHALL 有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中。`hit_test` SHALL 按 `stacking_order` 逆序执行精确裁剪→逆仿射→本地边框盒；显示、CPU/GPU 与无窗口交互 MUST 消费同一最终真值，不得重解析样式或仿射链，不新增后端特定百分比平移/轴函数/矩阵/列表分支或 GPU uniform/storage 字段。

#### Scenario: 非奇异百分比平移列表精确裁剪与命中

- **WHEN** 节点声明 `translate(10%, -5px) scaleY(2) rotate(30deg) translateX(5%) scaleX(0.5)` 混合列表或位于百分比平移/轴函数/矩阵/旋转/非均匀缩放裁剪祖先下，查询变形 AABB 角外区域、裁剪边界内外点与逆仿射后本地边框盒边界点
- **THEN** 每个百分比平移项按同一最终本地 `border_box` 解析，仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中；百分比平移与其等价像素解析结果一致，CPU/GPU 在既有容差内渲染一致的圆角/描边与精确裁剪边缘

#### Scenario: 含百分比平移列表奇异或组合后奇异一致降级

- **WHEN** 列表含 `scaleX(0)`、`scaleY(0)`、`scaleX(0) rotate(30deg)`、零矩阵、零行列式矩阵、`translateY(10%) scaleX(0)`、极值/非有限百分比解析、或非奇异百分比平移列表与祖先组合后落入相对奇异阈值，并有重叠可见节点
- **THEN** 该节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示无其命令且命中返回下方可见节点或空，重复布局/命中结果逐项一致且无 panic

### Requirement: 1.22 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.22）
列表构造与几何 SHALL 拒绝非法容量、安全归一 `Length` 并保留单位，百分比 MUST 在最终本地 `border_box` 确定后以 `f64` 解析且结果有限、确定、无 panic。实现 MUST 完成成熟库评估、ECC 审查与真实回归，迁移确认变为合法的 UI 夹具并保持其余拒绝矩阵失败，更新 `1.22` 文档且明确其余非目标。

#### Scenario: 1.21 基线与百分比平移列表完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata、diff 与目标体积检查，并回归旧无变换/四函数/双轴 skew/轴切变/matrix/1.21 列表夹具和新增百分比平移列表夹具
- **THEN** 1.21 基线不回归，新增百分比/混合单位列表编译期、`Length` 模型、归一、最终边框盒解析、顺序、原点、元数据、布局隔离、奇异、显示与双后端测试全部通过，夹具事实与仓库一致，文档准确记录 1.22 公开模型、语法、成熟库评估、剩余非目标与真实命令结果

#### Scenario: 文档准确记录 1.22 百分比平移列表边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档准确说明百分比/像素 `translate`、`translateX`/`translateY` 可作为 1 至 8 项空白分隔列表任意位置的普通项、展开为使用 `Length` 的既有 `TransformFunction::Translate`、自身最终 `border_box` 百分比基准、顺序与单次原点、`LayoutNode.transform_list` 与旧字段投影、显式零、数值/奇异不变量、局部 SDF、CPU/GPU 兼容、实际夹具迁移结论、真实验证命令结果与剩余非目标，且不再把平移百分比列为未实现
