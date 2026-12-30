# layout-per-axis-overflow Specification

## Purpose
定义 rgui 的逐轴溢出基础：公开 `overflow_x` / `overflow_y` 样式与布局字段、编译期与级联覆盖顺序、逐轴裁剪与滚动语义、逐轴滚轮祖先选择、同步存活规则、数值安全及版本 `1.11` 文档证据。

## ADDED Requirements

### Requirement: Style 与 LayoutNode 公开逐轴 Overflow 字段

系统 SHALL 在 `rgui_lang::Style` 公开 `overflow_x: Option<Overflow>` 与 `overflow_y: Option<Overflow>`，两者缺省为 `None`；并 SHALL 在 `LayoutNode` 公开权威字段 `overflow_x: Overflow` 与 `overflow_y: Overflow`。系统 SHALL 保留 `Style.overflow: Option<Overflow>`、`LayoutNode.overflow: Overflow` 与 `compute_layout`、`compute_layout_with_scroll_offsets`、`ScrollOffset` 的既有签名兼容。`LayoutNode.overflow` SHALL 仅作为确定性的保守聚合投影：两轴相同时取该值，不同时按 `Scroll > Auto > Hidden > Visible` 选择；所有布局、裁剪、滚动、显示、命中与运行时代码 SHALL 读取轴字段作为唯一权威。

#### Scenario: 默认样式与单值 shorthand 保持兼容

- **WHEN** 调用方查询 `Style::default()`，并分别只设置 `overflow: Some(Hidden)`、`overflow: Some(Scroll)` 或 `overflow: Some(Auto)` 构造布局与读取节点
- **THEN** 缺省节点两轴均为 `Visible` 且兼容投影为 `Visible`；只设置单值 shorthand 时两轴与兼容投影均为该值，既有单值 API 调用保持兼容

#### Scenario: 混合轴公开字段与兼容投影

- **WHEN** 布局节点解析出 `overflow_x = Visible`、`overflow_y = Scroll`，或 `overflow_x = Hidden`、`overflow_y = Visible`
- **THEN** `LayoutNode.overflow_x`/`overflow_y` 精确保存两个轴值，兼容投影按保守优先级分别得到 `Scroll` 与 `Hidden`，布局行为读取轴字段而非用投影覆盖

### Requirement: 单条 Style 的逐轴解析优先级

系统 SHALL 对一条 `Style` 的每个轴独立解析有效值：该轴长属性 `overflow_x` / `overflow_y` 优先于 `overflow` 简写，简写优先于 `Visible`。因此同一 `Style` 同时包含轴字段与简写时，轴字段只覆盖对应轴，另一轴继续使用简写；只有简写时两轴相同；全部为 `None` 时两轴为 `Visible`。

#### Scenario: 轴字段优先于同一样式的简写

- **WHEN** 调用方构造 `Style { overflow: Some(Overflow::Hidden), overflow_x: Some(Overflow::Visible), overflow_y: None, .. }`
- **THEN** 解析结果为 `overflow_x = Visible`、`overflow_y = Hidden`，且不改变其他样式字段或 `Overflow` 的公开变体与 trait

### Requirement: 跨规则级联按声明顺序覆盖两轴

`Style::apply_over` SHALL 按规则出现顺序合并逐轴溢出：后规则只声明某轴长属性时，SHALL 只覆盖该轴并保留另一轴既有有效值；后规则声明 `overflow` 简写时，SHALL 覆盖两轴并重置较早规则留在该两轴上的值，若后规则同时包含轴长属性，则轴长属性优先于该规则简写；`None` 字段 SHALL 保留接收方旧值，除非同一后规则的非 `None` 简写正在重置两轴。合并 SHALL 不改变其他样式属性。

#### Scenario: 后长属性只覆盖单轴

- **WHEN** 第一条规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`，第二条规则只设置 `overflow_x = Auto`
- **THEN** 合并结果为 x=`Auto`、y=`Hidden`，第二条规则未声明的 y 保持原值

#### Scenario: 后简写重置较早轴值

- **WHEN** 较早规则设置 `overflow_x = Scroll`、`overflow_y = Hidden`，较晚规则只设置 `overflow = Some(Overflow::Visible)`
- **THEN** 合并后两轴均为 `Visible`，较早的 x=`Scroll` 与 y=`Hidden` 不再泄漏；若较晚规则同时设置 `overflow_y = Some(Overflow::Hidden)`，则最终 x=`Visible`、y=`Hidden`

### Requirement: style! 编译期解析逐轴声明并按源码顺序折叠

`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`hidden`、`scroll`、`auto`，并展开为公开的 `Style` 字段与 `Overflow` 枚举字面量，不得引入运行期解析。同一条规则内 SHALL 按源码顺序覆盖：后 `overflow` 简写更新两轴，后 `overflow-x` / `overflow-y` 只更新对应轴。空值、`clip`、错误大小写、额外 token、未知关键字及其他畸形声明 SHALL 继续编译失败并给出对应属性语境诊断。

#### Scenario: 同规则相反声明顺序得到不同结果

