## REMOVED Requirements

### Requirement: Style 与 LayoutNode 公开逐轴 Overflow 字段
**Reason**: 版本 `1.14` 还需在不改写逐轴字段的前提下公开并传递有效 `Style.transform` 的存在性，并明确缺省与显式零平移不能因归一化平移为零而合并。
**Migration**: 改用下方“公开逐轴 Overflow 字段并保持 1.14 兼容投影与 transform 存在性”。

### Requirement: 单条 Style 的逐轴解析优先级
**Reason**: 逐轴解析仍需优先于简写，但解析结果必须与独立保留的 `transform` 存在性及裁剪边距互不覆盖。
**Migration**: 改用下方“单条 Style 逐轴解析且边距与 transform 独立（版本 1.14）”。

### Requirement: 跨规则级联按声明顺序覆盖两轴
**Reason**: 跨规则级联在保留逐轴与简写覆盖顺序的同时，必须继续逐字段保留有效 `Style.transform`，不得因溢出合并把显式零平移折叠为缺省。
**Migration**: 改用下方“跨规则逐轴级联保持声明顺序与 transform 存在性（版本 1.14）”。

### Requirement: style! 编译期解析逐轴声明并按源码顺序折叠
**Reason**: 宏的逐轴溢出与边距语法保持不变，但需同时确认 `style!` 生成的显式 `translate(0, 0)` 仍为 `Some(Transform::Translate { .. })` 并参与 1.14 判定。
**Migration**: 改用下方“style! 编译期逐轴溢出折叠并保留显式 transform 存在性（版本 1.14）”。

### Requirement: Visible、Hidden、Scroll 与 Auto 按轴独立生效
**Reason**: 固定后代不再无条件逃逸 `Clip`/`Hidden` 裁剪；只有路径上不存在有效 `Style.transform` 祖先时才维持固定边界隔离，且 `overflow` 本身不建立层叠上下文。
**Migration**: 改用下方“五变体逐轴语义、有效 transform 上下文与条件固定隔离（版本 1.14）”。

### Requirement: 逐轴滚动范围、归一化与嵌套累计
**Reason**: 有效 `transform`（含显式零平移）现在参与包含块与层叠判定，但必须明确继续不改变逐轴滚动范围、身份、偏移与嵌套累计。
**Migration**: 改用下方“逐轴滚动范围、归一化与嵌套累计不读取 transform（版本 1.14）”。

### Requirement: 逐轴有效裁剪合成单个 clip_rect
**Reason**: 祖先裁剪路径现在取决于是否存在有效 `transform` 祖先，且 `Auto` 原子上下文与条件固定路径需与同一最终 `clip_rect`、可见性一起生效。
**Migration**: 改用下方“最终逐轴裁剪、条件固定与有效 transform 祖先合成唯一 clip_rect（版本 1.14）”。

### Requirement: 滚轮按增量分量独立查找可滚动祖先
**Reason**: 滚轮仍只选择 `Scroll`/`Auto` 轴，但目标解析与最终几何消费还必须尊重有效 `transform` 产生的原子层叠顺序和条件固定裁剪。
**Migration**: 改用下方“滚轮逐轴选择可滚动祖先并消费 1.14 最终几何（版本 1.14）”。

### Requirement: sync 保留任一轴仍可滚动的 source_path 键
**Reason**: 同步规则本身保持逐轴可滚动判定，但需与有效 `transform` 不改变滚动身份、显式零平移可区分及条件固定路径的版本 `1.14` 契约一致。
**Migration**: 改用下方“sync 以任一可滚动轴保留 source_path 键（版本 1.14）”。

### Requirement: 数值安全、兼容性与双后端一致
**Reason**: 兼容性基线现在要区分无有效 `transform` 的固定逃逸旧路径与存在有效 `transform` 祖先、根/自身候选及显式零平移的新路径。
**Migration**: 改用下方“逐轴溢出数值安全、条件固定与双后端一致（版本 1.14）”。

### Requirement: 文档与验证证据记录逐轴溢出迭代边界
**Reason**: 文档必须升级至版本 `1.14`，移除“固定始终逃逸祖先裁剪”和“`transform` 不参与包含块或层叠上下文”等过期声明。
**Migration**: 改用下方“文档与验证证据记录版本 1.14 逐轴溢出边界”。

