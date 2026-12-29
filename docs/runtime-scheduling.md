# rgui 无窗口确定性调度与失效基础说明

> 文档定位：说明 `rgui-runtime` 当前已经建立的逻辑时间、定时器、任务句柄、失效分类与帧请求合并基础；本文不代表完整 GUI 运行时或真实异步执行器已经完成。
> 前置阅读：[架构说明](architecture.md)、[无窗口交互运行时说明](interaction-runtime.md)、[框架开发蓝图](framework-blueprint.md) 第 6.8 节。
> 对应规格：`openspec/changes/headless-scheduling-invalidation-foundation/specs/headless-scheduling-invalidation/spec.md`。
> 版本状态：2026-12-29，无窗口确定性调度与失效基础已实现并通过验证；平台事件循环、真实异步执行、动画与树级增量传播仍按蓝图继续迭代。

## 1. 定位与边界

- `RuntimeScheduler<M>` 位于 `rgui-runtime/src/schedule.rs`，与 `InteractionRuntime<M>` 并列，而不是内嵌在交互运行时中。`InteractionRuntime<M>` 继续只负责“输入 → 当前布局命中/焦点 → 类型化消息”。
- 调度器显式持有逻辑时间、待处理定时器、任务状态、统一到期队列与待处理帧请求；不读取真实时钟，不启动线程，不执行回调，不调用 reducer，也不依赖全局可变状态、随机数或具体绘制/平台后端。
- `RuntimeScheduler<M>` 不理解组件状态或消息语义。它只按确定性顺序返回 `ScheduledMessage<M>`，由调用方决定如何应用；`VerticalSliceSession` 则在其上组合了 `CounterCardEvent` 的具体应用逻辑。
- `rgui-runtime` 的正常直接依赖仍恰好是 `rgui-lang` 与 `rgui-graphics-core`，不依赖 CPU/GPU 后端、组件、应用、平台适配或宏解析依赖。
- 当前闭环是：逻辑时间与定时/任务脚本 → 稳定排序的 `SchedulerTick<M>` → 调用方更新状态并同步布局 → 显式失效分类 → 合并的 `FrameRequest`。帧请求只描述请求的帧标识、首次请求时间与失效掩码，不执行绘制或呈现。

## 2. 公开数据模型与 API

`rgui-runtime` 导出以下调度与失效公共契约：

```rust
pub struct LogicalTime(u64);
pub struct Invalidation(u8);
pub struct TimerId(u64);
pub struct TaskId(u64);
pub struct FrameId(u64);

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

pub enum SchedulerError {
    Disposed,
    TimeWentBackwards {
        current: LogicalTime,
        requested: LogicalTime,
    },
    TimeOverflow {
        now: LogicalTime,
        delay_millis: u64,
    },
    UnknownTask(TaskId),
}

pub struct RuntimeScheduler<M> { /* 私有状态 */ }

impl<M> Default for RuntimeScheduler<M> { /* 等价于 new() */ }

impl<M> RuntimeScheduler<M> {
    #[must_use]
    pub fn new() -> Self;

    #[must_use]
    pub fn now(&self) -> LogicalTime;

    #[must_use]
    pub fn is_disposed(&self) -> bool;

    #[must_use]
    pub fn pending_timer_count(&self) -> usize;

    #[must_use]
    pub fn pending_task_count(&self) -> usize;

    #[must_use]
    pub fn has_pending_frame(&self) -> bool;

    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: M,
    ) -> Result<TimerId, SchedulerError>;

    pub fn cancel_timer(&mut self, timer: TimerId) -> bool;

    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError>;

    pub fn complete_task(&mut self, task: TaskId, payload: M) -> Result<(), SchedulerError>;

    pub fn cancel_task(&mut self, task: TaskId) -> bool;

    pub fn advance_to(
        &mut self,
        target: LogicalTime,
    ) -> Result<SchedulerTick<M>, SchedulerError>;

    pub fn tick(&mut self) -> Result<SchedulerTick<M>, SchedulerError>;

    pub fn invalidate(
        &mut self,
        invalidation: Invalidation,
    ) -> Result<Option<FrameRequest>, SchedulerError>;

    pub fn take_frame(&mut self) -> Option<FrameRequest>;

    pub fn dispose(&mut self);
}
```

