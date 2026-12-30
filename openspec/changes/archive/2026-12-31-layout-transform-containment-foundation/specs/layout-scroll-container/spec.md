## REMOVED Requirements

### Requirement: Overflow 扩展为四变体并保持样式级联
**Reason**: 公开模型保持五变体级联，但版本 `1.14` 还需保留独立有效 `Style.transform` 存在性，且显式零平移不得因归一化平移为零而被折叠为缺省。
**Migration**: 改用下方“五变体 Overflow 公开类型与逐轴级联（版本 1.14）”。

### Requirement: style! 编译期接受 overflow 四个关键字
**Reason**: 宏的五变体溢出语法保持不变，但需同时确认其显式零平移展开为可区分的 `Some(Transform::Translate { .. })`，用于 1.14 包含块与层叠判定。
**Migration**: 改用下方“style! 编译期五关键字溢出与有效 transform 映射（版本 1.14）”。

### Requirement: ScrollOffset 公开类型与确定性归一化
**Reason**: 归一化规则不变，但需明确有效 `transform` 不参与滚动偏移归一化，也不改写逐轴可滚动身份与范围。
**Migration**: 改用下方“ScrollOffset 公开类型与逐轴确定性归一化（版本 1.14）”。

### Requirement: compute_layout 兼容且滚动偏移使用确定性显式入口
**Reason**: 入口签名保持兼容，但布局内部现需传递最近有效 `transform` 祖先信息，且不得以公开零平移推断缺省。
**Migration**: 改用下方“compute_layout 兼容入口与显式滚动布局确定性（版本 1.14）”。

### Requirement: Hidden、Scroll 与 Auto 的滚动容器语义和范围
**Reason**: `overflow` 本身不创建层叠上下文，固定后代仅在无有效 `transform` 祖先时重置裁剪；有效 `transform` 不得改变滚动身份与范围。
**Migration**: 改用下方“Scroll/Auto 滚动身份、Clip 非滚动与有效 transform 独立（版本 1.14）”。

### Requirement: 滚动偏移仅进入最终几何并保持布局不变量
**Reason**: 滚动偏移仍只进入最终视觉，但有效 `transform` 现在会改变包含块候选与层叠上下文；需明确其不改变正常流、滚动范围/偏移或粘性输入，且显式零平移仍有效。
**Migration**: 改用下方“滚动偏移仅进入最终几何且布局与 transform 上下文分层（版本 1.14）”。

### Requirement: 滚动容器内粘性定位按滚动后几何求解
**Reason**: 粘性求解输入继续排除 `translate`，但固定条件隔离和有效 `transform` 祖先包含块必须与滚动后最终几何组合而非无条件重置。
**Migration**: 改用下方“滚动容器内粘性求解与有效 transform 条件固定组合（版本 1.14）”。

### Requirement: 固定节点及固定子树隔离祖先滚动
**Reason**: 固定节点现优先取最近有效 `transform` 祖先的 `content_box` 为包含块；仅无有效 `transform` 祖先时才隔离祖先滚动、视觉累计与裁剪。
**Migration**: 改用下方“固定节点在无有效 transform 祖先时隔离祖先滚动（版本 1.14）”。

### Requirement: 调度最终几何统一驱动滚动后的裁剪、显示与命中
**Reason**: 最终调度还需遵循有效 `transform` 的绝对/固定包含块、`Auto` 原子层叠上下文及条件固定路径，且显示与命中不得重新推断 `transform` 存在性。
**Migration**: 改用下方“最终几何统一驱动滚动、条件固定、原子层叠显示与命中（版本 1.14）”。

### Requirement: 滚动布局保持有限确定、双后端一致与架构红线
**Reason**: 兼容性与数值边界现在必须区分无有效 `transform` 基线、显式零平移、有效 `transform` 上下文/包含块及条件固定路径。
**Migration**: 改用下方“滚动布局数值安全、条件固定、双后端一致与架构红线（版本 1.14）”。

