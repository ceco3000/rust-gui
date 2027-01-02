# Single-Window Lifecycle and macOS Adaptation Implementation Plan

> **执行状态：实现、审查、验证与一致性复核已完成，等待最终交付审批。**

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 交付 P1/M1 的 `M1-D1`：建立平台无关、可确定性重放的单窗口生命周期、错误、资源台账、指标快照与事件契约，在同一契约上接入隔离的 macOS 真实窗口适配层，并通过既有垂直切片入口完成真实创建、至少两次尺寸变化、原生关闭、清理计数归零和成功退出验证。

**Architecture:** 新增无 `unsafe`、无平台依赖的 `rgui-window` 作为唯一生命周期与资源真值，内部由显式状态机、结构化错误、会话内不复用资源句柄/台账、指标归一化、单窗口会话编排和确定性脚本适配器组成。新增仅面向 macOS 的 `rgui-platform-macos`，私有持有经 ADR 选定的成熟窗口库类型并映射到 `rgui-window` 契约；依赖只允许存在于该适配边界。`rgui-vertical-slice` 显式组合平台适配器、后端可用性探测和既有 CPU/GPU 离屏入口，`rgui-runtime` 直接依赖仍恰为 `rgui-lang` 与 `rgui-graphics-core`。本轮只交付生命周期与实窗冒烟，不承载任何像素表面呈现或输入语义。

**Tech Stack:** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-window`、`rgui-platform-macos`、经核验的成熟 Rust 窗口/事件循环库、`rgui-vertical-slice`、`rgui-workspace-checks`、Delivery Conductor、OpenSpec 严格校验、ECC Rust/安全审查与 macOS 真实窗口冒烟。

**Spec:** `openspec/changes/single-window-lifecycle-macos-adaptation/proposal.md`、`design.md`、`tasks.md`、`specs/single-window-lifecycle-macos/spec.md`。

**Route:** `T2 | OpenSpec + Superpowers + ECC/Rust`

## Global Constraints

- 在用户明确回复新的计划批准令牌前，只允许修改计划/设计允许区域，不编辑 `src/`、`tests/`、`Cargo.toml`、`Cargo.lock` 或实现文档；获批前所有复选框保持 `- [ ]`。
- 只交付 `M1-D1`。禁止提前实现 `M1-D2` 的文本/字体/图片/真实 CPU/GPU 表面绘制、`M1-D3` 的指针/键盘/焦点/IME、`M1-D4` 的端到端状态演示与前后截图，以及 Windows/Linux、多窗口、多显示器、全屏、系统菜单、托盘、剪贴板、拖放、文件对话框、布局/组件/运行时行为变更。
- 首次编辑 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`；实现完成后执行 Rust 专项审查与 `security-review`。所有发现先转化为失败测试或可复现证据，再修复并复验。
- 所有 workspace crate 继续保持 `[workspace.lints.rust] unsafe_code = "deny"`，新 crate 继承 workspace lint。禁止新增直接 Objective-C/AppKit FFI 或 `unsafe`；若经核验成熟库无法满足约束，先停止并提交独立最小 FFI ADR 与明确审批请求，不在本计划内静默扩大 `unsafe` 边界。
- 代码遵循仓库函数式优先约定；副作用边界（事件循环回调、资源释放、CLI 输出）可保留必要的可变累积器。常规错误路径不得用 `panic!`、`unwrap()` 或静默降级代替结构化错误。
- `rgui-runtime` 的直接正常依赖必须保持恰为 `rgui-lang` 与 `rgui-graphics-core`；`rgui-window`、`rgui-runtime`、组件、语言和图形 crate 的依赖闭包不得出现窗口库、平台适配 crate 或 AppKit 绑定。
- 计划中的提交仅为可选检查点；仓库规则禁止在用户未明确要求时执行 `git commit` 或创建分支。实际执行只保留工作树改动和验证证据，不提交、不推送、不改写既有无关改动。
- 真实 macOS 冒烟没有可用 WindowServer、GPU 不可用或超时时必须结构化非零退出，不得改用 CPU、不得伪造成功 JSON、不得生成或宣称呈现截图。只有全部验收和门禁通过后，最终回复才输出 `DELIVERABLE_DONE: M1-D1`。

## File Map

**新增平台无关 crate**

- `rgui-window/Cargo.toml`：仅继承 workspace 元数据与 lint，无操作系统或图形依赖。
- `rgui-window/src/lib.rs`：公开导出生命周期、错误、资源、指标、事件、适配器接口、会话和脚本适配器。
- `rgui-window/src/error.rs`：结构化错误类别、源错误链、清理失败聚合与 `Display`/`Error`。
- `rgui-window/src/lifecycle.rs`：`LifecycleState`、合法转换和幂等关闭规则。
- `rgui-window/src/resource.rs`：`ResourceKind`、`ResourceHandle`、`ResourceLedger`、计数快照与清理顺序。
- `rgui-window/src/metrics.rs`：物理/逻辑尺寸、缩放因子、只读窗口/表面快照及原子归一化。
- `rgui-window/src/event.rs`：只覆盖生命周期的归一化事件；不包含输入、IME、文本、图片或绘制事件。
- `rgui-window/src/backend.rs`：显式 `BackendKind::{Cpu, Gpu}`、可用性探测边界、禁止静默回退。
- `rgui-window/src/adapter.rs`：平台无关适配器契约及资源释放结果。
- `rgui-window/src/session.rs`：单窗口启动、事件驱动、关闭/失败清理、终态保护和只读观测。
- `rgui-window/src/scripted.rs`：无时钟/线程/睡眠/WindowServer 的确定性脚本适配器与故障注入。
- `rgui-window/tests/error_contract.rs`：全部错误类别、根因链、显示文本和清理聚合。
- `rgui-window/tests/lifecycle_transitions.rs`：完整合法/非法转换矩阵、重复关闭、终态不可重启和无副作用。
- `rgui-window/tests/resource_ledger.rs`：稳定句柄、跨种类/跨会话拒绝、逆序释放和计数守恒。
- `rgui-window/tests/metrics_events.rs`：纯尺寸/缩放/复合变化、零尺寸恢复、非法指标和仅生命周期事件。
- `rgui-window/tests/backend_selection.rs`：显式 CPU/GPU、缺失选择、GPU 不可用清理与禁止回退。
- `rgui-window/tests/scripted_session.rs`：成功路径、每个启动故障点、运行致命错误、清理失败和双实例逐项重放。

