## REMOVED Requirements

### Requirement: Overflow::Clip 与 overflow-clip-margin 公开并逐字段级联
**Reason**: 版本 `1.15` 新增 `Scale`、`transform_origin` 及相应 `LayoutNode` 字段，需保持溢出/边距/变换独立级联。
**Migration**: 改用下方“Overflow::Clip 与 overflow-clip-margin 公开并逐字段级联（版本 1.15）”。

### Requirement: style! 编译期解析 clip 与 overflow-clip-margin
**Reason**: `style!` 现同时解析 `scale(...)` 与 `transform-origin`，并拒绝剩余未支持语法。
**Migration**: 改用下方“style! 编译期解析 clip、overflow-clip-margin 与受限 transform（版本 1.15）”。

### Requirement: overflow-clip-margin 仅扩展有效 Clip 轴裁剪区间
**Reason**: Clip 边距需先在本地未缩放裁剪几何扩展，再随节点自身与祖先缩放链变换，不能在缩放后边界直接相加。
**Migration**: 改用下方“overflow-clip-margin 仅扩展有效 Clip 轴并先本地扩展再缩放（版本 1.15）”。

### Requirement: Clip 保留完整布局几何并统一驱动显示与命中
**Reason**: 最终几何扩展为缩放/原点归一化结果，显示与命中需处理负缩放覆盖区和零缩放不可命中。
**Migration**: 改用下方“Clip 保留完整布局几何并以缩放后最终几何统一驱动显示与命中（版本 1.15）”。

### Requirement: overflow clip 保持静态非滚动身份且不建立层叠上下文
**Reason**: 有效 `Scale`（含零/负缩放）建立上下文，而 `Clip` 与仅 `transform-origin` 仍不建立，且滚动状态不读取缩放。
**Migration**: 改用下方“overflow clip 保持静态非滚动身份且不建立层叠上下文（版本 1.15）”。

### Requirement: Clip 按有效 transform 祖先 content_box 组合定位、视口与条件固定隔离
**Reason**: 有效 `Scale` 祖先成为候选但包含块仍取未缩放 `content_box`，最终视觉再消费缩放链与缩放后裁剪。
**Migration**: 改用下方“Clip 按有效 transform/Scale 祖先未缩放 content_box 组合定位、视口与条件固定隔离（版本 1.15）”。

### Requirement: 五变体兼容、条件固定、数值安全与双后端一致（版本 1.14）
**Reason**: 数值安全与双后端契约需覆盖 Scale/原点、负缩放、零缩放和先扩展后缩放的 Clip 边距。
**Migration**: 改用下方“五变体兼容、条件固定、数值安全与双后端一致（版本 1.15）”。

### Requirement: 文档与验证证据记录版本 1.14 overflow clip 迭代边界
**Reason**: 文档与验证需升级到 1.15 并记录缩放原点与 Clip 边距新顺序。
**Migration**: 改用下方“文档与验证证据记录版本 1.15 overflow clip 迭代边界”。

## ADDED Requirements

### Requirement: Overflow::Clip 与 overflow-clip-margin 公开并逐字段级联（版本 1.15）
`rgui_lang` SHALL 公开五变体 `Overflow`、`Style.overflow_clip_margin`、`Style.transform_origin` 与 `LayoutNode.overflow_clip_margin/translate/scale/transform_origin`，保持既有字段、trait 和聚合投影兼容。溢出简写、逐轴字段、裁剪边距、`transform` 与 `transform_origin` SHALL 各自独立级联；任何溢出声明均不得重置边距、改写或折叠 `Style.transform` 的原始 `Option`，`transform_origin` 单独存在不构成有效 transform。

#### Scenario: Clip 边距、变换与原点互不重置

- **WHEN** 基础样式含 `overflow: clip`、`overflow_clip_margin: Some(12.0)`、显式 `translate(0, 0)` 与原点，后规则只声明 `overflow: visible`、`overflow_x: clip` 或 `scale(2)`
- **THEN** 边距、变换与原点按各自字段独立合并，零平移或缩放保持 `Some`，溢出只更新对应轴

#### Scenario: 五变体兼容投影保持

- **WHEN** 节点两轴分别为 `Clip`/`Visible`、`Clip`/`Hidden`、`Visible`/`Clip` 与 `Clip`/`Scroll`
- **THEN** 权威逐轴字段精确保存，兼容 `overflow` 投影按既定优先级生成且不被缩放改写

