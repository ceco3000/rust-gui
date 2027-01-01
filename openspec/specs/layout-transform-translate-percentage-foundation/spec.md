# layout-transform-translate-percentage-foundation Specification

## Purpose
为受限静态二维 `transform` 提供编译期百分比 `translate` 平移能力：按元素最终本地 `border_box` 解析百分比，保持列表顺序、单一原点、祖先传播、数值安全、精确几何、命中测试与 CPU/GPU 契约，且不引入运行期解析器、新依赖或 `unsafe`。

## Requirements

### Requirement: 受限编译期百分比 translate 语法与 Length 展开（版本 1.22）
`style!` SHALL 编译期解析 `translate(a[, b])`、`translateX(a)`、`translateY(a)`，坐标 MUST 支持既有像素及 `%` 并可按轴混合，保留 `Length::Px`/`Length::Percent`；未指定轴 MUST 为 `Length::Px(0.0)`。函数 MUST 可作为单函数或 1 至 8 项列表项，重复声明整体替换，且 MUST NOT 生成运行期解析器。

#### Scenario: 合法百分比、混合坐标、单轴函数与列表在编译期展开

- **WHEN** `style!` 声明 `translate(10%, 20%)`、`translate(-12.5%, +4px)`、`translate(25%)`、`translate(0%, 10px)`、`translateX(50%)`、`translateY(-25%)`、带有既有合法外围空白或负零的百分比，以及含上述项与 `translate`/`scale`/`rotate`/`skewX`/`skewY`/`matrix` 的 1、2、8 项列表
- **THEN** 单函数展开为既有 `Transform::Translate`、`translateX`/`translateY` 展开为 `Transform::Translate` 且未指定轴为 `Length::Px(0.0)`，列表展开为保序 `Transform::List` 且各项为带精确 `Length::Px`/`Length::Percent` 的 `TransformFunction::Translate`，负零与载荷归一符合 signed 规则，显式零保持 `Some`，编译产物无运行期字符串解析器

#### Scenario: 百分比与非法单位完整拒绝矩阵在编译期失败

- **WHEN** `style!` 尝试编译 `scale(50%)`、`scaleX(50%)`、`scaleY(50%)`、`rotate(10%)`、`skew(10%)`、`skewX(10%)`、`skewY(10%)`、`matrix(0, 1%, 0, 1, 0, 0)`，以及平移中的 `calc(10%)`、`translateX(10em)`、`translateY(10rem)`、`translate(10pt, 0)`、`translateX(1e1%)`、`translateY(NaN%)`、`translate(10%,)`、`translate(10%, 20%, 30%)`、`translateX(10%, 20%)`、`translateX()`、`TranslateX(10%)`、`translateX (10%)`、`translate(10 % , 20%)`、`translate(10vw)`、畸形/嵌套括号、无空白相邻函数、逗号分隔函数或第 9 项
- **THEN** 编译失败，诊断定位源码并包含 `transform` 与对应函数或列表语境及具体原因，不生成降级样式、部分 AST、隐式单位转换或运行期解析回退

