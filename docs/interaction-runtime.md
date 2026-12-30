# rgui 无窗口交互运行时说明

本文记录 `rgui-runtime` 中的 `InteractionRuntime<M>` 已经建立的无窗口交互子集：规范化输入、布局同步、点击路由与冒泡、可见按钮焦点、键盘激活、确定性逐轴滚轮滚动、类型化消息输出以及确定性重放。调度与失效合并由同 crate 并列的 `RuntimeScheduler<M>` 提供，见 [无窗口确定性调度与失效基础说明](runtime-scheduling.md)。交互行为规格位于 `openspec/changes/layout-per-axis-overflow-foundation/`，本轮能力不代表完整的 GUI 运行时。

## 1. 定位与边界

- `rgui-runtime` 是独立 workspace crate，正常依赖恰好为 `rgui-lang` 与 `rgui-graphics-core`，不依赖 CPU/GPU 后端、组件、平台适配、宏解析器或运行期动态引擎。
- 运行时以当前 `ViewNode<M>`、`StyleSheet` 与 `RenderTarget` 为输入，持有当前样式表与有序 `source_path -> ScrollOffset` 滚动状态，通过 `compute_layout_with_scroll_offsets` 保存唯一的当前 `LayoutTree`，并返回类型化消息 `Vec<M>` 供调用方处理。
- `InteractionRuntime<M>` 仅是无窗口、由调用方显式驱动的交互基础。它不拥有 reducer、不创建窗口、不运行事件循环，也不负责异步任务或帧调度；逻辑时间、定时器、任务句柄、失效分类与帧请求合并由同 crate 并列的 `RuntimeScheduler<M>` 提供，二者由调用方或 `VerticalSliceSession` 组合。
- 当前已建立的能力闭环是：输入事件 → 布局命中/焦点路由 → 类型化消息 → 调用方更新状态并重建视图 → 显式 `sync` 新布局。

## 2. 公开 API

`rgui-runtime` 导出以下公共契约：

```rust
pub enum Key {
    Tab,
    Enter,
    Space,
}

pub struct Modifiers {
    pub shift: bool,
}

pub enum InputEvent {
    PointerMove { position: Point },
    PointerPress { position: Point },
    PointerRelease { position: Point },
    KeyDown { key: Key, modifiers: Modifiers },
    KeyUp { key: Key, modifiers: Modifiers },
    Wheel { position: Point, delta: Point },
}

pub struct InteractionRuntime<M> { /* 私有状态 */ }

impl<M> InteractionRuntime<M> {
    #[must_use]
    pub fn new(view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget) -> Self;

    pub fn sync(&mut self, view: ViewNode<M>, sheet: &StyleSheet, target: RenderTarget);

    #[must_use]
    pub fn layout(&self) -> &LayoutTree;

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId>;
}

impl<M: Clone> InteractionRuntime<M> {
    pub fn dispatch(&mut self, event: InputEvent) -> Vec<M>;
}
```

- `InputEvent`、`Key`、`Modifiers` 支持 `Debug`、`Clone`、`Copy` 与 `PartialEq`；`Key` 和 `Modifiers` 额外支持 `Eq`，`Modifiers` 提供 `Default`。
- `InteractionRuntime<M>` 显式持有当前视图、样式表、布局树、有序滚动偏移表、内部布局修订号、按下次态与焦点快照，不依赖全局可变状态。
- `dispatch` 需要 `M: Clone`，因为同一绑定消息可能在多节点点击冒泡时被克隆输出；运行时不会调用 reducer 或修改组件状态。

## 3. 输入与坐标

- 指针坐标使用与 `LayoutTree` 几何一致的视口局部逻辑坐标，本轮不执行 DPI 缩放、窗口坐标转换或后端坐标转换。
- `PointerMove` 始终返回空消息，不形成点击、不改变焦点，也不清除或替换尚未完成的按下目标。
- 有限坐标的 `PointerPress` 通过 `LayoutTree::hit_test` 解析按下目标；命中时记录目标与当前布局修订号，未命中时清除先前的按下目标。
- 有限坐标的 `PointerRelease` 只有在已有按下状态、布局修订号未变化且释放点命中同一节点时才形成点击；错位释放会消耗按下次态但不产生消息。
- 坐标包含 `NaN` 或正负无穷时，`PointerMove`、`PointerPress` 与 `PointerRelease` 均返回空消息，并且不修改按下次态或焦点。无效 `PointerRelease` 不会清除已有按下状态。
- `KeyDown` 与 `KeyUp` 表示 `Tab`、`Enter`、`Space` 的按下和释放；`Modifiers.shift` 当前只影响 `Tab` 的方向。
- `Wheel { position, delta }` 要求 `position.x`、`position.y`、`delta.x`、`delta.y` 四个分量全部有限；任一分量为 `NaN`/无穷时整体安全忽略，返回空消息且不修改任何状态。有效输入先经当前布局 `hit_test` 定位目标节点，再自该节点分别沿父链为 x/y 轴查找最近同轴 `Scroll`/`Auto` 容器，两轴允许命中不同容器；无命中或两轴均没有可滚动祖先时保持现有状态不变。
- 滚轮命中容器后，按其稳定 `source_path` 读取当前偏移，将 `delta.x`/`delta.y` 分别累加到 x/y 对应容器的对应轴；随后仅调用一次 `compute_layout_with_scroll_offsets`，逐轴归一化并钳制到各可滚动轴 `[0, max_scroll]`，保存实际生效偏移与重算后的布局。`Wheel` 始终返回空消息，不形成点击、不改变按下次态或焦点，也不清除已有按下状态。

