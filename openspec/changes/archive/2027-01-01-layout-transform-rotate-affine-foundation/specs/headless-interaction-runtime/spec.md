# headless-interaction-runtime Specification

## REMOVED Requirements

### Requirement: 独立且后端无关的交互运行时边界（版本 1.15）
**Reason**: 独立后端无关运行时保持，滚动状态规则扩展为不因 Translate/Scale/Rotate/原点建立、删除或迁移，并消费 1.16 精确几何。
**Migration**: 改用下方“独立后端无关运行时、滚动状态与 1.16 真值边界（版本 1.16）”。

### Requirement: 规范化输入事件与有限值边界（版本 1.15）
**Reason**: 输入规范化与有限值安全保持，但消费的最终几何、裁剪与局部命中升级为精确凸多边形和逆仿射。
**Migration**: 改用下方“规范化输入事件、有限值边界与无效输入原子性（版本 1.16）”。

### Requirement: 事件绑定与布局修订保持同源（版本 1.15）
**Reason**: 事件绑定与布局修订同源保持，`sync` 后的最终几何消费范围扩展至旋转、仿射与精确凸裁剪。
**Migration**: 改用下方“事件绑定、布局修订与滚动同步同源（版本 1.16）”。

### Requirement: 指针命中与目标到根的确定冒泡（版本 1.15）
**Reason**: 命中不再使用缩放后轴对齐矩形与 `clip_rect` 真值，而须先查精确 `clip_polygon`、再逆仿射到局部 `local_border_box`，奇异矩阵不可命中。
**Migration**: 改用下方“精确裁剪与逆仿射命中及确定冒泡（版本 1.16）”。

### Requirement: 按下与释放的点击判定状态机（版本 1.15）
**Reason**: 点击状态机保持，但按下/释放命中与跨修订清除条件消费旋转后的精确几何、悬停/裁剪差分和新布局修订。
**Migration**: 改用下方“点击状态机、可见 Button 焦点与键盘激活（版本 1.16）”。

### Requirement: 可见 Button 焦点模型与确定性遍历（版本 1.15）
**Reason**: 焦点候选仍为当前 `visible == true` 的 Button 先序，但可见性改为精确正面积交集与仿射非奇异判定。
**Migration**: 改用下方“点击状态机、可见 Button 焦点与键盘激活（版本 1.16）”。

### Requirement: 焦点转移、重新布局复核与作用域（版本 1.15）
**Reason**: 焦点转移与 `source_path`/`source_id` 复核保持，重新布局后须按 1.16 精确可见性、旋转裁剪与局部命中复核。
**Migration**: 改用下方“点击状态机、可见 Button 焦点与键盘激活（版本 1.16）”。

### Requirement: Enter 与 Space 键盘激活（版本 1.15）
**Reason**: 键盘激活路由保持，但焦点按钮有效性由精确可见性与当前布局修订确定。
**Migration**: 改用下方“点击状态机、可见 Button 焦点与键盘激活（版本 1.16）”。

### Requirement: 类型化消息输出与确定性事件重放（版本 1.15）
**Reason**: 类型化消息与确定性重放保持，但重放、`display_list`、滚动和命中须消费局部几何、仿射、精确多边形与凸裁剪结果。
**Migration**: 改用下方“类型化消息、确定性事件重放与垂直切片（版本 1.16）”。

### Requirement: 垂直切片集成与状态更新（版本 1.15）
**Reason**: 垂直切片状态更新保持，但按钮显示命令不再假设矩形等于最终 `border_box`，命中和滚动须按精确旋转形状与裁剪执行。
**Migration**: 改用下方“类型化消息、确定性事件重放与垂直切片（版本 1.16）”。

### Requirement: 有效 transform 上下文与固定条件隔离统一进入命中、显示和重放（版本 1.15）
**Reason**: 有效 transform 覆盖 Translate/Scale/Rotate（含零角度），命中、滚动、焦点与重放须消费精确局部几何、仿射、凸裁剪与最终 stacking_order。
**Migration**: 改用下方“有效 transform 上下文、条件固定与 1.16 精确消费（版本 1.16）”。

