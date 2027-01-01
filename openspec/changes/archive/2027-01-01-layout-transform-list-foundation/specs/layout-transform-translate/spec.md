# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform::Skew、公开仿射与兼容字段（版本 1.17）
**Reason**: 1.18 新增 `TransformFunction`、固定容量 `TransformList`、`Transform::List` 与 `LayoutNode.transform_list`，同时保留原四变体字段。
**Migration**: 改用下方“Transform::List、公开模型与兼容字段（版本 1.18）”。

### Requirement: style! 编译期 skew/rotate/translate/scale/origin 语法（版本 1.17）
**Reason**: `style!` 从单函数扩展为 1 至 8 个空白分隔函数的编译期列表语法，并区分单函数与列表展开。
**Migration**: 改用下方“style! 编译期 transform 列表与单函数语法（版本 1.18）”。

### Requirement: translate/scale/rotate/skew 的仿射传播与布局隔离（版本 1.17）
**Reason**: 自身仿射、祖先传播与布局隔离需覆盖有序列表、单一原点和 `transform_list` 元数据。
**Migration**: 改用下方“translate/scale/rotate/skew 列表的仿射传播与布局隔离（版本 1.18）”。

### Requirement: 精确裁剪、局部显示、逆仿射命中与双后端（版本 1.17）
**Reason**: 显示、精确裁剪、局部圆角/描边与命中需增加混合列表形状、顺序结果和列表奇异降级覆盖。
**Migration**: 改用下方“精确裁剪、局部显示、逆仿射命中与双后端（版本 1.18）”。

### Requirement: 版本 1.17 数值安全、兼容迁移与文档边界（版本 1.17）
**Reason**: 1.18 增加列表容量/归一安全规则、兼容迁移与文档边界，同时保留 1.17 单函数、`Clip`、局部 SDF 与 GPU 布局基线。
**Migration**: 改用下方“版本 1.18 数值安全、兼容迁移与文档边界（版本 1.18）”。

## ADDED Requirements

### Requirement: Transform::List、公开模型与兼容字段（版本 1.18）
`rgui_lang` SHALL 重导出 `MAX_TRANSFORM_FUNCTIONS = 8`、四函数 `TransformFunction`、固定内联 `TransformList`、`TransformListError` 与 `Transform`；`Transform` 保留原四变体字段并新增 `List(TransformList)`，值类型保持 `Debug + Clone + Copy + PartialEq`。`Style.transform` 保持 `Option` 独立级联与最后声明整体替换。`LayoutNode` 保留旧变换/原点/局部几何字段，新增仅自身规范化的 `transform_list`：恰一项沿用 1.17 旧字段规则，多函数回退默认值，并继续公开 `local_to_final`、精确多边形与保守 AABB；穷尽匹配与字面量同步迁移。

#### Scenario: 单函数与多函数公开模型及旧字段投影

- **WHEN** 分别构造 `Transform::Translate`、`Scale`、`Rotate`、`Skew` 与包含多个函数的 `Transform::List` 并布局
- **THEN** 单函数保留旧变体与对应旧字段，`transform_list` 为保留项的单元素/多元素 `Some`；多函数旧标量字段为 `(0,0)`、`(1,1)`、`0.0`、`0.0`、`0.0`，`local_border_box`/`local_content_box` 保持局部几何，仿射和三个多边形反映完整列表与祖先链

#### Scenario: 缺省、显式零与显式单位列表可区分

- **WHEN** 分别声明缺省、`translate(0, 0)`、`scale(1)`、`rotate(0deg)`、`skew(0deg)` 与 `translate(0, 0) rotate(0deg)`、`scale(1) skew(0deg, 0deg)`
- **THEN** 缺省 `Style.transform` 为 `None` 且 `transform_list = None`，其余均为 `Some` 并保持有效 transform 存在性，列表保留所有显式函数而不折叠，单位列表最终自身仿射为单位矩阵

### Requirement: style! 编译期 transform 列表与单函数语法（版本 1.18）
`style!` SHALL 大小写敏感地在编译期接受 1 至 8 个 ASCII 空白分隔的 `translate`、`scale`、`rotate(<angle>deg)`、`skew(<angle>deg[, <angle>deg])` 与 `transform-origin: <x> <y>`，按最后声明整体覆盖为 `Option` 字面量。参数 MUST 复用单函数规则并归一有限值、负零与旋转角；违规分隔、逗号、括号、参数/单位/数值、`calc()`/表达式、科学计数法、非有限值、错误大小写、`skewX`/`skewY` 或第 9 项 MUST 编译失败。单函数展开旧变体，多函数展开保序 `Transform::List`，不得引入运行期 CSS 解析器。

#### Scenario: 合法单函数与多函数列表声明展开

- **WHEN** `style!` 声明单函数 `translate(12px, -4.5px)`、`skew(-0.5deg, +30deg)`，以及 `scale(2, -0.5) rotate(+90deg) translate(10px, 0px)`、8 项混合列表与重复 `transform` 声明
- **THEN** 单函数直接展开旧变体，多函数展开有序 `TransformList`，重复声明只保留最后一次且不追加旧列表，负零/旋转角规范化，90 度旋转使用精确矩阵常量，编译产物无运行期源码解析

#### Scenario: 非法分隔、参数与超限编译期失败

- **WHEN** 尝试编译 `translate(1px, 0), rotate(90deg)`、`translate(1px, 0)rotate(90deg)`、尾随逗号、9 项列表、`translate(1px 0)`、`rotate(45)`、`skew(1e2deg)`、`rotate(90DEG)`、`skewX(10deg)`、`transform-origin: center` 或畸形括号
- **THEN** 编译失败，诊断指出 `transform`/对应函数或 `transform-origin` 语境，不生成降级样式、可执行规则或运行期解析回退

