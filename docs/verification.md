# rgui 重建验证报告

## 1. 验证基线与工作区状态

- 验证日期：`2026-12-28`
- Route：`T3 | OpenSpec + Superpowers + ECC/Rust`
- 仓库：`/Users/chenchao/Documents/code/rust/RUST-GUI`
- 当前 `HEAD`：`155cf26de62ff55ab512598be28fcb7032ef6669`
- 当前分支：`main`
- 当前状态：验证已执行；尚未创建提交、尚未推送；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/`；新的 `delivery_approved` 审批等待中。
- GPU 环境：当前机器具备可用硬件 GPU；`--backend gpu` 与 `--backend both` 均未触发 `GpuUnavailable`，未发生 CPU 回退。

本报告中的命令均在上述工作区真实执行。带 rsproxy 镜像配置的命令用于避开当前网络下 Tuna 对 `trybuild` 等包返回 403 的环境限制；它们没有改变源码或项目语义。

## 2. 格式、静态分析与全量测试

### 2.1 格式检查

```bash
cargo fmt --all -- --check
```

- 退出码：`0`
- 结果：全部 workspace 文件格式符合要求。

### 2.2 Clippy 严格检查

```bash
cargo clippy --workspace --all-targets --all-features \
  --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"' \
  -- -D warnings
```

- 退出码：`0`
- 结果：全部 target、全部 feature 零 Clippy 警告，`-D warnings` 通过。
- 外部依赖提示：`block v0.1.6` 报告 future-incompatibility warning；该警告来自第三方依赖，不是本 workspace 源码的编译警告。

### 2.3 全量测试

```bash
RGUI_CARGO_METADATA_CONFIG='source.tuna.registry="sparse+https://rsproxy.cn/index/"' \
cargo test --workspace --all-features \
  --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
```

- 退出码：`0`
- 结果：`51 passed / 0 failed`
- 覆盖范围：核心契约、CPU 像素测试、GPU 后端、宏编译期测试、组件单元测试、组件 DAG/依赖审计、运行期依赖禁令审计、CPU/GPU 一致性测试与垂直切片集成测试。
- `trybuild`：3 个合法样例编译通过；11 个非法样例按预期编译失败并匹配诊断。
- 已知测试编译提示：`rgui-lang/tests/ui/pass/script_valid.rs:38:12` 触发 `unused_parens`；该样例用于覆盖表达式解析，非生产代码警告。

## 3. 独立组件与 GPU 后端检查

以下命令均退出码 `0`：

```bash
cargo check -p rgui-component-panel --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo check -p rgui-component-button --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo check -p rgui-component-counter-card --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo check -p rgui-graphics-gpu --all-features --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
```

- 三个组件各自拥有独立 `Cargo.toml`、`src/lib.rs` 与 `tests/`，可独立执行 `cargo check -p`。
- GPU 检查同样通过；`block v0.1.6` 仅产生前述第三方 future-incompatibility warning。

## 4. 依赖方向与运行期约束

### 4.1 上层包依赖树

以下命令均退出码 `0`：

```bash
cargo tree -p rgui-lang -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo tree -p rgui-component-panel -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo tree -p rgui-component-button -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo tree -p rgui-component-counter-card -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo tree -p rgui-vertical-slice -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
```

关键结果：

- `rgui-lang` 直接依赖 `rgui-graphics-core` 与编译期过程宏 `rgui-macros`，不依赖 CPU/GPU 具体后端。
- `rgui-component-panel` 与 `rgui-component-button` 的 GUI 项目直接依赖仅为 `rgui-graphics-core` 与 `rgui-lang`。
- `rgui-component-counter-card` 直接依赖 `rgui-component-panel`、`rgui-component-button`、`rgui-graphics-core` 与 `rgui-lang`。
- `rgui-vertical-slice` 显式依赖 `rgui-graphics-cpu`、`rgui-graphics-gpu`、复合组件、`rgui-lang`、`rgui-graphics-core` 与 `png`。

### 4.2 绘制基础层依赖树

以下命令均退出码 `0`：

```bash
cargo tree -p rgui-graphics-core -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo tree -p rgui-graphics-cpu -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
cargo tree -p rgui-graphics-gpu -e normal --depth 1 --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
```

关键结果：

- `rgui-graphics-core` 无外部依赖。
- `rgui-graphics-cpu` 只依赖 `rgui-graphics-core`。
- `rgui-graphics-gpu` 依赖 `rgui-graphics-core`、`wgpu`、`pollster` 与 `bytemuck`。
- 三个基础绘制 crate 均不依赖 `rgui-lang`、`rgui-macros`、组件或应用。

### 4.3 自动依赖与动态引擎审计

全量测试中的 `tools/rgui-workspace-checks/tests/runtime_dependencies.rs` 与 `tools/rgui-workspace-checks/tests/dependency_policy.rs` 全部通过，验证：

- 从 `rgui-lang`、三个组件与 `rgui-vertical-slice` 出发的运行期 normal 依赖闭包会剪枝 proc-macro 子节点，且不包含 QuickJS、Boa、Rhai、V8/Deno、Lua、Wasmtime/Wasmer、tracing GC、运行期 HTML/CSS/JS 解析器或 `syn`/`quote`/`proc-macro2`。
- `rgui-macros` 是唯一声明 `syn`、`quote`、`proc-macro2` 的 workspace manifest，且它只作为编译期过程宏 crate 使用。
- 基础组件直接依赖集合严格等于 `rgui-lang` + `rgui-graphics-core`；组件不依赖 `rgui-graphics-cpu`、`rgui-graphics-gpu` 或任何 `apps/` package。
- 组件依赖图无环且向下分层：Panel = 0、Button = 0、CounterCard = 1，CounterCard 只依赖 Panel 与 Button。

## 5. 垂直切片 CLI 与离屏渲染产物

以下三次命令均退出码 `0`：

```bash
cargo run -p rgui-vertical-slice --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"' -- --backend cpu
cargo run -p rgui-vertical-slice --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"' -- --backend gpu
cargo run -p rgui-vertical-slice --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"' -- --backend both
```

- `--backend cpu`：CPU 后端成功渲染并写出 `artifacts/renders/vertical-slice-cpu.png`。
- `--backend gpu`：硬件 GPU 后端成功渲染并写出 `artifacts/renders/vertical-slice-gpu.png`，未回退 CPU。
- `--backend both`：CPU 与 GPU 均成功渲染并写出两份产物。

产物核对：

- 文件：`artifacts/renders/vertical-slice-cpu.png`、`artifacts/renders/vertical-slice-gpu.png`
- 尺寸：`320 x 200`
- 格式：PNG，RGBA8，写出前已将预乘 alpha 转为 straight alpha
- 文件大小：两份均为 `4902` 字节
- SHA-256：两份均为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`
- Pillow 逐像素比对：`max_channel_diff=0`，`diff_pixels=0`
- 双后端测试：实心区域逐通道一致，整帧最大通道差为 `0`（测试容差为 `3`）。

## 6. 宏语言与组件行为测试证据

- `rgui-lang/tests/compile_fail.rs`：3 个 `tests/ui/pass/*.rs` 与 11 个 `tests/ui/fail/*.rs` 全部符合预期。
- 合法 `view!`：`view_macro_builds_nested_typed_tree_and_event_binding`、`expression_slots_accept_single_node_and_vec` 通过。
- 非法 `view!`：未知标签、未知属性、闭合标签不匹配、非法嵌套四个 trybuild 样例通过。
- 合法 `style!`：规则顺序、覆盖、后代选择器与跨中间祖先匹配测试通过；`style_valid.rs` 编译通过。
- 非法 `style!`：未知属性、非法颜色、未支持选择器三个 trybuild 样例通过。
- 合法 `script!`：`script_valid.rs` 编译通过；Button 的 `script_compiled_update_handles_activate_and_reset`、CounterCard 的状态/颜色更新测试与垂直切片点击后重渲染测试通过。
- 非法 `script!`：未声明标识符、类型不匹配、动态 `eval` 被拒绝、循环被拒绝四个 trybuild 样例通过；过程宏内部测试同时覆盖动态执行标识符与未列入白名单构造的拒绝。
- 组件测试：Panel 2 项、Button 3 项、CounterCard 3 项、垂直切片 2 项均通过。

## 7. OpenSpec、Git 完整性与提交能力

### 7.1 OpenSpec

```bash
openspec validate --specs --strict --json --no-interactive
```

- 退出码：`0`
- 结果：`valid=true`，`4/4 passed`，`0 failed`，`issues=[]`

### 7.2 Git 保护边界与可提交性

以下命令退出码均为 `0`：

```bash
git remote get-url origin
git config --get branch.main.remote
git config --get branch.main.merge
git rev-parse HEAD
git var GIT_AUTHOR_IDENT
git diff --check
git fsck --full
git status --short
```

实际结果：

- `origin`：`https://github.com/ceco3000/rust-gui.git`
- `branch.main.remote`：`origin`
- `branch.main.merge`：`refs/heads/main`
- `HEAD`：`155cf26de62ff55ab512598be28fcb7032ef6669`（与重建前基线一致）
- 提交身份：`chenchao <ceco3000@live.com> 1798469103 +0800`
- `git diff --check`：退出码 `0`，无空白错误
- `git fsck --full`：退出码 `0`，仅提示既有的 dangling commit/blob 对象，不影响仓库完整性
- `git status --short`：显示旧 crate、旧 docs、旧 tools、旧 `tasks.md` 删除，以及新分层工作区文件新增；具体最终统计见第 10 节
- 未创建提交、未推送；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/`；`.git/`、`.codex/`、`openspec/` 与计划文件均保留

## 8. 安全依赖审计

### 8.1 离线审计

```bash
cargo audit --no-fetch --stale
```

- 退出码：`0`
- 结果：加载 `1650` 条 advisories，扫描 `165` 个 crate。
- 唯一安全条目：`paste 1.0.15` unmaintained（`RUSTSEC-2024-0436`）；依赖链为 `paste -> metal -> wgpu-hal -> wgpu-core/wgpu -> rgui-graphics-gpu`。
- 说明：该条目是 unmaintained 警告，不是已确认的可利用漏洞；后续升级 `wgpu` 时应同步复评并移除或替换该依赖链。
- 离线 yanked 查询因未联网产生 warning，不影响审计退出码。

## 9. 未通过项、环境限制与已知警告

以下项目不是已通过证据，单独记录以便区分环境/配置限制与代码问题：

- 在线 `cargo audit`：因 RustSec 网络访问失败退出码 `1`；已改用离线 `cargo audit --no-fetch --stale` 完成当前 advisory 数据库检查。
- `cargo deny check`：退出码 `5`；仓库当前没有 `deny.toml`，默认 license policy 拒绝现有依赖，且访问 Tuna 时出现 403。未将该项登记为通过证据，也未声称已配置 `cargo deny`。
- 未带 rsproxy 镜像配置的组件检查：可能因 Tuna 对 `trybuild` 返回 403 失败；使用当前项目镜像配置后检查通过。
- `--backend metal`：不是 CLI 支持的参数值；CLI 仅支持 `cpu`、`gpu`、`both`，非法参数按设计退出 `2`。
- 已知 warning：`block v0.1.6` future-incompatibility warning、trybuild `unused_parens`、离线 yanked 查询 warning、`paste 1.0.15` unmaintained warning。

## 10. 浏览器验证说明与最终复核

本项目当前交付物是 Rust 离屏渲染器、CPU/GPU 帧缓冲与 PNG 产物，不是 Web 页面或浏览器 UI；因此没有调用 Chrome CDP，而是用 `rgui-vertical-slice` CLI、双后端一致性测试、PNG 解码与逐像素比对完成实际渲染验证。未来若新增原生窗口或 Web 预览界面，应再按项目协议使用 Chrome CDP 做桌面/移动端渲染验证。

最终复核命令（在全部文档、任务清单与审查报告写入后重新执行）：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features \
  --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"' \
  -- -D warnings
RGUI_CARGO_METADATA_CONFIG='source.tuna.registry="sparse+https://rsproxy.cn/index/"' \
cargo test --workspace --all-features \
  --config 'source.tuna.registry="sparse+https://rsproxy.cn/index/"'
openspec validate --specs --strict --json --no-interactive
git diff --check
```

最终复核结果（在全部文档、任务清单与审查报告写入后重新执行）：

- `cargo fmt --all -- --check`：退出码 `0`，格式检查通过。
- 完整 Clippy（`--workspace --all-targets --all-features -- -D warnings`，使用项目 rsproxy 配置）：退出码 `0`，无 lint 错误。
- 全量测试（`cargo test --workspace --all-features`，使用项目 rsproxy 配置）：退出码 `0`，共 `51 passed / 0 failed`；`trybuild` 为 `3 pass / 11 fail`，均符合预期。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `10` 个 package，其中恰好包含 Panel、Button、CounterCard 三个独立组件 package。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `0`，`valid=true`、`4/4 passed`、`0 failed`、`issues=[]`。
- `git diff --check`：退出码 `0`，无空白错误。
- 任务与计划：OpenSpec `tasks.md` 为 `25/25`，Superpowers 计划为 `59/59`，未勾选条目均为 `0`。
- 审查与一致性：ECC 审查报告与一致性审计报告均已完成，`open findings = 0`、`findings_resolved = true`。
- `git status --short`：共 `241` 条（`217 D`、`5 M`、`19 ??`），包含预期删除、修改与新增；`.git/`、`.codex/`、`openspec/`、`origin` 与 `HEAD` 均保持不变。
- 交付边界：尚未提交、尚未推送；OpenSpec 已归档至 `openspec/changes/archive/2026-12-28-rebuild-layered-rgui/`；当前等待用户审批新的 `delivery_approved`。

## 11. 布局树、几何查询与命中测试迭代验证

- 验证日期：`2026-12-29`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 变更范围：`rgui-graphics-core` 的 `Point` 与半开 `Rect` 查询、`rgui-lang` 的独立 `LayoutTree`/`compute_layout`/显示列表派生/兼容包装/命中测试、相关测试与文档；未新增 crate、依赖、运行期动态引擎或 `unsafe`。
- 交付记录：实现提交 `4f10bb4` 已推送至 `origin/main`；OpenSpec 已归档至 `openspec/changes/archive/2026-12-29-layout-tree-hit-testing-foundation/`，主规格已同步至 `openspec/specs/layout-tree-foundation/spec.md`。

### 11.1 验证命令与实际结果

以下命令在布局、测试、架构与蓝图材料写入后重新执行，退出码均为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
openspec validate layout-tree-hit-testing-foundation --strict --no-interactive
git diff --check
```

实际结果：

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 Clippy 错误或新增警告；Cargo 仍报告既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `69 passed / 0 failed`（较重建基线增加 18 项测试）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `7 passed / 0 failed`，其中渲染一致性和运行期依赖审计继续通过。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU 与 GPU 均成功生成产物，当前硬件 GPU 可用，未出现 `GpuUnavailable`。
- `openspec validate layout-tree-hit-testing-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-tree-hit-testing-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。

### 11.2 CPU/GPU 垂直切片证据

`rgui-vertical-slice --backend both` 生成：

- `artifacts/renders/vertical-slice-cpu.png`：`320 x 200`、RGBA、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- `artifacts/renders/vertical-slice-gpu.png`：`320 x 200`、RGBA、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- 两份产物哈希一致，表明兼容包装改走布局树后，既有垂直切片在 CPU 与 GPU 上的像素输出均无回归。

### 11.3 依赖拓扑与运行期约束

- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 仍为 `10` 个 package。
- `rgui-graphics-core` 无任何 workspace 内依赖；`rgui-lang` 直接依赖 `rgui-graphics-core` 与编译期过程宏 `rgui-macros`；组件与具体后端未出现反向依赖或环。
- 未修改任何 `Cargo.toml`，未新增第三方依赖或运行期解析器、动态引擎、JIT、tracing GC、外部 VM 或 `unsafe`。

### 11.4 新增测试与覆盖矩阵

新增测试共 `18` 项，分布如下：

| 测试文件 | 数量 | 覆盖范围 |
|---|---:|---|
| `rgui-graphics-core/tests/geometry.rs` | 3 | 半开包含、正面积交集、边界接触、非有限/负尺寸与溢出输入 |
| `rgui-lang/tests/layout_tree.rs` | 7 | 列布局 `320 x 200` 坐标、行布局内容盒、`border_width` 几何隔离、确定性与来源路径、过量 padding、非法尺寸与 gap、极端有限值 |
| `rgui-lang/tests/layout_pipeline.rs` | 2 | `build_display_list` 与显式两步流程一致、视口裁剪与不可见节点绘制抑制 |
| `rgui-lang/tests/hit_testing.rs` | 4 | 父子命中与半开边界、不可见节点与视口裁剪、命中/绘制几何一致、非有限查询点 |
| `rgui-lang/src/layout.rs` 内联测试 | 2 | 重叠兄弟层叠顺序、不可见层跳过与透明节点可命中 |

### 11.5 环境提示与已知事项

- 外部依赖 `block v0.1.6` 的 future-incompatibility warning 仍存在，属于既有第三方依赖提示，不影响本命令退出码，也不是本轮引入。
- 当前交付仍是离屏 Rust 渲染器与布局基础闭环，不是浏览器页面或原生窗口应用，因此本轮未执行 Chrome CDP 截图；验证采用工作区测试、垂直切片 PNG 与 SHA-256 对比。
- 交付范围仅为基础布局树闭环，未实现能力清单见 `docs/layout-geometry.md` 第 9 节；不得将本轮结果表述为完整布局系统。

## 12. 无窗口交互运行时基础迭代验证

- 验证日期：2026-12-29
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 变更范围：新增后端无关的 `rgui-runtime` crate，提供规范输入、命中点击与冒泡、可见按钮焦点、键盘激活、类型化消息输出与确定性重放；在 `apps/rgui-vertical-slice` 增加无窗口 `VerticalSliceSession`；扩展 workspace 依赖策略与运行期依赖审计；新增交互运行文档并更新架构、蓝图和 OpenSpec 材料。
- 文档与规格范围：`docs/interaction-runtime.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/superpowers/reviews/2026-12-29-headless-interaction-runtime-review.md` 与 `openspec/changes/headless-interaction-runtime-foundation/` 下的提案、设计、规格和任务。
- 当前交付状态：实现、审查与验证已完成，但尚未提交、尚未推送、尚未归档，尚未获得 `delivery_approved`；交付门禁状态以 `.codex/delivery-state.json` 为准。

### 12.1 验证命令与实际结果

以下命令在实现、测试、审查与验证文档写入后执行，退出码均为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
openspec validate headless-interaction-runtime-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

实际结果：

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 Clippy 错误或新增警告；Cargo 仍报告既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `46` 个 test-result 分组、`96 passed / 0 failed / 0 ignored`；较上一迭代的 `69` 项增加 `27` 项测试。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `9 passed / 0 failed`，其中依赖策略 `6` 项、渲染一致性 `1` 项、运行期依赖 `2` 项。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU 与 GPU 均成功生成产物，当前硬件 GPU 可用，未出现 `GpuUnavailable`。
- `openspec validate headless-interaction-runtime-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'headless-interaction-runtime-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package；`rgui-runtime` 的正常直接依赖恰好为 `rgui-lang` 与 `rgui-graphics-core`。

### 12.2 CPU/GPU 垂直切片证据

`rgui-vertical-slice --backend both` 生成：

- `artifacts/renders/vertical-slice-cpu.png`：`320 x 200`、PNG、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- `artifacts/renders/vertical-slice-gpu.png`：`320 x 200`、PNG、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- 两份产物哈希一致，表明新增无窗口交互会话与运行时依赖未改变既有垂直切片的 CPU/GPU 像素输出。

### 12.3 新增测试与覆盖矩阵

本轮新增测试共 `27` 项，分布如下：

| 位置 | 数量 | 覆盖范围 |
|---|---:|---|
| `rgui-runtime/tests/input_events.rs` | 2 | 输入类型可调试、复制、比较及指针/键盘事件覆盖 |
| `rgui-runtime/tests/pointer_routing.rs` | 9 | 命中点击、目标到根冒泡、兄弟目标、指针移动惰性、错位/无按下释放、按下替换、非有限输入、布局修订隔离、透明与零尺寸节点、视口外目标 |
| `rgui-runtime/tests/focus_keyboard.rs` | 9 | `Tab`/`Shift+Tab` 先序回绕、候选取舍、点击焦点转移、`sync` 复核与失效清除、`Enter`/`Space` 激活、`KeyUp` 不重复、按下次态保持与无焦点惰性 |
| `rgui-runtime/tests/replay.rs` | 2 | 独立运行时脚本重放快照一致、边界与失败序列可重复且无多余消息 |
| `apps/rgui-vertical-slice/tests/interaction_session.rs` | 3 | 真实按钮几何点击驱动状态/焦点/显示列表、键盘驱动与同步后焦点保留、无效及未命中输入不改变会话状态 |
| `tools/rgui-workspace-checks/tests/` | 2（新增，当前共 9） | workspace 内部无环依赖与 `rgui-runtime` 正常依赖闭包隔离；运行期禁止动态引擎/JIT/GC/宏解析依赖的根集合同步扩展 |

### 12.4 OpenSpec、任务与依赖约束

- OpenSpec 活动变更 `headless-interaction-runtime-foundation` 通过严格校验；`tasks.md` 为 `22/22` 已勾选，Superpowers 计划为 `29/29` 已勾选且执行状态为“已完成，等待交付确认”。
- 工作区 `unsafe_code = "deny"` 保持不变；本轮源码与测试无 `unsafe`，未引入运行期 HTML/CSS/JS 解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM。
- `rgui-runtime` 不依赖具体 CPU/GPU 后端、组件、应用或宏解析器；组件直接与传递依赖均不包含 `rgui-runtime`；workspace 内部依赖图无环并保持向下拓扑。
- 本轮未新增外部第三方依赖；`Cargo.lock` 仅新增内部 `rgui-runtime` package 记录及 `rgui-vertical-slice` 对它的依赖记录。

### 12.5 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility warning 仍存在，属于既有第三方依赖提示，不影响本命令退出码，也不是本轮引入。
- 本轮无 UI 视觉或结构性设计改动，且交付物仍为无窗口、离屏的 Rust 交互/渲染基础，不创建浏览器页面或原生窗口，因此未执行 Chrome CDP 截图；验证采用单元/集成测试、工作区策略检查、CPU/GPU PNG 与 SHA-256 对比。
- 本轮仅建立无窗口交互运行时子集，不代表完整 GUI 运行时；平台事件循环、pointer capture、hover/disabled、焦点陷阱、异步任务、取消、定时器、失效传播、帧调度、无障碍语义树与屏幕阅读器等仍未实现，详见 `docs/interaction-runtime.md` 与 `docs/framework-blueprint.md` 的剩余差距说明。

## 13. 无窗口确定性调度与失效基础迭代验证

- 验证日期：`2026-12-29`
- Route：`T2 | OpenSpec + Superpowers + ECC/Rust`
- 变更：`headless-scheduling-invalidation-foundation`
- 基线 `HEAD`：`ca29701 feat(runtime): add headless interaction runtime foundation`
- 当前状态：实现、审查与验证已完成，交付审批已通过，变更已归档至 `openspec/changes/archive/2026-12-29-headless-scheduling-invalidation-foundation/`；尚未提交、尚未推送。

### 13.1 验证命令与实际结果

以下命令在实现、测试、审查与验证文档写入后执行，退出码均为 `0`：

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

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 Clippy 错误或新增警告；Cargo 仍报告既有第三方 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `51` 个 test-result 分组、`124 passed / 0 failed / 0 ignored`；较上一迭代的 `96` 项增加 `28` 项测试。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组、`9 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU 与 GPU 均成功生成产物，当前硬件 GPU 可用，未出现 `GpuUnavailable`。
- `openspec validate headless-scheduling-invalidation-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'headless-scheduling-invalidation-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package；`rgui-runtime` 的正常直接依赖恰好为 `rgui-graphics-core` 与 `rgui-lang`。

### 13.2 CPU/GPU 垂直切片证据

`rgui-vertical-slice --backend both` 生成：

- `artifacts/renders/vertical-slice-cpu.png`：`320 x 200`、PNG、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- `artifacts/renders/vertical-slice-gpu.png`：`320 x 200`、PNG、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- 两份产物尺寸、字节数与哈希完全一致，且与上一迭代基线哈希相同，表明新增调度器与 `VerticalSliceSession` 调度接入未改变既有垂直切片的 CPU/GPU 像素输出。

### 13.3 新增测试与覆盖矩阵

本轮新增测试共 `28` 项，分布如下：

| 位置 | 数量 | 覆盖范围 |
|---|---:|---|
| `rgui-runtime/tests/schedule_models.rs` | 3 | `LogicalTime` 毫秒表示与溢出边界、`Invalidation` 四分类与并集/包含/空掩码、标识/消息/错误数据模型契约 |
| `rgui-runtime/tests/scheduler.rs` | 12 | 定时器截止时间与递增不复用 `TimerId`、零延迟、同截止时间稳定排序、取消、任务创建/完成/取消与重复或迟到完成拒绝、定时器与任务统一 `(due_at, sequence)` 排序、单调推进与回退无副作用、溢出无副作用、同一时间点新工作、`dispose` 幂等与 fail-closed、诊断计数查询 |
| `rgui-runtime/tests/invalidation.rs` | 5 | 空失效不建帧、非空失效创建 `FrameRequest`、多次失效复用 `FrameId` 与首次 `requested_at` 并合并掩码、`take_frame` 单次消费与新帧重新编号、时间推进不隐式建帧、销毁清除帧并拒绝后续失效 |
| `rgui-runtime/tests/schedule_replay.rs` | 2 | 独立调度器实例执行相同脚本得到逐项一致的 tick、来源、时间、标识、计数与帧请求；无共享状态与全局可变状态，单调 ID/序列按实例独立起始 |
| `apps/rgui-vertical-slice/tests/scheduling_session.rs` | 6 | 真实按钮输入触发单次合并 `LAYOUT | PAINT` 帧、定时器与任务消息按序增量更新 `CounterCard` 状态、同时间多消息顺序、取消任务不写回状态、销毁清理后拒绝调度与不再建帧、空推进/未命中输入不建帧及既有接口回归 |

### 13.4 OpenSpec、任务与依赖约束

- OpenSpec 活动变更 `headless-scheduling-invalidation-foundation` 通过严格校验；`tasks.md` 为 `22/22` 已勾选，Superpowers 计划为 `35/35` 已勾选且执行状态为“已完成，等待交付确认。”。
- 工作区 `unsafe_code = "deny"` 保持不变；本轮新增源码与测试无 `unsafe`，未引入运行期 HTML/CSS/JS 解释器、脚本引擎、动态执行器、JIT、tracing GC、线程、全局可变状态或外部 VM。
- `rgui-runtime` 正常直接依赖仍恰好为 `rgui-lang` 与 `rgui-graphics-core`；不依赖 CPU/GPU 后端、组件、应用或宏解析依赖；组件直接与传递依赖均不包含 `rgui-runtime`；workspace 内部依赖图无环并保持向下拓扑。
- 本轮未新增外部第三方依赖，`Cargo.toml`/`Cargo.lock` 无新增外部包记录；调度能力全部由 `rgui-runtime` 内部显式状态与标准库 `BTreeMap` 实现。
- 既有 `InteractionRuntime<M>` 未修改（`rgui-runtime/src/runtime.rs` 不在本轮 diff 中），`VerticalSlice` 既有公开接口、显示列表内容与渲染输出契约保持不变。

### 13.5 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility warning 仍存在，属于既有第三方依赖提示，不影响本命令退出码，也不是本轮引入。
- 本轮无 UI 视觉或结构性设计改动，且交付物为无窗口、离屏的 Rust 调度与失效基础，不创建浏览器页面或原生窗口，因此未执行 Chrome CDP 截图；验证采用单元/集成测试、工作区策略检查、CPU/GPU PNG 尺寸与 SHA-256 对比。
- 本轮仅建立无窗口确定性调度与失效子集，不代表完整 GUI 运行时或异步执行器；真实系统时钟、线程池、后台 I/O、`Future`/`Waker`、超时中断、panic 捕获、动画插值、过渡、增量布局、树级失效传播、实际绘制/呈现、无障碍语义树与屏幕阅读器等仍未实现，详见 `docs/runtime-scheduling.md`、`docs/interaction-runtime.md` 与 `docs/framework-blueprint.md` 的剩余差距说明。
- 本轮已完成归档（`openspec/changes/archive/2026-12-29-headless-scheduling-invalidation-foundation/`，同步主规格 `openspec/specs/headless-scheduling-invalidation/`），尚未提交、尚未推送；上述事实以本报告执行时的 Git 工作区与交付状态为准。

## 14. 布局约束与单行 Flex 基础

### 14.1 验证命令与实际结果

以下命令在实现、测试与文档写入后执行，退出码均为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-constraints-flex-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `51` 个测试二进制、`151 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`（依赖策略 `6`、运行期依赖审计 `1`、元数据约定 `2`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU/GPU 产物均生成。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，生成桌面与移动视口的 CPU/GPU 四份 PNG，并校验每对 CPU/GPU 帧像素一致。
- `openspec validate layout-constraints-flex-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-constraints-flex-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package；无 `Cargo.toml`/`Cargo.lock` 外部依赖新增。

### 14.2 CPU/GPU 垂直切片与布局视口渲染证据

`rgui-vertical-slice --backend both` 重新生成的既有垂直切片产物：

- `artifacts/renders/vertical-slice-cpu.png`：`320 x 200`、PNG、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- `artifacts/renders/vertical-slice-gpu.png`：`320 x 200`、PNG、`4902` 字节，SHA-256 为 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
- 两份产物尺寸、字节数与哈希完全一致，且与上一迭代基线哈希相同，表明新增样式与布局能力未改变缺省样式的既有垂直切片像素输出。

`cargo run -p rgui-vertical-slice --example layout_viewports` 使用真实 `CpuRenderer`/`GpuRenderer` 与 `write_png` 生成的布局约束展示产物，覆盖 `margin`、`min/max`、`flex-basis`/`flex-grow`/`flex-shrink`、`justify-content: space-between`、`align-items: center`/`stretch`：

- `artifacts/renders/layout-desktop-cpu.png`、`artifacts/renders/layout-desktop-gpu.png`：桌面目标 `320 x 200`、PNG、`7873` 字节，SHA-256 为 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`。
- `artifacts/renders/layout-mobile-cpu.png`、`artifacts/renders/layout-mobile-gpu.png`：移动目标 `720 x 1280`、PNG、`78621` 字节，SHA-256 为 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`。
- 每对 CPU/GPU 帧的字节数与 SHA-256 一致；桌面与移动两份产物均已目视核对布局结果。

### 14.3 新增测试与编译期诊断覆盖

- `rgui-lang/tests/layout_pipeline.rs` 共 `21` 项，新增覆盖 `flex-basis` 优先级、`flex-grow` 加权与 `max` 冻结再分配、零权重、`flex-shrink` 缩放权重与 `min` 冻结、缺省不收缩与允许有限溢出、非有限/负数/极大权重归一化、六种 `justify-content` 及其非正自由空间回退、`align-items` 拉伸/显式尺寸/四模式定位/负坐标溢出、列方向主轴交叉轴映射、显示列表与命中测试同源几何以及父容器不裁剪溢出子项。
- `rgui-lang/tests/layout_tree.rs` 共 `12` 项，新增覆盖根节点 `margin` 原点/自动尺寸/显式尺寸、`min > max` 时 `min` 优先、非法与极端程序化约束保持有限、`margin` 占位不进入 `content_box`、固有尺寸计入子项 `basis`/margin/约束以及缺省样式兼容。
- `rgui-lang/tests/style_macro.rs` 共 `7` 项，新增覆盖 `Style::apply_over` 新字段级联与 `FlexBasis::Auto` 覆盖像素基值，以及 `style!` 静态解析全部新增声明。
- `trybuild` 编译期诊断：合法样例 `3` 组（`view_valid.rs`、`style_valid.rs`、`script_valid.rs`）全部通过；失败样例共 `22` 组，本轮新增 `11` 组 `style_*` 样例覆盖负数、百分比、非法单位、未知值、`calc()`、缺少值与额外 token。

