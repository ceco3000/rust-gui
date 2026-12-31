## REMOVED Requirements

### Requirement: 独立且后端无关的交互运行时边界
**Reason**: 版本 `1.15` 新增受限 `Transform::Scale` 与 `Style.transform_origin`，需明确缩放/原点不建立滚动身份、不改变同步键，运行时仍保持独立且只消费布局树最终结果。
**Migration**: 改用下方“独立且后端无关的交互运行时边界（版本 1.15）”。

### Requirement: 规范化输入事件与有限值边界
**Reason**: 布局树完成 `Translate`/`Scale`/原点归一化与缩放后最终几何计算，运行时输入校验与查询边界需同步消费该结果并保持非有限输入原子无效。
**Migration**: 改用下方“规范化输入事件与有限值边界（版本 1.15）”。

### Requirement: 事件绑定与布局修订保持同源
**Reason**: 同步需覆盖缩放/原点/祖先链变化引发的布局修订与最终几何更新，同时保持滚动状态仅由稳定 `source_path` 与 `Scroll`/`Auto` 轴决定的规则。
**Migration**: 改用下方“事件绑定与布局修订保持同源（版本 1.15）”。

### Requirement: 指针命中与目标到根的确定冒泡
**Reason**: 命中需统一消费缩放后最终边框盒、负缩放归一化覆盖区、零缩放不可命中与缩放裁剪/裁剪边距结果，并禁止运行时重算变换链。
**Migration**: 改用下方“指针命中与目标到根的确定冒泡（版本 1.15）”。

### Requirement: 按下与释放的点击判定状态机
**Reason**: 缩放、原点或祖先链变化经 `sync` 产生新布局修订，需约束跨修订按下/释放不形成点击并覆盖零/负缩放命中语义。
**Migration**: 改用下方“按下与释放的点击判定状态机（版本 1.15）”。

### Requirement: 可见 Button 焦点模型与确定性遍历
**Reason**: 缩放与原点改变最终可见性和裁剪覆盖区，零缩放不可聚焦、负缩放按归一化覆盖区可见，仅 `visible == true` 的 `Button` 进入焦点候选。
**Migration**: 改用下方“可见 Button 焦点模型与确定性遍历（版本 1.15）”。

### Requirement: 焦点转移、重新布局复核与作用域
**Reason**: 缩放导致不可见或裁剪排除时需清除焦点，缩放变化后仍可见的按钮保留同源焦点，滚轮继续不影响焦点。
**Migration**: 改用下方“焦点转移、重新布局复核与作用域（版本 1.15）”。

### Requirement: Enter 与 Space 键盘激活
**Reason**: 键盘激活依赖缩放后 `visible` 与命中/冒泡结果，零缩放按钮不可激活，负缩放可见按钮保持既有激活语义。
**Migration**: 改用下方“Enter 与 Space 键盘激活（版本 1.15）”。

### Requirement: 类型化消息输出与确定性事件重放
**Reason**: 确定性重放需纳入 `Scale`、`transform_origin`、负/零缩放、缩放裁剪与条件固定的最终几何、裁剪和层叠结果，同时保持滚动身份规则。
**Migration**: 改用下方“类型化消息输出与确定性事件重放（版本 1.15）”。

### Requirement: 垂直切片集成与状态更新
**Reason**: 交互会话需在按钮带缩放、原点、裁剪边距或条件固定时仍按最终几何驱动显示、命中与状态更新，同时保持旧接口与渲染契约。
**Migration**: 改用下方“垂直切片集成与状态更新（版本 1.15）”。

### Requirement: 有效 transform 上下文与固定条件隔离统一进入命中、显示和重放
**Reason**: 有效 `Style.transform` 已扩展为 `Translate`/`Scale`（含零点与负值），固定条件隔离需按祖先整条受限变换链与缩放后裁剪消费，单独 `transform_origin` 不建立上下文。
**Migration**: 改用下方“有效 transform 上下文与固定条件隔离统一进入命中、显示和重放（版本 1.15）”。

### Requirement: 兼容性、安全治理与版本 1.14 文档证据
**Reason**: 兼容与文档契约需升级至版本 `1.15`，纳入 `Transform::Scale`、`transform_origin`、新增公开字段、缩放裁剪与旧基线，并保持无 `unsafe`、无新增依赖与无运行期解析器红线。
**Migration**: 改用下方“兼容性、安全治理与版本 1.15 文档证据（版本 1.15）”。

## ADDED Requirements

### Requirement: 独立且后端无关的交互运行时边界（版本 1.15）
系统 SHALL 提供独立 workspace crate `rgui-runtime`，以 `rgui-lang` 与 `rgui-graphics-core` 为直接 GUI 依赖，公开持有当前视图与布局修订的 `InteractionRuntime<M>` 及其创建、同步、派发、布局查询与焦点查询入口。运行时 SHALL 以显式所有权保存按下次态、焦点状态和按稳定 `source_path` 索引的确定有序滚动状态。滚动状态 SHALL 仅由 `Scroll` 与 `Auto` 轴产生或保留，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 建立可滚动身份；`Transform::Translate`、`Transform::Scale`、`transform_origin` 及其缩放后最终几何 SHALL NOT 建立、改写或迁移滚动状态与同步键。运行时 SHALL NOT 修改调用方视图或样式，不得依赖全局可变状态、具体 CPU/GPU 后端、组件、平台适配或运行期动态引擎。

