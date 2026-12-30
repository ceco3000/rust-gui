# layout-scroll-container Specification

## Purpose
定义 rgui 确定性滚动容器基础：扩展 `Overflow` 与 `style!` 编译期语法，公开 `ScrollOffset` 与显式滚动布局入口，按稳定 `source_path` 对 `Scroll`/`Auto` 容器施加有限、可钳制的滚动偏移，并让滚动后的最终几何统一驱动粘性求解、固定隔离、裁剪、可见性、显示列表、命中和无窗口运行时滚轮状态。

## ADDED Requirements

### Requirement: Overflow 扩展为四变体并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Overflow::{Visible, Hidden, Scroll, Auto}` 并由根模块重导出，`Overflow` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style.overflow` SHALL 保持 `Option<Overflow>` 且缺省为 `None`，`Style::apply_over` SHALL 继续使用 `other.overflow.or(self.overflow)` 逐字段覆盖，不改变其他样式字段、`Position`、`Inset` 或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配四变体 Overflow
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Overflow`，分别构造 `Visible`、`Hidden`、`Scroll` 与 `Auto`，并查询 `Style::default().overflow`
- **THEN** 四个值可复制、比较并按公开变体匹配，`Style::default().overflow` 为 `None`，既有 `Visible`/`Hidden` 调用保持兼容

#### Scenario: 显式覆盖四变体而 None 保留旧值
- **WHEN** 基础样式依次设置 `overflow: Some(Overflow::Hidden)`，覆盖规则分别传入四个显式变体与 `None`
- **THEN** 显式变体逐项覆盖原值，`None` 保留旧的 `Hidden`，合并不影响其他样式字段

### Requirement: style! 编译期接受 overflow 四个关键字

`style!` SHALL 在编译期大小写敏感地接受 `overflow: visible`、`overflow: hidden`、`overflow: scroll` 与 `overflow: auto`，并直接展开为对应的 `Some(Overflow::...)` 公开枚举字面量；同一规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空值、`overflow: clip`、错误大小写、附带额外 token、`overflow-x`、`overflow-y` 与其他未知关键字 SHALL 继续编译失败并给出对应声明诊断。

#### Scenario: 展开 scroll 与 auto 并遵循重复覆盖顺序
- **WHEN** 在 `style!` 中分别声明 `overflow: scroll`、`overflow: auto`，并在同一规则中依次声明 `visible`、`hidden`、`scroll` 与 `auto`
- **THEN** 宏成功展开为对应的 `Some(Overflow::...)` 字面量，重复声明保留最后一次 `Auto`，不生成运行期解析逻辑

#### Scenario: 畸形或未支持 overflow 声明编译失败
- **WHEN** `style!` 收到空 `overflow` 值、`overflow: clip`、`overflow: SCROLL`、`overflow: Auto`、`overflow: scroll extra`、`overflow-x: scroll` 或 `overflow-y: auto`
- **THEN** 编译失败并给出包含相应声明语境的错误，不生成可执行样式规则

### Requirement: ScrollOffset 公开类型与确定性归一化

系统 SHALL 在 `rgui_lang` 公开 `ScrollOffset { pub x: f32, pub y: f32 }` 并由根模块重导出，结构 SHALL 支持 `Debug + Clone + Copy + PartialEq + Default`，默认值为 `(0.0, 0.0)`。每个轴 SHALL 按确定顺序归一化：非有限值归一化为 `0.0`，负有限值钳制为 `0.0`，正有限值先钳制到 `MAX_LAYOUT_EXTENT`，再钳制到对应容器该轴的最大滚动范围 `[0, max_scroll]`。归一化与累计 SHALL 使用 `f64` 中间精度，最终分量保持有限、非负且不超过安全上限。

#### Scenario: 默认值与常规正偏移保持确定
- **WHEN** 调用方构造 `ScrollOffset::default()` 与 `ScrollOffset { x: 12.5, y: 40.0 }`，并将其用于具有足够滚动范围的容器
- **THEN** 默认值表示 `(0, 0)`，常规正偏移保留为有限的非负滚动量，可复制、比较并查询两个公开字段

#### Scenario: 非有限、负值与超范围偏移安全归一化
- **WHEN** 传入的 `ScrollOffset` 分量分别为 `NaN`、正无穷、负无穷、`-25.0`、大于 `MAX_LAYOUT_EXTENT` 的有限值，或超过容器该轴 `max_scroll`
- **THEN** 非有限值归一化为 `0.0`，负值归一化为 `0.0`，过大值被钳制到安全上限与该轴 `max_scroll` 的较小值，结果不含 `NaN`/无穷且不 panic

### Requirement: compute_layout 兼容且滚动偏移使用确定性显式入口

系统 SHALL 保持 `compute_layout(view, sheet, target)` 的原签名与零滚动偏移语义，并在 `rgui_lang` 公开 `compute_layout_with_scroll_offsets(view, sheet, target, &BTreeMap<Vec<usize>, ScrollOffset>) -> LayoutTree`。滚动偏移映射 SHALL 以稳定 `source_path` 为键，并使用有序 `BTreeMap` 保证确定遍历；映射中不存在的路径或指向非 `Scroll`/`Auto` 容器的键 SHALL 被忽略而不 panic。相同视图、样式、目标、偏移映射的重复计算 SHALL 产生逐项一致的布局树。

#### Scenario: 空偏移显式入口与 compute_layout 逐项一致
- **WHEN** 分别对同一视图、样式与目标调用 `compute_layout` 与传入空 `BTreeMap` 的 `compute_layout_with_scroll_offsets`
- **THEN** 两个 `LayoutTree` 的节点数量、标识、几何、裁剪、可见性、滚动最终位置与层叠顺序完全一致

#### Scenario: 按 source_path 选择容器且忽略未知键
- **WHEN** 映射同时包含一个实际 `Scroll` 容器的 `source_path`、一个不存在路径、一个 `Hidden` 容器路径与一个 `Visible` 容器路径
- **THEN** 只有 `Scroll` 容器应用对应偏移，未知路径与非可滚动容器不改变布局，其余场景保持零偏移结果且重复调用顺序一致

### Requirement: Hidden、Scroll 与 Auto 的滚动容器语义和范围

`Visible` SHALL 不裁剪、不滚动；`Hidden` SHALL 只裁剪后代而不滚动；`Scroll` 与 `Auto` SHALL 作为可滚动容器，对内部适用后代施加钳制后的滚动偏移并按最终视觉 `border_box` 裁剪后代，容器自身 SHALL NOT 被自身溢出裁剪。本轮 `Scroll` 与 `Auto` SHALL 使用相同可滚动规则且不绘制滚动条。滚动范围 SHALL 以容器未滚动正常流 `border_box` 为滚动端口近似，并取参与正常流的后代基础 `border_box`（包括 `Relative`/`Sticky` 的未移位基础几何，不含视觉偏移；排除 `Absolute`/`Fixed` 脱离正常流子树和固定子树）；每轴 `max_scroll` SHALL 为 `max(0, 后代基础远端最大值 - 容器基础远端值)`。无正常流后代、无溢出或范围为空时 SHALL 得到零范围，偏移 SHALL 钳制到 `[0, max_scroll]`。

#### Scenario: Visible、Hidden、Scroll 与 Auto 的裁剪和滚动差异
- **WHEN** 四个容器具有相同尺寸与越界正常流子节点，分别设置 `overflow: visible`、`hidden`、`scroll` 与 `auto`，并向可滚动容器传入相同的正偏移
- **THEN** `Visible` 与 `Hidden` 忽略偏移；`Hidden` 仅按边框盒裁剪后代；`Scroll` 与 `Auto` 平移后代并按同一最终边框盒裁剪，容器自身在所有模式中都不被自己的溢出裁剪

#### Scenario: 滚动范围由正常流基础几何确定并钳制偏移
- **WHEN** 一个 `Scroll` 容器正常流内容在主轴超出容器边框盒 `120` 像素，同时含一个 `Relative` 偏移祖先、一个视觉偏移粘性后代、一个超出更远的绝对定位后代与一个固定子树
- **THEN** `max_scroll` 为 `120` 像素，只由正常流后代未移位基础几何决定；相对/粘性视觉偏移、绝对脱离正常流子树与固定子树不扩大范围，偏移大于 `120` 时被钳制到 `120`

#### Scenario: 空范围或非滚动容器保持零偏移
- **WHEN** 一个 `Scroll`/`Auto` 容器没有正常流后代、所有后代都位于容器内或目标视口为零尺寸，另一个 `Hidden` 容器接收正偏移
- **THEN** 所有可滚动容器 `max_scroll` 为零，最终几何与零偏移基线一致；`Hidden` 容器不产生滚动平移

### Requirement: 滚动偏移仅进入最终几何并保持布局不变量

滚动偏移 SHALL 只进入最终视觉几何阶段，并 SHALL NOT 改变正常流布局输入、节点正常流尺寸、父容器尺寸、兄弟正常流位置、`children` 源顺序、直接父子关系、`source_path`、节点身份、`stacking_order`、相对/绝对/固定/粘性基础求解结果或绝对定位包含块。`Scroll`/`Auto` 容器自身 SHALL NOT 因自身偏移移动，其正常流、相对、绝对与粘性后代 SHALL 平移对应内容；嵌套滚动容器的偏移 SHALL 逐层累计。偏移增加时内容 SHALL 向对应负轴方向移动。相同输入连续布局 SHALL 得到逐项一致的最终几何。

#### Scenario: 非零滚动不改变正常流与源树不变量
- **WHEN** 对同一含正常流、相对、绝对与粘性子节点的视图分别以零偏移和 `(25, 40)` 滚动偏移执行布局
- **THEN** 两次布局的节点数量、ID、父子关系、`children`、`source_path`、正常流尺寸、兄弟正常流位置、绝对包含块与 `stacking_order` 逐项相同，只有滚动容器适用后代的最终几何平移 `(-25, -40)` 并参与后续相对/粘性累计

#### Scenario: 嵌套滚动偏移累计且容器自身不移动
- **WHEN** 外层滚动容器偏移 `(10, 20)`，其内部正常流子容器再偏移 `(5, 7)`，并包含一个正常流后代与一个固定后代
- **THEN** 内层容器自身最终矩形只累计外层 `(-10, -20)` 平移而不受自身偏移影响；其正常流后代累计 `(-15, -27)`；外层固定后代不继承外层或内层滚动平移

### Requirement: 滚动容器内粘性定位按滚动后几何求解

当 `Position::Sticky` 节点存在 `Scroll`/`Auto` 祖先时，求解 SHALL 使用最近滚动容器滚动后的视口边界、节点滚动后的正常流几何与父节点滚动后的正常流 `content_box`；父节点不存在时 SHALL 回退到该视口。粘性求解 SHALL 保持既有逐轴同轴优先级、百分比、非有限值已指定零、空区间零位移与安全钳制规则，并 SHALL NOT 读取祖先粘性位移或相对偏移作为阈值。粘性节点最终视觉几何 SHALL 同时包含祖先滚动累计与自身粘性位移，并继续受该滚动容器及路径上其他裁剪祖先约束。没有滚动容器祖先时 SHALL 保持既有目标视口与未滚动正常流求解行为。

#### Scenario: 滚动后粘性节点停留在滚动容器可见边界
- **WHEN** 一个高 `300` 的 `Scroll` 容器滚动偏移为 `120`，其内部位于正常流 `y = 180` 的粘性子节点声明 `top: 10px`，且父内容盒足以容纳
- **THEN** 粘性求解基于滚动后的正常流几何与容器滚动后视口，节点最终视觉位置停在容器顶部 `10` 像素约束内，正常流占位、父尺寸和兄弟位置不变，最终几何同时体现 `-120` 滚动平移与本地粘性位移

#### Scenario: 父内容盒约束与滚动容器裁剪共同生效
- **WHEN** 滚动容器内粘性节点的父节点滚动后内容盒高度小于粘性节点或限制其移动范围，另一粘性节点因滚动移出容器最终边框盒
- **THEN** 前者合法区间为空或以滚动后父内容盒为边界得到确定位移，后者保留最终几何但受滚动容器最终边框盒裁剪，交集外不可见且不可命中

#### Scenario: 无滚动容器时静态粘性基线不回归
- **WHEN** 对既有 `1.9` 粘性场景以 `compute_layout` 或空偏移显式入口布局
- **THEN** 目标视口、未滚动正常流几何、父内容盒约束、嵌套传播与最终几何与既有基线逐项一致

### Requirement: 固定节点及固定子树隔离祖先滚动

`Position::Fixed` 节点及其固定子树 SHALL NOT 继承固定节点之上任何 `Scroll`/`Auto` 容器的滚动偏移或滚动裁剪；固定节点 SHALL 仍始终以目标视口为包含块。嵌套 `Position::Fixed` 后代 SHALL 在自身边界再次隔离祖先滚动与裁剪。固定子树内部自己的 `Scroll`/`Auto` 容器 SHALL 继续对其内部正常流、相对、绝对与粘性后代独立计算滚动范围和偏移，不因固定子树隔绝外层滚动而失效。

#### Scenario: 固定节点不受滚动容器与滚动内容影响
- **WHEN** 一个滚动偏移为 `(40, 80)` 的容器内部包含视口固定节点及其相对、绝对与粘性后代
- **THEN** 固定节点及其固定子树最终几何与零偏移布局逐项一致，不累计 `(-40, -80)` 滚动平移；固定节点不作为滚动容器的裁剪后代，内部相对/绝对/粘性后代只按固定子树本地规则求解

#### Scenario: 固定子树内部自有滚动容器独立工作
- **WHEN** 固定节点内部包含一个带越界正常流子节点的 `Scroll` 容器，并为该内部容器指定正偏移，同时外层普通滚动容器也有非零偏移
- **THEN** 固定节点逃逸外层滚动，内部 `Scroll` 容器仍按自身正常流范围钳制并平移其内部后代，两层滚动互不串扰

### Requirement: 调度最终几何统一驱动滚动后的裁剪、显示与命中

系统 SHALL 在滚动累计、相对偏移与粘性求解完成后生成每个节点的最终 `border_box`、`content_box`、`clip_rect` 与 `visible`。`Hidden`、`Scroll` 与 `Auto` 祖先 SHALL 用其最终视觉 `border_box` 裁剪非固定后代；`Scroll`/`Auto` 的内容平移与裁剪 SHALL 消费同一最终几何；容器自身 SHALL NOT 被自己的裁剪区裁剪；`Position::Fixed` SHALL 重置裁剪基准到目标视口。无正面积交集时 `clip_rect` SHALL 归一化为确定空矩形。`display_list` 与 `hit_test` SHALL 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`，不得再次求解滚动或粘性。

