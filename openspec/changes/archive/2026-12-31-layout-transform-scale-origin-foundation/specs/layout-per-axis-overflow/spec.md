## REMOVED Requirements

### Requirement: 公开逐轴 Overflow 字段并保持 1.14 兼容投影与 transform 存在性
**Reason**: 有效 transform 扩展为 Translate/Scale 并新增 `transform_origin`，逐轴溢出与兼容投影需保持独立且不推断缩放缺省。
**Migration**: 改用下方“公开逐轴 Overflow 字段并保持 1.15 兼容投影与 transform 存在性”。

### Requirement: 单条 Style 逐轴解析且边距与 transform 独立（版本 1.14）
**Reason**: 单条样式还需独立保留 Scale 与 `transform_origin`，且原点存在性不得改变有效 transform。
**Migration**: 改用下方“单条 Style 逐轴解析且边距、transform 与原点独立（版本 1.15）”。

### Requirement: 跨规则逐轴级联保持声明顺序与 transform 存在性（版本 1.14）
**Reason**: 跨规则级联现覆盖 Translate/Scale 与独立原点，需保持各自 `Option` 与声明顺序。
**Migration**: 改用下方“跨规则逐轴级联保持声明顺序与 transform/原点存在性（版本 1.15）”。

### Requirement: style! 编译期逐轴溢出折叠并保留显式 transform 存在性（版本 1.14）
**Reason**: 宏新增受限 `scale(...)` 与 `transform-origin` 语法，同时继续拒绝不支持函数。
**Migration**: 改用下方“style! 编译期逐轴溢出折叠并映射 Translate/Scale/原点（版本 1.15）”。

### Requirement: 五变体逐轴语义、有效 transform 上下文与条件固定隔离（版本 1.14）
**Reason**: Scale 祖先成为有效上下文与包含块候选，但包含块和滚动/粘性输入保持未缩放，最终视觉消费缩放链。
**Migration**: 改用下方“五变体逐轴语义、有效 transform/Scale 上下文与条件固定隔离（版本 1.15）”。

### Requirement: 逐轴滚动范围、归一化与嵌套累计不读取 transform（版本 1.14）
**Reason**: 需明确 Translate/Scale/原点均不进入滚动范围与偏移求解，只作用于最终视觉。
**Migration**: 改用下方“逐轴滚动范围、归一化与嵌套累计不读取 transform/Scale（版本 1.15）”。

### Requirement: 最终逐轴裁剪、条件固定与有效 transform 祖先合成唯一 clip_rect（版本 1.14）
**Reason**: 裁剪边框需消费缩放/原点归一化，Clip 边距需先在本地扩展再缩放，固定条件需覆盖 Scale 祖先。
**Migration**: 改用下方“最终逐轴裁剪、条件固定与有效 transform/Scale 祖先合成唯一 clip_rect（版本 1.15）”。

### Requirement: 滚轮逐轴选择可滚动祖先并消费 1.14 最终几何（版本 1.14）
**Reason**: 滚轮目标与焦点/点击需消费 1.15 缩放后最终几何、零/负缩放命中与原子层叠。
**Migration**: 改用下方“滚轮逐轴选择可滚动祖先并消费 1.15 最终缩放几何（版本 1.15）”。

### Requirement: sync 以任一可滚动轴保留 source_path 键（版本 1.14）
**Reason**: 同步保留规则不变，但重算布局需按 1.15 缩放/原点与条件固定生成新的最终几何。
**Migration**: 改用下方“sync 以任一可滚动轴保留 source_path 键并反映 1.15 布局（版本 1.15）”。

### Requirement: 逐轴溢出数值安全、条件固定与双后端一致（版本 1.14）
**Reason**: 数值与双后端保证需覆盖 Scale/原点、负/零缩放、缩放裁剪与先扩展后缩放边距。
**Migration**: 改用下方“逐轴溢出数值安全、条件固定与双后端一致（版本 1.15）”。

### Requirement: 文档与验证证据记录版本 1.14 逐轴溢出边界
**Reason**: 文档和验证需升级至 1.15 并补充缩放原点与 Clip 边距顺序。
**Migration**: 改用下方“文档与验证证据记录版本 1.15 逐轴溢出边界”。

## ADDED Requirements

