# layout-per-axis-overflow Specification

## Purpose
定义 rgui 的逐轴溢出基础：公开 `overflow_x` / `overflow_y` 样式与布局字段、编译期与级联覆盖顺序、逐轴裁剪与滚动语义、逐轴滚轮祖先选择、同步存活规则、含受限静态 `translate` 最终视觉几何的数值安全及版本 `1.13` 文档证据。

## MODIFIED Requirements

### Requirement: Style 与 LayoutNode 公开逐轴 Overflow 字段

系统 SHALL 在 `rgui_lang::Style` 公开 `overflow_x: Option<Overflow>`、`overflow_y: Option<Overflow>` 与 `overflow_clip_margin: Option<f32>`，缺省均为 `None`；并 SHALL 在 `LayoutNode` 公开权威字段 `overflow_x: Overflow`、`overflow_y: Overflow` 与归一化 `overflow_clip_margin: f32`，边距缺省为 `0.0`。系统 SHALL 保留 `Style.overflow`、`LayoutNode.overflow`、`ScrollOffset` 与既有布局入口签名。`LayoutNode.overflow` SHALL 仅作为确定性保守聚合投影，按 `Visible < Clip < Hidden < Auto < Scroll` 选择两轴较强值，所有布局、裁剪、滚动、显示、命中与运行时逻辑 SHALL 只读逐轴字段。

#### Scenario: 默认样式与单值 shorthand 保持兼容
- **WHEN** 调用方查询 `Style::default()`，并分别只设置 `overflow: Some(Visible)`、`overflow: Some(Clip)`、`overflow: Some(Hidden)`、`overflow: Some(Scroll)` 或 `overflow: Some(Auto)` 构造布局与读取节点
- **THEN** 缺省节点两轴均为 `Visible`、裁剪边距为 `None` 与 `0.0` 且兼容投影为 `Visible`；只设置单值 shorthand 时两轴与兼容投影均为该值，既有单值 API 调用保持兼容

#### Scenario: 混合轴公开字段与兼容投影
- **WHEN** 布局节点解析出 `overflow_x = Visible`、`overflow_y = Scroll`，或 `overflow_x = Hidden`、`overflow_y = Visible`，或 `overflow_x = Clip`、`overflow_y = Hidden`
- **THEN** `LayoutNode.overflow_x`/`overflow_y` 精确保存两个轴值，兼容投影按 `Visible < Clip < Hidden < Auto < Scroll` 优先级分别得到 `Scroll`、`Hidden` 与 `Hidden`，布局行为读取轴字段而非用投影覆盖

#### Scenario: 默认字段与五变体投影

- **WHEN** 查询默认样式与默认布局节点，并构造两轴为 `Clip`/`Visible`、`Clip`/`Hidden`、`Visible`/`Clip` 与 `Clip`/`Scroll` 的节点
- **THEN** 默认两轴为 `Visible`、裁剪边距为 `None` 与 `0.0`，节点保存精确轴字段，兼容投影依次为 `Clip`、`Hidden`、`Clip` 与 `Scroll`

### Requirement: 单条 Style 的逐轴解析优先级

系统 SHALL 对一条 `Style` 的每个轴独立解析有效值：该轴长属性优先于 `overflow` 简写，简写优先于 `Visible`。`overflow_clip_margin` SHALL 独立于溢出解析并保留该样式声明的 `Option<f32>`，不得被简写覆盖或在解析时重置。

#### Scenario: 轴字段优先于同一样式的简写
- **WHEN** 调用方构造 `Style { overflow: Some(Overflow::Hidden), overflow_x: Some(Overflow::Visible), overflow_y: None, overflow_clip_margin: Some(4.0), .. }`
- **THEN** 解析结果为 `overflow_x = Visible`、`overflow_y = Hidden`，裁剪边距保持 `Some(4.0)`，且不改变其他样式字段或五变体 `Overflow` 的公开变体与 trait