### Requirement: 兼容性、安全治理与版本 1.15 文档证据（版本 1.15）
**Reason**: 兼容迁移、安全治理与文档证据升级至 1.16，并须记录 `Clip` 从 `Copy` 到 `Clone`、局部空间 SDF 与显示/命中旧断言迁移。
**Migration**: 改用下方“兼容迁移、安全治理与版本 1.16 文档证据（版本 1.16）”。

## ADDED Requirements

### Requirement: 独立后端无关运行时、滚动状态与 1.16 真值边界（版本 1.16）
系统 SHALL 提供独立 workspace crate `rgui-runtime`，以 `rgui-lang` 与 `rgui-graphics-core` 为直接 GUI 依赖，公开持有当前视图、布局修订与确定滚动状态的 `InteractionRuntime<M>` 及创建、同步、派发、布局查询与焦点查询入口。运行时 SHALL 以显式所有权保存按下次态、焦点状态和按稳定 `source_path` 索引的确定有序滚动状态；滚动状态 SHALL 仅由 `Scroll`/`Auto` 轴产生或保留，`Clip`/`Hidden`/`Visible` 轴 MUST NOT 建立可滚动身份。`Translate`、`Scale`、`Rotate`、`transform_origin` 及其最终精确几何 MUST NOT 建立、改写或迁移滚动状态与同步键。运行时 MUST NOT 修改调用方视图或样式，不得依赖全局可变状态、具体 CPU/GPU 后端、组件、平台适配或运行期动态引擎，也不得重算样式、仿射链、精确裁剪或层叠。

#### Scenario: 运行时依赖与输入边界

- **WHEN** 审计 workspace 依赖并构造含 Translate/Scale/Rotate、原点、精确裁剪与滚动的 `InteractionRuntime<M>`
- **THEN** 运行时直接 GUI 依赖仅为 `rgui-lang` 与 `rgui-graphics-core`，不依赖具体后端、组件或平台；实例只消费布局树最终精确字段并返回类型化消息

#### Scenario: Clip/原点/旋转不建立运行时滚动状态

- **WHEN** 视图仅含 Clip/Hidden/Visible 溢出并叠加 Translate/Scale/Rotate、原点或显式零变换，随后派发滚轮
- **THEN** 运行时不保存或更新这些 `source_path` 滚动键，变换与原点不产生滚动身份或偏移，布局与输入状态保持不变

### Requirement: 规范化输入事件、有限值边界与无效输入原子性（版本 1.16）
系统 SHALL 定义可比较的规范输入事件，覆盖 `PointerMove`、`PointerPress`、`PointerRelease`、`Wheel { position, delta }` 与 `Tab`/`Enter`/`Space` 的按下/释放；事件保持 `Debug + Clone + Copy + PartialEq`，坐标为与最终精确几何一致的视口局部逻辑坐标。任一点击/滚轮坐标或增量分量非有限时，整个输入 MUST 原子无效：不命中、不输出消息、不改变滚动、布局、按下次态或焦点，也不 panic。运行时 SHALL 只消费布局树生成的有限局部/最终几何、`visible`、`clip_polygon`、保守 AABB 与 `stacking_order`；`PointerMove` MUST NOT 触发点击或焦点转移，`Wheel` SHALL 返回空消息且不改变按下次态；`KeyUp` 不重复激活。

#### Scenario: 非有限输入整体无效

- **WHEN** 派发含 `NaN`/无穷位置或增量的指针或 `Wheel` 事件，包括仅单轴增量非有限的情况
- **THEN** `dispatch` 返回空消息，不命中、不输出消息、不改变任一轴滚动、布局修订、按下次态或焦点，也不 panic

#### Scenario: 移动、悬停和滚轮不隐式改变点击或焦点

