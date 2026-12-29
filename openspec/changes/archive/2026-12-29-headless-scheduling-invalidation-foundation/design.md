# Design

## Context

当前 `rgui-runtime` 只包含 `InteractionRuntime<M>`：它持有当前视图、布局修订、按下状态与焦点，通过 `dispatch` 把 `InputEvent` 转换为类型化消息。调用方收到消息后自行更新状态，再重建视图并显式 `sync`。该模型证明了输入路由的确定性，但没有独立于输入的调度状态：没有逻辑时间、定时器、可取消任务、失效分类或帧请求，调用方无法表达延迟动作、卸载清理，也无法判断多个连续变化是否可以合并为一帧。

`docs/framework-blueprint.md` 第 6.8 节要求运行时提供可替换时钟、任务取消/清理、分类失效传播和帧合并；第 6.9 节及后续窗口/事件循环都需要一个不依赖平台的后端无关调度内核。本轮因此新增一个与 `InteractionRuntime` 并列、可由调用方组合使用的 `RuntimeScheduler<M>`，先固定确定性的调度与失效语义，不把尚未裁决的平台、线程模型或增量重算策略硬编码到公共 API。

## Goals / Non-Goals

**Goals:**

- 在 `rgui-runtime` 内提供显式所有权的逻辑时间、可取消定时器、延迟任务句柄、销毁清理与稳定排序。
- 提供可组合的失效分类与帧请求合并契约，使多次变化能合并成一个可查询、可消费的帧请求。
- 保持零后台线程、零真实时钟依赖、零全局可变状态和零 `unsafe`；通过显式时间推进获得完全可重放的调度结果。
- 在 `rgui-vertical-slice` 中证明调度消息可以驱动既有组件状态与布局同步，并使同批状态变化只产生一个待处理帧请求，同时不破坏现有交互与渲染接口。
- 以结构化错误区分时间回退、时间溢出、未知任务与已销毁状态，为后续平台适配和异步执行器提供明确失败路径。

**Non-Goals:**

- 不实现真实系统时钟、操作系统事件循环、窗口、表面呈现、输入设备驱动、IME 或平台适配。
- 不实现后台线程、I/O 执行器、`Future`/`Waker` 轮询、超时中断外部任务或 panic 捕获；`TaskId` 只提供可由外部执行器接管的确定性完成/取消槽位。
- 不实现动画插值、过渡、逐帧时间推进或合成；本轮只产生“需要新帧”的合并请求，不执行绘制。
- 不实现树级增量失效传播、节点级脏标记、局部重排或资源依赖图；`Invalidation` 是本轮显式的全局能力域掩码，为后续传播算法提供稳定分类。
- 不实现组件自动生命周期绑定、主题、无障碍、国际化、错误边界或完整应用运行时。
- 不修改 `InteractionRuntime` 的输入/焦点/点击行为，不修改 `ViewNode`、`LayoutTree`、显示列表与组件 API。

## Decisions

### 1. 在既有 `rgui-runtime` 中新增并列调度器，而不是扩建 `InteractionRuntime`

`InteractionRuntime<M>` 的职责是“输入 → 布局命中 → 消息”，而调度器要处理时间、延迟工作、取消和帧请求。两者都可以产生类型化消息，但它们的时间与状态机相互独立；如果把所有方法塞进 `InteractionRuntime`，会让只需输入的调用方也承担调度状态，并增加现有 API 的兼容负担。因此在新模块 `rgui-runtime/src/schedule.rs` 中提供独立公共类型，并由应用在需要时组合两者。

```text
rgui-vertical-slice
    ├── InteractionRuntime<M>       输入、布局命中、焦点、点击消息
    └── RuntimeScheduler<M>         逻辑时间、定时器、任务、失效与帧请求
```

`rgui-runtime` 继续只依赖 `rgui-lang` 与 `rgui-graphics-core`，不新增依赖；组件仍不可依赖运行时或调度器。

### 2. 以毫秒逻辑时间而非真实时钟建模

公开 `LogicalTime` 表示从会话纪元起的非负整数毫秒。它不读取系统时间，调用方通过 `advance_to(LogicalTime)` 或 `tick()` 推进。这样测试和重放不依赖机器速度、时区或调度抖动，后续平台适配层可以把操作系统事件时间戳映射为逻辑时间并驱动同一个内核。

