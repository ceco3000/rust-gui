# headless-scheduling-invalidation Specification

## Purpose
定义 rgui 无窗口确定性调度与失效传播基础的公共契约：在既有 `rgui-runtime` 中提供逻辑时间、可取消定时器、延迟任务句柄、显式销毁、失效分类与帧请求合并，并以稳定总序输出到期消息；通过 `rgui-vertical-slice` 验证调度结果可驱动组件状态与布局同步，同时保持既有交互与渲染契约不变。本轮只建立调度与失效基础，不代表完整 GUI 运行时、平台事件循环、异步执行器或增量布局实现。

## ADDED Requirements

### Requirement: 调度内核提供显式所有权与公开数据模型

系统 SHALL 在 `rgui-runtime` 中提供公开调度与失效类型及 `RuntimeScheduler<M>`。`FrameRequest` SHALL 公开 `id`、`requested_at` 与 `invalidation`；`ScheduledMessage<M>` 公开 `source`、`due_at` 与 `payload`；`SchedulerTick<M>` 公开 `now` 与 `messages`；标识类型提供只读 `value()`。调度器显式持有全部时间、队列、任务、定时器和帧状态，不依赖全局可变状态。

#### Scenario: 公共导出覆盖调度与失效数据模型
- **WHEN** 读取 `rgui-runtime` 的公共导出并构造调度器、定时器、任务、调度消息、帧请求与推进结果
- **THEN** 可访问 `LogicalTime`、`Invalidation`、`TimerId`、`TaskId`、`FrameId`、`FrameRequest`、`ScheduleSource`、`ScheduledMessage<M>`、`SchedulerTick<M>`、`SchedulerError` 与 `RuntimeScheduler<M>`，并可直接比较公开数据模型

#### Scenario: 相同操作序列产生确定结果
- **WHEN** 对两个独立 `RuntimeScheduler<M>` 实例执行完全相同的逻辑时间推进、定时器、任务和失效操作序列
- **THEN** 每一步返回的消息、来源、逻辑时间、标识、查询计数与帧请求逐项相等，且实例间没有共享可变状态

### Requirement: 逻辑时间单调推进并显式处理边界

系统 SHALL 以从会话纪元开始的非负整数毫秒 `LogicalTime` 表示逻辑时间，提供 `ZERO`、`from_millis`、`as_millis` 与 `checked_add_millis`。新建调度器时间为 `ZERO`；`advance_to(target) -> Result<SchedulerTick<M>, SchedulerError>` 允许目标等于当前时间但拒绝回退，拒绝时不改变任何状态；定时器截止时间溢出返回 `TimeOverflow` 且不分配标识。

#### Scenario: 时间只能前进或保持不变
- **WHEN** 调度器当前时间为 10ms，调用方分别以 12ms、12ms 和 9ms 调用 `advance_to`
- **THEN** 前两次调用成功并把当前时间保持为 12ms，第三次返回 `TimeWentBackwards { current, requested }` 且 `current.as_millis() == 12`、`requested.as_millis() == 9`，当前时间、到期项和帧请求均保持第三次调用前状态

#### Scenario: 定时器截止时间溢出无副作用
- **WHEN** 调度器当前时间为 `u64::MAX - 5`，调用方以 10ms 延迟创建定时器
- **THEN** 返回 `TimeOverflow`，不分配 `TimerId`，待处理定时器计数保持不变，当前时间不变

### Requirement: 可取消定时器使用稳定标识与截止时间顺序

系统 SHALL 提供 `schedule_timer(delay_millis, payload) -> Result<TimerId, SchedulerError>`，以当前时间加延迟计算截止时间并分配从 1 起始、永不复用的 `TimerId`；溢出返回 `TimeOverflow` 且不分配标识。`cancel_timer(timer) -> bool` 仅移除仍待处理的定时器并返回 `true`；未知、已到期或已销毁时返回 `false`。零延迟定时器在下一次 `advance_to(now)` 或 `tick()` 输出一次，到期定时器按 `(due_at, 创建顺序)` 排序。

#### Scenario: 相同截止时间按创建顺序输出
- **WHEN** 在当前时间 0ms 依次创建 10ms 延迟、5ms 延迟和 5ms 延迟的三个定时器，再推进到 10ms
- **THEN** 输出消息依次为两个 5ms 定时器（按创建顺序）和 10ms 定时器，每个来源均为对应的 `ScheduleSource::Timer(TimerId)`，截止时间分别为 5ms、5ms、10ms，且不会重复输出