### Requirement: 公开 Length 平移模型、signed 归一与源码迁移（版本 1.22）
`rgui_lang` SHALL 复用既有 `Length::{Px(f32), Percent(f32)}`，使 `Transform::Translate { x, y }` 与 `TransformFunction::Translate { x, y }` 的 `x`/`y` 类型均为 `Length`，MUST NOT 新增 `TranslatePercent` 等平移专用变体、列表变体或重复坐标类型。`TransformList::new` 与程序化入口 SHALL 对 `Px` 与 `Percent` 载荷执行同一 signed 归一：非有限值归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`，并 MUST 保持 `Px`/`Percent` 身份与显式函数存在性；列表构造阶段 MUST NOT 将百分比折算为像素。

#### Scenario: 程序化构造精确保留单位身份并安全归一

- **WHEN** 分别构造单 `Transform::Translate`、单元素与 1 至 8 项 `Transform::List`，传入 `Px`、`Percent`、混合坐标、`Px(-0.0)`、`Percent(-0.0)`、`NaN`、正负无穷、负百分比与正负极端有限载荷，并检查 `Debug`/`Clone`/`Copy`/`PartialEq` 行为
- **THEN** 所有构造成功且派生可用，`Px` 项仍为 `Px`、`Percent` 项仍为 `Percent`，非有限载荷归 `0.0`、极值钳制到既有平移范围、负零归正零，`Percent(0.0)`/`Px(0.0)` 与显式列表项不被折叠，9 项返回 `TooMany`、空切片返回 `Empty`

#### Scenario: 公开字段类型迁移由编译器穷尽检查且无新公开变体

- **WHEN** 检查 `rgui-lang/src/style.rs`、宏展开、仓内全部 `Transform::Translate`/`TransformFunction::Translate`/`TransformSpec::Translate` 构造与模式匹配、测试及文档示例，并核对公开枚举与依赖图
- **THEN** 全部平移坐标使用 `Length::Px`/`Length::Percent`，仓内不存在遗留的像素 `f32` 字段构造或模式匹配，`Transform`/`TransformFunction` 不新增百分比专用变体，1.22 能力不新增第三方依赖

### Requirement: 最终本地 border_box 延迟解析与 f64 数值安全（版本 1.22）
百分比平移 SHALL 在正常布局完成且元素最终本地 `border_box` 与 `transform_origin` 已知后、应用自身最终仿射前解析。x 轴 MUST 使用该元素自身最终本地 `border_box.width`、y 轴 MUST 使用 `border_box.height`；基准 MUST 包含元素自身 border 与 padding，MUST NOT 使用 `content_box`、祖先尺寸、包含块、滚动偏移、其他 transform 函数后的中间盒或自身原点。`Percent(p)` MUST 以 `f64` 计算 `f64::from(base) * f64::from(p) / 100.0`，随后按既有平移范围钳制、非有限归 `0.0`、负零归 `+0.0`；`Px(v)` MUST 直接使用其 signed 归一结果。相同输入重复布局 MUST 得到逐项一致的有限结果且无 panic。

#### Scenario: border/padding、零尺寸与祖先/原点不影响百分比基准

- **WHEN** 布局具有不同 `content_box` 与 `border_box`（含非零 border、非对称 padding）、零宽/零高、百分比负值、祖先缩放/旋转/滚动偏移及缺省或显式 `transform-origin` 的节点，并分别声明 `translate(25%, 40%)`、`translateX(25%)`、`translateY(40%)`、`translate(10px, 40%)`
- **THEN** x 百分比精确等于最终本地 `border_box.width` 的对应比例、y 精确等于最终本地 `border_box.height` 的对应比例，x/y 独立解析，未指定轴为零；改变祖先尺寸、滚动、原点或其他 transform 函数不改变解析基准，零尺寸解析为零且公开几何有限确定

#### Scenario: 负百分比、极端有限值与非有限程序化载荷安全确定

- **WHEN** 通过宏和程序化入口构造 `translate(-25%, -100%)`、`translateX(1000%)`、`translateY(-1000%)`、极大/极小有限百分比、`Percent(NaN)`、`Percent(infinity)`、`Percent(-infinity)`、`Percent(-0.0)` 与混合 `Px`/`Percent` 列表，并连续布局与查询结果两次
- **THEN** 百分比公式先以 `f64` 计算后再按平移范围钳制，非有限解析结果归零、负零归正零，所有公开坐标、仿射、多边形、AABB 与命中有界有限，两次结果逐项一致且无 panic

### Requirement: 百分比平移列表顺序、单一原点、祖先传播与布局隔离（版本 1.22）
每个列表中的 `Translate` 项 SHALL 在原始位置使用同一个最终本地 `border_box` 解析百分比，再严格按 `F1 ∘ F2 ∘ ... ∘ Fn`（最右函数先作用）组合，MUST NOT 重排、折叠、去重、合并或在解析前改写列表。`translateX(x)` SHALL 等价于 `translate(x, 0px)` 且 y 为零，`translateY(y)` SHALL 等价于 `translate(0px, y)` 且 x 为零；单个 `Transform::Translate` SHALL 使用既有直接平移等价路径，单 `Scale` 与完整列表 SHALL 只应用一次 `T(origin) ∘ M ∘ T(-origin)`，后代 SHALL 满足 `local_to_final = parent ∘ own`。百分比平移 MUST NOT 写回正常流、flex、尺寸、定位、滚动、粘性、包含块求解或 `source_path`。

#### Scenario: 混合 px/% 列表顺序、单次原点与祖先链精确组合

- **WHEN** 比较 `translate(10%, 20px) translateX(5%) scale(2, 0.5) rotate(30deg)` 与反序、`translateX(50%)`/`translate(50%, 0px)`、`translateY(-25%)`/`translate(0px, -25%)`，使用缺省与显式 `transform-origin` 并置于百分比平移、旋转、缩放与矩阵祖先下
- **THEN** 每个平移项按其原始位置以同一最终本地 `border_box` 解析，各顺序严格等于其 `F1 ∘ ... ∘ Fn` 结果，单个 `Translate` 保持直接等价，单个 `Scale` 与完整列表只绕本地原点应用一次，后代 `local_to_final` 精确满足 `parent ∘ own`，`translateX`/`translateY` 与对应双参数形式逐项一致

#### Scenario: 百分比平移不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除、重排、反转或改变百分比平移函数与 `transform-origin`，同时包含正常流、flex、滚动、粘性、相对/绝对/固定定位子节点与重复布局
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围与偏移、粘性输入、包含块尺寸及 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示与命中变化

### Requirement: transform_list 保留百分比身份与单平移像素投影（版本 1.22）
`LayoutNode.transform_list` SHALL 保存规范化后的 `TransformList`，其中每个平移项 MUST 保留 `Length::Px`/`Length::Percent` 身份、原列表顺序与显式零项，MUST NOT 被几何解析改写为像素列表。`LayoutNode.translate: Point` SHALL 仅对单个 `Transform::Translate` 投影解析后的像素值：`Px` 直接投影，`Percent` 按该节点最终本地 `border_box` 对应轴解析后投影；单元素 `Transform::List`、多函数列表与 `Scale`/`Rotate`/`Skew`/`Matrix` 等继续使用既有默认投影。`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)` 与非零/零混合项 MUST 保持 `Some` 与有效 transform 身份，仅 `transform-origin` MUST NOT 构成有效 transform。

#### Scenario: 百分比列表元数据保留身份，旧像素投影仅限单 Translate

- **WHEN** 布局缺省、仅原点、单 `Transform::Translate`（`Px`、`Percent` 与混合）、`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)`、单元素 `Transform::List`、多函数混合列表、单 `Scale` 与其他旧函数节点
- **THEN** 缺省与仅原点 `transform_list = None`；显式百分比平移和零列表保持 `Some` 且 `transform_list` 中仍为 `Length::Percent`/`Length::Px` 与原顺序；单 `Transform::Translate` 的 `translate` 为按对应轴解析后的像素 `(x, y)`，单元素列表、多函数列表及其他无平移情形使用既定默认投影且不受旧字段影响

#### Scenario: 显式零百分比与混合零项建立有效 transform 身份

- **WHEN** 分别构造并布局 `translate(0%, 0%)`、`translate(0%, 0px)`、`translate(0px, 0%)`、`translateX(0%)`、`translateY(-0%)` 与含这些项和单位函数的列表
- **THEN** 宏展开与规范化中负零归正零但保留 `Percent`/`Px` 身份和显式项，所有显式零声明均为 `transform_list = Some` 并建立既有有效 transform 身份、层叠上下文与包含块候选，不被当作缺省

### Requirement: 百分比平移精确几何、命中与 CPU/GPU 双后端一致（版本 1.22）
非奇异百分比平移 SHALL 复用最终 `Affine2D` 驱动的精确 `border_polygon`/`content_polygon`、与视口及有效祖先裁剪做精确凸交的 `clip_polygon`、保守 AABB 与基于精确交集和有效非奇异仿射的 `visible`；`overflow-clip-margin` MUST 先本地扩展再随最终仿射映射。显示列表 SHALL 保持局部几何与单一最终 `Affine2D`，圆角/描边 MUST 通过既有逆仿射局部 SDF 随百分比平移变形；`hit_test` SHALL 按 `stacking_order` 逆序先查精确裁剪、再逆仿射到本地边框盒。CPU、GPU 与无窗口交互 MUST 消费同一最终几何真值，不新增后端字段、分支或 shader 布局；平移不改变线性部分，组合后奇异/不可逆时继续不可见、无显示命令且不可命中。

#### Scenario: 精确多边形、裁剪与逆仿射命中不受 AABB 角外误判

- **WHEN** 对含百分比平移、px/% 混合列表、旋转/缩放/矩阵组合与裁剪祖先的节点查询变形 AABB 角外点、精确多边形内点、裁剪边界内外点及逆仿射后本地边框边界点，并比较 `translateX`/`translateY` 与对应 `translate` 等价结果
- **THEN** `border_polygon`/`content_polygon`/`clip_polygon` 为精确凸变换与凸交，AABB 仅保守；仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中，百分比平移与等价像素解析结果一致，奇异/不可逆节点无命令且不可命中

#### Scenario: CPU、GPU 与无窗口交互消费同一百分比平移显示契约

- **WHEN** CPU 与 GPU 渲染含单百分比平移、混合 px/% 列表、百分比平移与旋转/缩放/矩阵/裁剪祖先、局部圆角/描边及奇异组合的同一 `DisplayList`，并通过无窗口交互查询命中
- **THEN** 两端在既有容差内渲染一致，GPU scissor 保持保守范围、shader 继续使用精确凸半平面与逆仿射 SDF，交互命中与 CPU/GPU 最终几何一致，不可逆命令跳过，无变换与 `1.21` 像素平移基线不回归

### Requirement: 1.22 夹具迁移、回归、文档与剩余非目标（版本 1.22）
实现 MUST 按新语法迁移确认冲突的 UI 夹具并保持其余拒绝矩阵继续失败；MUST 完成成熟库评估、ECC Rust/安全审查、完整回归及 `1.22` 文档更新，MUST NOT 虚构迁移或验证结果。

#### Scenario: 夹具事实与编译诊断回归一致

- **WHEN** 复查并运行 `rgui-lang` UI 编译通过/失败套件与完整 workspace 测试，核对实际迁移的 `style_transform_percent.rs`、`style_transform_axis_functions_units.rs` 及 `.stderr`
- **THEN** 已合法的百分比平移从失败套件移除或迁为通过用例，仍非法的其他单位、`scale`/`rotate`/`skew`/`matrix` 百分比与畸形语法继续匹配诊断，迁移清单与仓库内容一致，旧 `1.21` 平移、列表、裁剪、命中与双后端基线不回归

#### Scenario: 1.22 文档与真实命令结果一致

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`，并检查 OpenSpec 严格校验、格式/lint、workspace 测试、`rgui-workspace-checks`、垂直切面双后端、metadata、`git diff --check` 与目标体积检查记录
- **THEN** 文档准确说明百分比平移语法、`Length` 公开字段迁移、自身最终 `border_box` 基准、signed 归一与 `f64` 解析、列表/原点/祖先、元数据/显式零、精确几何/命中/CPU+GPU、实际夹具迁移、成熟库评估、剩余非目标与真实命令退出结果，不存在把已实现能力列为未实现或把非目标宣称为支持的内容
