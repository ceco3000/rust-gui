# headless-interaction-runtime Specification

## Purpose
定义 rgui 无窗口交互运行时基础契约：以当前布局修订为唯一目标几何真值，提供规范化输入事件、命中目标到根的确定性冒泡、按下/释放点击判定、可见 `Button` 焦点遍历、`Enter`/`Space` 键盘激活、类型化消息输出与可重复事件重放，并通过垂直切片证明输入可驱动组件状态更新。本轮只建立无窗口交互基础，不代表完整 GUI 运行时。

## Requirements

### Requirement: 独立且后端无关的交互运行时边界

系统 SHALL 提供独立 workspace crate `rgui-runtime`，以 `rgui-lang` 与 `rgui-graphics-core` 为直接 GUI 依赖，公开持有当前视图与布局修订的 `InteractionRuntime<M>` 及其创建、同步、派发、布局查询与焦点查询入口。运行时 SHALL 以显式所有权保存按下次态、焦点状态和按稳定 `source_path` 索引的确定有序滚动状态。滚动状态 SHALL 仅由 `Scroll` 与 `Auto` 轴产生或保留，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 建立可滚动身份。运行时 SHALL NOT 修改调用方视图或样式，不得依赖全局可变状态、具体 CPU/GPU 后端、组件、平台适配或运行期动态引擎。

#### Scenario: 运行时依赖方向保持向下

- **WHEN** 对 workspace 执行依赖元数据与运行期依赖闭包审计
- **THEN** `rgui-runtime` 的直接 GUI 依赖包含 `rgui-lang` 与 `rgui-graphics-core`，不包含具体后端、组件、平台或宏解析依赖，组件不依赖运行时

#### Scenario: 运行时显式消费视图与布局输入

- **WHEN** 调用方使用 `ViewNode<M>`、`StyleSheet` 与 `RenderTarget` 构造或同步 `InteractionRuntime<M>`，随后派发指针、键盘或有效 `Wheel` 事件
- **THEN** 运行时从当前视图计算并持有当前 `LayoutTree` 与滚动状态，返回类型化消息 `Vec<M>` 供调用方处理，不需要访问全局状态或调用绘制后端

#### Scenario: Clip 不建立运行时滚动状态

- **WHEN** 调用方构造或同步仅含 `Clip`、`Hidden` 与 `Visible` 溢出模式的视图并派发滚轮事件
- **THEN** 运行时不保存或更新这些 `source_path` 的滚动键，布局与输入状态保持不变

### Requirement: 规范化输入事件与有限值边界

系统 SHALL 定义可比较的规范输入事件，覆盖指针移动、指针按下、指针释放、`Wheel { position: Point, delta: Point }`，以及 `Tab`、`Enter`、`Space` 的键盘按下和释放；键盘事件 SHALL 携带是否按下 Shift 的修饰信息。输入事件 SHALL 支持 `Debug + Clone + Copy + PartialEq`，坐标 SHALL 使用与 `LayoutTree` 最终几何一致的视口局部逻辑坐标。指针或滚轮 `position` 的任一坐标分量、或 `Wheel.delta.x`/`Wheel.delta.y` 任一坐标分量非有限时，整个输入 SHALL 被视为无效，不命中目标、不输出消息、不改变滚动偏移、当前布局、按下次态或焦点；对 `Wheel` 而言四个分量必须全部有限，任一轴非有限不得只跳过该轴，也不得更新另一轴。布局树 SHALL 在生成当前布局时完成受限 `translate` 的归一化与累计，运行时命中、显示查询与事件重放 SHALL 只消费其有限最终几何与有效 `clip_rect`，不得重新归一化、重算平移或产生非有限查询几何。有效 `PointerMove` 在当前阶段 SHALL 不产生点击或焦点转移；`Wheel` SHALL 始终返回空消息，不形成点击或焦点转移，也不改变或清除尚未完成的按下状态。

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

#### Scenario: 非有限与极端 translate 经布局归一化后命中安全
- **WHEN** 布局对程序化 `Transform::Translate` 设置 `NaN`、正负无穷、负零或接近/超过 `MAX_LAYOUT_EXTENT` 的有限值，并与裁剪和重叠节点组合后，分别派发位于归一化最终可见矩形内的有限指针事件与含非有限坐标的指针事件
- **THEN** 当前布局的平移、最终几何、裁剪与可见性均有限且确定；有限点在最终边框盒与 `clip_rect` 交集内按最终 `stacking_order` 命中，非有限输入不命中且不改变状态，重复派发不 panic