#### Scenario: 运行时依赖方向保持向下

- **WHEN** 对 workspace 执行依赖元数据与运行期依赖闭包审计
- **THEN** `rgui-runtime` 的直接 GUI 依赖包含 `rgui-lang` 与 `rgui-graphics-core`，不包含具体后端、组件、平台或宏解析依赖，组件不依赖运行时

#### Scenario: 运行时显式消费视图与缩放后布局输入

- **WHEN** 调用方使用 `ViewNode<M>`、`StyleSheet` 与 `RenderTarget` 构造或同步 `InteractionRuntime<M>`，其中视图包含 `Translate`/`Scale`/`transform_origin`，随后派发指针、键盘或有效 `Wheel` 事件
- **THEN** 运行时从当前视图计算并持有当前 `LayoutTree` 与滚动状态，只消费布局树写入的缩放后最终几何与 `stacking_order`，返回类型化消息 `Vec<M>` 供调用方处理，不需要访问全局状态或调用绘制后端

#### Scenario: Clip 与缩放/原点不建立运行时滚动状态

- **WHEN** 调用方构造或同步仅含 `Clip`、`Hidden` 与 `Visible` 溢出模式的视图，并叠加 `Scale`、`transform_origin` 或显式 `translate(0, 0)`，随后派发滚轮事件
- **THEN** 运行时不保存或更新这些 `source_path` 的滚动键，变换与原点不产生滚动身份或偏移，布局与输入状态保持不变

### Requirement: 规范化输入事件与有限值边界（版本 1.15）
系统 SHALL 定义可比较的规范输入事件，覆盖指针移动、按下、释放、`Wheel { position, delta }` 及 `Tab`/`Enter`/`Space` 的按下与释放；事件 SHALL 支持 `Debug + Clone + Copy + PartialEq`，坐标使用与缩放后最终几何一致的视口局部逻辑坐标。指针或滚轮的任一坐标/增量非有限时，整个输入 MUST 视为无效，不命中、不输出消息、不改变滚动、布局、按下次态或焦点。运行时 SHALL 只消费布局树生成的有限最终几何与 `stacking_order`，不得重算样式、变换链或裁剪；`PointerMove` SHALL NOT 触发点击或焦点转移，`Wheel` SHALL 返回空消息且不改变按下次态。

#### Scenario: 规范输入可比较且覆盖所需动作

- **WHEN** 测试构造指针移动、按下、释放、`Wheel { position, delta }` 以及 `Tab`/`Enter`/`Space` 的按下与释放事件
- **THEN** 事件均可克隆、复制、调试并逐项比较相等性，滚轮可表达有限位置与二维增量，键盘事件可表达是否按下 Shift，且不引入序列化或平台类型依赖

#### Scenario: 非有限指针输入安全无效

- **WHEN** 调用方向运行时派发含 `NaN` 或正负无穷坐标的指针事件，或 `position`/`delta` 任一坐标分量非有限的 `Wheel`
- **THEN** `dispatch` 返回空消息，不命中任何节点，不改变滚动偏移表、当前布局、已有按下次态和当前焦点，也不 panic

#### Scenario: 指针移动不隐式触发点击或焦点变化

- **WHEN** 对有效有限坐标派发 `PointerMove`，或在无有效滚动祖先处派发有效有限 `Wheel`
- **THEN** 返回空消息，不形成点击，不改变焦点，也不清除或替换尚未完成的按下目标

#### Scenario: 单轴非有限滚轮增量使整个事件原子无效

- **WHEN** 在 x 轴与 y 轴均可滚动的容器后代上派发 `Wheel`，其中 `position` 有限、`delta.x` 为有限正值但 `delta.y` 为 `NaN` 或无穷；随后再派发 `position` 或 `delta.x` 任一分量非有限的滚轮
- **THEN** 每次 `dispatch` 均返回空消息，x 与 y 两轴滚动偏移、当前布局、焦点与按下状态均保持事件前值，不 panic

#### Scenario: 非有限与极端 Translate/Scale/原点经布局归一化后命中安全

- **WHEN** 布局对程序化 `Transform::Translate`、`Transform::Scale` 与 `transform_origin` 设置 `NaN`、正负无穷、负零或接近/超过安全上限的有限值，并与裁剪、负缩放和重叠节点组合后，分别派发位于缩放后最终可见矩形内的有限指针事件与含非有限坐标的指针事件
- **THEN** 当前布局的平移、缩放、原点、最终几何、裁剪与可见性均有限且确定；有限点在最终边框盒与 `clip_rect` 交集内按最终 `stacking_order` 命中，非有限输入不命中且不改变状态，重复派发不 panic

### Requirement: 事件绑定与布局修订保持同源（版本 1.15）
系统 SHALL 在创建或 `sync` 时由同一 `ViewNode`、`StyleSheet`、`RenderTarget` 与当前滚动状态计算 `LayoutTree` 并递增布局修订；事件绑定 SHALL 通过 `source_path` 从当前视图解析，消息顺序不得依赖无序集合或过期节点身份。同步 SHALL 清除按下次态且不产生消息，并以 `source_path` 保留仍至少一轴为 `Scroll`/`Auto` 的滚动键、按新正常流范围逐轴钳制；节点消失或两轴不可滚动时移除键。有效 `Translate`/`Scale`、`transform_origin` 或祖先缩放链变化 MUST 更新最终几何、裁剪与 `stacking_order`，但不得改变滚动键的存在性、归属或迁移规则。