#### Scenario: 部分与完全滚出容器的后代裁剪一致
- **WHEN** 可滚动容器最终边框盒为 `(0, 0, 100, 100)`，一个正常流后代滚动后部分位于容器内，另一个完全滚到容器外但仍在目标视口内
- **THEN** 部分后代保留完整最终边框盒但 `clip_rect` 被限制到容器最终边框盒，只在交集内绘制与命中；完全在后代保留几何但 `visible = false`，不生成命令且不命中

#### Scenario: 显示列表与命中共享滚动后最终几何
- **WHEN** 对含嵌套滚动、滚动中粘性、相对偏移、绝对定位、固定逃逸与重叠 `z-index` 节点的同一布局树调用 `display_list` 与 `hit_test`
- **THEN** 每个可见节点对应命令的矩形等于最终 `border_box`、裁剪等于最终 `clip_rect`，命中仅检查可见节点并沿最终 `stacking_order` 降序返回最上层节点

### Requirement: 滚动布局保持有限确定、双后端一致与架构红线

系统 SHALL 对滚动范围、偏移归一化、嵌套累计、粘性组合、相对/绝对传播、padding 内缩、裁剪交集与最终几何使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。所有最终坐标、偏移、矩形边界与裁剪矩形 SHALL 有限，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；零视口、极端/非有限偏移、嵌套滚动与粘性、缺失路径键与重复布局 SHALL NOT 导致 panic、非有限几何或不确定结果。含滚动容器的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致；零偏移、`Visible`、`Hidden` 与既有定位基线不得回归。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

