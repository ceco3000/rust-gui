# headless-interaction-runtime Specification

## Purpose
定义 rgui 无窗口交互运行时基础契约：以当前布局修订为唯一目标几何真值，提供规范化输入事件、命中目标到根的确定性冒泡、按下/释放点击判定、可见 `Button` 焦点遍历、`Enter`/`Space` 键盘激活、类型化消息输出与可重复事件重放，并通过垂直切片证明输入可驱动组件状态更新。本轮只建立无窗口交互基础，不代表完整 GUI 运行时。

## Requirements

### Requirement: 独立且后端无关的交互运行时边界

系统 SHALL 提供独立 workspace crate `rgui-runtime`，以 `rgui-lang` 与 `rgui-graphics-core` 为直接 GUI 依赖，公开持有当前视图与布局修订的 `InteractionRuntime<M>` 及其创建、同步、派发、布局查询和焦点查询入口。运行时 SHALL 以显式所有权保存按下次态、焦点状态和按稳定 `source_path` 索引的确定有序滚动偏移状态，不依赖全局可变状态、具体 CPU/GPU 后端、组件、平台适配或运行期动态引擎。创建、同步、滚轮派发和布局复核 SHALL 使用 `rgui-lang` 公开的显式滚动布局入口；运行时 SHALL NOT 修改调用方传入的视图或样式。

#### Scenario: 运行时依赖方向保持向下
- **WHEN** 对 workspace 执行依赖元数据与运行期依赖闭包审计
- **THEN** `rgui-runtime` 的正常依赖包含 `rgui-lang` 与 `rgui-graphics-core`，不包含 `rgui-graphics-cpu`、`rgui-graphics-gpu`、组件包、平台包或宏解析依赖；所有组件包均不直接或间接依赖 `rgui-runtime`

#### Scenario: 运行时显式消费视图与布局输入
- **WHEN** 调用方使用 `ViewNode<M>`、`StyleSheet` 与 `RenderTarget` 构造或同步 `InteractionRuntime<M>`，随后派发指针、键盘或有效 `Wheel` 事件
- **THEN** 运行时从当前视图计算并持有当前 `LayoutTree` 与滚动状态，返回类型化消息 `Vec<M>` 供调用方处理，不需要访问全局状态或调用绘制后端

### Requirement: 规范化输入事件与有限值边界

系统 SHALL 定义可比较的规范输入事件，覆盖指针移动、指针按下、指针释放、`Wheel { position: Point, delta: Point }`，以及 `Tab`、`Enter`、`Space` 的键盘按下和释放；键盘事件 SHALL 携带是否按下 Shift 的修饰信息。输入事件 SHALL 支持 `Debug + Clone + Copy + PartialEq`，坐标 SHALL 使用与 `LayoutTree` 几何一致的视口局部逻辑坐标。指针、滚轮位置或滚轮增量的任一坐标分量非有限时 SHALL 被视为无效输入，不命中目标、不输出消息、不改变滚动偏移、当前布局、按下次态或焦点。有效 `PointerMove` 在当前阶段 SHALL 不产生点击或焦点转移；`Wheel` SHALL 始终返回空消息，不形成点击或焦点转移，也不改变或清除尚未完成的按下状态。

#### Scenario: 规范输入可比较且覆盖所需动作
- **WHEN** 测试构造指针移动、按下、释放、`Wheel { position, delta }` 以及 `Tab`/`Enter`/`Space` 的按下与释放事件
- **THEN** 事件均可克隆、复制、调试并逐项比较相等性，滚轮可表达有限位置与方法增量，键盘事件可表达是否按下 Shift，且不引入序列化或平台类型依赖

#### Scenario: 非有限指针输入安全无效
- **WHEN** 调用方向运行时派发含 `NaN` 或正负无穷坐标的指针事件，或 `position`/`delta` 任一坐标分量非有限的 `Wheel`
- **THEN** `dispatch` 返回空消息，不命中任何节点，不改变滚动偏移表、当前布局、已有按下次态和当前焦点，也不 panic