#### Scenario: 同步后路由使用新布局与新视图

- **WHEN** 调用方在状态变化后重建视图，包括改变受限 `Translate`、`Scale`、`transform_origin` 或滚动状态后调用 `sync`，随后派发指针、键盘或滚轮事件
- **THEN** 运行时使用新布局的缩放后最终几何、裁剪、`stacking_order` 与新视图执行命中、焦点候选、滚动祖先查找和事件绑定解析，旧布局的节点身份、缩放前或平移前位置不再参与路由

#### Scenario: 跨布局修订的按下与释放不形成点击

- **WHEN** 一次有效 `PointerPress` 命中某节点后，调用方在对应 `PointerRelease` 前调用 `sync` 同步了新的布局，无论布局变化来自滚动、`Translate`、`Scale` 还是 `transform_origin`
- **THEN** 按下次态被清除，随后即使释放点命中新布局中的节点也不产生 `click` 消息

#### Scenario: sync 保留仍存在滚动键并清除消失或不可滚动键

- **WHEN** 运行时已对两个可滚动容器累计偏移，随后 `sync` 的新视图中一个容器仍存在且仍为 `Scroll`/`Auto`，另一个被移除或改为不可滚动，且保留容器的内容范围发生变化
- **THEN** 保留键按新视图与新范围重新钳制并参与布局，已消失或不再可滚动的键被移除，同步不产生消息，也不沿用旧布局节点 ID

#### Scenario: sync 在任一轴可滚动时保留键并逐轴重新钳制

- **WHEN** 某容器原为 x=`Scroll`、y=`Auto` 且两轴均有非零偏移，`sync` 后同一 `source_path` 仍存在但变为 x=`Visible`、y=`Auto`，且 y 轴内容范围缩小
- **THEN** 该 `source_path` 键被保留，x 偏移归零，y 偏移按新范围重新钳制并参与布局；同步不产生消息，也不依赖旧 `LayoutNodeId`

#### Scenario: sync 在两轴均不可滚动或节点消失时移除旧键

- **WHEN** 某 `source_path` 对应的节点由混合轴 `Scroll`/`Auto` 改为两轴 `Hidden`/`Visible`，或该节点从新视图中删除；随后同路径重新出现可滚动节点
- **THEN** 旧键在对应 `sync` 中被移除，重新出现的可滚动节点不继承旧偏移且从 `(0, 0)` 开始，旧布局节点身份不参与状态迁移与查找

#### Scenario: 缩放与原点变化不改变滚动身份

- **WHEN** 在 `sync` 新视图中仅改变可滚动容器的 `Scale`、负/零缩放、`transform_origin` 或祖先缩放链，而其 `overflow_x`/`overflow_y` 的 `Scroll`/`Auto` 属性与正常流内容范围保持不变
- **THEN** 原滚动键按正常流范围保留并继续参与布局与缩放后最终几何计算，不因缩放生成或删除滚动键，布局修订递增且同步不产生消息

### Requirement: 指针命中与目标到根的确定冒泡（版本 1.15）
运行时 SHALL 只通过当前 `LayoutTree::hit_test` 解析指针与滚轮目标，并复用其缩放后最终几何、`clip_rect`、`visible` 与 `stacking_order`；不得重解析样式、变换链、包含块、裁剪或层叠。成功点击 SHALL 从精确目标沿 `parent` 链到根收集 `click` 绑定，同一节点保持 `ViewNode.events` 顺序，目标优先于祖先；无命中、不可见、零缩放或裁剪外目标 MUST 不产生消息。`Wheel` SHALL 使用同一 `hit_test` 规则，并按轴独立查找最近 `Scroll`/`Auto` 滚动祖先，不得触发点击冒泡。

#### Scenario: 目标与祖先绑定按目标优先顺序冒泡

- **WHEN** 指针成功点击同时位于目标节点和其父节点命中区域内的按钮或容器，且目标节点和父节点均绑定 `click`
- **THEN** 输出消息先包含目标节点按绑定顺序产生的全部点击消息，再包含父节点按绑定顺序产生的全部点击消息，直到根节点

#### Scenario: 重叠节点命中上层目标

- **WHEN** 两个可见兄弟节点在指针点处重叠且后者按层叠顺序位于上层，执行匹配的按下与释放
- **THEN** 运行时以 `hit_test` 返回的靠后兄弟节点作为点击目标并据此冒泡，而不以靠前兄弟节点产生消息

#### Scenario: 无命中、不可见与零缩放节点不产生消息

- **WHEN** 在视口空白、视口外、零尺寸、不可见、缩放后宽高为零、被滚动/缩放/隐藏裁剪排除的节点位置执行指针按下与释放
- **THEN** 不命中任何目标，返回空消息，不改变焦点；滚轮事件同样不触发 `click` 绑定

