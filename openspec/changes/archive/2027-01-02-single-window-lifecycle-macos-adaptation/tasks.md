# Tasks: M1-D1 单窗口生命周期与 macOS 实窗适配

> 约束：仅交付 M1-D1；不得实现 M1-D2–M1-D4、输入/IME、文本/图片、像素绘制或 §7 排除项。T2 阶段先完成规格门禁与计划审批，再编辑实现源码。

## 0. 规格与门禁

- [x] 0.1 运行 `openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive`，保存校验结果。
- [x] 0.2 确认 `proposal.md`、`design.md`、`specs/single-window-lifecycle-macos/spec.md` 与本任务清单齐备，登记 `spec_artifacts`。
- [x] 0.3 通过 `delivery-conductor` 请求并取得用户对 `spec_approved` 的明确批准。

## 1. 计划与成熟库评估

- [x] 1.1 编写 Superpowers 实现计划，拆分平台无关生命周期核心、确定性测试适配器、macOS 适配层、竖切入口与验证证据。
- [x] 1.2 核对 `docs/development-master-plan.md`、`docs/development-plan.md` 与 OpenSpec 边界，确认不扩展到后续交付物或排除清单。
- [x] 1.3 调研成熟 Rust 窗口/事件循环库（至少候选 `winit` 及可行替代项），记录维护活跃度、使用面、文档、许可证、MSRV 与架构契合度。
- [x] 1.4 形成 ADR：优先采用成熟库封装；若确需直接 FFI/`unsafe`，记录独立 ADR、最小边界及 workspace `unsafe_code = "deny"` 的 scoped 例外审批需求。
- [x] 1.5 登记 `plan_artifacts`，通过 `plan_ready`，请求并取得用户对 `plan_approved` 的明确批准。

## 2. 平台无关生命周期核心（TDD）

- [x] 2.1 先编写失败测试：覆盖 `Starting → Running → CloseRequested → Stopping → Stopped`、启动失败进入 `Failed`、终态不可重启、关闭幂等及非法转换无副作用。
- [x] 2.2 定义并测试结构化错误模型：`InvalidConfiguration`、`InvalidTransition`、`PlatformInit`、`EventLoop`、`Surface`、`BackendUnavailable`、`UnknownResource`、`StaleResource`、`Cleanup`、`UnsupportedPlatformOrEnvironment`。
- [x] 2.3 实现显式 `Cpu`/`Gpu` 后端选择：进入 `Running` 前必须确定；后端不可用时返回 `BackendUnavailable` 并完整清理，禁止静默降级。
- [x] 2.4 实现稳定且不复用的资源句柄与资源账本：记录窗口、事件循环、表面等所有权与创建/释放顺序，逆序释放，断言 `created == released` 且 `active == 0`。
- [x] 2.5 实现仅覆盖生命周期相关事件的平台无关契约：窗口/表面 resize、scale、零尺寸瞬态与恢复、close request、fatal error；不加入输入、IME、文本、图片或绘制事件。
- [x] 2.6 保持 `rgui-runtime` 既有依赖和边界不变；组件不得依赖运行时、具体渲染后端或平台层；保持 workspace 无 `unsafe`。

## 3. 确定性测试适配器与故障注入

- [x] 3.1 编写失败测试：脚本化事件与注入失败可重复回放，不依赖真实时钟、线程、sleep 或 WindowServer。
- [x] 3.2 覆盖平台初始化失败、事件循环错误、表面创建/调整失败、GPU 不可用、清理失败等路径，验证正确终态、错误返回及资源守恒。
- [x] 3.3 覆盖重复 close、close 过程中事件、零尺寸 resize 后恢复和终态后事件；验证无重复释放、无非法状态写入。
- [x] 3.4 验证测试适配器与真实适配层共享同一套平台无关契约，不通过测试专用分支改变生产语义。

## 4. macOS 实窗适配层（TDD）

- [x] 4.1 先编写 macOS 适配层可测试部分的失败测试/契约测试，再实现隔离的 `rgui-platform-macos` 适配 crate 或经计划确认的等价边界。
- [x] 4.2 用成熟窗口/事件循环库完成 macOS 单窗口创建、事件循环驱动、resize、scale、close request 与有序清理。
- [x] 4.3 将平台错误映射为结构化错误；确保非 macOS 或不可用环境返回明确错误而非 panic 或伪降级。
- [x] 4.4 验证 CPU/GPU 显式选择与释放语义；GPU 不可用时不回退 CPU，并释放已创建资源。
- [x] 4.5 在 macOS 真实窗口环境中运行竖切入口：启动窗口、调整尺寸、请求关闭、正常退出码 `0`，保存可核验日志/截图或录屏证据；不得伪造渲染截图，不宣称 M1-D2 能力。

## 5. 竖切入口、兼容性与依赖审计

- [x] 5.1 扩展现有 `rgui-vertical-slice` 入口以驱动单窗口生命周期；保留现有离屏 `--backend cpu|gpu|both` 行为不回退。
- [x] 5.2 为新增平台依赖通过现有 `rgui-workspace-checks`、许可证检查与必要的 `cargo deny`/`cargo audit`；记录结果。
- [x] 5.3 更新必要文档（架构边界、macOS 适配 ADR、运行/验证说明）；不扩大需求范围。

## 6. 审查、验证与交付

- [x] 6.1 执行 ECC Rust 专项审查与 `security-review`，修复发现的问题并记录结论。
- [x] 6.2 执行 `cargo fmt --check`。
- [x] 6.3 执行 `cargo clippy --all-targets --all-features -- -D warnings`。
- [x] 6.4 执行 `cargo test --all-features`（含新增生命周期、确定性适配器与契约测试）。
- [x] 6.5 执行项目 workspace checks、依赖/许可证审计及 `scripts/check-target-size.sh`，记录结果；超限时按约定 `cargo clean` 后复查。
- [x] 6.6 汇总 macOS 实窗冒烟证据（启动、resize、close、退出码与资源守恒日志），确认不含超出 M1-D1 的能力声明。
- [x] 6.7 更新本文件全部任务状态与 OpenSpec 验证证据，完成 `consistency_verified`、`review_approved`、`delivery_approved` 等门禁。
- [x] 6.8 仅在所有验收标准与门禁通过后同步/归档变更，并确认最终回复包含 `DELIVERABLE_DONE: M1-D1`。