### Requirement: 公开逐轴 Overflow 字段并保持 1.15 兼容投影与 transform 存在性
系统 SHALL 公开 `Style.overflow_x/overflow_y/overflow_clip_margin/transform_origin` 与 `LayoutNode.overflow_x/overflow_y/overflow_clip_margin/translate/scale/transform_origin`，保留兼容投影与既有入口签名。有效 transform SHALL 严格由原始 `Style.transform.is_some()` 判定，覆盖 Translate 与 Scale（含显式零平移、零缩放与负缩放）；`LayoutNode.translate/scale` 不得用于推断有效性，`transform_origin` 单独存在不得构成有效 transform 或改写逐轴溢出字段。

#### Scenario: 混合轴字段与兼容投影不被缩放改写

- **WHEN** 构造 x/y 为 `Visible`/`Scroll`、`Clip`/`Hidden` 等节点，并分别附加 `transform: None`、`Translate(0,0)`、`Scale(0,0)` 与仅 `transform_origin`
- **THEN** 逐轴字段保持不变，兼容投影仍按五变体优先级生成，四种变换场景在有效 transform 判定与最终几何上正确区分

#### Scenario: 缺省与显式零缩放投影一致

- **WHEN** 比较缺省与显式 `scale(0)` 的 `LayoutNode.overflow` 投影
- **THEN** 溢出字段与投影相同，但有效 transform 上下文与缩放最终几何按 `is_some()` 区分

### Requirement: 单条 Style 逐轴解析且边距、transform 与原点独立（版本 1.15）
单条 `Style` SHALL 逐轴按“轴字段优先于 `overflow` 简写、简写优先于 `Visible`”解析；`overflow_clip_margin`、`transform` 与 `transform_origin` SHALL 各自独立保留，不得被溢出解析覆盖、归零或重建。`Scale` 与 `Translate` 的原始 `Option` 必须保持可区分，原点仅表示独立本地原点声明。

#### Scenario: 单条样式组合独立

- **WHEN** 构造同时含 `overflow: Hidden`、`overflow_x: Clip`、`overflow_clip_margin: Some(4.0)`、`transform: Some(Scale { x: 2.0, y: 0.5 })` 与其原点、以及另一条显式零平移样式
- **THEN** 解析得到 x=`Clip`、y=`Hidden`，边距、Scale/Translate 与原点原样保留，无任何字段被溢出解析折叠

#### Scenario: 仅原点不改变其余字段

- **WHEN** 样式仅设置 `transform_origin`
- **THEN** 两轴溢出、边距与 `Style.transform` 仍保持缺省语义

### Requirement: 跨规则逐轴级联保持声明顺序与 transform/原点存在性（版本 1.15）
`Style::apply_over` SHALL 按规则顺序合并：后轴字段只覆盖对应轴，后 `overflow` 简写覆盖并重置两轴，同规则轴字段优先；`None` 保留旧值。`overflow_clip_margin`、`transform` 与 `transform_origin` SHALL 各自按 `Option` 独立级联，溢出规则不得折叠显式零平移、零缩放或负缩放，也不得因仅声明原点把节点变为有效 transform。

#### Scenario: 后溢出规则保留缩放与原点

- **WHEN** 早规则设置逐轴溢出、边距、`scale(0)` 与 `transform-origin`，后规则只设置 `overflow_y: Auto`
- **THEN** x 溢出、边距、`scale(0)` 与原点均保留，仅 y 更新；有效 transform 仍为 `Scale`，原点不被重置

#### Scenario: 后简写重置两轴但不触碰变换

- **WHEN** 较早规则设置两轴非缺省与 `scale(-1, 1)`，较晚规则只设置 `overflow: Visible`
- **THEN** 两轴均为 `Visible`，`scale(-1, 1)` 原始存在性保留且原点独立保持

### Requirement: style! 编译期逐轴溢出折叠并映射 Translate/Scale/原点（版本 1.15）
`style!` SHALL 在编译期按源码顺序折叠逐轴溢出，保留重复声明取最后与受限 `overflow-clip-margin`，同时接受 `translate(...)`、`scale(...)` 与 `transform-origin: <x> <y>` 受限语法并展开为对应公开字段。显式 `translate(0, 0)`、`scale(0)` 与负缩放 SHALL 保持 `Some`，`-0.0` 归零；百分比、关键字、单位、表达式、科学计数法、非有限值、错误参数或未支持的 `rotate`/`skew`/多函数 SHALL 编译失败并给出属性语境诊断，不得生成运行期解析。

#### Scenario: 逐轴折叠与 Scale/原点展开

- **WHEN** `style!` 依次声明 `overflow: hidden`、`overflow-x: visible`、`overflow-clip-margin: 6px`、`transform: scale(0, -2)` 与 `transform-origin: 10px 20`
- **THEN** 溢出轴只按源码顺序折叠，边距、Scale 与原点展开为对应字面量，零与负值未被折叠为缺省