#### Scenario: 负缩放归一化覆盖区与缩放裁剪命中

- **WHEN** 一个绑定 `click` 的按钮至少一个轴使用负 `Scale` 或位于缩放祖先裁剪区、裁剪边距扩展区内外，先在其未归一化或裁剪外点派发按下与释放，再在归一化最终 `border_box` 与 `clip_rect` 交集内派发匹配的按下与释放
- **THEN** 裁剪外与未覆盖点不命中且不输出其绑定；归一化覆盖区且位于有效裁剪交集内的点按 `stacking_order` 命中该按钮并从目标向根按既有绑定顺序输出消息，运行时不在查询时重算缩放或裁剪

#### Scenario: 滚轮两轴独立命中不同滚动祖先

- **WHEN** 目标节点位于容器 A（x=`Scroll`、y=`Visible`）与容器 B（x=`Visible`、y=`Auto`）的嵌套子树内，两容器均具有可滚动内容范围，派发同时含有限 `delta.x` 和 `delta.y` 的 `Wheel`
- **THEN** `delta.x` 只更新 A 的 x 偏移，`delta.y` 只更新 B 的 y 偏移，两个 `source_path` 状态独立钳制并共同参与重算布局；`dispatch` 返回空消息且不触发 `click` 冒泡

#### Scenario: 单轴无可滚动祖先不影响另一轴更新

- **WHEN** 目标位于仅 y 轴为 `Scroll`/`Auto` 的容器内，派发有限 `Wheel` 且 `delta.x` 与 `delta.y` 均非零，或目标无任何有效滚动祖先
- **THEN** 仅 y 轴更新对应容器偏移并重算布局，x 轴不产生状态或布局变化；无任何滚动祖先时所有滚动状态与布局保持不变

#### Scenario: 缩放与原点后的最终几何驱动命中与冒泡

- **WHEN** 一个绑定 `click` 的按钮位于带受限 `Scale`、显式 `transform_origin`、祖先缩放裁剪、`overflow-clip-margin` 与显式 `z-index` 的嵌套容器内，先在缩放前位置或裁剪外位置派发按下与释放，再在缩放后最终 `border_box` 与 `clip_rect` 交集内派发匹配的按下与释放
- **THEN** 缩放前或裁剪外位置不命中该按钮且不输出其绑定；最终位置按当前 `stacking_order` 命中按钮并从目标向根按既有绑定顺序输出消息，不因查询时重新计算缩放、原点或裁剪产生偏移

### Requirement: 按下与释放的点击判定状态机（版本 1.15）
系统 SHALL 在有效 `PointerPress` 命中节点时记录当前布局修订号与精确目标 `LayoutNodeId`。有效 `PointerRelease` SHALL 仅在存在按下次态、布局修订相同且释放命中节点与按下目标完全相同时产生恰好一次 `click`；释放到其他节点、无命中、未按下先释放、按下点因零缩放或裁剪外不可命中，或布局修订因滚动、`Translate`、`Scale`、`transform_origin` 变化而改变时 SHALL NOT 产生点击。有效释放 SHALL 清除按下次态；新的有效按下 SHALL 替换旧按下。`Wheel` SHALL NOT 产生点击、SHALL NOT 清除或替换按下次态，不论有效有限输入是否更新一个或两个轴的滚动偏移，也不论其因无命中或无滚动祖先而未更新状态；非有限 `Wheel` SHALL 保持整体无效输入语义；本轮 SHALL NOT 实现 pointer capture 或跨节点重定向。

#### Scenario: 同节点按下与释放形成一次点击

- **WHEN** 对同一有限点先后派发命中同一可见节点（含居中缩放、负缩放归一化覆盖区或裁剪边距扩展区内）的 `PointerPress` 与 `PointerRelease`，期间未同步新布局
- **THEN** 产生一次 `click` 冒泡输出，并清除按下次态，后续单独释放不再产生点击

#### Scenario: 错位释放不形成点击

- **WHEN** 在节点 A 上按下、在节点 B 上释放，或释放点位于缩放/裁剪外没有任何命中
- **THEN** 不产生 `click` 消息，焦点保持点击前状态，按下次态被清除

#### Scenario: 未按下先释放不形成点击

- **WHEN** 在没有有效按下记录时派发 `PointerRelease`
- **THEN** 返回空消息，不产生点击，也不改变焦点

#### Scenario: 新的按下替换未完成的按下

- **WHEN** 先对节点 A 按下但未释放，再对节点 A 派发有效 `Wheel`；或随后对节点 B 有效按下并在节点 A 释放
- **THEN** 有效 `Wheel` 返回空消息且不形成点击、不清除既有按下次态；新的有效按下替换旧按下，释放节点 A 不形成点击

#### Scenario: 逐轴滚轮不触发点击或清除未完成按下

- **WHEN** 在节点 A 上有效按下但未释放，先派发会命中不同 x/y 滚动祖先的有效有限 `Wheel`，再在节点 B 上有效按下并在节点 A 上有效释放
- **THEN** 该 `Wheel` 返回空消息、不产生点击也不清除 A 的已有按下；随后 B 的新按下替换旧按下，释放 A 不产生点击

#### Scenario: 缩放变化跨修订按下释放不形成点击