### Requirement: 事件绑定与布局修订保持同源

系统 SHALL 在每次创建或同步运行时的时候，由同一 `ViewNode`、`StyleSheet` 与 `RenderTarget` 结合运行时当前滚动状态计算当前 `LayoutTree`，并递增布局修订标识。事件绑定 SHALL 通过 `LayoutNode.source_path` 从当前视图解析，不得依据无序集合或过期的布局节点身份决定消息顺序。同步新布局 SHALL 清除尚未完成的指针按下状态，且同步本身 SHALL 不产生消息。`sync` SHALL 以稳定 `source_path` 为键复核每个旧滚动状态：新视图中该路径节点存在且 `overflow_x` 或 `overflow_y` 至少一个轴仍为 `Scroll`/`Auto` 时保留键，并按新视图中该节点各轴正常流范围重新归一化与钳制偏移，不可滚动轴归一化为 `0`；节点消失或两轴均不再可滚动时移除键。旧布局 `LayoutNodeId` SHALL NOT 作为滚动状态键，也不得用于把旧偏移错误迁移给新节点。

#### Scenario: 同步后路由使用新布局与新视图

- **WHEN** 调用方在状态变化后重建视图，包括改变受限 `translate` 或滚动状态后调用 `sync`，随后派发指针、键盘或滚轮事件
- **THEN** 运行时使用新布局的最终几何、裁剪、`stacking_order` 与新视图执行命中、焦点候选、滚动祖先查找和事件绑定解析，旧布局的节点身份或平移前位置不再参与路由

#### Scenario: 跨布局修订的按下与释放不形成点击

- **WHEN** 一次有效 `PointerPress` 命中某节点后，调用方在对应 `PointerRelease` 前调用 `sync` 同步了新的布局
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

### Requirement: 指针命中与目标到根的确定冒泡

系统 SHALL 仅通过当前 `LayoutTree::hit_test` 解析指针与滚轮目标，并复用其可见性、半开最终视觉边框盒、包含祖先滚动、相对、粘性及受限 `translate` 的最终几何、唯一有效 `clip_rect` 与最终 `stacking_order` 语义。显示列表与命中 SHALL 使用同一最终 `border_box` 与 `clip_rect`，运行时 SHALL NOT 重新解析样式、重算 `translate`、裁剪或层叠顺序。一次成功点击 SHALL 从精确目标节点开始，沿 `parent` 链逐级向上直到根节点，收集每个节点上名称为 `click` 的事件绑定；同一节点内 SHALL 按 `ViewNode.events` 的原始绑定顺序输出消息，目标节点优先于祖先节点。无命中、不可见、滚动、平移或隐藏裁剪外目标 SHALL NOT 产生消息。`Wheel` SHALL 使用同一 `hit_test` 目标解析规则，但对 `delta.x` 从目标自身沿 `parent` 链查找最近 `overflow_x` 为 `Scroll`/`Auto` 的祖先，对 `delta.y` 独立查找最近 `overflow_y` 为 `Scroll`/`Auto` 的祖先；两轴可选中同一容器或不同容器，SHALL NOT 进入点击冒泡路由。

#### Scenario: 目标与祖先绑定按目标优先顺序冒泡

- **WHEN** 指针成功点击同时位于目标节点和其父节点命中区域内的按钮或容器，且目标节点和父节点均绑定 `click`
- **THEN** 输出消息先包含目标节点按绑定顺序产生的全部点击消息，再包含父节点按绑定顺序产生的全部点击消息，直到根节点

#### Scenario: 重叠节点命中上层目标

- **WHEN** 两个可见兄弟节点在指针点处重叠且后者按层叠顺序位于上层，执行匹配的按下与释放
- **THEN** 运行时以 `hit_test` 返回的靠后兄弟节点作为点击目标并据此冒泡，而不以靠前兄弟节点产生消息

#### Scenario: 无命中与不可见节点不产生消息

- **WHEN** 在视口空白、视口外、零尺寸、不可见或被滚动或隐藏裁剪排除的节点位置执行指针按下与释放
- **THEN** 不命中任何目标，返回空消息，不改变焦点；滚轮事件同样不触发 `click` 绑定

#### Scenario: 滚轮两轴独立命中不同滚动祖先