#### Scenario: 指针移动不隐式触发点击或焦点变化
- **WHEN** 对有效有限坐标派发 `PointerMove`，或在无有效滚动祖先处派发有效有限 `Wheel`
- **THEN** 返回空消息，不形成点击，不改变焦点，也不清除或替换尚未完成的按下目标

### Requirement: 事件绑定与布局修订保持同源

系统 SHALL 在每次创建或同步运行时的时候，由同一 `ViewNode`、`StyleSheet` 与 `RenderTarget` 结合运行时当前滚动状态计算当前 `LayoutTree`，并递增布局修订标识。事件绑定 SHALL 通过 `LayoutNode.source_path` 从当前视图解析，不得依据无序集合或过期的布局节点身份决定消息顺序。同步新布局 SHALL 清除尚未完成的指针按下状态，且同步本身 SHALL 不产生消息。`sync` SHALL 以稳定 `source_path` 保留新视图中仍存在且仍为 `Overflow::Scroll` 或 `Overflow::Auto` 的滚动键，清除已消失或不再可滚动的键，并按新视图的正常流内容范围重新归一化与钳制保留的偏移；旧布局 `LayoutNodeId` SHALL NOT 作为滚动状态键。

#### Scenario: 同步后路由使用新布局与新视图
- **WHEN** 调用方在状态变化后重建视图并调用 `sync`，随后派发指针、键盘或滚轮事件
- **THEN** 运行时使用新布局与新视图执行命中、焦点候选、滚动祖先查找和事件绑定解析，旧布局的节点身份不再参与路由

#### Scenario: 跨布局修订的按下与释放不形成点击
- **WHEN** 一次有效 `PointerPress` 命中某节点后，调用方在对应 `PointerRelease` 前调用 `sync` 同步了新的布局
- **THEN** 按下次态被清除，随后即使释放点命中新布局中的节点也不产生 `click` 消息

#### Scenario: sync 保留仍存在滚动键并清除消失或不可滚动键
- **WHEN** 运行时已对两个可滚动容器累计偏移，随后 `sync` 的新视图中一个容器仍存在且仍为 `Scroll`/`Auto`，另一个被移除或改为 `Hidden`，且保留容器的内容范围发生变化
- **THEN** 保留键按新视图与新范围重新钳制并参与布局，已消失或不再可滚动的键被移除，同步不产生消息，也不沿用旧布局节点 ID

### Requirement: 指针命中与目标到根的确定冒泡

系统 SHALL 仅通过当前 `LayoutTree::hit_test` 解析指针目标，并复用其可见性、半开边框盒、滚动后的最终几何、裁剪与层叠顺序语义。一次成功点击 SHALL 从精确目标节点开始，沿 `parent` 链逐级向上直到根节点，收集每个节点上名称为 `click` 的事件绑定；同一节点内 SHALL 按 `ViewNode.events` 的原始绑定顺序输出消息，目标节点优先于祖先节点。无命中、不可见、滚动或隐藏裁剪外目标 SHALL NOT 产生消息。`Wheel` SHALL 使用同一 `hit_test` 目标解析规则，但 SHALL NOT 进入点击冒泡路由。

#### Scenario: 目标与祖先绑定按目标优先顺序冒泡
- **WHEN** 指针成功点击同时位于目标节点和其父节点命中区域内的按钮或容器，且目标节点和父节点均绑定 `click`
- **THEN** 输出消息先包含目标节点按绑定顺序产生的全部点击消息，再包含父节点按绑定顺序产生的全部点击消息，直到根节点

#### Scenario: 重叠节点命中上层目标
- **WHEN** 两个可见兄弟节点在指针点处重叠且后者按层叠顺序位于上层，执行匹配的按下与释放
- **THEN** 运行时以 `hit_test` 返回的靠后兄弟节点作为点击目标并据此冒泡，而不以靠前兄弟节点产生消息

#### Scenario: 无命中与不可见节点不产生消息
- **WHEN** 在视口空白、视口外、零尺寸、不可见或被滚动或隐藏裁剪排除的节点位置执行指针按下与释放
- **THEN** 不命中任何目标，返回空消息，不改变焦点；滚轮事件同样不触发 `click` 绑定

