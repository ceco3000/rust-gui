# M1-D1 单窗口生命周期与 macOS 实窗适配一致性复核

- 日期：2027-01-02
- 交付物：`P1/M1` / `M1-D1`
- Change：`single-window-lifecycle-macos-adaptation`
- 复核依据：已批准的 `proposal.md`、`design.md`、`specs/single-window-lifecycle-macos/spec.md` 与 Superpowers 计划，ECC 审查报告、安全审查报告、`docs/verification.md` 第 39 节、当前源码与真实命令产物
- 结论：需求、设计、任务、实现、测试、CLI、文档、审查与验证证据一致，开放发现 `0`

## 1. 规格、计划与实现一致性

- **生命周期与关闭语义**：delta spec 要求的 `Starting → Running → CloseRequested → Stopping → Stopped/Failed` 状态机、终态不可重启、重复关闭幂等、非法转换无副作用，与 `rgui-window/src/lifecycle.rs`、`rgui-window/src/session.rs` 及 `error_contract`/`backend_selection`/workspace 回归测试一致。
- **结构化错误与显式后端**：规格要求的十类公开错误、source/根因链、清理失败聚合，和显式 `Cpu`/`Gpu` 选择、缺失配置拒绝、GPU 不可用返回 `BackendUnavailable` 且不静默回退 CPU，与 `rgui-window/src/error.rs`、`rgui-window/src/backend.rs`、`rgui-window/src/session.rs` 及专项测试一致。
- **资源与事件**：稳定且会话隔离的资源句柄、逆序 best-effort 释放、`created == released` 与 `active == 0` 守恒、零尺寸瞬态恢复、原子指标快照及仅生命周期事件，与 `resource.rs`、`metrics.rs`、`event.rs`、`scripted.rs` 和测试事实一致；事件面未包含输入、IME、文本、图片或绘制事件。
- **确定性适配器与 macOS 实窗层**：`ScriptedAdapter`/`ScriptedScript` 的确定性回放与故障注入，和 `rgui-platform-macos` 的私有 `objc2`/AppKit 边界、真实单窗口创建、有界事件泵、两次尺寸变化与缩放观测、原生关闭归一及逆序清理，与规格及 ECC/安全审查一致。
- **CLI 与产物**：`rgui-vertical-slice` 保留既有离屏 `--backend cpu|gpu|both` 及 PNG 行为，并新增显式 `--window-smoke --backend cpu|gpu`；CLI 参数/失败路径测试、CPU/GPU 离屏与实窗冒烟日志、原子写失败清理和成功产物均与设计/计划一致。
- **范围边界**：未实现 `M1-D2`–`M1-D4` 或主计划「明确不做」/§7 排除项；未加入像素呈现、输入/IME、剪贴板、对话框、多窗口、多显示器、菜单/托盘或其他平台。`GpuRenderer` 仍仅离屏渲染，不创建窗口表面。
- **任务完成状态**：`openspec/changes/single-window-lifecycle-macos-adaptation/tasks.md` 为 `34/34` 已勾选、`0` 未勾选；`docs/superpowers/plans/2027-01-02-single-window-lifecycle-macos-adaptation.md` 为 `35/35` 已勾选、`0` 未勾选，顶部执行状态为“实现、审查、验证与一致性复核已完成，等待最终交付审批。”

## 2. 工作区、依赖与安全边界