- **WHEN** 目标节点位于容器 A（x=`Scroll`、y=`Visible`）与容器 B（x=`Visible`、y=`Auto`）的嵌套子树内，两容器均具有可滚动内容范围，派发同时含有限 `delta.x` 和 `delta.y` 的 `Wheel`
- **THEN** `delta.x` 只更新 A 的 x 偏移，`delta.y` 只更新 B 的 y 偏移，两个 `source_path` 状态独立钳制并共同参与重算布局；`dispatch` 返回空消息且不触发 `click` 冒泡

#### Scenario: 单轴无可滚动祖先不影响另一轴更新

- **WHEN** 目标位于仅 y 轴为 `Scroll`/`Auto` 的容器内，派发有限 `Wheel` 且 `delta.x` 与 `delta.y` 均非零，或目标无任何有效滚动祖先
- **THEN** 仅 y 轴更新对应容器偏移并重算布局，x 轴不产生状态或布局变化；无任何滚动祖先时所有滚动状态与布局保持不变

#### Scenario: 平移后的最终几何驱动命中与冒泡
- **WHEN** 一个绑定 `click` 的按钮位于带受限 `translate`、裁剪与显式 `z-index` 的嵌套容器内，先在平移前位置派发按下与释放，再在归一化最终 `border_box` 与 `clip_rect` 交集内派发匹配的按下与释放
- **THEN** 平移前位置不命中该按钮且不输出其绑定；最终位置按当前 `stacking_order` 命中按钮并从目标向根按既有绑定顺序输出消息，不因查询时重新计算平移产生偏移

### Requirement: 按下与释放的点击判定状态机

系统 SHALL 在有效 `PointerPress` 命中节点时记录当前布局修订号与精确目标 `LayoutNodeId`。有效 `PointerRelease` SHALL 仅在存在按下次态、布局修订相同且释放命中节点与按下目标完全相同时产生恰好一次 `click`；释放到其他节点、无命中、未按下先释放或布局修订变化 SHALL NOT 产生点击。有效释放 SHALL 清除按下次态；新的有效按下 SHALL 替换旧按下。`Wheel` SHALL NOT 产生点击、SHALL NOT 清除或替换按下次态，不论有效有限输入是否更新一个或两个轴的滚动偏移，也不论其因无命中或无滚动祖先而未更新状态；非有限 `Wheel` SHALL 保持整体无效输入语义；本轮 SHALL NOT 实现 pointer capture 或跨节点重定向。

#### Scenario: 同节点按下与释放形成一次点击

- **WHEN** 对同一有限点先后派发命中同一可见节点的 `PointerPress` 与 `PointerRelease`，期间未同步新布局
- **THEN** 产生一次 `click` 冒泡输出，并清除按下次态，后续单独释放不再产生点击

#### Scenario: 错位释放不形成点击

- **WHEN** 在节点 A 上按下、在节点 B 上释放，或释放点没有任何命中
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

### Requirement: 可见 Button 焦点模型与确定性遍历

系统 SHALL 仅把当前布局中 `visible == true` 且 `tag == Tag::Button` 的节点作为焦点候选，并按布局树先序遍历顺序排列；受限 `translate` 只更新最终视觉几何，不改变可见性之外的候选先序或焦点身份。`KeyDown` 的 `Tab` 在未按 Shift 时 SHALL 前进到下一个候选并在末尾回绕，按下 Shift 时 SHALL 后退到上一个候选并在首端回绕；无有效焦点时正向选择首候选、反向选择尾候选；只有一个候选时保持该候选，无候选时保持无焦点。`KeyUp` 的 `Tab` SHALL NOT 改变焦点，焦点遍历 SHALL NOT 输出消息。有效或无效 `Wheel` SHALL NOT 改变当前焦点或触发遍历，即使其对一个或两个轴更新了不同容器的滚动偏移。

#### Scenario: Tab 与 Shift+Tab 在候选间循环

- **WHEN** 当前布局包含三个可见按钮且焦点位于第一个按钮，依次派发 `KeyDown(Tab)` 与 `KeyDown(Tab, Shift)`
- **THEN** 焦点先移动到第二个按钮，再返回第一个按钮；从最后一个按钮正向 `Tab` 回到第一个按钮，从第一个按钮反向 `Shift+Tab` 到最后一个按钮

#### Scenario: 无焦点和单按钮的遍历边界

