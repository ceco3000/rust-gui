# Design

## Context

当前仓库是旧的五 crate 实现，且工作区存在未提交修改和未跟踪 QA 产物。用户已明确要求删除旧内容重新开始，同时强调 `origin` 远程连接和后续提交能力必须保留。目标架构不是再做一个动态解释型前端运行时，而是让上层语法在 Rust 编译期降级为本地代码。

## Goals / Non-Goals

**Goals:**

- 以独立、可缓存的 Cargo 包边界表达“基础绘制 → 语言层 → 组件层”的单向依赖。
- 将绘制基础层拆分为 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个 crate，共享同一套显示列表、后端契约与离屏目标语义。
- 用 Rust 过程宏把类 HTML/CSS/JS 的静态语法子集编译为强类型 Rust 代码，并在编译期给出错误；运行期不引入动态解释器、脚本引擎、JIT、tracing GC 或外部 VM 堆。
- 用基础组件、一个复合组件和一个组合应用验证宏展开、组件无环向下组合、状态更新和 CPU/GPU 渲染链路。
- 安全删除旧内容，不破坏 `.git/`、远程配置和历史，不提前提交或推送。

**Non-Goals:**

- 不实现原生窗口、系统事件循环、输入法、剪贴板和可访问性桥接；首轮通过离屏渲染和事件函数测试验证核心链路。
- 不实现完整 HTML5、CSS3、ECMAScript 标准兼容；只实现并记录可测试的静态语法子集。
- 不引入 JavaScript/CSS/HTML 运行期解释器、脚本引擎、JIT、tracing GC、外部 VM 堆或热重载。
- 不一次性实现完整文本整形、字体回退和复杂布局系统；首轮以矩形、圆角矩形、边框、裁剪、简单盒模型和行/列布局验证架构。
- 不在交付审批前执行 `git commit`、`git push` 或重写历史。

## Decisions

### 1. 仓库级清理与 Git 保护先行

先记录清理前的 `origin` 地址、`main` 上游配置与当前引用，再删除除 `.git/`、流程状态 `.codex/` 与新建规格目录 `openspec/` 外的全部旧项目内容。禁止执行 `rm -rf .git`、`git remote remove origin`、`git reset --hard` 或历史改写命令。清理完成后立即核验远程 URL 和分支上游，再开始创建新工作区。

替代方案是先开分支再清理；但用户只要求保留连接与可提交状态，新增分支不是必需行为，保持现有 `main` 和 `origin/main` 关系更直接。

### 2. 绘制基础层拆分为 core、cpu、gpu 三个 crate

绘制基础层由三个单向依赖的 crate 组成：

- `rgui-graphics-core`：定义 `Color`、`Rect`、`Clip`、`DisplayList`、`RenderTarget`、后端 trait、`RenderError` 等共享契约，不依赖具体绘制后端或上层项目。
- `rgui-graphics-cpu`：只依赖 `rgui-graphics-core`，实现无 GPU 环境也可运行的 CPU 离屏光栅化，保证测试确定性和兜底能力。
- `rgui-graphics-gpu`：依赖 `rgui-graphics-core` 与 `wgpu`，实现 GPU 离屏后端；调用方显式选择 GPU 且设备不可用时必须返回可识别的错误，而不是 panic 或静默改用 CPU。
- 语言层与组件层只依赖 `rgui-graphics-core` 获取绘制模型，不依赖具体 CPU/GPU 后端；应用或渲染选择层负责显式依赖和选择具体后端。三个基础 crate 不得反向依赖宏、语言、组件或应用。

不采用单个绘制 crate 的原因是：组件和语言层只需要绘制契约，不需要编译 CPU 光栅化器或 `wgpu`；拆成三个 crate 后，组件构建不会因启用 GPU 能力而被 `wgpu` 及其 feature 合并拖入编译，修改 GPU 后端也不会触发组件重编。代价是多出两个 manifest 和少量跨 crate 接口管理成本，但在从零重建阶段引入更清晰，也便于后续独立替换或省略某个后端。