### Requirement: 交互运行时滚轮事件按 source_path 更新滚动并跨同步保持
**Reason**: 滚轮和同步仍只识别 `Scroll`/`Auto`，但目标解析、层叠和条件固定裁剪必须消费 1.14 最终布局结果，且不得重新推断或重算 `transform`。
**Migration**: 改用下方“交互运行时滚轮与同步消费 1.14 条件固定与原子层叠结果（版本 1.14）”。

### Requirement: 文档与验证证据记录滚动容器迭代边界
**Reason**: 文档必须升级至版本 `1.14`，移除固定始终视口包含、始终逃逸祖先滚动/裁剪及 `transform` 不参与包含块或层叠上下文的过期声明。
**Migration**: 改用下方“文档与验证证据记录版本 1.14 滚动容器边界”。

## ADDED Requirements

### Requirement: 五变体 Overflow 公开类型与逐轴级联（版本 1.14）
系统 SHALL 在 `rgui_lang` 公开 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 并由根模块重导出，`Overflow` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保留 `overflow`、`overflow_x`、`overflow_y` 并公开 `overflow_clip_margin: Option<f32>`，缺省均为 `None`。逐轴解析、跨规则覆盖与同规则轴字段优先 SHALL 保持既有顺序，`overflow_clip_margin` SHALL 独立执行 `other.field.or(self.field)`，任何溢出声明均不得重置该边距。`Style.transform` SHALL 保持独立逐字段级联并保留原始 `Option` 存在性；显式 `Transform::Translate { x: 0.0, y: 0.0 }` 与 `None` 在归一化后仍须可区分，溢出级联不得改写或折叠 `transform`。

#### Scenario: 五变体、逐轴覆盖与边距独立

- **WHEN** 从 `rgui_lang` 根模块导入并匹配五个 `Overflow` 变体，依次合并 `overflow` 简写、`overflow_x`/`overflow_y` 与 `overflow_clip_margin`，同时保留显式 `translate(0, 0)`
- **THEN** 五个变体可复制、比较和匹配，轴长属性优先于同规则简写，后简写重置两轴、后长属性只覆盖对应轴，边距只由后规则非 `None` 值覆盖且不被溢出改写，`transform` 原值与存在性不被改写

#### Scenario: 显式 transform 与缺省在级联后保持区分

- **WHEN** 基础样式分别使用 `transform: None` 与显式 `translate(0, 0)`，再应用仅含溢出与边距的覆盖规则
- **THEN** 两者溢出字段与边距合并结果相同，但前者 `transform` 仍为 `None`、后者仍为 `Some(Translate { x: 0.0, y: 0.0 })`，不得根据归一化零值统一折叠

### Requirement: style! 编译期五关键字溢出与有效 transform 映射（版本 1.14）
`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`，并接受仅含无符号有限非负裸数字或小写 `px` 后缀的 `overflow-clip-margin`。声明 SHALL 直接展开为 `Style` 字段与枚举字面量，同一规则内溢出声明按源码顺序折叠，边距重复声明保留最后一次，不得引入运行期解析。`style!` 的合法 `transform: translate(...)` SHALL 继续展开为 `Some(Transform::Translate { .. })`，显式 `translate(0, 0)`、单参数零平移与 `-0.0` 归一化均不得折叠为 `None`。非法或畸形声明 SHALL 编译失败并给出对应属性语境诊断，本轮不扩展 `transform` 语法。

#### Scenario: 五关键字与边距按源码顺序折叠

- **WHEN** 在 `style!` 中声明五个溢出关键字、`overflow-clip-margin: 6px`，并依次覆盖 `overflow: hidden` 与 `overflow-x: visible`，另在另一规则声明 `transform: translate(0, 0)`
- **THEN** 宏展开为对应 `Some(Overflow::...)` 与 `Some(6.0)` 字面量，溢出轴折叠仅由源码顺序决定，`transform` 展开为 `Some(Transform::Translate { x: 0.0, y: 0.0 })`，不生成运行期解析

#### Scenario: 畸形溢出、边距与非法 transform 编译失败

- **WHEN** `style!` 收到空溢出值、错误大小写、额外 token、负值/百分比/指数/非有限边距，或收到 `rotate`、`scale`、百分比、`calc`、多函数 `transform`
- **THEN** 编译失败并给出对应溢出、`overflow-clip-margin` 或 `transform` 属性语境诊断，不生成可执行样式规则