- **WHEN** 一条规则依次声明 `overflow: hidden`、`overflow-x: visible`，另一条规则依次声明 `overflow-x: visible`、`overflow: hidden`
- **THEN** 第一条展开为 x=`Visible`、y=`Hidden`，第二条展开为两轴 `Hidden`，结果只由编译期表达式产生

#### Scenario: 拒绝非法逐轴声明

- **WHEN** `style!` 收到 `overflow-x:`、`overflow-y: clip`、`overflow-x: SCROLL`、`overflow-y: Auto`、`overflow-x: hidden extra` 或其他未知关键字
- **THEN** 编译失败并给出包含相应属性的诊断，不生成可执行样式规则

### Requirement: Visible、Hidden、Scroll 与 Auto 按轴独立生效

系统 SHALL 为每个轴独立解释 `Overflow`：`Visible` 在该轴不裁剪且不滚动；`Hidden` 在该轴只裁剪且不滚动；`Scroll` 与 `Auto` 在该轴裁剪并可滚动且不绘制滚动条。容器自身 SHALL NOT 被自己的任意轴 overflow 裁剪或移动；一个轴为 `Visible` 时，该祖先不得在该轴裁剪或滚动后代，即使另一轴执行裁剪或滚动。

#### Scenario: 单轴滚动另一轴保持可见

- **WHEN** 容器设置 `overflow-x: scroll`、`overflow-y: visible`，其后代分别沿 x 与 y 超出容器最终边框盒
- **THEN** x 轴裁剪并可滚动后代，y 轴不裁剪且不施加 y 偏移；沿 y 超出的部分仍可由显示列表绘制并在命中范围内返回后代

#### Scenario: 单轴隐藏另一轴滚动

- **WHEN** 容器设置 `overflow-x: hidden`、`overflow-y: auto`，传入 `ScrollOffset { x: 25.0, y: 40.0 }`
- **THEN** x 偏移归一化为零且该轴只裁剪，y 轴在自身范围内钳制并滚动，容器自身几何不因自身 overflow 被裁剪或移动

### Requirement: 逐轴滚动范围、归一化与嵌套累计

系统 SHALL 仅对每轴为 `Scroll` 或 `Auto` 的容器计算该轴滚动范围，范围由容器该轴正常流端口与参与正常流的后代基础边框范围确定，排除固定/绝对脱离正常流子树及相对/粘性视觉偏移。`ScrollOffset` 每轴 SHALL 独立按非有限归零、负值归零、安全上限与 `max_scroll` 钳制；不可滚动轴强制为零。有效偏移 SHALL 只进入最终视觉阶段并沿祖先逐轴累计，不改变正常流几何、父子关系、来源路径、节点身份或层叠顺序。

#### Scenario: 两轴范围与偏移互不影响

- **WHEN** 一个容器仅 y 轴可滚动且内容沿 x 超出边框，调用方分别传入 x=`NaN`、y=`50.0` 与 x=`80.0`、y=`-5.0`
- **THEN** 第一组得到 x=`0`、y 在 y 范围钳制，第二组得到 x=`0`、y=`0`；横向内容不产生 x 滚动且纵向偏移不改变 x 最终位置

#### Scenario: 嵌套滚动按轴累计

- **WHEN** 外层仅 x 可滚动、内层仅 y 可滚动，二者分别持有非零偏移，且内部包含相对、绝对与粘性后代
- **THEN** 最终视觉几何同时累计外层 x 偏移与内层 y 偏移，各容器自身不因自己的偏移移动，固定子树隔离两轴累计，正常流与父子/来源关系保持不变

### Requirement: 逐轴有效裁剪合成单个 clip_rect

系统 SHALL 从目标视口初始化两轴有效裁剪区间，并沿祖先路径仅对需要裁剪的轴与裁剪容器最终视觉 `border_box` 求交：x 为 `Visible` 时保留当前 x 区间，y 为 `Visible` 时保留当前 y 区间，最后合成为公开的唯一 `Rect` 型 `clip_rect`。任一轴区间无正长度时 SHALL 归一化为确定空矩形。节点 SHALL 仅在最终边框盒与有效裁剪于 x、y 两轴均有正面积交集时具有 `visible = true`；`display_list` 与 `hit_test` SHALL 共享该几何且不得二次求解。粘性节点不重置裁剪基准，固定节点同时重置两轴到目标视口。

#### Scenario: 单轴裁剪不误裁另一轴

- **WHEN** 一个 `overflow-x: hidden`、`overflow-y: visible` 的祖先边框盒为 `(20, 0, 40, 50)`，视口为 `(0, 0, 120, 80)`，后代边框盒为 `(70, 10, 30, 20)`
- **THEN** 后代只在 x 轴与祖先相交得到 x 区间 `[70, 80)`，y 区间仍来自视口 `[10, 30)`，`clip_rect` 为 `(70, 10, 10, 20)`，其 y 轴不被祖先的 `[0, 50)` 误裁

#### Scenario: 两轴裁剪与空交集