**新增 macOS 隔离适配 crate**

- `platforms/rgui-platform-macos/Cargo.toml`：仅在该 crate 的 `cfg(target_os = "macos")` 目标依赖中声明经 ADR 确认的精确窗口库版本；非 macOS 不拉取该平台依赖。
- `platforms/rgui-platform-macos/src/lib.rs`：公开平台无关的冒烟入口与报告类型；非 macOS 固定返回 `UnsupportedPlatformOrEnvironment`。
- `platforms/rgui-platform-macos/src/macos.rs`：`cfg(target_os = "macos")` 下的真实事件循环、单窗口创建、尺寸变化驱动、原生关闭和 `rgui-window` 适配；窗口库类型保持私有。
- `platforms/rgui-platform-macos/src/translate.rs`：把成熟库尺寸/缩放/关闭/错误纯映射为 `rgui-window` 归一化输入，可在不启动事件循环的情况下单测。
- `platforms/rgui-platform-macos/tests/translation_contract.rs`：映射与错误转换契约、无混合指标、无非法快照覆盖。

**修改既有应用与工作区**

- `Cargo.toml`：加入两个新 workspace member 和 workspace path 依赖；保持版本、edition、MSRV 与 `unsafe_code = "deny"`。
- `Cargo.lock`：由 Cargo 根据经 ADR 确认的精确依赖版本更新，不手工伪造条目。
- `apps/rgui-vertical-slice/Cargo.toml`：加入 `rgui-window`、`rgui-platform-macos` 与生成 JSON 证据所需的 `serde_json`；保留既有依赖。
- `apps/rgui-vertical-slice/src/main.rs`：保留默认/离屏 `--backend cpu|gpu|both` 行为，新增互斥的 `--window-smoke --backend cpu|gpu` 模式、成功产物写入和非零结构化失败。
- `apps/rgui-vertical-slice/src/window_smoke.rs`：实现应用侧后端可用性探测（CPU 可用，GPU 仅调用既有 `GpuRenderer::new()` 探测，不渲染、不回退）和成功报告序列化。
- `apps/rgui-vertical-slice/tests/window_cli.rs`（或 `main.rs` 的同等单元测试）：锁定旧离屏参数兼容性与新冒烟参数矩阵。
- `tools/rgui-workspace-checks/tests/dependency_policy.rs`：锁定窗口层单向依赖、运行时精确直接依赖和禁止平台污染。
- `tools/rgui-workspace-checks/tests/runtime_dependencies.rs`：锁定 `rgui-window`、运行时、组件、语言、图形层不含窗口库/平台适配；窗口库只存在于 `rgui-platform-macos` 边界。
- `tools/rgui-workspace-checks/tests/platform_dependency_policy.rs`：核验选定窗口库精确版本、MSRV 兼容、许可证表达式和适配层依赖隔离。

**文档与证据**

- `docs/adr/0001-macos-window-event-loop-library.md`：候选库与成熟度核验、许可证/MRSV/使用面结论、最终选择、自研拒绝理由和 FFI 边界声明。
- `docs/window-lifecycle-macos.md`：状态表、错误类别、句柄/台账、指标/事件、测试适配器、macOS 边界、冒烟命令与非目标。
- `docs/architecture.md`：更新新增 crate、依赖方向和“平台差异仅在适配边界”的说明。
- `docs/framework-blueprint.md`：仅按实际证据更新单窗口生命周期与 macOS 实窗成熟度，不宣称 M1-D2–M1-D4 完成。
- `docs/verification.md`：追加本轮全部真实命令、退出码、结果、实窗产物路径和任何环境不可用项。
- `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-review.md`：ECC Rust 专项审查证据。
- `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-security-review.md`：安全审查证据。
- `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-consistency.md`：规格/实现/文档一致性复核。
- `openspec/changes/single-window-lifecycle-macos-adaptation/tasks.md`：验证完成后只更新复选框与证据引用，不改写已批准需求。
- `artifacts/windows/macos-single-window-smoke.json`：真实成功冒烟生成的结果证据；失败路径不得生成该成功文件。

## Task 1: 成熟库核验、ADR 与基线保护

**Files:**

- Create: `docs/adr/0001-macos-window-event-loop-library.md`
- Read: `docs/development-master-plan.md`、`docs/development-plan.md`、`.codex/delivery-state.json`、现有 `tools/rgui-workspace-checks/tests/*.rs`

