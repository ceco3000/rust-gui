# 单窗口生命周期与 macOS 实窗适配

本文记录 `P1/M1` 交付物 `M1-D1` 已落地的平台无关单窗口生命周期契约、确定性测试适配层、隔离的 macOS 实窗适配以及垂直切片冒烟入口。实现入口与验收依据见 `openspec/changes/single-window-lifecycle-macos-adaptation/`；验证记录见 `docs/verification.md` 第 39 节；边界与排除项遵循 `docs/development-master-plan.md` 的 M1「明确不做」与第 7 节排除清单。

## 1. 生命周期状态机

`rgui-window` 以显式状态机作为唯一生命周期真值，状态为 `Starting`、`Running`、`CloseRequested`、`Stopping`、`Stopped`、`Failed`。

允许的转换：

- `Starting → Running | CloseRequested | Failed`
- `Running → CloseRequested | Failed`
- `CloseRequested → Stopping | Failed`
- `Stopping → Stopped | Failed`

- 正常路径为 `Starting → Running → CloseRequested → Stopping → Stopped`；启动、事件循环、表面创建/调整或清理失败可进入 `Failed`。
- `Stopped` 与 `Failed` 为不可重启终态，终态后的转换一律返回 `InvalidTransition`。
- 重复关闭请求幂等：已处于 `CloseRequested` 或后续关闭阶段时再次请求关闭不会重复驱动状态或释放资源。
- 非法转换返回 `InvalidTransition`，且不修改当前状态、资源台账或适配器调用序列。

## 2. 结构化错误模型

`WindowError` 使用 `ErrorCategory` 保留主错误类别、来源（source）链与根因，覆盖十类错误：

- `InvalidConfiguration`
- `InvalidTransition`
- `PlatformInit`
- `EventLoop`
- `Surface`
- `BackendUnavailable`
- `UnknownResource`
- `StaleResource`
- `Cleanup`
- `UnsupportedPlatformOrEnvironment`

- `WindowError` 保留 `category`、`primary_category`、`source()` 链与 `root_cause_message()`；平台错误映射时保留原始来源，不把平台细节泄漏为平台无关公开类型。
- 清理失败通过 `CleanupReport` 聚合（尝试数、已释放句柄、失败身份与原因、剩余活跃数、重复释放拒绝数）。清理失败不得遮蔽主错误：有主错误时保留主类别与根因，无主错误时才采用清理错误链的根因。

## 3. 资源台账与确定性清理

- 资源种类固定为 `EventLoop`、`Window`、`Surface`、`Backend` 四类。
- `ResourceHandle` 包含 `session_id`、资源种类与 `generation`；`generation` 在会话内单调递增且不复用，不同会话的句柄命名空间彼此隔离。
- `ResourceLedger` 记录 `issued`（创建）、`active`、创建顺序与释放顺序，以及重复释放拒绝次数等计数。
- 解析句柄时，已失效句柄返回 `StaleResource`，未知句柄返回 `UnknownResource`；重复释放会被拒绝并增加 `duplicate_release_rejections`，不会重复调用释放回调。
- 清理按**逆创建顺序** best-effort 释放，单个释放回调失败不阻止其余资源继续清理；正常路径的释放顺序为 `Backend → Surface → Window → EventLoop`。
- 冻结条件为 `created == released && active == 0`；部分启动失败只清理已创建资源，并保持相同守恒条件。

## 4. 指标快照与事件

- 物理尺寸使用 `u32`（`PhysicalSize`），逻辑尺寸与缩放因子使用 `f64`（`LogicalSize`、`MetricSnapshot`）；缩放因子要求有限且严格大于 `0`。
- 指标在单次原子一致的 `MetricSnapshot` 中发布：物理尺寸、缩放因子与逻辑尺寸相互一致，二者按比例换算，非法或非有限观测被拒绝且不得覆盖上一有效快照。
- 允许零物理尺寸的瞬态观测与随后的非零恢复（`ZeroSized` 到 `Restored`/`Resized`），初始窗口尺寸必须非零。
- `WindowEvent` 仅允许以下生命周期相关事件：`Ready`、`Resized`、`ScaleChanged`、`MetricsChanged`、`ZeroSized`、`Restored`、`CloseRequested`、`FatalError`；不包含指针/键盘/触摸输入、IME、文本、图片或绘制事件。