## 4. 同步与修订

- `InteractionRuntime::new` 以零滚动状态调用 `compute_layout_with_scroll_offsets`；`sync` 使用传入的 `ViewNode`、`StyleSheet` 与 `RenderTarget` 先计算零偏移基础布局，再保留仍存在且任一轴仍为 `Scroll`/`Auto` 的滚动路径，重新代入并按新范围逐轴钳制后生成唯一当前布局。事件绑定、命中几何与焦点候选因此共享同一份当前布局。
- 构造时内部修订号从 `1` 开始；每次 `sync` 以饱和递增更新修订号、替换当前视图与布局，并无条件清除尚未完成的按下次态。
- `sync` 本身不产生消息。调用方应先按顺序应用 `dispatch` 返回的消息，自行判断状态是否变化，再重建视图并显式调用 `sync`。
- `sync` 清理滚动状态：保留 `source_path` 仍存在且任一轴仍为 `Scroll`/`Auto` 的候选路径，清除消失或两轴均不可滚动的条目；保留项按新布局的实际范围逐轴重新钳制并回写为规范化偏移，变为不可滚动的轴归零。节点顺序、滚动状态与重放结果由有序映射确定，不依赖哈希遍历顺序。
- `sync` 会按 `source_path + source_id + visible + Tag::Button` 复核焦点：同一来源路径、同一 `source_id`（包括两者均为 `None`）且仍为可见按钮时保留焦点并更新为新的节点 ID；否则清除焦点。
- 焦点失效时不会自动转移到其他按钮。`InteractionRuntime` 本身不提供自动失效传播、布局重排调度或稳定列表 key；`RuntimeScheduler<M>` 已提供显式失效分类与帧请求合并，但不包含树级失效传播、增量布局或稳定节点身份。

## 5. 点击状态机与冒泡

指针点击只使用 `LayoutTree::hit_test` 作为目标几何真值，其可见性、半开边框盒、裁剪、层叠与透明节点语义继承自布局树。

状态转换如下：

1. 初始或无按下目标时，有效 `PointerPress` 命中节点后进入 `Pressed { revision, target }`，不立即输出消息。
2. 有效 `PointerPress` 未命中任何节点时，按下次态被清空；新的有效按下也会替换旧的按下目标。
3. `PointerMove` 与跨 `sync` 的按下/释放不形成点击；`sync` 后旧修订的按下状态不再可用。
4. 有效 `PointerRelease` 在没有按下状态、布局修订不一致、未命中或命中节点与按下目标不同时，不输出消息；存在按下状态时随后回到无按下状态。
5. 同一修订、同一命中节点的成功释放会形成一次点击：先沿释放节点到根的父链查找最近的可见 `Button` 并转移焦点（若存在），再从释放目标开始收集 `click` 消息。

`click` 冒泡顺序固定为：

- 从精确命中节点开始，沿 `LayoutTree` 的 `parent` 链逐级向上直到根节点，目标节点先于祖先节点。
- 对每个布局节点，以 `LayoutNode.source_path` 从当前 `ViewNode` 解析对应节点，只收集 `events` 中 `name == "click"` 的绑定。
- 同一节点内保持 `ViewNode.events` 的原始绑定顺序；返回的 `Vec<M>` 不执行停止传播，调用方可按顺序处理全部消息。
- 当前没有捕获阶段、`stopPropagation`、`preventDefault` 或对事件绑定的状态过滤；不可见或被裁剪出视口的节点不会成为命中目标。

## 6. 焦点模型与复核

- 焦点候选仅包含 `visible && Tag::Button` 的节点，按布局树子节点顺序的先序遍历生成确定序列。
- `Tab` 正向切换：无候选时清空焦点；当前无焦点时落到首个候选；已有焦点时前进到下一候选并在末尾回绕；单候选保持。
- `Shift+Tab` 反向切换：无候选时清空焦点；当前无焦点时落到末尾候选；已有焦点时后退到上一候选并在开头回绕；单候选保持。
- 成功指针点击成功命中后，将焦点转移到释放节点到根路径上最近的可见 `Button`；路径上没有可见按钮时保持原焦点。
- `focused_node` 返回当前焦点节点的 `LayoutNodeId`，无焦点时返回 `None`。
- `sync` 后焦点只按 `source_path + source_id`、可见性和 `Tag::Button` 复核，不按节点 ID、文本或位置猜测。插入/删除节点导致来源路径变化时，焦点按规则清除而非错位转移。
- 当前不包含 disabled 状态、焦点陷阱、焦点恢复、快捷键优先级、hover 或 roving tabindex。