- [x] **Step 1: 记录当前基线和范围证据**

  运行以下基线命令并记录退出码与摘要；不得将已有失败误算为本轮引入：

  ```bash
  cargo test --workspace --all-features
  cargo test -p rgui-workspace-checks
  cargo run -p rgui-vertical-slice -- --backend both
  ```

  Expected: 记录现有 C01–C29、离屏双后端和 workspace checks 的真实基线；确认 `rgui-runtime` 正常直接依赖恰为 `rgui-lang`、`rgui-graphics-core`，并确认工作树既有无关改动不会被触碰。

- [x] **Step 2: 独立核验成熟窗口/事件循环候选**

  对 `winit` 稳定版和当前可行的非 winit 候选（至少 `tao` 与“直接 AppKit/FFI 自研”）收集可追溯元数据。以 crates.io/GitHub/本地 sparse index 中实际返回值为准，核验以下字段，禁止凭记忆填写：

  - 最近发布或提交是否在 12 个月内，维护状态和已知主线程限制；
  - 下载量、反向依赖、GitHub stars/活跃度（仅记录实际查得的数值及查询日期）；
  - 许可证表达式是否满足项目允许范围，逐项检查该依赖闭包；
  - crate 与传递依赖的 `rust-version` 是否兼容 Rust `1.85`；
  - 是否提供 macOS 单窗口创建、可调整大小、物理尺寸/缩放事件、原生关闭请求/`CloseRequested` 归一化和可有序退出的成熟 API；
  - 是否要求 workspace 内直接 `unsafe`/FFI。

  当前本地稀疏索引候选为 `winit 0.30.13`（Rust `1.85`）和 `tao 0.36.0`；`winit 0.31.0-beta.3` 要求 Rust `1.86`，仅作为不兼容记录，不采用预发布版。通过 crates.io API、GitHub API 和 `cargo info` 交叉核验后，在 ADR 中明确最终精确版本。优先选择无需直接 FFI、能在 Rust 1.85 上工作且有明确原生关闭路径的稳定版本。

  Expected: ADR 包含候选对比表、查询日期/来源、许可证与传递依赖核验结论、精确锁定版本、为何不自研和为何无直接 `unsafe`/FFI 例外。若确认必须新增 workspace `unsafe`/FFI，则停止实施并新建独立最小边界 ADR 请求审批，不进入后续任务。

- [x] **Step 3: 定义生命周期和资源公开契约细节**

  在 ADR 或计划执行记录中固定后续实现使用的精确公开名称与校验规则，避免实现期漂移：

  ```rust
  pub enum LifecycleState { Starting, Running, CloseRequested, Stopping, Stopped, Failed }
  pub enum BackendKind { Cpu, Gpu }
  pub enum ResourceKind { EventLoop, Window, Surface, Backend }
  pub struct ResourceHandle { /* session_id, kind, generation; Copy + Eq + Ord */ }
  pub struct WindowConfig { /* title, initial logical size, scale factor, Option<BackendKind> */ }
  ```

  配置校验必须拒绝零/负/非有限初始逻辑宽高、零/负/非有限缩放因子和缺失后端选择；零物理尺寸只在运行中的原生尺寸瞬态出现。资源句柄必须携带会话身份、种类和单调代次，公开 API 不出现任何窗口库/AppKit 类型。

  Expected: 精确契约足以支撑后续失败测试，且不泄露平台类型；如有命名调整，保持规格语义不变并在实现前一次记录。

- [x] **Step 4: 检查边界与控制流**

  复核主计划 M1-D1、阶段“明确不做”和 §7 排除清单，列明本计划不会新增的公开 API/事件/CLI 能力：输入、IME、文本、图片、GPU/CPU 表面绘制、多窗口、Windows/Linux、全屏、菜单和托盘均不出现。

  Expected: 计划与规格逐项对应；基线证据、候选元数据和边界清单可追溯。

## Task 2: `rgui-window` 错误与生命周期状态机（TDD）

**Files:**

- Create: `rgui-window/Cargo.toml`、`rgui-window/src/lib.rs`、`src/error.rs`、`src/lifecycle.rs`
- Create: `rgui-window/tests/error_contract.rs`、`tests/lifecycle_transitions.rs`
- Modify: workspace `Cargo.toml`

- [x] **Step 1: 先写会失败的生命周期测试**

  在 `lifecycle_transitions.rs` 定义精确断言：

  - 唯一合法边为 `Starting→Running`、`Starting→CloseRequested`、`Starting→Failed`、`Running→CloseRequested`、`Running→Failed`、`CloseRequested→Stopping`、`CloseRequested→Failed`、`Stopping→Stopped`、`Stopping→Failed`；程序化退出和原生关闭都必须经过 `CloseRequested`，不存在 `Running→Stopping` 或 `Running→Stopped`。
  - `CloseRequested`、`Stopping`、`Stopped`、`Failed` 的重复关闭都幂等，不增加转换、清理或释放计数；终态提交启动/恢复返回 `InvalidTransition` 且无副作用。
  - `Starting→Stopping`、`Running→Stopped`、`Stopped→Running`、`Stopped→Stopping`、`Failed→Starting` 及全部未列边返回 `InvalidTransition`；错误前后的状态、事件序列、句柄和计数快照完全相等。
  - 启动中关闭进入 `CloseRequested→Stopping→Stopped`，初始化失败进入 `Failed` 且先清理已创建资源，终态不可重启。

  运行 `cargo test -p rgui-window --test lifecycle_transitions --all-features`，Expected: 在 `rgui-window` 骨架存在但实现缺失时失败（无法编译或断言失败），不得先写实现再补测试。