- **WHEN** 在缩放或原点生效的节点上按下后，通过 `sync` 修改 `Scale`、`transform_origin` 或祖先缩放链使最终几何变化，再在节点新最终位置派发 `PointerRelease`
- **THEN** 布局修订不同，按下次态已被同步清除，不产生 `click` 消息，焦点保持点击前状态

### Requirement: 可见 Button 焦点模型与确定性遍历（版本 1.15）
系统 SHALL 仅把当前布局中 `visible == true` 且 `tag == Tag::Button` 的节点作为焦点候选，并按布局树先序遍历顺序排列；`Translate`、`Scale` 与 `transform_origin` 只通过缩放后最终几何与裁剪更新可见性，不改变可见按钮之外的候选先序或焦点身份。零缩放导致对应轴宽高为零的按钮 SHALL 不可见且不可聚焦；负缩放归一化后仍可见的按钮 SHALL 保留为焦点候选。`KeyDown` 的 `Tab` 在未按 Shift 时 SHALL 前进到下一个候选并在末尾回绕，按下 Shift 时 SHALL 后退到上一个候选并在首端回绕；无有效焦点时正向选择首候选、反向选择尾候选；只有一个候选时保持该候选，无候选时保持无焦点。`KeyUp` 的 `Tab` SHALL NOT 改变焦点，焦点遍历 SHALL NOT 输出消息。有效或无效 `Wheel` SHALL NOT 改变当前焦点或触发遍历，即使其对一个或两个轴更新了不同容器的滚动偏移。

#### Scenario: Tab 与 Shift+Tab 在候选间循环

- **WHEN** 当前布局包含三个可见按钮且焦点位于第一个按钮，依次派发 `KeyDown(Tab)` 与 `KeyDown(Tab, Shift)`
- **THEN** 焦点先移动到第二个按钮，再返回第一个按钮；从最后一个按钮正向 `Tab` 回到第一个按钮，从第一个按钮反向 `Shift+Tab` 到最后一个按钮

#### Scenario: 无焦点和单按钮的遍历边界

- **WHEN** 当前无焦点且布局中有多个可见按钮时分别派发 `Tab` 与 `Shift+Tab`
- **THEN** `Tab` 聚焦首个可见按钮，`Shift+Tab` 聚焦最后一个可见按钮；若只有一个可见按钮，两者均保持该按钮；若没有可见按钮，焦点保持为空

#### Scenario: 零缩放、负缩放与被缩放裁剪排除的按钮可聚焦性

- **WHEN** 布局中包含零缩放按钮、负缩放归一化后仍可见的按钮、被缩放祖先裁剪或 `overflow-clip-margin` 排除的按钮、零尺寸按钮、标签和面板容器
- **THEN** 零缩放、裁剪排除、零尺寸与不可见按钮不进入焦点候选序列，负缩放归一化可见按钮按先序保留为候选，焦点只落到当前 `visible == true` 的 `Button` 节点，滚轮不改变该候选或当前焦点

#### Scenario: 混合轴滚动不改变焦点候选或当前焦点

- **WHEN** 布局包含位于 x=`Scroll`/y=`Visible` 与 x=`Visible`/y=`Auto` 容器内的多个可见按钮，当前焦点位于其中一个按钮，连续派发会更新两轴偏移的 `Wheel`
- **THEN** 每次 `Wheel` 返回空消息，当前焦点节点保持不变且不触发 `Tab` 遍历；后续 `Tab` 候选只按当前布局中 `visible == true` 且含缩放裁剪结果的 `Button` 先序序列计算

### Requirement: 焦点转移、重新布局复核与作用域（版本 1.15）
系统 SHALL 仅当前布局修订内承诺焦点节点身份。成功指针点击 SHALL 将焦点转移到目标到根路径上最近的可见 `Button`；路径上不存在可见 `Button`（含零缩放或被缩放裁剪排除者）时焦点保持不变。有效或无效 `Wheel` SHALL NOT 转移、清除或改变焦点，即使其更新了 x 轴、y 轴或不同容器的滚动偏移。每次 `sync` 生成新布局时，系统 SHALL 使用旧焦点的 `source_path` 与 `source_id` 复核：仅当同一路径在新布局中仍对应 `visible == true` 的 `Button` 且 `source_id` 相等时保留焦点，否则清除焦点，不自动改聚焦其他按钮。`Scale`、负缩放或 `transform_origin` 变化后按钮仍可见时 SHALL 保留焦点，零缩放或缩放裁剪导致不可见时 SHALL 清除焦点。

#### Scenario: 成功点击可见按钮转移焦点

- **WHEN** 焦点在按钮 A 或为空时，用户对按钮 B 或位于按钮 B 内的子树（含负缩放归一化覆盖区）完成一次有效点击
- **THEN** 焦点移动到目标到根路径上最近的可见按钮 B；若目标路径没有可见按钮，焦点保持原值

#### Scenario: 状态更新后同结构按钮保留焦点

- **WHEN** 焦点位于带确定 `source_path` 与 `source_id` 的可见按钮，随后视图因状态变化重建但该按钮仍位于相同路径、具有相同 ID 且在缩放/原点/裁剪结果下仍可见，再调用 `sync`
- **THEN** 焦点迁移到新布局中对应按钮节点，`focused_node()` 返回新的有效节点 ID，既有滚动键按同步规则保留或清理