```rust
pub struct LogicalTime(u64);

impl LogicalTime {
    pub const ZERO: Self;
    #[must_use] pub const fn from_millis(millis: u64) -> Self;
    #[must_use] pub const fn as_millis(self) -> u64;
    #[must_use] pub const fn checked_add_millis(self, millis: u64) -> Option<Self>;
}
```

`advance_to` 允许目标等于当前时间（用于处理同一时间点新排入的零延迟工作），但严格拒绝回退；回退返回 `SchedulerError::TimeWentBackwards` 且不改变 `now`、定时器、任务、队列或帧状态。定时器截止时间溢出返回 `SchedulerError::TimeOverflow`，同样不分配标识、不产生副作用。

### 3. 标识与稳定总序

使用独立的新类型标识，全部从 `1` 开始单调递增且不复用：`TimerId(u64)`、`TaskId(u64)`、`FrameId(u64)`。测试可以读取 `value()` 断言稳定性，业务代码不应依赖具体数值。

公共消息与结果模型保持最小、可直接比较的字段集合：

```rust
pub struct FrameRequest {
    pub id: FrameId,
    pub requested_at: LogicalTime,
    pub invalidation: Invalidation,
}

pub enum ScheduleSource {
    Timer(TimerId),
    Task(TaskId),
}

pub struct ScheduledMessage<M> {
    pub source: ScheduleSource,
    pub due_at: LogicalTime,
    pub payload: M,
}

pub struct SchedulerTick<M> {
    pub now: LogicalTime,
    pub messages: Vec<ScheduledMessage<M>>,
}
```

所有到期项共享一个内部序列号，按 `(due_at, sequence)` 升序排列：

- 定时器在 `schedule_timer` 时取得序列号，`due_at = now + delay`。
- 任务在 `complete_task` 时取得序列号，`due_at = now`。
- 相同截止时间或同一时间点既有定时器又有任务完成时，按序列号先后输出，因此结果只取决于调用顺序，不依赖容器迭代顺序、哈希种子或线程时序。

内部使用 `BTreeMap<(LogicalTime, u64), QueueItem<M>>` 维护待输出项。`advance_to(target)` 只输出 `due_at <= target` 的项；不执行回调、不进行重入，返回的 `SchedulerTick<M>` 是本次时间推进的全部结果。

### 4. 定时器、任务与销毁状态机

定时器由 `schedule_timer(delay_millis, payload)` 创建；零延迟定时器在创建时不会同步触发，而是在调用方下次 `advance_to(now)` 或 `tick()` 时输出。`cancel_timer` 仅在定时器仍待处理时返回 `true` 并移除它；未知、已到期或已销毁状态下返回 `false`。

任务使用显式句柄，便于外部执行器或应用把异步结果安全送回 UI 线程，而本轮不引入执行器本身：

```rust
pub struct TaskId(u64);

impl<M> RuntimeScheduler<M> {
    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: M,
    ) -> Result<TimerId, SchedulerError>;

    pub fn cancel_timer(&mut self, timer: TimerId) -> bool;

    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError>;
    pub fn complete_task(&mut self, task: TaskId, payload: M) -> Result<(), SchedulerError>;
    pub fn cancel_task(&mut self, task: TaskId) -> bool;
}
```

任务状态只在调度器内部区分“已创建未完成”“已完成待输出”和“已关闭”。对已取消、已完成已输出或从未存在的句柄调用 `complete_task` 返回 `SchedulerError::UnknownTask(TaskId)`；迟到结果不会进入队列或成为消息。任务完成结果在 `complete_task` 调用时的当前逻辑时间到期，需要调用方随后执行 `advance_to(now)`/`tick()` 才会进入 `SchedulerTick`。

`dispose(&mut self)` 返回 `()`，幂等清空所有待处理定时器、任务、到期队列与帧请求，保留销毁时逻辑时间并把调度器置为不可再用。销毁后 `schedule_timer`、`create_task`、`complete_task`、`invalidate`、`advance_to` 与 `tick` 返回 `SchedulerError::Disposed`；`cancel_timer`、`cancel_task` 返回 `false`，`take_frame` 返回 `None`。已销毁状态优先于时间回退或时间溢出等参数错误。已到期输出、取消与销毁都不会泄漏或重复交付消息。