- [x] **Step 2: 先写会失败的结构化错误契约测试**

  在 `error_contract.rs` 保证公开错误至少可精确匹配以下类别并携带上下文：

  `InvalidConfiguration`、`InvalidTransition`、`PlatformInit`、`EventLoop`、`Surface`、`BackendUnavailable`、`UnknownResource`、`StaleResource`、`Cleanup`、`UnsupportedPlatformOrEnvironment`。

  每类断言：`Display` 非空且含稳定类别语义；实现 `std::error::Error`；有源错误时 `source()` 指向保留的原始失败链；`Cleanup` 聚合包含失败资源身份、原始原因、已释放数量且可区分根因与次生清理错误。另断言运行中致命错误进入 `Failed`，最终状态与错误结果一致。

  运行 `cargo test -p rgui-window --test error_contract --all-features`，Expected: 因错误类型/转换尚未实现而失败。

- [x] **Step 3: 实现最小错误与状态机**

  在 `error.rs` 定义稳定错误枚举/类别和清理聚合结构；在 `lifecycle.rs` 用纯函数匹配实现转换函数，所有非法边先返回错误且不调用可变回调。`LifecycleState::is_terminal()` 只对 `Stopped`、`Failed` 为真；重复关闭由专用结果表达幂等，不与非法启动混淆。不要在错误路径使用 `unwrap()` 或忽略清理聚合。

  Expected: `cargo test -p rgui-window --test lifecycle_transitions --all-features` 与 `cargo test -p rgui-window --test error_contract --all-features` 转绿。

- [x] **Step 4: 复查公开 API 不泄露平台概念**

  检查 `rgui-window/src/{lib,lifecycle,error}.rs` 不含窗口库、AppKit、Input/IME/Text/Image/Draw 事件，不依赖任何非 workspace 平台 crate。

  Expected: 错误与状态机测试全绿，公开错误覆盖所有规定类别，代码保持 `unsafe_code = "deny"`。

## Task 3: 资源句柄、台账与指标/事件契约（TDD）

**Files:**

- Create: `rgui-window/src/resource.rs`、`src/metrics.rs`、`src/event.rs`
- Create: `rgui-window/tests/resource_ledger.rs`、`tests/metrics_events.rs`
- Modify: `rgui-window/src/lib.rs`

- [x] **Step 1: 先写失败的资源台账测试**

  在 `resource_ledger.rs` 断言：

  - 会话内每个创建的 `(kind, generation)` 唯一且永不复用；句柄可排序/可复制且不含原始指针。
  - 未知句柄解析返回 `UnknownResource`；已释放句柄再次解析返回 `StaleResource` 且不得重建；另一会话或另一 `ResourceKind` 的句柄不可解析。
  - 正常登记后按 `Surface → Window → EventLoop`（若登记了 Backend 则先于 Surface）逆创建顺序释放；重复释放不重复扣减计数，分别计入重复释放被拒统计。
  - 成功/失败/重复关闭结束时均满足 `created == released`、`active == 0`；台账快照至少暴露各资源种类的创建数、解析成功数、活跃数、释放数、重复释放被拒数。
  - 释放回调报告失败时仍将该所有权标记为已接管并继续释放其余项，最终 `active == 0`、`created == released`，同时聚合记录失败资源身份和原因。

  运行 `cargo test -p rgui-window --test resource_ledger --all-features`，Expected: 失败。

- [x] **Step 2: 先写失败的指标与事件测试**

  在 `metrics_events.rs` 定义纯归一化断言：

  - 只暴露生命周期相关事件：尺寸、缩放、尺寸+缩放复合变化、零尺寸/恢复、原生关闭请求、致命错误；枚举中不存在 Pointer/Keyboard/Focus/IME/Text/Image/Render/Draw 事件。
  - 转换前校验物理尺寸可表示、缩放因子有限且大于零；`NaN`、无穷、零、负缩放返回 `InvalidConfiguration`/`Surface` 且不覆盖上一有效快照。
  - 物理尺寸、缩放因子和派生逻辑尺寸总在一次提交中一致发布；复合事件不暴露混合中间值，窗口和已绑定表面共享同一指标快照。
  - 零宽/零高/双零是合法非 panic 瞬态：不要求非零表面渲染目标，资源不泄漏；随后非零尺寸或新缩放恢复一致有效快照。

  运行 `cargo test -p rgui-window --test metrics_events --all-features`，Expected: 失败。

- [x] **Step 3: 实现最小资源和指标/事件模型**

  `ResourceLedger` 使用会话唯一 `session_id`、按种类递增且不复用代次、确定性 `BTreeMap`/`BTreeSet`（不依赖无序哈希遍历）和只读快照。`resolve` 先检查会话/种类/活跃性，再区分 `UnknownResource` 与 `StaleResource`。`release_best_effort` 逆创建顺序消费所有权并返回完整 `CleanupReport`。

  `metrics.rs` 以具名校验/派生纯函数生成不可变 `MetricSnapshot`；`event.rs` 用窄枚举表达生命周期事件。不得把可变窗口句柄、平台事件或绘制/输入对象放进平台无关事件。

  Expected: `resource_ledger` 与 `metrics_events` 全部转绿。