- `LogicalTime` 表示从零点开始的单调毫秒数，提供 `ZERO`、`from_millis`、`as_millis` 与 `checked_add_millis`。
- `FrameId`、`TimerId` 与 `TaskId` 通过 `value()` 提供内部 `u64` 标识；标识不复用。标识与顺序计数器使用 `u64`，达到理论上限后的回绕恢复不在本轮契约内。
- `Invalidation` 是显式位掩码，提供 `EMPTY`、`LAYOUT`、`STYLE`、`PAINT`、`SEMANTICS`，以及 `union`、`contains` 与 `is_empty`。
- 新增公开构造方法、纯查询方法与 `take_frame` 均按项目约定标注 `#[must_use]`；`take_frame` 有消费待处理帧的副作用，`must_use` 用于提醒调用方不要静默丢弃返回的帧请求。
- 调度数据模型与 `RuntimeScheduler` 的公开方法不要求 `M: Clone`、`Send`、`Sync` 或回调约束；消息所有权在交付时原样移动。

## 3. 逻辑时间与推进

- 新调度器的逻辑时间为 `LogicalTime::ZERO`，不读取系统时间，也不由平台驱动自动推进。
- `advance_to(target)` 只接受 `target >= now`。时间回退返回 `SchedulerError::TimeWentBackwards { current, requested }`，且不修改时间、队列、计数或帧请求。
- `schedule_timer(delay_millis, payload)` 以 `now.checked_add_millis(delay_millis)` 计算截止时间；加法溢出返回 `SchedulerError::TimeOverflow { now, delay_millis }`，且不分配标识、不加入队列、不改变计数。
- `advance_to(target)` 只取出所有 `due_at <= target` 的到期项，按稳定总序放入返回的 `SchedulerTick.messages`，随后把当前逻辑时间设为 `target`；即使没有到期项，时间也会推进到 `target`。
- `tick()` 等价于 `advance_to(now)`，用于显式交付当前时间点已经排队的工作；零延迟定时器不会在 `schedule_timer` 内立即触发，而是在下一次 `tick()` 或向当前/更晚时间推进时交付。
- 时间推进本身不创建、修改或消费 `FrameRequest`，也不隐式重算布局或样式。

## 4. 定时器与任务

- `schedule_timer` 为每个成功请求分配从 `1` 开始递增、永不复用的 `TimerId`，并将其排入逻辑到期队列。定时器从被取消或交付后不再存在。
- `cancel_timer` 只取消仍待处理的定时器并返回 `true`；未知、已取消或已交付的定时器返回 `false`，不产生消息，也不影响其他工作。
- `create_task` 分配从 `1` 开始递增、永不复用的 `TaskId`，任务先处于活跃状态；`complete_task` 只有在任务仍活跃时接受结果，并把结果排入当前逻辑时间点。
- 已取消、已交付、重复完成或未知的任务调用 `complete_task` 返回 `SchedulerError::UnknownTask(task)`，不向队列写入消息。
- `cancel_task` 可取消尚未完成的活跃任务，也可移除已经完成但尚未交付的排队结果；已交付或未知任务返回 `false`。
- 定时器与任务共用同一个按键 `(due_at, sequence)` 排序的确定性队列。`sequence` 在创建定时器或完成任务入队时递增，因此消息先按截止时间升序排列；同一截止时间下按入队先后稳定交付。
- `ScheduledMessage` 保留来源 `ScheduleSource`、实际 `due_at` 与原始 `payload`；每个到期项只交付一次。`SchedulerTick.now` 是本次推进后的逻辑时间，而不是某条消息的到期时间。
- `pending_timer_count()` 统计未取消且未交付的定时器；`pending_task_count()` 统计活跃任务与已完成待交付任务，交付或取消后计数下降。