## ADDED Requirements

### Requirement: 公开逐轴 Overflow 字段并保持 1.14 兼容投影与 transform 存在性
系统 SHALL 在 `rgui_lang::Style` 公开 `overflow_x: Option<Overflow>`、`overflow_y: Option<Overflow>` 与 `overflow_clip_margin: Option<f32>`，缺省均为 `None`；并 SHALL 在 `LayoutNode` 公开权威字段 `overflow_x: Overflow`、`overflow_y: Overflow` 与归一化 `overflow_clip_margin: f32`，边距缺省为 `0.0`。系统 SHALL 保留 `Style.overflow`、`LayoutNode.overflow`、`ScrollOffset` 与既有布局入口签名。`LayoutNode.overflow` SHALL 仅作为确定性保守聚合投影，按 `Visible < Clip < Hidden < Auto < Scroll` 选择两轴较强值，所有布局、裁剪、滚动、显示、命中与运行时逻辑 SHALL 只读逐轴字段。有效 `transform` 严格定义为 `Style.transform.is_some()`，包括显式 `Transform::Translate { x: 0.0, y: 0.0 }`；布局内部 SHALL 从原始样式传递最近有效 `transform` 祖先信息，不得以 `LayoutNode.translate == (0.0, 0.0)` 推断缺省，且该存在性不得覆盖或改写任何逐轴溢出字段、裁剪边距或 `z_index`。

#### Scenario: 默认样式、单值兼容与显式零平移可区分

- **WHEN** 调用方查询 `Style::default()`，分别使用单值 `overflow`、逐轴字段与裁剪边距，并对比 `Style.transform = None` 与显式 `Some(Transform::Translate { x: 0.0, y: 0.0 })`
- **THEN** 缺省两轴均为 `Visible`、边距为 `None` 与 `0.0`，兼容投影按五变体优先级确定性生成；逐轴字段保持精确值，显式零平移仍被内部识别为有效 `transform` 且不改写逐轴溢出或边距

#### Scenario: 混合轴精确字段与兼容投影

- **WHEN** 构造 x/y 分别为 `Visible`/`Scroll`、`Hidden`/`Visible`、`Clip`/`Hidden` 与 `Clip`/`Scroll` 的节点，并分别附带缺省与有效 `transform`
- **THEN** 节点精确保存两轴值，兼容投影依次为 `Scroll`、`Hidden`、`Hidden` 与 `Scroll`，所有布局与裁剪行为读取逐轴字段，有效 `transform` 不改变这些结果

### Requirement: 单条 Style 逐轴解析且边距与 transform 独立（版本 1.14）
系统 SHALL 对一条 `Style` 的每个轴独立解析有效值：该轴长属性优先于 `overflow` 简写，简写优先于 `Visible`。`overflow_clip_margin` SHALL 独立于溢出解析并保留该样式声明的 `Option<f32>`，不得被简写覆盖或在解析时重置。`Style.transform` SHALL 独立保留，解析逐轴溢出时不得读取、归零、折叠或重建其 `Option` 存在性，显式零平移与缺省在解析后仍可区分。

#### Scenario: 轴字段优先且边距与 transform 独立

- **WHEN** 构造 `Style { overflow: Some(Overflow::Hidden), overflow_x: Some(Overflow::Visible), overflow_y: None, overflow_clip_margin: Some(4.0), transform: Some(Transform::Translate { x: 0.0, y: 0.0 }), .. }`，并另测 `overflow_x = Clip`、`overflow_clip_margin = Some(6.0)`
- **THEN** 解析结果分别为 x=`Visible`、y=`Hidden` 与 x=`Clip`、y=`Hidden`，边距保持 `Some(4.0)` 与 `Some(6.0)`，显式零平移仍为可识别的有效 `transform`，其他样式字段与五变体 trait 保持不变