- [x] **Step 4: 运行聚焦回归**

  ```bash
  cargo test -p rgui-window --all-features
  ```

  Expected: 当前 crate 状态机、错误、资源和指标测试全部通过；无 `unsafe`、无真实时钟/线程/WindowServer 依赖。

## Task 4: 显式后端、适配器契约与单窗口会话编排（TDD）

**Files:**

- Create: `rgui-window/src/backend.rs`、`src/adapter.rs`、`src/session.rs`
- Create: `rgui-window/tests/backend_selection.rs`
- Modify: `rgui-window/src/lib.rs`

- [x] **Step 1: 先写失败的后端选择与失败清理测试**

  在 `backend_selection.rs` 断言：

  - 单窗口配置只接受显式 `BackendKind::Cpu` 或 `BackendKind::Gpu`；缺失选择返回 `InvalidConfiguration`，不存在 `Both` 或默认 CPU 分支。
  - 请求 GPU 且可用性探测为不可用时返回 `BackendUnavailable`，状态进入 `Failed` 或保持未进入 `Running` 的安全状态，已创建的事件循环/窗口/表面/后端资源全部逆序释放，绝不探测或使用 CPU 替代。
  - CPU 可用时成功进入 `Running`，后端选择在进入 `Running` 前完成；资源清单包含事件循环、窗口、表面和后端选择/可用性资源。
  - 启动每个资源阶段失败（事件循环、窗口、表面、后端）只清理此前已创建资源，后续未创建资源不产生虚假创建/释放记录。
  - 清理二次失败不掩盖根因：返回主错误与完整 `CleanupReport`，状态为 `Failed`，仍继续释放全部剩余所有权并满足活跃计数为 `0`。

  运行 `cargo test -p rgui-window --test backend_selection --all-features`，Expected: 因适配器/会话/后端接口尚未实现而失败。

- [x] **Step 2: 定义窄适配器与后端可用性契约**

  在 `adapter.rs` 定义单窗口适配器契约，职责仅为：创建事件循环/窗口/表面资源、查询或供应显式后端可用性、提交已校验指标变化、排空归一化生命周期事件、按句柄消费释放。签名使用 `Result<ResourceHandle, WindowError>` 或等价结果，不把原生窗口类型泄露给 `session.rs` 以外。在 `backend.rs` 定义 `BackendKind` 与可用性探测 trait/结果；`rgui-window` 不依赖 `rgui-graphics-cpu/gpu`。

  Expected: 会话只依赖平台无关 trait，测试和 macOS 适配器能实现同一契约。

- [x] **Step 3: 实现单窗口会话编排**

  `WindowSession<A>` 持有生命周期状态、`ResourceLedger`、适配器、只读快照、有序事件轨迹和互斥清理状态。公开操作至少覆盖启动、提交尺寸/缩放/复合/零尺寸指标、原生关闭、程序化关闭、确认停止、致命错误、排空事件与只读计数/轨迹查询。每个操作先验证状态转换，再执行副作用；失败路径只调用一次最佳努力清理并进入 `Failed`。`CloseRequested`/`Stopping` 重复关闭幂等，终态启动/恢复返回 `InvalidTransition`。

  Expected: `cargo test -p rgui-window --test backend_selection --all-features` 转绿，且所有失败路径断言 `active == 0`、`created == released`、无静默回退。

- [x] **Step 4: 复查终态和清理互斥**

  增加断言或单元测试：在 `Stopping` 嵌套触发关闭/失败事件不重入第二次清理；在 `Stopped`/`Failed` 后投递尺寸/关闭/错误不改变台账和快照；窗口表面快照在零尺寸和恢复时与台账同步。

  Expected: 聚焦测试全绿，清理次数恒为 1，重复关闭不增加释放计数。

## Task 5: 确定性脚本适配器、故障矩阵与逐项重放（TDD）

**Files:**

- Create: `rgui-window/src/scripted.rs`
- Create: `rgui-window/tests/scripted_session.rs`
- Modify: `rgui-window/src/lib.rs`

- [x] **Step 1: 先写失败的确定性脚本测试**

  在 `scripted_session.rs` 构造显式步骤脚本，覆盖：

  - 正常启动 `Starting→Running`，至少两次不同物理尺寸变化、缩放变化，零尺寸后非零恢复，重复关闭，`CloseRequested→Stopping→Stopped`，每个句柄只释放一次且计数守恒；
  - 在事件循环创建、窗口创建、表面创建、GPU 探测、事件处理、表面应用、清理阶段分别注入失败，断言稳定错误类别、终态/清理行为、根因链与计数；
  - 注入 GPU 不可用且确认脚本中无 CPU 回退步骤；
  - 在 `Starting`、`Running`、`CloseRequested`、`Stopping`、`Stopped`、`Failed` 注入重复关闭/终态后事件，断言幂等与无副作用；
  - 清理失败仍最佳努力释放其余句柄，聚合报告包含失败身份与已释放数量，最终 `active == 0`。

  Expected: 在 `scripted.rs` 未实现时测试失败。