## 5. 失效分类与帧请求合并

- `Invalidation` 目前支持四类显式掩码：`LAYOUT`、`STYLE`、`PAINT` 与 `SEMANTICS`。本轮仅提供分类、组合与帧请求合并，不执行树级传播，也不根据组件状态自动推断失效类别。
- `invalidate(Invalidation::EMPTY)` 返回 `Ok(None)`，不创建帧，也不修改已有待处理帧。
- 没有待处理帧时，非空失效分配从 `1` 开始递增的 `FrameId`，记录当前 `requested_at` 与失效掩码，并返回该 `FrameRequest`。
- 已有待处理帧时，新的非空失效复用原 `FrameId` 与首次 `requested_at`，只把新旧掩码按位合并；重复调用不会增加帧数量，也不会推进标识。
- `take_frame` 每次最多消费一个待处理帧；取走后再次调用返回 `None`，直到新的非空失效创建下一帧。下一帧获得新 `FrameId`，并使用创建时的当前逻辑时间作为 `requested_at`。
- `invalidate` 返回合并后的当前帧请求快照，但不会消费待处理帧；只有 `take_frame` 消费它。
- `FrameRequest` 是调度层输出，不是渲染命令。调用方仍需根据掩码决定同步布局、样式或绘制，并显式提交渲染；本轮不把该请求自动接到 CPU/GPU 后端。

## 6. 错误、销毁与诊断

- `SchedulerError::Disposed` 表示调度器已经显式销毁；`TimeWentBackwards` 与 `TimeOverflow` 保留结构化上下文，`UnknownTask` 携带请求中的 `TaskId`。
- `dispose()` 幂等：第一次与后续调用都保持 `is_disposed() == true`。它清空全部待处理定时器、任务与帧请求，保留销毁前的逻辑时间，不触发回调或消息。
- 销毁后，`schedule_timer`、`create_task`、`complete_task`、`advance_to`、`tick` 与非空/空 `invalidate` 都返回 `SchedulerError::Disposed`；`cancel_timer` 与 `cancel_task` 返回 `false`，`take_frame` 返回 `None`。
- 销毁后只读诊断查询仍可调用：`now()` 保持销毁前时间，`pending_timer_count()` 与 `pending_task_count()` 为 `0`，`has_pending_frame()` 为 `false`。
- `advance_to` 的时间回退、定时器溢出、任务重复完成与未知任务都不会产生部分副作用；调用方可以继续使用原调度状态完成后续推进。

## 7. 垂直切片接入

`apps/rgui-vertical-slice/src/lib.rs` 中的 `VerticalSliceSession` 私有组合 `InteractionRuntime<CounterCardEvent>` 与 `RuntimeScheduler<CounterCardEvent>`，保留既有 `new`、`state`、`display_list`、`layout`、`focused_node` 与 `handle_input` 契约，并增加以下调度入口：

```rust
impl VerticalSliceSession {
    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: CounterCardEvent,
    ) -> Result<TimerId, SchedulerError>;
    pub fn cancel_timer(&mut self, timer: TimerId) -> bool;
    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError>;
    pub fn complete_task(
        &mut self,
        task: TaskId,
        payload: CounterCardEvent,
    ) -> Result<(), SchedulerError>;
    pub fn cancel_task(&mut self, task: TaskId) -> bool;
    pub fn advance_to(
        &mut self,
        target: LogicalTime,
    ) -> Result<SchedulerTick<CounterCardEvent>, SchedulerError>;
    pub fn tick(&mut self) -> Result<SchedulerTick<CounterCardEvent>, SchedulerError>;
    #[must_use]
    pub fn take_frame(&mut self) -> Option<FrameRequest>;
    pub fn dispose_scheduler(&mut self);
    #[must_use]
    pub fn scheduler_now(&self) -> LogicalTime;
    #[must_use]
    pub fn has_pending_frame(&self) -> bool;
}
```

