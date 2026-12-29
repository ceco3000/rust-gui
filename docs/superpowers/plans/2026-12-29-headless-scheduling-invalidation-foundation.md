# 无窗口确定性调度与失效传播基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 必须在 `plan_approved` 通过后，使用 `superpowers:subagent-driven-development`（推荐）或 `superpowers:executing-plans` 按任务逐步实施。步骤使用复选框（`- [ ]`）跟踪。每个任务先写失败测试，再写最小实现并复跑验证；本仓库未获用户明确要求时不得执行 `git commit`、创建分支或推送。

**Goal / 目标：** 在已完成的 `rgui-runtime` 无窗口交互子集之上增加并列的 `RuntimeScheduler<M>`，实现逻辑时间、可取消定时器、延迟任务句柄、显式销毁、失效分类、帧请求合并、稳定总序交付与确定性重放；在 `VerticalSliceSession` 中以兼容方式接入调度器，使输入和调度消息可以驱动 `CounterCard` 状态与布局同步，并把同一批状态变化合并为一个 `LAYOUT | PAINT` 帧请求。

**Architecture / 架构：** `InteractionRuntime<M>` 继续只负责“输入 → 当前布局命中/焦点 → 类型化消息”。新增 `rgui-runtime/src/schedule.rs` 提供与交互运行时并列的 `RuntimeScheduler<M>`，显式持有逻辑时间、定时器表、任务状态表、统一到期队列与待处理帧请求；内部使用 `BTreeMap<(LogicalTime, sequence), QueueItem<M>>` 保证按 `(due_at, sequence)` 稳定排序，不读取真实时钟、不启动线程、不执行回调，也不依赖全局可变状态。`VerticalSliceSession` 私有组合 `InteractionRuntime<CounterCardEvent>` 与 `RuntimeScheduler<CounterCardEvent>`，保留既有公开方法签名，并在输入或调度消息导致状态变化时同步布局并标记 `Invalidation::LAYOUT | Invalidation::PAINT`。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang` 与 `rgui-graphics-core`、CPU/GPU 离屏渲染验证；`rgui-runtime` 不新增任何第三方依赖、无 `unsafe`、无运行期 HTML/CSS/JS 解析器、JIT、tracing GC 或外部执行器。

**Spec / 规格：**

- `openspec/changes/headless-scheduling-invalidation-foundation/proposal.md`
- `openspec/changes/headless-scheduling-invalidation-foundation/design.md`
- `openspec/changes/headless-scheduling-invalidation-foundation/specs/headless-scheduling-invalidation/spec.md`
- `openspec/changes/headless-scheduling-invalidation-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.8 节

## Global Constraints

- 仅实施已批准的 `headless-scheduling-invalidation` 范围；计划获批前不得修改任何 Rust 源码、测试或 `Cargo.toml`。
- 不实现平台窗口、操作系统事件循环、IME、剪贴板、拖放、真实系统时钟、线程池、后台 I/O、`Future`/`Waker`、超时中断、panic 捕获、动画插值、过渡、增量布局、树级失效传播、实际绘制/呈现、无障碍语义树、国际化或错误边界。
- 不修改 `InteractionRuntime<M>` 的输入、点击、冒泡、焦点与键盘激活契约；不修改 `LogicalTime` 之外的公共时间源；不修改既有 `VerticalSlice` 手动接口、显示列表内容、CPU/GPU 输出契约或布局算法。
- `rgui-runtime` 正常直接依赖仍恰好为 `rgui-lang` 与 `rgui-graphics-core`；组件不得依赖 `rgui-runtime`；workspace 内部依赖保持向下无环。
- 保持 `unsafe_code = "deny"`；不引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。
- 第一次修改 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后执行 Rust 专项审查与 `security-review`，关闭全部发现并记录中文审查报告。
- 所有新增公开构造方法（`new` 等）和无副作用查询方法（`now`、`as_*`、`is_empty`、`contains`、`value`、计数、状态查询等）必须带 `#[must_use]`。
- 所有文档、计划、审查与验证记录使用简体中文；API 名称、命令、路径、错误原文与 JSON 键保持原样。
- 不手工编辑 `.codex/delivery-state.json`，不自行记录、伪造或模拟用户批准；审批只通过 Delivery Conductor 的交互式审批脚本完成。
- 交付门禁 `delivery_approved` 通过前不得归档 OpenSpec；未经用户另行明确要求不得提交、推送、创建分支或发布。

## File Structure

| 路径 | 责任 |
|---|---|
| `rgui-runtime/src/lib.rs` | 导出调度与失效公共类型 |
| `rgui-runtime/src/schedule.rs` | 定义逻辑时间、失效掩码、标识、帧请求、调度消息、错误与 `RuntimeScheduler<M>` |
| `rgui-runtime/src/runtime.rs` | 保持既有 `InteractionRuntime<M>` 不变 |
| `rgui-runtime/tests/schedule_models.rs` | 数据模型、逻辑时间边界与失效掩码测试 |
| `rgui-runtime/tests/scheduler.rs` | 定时器、任务、统一排序、取消、推进、销毁与诊断查询测试 |
| `rgui-runtime/tests/invalidation.rs` | 帧请求创建、合并、消费、重新编号与时间推进隔离测试 |
| `rgui-runtime/tests/schedule_replay.rs` | 独立调度器确定性重放测试 |
| `apps/rgui-vertical-slice/src/lib.rs` | `VerticalSliceSession` 增量接入私有调度器、失效合并与调度入口 |
| `apps/rgui-vertical-slice/tests/scheduling_session.rs` | 垂直切片调度、帧合并、取消、销毁与兼容性集成测试 |
| `apps/rgui-vertical-slice/tests/interaction_session.rs` | 保留并回归既有交互测试 |
| `apps/rgui-vertical-slice/tests/vertical_slice.rs` | 保留并回归既有 CPU/GPU 渲染测试 |
| `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` | 继续审计 `rgui-runtime` 依赖集合；除非测试断言需适配新模块，否则不修改 |
| `docs/runtime-scheduling.md` | 新增调度与失效公开契约、排序、取消、销毁、限制与示例说明 |
| `docs/interaction-runtime.md` | 更新“调度/失效未实现”的旧表述，明确交互运行时与并列调度器的职责边界 |
| `docs/architecture.md` | 更新运行时层结构与两条数据流（输入驱动、逻辑时间驱动） |
| `docs/framework-blueprint.md` | 仅根据真实验证结果更新第 6.1、6.8 节的能力成熟度、剩余差距与版本记录 |
| `docs/verification.md` | 追加本轮实际验证命令、退出码、测试数量、CPU/GPU 字节哈希和边界说明 |
| `docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-review.md` | ECC Rust 与安全审查记录 |
| `docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-consistency.md` | 交付前与归档后的规格、代码、文档、证据一致性审计 |
| `openspec/changes/headless-scheduling-invalidation-foundation/tasks.md` | 仅在对应验证通过后勾选完成项 |

## Public Interfaces

本计划实施后必须形成以下公开契约：

```rust
// rgui-runtime/src/schedule.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct LogicalTime(u64);

impl LogicalTime {
    pub const ZERO: Self = Self(0);
    #[must_use]
    pub const fn from_millis(millis: u64) -> Self;
    #[must_use]
    pub const fn as_millis(self) -> u64;
    #[must_use]
    pub const fn checked_add_millis(self, millis: u64) -> Option<Self>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Invalidation(u8);

impl Invalidation {
    pub const EMPTY: Self = Self(0);
    pub const LAYOUT: Self = Self(1 << 0);
    pub const STYLE: Self = Self(1 << 1);
    pub const PAINT: Self = Self(1 << 2);
    pub const SEMANTICS: Self = Self(1 << 3);

    #[must_use]
    pub const fn union(self, other: Self) -> Self;
    #[must_use]
    pub const fn contains(self, other: Self) -> bool;
    #[must_use]
    pub const fn is_empty(self) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimerId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(u64);

impl TimerId {
    #[must_use]
    pub const fn value(self) -> u64;
}

impl TaskId {
    #[must_use]
    pub const fn value(self) -> u64;
}

impl FrameId {
    #[must_use]
    pub const fn value(self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRequest {
    pub id: FrameId,
    pub requested_at: LogicalTime,
    pub invalidation: Invalidation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleSource {
    Timer(TimerId),
    Task(TaskId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledMessage<M> {
    pub source: ScheduleSource,
    pub due_at: LogicalTime,
    pub payload: M,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchedulerTick<M> {
    pub now: LogicalTime,
    pub messages: Vec<ScheduledMessage<M>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl<M> Default for RuntimeScheduler<M> {
    fn default() -> Self;
}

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
    pub fn advance_to(&mut self, target: LogicalTime) -> Result<SchedulerTick<M>, SchedulerError>;
    pub fn tick(&mut self) -> Result<SchedulerTick<M>, SchedulerError>;
    pub fn invalidate(
        &mut self,
        invalidation: Invalidation,
    ) -> Result<Option<FrameRequest>, SchedulerError>;
    pub fn take_frame(&mut self) -> Option<FrameRequest>;
    pub fn dispose(&mut self);
}
```

```rust
// apps/rgui-vertical-slice/src/lib.rs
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

## 核心状态与语义设计

`RuntimeScheduler<M>` 使用以下私有结构，所有公开行为都从这些显式状态推导：

```rust
type QueueKey = (LogicalTime, u64);

struct QueueItem<M> {
    source: ScheduleSource,
    payload: M,
}

enum TaskState {
    Active,
    Completed(QueueKey),
}

