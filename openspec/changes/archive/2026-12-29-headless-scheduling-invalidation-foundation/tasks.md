# Tasks

## 1. 调度数据模型与确定性基础

- [x] 1.1 在 `rgui-runtime` 新增并导出 `LogicalTime`、`Invalidation`、`TimerId`、`TaskId`、`FrameId`、`FrameRequest`、`ScheduleSource`、`ScheduledMessage<M>`、`SchedulerTick<M>` 与 `SchedulerError`，保持 workspace 字面量 lint、`#[must_use]` 与简体中文文档约定
- [x] 1.2 实现 `LogicalTime` 的毫秒表示、`ZERO`、`from_millis`、`as_millis` 与 `checked_add_millis`，覆盖零值、正常推进与 `u64::MAX` 溢出边界单元测试
- [x] 1.3 实现 `Invalidation` 的空值、`LAYOUT`、`STYLE`、`PAINT`、`SEMANTICS` 位域及 `union`/`contains`/`is_empty`，验证组合与空掩码语义
- [x] 1.4 为调度器标识、错误与消息/ticks 数据模型补充等值、复制或克隆契约测试，并确认不引入外部依赖或后向依赖

## 2. 逻辑时间、定时器与完成任务队列

- [x] 2.1 实现 `RuntimeScheduler<M>` 的显式状态，内部使用确定性的 `(due_at, sequence)` 排序队列，提供 `new`/`now` 与当前时间查询
- [x] 2.2 实现 `schedule_timer` 与 `cancel_timer`：计算截止时间、检测溢出、分配递增 `TimerId`、支持零延迟和取消，覆盖同截止时间稳定排序与取消后不输出测试
- [x] 2.3 实现 `create_task`、`complete_task`、`cancel_task`：维护活跃/排队状态，拒绝重复或迟到完成，允许取消已排队结果，验证任务与定时器统一排序
- [x] 2.4 实现 `advance_to`、`tick` 与 `SchedulerTick`：拒绝时间回退、仅交付到期项、每个到期项只交付一次、支持同一时间点新工作、保持无回调无重入
- [x] 2.5 实现 `dispose` 与只读诊断查询：幂等清理全部待处理工作并 fail-closed 拒绝后续变更；覆盖回退、溢出、销毁、计数和空 tick 边界测试

## 3. 失效分类与帧请求合并

- [x] 3.1 实现 `invalidate(invalidation)`：空失效不建帧，非空失效创建 `FrameRequest` 并记录 `FrameId`/`requested_at`/掩码
- [x] 3.2 实现待处理帧的掩码合并与 `take_frame` 消费语义：复用帧标识和首次请求时间，取走后再次取帧为 `None`，后续失效生成新帧
- [x] 3.3 验证时间推进不会隐式产生帧请求、销毁清除待处理帧、连续失效合并结果与请求时间保持确定

## 4. 垂直切片接入与行为验证

- [x] 4.1 在 `VerticalSliceSession` 中以私有 `RuntimeScheduler<CounterCardEvent>` 增加定时器、任务、时间推进、取帧与调度器销毁入口，不改变既有字段、构造、查询和 `handle_input` 签名
- [x] 4.2 在既有输入处理与状态变化路径中标记 `LAYOUT | PAINT`，保证同批多个消息只同步/失效一次，并保持原有 `VerticalSlice`、显示列表与 CPU/GPU 渲染输出
- [x] 4.3 实现 `advance_to`：按 `SchedulerTick` 顺序应用 payload，状态变化后同步布局并只生成一个合并帧请求；取消或销毁后不写入状态
- [x] 4.4 为垂直切片添加集成测试，覆盖真实按钮输入帧合并、定时器/任务递增、同时间多消息顺序、取消任务、销毁清理、空推进和既有接口回归

## 5. 确定性重放、文档与质量门禁

- [x] 5.1 添加独立调度器重放测试：相同操作脚本在两个实例上逐步比较消息、来源、时间、标识、计数和帧请求，验证无全局状态与随机性
- [x] 5.2 新增 `docs/runtime-scheduling.md`，说明逻辑时间、定时器、任务取消、排序规则、失效分类、帧合并、销毁语义、垂直切片接入与明确非目标
- [x] 5.3 更新 `docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.8 节与 `docs/verification.md`，记录本轮实际成熟度、剩余差距和可复现验证证据
- [x] 5.4 修改 Rust 源码前加载 ECC `rust-patterns`、`rust-testing` 与安全审查规范，完成实现和专项审查并处理全部发现
- [x] 5.5 执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`、`cargo run -p rgui-vertical-slice -- --backend both` 与 `openspec validate headless-scheduling-invalidation-foundation --strict --no-interactive`，记录实际结果
- [x] 5.6 在交付审批通过后更新 OpenSpec 任务状态、同步或归档规格并复核归档后的证据一致性，不提前提交或推送