### 14.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-constraints-flex-foundation` 通过严格校验，并已归档至 `openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/`，主规格同步至 `openspec/specs/layout-constraints-flex/spec.md`；`tasks.md` 全部 `26` 项已勾选，Superpowers 计划全部步骤已勾选且执行状态为已完成并归档。
- 已批准规格（已归档）`openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/specs/layout-constraints-flex/spec.md` 的 `space-between`/`space-evenly` 场景存在数值笔误：容器内容宽 `300px`、三个外框各 `50px`、`gap: 10px` 时初始自由空间为 `300 - 150 - 20 = 130px`，正确结果为 `space-between` 相邻额外间距 `130 / 2 = 65px`、`space-evenly` 额外间距 `130 / 4 = 32.5px`（规格文本误写为 `35px` 与 `12.5px`）。实现、测试与本轮文档按正确值执行；未修改已批准规格文本，保留审批时的摘要一致性。
- 工作区 `unsafe_code = "deny"` 保持不变；本轮新增源码与测试无 `unsafe`、无新增第三方依赖、无运行期 HTML/CSS/JS 解析器、脚本引擎、JIT 或 tracing GC。
- `rgui-runtime` 正常直接依赖仍恰好为 `rgui-graphics-core` 与 `rgui-lang`；依赖策略与运行期依赖审计全部通过。

### 14.5 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility warning 仍存在，属于既有第三方依赖提示，不影响命令退出码。
- 本轮 `design_change = false`，不改变结构性视觉设计，不新增网页或原生窗口；因此 UI 证据使用真实 CPU/GPU 离屏渲染器生成桌面与移动目标尺寸 PNG，而非 Chrome CDP 浏览器截图。
- 本轮仅完成像素约束与单行 flex 子集，不代表完整 GUI 布局系统；百分比、`em`/`rem`/`calc()`、换行与多行 flex、`grid`、定位、`overflow`/滚动、嵌套裁剪、z 序、增量布局、文本与图片固有尺寸、DPI、输入/焦点/IME 与无障碍几何桥接等仍未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮已完成归档（`openspec/changes/archive/2026-12-29-layout-constraints-flex-foundation/`，同步主规格 `openspec/specs/layout-constraints-flex/`），尚未提交、尚未推送；上述事实以本报告执行时的 Git 工作区与交付状态为准。

## 15. 多行 Flex 布局基础

> 第 1–14 节为历史迭代记录；本轮结论以第 15 节为准。

### 15.1 验证命令与实际结果

以下命令在实现、测试与文档写入后执行，退出码均为 `0`：

```bash
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-flex-wrap-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

- `cargo fmt --all` 与 `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `52` 个 test-result 分组，`173 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`（依赖策略 `6`、渲染一致性 `1`、运行期依赖 `2`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU/GPU 垂直切片产物均生成。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，生成桌面、移动与新增多行换行场景的 CPU/GPU PNG，并校验每对 CPU/GPU 帧像素一致。
- `openspec validate layout-flex-wrap-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-flex-wrap-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package、`11` 个 workspace member；`Cargo.toml`/`Cargo.lock` 无改动，未新增第三方依赖。
- 归档后补充校验：`openspec validate layout-flex-wrap --type spec --strict --no-interactive` 输出 `Specification 'layout-flex-wrap' is valid`；`openspec validate --archived --strict --no-interactive` 输出 `6 passed, 0 failed (6 items)`；`openspec validate --specs --strict --no-interactive` 输出 `9 passed, 0 failed (9 items)`，退出码均为 `0`。

### 15.2 CPU/GPU 垂直切片与布局视口渲染证据

`rgui-vertical-slice --backend both` 与 `--example layout_viewports` 重新生成的全部产物；每对 CPU/GPU 尺寸、字节数与 SHA-256 一致：

- `artifacts/renders/vertical-slice-cpu.png`、`vertical-slice-gpu.png`：`320 x 200`、`4902` 字节，SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`；与上一迭代基线一致。
- `artifacts/renders/layout-desktop-cpu.png`、`layout-desktop-gpu.png`：`320 x 200`、`7873` 字节，SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`；与上一迭代基线一致。
- `artifacts/renders/layout-mobile-cpu.png`、`layout-mobile-gpu.png`：`720 x 1280`、`78621` 字节，SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`；与上一迭代基线一致。
- `artifacts/renders/layout-wrap-desktop-cpu.png`、`layout-wrap-desktop-gpu.png`：`320 x 200`、`6795` 字节，SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`；本轮新增多行换行场景。
- `artifacts/renders/layout-wrap-mobile-cpu.png`、`layout-wrap-mobile-gpu.png`：`720 x 1280`、`37456` 字节，SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`；本轮新增多行换行场景。

### 15.3 新增测试与编译期诊断覆盖

- `rgui-lang/tests/layout_flex_wrap.rs` 共 `17` 项：覆盖混合正/零/负 `order` 稳定重定位且不改变树顺序与层叠、精确贴合不换行与超出 `1px` 换行、零宽容器中超宽单项独占一行、每行独立 grow/shrink 与 `justify-content`、每行 `space-between` 叠加基础 `gap`、负/非正自由空间逐行回退、`align-content` 七种模式、非正交叉自由空间与单行退化、`nowrap` 忽略显式 `align-content`、`align-self: auto` 回退与行级 `stretch`、`align-self` 全部取值与 `max` 钳制保持行起点、`wrap-reverse` 在 Row/Column 下的物理映射、`wrap-reverse` 行内对齐方向反转、多行 `display_list`/`hit_test` 共享 `border_box`、`intrinsic_size` 保持单行 wrap-unaware 公式（`200 x 40` 含总 `gap`）、极端 `order`/巨大 `gap`/零尺寸/非有限与负长度输入保持有限。
- `rgui-lang/tests/style_macro.rs` 共 `11` 项，其中本轮新增 `4` 项覆盖公开枚举与缺省值、`apply_over` 对 `Some(0)` 与 `AlignSelf::Auto` 的显式覆盖、`style!` 解析全部新增声明，以及全部 `align-content`/`align-self` 取值保持静态展开。
- `rgui-lang/tests/hit_testing.rs` 共 `5` 项，本轮新增 `hit_test_does_not_add_parent_clipping_for_multi_line_children`，确认多行子项不被父容器额外裁剪。
- `trybuild` 编译期诊断：合法通过样例 `3` 组（`view_valid.rs`、`style_valid.rs`、`script_valid.rs`）全部通过；失败样例共 `30` 组，本轮新增 `8` 组：`style_invalid_align_content`、`style_invalid_align_self`、`style_invalid_flex_wrap`、`style_invalid_order_decimal`、`style_invalid_order_empty`、`style_invalid_order_extra_token`、`style_invalid_order_overflow`、`style_invalid_order_unit`，覆盖未知关键字、小数、单位、空值、额外 token 与 `i32` 溢出。

### 15.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-flex-wrap-foundation` 通过严格校验，并已归档至 `openspec/changes/archive/2026-12-29-layout-flex-wrap-foundation/`，主规格同步至 `openspec/specs/layout-flex-wrap/spec.md`（新增 `17` 条需求，`0` 修改/移除/重命名）；尚未提交、尚未推送。
- `openspec/changes/archive/2026-12-29-layout-flex-wrap-foundation/tasks.md` 全部 `26` 项已勾选；Superpowers 计划 `docs/superpowers/plans/2026-12-29-layout-flex-wrap-foundation.md` 全部步骤已勾选，执行状态为“已完成并归档。”
- 已批准规格（已归档）`openspec/changes/archive/2026-12-29-layout-flex-wrap-foundation/specs/layout-flex-wrap/spec.md` 的“多行下 stretch 使用所在行高度而非容器高度”场景把子项 `A` 的偏移写成 `10px`，正确值为 `0px`（第一行最终行高 `30px`、`A` 高 `30px`、`margin` 为 `0`、`align-self: flex-end`，故 `30 - 30 = 0`）。实现、测试与 `docs/layout-geometry.md` 4.9 按 `0px` 执行；未修改已批准规格文本，保留审批时摘要一致性。
- 工作区 `unsafe_code = "deny"` 保持不变；本轮新增生产源码无 `unsafe`、无 `unwrap`/`expect`、无运行期 HTML/CSS/JS 解析器、脚本引擎、JIT 或 tracing GC；未新增第三方依赖。`rgui-runtime` 正常直接依赖仍恰好为 `rgui-graphics-core` 与 `rgui-lang`，工作区内部依赖图无环。
- 第 1–14 节是历史迭代记录，其中提及的归档状态、提交边界与测试数量属于相应历史时点；本轮交付判断以第 15 节与当前交付状态为准。

### 15.5 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility warning 仍存在，属于既有第三方依赖提示，不影响命令退出码。
- 本轮 `design_change = false`，不改变结构性视觉设计，不新增网页或原生窗口；UI 证据使用真实 CPU/GPU 离屏渲染器生成桌面 `320 x 200` 与移动 `720 x 1280` 目标尺寸 PNG，而非 Chrome CDP 浏览器截图。
- 本轮仅完成多行像素 flex 子集，不代表完整 GUI 布局系统；百分比、`em`/`rem`/`calc()`、`auto` 外边距/约束、宽高比、基线对齐、`box-sizing`、独立 `row-gap`/`column-gap`、wrap-aware 固有尺寸、`grid`、定位、`overflow`/滚动、嵌套裁剪、z 序/层叠上下文、RTL/逻辑属性、DPI 与像素网格、文本/图片固有尺寸、增量布局、稳定节点身份、输入路由、焦点与 IME 以及无障碍几何桥接等仍未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮已完成归档（`openspec/changes/archive/2026-12-29-layout-flex-wrap-foundation/`，同步主规格 `openspec/specs/layout-flex-wrap/spec.md`），尚未提交、尚未推送；上述事实以本报告执行时的 Git 工作区与交付状态为准。

## 16. 盒模型、百分比与独立间距基础

### 16.1 验证命令与实际结果

以下命令均在本轮工作区真实执行，退出码均为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-box-model-constraints-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `55` 个 test-result 分组，`207 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组，`9 passed / 0 failed`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU/GPU 垂直切片产物均生成。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，重新生成桌面、移动、多行换行与盒模型/独立间距场景的 CPU/GPU PNG，并校验每对 CPU/GPU 帧像素一致。
- `openspec validate layout-box-model-constraints-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-box-model-constraints-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package、`11` 个 workspace member；`Cargo.toml`/`Cargo.lock` 无改动，未新增第三方依赖。

### 16.2 CPU/GPU 垂直切片与布局视口渲染证据

`rgui-vertical-slice --backend both` 与 `--example layout_viewports` 重新生成的全部产物；每对 CPU/GPU 尺寸、字节数与 SHA-256 一致：

- `artifacts/renders/vertical-slice-cpu.png`、`vertical-slice-gpu.png`：`320 x 200`、`4902` 字节，SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`；与上一迭代基线一致。
- `artifacts/renders/layout-desktop-cpu.png`、`layout-desktop-gpu.png`：`320 x 200`、`7873` 字节，SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`；与上一迭代基线一致。
- `artifacts/renders/layout-mobile-cpu.png`、`layout-mobile-gpu.png`：`720 x 1280`、`78621` 字节，SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`；与上一迭代基线一致。
- `artifacts/renders/layout-wrap-desktop-cpu.png`、`layout-wrap-desktop-gpu.png`：`320 x 200`、`6795` 字节，SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`；与上一迭代基线一致。
- `artifacts/renders/layout-wrap-mobile-cpu.png`、`layout-wrap-mobile-gpu.png`：`720 x 1280`、`37456` 字节，SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`；与上一迭代基线一致。
- `artifacts/renders/box-model-desktop-cpu.png`、`box-model-desktop-gpu.png`：`320 x 200`、`6112` 字节，SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`；本轮新增盒模型、百分比与独立间距场景。
- `artifacts/renders/box-model-mobile-cpu.png`、`box-model-mobile-gpu.png`：`720 x 1280`、`47699` 字节，SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`；本轮新增盒模型、百分比与独立间距场景。

### 16.3 新增测试与编译期诊断覆盖

- `rgui-lang/tests/layout_box_model.rs` 共 `16` 项：覆盖 `display_list`/`hit_test` 共享百分比内容盒几何、非法百分比与非有限长度和零包含块的安全确定性、超 `100%`/过量 `padding`/极大 `gap` 的有限钳制、根节点视口包含块与子项父内容盒同物理轴解析、Row 父容器不交换物理轴、`ContentBox` 的先加 `2 * padding` 后应用边框盒 `min/max` 顺序、自动尺寸两盒模型一致与 `min` 优先、百分比宽与百分比 `max` 组合、像素 `flex-basis` 保持边框盒基值与 `auto` 使用内容盒尺寸、`border_width` 不影响布局几何、根节点内容盒尺寸与百分比约束、无包含块时百分比按零或忽略并只求解一次，以及无包含块固有尺寸的主轴计间距、交叉轴不计间距。
- `rgui-lang/tests/layout_spacing.rs` 共 `14` 项：覆盖 Row 主轴 `column-gap` 与行间 `row-gap`、Column 主轴 `row-gap` 与行间 `column-gap`、百分比间距按物理内容轴解析、`ContentBox` 内边距偏移与百分比间距、显式轴间距覆盖 `gap` 且显式零有效、具体轴优先级不受声明顺序影响、统一 `gap` 回退到两个物理轴、`space-between`/`space-evenly` 与 `align-content` 分布叠加基础间距、`flex-grow` 自由空间扣减主轴间距、单子项/空容器/零尺寸/超宽子项间距稳定、`wrap-reverse` 保留交叉间距与行偏移、`stretch`/`align-self` 使用含间距的最终行高，以及 `order` 与间距交互。
- `rgui-lang/tests/style_model.rs` 共 `3` 项：覆盖 `Length` 与 `BoxSizing` 的公开重导出和缺省值、`apply_over` 对显式零值与 `ContentBox` 的覆盖且不清除具体轴间距、`gap`/`row_gap`/`column_gap` 独立级联。
- `rgui-lang/tests/style_macro.rs` 共 `12` 项，本轮新增并更新 `style_macro_parses_percent_lengths_specific_gaps_and_box_sizing` 等覆盖，验证 `%`、`row-gap`、`column-gap`、`box-sizing` 的静态展开与既有语法兼容。
- 回归与迁移测试：`hit_testing.rs` `5` 项、`layout_flex_wrap.rs` `17` 项、`layout_pipeline.rs` `21` 项、`layout_tree.rs` `12` 项全部通过，确认原有多行 flex、层叠、裁剪与命中语义没有回归。
- `trybuild` 编译期诊断：合法通过样例 `3` 组（`view_valid.rs`、`style_valid.rs`、`script_valid.rs`）全部通过；失败样例共 `36` 组，本轮新增 `6` 组：`style_invalid_box_sizing`、`style_invalid_length_negative`、`style_invalid_length_overflow`、`style_invalid_length_syntax`、`style_invalid_length_units`、`style_invalid_percent_restricted`，覆盖非法 `box-sizing`、负数、溢出、畸形数字、未知单位/不支持关键字、受限属性百分比与编译期拒绝路径。

### 16.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-box-model-constraints-foundation` 通过严格校验；当前仍位于 `openspec/changes/layout-box-model-constraints-foundation/`，交付审批确认前不归档、不执行 `openspec-sync-specs`、不归档到 `openspec/changes/archive/`。
- `openspec/changes/layout-box-model-constraints-foundation/tasks.md` 全部 `29/29` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-29-layout-box-model-constraints-foundation.md` 无未勾选步骤，执行状态为“已完成实现与验证，等待交付确认。”
- ECC 审查报告 `docs/superpowers/reviews/2026-12-29-layout-box-model-constraints-foundation-review.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- 本轮实现语义与文档一致：`Length::{Px, Percent}` 与 `BoxSizing::{BorderBox, ContentBox}` 由 `rgui_lang` 重导出；根节点包含块为目标视口，子项为直接父容器同物理轴 `content_box`；`ContentBox` 显式尺寸先加 `2 * padding` 得边框盒候选，再应用边框盒 `min/max`，`max < min` 时 `min` 优先；`border_width` 仅绘制，`flex-basis: Px` 仍为边框盒基值；`Row` 主轴用 `column-gap`、行间用 `row-gap`，`Column` 主轴用 `row-gap`、行间用 `column-gap`，具体轴优先于 `gap` 且端点不注入间距；无包含块时百分比宽高、百分比 `min-*` 与百分比间距贡献 `0`，百分比 `max-*` 不施加约束，主轴计入 `(n - 1) * 主轴间距`，交叉轴取最大子项贡献且不计间距（算例为 `200 x 20`）。
- 文档一致性：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与本报告对当前能力、公开 API、物理轴间距、百分比包含块、盒模型转换顺序和剩余差距描述一致；`docs/framework-blueprint.md` 仍作为框架迭代依据，不写成开发计划。
- 工作区 `unsafe_code = "deny"` 保持不变；本轮新增生产源码无 `unsafe`、无 `unwrap`/`expect`、无运行期 HTML/CSS/JS 解析器、脚本引擎、JIT 或 tracing GC；未新增第三方依赖。`rgui-runtime` 正常直接依赖仍恰好为 `rgui-graphics-core` 与 `rgui-lang`，工作区内部依赖图无环；`display_list` 与 `hit_test` 继续共享同一 `LayoutTree` 几何。
- 第 1–15 节是历史迭代记录，其中关于上一轮多行 flex 的能力边界、归档状态、提交边界与测试数量属于对应历史时点；本轮交付判断以第 16 节、当前交付状态与 `.codex/delivery-state.json` 为准。

### 16.5 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility warning 仍存在，属于既有第三方依赖提示，不影响命令退出码。
- 本轮 `design_change = false`、`ui = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据使用真实 CPU/GPU 离屏渲染器生成桌面 `320 x 200` 与移动 `720 x 1280` 目标尺寸 PNG，而非 Chrome CDP 浏览器截图。
- 本轮仅完成盒模型、百分比长度与独立间距基础子集，不代表完整 GUI 布局系统；`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、`auto` 外边距/约束、宽高比、基线对齐、wrap-aware 固有尺寸、`grid`、定位、`overflow`/滚动、嵌套裁剪、z 序/层叠上下文、RTL/逻辑属性、DPI 与像素网格、文本/图片固有尺寸、增量布局、稳定节点身份、输入路由、焦点与 IME 以及无障碍几何桥接等仍未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮尚未归档、尚未提交、尚未推送；在用户显式批准 `delivery_approved` 后，仍需执行 OpenSpec 同步与归档并重新记录归档证据。上述事实以本报告执行时的 Git 工作区与交付状态为准。

## 17. 2026-12-29：溢出裁剪与嵌套裁剪区基础迭代

### 17.1 完整质量门禁命令与结果

以下命令均在 `layout-overflow-clipping-foundation` 实现完成后真实执行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-overflow-clipping-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：首次执行退出码 `101`，报告 `rgui-lang/src/layout.rs` 的 `LayoutBuilder::build_node` 因新增裁剪参数达到 8 个参数而触发 `clippy::too_many_arguments`；将该节点的 `parent`、`source_path`、`ancestors` 与裁剪上下文合并为私有 `TraversalContext` 结构体后复跑，退出码 `0`，无源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示，按用户指令忽略且不修改依赖链。
- `cargo test --workspace --all-features`：退出码 `0`，共 `56` 个 test-result 分组，`218 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组，`9 passed / 0 failed`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU/GPU 垂直切片产物均生成。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，重新生成全部视口场景的 CPU/GPU PNG。
- `openspec validate layout-overflow-clipping-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-overflow-clipping-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package、`11` 个 workspace member；`Cargo.toml`/`Cargo.lock` 无改动，未新增第三方依赖，内部依赖图无反向边或环。

### 17.2 CPU/GPU 渲染与兼容基线

- `rgui-vertical-slice --backend both` 与 `--example layout_viewports` 重新生成的全部既有场景产物与第 16 节基线完全一致，每对 CPU/GPU 尺寸、字节数与 SHA-256 相同：
  - `vertical-slice-cpu.png` / `vertical-slice-gpu.png`：`320 x 200`、`4902` 字节、SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`。
  - `layout-desktop-cpu.png` / `layout-desktop-gpu.png`：`320 x 200`、`7873` 字节、SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`。
  - `layout-mobile-cpu.png` / `layout-mobile-gpu.png`：`720 x 1280`、`78621` 字节、SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`。
  - `layout-wrap-desktop-cpu.png` / `layout-wrap-desktop-gpu.png`：`320 x 200`、`6795` 字节、SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`。
  - `layout-wrap-mobile-cpu.png` / `layout-wrap-mobile-gpu.png`：`720 x 1280`、`37456` 字节、SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`。
  - `box-model-desktop-cpu.png` / `box-model-desktop-gpu.png`：`320 x 200`、`6112` 字节、SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`。
  - `box-model-mobile-cpu.png` / `box-model-mobile-gpu.png`：`720 x 1280`、`47699` 字节、SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`。
- 新增裁剪场景的 CPU/GPU 一致性由 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 的 `clipped_layout_renders_consistently_on_cpu_and_gpu` 验证：`100 x 100` 视口、`padding: 10px` 的 `60 x 60` 隐藏容器与 `120 x 20` 子项，断言 CPU 帧中裁剪区内像素为子项绿色、裁剪区外为父级黑色、容器自身区域为红色，且 CPU 与 GPU 帧逐像素最大通道差 `<= 3`；该测试已在全量测试中真实通过。该场景为内存断言，不额外落盘静态 PNG。

### 17.3 新增与更新测试覆盖

- `rgui-lang/tests/layout_overflow_clipping.rs` 共 `7` 项：`hidden_container_clips_only_descendants_and_keeps_full_layout_geometry`、`fully_clipped_descendant_keeps_tree_relations_but_is_not_drawn_or_hit`、`nested_hidden_ancestors_intersect_with_viewport_and_each_other`、`hidden_container_beyond_viewport_clips_descendants_to_viewport_intersection`、`separated_touching_zero_area_and_empty_viewport_have_deterministic_empty_clips`、`overflow_only_changes_clipping_and_uses_border_box_approximation`、`implicit_none_and_explicit_visible_overflow_are_equivalent`。
- `rgui-lang/tests/style_model.rs`：`5` 项通过，新增 `Overflow` 的 `Debug + Clone + Copy + PartialEq + Eq` 特征、根模块重导出、`Style::default().overflow == None` 及 `apply_over` 的覆盖与保留断言。
- `rgui-lang/tests/style_macro.rs`：`13` 项通过，新增 `style_macro_parses_overflow_keywords_and_last_declaration_wins`，覆盖 `visible`/`hidden` 静态展开与同规则最后声明生效。
- `rgui-lang/tests/compile_fail.rs`：`3` 组合法通过样例与 `44` 组失败样例全部通过；本轮新增 `8` 组 `style_invalid_overflow_auto`、`style_invalid_overflow_clip`、`style_invalid_overflow_empty`、`style_invalid_overflow_extra_token`、`style_invalid_overflow_scroll`、`style_invalid_overflow_uppercase`、`style_invalid_overflow_x`、`style_invalid_overflow_y`，验证非法关键字、空值、额外 token、大写与分轴属性均在编译期失败。
- 既有回归：`layout_tree` `12` 项、`hit_testing` `5` 项、`layout_pipeline` `21` 项、`layout_flex_wrap` `17` 项、`layout_box_model` `16` 项、`layout_spacing` `14` 项与 `vertical_slice` `3` 项全部通过，确认缺省 `overflow: None` 不改变既有几何、绘制、命中与组件行为。

### 17.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-overflow-clipping-foundation` 已通过严格校验并归档至 `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/`，主规格已同步至 `openspec/specs/layout-overflow-clipping/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`。归档后 `openspec validate --archived --strict --no-interactive` 退出码 `0`，输出 `8 passed, 0 failed (8 items)`；`openspec validate layout-overflow-clipping --type spec --strict --no-interactive` 与 `openspec validate layout-tree-foundation --type spec --strict --no-interactive` 均退出码 `0` 并报告规格有效。全量 `openspec validate --specs --strict --no-interactive` 退出码 `1`，仅因既有 `layout-flex-wrap` 规格的 `requirements[8]`、`requirements[11]` 长需求警告，本轮未修改该历史规格。
- 已批准规格文本（归档后位于 `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/specs/`）未修改；主规格已按 OpenSpec 归档流程同步。
- 归档后的 `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/tasks.md` 全部 `24/24` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-29-layout-overflow-clipping-foundation.md` 无未勾选步骤，执行状态为“已完成实现、验证与归档。”。
- `rgui-lang/src/style.rs` 新增公开 `Overflow::{Visible, Hidden}`（`Debug + Clone + Copy + PartialEq + Eq`）与 `Style.overflow: Option<Overflow>`；`rgui-lang/src/lib.rs` 重导出 `Overflow`；`Style::apply_over` 执行 `other.overflow.or(self.overflow)`；`layout.rs` 的 `NormalizedStyle::overflow` 缺省为 `Overflow::Visible`；`rgui-macros/src/css.rs` 仅接受精确小写 `visible`/`hidden` 并在过程宏展开期拒绝全部非法输入。
- 裁剪语义：根初始祖先裁剪为目标视口；`Overflow::Hidden` 只裁剪后代，后代有效裁剪为 `intersect(祖先有效裁剪, 当前节点 border_box)`，嵌套隐藏祖先逐层求交；`padding`/`border_width` 不改变裁剪盒；无正面积、边界接触、零面积或非法矩形统一归一化为 `(0,0,0,0)`；完全被裁后代保留几何、父子关系、`source_path` 与层叠顺序，仅 `visible = false`；`display_list` 与 `hit_test` 继续消费同一份 `LayoutTree`。
- 工作区 `unsafe_code = "deny"` 保持不变；本轮新增与修改的生产源码、宏代码与测试无 `unsafe`，无不安全 panic 路径，无运行期 HTML/CSS/JS 解析器、脚本引擎、JIT 或 tracing GC；未新增 crate 或第三方依赖。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-review.md` 与一致性复核 `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md` 与 `docs/framework-blueprint.md` 第 6.1/6.4 节已同步为“仅完成单值 `overflow: visible|hidden` 的 `border_box` 后代裁剪基础子集”，未夸大为完整 CSS overflow、分轴溢出或滚动系统。
- 第 1–16 节是历史迭代记录；本轮交付判断以第 17 节、审查报告与 `.codex/delivery-state.json` 为准。

### 17.5 环境提示与能力边界

- 外部依赖 `block v0.1.6`（经 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入）的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码，按用户指令忽略。
- 本轮 `design_change = false`、`ui = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据使用真实 CPU/GPU 离屏渲染器与测试断言，而非 Chrome CDP 浏览器截图。
- 本轮仅完成单值 `overflow: visible|hidden` 的 `border_box` 后代裁剪基础子集，不代表完整 GUI 布局或滚动系统；滚动偏移、滚动条、`overflow-x`/`overflow-y`、`overflow: auto|scroll|clip`、`clip-path`、遮罩与圆角裁剪、`z-index`/层叠上下文、`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、`auto` 约束、宽高比、完整 flex 剩余能力、grid、定位、RTL/逻辑属性、DPI、文本/图片固有尺寸、增量布局与稳定节点身份、输入路由与焦点等仍未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮归档与主规格同步已完成，尚未提交、尚未推送；归档证据与最终交付门禁状态以 `.codex/delivery-state.json` 为准。上述事实以本报告执行时的 Git 工作区与交付状态为准。

## 24. 2026-12-30：逐轴 Overflow 与确定性逐轴滚动基础迭代

### 24.1 完整质量门禁命令与结果

以下命令均在 `layout-per-axis-overflow-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-per-axis-verify-XbumEB/`，全部退出码为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-lang --test style_model --test style_macro --test layout_per_axis_overflow --test layout_per_axis_clipping --test layout_per_axis_positioning
cargo test -p rgui-lang --test compile_fail -- --nocapture
cargo test -p rgui-runtime --test wheel_scroll --test wheel_per_axis
cargo test -p rgui-vertical-slice --test per_axis_overflow -- --nocapture
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-per-axis-overflow-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `69` 个 test-result 分组，`387 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_model --test style_macro --test layout_per_axis_overflow --test layout_per_axis_clipping --test layout_per_axis_positioning`：退出码 `0`，共 `45 passed / 0 failed`（`style_model` `17`、`style_macro` `20`、`layout_per_axis_overflow` `4`、`layout_per_axis_clipping` `2`、`layout_per_axis_positioning` `2`）。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，测试驱动 `1 passed`；trybuild 实际报告 `5 pass / 93 fail`，共 `98` 个编译期夹具。
- `cargo test -p rgui-runtime --test wheel_scroll --test wheel_per_axis`：退出码 `0`，共 `14 passed / 0 failed`（`wheel_scroll` `12`、`wheel_per_axis` `2`）。
- `cargo test -p rgui-vertical-slice --test per_axis_overflow -- --nocapture`：退出码 `0`，`1 passed / 0 failed`；stderr 输出 `per-axis scene max channel difference: 0`，未触发 `GpuUnavailable`，CPU/GPU 通道差为 `0`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，既有垂直切片双后端运行完成，仅输出上述第三方依赖提示。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 为 `11` packages / `11` workspace members，未新增依赖。
- `openspec validate layout-per-axis-overflow-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-per-axis-overflow-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

### 24.2 实现与测试覆盖摘要

- 样式与宏：`Style` 公开 `overflow_x`/`overflow_y`；单一样式按轴字段 → `overflow` 简写 → `Visible` 解析；跨规则 `apply_over` 中后简写重置两轴、后轴长属性只覆盖对应轴；`style!` 对 `overflow`、`overflow-x`、`overflow-y` 做精确小写四关键字编译期解析并按源码顺序折叠，非法输入由 trybuild 覆盖。
- 布局：`LayoutNode` 公开权威 `overflow_x`/`overflow_y`，`overflow` 保留为保守聚合投影且不驱动内部逻辑；每轴独立计算滚动范围、归一化/钳制、嵌套累计与裁剪区间；空交集归一化为 `(0,0,0,0)`；固定节点同时重置两轴，粘性节点按轴选择最近同轴滚动祖先。
- 运行时：`Wheel` 四个坐标分量任一非有限即整体无效；x/y 分别查找最近同轴可滚动祖先，可命中不同容器，更新后只重算一次布局；始终返回空消息且不点击、不改变焦点或按下次态；`sync` 保留任一轴仍为 `Scroll`/`Auto` 的路径并逐轴钳制，不可滚动轴归零，消失或两轴均不可滚动时清除。
- 安全与一致性：工作区 `unsafe_code = "deny"` 保持；本轮未新增 `unsafe`、运行期 HTML/CSS/JS 解析器、JIT、tracing GC、crate 或第三方依赖，依赖方向检查通过。

### 24.3 OpenSpec、任务、计划与一致性说明

- 活动变更 `layout-per-axis-overflow-foundation` 实际包含 `9` 份 `specs/**/spec.md`，合计 `96 Requirements / 379 Scenarios`；批准产物口径为 `12` 个，即 `proposal.md`、`design.md`、`tasks.md` 与九份实际规格。计划正文中的“12 份规格”按批准产物口径解释，不修改已批准计划正文。
- `openspec/changes/layout-per-axis-overflow-foundation/tasks.md` 全部 `23/23` 项已勾选；Superpowers 计划 `docs/superpowers/plans/2026-12-30-layout-per-axis-overflow-foundation.md` 全部 `65/65` 个步骤已勾选，执行状态更新为“已完成，待交付审批。”
- 已批准的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 未修改；当前仍为活动变更，尚未执行 `openspec-sync-specs`、尚未归档、尚未创建分支、尚未提交或推送。
- 已记录计划 Task 7 的示例偏差：计划写 `sync` 后 `outer = (0, 40)`、`inner = (0, 9)`，但实际 `rgui-runtime/tests/wheel_per_axis.rs` 在初始 `Wheel(7, 9)` 后得到 `outer = (7, 0)`、`inner = (0, 9)`，`sync` 改为仅 y 可滚动后为 `outer = (0, 0)`、`inner = (0, 9)`；原因是 `sync` 前 outer 的 y 偏移实际为 `0`。以真实测试与实现为准，不改写已批准计划正文，并在 ECC 审查与一致性报告中再次记录。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-30-layout-per-axis-overflow-foundation-review.md` 与一致性复核 `docs/superpowers/reviews/2026-12-30-layout-per-axis-overflow-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md` 与 `docs/framework-blueprint.md`（版本 `1.11`）已同步逐轴能力及未实现边界；`docs/framework-blueprint.md` 第 `1.10` 历史版本记录保留其当时的分轴缺口语境。