- **WHEN** 当前无焦点且布局中有多个可见按钮时分别派发 `Tab` 与 `Shift+Tab`
- **THEN** `Tab` 聚焦首个可见按钮，`Shift+Tab` 聚焦最后一个可见按钮；若只有一个可见按钮，两者均保持该按钮；若没有可见按钮，焦点保持为空

#### Scenario: 不可见与非 Button 节点不可聚焦

- **WHEN** 布局中包含不可见按钮、被滚动、受限 `translate` 或隐藏裁剪排除的按钮、零尺寸按钮、标签和面板容器
- **THEN** 这些节点不进入焦点候选序列，焦点只落到当前 `visible == true` 的 `Button` 节点，滚轮不改变该候选或当前焦点

#### Scenario: 混合轴滚动不改变焦点候选或当前焦点

- **WHEN** 布局包含位于 x=`Scroll`/y=`Visible` 与 x=`Visible`/y=`Auto` 容器内的多个可见按钮，当前焦点位于其中一个按钮，连续派发会更新两轴偏移的 `Wheel`
- **THEN** 每次 `Wheel` 返回空消息，当前焦点节点保持不变且不触发 `Tab` 遍历；后续 `Tab` 候选只按当前布局中 `visible == true` 的 `Button` 先序序列计算

### Requirement: 焦点转移、重新布局复核与作用域

系统 SHALL 仅在当前布局修订内承诺焦点节点身份。成功指针点击 SHALL 将焦点转移到目标到根路径上最近的可见 `Button`；路径上不存在可见 `Button` 时焦点保持不变。有效或无效 `Wheel` SHALL NOT 转移、清除或改变焦点，即使其更新了 x 轴、y 轴或不同容器的滚动偏移。每次 `sync` 生成新布局时，系统 SHALL 使用旧焦点的 `source_path` 与 `source_id` 复核：仅当同一路径在新布局中仍对应可见 `Button` 且 `source_id` 相等时保留焦点，否则清除焦点，不自动改聚焦其他按钮。

#### Scenario: 成功点击可见按钮转移焦点

- **WHEN** 焦点在按钮 A 或为空时，用户对按钮 B 或位于按钮 B 内的子树完成一次有效点击
- **THEN** 焦点移动到目标到根路径上最近的可见按钮 B；若目标路径没有可见按钮，焦点保持原值

#### Scenario: 状态更新后同结构按钮保留焦点

- **WHEN** 焦点位于带确定 `source_path` 与 `source_id` 的可见按钮，随后视图因状态变化重建但该按钮仍位于相同路径、具有相同 ID 且可见，再调用 `sync`
- **THEN** 焦点迁移到新布局中对应按钮节点，`focused_node()` 返回新的有效节点 ID，既有滚动键按同步规则保留或清理

#### Scenario: 按钮消失或不再可聚焦时清除焦点

- **WHEN** 焦点按钮在重新生成的视图中被删除、移动到不同 `source_path`、因受限 `translate` 或裁剪变化变为不可见、被裁剪排除或标签不再是 `Button`，随后调用 `sync`；或已聚焦时派发有效 `Wheel`
- **THEN** `sync` 后焦点被清除为无，不自动聚焦到其他按钮；有效 `Wheel` 则保持原焦点，且不以过期节点 ID 参与后续键盘激活

#### Scenario: 逐轴滚轮保持当前焦点节点身份

- **WHEN** 当前焦点位于可见按钮，连续派发有限 `Wheel` 使 x/y 增量分别更新两个不同滚动容器的偏移，且按钮仍在当前布局中可见
- **THEN** 每次派发均返回空消息且不改变焦点；`focused_node()` 仍指向当前布局中同一按钮节点，不自动转移或清除焦点

### Requirement: Enter 与 Space 键盘激活

系统 SHALL 在当前焦点指向有效可见 `Button` 时，把 `KeyDown` 的 `Enter` 或 `Space` 转换为以该焦点按钮为起点的 `click` 冒泡路由，使用与指针点击相同的节点内绑定顺序与父链顺序输出类型化消息。键盘激活 SHALL NOT 改变焦点、任一轴滚动偏移或指针按下次态；`KeyUp` SHALL NOT 重复激活；无焦点或失效焦点 SHALL NOT 输出消息。`Shift` 仅影响 `Tab`，不改变 `Enter`/`Space` 的激活结果。

#### Scenario: Enter 激活焦点按钮并冒泡