#### Scenario: 极端滚动输入与嵌套组合保持有限
- **WHEN** 对包含零视口、极大正负/非有限 `ScrollOffset`、嵌套 `Scroll` 容器、滚动中粘性、固定逃逸、隐藏裁剪与极大 padding/min/max 的视图执行布局
- **THEN** 每个偏移经归一化与范围钳制，所有最终坐标、矩形、粘性和裁剪结果有限且不 panic，宽高非负，`content_box` 不越出 `border_box`，空范围得到确定零偏移

#### Scenario: 复杂滚动视图重复布局逐项一致
- **WHEN** 对包含多层滚动、相对/绝对/粘性/固定节点、显式 `z-index`、隐藏/滚动裁剪与非有限偏移键的同一视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、正常流与最终几何、裁剪、可见性、层叠顺序与显示命令逐项相同

#### Scenario: 滚动场景 CPU/GPU 双后端一致且依赖红线保持
- **WHEN** 运行包含正常流滚动、嵌套滚动、滚动中粘性、固定逃逸、裁剪与 `z-index` 组合的垂直切片或集成场景，并分别使用 CPU 与 GPU 后端，同时执行依赖/源码静态检查
- **THEN** 两个后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，既有缺省基线不回归；依赖拓扑无环、组件直接依赖集合未扩张且源码无 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 交互运行时滚轮事件按 source_path 更新滚动并跨同步保持