### 24.4 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码，按用户指令忽略。
- 本轮 `design_change = false`、`ui = false`，按路由跳过 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查；渲染证据来自真实 CPU/GPU 离屏测试。
- 本轮仅完成逐轴 `Overflow` 与确定性逐轴滚动基础子集，不代表完整 CSS overflow 或完整滚动系统；滚动条、惯性/平滑/吸附、滚动事件协议、完整 CSS 滚动包含块、完整 CSS sticky/固定包含块、`transform`/`translate`、grid、增量布局、原生窗口/IME/pointer capture 与完整无障碍仍未实现。
- 第 1–23 节为历史迭代记录，其中归档、审批、测试数量与能力边界属于对应历史时点；本轮交付判断以第 24 节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 25. 2026-12-31：Overflow::Clip 与静态裁剪边距基础迭代

### 25.1 完整质量门禁命令与结果

以下命令均在 `layout-overflow-clip-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-clip-validate/`，全部退出码为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-lang --test compile_fail -- --nocapture
cargo test -p rgui-vertical-slice --test clip_margin -- --nocapture
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-overflow-clip-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `71` 个 test-result 分组，`408 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`（依赖方向 `6`、渲染约束 `1`、运行期依赖约束 `2`）。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，测试驱动 `1 passed`；trybuild 实际报告 `5 pass / 107 fail`，共 `112` 个编译期夹具，其中 `fail` 为预期编译失败夹具。
- `cargo test -p rgui-vertical-slice --test clip_margin -- --nocapture`：退出码 `0`，`1 passed / 0 failed`；stderr 输出 `clip margin scene max channel difference: 0`，未触发 `GpuUnavailable`，CPU/GPU 通道差为 `0`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，既有垂直切片双后端运行完成，仅输出上述第三方依赖提示。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 为 `11` packages / `11` workspace members，未新增依赖。
- `openspec validate layout-overflow-clip-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-overflow-clip-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

### 25.2 实现、安全与一致性摘要

- **样式与宏**：`Style` 公开 `overflow_clip_margin: Option<f32>`，缺省为 `None`；归一化将非有限与负值归为 `0.0`、正有限值钳制到 `MAX_LAYOUT_EXTENT`。`Style::apply_over` 中 `overflow_clip_margin` 独立级联，不被后续 `overflow` 简写或 `overflow-x`/`overflow-y` 轴属性重置。`style!` 支持五值精确小写 `overflow`/`overflow-x`/`overflow-y` 与受限非负有限像素 `overflow-clip-margin` 编译期语法，非法输入由 trybuild 夹具覆盖。
- **布局与裁剪**：`LayoutNode` 公开权威 `overflow_x`/`overflow_y`/`overflow_clip_margin`，`overflow` 仅按 `Visible < Clip < Hidden < Auto < Scroll` 生成保守聚合投影，不参与内部决策。内部 `ClipInterval::expanded_by` 使用 `f64` 计算，仅扩展正区间，空、零宽或非法区间保持不变；仅有效 `Clip` 轴按归一化裁剪边距扩展当前节点 `border_box`，`Hidden`/`Scroll`/`Auto` 不扩展。嵌套裁剪逐轴交集，空交集与非法矩形统一归一化为 `(0,0,0,0)`。
- **静态 `Clip` 身份与定位组合**：`Clip` 不进入滚动范围、`Wheel` 路由、`sync` 键保留或粘性同轴滚动参考；仅 `Scroll`/`Auto` 可滚动。`Clip` 只裁剪非固定后代，固定子树隔离祖先裁剪并重锚定目标视口；固定节点自身非 `Visible` 轴继续以视口为裁剪基准约束其普通后代。被完全裁掉的后代保留树结构、最终几何与关系，仅 `visible = false`。
- **显示与命中**：`LayoutTree` 的最终 `clip_rect` 是显示列表与命中测试的唯一最终裁决来源，二者直接消费最终几何、`clip_rect`、`visible` 与 `stacking_order`，不重新解析样式或推算裁剪。
- **运行时边界**：`Wheel` 仍要求四分量有限，仅按 x/y 查找最近同轴 `Scroll`/`Auto` 祖先，忽略 `Clip`；操作返回空消息且不点击、不改变焦点或按下次态。`sync` 仅在任一轴仍为 `Scroll`/`Auto` 时保留路径并逐轴钳制，`Clip` 不构成可滚动身份。
- **安全与依赖约束**：未新增 crate、第三方依赖或反向 DAG 边；工作区 `unsafe_code = "deny"` 保持，生产源码与宏代码无新增 `unsafe`，未引入运行期 HTML/CSS/JS 解析器、JIT、tracing GC 或外部 VM；依赖方向与运行期约束检查全部通过。

### 25.3 OpenSpec、任务、计划与一致性说明

- `layout-overflow-clip-foundation` 的变更产物包含 `10` 份 delta specs，合计 `78 Requirements / 344 Scenarios`；批准产物共 `13` 个，即 `proposal.md`、`design.md`、`tasks.md` 与十份实际规格。逐文件规格计数为：`layout-overflow-clip` `8 / 17`、`headless-interaction-runtime` `3 / 12`、`layout-relative-positioning` `8 / 38`、`layout-absolute-positioning` `8 / 46`、`layout-fixed-positioning` `8 / 32`、`layout-sticky-positioning` `8 / 28`、`layout-scroll-container` `9 / 42`、`layout-per-axis-overflow` `11 / 31`、`layout-tree-foundation` `7 / 48`、`layout-overflow-clipping` `8 / 50`（Requirements / Scenarios）。
- 已执行 `openspec archive layout-overflow-clip-foundation --yes --json`，退出码 `0`，归档至 `openspec/changes/archive/2026-12-31-layout-overflow-clip-foundation`；`specsUpdated = true`，新增需求 `8`、修改需求 `70`、移除 `0`、重命名 `0`。归档输出的 9 条 `Purpose ignored` 提示仅涉及既有主规格，既有主规格标题与 `Purpose` 未被覆盖。
- 归档后校验结果：`openspec list --json` 退出码 `0` 且 `changes: []`；`openspec validate --archived --strict --no-interactive` 退出码 `0`（`16 passed / 0 failed`）；`openspec validate --specs --no-interactive` 退出码 `0`（`19 passed / 0 failed`）；`openspec validate layout-overflow-clip --type spec --strict --no-interactive` 退出码 `0`（`Specification 'layout-overflow-clip' is valid`）。`openspec validate --specs --strict --no-interactive` 退出码 `1`（`11 passed / 8 failed`），仅因 `layout-absolute-positioning`、`layout-fixed-positioning`、`layout-flex-wrap`、`layout-overflow-clipping`、`layout-relative-positioning`、`layout-stacking-contexts`、`layout-sticky-positioning`、`layout-tree-foundation` 中的超 500 字符需求正文警告；该严格 lint 失败未阻塞非严格主规格校验、归档校验或本轮功能验证，也未改写已批准或历史规格正文来掩盖该警告。`openspec/specs` 中无 `ADDED/MODIFIED/REMOVED/RENAMED Requirements` 操作头残留。
- 归档后的 `openspec/changes/archive/2026-12-31-layout-overflow-clip-foundation/tasks.md` 全部 `20/20` 项已勾选；Superpowers 计划 `docs/superpowers/plans/2026-12-31-layout-overflow-clip-foundation.md` 全部 `69/69` 个步骤已勾选，执行状态更新为“已完成并归档。”
- 已批准且冻结的 `proposal.md`、`design.md` 与十份 `specs/**/spec.md` 正文未修改；归档后已同步主规格，尚未创建分支、尚未提交或推送。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-review.md`、归档前一致性复核 `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-consistency.md` 与归档后复核 `docs/superpowers/reviews/2026-12-31-layout-overflow-clip-foundation-archive-consistency.md` 均记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（版本 `1.12`）与本节已同步 `Overflow::Clip`、受限 `overflow-clip-margin`、五变体聚合优先级、独立级联、静态非滚动语义与未实现边界；`docs/framework-blueprint.md` 第 `1.10`/`1.11` 历史版本记录保留其当时的能力缺口语境。

### 25.4 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码，按用户指令忽略。
- 本轮 `design_change = false`、`ui = false`，按路由跳过 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查；渲染证据来自真实 CPU/GPU 离屏静态裁剪边距场景测试。
- 本轮仅完成 `Overflow::Clip` 与静态裁剪边距基础子集，不代表完整 CSS overflow 或完整布局/滚动系统；完整 CSS `overflow-clip-margin` 语法（`content-box`/`padding-box`、百分比与滚动耦合）、`clip-path`、遮罩、圆角裁剪、滚动条、惯性/平滑/吸附、滚动事件协议、完整 CSS 滚动/固定/sticky 包含块、`transform`/`translate`、grid、增量布局、原生窗口/IME/pointer capture 与完整无障碍仍未实现。
- 第 1–24 节为历史迭代记录，其中归档、审批、测试数量与能力边界属于对应历史时点；本轮交付判断以第 25 节、ECC 审查报告、归档后一致性复核报告与 `.codex/delivery-state.json` 为准。

## 26. 2026-12-31：静态 transform translate 基础迭代

### 26.1 完整质量门禁命令与结果

以下命令均在 `layout-transform-translate-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-transform-validate-final/`，全部退出码为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-lang --test compile_fail -- --nocapture
cargo test -p rgui-lang --test style_transform
cargo test -p rgui-lang --test style_transform_macro
cargo test -p rgui-lang --test layout_transform_translate
cargo test -p rgui-lang --test layout_transform_clipping
cargo test -p rgui-lang --test layout_transform_numeric
cargo test -p rgui-runtime --test transform_translate -- --nocapture
cargo test -p rgui-vertical-slice --test transform_translate -- --nocapture
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-transform-translate-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `78` 个 test-result 分组，`429 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed`（依赖方向 `6`、渲染约束 `1`、运行期依赖约束 `2`）。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，测试驱动 `1 passed`；trybuild 实际报告 `6 pass / 128 fail`，共 `134` 个编译期夹具，其中 `fail` 为预期编译失败夹具。
- `cargo test -p rgui-lang --test style_transform`：退出码 `0`，`3 passed / 0 failed`，覆盖 `Transform` 根导入/构造/trait、缺省值、独立级联与既有样式字段兼容。
- `cargo test -p rgui-lang --test style_transform_macro`：退出码 `0`，`1 passed / 0 failed`，覆盖单/双参数、有符号/小数/裸数字/`px`/ASCII 空白、重复声明取最后一次与 `-0.0` 归一化。
- `cargo test -p rgui-lang --test layout_transform_translate`：退出码 `0`，`4 passed / 0 failed`，覆盖嵌套传播、相对/绝对非固定后代、滚动范围与粘性求解输入不变量、固定边界重置与嵌套固定隔离。
- `cargo test -p rgui-lang --test layout_transform_clipping`：退出码 `0`，`4 passed / 0 failed`，覆盖最终盒更新、祖先最终边框裁剪、固定子树逃逸、裁剪边距与逐轴溢出组合、移出/移回可见性恢复与显示/命中一致。
- `cargo test -p rgui-lang --test layout_transform_numeric`：退出码 `0`，`2 passed / 0 failed`，覆盖非有限值/`-0.0`/有限极值归一化、零视口、极端嵌套与重复布局确定性。
- `cargo test -p rgui-runtime --test transform_translate -- --nocapture`：退出码 `0`，`3 passed / 0 failed`，覆盖非有限/极值状态安全、平移后裁剪/层叠按钮命中与事件冒泡、滚动/同步重放确定性。
- `cargo test -p rgui-vertical-slice --test transform_translate -- --nocapture`：退出码 `0`，`4 passed / 0 failed`；stderr 输出 `transform scene max channel diff: 0` 与 `zero-translate baseline max channel diff: 0`，未触发 `GpuUnavailable`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，既有垂直切片双后端运行完成，仅输出上述第三方依赖提示。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 为 `11` packages / `11` workspace members，未新增 crate 或第三方依赖。
- `openspec validate layout-transform-translate-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-translate-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

### 26.2 实现、安全与一致性摘要

- **公开 API 与样式级联**：`rgui-lang` 根模块重导出 `Transform::Translate { x: f32, y: f32 }`，派生 `Debug + Clone + Copy + PartialEq`；`Style` 新增 `pub transform: Option<Transform>` 且缺省为 `None`；`Style::apply_over` 使用 `other.transform.or(self.transform)` 独立级联，不覆盖或重置其他样式字段。
- **编译期宏语法与诊断**：`rgui-macros/src/css.rs` 仅在编译期接受精确小写 `translate(x)` 或 `translate(x, y)`，坐标支持可选单个 `+`/`-`、ASCII 数字、至多一个小数点、可选小写 `px` 与参数周围 ASCII 空白，裸数字按像素，单参数令 `y = 0`，重复声明取最后一次，`-0.0` 归一化为 `0.0`，直接展开为公开枚举字面量。`rotate`/`scale`/`skew`/`transform-origin`、多函数列表、`none`、百分比、`calc()`、表达式、科学计数法、`NaN`/`infinite`、超 `f32`、错误大小写、函数名与括号间空白、符号与数字或单位间空白、空参数、额外逗号与畸形括号均在编译期报错，诊断包含 `transform` 语境，不生成运行期 CSS 解析路径。
- **最终视觉累计与布局不变量**：`LayoutNode.translate: Point` 保存节点自身归一化视觉贡献，不含祖先累计。最终视觉阶段按祖先滚动、相对偏移、粘性视觉位移、祖先与自身 `translate` 的确定顺序累计；`translate` 不改变正常流、尺寸、兄弟/父尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、滚动范围/偏移、粘性求解输入、绝对包含块或层叠顺序。
- **固定边界与裁剪/查询统一**：`Position::Fixed` 边界重置祖先滚动、相对偏移、粘性位移、继承 `translate` 与继承裁剪基准，仅保留自身 `translate` 与目标视口包含块；嵌套固定再次重置，固定节点自身 `translate` 继续向固定子树内非固定后代传播。最终 `border_box`/`content_box` 更新后，`clip_rect`、`visible`、`display_list` 与 `hit_test` 统一消费最终几何；节点最终边框盒裁剪非固定后代，固定子树逃逸祖先裁剪，移出有效区域后不可见不可命中、移回后恢复。
- **数值安全与确定性**：非有限 `x`/`y` 归一化为 `0.0`，有限值钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`，`-0.0` 归零；视觉累计使用 `f64` 中间值并钳制到安全范围，最终坐标有限、宽高非负且 `content_box` 不越出 `border_box`。零视口、极端嵌套与重复布局保持逐项一致。
- **安全与依赖约束**：未新增 crate、第三方依赖或反向 DAG 边；工作区 `unsafe_code = "deny"` 保持，生产源码与宏代码无新增 `unsafe`，未引入运行期 CSS 解析器、JIT/VM/GC；依赖方向、渲染一致性与运行期约束检查全部通过。

### 26.3 OpenSpec、任务、计划与一致性说明

- `layout-transform-translate-foundation` 的变更产物包含 `13` 份 delta specs，合计 `128 Requirements / 567 Scenarios`；批准产物共 `16` 个，即 `proposal.md`、`design.md`、`tasks.md` 与十三份实际规格。
- 逐文件规格计数（Requirements / Scenarios）：`compile-time-language` `5 / 13`、`headless-interaction-runtime` `11 / 51`、`layout-absolute-positioning` `12 / 68`、`layout-fixed-positioning` `12 / 53`、`layout-overflow-clip` `8 / 20`、`layout-overflow-clipping` `8 / 54`、`layout-per-axis-overflow` `11 / 33`、`layout-relative-positioning` `11 / 56`、`layout-scroll-container` `12 / 53`、`layout-stacking-contexts` `10 / 32`、`layout-sticky-positioning` `10 / 37`、`layout-transform-translate` `9 / 24`、`layout-tree-foundation` `9 / 73`。
- 已执行 `openspec archive layout-transform-translate-foundation --yes --json`，退出码 `0`，归档至 `openspec/changes/archive/2026-12-31-layout-transform-translate-foundation`。
- 归档后校验结果：`openspec list --json` 退出码 `0` 且 `changes: []`；`openspec validate --archived --strict --no-interactive` 退出码 `0`（`17 passed / 0 failed`）；`openspec validate --specs --no-interactive` 退出码 `0`（`20 passed / 0 failed`）；`openspec validate layout-transform-translate --type spec --strict --no-interactive` 退出码 `0`（`Specification 'layout-transform-translate' is valid`）。`openspec validate --specs --strict --no-interactive` 退出码 `1`（`8 passed / 12 failed`），仅因 `headless-interaction-runtime`、`layout-absolute-positioning`、`layout-fixed-positioning`、`layout-flex-wrap`、`layout-overflow-clip`、`layout-overflow-clipping`、`layout-per-axis-overflow`、`layout-relative-positioning`、`layout-scroll-container`、`layout-stacking-contexts`、`layout-sticky-positioning`、`layout-tree-foundation` 中的超 500 字符需求正文警告；该严格 lint 失败未阻塞非严格主规格校验、归档校验或本轮功能验证，也未改写已批准或历史规格正文来掩盖该警告。`openspec/specs` 中无 `ADDED/MODIFIED/REMOVED/RENAMED Requirements` 操作头残留。
- 归档后的 `openspec/changes/archive/2026-12-31-layout-transform-translate-foundation/tasks.md` 全部 `23/23` 项已勾选；Superpowers 计划 `docs/superpowers/plans/2026-12-31-layout-transform-translate-foundation.md` 全部 `33/33` 个步骤已勾选，执行状态更新为“已完成并归档。”
- 已批准且冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文未修改；归档后已同步主规格，尚未创建分支、尚未提交或推送。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-review.md`、归档前一致性复核 `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-consistency.md` 与归档后复核 `docs/superpowers/reviews/2026-12-31-layout-transform-translate-foundation-archive-consistency.md` 均记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（版本 `1.13`）与本节已同步静态 `translate` API/语法/级联、最终视觉累计、固定隔离、裁剪/显示/命中统一、数值安全与完整 CSS transform 非目标；`docs/framework-blueprint.md` 中 `1.10`–`1.12` 历史版本行按各自历史时点保留。

### 26.4 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码，按用户指令忽略。
- 本轮 `design_change = false`、`ui = false`，按路由跳过 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查（`a11y_checked = false`）；渲染证据来自真实 CPU/GPU 离屏平移场景测试。
- 本轮仅完成受限静态 `transform: translate(...)` 基础子集，不代表完整 CSS transform；`rotate`/`scale`/`skew`、`transform-origin`、百分比/`calc()`/多函数/三维变换、动画、矩阵组合、完整 CSS 固定包含块条件、由 `transform` 触发的层叠上下文、grid、增量布局、原生窗口/IME/pointer capture 与完整无障碍仍未实现。
- 第 1–25 节为历史迭代记录，其中归档、审批、测试数量与能力边界属于对应历史时点；本轮交付判断以第 26 节、ECC 审查报告、归档后一致性复核报告与 `.codex/delivery-state.json` 为准。

## 27. 2026-12-31：有效 transform 包含块与层叠上下文基础迭代

### 27.1 完整质量门禁命令与结果

以下命令均在 `layout-transform-containment-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-transform-containment-verify/`。除明确标注的严格 lint 退出码 `1` 外，其余已执行命令退出码均为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-vertical-slice --test transform_containment -- --nocapture
cargo test -p rgui-vertical-slice --test transform_translate -- --nocapture
cargo test -p rgui-runtime --test transform_translate -- --nocapture
cargo test -p rgui-lang --test layout_transform_containment
cargo test -p rgui-lang --test layout_stacking_contexts
cargo test -p rgui-lang --test layout_transform_clipping
cargo test -p rgui-lang --test layout_transform_numeric
cargo test -p rgui-lang --test layout_transform_translate
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate --all --no-interactive
openspec validate layout-transform-containment-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异（`01-fmt.log`）。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示（`02-clippy.log`）。
- `cargo test --workspace --all-features`：退出码 `0`，共 `80` 个 test-result 分组，`454 passed / 0 failed / 0 ignored`，日志无 `GpuUnavailable`（`03-workspace-test.log`）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed / 0 ignored`，依赖方向、CPU/GPU 渲染约束与运行期依赖约束均通过（`01-command.log`）。
- `cargo test -p rgui-vertical-slice --test transform_containment -- --nocapture`：退出码 `0`，`2 passed / 0 failed`；输出 `transform containment scene max channel diff: 0` 与 `untransformed fixed baseline max channel diff: 0`，无 `GpuUnavailable`（`02-command.log`）。
- `cargo test -p rgui-vertical-slice --test transform_translate -- --nocapture`：退出码 `0`，`4 passed / 0 failed`；输出 `zero-translate baseline max channel diff: 0` 与 `transform scene max channel diff: 0`，无 `GpuUnavailable`（`03-command.log`）。
- `cargo test -p rgui-runtime --test transform_translate -- --nocapture`：退出码 `0`，`7 passed / 0 failed`，覆盖 `Auto` 原子层叠命中、条件固定祖先裁剪与滚轮搜索、零平移及条件固定同步重放（`04-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_containment`：退出码 `0`，`11 passed / 0 failed`，覆盖有效 `transform` 选择、根/自身候选、零尺寸候选、粘性滚动参考、`Auto` 上下文显示/命中与布局/滚动/粘性输入不变量（`05-command.log`）。
- `cargo test -p rgui-lang --test layout_stacking_contexts`：退出码 `0`，`20 passed / 0 failed`，覆盖显式零平移与 `None` 差异、`Auto` 原子边界、整数分组与定位/溢出不建上下文（`06-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_clipping`：退出码 `0`，`5 passed / 0 failed`，覆盖有效 `transform` 祖先对固定子树的裁剪累计（`07-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_numeric`：退出码 `0`，`4 passed / 0 failed`，覆盖非有限平移仍保留有效身份、重复布局与极端/零视口确定性（`08-command.log`）。
- `cargo test -p rgui-lang --test layout_transform_translate`：退出码 `0`，`5 passed / 0 failed`，覆盖条件固定祖先视觉累计、无有效 `transform` 祖先时的固定隔离及嵌套固定（`09-command.log`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，既有垂直切片双后端运行完成（`10-command.log`）。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 为 `11` packages / `11` workspace members，未新增 crate 或第三方依赖（`11-command.log`）。
- `openspec validate --all --no-interactive`：退出码 `0`，`21 passed / 0 failed`（`12-command.log`）。
- `openspec validate layout-transform-containment-foundation --strict --no-interactive`：退出码 `1`，输出 `41` 条需求正文超过 `500` 字符的 `WARNING`，无解析或结构 error；未修改冻结的已批准规格正文来掩盖该非阻断 lint（`13-command.log`）。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记（`14-command.log`）。
- 全部 15 份日志中均未出现 `GpuUnavailable`。

### 27.2 实现、安全与一致性摘要

- **有效 `transform` 身份**：`NormalizedStyle` 新增 `has_transform: bool` 并直接取原始 `Style.transform.is_some()`；显式 `translate(0, 0)` 与非有限值归零后仍为有效 `transform`，不得用 `LayoutNode.translate == (0, 0)` 反推存在性。`NodeVisualMeta.nearest_transform_block` 记录祖先候选的正常流 `content_box`。
- **层叠上下文与原子排序**：根节点始终建立上下文；非根节点在显式整数 `z_index` 或有效 `transform` 时建立上下文，并公开兼容的 `stacking_context` 元数据。`ZIndex::Auto + 有效 transform` 保留正常流组身份但作为原子成员参与父级排序，其内部负整数、正常流和正整数后代不逃逸；整数上下文继续按负整数、正常流/`Integer(0)`、正整数分组并以原树先序决胜。
- **绝对与固定包含块**：绝对节点选择最近 `Position != Static` 或有效 `transform` 祖先的正常流 `content_box`，不使节点自身成为自身包含块；固定节点选择最近有效 `transform` 祖先的 `content_box`，无候选时回退目标视口；根或节点自身可作为其后代的候选，零尺寸候选不被跳过。
- **固定条件隔离与最终消费**：`LayoutTree::is_fixed_viewport_isolated(id)` 仅对“固定节点且无有效 `transform` 祖先”返回 `true`，交互运行时滚轮祖先搜索消费该结果。有效 `transform` 祖先存在时，固定节点累计祖先滚动、相对/粘性位移、`translate` 与祖先裁剪；无有效祖先时维持既有视口边界重置和嵌套固定重锚定。最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 统一驱动显示列表和命中测试，CPU/GPU 消费同一 `DisplayList`。
- **布局不变量与数值安全**：有效 `transform` 不改变正常流、尺寸、flex、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入；非有限值归零、`-0.0` 归零、有限极值钳制、`f64` 中间累计，零视口和重复布局保持有限确定。
- **安全与依赖红线**：工作区 `unsafe_code = "deny"` 保持；未新增 `unsafe`、crate、第三方依赖或反向 DAG 边，未引入运行期 CSS 解析器、JIT/VM/动态引擎或 tracing GC；`rgui-workspace-checks` `9 passed` 与元数据 `11/11` 共同验证依赖及渲染约束。

### 27.3 OpenSpec、任务、计划与一致性说明

- `layout-transform-containment-foundation` 包含 `14` 份 delta specs，合计 `196 Requirements / 217 Scenarios`；已批准且冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文未修改。
- `openspec validate --all --no-interactive` 通过 `21/21`；严格校验仅因 `41` 条超长需求正文警告返回退出码 `1`，无结构错误。该严格 lint 失败已如实记录，不作为已通过的命令证据，也不改写冻结规格掩盖。
- `openspec/changes/layout-transform-containment-foundation/tasks.md` 全部 `17/17` 项已勾选；Superpowers 计划 `docs/superpowers/plans/2026-12-31-layout-transform-containment-foundation.md` 全部 `21/21` 个步骤已勾选，执行状态更新为“已完成实现、验证与一致性复核。”
- ECC 审查报告 `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-31-layout-transform-containment-foundation-consistency.md` 均记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（当前版本 `1.14`）与本节已同步有效 `transform` 身份、`Auto` 原子上下文、绝对/固定 `content_box` 候选、固定条件隔离、最终显示/命中/运行时消费与完整 CSS transform 非目标；蓝图中的 `1.8`、`1.13` 历史版本行保留对应历史时点语义。
- 本轮尚未归档 `layout-transform-containment-foundation`、尚未同步主规格、尚未创建分支、尚未提交或推送；交付审批仍需用户确认。

### 27.4 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响 Clippy、编译或测试退出码。
- 本轮 `design_change = false`、`ui = false`，未启用 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查（`a11y_checked = false`）；渲染证据来自真实 CPU/GPU 离屏 `DisplayList` 一致性测试。
- 本轮完成的是受限静态 `transform: translate(...)` 之上的有效 `transform` 包含块与层叠上下文基础，不代表完整 CSS transform 或完整 CSS 层叠/包含块模型；`rotate`/`scale`/`skew`/`transform-origin`/百分比/`calc()`/多函数/三维变换、动画与矩阵组合、`filter`/`contain`/完整滚动容器等其余固定包含块条件、`opacity`/`filter`/`isolation` 等完整层叠条件、grid、增量布局、文本测量、原生窗口/IME/pointer capture 与完整无障碍仍未实现。
- 第 1–26 节为历史迭代记录，其中归档、审批、测试数量与能力边界属于对应历史时点；当前交付判断以第 27 节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 28. 2026-12-31：静态 scale 与 transform-origin 基础迭代

### 28.1 完整质量门禁命令与结果

以下命令均在 `layout-transform-scale-origin-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-transform-scale-origin-verify-20261231-212558/`，18 条命令退出码均为 `0`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-lang --test style_scale_origin
cargo test -p rgui-lang --test style_transform_scale_macro
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-lang --test layout_transform_scale
cargo test -p rgui-lang --test layout_transform_scale_clipping
cargo test -p rgui-lang --test layout_transform_scale_containment
cargo test -p rgui-lang --test layout_transform_scale_numeric
cargo test -p rgui-lang --test layout_transform_scale_queries
cargo test -p rgui-runtime --test transform_scale
cargo test -p rgui-vertical-slice --test transform_scale
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-transform-scale-origin-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异（`01-fmt.log`）。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示（`02-clippy.log`）。
- `cargo test --workspace --all-features`：退出码 `0`，共 `89` 个 test-result 分组，`486 passed / 0 failed / 0 ignored`，日志无 `GpuUnavailable`（`03-workspace-test.log`）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，合计 `9 passed / 0 failed`，依赖方向、CPU/GPU 渲染约束与运行期依赖约束均通过（`04-workspace-checks.log`）。
- `cargo test -p rgui-lang --test style_scale_origin`：退出码 `0`，`2 passed / 0 failed`，覆盖 `Point`/`Scale` 公开导出、`Transform` trait、`transform`/`transform-origin` 独立级联与 `LayoutNode` 公开字段（`05-style-scale-origin.log`）。
- `cargo test -p rgui-lang --test style_transform_scale_macro`：退出码 `0`，`1 passed / 0 failed`，覆盖 `scale(...)` 单/双参数与 `transform-origin` 编译期展开（`06-style-transform-scale-macro.log`）。
- `cargo test -p rgui-lang --test compile_fail`：退出码 `0`，trybuild 驱动 `1 passed / 0 failed`，合法夹具与全部非法语法夹具通过（`07-compile-fail.log`）。
- `cargo test -p rgui-lang --test layout_transform_scale`：退出码 `0`，`6 passed / 0 failed`，覆盖中心原点、显式原点、自身先于祖先链、多祖先缩放、平移/缩放归一化字段、粘性位移进入缩放链（`08-layout-transform-scale.log`）。
- `cargo test -p rgui-lang --test layout_transform_scale_clipping`：退出码 `0`，`6 passed / 0 failed`，覆盖 `overflow-clip-margin` 本地先扩展再缩放、缩放祖先裁剪、逐轴裁剪、负/零缩放覆盖、条件固定裁剪隔离与多级缩放乘积（`09-layout-transform-scale-clipping.log`）。
- `cargo test -p rgui-lang --test layout_transform_scale_containment`：退出码 `0`，`4 passed / 0 failed`，覆盖正常流/滚动/粘性/源树不变量、未缩放包含块、单设原点不建立上下文、固定节点条件祖先链（`10-layout-transform-scale-containment.log`）。
- `cargo test -p rgui-lang --test layout_transform_scale_numeric`：退出码 `0`，`4 passed / 0 failed`，覆盖非有限/极值/负零、零视口与 16 层混合变换链确定性（`11-layout-transform-scale-numeric.log`）。
- `cargo test -p rgui-lang --test layout_transform_scale_queries`：退出码 `0`，`4 passed / 0 failed`，覆盖缩放后显示列表与命中统一消费最终几何、负缩放反射、空裁剪/零尺寸、祖先零缩放隐藏后代（`12-layout-transform-scale-queries.log`）。
- `cargo test -p rgui-runtime --test transform_scale`：退出码 `0`，`2 passed / 0 failed`，覆盖缩放/裁剪后命中、焦点、`click` 冒泡、同步重放与负/零缩放输入归一化（`13-runtime-transform-scale.log`）。
- `cargo test -p rgui-vertical-slice --test transform_scale`：退出码 `0`，`1 passed / 0 failed`，对最终缩放场景执行 CPU/GPU 像素断言并验证测试内通道差阈值为 `<= 3`；日志未记录具体最大通道差（`14-vertical-slice-transform-scale.log`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`（`15-vertical-slice-both.log`）。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`（`16-cargo-metadata.log`）。
- `openspec validate layout-transform-scale-origin-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-scale-origin-foundation' is valid`（`17-openspec-strict.log`）。
- `git diff --check`：在本轮全部文档与审查报告完成后重新执行，退出码 `0`，无空白错误（`18-git-diff-check.log`）。