- **WHEN** 焦点位于可见按钮且该按钮或其祖先绑定 `click`，派发一次 `KeyDown(Enter)`
- **THEN** 从焦点按钮沿父链到根依次输出所有 `click` 绑定消息，焦点、x/y 滚动偏移与按下次态保持不变

#### Scenario: Space 激活与 KeyUp 不重复触发

- **WHEN** 焦点位于可见按钮，先派发 `KeyDown(Space)`，随后派发 `KeyUp(Space)`
- **THEN** `KeyDown(Space)` 产生一次与点击一致的激活输出，`KeyUp(Space)` 返回空消息且不再次激活

#### Scenario: 无有效焦点时不激活

- **WHEN** 当前没有焦点、焦点节点已不是可见按钮或焦点指向的节点不存在，派发 `KeyDown(Enter)` 或 `KeyDown(Space)`
- **THEN** 返回空消息，不 panic，也不产生任何点击绑定输出

#### Scenario: 键盘激活不改写逐轴滚动状态

- **WHEN** 交互会话已通过 `Wheel` 在 x 轴和 y 轴容器分别累计非零偏移，焦点位于可见按钮，依次派发 `KeyDown(Enter)`、`KeyUp(Enter)`、`KeyDown(Space)` 与 `KeyUp(Space)`
- **THEN** 每次 `KeyDown` 只输出一次既有 `click` 冒泡消息，`KeyUp` 返回空消息，焦点、两个 `source_path` 的 x/y 偏移与按下次态均保持不变

### Requirement: 类型化消息输出与确定性事件重放