## 7. 键盘激活

- `KeyDown { key: Tab, modifiers }` 根据 `modifiers.shift` 执行正向或反向焦点遍历；`KeyUp { key: Tab }` 不改变焦点。
- `KeyDown { key: Enter | Space, .. }` 在当前焦点节点仍存在、可见且仍为 `Button` 时，以该按钮为起点执行与指针点击相同的 `click` 冒泡路由。
- 键盘激活不改变当前焦点，不修改按下次态，也不会自动调用 reducer；返回的消息仍由调用方按顺序应用。
- `KeyUp` 对所有按键都不重复激活；无焦点或焦点已失效时，`Enter`/`Space` 返回空消息，失效焦点会被清除。
- `Enter` 与 `Space` 当前忽略 `Modifiers.shift`；是否屏蔽系统按键重复或映射为激活仍由后续平台输入层决定。

## 8. 确定性重放

- 运行时没有全局可变状态、时钟、随机数、线程调度或无序容器依赖；相同初始输入与相同事件/同步脚本在独立实例中应得到逐项一致的结果。
- 重放需要保持相同的初始 `ViewNode`、`StyleSheet`、`RenderTarget`，以及相同的 `InputEvent` 序列、`sync` 边界与同步时传入的新视图/样式/视口。
- `rgui-runtime/tests/replay.rs` 通过记录每一步的消息序列、焦点与完整 `LayoutTree`，验证两个独立实例的确定性重放一致，并验证无命中、错位、离屏与无效输入序列重复执行不产生额外消息且不 panic。
- 无窗口确定性是交互子集的保证；`RuntimeScheduler<M>` 为逻辑时间、定时器、任务和帧合并提供确定性顺序，但平台事件循环、真实异步执行器、系统时钟集成与动画调度仍需在后续运行时迭代建立。

## 9. 垂直切片示例

`apps/rgui-vertical-slice/src/lib.rs` 在保留既有 `VerticalSlice` 手动接口与 CPU/GPU 渲染契约的同时，新增 `VerticalSliceSession`。会话私有组合 `InteractionRuntime<CounterCardEvent>` 与 `RuntimeScheduler<CounterCardEvent>`，调度入口与帧合并细节见 [无窗口确定性调度与失效基础说明](runtime-scheduling.md)：

```rust
pub struct VerticalSliceSession { /* 私有状态 */ }

impl VerticalSliceSession {
    #[must_use]
    pub fn new() -> Self;

    #[must_use]
    pub fn state(&self) -> CounterCardState;

    #[must_use]
    pub fn display_list(&self) -> DisplayList;

    #[must_use]
    pub fn layout(&self) -> &LayoutTree;

    #[must_use]
    pub fn focused_node(&self) -> Option<LayoutNodeId>;

    pub fn handle_input(&mut self, event: InputEvent) -> Vec<CounterCardEvent>;
}
```

- `VerticalSliceSession::new` 初始化 `CounterCardState`、`InteractionRuntime<CounterCardEvent>` 与 `RuntimeScheduler<CounterCardEvent>`，布局由当前 `counter_card_view`、`counter_card_styles` 和 `320 x 200` 视口计算。
- `handle_input` 先把输入交给运行时派发，再将返回的 `CounterCardEvent` 按顺序交给既有 `update`；只有状态发生变化时才重建 `ViewNode` 并调用 `runtime.sync`，同时标记 `Invalidation::LAYOUT | Invalidation::PAINT`，并返回本次消息序列。
- `display_list` 仍从当前状态生成既有显示列表，因此真实按钮几何上的点击或键盘激活会改变计数和按钮颜色，且不改变原有 `VerticalSlice` 接口或 CPU/GPU 渲染路径。
- `apps/rgui-vertical-slice/tests/interaction_session.rs` 使用布局树中的真实 `Button` 边框盒中心，覆盖指针点击、`Tab`/`Shift+Tab`、`Enter`/`Space`、状态同步后的焦点保留以及无效/未命中输入不改变会话状态。

## 10. 本轮非目标

- 不实现原生窗口、操作系统事件循环、IME、剪贴板、拖放或系统对话框。
- 不实现 pointer capture、hover、disabled 状态、右键、双击、多点触控；滚轮仅提供上述确定性逐轴偏移累计与布局重算，不实现平台原生滚轮事件、滚动条、惯性/吸附或滚动事件消息。
- 不实现快捷键优先级、焦点陷阱、焦点恢复、禁用控件过滤或完整键盘导航。
- `InteractionRuntime` 本身不实现异步执行器、真实时钟、后台任务、动画、失效传播或帧调度；同 crate 的 `RuntimeScheduler` 已提供逻辑时间、定时器、任务句柄、显式失效分类与帧请求合并，但不提供真实异步执行、树级失效传播、增量布局或错误边界。
- 不实现无障碍语义树、平台无障碍桥接或国际化输入行为。
- 不引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，也不改变 workspace 的 `unsafe_code = "deny"` 约束。
- 不引入增量布局或改变现有绘制后端的输出契约。