### Requirement: style! 编译期解析 clip、overflow-clip-margin 与受限 transform（版本 1.15）
`style!` SHALL 保留五关键字溢出与受限非负 `overflow-clip-margin` 语法，并接受受限 `translate(...)`、`scale(...)` 与 `transform-origin: <x> <y>` 静态声明。`scale` 参数只允许无单位有限 `f32`，原点只允许两个 ASCII 空白分隔的裸数字或 `px`；重复声明取最后一次，`-0.0` 归零。空值、错误大小写、非法单位/百分比/表达式/科学计数法/非有限值、额外 token、未知关键字与未支持的 `rotate`/`skew`/多函数语法 SHALL 编译失败并给出属性语境诊断，不得引入运行期解析。

#### Scenario: Clip、边距、Scale 与原点展开

- **WHEN** `style!` 声明 `overflow: clip`、`overflow-x: clip`、`overflow-clip-margin: 12.5px`、`transform: scale(1.5, -0.5)` 与 `transform-origin: 10px -4`
- **THEN** 宏在编译期展开为对应 `Overflow::Clip`、`Some(12.5)`、`Transform::Scale` 与 `Point` 字面量，重复声明以最后一次为准

#### Scenario: 非法 Clip 与变换声明失败

- **WHEN** `style!` 收到 `overflow: Clip`、负边距、`transform: scale(50%)`、`transform-origin: center` 或 `transform: rotate(10deg)`
- **THEN** 编译失败，诊断包含对应属性语境且不生成可执行样式

### Requirement: overflow-clip-margin 仅扩展有效 Clip 轴并先本地扩展再缩放（版本 1.15）
`overflow-clip-margin` SHALL 仅对祖先解析后有效为 `Clip` 的轴生效。对每个 `Clip` 轴，SHALL 先在祖先本地未缩放边框裁剪几何上向两端扩展归一化边距，再将此扩展几何随节点自身缩放/原点与祖先缩放链变换，最后与视口和其他有效裁剪祖先逐轴求交；不得在缩放后的最终边框上直接相加未缩放边距。其他溢出模式保持原规则，`Hidden`/`Scroll`/`Auto` 使用缩放后未扩展边框，`Visible` 不裁剪；嵌套 Clip 各层独立扩展后求交。

#### Scenario: 节点与祖先缩放共同消费边距

- **WHEN** 节点设置 `overflow: clip`、`overflow-clip-margin: 10px` 与 `scale(2)`，祖先再设置 `scale(0.5)`，子节点位于本地裁剪边界外但位于本地扩展区
- **THEN** 边距先在本地扩展，再依次乘节点与祖先缩放，最终 `clip_rect` 与 `visible` 按缩放后交集决定

#### Scenario: 仅 Clip 轴扩展

- **WHEN** 祖先为 `overflow_x: clip`、`overflow_y: hidden` 并设置裁剪边距
- **THEN** x 轴按本地先扩展再缩放计算，y 轴仍使用未扩展的缩放后最终边框，结果合成为唯一 `clip_rect`

### Requirement: Clip 保留完整布局几何并以缩放后最终几何统一驱动显示与命中（版本 1.15）
`Clip` 节点与被裁后代 SHALL 保留完整最终缩放后 `border_box`/`content_box`，仅通过 `clip_rect` 限制可见与命中。负缩放 SHALL 按端点归一化后的覆盖区参与显示与命中，零缩放轴 SHALL 令节点不可见不可命中，裁剪交集无正面积时 `visible = false`。显示列表与命中 SHALL 只消费最终布局字段与 `stacking_order`，不得重新读取样式、重算缩放/原点、扩展边距或裁剪交集，不新增通用 `Affine` 命令。

#### Scenario: 负缩放与 Clip 边距显示命中一致

- **WHEN** 一个负缩放节点位于带缩放 Clip 边距的祖先内，并与外部兄弟重叠
- **THEN** 显示命令矩形/裁剪等于最终字段，命中按归一化覆盖区和 `stacking_order` 返回最上层可见节点，裁剪外无命令且不可命中

#### Scenario: 零缩放轴节点不可显示不可命中

- **WHEN** 节点自身或祖先任一轴为 `scale(0)`，并带 `overflow: clip`
- **THEN** 节点最终 `visible = false`、无显示命令且命中跳过，不产生 panic

### Requirement: overflow clip 保持静态非滚动身份且不建立层叠上下文（版本 1.15）
`Overflow::Clip` SHALL 保持非滚动身份，不建立滚动键、滚动范围或滚轮目标；裁剪边距、原点与 `Clip` 本身 SHALL NOT 建立层叠上下文。根、整数 `z-index` 或有效 `Translate`/`Scale`（含零/负缩放）建立上下文，仅由有效 transform 触发的 `ZIndex::Auto` 上下文作为原子正常流组。缩放、Clip 与原点 SHALL NOT 写回正常流、尺寸、滚动/粘性输入或未缩放包含块。