### Requirement: ScrollOffset 公开类型与逐轴确定性归一化（版本 1.14）
系统 SHALL 在 `rgui_lang` 公开 `ScrollOffset { pub x: f32, pub y: f32 }` 并由根模块重导出，结构 SHALL 支持 `Debug + Clone + Copy + PartialEq + Default`，默认值为 `(0.0, 0.0)`。每个轴 SHALL 独立按确定顺序归一化：非有限值归一化为 `0.0`，负有限值钳制为 `0.0`，正有限值先钳制到 `MAX_LAYOUT_EXTENT`，再钳制到对应容器该轴的最大滚动范围 `[0, max_scroll]`。归一化与累计 SHALL 使用 `f64` 中间精度，最终分量保持有限、非负且不超过安全上限；一个轴归一化失败或为零 SHALL NOT 阻止另一轴保持独立结果。有效 `Style.transform` 的存在性与归一化平移 SHALL NOT 参与 `ScrollOffset` 归一化或改写各轴上限。

#### Scenario: 逐轴归一化且不受 transform 影响

- **WHEN** 对含显式零平移、非零有限 `translate` 与非有限 `translate` 的同一可滚动容器分别输入 `ScrollOffset { x: NaN, y: 40.0 }`、负值和超过范围的值
- **THEN** x 轴非有限或负值归零，y 轴按非负、安全上限与容器最大范围依次钳制，一个轴结果不阻止另一轴；三种 `transform` 下两轴归一化上限与结果一致

### Requirement: compute_layout 兼容入口与显式滚动布局确定性（版本 1.14）
系统 SHALL 保持 `compute_layout(view, sheet, target)` 的原签名与零滚动偏移语义，并在 `rgui_lang` 公开 `compute_layout_with_scroll_offsets(view, sheet, target, &BTreeMap<Vec<usize>, ScrollOffset>) -> LayoutTree`。滚动偏移映射 SHALL 以稳定 `source_path` 为键，并使用有序 `BTreeMap` 保证确定遍历；映射中不存在的路径、指向两轴均非 `Scroll`/`Auto` 容器的键 SHALL 被忽略，仅部分轴可滚动时 SHALL 仅归一化并应用对应轴而不 panic。相同视图、样式、目标、偏移映射的重复计算 SHALL 产生逐项一致的布局树。两个入口 SHALL 在内部从原始 `Style` 传递最近有效 `transform` 祖先信息，不得从 `LayoutNode.translate == (0.0, 0.0)` 推断缺省；该入口变化不新增公开签名，也不改变滚动映射确定性。

#### Scenario: 兼容入口、显式入口与零平移判定一致

- **WHEN** 分别调用 `compute_layout`、`compute_layout_with_scroll_offsets` 传入空映射，并对含显式 `translate(0, 0)`、非零 `translate`、绝对与固定后代的同一视图重复布局两次
- **THEN** 两个兼容入口在零偏移下逐项一致，重复布局的 `stacking_context`、包含块结果、最终几何、`clip_rect` 与 `stacking_order` 确定相同；显式零平移祖先仍被识别为有效 `transform`，不会因平移为零而丢失候选语义

#### Scenario: 无效键与部分轴滚动被安全处理

- **WHEN** 偏移映射包含不存在路径、仅 `Clip`/`Hidden`/`Visible` 容器键，以及仅一轴为 `Scroll`/`Auto` 的合法键
- **THEN** 无效键被忽略，合法键仅归一化并应用可滚动轴，不可滚动轴归零，布局确定且无 panic