#### Scenario: 轴字段与边距独立解析

- **WHEN** 调用方构造 `Style`，同时设置 `overflow: Some(Overflow::Hidden)`、`overflow_x: Some(Overflow::Clip)`、`overflow_clip_margin: Some(6.0)` 且 `overflow_y: None`
- **THEN** 解析结果为 x=`Clip`、y=`Hidden`，裁剪边距仍为 `Some(6.0)`，其他样式字段不变

### Requirement: 跨规则级联按声明顺序覆盖两轴

`Style::apply_over` SHALL 按规则顺序合并逐轴溢出：后规则只声明轴字段时只覆盖对应轴，后规则声明 `overflow` 简写时覆盖两轴并重置较早轴值，同条规则内轴字段优先。`None` 字段保留接收方旧值，除非同一后规则的非 `None` 简写正在重置两轴。`overflow_clip_margin` SHALL 独立使用 `other.overflow_clip_margin.or(self.overflow_clip_margin)` 合并，任何溢出声明均不得重置或改写边距。

#### Scenario: 后长属性只覆盖单轴
- **WHEN** 第一条规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`，第二条规则只设置 `overflow_x = Auto`
- **THEN** 合并结果为 x=`Auto`、y=`Hidden`，第二条规则未声明的 y 保持原值，裁剪边距不被溢出合并改写

#### Scenario: 后简写重置较早轴值
- **WHEN** 较早规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`，较晚规则只设置 `overflow = Some(Overflow::Visible)`
- **THEN** 合并后两轴均为 `Visible`，较早的 x=`Scroll` 与 y=`Hidden` 不再泄漏；若较晚规则同时设置 `overflow_y = Some(Overflow::Clip)`，则最终 x=`Visible`、y=`Clip`

#### Scenario: 简写与轴字段顺序覆盖

