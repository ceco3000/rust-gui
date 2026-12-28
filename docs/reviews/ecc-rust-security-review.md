# ECC Rust 安全与架构审查报告

- 审查日期：`2026-12-28`
- Reviewer：`ecc-rust`
- Route：`T3 | OpenSpec + Superpowers + ECC/Rust`
- 审查结论：`findings_resolved = true`，`security_checked = true`，`open findings = 0`
- 审查范围：workspace 全部生产源码、全部 Cargo manifest、运行期依赖闭包、CPU/GPU 后端、垂直切片 CLI、PNG 写出、组件包边界与组件依赖 DAG
- 当前基线：`HEAD = 155cf26de62ff55ab512598be28fcb7032ef6669`；尚未提交、尚未推送；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/`；新的 `delivery_approved` 审批等待中

## 1. 运行期硬约束审查

### 1.1 禁止运行期解释器、脚本引擎与 JIT

审查结论：未发现运行期 JavaScript/CSS/HTML 解释器、脚本引擎、动态执行器、JIT、运行期语法解析器，也未发现 tracing GC、GC 托管对象图或外部 VM 堆。

证据与实现位置：

- `rgui-macros` 是 `proc-macro = true` 的编译期 crate，`view!`、`style!`、`script!` 在编译期解析并展开为普通 Rust 表达式、结构或闭包；运行期只执行生成的本地 Rust 代码。
- `rgui-macros/src/script.rs` 使用白名单校验语句和表达式，拒绝循环、动态执行标识符与非白名单构造，不接受运行期脚本源码。
- `rgui-lang`、三个组件、`apps/rgui-vertical-slice` 的普通 Rust 状态均由结构体、所有权、借用与普通 Rust 堆分配管理，没有 GC 运行时或外部对象堆。
- `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 的 `runtime_graph_bans_dynamic_engines_jit_gc_and_macro_parser_dependencies` 测试从 `rgui-lang`、三个组件与 `rgui-vertical-slice` 构建运行期 normal 依赖闭包，断言不包含 QuickJS、Boa、Rhai、V8/Deno、Lua、Wasmtime/Wasmer、Cranelift、GC crate、运行期 HTML/CSS/JS 解析器以及 `syn`、`quote`、`proc-macro2`。
- 上述测试在 `cargo test --workspace --all-features` 中通过，最终结果为 `51 passed / 0 failed`。

### 1.2 编译期解析依赖隔离

审查结论：`syn`、`quote`、`proc-macro2` 只出现在 `rgui-macros/Cargo.toml` 的编译期过程宏依赖中。

证据与实现位置：

- `rgui-macros/Cargo.toml` 声明 `[lib] proc-macro = true`，并仅在此 manifest 声明 `syn`、`quote`、`proc-macro2`。
- `runtime_dependencies.rs` 通过目标 kind 识别并剪枝过程宏子树，同时断言 workspace 中只有一个包在 normal 依赖中声明这些工具，且该 manifest 为 `rgui-macros/Cargo.toml`。
- `cargo tree` 与前述依赖审计显示 `rgui-lang`、组件与应用均不依赖运行期解析器或宏解析工具。

### 1.3 `unsafe` 硬约束

审查结论：生产源码中不存在 `unsafe` 块、`unsafe fn` 或未检查的底层操作；workspace 全部成员继承 `[workspace.lints.rust] unsafe_code = "deny"`。

全仓库源码扫描仅在以下两处命中 `unsafe` 字样，均不是生产代码中的 `unsafe` 构造：

- `rgui-macros/src/script.rs:361`：诊断字符串中的 ` unsafe 块`，用于拒绝 `Expr::Unsafe`。
- `rgui-macros/src/script.rs:456`：`#[cfg(test)]` 测试用例中的 `quote! { unsafe { state.count += 1; } }`，用于验证宏拒绝该输入。

GPU uniform 传递使用普通 `[f32; 20]` 数组与安全的 `bytemuck::cast_slice`，未引入自定义 `Pod` 实现或 `unsafe`。

## 2. CPU 与 GPU 绘制后端审查

- `rgui-graphics-core` 提供共享模型、`DisplayList`、`Frame`、`RenderBackend` 与 `RenderError`，不依赖任何具体后端、组件或应用。
- `rgui-graphics-cpu` 只依赖 `rgui-graphics-core`，实现确定性软件离屏光栅化；测试覆盖清屏、裁剪、预乘 alpha 混合、圆角、边框与零尺寸错误。
- `rgui-graphics-gpu` 只依赖 `rgui-graphics-core`、`wgpu`、`pollster` 与 `bytemuck`，基于 `wgpu` 与 WGSL 完成离屏渲染和 RGBA8 回读。
- `rgui-graphics-gpu/src/lib.rs` 的 `validate_adapter_type` 明确拒绝 `wgpu::DeviceType::Cpu` 软件适配器；`map_no_adapter` 与 `map_device_error` 将无适配器或设备创建失败映射为 `RenderError::GpuUnavailable(String)`。
- GPU 初始化失败不会 panic，也不会静默回退到 CPU；单元测试 `missing_adapter_maps_to_gpu_unavailable`、`software_adapter_is_rejected_as_gpu_unavailable`、`hardware_adapter_type_is_accepted` 与集成测试 `gpu_renders_or_returns_explicit_unavailable_error` 覆盖该错误契约。
- 当前机器具备可用硬件 GPU；`cargo run -p rgui-vertical-slice -- --backend gpu` 与 `--backend both` 均退出 `0` 并生成产物，未触发 `GpuUnavailable`，未发生 CPU 回退。

