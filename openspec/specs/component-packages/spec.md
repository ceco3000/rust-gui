# component-packages Specification

## Purpose
定义每个组件作为独立 Cargo package 的编译边界、对语言层的使用方式、基础组件与复合组件的无环向下依赖规则，以及最小垂直切片的组合行为。

## Requirements

### Requirement: 每个组件是独立 Cargo package

系统 SHALL 将 `components/` 下的每个组件定义为独立 Cargo package 与 workspace member，每个组件拥有自己的 `Cargo.toml`、crate 根和测试，可单独执行 `cargo check -p <component-package>`。

#### Scenario: 枚举组件包
- **WHEN** 检查 workspace 的 `cargo metadata`
- **THEN** 每个组件都作为单独 package 出现，包名与目录可一一对应，且每个 package 都有独立 manifest 和 crate 根

#### Scenario: 独立编译单个组件
- **WHEN** 对某个组件运行 `cargo check -p <component-package>`
- **THEN** 只要求该组件及其向下依赖成功编译，不依赖上层应用或无关兄弟组件的构建结果

### Requirement: 基础与叶子组件保持最小依赖边界

系统 SHALL 让基础/叶子组件只依赖 `rgui-lang` 与 `rgui-graphics-core` 这两个 GUI 项目包（以及 Rust 标准库），不得依赖其他 UI 组件、具体 CPU/GPU 绘制后端或上层应用；组件通过 `rgui-lang` 重导出的宏和类型声明视图、样式与行为。

#### Scenario: 审计基础组件依赖
- **WHEN** 检查基础组件 package 的直接依赖与依赖闭包
- **THEN** 其 GUI 项目直接依赖仅包含 `rgui-lang` 与 `rgui-graphics-core`，不包含其他组件、`rgui-graphics-cpu`、`rgui-graphics-gpu` 或任何应用 package

#### Scenario: 基础组件使用宏语言
- **WHEN** 查看基础组件 crate 的源码
- **THEN** 其视图、样式和交互逻辑来自宏语言声明，且不包含运行期脚本引擎、解释器或外部 VM

### Requirement: 复合组件通过无环向下 DAG 静态组合

系统 SHALL 允许复合组件依赖一个或多个基础组件或更小的复合组件，通过强类型 Rust API 在编译期组合其视图与行为；任何组件依赖都必须指向更低层组件，依赖图不得含环，且组件不得依赖上层应用或具体绘制后端。

#### Scenario: 组合多个基础组件
- **WHEN** 创建复合组件并依赖两个独立基础组件
- **THEN** 复合组件可以在自身视图中静态组合它们，并随复合组件及基础组件分别通过 Cargo 编译

#### Scenario: 校验组件依赖图无环且向下
- **WHEN** 从 `cargo metadata` 构建组件依赖图
- **THEN** 依赖边全部指向更低层组件，图中不存在循环依赖，也不存在指向 `rgui-graphics-cpu`、`rgui-graphics-gpu` 或 `apps/` 包的边

#### Scenario: 拒绝非法组件依赖
- **WHEN** 组件尝试依赖上层应用、具体绘制后端或形成循环依赖
- **THEN** Cargo 或组件依赖审计测试失败并报告违规 package 与依赖边

### Requirement: 组件编译产物按 package 缓存并可复用

系统 SHALL 使组件之间的变化范围由 Cargo 包边界隔离；修改一个基础组件只重编该组件、其上层复合组件及最终应用，不应要求重编无关组件；共享的宏语言能力与绘制契约应位于向下公共依赖中。

#### Scenario: 检查组件变更影响范围
- **WHEN** 修改一个基础组件并重新编译 workspace
- **THEN** Cargo 只重新编译该组件及其反向依赖，不重编不依赖它的组件 package

### Requirement: 最小垂直切片组合独立组件与复合组件

系统 SHALL 提供一个可编译运行的应用，至少包含基础组件 `rgui-component-panel`、`rgui-component-button`，以及由它们组成的复合组件 `rgui-component-counter-card`；应用通过宏语言完成布局、样式与点击状态更新，并将同一显示列表交给 `rgui-graphics-cpu` 与 `rgui-graphics-gpu` 离屏渲染。

#### Scenario: 模拟点击并重新渲染
- **WHEN** 运行垂直切片集成测试并触发按钮点击处理函数
- **THEN** 复合组件按 `script!` 编译出的本地逻辑更新状态，生成新的显示列表，CPU 与 GPU 后端均返回符合尺寸和像素约束的渲染结果

#### Scenario: 无动态引擎的端到端构建
- **WHEN** 构建并测试垂直切片应用并审计完整运行期依赖图
- **THEN** 不包含 JavaScript/CSS/HTML 解释器、脚本引擎、JIT、tracing GC 或外部 VM 堆，应用退出码为 0 并产生可检查的渲染输出