#### Scenario: 按钮消失、零缩放或缩放裁剪不可见时清除焦点

- **WHEN** 焦点按钮在重新生成的视图中被删除、移动到不同 `source_path`、因 `Scale` 变为零缩放或缩放裁剪/`overflow-clip-margin` 变化导致不可见、被裁剪排除或标签不再是 `Button`，随后调用 `sync`；或已聚焦时派发有效 `Wheel`
- **THEN** `sync` 后焦点被清除为无，不自动聚焦到其他按钮；有效 `Wheel` 则保持原焦点，且不以过期节点 ID 参与后续键盘激活

#### Scenario: 逐轴滚轮保持当前焦点节点身份

- **WHEN** 当前焦点位于可见按钮（含负缩放或居中缩放按钮），连续派发有限 `Wheel` 使 x/y 增量分别更新两个不同滚动容器的偏移，且按钮仍在当前布局中可见
- **THEN** 每次派发均返回空消息且不改变焦点；`focused_node()` 仍指向当前布局中同一按钮节点，不自动转移或清除焦点

### Requirement: Enter 与 Space 键盘激活（版本 1.15）
系统 SHALL 在当前焦点指向有效可见 `Button` 时，把 `KeyDown` 的 `Enter` 或 `Space` 转换为以该焦点按钮为起点的 `click` 冒泡路由，使用与指针点击相同的节点内绑定顺序与父链顺序输出类型化消息。键盘激活 SHALL NOT 改变焦点、任一轴滚动偏移或指针按下次态；`KeyUp` SHALL NOT 重复激活；无焦点、失效焦点、零缩放或被缩放裁剪排除的不可见焦点 SHALL NOT 输出消息。`Shift` 仅影响 `Tab`，不改变 `Enter`/`Space` 的激活结果。

#### Scenario: Enter 激活焦点按钮并冒泡

- **WHEN** 焦点位于可见按钮（含负缩放或缩放裁剪内按钮）且该按钮或其祖先绑定 `click`，派发一次 `KeyDown(Enter)`
- **THEN** 从焦点按钮沿父链到根依次输出所有 `click` 绑定消息，焦点、x/y 滚动偏移与按下次态保持不变

#### Scenario: Space 激活与 KeyUp 不重复触发

- **WHEN** 焦点位于可见按钮，先派发 `KeyDown(Space)`，随后派发 `KeyUp(Space)`
- **THEN** `KeyDown(Space)` 产生一次与点击一致的激活输出，`KeyUp(Space)` 返回空消息且不再次激活

#### Scenario: 无有效焦点或不满足缩放可见性时不激活

- **WHEN** 当前没有焦点、焦点节点已不是可见按钮、焦点按钮因零缩放或缩放裁剪不可见，或焦点指向的节点不存在，派发 `KeyDown(Enter)` 或 `KeyDown(Space)`
- **THEN** 返回空消息，不 panic，也不产生任何点击绑定输出

#### Scenario: 键盘激活不改写逐轴滚动状态

- **WHEN** 交互会话已通过 `Wheel` 在 x 轴和 y 轴容器分别累计非零偏移，焦点位于可见按钮，依次派发 `KeyDown(Enter)`、`KeyUp(Enter)`、`KeyDown(Space)` 与 `KeyUp(Space)`
- **THEN** 每次 `KeyDown` 只输出一次既有 `click` 冒泡消息，`KeyUp` 返回空消息，焦点、两个 `source_path` 的 x/y 偏移与按下次态均保持不变