### Requirement: 按下与释放的点击判定状态机

系统 SHALL 在有效 `PointerPress` 命中节点时记录当前布局修订号与精确目标 `LayoutNodeId`。有效 `PointerRelease` SHALL 仅在存在按下次态、布局修订相同且释放命中节点与按下目标完全相同时产生恰好一次 `click`；释放到其他节点、无命中、未按下先释放或布局修订变化 SHALL NOT 产生点击。有效释放 SHALL 清除按下次态；新的有效按下 SHALL 替换旧按下。有效 `Wheel` SHALL NOT 产生点击、SHALL NOT 清除或替换按下次态；非有限输入 SHALL 保持无效输入语义；本轮 SHALL NOT 实现 pointer capture 或跨节点重定向。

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

### Requirement: 可见 Button 焦点模型与确定性遍历

系统 SHALL 仅把当前布局中 `visible == true` 且 `tag == Tag::Button` 的节点作为焦点候选，并按布局树先序遍历顺序排列。`KeyDown` 的 `Tab` 在未按 Shift 时 SHALL 前进到下一个候选并在末尾回绕，按下 Shift 时 SHALL 后退到上一个候选并在首端回绕；无有效焦点时正向选择首候选、反向选择尾候选；只有一个候选时保持该候选，无候选时保持无焦点。`KeyUp` 的 `Tab` SHALL NOT 改变焦点，焦点遍历 SHALL NOT 输出消息。有效 `Wheel` SHALL NOT 改变当前焦点或触发遍历。

#### Scenario: Tab 与 Shift+Tab 在候选间循环
- **WHEN** 当前布局包含三个可见按钮且焦点位于第一个按钮，依次派发 `KeyDown(Tab)` 与 `KeyDown(Tab, Shift)`
- **THEN** 焦点先移动到第二个按钮，再返回第一个按钮；从最后一个按钮正向 `Tab` 回到第一个按钮，从第一个按钮反向 `Shift+Tab` 到最后一个按钮

#### Scenario: 无焦点和单按钮的遍历边界
- **WHEN** 当前无焦点且布局中有多个可见按钮时分别派发 `Tab` 与 `Shift+Tab`
- **THEN** `Tab` 聚焦首个可见按钮，`Shift+Tab` 聚焦最后一个可见按钮；若只有一个可见按钮，两者均保持该按钮；若没有可见按钮，焦点保持为空

#### Scenario: 不可见与非 Button 节点不可聚焦
- **WHEN** 布局中包含不可见按钮、被滚动或隐藏裁剪排除的按钮、零尺寸按钮、标签和面板容器
- **THEN** 这些节点不进入焦点候选序列，焦点只落到当前 `visible == true` 的 `Button` 节点，滚轮不改变该候选或当前焦点

### Requirement: 焦点转移、重新布局复核与作用域

系统 SHALL 仅在当前布局修订内承诺焦点节点身份。成功指针点击 SHALL 将焦点转移到目标到根路径上最近的可见 `Button`；路径上不存在可见 `Button` 时焦点保持不变。有效 `Wheel` SHALL NOT 转移、清除或改变焦点。每次 `sync` 生成新布局时，系统 SHALL 使用旧焦点的 `source_path` 与 `source_id` 复核：仅当同一路径在新布局中仍对应可见 `Button` 且 `source_id` 相等时保留焦点，否则清除焦点，不自动改聚焦其他按钮。

#### Scenario: 成功点击可见按钮转移焦点
- **WHEN** 焦点在按钮 A 或为空时，用户对按钮 B 或位于按钮 B 内的子树完成一次有效点击
- **THEN** 焦点移动到目标到根路径上最近的可见按钮 B；若目标路径没有可见按钮，焦点保持原值

#### Scenario: 状态更新后同结构按钮保留焦点
- **WHEN** 焦点位于带确定 `source_path` 与 `source_id` 的可见按钮，随后视图因状态变化重建但该按钮仍位于相同路径、具有相同 ID 且可见，再调用 `sync`
- **THEN** 焦点迁移到新布局中对应按钮节点，`focused_node()` 返回新的有效节点 ID，既有滚动键按同步规则保留或清理