`rgui-runtime` SHALL 在 `InputEvent` 中提供 `Wheel { position: Point, delta: Point }`。`InteractionRuntime` SHALL 按 `source_path` 持有确定有序的滚动偏移状态，并在创建、同步、滚轮派发与布局复核时使用显式滚动布局入口。`Wheel` 处理 SHALL 先拒绝任一坐标字段非有限的输入且不改变状态；有效输入 SHALL 通过当前 `LayoutTree::hit_test` 获取目标，从目标自身沿 `parent` 链查找最近 `Overflow::Scroll` 或 `Overflow::Auto` 节点；对命中容器以 `source_path` 为键累加有限 `delta`（正值增加对应轴滚动偏移并使内容向负轴移动），归一化、钳制并重算布局。`Wheel` SHALL 始终返回空消息、不形成点击、不改变焦点；`sync` SHALL 保留新视图中仍存在且仍为 `Scroll`/`Auto` 容器的滚动键，清除已消失或不再可滚动的键，并按新布局范围重新钳制。

#### Scenario: 滚轮命中后代滚动最近可滚动容器并更新布局
- **WHEN** 当前布局包含可滚动容器及其内部正常流子节点，向子节点最终矩形内派发有限 `Wheel { delta: (0, 30) }`，再向容器自身派发另一有限 `Wheel`
- **THEN** 两次事件均找到最近 `Scroll`/`Auto` 容器，按源路径累加并钳制偏移，`layout()` 反映滚动后的最终几何，`dispatch` 返回空消息，焦点与点击状态不因滚轮改变