### Requirement: Scroll/Auto 滚动身份、Clip 非滚动与有效 transform 独立（版本 1.14）
每个轴独立解析后，`Scroll` 与 `Auto` SHALL 作为可滚动容器按既有确定性算法计算最大滚动范围与钳制偏移。`Clip` 与 `Hidden` 的最大滚动范围 SHALL 恒为 `0` 且不得施加滚动偏移，其中 `Clip` SHALL NOT 建立滚动容器身份，SHALL NOT 参与滚动范围计算、粘性同轴滚动参考、运行时滚轮祖先选择或 `source_path` 滚动键保留。`Visible` 轴不裁剪且不滚动。节点的任一轴溢出 SHALL NOT 裁剪或移动节点自身。`overflow` 本身 SHALL NOT 创建层叠上下文；有效 `Style.transform` 仅按 1.14 规则触发原子层叠上下文并参与包含块候选，不得改变 `Scroll`/`Auto` 身份、滚动范围、偏移或 `Clip` 非滚动身份。

#### Scenario: 有效 transform 不改变滚动身份与范围

- **WHEN** 对同一容器分别使用缺省 `transform`、显式 `translate(0, 0)` 与非零有限 `transform`，容器各轴分别组合 `Visible`、`Clip`、`Hidden`、`Scroll` 与 `Auto`
- **THEN** 三种 `transform` 下逐轴身份、最大滚动范围、`Clip`/`Hidden` 零范围与不可滚动判定完全一致；有效 `transform` 只改变最终视觉、允许的包含块/层叠结果

#### Scenario: overflow 不建上下文而有效 transform 在 Auto 下原子化

- **WHEN** 两个非根可滚动容器均无整数 `z-index`，一个仅设置 `overflow: scroll|auto`，另一个同时声明显式 `translate(0, 0)`
- **THEN** 前者 `stacking_context = false`，后者 `stacking_context = true` 并作为正常流组中的原子上下文，其内部后代不逃逸到外层排序

### Requirement: 滚动偏移仅进入最终几何且布局与 transform 上下文分层（版本 1.14）
逐轴滚动偏移 SHALL 只进入最终视觉几何阶段，并 SHALL NOT 改变正常流布局输入、节点正常流尺寸、父容器尺寸、兄弟正常流位置、`children` 源顺序、直接父子关系、`source_path`、节点身份、`z_index`、相对/绝对/固定/粘性基础求解结果或绝对定位包含块。`Scroll`/`Auto` 容器自身 SHALL NOT 因自身偏移移动，其正常流、相对、绝对与粘性后代 SHALL 在各可滚动轴上平移对应内容；嵌套滚动容器的偏移 SHALL 逐轴逐层累计。偏移增加时内容 SHALL 向对应负轴方向移动；不可滚动轴的偏移 SHALL 保持零。有效 `Style.transform` SHALL NOT 改变滚动身份、正常流范围、滚动范围、滚动偏移或粘性求解输入；它仅按 1.14 规则影响最近包含块候选、层叠上下文与最终视觉累计。最终视觉累计 SHALL 按祖先滚动、相对位移、粘性视觉位移、祖先与自身 `translate` 的顺序组合；固定节点是否累计这些祖先视觉位移取决于其路径上是否存在有效 `transform` 祖先。相同输入连续布局 SHALL 得到逐项一致的最终几何。

#### Scenario: 滚动偏移与 transform 保持正常流和滚动不变量

- **WHEN** 对同一滚动与定位视图分别添加或移除有效 `transform`（含显式零平移），并改变 `ScrollOffset`
- **THEN** 节点数量、ID、父子关系、`children` 顺序、`source_path`、正常流几何、最大滚动范围、归一化偏移、`z_index` 与粘性求解输入逐项保持不变，仅包含块候选、层叠上下文与最终视觉/裁剪结果按规则变化

#### Scenario: 嵌套滚动累计与外层 transform 祖先

- **WHEN** 两个 `Scroll`/`Auto` 容器嵌套且外层静态祖先具有有效 `transform` 和独立 `content_box`，输入不同的 x/y 偏移并包含绝对与固定后代
- **THEN** 非固定后代按层逐轴累计滚动后叠加相对、粘性与 `translate`；绝对包含块取最近 `Position != Static` 或有效 `transform` 祖先的 `content_box`，固定包含块取最近有效 `transform` 祖先的 `content_box`，滚动偏移本身不改变任一包含块求解

