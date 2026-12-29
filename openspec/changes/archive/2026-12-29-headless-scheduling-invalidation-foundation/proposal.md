# Change: 建立无窗口调度与失效传播基础

## Why

上一阶段已经建立 `rgui-runtime` 的无窗口交互子集，并证明规范输入可以通过当前布局修订驱动类型化消息与组件状态。蓝图第 6.8 节同时指出，运行时仍缺少逻辑时钟、可取消定时器、任务生命周期、失效分类、失效合并与帧请求调度；当前调用方只能在每次状态变化后立即重建视图并同步布局，无法确定性地表达“多个变化合并为一帧”、延迟工作、取消或卸载清理。

完整 GUI 运行时还依赖平台事件循环、异步执行器、动画与错误边界，本轮不一次补齐这些能力，而是在现有确定性交互运行时之上增加一个后端无关、无窗口、由逻辑时间驱动的调度与失效基础。它先建立定时任务、延迟任务、调度顺序、取消/销毁语义与帧请求合并的公共契约，为后续动画调度、平台事件循环、增量布局和异步任务执行器提供可复用的下层积木。

## What Changes

- 在 `rgui-runtime` 新增逻辑时间、调度器错误、定时器/任务/帧标识、失效分类和帧请求数据模型；所有状态由 `RuntimeScheduler<M>` 显式持有，不依赖全局状态、真实时钟、线程、随机数或具体绘制/平台后端。
- 提供可注入、单调递增的 `LogicalTime`（毫秒）与 `advance_to`/`tick` 驱动方式。时间只能前进或保持不变，回退和加法溢出返回结构化错误且不修改调度状态；相同操作序列得到确定的消息、顺序、标识与帧请求。
- 提供定时器：`schedule_timer` 在当前逻辑时间上计算截止时间，`cancel_timer` 取消尚未到期的工作。到期定时器按“截止时间 + 创建顺序”稳定输出，零延迟定时器在下一次时间推进或 `tick` 时触发，已取消或已触发的定时器不可重复取消。
- 提供延迟任务句柄：`create_task` 创建显式任务身份，`complete_task` 把完成结果排入当前逻辑时间的队列，`cancel_task` 取消尚未输出的结果。已取消、已输出或未知任务的迟到完成被拒绝且不产生消息；`dispose` 清理全部待执行定时器、任务和帧请求，之后的调度调用按既定错误返回。
- 提供 `Invalidation` 分类（`LAYOUT`、`STYLE`、`PAINT`、`SEMANTICS`）与帧请求合并：多次非空失效合并到同一待处理 `FrameRequest`，保留首次请求时间与帧标识；`take_frame` 只消费一次，消费后的新失效生成新的帧标识。空失效不创建帧请求。
- 在 `rgui-vertical-slice` 的既有无窗口会话上以增量方式接入调度与失效：保留 `state`、`display_list`、`layout`、`focused_node` 和 `handle_input` 的既有行为；输入或定时/任务消息导致状态变化时同步运行时并标记 `LAYOUT | PAINT`，同一批消息只产生一个待处理帧请求。新增定时器、任务、时间推进、取帧与调度器销毁入口，不改变既有 CPU/GPU 渲染契约。
- 更新依赖治理与文档：保持 `rgui-runtime` 依赖方向与运行期依赖审计不变，新增调度运行时说明并更新架构文档、框架蓝图第 6.1/6.8 节及验证记录，准确区分本轮确定性调度子集与尚未实现的平台事件循环、异步执行器、动画、增量布局和错误边界。

明确不纳入本轮：真实时钟/系统时间源、线程池或后台异步执行器、网络/磁盘 I/O、Future/Waker 轮询、超时中断外部工作、回调重入、panic 捕获、应用级错误边界、动画插值与过渡、组件生命周期自动取消、树级增量布局/样式/绘制失效传播、帧绘制与呈现、平台窗口、输入设备循环、IME、剪贴板、主题状态样式、无障碍语义树与屏幕阅读器桥接。本轮不修改布局算法、绘制命令、组件依赖、`view!`/`style!`/`script!` 语法或既有离线渲染输出。

## Capabilities

### New Capabilities

- `headless-scheduling-invalidation`: `rgui-runtime` 的无窗口确定性调度与失效基础，包含逻辑时间、可取消定时器、延迟任务句柄、显式销毁、失效分类、帧请求合并、稳定消息排序以及垂直切片接入。

### Modified Capabilities

无。既有 `headless-interaction-runtime` 的输入、命中、焦点、键盘激活与重放契约不改变；本轮只新增调度/失效能力并在垂直切片上以兼容方式接入。`layout-tree-foundation`、`rendering-foundation`、`compile-time-language` 与 `component-packages` 的公开行为保持不变。

## Impact

- `rgui-runtime`（修改）: 新增 `schedule` 模块及公共导出，包括 `LogicalTime`、`Invalidation`、`TimerId`、`TaskId`、`FrameId`、`FrameRequest`、`ScheduleSource`、`ScheduledMessage<M>`、`SchedulerTick<M>`、`SchedulerError` 与 `RuntimeScheduler<M>`；不增加第三方依赖。
- `rgui-lang`、`rgui-graphics-core`、`rgui-macros`、CPU/GPU 后端与 `components/*`: 不改动公开类型、布局/绘制行为或依赖方向；调度器只返回类型化调度结果，不访问后端。
- `apps/rgui-vertical-slice`: 为 `VerticalSliceSession` 增加调度与失效接入方法及测试，保持既有构造、查询、输入处理、显示列表与离屏渲染行为。
- 工具链与文档: 保持 `unsafe_code = "deny"` 与运行期依赖审计；新增 `docs/runtime-scheduling.md`，更新 `docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 中的实际能力与剩余差距。