### Requirement: 类型化消息输出与确定性事件重放（版本 1.15）
系统 SHALL 由 `dispatch` 返回按确定顺序排列的类型化消息 `Vec<M>`，且不得依赖随机性、时钟、线程调度或无序容器迭代。`Wheel` SHALL 始终返回空消息，其唯一可观察副作用是按 `delta.x` 与 `delta.y` 分别更新最近同轴 `Scroll`/`Auto` 祖先对应 `source_path` 的钳制偏移并重算布局。`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 被查找或更新，一个轴无滚动祖先不得阻止另一轴更新，`Translate`、`Scale` 与 `transform_origin` SHALL NOT 被解释为滚动状态或改变滚动身份。对于相同初始输入、同步边界、滚动状态与事件序列，运行时 SHALL 产生完全相同的消息、焦点、滚动偏移、布局修订、缩放后最终几何、裁剪、可见性、`stacking_order` 与显示列表结果。

#### Scenario: 相同输入脚本重复执行得到一致结果

- **WHEN** 使用相同视图、样式、视口与同步边界，对两个独立运行时实例重放包含 `Clip` 路径、`Scroll`/`Auto` 滚动、`Translate`/`Scale`/`transform_origin`、负/零缩放、无效滚轮、指针与键盘事件的相同脚本
- **THEN** 每一步消息、焦点、滚动偏移与布局节点、缩放后最终几何、裁剪、可见性和层叠顺序逐项一致

#### Scenario: 同节点多绑定顺序稳定

- **WHEN** 某节点按顺序拥有多个 `name == "click"` 的绑定，并对该节点触发点击或键盘激活；另派发若干有效或无效 `Wheel`
- **THEN** 每次点击或键盘激活严格保持绑定的原始声明顺序，所有 `Wheel` 均返回空消息且不产生点击输出，重复执行不发生顺序或偏移漂移

#### Scenario: 无关输入产生稳定空输出

- **WHEN** 派发不触发任何点击、焦点转移、键盘激活或滚动状态变化的无效、移动、无命中或无滚动祖先输入
- **THEN** 返回空消息，并保持所有可观察状态与重放前一致

#### Scenario: 混合轴滚轮与同步边界重放确定一致

- **WHEN** 对两个独立运行时实例使用相同视图、样式、视口与同步边界，重放包含有限 x/y 滚轮命中不同容器、无滚动祖先、非有限 `Wheel` 以及改变单轴可滚动性的 `sync` 的相同脚本
- **THEN** 每一步的消息列表、焦点、每个 `source_path` 的 x/y 偏移、当前布局节点、缩放后最终几何、裁剪与可见性逐项一致，不因轴顺序、容器迭代或运行次数产生漂移

#### Scenario: Clip 路径滚轮与同步确定无副作用

- **WHEN** 目标父链只含 `Clip`、`Hidden` 与 `Visible`，派发有限或非有限 `Wheel`，随后同步移除或改为仅 `Clip` 的旧可滚动容器
- **THEN** 滚轮返回空消息且不改变任何状态，同步清理不再可滚动的 `source_path` 键且不产生消息

#### Scenario: 含 Translate/Scale/原点/缩放裁剪的显示、命中与同步事件序列重放一致

- **WHEN** 对两个独立运行时实例重放包含 `Translate`/`Scale`/`transform_origin`、负/零缩放、缩放祖先裁剪、`overflow-clip-margin`、固定隔离、显式 `z-index` 和混合轴滚动的相同脚本，并在状态更新后改变缩放/原点/平移与滚动状态再调用 `sync`，随后在最终几何位置派发按下与释放
- **THEN** 每一步的消息列表、焦点、滚动偏移、布局修订、缩放后最终 `border_box`/`content_box`、`translate`、`scale`、`transform_origin`、`clip_rect`、`visible`、`stacking_order`、显示列表与命中目标逐项一致，缩放前位置不触发按钮点击

### Requirement: 垂直切片集成与状态更新（版本 1.15）
`rgui-vertical-slice` SHALL 提供基于 `rgui-runtime` 的无窗口交互会话，把规范输入派发给运行时，把返回的 `CounterCardEvent` 按顺序交给既有组件 `update`，并在状态或视图变化后同步新布局。会话 SHALL 保留既有 `VerticalSlice` 的 `state`、`display_list` 与 `dispatch` 公开行为，不改变 CPU/GPU 渲染契约；新增滚轮输入、单轴/混合轴滚动、`Translate`、`Scale`、`transform_origin` 与缩放裁剪不得改变既有按钮点击、键盘激活、计数更新与双后端输出语义。

#### Scenario: 按真实按钮几何点击驱动计数与显示列表

- **WHEN** 交互会话从当前 `LayoutTree` 查找可见 `Button` 的缩放后实际边框盒（含居中缩放或负缩放归一化覆盖区），并在其与 `clip_rect` 的交集内派发按下与释放事件
- **THEN** 运行时输出按钮绑定的 `CounterCardEvent`，会话调用既有 `update` 递增计数，`display_list()` 的按钮背景色反映更新后的激活状态

#### Scenario: 键盘可完成 Tab 与 Enter/Space 交互

- **WHEN** 在交互会话中派发 `Tab` 聚焦按钮，再分别派发 `KeyDown(Enter)` 与 `KeyDown(Space)`，视图含缩放与原点样式
- **THEN** 每次激活都通过类型化消息驱动计数递增；状态更新后重建视图并同步布局仍保持同结构按钮焦点，可继续键盘操作

#### Scenario: 原有垂直切片与渲染接口不回归

- **WHEN** 调用既有 `VerticalSlice::display_list` 与 `VerticalSlice::dispatch`，或运行原 CPU/GPU 垂直切片渲染验证，并派发无滚动祖先的滚轮输入
- **THEN** 旧接口签名、状态更新结果、显示列表及 CPU/GPU 输出保持在原有契约与容差内，滚轮返回空消息且不触发计数变化

#### Scenario: 混合轴滚动同步后按钮交互仍按真实几何工作

- **WHEN** 交互会话同步包含 x=`Scroll`/y=`Visible` 与 x=`Visible`/y=`Auto` 容器的视图，派发有限 `Wheel` 更新两轴偏移并同步布局，再在当前可见 `Button` 缩放后最终边框盒内执行按下与释放
- **THEN** 会话仍通过 `CounterCardEvent` 与既有 `update` 递增计数，`display_list()` 反映更新后状态；滚轮本身返回空消息且不改变焦点、按下状态或既有键盘激活语义

#### Scenario: 缩放按钮与裁剪边距的显示、命中与状态更新共享最终几何

- **WHEN** 交互会话同步一个包含 `Scale`、显式 `transform_origin`、缩放祖先裁剪、`overflow-clip-margin` 与显式 `z-index` 的视图，其中可见 `Button` 的缩放后最终边框盒部分位于裁剪区内，先在缩放前位置或裁剪外位置尝试按下与释放，再在当前最终边框盒与 `clip_rect` 交集内按下与释放
- **THEN** `display_list()` 的按钮命令矩形等于缩放后最终 `border_box`、裁剪等于缩放后最终 `clip_rect`；缩放前或裁剪外位置不更新计数，最终位置通过 `CounterCardEvent` 驱动 `update` 递增计数并同步新的显示状态

### Requirement: 有效 transform 上下文与固定条件隔离统一进入命中、显示和重放（版本 1.15）
系统 SHALL 只通过布局树最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order` 与上下文结果执行命中、显示、滚轮、焦点复核和事件重放。有效 `Style.transform`（含 `translate(0, 0)`、`scale(0)`、`scale(1)` 与负缩放）的上下文与包含块判定 MUST 由布局阶段完成，运行时不得重解析样式或重算层叠；单独 `transform_origin` 不构成有效 transform。固定节点仅在无有效 transform 祖先时隔离祖先滚动、变换链与裁剪到视口，否则消费缩放后几何与裁剪，相同脚本须确定重放。