## 5. 显式 CPU/GPU 后端选择

- `BackendKind::{Cpu, Gpu}` 必须在进入 `Running` 前显式确定；`WindowConfig.backend` 为 `Option<BackendKind>`，缺失配置返回 `InvalidConfiguration`，不得隐式选择或静默降级。
- 选择 GPU 但硬件不可用时返回 `BackendUnavailable`，清理已创建的 `EventLoop`/`Window`/`Surface` 等资源并进入 `Failed`；禁止静默回退到 CPU。
- 选择 CPU 不进行 GPU 探测；GPU 探测只通过既有 `GpuRenderer::new()` 可用性边界完成，`GpuRenderer` 本身仍只做离屏渲染，不创建窗口表面。

## 6. 确定性脚本适配器

- `ScriptedAdapter` 与 `ScriptedScript` 通过脚本化事件、可注入失败（事件循环、窗口、表面、后端、指标应用、事件排空、逐资源释放）与调用序列记录，实现不依赖真实时钟、线程、`sleep` 或 WindowServer 的确定性重放。
- 同一脚本可由两个独立实例逐项重放出完全一致的状态轨迹、错误类别、资源调用与释放顺序，用于覆盖启动失败、重复关闭、关闭过程中事件、零尺寸恢复、终态后事件与清理失败聚合。
- 测试适配器与真实 macOS 适配层共享同一 `WindowAdapter` 契约与 `WindowSession` 编排，不为测试引入改变生产语义的专用分支。

## 7. macOS 实窗适配边界

- `rgui-window` 为平台无关 crate：无外部依赖、无平台类型、无 `unsafe`。
- `rgui-platform-macos` 的普通依赖仅为 `rgui-window`；AppKit/`objc2`/Foundation 绑定只在 macOS target 引入并精确锁定版本：
  - `objc2 = "=0.6.5"`
  - `objc2-app-kit = "=0.3.2"`
  - `objc2-foundation = "=0.3.2"`
- 原生窗口/应用/事件对象保持私有，公共 API 不暴露任何 Objective-C/AppKit 原生类型；仓库继续保持 `unsafe_code = "deny"`，无直接 FFI 或新增 `unsafe`。
- 适配器以有界事件泵驱动真实窗口，常量固定为 `TOTAL_TIMEOUT = 5s`、`PUMP_SLICE = 20ms`、`MAX_PUMP_ITERATIONS = 512`、`MAX_DRAIN_CALLS = 4`；超时映射为结构化 `EventLoop` 错误。
- 窗口创建采用 `PendingNativeWindow` 事务化流程：显示、事件泵、指标观测与记录全部成功后才提交到适配器状态；显示后任一步失败均调用 `orderOut(None)` 回滚，不残留半初始化窗口。
- 原生关闭通过 `performClose(None)` 驱动并归一化为平台无关的 `CloseRequested`，随后进入 `Stopping`、逆序清理并到达 `Stopped`。
- 非 macOS 或缺少可用 WindowServer/图形环境的运行返回 `UnsupportedPlatformOrEnvironment`（或对应结构化平台错误），不 panic、不伪降级、不写成功产物。
- 会话 ID 由进程内 `AtomicU64` 从 `1` 开始递增生成，进程内不复用；脚本适配器保持固定默认身份以维持确定性重放。

## 8. CLI 与实窗冒烟入口

`apps/rgui-vertical-slice` 保留既有离屏入口 `rgui-vertical-slice [--backend cpu|gpu|both]`（默认 `both`，产物仍为 `artifacts/renders/vertical-slice-{cpu,gpu}.png`），并新增单窗口冒烟入口：

```bash
rgui-vertical-slice --window-smoke --backend cpu
rgui-vertical-slice --window-smoke --backend gpu
```