#### Scenario: 按钮消失或不再可聚焦时清除焦点
- **WHEN** 焦点按钮在重新生成的视图中被删除、移动到不同 `source_path`、变为不可见、被裁剪排除或标签不再是 `Button`，随后调用 `sync`；或已聚焦时派发有效 `Wheel`
- **THEN** `sync` 后焦点被清除为无，不自动聚焦到其他按钮；有效 `Wheel` 则保持原焦点，且不以过期节点 ID 参与后续键盘激活

### Requirement: Enter 与 Space 键盘激活

系统 SHALL 在当前焦点指向有效可见 `Button` 时，把 `KeyDown` 的 `Enter` 或 `Space` 转换为以该焦点按钮为起点的 `click` 冒泡路由，使用与指针点击相同的节点内绑定顺序与父链顺序输出类型化消息。键盘激活 SHALL NOT 改变焦点、滚动偏移或指针按下次态；`KeyUp` SHALL NOT 重复激活；无焦点或失效焦点 SHALL NOT 输出消息。`Shift` 仅影响 `Tab`，不改变 `Enter`/`Space` 的激活结果。

#### Scenario: Enter 激活焦点按钮并冒泡
- **WHEN** 焦点位于可见按钮且该按钮或其祖先绑定 `click`，派发一次 `KeyDown(Enter)`
- **THEN** 从焦点按钮沿父链到根依次输出所有 `click` 绑定消息，焦点、滚动偏移与按下次态保持不变

#### Scenario: Space 激活与 KeyUp 不重复触发
- **WHEN** 焦点位于可见按钮，先派发 `KeyDown(Space)`，随后派发 `KeyUp(Space)`
- **THEN** `KeyDown(Space)` 产生一次与点击一致的激活输出，`KeyUp(Space)` 返回空消息且不再次激活

#### Scenario: 无有效焦点时不激活
- **WHEN** 当前没有焦点、焦点节点已不是可见按钮或焦点指向的节点不存在，派发 `KeyDown(Enter)` 或 `KeyDown(Space)`
- **THEN** 返回空消息，不 panic，也不产生任何点击绑定输出

### Requirement: 类型化消息输出与确定性事件重放

系统 SHALL 由 `dispatch` 返回按确定顺序排列的类型化消息 `Vec<M>`，且 SHALL NOT 依赖随机性、时钟、线程调度或无序容器迭代决定结果。`Wheel` SHALL 始终返回空消息；其唯一可观察副作用是按最近可滚动祖先更新指定 `source_path` 的钳制滚动偏移并重算当前布局最终几何。对于相同初始视图、样式、视口、相同布局同步边界、相同滚动状态与相同输入事件序列，运行时 SHALL 产生完全相同的每步消息序列、焦点节点、滚动偏移与布局结果。测试层 SHALL 提供脚本化重放或等价测试能力，按步骤收集输入、消息、焦点、布局与滚动几何供断言。

#### Scenario: 相同输入脚本重复执行得到一致结果
- **WHEN** 使用相同视图、样式、视口和相同同步边界，对两个独立运行时实例重放包含有限 `Wheel`、指针与键盘事件的完全相同脚本
- **THEN** 每一步返回的消息列表、焦点节点、滚动偏移与当前布局节点、最终几何、裁剪和可见性逐项一致，运行时之间没有共享可变状态

#### Scenario: 同节点多绑定顺序稳定
- **WHEN** 某节点按顺序拥有多个 `name == "click"` 的绑定，并对该节点触发点击或键盘激活；另派发若干有效或无效 `Wheel`
- **THEN** 每次点击或键盘激活严格保持绑定的原始声明顺序，所有 `Wheel` 均返回空消息且不产生点击输出，重复执行不发生顺序或偏移漂移

