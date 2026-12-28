# rgui 组件开发指南

本文说明如何在 rgui 工作区中新增基础/叶子组件和复合组件。组件的编译边界、宏语言用法与依赖方向必须同时满足本文规则；架构总览见 [architecture.md](architecture.md)，宏语言细节见 [language-subset.md](language-subset.md)。

## 1. 组件是独立 Cargo package

`components/` 下的每个组件都是独立 Cargo package 与 workspace member，拥有自己的 `Cargo.toml`、crate 根和测试目录：

```text
components/rgui-component-example/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    └── example.rs
```

每个组件必须使用独立的 `src/lib.rs` 作为库目标，并把组件自身行为测试放在本包的 `tests/` 或 `#[cfg(test)]` 中。组件 package 隔离的是编译单元与缓存边界，不限制包之间的公开 API 引用：复合组件可以正常导入低层组件的公开类型、状态更新函数、视图构造函数和样式表，并在自己的宏语言视图中静态组合它们。

## 2. Manifest 模板

新增组件时，在组件目录创建 `Cargo.toml`，继承 workspace 的统一版本、Rust 版本、发布策略与 lint 配置：

```toml
[package]
name = "rgui-component-example"
description = "rgui 基础叶子组件：说明该组件职责"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[lints]
workspace = true

[dependencies]
rgui-lang.workspace = true
rgui-graphics-core.workspace = true
```

新增复合组件时，在 `[dependencies]` 中按下层依赖拓扑加入所需的低层组件，例如：

```toml
[dependencies]
rgui-component-panel.workspace = true
rgui-component-button.workspace = true
rgui-lang.workspace = true
rgui-graphics-core.workspace = true
```

同时在仓库根 `Cargo.toml` 中完成两处登记：把组件目录加入 `[workspace].members`，并把组件包加入 `[workspace.dependencies]`。新增依赖边时按“被依赖的低层组件在前、上层复合组件在后”的拓扑顺序登记：

```toml
[workspace]
members = [
    # 既有成员……
    "components/rgui-component-example",
]

[workspace.dependencies]
rgui-component-example = { path = "components/rgui-component-example", version = "0.1.0" }
```

## 3. 依赖方向与 DAG 规则

组件层只允许向下依赖，依赖图必须是无环 DAG：

- **基础/叶子组件**：GUI 项目直接依赖必须恰好是 `rgui-lang` 与 `rgui-graphics-core`。允许使用 Rust 标准库，但不得依赖其他 UI 组件、`rgui-graphics-cpu`、`rgui-graphics-gpu` 或任何应用 package。
- **复合组件**：可以依赖一个或多个基础组件，也可以依赖更小的复合组件，并可按需同时依赖 `rgui-lang` 与 `rgui-graphics-core`。每个组件依赖都必须是更低层节点。
- **禁止方向**：任何组件都不得依赖 `apps/` 下的应用，不得依赖具体 CPU/GPU 绘制后端，不得形成自环或跨层循环。
- **当前拓扑**：`rgui-component-panel` 与 `rgui-component-button` 为 level 0 基础组件；`rgui-component-counter-card` 为 level 1 复合组件，依赖 Panel 与 Button。

复合组件通过普通 Rust API 组合多个基础组件，因此 Cargo package 隔离不会妨碍复杂组件的组合与复用。例如 `rgui-component-counter-card` 导入 Panel 与 Button 的 `view`、`styles`、`update` 与事件/状态类型，并用 `StyleSheet::merge` 合并样式、用 `view!` 静态嵌套视图：

```rust
use rgui_graphics_core::{DisplayList, RenderTarget};
use rgui_lang::{build_display_list, style, view, StyleSheet, ViewNode};

#[must_use]
pub fn styles() -> StyleSheet {
    StyleSheet::merge([
        rgui_component_panel::styles(),
        rgui_component_button::styles(),
        style! { ".rgui-example { display: flex; flex-direction: column; gap: 8px; }" },
    ])
}
```

共享能力必须下沉到 `rgui-lang` 或 `rgui-graphics-core`，不得为了复用而让基础组件互相依赖或让组件依赖应用。

## 4. 使用宏语言编写组件

组件的视图、样式与静态行为通过 `rgui-lang` 重导出的 `view!`、`style!`、`script!` 声明，由 `rgui-macros` 在编译期展开为原生 Rust：

- `view!` 构建 `ViewNode<M>` 视图树，并静态绑定事件消息。
- `style!` 生成强类型 `StyleSheet`，只接受受支持的静态选择器与属性。
- `script!` 生成 Rust 语句或闭包，只接受已声明状态、事件与白名单表达式；运行期不存在脚本解析器、解释器或动态执行器。

基础组件和复合组件应公开清晰的状态、事件、更新函数、样式表与视图/显示列表构造函数，便于上层组件和应用静态组合。状态完全由 Rust 普通结构体、所有权与借用管理，不引入 tracing GC 或外部 VM 堆。

## 5. 独立检查命令

在仓库根目录对单个组件执行检查，不需要先构建上层应用或无关兄弟组件：

```bash
cargo check -p rgui-component-example
cargo test -p rgui-component-example
cargo clippy -p rgui-component-example --all-targets --all-features -- -D warnings
cargo fmt -p rgui-component-example -- --check
```

如果本地 Cargo 镜像配置导致解析依赖失败，可在命令后追加项目当前使用的 `--config`；仓库级拓扑与运行期依赖审计使用：

```bash
cargo test -p rgui-workspace-checks --test dependency_policy --all-features
cargo test -p rgui-workspace-checks --test runtime_dependencies --all-features
```

其中 `RGUI_CARGO_METADATA_CONFIG` 可传入相同的 Cargo 配置，使测试内调用的 `cargo metadata` 使用同一镜像。

## 6. 强制审计与参考

以下文件是组件规则的权威依据与自动检查实现：

- [OpenSpec 组件规格](../openspec/specs/component-packages/spec.md)
- [组件依赖与拓扑审计](../tools/rgui-workspace-checks/tests/dependency_policy.rs)
- [运行期依赖禁令审计](../tools/rgui-workspace-checks/tests/runtime_dependencies.rs)
- [三层架构说明](architecture.md)
- [编译期语言子集](language-subset.md)

提交或合并新组件前，必须确保新增 manifest、根 workspace 登记、独立检查与 `rgui-workspace-checks` 审计全部通过。