#### Scenario: Auto transform 与 Scale 原子上下文决定交互目标

- **WHEN** 一个显式 `translate(0, 0)` 或 `scale(1)` 且 `z-index: auto` 的原子上下文与外部重叠节点同时覆盖查询点，并分别派发点击与滚轮事件
- **THEN** 运行时使用布局树写入的最终 `stacking_order` 与裁剪结果选择精确目标和滚动祖先，不把零平移或单位缩放视为缺省 `transform`，也不在命中时重排内部后代

#### Scenario: 固定节点按 Translate/Scale 祖先条件消费缩放后裁剪与点击

- **WHEN** 两个结构相同的固定按钮分别位于有、无有效 `Translate`/`Scale` 祖先的滚动裁剪路径中，其中一个按钮位于祖先裁剪区外但视口内
- **THEN** 无有效 `transform` 祖先的固定按钮按视口隔离规则仍可命中；有有效 `transform` 祖先的固定按钮受祖先缩放后最终裁剪约束，位于裁剪区外时不命中，移入有效裁剪区后恢复点击且消息顺序稳定

#### Scenario: 含零平移、缩放与条件固定隔离的脚本重放一致

- **WHEN** 对两个独立运行时实例重放包含缺省 `transform`、显式 `translate(0, 0)`、`scale(0)`、负缩放、有效 `transform` 祖先、条件固定缩放裁剪、滚动与同步边界的相同事件脚本
- **THEN** 每一步消息、焦点、滚动偏移、布局修订、缩放后最终几何、`clip_rect`、`visible`、`stacking_order`、显示列表与命中目标逐项一致

### Requirement: 兼容性、安全治理与版本 1.15 文档证据（版本 1.15）
本轮改造 SHALL 保持既有 `overflow` 兼容语义、无 transform 基线、`style!` 语法、组件职责、CPU/GPU 契约与向下无环依赖不变，同时公开逐轴溢出、`clip_rect`、`Transform::{Translate, Scale}`、`Style.transform_origin` 与 `LayoutNode.translate/scale/transform_origin`。布局阶段 SHALL 统一确定包含块、层叠与条件固定，运行时只消费最终几何；正常流、滚动身份/范围/偏移与粘性输入保持未缩放。工作区 MUST 禁止 `unsafe`、运行期解析器、JIT、tracing GC 与新增依赖，并更新语言、几何、架构、蓝图和验证文档至版本 `1.15`。

#### Scenario: 自动化依赖与安全门禁通过

- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与 Rust 静态检查
- **THEN** 依赖拓扑保持向下无环、无新增 crate，组件不依赖运行时或具体后端，运行动态引擎闭包不含禁用项，源码无 `unsafe`，格式、Clippy、测试、缩放/包含块/层叠最终几何一致性与 CPU/GPU 基线门禁全部通过

#### Scenario: 文档准确说明 1.15 能力与边界

- **WHEN** 开发者阅读交互运行时、语言、几何、架构与蓝图文档
- **THEN** 能确认 `Transform::Scale` 与 `transform_origin` 公开模型、编译期语法、中心原点解析、非交换组合顺序、未缩放布局/滚动/包含块、负/零缩放归一化与不可见不可命中、先本地扩展再缩放的 `overflow-clip-margin`、滚轮/同步只识别 `Scroll`/`Auto`、有效 `Style.transform.is_some()`（含零平移与零缩放）触发上下文、固定隔离条件、显示命中与重放只消费布局树最终结果，版本为 `1.15`，且明确完整 CSS `transform`、`rotate`、`skew`、多函数列表、百分比/`calc`、三维、边框/圆角/文本/描边缩放、`clip-path`、完整裁剪边距、滚动条、惯性/吸附、grid、增量布局与完整无障碍等非目标

#### Scenario: 蓝图记录可复现 1.15 验证证据

- **WHEN** 本轮验证完成后检查架构、框架蓝图第 6.1、6.4、6.8 节、成熟度/版本表与验证记录
- **THEN** 已覆盖能力、剩余差距、版本 `1.15`、测试数量、CPU/GPU 一致性、验证命令与结果与实际执行一致，不包含未经运行验证的完成声明