- **WHEN** 第一条规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`、`overflow_clip_margin = Some(10.0)`，第二条规则设置 `overflow = Some(Visible)`、`overflow_y = Some(Clip)`
- **THEN** 合并结果为 x=`Visible`、y=`Clip`，裁剪边距仍为 `10.0`，较早的 x 轴 `Scroll` 不泄漏

### Requirement: style! 编译期解析逐轴声明并按源码顺序折叠

`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`，并展开为公开 `Style` 字段与 `Some(Overflow::...)` 字面量。`overflow-clip-margin` SHALL 仅接受无符号有限非负裸数字或小写 `px` 后缀并展开为 `Some(f32)`。同规则溢出声明 SHALL 按源码顺序折叠，重复边距声明保留最后一次，不得引入运行期解析。非法输入 SHALL 编译失败并给出对应属性语境诊断。

#### Scenario: 同规则相反声明顺序得到不同结果
- **WHEN** 一条规则依次声明 `overflow: hidden`、`overflow-x: visible`，另一条规则依次声明 `overflow-x: visible`、`overflow: hidden`
- **THEN** 第一条展开为 x=`Visible`、y=`Hidden`，第二条展开为两轴 `Hidden`，结果只由编译期表达式产生

#### Scenario: 拒绝非法逐轴声明
- **WHEN** `style!` 收到 `overflow-x:`、`overflow-y: CLIP`、`overflow-x: SCROLL`、`overflow-y: Auto`、`overflow-x: hidden extra`、负裁剪边距、百分比边距、指数边距或其他未知关键字
- **THEN** 编译失败并给出包含相应属性语境的诊断，不生成可执行样式规则

#### Scenario: 源码顺序折叠与 Clip 语法

- **WHEN** 一条规则依次声明 `overflow: clip`、`overflow-x: visible`，另一条依次声明 `overflow-x: visible`、`overflow: clip`，并声明 `overflow-clip-margin: 8px`
- **THEN** 第一条展开为 x=`Visible`、y=`Clip`，第二条为两轴 `Clip`，裁剪边距均为 `Some(8.0)`

### Requirement: Visible、Hidden、Scroll 与 Auto 按轴独立生效

每个轴 SHALL 独立按 `Visible`、`Clip`、`Hidden`、`Scroll` 与 `Auto` 执行语义。`Visible` 不裁剪不滚动。`Clip` 与 `Hidden` 裁剪非固定后代且不滚动，最大滚动范围为 `0`，但只有 `Clip` 具有静态裁剪身份且是 `overflow_clip_margin` 唯一可扩展的轴。`Scroll` 与 `Auto` 裁剪并允许既有确定性滚动，不应用裁剪边距。任何模式 SHALL NOT 裁剪或移动节点自身。

受限 `transform: translate(...)` SHALL NOT 改变逐轴 `overflow_x`/`overflow_y` 模式、裁剪身份、滚动身份、最大滚动范围、程序化滚动偏移或滚轮偏移；平移数值归一化后 SHALL 只进入最终视觉几何，并由逐轴有效裁剪、显示列表与命中共同消费。

#### Scenario: 单轴滚动另一轴保持可见
- **WHEN** 容器设置 `overflow-x: scroll`、`overflow-y: visible`，其后代分别沿 x 与 y 超出容器最终边框盒
- **THEN** x 轴裁剪并可滚动后代，y 轴不裁剪且不施加 y 偏移；沿 y 超出的部分仍可由显示列表绘制并在命中范围内返回后代

#### Scenario: 单轴隐藏另一轴滚动
- **WHEN** 容器设置 `overflow-x: hidden`、`overflow-y: auto`，传入 `ScrollOffset { x: 25.0, y: 40.0 }`
- **THEN** x 偏移归一化为零且该轴只裁剪，y 轴在自身范围内钳制并滚动，容器自身几何不因自身 overflow 被裁剪或移动

#### Scenario: 五变体混合轴分别生效

- **WHEN** 容器设置 `overflow_x: clip`、`overflow_y: visible` 与 `overflow_clip_margin: 5.0`，另一容器设置 `overflow_x: hidden`、`overflow_y: scroll`
- **THEN** 前者仅 x 轴扩展并裁剪，y 轴保持可见，后者 x 轴裁剪不扩展、y 轴允许滚动与裁剪，两轴互不串扰

#### Scenario: translate 不改变逐轴溢出、滚动范围与偏移
- **WHEN** 对含 x=`Clip`/y=`Scroll` 容器、越界后代及两侧受限 `translate` 的同一视图，分别以零平移和受限平移执行显式滚动布局并传入非零偏移
- **THEN** 两次布局的逐轴溢出模式、滚动身份、滚动范围、钳制后偏移、正常流几何与树关系逐项相同；最终视觉边框盒累计平移，x 轴裁剪与命中均基于平移后的最终几何，y 轴滚动与可见区域不被改写

### Requirement: 逐轴滚动范围、归一化与嵌套累计

每个可滚动轴 SHALL 独立计算最大范围、归一化偏移与嵌套累计，只有 `Scroll` 与 `Auto` 轴贡献或接受滚动偏移。`Clip`、`Hidden` 与 `Visible` 轴的滚动范围和贡献 SHALL 恒为 `0.0`。`Clip` SHALL NOT 进入范围计算、粘性同轴参考或滚动键保留。所有范围与累计 SHALL 使用有限、确定算法和 `f64` 中间精度，并以 `MAX_LAYOUT_EXTENT` 安全钳制。

#### Scenario: 两轴范围与偏移互不影响
- **WHEN** 一个容器仅 y 轴可滚动且内容沿 x 超出边框，调用方分别传入 x=`NaN`、y=`50.0` 与 x=`80.0`、y=`-5.0`
- **THEN** 第一组得到 x=`0`、y 在 y 范围钳制，第二组得到 x=`0`、y=`0`；横向内容不产生 x 滚动且纵向偏移不改变 x 最终位置

#### Scenario: 嵌套滚动按轴累计
- **WHEN** 外层仅 x 可滚动、内层仅 y 可滚动，二者分别持有非零偏移，且内部包含相对、绝对、粘性与 `Clip` 后代
- **THEN** 最终视觉几何同时累计外层 x 偏移与内层 y 偏移，各容器自身不因自己的偏移移动，固定子树隔离两轴累计，`Clip` 轴偏移贡献为零，正常流与父子/来源关系保持不变

#### Scenario: 混合轴范围与 Clip 零滚动

- **WHEN** 嵌套容器分别设置 `Clip`/`Scroll`、`Auto`/`Hidden` 与 `Visible`/`Auto`，并提供两轴非零偏移
- **THEN** 只有对应 `Scroll`/`Auto` 轴累计钳制偏移，`Clip`、`Hidden` 与 `Visible` 轴偏移贡献为零，重复布局范围与几何相同

### Requirement: 逐轴有效裁剪合成单个 clip_rect

系统 SHALL 对每个轴独立应用祖先裁剪，`Clip` 轴先将最终视觉边框盒向两端扩展归一化裁剪边距，其他非 `Visible` 轴不扩展，`Visible` 轴保留继承区间。最终逐轴交集 SHALL 合成公开唯一的 `Rect` 型 `clip_rect`，任一轴无正面积时归一化为确定空矩形并将节点 `visible` 设为 `false`。显示与命中 SHALL 只消费该最终 `clip_rect`，不得再次应用 `Clip` 或边距。

祖先逐轴裁剪区间 SHALL 基于包含受限 `translate`、滚动、相对与粘性位移的最终视觉边框盒计算；进入固定节点时祖先 `translate` 与继承裁剪 SHALL 重置并保留固定节点自身 `translate`，嵌套固定节点再次重置。

#### Scenario: 单轴裁剪不误裁另一轴
- **WHEN** 一个 `overflow-x: clip`、`overflow-y: visible` 的祖先边框盒为 `(20, 0, 40, 50)` 且裁剪边距为 `0.0`，视口为 `(0, 0, 120, 80)`，后代边框盒为 `(70, 10, 30, 20)`
- **THEN** 后代只在 x 轴与祖先相交得到 x 区间 `[70, 80)`，y 区间仍来自视口 `[10, 30)`，`clip_rect` 为 `(70, 10, 10, 20)`，其 y 轴不被祖先的 `[0, 50)` 误裁

#### Scenario: 两轴裁剪与空交集
- **WHEN** 路径上两个祖先分别在 x 与 y 轴裁剪，另一场景中后代在唯一被裁剪轴上完全位于边框盒外，或有效 `clip_rect` 与后代最终边框盒无正面积交集
- **THEN** 前者分别累计 x/y 区间并合成一个 `clip_rect`，显示命令裁剪与命中使用同一矩形；后者归一化为确定空交集、节点 `visible = false`、不生成绘制命令且不可命中

#### Scenario: Clip 与 Hidden 混合轴合成单一裁剪

- **WHEN** 路径上祖先 A 设置 `overflow_x: clip`、`overflow_y: visible` 与边距 `6.0`，祖先 B 设置 `overflow_x: hidden`、`overflow_y: hidden`，节点位于两祖先边界之间
- **THEN** x 区间先按 B 的隐藏边框盒与 A 的扩展区间求交，y 区间仅按 B 的隐藏边框盒求交，结果合成为单个 `clip_rect`，显示与命中使用同一矩形

#### Scenario: 平移后的逐轴裁剪与固定边界重置
- **WHEN** 带受限 `translate`、x=`Clip`/y=`Visible` 与裁剪边距的祖先包含普通后代和固定后代，普通后代与固定后代分别通过滚动或自身 `translate` 移动，固定后代内部再包含嵌套固定节点
- **THEN** 普通后代按祖先平移后的最终边框盒与自身最终几何进行 x 轴裁剪，y 轴保持继承区间；固定后代不累计祖先平移或裁剪并保留自身平移，仅受目标视口与自身裁剪约束；嵌套固定节点再次重置祖先累计，显示与命中均只消费最终 `clip_rect`

### Requirement: 滚轮按增量分量独立查找可滚动祖先

`InputEvent::Wheel` SHALL 先校验位置与增量四个分量全部有限，任一非有限时整个事件无效。有效事件 SHALL 分别沿目标父链为 `delta.x` 与 `delta.y` 查找最近且对应轴为 `Scroll` 或 `Auto` 的祖先，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 被选中。存在祖先的轴 SHALL 按 `source_path` 累加、钳制并重算布局，一个轴无祖先不得阻止另一轴更新。`Wheel` SHALL 始终返回空消息且不改变焦点或按下次态。

#### Scenario: 横向与纵向分别滚动不同祖先
- **WHEN** 当前布局中目标的后代路径上有祖先 A 仅 x 可滚动、祖先 B 仅 y 可滚动，并有 `Clip` 祖先位于路径中，向目标派发有限 `Wheel { position, delta: (12, 30) }`
- **THEN** x 增量跳过 `Clip` 并作用于最近 x 可滚动祖先 A，y 增量作用于最近 y 可滚动祖先 B，两者按各自 `source_path` 保存并钳制，布局重算反映两处滚动结果，返回空消息且焦点/按下状态不变

#### Scenario: 无效事件保持全部状态
- **WHEN** 派发任一坐标为 `NaN`/无穷的 `Wheel`、向视口空白处派发有限 `Wheel`，或派发仅有一个轴可滚动而另一轴仅有 `Clip`/`Hidden`/`Visible` 祖先后代的有限 `Wheel`
- **THEN** 非有限与无命中事件不改变偏移、布局、焦点或按下次态；部分轴可滚动的事件仅更新有祖先的轴，另一轴保持不变且不 panic

#### Scenario: Clip 与 Scroll 混合路径仅滚动可滚动轴

- **WHEN** 目标父链上 A 仅 x 轴为 `Clip`、B 仅 x 轴为 `Scroll`、C 仅 y 轴为 `Auto`，派发有限 `Wheel { delta: (12, 30) }`
- **THEN** x 增量跳过 A 并更新最近的 B，y 增量更新 C，两轴按各自 `source_path` 与范围钳制，返回空消息且焦点与按下次态不变

### Requirement: sync 保留任一轴仍可滚动的 source_path 键

`InteractionRuntime::sync` SHALL 以稳定 `source_path` 检查滚动状态：仅当新视图中节点存在且 `overflow_x` 或 `overflow_y` 至少一轴为 `Scroll`/`Auto` 时保留该键，并按新范围逐轴重新钳制，不可滚动轴归零。改为仅 `Clip`、`Hidden`、`Visible` 或节点消失时 SHALL 移除该键。同步 SHALL NOT 使用旧 `LayoutNodeId` 作为滚动键，且本身不产生消息。

#### Scenario: 保留部分可滚动键并清理不可滚动键
- **WHEN** 运行时持有容器 A 的两轴偏移、容器 B 的偏移，同步后 A 仅 y 轴仍为 `Scroll`、B 改为两轴均 `Hidden` 或 `Clip`、C 从视图移除
- **THEN** A 的 `source_path` 键被保留，y 偏移按新范围重新钳制而 x 归零；B 与 C 的键被移除，同步返回空消息

#### Scenario: 保留滚动键并清理 Clip 键

- **WHEN** 同步后容器 A 仅 y 轴仍为 `Auto`、容器 B 改为两轴均为 `Clip`、容器 C 从视图移除
- **THEN** A 的 `source_path` 键保留并重新钳制 y 偏移而 x 归零，B 与 C 的键被移除，同步返回空消息

### Requirement: 数值安全、兼容性与双后端一致

系统 SHALL 对五变体逐轴语义、滚动范围、偏移、裁剪边距归一化、区间两端扩展、交集、受限 `translate` 累计与可见性使用有限、确定且无 panic 的算法。负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到 `MAX_LAYOUT_EXTENT`；程序化 `Transform::Translate` 的 `NaN` 与正负无穷 SHALL 按既有 `normalize_signed` 规则归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，累计 SHALL 使用 `f64` 中间精度，公开坐标保持有限且 `-0.0` 归零，矩形宽高非负且 `content_box` 不越出 `border_box`。既有五变体兼容语义、缺省样式与零偏移零边距零平移基线 SHALL 保持兼容。含 `Clip`、裁剪边距、混合轴与受限 `translate` 的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端在既有容差内一致消费。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端混合轴场景有限且可重现
- **WHEN** 对含零视口、极端/非有限 offset、受限/非有限 `translate`、五变体混合轴、多层逐轴裁剪与滚动、`Clip` 边距、粘性、固定、极大 padding/min/max 的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、来源路径、正常流/最终几何、`overflow_x/y`、`translate`、`clip_rect`、可见性、层叠顺序与显示命令逐项相同，所有数值有限且无 panic

#### Scenario: 逐轴场景 CPU/GPU 一致
- **WHEN** 分别使用 CPU 与 GPU 后端渲染包含单轴裁剪、`Clip` 扩展区间、单轴滚动、嵌套不同轴滚动、逐轴粘性、固定隔离与受限 `translate` 的同一场景
- **THEN** 两后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，五变体兼容基线与零平移基线不回归

#### Scenario: 极端裁剪边距与混合轴有限可重现

- **WHEN** 对含零视口、负值、非有限或极大裁剪边距、受限/非有限 `translate`、五变体混合轴、嵌套裁剪、粘性与固定子树的视图连续执行两次布局
- **THEN** 两次节点、几何、溢出、平移、边距、裁剪、可见性与显示命令逐项相同，所有数值有限且无 panic

#### Scenario: 混合轴与 Clip 场景 CPU/GPU 一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含五变体混合轴、受限 `translate`、`Clip` 扩展区间、滚动、粘性与固定隔离的同一显示列表
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，五变体兼容基线与零平移基线不回归

### Requirement: 文档与验证证据记录逐轴溢出迭代边界

实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`overflow_clip_margin` 级联与基础语法、五变体聚合优先级、逐轴 `Clip` 扩展与非滚动身份、逐轴滚轮与同步、受限静态 `translate` 的最终视觉累计及逐轴裁剪与命中集成、版本 `1.13`、实际验证命令与结果。文档 SHALL NOT 再把 `overflow: clip`、基础裁剪边距或受限静态 `translate` 描述为未实现，也不得声称已实现完整 CSS 溢出系统、滚动条、惯性/吸附、滚动事件、完整 CSS scroll coupling、完整 CSS `transform`（旋转、缩放、倾斜、transform-origin、多函数 transform list、百分比/calc、完整 transform 包含块与层叠上下文）、grid、`clip-path`、圆角裁剪或增量布局。

#### Scenario: 文档与实际能力一致
- **WHEN** 实现完成后核对语言、几何、架构、蓝图、成熟度/版本表和验证记录
- **THEN** 文档一致说明五变体逐轴溢出、`overflow_clip_margin` 基础、逐轴滚动与裁剪、逐轴粘性/固定/滚轮/同步语义、受限静态 `translate` 的最终视觉与裁剪命中边界、版本 `1.13`、可复现验证数字与双后端证据，并清除已归档滚动变更的过期 active 声明

#### Scenario: 逐轴溢出文档与真实证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明五变体、独立边距级联、仅 `Clip` 轴扩展、非滚动身份、逐轴滚轮与同步规则、受限静态 `translate` 不改写逐轴溢出/滚动且进入最终裁剪与命中、版本 `1.13` 与真实测试结果，不再保留 `overflow: clip` 或基础 `translate` 未实现声明