### 5. 失效分类与帧请求合并

公开 `Invalidation` 是不可变位掩码，至少包含四个稳定能力域：

```rust
pub struct Invalidation {
    // 私有位域
}

impl Invalidation {
    pub const LAYOUT: Self;
    pub const STYLE: Self;
    pub const PAINT: Self;
    pub const SEMANTICS: Self;
    pub const EMPTY: Self;
    #[must_use] pub const fn union(self, other: Self) -> Self;
    #[must_use] pub const fn contains(self, other: Self) -> bool;
    #[must_use] pub const fn is_empty(self) -> bool;
}
```

`RuntimeScheduler::invalidate(invalidation) -> Result<Option<FrameRequest>, SchedulerError>` 对空掩码返回 `Ok(None)`，不改变待处理帧；对非空掩码：

- 如果没有待处理帧，分配新的 `FrameId`，记录 `requested_at = now` 与掩码。
- 如果已有待处理帧，复用同一 `FrameId` 与首次请求时间，并把新的掩码按位合并。
- 两种非空情况都返回当前合并结果的快照 `Ok(Some(frame))` 供调用方观测。

`take_frame()` 以 `Option<FrameRequest>` 返回并清除当前待处理帧；再次调用返回 `None`。取帧之后发生的失效创建新的帧标识。调度器本身不执行布局、样式或绘制，也不自动把“存在待处理消息”等同于“必须新帧”；是否失效由调用方根据实际状态变化决定。这一边界避免把绘制策略耦合到调度核心，同时已具备未来失效传播器所需的分类与合并契约。

### 6. 垂直切片组合方式

`VerticalSliceSession` 保持既有字段语义与所有既有方法签名，只为调度增加私有 `RuntimeScheduler<CounterCardEvent>`。`handle_input` 在消息导致 `CounterCardState` 变化时，除重建视图并 `sync` 外，再标记 `Invalidation::LAYOUT.union(Invalidation::PAINT)`；同一帧里多次输入或同批多个消息只产生一个待处理帧请求。

新增会话方法：

- `schedule_timer`、`cancel_timer`、`create_task`、`complete_task`、`cancel_task` 直接委托调度器；
- `advance_to(target: LogicalTime)` 与 `tick()` 取得 `Result<SchedulerTick<CounterCardEvent>, SchedulerError>`，按顺序对所有 payload 调用既有 `update`，若状态发生变化则同步布局一次并标记 `LAYOUT | PAINT`，返回原始 tick；错误时不消费消息、不更新状态；
- `take_frame()` 返回并消费当前合并后的帧请求，`has_pending_frame()` 与 `scheduler_now()` 提供只读查询；
- `dispose_scheduler()` 销毁调度器，确保取消/卸载后未来的任务与定时器不再改变会话状态。

`advance_to` 与 `tick` 中的消息顺序与 `SchedulerTick` 一致；任何被取消或已销毁的任务都不会调用 `update`。会话原本没有待处理帧时，空消息或未命中输入不会创建帧；连续状态变化在取帧前共享同一个待处理帧。既有 `VerticalSlice` 手动接口、`display_list` 内容、CPU/GPU 渲染结果和组件依赖均不改变。

### 7. 错误与诊断的最小集合

本轮不建立应用级错误边界，但调度器必须有明确、可匹配的失败语义：

```rust
pub enum SchedulerError {
    Disposed,
    TimeWentBackwards { current: LogicalTime, requested: LogicalTime },
    TimeOverflow { now: LogicalTime, delay_millis: u64 },
    UnknownTask(TaskId),
}
```

`SchedulerError` 实现 `Debug`、`Clone`、`Copy`、`PartialEq`、`Eq`，不包含平台或后端类型。提供只读查询 `now() -> LogicalTime`、`is_disposed() -> bool`、`pending_timer_count() -> usize`、`pending_task_count() -> usize` 与 `has_pending_frame() -> bool`，用于测试、诊断和后续检查器接入；这些查询不改变任何状态。`pending_timer_count` 统计尚未取消或交付的定时器；`pending_task_count` 统计尚未取消或交付的活跃任务与已完成待输出任务，任务完成后交付前计数不减少。

## Edge Cases