- **WHEN** 派发有限 `PointerMove`，或在无合法滚动祖先处派发有限 `Wheel`，或按下后派发 `Wheel`
- **THEN** 返回空消息，不形成点击、不改变焦点，也不清除或替换未完成的按下目标

### Requirement: 事件绑定、布局修订与滚动同步同源（版本 1.16）
系统 SHALL 在创建或 `sync` 时由同一 `ViewNode`、`StyleSheet`、`RenderTarget` 与当前滚动状态计算 `LayoutTree` 并递增布局修订；事件绑定 SHALL 通过 `source_path` 从当前视图解析，消息顺序不得依赖无序集合或过期节点身份。同步 SHALL 清除按下次态且不产生消息，并以 `source_path` 保留仍至少一轴为 `Scroll`/`Auto` 的滚动键、按新正常流范围逐轴钳制；节点消失或两轴不可滚动时移除键。仅改变 `Translate`/`Scale`/`Rotate`/原点或祖先仿射 SHALL 更新最终精确几何、凸裁剪、可见性与 `stacking_order`，但 MUST NOT 改变滚动键存在性、归属或范围计算；一次有效按下后跨 `sync` 的新布局修订 MUST NOT 形成点击。

#### Scenario: sync 后路由使用新视图、精确几何与新修订

- **WHEN** 调用方改变 Translate/Scale/Rotate、原点或滚动状态并重建视图后调用 `sync`，随后派发指针、键盘或滚轮
- **THEN** 运行时使用新修订的精确 `clip_polygon`、逆仿射命中、最终 `stacking_order` 与新视图解析目标，旧布局或旋转 AABB 不再参与路由

#### Scenario: 滚动键保留/清理与跨修订点击清除

- **WHEN** 新视图中同一 `source_path` 仍至少一轴可滚动、仅剩余轴或范围改变，或节点消失/两轴均不可滚动；同时按下跨越一次 `sync`
- **THEN** 仍可滚动的键按新范围逐轴重新钳制，消失或不可滚动的键移除且不继承旧偏移；同步清除按下次态，跨修订释放不形成点击

### Requirement: 精确裁剪与逆仿射命中及确定冒泡（版本 1.16）
运行时 SHALL 只通过当前 `LayoutTree::hit_test` 解析指针与滚轮目标，并复用其精确 `clip_polygon`、`local_to_final`、`local_border_box`、`visible` 与最终 `stacking_order`；命中有序执行“精确裁剪 → 逆仿射到局部空间 → 本地边框盒”，MUST NOT 使用旋转 AABB 或仅 `clip_rect` 近似，不可逆/奇异矩阵、零宽高或零缩放轴不可命中。成功点击 SHALL 从精确目标沿 `parent` 链到根收集 `click` 绑定，同一节点保持 `ViewNode.events` 顺序，目标优先于祖先；无命中、不可见或裁剪外目标 MUST NOT 产生消息。`Wheel` SHALL 使用同一精确命中规则，并按轴独立选择最近 `Scroll`/`Auto` 滚动祖先，不得触发点击冒泡；无缩放、非均匀缩放、负缩放和旋转裁剪结果 SHALL 与显示列表保持一致。

#### Scenario: 旋转 AABB 角外不命中与目标优先冒泡

- **WHEN** 旋转/非均匀缩放节点同时绑定目标和祖先 `click`，查询旋转 AABB 角外点、精确裁剪内但本地边框外点与有效内点
- **THEN** 前两类点不命中，有效内点从精确目标到根按绑定顺序输出消息，目标优先于祖先，事件顺序确定

#### Scenario: 滚轮按精确几何逐轴选择可滚动祖先

- **WHEN** 在含旋转、非均匀缩放、精确凸裁剪、嵌套可滚动容器和中心原点节点的交点派发有限 `Wheel`
- **THEN** 滚轮与命中使用同一精确结果，并按 `delta.x`/`delta.y` 分别查找最近同轴 `Scroll`/`Auto` 祖先，不触发点击，也不选择 Clip 节点