### Requirement: 跨规则逐轴级联保持声明顺序与 transform 存在性（版本 1.14）
`Style::apply_over` SHALL 按规则顺序合并逐轴溢出：后规则只声明轴字段时只覆盖对应轴，后规则声明 `overflow` 简写时覆盖两轴并重置较早轴值，同条规则内轴字段优先。`None` 字段保留接收方旧值，除非同一后规则的非 `None` 简写正在重置两轴。`overflow_clip_margin` SHALL 独立使用 `other.overflow_clip_margin.or(self.overflow_clip_margin)` 合并，任何溢出声明均不得重置或改写边距。级联 SHALL 保留 `Style.transform` 的原始 `Option` 存在性，显式零平移不得被后续无 `transform` 的溢出规则折叠为 `None`。

#### Scenario: 后长属性只覆盖单轴并保留 transform 与边距

- **WHEN** 第一条规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`、`overflow_clip_margin = Some(10.0)` 与显式 `translate(0, 0)`，第二条规则只设置 `overflow_x = Auto`
- **THEN** 合并结果为 x=`Auto`、y=`Hidden`，边距仍为 `Some(10.0)`，`transform` 仍为 `Some(Translate { x: 0.0, y: 0.0 })`，其他样式字段不变

#### Scenario: 后简写重置两轴但不改写边距与有效 transform

- **WHEN** 较早规则设置两轴非缺省值与显式非零 `transform`，较晚规则只设置 `overflow = Some(Overflow::Visible)`，并在另一路径同时设置 `overflow_y = Some(Overflow::Clip)`
- **THEN** 纯简写路径的两轴均为 `Visible`，组合路径为 x=`Visible`、y=`Clip`；边距和 `transform` 保持原值，显式零平移不会被当作缺省或无有效 `transform`

### Requirement: style! 编译期逐轴溢出折叠并保留显式 transform 存在性（版本 1.14）
`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`，并展开为公开 `Style` 字段与 `Some(Overflow::...)` 字面量。`overflow-clip-margin` SHALL 仅接受无符号有限非负裸数字或小写 `px` 后缀并展开为 `Some(f32)`。同规则溢出声明 SHALL 按源码顺序折叠，重复边距声明保留最后一次，不得引入运行期解析。`transform: translate(0, 0)`、单参数零平移与 `-0.0` 归一化 SHALL 仍展开为 `Some(Transform::Translate { x: 0.0, y: 0.0 })`，不得与未声明 `transform` 的 `None` 合并。非法逐轴溢出、边距或非法 `transform` 输入 SHALL 编译失败并给出对应属性语境诊断，且不扩展 `transform` 语法。

#### Scenario: 逐轴声明按源码顺序折叠并保留零平移

- **WHEN** 在 `style!` 中依次声明 `overflow: hidden`、`overflow-x: visible`，另一条声明 `overflow-x: visible`、`overflow: hidden`，第三条声明 `overflow-x: scroll`、`overflow-y: auto` 与 `transform: translate(0, 0)`
- **THEN** 三条分别展开为 x=`Visible`/y=`Hidden`、两轴 `Hidden`、x=`Scroll`/y=`Auto`；第三条同时展开为 `Some(Transform::Translate { x: 0.0, y: 0.0 })`，不生成运行期解析

#### Scenario: 非法溢出、边距或 transform 声明失败

- **WHEN** `style!` 收到空 `overflow` 值、错误大小写、额外 token、负值/百分比/指数/非有限裁剪边距，或收到 `rotate`、`scale`、百分比、`calc`、多函数列表与畸形 `translate`
- **THEN** 编译失败并给出对应 `overflow`、`overflow-clip-margin` 或 `transform` 属性语境诊断，不生成可执行规则

### Requirement: 五变体逐轴语义、有效 transform 上下文与条件固定隔离（版本 1.14）
每个轴 SHALL 独立按 `Visible`、`Clip`、`Hidden`、`Scroll` 与 `Auto` 执行语义。`Visible` 不裁剪不滚动。`Clip` 与 `Hidden` 裁剪符合条件的非固定后代且不滚动，最大滚动范围为 `0`，但只有 `Clip` 具有静态裁剪身份且是 `overflow_clip_margin` 唯一可扩展的轴。`Scroll` 与 `Auto` 裁剪并允许既有确定性滚动，不应用裁剪边距。任何模式 SHALL NOT 裁剪或移动节点自身。`overflow` 本身 SHALL NOT 创建层叠上下文；根节点始终为上下文，非根节点仅在归一化 `z_index == ZIndex::Integer(_)` 或有效 `Style.transform` 时建立上下文，有效 `transform` 且 `z-index: auto` 的上下文 SHALL 作为正常流原子上下文。固定节点及其固定子树仅在路径上不存在有效 `Style.transform` 祖先时逃逸祖先 `Clip`/`Hidden` 裁剪并以目标视口为包含块；存在有效 `transform` 祖先时 SHALL 以最近候选祖先的 `content_box` 为包含块并沿普通路径受祖先裁剪约束。受限 `transform: translate(...)` SHALL NOT 改变逐轴溢出模式、滚动身份、滚动范围、滚动偏移、滚轮偏移或正常流，归一化后只进入最终视觉几何、允许的包含块/层叠判定与裁剪/命中。

#### Scenario: 五变体逐轴裁剪与固定条件路径

- **WHEN** 同一固定节点分别位于仅设置 `Clip`/`Hidden` 且无有效 `transform` 的普通祖先内，以及设置显式 `translate(0, 0)` 且 `overflow: hidden` 的静态祖先内；前者祖先裁剪区外但在视口内，后者祖先 `content_box` 为 `(20, 30, 100, 80)` 且固定节点部分越界
- **THEN** 无有效 `transform` 祖先时固定节点重置两轴裁剪基准、以视口为包含块并保持可见可命中；存在有效 `transform` 祖先时固定节点以该祖先 `content_box` 为包含块，沿普通路径受祖先 `Hidden` 裁剪且越界部分无命令、不可命中

#### Scenario: overflow 本身不建上下文而有效 transform 建立原子上下文

- **WHEN** 两个非根节点均无整数 `z-index`，分别仅设置 `overflow: clip|hidden|scroll|auto` 与相同溢出加显式 `translate(0, 0)`
- **THEN** 无 `transform` 节点 `stacking_context = false`，有效 `transform` 节点 `stacking_context = true` 并作为原子正常流上下文，内部负/正常/正后代不逃逸外层排序

### Requirement: 逐轴滚动范围、归一化与嵌套累计不读取 transform（版本 1.14）
每个可滚动轴 SHALL 独立计算最大范围、归一化偏移与嵌套累计，只有 `Scroll` 与 `Auto` 轴贡献或接受滚动偏移。`Clip`、`Hidden` 与 `Visible` 轴的滚动范围和贡献 SHALL 恒为 `0.0`。`Clip` SHALL NOT 进入范围计算、粘性同轴参考或滚动键保留。所有范围与累计 SHALL 使用有限、确定算法和 `f64` 中间精度，并以 `MAX_LAYOUT_EXTENT` 安全钳制。有效 `Style.transform` 的存在性与归一化平移 SHALL NOT 改变任何轴的最大滚动范围、滚动容器身份、偏移归一化或嵌套累计；`LayoutNode.translate` 为零不得被用于推断是否跳过包含块或层叠上下文判定。

#### Scenario: 显式零平移与非零平移不改变滚动范围与身份

- **WHEN** 对同一可滚动容器分别使用缺省 `transform`、显式 `translate(0, 0)` 与有限非零 `translate`，传入相同 `ScrollOffset` 并执行嵌套布局
- **THEN** 三种情况的 `overflow_x`/`overflow_y`、最大滚动范围、归一化偏移、嵌套累计与 `Clip` 非滚动身份逐项相同，只有最终几何、包含块或层叠上下文结果按 1.14 规则变化

#### Scenario: 固定点不启动滚动累计

- **WHEN** `Scroll`/`Auto` 祖先位于固定节点路径上，分别构造无有效 `transform` 祖先与存在有效 `transform` 祖先两种布局
- **THEN** 无候选时固定节点隔离祖先滚动贡献；存在候选时固定节点按选定 `content_box` 与普通路径累计祖先滚动，`Scroll`/`Auto` 自身范围与偏移不受固定节点或 `transform` 改写

### Requirement: 最终逐轴裁剪、条件固定与有效 transform 祖先合成唯一 clip_rect（版本 1.14）
系统 SHALL 对每个轴独立应用祖先裁剪，`Clip` 轴先将最终视觉边框盒向两端扩展归一化裁剪边距，其他非 `Visible` 轴不扩展，`Visible` 轴保留继承区间。最终逐轴交集 SHALL 合成公开唯一的 `Rect` 型 `clip_rect`，任一轴无正面积时归一化为确定空矩形并将节点 `visible` 设为 `false`。显示与命中 SHALL 只消费该最终 `clip_rect`，不得再次应用 `Clip` 或边距。祖先逐轴裁剪区间 SHALL 基于包含受限 `translate`、滚动、相对与粘性位移的最终视觉边框盒计算。进入固定节点时，仅当路径上不存在有效 `Style.transform` 祖先才重置祖先继承裁剪与视觉累计并恢复目标视口基准；存在有效 `transform` 祖先时 SHALL 沿普通路径累计并接受祖先裁剪。固定节点始终保留自身平移与逐轴溢出；嵌套固定按最近候选重复判定。有效 `transform` 祖先的 `content_box` 成为绝对/固定包含块或原子上下文时，不改变 `overflow_clip_margin` 只扩展 `Clip` 轴的规则。

#### Scenario: 有效 transform 祖先的 Clip 与固定节点

- **WHEN** 一个有效 `transform` 祖先设置 `overflow: clip` 与 `overflow-clip-margin: 6px`，内部包含部分越界的固定节点，并调用布局、显示与命中
- **THEN** 固定节点以该祖先 `content_box` 为包含块并按普通路径受扩展后的祖先 `Clip` 区间裁剪，扩展区内有命令且可命中，区外无命令且不可命中；祖先自身仍不被裁剪

#### Scenario: 无有效 transform 时固定边界重置

- **WHEN** 固定节点位于多层 `Hidden`/`Clip` 与非零 `translate` 祖先内但整个父链不存在有效 `Style.transform`
- **THEN** 进入固定节点时祖先视觉累计与两轴继承裁剪重置，恢复目标视口裁剪并保留固定节点自身 `translate` 与溢出约束，结果与 1.13 固定逃逸基线一致

### Requirement: 滚轮逐轴选择可滚动祖先并消费 1.14 最终几何（版本 1.14）
`InputEvent::Wheel` SHALL 先校验位置与增量四个分量全部有限，任一非有限时整个事件无效。有效事件 SHALL 分别沿目标父链为 `delta.x` 与 `delta.y` 查找最近且对应轴为 `Scroll` 或 `Auto` 的祖先，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 被选中。存在祖先的轴 SHALL 按 `source_path` 累加、钳制并重算布局，一个轴无祖先不得阻止另一轴更新。`Wheel` SHALL 始终返回空消息且不改变焦点或按下次态。目标解析 SHALL 只消费布局树最终 `stacking_order`、`border_box`、`clip_rect` 与 `visible`，不重新推断 `transform` 存在性或条件固定路径；显式零平移引起的原子层叠排序差异须通过该最终结果生效。

#### Scenario: 两轴独立选择祖先并保持有效 transform 滚动身份

- **WHEN** 目标父链上祖先 A 仅 x 可滚动、祖先 B 仅 y 可滚动，祖先路径同时包含有效 `transform` 与原子 `Auto` 上下文，派发有限 `Wheel { delta: (12, 30) }`
- **THEN** x 增量更新 A、y 增量更新 B，按各自 `source_path` 钳制并重算布局；有效 `transform` 不改变可滚动祖先选择、焦点或按下次态，返回空消息

#### Scenario: 条件固定目标与无效事件

- **WHEN** 两个固定节点分别位于有、无有效 `transform` 祖先的裁剪路径中并被滚轮事件命中，另派发含 `NaN`/无穷位置或增量以及只经过 `Clip`/`Hidden`/`Visible` 路径的事件
- **THEN** 有候选祖先时固定节点只在未裁剪的最终可见区域命中，无候选时按视口隔离结果命中；无效或无滚动祖先事件返回空消息且不改变偏移、布局、焦点或按下次态

### Requirement: sync 以任一可滚动轴保留 source_path 键（版本 1.14）
`InteractionRuntime::sync` SHALL 以稳定 `source_path` 检查滚动状态：仅当新视图中节点存在且 `overflow_x` 或 `overflow_y` 至少一轴为 `Scroll`/`Auto` 时保留该键，并按新范围逐轴重新钳制，不可滚动轴归零。改为仅 `Clip`、`Hidden`、`Visible` 或节点消失时 SHALL 移除该键。同步 SHALL NOT 使用旧 `LayoutNodeId` 作为滚动键，且本身不产生消息。有效 `transform` 的存在性或显式零平移 SHALL NOT 改变滚动键保留判定；同步后布局仍按新的包含块、条件固定与原子层叠规则重新计算最终几何。

#### Scenario: 保留任一轴可滚动键并反映 1.14 最终布局

- **WHEN** 同步后容器 A 保持 x=`Hidden`、y=`Scroll` 且带显式 `translate(0, 0)`，容器 B 两轴均为 `Clip`，容器 C 从视图移除，并存在固定后代
- **THEN** A 的 `source_path` 键保留且 x 偏移归零、y 按新范围钳制，B 与 C 的键移除；同步不产生消息，重新布局按 A 的有效 `transform` 上下文与条件固定路径更新最终几何和层叠

### Requirement: 逐轴溢出数值安全、条件固定与双后端一致（版本 1.14）
系统 SHALL 对五变体逐轴语义、滚动范围、偏移、裁剪边距归一化、区间扩展、交集、受限 `translate` 累计、有效 `transform` 存在性传递、条件固定路径与可见性使用有限、确定且无 panic 的算法。负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到 `MAX_LAYOUT_EXTENT`；程序化 `Transform::Translate` 的非有限分量 SHALL 按既有 `normalize_signed` 规则归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，累计 SHALL 使用 `f64` 中间精度，公开坐标保持有限且 `-0.0` 归零，矩形宽高非负且 `content_box` 不越出 `border_box`。无有效 `transform` 祖先的既有固定逃逸、五变体兼容语义、缺省样式与零偏移零边距零平移基线 SHALL 保持兼容；显式零平移可比 1.13 改变层叠上下文而不得改变正常流几何。含 `Clip`、裁剪边距、混合轴、有效 `transform` 祖先、条件固定与原子上下文的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端在既有容差内一致消费。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端混合轴与条件固定重复布局一致

- **WHEN** 对包含零视口、极端/非有限 offset、非有限与极值 `translate`、显式零平移、五变体混合轴、多层裁剪与滚动、有效 `transform` 祖先、嵌套固定与极大 padding/min/max 的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、来源路径、正常流/最终几何、`overflow_x/y`、`translate`、`clip_rect`、可见性、`stacking_context`、层叠顺序与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 双后端一致且无 transform 固定基线不回归

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含混合轴、`Clip` 边距、有效 `transform`、显式零平移、`Auto` 原子上下文与条件固定的同一 `DisplayList`，并回归无有效 `transform` 的既有视图
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，无有效 `transform` 的旧基线不回归，依赖与安全红线检查通过

### Requirement: 文档与验证证据记录版本 1.14 逐轴溢出边界
实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`overflow-clip-margin` 级联与基础语法、五变体聚合优先级、逐轴 `Clip` 扩展与非滚动身份、逐轴滚轮与同步、受限静态 `translate` 的最终视觉累计、有效 `Style.transform.is_some()`（含显式零平移）、`Auto` 原子上下文、绝对/固定 `content_box` 候选、固定条件隔离、逐轴裁剪与命中集成、版本 `1.14`、实际验证命令与结果。文档 SHALL 移除“固定始终逃逸祖先裁剪”“固定始终以视口为包含块”以及“`transform` 不参与包含块或层叠上下文”等过期声明，不得把本轮描述为完整 CSS 溢出或 `transform` 系统，并保留滚动条、惯性/吸附、滚动事件、完整 CSS scroll coupling、`clip-path`、圆角精确裁剪、完整 CSS `transform`（旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc`、三维）、grid 与增量布局等非目标。

#### Scenario: 逐轴溢出文档与真实证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明五变体、独立边距、逐轴 `Clip`、非滚动身份、逐轴滚轮与同步、有效 `transform` 上下文/包含块、条件固定隔离、最终裁剪/命中、版本 `1.14` 与真实测试结果，无过期未实现或无条件固定逃逸声明