系统 SHALL 由 `dispatch` 返回按确定顺序排列的类型化消息 `Vec<M>`，且不得依赖随机性、时钟、线程调度或无序容器迭代。`Wheel` SHALL 始终返回空消息，其唯一可观察副作用是按 `delta.x` 与 `delta.y` 分别更新最近同轴 `Scroll`/`Auto` 祖先对应 `source_path` 的钳制偏移并重算布局。`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 被查找或更新，一个轴无滚动祖先不得阻止另一轴更新，受限 `translate` SHALL NOT 被解释为滚动状态或改变滚动身份。对于相同初始输入、同步边界、滚动状态与事件序列，运行时 SHALL 产生完全相同的消息、焦点、滚动偏移、布局最终几何、裁剪、可见性与显示列表结果。

#### Scenario: 相同输入脚本重复执行得到一致结果

- **WHEN** 使用相同视图、样式、视口与同步边界，对两个独立运行时实例重放包含 `Clip` 路径、`Scroll`/`Auto` 滚动、受限 `translate`、无效滚轮、指针与键盘事件的相同脚本
- **THEN** 每一步消息、焦点、滚动偏移与布局节点、最终几何、裁剪和可见性逐项一致

#### Scenario: 同节点多绑定顺序稳定

- **WHEN** 某节点按顺序拥有多个 `name == "click"` 的绑定，并对该节点触发点击或键盘激活；另派发若干有效或无效 `Wheel`
- **THEN** 每次点击或键盘激活严格保持绑定的原始声明顺序，所有 `Wheel` 均返回空消息且不产生点击输出，重复执行不发生顺序或偏移漂移

#### Scenario: 无关输入产生稳定空输出

- **WHEN** 派发不触发任何点击、焦点转移、键盘激活或滚动状态变化的无效、移动、无命中或无滚动祖先输入
- **THEN** 返回空消息，并保持所有可观察状态与重放前一致

#### Scenario: 混合轴滚轮与同步边界重放确定一致

- **WHEN** 对两个独立运行时实例使用相同视图、样式、视口与同步边界，重放包含有限 x/y 滚轮命中不同容器、无滚动祖先、非有限 `Wheel` 以及改变单轴可滚动性的 `sync` 的相同脚本
- **THEN** 每一步的消息列表、焦点、每个 `source_path` 的 x/y 偏移、当前布局节点、最终几何、裁剪与可见性逐项一致，不因轴顺序、容器迭代或运行次数产生漂移

#### Scenario: Clip 路径滚轮与同步确定无副作用

- **WHEN** 目标父链只含 `Clip`、`Hidden` 与 `Visible`，派发有限或非有限 `Wheel`，随后同步移除或改为仅 `Clip` 的旧可滚动容器
- **THEN** 滚轮返回空消息且不改变任何状态，同步清理不再可滚动的 `source_path` 键且不产生消息

#### Scenario: 含 translate 的显示、命中与同步事件序列重放一致
- **WHEN** 对两个独立运行时实例重放包含受限 `translate`、固定隔离、裁剪、显式 `z-index` 和混合轴滚动的相同脚本，并在状态更新后改变 `translate` 与滚动状态再调用 `sync`，随后在最终几何位置派发按下与释放
- **THEN** 每一步的消息列表、焦点、滚动偏移、布局修订、最终 `border_box`、`translate`、`clip_rect`、`visible`、`stacking_order`、显示列表与命中目标逐项一致，旧平移位置不触发按钮点击

### Requirement: 垂直切片集成与状态更新

`rgui-vertical-slice` SHALL 提供基于 `rgui-runtime` 的无窗口交互会话，把规范输入派发给运行时，把返回的 `CounterCardEvent` 按顺序交给既有组件 `update`，并在状态或视图变化后同步新布局。会话 SHALL 保留既有 `VerticalSlice` 的 `state`、`display_list` 与 `dispatch` 公开行为，不改变 CPU/GPU 渲染契约；新增滚轮输入、单轴滚动状态或混合轴同步不得改变既有按钮点击、键盘激活与计数更新语义。

#### Scenario: 按真实按钮几何点击驱动计数与显示列表

- **WHEN** 交互会话从当前 `LayoutTree` 查找可见 `Button` 的实际边框盒，并在其中点派发按下与释放事件
- **THEN** 运行时输出按钮绑定的 `CounterCardEvent`，会话调用既有 `update` 递增计数，`display_list()` 的按钮背景色反映更新后的激活状态

#### Scenario: 键盘可完成 Tab 与 Enter/Space 交互

- **WHEN** 在交互会话中派发 `Tab` 聚焦按钮，再分别派发 `KeyDown(Enter)` 与 `KeyDown(Space)`
- **THEN** 每次激活都通过类型化消息驱动计数递增；状态更新后重建视图并同步布局仍保持同结构按钮焦点，可继续键盘操作

#### Scenario: 原有垂直切片与渲染接口不回归

- **WHEN** 调用既有 `VerticalSlice::display_list` 与 `VerticalSlice::dispatch`，或运行原 CPU/GPU 垂直切片渲染验证，并派发无滚动祖先的滚轮输入
- **THEN** 旧接口签名、状态更新结果、显示列表及 CPU/GPU 输出保持在原有契约与容差内，滚轮返回空消息且不触发计数变化

#### Scenario: 混合轴滚动同步后按钮交互仍按真实几何工作

- **WHEN** 交互会话同步包含 x=`Scroll`/y=`Visible` 与 x=`Visible`/y=`Auto` 容器的视图，派发有限 `Wheel` 更新两轴偏移并同步布局，再在当前可见 `Button` 的最终边框盒内执行按下与释放
- **THEN** 会话仍通过 `CounterCardEvent` 与既有 `update` 递增计数，`display_list()` 反映更新后状态；滚轮本身返回空消息且不改变焦点、按下状态或既有键盘激活语义

#### Scenario: 平移按钮的显示、命中与状态更新共享最终几何
- **WHEN** 交互会话同步一个包含受限 `translate`、裁剪与显式 `z-index` 的视图，其中可见 `Button` 的最终边框盒部分位于裁剪区内，先在平移前位置尝试按下与释放，再在当前最终边框盒与 `clip_rect` 交集内按下与释放
- **THEN** `display_list()` 的按钮命令矩形等于包含平移的最终 `border_box`、裁剪等于最终 `clip_rect`；平移前位置不更新计数，最终位置通过 `CounterCardEvent` 驱动 `update` 递增计数并同步新的显示状态

### Requirement: 有效 transform 上下文与固定条件隔离统一进入命中、显示和重放
系统 SHALL 仅通过布局树已确定的最终 `border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order` 与层叠上下文结果执行指针命中、显示列表消费、滚轮目标解析、焦点复核和事件重放。有效 `Style.transform` SHALL 改变层叠上下文与包含块候选的规则由布局树内部完成，交互运行时 SHALL NOT 重新读取样式、推断零平移、重算包含块或原子层叠顺序。仅当固定节点路径上不存在有效 `transform` 祖先时，固定边界才重置祖先滚动、视觉累计与裁剪；存在有效 `transform` 祖先时，其最终几何、裁剪与命中按普通累计路径进入运行时。缺省 `transform` 与显式 `translate(0, 0)` 的层叠差异 SHALL 通过当前布局修订的最终 `stacking_order` 体现，相同输入脚本须确定重放相同结果。

#### Scenario: Auto transform 原子上下文决定交互目标

- **WHEN** 一个显式 `translate(0, 0)` 且 `z-index: auto` 的原子上下文与外部重叠节点同时覆盖查询点，并分别派发点击与滚轮事件
- **THEN** 运行时使用布局树写入的最终 `stacking_order` 与裁剪结果选择精确目标和滚动祖先，不把零平移视为缺省 `transform`，也不在命中时重排内部后代

#### Scenario: 固定节点按 transform 祖先条件消费裁剪与点击

- **WHEN** 两个结构相同的固定按钮分别位于有、无有效 `transform` 祖先的滚动裁剪路径中，其中一个按钮位于祖先裁剪区外但视口内
- **THEN** 无有效 `transform` 祖先的固定按钮按视口隔离规则仍可命中；有有效 `transform` 祖先的固定按钮受祖先最终裁剪约束，位于裁剪区外时不命中，移入有效裁剪区后恢复点击且消息顺序稳定

#### Scenario: 含零平移与条件固定隔离的脚本重放一致

- **WHEN** 对两个独立运行时实例重放包含缺省 `transform`、显式 `translate(0, 0)`、有效 transform 祖先、条件固定裁剪、滚动与同步边界的相同事件脚本
- **THEN** 每一步消息、焦点、滚动偏移、布局修订、最终几何、`clip_rect`、`visible`、`stacking_order`、显示列表与命中目标逐项一致

### Requirement: 兼容性、安全治理与版本 1.14 文档证据
本轮改造 SHALL 保持既有单值 `overflow`、五变体兼容语义、无 `transform` 时的零偏移零平移视觉基线、`style!` 既有语法、组件职责、CPU/GPU 输出与无环向下依赖拓扑不变，同时公开五变体 `Overflow`、`overflow_clip_margin`、逐轴权威字段与兼容聚合投影、单个 `clip_rect`、受限静态 `Transform::Translate` 及既有布局入口签名。有效 `Style.transform` SHALL 通过布局树参与层叠上下文、原子排序、绝对与固定包含块候选、根与节点自身后代候选及固定条件隔离，并由最终裁剪、显示列表、命中与事件重放统一消费；正常流、滚动身份/范围/偏移与粘性求解输入仍保持不变。显式 `translate(0, 0)` 与缺省 `transform` SHALL 保持可区分。工作区 SHALL 继续禁止 `unsafe`、运行动态引擎、JIT、tracing GC 与运行期 HTML/CSS/JS 解析器。系统 SHALL 更新语言、几何、架构、蓝图与验证文档至版本 `1.14`，记录有效 transform 判定、`Auto` 原子上下文、包含块候选、固定条件隔离、最终几何消费、实际命令与结果，并移除过期未实现声明。

#### Scenario: 自动化依赖与安全门禁通过

- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与 Rust 静态检查
- **THEN** 依赖拓扑保持向下无环，组件不依赖运行时或具体后端，运行动态引擎闭包不含禁用项，源码无 `unsafe`，格式、Clippy、测试、包含块/层叠最终几何一致性与 CPU/GPU 基线门禁全部通过

#### Scenario: 文档准确说明 1.14 能力与边界

- **WHEN** 开发者阅读交互运行时、语言、几何、架构与蓝图文档
- **THEN** 能确认滚轮和同步只识别 `Scroll`/`Auto`，`Clip` 不建立滚动状态，`overflow_clip_margin` 只扩展 `Clip` 轴，有效 `Style.transform.is_some()`（含零平移）触发上下文并参与包含块，固定隔离只在无有效 transform 祖先时发生，显示、命中与重放只消费布局树最终结果，版本为 `1.14`，且明确完整 CSS `transform`、完整裁剪边距、滚动条、惯性/吸附、grid、增量布局与完整无障碍等非目标

#### Scenario: 蓝图记录可复现 1.14 验证证据

- **WHEN** 本轮验证完成后检查架构、框架蓝图第 6.1、6.4、6.8 节、成熟度/版本表与验证记录
- **THEN** 已覆盖能力、剩余差距、版本 `1.14`、验证命令与结果与实际执行一致，不包含未经运行验证的完成声明