### Requirement: 点击状态机、可见 Button 焦点与键盘激活（版本 1.16）
按下/释放状态机 SHALL 仅在未跨布局修订的同一有限点命中同一可见节点时形成一次点击并清除按下次态；错位释放、无按下释放、单轴或多轴 `Wheel` 与新按下替换旧按下均不产生错误点击。焦点候选 SHALL 仅为当前布局中 `visible == true` 且 `tag == Tag::Button` 的节点，按布局先序排列；精确正面积裁剪、非奇异仿射和宽高为正共同决定可见性，旋转 AABB 角外与被裁剪排除按钮不可聚焦，负缩放仍正面积可见的按钮保留候选。`KeyDown(Tab)` 正/反向循环，`KeyUp(Tab)` 不改变焦点；成功点击转移焦点到目标到根路径最近可见 Button。`sync` 后按 `source_path` 与 `source_id` 复核，仅同路径同 ID 且仍精确可见的 Button 保留焦点，否则清除且不自动转焦。`KeyDown(Enter/Space)` 在有效可见焦点 Button 上执行与点击相同的冒泡，`KeyUp` 不重复激活，激活不改变焦点、滚动或按下次态。

#### Scenario: 按下释放与跨修订失效

- **WHEN** 在旋转、裁剪与仿射覆盖区内对同一按钮按下释放，随后在旋转 AABB 角外或跨 `sync` 后释放，或按下后派发 `Wheel`
- **THEN** 同一修订内有效点产生一次点击并清除按下次态；角外、错位、无按下或跨修订释放不产生错误点击，`Wheel` 不清除已有按下

#### Scenario: 精确可见焦点遍历、复核与键盘激活

- **WHEN** 布局含旋转裁剪排除、零缩放、负缩放可见与普通可见按钮，执行 Tab/Shift+Tab、点击转焦、`sync` 改变仿射/裁剪以及 Enter/Space
- **THEN** 候选按先序仅含精确可见 Button，正反遍历回绕；`sync` 保留仍精确可见的同路径同 ID 焦点或清除；键盘激活按点击路由输出一次且不改变焦点、滚动和按下次态

### Requirement: 类型化消息、确定性事件重放与垂直切片（版本 1.16）
系统 SHALL 由 `dispatch` 返回确定顺序的类型化消息 `Vec<M>`，不得依赖随机性、时钟、线程调度或无序集合；`Wheel` 始终返回空消息，其唯一副作用是按 `delta.x`/`delta.y` 更新最近同轴可滚动祖先的归一化偏移并更新后续精确布局。`sync` SHALL 在所有布局变更后一致更新几何、凸裁剪、最终 stacking_order、显示列表与命中，相同初始视图和事件脚本在两个独立实例 SHALL 逐步产生相同消息、焦点、滚动偏移、布局修订、精确几何、显示命令与命中目标。垂直切片 SHALL 通过真实 Button 点击与 `script!`/状态更新证明输入驱动显示与状态，显示命令 SHALL 使用局部几何、仿射、局部空间圆角/描边与精确 Clip，不得继续断言命令矩形等于最终 `border_box` 或裁剪等于单一 `clip_rect`。

#### Scenario: 确定性重放与滚轮状态链

- **WHEN** 对两个独立运行时实例重放包含指针、键盘、逐轴滚轮、`sync`、Translate/Scale/Rotate、负/零缩放、条件固定和精确裁剪的相同脚本
- **THEN** 每一步消息、焦点、滚动偏移、布局修订、局部/最终几何、`clip_polygon`、可见性、`stacking_order`、显示列表与命中目标逐项一致

#### Scenario: 垂直切片精确显示与状态更新

- **WHEN** 交互 Session 同步含旋转、非均匀缩放、显式原点、精确凸裁剪、Clip 边距与 z-index 的视图，先查询旋转 AABB 角外点，再点击精确区域内可见 Button 并更新计数
- **THEN** 角外点击不改变状态，区域内点击触发 CounterCardEvent 并递增计数；`display_list()` 命令携带局部几何、仿射与精确凸裁剪，显示与命中结果保持一致