- `cargo metadata --no-deps --format-version 1` 实测 workspace 共 `13` 个 members：`rgui-macros`、`rgui-lang`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-runtime`、`rgui-window`、`platforms/rgui-platform-macos`、`components/rgui-component-panel`、`components/rgui-component-button`、`components/rgui-component-counter-card`、`apps/rgui-vertical-slice`、`tools/rgui-workspace-checks`；与 `Cargo.toml`、架构文档和蓝图一致。
- `rgui-runtime` 直接正常依赖仍恰为 `rgui-lang` 与 `rgui-graphics-core`；`rgui-window` 无直接正常依赖；平台依赖仅出现在 `rgui-platform-macos`（`rgui-window`、`objc2`、`objc2-app-kit`、`objc2-foundation`）及显式组合它的应用入口。
- workspace 保持 `unsafe_code = "deny"`；对 `rgui-window`、`platforms/rgui-platform-macos`、`apps/rgui-vertical-slice` 的 `\bunsafe\b|extern\s+"C"` 扫描无匹配，未发现新增 `unsafe` 或直接 FFI 声明；原生类型未进入平台无关 API。
- `rgui-workspace-checks` 的拓扑、运行期依赖、平台依赖策略、MSRV 与许可证守卫均通过；ADR `docs/adr/0001-macos-window-event-loop-library.md` 与实现采用的安全绑定一致。

## 3. 实窗产物与证据真实性

- `/tmp/rgui-m1d1-verified-window-smoke-cpu.log` 与 `/tmp/rgui-m1d1-verified-window-smoke-gpu.log` 均记录退出码 `0`，且均输出 `state=Stopped resources=4/4 active=0 artifact=artifacts/windows/macos-single-window-smoke.json`。
- 当前产物 `artifacts/windows/macos-single-window-smoke.json` 来自最后一次 GPU 冒烟：`backend = "gpu"`、状态轨迹 `Starting → Running → CloseRequested → Stopping → Stopped`、初始 `640×420 @ 2.0`、两次缩放后 `800×520 @ 2.0` 与 `1024×640 @ 2.0`、资源 `created = 4` / `released = 4` / `active = 0` / 重复释放拒绝 `0`、释放顺序 `Backend → Surface → Window → EventLoop`、`cleanup_invocations = 1`、`cleanup_succeeded = true`。
- 产物明确记录 `pixels_presented = false` 与 `screenshot = null`，对 `"pixels_presented"\s*:\s*true` 的检查无匹配；实现、审查、架构、蓝图与验证文档均未把冒烟描述为像素呈现或截图，也未提前宣称 `M1-D2`–`M1-D4` 能力。

## 4. 验证与文档一致性

- 实现/审查阶段完整门禁事实与 `docs/verification.md` 第 39.1 节一致：`cargo fmt --all -- --check` 退出 `0`；`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出 `0`（仅既有 `block v0.1.6` future-incompatibility 提示）；`cargo test --workspace --all-features` 退出 `0`（`215` 组、`904 passed / 0 failed / 0 ignored`）；`cargo test -p rgui-workspace-checks --all-features` 退出 `0`（`13` 组、`34 passed`）；`error_contract` `4 passed`、`backend_selection` `9 passed`、`rgui-platform-macos` `6 + 7 passed`；OpenSpec 活动变更严格校验退出 `0`；离屏 CPU/GPU/both 与实窗 CPU/GPU 冒烟均退出 `0`；`git diff --check` 退出 `0`；目标目录 `3.43 GiB（3682107392 bytes）` 未超限。
- 文档回填后复跑：`cargo test -p rgui-workspace-checks --all-features` 退出 `0`（`13` 组、`34 passed / 0 failed / 0 ignored`，`/tmp/rgui-m1d1-consistency-workspace-checks.log`）；`git diff --check` 退出 `0`（`/tmp/rgui-m1d1-consistency-git-diff-check.log`）；`openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive` 退出 `0` 并输出 `Change 'single-window-lifecycle-macos-adaptation' is valid`（`/tmp/rgui-m1d1-consistency-openspec-validate.log`）；`rg -n -- '^\s*- \[ \]' docs/superpowers/plans openspec/changes` 无输出，`rg` 退出 `1` 表示未勾选项 `0`，不是验证失败。
- 蓝图与架构既有文档守卫字符串全部保留；蓝图已更新为 `13` 个 workspace package，并如实区分“已有单窗口生命周期/macOS 实窗冒烟”和“仍缺像素呈现、输入/IME、完整事件循环、多窗口等”；`docs/architecture.md` 与 `docs/window-lifecycle-macos.md` 的依赖、CLI、产物和边界说明同一口径。
- ECC 审查与安全审查报告均位于 `docs/superpowers/reviews/`，开放发现 `0`、`findings_resolved = true`、`security_checked = true`；本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 或无障碍检查。

## 5. 既有警告、失败项与门禁边界

- `cargo audit --no-fetch --stale` 退出 `0`，仍报告既有 `paste 1.0.15` 的 `RUSTSEC-2024-0436` unmaintained 警告；依赖链 `paste → metal → wgpu-hal → wgpu → rgui-graphics-gpu`，并非本次 macOS 适配新增依赖。该事实已如实披露，未伪报为“无警告”。
- `cargo deny check` 退出 `5`，日志 `/tmp/rgui-m1d1-verify-20270102/cargo_deny.log` 末尾为 `advisories FAILED, bans ok, licenses FAILED, sources ok`，原因是既有 `paste` advisory 与仓库尚无可用 `deny.toml` allowlist；本报告与验证文档均未将其记录为通过。
- 既有 `block v0.1.6` future-incompatibility 警告继续存在并已披露，不归因于新增 `M1-D1` 代码。
- 本次仅登记 `consistency_audit` 并推进到 `consistency_verified`；未请求、模拟或记录 `delivery_approved`，未同步主规格、未归档 OpenSpec、未创建分支、未提交、未推送。

reviewer = ecc
open_findings = 0
findings_resolved = true
security_checked = true
a11y_checked = false