#### Scenario: 零延迟定时器需要显式推进
- **WHEN** 在当前时间 0ms 创建 0ms 延迟定时器，随后调用 `advance_to(0)` 或 `tick()`
- **THEN** 创建本身不产生消息，下一次时间推进输出一次该定时器消息；继续调用 `tick()` 不再输出

#### Scenario: 取消未到期定时器后不输出
- **WHEN** 创建 10ms 延迟定时器，在推进到 10ms 前调用 `cancel_timer`，随后推进到 10ms
- **THEN** 取消返回 `true`，推进结果不包含该定时器，再次取消返回 `false`

### Requirement: 延迟任务支持创建、完成与取消

系统 SHALL 提供 `create_task() -> Result<TaskId, SchedulerError>`、`complete_task(task, payload) -> Result<(), SchedulerError>` 与 `cancel_task(task) -> bool`。`TaskId` 从 1 起始且永不复用；任务创建后活跃，`complete_task` 仅接受活跃任务并将其转为待输出，`cancel_task` 可移除活跃或待输出任务并关闭身份。`pending_task_count` 统计尚未取消或交付的活跃与待输出任务。

#### Scenario: 任务完成后按当前时间输出一次
- **WHEN** 在当前时间 4ms 创建任务并调用 `complete_task(task, payload)`，随后调用 `tick()`
- **THEN** `tick` 返回来源为 `ScheduleSource::Task(task)`、到期时间为 4ms 的一条消息；再次 `tick` 不返回该消息，再次完成同一任务返回 `UnknownTask(task)`

#### Scenario: 取消已排队任务阻止状态写入
- **WHEN** 在创建任务并 `complete_task` 后、在 `advance_to`/`tick` 前调用 `cancel_task`，随后推进时间
- **THEN** `cancel_task` 返回 `true`，推进结果不包含该任务消息，后续对该任务调用 `complete_task` 返回 `UnknownTask`，组件状态不被该 payload 改变

### Requirement: 定时器与任务消息共用稳定交付总序

调度器 SHALL 在定时器创建与任务完成时分配单调递增内部序列号，并让全部到期定时器与任务消息按 `(due_at, sequence)` 升序交付。相同截止时间的输出顺序 SHALL 只由操作顺序决定，不依赖容器迭代、线程或随机性。

#### Scenario: 同时间点的任务与定时器按统一序列排序
- **WHEN** 在时间 0ms 先创建 0ms 延迟定时器，再完成任务，然后推进到 0ms；另一次运行先完成任务再创建 0ms 定时器并推进
- **THEN** 两次运行分别按各自完成/创建顺序输出消息，混合来源使用同一稳定序列，不出现由容器或线程调度导致的不确定顺序

### Requirement: 销毁调度器清理全部待执行工作并拒绝后续写入

系统 SHALL 提供返回 `()` 且幂等的 `dispose()`：清空待处理定时器、活跃任务、到期队列和帧请求，标记为已销毁，并保留当前逻辑时间。销毁后 `schedule_timer`、`create_task`、`complete_task`、`invalidate`、`advance_to`、`tick` 返回 `Disposed`；`cancel_timer`、`cancel_task` 返回 `false`，`take_frame` 返回 `None`。销毁检查优先于参数与时间校验。

#### Scenario: 销毁后取消任务与定时器不再产生输出
- **WHEN** 创建待处理定时器和已完成待输出任务，调用 `dispose()`，随后再调用 `dispose()`、`advance_to`、`tick` 与 `take_frame`
- **THEN** 两次销毁都成功且幂等，推进调用返回 `Disposed`，取帧返回 `None`，查询计数为零、`is_disposed` 为 `true` 且当前时间保持销毁时的值，任何原始 payload 都不会被交付

#### Scenario: 销毁拒绝新的调度请求
- **WHEN** 调度器销毁后调用 `schedule_timer(0, payload)`、`create_task()`、`complete_task(...)` 与 `invalidate(Invalidation::PAINT)`
- **THEN** 全部返回 `SchedulerError::Disposed`，`cancel_timer`/`cancel_task` 返回 `false`，调度器状态保持不变，销毁状态错误优先于参数错误