#### Scenario: 非法溢出与变换语法拒绝

- **WHEN** `style!` 收到非法大小写溢出、负边距、`transform: scale(50%)`、`transform-origin: center` 或 `transform: skew(1deg)`
- **THEN** 编译失败并报告对应属性语境

### Requirement: 五变体逐轴语义、有效 transform/Scale 上下文与条件固定隔离（版本 1.15）
系统 SHALL 保持五变体逐轴语义：`Visible` 不裁剪、`Hidden`/`Scroll`/`Auto` 使用缩放后最终边框、`Clip` 使用本地先扩展后缩放并逐轴求交；`Scroll`/`Auto` 保持滚动身份，`Clip`/`Hidden`/`Visible` 不滚动。根、整数 z-index 或有效 Translate/Scale（含零/负缩放）建立上下文，原点、`Sticky` 与任意溢出不建立。固定节点仅在无有效 transform 祖先时回退视口并重置祖先滚动/裁剪，有候选时使用其未缩放 `content_box` 求解并消费缩放链与裁剪。

#### Scenario: Scale 祖先的固定节点与混合轴裁剪

- **WHEN** 带 x=`Clip`、y=`Auto` 与 `scale(2, 0.5)` 的祖先包含固定节点和越界后代
- **THEN** 祖先成为固定包含块候选且上下文有效，后代按各自轴裁剪规则与缩放后边框求交，固定节点按未缩放内容盒求解并消费最终缩放裁剪

#### Scenario: 仅原点与 Clip 不建立上下文或滚动

- **WHEN** 非根节点仅设置 `transform-origin`、`overflow_x: Clip`、`overflow_y: Hidden`
- **THEN** `stacking_context = false`，两轴都不可滚动，固定后代继续隔离该祖先

### Requirement: 逐轴滚动范围、归一化与嵌套累计不读取 transform/Scale（版本 1.15）
滚动范围、`ScrollOffset` 归一化、嵌套滚动累计与显式滚动布局 SHALL 只读取未缩放基础几何，不读取 Translate、Scale 或 `transform_origin`，也不写回缩放后结果。父级缩放只作用于最终视觉中的滚动后位置、尺寸与裁剪，不改变 `LayoutNode.scroll_*` 范围/偏移、粘性求解输入或未缩放包含块。

#### Scenario: 祖先缩放不改变滚动范围或偏移

- **WHEN** 对同一滚动内容仅添加祖先 `scale(2, -1)` 或改变原点，并显式传入滚动偏移
- **THEN** 滚动范围、归一化偏移、嵌套累计与粘性求解输入逐项不变，仅最终视觉位置、尺寸和裁剪按缩放链变化

#### Scenario: 非有限 Scale 不污染滚动

- **WHEN** 可滚动容器带含 `NaN`/无穷/极值的 Scale 与原点并传入极端滚动偏移
- **THEN** Scale/原点按各自规则归一化，滚动范围/偏移仍仅由未缩放基础几何决定且公开字段有限

### Requirement: 最终逐轴裁剪、条件固定与有效 transform/Scale 祖先合成唯一 clip_rect（版本 1.15）
最终 `clip_rect` SHALL 为视口与所有有效裁剪祖先在各自轴上的区间交集，裁剪祖先使用缩放后最终边界；`Clip` 轴边距先在本地未缩放裁剪几何扩展再随节点/祖先缩放，不得在缩放后矩形直接相加。固定无有效 transform 祖先时重置为视口裁剪，有有效 Translate/Scale 祖先时按普通缩放路径继承裁剪。单个 `clip_rect` 保持有限、宽高非负，任一轴空交集使 `visible = false`。

#### Scenario: 多层混合轴缩放裁剪唯一合成

- **WHEN** 多层祖先分别使用不同逐轴溢出、Clip 边距与正负缩放，包裹部分越界子节点
- **THEN** 各轴先按对应规则计算缩放后区间并逐层求交，得到唯一 `clip_rect`，节点完整最终几何保留

#### Scenario: 条件固定无变换时重置缩放裁剪基准

- **WHEN** 固定节点位于带 Scale 的祖先与仅带滚动/裁剪/原点的祖先两种路径
- **THEN** 前者继承缩放后裁剪，后者以视口为基准重置祖先滚动、缩放链与裁剪

