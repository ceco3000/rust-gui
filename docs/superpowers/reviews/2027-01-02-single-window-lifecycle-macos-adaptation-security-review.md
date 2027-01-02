# 单窗口生命周期与 macOS 实窗适配安全审查报告

- 日期：2027-01-02
- Reviewer：`ECC security-review + rust-patterns`
- `Route: T2 | OpenSpec + Superpowers + ECC/Rust`
- 审查范围：`M1-D1` 的 Rust 所有权/生命周期边界、资源清理、平台 FFI 隔离、依赖/许可证边界、后端选择、超时限制与 macOS 冒烟证据完整性
- 审查依据：已批准的 `single-window-lifecycle-macos-adaptation` 设计/规格/计划、ADR `0001-macos-window-event-loop-library.md`、workspace lint 与 `rgui-workspace-checks`

## 1. 安全红线与平台隔离

- **无 `unsafe` 扩散**：workspace 继续启用 `[workspace.lints.rust] unsafe_code = "deny"`；对 `rgui-window`、`platforms/rgui-platform-macos` 与 `apps/rgui-vertical-slice` 的源码扫描未发现 `unsafe` 块、`unsafe fn`、`unsafe impl` 或直接 `extern "C"` 声明。
- **无新增直接 FFI**：macOS 原生窗口/事件循环通过 ADR 选定的安全 Rust 封装 `objc2`/`objc2-app-kit` 使用；原生 AppKit 类型仅存在于 `rgui-platform-macos` 私有实现，不泄漏到 `rgui-window` 的公开契约或上层运行时。
- **依赖边界可执行校验**：`rgui-window` 无直接外部依赖；`rgui-runtime` 的直接正常依赖保持恰为 `rgui-lang` 与 `rgui-graphics-core`；窗口/平台库依赖只允许存在于 macOS 适配边界及显式组合它们的应用入口。`rgui-workspace-checks` 的 `platform_dependency_policy` 对依赖闭包、固定版本、许可证 allowlist 与 MSRV 进行断言并通过。
- **成熟库选择可追溯**：ADR 记录 `winit`、`tao`、直接 AppKit/FFI 与 `objc2` 的维护活跃度、使用面、许可证、MSRV 和架构契合度，并说明采用精确版本 `objc2 = 0.6.5`、`objc2-app-kit/foundation/core-foundation = 0.3.2` 的理由；未引入预发布或超出 workspace MSRV 的版本。

## 2. 生命周期与失败路径安全

- **有界执行**：macOS 适配器对整次单窗口冒烟设置 `TOTAL_TIMEOUT = 5s`，事件泵送受 `MAX_PUMP_ITERATIONS = 512`、`PUMP_SLICE = 20ms`、`MAX_DRAIN_CALLS = 4` 约束；超时返回结构化 `EventLoop` 错误，不无限等待。
- **创建事务化回滚**：原生窗口先以 `PendingNativeWindow` 本地持有，显示、泵送、指标观测与记录全部成功后才提交到适配器字段；任一显示后步骤失败执行 `orderOut(None)` 回滚，避免半初始化窗口残留或被误认为已提交。
- **清理覆盖与错误保真**：资源台账逆创建顺序释放，释放失败仍继续清理剩余资源并记录失败身份、原因与已释放数量；主错误根因不会被次生清理错误覆盖，无主错误时才回退到清理失败链。扫描未发现正常失败路径依赖 `panic!` 或 `unwrap()` 代替结构化错误。
- **后端选择不可静默降级**：CPU/GPU 必须在启动前显式选择；GPU 不可用返回 `BackendUnavailable`，清理已创建的 Surface/Window/EventLoop 后进入失败终态，不改用 CPU；窗口冒烟要求显式单一后端，重复/缺失标志由 CLI 测试拒绝。
- **最小事件面**：平台无关事件仅覆盖生命周期相关变更，不包含输入、IME、文本、图片、绘制或渲染对象，未提前扩大 `M1-D1` 的攻击面。

## 3. 证据完整性与范围安全

- **不伪造呈现证据**：`M1-D1` 不实现像素表面绘制或截图；冒烟产物明确记录 `pixels_presented: false`、`screenshot: null`，且报告与输出均未宣称 CPU/GPU 画面呈现、输入或 IME 能力。
- **真实窗口结果可核验**：真实 macOS 窗口冒烟均完成两次尺寸变化与原生关闭，清理计数为 `created=4`、`released=4`、`active=0`，释放顺序为 `Backend → Surface → Window → EventLoop`，状态轨迹止于 `Stopped`。
- **范围隔离**：未实现 `M1-D2`–`M1-D4` 或主计划排除项（Windows/Linux、多窗口、多显示器、全屏、菜单、托盘、剪贴板、拖放、文件对话框），不存在借实窗适配夹带后续能力的风险。

## 4. 实际安全验证与依赖审计事实

- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：通过（退出码 `0`）。
- `cargo test -p rgui-workspace-checks --all-features`：通过，覆盖平台依赖隔离、运行期依赖闭包、固定版本、MSRV 与许可证策略。
- `cargo test -p rgui-window --all-features`、`cargo test -p rgui-platform-macos --all-features`、`cargo test --workspace --all-features`：通过，覆盖错误链保留、跨会话句柄隔离、窗口创建回滚、资源守恒与无静默 CPU 回退。
- `cargo run -p rgui-vertical-slice -- --window-smoke --backend cpu|gpu`：真实窗口均成功并输出 `state=Stopped resources=4/4 active=0`。
- 已知基线依赖事实：`cargo audit --no-fetch --stale` 退出码 `0`，但仍报告 `paste 1.0.15` 的 `RUSTSEC-2024-0436` unmaintained 提示；依赖链为既有 `paste → metal → wgpu-hal → wgpu → rgui-graphics-gpu`，不由新增 macOS 适配依赖引入。`cargo deny check` 因仓库尚无项目 `deny.toml` 可接受 allowlist 且含该既有 advisory 而退出码 `5`，本报告不将其记为通过。另有既有 `block v0.1.6` future-incompatibility 警告。

## 5. 安全结论

未发现需要阻断 `M1-D1` 的新增安全缺陷，`security_checked = true`、`findings_resolved = true`、`open_findings = 0`。既有第三方依赖提示与 `cargo deny` 未配置事实已如实披露，属于后续质量门禁的基线处置项，不伪报为通过；本次仅满足 `reviewed` 门禁。