### Requirement: 失效分类可组合且空失效不建帧

系统 SHALL 提供不可变位掩码 `Invalidation`，至少包含 `LAYOUT`、`STYLE`、`PAINT`、`SEMANTICS` 与 `EMPTY`，支持 `union`、按位包含 `contains` 与 `is_empty`。`invalidate(EMPTY)` SHALL 返回 `Ok(None)` 且不创建或修改待处理帧；`take_frame() -> Option<FrameRequest>` 返回并消费待处理帧；已销毁时 `invalidate` 返回 `Disposed`、`take_frame` 返回 `None`。

#### Scenario: 空失效不创建也不修改待处理帧
- **WHEN** 对空的新调度器调用 `invalidate(Invalidation::EMPTY)`，随后失效 `STYLE`，再调用一次 `invalidate(Invalidation::EMPTY)`
- **THEN** 两次空失效均返回 `Ok(None)`；第一次后 `has_pending_frame` 为 `false`，第二次后待处理帧仍为 `FrameId` 1、`requested_at` 0ms 与 `STYLE` 掩码

### Requirement: 非空失效合并到待处理帧并支持取帧后重新编号

`invalidate(non_empty) -> Result<Option<FrameRequest>, SchedulerError>` SHALL 在无待处理帧时分配递增 `FrameId` 并记录首次 `requested_at = now` 与掩码；已有待处理帧时复用同一 `FrameId` 和 `requested_at` 并合并掩码；非空失效返回当前帧快照 `Ok(Some(frame))`。`take_frame()` 消费后再次调用返回 `None`，后续非空失效创建新帧标识。

#### Scenario: 多次失效合并为一个帧请求
- **WHEN** 在时间 0ms 失效 `LAYOUT`，推进到 3ms 后失效 `PAINT`，再在时间 5ms 失效 `SEMANTICS`，最后调用 `take_frame`
- **THEN** 只返回一个 `FrameRequest`，`id` 为 1、`requested_at` 为 0ms，掩码同时包含 `LAYOUT`、`PAINT` 与 `SEMANTICS`；再次 `take_frame` 返回 `None`

#### Scenario: 消费后再次失效生成新帧
- **WHEN** 在时间 0ms 失效 `STYLE` 并取帧，推进到 2ms 后失效 `PAINT` 并取帧
- **THEN** 两次非空失效得到 `FrameId` 1 与 2，`requested_at` 分别为 0ms 与 2ms，掩码分别为 `STYLE` 与 `PAINT`

### Requirement: 时间推进输出全部且仅输出到期项

系统 SHALL 让 `advance_to(target) -> Result<SchedulerTick<M>, SchedulerError>` 成功时将当前时间更新为 `target`，返回包含全部 `due_at <= target` 且未取消消息的 `SchedulerTick<M>`，按 `(due_at, sequence)` 排序；无到期项也推进并返回空消息。每个到期项仅交付一次，推进不执行回调或重入。`tick() -> Result<SchedulerTick<M>, SchedulerError>` 等价于推进到当前时间。

#### Scenario: 一次推进交付多个到期项且不改变帧状态
- **WHEN** 先在时间 0ms 失效 `PAINT` 形成待处理帧，再创建 1ms 和 2ms 定时器并推进到 2ms
- **THEN** `SchedulerTick.now` 为 2ms，消息按 1ms、2ms 顺序全部输出，原有待处理帧的标识、请求时间与掩码保持不变且不会因时间推进自动生成新帧

#### Scenario: 空 tick 保持状态稳定
- **WHEN** 在没有到期项、没有新任务完成时反复调用 `tick`
- **THEN** 每次返回空 `messages` 与不变的时间，所有待处理计数与帧请求不变

### Requirement: 调度诊断查询只读且与状态一致

系统 SHALL 提供只读查询 `now() -> LogicalTime`、`is_disposed() -> bool`、`pending_timer_count() -> usize`、`pending_task_count() -> usize` 与 `has_pending_frame() -> bool`。查询 SHALL 不改变任何状态；`pending_timer_count` 统计未取消或未交付定时器，`pending_task_count` 统计未取消或未交付的活跃及待输出任务。

