# rgui

rgui 是一个按分层架构重新构建的 Rust GUI 工作区：底层是共享绘制契约与 CPU/GPU 离屏渲染后端，中间层是只通过 Rust 过程宏在编译期展开的类 HTML/CSS/JS 静态语法，上层是按独立 Cargo package 组织、沿无环向下 DAG 组合的组件与应用。

## 架构分层

依赖方向严格向下：

```text
apps/rgui-vertical-slice
  -> components/rgui-component-counter-card
       -> components/rgui-component-panel
       -> components/rgui-component-button
  -> rgui-lang -> rgui-graphics-core
  -> rgui-graphics-cpu -> rgui-graphics-core
  -> rgui-graphics-gpu -> rgui-graphics-core

components/* -> rgui-lang, rgui-graphics-core
rgui-lang -> rgui-macros (编译期) + rgui-graphics-core
```

### 三层结构

1. **基础绘制层**：`rgui-graphics-core` 定义共享绘制模型、显示列表与 `RenderBackend` 契约；`rgui-graphics-cpu` 实现确定性软件离屏光栅化；`rgui-graphics-gpu` 基于 `wgpu` 与 WGSL 实现离屏 GPU 渲染。
2. **编译期语言层**：`rgui-macros` 提供 `view!`、`style!`、`script!` 过程宏，在编译期把静态子集解析并展开为原生 Rust 代码；`rgui-lang` 提供运行支撑类型、样式解析、视图树与行列布局。运行期不存在 HTML/CSS/JavaScript 解释器、脚本引擎、JIT、tracing GC 或外部 VM 堆。
3. **组件层**：`components/` 下每个组件都是独立 Cargo package，拥有自己的 `Cargo.toml`、crate 根与测试，使用语言层宏编写；基础/叶子组件只依赖 `rgui-lang` 与 `rgui-graphics-core`，复合组件沿无环向下 DAG 组合低层组件。

### 为什么拆成三个绘制 crate

- `rgui-graphics-core` 只承载共享契约，不绑定具体后端，让语言层与组件层无后端选择地依赖统一绘制模型。
- `rgui-graphics-cpu` 保持纯软件确定性实现，无 GPU 环境也可独立构建与验证。
- `rgui-graphics-gpu` 把 `wgpu`、WGSL 与设备相关依赖隔离在独立编译单元，避免上层与组件被 GPU 依赖树拖累，同时保持与 CPU 后端消费同一 `DisplayList`、输出同尺寸 RGBA8 帧缓冲。
- 具体后端由应用显式依赖和选择，组件与语言层不得依赖具体 CPU/GPU 后端。

## Workspace 成员

根 workspace 共 10 个成员（Rust 2021，`rust-version = "1.85"`，`unsafe_code = "deny"`）：

| 成员 | 职责 |
|---|---|
| `rgui-macros` | 唯一的 proc-macro crate：`view!`、`style!`、`script!` 的编译期解析与代码生成 |
| `rgui-lang` | 宏语言运行支撑、视图树、样式表与布局生成 |
| `rgui-graphics-core` | 共享颜色/几何/显示列表/帧/后端契约/错误类型 |
| `rgui-graphics-cpu` | 确定性 CPU 软件离屏光栅化后端 |
| `rgui-graphics-gpu` | `wgpu` + WGSL GPU 离屏后端 |
| `components/rgui-component-panel` | 基础叶子组件：面板视图与样式 |
| `components/rgui-component-button` | 基础叶子组件：按钮视图、样式与点击行为 |
| `components/rgui-component-counter-card` | 复合组件：静态组合 Panel 与 Button |
| `apps/rgui-vertical-slice` | 垂直切片应用与 CLI，组合复合组件并显式选择绘制后端 |
| `tools/rgui-workspace-checks` | 组件拓扑、运行期依赖禁令与 CPU/GPU 一致性检查 |

## 构建与验证

```bash
# 格式与静态分析
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings

# 全量测试（单元、trybuild、拓扑/依赖审计、CPU/GPU 一致性、垂直切片）
cargo test --workspace --all-features

# 组件独立编译检查
cargo check -p rgui-component-panel
cargo check -p rgui-component-button
cargo check -p rgui-component-counter-card

# GPU 后端独立检查
cargo check -p rgui-graphics-gpu --all-features

# OpenSpec 严格校验
openspec validate --specs --strict --json --no-interactive
```

本机若 Cargo 源配置为镜像，测试读取 `cargo metadata` 时可通过 `RGUI_CARGO_METADATA_CONFIG` 传入相同的 `--config` 值；本项目已在仓库内完成配置后验证，无需修改全局 Cargo 配置。

### 编译产物与磁盘限额

- `target/` 的默认上限为 **5 GB（5,000,000,000 bytes，约 4.66 GiB）**。
- 仓库级 `.cargo/config.toml` 将 `dev`、`test`、`release` profile 的 `debug` 设为 `0` 并关闭 `incremental`，避免调试符号与增量缓存长期累积。需要完整调试符号时可临时通过命令行覆盖，结束后仍需执行 `cargo clean` 回收空间。
- 大批量构建或测试后运行 `scripts/check-target-size.sh`；超过上限时脚本返回非零并提示清理：

  ```bash
  scripts/check-target-size.sh
  cargo clean
  scripts/check-target-size.sh
  ```

- `target/` 已被 `.gitignore` 忽略，不应提交。

### 垂直切片运行

```bash
cargo run -p rgui-vertical-slice -- --backend cpu
cargo run -p rgui-vertical-slice -- --backend gpu
cargo run -p rgui-vertical-slice -- --backend both
```

- 默认后端为 `both`；`--backend cpu` 生成 `artifacts/renders/vertical-slice-cpu.png`，`--backend gpu` 生成 `artifacts/renders/vertical-slice-gpu.png`。
- CPU 与 GPU 消费同一显示列表，输出 `320 x 200` 的 8-bit RGBA 帧缓冲；测试验证两者实心区域像素一致、边缘通道差在声明容差内。当前环境实测最大通道差为 `0`，两份 PNG 的 SHA-256 完全一致。
- GPU 后端在无硬件适配器或仅有软件适配器时返回 `RenderError::GpuUnavailable`，不 panic、不静默回退 CPU；`--backend both` 在 GPU 不可用时输出 `GPU unavailable: <reason>` 并以退出码 `0` 完成 CPU 产物。
- 非法参数退出码为 `2`；显式 `--backend gpu` 且 GPU 不可用时退出码为 `1`。

更详细的契约、语言子集、组件规则与验证记录见 [`docs/architecture.md`](docs/architecture.md)、[`docs/language-subset.md`](docs/language-subset.md)、[`docs/component-guide.md`](docs/component-guide.md) 与 [`docs/verification.md`](docs/verification.md)；从基础垂直切片走向完整 GUI 框架的能力目标、差距与迭代判据见 [`docs/framework-blueprint.md`](docs/framework-blueprint.md)。

## 首轮非目标

- 不实现运行期 HTML/CSS/JavaScript 解释器、脚本引擎、动态执行器、JIT 或外部 VM。
- 不提供完整 JavaScript/CSS 语法兼容，仅支持文档列出的静态子集。
- 不实现窗口系统、真实输入事件循环、文本整形/字体渲染、无障碍树与主题系统。
- 不提供 GPU 不可用时的自动降级；后端选择始终由调用方显式决定。
- 不实现热更新与运行期源码解析；所有视图、样式与行为均在编译期展开。
