# Tasks

## 1. Git 安全清理与工作区重建

- [x] 1.1 记录清理前 `origin` 地址、`main` 跟踪配置和当前引用，并通过 `git remote get-url origin`、`git config --get branch.main.remote`、`git config --get branch.main.merge` 核对基线
- [x] 1.2 删除除 `.git/`、`.codex/` 与 `openspec/` 外的全部旧项目文件与未跟踪产物，并通过目录清单确认旧 crate、docs、tools、tasks.md 和旧构建产物全部消失且 `.git/`、`.codex/`、`openspec/` 仍存在
- [x] 1.3 创建新的根 `Cargo.toml`、`.gitignore`、`README.md` 与 workspace 基础配置，通过 `cargo metadata --no-deps --format-version 1` 和远程配置复核确认 workspace 可识别且 `origin` 未被改动

## 2. 基础绘制层（`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`）

- [x] 2.1 创建 `rgui-graphics-core` 独立 crate，定义共享绘制模型（颜色、几何、裁剪、显示列表、离屏目标）、后端契约与错误类型，通过编译检查和模型单元测试
- [x] 2.2 创建 `rgui-graphics-cpu` 独立 crate 并只依赖 `rgui-graphics-core`，实现 CPU 软件离屏后端，覆盖清屏、矩形、圆角矩形、边框、透明混合与裁剪，通过像素级确定性单元测试
- [x] 2.3 创建 `rgui-graphics-gpu` 独立 crate，基于 `wgpu` 实现与 core 相同契约的 GPU 离屏后端，通过 `cargo check -p rgui-graphics-gpu --all-features`，并在可用适配器上执行真实光栅化测试、无适配器时验证明确的 `GpuUnavailable` 行为和禁止 CPU 回退
- [x] 2.4 增加 CPU/GPU 使用同一显示列表的输出一致性测试并验证两个 crates 不依赖上层；通过 `cargo metadata` 确认 `rgui-lang` 与所有组件只依赖 `rgui-graphics-core`、不依赖具体后端，运行 `cargo test -p rgui-graphics-core -p rgui-graphics-cpu -p rgui-graphics-gpu --all-features`

## 3. 编译期语言层 `rgui-lang` 与 `rgui-macros`

- [x] 3.1 创建 `rgui-lang` 与 `rgui-macros` 两个包并建立单向依赖：`rgui-lang` 依赖 `rgui-graphics-core` 而不是具体 CPU/GPU 后端，`rgui-macros` 作为 proc-macro 仅负责编译期转换；通过 `cargo tree -p rgui-lang` 验证依赖方向
- [x] 3.2 实现 `view!` 的 HTML 风格静态子集解析与 Rust 代码生成，覆盖标签、属性、嵌套子节点、事件属性和 `{...}` 表达式插槽，通过通过/失败编译测试
- [x] 3.3 实现 `style!` 的 CSS 风格静态子集解析与强类型样式表生成，覆盖受支持选择器、盒模型、颜色、边框、圆角和布局属性，通过通过/失败编译测试
- [x] 3.4 实现 `script!` 的 JS 风格静态行为子集解析与强类型闭包生成，覆盖状态读写、算术/比较/逻辑、`if/else` 和已声明处理函数调用，通过类型检查与编译失败测试
- [x] 3.5 编写语言语法参考和限制说明，增加依赖树与源码审计，确保运行期不存在 JavaScript/CSS/HTML 解释器、脚本引擎、动态执行器、JIT、运行期语法解析器、tracing GC 或外部 VM 堆，且 `syn`/`quote`/`proc-macro2` 等编译期工具只位于 `rgui-macros` 构建依赖；通过 `cargo test -p rgui-lang -p rgui-macros --all-features`

## 4. 独立组件层

- [x] 4.1 创建独立 package `components/rgui-component-panel`，仅依赖 `rgui-lang` 与 `rgui-graphics-core`，使用 `view!`、`style!` 声明面板视图与行/列布局，并通过该包自身单元测试与 `cargo check -p rgui-component-panel`
- [x] 4.2 创建独立 package `components/rgui-component-button`，仅依赖 `rgui-lang` 与 `rgui-graphics-core`，使用 `view!`、`style!`、`script!` 声明按钮属性、样式和点击计数行为，并通过该包自身单元测试与 `cargo check -p rgui-component-button`
- [x] 4.3 创建独立复合 package `components/rgui-component-counter-card`，通过无环向下 DAG 依赖并静态组合 `rgui-component-panel` 与 `rgui-component-button`，通过该复合组件自身单元测试与 `cargo check -p rgui-component-counter-card`
- [x] 4.4 增加组件拓扑测试：通过 `cargo metadata` 验证每个组件都是具有独立 `Cargo.toml` 与 crate 根的 workspace package、基础/叶子组件只依赖 `rgui-lang` 与 `rgui-graphics-core`、复合组件只依赖更低层组件、依赖图无环、组件不依赖上层应用或具体 CPU/GPU 后端；并记录单独编译每个组件的命令结果
- [x] 4.5 编写组件开发指南，说明新增组件必须建立独立 package、使用宏语言编写、遵守基础/叶子组件最小依赖与复合组件无环向下 DAG，通过文档链接与命令核对

## 5. 垂直切片应用与端到端验证

- [x] 5.1 创建 `apps/rgui-vertical-slice`，通过 `view!`、`style!`、`script!` 组合复合组件 `rgui-component-counter-card`，验证点击行为更新状态并生成新的显示列表，通过集成测试
- [x] 5.2 将垂直切片的同一显示列表同时交给 `rgui-graphics-cpu` 与 `rgui-graphics-gpu` 离屏后端渲染，比较尺寸、透明通道与像素容差并输出可检查的渲染结果，通过 `cargo test -p rgui-vertical-slice --all-features`
- [x] 5.3 校验完整运行期依赖图不含 JavaScript/CSS/HTML 解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM 堆，并通过 CLI 运行垂直切片确认退出码为 0 且生成可查看产物

## 6. 文档、审查与全量质量门禁

- [x] 6.1 重写 `README.md` 与 `docs/`，记录三层架构、三个绘制 crate 的依赖边界、基础/叶子组件与复合组件 DAG 规则、语言子集、组件新增流程、运行命令和首轮非目标，并通过文档命令逐条复核
- [x] 6.2 执行 ECC Rust/安全专项审查并修复发现项，形成中文审查报告，确认无遗留问题、无 `unsafe`、无动态引擎/JIT、无 tracing GC 或外部 VM 堆，并复核编译期解析依赖未进入运行期
- [x] 6.3 运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features` 并全部通过
- [x] 6.4 运行 Git 完整性检查：`git remote get-url origin`、`git config --get branch.main.remote`、`git config --get branch.main.merge`、`git diff --check`、`git fsck --full`、`git var GIT_AUTHOR_IDENT` 和 `git status --short`，确认远程连接保持、历史完整且当前改动可提交
- [x] 6.5 更新 `tasks.md` 全部完成状态并生成一致性审计报告，确认无未勾选任务、无过期声明、审查证据与验证证据一致后提交最终交付审批