#### Scenario: 非有限滚轮、无命中或无滚动祖先安全无效
- **WHEN** 派发含 `NaN`/无穷 `position` 或 `delta` 的 `Wheel`，向视口空白处派发有限 `Wheel`，或向路径上没有任何 `Scroll`/`Auto` 祖先的节点派发有限 `Wheel`
- **THEN** 每次返回空消息，滚动偏移表、当前布局、焦点与按下次态保持不变，不 panic 也不命中任意节点

#### Scenario: sync 保留仍存在滚动键并清除消失键
- **WHEN** 运行时先对两个可滚动容器累计偏移，然后调用 `sync`：一个容器仍存在且仍可滚动，第二个被移除或改为 `Hidden`
- **THEN** 保留键在同步后继续按新视图范围与当前偏移重算布局，已消失或不再可滚动的键由滚动状态中移除，不沿用旧布局节点身份，且同步本身不产生消息

### Requirement: 文档与验证证据记录滚动容器迭代边界

实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录四变体 `Overflow`、`style!` 的 `scroll`/`auto` 语法、`ScrollOffset`、`compute_layout_with_scroll_offsets`、`Hidden`/`Scroll`/`Auto` 语义、滚动范围与边框盒近似、滚动后的粘性与固定组合、滚轮输入、版本 `1.10`、实际验证命令与仍属后续工作的能力。文档 SHALL NOT 把本轮描述为完整 CSS 滚动系统或声称已实现滚动条、惯性、分轴溢出、transform、grid 或增量布局。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明滚动容器基础已实现的程序化偏移、滚轮与最终几何契约，明确滚动条、惯性/吸附、滚动事件、分轴 `overflow`、完整 CSS 滚动包含块、`transform`/`translate`、grid、增量布局与稳定跨修订节点身份仍未实现，版本为 `1.10`，所有测试数字、双后端结果和命令均来自实际运行结果
