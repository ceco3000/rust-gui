# 无窗口确定性调度与失效基础 ECC 审查报告

- 日期：2026-12-29
- Reviewer：`ECC Rust + security review`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：本轮 Rust 源码、测试、工作区策略检查、相关文档与 OpenSpec 变更材料
- 审查规范：ECC `rust-patterns`、`rust-testing`、`security-review`

## 审查范围

- `rgui-runtime/src/schedule.rs`
- `rgui-runtime/src/lib.rs`
- `rgui-runtime/tests/schedule_models.rs`
- `rgui-runtime/tests/scheduler.rs`
- `rgui-runtime/tests/invalidation.rs`
- `rgui-runtime/tests/schedule_replay.rs`
- `apps/rgui-vertical-slice/src/lib.rs`
- `apps/rgui-vertical-slice/tests/scheduling_session.rs`
- `docs/runtime-scheduling.md`
- `docs/interaction-runtime.md`
- `docs/architecture.md`
- `docs/framework-blueprint.md`
- `openspec/changes/headless-scheduling-invalidation-foundation/` 下的提案、设计、规格与任务

## 关键检查结论

- 本轮新增源码与测试中无 `unsafe`，工作区 `unsafe_code = "deny"` 约束保持不变；未引入运行期 HTML/CSS/JS 解析器、脚本引擎、动态执行器、JIT、tracing GC、线程、全局可变状态或外部 VM。
- 未新增第三方依赖或修改 `Cargo.toml`/`Cargo.lock` 的外部依赖集合；`rgui-runtime` 的正常直接依赖恰好为 `rgui-lang` 与 `rgui-graphics-core`，组件直接与传递依赖均不包含 `rgui-runtime`，workspace 内部依赖图无环且保持向下拓扑。
- `RuntimeScheduler<M>` 以显式所有权持有逻辑时间、`disposed` 标记、单调标识与序列计数器、`BTreeMap<(LogicalTime, u64), QueueItem<M>>` 统一到期队列、`HashMap` 定时器/任务索引与待处理 `FrameRequest`，不读取真实时钟、不启动线程、不执行回调、不依赖全局可变状态。
- 统一队列使用 `(due_at, sequence)` 作为键：同截止时间按创建/分配顺序稳定排序；`BTreeMap::pop_first` 保证每个到期项只交付一次；`advance_to` 在推进到目标时间前先排空全部 `due_at <= target` 的消息，并支持同批/同一时间点新登记的工作。
- `LogicalTime` 以非负毫秒 `u64` 表示，提供 `ZERO`、`from_millis`、`as_millis` 与 `checked_add_millis`；零值、正常推进、`u64::MAX` 溢出边界均有测试覆盖；`Invalidation` 以 `u8` 位域实现 `EMPTY`、`LAYOUT`、`STYLE`、`PAINT`、`SEMANTICS` 与 `union`/`contains`/`is_empty`。
- 错误路径原子性：`dispose` 检查先于时间回退与溢出检查，所有 disposed 状态下入口 fail-closed；时间回退、定时器溢出、重复/迟到 `complete_task` 在修改任何状态前返回错误，且都有对应无副作用测试。
- 失效与帧合并：空失效返回 `Ok(None)` 且不触碰现有帧；连续非空失效复用同一 `FrameId` 与首次 `requested_at`，以 `union` 合并掩码；`take_frame` 单次消费；时间推进不隐式建帧；`dispose` 清除待处理帧并拒绝后续 `invalidate`。
- `VerticalSliceSession` 保留既有字段语义与全部既有公开方法签名，以私有 `RuntimeScheduler<CounterCardEvent>` 增量接入定时器、任务、`advance_to`、`tick`、`take_frame`、`dispose_scheduler` 与只读查询；输入或调度消息导致状态变化时同步布局并合并为单个 `LAYOUT | PAINT` 帧请求；取消/销毁后的 payload 不写回状态。
- 所有新增公开构造方法与无副作用查询方法已按项目约定标注 `#[must_use]`；公共错误与消息类型具备等值/复制/克隆契约；`RuntimeScheduler<M>` 对任意 payload 类型无额外 trait 约束，便于确定性重放。
- 确定性重放：两个独立实例执行相同脚本在消息序列、来源、`due_at`、标识、计数与帧请求上逐项一致；单调 ID 与序列在各实例内从 1/0 独立起始，验证无隐藏共享状态或随机性。
- 垂直切片兼容性：本轮未改变 `VerticalSlice`、布局算法、显示列表与 CPU/GPU 渲染路径；`--backend both` 生成的 CPU/GPU PNG 与上一迭代基线尺寸、字节数和 SHA-256 完全一致。
- 文档准确性：`docs/runtime-scheduling.md`、`docs/interaction-runtime.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本轮实现能力、明确非目标和剩余差距保持一致，未把本轮表述为完整 GUI 运行时、异步执行器或平台事件循环。
- 可访问性核对：本轮无 UI 视觉或结构性设计改动，不涉及新的焦点/键盘路径或无障碍语义树；不触发 UI 视觉门禁或 Chrome CDP 截图门禁。

## 发现与处理

### 发现 1：标识与顺序计数器的理论溢出

- 位置：`RuntimeScheduler<M>` 的 `next_timer_id`、`next_task_id`、`next_frame_id`、`next_sequence`（`u64` 自增计数器）。
- 性质：仅在单个调度器实例内分配 `2^64` 次定时器/任务/帧/队列条目后才可能发生的理论资源上限问题，不属于本轮可触发的正确性、内存安全或安全缺陷；相关内存消耗本身已远早于计数溢出发生。
- 处理结论：不阻塞本轮交付，不计入 open findings；为保持已批准 API、错误枚举与规格不变，本轮不扩展 `SchedulerError` 或修改公开契约，记录为后续迭代在资源上限建模时评估的事项。

### 发现 2：`VerticalSliceSession` 销毁后输入路径

- 位置：`apps/rgui-vertical-slice/src/lib.rs` 输入处理与调度接入。
- 性质：审查确认销毁调度器后既有输入处理仍保持原有 `VerticalSlice` 行为，且不再创建调度帧；测试覆盖销毁清理、拒绝后续调度与既有接口回归。
- 处理结论：已由 `apps/rgui-vertical-slice/tests/scheduling_session.rs` 覆盖，无需修改。

## 复验命令

以下命令在审查修复与文档更新后执行，退出码均为 `0`：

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

实际结果：

- 格式检查无差异；Clippy 在 `-D warnings` 下无错误或新增警告（仅保留既有第三方 `block v0.1.6` future-incompatibility 提示）。
- `cargo test --workspace --all-features`：`51` 个 test-result 分组、`124 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：`9 passed / 0 failed / 0 ignored`。
- `rgui-vertical-slice --backend both` 成功生成 CPU/GPU PNG，两者均为 `320 x 200`、`4902` 字节，SHA-256 均为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- OpenSpec 严格校验通过；workspace 共 `11` 个 package，`rgui-runtime` 正常直接依赖为 `rgui-graphics-core` 与 `rgui-lang`。

## 发现与结论

- `open findings = 0`
- `findings_resolved = true`
- `security_checked = true`

审查未发现阻塞交付的代码、安全、依赖拓扑或文档问题；上述理论 `u64` 计数器溢出仅作为资源上限事项记录，不阻塞本轮，不改变已批准 API/规格。本轮结果可进入最终验证证据记录与一致性审计阶段。
