# 单窗口生命周期与 macOS 实窗适配 ECC 审查报告

- 日期：2027-01-02
- Reviewer：`ECC rust-patterns + rust-testing + security-review`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：`P1/M1` 的 `M1-D1` 单窗口生命周期、结构化错误、资源台账、指标/事件契约、确定性脚本适配器、隔离的 macOS 实窗适配层、显式 CPU/GPU 后端选择与既有垂直切片实窗冒烟入口
- 审查依据：已批准的 `single-window-lifecycle-macos-adaptation` 提案、设计、delta spec 与 Superpowers 计划，仓库 `AGENTS.md`，以及 ECC `rust-patterns`、`rust-testing`、`security-review`

## 1. 审查范围

- `rgui-window`：`lifecycle.rs` 显式状态机与非法转换拒绝，`error.rs` 结构化错误及清理聚合，`resource.rs` 稳定句柄与台账，`metrics.rs` 指标原子发布，`event.rs` 仅包含生命周期事件，`backend.rs` 显式 CPU/GPU 选择，`adapter.rs` 平台无关适配接口，`scripted.rs` 无真实时钟/线程的确定性重放，`session.rs` 单窗口编排。
- `platforms/rgui-platform-macos`：通过 ADR 选定的安全 `objc2`/AppKit 绑定实现普通单窗口创建、事件循环驱动、尺寸/缩放观测、两次尺寸变化、原生关闭归一化与逆序资源释放；原生类型保持私有，不进入平台无关公开 API。
- `apps/rgui-vertical-slice`：保留既有离屏 `--backend cpu|gpu|both` 行为，新增显式 `--window-smoke` 入口与可核验 JSON 产物；不把生命周期占位表面解释为已绘制像素。
- 依赖与边界守卫：`tools/rgui-workspace-checks` 的平台依赖政策、运行期依赖闭包、MSRV 与许可证断言；`docs/adr/0001-macos-window-event-loop-library.md` 的成熟库选择记录。
- 范围边界：仅审查 `M1-D1`；未引入 `M1-D2` 的文本/字体/图片/CPU/GPU 表面呈现、`M1-D3` 的指针/键盘/焦点/IME、`M1-D4` 的端到端状态演示或截图，也未扩展到 Windows/Linux、多窗口、多显示器、全屏、菜单、托盘、剪贴板、拖放或文件对话框。

## 2. 审查发现与修复

- **F-01（已修复）清理失败不应遮蔽主错误的根因**：`WindowError::cleanup(Some(primary), report)` 现在保存主错误的根因快照，`source()` 不再在外层错误缺少 source 时回退到清理失败链；无主错误时仍可从清理失败取得根因。`cleanup_report` 内部使用 `Option<Box<CleanupReport>>` 以控制错误类型体积，公开 `cleanup_report() -> Option<&CleanupReport>` 契约保持不变。`rgui-window/tests/error_contract.rs::cleanup_without_primary_source_keeps_cleanup_source_out_of_root_cause` 覆盖该回归。
- **F-02（已修复）多个会话不得共享同一资源台账命名空间**：`WindowAdapter` 增加带默认值的 `session_id()` 契约，`WindowSession::new` 使用适配器提供的身份创建 `ResourceLedger`；脚本适配器保持固定默认值以保证确定性重放，`MacosAdapter` 使用进程内 `AtomicU64` 生成唯一身份。`rgui-window/tests/backend_selection.rs::sessions_use_adapter_identity_and_keep_handle_namespaces_disjoint` 覆盖跨会话句柄隔离，macOS 适配层另以单元测试验证进程内 ID 不复用。
- **F-03（已修复）macOS 窗口初始化失败必须完全回滚**：`create_window` 先构造本地 `PendingNativeWindow`，仅当事件循环泵送、指标观测和 `record_observed` 全部成功后才提交到适配器字段；显示后任一步失败均调用 `orderOut(None)` 并保持 `self.window` 与 `self.view_controller` 未写入。`complete_pending` 的失败回滚、成功提交及会话 ID 唯一性由 `rgui-platform-macos/src/macos.rs` 单元测试覆盖。
- **开放发现项：0**。上述发现均已修复并有回归测试；未发现遗留的 `M1-D1` 代码开放项。