#### Scenario: Clip 与原点不建立上下文

- **WHEN** 非根节点只设置 `overflow: clip`、裁剪边距与 `transform-origin`，另一节点设置 `scale(0)`
- **THEN** 前者 `stacking_context = false` 且非滚动，后者建立原子上下文且仍非滚动；两者正常流与滚动输入不被缩放改写

#### Scenario: 有 Clip 的 Scale 节点原子排序

- **WHEN** 带 `overflow: clip` 与 `scale(-1, 2)` 的 `z-index: auto` 节点包含正负 z-index 后代和外部重叠兄弟
- **THEN** 节点作为原子上下文参与正常流组，内部排序不逃逸，父级裁剪边距与缩放结果驱动外部显示顺序

### Requirement: Clip 按有效 transform/Scale 祖先未缩放 content_box 组合定位、视口与条件固定隔离（版本 1.15）
绝对与固定包含块 SHALL 只取最近定位或原始 `Style.transform.is_some()` 祖先的未缩放 `content_box`；有效 `Scale` 与 `Translate` 同等作为候选，`transform_origin` 不作候选，节点自身 transform 不作为自身包含块。祖先/自身缩放 SHALL 只进入最终视觉链和裁剪；固定节点无有效 transform 祖先时继续以目标视口为裁剪/包含块基准并重置祖先滚动、视觉位移、变换与 Clip 裁剪，有候选时消费祖先缩放链与缩放后 Clip 裁剪。

#### Scenario: Clip 祖先内绝对与固定节点使用未缩放包含块

- **WHEN** 一个静态 `scale(2, 0.5)` 且 `overflow: clip` 的祖先未缩放 `content_box` 为 `(20, 30, 120, 80)`，包含绝对与固定节点
- **THEN** 两者先按未缩放 `(20, 30, 120, 80)` 求包含块，最终再消费祖先缩放与缩放后 Clip 裁剪，超出缩放裁剪交集部分不可见不可命中

#### Scenario: 无有效 transform 祖先的固定节点重置 Clip 裁剪

- **WHEN** 固定节点路径上只有 `overflow: clip`、裁剪边距、滚动或仅 `transform-origin` 的祖先
- **THEN** 祖先不成为有效 transform 候选，固定节点以视口裁剪为基准并重置祖先滚动、变换与 Clip 裁剪

### Requirement: 五变体兼容、条件固定、数值安全与双后端一致（版本 1.15）
非有限/极值 SHALL 统一归一化：Translate 非有限归零并钳制有限极值；Scale 非有限归 `1.0` 并钳制有限极值；原点非有限归 `0.0` 并钳制有限极值；裁剪边距非有限/负值归零并钳制正极值。最终坐标、尺寸、缩放、原点与裁剪 SHALL 有限、负零归零、宽高非负，重复布局确定无 panic。五变体、缺省/零平移/无 transform 基线 SHALL 兼容；含 Clip 边距、缩放、原点、条件固定与原子上下文的场景 SHALL 消费同一 `DisplayList`，CPU/GPU 在既有容差内一致；工作区不得新增依赖、`unsafe`、动态解析器、JIT 或 tracing GC。

#### Scenario: 极端 Clip 边距与缩放重复布局确定

- **WHEN** 对含零视口、非有限/极值边距与变换、负/零缩放、嵌套 Clip 和条件固定的视图执行两次布局
- **THEN** 两次全部公开字段、裁剪、可见性、层叠与显示命令逐项一致，数值有限且无 panic

#### Scenario: 旧基线兼容且双后端一致

- **WHEN** CPU 与 GPU 消费含 Clip 边距、缩放裁剪、原点、条件固定与原子上下文的同一 `DisplayList`，并回归无 transform 的 Clip 基线
- **THEN** 两后端在既有容差内一致，旧 Clip/五变体基线不回归

### Requirement: 文档与验证证据记录版本 1.15 overflow clip 迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至版本 `1.15`，记录 Translate/Scale/原点、Clip 静态非滚动身份、本地先扩展再缩放的边距、缩放后裁剪、条件固定与双后端实测结果；移除 Scale/transform-origin 未实现与旧边距语义等过期声明，并保留 `rotate`、`skew`、多函数、百分比/calc、三维、通用仿射、圆角裁剪等非目标。

#### Scenario: Clip 文档与 1.15 实测一致

- **WHEN** 实现后核对语言、几何、架构、蓝图与验证文档
- **THEN** 文档一致说明 1.15 Clip 边距顺序、缩放语义、真实命令结果与剩余非目标
