# Change: 重建 rgui 分层架构与首个可验证垂直切片

## Why

旧仓库的五 crate 实现已经停止演进，与现在确定的“基础绘制项目 + 宏语言层 + 独立组件项目”方向不一致。需要在保留 Git 历史、远程连接和后续提交能力的前提下彻底清空旧内容，从零建立边界清晰、可验证的新架构。

## What Changes

- **BREAKING** 删除当前仓库中全部旧项目内容，包括旧 crate、旧文档、旧任务、旧 QA 工具、锁文件、构建产物和未跟踪文件；不得删除 `.git/`、流程状态 `.codex/` 与规格目录 `openspec/`，不得移除或改写 `origin` 远程和 `main` 的上游配置。
- 新建 Rust Cargo workspace，并按三层建立依赖方向：
  - 基础绘制层拆分为三个 crate：`rgui-graphics-core` 定义共享绘制模型、显示列表、离屏目标与后端契约；`rgui-graphics-cpu` 实现 CPU 离屏后端；`rgui-graphics-gpu` 基于 `wgpu` 实现 GPU 离屏后端。语言层和组件层只依赖 `rgui-graphics-core`，应用层显式选择具体后端，三个基础 crate 不依赖任何上层项目。
  - 语言层 `rgui-lang` + `rgui-macros`：用 Rust 过程宏在编译期把 HTML 风格标记、CSS 风格样式和受限的 JS 风格行为语法转换成原生 Rust 代码；运行期禁止 JavaScript/CSS/HTML 解释器、脚本引擎、JIT、动态执行器、tracing GC 与外部 VM 堆。
  - 组件层 `components/rgui-component-*`：每个组件是拥有独立 `Cargo.toml` 与 crate 根的 Cargo package，使用语言层编写；基础/叶子组件只依赖 `rgui-lang` 与 `rgui-graphics-core`，复合组件可通过无环向下 DAG 依赖基础组件或更小的复合组件，组件不得依赖上层应用、具体绘制后端或形成循环依赖。
- 提供首个可验证垂直切片：至少两个基础组件和一个由它们组成的复合组件通过宏语言声明视图、样式和点击状态更新，并由 `rgui-graphics-cpu` 与 `rgui-graphics-gpu` 分别离屏渲染同一场景。
- 重写根目录文档与忽略规则，并验证工作区仍连接原远程、Git 历史完整、所有改动可检查且可提交。

## Capabilities

### New Capabilities

- `git-preserving-reset`: 在保留 Git 历史、远程配置、分支上游和提交能力的同时，清除旧项目内容并建立新工作区。
- `rendering-foundation`: 由 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个 crate 组成的绘制基础层、共享绘制契约、CPU/GPU 后端及两者输出一致性要求。
- `compile-time-language`: HTML/CSS/JS 风格的静态语法子集通过 Rust 宏在编译期转换为原生 Rust 代码，运行期禁止动态解析、解释器、脚本引擎、JIT、tracing GC 与外部 VM 堆。
- `component-packages`: 每个组件是独立编译的 Cargo package，基础组件遵守最小内部依赖边界，复合组件可按无环向下 DAG 静态组合，并可组成最小垂直切片。

### Modified Capabilities

无。该仓库此前没有 OpenSpec 主规格；本次为全量重建。

## Impact

- 删除：旧 `rgui-core/`、`rgui-render/`、`rgui-platform/`、`rgui-macros/`、`rgui/`、`docs/`、`tasks.md`、`tools/`、`Cargo.toml`、`Cargo.lock` 及旧构建/审查产物。
- 保留：`.git/` 中的历史、远程与分支配置，以及流程运行所需的 `.codex/` 与 `openspec/` 规划、规格和审批工件；后两者不计入旧项目内容清理范围。
- 新增：`rgui-graphics-core/`、`rgui-graphics-cpu/`、`rgui-graphics-gpu/`、`rgui-lang/`、`rgui-macros/`、`components/` 下独立基础与复合组件包、`apps/` 下垂直切片、`docs/` 与 OpenSpec 规格。
- 首轮交付边界：完成可编译、可测试、可离屏渲染的架构垂直切片；原生窗口、事件循环、IME、完整文本排版、热重载以及完整 HTML5/CSS3/ECMAScript 兼容性不纳入本轮。