### 28.2 实现语义、安全红线与一致性摘要

- **公开 API 与编译期语法**：`Transform::{Translate { x, y }, Scale { x, y }}`、`Style.transform_origin: Option<Point>`、`LayoutNode.translate`/`scale`/`transform_origin` 与 `rgui_lang::Point` 根重导出已落地；`transform` 与 `transform_origin` 在 `Style::apply_over` 中独立执行 `other.or(self)`。`style!` 精确、大小写敏感地接受 `scale(s)`、`scale(sx, sy)` 与 `<x> <y>` 原点，并在编译期拒绝单位、百分比、关键字、表达式、科学计数法、非有限值、越界值与错误 token；无运行期 CSS 解析器。
- **有效身份与原点**：有效 `transform` 严格依据原始 `Style.transform.is_some()`，显式 `translate(0, 0)`、`scale(0)`、负缩放、`scale(1, 1)` 与非有限归一化后仍保留身份，仅设置 `transform_origin` 不产生有效 `transform`。`translate`/`scale` 只记录自身贡献；`transform_origin` 位于未缩放本地边框盒坐标，缺省为 `(width / 2.0, height / 2.0)`。
- **受限轴对齐视觉链**：未缩放基准包含正常流、祖先滚动、相对偏移与粘性位移；随后应用节点自身 `translate` 或围绕原点缩放，再按最近祖先到根祖先顺序应用变换，多祖先缩放逐轴相乘。负缩放按端点 `min/max` 归一化，零缩放轴最终不可见且不可命中；缩放不回写正常流、尺寸、flex、滚动范围/偏移、粘性求解、包含块或布局树关系。
- **裁剪、包含块与层叠**：`overflow-clip-margin` 仅在有效 `Clip` 轴先按未缩放本地边框扩展，再随自身与祖先缩放链缩放；最终 `clip_rect`、`visible`、`display_list`、`hit_test` 统一消费最终视觉几何。包含块、层叠上下文资格、`Auto` 原子上下文和固定隔离继续使用未缩放数据；无有效 `transform` 祖先的固定节点保持视口隔离，有有效祖先时继续消费祖先缩放链与裁剪。
- **双后端与运行时**：CPU/GPU 继续共同消费同一份 `DisplayList`，不新增通用 `Affine` 绘制命令或后端分支；无窗口运行时消费最终命中与 `stacking_order`。相关测试与双后端命令均退出码 `0` 且日志无 `GpuUnavailable`，但本轮日志未记录具体 CPU/GPU 最大通道差，因此不声称通道差为 `0`。
- **数值安全与确定性**：`MAX_TRANSFORM_SCALE = 1_000_000.0`、`MAX_CHAIN_SCALE = 1_000_000_000_000.0`、`MAX_CHAIN_OFFSET = MAX_LAYOUT_EXTENT as f64 * 16.0`；`Scale` 非有限分量归 `1.0`，`transform_origin` 非有限分量归 `0.0`，有限值按各自界限钳制，`-0.0` 归 `0.0`；零视口、极值、负缩放、零缩放与 16 层混合链保持有限、确定、无 panic。
- **安全与依赖红线**：工作区 `unsafe_code = "deny"` 保持；未新增 `unsafe`、crate、第三方依赖、反向 DAG 边、运行期 CSS 解析器、JIT/VM/GC 或通用 `Affine` 绘制命令；`rgui-workspace-checks` `9 passed` 与元数据 `11/11` 共同验证依赖及渲染约束。

### 28.3 OpenSpec、任务、计划与一致性说明

- 活动变更 `openspec/changes/layout-transform-scale-origin-foundation/` 包含 `15` 份 delta specs，合计 `247 Requirements / 281 Scenarios`；已批准且冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文保持可审批状态未修改。
- `openspec validate layout-transform-scale-origin-foundation --strict --no-interactive` 退出码 `0`，输出 `Change 'layout-transform-scale-origin-foundation' is valid`。
- `openspec/changes/layout-transform-scale-origin-foundation/tasks.md` 全部 `21/21` 项已勾选；Superpowers 计划 `docs/superpowers/plans/2026-12-31-layout-transform-scale-origin-foundation.md` 全部 `33/33` 个步骤已勾选。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-31-layout-transform-scale-origin-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-31-layout-transform-scale-origin-foundation-consistency.md` 均记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（当前版本 `1.15`）与本节已同步 `scale`、`transform-origin`、数值限制、最终轴对齐变换链与剩余完整 CSS transform 边界；蓝图历史行保留对应历史时点语义。
- 本轮尚未同步主规格、尚未归档 `layout-transform-scale-origin-foundation`、尚未创建分支、尚未提交或推送；交付审批仍需用户明确批准。

### 28.4 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码。
- 本轮 `design_change = false`、`ui = false`，未启用 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查（`a11y_checked = false`）。
- 第 14 条垂直切片测试与第 15 条双后端命令均无 `GpuUnavailable`，但未使用 `--nocapture` 记录具体 CPU/GPU 最大通道差；交付证据不包含“通道差为 `0`”的结论。
- 本轮完成的是受限静态 `scale`、`transform-origin` 与轴对齐变换链基础，不代表完整 CSS transform；`rotate`、`skew`、多函数、百分比/`calc()`、三维变换、通用 `Affine` 与完整 CSS transform 仍属后续，动画、完整固定包含块条件、其余层叠上下文、grid、增量布局与完整无障碍亦未实现。
- 第 1–27 节为历史迭代记录，其中归档、审批、测试数量与能力边界属于对应历史时点；当前交付判断以第 28 节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 29. 2026-12-31：受限二维通用仿射、rotate 与精确凸裁剪基础迭代

### 29.1 完整质量门禁命令与结果

以下结果来自实现完成、文档补齐后真实复跑的 `/tmp/rgui-transform-rotate-verify-20270101-final2/`。补齐第 29 节前的首轮日志位于 `/tmp/rgui-transform-rotate-verify-20270101-final/`，当时 23 条命令中 20 条退出码为 `0`，`workspace-test`、`workspace-checks` 与 `docs-test` 因缺少本节的 `## 29. 2026-12-31` 标题而失败；补入本节后在 `final2` 完整复跑，23 条命令退出码均为 `0`。

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-workspace-checks --test transform_rotate_docs
cargo test -p rgui-graphics-core --test affine_convex
cargo test -p rgui-graphics-core --test render_affine
cargo test -p rgui-lang --test style_rotate_affine_api
cargo test -p rgui-lang --test style_transform_rotate_macro
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-lang --test layout_transform_rotate_affine
cargo test -p rgui-lang --test layout_transform_rotate_clipping
cargo test -p rgui-lang --test layout_transform_rotate_containment
cargo test -p rgui-lang --test layout_transform_rotate_display
cargo test -p rgui-lang --test layout_transform_rotate_hit
cargo test -p rgui-lang --test layout_transform_rotate_numeric
cargo test -p rgui-runtime --test transform_rotate
cargo test -p rgui-vertical-slice --test transform_rotate_render -- --nocapture
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-transform-rotate-affine-foundation --strict --no-interactive
git diff --check
scripts/check-target-size.sh
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异（`fmt.log`）。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，workspace 源码无 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示（`clippy.log`）。
- `cargo test --workspace --all-features`：退出码 `0`，共 `102` 个 test-result 分组，`532 passed / 0 failed / 0 ignored`，日志无 `GpuUnavailable`（`workspace-test.log`）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`6` 个 test-result 分组合计 `10 passed / 0 failed`；依赖方向、CPU/GPU 渲染一致性、运行期依赖约束与第 1.16 文档检查均通过（`workspace-checks.log`）。
- `cargo test -p rgui-workspace-checks --test transform_rotate_docs`：退出码 `0`，`1 passed / 0 failed`，确认 `docs/language-subset.md`、`docs/layout-geometry.md` 与本节满足版本 `1.16` 文档断言（`docs-test.log`）。
- `rgui-graphics-core` 专项：`affine_convex` `10 passed / 0 failed`，`render_affine` `2 passed / 0 failed`，覆盖仿射数值、逆变换、凸多边形求交、`Clip` 非 `Copy` 与渲染命令消费（`affine-convex.log`、`render-affine.log`）。
- 样式与编译期语法专项：`style_rotate_affine_api` `2 passed / 0 failed`，`style_transform_rotate_macro` `2 passed / 0 failed`，`compile_fail` trybuild 驱动 `1 passed / 0 failed`，覆盖严格 `rotate(<angle>deg)`、合法夹具与拒绝矩阵（`style-api.log`、`style-macro.log`、`compile-fail.log`）。
- 布局专项：`layout_transform_rotate_affine` `3 passed / 0 failed`、`layout_transform_rotate_clipping` `5 passed / 0 failed`、`layout_transform_rotate_containment` `2 passed / 0 failed`、`layout_transform_rotate_display` `1 passed / 0 failed`、`layout_transform_rotate_hit` `1 passed / 0 failed`、`layout_transform_rotate_numeric` `2 passed / 0 failed`（对应 `layout-affine.log`、`layout-clipping.log`、`layout-containment.log`、`layout-display.log`、`layout-hit.log`、`layout-numeric.log`）。
- 运行期与垂直切片专项：`rgui-runtime --test transform_rotate` `2 passed / 0 failed`；`rgui-vertical-slice --test transform_rotate_render -- --nocapture` `1 passed / 0 failed`，并真实打印 `rotated render max channel difference: 0`（`runtime-test.log`、`slice-test.log`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`，但未打印具体 CPU/GPU 最大通道差，因此不将该命令泛化为“通道差为 `0`”（`slice-run.log`）。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，`11 packages / 11 workspace members`（`metadata.log`）。
- `openspec validate layout-transform-rotate-affine-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-rotate-affine-foundation' is valid`（`openspec.log`）。
- `git diff --check`：退出码 `0`，无空白或冲突标记问题（`diff-check.log`）。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：1.63 GiB（1755353088 bytes）<= 限额 4.66 GiB（5000000000 bytes）`（`target-size.log`）。

### 29.2 实现语义、安全红线与一致性摘要

- **公开模型与迁移**：`rgui-graphics-core` 公开 `Affine2D`（2×3 `f32`、`f64` 中间计算）、`ConvexPolygon` 与 `Clip { rect, polygon }`；`Clip` 仅派生 `Debug, Clone, PartialEq`，不是 `Copy`。`FillRect`/`StrokeRect` 新增默认单位矩阵的 `affine`，`rgui-lang` 根模块重导出 `Affine2D` 与 `Point`。
- **编译期 rotate 语法**：`Transform::Rotate { degrees }` 与 `style!` 的严格小写 `rotate(<angle>deg)` 一一对应；仅接受约定有限数值与 `deg`，拒绝裸数字、`rad`/`turn`、百分比、`calc()`、表达式、科学计数法、非有限值、错误大小写、多函数与额外 token，不引入运行期 CSS 解析器。
- **最终仿射传播**：变换围绕未缩放本地 `transform_origin` 解析自身 `Scale`/`Rotate`；`Translate` 不使用原点。最终矩阵按 `parent ∘ own` 传播为 `local_to_final`，并生成精确 `border_polygon`、`content_polygon` 与 `clip_polygon`；正常流、尺寸、滚动范围/偏移、粘性求解、绝对/固定未缩放包含块不读取仿射。
- **精确裁剪与保守 AABB**：`overflow-clip-margin` 先在本地轴扩展，再随仿射变换并与祖先裁剪逐层做精确凸多边形求交；`clip_rect` 与 `Clip.rect` 仅作为保守 AABB/scissor。空交集、零面积、奇异矩阵与零缩放轴保持不可见/不可命中的一致语义。
- **命中、显示与运行时**：`hit_test` 按有限点 → `visible` → 精确 `clip_polygon.contains` → 逆仿射成功 → 逆映射有限 → 半开本地边框盒检查；`display_list` 跳过不可见或不可逆节点并以局部矩形、局部圆角/描边、`local_to_final` 与精确 `Clip` 生成命令。显示列表、命中和无窗口运行时只消费最终真值，无后端专属几何分支。
- **CPU/GPU 共享语义**：CPU 与 GPU 使用同一逆仿射、精确半平面裁剪与局部空间 SDF；CPU 以保守 AABB 扫描，GPU `UNIFORM_SIZE = 112` 并通过 `@group(0) @binding(1) var<storage, read> clip_planes` 读取半平面，scissor 仅作保守优化。旋转场景专项测试打印最大通道差 `0`；双后端命令未记录具体数值，未作超范围归零断言。
- **数值边界**：`Affine2D` 使用 `f64` 中间值、有限检查、相对奇异阈值与负零规范化；角度归一到 `(-180, 180]`，`0`/`±90`/`±180` 使用精确矩阵分量，非有限角度返回单位矩阵。专项测试覆盖极值、奇异、零/负缩放、负零与重复计算确定性。
- **安全与依赖红线**：未新增 `unsafe`、crate、第三方依赖、反向 DAG 边、运行期 CSS/几何字符串解析器、JIT/VM/动态解释器或 tracing GC；仅对既有 `bytemuck` 启用 `derive` 特性。`rgui-workspace-checks` 与 `cargo metadata` 已实际验证依赖、渲染和运行期约束。

### 29.3 OpenSpec、任务、计划与一致性说明

- 变更 `layout-transform-rotate-affine-foundation` 包含 `17` 份 delta specs，合计 `235 Requirements / 166 Scenarios`；已批准且冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文未改写，均已随变更归档至 `openspec/changes/archive/2027-01-01-layout-transform-rotate-affine-foundation/`。
- 已执行 `openspec archive layout-transform-rotate-affine-foundation --yes`，退出码 `0`，输出 `Change 'layout-transform-rotate-affine-foundation' archived as '2027-01-01-layout-transform-rotate-affine-foundation'.`、`Specs updated successfully.`；`17` 份 delta specs 已同步至主规格，主规格总计 `23` 个。
- 归档后校验结果：`openspec list --json` 退出码 `0` 且 `changes: []`；`openspec validate --archived --strict --no-interactive` 退出码 `0`（`20 passed / 0 failed`）；`openspec validate --specs --no-interactive` 退出码 `0`（`23 passed / 0 failed`，仅 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 两条既有长需求非阻塞警告）；`openspec validate layout-transform-rotate-affine --type spec --strict --no-interactive` 退出码 `0`（`Specification 'layout-transform-rotate-affine' is valid`）。`openspec validate --specs --strict --no-interactive` 退出码 `1`（`22 passed / 1 failed`），仅因 `layout-flex-wrap` 的上述两条既有长需求警告；未改写历史规格正文来消除警告。`openspec/specs` 中无 `ADDED/MODIFIED/REMOVED/RENAMED Requirements` 操作头残留。
- 归档后的 `openspec/changes/archive/2027-01-01-layout-transform-rotate-affine-foundation/tasks.md` 为 `24/24`，Superpowers 计划 `docs/superpowers/plans/2026-12-31-layout-transform-rotate-affine-foundation.md` 为 `45/45`，执行状态更新为“已完成并归档。”；归档前一致性复核 `docs/superpowers/reviews/2026-12-31-layout-transform-rotate-affine-foundation-consistency.md` 与归档后复核 `docs/superpowers/reviews/2026-12-31-layout-transform-rotate-affine-foundation-archive-consistency.md` 均记录 `open_findings = 0`、`findings_resolved = true`。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-31-layout-transform-rotate-affine-foundation-review.md` 记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（当前版本 `1.16`）与本节已同步通用仿射、`rotate`、精确凸裁剪、局部 SDF 与剩余非目标边界；蓝图历史版本行保留历史语义。
- 本轮已完成主规格同步与归档，尚未创建分支、提交或推送；归档后的交付门禁状态以 `.codex/delivery-state.json` 与真实门禁评估结果为准。

### 29.4 环境提示与能力边界

- 第三方依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有依赖链提示，不影响编译、Clippy 或测试退出码。
- 本轮 `design_change = false`、`ui = false`，未启用 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍审查（`a11y_checked = false`）。
- 只有 `slice-test.log` 明确记录旋转场景 CPU/GPU 最大通道差为 `0`；`slice-run.log` 未输出具体差异数值，不能据此声称所有场景全局通道差均为 `0`。
- 本轮完成的是受限二维通用仿射、严格 `rotate(<angle>deg)` 与精确凸裁剪基础，不代表完整 CSS transform；`skew`、多函数、百分比/`calc()`、三维变换、动画、完整固定包含块条件、其余层叠上下文、grid、增量布局与完整无障碍仍属后续。
- 第 1–28 节为历史迭代记录，其中归档、审批、测试数量与能力边界属于对应历史时点；当前判断以第 29 节、ECC 审查报告与 `.codex/delivery-state.json` 为准。

## 30. 2027-01-01：受限静态二维 `skew` 变换基础迭代

### 30.1 完整质量门禁命令与结果

以下结果来自实现完成、文档补齐后真实执行的完整质量门禁矩阵。32 条命令退出码均为 `0`，原始日志与逐项状态位于 `/tmp/rgui-transform-skew-verify-20270101-gate-final/` 与其中的 `status.tsv`。

```bash
cargo fmt --all
openspec validate layout-transform-skew-foundation --strict --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-workspace-checks --test transform_skew_docs
cargo test -p rgui-workspace-checks --test transform_rotate_docs
cargo test -p rgui-graphics-core --test affine_skew
cargo test -p rgui-graphics-core --test affine_convex
cargo test -p rgui-lang --test layout_skew_fields
cargo test -p rgui-lang --test layout_transform_skew_affine
cargo test -p rgui-lang --test layout_transform_skew_clipping
cargo test -p rgui-lang --test layout_transform_skew_containment
cargo test -p rgui-lang --test layout_transform_skew_display
cargo test -p rgui-lang --test layout_transform_skew_hit
cargo test -p rgui-lang --test layout_transform_skew_numeric
cargo test -p rgui-lang --test style_skew_api
cargo test -p rgui-lang --test style_transform_skew_macro
cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-graphics-cpu --test cpu_renderer
cargo test -p rgui-graphics-gpu --test gpu_backend
cargo test -p rgui-runtime --test transform_skew
cargo test -p rgui-lang --test layout_transform_rotate_affine
cargo test -p rgui-lang --test layout_transform_rotate_numeric
cargo test -p rgui-lang --test layout_transform_rotate_clipping
cargo test -p rgui-lang --test layout_transform_rotate_hit
cargo test -p rgui-runtime --test transform_rotate
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `cargo fmt --all`：退出码 `0`，完成工作区格式规范化；随后格式检查无差异（`fmt.log`、`fmt-check.log`）。
- `openspec validate layout-transform-skew-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-skew-foundation' is valid`（`openspec.log`）。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异（`fmt-check.log`）。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，workspace 源码无 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示（`clippy.log`）。
- `cargo test --workspace --all-features`：退出码 `0`，共 `114` 个 test-result 分组，`559 passed / 0 failed / 0 ignored`，日志无 `GpuUnavailable`（`workspace-test.log`）。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`7` 个 test-result 分组合计 `11 passed / 0 failed`；依赖方向、CPU/GPU 渲染一致性、运行期依赖约束、`rotate` 文档契约与 `skew` 文档契约均通过（`workspace-checks.log`）。
- `cargo test -p rgui-workspace-checks --test transform_skew_docs`：退出码 `0`，`1 passed / 0 failed`，确认差异文档满足版本 `1.17` 的 `skew` API、编译期语法、仿射、裁剪与验证断言（`docs-skew.log`）。
- `cargo test -p rgui-workspace-checks --test transform_rotate_docs`：退出码 `0`，`1 passed / 0 failed`，版本 `1.16` 的 `rotate` 文档契约无回归（`docs-rotate.log`）。
- `rgui-graphics-core` 专项：`affine_skew` `3 passed / 0 failed`、`affine_convex` `10 passed / 0 failed`，覆盖 `skew_degrees` 数值与周期性、逆矩阵奇异判定、凸多边形求交与裁剪契约（`affine-skew.log`、`affine-convex.log`）。
- 样式与编译期语法专项：`style_skew_api` `2 passed / 0 failed`、`style_transform_skew_macro` `1 passed / 0 failed`、`compile_fail` trybuild 驱动 `1 passed / 0 failed`；trybuild 夹具 `9 pass / 178 fail`（共 `187` 个）全部符合预期，覆盖严格小写 `skew(<angle>deg)`、双参数语法及拒绝矩阵（`style-skew-api.log`、`style-skew-macro.log`、`compile-fail.log`）。
- `skew` 布局专项：`layout_skew_fields` `2 passed / 0 failed`、`layout_transform_skew_affine` `2 passed / 0 failed`、`layout_transform_skew_clipping` `3 passed / 0 failed`、`layout_transform_skew_containment` `2 passed / 0 failed`、`layout_transform_skew_display` `1 passed / 0 failed`、`layout_transform_skew_hit` `1 passed / 0 failed`、`layout_transform_skew_numeric` `3 passed / 0 failed`，覆盖字段归一化与钳制、`T(origin) ∘ Skew ∘ T(-origin)` 传播、精确凸裁剪、显示/命中跳过和数值奇异规则（对应 `layout-skew-fields.log`、`layout-affine.log`、`layout-clipping.log`、`layout-containment.log`、`layout-display.log`、`layout-hit.log`、`layout-numeric.log`）。
- CPU/GPU 与运行期专项：`rgui-graphics-cpu --test cpu_renderer` `16 passed / 0 failed`、`rgui-graphics-gpu --test gpu_backend` `4 passed / 0 failed`、`rgui-runtime --test transform_skew` `2 passed / 0 failed`，无 `GpuUnavailable`（`cpu-renderer.log`、`gpu-backend.log`、`runtime-skew.log`）。
- `rotate` 回归专项：`layout_transform_rotate_affine` `3 passed / 0 failed`、`layout_transform_rotate_numeric` `2 passed / 0 failed`、`layout_transform_rotate_clipping` `5 passed / 0 failed`、`layout_transform_rotate_hit` `1 passed / 0 failed`、`rgui-runtime --test transform_rotate` `2 passed / 0 failed`（`layout-rotate-affine.log`、`layout-rotate-numeric.log`、`layout-rotate-clipping.log`、`layout-rotate-hit.log`、`runtime-rotate.log`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`；该入口未打印具体 CPU/GPU 最大通道差，因此不泛化为“通道差为 `0`”（`slice-run.log`）。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`；`Cargo.toml` 与 `Cargo.lock` 未修改（`metadata.log`）。
- `git diff --check`：退出码 `0`，无空白错误（`diff-check.log`）。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：1.67 GiB（1792720896 bytes）<= 限额 4.66 GiB（5000000000 bytes）`（`target-size.log`）。

### 30.2 实现语义、安全红线与一致性摘要

- **公开 API 与编译期语法**：`rgui-graphics-core` 新增 `Affine2D::skew_degrees(x_degrees, y_degrees)`；`rgui-lang` 根重导出继续提供 `Transform::Skew { x_degrees, y_degrees }`、`Style.transform` 与 `LayoutNode.skew_x_degrees`/`skew_y_degrees`。`style!` 仅在编译期接受严格小写 `skew(<angle>deg)` 与 `skew(<angle>deg, <angle>deg)`，单参数令 Y 为 `0°`；不引入运行期 CSS 解析器。
- **最终仿射传播**：`Skew` 围绕未缩放本地 `transform_origin` 解析自身 `T(origin) ∘ Skew ∘ T(-origin)`，最终矩阵沿祖先链严格按 `parent ∘ own` 复合为 `local_to_final`；正常流、尺寸、flex、滚动、粘性求解与未缩放包含块不读取仿射。
- **裁剪、显示、命中与运行时**：`overflow-clip-margin` 先在本地轴扩展，再随自身与祖先仿射变换并与祖先裁剪做精确凸多边形求交；`border_box`/`content_box`/`clip_rect` 保持精确多边形的保守 AABB。显示列表、命中测试和无窗口运行时统一消费最终几何与精确裁剪，奇异矩阵、零缩放轴或双轴 skew 退化时节点不可见、显示列表跳过且不可命中。
- **数值安全与奇异规则**：`skew` 存储角非有限归零、有限角钳制到 `±MAX_LAYOUT_EXTENT`、`-0.0` 归零，不按 `180°` 取模且不累计祖先；`Affine2D::skew_degrees` 以 `f64` 按 `180°` 周期求值，`0`/`45`/`90`/`135` 使用精确系数，正向 `90°` 钳制到 `MAX_AFFINE_COMPONENT`。`SINGULAR_REL_EPSILON = f32::EPSILON as f64`，逆矩阵同时校验行列式有限性、缩放与相对阈值，奇异时返回 `None`。
- **安全与依赖红线**：工作区 `unsafe_code = "deny"` 保持；未新增 `unsafe`、crate、第三方依赖、反向 DAG 边、运行期 CSS 解析器、JIT/VM/GC、GPU 专用 skew 分支或通用仿射之外的绘制命令。

### 30.3 OpenSpec、任务、计划与一致性说明

- 活动变更 `openspec/changes/layout-transform-skew-foundation/` 包含 `7` 份 delta specs，合计 `68 Requirements / 76 Scenarios`；已批准且冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文未修改。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-01-layout-transform-skew-foundation-review.md` 记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（当前版本 `1.17`）与本节已同步 `skew` 公开 API、编译期语法、布局字段、最终仿射/裁剪/命中语义、数值规则与剩余边界；蓝图历史版本行保留对应历史时点语义。
- 任务清单 `22/22`、计划步骤 `33/33` 已按交付总控在一致性阶段的全量收尾约定完成勾选，计划执行状态位于交付审批前；一致性复核报告 `docs/superpowers/reviews/2027-01-01-layout-transform-skew-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`。
- 当前停在 `delivery_approved` 前：尚未申请或获得交付批准，尚未同步主规格、尚未归档 `layout-transform-skew-foundation`、尚未创建分支、尚未提交或推送；规格同步与归档必须等待交付门禁通过后执行。

### 30.4 环境提示与能力边界

- 第三方依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有依赖链提示，不影响格式、Clippy、编译或测试退出码。
- 本轮 `design_change = false`、`ui = false`，未启用 UI UX Pro Max、Chrome CDP 桌面/移动端截图与无障碍检查（`a11y_checked = false`）。
- 本轮完成的是受限静态二维 `skew` 变换基础，不代表完整 CSS transform；仍未实现 `skewX`/`skewY`、多函数、百分比、`calc()`、三维变换、动画、`clip-path`，以及完整的固定包含块/层叠上下文、grid、增量布局与完整无障碍。
- 第 1–29 节为历史迭代记录；当前判断以第 30 节、ECC 审查报告与 `.codex/delivery-state.json` 为准。

## 31. 2027-01-01：受限静态二维 transform 列表基础迭代

### 31.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁复跑真实执行；原始日志与退出码位于 `/tmp/rgui-transform-list-verify-20270101-final-gate/`：

```bash
openspec validate layout-transform-list-foundation --strict --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-workspace-checks --test transform_list_docs
cargo test -p rgui-workspace-checks --test transform_rotate_docs
cargo test -p rgui-workspace-checks --test transform_skew_docs
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `openspec validate layout-transform-list-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-list-foundation' is valid`。
- `cargo fmt --all -- --check`：退出码 `0`、无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`；测试中的 `needless_borrow`、`err_expect` 与 `explicit_auto_deref` 三项发现已修复并复跑，仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `130` 个 test-result 分组，`618 passed / 0 failed / 0 ignored`，包含文档守卫与 trybuild 驱动。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `8` 个 test-result 分组，`12 passed / 0 failed`。
- `transform_list_docs`、`transform_rotate_docs` 与 `transform_skew_docs` 分别退出码 `0`，各为 `1 passed / 0 failed`；文档补齐后已修正历史文档守卫回归并复跑。
- `rgui-lang/tests/compile_fail.rs`：trybuild 驱动 `1 passed / 0 failed`；夹具共 `12 pass / 189 fail`（总计 `201` 个），全部符合预期，覆盖 1/2/8 项合法组合、显式单位、四函数混合、重复声明及非法分隔/参数/数量矩阵。
- 列表专项测试：`layout_transform_list_affine` `5`、`layout_transform_list_clipping` `3`、`layout_transform_list_containment` `5`、`layout_transform_list_geometry` `2`、`layout_transform_list_hit` `3`、`layout_transform_list_isolation` `1`、`layout_transform_list_metadata` `6`、`layout_transform_list_numeric` `3`、`layout_transform_list_singular` `2`；`style_transform_list_api` `4`、`style_transform_list_macro` `4`；`rgui-graphics-cpu` 与 `rgui-graphics-gpu` 的 `transform_list` 各 `6`；`rgui-runtime` 的 `transform_list` `6`；`rgui-vertical-slice` 的 `transform_list_render` `2`，均已通过。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU/GPU 双后端路径运行完成，日志无 `GpuUnavailable`；该入口未打印具体最大通道差，因此不作“通道差为 `0`”的断言。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，无新增依赖或 workspace 成员。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，记录为 `target 正常：1.78 GiB（1907277824 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

### 31.2 实现语义、安全红线与一致性摘要