- [x] **Step 2: 实现无外部环境依赖的脚本适配器**

  脚本适配器只消费调用方提供的确定性步骤序列：配置、启动成功/失败点、归一化尺寸/缩放步骤、关闭/致命错误步骤、清理成功/失败点和显式 GPU 可用性。禁止读取 `Instant`/`SystemTime`、启动线程、调用 `sleep`、访问 WindowServer 或依赖无序哈希迭代。每次分配句柄由会话确定生成，脚本记录只保存稳定值。

  Expected: 故障矩阵测试转绿，生产 `WindowSession` 与脚本适配器共享同一状态机/台账/归一化逻辑；禁止在会话内加入 `if scripted` 分支改变生产语义。

- [x] **Step 3: 双独立实例逐项重放**

  同一脚本分别驱动两个全新会话，逐项断言以下序列完全相等：状态转换、归一化事件、错误类别与清理聚合、资源句柄值与代次、窗口/表面快照、各资源计数和释放顺序。测试进程不创建真实窗口、不读取真实时钟。

  ```bash
  cargo test -p rgui-window --all-features
  ```

  Expected: 所有平台无关契约、状态转换、资源、指标、后端、故障注入和确定性重放测试通过。

## Task 6: 隔离的 macOS 真实窗口适配（TDD）

**Files:**

- Create: `platforms/rgui-platform-macos/Cargo.toml`、`src/lib.rs`、`src/macos.rs`、`src/translate.rs`
- Create: `platforms/rgui-platform-macos/tests/translation_contract.rs`
- Modify: workspace `Cargo.toml`、`Cargo.lock`

- [x] **Step 1: 先写失败的纯转换与隔离契约测试**

  在 `translation_contract.rs` 覆盖：

  - 物理尺寸 + 缩放映射为一致逻辑尺寸/快照，复合变化只提交最终一致快照，零尺寸瞬态不报错且可恢复；
  - 非法缩放/不可表示尺寸映射为稳定 `InvalidConfiguration`/`Surface`，不覆盖上一有效快照；
  - 平台关闭输入只归一化为一次 `CloseRequested`，平台致命错误保留源错误并映射 `EventLoop`/`PlatformInit`/`Surface`；
  - 非 macOS 条件编译路径存在固定 `UnsupportedPlatformOrEnvironment` 返回函数，且不暴露任何窗口库/AppKit 公共类型。

  运行 `cargo test -p rgui-platform-macos --all-features`，Expected: 在 crate 与转换函数未实现时失败。

- [x] **Step 2: 以精确锁定版本接入成熟库**

  仅按 Task 1 ADR 的结论，在 `[target.'cfg(target_os = "macos")'.dependencies]` 中声明精确稳定版本；非 macOS 不引入该库。实现 `translate.rs` 纯映射并保持窗口库类型私有。通过 `cargo tree -p rgui-platform-macos -e normal`、`cargo metadata` 和许可证检查验证版本、传递依赖及 Rust 1.85 兼容性，更新 `Cargo.lock`。

  Expected: 纯转换测试通过；workspace 中无直接 `unsafe`/FFI；非 macOS 平台依赖不会传递到其他 crate。

- [x] **Step 3: 实现真实单窗口驱动**

  在 `cfg(target_os = "macos")` 下实现一个主线程事件循环驱动：初始化失败/无 WindowServer 映射为 `UnsupportedPlatformOrEnvironment` 或 `PlatformInit`，不 panic；创建普通可调整大小单窗口并登记事件循环/窗口/表面/后端资源；通过成熟库公开的尺寸请求接口程序化产生至少两个不同尺寸阶段，等待实际归一化尺寸事件确认后再推进；通过成熟库公开的原生关闭路径触发 `CloseRequested`，随后执行唯一一次 `Stopping` 清理并确认 `Stopped`。若所选库没有可靠的原生关闭/尺寸事件接口，返回 Task 1 重新评估候选，不擅自添加 AppKit FFI。

  实现阶段超时（使用真实适配器内的单调截止时间，确定性脚本不引用时钟）；超时返回结构化错误，先完成最佳努力清理再非零退出。适配层不包含布局、组件、绘制、输入或 IME 逻辑。

  Expected: `cargo test -p rgui-platform-macos --all-features` 转绿；`cargo check -p rgui-platform-macos` 在 macOS 编译通过；`rgui-window` 公开 API 未出现窗口库类型。

- [x] **Step 4: 验证无环境/GPU 路径契约**

  平台驱动接受应用侧注入的 `BackendAvailability`：CPU 返回可用，GPU 由应用调用既有 `GpuRenderer::new()` 仅做可用性探测；探测失败必须返回 `BackendUnavailable`，已创建资源由 `WindowSession` 逆序清理，不自动改用 CPU。无可信窗口环境或初始化失败返回 `UnsupportedPlatformOrEnvironment`/`PlatformInit`，不生成成功产物。

  Expected: 失败语义由平台无关测试和后续真实冒烟共同验证，适配层没有 CPU/GPU 图形 crate 依赖。

## Task 7: 垂直切片单窗口冒烟 CLI 与离屏兼容（TDD）

**Files:**

- Modify: `apps/rgui-vertical-slice/Cargo.toml`、`src/main.rs`
- Create: `apps/rgui-vertical-slice/src/window_smoke.rs`
- Modify/Create tests: `apps/rgui-vertical-slice/src/main.rs` 的 `tests` 模块或 `apps/rgui-vertical-slice/tests/window_cli.rs`