#### Scenario: 创建、取消与交付后的计数一致
- **WHEN** 初始查询后创建两个定时器、取消一个、创建一个任务、完成该任务，随后推进到所有到期时间
- **THEN** 初始查询返回 `pending_timer_count == 0` 与 `pending_task_count == 0`；取消后定时器计数为 1；任务完成待输出时任务计数仍为 1；交付后定时器与任务计数均回到 0，`is_disposed` 仍为 `false`

### Requirement: 垂直切片会话保留既有接口并接入调度入口

`rgui-vertical-slice` 的 `VerticalSliceSession` SHALL 保留既有 `new`、`state`、`display_list`、`layout`、`focused_node` 与 `handle_input` 公开行为，并增加 `schedule_timer`、`cancel_timer`、`create_task`、`complete_task`、`cancel_task`、`advance_to`、`tick`、`take_frame`、`dispose_scheduler`、`scheduler_now` 与 `has_pending_frame` 入口。新会话初始无待处理帧。

#### Scenario: 状态未变化不创建帧请求
- **WHEN** 新会话在无待处理帧时派发 `PointerMove`、派发未命中输入或调用空 `tick`
- **THEN** 状态、布局与焦点保持原值，`take_frame` 返回 `None`，`has_pending_frame` 为 `false`

#### Scenario: 调度器销毁后不再写入会话状态
- **WHEN** 会话创建定时器并完成一个排队任务后调用 `dispose_scheduler`，随后推进时间
- **THEN** 推进返回 `Disposed`，计数器状态保持不变，`take_frame` 返回 `None`，且已排队消息不会在销毁后被应用

### Requirement: 垂直切片将连续状态变化合并为帧请求

输入或调度消息使 `CounterCardState` 变化时，`VerticalSliceSession` SHALL 同步运行时布局并标记 `Invalidation::LAYOUT` 与 `Invalidation::PAINT`；同一批消息只同步并失效一次，取帧前多个批次合并为同一待处理帧。`advance_to` 与 `tick` 按 `SchedulerTick` 顺序应用全部 payload 后最多同步并失效一次；取消或销毁后的消息不得写回状态。

#### Scenario: 多次交互合并为一个帧请求
- **WHEN** 在同一会话中连续处理两次导致计数递增的输入，然后调用 `take_frame`
- **THEN** 返回一个包含 `LAYOUT` 与 `PAINT` 的帧请求，`take_frame` 之后再次调用返回 `None`，会话状态等于两次递增后的结果

#### Scenario: 定时器与任务消息驱动状态并保持渲染契约
- **WHEN** 在会话中创建定时器与任务，推进到二者共同到期时间并取帧
- **THEN** 所有 payload 按稳定顺序通过既有 `update` 更新计数，布局重新同步，只产生一个 `LAYOUT | PAINT` 帧请求；`display_list()` 反映更新后的状态，原有 `VerticalSlice` 接口与 CPU/GPU 垂直切片输出不回归

### Requirement: 安全治理、兼容性与文档证据

本轮改造 SHALL 保持既有布局算法、命中语义、组件 DAG、宏语法、CPU/GPU 输出与运行期依赖拓扑不变；调度器及会话接入不得引入 `unsafe`、动态引擎、JIT、tracing GC、运行期 HTML/CSS/JS 解析器、真实时钟、线程或平台包。`rgui-runtime` 不得新增外部依赖；系统 SHALL 提供 `docs/runtime-scheduling.md` 并更新架构、蓝图与验证记录中的实际能力、限制和证据。

#### Scenario: 自动化依赖与安全门禁通过
- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与 Rust 静态检查
- **THEN** `rgui-runtime` 正常依赖仍为 `rgui-lang` 与 `rgui-graphics-core` 且不包含 CPU/GPU 后端、组件、平台包、第三方执行器或动态引擎；依赖拓扑保持向下无环，组件不依赖运行时或具体后端，源码无 `unsafe`，格式、Clippy 与测试门禁通过

#### Scenario: 文档准确说明本轮边界与验证证据
- **WHEN** 开发者只阅读调度文档、架构说明、蓝图与验证记录
- **THEN** 能确认逻辑时间推进、定时器/任务取消与排序、失效合并、取帧、销毁和垂直切片接入的实际语义以及明确非目标；蓝图第 6.1/6.8 节与验证文档中的成熟度、差距、命令和结果与实际执行一致，不包含未经验证的完成声明