- **公开 API 与编译期语法**：`rgui-lang` 新增并重导出 `MAX_TRANSFORM_FUNCTIONS = 8`、`TransformFunction`、固定内联 `TransformList`、`TransformListError` 与 `Transform::List`；`style!` 在编译期只接受 1–8 个以 ASCII 空白分隔的受限变换函数，单函数保留旧 `Transform` 变体，多函数生成 `Transform::List`，不折叠、不去重、不删除显式零或单位项，亦不引入运行期 CSS 解析器。
- **顺序、原点与传播**：布局从 `Affine2D::IDENTITY` 起步按顺序执行 `acc.after(function)` 得到 `F1 ∘ ... ∘ Fn`；整个列表只应用一次 `T(origin) ∘ list ∘ T(-origin)`，最终沿祖先链严格按 `parent ∘ own` 传播，最右函数先作用于点。
- **布局元数据与隔离**：`LayoutNode.transform_list` 记录自身规范化列表（无变换为 `None`、单函数为一项、列表保留顺序），恰有一项时旧标量字段沿用 1.17 规则，多函数时回退默认值；有效 transform、包含块与原子层叠上下文继续由原始 `Style.transform.is_some()` 决定。正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块不读取最终仿射。
- **精确几何与奇异降级**：非奇异列表产生有限精确 `local_to_final`、`border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随完整列表变换。命中按精确 `clip_polygon`、逆仿射与本地边框盒顺序执行；列表或组合奇异、近奇异、零缩放轴及非有限映射保持有限、确定、`inverse() = None`、`visible = false`、无 panic，显示列表跳过且不可命中。
- **双后端与安全红线**：CPU/GPU 继续消费同一显示列表、单一最终仿射与局部圆角/描边 SDF，无 GPU 专用列表分支，`UNIFORM_SIZE = 112` 及 uniform/storage 布局不变；未新增 `unsafe`、第三方 crate、反向 DAG 边、运行期 CSS 解析器、JIT/VM/GC 或动态解释器。`Cargo.toml`、各成员清单与 `Cargo.lock` 未变化，本轮未重跑 `cargo audit`/`cargo deny`，`rgui-workspace-checks` 已通过。
- **文档与夹具**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节已更新至 `1.18`，说明列表 API、语法、原点/顺序、裁剪/命中、成熟库评估与自研边界；旧 fail 夹具迁移为具体非法用例而非删除。仍未支持 `skewX`/`skewY`、逗号分隔列表、百分比、`calc()`、`matrix`/`matrix3d`、三维变换、动画、`clip-path`、完整固定包含块/层叠上下文、grid、增量布局与完整无障碍。
- **范围与门禁**：本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；活动变更含 `8` 份 delta specs，合计 `80 Requirements / 87 Scenarios`。当前尚未申请或获得 `delivery_approved`，尚未同步主规格、归档、创建分支、提交或推送。

### 31.3 OpenSpec、任务与审查状态

- 已批准的 `proposal.md`、`design.md` 与 `specs/**/spec.md` 保持冻结内容未修改；`openspec/changes/layout-transform-list-foundation/tasks.md` 的 `21/21` 项与 `docs/superpowers/plans/2027-01-01-layout-transform-list-foundation.md` 的 `26/26` 个步骤均已勾选，计划执行状态为“实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。”。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2027-01-01-layout-transform-list-foundation-consistency.md` 记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。ECC 确认无生产代码缺陷；已关闭格式、三项测试 Clippy、缺失验证章节与历史文档守卫回归等实现收尾发现，一致性复核确认 `80 Requirements / 87 Scenarios` 与实现、测试、文档和验证证据一致。
- 变更仍为活动状态；`tasks.md` `5.5` 与计划最终步骤的勾选表示实现、验证、审查与一致性证据闭环已就绪，其所述主规格同步与归档动作仍受后续交付门禁约束，尚未执行。
- 第 1–30 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 32. 2027-01-01：受限静态二维 matrix 仿射矩阵基础迭代

### 32.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁真实执行；原始命令、日志与退出码位于 `/tmp/rgui-transform-matrix-verify-20270101-final-gate-3/`：

```bash
openspec validate layout-transform-matrix-foundation --strict --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-workspace-checks --test transform_matrix_docs --test transform_list_docs
cargo test -p rgui-workspace-checks --test transform_rotate_docs --test transform_skew_docs
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
cargo test -p rgui-lang --test compile_fail -- --nocapture
cargo test -p rgui-workspace-checks --test render_consistency -- --nocapture
cargo audit --no-fetch --stale
cargo deny check
```

- `openspec validate layout-transform-matrix-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-matrix-foundation' is valid`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示，不是本轮源码告警。
- `cargo test --workspace --all-features`：退出码 `0`，共 `145` 个 test-result 分组、`667 passed / 0 failed / 0 ignored`，包含文档守卫与 `trybuild` 驱动。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `9` 个 test-result 分组、`16 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks --test transform_matrix_docs --test transform_list_docs`：退出码 `0`，`transform_matrix_docs` `3 passed / 0 failed`、`transform_list_docs` `1 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks --test transform_rotate_docs --test transform_skew_docs`：退出码 `0`，各 `1 passed / 0 failed`；1.16/1.17 历史文档守卫在 1.19 文档收尾后保持通过。
- `rgui-lang/tests/compile_fail.rs`：`compile_fail` 驱动 `1 passed / 0 failed`；`trybuild` 夹具共 `226` 个，实测 `15 pass / 211 fail`，全部符合预期，其中 1.19 新增 3 个 pass 夹具与 22 个 fail 夹具。
- 矩阵专项测试共 `14` 条，全部退出码 `0`，合计 `45 passed / 0 failed / 0 ignored`：`style_transform_matrix_api` `1`、`style_transform_matrix_macro` `2`、`layout_transform_matrix_affine` `4`、`layout_transform_matrix_containment` `5`、`layout_transform_matrix_geometry` `3`、`layout_transform_matrix_hit` `3`、`layout_transform_matrix_isolation` `2`、`layout_transform_matrix_metadata` `6`、`layout_transform_matrix_numeric` `4`、`layout_transform_matrix_singular` `3`、`rgui-graphics-cpu --test transform_matrix` `2`、`rgui-graphics-gpu --test transform_matrix` `3`、`rgui-runtime --test transform_matrix` `5`、`rgui-vertical-slice --test transform_matrix_render` `2`。
- GPU 状态：全量测试、专项 GPU 测试与垂直切片日志均未出现 `GpuUnavailable`，GPU 后端实际执行。
- 实际像素差：`cargo test -p rgui-workspace-checks --test render_consistency -- --nocapture` 退出码 `0`，`2 passed / 0 failed`，打印 `render_consistency max channel difference: 0` 与 `transform matrix render consistency max channel difference: 0`；`rgui-vertical-slice --test transform_matrix_render` 退出码 `0`，`2 passed / 0 failed`，打印 `transform matrix render max channel difference: 1`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`；该入口本身不打印具体最大通道差，因此不作“通道差为 `0`”的断言。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，无新增依赖、workspace 成员或反向 DAG 边。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。
- `scripts/check-target-size.sh`：退出码 `0`，记录为 `target 正常：1.88 GiB（2018156544 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。
- `cargo audit --no-fetch --stale`：退出码 `0`，扫描 `166` 个 crate 依赖，输出 `warning: 1 allowed warning found`；既有传递依赖 `paste 1.0.15` 存在未维护警告 `RUSTSEC-2024-0436`，无新增漏洞告警。
- `cargo deny check`：退出码 `5`，**未通过**；仓库无项目 `deny.toml`，回退默认配置后 `advisories FAILED, bans ok, licenses FAILED, sources ok`，其中许可证失败来自默认配置不接受现有依赖许可证，且包含既有 `paste 1.0.15` 未维护通告。本轮未新增依赖，不将该项记录为通过证据。

### 32.2 实现语义、安全红线与一致性摘要

- **公开 API 与编译期语法**：`rgui-lang` 为 `Transform` 与 `TransformFunction` 新增 `Matrix { a, b, c, d, tx, ty }`，既有变体、字段、重导出与 `Debug + Clone + Copy + PartialEq` 保持；`style!` 在编译期只接受严格小写 `matrix(a, b, c, d, tx, ty)`，恰好六个有限十进制参数，允许可选符号、小数与参数外围 ASCII 空白，拒绝单位、百分比、`calc()`、指数、非有限值、错误逗号/括号、额外 token、大写、`matrix3d` 与列表第 9 项；单矩阵展开 `Transform::Matrix`，列表中的矩阵项展开 `TransformFunction::Matrix`，不引入运行期 CSS 解析器。
- **归一化与映射**：`rgui-lang` 共享分量归一将有限值钳制到 `±(f32::MAX / 4.0)`，`a`/`d` 非有限回退 `1.0`、`b`/`c`/`tx`/`ty` 非有限回退 `0.0`，负零归正零；`TransformList::new` 与布局直接构造共享同一归一，保持 1–8 项容量与顺序，保留显式单位/零矩阵，不折叠、不去重、不删除。布局将矩阵映射为 `Affine2D { a, b, c, d, tx, ty }`，精确执行 `x' = a*x + c*y + tx`、`y' = b*x + d*y + ty` 并使用 `f64` 中间精度。
- **顺序、原点与传播**：列表继续按 `acc = acc.after(function)` 从 `Affine2D::IDENTITY` 保序折叠为 `F1 ∘ ... ∘ Fn`，最右函数先作用于点；单个 `Transform::Matrix` 与全部 `Transform::List`（含程序化单项列表）只应用一次 `T(origin) ∘ M ∘ T(-origin)`，仅单个 `Translate` 保留直接平移路径；最终视觉沿祖先链严格按 `parent ∘ own` 生成 `local_to_final`。
- **元数据与布局隔离**：`LayoutNode.transform_list` 保留单矩阵与列表中矩阵项的顺序；单个 `Transform::Matrix` 及所有 `Transform::List` 的旧标量字段 `translate`/`scale`/`rotate`/`skew_x_degrees`/`skew_y_degrees` 回退默认投影 `(0,0)`/`(1,1)`/`0`/`0`/`0`，不从矩阵分量反推。有效 `transform`、非根原子层叠上下文与包含块候选严格由原始 `Style.transform.is_some()` 决定，覆盖显式单位矩阵与零矩阵；矩阵不写回正常流、尺寸、flex、滚动、粘性、相对偏移与未缩放包含块。
- **精确几何、奇异降级与命中**：非奇异矩阵产生有限精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再随矩阵与祖先仿射变换；`visible` 继续依据精确正面积交集、正本地尺寸与非奇异最终仿射。零行列式、近奇异、极端映射溢出以及与列表/祖先组合后不可逆时，公开几何保持有限确定、`inverse()` 为 `None`、`visible = false`、无 panic，显示列表跳过且 `hit_test` 不命中。命中按 `stacking_order` 逆序执行精确 `clip_polygon` → 逆仿射 → 本地边框盒，覆盖反射、切变、非均匀缩放、AABB 角外区域与精确边界。
- **双后端与安全红线**：CPU/GPU、无窗口运行时与垂直切片继续消费同一显示列表、单一最终仿射与局部圆角/描边 SDF，无 GPU 专用矩阵分支、无新增 uniform/storage 字段或 shader 布局变化，`UNIFORM_SIZE = 112` 不变；未新增 `unsafe`、第三方 crate、依赖清单变化、反向 DAG 边、运行期 CSS/几何解析器、JIT/VM/GC 或动态解释器。
- **成熟库评估与自研边界**：实现前评估了 `euclid`（MPL-2.0）、`kurbo`（Apache-2.0 OR MIT）、`glam`（MIT OR Apache-2.0 OR Zlib）、`nalgebra`（Apache-2.0）与 `cssparser`（MPL-2.0）：前四者虽活跃成熟，但通用矩阵/曲线 API 与现有 `Affine2D` 的 `f64` 中间精度、有限钳制、相对奇异阈值、精确凸裁剪及 `LayoutNode` 契约不匹配，引入会扩大 API 与依赖；`cssparser` 仅解决字符串解析且需要运行期解析器与令牌化，违背编译期展开红线。结论是复用现有 `Affine2D`、精确凸裁剪与 `rgui-macros` 过程宏，在现有组合层自研，并已将评估写入 `docs/layout-geometry.md`。
- **夹具迁移与文档**：`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节已更新至 `1.19`；保留 1.18 旧四函数与列表 pass/fail 基线，新增 `style_transform_matrix_single`、`style_transform_matrix_list`、`style_transform_matrix_eight` 三个 pass 样例与 `style_transform_matrix_*`、`style_transform_list_matrix_{comma,ninth,no_whitespace}` 共 22 个 fail 夹具，未删除或放宽旧拒绝用例。仍不支持 `skewX`/`skewY`、百分比参数、`calc()`、三维变换与 `matrix3d`、独立 perspective、`clip-path`、变换栈、动画与过渡及完整 CSS transform 语义。

### 32.3 OpenSpec、任务、审查与门禁状态

- 活动变更 `openspec/changes/layout-transform-matrix-foundation/` 包含 `9` 份 delta specs，合计 `92 Requirements / 100 Scenarios`：`compile-time-language` `10 / 11`、`layout-transform-containment` `8 / 8`、`layout-transform-list-foundation` `12 / 12`、`layout-transform-matrix-foundation` `6 / 13`、`layout-transform-rotate-affine` `14 / 14`、`layout-transform-scale-origin` `8 / 8`、`layout-transform-skew-foundation` `12 / 12`、`layout-transform-translate` `10 / 10`、`layout-tree-foundation` `12 / 12`。已批准且冻结的 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 正文未改写。
- `openspec/changes/layout-transform-matrix-foundation/tasks.md` 的 `21/21` 项与 `docs/superpowers/plans/2027-01-01-layout-transform-matrix-foundation.md` 的 `29/29` 个步骤复选框已按真实完成状态勾选，计划执行状态为“实现、验证、审查与一致性复核已完成；规格同步、归档、提交与推送仍受后续交付门禁约束。”；计划中说明性文字提及的复选框示例保持不变。
- ECC 审查报告 `docs/superpowers/reviews/2027-01-01-layout-transform-matrix-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2027-01-01-layout-transform-matrix-foundation-consistency.md` 记录 `reviewer = ecc`、`open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- **回归发现与修复**：实现后的 1.18 全量回归中，`rgui-lang/tests/layout_box_model.rs:239` 的 `oversized_percentages_content_box_clamping_and_extreme_gaps_are_bounded_and_deterministic` 失败，`huge.local_to_final.tx` 由期望 `8.0` 变为 `0.0`。根因是 `map_local_geometry` 以变换后 `border_polygon.vertices().is_empty()` 判断仿射溢出，而有限但退化的边框多边形顶点被误判为溢出并把最终仿射降级为零缩放。修复为直接检查本地边框与内容多边形顶点，仅当任一顶点 `affine.map_point` 返回 `None` 时才降级；复跑 `layout_box_model` 为 `16 passed / 0 failed`，矩阵专项与最终全量门禁通过。初轮失败记录见 `/tmp/rgui-transform-matrix-verify-20270101-gate-final/04_workspace_tests.log`，修复后探查日志见 `/tmp/rgui-transform-matrix-verify-20270101-probe/workspace_tests.log`。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；当前尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送，交付仍受 `delivery_approved` 门禁约束。
- 第 1–31 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 33. 2027-01-01：受限静态二维 skewX/skewY 单轴切变基础迭代

### 33.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁真实执行；原始命令输出与退出码位于 `/tmp/rgui-transform-skew-axis-verify-20270101-delivery-gate/`：

```bash
openspec validate layout-transform-skew-axis-foundation --strict --no-interactive
openspec validate --specs --strict --json --no-interactive
openspec validate --specs --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-graphics-gpu --test transform_skew_axis -- --nocapture
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `openspec validate layout-transform-skew-axis-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-skew-axis-foundation' is valid`；活动变更含 `6` 份 delta specs，共 `63 Requirements / 69 Scenarios`。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`25/26` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`，本轮未改写历史规格。
- `openspec validate --specs --no-interactive`：退出码 `0`，`26 passed, 0 failed (26 items)`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`155` 个 test-result 分组、`695 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`10` 个 test-result 分组、`19 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_skew_axis -- --nocapture`：退出码 `0`，`3 passed / 0 failed / 0 ignored`，日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，依赖清单与锁文件无变化。
- `git diff --check`：退出码 `0`。
- `scripts/check-target-size.sh`：退出码 `0`，输出 `target 正常：1.94 GiB（2081722368 bytes）<= 限额 4.66 GiB（5000000000 bytes）`。

### 33.2 失败、修复与最终复跑事实

- 首次最终门禁日志 `/tmp/rgui-transform-skew-axis-verify-20270101-final-gate/` 中，`cargo test --workspace --all-features` 退出码 `101`，`143` 个 test-result 分组、`693 passed / 1 failed / 0 ignored`；`cargo test -p rgui-workspace-checks` 退出码 `101`，`8` 个分组、`17 passed / 1 failed`。唯一失败为 `tools/rgui-workspace-checks/tests/transform_skew_axis_docs.rs:58` 的 `VERIFICATION.contains("## 33. 2027-01-01")`，原因是验证文档尚未补写本节；补写并复跑后的真实结果见 33.1。
- `openspec validate --specs --strict --no-interactive` 的历史失败保留在 33.1，不将严格校验伪报为通过；非严格规格校验通过，活动变更严格校验通过。
- CPU/GPU 与无窗口运行时专项测试复用既有管线：CPU `transform_skew_axis` `3` 项、GPU `transform_skew_axis` `3` 项、运行时 `transform_skew_axis` `2` 项；`rgui-lang` 新增 `style_transform_skew_axis_macro` `2` 项与 `layout_transform_skew_axis_{semantics,metadata,geometry,numeric,singular}` `4/3/2/3/3` 项。GPU 测试在不可用时会显式输出 `SKIP`/`GpuUnavailable`；最终复跑状态以 33.1 为准，不伪造跳过或通过。

### 33.3 实现、兼容与安全边界

- **编译期语法与映射**：`style!` 仅接受大小写敏感、函数名紧邻左括号的 `skewX(<angle>deg)`/`skewY(<angle>deg)`，恰好一个无逗号有限十进制角度；分别映射到既有 `Transform::Skew { x_degrees: a, y_degrees: 0.0 }`/`Transform::Skew { x_degrees: 0.0, y_degrees: b }`，列表项生成既有 `TransformFunction::Skew`。保持 `skewX(a) == skew(a) == skew(a, 0)`、`skewY(b) == skew(0, b)`，不新增公开变体、字段或运行期 CSS 解析器。
- **列表、原点、祖先与元数据**：1 至 8 项列表继续按 `F1 ∘ ... ∘ Fn`（`acc.after`）保序，整表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，祖先传播保持 `parent ∘ own`；`LayoutNode.transform_list` 保存自身顺序，单轴单函数旧 `skew_x_degrees`/`skew_y_degrees` 投影与多函数回退符合既有规则；显式 `skewX(0deg)/skewY(0deg)` 保持 `Some` 与有效 transform 身份，仅原点不构成 transform，布局输入快照不变。
- **数值、几何与交互**：复用 `Affine2D::skew_degrees` 的周期、精确系数与 90° 有限钳制；非有限归零、有限钳制至 `f32::MAX / 4.0`、负零归 `+0.0`。非奇异节点生成精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，显示命令保持局部矩形与单一最终仿射，圆角/描边使用局部逆仿射 SDF，命中按精确裁剪后逆仿射到本地半开边框盒；单轴与双轴/缩放/矩阵/列表/祖先组合奇异、近奇异或映射溢出时有限确定、不可逆、不可见、无显示命令且不可命中，无 panic。
- **后端与安全红线**：CPU/GPU 与无窗口运行时消费同一显示契约，无 GPU 专用 skewX/skewY 分支、无 uniform/storage 布局变化，`UNIFORM_SIZE = 112` 不变；无新增第三方依赖、无依赖清单变化、无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC。成熟库评估记录了 `cssparser`、`lightningcss`、`euclid` 与 `kurbo` 的许可证、维护/契合度与不引入理由。
- **夹具与文档**：新增 `style_transform_skew_axis_valid` pass 样例与六组 `style_transform_skew_axis_*` fail 矩阵，迁移 `style_transform_skew_{x,y}_alias` 为非法小写 `skewx`/`skewy`、`style_transform_list_invalid_function` 为非法 `skewZ`；`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节统一到 `1.20`，保留错误大小写、非 `deg` 单位、百分比、`calc()`、三维变换、`matrix3d`、perspective、`clip-path`、动画与完整 CSS transform 等剩余非目标。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；当前尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送，交付仍受 `delivery_approved` 门禁约束。
- 第 1–32 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 34. 2027-01-01：受限静态二维 translateX/translateY/scaleX/scaleY 单轴函数（1.21）

### 34.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁真实执行；原始命令输出与退出码位于 `/tmp/rgui-transform-axis-functions-verify-20270101-delivery/`，文档尾部去重后的复跑日志为同目录 `*.rerun.log`：

```bash
openspec validate layout-transform-axis-functions-foundation --strict --no-interactive
openspec validate --specs --strict --json --no-interactive
openspec validate --specs --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-graphics-cpu --test transform_axis_functions
cargo test -p rgui-graphics-gpu --test transform_axis_functions -- --nocapture
cargo test -p rgui-runtime --test transform_axis_functions
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `openspec validate layout-transform-axis-functions-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-axis-functions-foundation' is valid`；活动变更包含 `6` 份 delta specs。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`26/27` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`，本轮未改写历史规格。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 27 passed, 0 failed (27 items)`，历史 `layout-flex-wrap` 仍显示两条 `WARNING`。
- `cargo fmt --all -- --check`：最终退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：最终退出码 `0`，`165` 个 test-result 分组、`726 passed / 0 failed / 0 ignored`；trybuild 夹具 `17 pass / 223 fail`，`compile_fail` 驱动测试 `1 passed / 0 failed`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`11` 个 test-result 分组、`22 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-cpu --test transform_axis_functions`：退出码 `0`，`5 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_axis_functions -- --nocapture`：退出码 `0`，`5 passed / 0 failed / 0 ignored`，日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_axis_functions`：退出码 `0`，`2 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，首次最终门禁为 `2.00 GiB（2142965760 bytes）`、文档去重后复跑为 `2.00 GiB（2143129600 bytes）`，均不超过限额 `4.66 GiB（5000000000 bytes）`。

### 34.2 失败、修复与最终复跑事实

- 首轮 `cargo fmt --all -- --check` 退出码 `1`，新增测试与 `rgui-macros/src/css.rs` 存在格式差异；执行 `cargo fmt --all` 后复跑退出码 `0`，未改动无关文件。
- 首轮 `cargo test --workspace --all-features` 退出码 `101`，`rgui-workspace-checks::transform_rotate_docs` 断言 `docs/language-subset.md` 缺少历史版本标记 `1.16`；在版本历史中补回 `1.16` 旋转仿射及精确凸裁剪基线后，`cargo test -p rgui-workspace-checks` 与全量测试均复跑退出码 `0`，上述最终统计以复跑结果为准。
- `cargo test --workspace --all-features` 日志中本轮新增专项全部通过：宏 `2` 项、语义 `4` 项、元数据 `3` 项、数值 `3` 项、几何 `2` 项、奇异 `2` 项、文档守卫 `3` 项；CPU `5` 项、GPU `5` 项、runtime `2` 项；新增 trybuild pass `1` 个与 fail `6` 组全部为 `ok`，旧列表/切变夹具仅同步诊断白名单 `.stderr`。
- `openspec validate --specs --strict --json --no-interactive` 的历史严格警告保留在 34.1，不将严格校验伪报为通过；活动变更严格校验与全量非严格规格校验通过。
- GPU 专项测试仅在真实 `RenderError::GpuUnavailable(reason)` 时可显式输出 `SKIP`，其他初始化错误不得视为通过；本轮最终日志未出现 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- 删除第 34 节尾部重复的旧骨架标题后，按序复跑全量工作区测试、`rgui-workspace-checks`、五组历史文档守卫、GPU 专项、垂直切片、`cargo fmt --all -- --check`、Clippy、`git diff --check` 与 `scripts/check-target-size.sh`，退出码均为 `0`，统计与上文一致（`726 passed`、`22 passed`、GPU `5 passed`）。

### 34.3 实现、兼容与安全边界

- **编译期语法与映射**：`style!` 严格区分大小写并紧邻 `(` 解析 `translateX(a)`/`translateY(b)`/`scaleX(a)`/`scaleY(b)`，恰好接受一个无逗号有限参数；分别映射到既有 `Transform::Translate { x: a, y: 0.0 }`、`Transform::Translate { x: 0.0, y: b }`、`Transform::Scale { x: a, y: 1.0 }`、`Transform::Scale { x: 1.0, y: b }`，列表项生成既有 `TransformFunction::Translate`/`TransformFunction::Scale`；保持 `translateX(a) == translate(a) == translate(a, 0)`、`translateY(b) == translate(0, b)`、`scaleX(a) == scale(a, 1)`、`scaleY(b) == scale(1, b)`，单参数 `scale(a)` 仍为 `(a, a)`，不新增公开变体、字段或运行期 CSS 解析器。
- **列表、原点、祖先与元数据**：1 至 8 项列表继续按 `F1 ∘ ... ∘ Fn`（`acc.after`）保序，整表只应用一次 `T(origin) ∘ M ∘ T(-origin)`，祖先传播保持 `parent ∘ own`；显式 `translateX(0px)`、`translateY(0px)`、`scaleX(0)`、`scaleY(0)`、`scaleX(1)`、`scaleY(1)` 保持 `Some` 与有效 transform 身份，单函数兼容字段投影、多函数回退及正常流/flex/滚动/定位输入不变均按既有规则验证。
- **数值、几何与交互**：平移归一保持非有限归 `0.0`、有限钳制 `f32::MAX / 4.0`、负零归 `+0.0`；缩放归一保持非有限归 `1.0`、有限钳制 `±1_000_000.0`、负零归 `+0.0`。非奇异节点生成精确 `border_polygon`/`content_polygon`/`clip_polygon` 与保守 AABB，显示命令保持局部矩形与单一最终仿射，圆角/描边使用局部逆仿射 SDF，命中按精确裁剪后逆仿射到本地半开边框盒；`scaleX(0)`/`scaleY(0)`、任意项或祖先组合奇异、近奇异、映射溢出或退化时公开几何有限确定、`inverse()` 为 `None`、不可见、无显示命令、不可命中且无 panic。
- **后端与安全红线**：CPU/GPU 与无窗口运行时消费同一显示契约，无 GPU 专用 `translateX`/`translateY`/`scaleX`/`scaleY` 分支、无 uniform/storage 布局变化，`UNIFORM_SIZE = 112` 不变；无新增第三方依赖、无依赖清单或锁文件变化、无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC。成熟库评估覆盖 `cssparser`、`lightningcss`、`euclid` 与 `kurbo`，结论均为“不引入”，自研边界仅为复用既有过程宏、坐标/十进制解析、`Affine2D` 与凸裁剪并新增四个编译期单参数分派。
- **夹具与文档**：新增 `style_transform_axis_functions_valid` pass 样例与六组 `style_transform_axis_functions_{arguments,case,list,numeric,syntax,units}` fail 矩阵；旧 `style_transform_list_extra_token`、`style_transform_list_invalid_function` 与 `style_transform_skew_axis_syntax` 仅同步诊断合法白名单，未删除或放宽旧边界；`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节统一到 `1.21`，保留错误大小写、函数名空白、其他单位、百分比、`calc()`、`matrix3d`、三维变换、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、运行期 CSS 解析器、新依赖、`unsafe` 与 JIT/GC 剩余非目标。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；当前尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送，交付仍受 `delivery_approved` 门禁约束。
- 第 1–33 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 35. 2027-01-01：受限编译期百分比平移基础迭代（1.22）

### 35.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁真实执行；原始命令输出与退出码位于 `/tmp/rgui-transform-translate-percent-verify-20270102/final/`：

```bash
openspec validate layout-transform-translate-percentage-foundation --strict --no-interactive
openspec validate --specs --strict --json --no-interactive
openspec validate --specs --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-graphics-cpu --test transform_translate_percentage
cargo test -p rgui-graphics-gpu --test transform_translate_percentage
cargo test -p rgui-runtime --test transform_translate_percentage
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `openspec validate layout-transform-translate-percentage-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-translate-percentage-foundation' is valid`；活动变更包含 `5` 份 delta specs（`49 Requirements / 57 Scenarios`）。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`28` 项中 `27` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`，本轮未改写历史规格。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 28 passed, 0 failed (28 items)`，历史 `layout-flex-wrap` 仍显示两条 `WARNING`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：复跑统计见 35.2。
- `cargo test -p rgui-workspace-checks`：复跑统计见 35.2。
- `cargo test -p rgui-graphics-cpu --test transform_translate_percentage`：退出码 `0`，`3 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_translate_percentage`：退出码 `0`，`5 passed / 0 failed / 0 ignored`，无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_translate_percentage`：退出码 `0`，`3 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`/`SKIP`；该入口不打印像素通道差，不据此声称通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，实测 `2.05 GiB（2204258304 bytes）`，不超过限额 `4.66 GiB（5000000000 bytes）`。

### 35.2 复跑统计与失败修复事实

- **最终全量工作区测试**：`cargo test --workspace --all-features` 最终退出码 `0`，日志含 `175` 个 `test result` 分组，合计 `749 passed / 0 failed / 0 ignored`；trybuild `compile_fail` 驱动 `1 passed / 0 failed / 0 ignored`，覆盖 `18` 个 pass 样例与 `225` 个 fail 样例全部 `ok`；日志无 `GpuUnavailable`，无测试被跳过（匹配 `skip` 的 18 行均为测试名称，不是跳过状态）。
- **文档守卫与专项回归**：`cargo test -p rgui-workspace-checks` 退出码 `0`，`12` 个 `test result` 分组合计 `24 passed / 0 failed / 0 ignored`，其中新增 `transform_translate_percentage_docs` `2 passed / 0 failed`；CPU 专项 `transform_translate_percentage` `3 passed`、GPU 专项 `transform_translate_percentage` `5 passed`（无 `SKIP`/`GpuUnavailable`，真实执行 GPU 断言）、runtime 专项 `transform_translate_percentage` `3 passed`。
- **首次全量测试失败与修复**：首次 `cargo test --workspace --all-features` 退出码 `101`，唯一失败为 `tools/rgui-workspace-checks/tests/transform_translate_percentage_docs.rs:41` 断言 `VERIFICATION.contains("## 35. 2027-01-01")`，原因是 `docs/verification.md` 尚未写入第 35 节；补写第 35 节并回填本节后，`cargo test -p rgui-workspace-checks` 与全量工作区测试均复跑退出码 `0`，上述统计来自修复后的最终日志。
- **最终格式、静态分析与体积**：`cargo fmt --all -- --check` 退出码 `0`，`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码 `0`（仅保留既有第三方 `block v0.1.6` future-incompatibility 提示），`git diff --check` 退出码 `0`；`scripts/check-target-size.sh` 退出码 `0`，实测 `2204258304 bytes`（`2.05 GiB`），不超过 `5,000,000,000 bytes` 限额。

### 35.3 实现、兼容与安全边界