### Requirement: 滚动容器内粘性求解与有效 transform 条件固定组合（版本 1.14）
粘性节点 SHALL 保持完整正常流参与和源树关系，只在最终视觉阶段逐轴求解位移。每个轴 SHALL 独立沿祖先链寻找最近且该轴为 `Scroll`/`Auto` 的容器；找到时使用该容器该轴滚动后的约束视口与正常流几何，未找到时回退目标视口与既有静态规则。`Clip`、`Hidden` 与 `Visible` SHALL NOT 成为同轴滚动参考；祖先 `Clip` 与 `overflow-clip-margin` SHALL NOT 改变参考选择或求解输入。受限 `translate` 与有效 `Style.transform` 存在性 SHALL NOT 改变粘性参考祖先、阈值、约束视口、父内容盒或求解输入，并 SHALL 在粘性视觉位移之后累计进入最终几何。固定节点仅在无有效 `transform` 祖先时重置祖先滚动、相对/粘性视觉位移、继承 `translate` 与裁剪基准；存在有效 `transform` 祖先时以该祖先 `content_box` 为包含块并沿普通路径累计。粘性容器自身使用包含 `translate` 的最终视觉边框盒裁剪符合条件的后代，`Clip` 轴按归一化边距扩展。

#### Scenario: 滚动中粘性求解不受 translate 与 transform 改写

- **WHEN** 同一粘性视图分别使用缺省 `transform`、显式 `translate(0, 0)` 和非零有限 `translate`，祖先含逐轴 `Scroll`/`Auto` 与 `Clip`，输入确定滚动偏移
- **THEN** 三种情况的同轴参考选择、约束视口、父内容盒、合法区间、粘性基础位移与滚动范围逐项相同；`translate` 仅在粘性位移后进入最终视觉几何，有效 `transform` 只按规则参与包含块与层叠结果

#### Scenario: 固定后代在有有效 transform 祖先时不再重置滚动与裁剪

- **WHEN** 滚动与 `Clip`/`Hidden` 祖先路径上存在一个带显式 `translate(0, 0)` 的静态祖先，固定节点位于滚动内容之后并部分越出祖先裁剪区
- **THEN** 固定节点以最近有效 `transform` 祖先 `content_box` 为包含块，沿普通路径累计祖先滚动与视觉位移并受祖先裁剪；若同一路径移除所有有效 `transform`，固定节点才以视口为包含块并重置祖先滚动、视觉累计与裁剪

### Requirement: 固定节点在无有效 transform 祖先时隔离祖先滚动（版本 1.14）
固定节点及其固定子树 SHALL 在路径上不存在任何有效 `Style.transform` 祖先时隔离固定节点之上的祖先两轴滚动、相对与粘性视觉位移及祖先受限 `translate`，并 SHALL 同时隔离祖先的 `Clip`、`Hidden`、`Scroll`、`Auto` 裁剪及 `overflow-clip-margin`；此时包含块为目标视口，进入固定节点时祖先累计视觉位移与两轴裁剪基准 SHALL 重置并保留固定节点自身 `translate` 与逐轴溢出。存在最近有效 `transform` 祖先时，固定节点 SHALL 以该祖先 `content_box` 为包含块，SHALL NOT 重置该祖先及内部路径的滚动、视觉累计与裁剪，最终 `border_box`/`content_box`/`clip_rect` 按普通过程累计祖先滚动、相对、粘性、`translate` 与祖先裁剪后参与可见性、显示与命中。节点自身有效 `transform` 不使其成为自身包含块，但根节点或固定节点自身有效 `transform` SHALL 成为其后代的候选；后续嵌套固定按最近候选重复判定。

#### Scenario: 有无有效 transform 祖先的两条固定路径

- **WHEN** 对结构相同的两个固定视图分别保留与移除滚动/视觉祖先上的显式 `translate(0, 0)`，祖先具有非零滚动与 `overflow: clip`，固定节点位于视口内但祖先裁剪区外
- **THEN** 无有效 `transform` 祖先时固定节点以目标视口为包含块、重置祖先滚动与裁剪并可见可命中；存在有效 `transform` 祖先时固定节点以该祖先 `content_box` 为包含块，累计祖先滚动并受裁剪，位于裁剪区外时不可见且不可命中