## 3. 契约、边界与兼容性复核

- 生命周期状态与关闭语义符合规格：正常路径为 `Starting → Running → CloseRequested → Stopping → Stopped`，非法转换不产生副作用，重复关闭幂等，`Stopped`/`Failed` 为不可重启终态。
- 资源句柄按会话、资源种类与代次区分且不复用；台账按逆创建顺序释放，部分启动失败只清理已创建资源，释放回调失败仍继续最佳努力清理，并保持创建/释放计数守恒与失败聚合。
- 指标在单次提交中发布一致的物理尺寸、缩放因子与逻辑尺寸；非法指标不覆盖上一有效快照，零尺寸瞬态可恢复；事件枚举不含输入、IME、文本、图片或绘制事件。
- CPU/GPU 必须在进入运行态前显式确定；GPU 不可用返回结构化 `BackendUnavailable` 并清理已创建资源，绝不静默回退 CPU。
- macOS 适配层的原生对象、事件循环与错误映射均被封装在独立 crate 中；`rgui-window` 无平台/窗口库依赖，`rgui-runtime` 的直接正常依赖仍恰为 `rgui-lang` 与 `rgui-graphics-core`。
- `M1-D1` 仅验证真实窗口生命周期与指标/关闭事件；成功产物明确标记 `pixels_presented: false`、`screenshot: null`，未伪造呈现截图或宣称后续交付物能力。

## 4. 实际验证结果

- `cargo fmt --all && cargo fmt --all -- --check`：通过（退出码 `0`）。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：通过（退出码 `0`）。
- 聚焦回归：`cargo test -p rgui-window --test error_contract --all-features`、`cargo test -p rgui-window --test backend_selection --all-features`、`cargo test -p rgui-platform-macos --all-features`：全部通过。
- 工作区测试与策略检查：`cargo test --workspace --all-features`、`cargo test -p rgui-workspace-checks --all-features`：全部通过。
- OpenSpec 严格校验：`openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive`：通过。
- 既有离屏入口：`cargo run -p rgui-vertical-slice -- --backend cpu|gpu|both`：全部通过，未回退既有行为。
- 真实 macOS 窗口冒烟：`cargo run -p rgui-vertical-slice -- --window-smoke --backend cpu` 与 `--backend gpu` 均成功；输出 `window smoke succeeded: backend=cpu state=Stopped resources=4/4 active=0` 与对应 GPU 结果，产物位于 `artifacts/windows/macos-single-window-smoke.json`。
- 仓库卫生：`git diff --check` 通过；`scripts/check-target-size.sh` 通过，`target` 约 `3.43 GiB`，低于 `4.66 GiB` 限额。
- 已知基线限制（非 `M1-D1` 新增开放发现项）：存在既有 `block v0.1.6` future-incompatibility 警告；离线 `cargo audit --no-fetch --stale` 退出码 `0` 但仍报告既有传递依赖 `paste 1.0.15` 的 `RUSTSEC-2024-0436` unmaintained 提示；`cargo deny check` 因仓库未配置可接受的项目 allowlist 且包含该既有 advisory 而退出码 `5`，未将其宣称为通过，留待后续质量门禁按约束处置。

## 5. 审查结论

`findings_resolved = true`，`security_checked = true`，`a11y_checked = false`（本交付物无 UI 页面、组件或可访问交互验收），`open_findings = 0`。实现、测试、架构边界与证据只覆盖 `M1-D1`，满足 `reviewed` 门禁条件；本次仅推进到 `REVIEWED`，不宣称后续门禁或 `DELIVERABLE_DONE`。