### Requirement: 有效 transform 上下文、条件固定与 1.16 精确消费（版本 1.16）
系统 SHALL 只通过布局树最终 `local_border_box`、`local_content_box`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon`、保守 AABB、`visible`、`stacking_order` 与上下文结果执行定位、命中、显示、滚轮、焦点复核和事件重放。有效 `Style.transform` 判定覆盖 `Translate`、`Scale`、`Rotate`（含 `translate(0, 0)`、`scale(0)`、`scale(1)`、`rotate(0deg)` 与负缩放），MUST 由布局阶段完成，运行时不得重解析样式或重算上下文/层叠；单独 `transform_origin` 不构成有效 transform。固定节点仅在无有效 transform 祖先时隔离祖先滚动、变换链与裁剪到视口，否则消费祖先精确最终仿射与凸裁剪；固定节点的显示与命中使用同一精确真值，旋转 AABB 角外区域不得命中或渲染。

#### Scenario: rotate(0deg) 与 Scale 原子上下文决定交互

- **WHEN** 一个 `rotate(0deg)`/`scale(1)`/`translate(0, 0)` 且 `z-index: auto` 的原子上下文与外部重叠节点同时覆盖精确命中点
- **THEN** 运行时使用布局树写入的最终 `stacking_order`、精确多边形与逆仿射结果选择目标，不把显式零变换视为缺省 transform，也不在命中时重排内部后代

#### Scenario: 固定节点按有效 transform 祖先条件消费精确裁剪

- **WHEN** 两个结构相同的固定按钮分别位于有、无有效 `Translate`/`Scale`/`Rotate` 祖先的滚动裁剪路径中，其中一个位于祖先精确裁剪多边形外但在旋转 AABB 内
- **THEN** 无有效 transform 祖先的固定按钮按视口隔离可命中；有候选的固定按钮受祖先精确凸裁剪约束，角外区域不命中，移入精确区域后恢复点击且消息顺序稳定

### Requirement: 兼容迁移、安全治理与版本 1.16 文档证据（版本 1.16）
本轮改造 SHALL 保持既有 overflow、无 transform 基线、`style!` 语法、组件职责、CPU/GPU 契约与无环依赖不变，并公开 `Affine2D`、`ConvexPolygon`、精确 `Clip`、三变体 `Transform`、`transform_origin` 及 `LayoutNode` 局部/仿射/多边形字段。布局阶段统一确定包含块、层叠、仿射与凸裁剪，运行时只消费最终字段；正常流、滚动与粘性输入保持未缩放。`Clip` 迁移为 `Clone`，旧命中/显示断言须显式迁移；禁止 `unsafe`、运行期解析器、JIT、tracing GC 与新增依赖，并完成 ECC 审查及 1.16 文档证据。

#### Scenario: 自动化依赖、安全与精确交互门禁

- **WHEN** 执行 workspace 依赖策略、运行期依赖审计、Rust 格式/Clippy/测试与 CPU/GPU 基线
- **THEN** 依赖拓扑向下无环且无新增 crate，组件不依赖运行时或具体后端，运行期动态引擎闭包无禁用项，源码无 `unsafe`；精确旋转裁剪、逆仿射命中、重放与双后端一致性全部通过

#### Scenario: 文档准确说明 1.16 能力与边界

- **WHEN** 开发者阅读交互运行时、语言、几何、架构、蓝图与验证文档
- **THEN** 能确认受限二维旋转/仿射、精确凸裁剪、局部空间 SDF、`Clip` 的 `Clone` 迁移、有效 transform 含 rotate(0deg)、固定条件隔离、运行时只消费最终精确几何和真实命令证据，版本为 1.16，并明确 `skew`、多函数、百分比/`calc`、三维、`clip-path`、文本/字形缩放、grid、增量布局、pointer capture 与完整无障碍等非目标