- [x] **Step 1: 先写失败的 CLI 参数与兼容测试**

  保留以下既有离屏行为并由测试锁定：无参数默认 `Both`；`--backend cpu`、`--backend gpu`、`--backend both` 成功解析；缺失值、非法后端、未知参数、重复 `--backend` 返回用法错误/退出码 `2`。新冒烟语法为 `--window-smoke --backend cpu|gpu`，后端从命令行显式提供；`--window-smoke` 缺失后端、使用 `both`、与离屏语法重复或未知参数均拒绝。测试覆盖参数顺序和更新后的准确 `USAGE` 文本。

  Expected: 新测试因 `WindowSmoke` 模式尚未实现而失败；旧离屏测试仍定义兼容基线。

- [x] **Step 2: 实现应用入口与新冒烟模块**

  将参数解析建模为 `Invocation::{Offscreen(BackendChoice), WindowSmoke(WindowBackend)}`，离屏分支继续调用现有 `VerticalSlice`/CPU/GPU 渲染与 PNG 产物路径，不改变输出行为。窗口分支要求单一 `BackendKind`，调用 `rgui-platform-macos` 冒烟入口并注入应用侧 CPU/GPU 可用性探测：CPU 无需渲染即可用，GPU 仅用 `GpuRenderer::new()` 探测并在成功时立即释放探测对象；不得触发绘制或回退。平台 crate 在非 macOS 时返回 `UnsupportedPlatformOrEnvironment`。

  成功时把真实返回的报告序列化到 `artifacts/windows/macos-single-window-smoke.json`，包含实际命令行后端、窗口标题、初始/两次以上观察后的物理尺寸和缩放、归一化事件、状态轨迹、资源创建/释放/活跃计数和清理结果；禁止包含或宣称任何像素呈现/截图。报告只包含真实观察值。任何启动、平台、GPU、超时或清理错误打印结构化错误到 stderr，以非零退出码返回，不写成功 JSON。成功路径退出码为 `0`。

  Expected: CLI 参数/兼容测试全部通过，离屏 `cargo run -p rgui-vertical-slice -- --backend cpu|gpu|both` 行为与改动前一致。

- [x] **Step 3: 增加应用层失败退出测试**

  在可无真实窗口执行的测试中覆盖：非 macOS/不可用环境映射、GPU 探测不可用映射为 `BackendUnavailable` 且输出非零、成功报告不落盘的错误路径。真实 macOS 事件循环冒烟仅通过独立进程运行，不在普通 `cargo test` 中隐式弹出窗口。

  Expected: 应用参数、错误码、报告门控和既有 C01–C29 测试转绿；普通测试不依赖 WindowServer。

## Task 8: 依赖隔离审计与文档更新

**Files:**

- Modify: `tools/rgui-workspace-checks/tests/dependency_policy.rs`、`tests/runtime_dependencies.rs`
- Create: `tools/rgui-workspace-checks/tests/platform_dependency_policy.rs`
- Create: `docs/window-lifecycle-macos.md`
- Modify: `docs/architecture.md`、`docs/framework-blueprint.md`
- Verify: `docs/adr/0001-macos-window-event-loop-library.md`

- [x] **Step 1: 先扩展 workspace 依赖政策测试**

  `dependency_policy.rs` 锁定：`rgui-runtime` 直接正常依赖集合仍恰为 `{rgui-lang, rgui-graphics-core}`；组件不依赖 `rgui-runtime`、图形后端、`rgui-window`、`rgui-platform-macos` 或任何窗口库；`rgui-lang`、图形核心/CPU/GPU、组件、运行时和 `rgui-window` 的正常依赖闭包不含窗口库；只有 `rgui-platform-macos` 可依赖选定窗口库，`rgui-vertical-slice` 可组合 `rgui-window` 与 `rgui-platform-macos`；全 workspace 内部依赖图仍无环。

  `runtime_dependencies.rs` 继续禁止动态引擎/JIT/GC/宏解析器污染，并增加窗口库隔离断言。`platform_dependency_policy.rs` 验证选定窗口库精确版本与 ADR 一致、相关包 `rust_version` 不高于 1.85、许可证表达式属于经审查允许集合、无 AppKit/FFI 直接 workspace 依赖。

  运行 `cargo test -p rgui-workspace-checks`，Expected: 在依赖尚未接入时，新增隔离断言因缺少新 crate/依赖或窗口库归属而失败。

- [x] **Step 2: 完成 workspace 接线并复跑依赖测试**

  更新 workspace members/workspace dependencies 和应用依赖后，运行：

  ```bash
  cargo test -p rgui-workspace-checks
  cargo metadata --format-version 1 --no-deps
  cargo tree -p rgui-runtime -e normal
  cargo tree -p rgui-window -e normal
  cargo tree -p rgui-platform-macos -e normal
  ```

  Expected: 运行时直接依赖仍恰为两项；`rgui-window` 无平台/图形依赖；窗口库只出现在 `rgui-platform-macos` 的 macOS 目标闭包；全部政策测试通过。

- [x] **Step 3: 编写生命周期与架构文档**

  `docs/window-lifecycle-macos.md` 记录：状态转换表、幂等/终态规则、全部错误类别与清理聚合、资源句柄/台账/逆序释放、指标原子快照与零尺寸、仅生命周期事件、显式 CPU/GPU 与禁止回退、脚本适配器确定性语义、macOS 边界/`cfg`、冒烟 CLI、成功/失败产物与明确非目标。`docs/architecture.md` 增加新 crate 和单向依赖图；`docs/framework-blueprint.md` 只按本次实际验证更新 M1-D1 成熟度，明确 M1-D2–D4 尚未交付。

  Expected: 文档与 ADR、规格、代码边界逐项一致，无“已呈现/已输入/已完成 M1”这类越界声明。