pub struct RuntimeScheduler<M> {
    now: LogicalTime,
    disposed: bool,
    next_timer_id: u64,
    next_task_id: u64,
    next_frame_id: u64,
    next_sequence: u64,
    queue: BTreeMap<QueueKey, QueueItem<M>>,
    timers: HashMap<TimerId, QueueKey>,
    tasks: HashMap<TaskId, TaskState>,
    pending_frame: Option<FrameRequest>,
}
```

- 构造时 `now = LogicalTime::ZERO`、`disposed = false`、三个 ID 计数器均为 `1`、`next_sequence = 0`，所有表为空。
- 定时器在创建成功时分配 `TimerId` 与序列号，截止时间为 `now.checked_add_millis(delay_millis)`；任务只在 `complete_task` 成功时分配序列号，截止时间为当前 `now`。定时器与任务共享同一序列号空间。
- `queue` 的键自然按 `(due_at, sequence)` 升序；`advance_to` 只弹出 `due_at <= target` 的条目，按弹出顺序生成消息，并从 `timers` 或 `tasks` 中删除对应条目。
- `tasks` 只保存活跃与已完成待输出任务；任务取消或输出后从表中移除，因此 `pending_task_count == tasks.len()`。已移除、未知、重复完成与销毁后的任务完成都按规格返回 `UnknownTask` 或优先返回 `Disposed`。
- `advance_to` 在修改任何状态前依次检查 `disposed` 与目标是否小于当前时间；这两类失败不改变时间、队列、表或帧。时间推进本身不创建、清除或修改 `pending_frame`。
- 所有变更入口先检查 `disposed`；`cancel_timer`/`cancel_task` 在销毁后直接返回 `false`，`take_frame` 返回 `None`；`dispose` 幂等地清空 `queue`、`timers`、`tasks`、`pending_frame` 并保留 `now`。
- `invalidate(EMPTY)` 在不处于 disposed 时返回 `Ok(None)` 且不改变已有帧；非空且在无帧创建时分配新 `FrameId`、记录 `requested_at = now`，已有帧时保留原标识和首次时间并合并掩码，返回当前帧快照。

## Test Strategy

| 验收域 | 自动化测试 |
|---|---|
| 逻辑时间、溢出、排序特征与公开数据模型 | `rgui-runtime/tests/schedule_models.rs` |
| 定时器 ID/排序/零延迟/取消、时间回退与溢出无副作用 | `rgui-runtime/tests/scheduler.rs` |
| 任务创建/完成/取消/迟到完成、任务与定时器统一排序 | `rgui-runtime/tests/scheduler.rs` |
| 销毁幂等、清理、错误优先级与只读诊断计数 | `rgui-runtime/tests/scheduler.rs` |
| 失效分类、帧合并、取帧后新帧、时间推进不改帧 | `rgui-runtime/tests/invalidation.rs` |
| 独立实例逐步快照重放与失败路径可重复 | `rgui-runtime/tests/schedule_replay.rs` |
| 垂直切片输入/调度帧合并、取消/销毁、空操作不建帧 | `apps/rgui-vertical-slice/tests/scheduling_session.rs` |
| 既有交互、焦点、显示列表与 CPU/GPU 输出兼容 | `interaction_session.rs`、`vertical_slice.rs`、CPU/GPU 命令 |
| 依赖集合、无环 DAG、禁用运行期引擎、格式与 Clippy | `rgui-workspace-checks`、全量 Rust 工具链门禁 |
| 规格、代码、文档、证据一致性 | Task 8 一致性审计与 Delivery Conductor 门禁 |

## Task 1：建立调度数据模型、逻辑时间与失效掩码

**Files:**

- Modify: `rgui-runtime/src/lib.rs`
- Create: `rgui-runtime/src/schedule.rs`
- Create: `rgui-runtime/tests/schedule_models.rs`

**Interfaces:**

- 产出 `LogicalTime`、`Invalidation`、`TimerId`、`TaskId`、`FrameId`、`FrameRequest`、`ScheduleSource`、`ScheduledMessage<M>`、`SchedulerTick<M>`、`SchedulerError` 并通过 `rgui-runtime/src/lib.rs` 重新导出。
- `rgui-runtime/src/runtime.rs` 与 `rgui-runtime/src/input.rs` 不修改。

### Step 1：先写失败的数据模型测试

创建 `rgui-runtime/tests/schedule_models.rs`：

```rust
use rgui_runtime::{
    FrameRequest, Invalidation, LogicalTime, ScheduleSource, ScheduledMessage, SchedulerError,
    SchedulerTick,
};

#[test]
fn logical_time_supports_zero_queries_and_checked_addition() {
    assert_eq!(LogicalTime::default(), LogicalTime::ZERO);
    assert_eq!(LogicalTime::ZERO.as_millis(), 0);
    assert_eq!(LogicalTime::from_millis(42).as_millis(), 42);
    assert_eq!(
        LogicalTime::from_millis(7).checked_add_millis(5),
        Some(LogicalTime::from_millis(12))
    );
    assert_eq!(LogicalTime::from_millis(u64::MAX).checked_add_millis(1), None);
    assert_eq!(
        LogicalTime::from_millis(u64::MAX - 5).checked_add_millis(10),
        None
    );
    assert!(LogicalTime::from_millis(2) < LogicalTime::from_millis(3));
}

#[test]
fn invalidation_mask_is_composable_and_empty_is_explicit() {
    let layout_and_paint = Invalidation::LAYOUT.union(Invalidation::PAINT);
    assert!(Invalidation::EMPTY.is_empty());
    assert!(Invalidation::EMPTY.contains(Invalidation::EMPTY));
    assert!(!Invalidation::LAYOUT.is_empty());
    assert!(!Invalidation::STYLE.is_empty());
    assert!(!Invalidation::PAINT.is_empty());
    assert!(!Invalidation::SEMANTICS.is_empty());
    assert!(layout_and_paint.contains(Invalidation::LAYOUT));
    assert!(layout_and_paint.contains(Invalidation::PAINT));
    assert!(!layout_and_paint.contains(Invalidation::STYLE));
    assert!(!Invalidation::LAYOUT.contains(layout_and_paint));
}

#[test]
fn scheduler_errors_and_ticks_expose_structured_public_fields() {
    let error = SchedulerError::TimeOverflow {
        now: LogicalTime::from_millis(9),
        delay_millis: 4,
    };
    assert_eq!(error, error.clone());

    let frame = FrameRequest {
        id: produced_frame_id(),
        requested_at: LogicalTime::from_millis(2),
        invalidation: Invalidation::PAINT,
    };
    assert_eq!(frame.requested_at.as_millis(), 2);

    let tick = SchedulerTick {
        now: LogicalTime::from_millis(2),
        messages: Vec::<ScheduledMessage<u32>>::new(),
    };
    assert!(tick.messages.is_empty());
    let source: Option<ScheduleSource> = None;
    assert_eq!(source, None);
}