- **编译期语法与映射**：`style!` 严格区分大小写并紧邻 `(` 解析 `translate(x, y)`、单参数 `translate(x)`、`translateX(x)` 与 `translateY(y)`；坐标复用 `parse_transform_axis_argument` 的单参数严格边界与 `parse_translate_coordinate`，无单位或紧邻 `px` 生成 `LengthSpec::Px`，紧邻 `%` 生成 `LengthSpec::Percent`，未指定轴生成 `Length::Px(0.0)`。`scale`/`scaleX`/`scaleY`/`rotate`/`skew`/`skewX`/`skewY`/`matrix` 仍拒绝百分比，`calc()`、其他单位、表达式、科学计数法指数、非有限字面量、空/逗号/额外/尾随/双逗号参数、畸形括号、错误大小写、函数名与 `(` 间空白、数字与单位间非法空白、相邻函数无空白、逗号分隔函数与第 9 项在编译期拒绝，不生成运行期 CSS/几何解析器。
- **公开模型与归一**：`rgui_lang::Transform::Translate { x, y }` 与 `TransformFunction::Translate { x, y }` 字段由 `f32` 迁移为既有 `Length`，保留 `Length::Px`/`Length::Percent` 身份、显式零项与负零归正零；不新增枚举变体、重复坐标类型或依赖。`EMPTY_TRANSFORM_FUNCTION`、`TransformList::new` 与仓内全部构造器、模式匹配、测试同步迁移；`TransformList::new` 不解析或折叠百分比。
- **百分比基准与解析时机**：百分比仅在布局视觉阶段、元素最终本地 `border_box` 与 `transform_origin` 已知后按同轴宽高解析（x 用 `border_box.width`、y 用 `border_box.height`），以 `f64` 计算 `base * percent / 100.0` 后按平移范围钳制、非有限归零、负零归正零；基准包含元素自身 border 与 padding，不使用 `content_box`、祖先、包含块或中间变换盒。
- **列表、原点、祖先与元数据**：单个 `Transform::Translate` 解析后继续走直接平移等价路径；完整列表中每个 `Translate` 在原始位置使用同一最终本地 `border_box` 解析，保持 `F1 ∘ F2 ∘ ... ∘ Fn`（`acc.after`）、整表单次 `T(origin) ∘ M ∘ T(-origin)`、后代 `parent ∘ own` 与 `translateX`/`translateY` 等价关系，不重排、不折叠、不去重。`LayoutNode.transform_list` 保留带 `Length` 身份与显式零项的规范化列表；`LayoutNode.translate: Point` 仅对单个 `Transform::Translate` 投影解析后的像素值，单元素列表、多函数列表及其他函数回退既有默认投影；`translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)` 等显式零保持 `Some` 与有效 transform 身份。
- **布局隔离、精确几何与双后端**：给祖先或节点添加、移除、重排或改变百分比平移、原点与列表时，正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 与布局修订结果不变，仅最终仿射、精确凸多边形、裁剪、显示与命中变化。非奇异节点复用精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、圆角/描边局部逆仿射 SDF 与 `stacking_order` 逆序精确裁剪 → 逆仿射 → 本地边框盒命中；CPU/GPU 与无窗口运行时消费同一最终 `Affine2D` 真值，无 GPU 专用百分比平移分支、无新增 uniform/storage 布局、无 `UNIFORM_SIZE` 变化；组合奇异或不可逆时不可见、无显示命令且不可命中。
- **夹具迁移与拒绝矩阵**：复查实际 `rgui-lang/tests/ui/` 夹具，删除原 `style_transform_percent.rs/.stderr`（`translate(10%, 20%)` 已合法），从 `style_transform_axis_functions_units.rs` 移除 `translateX(10%)` 一条并同步剩余 `.stderr` 行号；新增 `style_transform_translate_percent.rs` 通过样例与 `style_transform_translate_percent_invalid_{syntax,units,list_boundaries}.rs/.stderr` 三组拒绝矩阵；保留 `translateY(2em)`、`translateY(3pt)`、`translateX(1rem)`、`scaleX(2px)`、`scaleY(50%)` 等继续失败，不虚构迁移。
- **成熟库评估与非目标**：`docs/language-subset.md` 与 `docs/layout-geometry.md` 记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护/契合度与不引入理由，自研边界为复用既有编译期过程宏、`Length`、`Affine2D`、精确凸裁剪与双后端管线；`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节统一到 `1.22`，不再把 `translate`/`translateX`/`translateY` 百分比列为非法或未实现，同时保留 `scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、`matrix3d`、三维变换、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe`、JIT 与 tracing GC 等剩余非目标。
- **安全与架构红线**：生产代码仅修改编译期解析器、公开模型归一与布局视觉阶段解析；无 `unsafe`、无新增第三方 crate、无 `Cargo.toml`/`Cargo.lock` 变化、无反向 DAG 边、无运行期 CSS/几何解析器、无 JIT/VM/GC。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；当前尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送，交付仍受 `delivery_approved` 门禁约束。
- 第 1–34 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 36. 2027-01-02：受限编译期百分比 origin 基础迭代（1.23）

### 36.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁真实执行；原始命令输出与退出码位于 `/tmp/rgui-transform-origin-percent-verify-20270102/final2/`：

```bash
openspec validate layout-transform-origin-percentage-foundation --strict --no-interactive
openspec validate --specs --strict --json --no-interactive
openspec validate --specs --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-graphics-cpu --test transform_origin_percentage
cargo test -p rgui-graphics-gpu --test transform_origin_percentage
cargo test -p rgui-runtime --test transform_origin_percentage
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `openspec validate layout-transform-origin-percentage-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-origin-percentage-foundation' is valid`；活动变更包含 `3` 份 delta specs（`24 Requirements / 31 Scenarios`）。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`29` 项中 `28` 项通过；唯一失败是既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超过 500 字符的 `WARNING`，本轮未改写历史规格。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 29 passed, 0 failed (29 items)`，历史 `layout-flex-wrap` 仍显示两条 `WARNING`。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint；仅保留既有第三方依赖 `block v0.1.6` future-incompatibility 提示。
- `cargo test --workspace --all-features`：复跑统计见 36.2。
- `cargo test -p rgui-workspace-checks`：复跑统计见 36.2。
- `cargo test -p rgui-graphics-cpu --test transform_origin_percentage`：退出码 `0`，`4 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_origin_percentage`：退出码 `0`，`5 passed / 0 failed / 0 ignored`，无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_origin_percentage`：退出码 `0`，`6 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `GpuUnavailable`/`SKIP`；该入口仅证明双后端入口可运行，不据此声称像素通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，实测 `2.11 GiB（2262368256 bytes）`，不超过限额 `4.66 GiB（5000000000 bytes）`。

### 36.2 复跑统计与失败修复事实

- **最终全量工作区测试**：`cargo test --workspace --all-features` 最终退出码 `0`，日志含 `184` 个 `test result` 分组，合计 `777 passed / 0 failed / 0 ignored`；trybuild `compile_fail` 驱动 `1 passed / 0 failed / 0 ignored`，覆盖 `20` 个 pass 样例与 `235` 个 fail 样例全部 `ok`；日志无 `SKIP` 或 `GpuUnavailable`。
- **文档守卫与专项回归**：`cargo test -p rgui-workspace-checks` 退出码 `0`，`12` 个 `test result` 分组合计 `25 passed / 0 failed / 0 ignored`，其中 `transform_translate_percentage_docs` 含 `3 passed / 0 failed`（新增 1.23 文档语义守卫）；CPU 专项 `transform_origin_percentage` `4 passed`、GPU 专项 `transform_origin_percentage` `5 passed`（无 `SKIP`/`GpuUnavailable`，真实执行 GPU 断言）、runtime 专项 `transform_origin_percentage` `6 passed`。
- **草稿失败与修复**：草稿阶段曾因历史 `transform_skew_axis_docs` 文档守卫失去既有字符串 `显式 skewX(0deg)/skewY(0deg)` 而使全量测试与 `rgui-workspace-checks` 退出码为 `101`；在 `docs/language-subset.md` 恢复该既有条目后，未放宽旧测试，复跑 `cargo test --workspace --all-features` 与 `cargo test -p rgui-workspace-checks` 均退出码 `0`，上述统计来自修复后的最终日志。
- **最终格式、静态分析与体积**：`cargo fmt --all -- --check` 退出码 `0`，`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码 `0`（仅保留既有第三方 `block v0.1.6` future-incompatibility 提示），`git diff --check` 退出码 `0`；`scripts/check-target-size.sh` 退出码 `0`，实测 `2262368256 bytes`（`2.11 GiB`），不超过 `5,000,000,000 bytes` 限额。

### 36.3 实现、兼容与安全边界

- **编译期语法与映射**：`style!` 的 `transform-origin` 严格为两个 ASCII 空白分隔坐标，各轴复用既有严格有限十进制规则并支持无单位或紧邻 `px`（`LengthSpec::Px`）与紧邻 `%`（`LengthSpec::Percent`），允许 `10% 20%`、`10% 20px` 与 `-12.5% +4px` 等混合形式；宏展开为 `rgui_lang::TransformOrigin { x, y }`。继续在编译期拒绝 `center`/关键字对、单值、三值（含百分比三值）、`calc()`/表达式、指数、非有限字面量、其他单位、大写单位、单位前空白、空值、缺失第二轴、畸变标点与双百分号，不生成运行期 CSS/几何解析器。
- **公开模型与归一**：`rgui_lang::TransformOrigin { pub x: Length, pub y: Length }` 为公开 `Copy` 值并由 crate 根重导出；`Style.transform_origin` 由 `Option<Point>` 迁移为 `Option<TransformOrigin>`。`normalize_signed_length` 保留 `Px`/`Percent` 单位身份，非有限值归 `0.0`、有限值钳制到 `±(f32::MAX / 4.0)`、负零归 `+0.0`；`Style` 派生、独立级联、最后声明覆盖与仓内全部构造/模式匹配/测试机械迁移保持兼容，`Point` 继续作为几何像素类型。
- **最终边框盒解析与身份**：百分比仅在布局视觉阶段、最终本地 `local_border_box` 已知后解析，x 使用 `border_box.width`、y 使用 `border_box.height`，以 `f64` 计算 `base * percent / 100.0` 后钳制、非有限归零、负零归正零；基准包含自身 border 与 padding，不使用 `content_box`、祖先、包含块、滚动偏移或中间变换盒。缺省 `None` 继续解析为中心；显式 `50% 50%`、`0px 0%` 与 `0% 0%` 保留 `Some` 身份；仅设置 `transform-origin` 不建立有效 `transform`、列表、层叠上下文或包含块候选，`has_transform` 仍仅取决于 `Style.transform.is_some()`。
- **组合、几何与双后端**：单个 `Transform::Translate` 继续使用不依赖原点的直接平移路径；单个 `Scale`/`Rotate`/`Skew`/`Matrix` 与列表均只应用一次 `T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ F2 ∘ ... ∘ Fn`，祖先保持 `parent ∘ own`，不重排、不折叠。正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块与 `source_path` 隔离；精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、逆仿射命中、局部圆角/描边 SDF 与 CPU/GPU/无窗口运行时共享最终 `Affine2D` 真值，奇异组合不可见、无显示命令且不可命中。无 GPU 专用原点分支、无新增 uniform/storage 字段、shader 布局与 `UNIFORM_SIZE = 112` 不变。
- **夹具复核与迁移**：删除 `rgui-lang/tests/ui/fail/style_transform_origin_percent.rs/.stderr`（`transform-origin: 10% 20px` 已合法）；新增 `style_transform_origin_percentage_valid.rs` 与 `script_transform_origin_valid.rs` pass 样例，及 `script_transform_origin_type_mismatch`、`style_transform_origin_{calc,double_percent,empty,keyword_pair,malformed_punctuation,missing_second,non_finite,percentage_three_values,space_before_unit,uppercase_unit}` 等拒绝矩阵；既有 `center`、单值、三值、指数、表达式、其他单位等非法夹具继续失败；`style_transform_scale_valid.rs` 及既有变换测试迁移到 `TransformOrigin`/`Length` 构造。
- **成熟库评估与非目标**：`docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/framework-blueprint.md` 记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护与契合度评估及不引入理由，自研边界为复用既有编译期过程宏、`Length`、`Affine2D`、精确凸裁剪与双后端管线；`docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节统一到 `1.23`，同时保留 `transform-origin` 关键字、单值/三值简写、三维原点、`scale`/`rotate`/`skew`/`matrix` 百分比、`calc()`、其他单位、`matrix3d`、三维变换、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、grid、文本测量、增量布局等剩余非目标。
- **安全与架构红线**：生产代码仅修改 `rgui-macros/src/css.rs`、`rgui-lang/src/style.rs`、`rgui-lang/src/lib.rs` 与 `rgui-lang/src/layout.rs`；无 `unsafe`、无新增第三方 crate、无 `Cargo.toml`/`Cargo.lock` 变化、无反向 DAG 边、无运行期 CSS/几何解析器、无 JIT/VM/GC。
- 本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；当前尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送，交付仍受 `delivery_approved` 门禁约束。
- 第 1–35 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 37. 2027-01-02：受限编译期百分比缩放基础迭代（1.24）

### 37.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾后于最终门禁真实执行；原始命令输出与退出码位于 `/tmp/rgui-transform-scale-percent-verify-20270102/final/`：

```bash
openspec validate layout-transform-scale-percentage-foundation --strict --no-interactive
openspec validate --specs --strict --json --no-interactive
openspec validate --specs --no-interactive
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-graphics-cpu --test transform_scale_percentage
cargo test -p rgui-graphics-gpu --test transform_scale_percentage
cargo test -p rgui-runtime --test transform_scale_percentage
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
```

- `openspec validate layout-transform-scale-percentage-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-scale-percentage-foundation' is valid`；活动变更包含 `3` 份 delta specs，合计 `24 Requirements / 31 Scenarios`。
- `openspec validate --specs --strict --json --no-interactive`：退出码 `1`，`30` 项中 `28 passed / 2 failed`；失败仅为既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 超长 `WARNING`，以及既有历史规格 `layout-transform-origin-percentage-foundation` 的 `overview` Purpose 占位 `WARNING`。本轮未改写历史规格，也不将该命令记为通过。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 30 passed, 0 failed (30 items)`，上述三条历史 `WARNING` 仍如实显示。
- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`192` 个 `test result` 分组，合计 `806 passed / 0 failed / 0 ignored`；trybuild `compile_fail` 驱动通过，`21` 个 pass 样例与 `240` 个 fail 样例全部 `ok`，失败夹具均有配对 `.stderr`，日志无 `SKIP`/`GpuUnavailable`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`12` 个 `test result` 分组，合计 `26 passed / 0 failed / 0 ignored`；其中 `transform_translate_percentage_docs` 为 `4 passed / 0 failed`，包含新增 `version_1_24_documents_transform_scale_percentage_syntax_model_and_geometry`。
- `cargo test -p rgui-graphics-cpu --test transform_scale_percentage`：退出码 `0`，`4 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-graphics-gpu --test transform_scale_percentage`：退出码 `0`，`4 passed / 0 failed / 0 ignored`，日志无 `SKIP`/`GpuUnavailable`，真实执行 GPU 渲染断言。
- `cargo test -p rgui-runtime --test transform_scale_percentage`：退出码 `0`，`3 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `SKIP`/`GpuUnavailable`；该入口仅证明双后端入口可运行，不据此声称逐像素通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，仍为 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，实测 `2.16 GiB（2317688832 bytes）`，不超过限额 `5,000,000,000 bytes`。

### 37.2 复跑统计与失败修复事实

- **最终全量工作区测试**：`cargo test --workspace --all-features` 最终退出码 `0`，日志含 `192` 个 `test result` 分组，合计 `806 passed / 0 failed / 0 ignored`；trybuild `21` 个 pass 样例与 `240` 个 fail 样例全部 `ok`，失败夹具均有配对 `.stderr`；日志无 `SKIP`、`GpuUnavailable` 或 `FAILED`。
- **文档守卫与缩放专项回归**：`cargo test -p rgui-workspace-checks` 退出码 `0`，`12` 个 `test result` 分组合计 `26 passed / 0 failed / 0 ignored`，其中 `transform_translate_percentage_docs` 含 `4 passed / 0 failed`（新增 1.24 文档语义守卫）；lang 缩放专项 `style_transform_scale_percentage_macro` `2 passed`、`style_transform_scale_percentage_model` `2 passed`、`layout_transform_scale_percentage_numeric` `4 passed`、`layout_transform_scale_percentage_composition` `3 passed`、`layout_transform_scale_percentage_geometry` `6 passed`；CPU 专项 `transform_scale_percentage` `4 passed`、GPU 专项 `transform_scale_percentage` `4 passed`（无 `SKIP`/`GpuUnavailable`，真实执行 GPU 断言）、runtime 专项 `transform_scale_percentage` `3 passed`。
- **格式、静态分析、元数据与体积**：`cargo fmt --all -- --check` 退出码 `0`，`cargo clippy --workspace --all-targets --all-features -- -D warnings` 退出码 `0`（仅保留既有第三方 `block v0.1.6` future-incompatibility 提示），`cargo metadata --no-deps --format-version 1` 确认 `11 packages / 11 workspace members`，`git diff --check` 退出码 `0`；`scripts/check-target-size.sh` 退出码 `0`，实测 `2317688832 bytes`（`2.16 GiB`），不超过 `5,000,000,000 bytes` 限额。
- **历史严格校验非零结果**：`openspec validate --specs --strict --json --no-interactive` 退出码 `1`，`30` 项中 `28 passed / 2 failed`；失败项为既有历史规格 `layout-flex-wrap` 的两条超长需求 `WARNING`，以及既有历史规格 `layout-transform-origin-percentage-foundation` 的 Purpose 占位 `WARNING`。本轮未改写历史规格，未将非严格全规格校验或活动变更严格校验的结果替代或伪装为严格全规格通过。

### 37.3 实现、兼容与安全边界

- **编译期语法与模型映射**：`style!` 的 `scale`、`scaleX`、`scaleY` 每个参数独立接受可选符号、至多一个小数点的有限十进制无单位值或紧邻小写 `%` 的百分比，允许按轴混合（如 `scale(50%)`、`scale(50%, 2)`、`scale(2, -25%)`、`scaleX(-25%)`、`scaleY(-100%)`），未指定轴继续生成 `1.0`；百分比在宏编译期折算，以 `f64` 计算 `percent / 100.0` 后折算为有限 `f32` 比例、负零归 `+0.0`，宏不提前钳制上限。直接展开既有 `Transform::Scale { x: f32, y: f32 }` / `TransformFunction::Scale { x: f32, y: f32 }`，公开模型不变，`scale(50%)` 与 `scale(0.5)` 公开值和最终几何等价且不保留源码词法身份，显式 `scale(100%)`、`scale(0%)`、`scaleX(1)` 等仍保留 `Some` 与有效 `transform` 身份；继续在编译期拒绝 `px`/其他单位、`50 %`、`%50`、`50%%`、`calc()`、指数、非有限字面量、空/多余/尾随参数、错误大小写、嵌套括号、相邻函数无分隔与第 9 项。
- **公开载荷与布局归一**：公开 `Transform::Scale` 与 `TransformFunction::Scale` 字段保持 `f32`，不新增 `ScaleValue`、缩放百分比枚举、`Length` 缩放字段或重复公开类型；`scale(500000000%)` 在宏与公开 `Style` 载荷中保留 `5_000_000.0`，布局继续经既有归一顺序钳制到 `±1_000_000.0`、程序化非有限值回退 `1.0`、负零归 `+0.0`。百分比缩放为无量纲比例，不读取 `border_box`、祖先、包含块、滚动或中间变换盒；列表继续 `F1 ∘ F2 ∘ ... ∘ Fn`、整表一次 `T(origin) ∘ M ∘ T(-origin)`、单 `Translate` 直接路径与祖先 `parent ∘ own` 不变，正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块、`source_path` 与布局修订不受写法切换影响。
- **几何、命中与双后端**：`scale(50%)`、`scaleX(50%)`、`scaleY(-100%)` 与混合轴/列表和无单位等价值共享 `transform_list`、`local_to_final`、`border_polygon`、`content_polygon`、`clip_polygon` 与命中真值；覆盖缺省/像素/百分比/混合原点、平移、旋转、切变与矩阵组合，精确凸裁剪、保守 AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部圆角/描边 SDF、层叠顺序、奇异/反射/零缩放与程序化非有限载荷。CPU、GPU 与无窗口 runtime 使用同一最终仿射，无 GPU 专用缩放百分比分支、无新增 uniform/storage、shader 布局与 `UNIFORM_SIZE = 112` 不变，无运行期 CSS/几何解析器、无 JIT/VM/GC。
- **夹具迁移与剩余非目标**：删除原 `style_transform_scale_percent.rs/.stderr`（`scale(50%)` 已合法），新增 `style_transform_scale_percentage_valid` pass 样例与 6 组 `style_transform_scale_percent_{arguments,invalid_spacing,invalid_units,list_and_adjacent,malformed,numeric_syntax}` fail 矩阵；迁移 `style_transform_axis_functions_units.rs/.stderr` 与 `style_transform_translate_percent_invalid_units.rs/.stderr` 中已合法的 `scaleY(50%)`/`scale(50%)` 并同步行号，保留 `style_transform_scale_unit`、`scale(1px)`、其他单位及 `rotate`/`skew`/`matrix` 百分比继续失败。剩余非目标包括 `px` 缩放单位、`rotate`/`skew`/`matrix` 百分比、`ScaleValue` 源码词法身份、`calc()`、其他单位、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe` 与 JIT/GC。
- **成熟库评估与自研边界**：`docs/language-subset.md`、`docs/layout-geometry.md` 与 `docs/framework-blueprint.md` 记录 `cssparser`、`lightningcss`、`euclid`、`kurbo` 的许可证、维护与契合度评估及不引入理由；前两者违反无运行期 CSS 解析器红线，后两者不能替代既有 `Affine2D` 的有限钳制、奇异阈值与精确凸几何契约，四者均不引入。自研仅为复用过程宏十进制解析并新增编译期百分比折算，无新依赖、无 `unsafe`、无反向 DAG 边、无 `Cargo.toml`/`Cargo.lock` 变化。
- **安全与交付边界**：生产代码仅修改 `rgui-macros/src/css.rs`，其余为测试、夹具与文档；本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查；当前尚未同步主规格、尚未归档、尚未创建分支、尚未提交或推送，交付仍受 `delivery_approved` 门禁约束。
- 第 1–37 节为历史迭代记录；当前能力、验证结果与边界以本节、ECC 审查报告、一致性复核报告与 `.codex/delivery-state.json` 为准。

## 38. 2027-01-02：受限编译期角度单位基础迭代（1.25）

### 38.1 完整质量门禁命令与结果

以下命令在实现、ECC 审查与文档收尾完成后于最终门禁串行真实执行；原始命令输出与退出码位于 `/tmp/rgui-transform-angle-units-verify-20270102/final2/`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-graphics-cpu --test transform_angle_units
cargo test -p rgui-graphics-gpu --test transform_angle_units -- --nocapture
cargo test -p rgui-runtime --test transform_angle_units
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
git diff --check
scripts/check-target-size.sh
openspec validate layout-transform-angle-units-foundation --strict --no-interactive
openspec validate --specs --strict --no-interactive
openspec validate --specs --no-interactive
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，`202` 个 `test result` 分组，合计 `833 passed / 0 failed / 0 ignored`；trybuild `compile_fail` 驱动通过，`24` 个 pass 样例与 `238` 个 fail 样例全部 `ok`，失败夹具均有配对 `.stderr`，日志无 `SKIP`、`GpuUnavailable`、`GPU unavailable` 或 `FAILED`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`12` 个 `test result` 分组，合计 `27 passed / 0 failed / 0 ignored`；其中 `transform_translate_percentage_docs` 为 `5 passed / 0 failed`，包含新增 `version_1_25_documents_transform_angle_units_syntax_model_and_geometry` 守卫。
- `cargo test -p rgui-graphics-cpu --test transform_angle_units`：退出码 `0`，`3 passed / 0 failed / 0 ignored`；`cargo test -p rgui-graphics-gpu --test transform_angle_units -- --nocapture`：退出码 `0`，`2 passed / 0 failed / 0 ignored`，日志无 `SKIP`、`GpuUnavailable` 或 `GPU unavailable`，真实执行 GPU 渲染断言；`cargo test -p rgui-runtime --test transform_angle_units`：退出码 `0`，`2 passed / 0 failed / 0 ignored`，真实执行无窗口交互回归。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，日志无 `SKIP`、`GpuUnavailable` 或 `GPU unavailable`；该入口仅证明双后端入口可运行，不据此声称逐像素通道差。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，保持 `11 packages / 11 workspace members`，`Cargo.toml` 与 `Cargo.lock` 无变化。
- `git diff --check`：退出码 `0`，无空白错误。
- `scripts/check-target-size.sh`：退出码 `0`，实测 `2.47 GiB（2651394048 bytes）`，不超过限额 `5,000,000,000 bytes`。
- `openspec validate layout-transform-angle-units-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-transform-angle-units-foundation' is valid`。
- `openspec validate --specs --strict --no-interactive`：退出码 `1`，`31` 项中 `28 passed / 3 failed`；失败仅为既有历史规格 `layout-flex-wrap` 的两条超长 requirement `WARNING`，以及 `layout-transform-origin-percentage-foundation`、`layout-transform-scale-percentage-foundation` 的 Purpose 占位 `WARNING`。本轮未改写历史规格，不声称该严格规格校验通过，也不将其登记为通过证据。
- `openspec validate --specs --no-interactive`：退出码 `0`，输出 `Totals: 31 passed, 0 failed (31 items)`，上述历史 `WARNING` 仍如实显示。

### 38.2 复跑统计与失败修复事实

- **最终全量工作区测试与复跑**：`cargo test --workspace --all-features` 最终退出码 `0`，日志含 `202` 个 `test result` 分组，合计 `833 passed / 0 failed / 0 ignored`；trybuild `24` 个 pass 样例与 `238` 个 fail 样例全部 `ok`，失败夹具均有配对 `.stderr`，日志无 `SKIP`、`GpuUnavailable`、`GPU unavailable` 或 `FAILED`。无文档守卫基线的预跑为 `190` 组、`806 passed / 0 failed / 0 ignored`，与最终 `rgui-workspace-checks` 的 `12` 组、`27 passed` 相加一致。
- **文档守卫与角度专项回归**：`cargo test -p rgui-workspace-checks` 退出码 `0`，`12` 个 `test result` 分组合计 `27 passed / 0 failed / 0 ignored`，其中 `transform_translate_percentage_docs` 为 `5 passed / 0 failed`（含新增 1.25 文档语义守卫）；语言层角度专项 `style_transform_angle_units_macro` `3 passed`、`style_transform_angle_units_model` `3 passed`、`layout_transform_angle_units_numeric` `2 passed`、`layout_transform_angle_units_composition` `3 passed`、`layout_transform_angle_units_geometry` `3 passed`、`layout_transform_angle_units_clip_hit` `3 passed`、`layout_transform_angle_units_display` `2 passed`；CPU 专项 `transform_angle_units` `3 passed`、GPU 专项 `transform_angle_units` `2 passed`（无 `SKIP`/`GpuUnavailable`，真实执行 GPU 断言）、runtime 专项 `transform_angle_units` `2 passed`（无窗口交互回归）。新增的 1.25 文档语义守卫要求 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与本节记录严格语法、拒绝矩阵、四单位换算、有限性与负零、公开模型与源码身份取舍、旋转/切变归一、成熟库评估、夹具迁移及剩余非目标。
- **失败修复事实**：实现与复跑期间修复了本轮两处 `needless_lifetimes` Clippy 告警（移除冗余显式生命周期），并保留历史测试常量的 `57.295_78` 数字分组写法以满足 lint；最终 Clippy 与格式检查均退出 `0`。文档守卫最初因缺少本节失败，补充本节真实口径后复跑通过；该修复不通过弱化或删除守卫实现。
- **实际夹具迁移**：删除原 `style_transform_rotate_rad.rs/.stderr`、`style_transform_rotate_turn.rs/.stderr`、`style_transform_skew_rad.rs/.stderr`、`style_transform_skew_turn.rs/.stderr`、`style_transform_skew_grad.rs/.stderr`（这些输入现已合法），迁移 `style_transform_skew_axis_units.rs/.stderr` 与 `style_transform_rotate_multi_function.rs/.stderr` 中已合法的单位写法并保留其余拒绝项；新增 `style_transform_rotate_units_valid`、`style_transform_skew_units_valid`、`style_transform_skew_axis_units_valid` pass 样例，以及 `style_transform_angle_units_non_angle`、`style_transform_angle_units_rotate_invalid`、`style_transform_angle_units_skew_invalid` fail 矩阵，实际 pass/fail 数量以日志为准。
- **OpenSpec 复核口径**：活动变更严格校验退出 `0`；全规格严格校验退出 `1` 且三条历史 `WARNING` 仍在，非严格全规格校验退出 `0`。未将非严格或活动变更校验结果替换或伪装为全规格严格通过。
- **设计文档矛盾与决议**：已批准 `design.md` 同时写道宏“不提前执行旋转周期归一”和 `rotate(1turn)` 归一为 `180deg`，两者互相矛盾；后者还与既有 `(-180, 180]` 归一及当前源码/测试预期 `rotate(1turn) -> 0.0` 不一致。本轮不改动已批准 OpenSpec 文本，决议为保留既有源码语义：`rotate` 在宏内继续调用 `normalize_rotate_degrees`，`rotate(0.5turn) -> 180.0`、`rotate(1turn) -> 0.0`、`rotate(-0.25turn) -> -90.0`，并让布局阶段对公开 `f32` 度值的归一保持幂等；`skew`/`skewX`/`skewY` 保持既有 `normalize_transform_skew_degrees` 非周期钳制与 `Affine2D::skew_degrees` 周期三角规则。该矛盾与决议在 ECC review、security review、consistency report 同步记录。

### 38.3 实现、兼容与安全边界

- **严格语法与拒绝矩阵**：`style!` 的 `rotate`、`skew`、`skewX`、`skewY` 共用编译期角度解析；每个角度参数去外围 ASCII 空白后必须是可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点的有限十进制数，且紧邻严格小写的 `deg`、`rad`、`grad`、`turn` 之一。拒绝裸数字、`%`、`px`/`em`/`rem`/`pt` 等其他单位、数字与单位间空白、错误大小写、空参数、多余或尾随参数、逗号/嵌套括号/表达式、`calc()`、科学计数法、`NaN`/`inf`、畸形括号、无空白相邻函数、第 9 项及 `scale`/`scaleX`/`scaleY`/`translate*`/`matrix` 的角度单位；保留具体函数、属性与角度语境诊断。
- **换算、有限性与负零**：宏以 `f64` 完成 `deg = n`、`rad = n * 180 / π`、`grad = n * 0.9`、`turn = n * 360`，依次检查原始数值、换算结果与 `f64 → f32` 最终结果共同满足有限性；非有限、溢出或不可表示输入均编译失败，不静默降级；负零统一归 `+0.0`。转换只展开既有 `Transform::Rotate`/`Transform::Skew` 与 `TransformFunction::Rotate`/`TransformFunction::Skew` 的 `f32` 度字面量，公开模型不变，不引入 `Angle`、`AngleUnit`、单位字符串或运行期路径，且不保留源码词法身份：`rotate(180deg)`、`rotate(0.5turn)` 等产生等价公开度载荷而无法从公开模型还原原单位。
- **归一与单轴等价**：`rotate` 在编译期复用既有 `normalize_rotate_degrees` 落入 `(-180, 180]`，布局再次归一保持幂等；`skew` 保持非周期存储、布局有限钳制与既有周期三角求值。`skew(a)` 未指定 y 为 `+0.0`，`skewX(a)` 精确等价 `skew(a, 0)` 且未指定轴 `+0.0`，`skewY(b)` 精确等价 `skew(0, b)` 且未指定轴 `+0.0`，实现单轴等价；显式零/单位项保持有效 `Some` transform 身份，重复声明末项覆盖、1 至 8 项列表容量和顺序不变。
- **布局、几何与双后端**：单位仅改变编译期度载荷，不读取布局或包含块；列表保持 `F1 ∘ ... ∘ Fn`，整表仅应用一次 `T(origin) ∘ M ∘ T(-origin)`，单 `Translate` 直接路径与祖先 `parent ∘ own` 不变；正常流、flex、尺寸、定位、滚动、粘性、包含块、`source_path` 与布局修订不因单位写法改变。精确 `border_polygon`/`content_polygon`/`clip_polygon`、保守 AABB、`visible`、`overflow-clip-margin`、逆仿射命中、局部圆角/描边 SDF、层叠顺序及反射/零缩放/奇异/极端有限角/组合不可逆共享既有实现；不可逆节点不生成可见命令且不可命中。CPU、GPU 与无窗口 runtime 使用同一最终仿射，无角度专用 GPU 分支或新增 uniform/storage，`UNIFORM_SIZE = 112` 不变。
- **成熟库评估与自研边界**：已评估 `cssparser`（MPL-2.0，成熟但面向运行期 CSS token 解析，与无运行期解析器红线冲突）、`lightningcss`（MPL-2.0，维护活跃但覆盖完整 CSS 流程、依赖面大于本静态子集）、`euclid`（MPL-2.0，成熟几何库但不解析角度单位且不能替代既有 `Affine2D` 有限钳制/奇异/凸几何契约）、`kurbo`（Apache-2.0 OR MIT，活跃曲线/路径库但不提供所需受限语法），四者均不引入。本轮只扩展现有过程宏十进制解析与四个单位后缀换算，复用既有模型与几何管线，因此选择自研；无新依赖、无反向 DAG 边、无 `Cargo.toml`/`Cargo.lock` 变化。
- **安全与交付边界**：生产代码仅修改 `rgui-macros/src/css.rs`，其余为测试、夹具、文档与审查记录；无 `unsafe`、无运行期 CSS/几何解析器、无 JIT/VM/GC、无后端协议或布局分支变化。本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。当前已归档至 `openspec/changes/archive/2027-01-02-layout-transform-angle-units-foundation/`，主规格已同步、活动变更列表为空；尚未创建分支、尚未提交或推送。
- 剩余非目标包括角度单位之外的其他单位、裸数字角度、`%` 角度、`calc()`、三维变换、`matrix3d`、独立 perspective、`clip-path`、动画与过渡、完整 CSS transform、grid、文本测量、增量布局、运行期解析器、新依赖、`unsafe`、JIT 与 tracing GC。