### 3. 语言层采用 `rgui-lang` + `rgui-macros` 两包实现

Rust 的过程宏 crate 只能导出宏，不能承载运行时类型，因此概念上的“语言层”由两个包组成：

- `rgui-macros` 负责 `view!`、`style!`、`script!` 的编译期解析与代码生成，依赖 `proc-macro2`、`quote`、`syn` 等编译期工具。
- `rgui-lang` 提供元素、属性、样式、状态和事件所需的强类型运行支撑，并重导出三个宏。
- 宏在编译期输出普通 Rust 表达式、构建器调用和闭包；生成的产物不包含解析器、AST 或动态解释器。
- 运行期硬约束：不允许任何运行期 JavaScript/CSS/HTML 解释器、脚本引擎、JIT 或动态执行器；不允许生成的 UI/行为状态依赖 tracing GC、外部 VM 堆或 GC 托管对象图。`script!` 生成的状态、闭包和数据结构由 Rust 所有权、借用与普通 Rust 分配管理。
- 编译期工具（如 `syn`、`quote`、`proc-macro2`）只存在于 `rgui-macros` 的编译期依赖中，不得出现在 `rgui-lang`、组件或应用的运行期依赖图。
- `view!` 接受 HTML 风格标签、属性和嵌套子节点，`{...}` 保留 Rust 表达式插槽；`style!` 接受类/ID/标签/后代选择器与受支持声明；`script!` 接受状态读写、算术/比较/逻辑、`if/else` 和已声明处理函数的静态子集。
- 非法标签、未知属性、未知样式、未声明标识符、类型不匹配和不支持的语法必须导致编译失败，并给出源码位置与原因。

替代方案是嵌入 QuickJS、Boa、Rhai 等语言引擎；Boa 等引擎会把 tracing GC 引入 JS 状态，QuickJS 会引入 C 运行期堆与循环回收，Rhai 等解释器即使不使用 tracing GC 也仍是运行期动态执行。它们都违反“宏编译为本地 Rust 代码”和“无 tracing GC/外部 VM 堆”的硬约束，因此明确禁止。

### 4. 组件按 Cargo package 隔离并支持无环向下组合

在 `components/` 下为每个组件建立独立 package，例如基础组件 `rgui-component-panel`、`rgui-component-button` 和由二者组成的复合组件 `rgui-component-counter-card`。每个包拥有自己的 `Cargo.toml`、`src/lib.rs` 和测试，使用 workspace 继承字段统一版本、edition、license 与依赖声明。

组件依赖分为两类：

- 基础/叶子组件只依赖 `rgui-lang` 与 `rgui-graphics-core`，不依赖其他 UI 组件、具体绘制后端或应用。
- 复合组件可以依赖一个或多个基础组件或更小的复合组件，并依赖 `rgui-lang` 与 `rgui-graphics-core`；依赖必须是单向无环的向下 DAG。任何组件都不得依赖上层应用或 `rgui-graphics-cpu`/`rgui-graphics-gpu`，也不得形成循环依赖。

组件组合必须在编译期通过强类型 Rust API 完成：复合组件直接引用下层组件导出的类型、构造函数或视图函数，`view!` 通过显式 `use` 或限定路径解析这些符号，不建立运行期组件注册表或动态查找机制。

这样 Cargo 仍能按包缓存编译结果：修改一个组件只重编该组件及其反向依赖组件，不重编无关组件；复合组件依赖基础组件导致的消费者重编是原生静态组合的必然成本，不通过牺牲类型安全的动态链接规避。Cargo 本身拒绝循环包依赖，组件测试仍会用 `cargo metadata` 校验基础组件的允许依赖、禁止后端/应用依赖以及实际依赖闭包符合设计。

### 5. 垂直切片与验证策略

`apps/rgui-vertical-slice` 使用复合组件 `rgui-component-counter-card`，后者依赖并组合基础组件 `rgui-component-panel` 与 `rgui-component-button`；`button` 使用 `script!` 处理点击并更新计数，`panel` 负责行/列布局与背景样式。应用将结果生成同一 `DisplayList`，分别用 `rgui-graphics-cpu` 与 `rgui-graphics-gpu` 离屏渲染。验证方式包括：

