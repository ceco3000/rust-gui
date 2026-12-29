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