#### Scenario: 根与固定节点自身 transform 作为后代候选

- **WHEN** 根节点的 `transform` 有效，或固定节点自身具有显式 `translate(0, 0)`，内部包含绝对与嵌套固定后代
- **THEN** 根或固定节点自身不作为自己的包含块，但作为其后代的最近有效 `transform` 候选；嵌套固定继续按最近候选 `content_box` 判定，不泄漏外层平移

### Requirement: 最终几何统一驱动滚动、条件固定、原子层叠显示与命中（版本 1.14）
布局树 SHALL 在最终视觉阶段按祖先滚动、相对位移、粘性视觉位移、祖先与自身受限 `translate` 的顺序累计最终视觉位移，并按轴应用 `Clip`、`Hidden`、`Scroll`、`Auto` 裁剪：仅 `Clip` 轴扩展归一化裁剪边距，其他非 `Visible` 轴不扩展，`Visible` 轴保留继承区间。最终边框盒 SHALL 包含受限 `translate` 与视觉位移，`clip_rect` SHALL 为唯一公开裁剪几何。根节点始终建立层叠上下文；非根节点仅在整数 `z-index` 或有效 `Style.transform` 时建立上下文，有效 `transform` 且 `z-index: auto` 的上下文作为正常流原子成员参与父级排序，内部负/正常/正后代不得逃逸。`display_list` 与 `hit_test` SHALL 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，不得重新解析样式、重新推断 `transform` 存在性、重新计算 `translate`/粘性、重新扩展边距、再次计算滚动或包含块。

#### Scenario: 条件固定、滚动与原子上下文驱动显示命中

- **WHEN** 一个有效 `transform` 且 `z-index: auto` 的滚动容器内包含负整数、正整数、滚动、粘性与固定后代，外层另有重叠兄弟，并分别查询有、无有效 `transform` 祖先的固定节点显示与命中
- **THEN** 显示与命中均使用同一最终几何、`clip_rect`、`visible` 与原子 `stacking_order`；条件固定路径分别受祖先裁剪或按视口隔离生效，不可见后代无命令且不可命中，外层兄弟不能使内部后代逃逸排序

#### Scenario: 最终阶段不重新解析样式或 transform

- **WHEN** 布局完成后调用 `LayoutTree::display_list` 与 `LayoutTree::hit_test`
- **THEN** 两者只读取布局树快照，不访问原始 `Style`，显式零平移与缺省的差异已固化在 `stacking_context` 与 `stacking_order` 中，显示命令矩形与裁剪和命中所用几何一致

### Requirement: 滚动布局数值安全、条件固定、双后端一致与架构红线（版本 1.14）
系统 SHALL 对滚动范围、偏移归一化、嵌套累计、`Clip` 区间扩展、边距归一化、受限 `translate` 归一化与累计、有效 `transform` 存在性传递、包含块候选、条件固定路径、原子层叠、裁剪交集与最终几何使用有限、确定且无 panic 的算法。非有限或负裁剪边距 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到 `MAX_LAYOUT_EXTENT`；程序化 `Transform::Translate` 的非有限分量 SHALL 按既有 `normalize_signed` 规则归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；中间运算使用 `f64`，公开坐标有限且 `-0.0` 归零，公开宽高非负且 `content_box` 不越出 `border_box`。无有效 `transform` 的既有滚动、固定逃逸、五变体兼容语义、缺省样式与零偏移零边距零平移基线 SHALL 保持兼容；显式零平移可比 1.13 改变层叠上下文而不得改变滚动或正常流。含有效 `transform`、条件固定、原子上下文、`Clip`、边距与受限 `translate` 的布局 SHALL 生成单一 `DisplayList` 供 CPU/GPU 在既有容差内一致消费。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端滚动与条件固定场景重复布局一致