- [x] **Step 4: 审计 `unsafe`、许可证与依赖安全**

  执行源码/Cargo lint 审计确认新 crate 均继承 `unsafe_code = "deny"`，workspace 自有源码无新增 `unsafe` 块/impl/FFI。检查锁文件与依赖闭包许可证，并尝试项目可用的 `cargo deny check licenses advisories bans sources` 与 `cargo audit`；若工具未安装，记录真实原因，并以 `platform_dependency_policy.rs` 的 metadata/MSRV/许可证断言作为可重复本地门禁，不伪称工具已运行。

  Expected: 所有可运行的依赖/许可证/unsafe 检查通过；任何不可用工具在 `docs/verification.md` 如实记录。

## Task 9: ECC 审查、全量门禁、真实 macOS 冒烟与交付归档

**Files:**

- Create/Modify: 三个 `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-*.md`
- Modify: `docs/verification.md`、`openspec/changes/single-window-lifecycle-macos-adaptation/tasks.md`
- Generate: `artifacts/windows/macos-single-window-smoke.json`
- Gate state: `.codex/delivery-state.json`（仅通过 Delivery Conductor 脚本记录）

- [x] **Step 1: 执行 ECC Rust 专项审查与安全审查并修复发现**

  按已加载的 `rust-patterns`、`rust-testing` 和 `security-review` 检查状态机纯性、错误传播、资源所有权/清理、平台边界、CLI 输入校验、路径/JSON/超时处理和依赖风险。每个发现写入对应 review 文档，包含复现证据、修复、复验命令和结论；修复后重跑受影响聚焦测试。

  Expected: 两个审查文档记录真实结论，所有阻塞/高风险发现已关闭或如实保留并阻止交付。

- [x] **Step 2: 运行全量静态与测试门禁**

  ```bash
  openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets --all-features -- -D warnings
  cargo test --workspace --all-features
  cargo test -p rgui-workspace-checks
  cargo run -p rgui-vertical-slice -- --backend cpu
  cargo run -p rgui-vertical-slice -- --backend gpu
  cargo run -p rgui-vertical-slice -- --backend both
  scripts/check-target-size.sh
  git diff --check
  ```

  Expected: OpenSpec 严格校验、格式、Clippy、全量测试、workspace checks 和既有离屏行为全部通过；目标目录不超 5 GB（若超限按约定执行 `cargo clean` 后重建并复验）；`git diff --check` 无错误。逐项记录真实退出码，GPU 离屏既有“不可用提示”行为保持不变，不把不可用写成 GPU 渲染成功。

- [x] **Step 3: 运行真实 macOS 单窗口冒烟**

  在当前具备真实 WindowServer 的 macOS 图形会话中运行：

  ```bash
  cargo run -p rgui-vertical-slice -- --window-smoke --backend cpu
  ```

  Expected: 真实进程退出码 `0`；stderr/stdout 与 `artifacts/windows/macos-single-window-smoke.json` 证明实际创建单一可调整大小窗口，观察到至少两个不同的非零物理尺寸/缩放快照，收到原生关闭触发的 `CloseRequested`，轨迹包含 `Starting→Running→CloseRequested→Stopping→Stopped`，最终资源 `created == released`、`active == 0`、每个句柄只释放一次。不得生成或伪造呈现截图。

  再运行：

  ```bash
  cargo run -p rgui-vertical-slice -- --window-smoke --backend gpu
  ```

  Expected: 若 GPU 可用则同样以真实事件循环完成并记录成功计数；若不可用则进程必须非零退出、输出 `BackendUnavailable`、完成清理且不写成功 JSON，绝不改用 CPU。核验无 WindowServer/超时分支的代码与结构化错误，并用可控失败测试验证；不得声称已在无环境机器上运行成功。

- [x] **Step 4: 更新验证与一致性证据**

  将上述每条命令、退出码、关键输出、产物路径、GPU/工具可用性事实和审查结论写入 `docs/verification.md`。对照已批准 OpenSpec 逐条规定，写一致性复核文档；确认实现、测试、CLI、文档和报告都不超出 `M1-D1`。只把已通过且证据充分的任务在 `tasks.md` 中勾选，不改写需求语义。

  Expected: 验证文档无未经验证的“通过/完成”声明；一致性文档确认全部规格场景、边界、错误类别、状态转换、资源守恒、实窗冒烟和文档证据相互吻合。

- [x] **Step 5: 通过 Delivery Conductor 门禁并完成交付审批/归档**

  使用 Delivery Conductor 脚本登记计划/审查/验证/一致性证据，运行 `gate.py --all` 确认 `plan_approved`、`reviewed`、`verified`、`consistency_verified` 等前置门禁通过；请求 `delivery_approved` 的明确用户批准，只有收到对应令牌后才记录批准。随后仅在所有验证证据有效时同步/归档 OpenSpec，更新 `tasks.md` 最终状态，复跑严格校验与关键门禁，确认 `archived` 后完成。

  Expected: 全部交付门禁为真且归档成功；最终回复列出实际执行的验证命令及结果，并在全部完成时原样输出一行 `DELIVERABLE_DONE: M1-D1`。