### 38.4 归档与主规格同步

- `openspec archive layout-transform-angle-units-foundation --yes --json` 退出码 `0`，归档至 `openspec/changes/archive/2027-01-02-layout-transform-angle-units-foundation`；`specsUpdated = true`，新增需求 `16`、修改需求 `0`、移除需求 `11`、重命名需求 `0`。其中四份既有主规格以新版本需求替换旧版本需求（移除 `11`、新增 `11`），新建 `openspec/specs/layout-transform-angle-units-foundation/spec.md` 新增 `5` 条需求，合计新增 `16`。
- `openspec list --json` 退出码 `0`，返回 `changes: []`，活动变更列表为空；归档后的 `tasks.md` 为 `22/22` 已勾选、`0` 项未完成；`openspec/specs/` 中无 `ADDED/MODIFIED/REMOVED/RENAMED Requirements` 操作头残留。
- `openspec validate --archived --strict --no-interactive` 退出码 `0`：`29 passed / 0 failed`。
- `openspec validate --specs --no-interactive` 退出码 `0`：`32 passed / 0 failed`；`openspec validate --specs --strict --no-interactive` 退出码 `1`：`28 passed / 4 failed`。严格失败来自既有 `layout-flex-wrap` 两条超长 requirement `WARNING`、既有 `layout-transform-origin-percentage-foundation` 与 `layout-transform-scale-percentage-foundation` 的 Purpose 占位 `WARNING`，以及归档新建 `layout-transform-angle-units-foundation` 主规格时由 CLI 生成的 Purpose 占位 `WARNING`。该严格命令未伪报通过，也未通过改写已批准 delta 或历史规格来消除提示。
- 归档与文档回填完成后复跑 `cargo test -p rgui-workspace-checks` 退出码 `0`（`12` 个 test-result 分组，`27 passed / 0 failed / 0 ignored`），`git diff --check` 退出码 `0`；结果同步记录于 `docs/superpowers/reviews/2027-01-02-layout-transform-angle-units-foundation-archive-consistency.md`；未创建分支、提交、推送或部署。

## 39. 2027-01-02：M1-D1 单窗口生命周期与 macOS 实窗适配

### 39.1 完整质量门禁命令与结果

以下命令在 `M1-D1` 实现、ECC 审查与验证阶段真实执行；原始输出与退出码位于 `/tmp/rgui-m1d1-verified-*` 与 `/tmp/rgui-m1d1-verify-20270102/`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks --all-features
cargo test -p rgui-window --test error_contract --all-features
cargo test -p rgui-window --test backend_selection --all-features
cargo test -p rgui-platform-macos --all-features
openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive
cargo run -p rgui-vertical-slice -- --backend cpu
cargo run -p rgui-vertical-slice -- --backend gpu
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice -- --window-smoke --backend cpu
cargo run -p rgui-vertical-slice -- --window-smoke --backend gpu
git diff --check
scripts/check-target-size.sh
cargo audit --no-fetch --stale
cargo deny check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异；日志 `/tmp/rgui-m1d1-verified-fmt.log`。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示；日志 `/tmp/rgui-m1d1-verified-clippy.log`。
- `cargo test --workspace --all-features`：退出码 `0`，日志含 `215` 个 `test result` 分组，合计 `904 passed / 0 failed / 0 ignored`；日志 `/tmp/rgui-m1d1-verified-workspace-tests.log`。
- `cargo test -p rgui-workspace-checks --all-features`：退出码 `0`，日志含 `13` 个 `test result` 分组，合计 `34 passed / 0 failed / 0 ignored`；日志 `/tmp/rgui-m1d1-verified-workspace-checks.log`。
- `cargo test -p rgui-window --test error_contract --all-features`：退出码 `0`，`4 passed / 0 failed / 0 ignored`；日志 `/tmp/rgui-m1d1-verified-error-contract.log`。
- `cargo test -p rgui-window --test backend_selection --all-features`：退出码 `0`，`9 passed / 0 failed / 0 ignored`；日志 `/tmp/rgui-m1d1-verified-backend-selection.log`。
- `cargo test -p rgui-platform-macos --all-features`：退出码 `0`，单元测试 `6 passed`，翻译契约集成测试 `7 passed`，合计 `13 passed / 0 failed / 0 ignored`；日志 `/tmp/rgui-m1d1-verified-macos-tests.log`。
- `openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive`：退出码 `0`，输出 `Change 'single-window-lifecycle-macos-adaptation' is valid`；日志 `/tmp/rgui-m1d1-verified-openspec-validate.log`。
- 既有离屏入口 `--backend cpu`、`--backend gpu`、`--backend both` 均退出码 `0`；日志分别为 `/tmp/rgui-m1d1-verified-offscreen-cpu.log`、`/tmp/rgui-m1d1-verified-offscreen-gpu.log`、`/tmp/rgui-m1d1-verified-offscreen-both.log`。`both` 仅证明入口可运行，不据此声称逐像素通道差。
- 实窗入口 `--window-smoke --backend cpu` 与 `--window-smoke --backend gpu` 均退出码 `0`，日志 `/tmp/rgui-m1d1-verified-window-smoke-cpu.log`、`/tmp/rgui-m1d1-verified-window-smoke-gpu.log` 均包含 `window smoke succeeded: backend=<cpu|gpu> state=Stopped resources=4/4 active=0 artifact=artifacts/windows/macos-single-window-smoke.json`。
- `git diff --check`：退出码 `0`，无空白错误；日志 `/tmp/rgui-m1d1-verified-git-diff-check.log`。
- `scripts/check-target-size.sh`：退出码 `0`，实测 `3.43 GiB（3682107392 bytes）`，不超过 `5,000,000,000 bytes` 限额；日志 `/tmp/rgui-m1d1-verified-target-size.log`。
- `cargo audit --no-fetch --stale`：退出码 `0`，但如实保留既有 `paste 1.0.15` 的 `RUSTSEC-2024-0436` unmaintained 警告；依赖链为 `paste → metal → wgpu-hal → wgpu → rgui-graphics-gpu`；日志 `/tmp/rgui-m1d1-verified-cargo-audit.log`。
- `cargo deny check`：退出码 `5`，**未通过**；日志 `/tmp/rgui-m1d1-verify-20270102/cargo_deny.log` 末尾为 `advisories FAILED, bans ok, licenses FAILED, sources ok`，因既有 `paste` advisory 与仓库尚无可用 `deny.toml` allowlist 导致，不将该项登记为通过或通过证据。

### 39.2 实现、产物与范围事实

- **平台无关契约**：`rgui-window` 提供显式单窗口生命周期状态机、十类结构化错误及清理聚合、稳定资源句柄与逆序释放台账、物理/逻辑尺寸及缩放指标快照、仅生命周期事件、显式 CPU/GPU 选择（GPU 不可用不静默回退 CPU）、`ScriptedAdapter`/`ScriptedScript` 确定性适配器与单窗口会话编排。
- **macOS 实窗适配**：`rgui-platform-macos` 通过私有 `objc2`/AppKit 边界实现真实单窗口创建、有界事件泵、两次尺寸变化与缩放观测、原生关闭归一化和逆序资源清理；原生类型不进入平台无关公开 API。
- **依赖与安全边界**：workspace 保持 `unsafe_code = "deny"`；`rgui-window` 与 `rgui-platform-macos` 无新增 `unsafe` 块或直接 FFI 声明；`rgui-runtime` 直接正常依赖仍恰为 `rgui-lang` 与 `rgui-graphics-core`。ADR `docs/adr/0001-macos-window-event-loop-library.md` 记录候选库评估与 `objc2` 精确版本选择。
- **校验产物**：`artifacts/windows/macos-single-window-smoke.json` 由真实 GPU 冒烟写入，记录 `backend = "gpu"`、`state_trace = [Starting, Running, CloseRequested, Stopping, Stopped]`、初始 `640×420 @ 2.0`、两次缩放后 `800×520 @ 2.0` 与 `1024×640 @ 2.0`、`created = 4`、`released = 4`、`active = 0`、`release_order = [Backend, Surface, Window, EventLoop]`、`cleanup_invocations = 1`、`cleanup_succeeded = true`、`pixels_presented = false`、`screenshot = null`。
- **显式不宣称呈现**：`M1-D1` 不实现像素表面绘制或截图；CPU/GPU 实窗冒烟只证明真实窗口创建、尺寸/缩放观测、原生关闭与资源清理，`GpuRenderer` 仍只做离屏渲染，不创建窗口表面。
- **ECC 与安全审查**：`docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-review.md` 与 `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-security-review.md` 记录开放发现 `0`、`findings_resolved = true`、`security_checked = true`；本轮 `ui = false`、`design_change = false`、`a11y_checked = false`，未启用 UI UX Pro Max、Chrome CDP 截图或无障碍检查。
- **范围边界**：仅实现 `M1-D1`；未提前实现 `M1-D2` 字体/文本/图片/最小表面呈现、`M1-D3` 输入与 IME、`M1-D4` 端到端演示与截图，也未扩展到 Windows/Linux、多窗口、多显示器、全屏、菜单、托盘、剪贴板、拖放或文件对话框。
- 当前仅推进到 `consistency_verified` 门禁；尚未请求或记录 `delivery_approved`，未同步主规格、未归档 OpenSpec、未创建分支、未提交或推送。

### 39.3 文档回填后的复跑与一致性证据

- `cargo test -p rgui-workspace-checks --all-features`：文档回填后退出码 `0`，`13` 个 `test result` 分组，合计 `34 passed / 0 failed / 0 ignored`；日志 `/tmp/rgui-m1d1-consistency-workspace-checks.log`。既有文档守卫全部保持通过。
- `git diff --check`：文档回填后退出码 `0`，无空白错误；日志 `/tmp/rgui-m1d1-consistency-git-diff-check.log`。
- `openspec validate single-window-lifecycle-macos-adaptation --strict --no-interactive`：文档回填后退出码 `0`，输出 `Change 'single-window-lifecycle-macos-adaptation' is valid`；日志 `/tmp/rgui-m1d1-consistency-openspec-validate.log`。
- `rg -n -- '^\s*- \[ \]' docs/superpowers/plans openspec/changes`：无匹配，`rg` 退出码 `1`，按约定解释为未勾选项 `0`；日志 `/tmp/rgui-m1d1-consistency-unchecked.log` 为空。`tasks.md` 为 `34/34` 已勾选，实施计划为 `35/35` 已勾选。
- 蓝图/架构守卫字符串核对：`无运行期 CSS 解析器`、`无运行期 CSS/几何解析器`、`无 GPU 专用列表分支`、`无 GPU 专用矩阵分支`、`无 GPU 专用百分比平移分支`、`无 GPU 专用原点分支`、`无 GPU 专用缩放百分比分支`、`无 GPU 专用 skewX/skewY 分支`、`无 GPU 专用 translateX/translateY/scaleX/scaleY 分支`、`| 1.25 | 2027-01-02 |`、`当前能力版本 1.25` 全部存在。
- 一致性逐项复核见 `docs/superpowers/reviews/2027-01-02-single-window-lifecycle-macos-adaptation-consistency.md`：workspace `13` 个 members、`unsafe`/直接 FFI 目标扫描无匹配、`rgui-runtime` 直接正常依赖保持 `rgui-lang` + `rgui-graphics-core`、实窗产物 `pixels_presented = false`/`screenshot = null` 均与规格、实现和证据一致。
- `cargo deny check` 退出 `5`、既有 `paste 1.0.15` unmaintained advisory 与 `block v0.1.6` future-incompatibility 警告在报告和一致性复核中继续如实披露，未伪报为通过。

## 23. 2026-12-30：滚动容器与确定性滚动偏移基础迭代

### 23.1 完整质量门禁命令与结果

以下命令均在 `layout-scroll-container-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-scroll-verify-20261230-220136/`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo test -p rgui-lang --test layout_scroll_container
cargo test -p rgui-runtime --test wheel_scroll
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail -- --nocapture
cargo test -p rgui-vertical-slice --test vertical_slice -- --nocapture
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-scroll-container-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `64` 个 test-result 分组，`374 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组，`9 passed / 0 failed`。
- `cargo test -p rgui-lang --test layout_scroll_container`：退出码 `0`，`12 passed / 0 failed`。
- `cargo test -p rgui-runtime --test wheel_scroll`：退出码 `0`，`12 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_model`：退出码 `0`，`16 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_macro`：退出码 `0`，`19 passed / 0 failed`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，驱动测试 `1 passed / 0 failed`；trybuild `5 pass / 93 fail`（共 `98` 个夹具）。
- `cargo test -p rgui-vertical-slice --test vertical_slice -- --nocapture`：退出码 `0`，`13 passed / 0 failed`；真实输出包含 `11` 条场景最大通道差均为 `0`，未出现 `GpuUnavailable`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，仅作为双后端入口可运行证据，不单独替代逐场景像素断言。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`Cargo.toml` 与 `Cargo.lock` 未修改。
- `openspec validate layout-scroll-container-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-scroll-container-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。

### 23.2 CPU/GPU 渲染与兼容基线

- `apps/rgui-vertical-slice/tests/vertical_slice.rs` 的 `13` 项测试通过，覆盖滚动溢出、嵌套滚动、粘性滚动、固定逃逸与既有定位/层叠基线；带 `--nocapture` 的 `10.stderr` 记录 `11` 条场景最大通道差均为 `0`，无 `GpuUnavailable`。
- `cargo test -p rgui-lang --test layout_scroll_container` 覆盖四值 `Overflow`、`ScrollOffset` 归一化、正常流滚动范围、显式入口等价、嵌套累计、固定子树隔离、裁剪/可见性/命中一致与极端数值有限性。
- `cargo test -p rgui-runtime --test wheel_scroll` 覆盖最近可滚动容器查找、双轴独立累加与钳制、固定边界隔离、非有限输入安全拒绝、pressed/focus 保持、`sync` 保留/重钳制/清理与确定性重放。
- `cargo test -p rgui-workspace-checks` 的 `9` 项架构检查通过：无新增依赖、无反向边或循环依赖、无运行期解释器/脚本引擎/JIT/GC/外部 VM，工作区 `unsafe_code = "deny"` 保持不变。

### 23.3 规格、任务与文档同步说明

- 活动变更 `openspec/changes/layout-scroll-container-foundation/` 的 `8` 份规格合计 `85 Requirements / 276 Scenarios`：`layout-scroll-container` `12/27`、`headless-interaction-runtime` `11/33`、`layout-tree-foundation` `9/53`、`layout-overflow-clipping` `8/27`、`layout-relative-positioning` `11/29`、`layout-absolute-positioning` `12/46`、`layout-fixed-positioning` `12/34`、`layout-sticky-positioning` `10/27`。
- 已批准 `proposal.md`、`design.md` 与全部 `specs/**/spec.md` 保持批准内容未修改；当前仍为活动变更，尚未执行 `openspec-sync-specs`、尚未归档、尚未创建分支、尚未提交或推送。
- 任务清单 `openspec/changes/layout-scroll-container-foundation/tasks.md` 全部 `30/30` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-30-layout-scroll-container-foundation.md` 全部 `40/40` 项已勾选，执行状态为“实现已完成、审查与验证完成，等待最终交付审批。”。计划正文中“11 个规格文件”为笔误，实际为 `8` 份，不修改已批准计划正文。
- 公开文档 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/interaction-runtime.md`、`docs/framework-blueprint.md`（版本 `1.10`）已同步四值 `Overflow`、`ScrollOffset`、`compute_layout_with_scroll_offsets`、滚动范围/归一化、嵌套累计、固定隔离、滚动感知粘性、裁剪/显示/命中一致、`Wheel` 与 `sync` 规则。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-30-layout-scroll-container-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-30-layout-scroll-container-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- 第 1–22 节是历史迭代记录；本轮交付判断以第 23 节、两份审查报告与 `.codex/delivery-state.json` 为准。

### 23.4 剩余边界与环境提示

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响格式、Clippy、编译或测试退出码，按用户指令忽略。
- 本轮完成的是滚动容器与确定性滚动偏移基础：`Overflow::{Visible, Hidden, Scroll, Auto}`、`ScrollOffset` 与显式滚动布局入口、基于未滚动正常流 `border_box` 的范围/归一化、嵌套累计、固定子树隔离、滚动感知粘性、最终裁剪/显示/命中一致、`InputEvent::Wheel` 与运行时 `sync` 滚动键维护，以及 CPU/GPU 一致基线。
- 当前仍未实现：滚动条、惯性/平滑/吸附、滚动事件协议、分轴 `overflow-x`/`overflow-y`、`overflow: clip`、完整 CSS 滚动包含块、完整 CSS sticky、完整 CSS 固定包含块条件（`transform`/`filter`/`contain` 等）、`transform`/`translate`、grid、增量布局、稳定跨修订节点身份、平台输入路由与 IME、无障碍几何桥接等，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮尚未提交、尚未推送；当前变更仍为工作区未提交改动，交付审批与归档状态以 `.codex/delivery-state.json` 为准。

## 22. 2026-12-30：粘性定位与静态视觉基础迭代

### 22.1 完整质量门禁命令与结果

以下命令均在 `layout-sticky-positioning-foundation` 实现完成、交付审批前真实执行；原始日志位于 `/tmp/rgui-sticky-verify/`：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-sticky-positioning-foundation --strict --no-interactive
git diff --check
cargo test -p rgui-lang --test layout_sticky_positioning
cargo test -p rgui-vertical-slice --test sticky_vertical_slice -- --nocapture
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail -- --nocapture
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示。
- `cargo test --workspace --all-features`：退出码 `0`，共 `62` 个 test-result 分组，`337 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组，`9 passed / 0 failed`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，仅作为双后端垂直切片入口可运行证据，不单独作为 GPU 像素一致性证据。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`Cargo.toml` 与 `Cargo.lock` 未修改。
- `openspec validate layout-sticky-positioning-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-sticky-positioning-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误。
- `cargo test -p rgui-lang --test layout_sticky_positioning`：退出码 `0`，`17 passed / 0 failed`。
- `cargo test -p rgui-vertical-slice --test sticky_vertical_slice -- --nocapture`：退出码 `0`，`2 passed / 0 failed`；输出 `sticky scene max channel difference: 0`，未出现 `GpuUnavailable`。
- `cargo test -p rgui-lang --test style_model`：退出码 `0`，`15 passed / 0 failed`。
- `cargo test -p rgui-lang --test style_macro`：退出码 `0`，`18 passed / 0 failed`。
- `cargo test -p rgui-lang --test compile_fail -- --nocapture`：退出码 `0`，驱动测试通过；trybuild 的 `5` 个通过夹具与 `90` 个失败夹具共 `95` 个夹具全部通过。

### 22.2 CPU/GPU 渲染与兼容基线

- `apps/rgui-vertical-slice/tests/sticky_vertical_slice.rs` 的 `sticky_scene_displays_expected_final_geometry_and_is_cpu_gpu_consistent` 使用 `sticky_positioning_layout` 与 `sticky_positioning_display_list` 构造包含顶部/左侧粘性位移、父内容盒约束、隐藏裁剪与正负 `z-index` 重叠的静态场景；测试同时断言最终 `border_box`、`clip_rect`、CPU 采样像素、GPU 采样像素及逐像素最大通道差 `<= 3`，真实输出 `sticky scene max channel difference: 0` 且无 `GpuUnavailable`。
- GPU 像素一致性结论只取自上述真实带 `--nocapture` 的测试，不从 `cargo run -p rgui-vertical-slice -- --backend both` 泛化。
- `cargo test --workspace --all-features` 的 `337 passed` 与 `rgui-workspace-checks` 的 `9 passed` 覆盖既有布局、宏、组件、依赖方向、运行期红线与 CPU/GPU 回归基线；本轮未修改依赖清单、渲染器接口或后端实现。
- 本轮 `ui = false`、`design_change = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据来自真实 CPU/GPU 离屏渲染测试，无 Chrome CDP 截图需求。

### 22.3 新增与更新测试覆盖

- `rgui-lang/tests/layout_sticky_positioning.rs` 共 `17` 项，覆盖：正常流/flex/`order`/`gap`/`grow`/`shrink`/交叉轴/父与固有尺寸、源树身份与重复布局（`sticky_matches_static_normal_flow_for_flex_sizing_order_and_gap`、`sticky_column_gap_grow_shrink_stretch_and_intrinsic_sizes_match_static`、`sticky_retains_node_ids_source_paths_direct_children_and_source_order`、`nested_sticky_thresholds_use_unshifted_normal_flow_geometry`）；同轴优先级、百分比、零视口、自动回退、非有限 inset、负值、父内容盒与根视口约束（`sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically`、`sticky_parent_content_box_and_root_viewport_constrain_displacement`、`sticky_negative_insets_auto_and_same_axis_fallback_are_deterministic`）；视觉传播、绝对包含块与固定隔离（`sticky_displacement_propagates_to_flow_relative_and_absolute_descendants`、`sticky_ancestor_absolute_containing_block_uses_unshifted_content_box`、`fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves`）；裁剪、可见性、层叠、显示与命中及数值安全（`sticky_clipping_and_stacking_preserve_final_geometry_contract`、`sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport`、`sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box`、`sticky_overflow_hidden_final_border_clips_flow_but_fixed_child_escapes`、`sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit`、`extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic`、`hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry`）。
- `apps/rgui-vertical-slice/tests/sticky_vertical_slice.rs` 共 `2` 项：`sticky_scene_displays_expected_final_geometry_and_is_cpu_gpu_consistent` 与 `sticky_scene_ports_derive_from_target_dimensions`。
- `rgui-lang/tests/style_model.rs` 共 `15` 项通过，新增 `position_sticky_is_public_copyable_and_matchable` 与 `sticky_overrides_position_without_disturbing_other_insets`，覆盖根模块重导出、`Debug + Clone + Copy + PartialEq + Eq`、五变体匹配、默认五字段 `None`、显式覆盖与 `None` 保留。
- `rgui-lang/tests/style_macro.rs` 共 `18` 项通过，新增 `style_macro_expands_sticky_and_last_position_wins`，覆盖 `position: sticky` 编译期展开、重复声明最后生效与四边有符号 inset 保持。
- trybuild 夹具共 `5` 个通过、`90` 个失败、合计 `95` 个全部通过：新增通过夹具 `style_position_sticky.rs`；新增失败夹具 `style_invalid_position_sticky_case`（`STICKY`）、`style_invalid_position_sticky_title_case`（`Sticky`）、`style_invalid_position_sticky_extra_token`（`sticky extra`）、`style_invalid_position_stickyx`（`stickyx`）、`style_invalid_position_sticky_custom`（`STICKY-CUSTOM`）与 `style_invalid_position_unknown`（未知关键字），并移除原先把 `sticky` 作为非法项的旧夹具；上述错误均在编译期携带 `position` 语境失败。

### 22.4 OpenSpec、任务与一致性说明

- 活动变更 `openspec/changes/layout-sticky-positioning-foundation/` 的七份规格合计 `66 Requirements / 213 Scenarios`：`layout-sticky-positioning` `10/26`、`layout-relative-positioning` `5/14`、`layout-absolute-positioning` `12/45`、`layout-fixed-positioning` `12/33`、`layout-overflow-clipping` `8/22`、`layout-stacking-contexts` `10/28`、`layout-tree-foundation` `9/45`。
- 已批准 `proposal.md`、`design.md` 与七份 `specs/**/spec.md` 保持批准内容未修改；当前仍为活动变更，尚未执行 `openspec-sync-specs`、归档、分支、提交或推送。
- 任务清单 `openspec/changes/layout-sticky-positioning-foundation/tasks.md` 全部 `28/28` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-30-layout-sticky-positioning-foundation.md` 全部 `50/50` 项已勾选，执行状态为“实现已完成、审查与验证完成，等待最终交付审批。”。
- 公开文档 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`（版本 `1.9`）已同步五值 `Position`、`style!` 的 `sticky` 语法、正常流参与、未移位快照求解、父内容盒与视口约束、传播、固定隔离、绝对包含块、裁剪/层叠/命中与真实能力边界。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-30-layout-sticky-positioning-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-30-layout-sticky-positioning-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- 当前公开文档未残留旧四值 `Position::{Static, Relative, Absolute, Fixed}` 声明，也未继续把 `sticky` 定位列为未实现；`docs/framework-blueprint.md` 版本 `1.8` 历史记录中的“`style!` 四值定位语法”属于历史版本说明，不是当前能力声明。`docs/verification.md` 第 21.5 节“仍明确未实现：`sticky` 定位”同样属于历史时点。
- 第 1–21 节是历史迭代记录；本轮交付判断以第 22 节、两份审查报告与 `.codex/delivery-state.json` 为准。

### 22.5 环境提示与能力边界

- 外部依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响格式、Clippy、编译或测试退出码，按用户指令忽略。
- 本轮仅完成静态粘性定位基础：`Position::Sticky` 公开变体与同值重导出保持不变、`style!` 编译期 `position: sticky`、完整正常流参与、基于未移位正常流快照的逐轴确定性位移、父内容盒与目标视口约束、同轴起始侧优先、视觉传播、绝对定位未移位包含块、固定子树隔离、遵循隐藏裁剪与最终边框盒裁剪、不自动创建层叠上下文、数值安全与 CPU/GPU 一致性。
- 当前仍不包含滚动偏移、滚动容器、滚动驱动的粘性生命周期、完整 CSS sticky、完整 CSS 固定/粘性包含块条件（`transform`/`filter`/`contain` 等）、`transform`/`translate`、分轴 `overflow`、`clip-path`、grid、增量布局、稳定跨修订节点身份、输入路由、焦点与无障碍几何桥接；不得把本轮描述为完整 CSS 定位或完整布局系统，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮尚未提交、尚未推送；当前变更仍为工作区未提交改动，交付审批与归档状态以 `.codex/delivery-state.json` 为准。

## 21. 2026-12-30：固定定位与视口包含块基础迭代

### 21.1 完整质量门禁命令与结果

以下命令均在 `layout-fixed-positioning-foundation` 实现完成、交付审批前真实执行（执行时间 `2026-12-30 16:31:00–16:31:15 +0800`）：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-fixed-positioning-foundation --strict --no-interactive
git diff --check
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-vertical-slice --test vertical_slice fixed_ -- --nocapture
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅既有第三方依赖 `block v0.1.6` 的 future-incompatibility 提示，不影响退出码。
- `cargo test --workspace --all-features`：退出码 `0`，共 `60` 个 test-result 分组，`315 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed / 0 ignored`（依赖策略 `6`、渲染一致性 `1`、运行期依赖 `2`）。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，仅确认命令成功与双后端入口可运行；该命令未逐像素输出，不单独作为 GPU 像素一致性证据。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；未新增 crate 或第三方依赖。
- `openspec validate layout-fixed-positioning-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-fixed-positioning-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。
- `cargo test -p rgui-lang --test layout_fixed_positioning`：退出码 `0`，`15 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-vertical-slice --test vertical_slice fixed_ -- --nocapture`：退出码 `0`，`3 passed / 0 failed / 6 filtered out`；三项固定定位场景均真实输出 `fixed scene max channel difference: 0`，未出现 `GpuUnavailable`，断言整帧最大通道差 `0 <= 3`。

### 21.2 CPU/GPU 渲染与兼容基线

- `apps/rgui-vertical-slice/tests/vertical_slice.rs` 新增 `3` 项固定定位场景：
  - `fixed_viewport_stretch_single_anchor_and_offset_isolation_render_consistently`：在 `120 x 100` 视口验证固定自动拉伸、右侧/底部单侧锚定与祖先相对偏移隔离的 CPU/GPU 一致性。
  - `fixed_absolute_descendants_and_nested_fixed_escape_clipping_render_consistently`：验证固定节点自身 `overflow: hidden` 裁剪绝对后代、隐藏祖先不裁剪固定节点、嵌套固定重新以视口锚定。
  - `fixed_z_index_layers_render_consistently_on_cpu_and_gpu`：验证固定定位不创建层叠上下文以及负值/正常/同值 `z-index` 的绘制顺序。
- 上述 `3` 项带 `--nocapture` 的测试均输出 `fixed scene max channel difference: 0` 且未出现 `GpuUnavailable`；GPU 像素验证依据是这三项真实测试，而不是自 `cargo run -p rgui-vertical-slice -- --backend both` 泛化得出。
- 既有 `320 x 200` 垂直切片、相对定位、绝对定位、溢出裁剪、层叠上下文与其余回归测试随 `cargo test --workspace --all-features` 全部通过；本轮未运行 `layout_viewports` 示例，未更新既有 PNG 产物基线。

### 21.3 新增与更新测试覆盖