## 3. PNG 写出与颜色空间审查

- `apps/rgui-vertical-slice/src/artifacts.rs` 的 `write_png` 在写入 PNG 前调用 `unpremultiply`，将后端内部 RGBA8 预乘 alpha 帧缓冲转换为 straight alpha。
- alpha 为 `0` 时，`unpremultiply` 直接保留 RGB 为 `0`，避免除零并保持透明像素确定性。
- 单元测试 `writes_rgba_png_with_straight_alpha` 验证 `[128, 64, 32, 128]` 写出为 `[255, 128, 64, 128]`，且 `[9, 8, 7, 0]` 写出为 `[0, 0, 0, 0]`。
- 两份实际产物 `artifacts/renders/vertical-slice-cpu.png` 与 `vertical-slice-gpu.png` 均为 `320 x 200` RGBA8 PNG，大小 `4902` 字节，SHA-256 均为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`；逐像素比对 `max_channel_diff=0`、`diff_pixels=0`。

## 4. CLI 参数、退出码与后端选择审查

- `apps/rgui-vertical-slice/src/main.rs` 只接受 `--backend cpu|gpu|both`，默认值为 `both`。
- `parse_args` 拒绝缺值、重复参数、未知参数以及不支持的 `--backend metal` 值；参数错误返回退出码 `2`。
- 运行期渲染或产物写入失败返回退出码 `1`；成功返回退出码 `0`。
- `--backend gpu` 显式选择 GPU 后端，不存在隐式回退；`--backend both` 只有在 CPU 已显式执行后才捕获并打印 GPU 不可用原因，不将 CPU 结果伪装成 GPU 结果。
- 参数解析测试 `defaults_to_both_backends`、`accepts_supported_backend_values`、`rejects_unsupported_arguments` 均通过。

## 5. 组件包隔离与依赖 DAG 审查

- 每个组件均为独立 Cargo package，拥有独立 `Cargo.toml`、`src/lib.rs` 与测试：`components/rgui-component-panel`、`components/rgui-component-button`、`components/rgui-component-counter-card`。
- 基础/叶子组件 `rgui-component-panel` 与 `rgui-component-button` 的 normal 直接依赖严格等于 `rgui-lang` 与 `rgui-graphics-core`，不依赖其他 UI 组件、具体绘制后端或应用。
- 复合组件 `rgui-component-counter-card` 通过强类型 Rust API 静态组合 Panel 与 Button，依赖边仅指向更低层组件；组件图无环且分层为 Panel=0、Button=0、CounterCard=1。
- `tools/rgui-workspace-checks/tests/dependency_policy.rs` 的 5 项测试分别验证独立 package 结构、叶子组件最小依赖、禁止后端/应用依赖、无环向下 DAG 与宏语言编写来源，全部通过。
- 受控增量检查中，仅更新 `components/rgui-component-panel/src/lib.rs` 时间戳后执行 `cargo check -p rgui-component-panel -p rgui-component-button -p rgui-component-counter-card -p rgui-vertical-slice`，退出码为 `0`，仅重新检查 Panel、CounterCard 与 `rgui-vertical-slice`，未重新检查 Button；证明 Cargo package 边界隔离有效。

## 6. 依赖安全审计结果

### 6.1 已执行的离线审计

```bash
cargo audit --no-fetch --stale
```

- 退出码：`0`
- 结果：加载 `1650` 条 advisories，扫描 `165` 个 crate。
- 唯一安全条目：`paste 1.0.15` unmaintained（`RUSTSEC-2024-0436`）；依赖链为 `paste -> metal -> wgpu-hal -> wgpu-core/wgpu -> rgui-graphics-gpu`。
- 定性：这是上游 unmaintained 警告，不是已确认的可利用漏洞，也不属于本仓库源码引入的 `unsafe` 或动态执行引擎；后续升级 `wgpu` 时应同步复评该依赖链。
- 离线 yanked 查询因未联网产生 warning，不影响本次离线审计退出码。

### 6.2 未登记为通过证据的项目

- 在线 `cargo audit` 因 RustSec 网络访问失败退出码 `1`；未将其登记为通过证据，已以离线审计替代。
- `cargo deny check` 因仓库未配置 `deny.toml` 且 Tuna 返回 403 而退出码 `5`；未将其登记为通过证据，也未声称已配置 `cargo deny`。
- 未带 rsproxy 镜像配置的组件检查可能因 Tuna 对 `trybuild` 返回 403 失败；最终通过的命令均带有实际使用的镜像配置。
- `block v0.1.6` 的 future-incompatibility warning、`trybuild` 样例 `unused_parens` warning 与离线 yanked warning 均属于外部依赖或测试样例提示，不是开放代码审查发现。

## 7. 审查结论

本审查未发现未关闭的安全或架构问题。运行期动态语言引擎、JIT 与 tracing GC 硬约束得到 manifest、源码与自动依赖审计三重约束；`unsafe` 在 workspace 级别禁止；GPU 不可用错误语义明确；PNG 输出与 CLI 退出码行为符合验收要求；组件 package 边界与无环向下 DAG 均由自动测试保护。

- `open findings = 0`
- `findings_resolved = true`
- `security_checked = true`
- `review_status = passed`