#### Scenario: 无关输入产生稳定空输出
- **WHEN** 派发不触发任何点击、焦点转移、键盘激活或滚动状态变化的无效、移动、无命中或无滚动祖先输入
- **THEN** 返回空消息，并保持所有可观察状态与重放前一致

### Requirement: 垂直切片集成与状态更新

`rgui-vertical-slice` SHALL 提供基于 `rgui-runtime` 的无窗口交互会话，把规范输入派发给运行时，把返回的 `CounterCardEvent` 按顺序交给既有组件 `update`，并在状态或视图变化后同步新布局。会话 SHALL 保留既有 `VerticalSlice` 的 `state`、`display_list` 与 `dispatch` 公开行为，不改变 CPU/GPU 渲染契约；新增滚轮输入不得改变既有按钮点击、键盘激活与计数更新语义。

#### Scenario: 按真实按钮几何点击驱动计数与显示列表
- **WHEN** 交互会话从当前 `LayoutTree` 查找可见 `Button` 的实际边框盒，并在其中点派发按下与释放事件
- **THEN** 运行时输出按钮绑定的 `CounterCardEvent`，会话调用既有 `update` 递增计数，`display_list()` 的按钮背景色反映更新后的激活状态

#### Scenario: 键盘可完成 Tab 与 Enter/Space 交互
- **WHEN** 在交互会话中派发 `Tab` 聚焦按钮，再分别派发 `KeyDown(Enter)` 与 `KeyDown(Space)`
- **THEN** 每次激活都通过类型化消息驱动计数递增；状态更新后重建视图并同步布局仍保持同结构按钮焦点，可继续键盘操作

#### Scenario: 原有垂直切片与渲染接口不回归
- **WHEN** 调用既有 `VerticalSlice::display_list` 与 `VerticalSlice::dispatch`，或运行原 CPU/GPU 垂直切片渲染验证，并派发无滚动祖先的滚轮输入
- **THEN** 旧接口签名、状态更新结果、显示列表及 CPU/GPU 输出保持在原有契约与容差内，滚轮返回空消息且不触发计数变化

### Requirement: 兼容性、安全治理与文档证据

本轮改造 SHALL 保持现有零偏移布局算法、命中语义、宏语法、组件职责、CPU/GPU 输出与无环向下依赖拓扑不变。工作区 SHALL 继续禁止 `unsafe`、运行动态引擎、JIT、tracing GC 与运行期 HTML/CSS/JS 解析器，并把 `rgui-runtime`、`ScrollOffset`、滚轮事件与 `source_path` 滚动状态纳入依赖、安全与确定性审计。系统 SHALL 提供滚动容器与交互运行时基础文档，并更新架构、蓝图与验证记录中的实际能力、限制和证据，不得把本阶段描述为完整 GUI 或完整 CSS 滚动运行时。

#### Scenario: 自动化依赖与安全门禁通过
- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与 Rust 静态检查
- **THEN** 依赖拓扑保持向下无环，组件不依赖运行时或具体后端，运行期依赖闭包不含禁用引擎，源码无 `unsafe`，格式、Clippy、测试与 CPU/GPU 基线门禁通过

#### Scenario: 文档准确说明基础能力与边界
- **WHEN** 开发者只阅读交互运行时文档、架构说明与蓝图
- **THEN** 能确认如何同步视图与滚动状态、派发 `Wheel`、按 `source_path` 查找最近 `Scroll`/`Auto` 祖先、累加并钳制偏移、重算布局、读取焦点与理解点击/冒泡/键盘/重放语义；同时明确滚动条、惯性/吸附、滚动事件消息、平台滚轮映射、分轴 `overflow`、完整 CSS 滚动包含块、原生窗口、IME、pointer capture、异步调度、动画、完整无障碍与运行期样式仍属于后续能力

#### Scenario: 蓝图记录可复现验证证据
- **WHEN** 本轮验证完成后检查架构、框架蓝图第 6.1、6.4、6.8 节、成熟度/版本表与验证记录
- **THEN** 已覆盖能力、剩余差距、版本 `1.10`、验证命令与结果与实际执行一致，不包含未经验证的“已完成完整运行时”或“已完成完整滚动系统”声明