### Requirement: 滚轮逐轴选择可滚动祖先并消费 1.15 最终缩放几何（版本 1.15）
`InteractionRuntime` 的滚轮 SHALL 只沿当前最终布局的父链为每个轴选择最近 `Scroll`/`Auto` 祖先，并只消费 `hit_test`/布局树最终 `stacking_order`、缩放后 `border_box`、`clip_rect` 与 `visible`。零缩放节点不可命中，负缩放按归一化覆盖区命中，缩放裁剪外不可命中；不重新读取样式、缩放/原点、包含块或裁剪。一个轴无滚动祖先不阻止另一轴更新，`Wheel` 不改变焦点或缺省/显式变换判定。

#### Scenario: 缩放原子上下文与条件固定决定滚轮和点击目标

- **WHEN** 一个负缩放 `z-index: auto` 原子上下文与外部重叠节点覆盖同一查询点，固定节点分别位于有/无有效 Scale 祖先的滚动裁剪路径
- **THEN** 滚轮和点击按最终缩放后命中与 `stacking_order` 选择目标与滚动祖先，有 Scale 祖先者仅在其缩放裁剪区内命中，无候选者按视口隔离命中

#### Scenario: 零缩放节点不参与命中与滚轮

- **WHEN** 查询点仅被零缩放节点或其缩放裁剪后代覆盖
- **THEN** `hit_test` 无命中，滚轮不更新该路径滚动状态且不产生消息

### Requirement: sync 以任一可滚动轴保留 source_path 键并反映 1.15 布局（版本 1.15）
`sync` SHALL 仅在新视图中至少一轴仍为 `Scroll`/`Auto` 时保留对应 `source_path` 滚动键，并按新范围逐轴重新钳制；改为仅 `Clip`/`Hidden`/`Visible` 或节点消失时移除键。有效 Translate/Scale 或原点 SHALL NOT 改变滚动键保留判定；同步本身不产生消息，并须按新布局的缩放/原点、原子层叠、包含块与条件固定重新生成最终几何。

#### Scenario: 缩放变化不改变滚动键存活

- **WHEN** 同步后容器 A 仍为 y=`Scroll` 且获得 `scale(2)`，容器 B 改为仅 `Clip`，并存在固定后代
- **THEN** A 的 `source_path` 键保留且偏移按新范围钳制，B 的键移除；同步无消息，随后查询消费按 A 的缩放与条件固定重算的最终几何

#### Scenario: 原点单独声明不保留滚动键

- **WHEN** 节点由可滚动改为仅 `Hidden` 且仍带 `scale(2)` 与 `transform-origin`
- **THEN** 因两轴均不可滚动，旧滚动键仍被移除，原点声明不使其保持可滚动身份

### Requirement: 逐轴溢出数值安全、条件固定与双后端一致（版本 1.15）
Translate 非有限分量 SHALL 归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`；Scale 非有限分量归 `1.0`、有限极值钳制到安全上限；原点非有限分量归 `0.0`、有限极值钳制到安全上限；裁剪边距非有限/负值归零并钳制正极值。中间累计使用 `f64`，最终公开字段有限、负零归零、宽高非负，重复布局逐项一致且无 panic。五变体、缺省变换/零平移/无缩放基线保持兼容；缩放裁剪、条件固定与原子上下文场景 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 一致消费；工作区保持无新增依赖、无 `unsafe`、无动态引擎、JIT 或 tracing GC。

#### Scenario: 极端混合轴、缩放与条件固定重复布局一致

- **WHEN** 对含零视口、非有限/极端滚动、Translate、Scale、原点、逐轴裁剪边距与嵌套固定的视图连续布局两次
- **THEN** 两次全部字段、范围、偏移、几何、裁剪、层叠与显示命令逐项相同且全部有限

#### Scenario: 双后端一致且无 transform 基线不回归

- **WHEN** CPU 与 GPU 消费含混合轴、缩放裁剪、Clip 边距、条件固定与原子上下文的同一 `DisplayList`，并回归无变换基线
- **THEN** 两后端在既有容差内一致，缺省基线不回归且依赖/安全红线保持

### Requirement: 文档与验证证据记录版本 1.15 逐轴溢出边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 `1.15`，如实记录 Translate/Scale/原点、逐轴裁剪、先扩展后缩放边距、滚轮/同步、条件固定与双后端验证结果，并移除 Scale/transform-origin 未实现等过期说明，保留 `rotate`、`skew`、多函数、百分比/calc、三维、通用仿射、滚动条与增量布局等非目标。

#### Scenario: 逐轴溢出文档与 1.15 证据一致

- **WHEN** 实现后核对文档、规格与实际验证结果
- **THEN** 文档一致说明 1.15 逐轴溢出与缩放边界、真实命令结果和剩余非目标