### Requirement: translate/scale/rotate/skew 列表的仿射传播与布局隔离（版本 1.18）
正常流/定位、滚动、相对偏移与粘性位移构成未缩放基准；列表 `[F1, ..., Fn]` SHALL 按 `M_list = F1 ∘ F2 ∘ ... ∘ Fn` 组合，以 `acc = acc.after(Fi)` 从单位矩阵顺序累积，最右函数先作用于点；`transform-origin` SHALL 仅对完整列表应用一次：`T(origin) ∘ M_list ∘ T(-origin)`。`local_to_final` SHALL 严格满足 `parent ∘ own`，祖先四类函数/列表影响后代最终位置、形状、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动、粘性输入、相对偏移或绝对/固定未缩放包含块。有效 transform（含单函数显式零与显式单位列表）按 `Style.transform.is_some()` 建立层叠上下文与包含块候选；固定边界仅在无有效 transform 祖先时重置。

#### Scenario: 混合列表祖先链精确传播

- **WHEN** 祖先依次声明 `translate(...) rotate(...)`、`scale(2, 0.5) skew(20deg)` 等多函数列表，后代声明自身单函数或反向顺序列表并使用显式/缺省原点
- **THEN** 后代 `local_to_final` 严格按 `parent ∘ own` 组合，每层自身先按列表顺序再应用一次原点，`border_polygon`/`content_polygon`/`clip_polygon` 精确输出组合后的凸多边形，布局/滚动/粘性/包含块输入逐项不变

#### Scenario: 顺序差异与固定边界重置

- **WHEN** 比较 `translate(10px, 0px) rotate(90deg)` 与 `rotate(90deg) translate(10px, 0px)`，并将固定节点置于仅有原点、有效单函数或单位列表祖先的路径下
- **THEN** 两个列表产生不同且符合各自 `F1 ∘ F2` 的最终几何；仅原点时固定节点回退目标视口并重置祖先滚动、位移、仿射与裁剪，存在有效 transform 候选时使用最近候选未缩放 `content_box` 并消费其完整列表最终仿射与精确凸裁剪

### Requirement: 精确裁剪、局部显示、逆仿射命中与双后端（版本 1.18）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随组合仿射变换。`visible` SHALL 依据精确边框与裁剪的正面积交集、正本地宽高与有效非奇异最终仿射判定，不得使用变形后的 AABB。矩形显示命令 SHALL 保持 `affine` 字段并兼容旧 `fill_rect`/`stroke_rect` 签名；布局命令消费局部几何、最终列表仿射与精确 `Clip`，圆角与描边在局部空间随列表变形。命中 SHALL 先查精确裁剪再逆仿射到本地边框盒，奇异列表（含列表内单项奇异、零缩放或与祖先组合后不可逆）不可命中；显示跳过不可逆或不可见节点。CPU/GPU 共享逆仿射局部 SDF、全部凸半平面与保守 scissor，交互按同一 `stacking_order` 消费最终几何。

#### Scenario: 混合列表显示与 AABB 角外误命中回归

- **WHEN** 对包含 `translate rotate scale skew` 的有序列表、非均匀/负缩放与旋转祖先生成显示列表，并查询变形后 AABB 角外点、精确多边形内点、裁剪边界外点与奇异列表点
- **THEN** 命令携带局部矩形与单一最终仿射，映射精确等于 `border_polygon` 而非最终 `border_box`；只有精确裁剪内且反仿射后位于本地边框内的点可命中，奇异列表无命令且不可命中

#### Scenario: 局部圆角描边与双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含有序列表、旋转/非均匀缩放/负缩放祖先裁剪、局部圆角/描边的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面与逆仿射 SDF；两端在既有容差内一致，不可逆列表命令跳过，无裁剪与旧单函数基线不回归

### Requirement: 版本 1.18 数值安全、兼容迁移与文档边界（版本 1.18）
`TransformList::new` SHALL 拒绝空列表与超过 8 项，并对每项按既有单函数规则归一：Translate 非有限分量归零、Scale 非有限分量归 `1.0`、Rotate/Skew 非有限角归 `0.0`，有限极端值钳制、旋转规范化、负零归零；仿射、逆、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果 SHALL 有限、宽高非负且无 panic，重复布局 SHALL 确定。实现 SHALL 保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF、既有 `Transform` 字段与 GPU uniform/storage buffer 兼容，MUST NOT 新增后端特定列表字段；完成 ECC Rust/安全审查并更新文档至 `1.18`，记录真实证据与夹具迁移，保留 `skewX`/`skewY`、百分比/`calc()`、三维、`clip-path`、动画与完整 CSS transform 等剩余非目标。

#### Scenario: 列表非有限、奇异、空/超限与重复布局

- **WHEN** 用空切片/9 项构造列表、向函数注入非有限或极端值、构造零缩放/奇异 skew/组合奇异列表、零视口与嵌套裁剪并连续布局两次
- **THEN** 非法容量在构造边界返回错误；合法列表的所有公开矩阵、列表元数据、多边形、AABB、裁剪与命中结果有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均不渲染

#### Scenario: 1.18 文档与实际证据一致

- **WHEN** 核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档准确说明列表语法与 8 项上限、顺序/单一原点、`TransformList`/`Transform::List`/`transform_list`、兼容迁移、局部 SDF、GPU 兼容及全部剩余非目标，测试与命令结果来自实际执行