- 单元测试：颜色、裁剪、圆角、布局和宏生成结果。
- 编译失败测试：`trybuild` 覆盖非法标记、样式、脚本和类型错误。
- 集成测试：组件 package 隔离与向下 DAG 拓扑、状态更新、CPU/GPU 输出一致性、运行期依赖图不含动态引擎或 tracing GC/外部 VM 堆。
- 静态门禁：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --all-features -- -D warnings`、`cargo test --workspace --all-features`。
- Git 门禁：远程 URL、上游分支、`git diff --check`、`git fsck --full` 与提交身份检查。

若运行环境没有可用的 GPU 适配器，GPU 测试必须明确报告跳过原因并验证无 panic 的 `GpuUnavailable` 返回；有可用适配器时必须执行真实离屏渲染对比。当前 macOS 开发机将同时执行 CPU 与 GPU 实际渲染。

## Risks / Trade-offs

- [误删 `.git/` 或远程配置导致历史丢失] → 清理前记录 URL 与上游，限定删除白名单仅保留 `.git/`、`.codex/` 与 `openspec/`，清理后立即用只读 Git 命令复核。
- [`wgpu` 编译较重，拖慢组件构建] → 将 GPU 后端隔离到独立 `rgui-graphics-gpu` crate，组件和语言层只依赖 `rgui-graphics-core`；组件编译无需引入 `wgpu`。
- [运行期混入动态引擎或 tracing GC] → 将禁止运行期解释器、脚本引擎、JIT、tracing GC 与外部 VM 堆写入规格，并在运行期依赖图和源码审查中验证。
- [组件依赖过多导致修改基础组件时重编范围扩大] → 保持基础组件小而稳定，复合组件只依赖更低层组件，并通过 `cargo metadata` 拓扑测试阻止错误方向依赖。
- [宏语法范围过大导致不可控] → 首轮明确记录 HTML/CSS/JS 静态子集，未支持语法在编译期直接报错，不以运行期回退掩盖。
- [CPU 与 GPU 光栅化存在抗锯齿差异] → 对纯色内部像素要求精确一致，对圆角边缘规定像素容差，并在测试中如实报告差异。
- [无窗口/无文字让首轮看起来不像完整 GUI] → 在规格和交付说明中明确首轮为架构垂直切片；窗口、输入与文本作为后续独立变更，不暗示已具备完整产品能力。
- [未提交改动与旧未跟踪文件混杂] → 按用户要求全部清理，但保留 `.codex/` 供本流程审计；清理前输出当前状态摘要，最终展示 `git status` 供用户核对。

## Migration Plan

1. 记录并校验清理前 Git 状态与远程配置。
2. 删除旧内容，保留 `.git/`、`.codex/` 和 `openspec/`，再次校验 Git。
3. 创建新 workspace 与 `rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu` 三个绘制基础 crate，并先通过格式、lint 与单元测试。
4. 创建语言层与过程宏，补齐通过/失败编译测试，并完成无动态引擎、无 tracing GC 的运行期依赖审计。
5. 创建 `panel`、`button` 两个基础组件和 `counter-card` 复合组件，确认包级隔离、无环向下 DAG 与独立编译。
6. 创建垂直切片应用，完成 CPU/GPU 渲染与事件链集成测试。
7. 重写文档、执行 ECC 审查和全量验证，更新任务与一致性证据，等待用户交付确认。
8. 交付确认后再执行提交；是否推送到 `origin` 由用户另行决定。

回滚策略：保留的 `.git/` 历史足以恢复旧 `main` 内容；在交付确认前不提交、不推送，用户可随时拒绝并检查工作区差异。

## Open Questions

无阻塞问题。首轮交付边界已在 Goals / Non-Goals 中明确；若用户希望首轮同时包含原生窗口、文本渲染或提交推送，应在规格审批时直接提出修改。