- **WHEN** 对包含零视口、极端/非有限滚动偏移、显式零平移与非有限/极值 `translate`、有效 `transform` 祖先、条件固定、原子上下文、混合轴滚动与 `Clip` 边距的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、来源路径、滚动范围/偏移、包含块结果、正常流/最终几何、`clip_rect`、`visible`、`stacking_context`、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 条件固定与有效 transform 双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含条件固定、有效 `transform`、显式零平移、`Auto` 原子上下文、滚动、粘性与 `Clip` 边距的同一 `DisplayList`，并回归无 `transform` 的既有滚动基线与零偏移基线
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，旧无 `transform` 基线不回归，依赖拓扑与安全红线保持不变

### Requirement: 交互运行时滚轮与同步消费 1.14 条件固定与原子层叠结果（版本 1.14）
`InteractionRuntime` 的 `Wheel` 处理 SHALL 仅在每个轴沿父链选择最近且该轴为 `Scroll` 或 `Auto` 的容器，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 成为滚轮目标。有效输入 SHALL 按稳定 `source_path` 累加、归一化并钳制对应轴偏移，再以显式滚动布局入口重算最终几何。一个轴无滚动祖先不得阻止另一轴更新。`Wheel` SHALL 始终返回空消息且不改变焦点、点击状态或按下次态。`sync` SHALL 仅保留新视图中至少一轴仍为 `Scroll`/`Auto` 的 `source_path` 键，节点改为仅 `Clip`、`Hidden` 与 `Visible` 或消失时 SHALL 移除该键。运行时命中、滚轮目标与焦点复核 SHALL 只消费布局树最终的 `stacking_order`、`border_box`、`clip_rect` 与 `visible`，SHALL NOT 重新读取样式、推断显式零平移或重算包含块/条件固定裁剪；相同事件脚本 SHALL 确定重放同一结果。

#### Scenario: 原子上下文与条件固定决定滚轮和点击目标

- **WHEN** 显式 `translate(0, 0)` 且 `z-index: auto` 的原子上下文与外部重叠节点覆盖同一查询点，并分别派发点击与滚轮；另有两个固定节点分别位于有、无有效 `transform` 祖先的滚动裁剪路径中
- **THEN** 运行时按最终原子 `stacking_order` 与裁剪选择目标和滚动祖先；有有效 `transform` 祖先的固定节点在祖先裁剪区外不命中、区内恢复命中，无候选者按视口隔离命中，所有事件消息顺序稳定

#### Scenario: 同步保留可滚动键并清理 Clip 键

- **WHEN** 同步后容器 A 至少一轴仍为 `Scroll`/`Auto` 且带有效 `transform`，容器 B 改为仅 `Clip`/`Hidden`/`Visible`，容器 C 消失
- **THEN** A 的 `source_path` 键保留并按新范围逐轴重新钳制，B 与 C 的键移除；同步返回空消息，并基于 1.14 最终原子层叠和条件固定几何重算后续事件目标

### Requirement: 文档与验证证据记录版本 1.14 滚动容器边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础子集、仅 `Scroll`/`Auto` 可滚动、逐轴粘性、有效 `Style.transform.is_some()`（含显式零平移）、`Auto` 原子上下文、绝对/固定 `content_box` 候选、固定条件滚动/裁剪隔离、受限静态 `translate` 的最终视觉累计、运行时滚轮与同步规则、版本 `1.14`、实际验证命令与结果。文档 SHALL 移除“固定始终以视口为包含块”“固定始终隔离祖先滚动/裁剪”以及“`transform` 不参与包含块或层叠上下文”等过期声明，不得把本轮描述为完整 CSS 滚动或 `transform` 系统，并继续明确滚动条、惯性/吸附、滚动事件、完整 CSS scroll coupling、`clip-path`、圆角裁剪、完整 CSS `transform`（旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc`、三维）、grid 与增量布局等非目标。

#### Scenario: 滚动文档与真实证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本与验证文档
- **THEN** 文档一致说明 `Clip` 与裁剪边距不建立滚动容器、滚轮与同步只接受 `Scroll`/`Auto`、有效 `transform` 包含块与原子上下文、固定条件隔离、受限 `translate` 不改写滚动且进入最终裁剪与命中、版本 `1.14`，所有测试数字、双后端结果与命令均来自实际运行结果且无过期声明