- 会话初始没有待处理帧；无状态变化的输入、未命中指针事件与空 `tick` 不创建帧请求。
- `handle_input` 仍先把输入交给 `InteractionRuntime`，再按返回顺序应用 `CounterCardEvent`。只有 `CounterCardState` 实际变化时才重建 `ViewNode`、调用 `InteractionRuntime::sync`，并向调度器标记 `Invalidation::LAYOUT | Invalidation::PAINT`。
- `advance_to` 与 `tick` 先取得 `SchedulerTick`，再按 `messages` 原始顺序应用 payload；同一批中若状态发生变化，全部消息应用完成后最多同步一次布局并最多标记一次 `LAYOUT | PAINT`。未取走的多个批次帧请求继续按调度器规则合并。
- 取消的任务不写入状态；时间推进失败时不应用消息、不改变会话状态、布局与既有帧请求。
- `dispose_scheduler` 清空调度器并阻断后续调度与时序推进。销毁后既有 `handle_input` 仍按交互契约工作，但不再创建新的帧请求；调度器销毁不改变 `VerticalSlice` 的手动接口与 CPU/GPU 渲染路径。
- 既有 `VerticalSlice` 与 `VerticalSliceSession` 的显示列表、布局同步和离屏渲染输出保持兼容；本轮未修改显示列表内容、布局算法或后端呈现契约。

## 8. 确定性重放

- 调度器不使用真实时钟、线程、随机数、地址哈希顺序或全局可变状态。到期队列使用 `BTreeMap<(LogicalTime, sequence), QueueItem<M>>` 按确定键序取出消息；任务/定时器表只做按标识查询与删除，不参与消息排序。
- 相同初始状态与相同操作脚本在两个独立实例上得到相同的标识分配、逻辑时间、消息顺序、诊断计数与帧请求。
- 重放包含操作顺序而非仅最终状态：调度/取消/完成、推进或 `tick`、失效与 `take_frame` 的调用次序必须一致，才能复现同一历史。
- `rgui-runtime/tests/schedule_replay.rs` 比较两个独立实例逐步产生的 tick、时间、计数、帧请求与回退错误；`scheduler.rs`、`invalidation.rs` 与 `apps/rgui-vertical-slice/tests/scheduling_session.rs` 进一步覆盖稳定总序、取消、销毁与垂直切片接入。

## 9. 当前非目标与剩余差距

- 不实现原生窗口、操作系统事件循环、平台输入源、IME、剪贴板、拖放或系统对话框。
- 不实现真实系统时钟、线程池、后台异步执行器、磁盘/网络 I/O、`Future`/`Waker` 轮询、外部工作超时中断、panic 捕获或应用级错误边界。`RuntimeScheduler` 中的“任务”是显式句柄与结果队列，不是已启动的后台执行单元。
- 不实现动画、插值、过渡、声明式动效、输入/动画调度优先级或组件生命周期自动取消。
- 不实现树级布局/样式/绘制/语义失效传播、增量布局或样式重算；`Invalidation` 当前只表示显式分类与合并结果。
- 不实现实际帧绘制、呈现、表面同步、批处理或 GPU 资源生命周期；`FrameRequest` 不会直接调用 CPU/GPU 后端。
- 不实现状态订阅、派生值、通用 reducer 所有权、稳定列表 key、pointer capture、hover、disabled、右键/双击/多点触控、快捷键优先级、焦点陷阱或完整无障碍语义树。
- 不引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM，也不改变 workspace 的 `unsafe_code = "deny"` 约束。

这些能力的目标形态与迭代判据见 [框架开发蓝图](framework-blueprint.md) 第 6.8 节；本轮真实验证记录见 [验证记录](verification.md) 第 13 节。