- 窗口冒烟要求显式单一后端：缺失 `--backend`、传入 `both`、重复标志、未知参数或缺少值均输出 usage 到 stderr 并以退出码 `2` 结束。
- 离屏路径失败（渲染或 PNG 写失败）退出码 `1`，且不调用窗口冒烟入口、不生成窗口冒烟产物；既有 `--backend both` 在 GPU 不可用时保留 CPU 产物、打印 `GPU unavailable: <reason>` 并退出 `0`。
- 实窗冒烟成功时输出 `window smoke succeeded: backend=<cpu|gpu> state=Stopped resources=4/4 active=0 artifact=artifacts/windows/macos-single-window-smoke.json` 并退出 `0`；后端不可用、平台错误或验证失败退出 `1`，且不写成功 JSON。
- artifact 采用临时文件原子替换；写入失败退出 `1` 并清理 `.tmp`，失败运行不会保留旧成功产物或临时文件；运行开始前先清理旧产物与 `.tmp` 再探测后端/启动窗口，`rgui-vertical-slice` 与 `window_smoke` 测试覆盖这些失败路径。
- 成功 artifact 路径为 `artifacts/windows/macos-single-window-smoke.json`；当前 GPU 实测结果为：
  - `state_trace = [Starting, Running, CloseRequested, Stopping, Stopped]`
  - 初始逻辑尺寸 `640×420 @ 2.0`，物理尺寸 `1280×840`
  - 两次 resize 后逻辑尺寸分别为 `800×520 @ 2.0`、`1024×640 @ 2.0`
  - `created = 4`、`released = 4`、`active = 0`、`duplicate_release_rejections = 0`、`resolved = 0`
  - `release_order = [Backend, Surface, Window, EventLoop]`
  - `cleanup_invocations = 1`、`cleanup_succeeded = true`
  - `pixels_presented = false`、`screenshot = null`
- `M1-D1` 不实现像素呈现或截图：成功冒烟只证明真实窗口创建、两次尺寸变化观测、原生关闭归一与资源守恒，不宣称 CPU/GPU 表面已绘制画面。

## 9. 验证与证据

本轮完整命令、退出码、测试计数与日志路径记录在 `docs/verification.md` 第 39 节，一致性复核记录在 `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-consistency.md`。`cargo deny check` 因既有 `paste 1.0.15` unmaintained advisory 与仓库尚无可用 `deny.toml` allowlist 退出 `5`，未记为通过；`cargo audit --no-fetch --stale` 与 Clippy 中的既有 `block v0.1.6` future-incompatibility 警告均如实披露。

## 10. 明确范围边界

`M1-D1` 只交付单窗口生命周期与 macOS 实窗适配，不提前实现 `M1-D2`（字体/文本/图片资源与最小表面呈现）、`M1-D3`（平台输入与最小 IME 路由）、`M1-D4`（单窗口端到端演示与前后截图）。

按 `docs/development-master-plan.md` M1「明确不做」与第 7 节初始开发排除清单：

- **平台与窗口**：不做 Windows/Linux、多窗口、多显示器、剪贴板、拖放、文件对话框、托盘、系统菜单与平台一致性矩阵。
- **输入与内容**：不做完整 IME 候选窗/输入法管理器、复杂脚本整形、富文本、完整断行算法、完整字体格式与矢量资源体系；不实现指针/键盘/焦点/IME 路由。
- **绘制与合成**：不做完整路径、滤镜、阴影、批处理、遮罩、设备丢失恢复、生产驱动矩阵、完整三维场景与动画。
- **布局与几何**：不扩展剩余布局语法（`em`/`rem`/`calc()`、完整 grid/包含块/sticky、`clip-path`、增量布局、三维 transform 等）。
- **组件与交互**：不新增第二个组件或完整控件库、焦点陷阱、覆盖层系统、全局快捷键体系；不把 Button 完整主题/禁用/语义交互提前算作 M1 完成条件。
- **样式、无障碍与国际化**：不做完整 CSS 级联、主题热切换、完整动画/关键帧、全平台屏幕阅读器完整桥接、认证级审计、完整翻译/复数/格式化体系、全部 locale 与书写系统/RTL。
- **应用运行时**：不做多窗口入口、路由、热重载、后台任务框架、深链、崩溃恢复、托盘/系统服务集成。
- **诊断与质量**：不做生产监控、遥测平台、交互式调试器、完整性能基准平台、完整模糊测试、长期压力体系、L4 稳定 API 与迁移策略。

这些事项的未来立项须按主计划与 `docs/development-plan.md` 变更控制重新定义范围与验收，不能从排除清单自动进入当前阶段。