- `rgui-lang/tests/layout_fixed_positioning.rs`：新增 `15` 项通过，覆盖固定节点在任意祖先定位下始终以视口为包含块、根固定与零视口/单轴零视口百分比、脱离 flex 正常流与列向 flex `grow`/`gap`、仅含固定子项的自动尺寸父容器、百分比 `min/max` 按视口轴解析、固定子树祖先相对偏移隔离与嵌套固定重锚定、隐藏祖先跳过固定子树且固定节点自身裁剪仅约束普通/绝对后代、固定节点内容盒作为绝对后代包含块、固定节点不创建层叠上下文且保留 `z-index` 顺序、非有限 inset 保留已指定零语义、极端几何与重复布局确定有限。
- `rgui-lang/tests/style_model.rs`：`13` 项通过，新增 `fixed_position_is_public_reexported_and_cascades_independently`，并更新穷举匹配覆盖 `Position::Fixed` 公开重导出、trait、默认五字段与独立级联。
- `rgui-lang/tests/style_macro.rs`：`17` 项通过，新增 `style_macro_expands_fixed_and_last_position_wins`，覆盖 `position: fixed` 编译期展开、重复声明最后生效与有符号 inset。
- trybuild 编译夹具：`4` 个通过夹具与 `85` 个失败夹具全部通过；新增 `style_position_fixed.rs` 通过夹具，以及 `style_invalid_position_fixed_case`（`FIXED`）、`style_invalid_position_fixed_extra_token`（`fixed extra`）、`style_invalid_position_fixedx`（`fixedx`）失败夹具，并移除旧的 `style_invalid_position_fixed` 失败夹具。
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`：`9` 项通过，其中新增上述 `3` 项固定定位 CPU/GPU 场景。
- 既有回归套件全部通过：`layout_absolute_positioning` `18`、`layout_relative_positioning` `16`、`layout_stacking_contexts` `16`、`layout_box_model` `16`、`layout_flex_wrap` `17`、`layout_spacing` `14`、`layout_tree` `12`、`hit_testing` `12`、`layout_overflow_clipping` `11`、`layout_pipeline` `21`。

### 21.4 OpenSpec、任务与一致性说明

- 活动变更规格合计 `36 Requirements / 126 Scenarios`：`layout-fixed-positioning` `11/32`、`layout-absolute-positioning` `8/30`、`layout-relative-positioning` `5/13`、`layout-overflow-clipping` `4/14`、`layout-stacking-contexts` `4/12`、`layout-tree-foundation` `4/25`；`openspec validate layout-fixed-positioning-foundation --strict --no-interactive` 退出码 `0`。
- 已批准 `proposal.md`、`design.md` 与 `specs/*/spec.md` 保持批准内容未修改；当前仍为活动变更，尚未归档、尚未同步主规格。
- 任务清单 `openspec/changes/layout-fixed-positioning-foundation/tasks.md` 全部 `30/30` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-30-layout-fixed-positioning-foundation.md` 全部 `48` 个步骤已勾选，执行状态更新为“已完成（待交付审批与归档）”。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-30-layout-fixed-positioning-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-30-layout-fixed-positioning-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- 第 1–20 节是历史迭代记录，其中第 20 节“固定/粘性定位仍未实现”等描述属于该历史时点；固定定位当前能力、验证结果与边界以本节、两份审查报告与 `.codex/delivery-state.json` 为准。

### 21.5 环境提示与能力边界

- 第三方依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，不影响格式、Clippy、编译或测试退出码，按用户指令忽略。
- 本轮 `ui = false`、`design_change = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据来自真实 CPU/GPU 离屏渲染测试与断言，无 Chrome CDP 截图需求。
- 本轮仅完成 `position: fixed` 与视口包含块基础子集：公开 `Position::Fixed`、`style!` 编译期 `position: fixed` 展开、固定节点始终以目标视口为包含块、脱离 flex 正常流与固有尺寸、复用确定性单轴 inset 求解（自动拉伸、起止锚定、`margin`、`box-sizing`、`min/max`、零视口与数值钳制）、固定子树祖先相对偏移隔离与隐藏裁剪逃逸、固定节点自身 `overflow: hidden` 仅裁剪普通/绝对后代、固定节点内容盒作为绝对后代包含块、嵌套固定重新锚定、层叠规则独立组合及显示列表/命中测试共享最终几何。
- 仍明确未实现：`sticky` 定位、完整 CSS 固定包含块条件（`transform`/`filter`/`contain`/滚动容器）、滚动偏移与滚动条、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`overflow: auto|scroll|clip`、`clip-path`/遮罩、`transform`/`translate`、完整 CSS 绘制阶段层叠与由 `opacity`/`transform`/`filter`/`isolation` 触发的层叠上下文、grid、`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、宽高比、完整 flex 剩余能力、RTL/逻辑属性、DPI 与像素网格对齐、文本测量与图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由/焦点/IME 与无障碍几何桥接，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮尚未提交、尚未推送；当前变更仍为工作区未提交改动，交付审批与归档状态以 `.codex/delivery-state.json` 为准。

## 20. 2026-12-30：绝对定位与最近定位祖先包含块基础迭代

### 20.1 完整质量门禁命令与结果

以下命令均在 `layout-absolute-positioning-foundation` 实现完成、交付审批前真实执行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
cargo test -p rgui-vertical-slice --test vertical_slice absolute_positioning_renders_consistently_on_cpu_and_gpu -- --nocapture
cargo metadata --no-deps --format-version 1
openspec validate layout-absolute-positioning-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅有既有第三方依赖 `block v0.1.6`（经 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入）的 future-incompatibility 提示，按用户指令忽略且不修改依赖链。
- `cargo test --workspace --all-features`：退出码 `0`，共 `295 passed / 0 failed / 0 ignored`，包含新增绝对定位、样式宏、样式模型、依赖策略、双后端渲染和既有回归测试。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，`9 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU 与 GPU 双后端完成，仅有上述第三方依赖提示。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，重新生成 7 组布局视口 CPU/GPU 渲染产物，仅有上述第三方依赖提示。
- `cargo test -p rgui-vertical-slice --test vertical_slice absolute_positioning_renders_consistently_on_cpu_and_gpu -- --nocapture`：退出码 `0`，`1 passed / 0 failed / 5 filtered out`；输出 `absolute positioning max channel difference: 0`，未出现 `GpuUnavailable`，实际比较了绝对定位场景的 CPU/GPU 像素与关键采样点。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 仍为 `11` 个 package、`11` 个 workspace member；`Cargo.toml` 与 `Cargo.lock` 无变化，未新增 crate 或第三方依赖。
- `openspec validate layout-absolute-positioning-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-absolute-positioning-foundation' is valid`（交付审批前执行）。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

### 20.2 CPU/GPU 渲染与兼容基线

- `cargo run -p rgui-vertical-slice --example layout_viewports` 重新生成 `artifacts/renders/` 下 7 组、共 14 个 CPU/GPU PNG；重新计算得到的尺寸、字节数与 SHA-256 与本文件第 19 节基线逐项一致：
  - `vertical-slice-cpu/gpu.png`：`320 x 200`、`4902` bytes、SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`
  - `layout-desktop-cpu/gpu.png`：`320 x 200`、`7873` bytes、SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`
  - `layout-mobile-cpu/gpu.png`：`720 x 1280`、`78621` bytes、SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`
  - `layout-wrap-desktop-cpu/gpu.png`：`320 x 200`、`6795` bytes、SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`
  - `layout-wrap-mobile-cpu/gpu.png`：`720 x 1280`、`37456` bytes、SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`
  - `box-model-desktop-cpu/gpu.png`：`320 x 200`、`6112` bytes、SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`
  - `box-model-mobile-cpu/gpu.png`：`720 x 1280`、`47699` bytes、SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`
- `apps/rgui-vertical-slice/tests/vertical_slice.rs` 新增 `absolute_positioning_renders_consistently_on_cpu_and_gpu`，在 `120 x 100` 内存视口中组合相对祖先偏移、绝对定位裁剪、自动拉伸、嵌套绝对节点、左右锚定与越界可见性；断言 CPU 关键采样点颜色、CPU/GPU 采样点一致以及整帧最大通道差 `0 <= 3`。该测试真实通过且未触发 `GpuUnavailable`。
- 原有 `320 x 200` 垂直切片、相对定位、隐藏裁剪、层叠与视口示例 PNG 均保持既有字节数和哈希，未改变缺省或既有相对定位基线。

### 20.3 新增与更新测试覆盖

- `rgui-lang/tests/layout_absolute_positioning.rs`：共 `18` 项通过，覆盖公开 API 与五字段级联、最近相对/绝对祖先包含块、静态祖先与静态根回退、隐藏/视口外/零内容盒祖先、flex 脱离与固有尺寸排除、父子和源顺序身份、绝对轴拉伸（含计算出的 `Rect::new(25.0, 30.0, 160.0, 70.0)`）、`min/max`/`box-sizing`/零包含块、起始/终点/无侧/`Auto`/正负百分比锚定、绝对根、嵌套绝对与相对祖先累计一次、后代内容盒百分比/gap/相对 inset、最终几何驱动裁剪/可见性/显示/命中、末尾 flex 子项切换为绝对后的正常流与身份保持、`z-index` 分组与源先序、非有限 inset 与极端数值安全、复杂场景重复布局确定性。
- `rgui-lang/src/layout.rs` 新增 `3` 项单元测试：`descendant_containing_block_tracks_positioned_content_boxes`、`non_finite_insets_normalize_to_specified_zero` 与 `resolve_absolute_axis_handles_stretch_origin_and_box_constraints`。
- `rgui-lang/tests/style_model.rs`：共 `12` 项通过，新增 `absolute_position_is_public_reexported_and_matches_all_variants` 与 `apply_over_absolute_and_none_preserve_independent_inset_fields`。
- `rgui-lang/tests/style_macro.rs`：共 `16` 项通过，新增 `style_macro_expands_absolute_and_last_position_wins`；`style_valid.rs` 新增 `position: absolute` 与重复声明最后生效的通过样例。
- 编译失败夹具：`rgui-lang/tests/compile_fail.rs` 的 `1` 项驱动测试通过，trybuild 共 `3` 个合法通过样例与 `83` 个编译失败样例全部通过；删除旧 `style_invalid_position_absolute.{rs,stderr}`，新增 `style_invalid_position_absolute_case` 与 `style_invalid_position_absolute_extra_token` 两组失败夹具，继续验证 `fixed`、`sticky`、空值、错误大小写及额外 token 的诊断。
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`：共 `6` 项通过，新增上述 CPU/GPU 绝对定位一致性测试。
- 既有回归：`layout_tree` `12`、`hit_testing` `12`、`layout_stacking_contexts` `16`、`layout_relative_positioning` `16`、`layout_overflow_clipping` `11`、`layout_box_model` `16`、`layout_spacing` `14`、`layout_flex_wrap` `17`、`layout_pipeline` `21` 与 `rgui-workspace-checks` `9` 全部通过。

### 20.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-absolute-positioning-foundation` 在交付审批前通过严格校验，并在 `delivery_approved` 通过后归档至 `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/`；主规格已同步：`openspec/specs/layout-absolute-positioning/spec.md` 新增 `12` 条需求，`openspec/specs/layout-relative-positioning/spec.md` 修改 `5` 条需求，`openspec/specs/layout-tree-foundation/spec.md` 修改 `3` 条需求。三份变更规格合计 `20 Requirements / 58 Scenarios`（`layout-absolute-positioning` `12/30`、`layout-relative-positioning` `5/11`、`layout-tree-foundation` `3/17`），一致性复核报告逐条记录对应实现与测试证据。
- 归档后校验真实结果：`openspec validate --archived --strict --no-interactive` 退出码 `0`（`Totals: 11 passed, 0 failed (11 items)`）；`openspec validate layout-absolute-positioning --type spec --strict --no-interactive` 与 `openspec validate layout-relative-positioning --type spec --strict --no-interactive` 均退出码 `0` 并报告规格有效；`openspec validate layout-tree-foundation --type spec --strict --no-interactive` 退出码 `1`，仅报告主规格 `requirements[2]`、`requirements[3]` 需求文本超过 `500` 字符的警告。该警告由已批准增量同步进入主规格，未修改已批准规格正文，作为剩余非阻塞 lint 风险登记；`git diff --check` 退出码 `0`。
- 已批准规格文本（归档后位于 `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/specs/`）保持批准内容未修改，主规格由 OpenSpec 归档流程同步。
- 规格笔误已记录：`openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/specs/layout-absolute-positioning/spec.md` 的“两侧锚定与自动尺寸拉伸”场景在正文写位置为 `(30, 30)`，按同场景包含块 `(10, 20, 200, 100)` 与 `left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px`，正确边框盒起点应为 `(25, 30)`、尺寸 `160 x 70`。实现、单元测试与 `absolute_stretch_solves_origin_25_30_and_size_160_70` 均按正确公式验证；因规格已获批准，本轮按要求不修改规格原文，仅在三份证据文档中明确登记。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-30-layout-absolute-positioning-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-30-layout-absolute-positioning-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`。
- 归档后的任务清单 `openspec/changes/archive/2026-12-30-layout-absolute-positioning-foundation/tasks.md` 共 `29/29` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-30-layout-absolute-positioning-foundation.md` 执行状态更新为“已完成实现、验证与归档。”且全部 `73` 个步骤已勾选。
- 归档后已重新记录一致性审计与归档证据，并将当前交付再次提交 `delivery_approved` 审批；最终阶段、下一门禁与审批状态以 `.codex/delivery-state.json` 的正式记录为准。第 1–19 节是历史迭代记录，本轮结论以第 20 节、两份审查报告与状态文件为准。

### 20.5 环境提示与能力边界

- 第三方依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，不影响格式、Clippy、编译或测试退出码，按用户指令忽略。
- 本轮 `ui = false`、`design_change = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据来自真实 CPU/GPU 离屏渲染与测试断言，无 Chrome CDP 截图需求。
- 本轮仅完成静态 `position: static|relative|absolute` 中的绝对定位基础子集，不代表完整 CSS 定位或完整 GUI 布局系统；固定/粘性定位、完整 CSS 包含块（`transform`/`filter`/`contain` 与滚动容器等）、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、`transform`/`translate`、滚动、逻辑属性/RTL、grid、文本/图片固有尺寸、增量布局、稳定跨修订节点身份、输入路由/焦点系统与无障碍几何桥接仍明确未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮归档与主规格同步已完成，尚未提交、尚未推送；`layout-tree-foundation` 主规格的两条长需求警告与已批准绝对定位规格中的上述数值笔误保留为非阻塞风险，未改动批准文本。上述事实以本报告与审查执行时的 Git 工作区和交付状态为准。

## 19. 2026-12-29：相对定位与 inset 偏移基础迭代

### 19.1 完整质量门禁命令与结果

以下命令均在 `layout-relative-positioning-foundation` 实现完成后、归档前真实执行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
cargo metadata --no-deps --format-version 1
openspec validate layout-relative-positioning-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：退出码 `0`，无 workspace 源码 lint 警告；仅有既有第三方依赖 `block v0.1.6`（经 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入）的 future-incompatibility 提示，按用户指令忽略且不修改依赖链。
- `cargo test --workspace --all-features`：退出码 `0`，共 `58` 个 test-result 分组，`270 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组，`9 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU 与 GPU 双后端运行完成，仅有上述第三方依赖提示。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，布局视口示例运行完成，仅有上述第三方依赖提示。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package、`11` 个 workspace member，未新增 crate 或第三方依赖，`Cargo.toml` / `Cargo.lock` 无变化。
- `openspec validate layout-relative-positioning-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-relative-positioning-foundation' is valid`（归档前执行）。
- 归档后校验：`openspec validate --archived --strict --no-interactive` 退出码 `0`，输出 `Totals: 10 passed, 0 failed (10 items)`；`openspec validate layout-relative-positioning --type spec --strict --no-interactive` 与 `openspec validate layout-tree-foundation --type spec --strict --no-interactive` 均退出码 `0`，分别输出 `Specification 'layout-relative-positioning' is valid` 与 `Specification 'layout-tree-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

### 19.2 CPU/GPU 渲染与兼容基线

- 既有七组 CPU/GPU 渲染产物（`artifacts/renders/` 下 `vertical-slice`、`layout-desktop/mobile`、`layout-wrap-desktop/mobile`、`box-model-desktop/mobile`）的尺寸、字节数与 SHA-256 与上一迭代基线逐项一致：
  - `vertical-slice-cpu/gpu.png`：`320 x 200`、`4902` bytes、SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`
  - `layout-desktop-cpu/gpu.png`：`320 x 200`、`7873` bytes、SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`
  - `layout-mobile-cpu/gpu.png`：`720 x 1280`、`78621` bytes、SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`
  - `layout-wrap-desktop-cpu/gpu.png`：`320 x 200`、`6795` bytes、SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`
  - `layout-wrap-mobile-cpu/gpu.png`：`720 x 1280`、`37456` bytes、SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`
  - `box-model-desktop-cpu/gpu.png`：`320 x 200`、`6112` bytes、SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`
  - `box-model-mobile-cpu/gpu.png`：`720 x 1280`、`47699` bytes、SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`
- 新增 `relative_positioning_renders_consistently_on_cpu_and_gpu`（`apps/rgui-vertical-slice/tests/vertical_slice.rs`）在内存帧上断言相对定位偏移后的 CPU/GPU 渲染结果一致，并断言 CPU/GPU 最大通道差在既有容差内；该场景不额外写入静态 PNG，既有七组基线与双后端运行结果均未变化。

### 19.3 新增与更新测试覆盖

- `rgui-lang/tests/layout_relative_positioning.rs`：新增 `16` 项，覆盖四方向正负偏移、同轴优先级与 `Auto` 回退、缺省/`Static` 忽略 inset、父节点正常流 `content_box` 百分比、根视口百分比与零尺寸包含块、非有限 inset 归一化且不误回退、正常流关系与 flex 顺序不变、行列换行不重排、祖先偏移累计但 `relative_offset` 仅本地、静态中间节点继承与根偏移平移全树、百分比先解析后平移、极大有限偏移保持有限且确定一致、固定视口裁剪与移出后移回、隐藏祖先按最终 `border_box` 裁剪后代、嵌套隐藏祖先空交集、`display_list` 与 `hit_test` 共享最终几何与 `z-index` 顺序。
- `rgui-lang/tests/layout_overflow_clipping.rs`：共 `11` 项，其中新增 `4` 项覆盖相对偏移使用固定视口裁剪并在移回后恢复可见、根偏移保持目标视口裁剪、隐藏祖先最终边框盒裁剪相对后代、嵌套隐藏祖先相对偏移后交集为空。
- `rgui-lang/tests/hit_testing.rs`：共 `12` 项，其中新增 `2` 项覆盖相对偏移命中测试使用最终矩形并拒绝非有限查询点、相对偏移与 `z-index` 组合的命中顺序。
- `rgui-lang/tests/layout_stacking_contexts.rs`：共 `16` 项，其中新增 `1` 项覆盖相对定位不创建层叠上下文且不改变 `z_index`/`stacking_context`/`stacking_order`。
- `rgui-lang/tests/style_model.rs`：共 `10` 项，其中新增 `3` 项覆盖 `Position`/`Inset` 公共 API、根重导出与默认值，以及 `apply_over` 五字段独立级联、显式 `Auto` 覆盖 inset 与 `None` 保留各边。
- `rgui-lang/tests/style_macro.rs`：共 `15` 项，新增 `style_macro_parses_position_and_signed_insets_into_typed_literals`，并更新 `rgui-lang/tests/ui/pass/style_valid.rs` 覆盖 `static`/`relative`、`auto`、正负 px/百分比/裸数字、前导零与 `.5` 形式、`+0`/`-0`、按值归一化及重复声明。
- 编译失败夹具：新增 `6` 组 `rgui-lang/tests/ui/fail/style_invalid_position_*.rs` 与对应 `.stderr`（`absolute`、`case`、`empty`、`extra_token`、`fixed`、`sticky`），以及 `16` 组 `rgui-lang/tests/ui/fail/style_invalid_inset_*.rs` 与对应 `.stderr`（`auto_case`、`calc`、`em`、`empty`、`exponent`、`extra_token`、`hex`、`infinite`、`multiple_decimals`、`nan`、`overflow`、`rem`、`space_after_sign`、`space_before_unit`、`underscore`、`vw`），诊断均包含对应属性语境。
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`：共 `5` 项，新增 `relative_positioning_renders_consistently_on_cpu_and_gpu`。

### 19.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-relative-positioning-foundation` 已通过严格校验并归档至 `openspec/changes/archive/2026-12-29-layout-relative-positioning-foundation/`，主规格已同步至 `openspec/specs/layout-relative-positioning/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`；归档后 `openspec validate --archived --strict --no-interactive` 退出码 `0`（`Totals: 10 passed, 0 failed (10 items)`），两份主规格校验均退出码 `0`。归档同步提示的 delta Purpose ignored 不影响需求同步与校验。当前尚未提交、尚未推送。
- 已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md` 保持批准内容未修改，主规格已按 OpenSpec 归档流程同步；实现与测试覆盖按批准规格推进。
- 归档后的任务清单 `openspec/changes/archive/2026-12-29-layout-relative-positioning-foundation/tasks.md` 全部 `31/31` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-29-layout-relative-positioning-foundation.md` 执行状态更新为“已完成实现、验证与归档。”，计划正文的规格路径保持批准时文本以维持 `plan_approved` 摘要有效，归档位置以本节与一致性报告为准。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-29-layout-relative-positioning-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- 第 1–18 节是历史迭代记录，其中关于此前迭代的归档、审批、测试数量与能力边界属于对应历史时点；本轮结论以第 19 节、审查报告与 `.codex/delivery-state.json` 为准。

### 19.5 环境提示与能力边界

- 第三方依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码，按用户指令忽略。
- 本轮 `design_change = false`、`ui = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据来自真实 CPU/GPU 离屏渲染与测试断言，无 Chrome CDP 截图需求。
- 本轮仅完成 `position: static|relative` 与四边有符号 `px`/百分比/裸数字/`auto` inset 的相对定位基础子集，不代表完整 CSS 定位或完整 GUI 布局系统；`absolute`/`fixed`/`sticky` 定位、完整包含块规则、inset 自动对中/拉伸求解、`transform`/`translate`、滚动偏移与滚动条、分轴溢出、完整 CSS 绘制阶段层叠、`opacity`/`transform`/`filter`/`isolation` 触发的层叠上下文、grid、`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、`auto` 约束、宽高比、完整 flex 剩余能力、RTL/逻辑属性、DPI 与像素网格对齐、文本测量与图片固有尺寸、增量布局与稳定节点身份、输入路由、焦点与 IME、无障碍几何桥接均仍未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 当前变更已归档、主规格已同步，尚未提交、尚未推送；归档后已重新记录一致性审计与归档证据，归档改动使上一轮 `delivery_approved` 摘要失效，需按门禁流程重新取得用户显式确认后推进 `archived` 门禁。最终交付门禁与归档状态以 `.codex/delivery-state.json` 为准。上述事实以本报告执行时的 Git 工作区与交付状态为准。

## 18. 2026-12-29：静态 z-index 与层叠上下文基础迭代

### 18.1 完整质量门禁命令与结果

以下命令均在 `layout-stacking-contexts-foundation` 实现完成后真实执行：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
cargo metadata --no-deps --format-version 1
openspec validate layout-stacking-contexts-foundation --strict --no-interactive
git diff --check
```

- `cargo fmt --all -- --check`：退出码 `0`，无格式差异。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`：首次执行退出码 `101`，在 `rgui-lang/src/layout.rs` 报告两处源码 lint：`preorder_rank` 初始化循环触发 `clippy::needless_range_loop`（已改为 `preorder_rank.iter_mut().enumerate()`），`LayoutBuilder::append_node` 因新增层叠参数达到 8 个参数触发 `clippy::too_many_arguments`（已合并为私有 `AppendNodeContext` 结构体）。修复后复跑退出码 `0`，无 workspace 源码 lint 警告；仅保留既有第三方依赖 `block v0.1.6`（经 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 引入）的 future-incompatibility 提示，按用户指令忽略且不修改依赖链。
- `cargo test --workspace --all-features`：退出码 `0`，共 `57` 个 test-result 分组，`242 passed / 0 failed / 0 ignored`。
- `cargo test -p rgui-workspace-checks`：退出码 `0`，共 `5` 个 test-result 分组，`9 passed / 0 failed / 0 ignored`。
- `cargo run -p rgui-vertical-slice -- --backend both`：退出码 `0`，CPU 与 GPU 双后端运行完成，仅有上述第三方依赖提示。
- `cargo run -p rgui-vertical-slice --example layout_viewports`：退出码 `0`，布局视口示例运行完成，仅有上述第三方依赖提示。
- `cargo metadata --no-deps --format-version 1`：退出码 `0`，workspace 共 `11` 个 package、`11` 个 workspace member，未新增 crate 或第三方依赖，`Cargo.toml` / `Cargo.lock` 无变化。
- `openspec validate layout-stacking-contexts-foundation --strict --no-interactive`：退出码 `0`，输出 `Change 'layout-stacking-contexts-foundation' is valid`。
- `git diff --check`：退出码 `0`，无空白错误或冲突标记。

### 18.2 CPU/GPU 渲染与兼容基线

- 既有七组 CPU/GPU 渲染产物（`artifacts/renders/` 下 `vertical-slice`、`layout-desktop/mobile`、`layout-wrap-desktop/mobile`、`box-model-desktop/mobile`）的尺寸、字节数与 SHA-256 与上一迭代基线逐项一致：
  - `vertical-slice-cpu/gpu.png`：`320 x 200`、`4902` bytes、SHA-256 `d0cbc1627b0ba31d107686b6780bbaf0bf5a4a5c55bfeb52f18ead6d9760643f`
  - `layout-desktop-cpu/gpu.png`：`320 x 200`、`7873` bytes、SHA-256 `752a4a9d1245870c69e35fe9f5626cba2818d01606adcf3ca16e023ffb1d3b87`
  - `layout-mobile-cpu/gpu.png`：`720 x 1280`、`78621` bytes、SHA-256 `f04da2327a4fdad5efff1ec081087e79e925c2fddcd54c9991bf6edba40df39c`
  - `layout-wrap-desktop-cpu/gpu.png`：`320 x 200`、`6795` bytes、SHA-256 `1e84f2f5519b829ae2b6f5173ab6409d4e501d63e2235f381ebdfd9554e8b733`
  - `layout-wrap-mobile-cpu/gpu.png`：`720 x 1280`、`37456` bytes、SHA-256 `9d3733aa00d745561a7dafe1c7e42a5fbbf0550fe2435f8d7277c2832d467bc3`
  - `box-model-desktop-cpu/gpu.png`：`320 x 200`、`6112` bytes、SHA-256 `3bd3f9bcb2fa4c497726341eb004812b073ce227e8c38206c18ff135da8a842d`
  - `box-model-mobile-cpu/gpu.png`：`720 x 1280`、`47699` bytes、SHA-256 `b77ed0031f400d9b96d825e70dc1dea57fb1fd45318f9a32d2ea7afa2538553c`
- 新增 `overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu`（`apps/rgui-vertical-slice/tests/vertical_slice.rs`）在内存帧上断言重叠的负/正常/正 `z-index` 与嵌套层叠上下文的像素结果，并断言 CPU/GPU 最大通道差在既有容差内；该场景不额外写入静态 PNG，既有七组基线与双后端运行结果均未变化。

### 18.3 新增与更新测试覆盖

- `rgui-lang/tests/layout_stacking_contexts.rs`：新增 `15` 项，覆盖根始终为层叠上下文且根 `z-index` 不影响子节点顺序、非根仅显式整数建上下文而 `Auto`/缺省不建、`i32::MIN`/`i32::MAX` 与不可见节点元数据、负/正常/正三组稳定排序、同值与正常流先序决胜、显式上下文自身先于负后代且保持原子性、`Integer(0)` 正常流原子层、`Auto` 祖先不阻断后代、负后代不逃逸最近显式上下文、缺省 `Auto` 与原先序逐项一致、flex `order` 不改变同值先序、`z-index` 不改变几何/裁剪/可见性/关系/ID/flex 结果、嵌套上下文 `stacking_order` 唯一连续，以及高 `z-index` 被裁剪后不遮挡低层绘制与命中。
- `rgui-lang/tests/hit_testing.rs`：共 `10` 项，其中新增 `4` 项覆盖显示列表升序与命中降序一致、同值与正常流 `Auto`/`Integer(0)` 先序、透明高 `z-index` 节点在不生成绘制命令时仍可命中、高 `z-index` 受隐藏祖先与视口裁剪。
- `rgui-lang/tests/style_model.rs`：共 `7` 项，其中新增 `2` 项覆盖 `ZIndex` 公共 API、根重导出与默认值，以及 `apply_over` 中显式 `Auto`/`Integer`/`None` 的级联矩阵与 `i32` 极值。
- `rgui-lang/tests/style_macro.rs`：共 `14` 项，其中新增 `style_macro_parses_z_index_keywords_and_integers`，并更新 `rgui-lang/tests/ui/pass/style_valid.rs` 覆盖 `auto`、正负整数、`+0`/`-0`、前导零与 `i32` 极值及重复声明。
- 编译失败夹具：新增 `16` 组 `rgui-lang/tests/ui/fail/style_invalid_z_index_*.rs` 与对应 `.stderr`，覆盖 `decimal`、`empty`、`exponent`、`hex`、`inherit`、`initial`、`negative_overflow`、`none`、`percent`、`positive_overflow`、`space`、`underscore`、`underscore_property`、`unit`、`unset`、`uppercase`，诊断均包含 `z-index` 语境。
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`：共 `4` 项，新增 `overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu`。

### 18.4 OpenSpec、任务与一致性说明

- OpenSpec 变更 `layout-stacking-contexts-foundation` 已通过严格校验并归档至 `openspec/changes/archive/2026-12-29-layout-stacking-contexts-foundation/`，主规格已同步至 `openspec/specs/layout-stacking-contexts/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`；归档同步新增 `10` 条需求、修改 `1` 条需求、移除/重命名 `0` 条。归档后 `openspec validate --archived --strict --no-interactive` 退出码 `0`，输出 `Totals: 9 passed, 0 failed (9 items)`；`openspec validate layout-stacking-contexts --type spec --strict --no-interactive` 与 `openspec validate layout-tree-foundation --type spec --strict --no-interactive` 均退出码 `0` 并报告规格有效。全量 `openspec validate --specs --strict --no-interactive` 退出码 `1`，仅因既有历史规格 `layout-flex-wrap` 的 `requirements[8]`、`requirements[11]` 长需求警告，本轮未修改该历史规格。
- 已批准规格文本（归档后位于 `openspec/changes/archive/2026-12-29-layout-stacking-contexts-foundation/specs/`）保持已批准内容；主规格已按 OpenSpec 归档流程同步。
- 归档后的 `openspec/changes/archive/2026-12-29-layout-stacking-contexts-foundation/tasks.md` 全部 `26/26` 项已勾选、`0` 项未完成；Superpowers 计划 `docs/superpowers/plans/2026-12-29-layout-stacking-contexts-foundation.md` 无未勾选步骤，执行状态为“已完成实现、验证与归档。”。
- ECC 审查报告 `docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-review.md` 与一致性复核报告 `docs/superpowers/reviews/2026-12-29-layout-stacking-contexts-foundation-consistency.md` 记录 `open_findings = 0`、`findings_resolved = true`、`security_checked = true`、`a11y_checked = false`（本轮 `ui = false`、`design_change = false`）。
- 第 1–17 节是历史迭代记录，其中关于此前迭代的归档、审批、测试数量与能力边界属于对应历史时点；本轮结论以第 18 节、审查报告与 `.codex/delivery-state.json` 为准。

### 18.5 环境提示与能力边界

- 第三方依赖 `block v0.1.6` 的 future-incompatibility 提示仍存在，属于既有第三方依赖链提示，不影响编译、Clippy 或测试退出码，按用户指令忽略。
- 本轮 `design_change = false`、`ui = false`，不改变结构性视觉设计，不新增网页或原生窗口；渲染证据来自真实 CPU/GPU 离屏渲染与测试断言，无 Chrome CDP 截图需求。
- 本轮仅完成静态 `z-index: auto|<integer>` 与层叠上下文基础子集，不代表完整 CSS 层叠或完整 GUI 布局系统；绝对/固定/粘性定位、滚动偏移与滚动条、分轴溢出、完整 CSS 绘制阶段层叠（定位元素、浮动、块级背景/边框、行内内容与替换元素阶段）、`opacity`/`transform`/`filter`/`isolation` 触发的层叠上下文、grid、`em`/`rem`/`calc()`、百分比 `padding`/`margin`/`flex-basis`/`border-width`/`border-radius`、`auto` 约束、宽高比、完整 flex 剩余能力、RTL/逻辑属性、DPI 与像素网格对齐、文本测量与图片固有尺寸、增量布局与稳定节点身份、输入路由、焦点与 IME、无障碍几何桥接均仍未实现，详见 `docs/layout-geometry.md` 第 9 节与 `docs/framework-blueprint.md` 第 6.4 节。
- 本轮归档与主规格同步已完成，尚未提交、尚未推送；归档证据与最终交付门禁状态以 `.codex/delivery-state.json` 为准。上述事实以本报告执行时的 Git 工作区与交付状态为准。