- **WHEN** 路径上两个祖先分别在 x 与 y 轴裁剪，另一场景中后代在唯一被裁剪轴上完全位于边框盒外，或有效 `clip_rect` 与后代最终边框盒无正面积交集
- **THEN** 前者分别累计 x/y 区间并合成一个 `clip_rect`，显示命令裁剪与命中使用同一矩形；后者归一化为确定空交集、节点 `visible = false`、不生成绘制命令且不可命中

### Requirement: 滚轮按增量分量独立查找可滚动祖先

`rgui-runtime` 的 `InputEvent::Wheel { position, delta }` SHALL 先校验四个坐标分量全部有限，任一非有限时整个事件无效且不改变任何状态。有效事件 SHALL 通过当前布局命中目标，对 `delta.x` 与 `delta.y` 分别从目标自身沿父链查找最近且对应轴为 `Scroll`/`Auto` 的祖先；两个轴可命中不同容器。每个存在可滚动祖先的轴 SHALL 按 `source_path` 累加有限增量、按该轴范围钳制并重算布局；正的 `delta.x` / `delta.y` 增加该轴偏移并使内容向负轴方向移动。一个轴无祖先不得阻止另一轴滚动。`Wheel` SHALL 始终返回空消息、不形成点击、不改变焦点、不清除或替换当前按下次态。

#### Scenario: 横向与纵向分别滚动不同祖先

- **WHEN** 当前布局中目标的后代路径上有祖先 A 仅 x 可滚动、祖先 B 仅 y 可滚动，向目标派发有限 `Wheel { position, delta: (12, 30) }`
- **THEN** x 增量作用于最近 x 可滚动祖先 A，y 增量作用于最近 y 可滚动祖先 B，两者按各自 `source_path` 保存并钳制，布局重算反映两处滚动结果，返回空消息且焦点/按下状态不变

#### Scenario: 无效事件保持全部状态

- **WHEN** 派发任一坐标为 `NaN`/无穷的 `Wheel`、向视口空白处派发有限 `Wheel`，或派发仅有一个轴可滚动而另一轴无祖先的有限 `Wheel`
- **THEN** 非有限与无命中事件不改变偏移、布局、焦点或按下次态；部分轴可滚动的事件仅更新有祖先的轴，另一轴保持不变且不 panic

### Requirement: sync 保留任一轴仍可滚动的 source_path 键

`InteractionRuntime::sync` SHALL 以稳定 `source_path` 检查已保存滚动状态：若新视图中节点存在且 `overflow_x` 或 `overflow_y` 至少一轴为 `Scroll`/`Auto`，SHALL 保留该键并逐轴按新布局范围重新钳制，其中不可滚动轴归零；若节点消失或两轴均不可滚动，SHALL 移除该键。同步 SHALL 不使用旧 `LayoutNodeId` 作为滚动键，且本身不产生消息。

#### Scenario: 保留部分可滚动键并清理不可滚动键

- **WHEN** 运行时持有容器 A 的两轴偏移、容器 B 的偏移，同步后 A 仅 y 轴仍为 `Scroll`、B 改为两轴均 `Hidden`、C 从视图移除
- **THEN** A 的 `source_path` 键被保留，y 偏移按新范围重新钳制而 x 归零；B 与 C 的键被移除，同步返回空消息

### Requirement: 数值安全、兼容性与双后端一致

系统 SHALL 使用有限、确定且无 panic 的算法完成逐轴范围、偏移、累计、裁剪与可见性计算，公开坐标/矩形不得出现 `NaN`、无穷、负宽高或越界内容盒。缺省 `overflow`、既有单值 `overflow` 与零偏移场景的布局、显示、命中及 CPU/GPU 像素基线 SHALL 保持兼容；混合轴与逐轴滚动场景 SHALL 生成单一 `DisplayList` 供 CPU/GPU 共同消费并在既有容差内一致。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端混合轴场景有限且可重现

- **WHEN** 对含零视口、极端/非有限 offset、不同轴四变体、多层逐轴裁剪与滚动、粘性、固定、极大 padding/min/max 的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、来源路径、正常流/最终几何、`overflow_x/y`、`clip_rect`、可见性、层叠顺序与显示命令逐项相同，所有数值有限且无 panic

#### Scenario: 逐轴场景 CPU/GPU 一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染包含单轴裁剪、单轴滚动、嵌套不同轴滚动、逐轴粘性与固定隔离的同一场景
- **THEN** 两后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，既有单值与零偏移基线不回归

### Requirement: 文档与验证证据记录逐轴溢出迭代边界

实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`，准确记录 `overflow_x`/`overflow_y`、单规则与跨规则覆盖顺序、兼容投影、逐轴滚动与裁剪、逐轴粘性/固定/滚轮/同步语义、版本 `1.11`、实际验证命令和结果。文档 SHALL NOT 再把已归档的滚动容器变更描述为 active，也不得声称已实现滚动条、惯性/吸附、滚动事件、完整 CSS scroll coupling、transform、grid 或增量布局。

#### Scenario: 文档与实际能力一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图、成熟度/版本表和验证记录
- **THEN** 文档一致说明逐轴溢出基础能力与限制、版本 `1.11`、可复现验证数字与双后端证据，并清除已归档滚动变更的过期 active 声明