- **时间回退**：`advance_to` 比当前时间小，返回 `TimeWentBackwards`，不消费任何到期项，也不清除帧请求。
- **时间溢出**：`now + delay` 超过 `u64::MAX`，返回 `TimeOverflow`，不分配 `TimerId`。
- **零延迟定时器**：调度后当前 `tick` 不改变；下一次 `advance_to(now)`/`tick()` 输出一次，不重复。
- **同截止时间**：多个定时器、完成任务按创建/完成顺序稳定输出；取消中间项不影响其余项相对顺序。
- **先完成后取消**：`complete_task` 排队后、`advance_to` 前调用 `cancel_task` 返回 `true` 并移除待输出消息；之后 `advance_to` 不再输出该任务，再次 `complete_task` 返回 `UnknownTask`。
- **重复完成或迟到完成**：返回 `UnknownTask`，不重复入队。
- **已销毁后调用**：所有变更性入口 fail-closed；已排队消息被清除，不能通过后续 `advance_to` 恢复；保留销毁时的 `now`，重复 `dispose` 无副作用。
- **空失效**：不创建帧；与已有非空帧合并时不会改变帧标识或 `requested_at`。
- **帧取用**：`take_frame` 取走后再调用立即返回 `None`，随后非空失效才创建新帧。
- **无关消息**：无到期项时 `tick` 返回空消息，不产生失效或帧请求。
- **销毁后输入**：`dispose_scheduler` 只关闭调度器；既有 `handle_input` 的签名、消息输出、状态更新与布局同步契约保持不变，但不再创建新的调度帧请求。

## Testing Strategy

- 在 `rgui-runtime` 增加调度模块单元测试，覆盖逻辑时间边界、单调推进、溢出/回退不变量、定时器 ID 与排序、零延迟触发、取消、重复取消、任务创建/完成/取消/迟到完成、销毁清理、失效合并、空失效、取帧后新帧和诊断计数。
- 增加独立重放测试：对相同调度脚本运行两个独立 `RuntimeScheduler`，逐步比较 `SchedulerTick`、ID、查询状态与 `FrameRequest`，验证无随机性、无全局状态、无隐藏重入。
- 在 `rgui-vertical-slice` 增加集成测试：定时器与延迟任务推动 `CounterCardState` 更新并重建布局；多次输入/消息合并为一个 `LAYOUT | PAINT` 帧请求；取消任务和 `dispose_scheduler` 后不改变状态；既有 `VerticalSliceSession` 输入、显示列表与 CPU/GPU 渲染回归通过。
- 保留并运行工作区依赖审计、无 `unsafe` 与运行期依赖集合检查；调度器不得引入平台、CPU/GPU 或第三方执行器依赖。
- 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` 与既有垂直切片验证；在交付前记录实际输出和 OpenSpec 校验证据。

## Risks / Trade-offs

- [显式逻辑时间要求调用方驱动 `advance_to`，不会自动运行定时器] → 这正是无窗口确定性测试的核心；未来平台适配层负责把真实事件循环时间映射到该入口，不改变内核重放语义。
- [`TaskId` 不是完整 Future 执行器] → 本轮把“完成结果如何安全送达”定义为可取消槽位，避免提前钉死线程模型或引入阻塞；后续执行器只需在完成时调用 `complete_task`，调度器可拒绝迟到写入。
- [失效域是整个运行时的全局掩码，没有节点级传播] → 先建立稳定分类、合并和帧请求边界，后续布局/样式失效传播可以在此之上增加节点级脏集，不会破坏现有 API。
- [同一批消息在 `advance_to` 中同步应用并只标记一个帧] → 调用方仍决定何时真正渲染；如果同一时间点存在大量事件，消息数组本身会记录全部事件，状态更新顺序保持确定，不丢失最终状态。
- [`dispose` 后 `complete_task` 返回 `Disposed` 而不是无差别忽略] → 明确区分生命周期错误与已取消任务，便于调用方和后续检查器诊断；不会静默接受卸载后的写入。

## Open Questions

无阻塞问题。本轮把调度器限定为无窗口、显式时间驱动的确定性内核，并明确以后续平台适配器注入真实时间、执行器接入 `complete_task`、增量布局消费 `Invalidation` 为演进方向；这些边界在规格审批阶段可直接调整。