fn produced_frame_id() -> rgui_runtime::FrameId {
    rgui_runtime::RuntimeScheduler::<u32>::new()
        .invalidate(Invalidation::PAINT)
        .expect("new scheduler accepts non-empty invalidation")
        .expect("non-empty invalidation creates a frame")
        .id
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test schedule_models
```

Expected: 退出码非零，原因是 `rgui-runtime` 尚未导出调度类型与 `RuntimeScheduler`。不得先写实现跳过失败确认。

### Step 3：实现最小数据模型与导出

在 `rgui-runtime/src/schedule.rs` 写入以下基础实现（`RuntimeScheduler` 先提供 `new`、`invalidate` 与 `FrameId` 计数，以满足编译和本任务的公开数据测试；其余方法在后续任务补齐）：

```rust
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct LogicalTime(u64);

impl LogicalTime {
    pub const ZERO: Self = Self(0);

    #[must_use]
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }

    #[must_use]
    pub const fn checked_add_millis(self, millis: u64) -> Option<Self> {
        match self.0.checked_add(millis) {
            Some(millis) => Some(Self(millis)),
            None => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Invalidation(u8);

impl Invalidation {
    pub const EMPTY: Self = Self(0);
    pub const LAYOUT: Self = Self(1 << 0);
    pub const STYLE: Self = Self(1 << 1);
    pub const PAINT: Self = Self(1 << 2);
    pub const SEMANTICS: Self = Self(1 << 3);

    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimerId(u64);

impl TimerId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(u64);

impl TaskId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(u64);

impl FrameId {
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRequest {
    pub id: FrameId,
    pub requested_at: LogicalTime,
    pub invalidation: Invalidation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleSource {
    Timer(TimerId),
    Task(TaskId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledMessage<M> {
    pub source: ScheduleSource,
    pub due_at: LogicalTime,
    pub payload: M,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchedulerTick<M> {
    pub now: LogicalTime,
    pub messages: Vec<ScheduledMessage<M>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

type QueueKey = (LogicalTime, u64);

struct QueueItem<M> {
    source: ScheduleSource,
    payload: M,
}

enum TaskState {
    Active,
    Completed(QueueKey),
}

pub struct RuntimeScheduler<M> {
    now: LogicalTime,
    disposed: bool,
    next_timer_id: u64,
    next_task_id: u64,
    next_frame_id: u64,
    next_sequence: u64,
    queue: BTreeMap<QueueKey, QueueItem<M>>,
    timers: HashMap<TimerId, QueueKey>,
    tasks: HashMap<TaskId, TaskState>,
    pending_frame: Option<FrameRequest>,
}
```

`RuntimeScheduler<M>` 的初始化、`Default` 与 `invalidate` 实现：

```rust
impl<M> Default for RuntimeScheduler<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> RuntimeScheduler<M> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            now: LogicalTime::ZERO,
            disposed: false,
            next_timer_id: 1,
            next_task_id: 1,
            next_frame_id: 1,
            next_sequence: 0,
            queue: BTreeMap::new(),
            timers: HashMap::new(),
            tasks: HashMap::new(),
            pending_frame: None,
        }
    }

    pub fn invalidate(
        &mut self,
        invalidation: Invalidation,
    ) -> Result<Option<FrameRequest>, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if invalidation.is_empty() {
            return Ok(None);
        }
        let frame = match self.pending_frame {
            Some(current) => FrameRequest {
                invalidation: current.invalidation.union(invalidation),
                ..current
            },
            None => FrameRequest {
                id: FrameId(self.next_frame_id),
                requested_at: self.now,
                invalidation,
            },
        };
        if self.pending_frame.is_none() {
            self.next_frame_id += 1;
        }
        self.pending_frame = Some(frame);
        Ok(Some(frame))
    }
}
```

更新 `rgui-runtime/src/lib.rs`：

```rust
mod input;
mod runtime;
mod schedule;

pub use input::{InputEvent, Key, Modifiers};
pub use runtime::InteractionRuntime;
pub use schedule::{
    FrameId, FrameRequest, Invalidation, LogicalTime, RuntimeScheduler, ScheduleSource,
    ScheduledMessage, SchedulerError, SchedulerTick, TaskId, TimerId,
};
```

### Step 4：复跑测试与静态检查

```bash
cargo test -p rgui-runtime --test schedule_models
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 数据模型测试通过；Clippy 退出码为 `0`；若 Clippy 提示 `new_without_default`，保持 `Default` 实现而不是添加忽略。

### Step 5：检查点

- [x] 所有调度公共类型可从 `rgui-runtime` 根导出。
- [x] `LogicalTime` 满足非负毫秒、可排序、检查和溢出。
- [x] `Invalidation` 支持四个分类、空值、并集与包含。
- [x] `rgui-runtime` 依赖未变化，未引入第三方依赖或 `unsafe`。

## Task 2：实现逻辑时间推进、定时器与统一队列

**Files:**

- Modify: `rgui-runtime/src/schedule.rs`
- Create: `rgui-runtime/tests/scheduler.rs`

**Interfaces:**

- 增加 `now`、`schedule_timer`、`cancel_timer`、`advance_to`、`tick`、`pending_timer_count`、`is_disposed` 与基础 `dispose`。
- 队列按 `(due_at, sequence)` 排序，定时器创建时消耗序列号。

### Step 1：先写失败的时间与定时器测试

创建 `rgui-runtime/tests/scheduler.rs`，先加入以下测试：

```rust
use rgui_runtime::{LogicalTime, RuntimeScheduler, ScheduleSource, SchedulerError};

#[test]
fn new_scheduler_starts_at_zero_without_pending_work() {
    let scheduler = RuntimeScheduler::<u32>::new();
    assert_eq!(scheduler.now(), LogicalTime::ZERO);
    assert!(!scheduler.is_disposed());
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(!scheduler.has_pending_frame());
}

#[test]
fn timers_use_stable_ids_and_deadline_then_creation_order() {
    let mut scheduler = RuntimeScheduler::<&'static str>::new();
    let ten = scheduler.schedule_timer(10, "ten").unwrap();
    let first_five = scheduler.schedule_timer(5, "first-five").unwrap();
    let second_five = scheduler.schedule_timer(5, "second-five").unwrap();

    assert_eq!(ten.value(), 1);
    assert_eq!(first_five.value(), 2);
    assert_eq!(second_five.value(), 3);
    assert_eq!(scheduler.pending_timer_count(), 3);

    let tick = scheduler.advance_to(LogicalTime::from_millis(10)).unwrap();
    assert_eq!(tick.now, LogicalTime::from_millis(10));
    assert_eq!(
        tick.messages
            .iter()
            .map(|message| (message.source, message.due_at, message.payload))
            .collect::<Vec<_>>(),
        vec![
            (
                ScheduleSource::Timer(first_five),
                LogicalTime::from_millis(5),
                "first-five"
            ),
            (
                ScheduleSource::Timer(second_five),
                LogicalTime::from_millis(5),
                "second-five"
            ),
            (
                ScheduleSource::Timer(ten),
                LogicalTime::from_millis(10),
                "ten"
            ),
        ]
    );
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert!(scheduler.tick().unwrap().messages.is_empty());
}

#[test]
fn zero_delay_timer_waits_for_explicit_tick_and_fires_once() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let timer = scheduler.schedule_timer(0, 7).unwrap();
    assert_eq!(scheduler.pending_timer_count(), 1);

    let first = scheduler.tick().unwrap();
    assert_eq!(first.messages.len(), 1);
    assert_eq!(first.messages[0].source, ScheduleSource::Timer(timer));
    assert_eq!(first.messages[0].due_at, LogicalTime::ZERO);
    assert_eq!(first.messages[0].payload, 7);

    let second = scheduler.tick().unwrap();
    assert!(second.messages.is_empty());
    assert_eq!(scheduler.pending_timer_count(), 0);
}

#[test]
fn cancel_timer_removes_only_pending_timer() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let timer = scheduler.schedule_timer(10, 1).unwrap();
    assert_eq!(scheduler.pending_timer_count(), 1);
    assert!(scheduler.cancel_timer(timer));
    assert!(!scheduler.cancel_timer(timer));
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert!(scheduler.advance_to(LogicalTime::from_millis(10)).unwrap().messages.is_empty());
}

#[test]
fn backwards_time_is_rejected_without_mutating_state() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let timer = scheduler.schedule_timer(2, 5).unwrap();
    assert!(scheduler
        .advance_to(LogicalTime::from_millis(10))
        .is_ok());
    let pending = scheduler.schedule_timer(2, 6).unwrap();
    let error = scheduler
        .advance_to(LogicalTime::from_millis(9))
        .unwrap_err();
    assert_eq!(
        error,
        SchedulerError::TimeWentBackwards {
            current: LogicalTime::from_millis(10),
            requested: LogicalTime::from_millis(9),
        }
    );
    assert_eq!(scheduler.now(), LogicalTime::from_millis(10));
    assert_eq!(scheduler.pending_timer_count(), 1);
    assert_eq!(timer.value(), 1);
    let tick = scheduler.advance_to(LogicalTime::from_millis(12)).unwrap();
    assert_eq!(tick.messages.len(), 1);
    assert_eq!(tick.messages[0].source, ScheduleSource::Timer(pending));
}

#[test]
fn timer_overflow_does_not_allocate_an_identifier_or_change_counts() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let now = LogicalTime::from_millis(u64::MAX - 5);
    scheduler.advance_to(now).unwrap();
    assert_eq!(
        scheduler.schedule_timer(10, 1),
        Err(SchedulerError::TimeOverflow {
            now,
            delay_millis: 10,
        })
    );
    assert_eq!(scheduler.now(), now);
    assert_eq!(scheduler.pending_timer_count(), 0);
    let first_valid = scheduler.schedule_timer(0, 2).unwrap();
    assert_eq!(first_valid.value(), 1);
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test scheduler
```

Expected: 退出码非零，原因是 `RuntimeScheduler` 尚未提供定时器、时间推进与查询方法。保留 Task 1 已通过的数据模型测试，不添加占位实现。

### Step 3：实现定时器、推进与销毁基础

在 `rgui-runtime/src/schedule.rs` 的 `impl<M> RuntimeScheduler<M>` 中补齐：

```rust
    #[must_use]
    pub fn now(&self) -> LogicalTime {
        self.now
    }

    #[must_use]
    pub fn is_disposed(&self) -> bool {
        self.disposed
    }

    #[must_use]
    pub fn pending_timer_count(&self) -> usize {
        self.timers.len()
    }

    #[must_use]
    pub fn pending_task_count(&self) -> usize {
        self.tasks.len()
    }

    #[must_use]
    pub fn has_pending_frame(&self) -> bool {
        self.pending_frame.is_some()
    }

    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: M,
    ) -> Result<TimerId, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        let Some(due_at) = self.now.checked_add_millis(delay_millis) else {
            return Err(SchedulerError::TimeOverflow {
                now: self.now,
                delay_millis,
            });
        };
        let timer = TimerId(self.next_timer_id);
        let sequence = self.next_sequence;
        let key = (due_at, sequence);
        self.next_timer_id += 1;
        self.next_sequence += 1;
        self.timers.insert(timer, key);
        self.queue.insert(
            key,
            QueueItem {
                source: ScheduleSource::Timer(timer),
                payload,
            },
        );
        Ok(timer)
    }

    pub fn cancel_timer(&mut self, timer: TimerId) -> bool {
        if self.disposed {
            return false;
        }
        let Some(key) = self.timers.remove(&timer) else {
            return false;
        };
        self.queue.remove(&key);
        true
    }

    pub fn advance_to(
        &mut self,
        target: LogicalTime,
    ) -> Result<SchedulerTick<M>, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if target < self.now {
            return Err(SchedulerError::TimeWentBackwards {
                current: self.now,
                requested: target,
            });
        }
        let mut messages = Vec::new();
        loop {
            let Some((&key, _)) = self.queue.first_key_value() else {
                break;
            };
            if key.0 > target {
                break;
            }
            let Some((_, item)) = self.queue.pop_first() else {
                break;
            };
            match item.source {
                ScheduleSource::Timer(timer) => {
                    self.timers.remove(&timer);
                }
                ScheduleSource::Task(task) => {
                    self.tasks.remove(&task);
                }
            }
            messages.push(ScheduledMessage {
                source: item.source,
                due_at: key.0,
                payload: item.payload,
            });
        }
        self.now = target;
        Ok(SchedulerTick {
            now: target,
            messages,
        })
    }

    pub fn tick(&mut self) -> Result<SchedulerTick<M>, SchedulerError> {
        let now = self.now;
        self.advance_to(now)
    }

    pub fn dispose(&mut self) {
        self.disposed = true;
        self.queue.clear();
        self.timers.clear();
        self.tasks.clear();
        self.pending_frame = None;
    }
```

注意：`advance_to` 只有在完成 disposed 与时间回退检查后才移动或弹出条目；`tick` 复用 `advance_to(self.now)`，因此 disposed 检查与零延迟语义自动一致。

### Step 4：复跑定时器测试

```bash
cargo test -p rgui-runtime --test scheduler
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 当前定时器与时间测试通过；Clippy 退出码为 `0`。

### Step 5：检查点

- [x] 定时器从 1 开始分配永不复用的 `TimerId`。
- [x] 同截止时间按创建顺序输出；零延迟只在显式 `tick`/`advance_to` 时输出一次。
- [x] 时间回退与定时器溢出均无任何状态副作用。
- [x] `dispose` 已具备清理基础且保留当前逻辑时间。

## Task 3：实现任务生命周期、取消、销毁与诊断一致性

**Files:**

- Modify: `rgui-runtime/src/schedule.rs`
- Modify: `rgui-runtime/tests/scheduler.rs`

**Interfaces:**

- 增加 `create_task`、`complete_task`、`cancel_task`，并完成所有 disposed 路径与错误优先级。
- 任务与定时器共用同一序列号空间和 `queue`。

### Step 1：追加失败的任务与销毁测试

在 `rgui-runtime/tests/scheduler.rs` 追加：

```rust
#[test]
fn task_completion_is_delivered_once_and_late_completion_is_rejected() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    scheduler.advance_to(LogicalTime::from_millis(4)).unwrap();
    let task = scheduler.create_task().unwrap();
    assert_eq!(task.value(), 1);
    assert_eq!(scheduler.pending_task_count(), 1);

    assert_eq!(scheduler.complete_task(task, 99), Ok(()));
    assert_eq!(scheduler.pending_task_count(), 1);
    let tick = scheduler.tick().unwrap();
    assert_eq!(tick.messages.len(), 1);
    assert_eq!(tick.messages[0].source, ScheduleSource::Task(task));
    assert_eq!(tick.messages[0].due_at, LogicalTime::from_millis(4));
    assert_eq!(tick.messages[0].payload, 99);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert_eq!(
        scheduler.complete_task(task, 100),
        Err(SchedulerError::UnknownTask(task))
    );
    assert!(scheduler.tick().unwrap().messages.is_empty());
}

#[test]
fn cancel_task_removes_active_or_completed_work_and_closes_identity() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let active = scheduler.create_task().unwrap();
    assert!(scheduler.cancel_task(active));
    assert!(!scheduler.cancel_task(active));
    assert_eq!(scheduler.pending_task_count(), 0);
    assert_eq!(
        scheduler.complete_task(active, 1),
        Err(SchedulerError::UnknownTask(active))
    );

    let completed = scheduler.create_task().unwrap();
    scheduler.complete_task(completed, 2).unwrap();
    assert!(scheduler.cancel_task(completed));
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(scheduler.tick().unwrap().messages.is_empty());
    assert_eq!(
        scheduler.complete_task(completed, 3),
        Err(SchedulerError::UnknownTask(completed))
    );
}

#[test]
fn duplicate_completion_and_unknown_task_never_enqueue_messages() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let task = scheduler.create_task().unwrap();
    scheduler.complete_task(task, 1).unwrap();
    assert_eq!(
        scheduler.complete_task(task, 2),
        Err(SchedulerError::UnknownTask(task))
    );
    let cancelled = scheduler.create_task().unwrap();
    assert!(scheduler.cancel_task(cancelled));
    assert_eq!(
        scheduler.complete_task(cancelled, 3),
        Err(SchedulerError::UnknownTask(cancelled))
    );
    assert_eq!(scheduler.tick().unwrap().messages.len(), 1);
}
```

继续在同一文件中追加：

```rust
#[test]
fn timers_and_tasks_share_a_stable_total_order() {
    let mut first = RuntimeScheduler::<&'static str>::new();
    let timer = first.schedule_timer(0, "timer").unwrap();
    let task = first.create_task().unwrap();
    first.complete_task(task, "task").unwrap();
    let first_tick = first.tick().unwrap();
    assert_eq!(
        first_tick
            .messages
            .iter()
            .map(|message| message.source)
            .collect::<Vec<_>>(),
        vec![ScheduleSource::Timer(timer), ScheduleSource::Task(task)]
    );

    let mut second = RuntimeScheduler::<&'static str>::new();
    let task = second.create_task().unwrap();
    second.complete_task(task, "task").unwrap();
    let timer = second.schedule_timer(0, "timer").unwrap();
    let second_tick = second.tick().unwrap();
    assert_eq!(
        second_tick
            .messages
            .iter()
            .map(|message| message.source)
            .collect::<Vec<_>>(),
        vec![ScheduleSource::Task(task), ScheduleSource::Timer(timer)]
    );
}

#[test]
fn dispose_is_idempotent_and_rejects_all_mutating_operations() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    scheduler.advance_to(LogicalTime::from_millis(12)).unwrap();
    let timer = scheduler.schedule_timer(5, 1).unwrap();
    let task = scheduler.create_task().unwrap();
    scheduler.complete_task(task, 2).unwrap();
    scheduler.invalidate(rgui_runtime::Invalidation::PAINT).unwrap();

    scheduler.dispose();
    scheduler.dispose();
    assert!(scheduler.is_disposed());
    assert_eq!(scheduler.now(), LogicalTime::from_millis(12));
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(!scheduler.has_pending_frame());
    assert!(!scheduler.cancel_timer(timer));
    assert!(!scheduler.cancel_task(task));
    assert_eq!(scheduler.take_frame(), None);
    assert_eq!(scheduler.tick(), Err(SchedulerError::Disposed));
    assert_eq!(
        scheduler.advance_to(LogicalTime::ZERO),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(
        scheduler.schedule_timer(u64::MAX, 3),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(scheduler.create_task(), Err(SchedulerError::Disposed));
    assert_eq!(
        scheduler.complete_task(task, 4),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(
        scheduler.invalidate(rgui_runtime::Invalidation::EMPTY),
        Err(SchedulerError::Disposed)
    );
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test scheduler
```

Expected: 退出码非零，原因是任务方法未实现、`take_frame` 与 disposed 检查缺失。不得先补齐实现跳过失败确认。

### Step 3：实现任务生命周期与所有 disposed 路径

在 `rgui-runtime/src/schedule.rs` 中增加：

```rust
    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        let task = TaskId(self.next_task_id);
        self.next_task_id += 1;
        self.tasks.insert(task, TaskState::Active);
        Ok(task)
    }

    pub fn complete_task(&mut self, task: TaskId, payload: M) -> Result<(), SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if !matches!(self.tasks.get(&task), Some(TaskState::Active)) {
            return Err(SchedulerError::UnknownTask(task));
        }
        let sequence = self.next_sequence;
        let key = (self.now, sequence);
        self.next_sequence += 1;
        self.queue.insert(
            key,
            QueueItem {
                source: ScheduleSource::Task(task),
                payload,
            },
        );
        self.tasks.insert(task, TaskState::Completed(key));
        Ok(())
    }

    pub fn cancel_task(&mut self, task: TaskId) -> bool {
        if self.disposed {
            return false;
        }
        let Some(state) = self.tasks.remove(&task) else {
            return false;
        };
        if let TaskState::Completed(key) = state {
            self.queue.remove(&key);
        }
        true
    }

    pub fn take_frame(&mut self) -> Option<FrameRequest> {
        if self.disposed {
            return None;
        }
        self.pending_frame.take()
    }
```

同时在 `invalidate`、`schedule_timer`、`cancel_timer`、`advance_to`、`tick` 与 `dispose` 中确认 disposed 检查位于参数、回退和溢出检查之前；`cancel_timer`/`cancel_task` 在 disposed 时返回 `false`，`take_frame` 返回 `None`。

### Step 4：复跑调度器测试与 Clippy

```bash
cargo test -p rgui-runtime --test scheduler
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 定时器、任务、排序、取消、销毁与诊断测试全部通过；Clippy 退出码为 `0`。

### Step 5：检查点

- [x] `TaskId` 从 1 开始递增且不复用；取消或交付后身份不会恢复。
- [x] 已完成待输出任务在输出前仍计入 `pending_task_count`。
- [x] 定时器与任务消息按 `(due_at, sequence)` 使用同一稳定总序。
- [x] `dispose` 幂等、清空全部待处理工作与帧，并保留 `now`。
- [x] disposed 状态下所有入口的错误与返回值优先级符合规格。

## Task 4：实现失效分类、帧请求合并与消费

**Files:**

- Modify: `rgui-runtime/src/schedule.rs`
- Create: `rgui-runtime/tests/invalidation.rs`

**Interfaces:**

- 以 Task 1 的 `invalidate` 为基础，验证并补齐 `take_frame`、帧编号、请求时间、并集合并、空失效与时间推进隔离。

### Step 1：先写失败的失效与取帧测试

创建 `rgui-runtime/tests/invalidation.rs`：

```rust
use rgui_runtime::{FrameRequest, Invalidation, LogicalTime, RuntimeScheduler, SchedulerError};

#[test]
fn empty_invalidation_does_not_create_or_modify_a_frame() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    assert_eq!(scheduler.invalidate(Invalidation::EMPTY), Ok(None));
    assert!(!scheduler.has_pending_frame());

    let style = scheduler.invalidate(Invalidation::STYLE).unwrap().unwrap();
    assert_eq!(scheduler.invalidate(Invalidation::EMPTY), Ok(None));
    assert_eq!(
        scheduler.take_frame(),
        Some(FrameRequest {
            id: style.id,
            requested_at: LogicalTime::ZERO,
            invalidation: Invalidation::STYLE,
        })
    );
    assert_eq!(scheduler.take_frame(), None);
}

#[test]
fn non_empty_invalidations_merge_identity_time_and_mask() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let first = scheduler.invalidate(Invalidation::LAYOUT).unwrap().unwrap();
    scheduler.advance_to(LogicalTime::from_millis(3)).unwrap();
    let second = scheduler.invalidate(Invalidation::PAINT).unwrap().unwrap();
    scheduler.advance_to(LogicalTime::from_millis(5)).unwrap();
    let third = scheduler.invalidate(Invalidation::SEMANTICS).unwrap().unwrap();

    assert_eq!(first.id.value(), 1);
    assert_eq!(first.requested_at, LogicalTime::ZERO);
    assert_eq!(second.id, first.id);
    assert_eq!(second.requested_at, LogicalTime::ZERO);
    assert_eq!(third.id, first.id);
    assert_eq!(third.requested_at, LogicalTime::ZERO);
    let expected = Invalidation::LAYOUT
        .union(Invalidation::PAINT)
        .union(Invalidation::SEMANTICS);
    assert_eq!(third.invalidation, expected);
    assert_eq!(scheduler.take_frame(), Some(third));
    assert_eq!(scheduler.take_frame(), None);
}

#[test]
fn consuming_a_frame_allows_a_new_id_and_request_time() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let first = scheduler.invalidate(Invalidation::STYLE).unwrap().unwrap();
    assert_eq!(scheduler.take_frame(), Some(first));
    scheduler.advance_to(LogicalTime::from_millis(2)).unwrap();
    let second = scheduler.invalidate(Invalidation::PAINT).unwrap().unwrap();
    assert_eq!(first.id.value(), 1);
    assert_eq!(second.id.value(), 2);
    assert_eq!(second.requested_at, LogicalTime::from_millis(2));
    assert_eq!(second.invalidation, Invalidation::PAINT);
}

#[test]
fn time_progress_does_not_implicitly_create_or_change_frames() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let frame = scheduler
        .invalidate(Invalidation::PAINT)
        .unwrap()
        .unwrap();
    scheduler.schedule_timer(1, 1).unwrap();
    scheduler.schedule_timer(2, 2).unwrap();
    let tick = scheduler.advance_to(LogicalTime::from_millis(2)).unwrap();
    assert_eq!(tick.messages.len(), 2);
    assert_eq!(scheduler.take_frame(), Some(frame));
    assert_eq!(scheduler.invalidate(Invalidation::EMPTY), Ok(None));
}

#[test]
fn disposed_scheduler_rejects_invalidation_and_clears_pending_frame() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    scheduler.invalidate(Invalidation::LAYOUT).unwrap();
    scheduler.dispose();
    assert_eq!(
        scheduler.invalidate(Invalidation::PAINT),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(scheduler.take_frame(), None);
}
```

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test invalidation
```

Expected: 退出码非零，原因是 Task 1 的 `invalidate` 尚未接入完整合并/销毁语义或 `take_frame` 尚未实现。失败必须来自断言或缺少 API，不得因测试错误而失败。

### Step 3：完成 `invalidate` 与 `take_frame` 最小实现

确保 `invalidate` 按以下确定路径执行：

```rust
    pub fn invalidate(
        &mut self,
        invalidation: Invalidation,
    ) -> Result<Option<FrameRequest>, SchedulerError> {
        if self.disposed {
            return Err(SchedulerError::Disposed);
        }
        if invalidation.is_empty() {
            return Ok(None);
        }
        match self.pending_frame {
            Some(current) => {
                let merged = current.invalidation.union(invalidation);
                self.pending_frame = Some(FrameRequest {
                    invalidation: merged,
                    ..current
                });
                Ok(self.pending_frame)
            }
            None => {
                let frame = FrameRequest {
                    id: FrameId(self.next_frame_id),
                    requested_at: self.now,
                    invalidation,
                };
                self.next_frame_id += 1;
                self.pending_frame = Some(frame);
                Ok(Some(frame))
            }
        }
    }

    pub fn take_frame(&mut self) -> Option<FrameRequest> {
        if self.disposed {
            return None;
        }
        self.pending_frame.take()
    }
```

### Step 4：复跑失效测试与全部运行时测试

```bash
cargo test -p rgui-runtime --test invalidation
cargo test -p rgui-runtime
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 运行时全部既有与新增测试通过；Clippy 退出码为 `0`。

### Step 5：检查点

- [x] 空失效返回 `Ok(None)` 且不改变已有帧或帧标识。
- [x] 多次非空失效复用同一 `FrameId` 与首次 `requested_at`，掩码按并集合并。
- [x] `take_frame` 只消费一次，后续新失效分配新 `FrameId`。
- [x] 时间推进不创建、清除或修改帧请求；销毁清除帧且拒绝后续失效。

## Task 5：建立独立调度器确定性重放测试

**Files:**

- Create: `rgui-runtime/tests/schedule_replay.rs`
- Reuse: `rgui-runtime/tests/scheduler.rs`、`invalidation.rs` 中的公开接口

**Interfaces:**

- 仅通过 `rgui-runtime` 公开 API 执行相同脚本，比较每一步的 tick、错误、诊断查询、帧请求与标识。

### Step 1：先写失败的确定性重放测试

创建 `rgui-runtime/tests/schedule_replay.rs`：

```rust
use rgui_runtime::{
    FrameRequest, Invalidation, LogicalTime, RuntimeScheduler, SchedulerError, SchedulerTick,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Payload {
    Timer(u8),
    Task(u8),
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    tick: SchedulerTick<Payload>,
    now: LogicalTime,
    timer_count: usize,
    task_count: usize,
    pending_frame: Option<FrameRequest>,
    backward_error: Option<SchedulerError>,
}

fn run_script() -> Vec<Snapshot> {
    let mut scheduler = RuntimeScheduler::<Payload>::new();
    let mut snapshots = Vec::new();

    let timer = scheduler
        .schedule_timer(10, Payload::Timer(10))
        .unwrap();
    let task = scheduler.create_task().unwrap();
    scheduler
        .complete_task(task, Payload::Task(1))
        .unwrap();
    let frame = scheduler
        .invalidate(Invalidation::LAYOUT)
        .unwrap()
        .unwrap();
    assert_eq!(frame.id.value(), 1);
    assert_eq!(timer.value(), 1);
    assert_eq!(task.value(), 1);

    let first = scheduler.tick().unwrap();
    snapshots.push(Snapshot {
        tick: first,
        now: scheduler.now(),
        timer_count: scheduler.pending_timer_count(),
        task_count: scheduler.pending_task_count(),
        pending_frame: scheduler.take_frame(),
        backward_error: None,
    });

    let cancelled_timer = scheduler
        .schedule_timer(1, Payload::Timer(9))
        .unwrap();
    assert_eq!(cancelled_timer.value(), 2);
    assert!(scheduler.cancel_timer(cancelled_timer));

    let second_timer = scheduler
        .schedule_timer(3, Payload::Timer(3))
        .unwrap();
    scheduler
        .invalidate(Invalidation::LAYOUT.union(Invalidation::PAINT))
        .unwrap();
    scheduler.advance_to(LogicalTime::from_millis(4)).unwrap();
    let second = scheduler.tick().unwrap();
    snapshots.push(Snapshot {
        tick: second,
        now: scheduler.now(),
        timer_count: scheduler.pending_timer_count(),
        task_count: scheduler.pending_task_count(),
        pending_frame: scheduler.invalidate(Invalidation::PAINT).unwrap(),
        backward_error: scheduler
            .advance_to(LogicalTime::from_millis(3))
            .err(),
    });
    assert_eq!(second_timer.value(), 3);
    scheduler.dispose();
    snapshots.push(Snapshot {
        tick: SchedulerTick {
            now: scheduler.now(),
            messages: Vec::new(),
        },
        now: scheduler.now(),
        timer_count: scheduler.pending_timer_count(),
        task_count: scheduler.pending_task_count(),
        pending_frame: scheduler.take_frame(),
        backward_error: scheduler.tick().err(),
    });
    snapshots
}

#[test]
fn independent_schedulers_replay_identical_history() {
    let first = run_script();
    let second = run_script();
    assert_eq!(first, second);
    assert_eq!(first.len(), 3);
    assert_eq!(
        first[2].backward_error,
        Some(SchedulerError::Disposed)
    );
    assert_eq!(first[2].timer_count, 0);
    assert_eq!(first[2].task_count, 0);
    assert_eq!(first[2].pending_frame, None);
}

#[test]
fn replay_has_no_shared_state_between_instances() {
    let mut first = RuntimeScheduler::<Payload>::new();
    let mut second = RuntimeScheduler::<Payload>::new();
    let first_timer = first.schedule_timer(1, Payload::Timer(1)).unwrap();
    let second_timer = second.schedule_timer(1, Payload::Timer(2)).unwrap();

    assert_eq!(first_timer.value(), 1);
    assert_eq!(second_timer.value(), 1);
    assert_eq!(first.tick().unwrap().messages[0].payload, Payload::Timer(1));
    assert_eq!(second.tick().unwrap().messages[0].payload, Payload::Timer(2));
    assert!(first.tick().unwrap().messages.is_empty());
    assert!(second.tick().unwrap().messages.is_empty());
}
```

该测试在完整调度 API 实现前应失败；实现完成后必须直接通过全部真实断言。不得通过人为写错预期或临时修改正确断言来制造失败。

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-runtime --test schedule_replay
```

Expected: 当前因完整调度 API 尚未实现而退出码非零；Task 2 与 Task 3 完成后，本测试应直接通过。不得保留或人为添加错误断言。

### Step 3：最小实现修正

不得为通过重放测试引入全局状态、随机数、线程、真实时钟或新的公开 API。仅修正 `RuntimeScheduler` 中违背确定性的排序、计数或 disposed 语义；若需修改测试，只能是修正测试脚本使其符合已批准规格。

### Step 4：复跑重放与运行时全部测试

```bash
cargo test -p rgui-runtime --test schedule_replay
cargo test -p rgui-runtime
cargo clippy -p rgui-runtime --all-targets --all-features -- -D warnings
```

Expected: 重放与运行时全部测试通过；Clippy 退出码为 `0`。若实际测试数量与预期不同，以真实输出记录，不预填数字。

### Step 5：检查点

- [x] 独立实例执行相同脚本得到逐项一致的 tick、错误、ID、计数与帧请求。
- [x] 实例间没有共享状态；单调 ID 与序列在每个实例内从 1/0 独立开始。
- [x] 重放测试覆盖零截止任务、取消定时器、定时器推进、失效合并、回退和销毁失败路径。

## Task 6：在 `VerticalSliceSession` 中接入调度器与帧合并

**Files:**

- Modify: `apps/rgui-vertical-slice/src/lib.rs`
- Create: `apps/rgui-vertical-slice/tests/scheduling_session.rs`
- Preserve: `apps/rgui-vertical-slice/tests/interaction_session.rs`、`vertical_slice.rs`

**Interfaces:**

- `VerticalSliceSession` 增加私有 `scheduler: RuntimeScheduler<CounterCardEvent>`。
- 保留全部既有字段语义与公开方法签名；增加 `Public Interfaces` 中列出的 11 个调度入口。
- 仅在 `CounterCardState` 真正变化时调用 `runtime.sync` 并标记 `LAYOUT | PAINT`；同一批消息最多同步与失效一次。

### Step 1：先写失败的垂直切片集成测试

创建 `apps/rgui-vertical-slice/tests/scheduling_session.rs`：

```rust
use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::Point;
use rgui_lang::Tag;
use rgui_runtime::{InputEvent, Invalidation, LogicalTime, SchedulerError};
use rgui_vertical_slice::VerticalSliceSession;

const ACTIVATE: CounterCardEvent = CounterCardEvent {
    button: ButtonEvent::Activate,
};

fn button_center(session: &VerticalSliceSession) -> Point {
    let node = session
        .layout()
        .nodes()
        .iter()
        .find(|node| node.visible && node.tag == Tag::Button)
        .expect("vertical slice must contain a visible Button");
    Point::new(
        node.border_box.x + node.border_box.width / 2.0,
        node.border_box.y + node.border_box.height / 2.0,
    )
}

fn click(session: &mut VerticalSliceSession) {
    let center = button_center(session);
    assert!(session
        .handle_input(InputEvent::PointerPress { position: center })
        .is_empty());
    assert_eq!(
        session.handle_input(InputEvent::PointerRelease { position: center }),
        vec![ACTIVATE]
    );
}

fn assert_layout_and_paint_frame(session: &mut VerticalSliceSession) {
    let frame = session.take_frame().expect("state change must request a frame");
    let expected = Invalidation::LAYOUT.union(Invalidation::PAINT);
    assert!(frame.invalidation.contains(expected));
    assert_eq!(session.take_frame(), None);
}

#[test]
fn new_session_and_noop_inputs_never_create_frames() {
    let mut session = VerticalSliceSession::new();
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);

    assert!(session
        .handle_input(InputEvent::PointerMove {
            position: Point::new(1.0, 1.0),
        })
        .is_empty());
    assert!(session
        .handle_input(InputEvent::PointerPress {
            position: Point::new(400.0, 300.0),
        })
        .is_empty());
    assert!(session
        .handle_input(InputEvent::PointerRelease {
            position: Point::new(400.0, 300.0),
        })
        .is_empty());
    assert!(session.tick().unwrap().messages.is_empty());
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);
}

#[test]
fn repeated_state_changes_merge_into_one_pending_frame() {
    let mut session = VerticalSliceSession::new();
    click(&mut session);
    click(&mut session);
    assert_eq!(session.state().button.count, 2);
    assert!(session.has_pending_frame());
    let frame = session.take_frame().expect("changes must merge into one frame");
    assert_eq!(frame.id.value(), 1);
    assert_eq!(frame.requested_at, LogicalTime::ZERO);
    assert!(frame
        .invalidation
        .contains(Invalidation::LAYOUT.union(Invalidation::PAINT)));
    assert_eq!(session.take_frame(), None);

    click(&mut session);
    let next = session.take_frame().expect("new change creates a new frame");
    assert_eq!(next.id.value(), 2);
}
```

继续在同一文件中追加：

```rust
#[test]
fn timers_and_tasks_apply_in_order_sync_layout_and_merge_frame() {
    let mut session = VerticalSliceSession::new();
    session.schedule_timer(0, ACTIVATE).unwrap();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();

    let tick = session.tick().unwrap();
    assert_eq!(tick.now, LogicalTime::ZERO);
    assert_eq!(tick.messages.len(), 2);
    assert_eq!(session.state().button.count, 2);
    assert_layout_and_paint_frame(&mut session);

    let label = session
        .layout()
        .nodes()
        .iter()
        .find(|node| node.label.as_deref() == Some("Count: 2"));
    assert!(label.is_some(), "layout must reflect the updated counter");
    assert!(session.display_list().commands.iter().any(|command| matches!(
        command,
        rgui_graphics_core::DrawCommand::FillRect(fill)
            if fill.color == rgui_graphics_core::Color::rgb(22, 163, 74)
    )));
}

#[test]
fn cancelled_task_never_mutates_state_or_creates_a_frame() {
    let mut session = VerticalSliceSession::new();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();
    assert!(session.cancel_task(task));
    let tick = session.tick().unwrap();
    assert!(tick.messages.is_empty());
    assert_eq!(session.state().button.count, 0);
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);
}

#[test]
fn dispose_scheduler_stops_scheduled_writes_but_preserves_input_behavior() {
    let mut session = VerticalSliceSession::new();
    session.schedule_timer(1, ACTIVATE).unwrap();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();
    session.dispose_scheduler();

    assert_eq!(
        session.advance_to(LogicalTime::from_millis(1)),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(session.tick(), Err(SchedulerError::Disposed));
    assert_eq!(session.state().button.count, 0);
    assert_eq!(session.take_frame(), None);

    click(&mut session);
    assert_eq!(session.state().button.count, 1);
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);
}

#[test]
fn failed_time_advance_leaves_queued_work_and_state_intact() {
    let mut session = VerticalSliceSession::new();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();
    session.schedule_timer(10, ACTIVATE).unwrap();
    let tick = session.advance_to(LogicalTime::from_millis(5)).unwrap();
    assert_eq!(tick.messages.len(), 1);
    assert_eq!(session.state().button.count, 1);
    assert!(session.has_pending_frame());
    let error = session.advance_to(LogicalTime::from_millis(4)).unwrap_err();
    assert_eq!(
        error,
        SchedulerError::TimeWentBackwards {
            current: LogicalTime::from_millis(5),
            requested: LogicalTime::from_millis(4),
        }
    );
    assert_eq!(session.state().button.count, 1);
    assert_eq!(session.scheduler_now(), LogicalTime::from_millis(5));
    assert!(session.has_pending_frame());
    let later = session.advance_to(LogicalTime::from_millis(10)).unwrap();
    assert_eq!(later.messages.len(), 1);
    assert_eq!(session.state().button.count, 2);
}
```

该测试只通过公开 API 验证，不得为测试增加仅测试用构造器或方法；所有写入的导入必须被实际使用。

### Step 2：运行测试确认按预期失败

```bash
cargo test -p rgui-vertical-slice --test scheduling_session
```

Expected: 退出码非零，原因是 `VerticalSliceSession` 尚无调度入口和帧请求方法。既有 `interaction_session` 与 `vertical_slice` 此时仍应通过，不得先改实现跳过失败确认。

### Step 3：实现会话组合、状态同步与失效合并

更新 `apps/rgui-vertical-slice/src/lib.rs`：

```rust
use rgui_runtime::{
    FrameRequest, Invalidation, InputEvent, InteractionRuntime, LogicalTime, RuntimeScheduler,
    SchedulerError, SchedulerTick, TaskId, TimerId,
};

pub struct VerticalSliceSession {
    state: CounterCardState,
    runtime: InteractionRuntime<CounterCardEvent>,
    scheduler: RuntimeScheduler<CounterCardEvent>,
}
```

构造与既有查询保持原语义，新增私有同步辅助：

```rust
impl VerticalSliceSession {
    #[must_use]
    pub fn new() -> Self {
        let state = CounterCardState::default();
        let runtime =
            InteractionRuntime::new(counter_card_view(&state), &counter_card_styles(), VIEWPORT);
        Self {
            state,
            runtime,
            scheduler: RuntimeScheduler::new(),
        }
    }

    fn sync_after_state_change(&mut self) {
        let view = counter_card_view(&self.state);
        let styles = counter_card_styles();
        self.runtime.sync(view, &styles, VIEWPORT);
        if !self.scheduler.is_disposed() {
            let _ = self
                .scheduler
                .invalidate(Invalidation::LAYOUT.union(Invalidation::PAINT));
        }
    }

    fn apply_tick(
        &mut self,
        tick: SchedulerTick<CounterCardEvent>,
    ) -> SchedulerTick<CounterCardEvent> {
        let mut changed = false;
        for message in &tick.messages {
            let before = self.state;
            update(&mut self.state, message.payload);
            changed |= self.state != before;
        }
        if changed {
            self.sync_after_state_change();
        }
        tick
    }
```

保留既有 `new` 签名与 `handle_input` 签名；`handle_input` 在 `changed` 为真时调用一次 `sync_after_state_change`。更新后：

```rust
    pub fn handle_input(&mut self, event: InputEvent) -> Vec<CounterCardEvent> {
        let messages = self.runtime.dispatch(event);
        let mut changed = false;
        for message in &messages {
            let before = self.state;
            update(&mut self.state, *message);
            changed |= self.state != before;
        }
        if changed {
            self.sync_after_state_change();
        }
        messages
    }

    pub fn schedule_timer(
        &mut self,
        delay_millis: u64,
        payload: CounterCardEvent,
    ) -> Result<TimerId, SchedulerError> {
        self.scheduler.schedule_timer(delay_millis, payload)
    }

    pub fn cancel_timer(&mut self, timer: TimerId) -> bool {
        self.scheduler.cancel_timer(timer)
    }

    pub fn create_task(&mut self) -> Result<TaskId, SchedulerError> {
        self.scheduler.create_task()
    }

    pub fn complete_task(
        &mut self,
        task: TaskId,
        payload: CounterCardEvent,
    ) -> Result<(), SchedulerError> {
        self.scheduler.complete_task(task, payload)
    }

    pub fn cancel_task(&mut self, task: TaskId) -> bool {
        self.scheduler.cancel_task(task)
    }

    pub fn advance_to(
        &mut self,
        target: LogicalTime,
    ) -> Result<SchedulerTick<CounterCardEvent>, SchedulerError> {
        let tick = self.scheduler.advance_to(target)?;
        Ok(self.apply_tick(tick))
    }

    pub fn tick(&mut self) -> Result<SchedulerTick<CounterCardEvent>, SchedulerError> {
        let tick = self.scheduler.tick()?;
        Ok(self.apply_tick(tick))
    }

    #[must_use]
    pub fn take_frame(&mut self) -> Option<FrameRequest> {
        self.scheduler.take_frame()
    }

    pub fn dispose_scheduler(&mut self) {
        self.scheduler.dispose();
    }

    #[must_use]
    pub fn scheduler_now(&self) -> LogicalTime {
        self.scheduler.now()
    }

    #[must_use]
    pub fn has_pending_frame(&self) -> bool {
        self.scheduler.has_pending_frame()
    }
}
```

`apply_tick` 接收原始 `SchedulerTick` 并在返回前只同步一次；不要通过二次遍历或 clone 丢失原始顺序。`handle_input` 在调度器销毁后仍保持既有输入、状态和布局行为，但 `sync_after_state_change` 不再调用失效。

确保实现与测试中的所有导入均被实际使用，并以 Clippy `-D warnings` 复核，不得保留未使用导入。

### Step 4：复跑垂直切片测试与既有回归

```bash
cargo test -p rgui-vertical-slice --test scheduling_session
cargo test -p rgui-vertical-slice
cargo run -p rgui-vertical-slice -- --backend both
```

Expected: 新增调度会话测试全部通过；既有 `interaction_session`、`vertical_slice` 与 CPU/GPU 垂直切片命令退出码均为 `0`；GPU 若环境返回 `GpuUnavailable`，命令按既有约定保留 CPU 产物并退出 `0`，记录真实输出而不假定 GPU 可用。

### Step 5：检查点

- [x] `VerticalSliceSession` 保留既有字段语义与全部既有公开方法签名。
- [x] 状态未变化、空 tick、未命中输入均不创建帧。
- [x] 同批调度消息按稳定顺序应用，最多同步一次并生成一个 `LAYOUT | PAINT` 帧。
- [x] 取消/销毁后的 payload 不写回状态；销毁后输入行为保持，不再创建调度帧。
- [x] 既有显示列表与 CPU/GPU 渲染行为不回归。

## Task 7：补充调度文档、架构与蓝图，执行 Rust 与安全审查

**Files:**

- Create: `docs/runtime-scheduling.md`
- Modify: `docs/interaction-runtime.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Create: `docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-review.md`

**Interfaces:**

- 文档只描述已验证实现，不把本轮无窗口调度基础写成完整 GUI 运行时。
- 蓝图只更新第 6.1 与第 6.8 节的相关成熟度、当前差距与证据，不扩写尚未实现的能力。

### Step 1：新增 `docs/runtime-scheduling.md`

创建完整文档，至少包含以下章节：

1. **定位与边界**：说明 `RuntimeScheduler<M>` 与 `InteractionRuntime<M>` 并列组合，`rgui-runtime` 依赖仍恰好为 `rgui-lang` 与 `rgui-graphics-core`；不包含真实时钟、线程、平台事件循环、执行器、绘制与增量布局。
2. **公开数据模型与 API**：列出 `LogicalTime`、`Invalidation`、`TimerId`、`TaskId`、`FrameId`、`FrameRequest`、`ScheduleSource`、`ScheduledMessage<M>`、`SchedulerTick<M>`、`SchedulerError` 与 `RuntimeScheduler<M>` 的全部公开签名与派生。
3. **逻辑时间与推进**：说明非负毫秒、`ZERO`、`checked_add_millis`、允许 `target == now`、拒绝回退、`tick` 等价 `advance_to(now)`，并说明时间推进不创建帧。
4. **定时器与任务**：说明 ID 从 1 递增不复用、截止时间计算、零延迟显式推进、任务活跃/待输出/关闭语义、重复/迟到完成返回 `UnknownTask`、取消活跃或待输出任务、`(due_at, sequence)` 统一排序。
5. **失效与帧请求**：说明 `LAYOUT`、`STYLE`、`PAINT`、`SEMANTICS`、`EMPTY`、`union`、`contains`、`is_empty`、空失效不建帧、非空合并复用 `FrameId` 与首次 `requested_at`、`take_frame` 消费与新帧编号。
6. **错误、销毁与诊断**：列出四种 `SchedulerError`、各入口的 disposed 返回、`dispose` 幂等清空但保留 `now`、只读查询及 disposed 错误优先级。
7. **垂直切片接入**：列出新增方法，说明 `handle_input` 兼容性、状态变化后 `sync` 与单次 `LAYOUT | PAINT`、批量调度消息、取消与销毁后的行为。
8. **确定性重放**：说明无全局可变状态、无随机数、无真实时钟、无后台线程与重放脚本位置，给出创建两个独立调度器并比较 tick 的 Rust 示例。
9. **当前非目标**：逐项列出平台窗口与事件循环、IME/剪贴板/拖放、真实时钟与线程池、I/O、`Future`/`Waker`、超时中断、panic 捕获、动画、增量布局、树级失效传播、绘制呈现、无障碍、国际化、错误边界与完整 GUI 运行时。

### Step 2：同步更新既有文档

更新 `docs/interaction-runtime.md`：

- 在定位、透明边界与第 10 节中，把“定时器、取消、失效传播、帧合并”原先概括为未实现的表述改为：交互运行时本身不实现这些能力，当前由同 crate 并列的 `RuntimeScheduler<M>` 提供无窗口调度与帧合并基础，平台事件循环与真实异步执行器仍未实现，并链接 `docs/runtime-scheduling.md`。
- 不改写既有输入、点击、焦点、重放和垂直切片历史验证结果。

更新 `docs/architecture.md`：

```text
InteractionRuntime<M>：ViewNode + StyleSheet + RenderTarget -> LayoutTree -> InputEvent -> Vec<M>
RuntimeScheduler<M>：LogicalTime + TimerId/TaskId + Invalidation -> SchedulerTick<M> / FrameRequest
VerticalSliceSession：组合上述两者 -> CounterCardState -> ViewNode -> sync -> DisplayList
```

- 在运行时层职责中明确 `rgui-runtime` 现在包含并列的交互子集与调度/失效子集，两者均由调用方显式驱动、无全局可变状态、无后台线程与平台依赖。
- 明确应用层 reducer 仍属于 `rgui-vertical-slice`，调度器不执行回调或修改组件状态。

更新 `docs/framework-blueprint.md`：

- 第 6.1 节能力成熟度中，仅将与已实现事实对应的“逻辑时间推进、可取消定时器、延迟任务句柄、显式销毁、失效分类与帧请求合并、稳定排序、独立重放”标为已覆盖；不得把“完整运行时/事件循环/增量布局/动画/无障碍”标为完成。
- 第 6.8 节状态、事件与调度运行时中，写入本轮已落地的确定性调度数据流与 `VerticalSliceSession` 集成，并继续列出未实现项：平台窗口与系统事件循环、真实时间源与线程/异步执行器、超时与 panic 边界、动画时间轴、节点级失效传播与增量布局、呈现与合成、生命周期自动绑定、错误边界、无障碍与国际化。
- 版本记录写明本轮变更、规格路径与验证证据以 `docs/verification.md` 实际记录为准，不预先填写未运行的数字或“已归档”状态。

`docs/verification.md` 在全部验证实际完成后追加“13. 无窗口调度与失效传播基础迭代验证”，记录真实命令、退出码、测试结果、CPU/GPU 文件哈希、依赖审计结果与仍未实现范围；验证前不得填写完成结论。

### Step 3：加载 ECC 技能并执行 Rust/安全审查

在首次修改 Rust 源码前加载 `ecc:rust-patterns` 与 `ecc:rust-testing`；实现完成后加载 `ecc:code-reviewer` 或 Rust 专项审查与 `ecc:security-reviewer` 对以下范围进行只读审查：

- `rgui-runtime/src/lib.rs`、`rgui-runtime/src/schedule.rs`、`rgui-runtime/tests/`
- `apps/rgui-vertical-slice/src/lib.rs`、`apps/rgui-vertical-slice/tests/scheduling_session.rs`
- workspace 依赖与 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`

审查必须检查：公开 API 与规格逐项一致；错误路径原子性；disposed 优先级；序列/ID 单调性；取消与重复完成；帧合并与消费；整数边界；未使用导入；无 panic 路径（测试除外）；无 `unsafe`；无外部依赖、平台依赖、线程或全局可变状态；未改变既有输入/渲染契约。

创建 `docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-review.md`，用简体中文列出审查范围、发现、修复、复验命令与最终 `open findings = 0` 结论。未修复前不得记录 `review` 证据或声称审查通过。

### Step 4：检查点

- [x] `docs/runtime-scheduling.md` 完整覆盖已实现契约与明确非目标。
- [x] 架构与蓝图只描述已验证事实，不夸大成熟度。
- [x] 既有交互文档不再与调度实现相互矛盾。
- [x] ECC Rust 与安全审查完成，全部发现关闭且报告已记录。

## Task 8：执行全量验证、记录证据、交付审批与归档

**Files:**

- Modify: `docs/verification.md`（仅写入实际输出）
- Modify: `openspec/changes/headless-scheduling-invalidation-foundation/tasks.md`（仅勾选已验证项）
- Modify: 本计划（仅勾选已完成步骤并将执行状态改为待交付确认）
- Create: `docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-consistency.md`

### Step 1：运行完整质量门禁

实现与文档完成后依次执行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
openspec validate headless-scheduling-invalidation-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

记录每条命令的真实退出码与输出摘要；若任一命令失败，修复根因并重跑，未通过前不得写入“全部通过”。CPU/GPU 产物需计算并记录尺寸、文件大小、SHA-256 与一致性结论；GPU 不可用时记录实际 `GpuUnavailable` 输出与既有降级约定。

### Step 2：将真实结果写入验证文档与任务状态

1. 在 `docs/verification.md` 追加第 13 节，写入实际执行的命令、退出码、测试统计、依赖审计、CPU/GPU 产物哈希与已知环境提示。
2. 逐项核对 `openspec/changes/headless-scheduling-invalidation-foundation/tasks.md`，仅在对应代码与验证证据均存在后勾选。
3. 更新本计划的复选框，保持执行状态为“实现、审查与验证已完成，等待交付确认”，不写“已归档”。
4. 不修改已批准的 OpenSpec 规格内容来迁就实现；若发现偏差，先修复实现或按流程更新并重新审批规格。

### Step 3：记录真实 evidence 并执行交付前一致性审计

通过 Delivery Conductor 脚本记录审查与命令证据，示例字段如下，命令内容与结果必须替换为实际执行值：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py \
  --state .codex/delivery-state.json --base-dir . --kind review \
  --data '{"reviewer":"ECC Rust + security review","findings_resolved":true,"security_checked":true,"report":"docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-review.md","open_findings":0}'

python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py \
  --state .codex/delivery-state.json --base-dir . --kind command \
  --data '{"command":"cargo test --workspace --all-features","result":"passed","exit_code":0}'
```

对 `cargo fmt`、`cargo clippy`、全量测试、workspace checks、CPU/GPU 垂直切片、OpenSpec 校验和 `git diff --check` 分别记录真实命令证据，不得漏记或以未运行命令充数。

创建一致性审计报告，逐项核对规格要求、代码实现、测试覆盖、文档表述、验证数字、依赖拓扑、未实现边界和 OpenSpec 任务是否一致。修复任何不一致后重跑受影响门禁，并记录：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py \
  --state .codex/delivery-state.json --base-dir . --kind consistency_audit \
  --data '{"report":"docs/superpowers/reviews/2026-12-29-headless-scheduling-invalidation-consistency.md","findings_resolved":true,"open_findings":0,"checks":[]}'
```

`checks` 必须填入真实的路径、匹配模式、期望结果与说明，不能保留空数组或虚构条目。

### Step 4：推进门禁并创建交付审批请求

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py \
  --state .codex/delivery-state.json --base-dir . --advance
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py \
  --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py \
  --gate delivery_approved --state .codex/delivery-state.json --base-dir . --request
```

向用户展示完整交付摘要、变更文件、实际验证命令与结果、审查和一致性结论、剩余风险以及脚本返回的精确 `批准 <token>` 行，然后停止等待用户下一轮发送精确批准文本。不得自行批准、提交、推送、发布或归档。

### Step 5：交付批准后的归档与收尾

仅在用户发送精确交付批准文本、可信 Hook 已记录 `delivery_approved` 且门禁确认通过后：

1. 按 OpenSpec 流程同步并归档 `headless-scheduling-invalidation-foundation`，保留已批准规格与归档记录。
2. 更新 OpenSpec 归档后的任务状态与本计划执行状态为完成/已归档。
3. 记录归档证据并复核归档后的证据一致性：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py \
  --state .codex/delivery-state.json --base-dir . --kind archive \
  --data '{"tasks_updated":true,"openspec_archived":true}'
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/verify_evidence.py \
  --state .codex/delivery-state.json
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/host_trust.py
```

4. 仅在用户另行明确要求时执行 `git commit`、`git push`、创建分支或发布。

### Step 6：检查点

- [x] 格式、Clippy、全量测试、workspace checks、CPU/GPU 垂直切片、OpenSpec 校验与 diff 检查全部有真实结果。
- [x] 审查报告与安全审查完成，全部发现关闭。
- [x] 验证文档、蓝图、架构、交互文档与调度文档准确反映实现与限制。
- [x] OpenSpec 任务与计划复选框只在证据通过后更新。
- [x] 交付前一致性审计零发现，交付审批请求已创建并原样展示 token。
- [x] 未在 `delivery_approved` 前归档、提交、推送或发布。

## Self-Review

**1. 规格覆盖检查**

- 公开数据模型、导出与跨实例确定性：Task 1、Task 5。
- `LogicalTime` 非负毫秒、可排序、`ZERO`、`from_millis`、`as_millis`、`checked_add_millis`：Task 1。
- 单调推进、允许同值推进、回退无副作用、定时器溢出无副作用：Task 2。
- 定时器 ID、截止时间、零延迟、稳定排序、取消、交付一次：Task 2。
- 任务创建、完成、取消、重复/迟到完成拒绝、待输出计数：Task 3。
- 定时器与任务统一 `(due_at, sequence)` 排序：Task 2、Task 3。
- `dispose` 幂等、清空、保留 `now`、所有 disposed 返回与优先级：Task 3、Task 4。
- 失效四分类、空值、`union`、`contains`、`is_empty`：Task 1、Task 4。
- 帧合并、首次时间与 ID 保留、空失效不变帧、`take_frame` 消费、新帧编号、时间推进不建帧：Task 4。
- 只读诊断查询不改变状态：Task 2、Task 3、Task 4。
- `VerticalSliceSession` 兼容接口、新增 11 个入口、状态变化同步与单帧合并、批处理、取消/销毁不写回：Task 6。
- 依赖拓扑、无新增外部依赖、无 `unsafe`、无平台/执行器/解析器：Task 7、Task 8。
- 新文档、架构、蓝图 6.1/6.8、验证记录与真实证据：Task 7、Task 8。
- ECC Rust/安全审查、全量门禁、交付审批与归档：Task 7、Task 8。

**2. 占位符检查**

计划中的测试与实现步骤均指向具体文件、公开签名、确定性算法和真实命令。测试代码中的任何临时错误断言都必须按 TDD 失败确认后恢复，不存在以占位 API 或未定义辅助函数交付的实现步骤。验证记录只允许在命令实际运行后写入数字，不预填虚假通过结果。

**3. 类型一致性检查**

- `RuntimeScheduler<M>::new`、`now`、`is_disposed`、`pending_timer_count`、`pending_task_count`、`has_pending_frame`、`schedule_timer`、`cancel_timer`、`create_task`、`complete_task`、`cancel_task`、`advance_to`、`tick`、`invalidate`、`take_frame`、`dispose` 在公开接口、实现步骤和测试中名称与签名一致。
- `VerticalSliceSession` 新增方法直接委托同名调度器操作；`advance_to`/`tick` 在成功返回前应用消息并返回原始 `SchedulerTick`，错误路径不修改会话状态。
- 公开标识字段保持私有并提供 `#[must_use]` 的 `value(self) -> u64`；测试通过调度器分配真实标识，不依赖测试构造器。
- `FrameRequest`、`ScheduledMessage<M>`、`SchedulerTick<M>` 与 `SchedulerError` 的公开字段和模式匹配在规格、实现和测试中保持一致。

**4. 约束与风险复核**

- 计划不把调度器描述为完整 GUI 运行时、异步执行器、动画引擎或平台事件循环。
- 计划保证不改变 `InteractionRuntime<M>`、既有 `VerticalSlice`、布局算法、显示列表和 CPU/GPU 渲染契约。
- 计划明确 disposed 检查先于时间回退与溢出检查，保证错误优先级和原子性。
- 计划保留回滚边界：新增模块与 `VerticalSliceSession` 增量方法可独立审查，不修改组件公共 API 或依赖方向。
- 计划在计划审批前不写实现代码、不运行实现验证，也不提前归档或提交。
