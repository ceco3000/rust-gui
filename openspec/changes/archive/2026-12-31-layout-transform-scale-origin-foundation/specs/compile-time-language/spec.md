## REMOVED Requirements

### Requirement: 上层语法必须通过宏在编译期转换
**Reason**: 版本 `1.15` 继续扩展编译期 `style!` 语法（`scale` 与 `transform-origin`），需把新增字段和语法纳入“全部宏展开、无运行期解析”的统一基线。
**Migration**: 改用下方“上层语法必须通过宏在编译期转换（版本 1.15）”。

### Requirement: `view!` 支持 HTML 风格静态子集
**Reason**: 本轮不改变 `view!` 语法，但规范随 `compile-time-language` 能力统一升级至版本 `1.15`，并保持与新增样式字段兼容。
**Migration**: 改用下方“`view!` 支持 HTML 风格静态子集（版本 1.15）”。

### Requirement: `script!` 支持 JS 风格静态行为子集
**Reason**: 本轮不改变 `script!` 语法，但规范随 `compile-time-language` 能力统一升级至版本 `1.15`，并保持零运行期动态执行基线。
**Migration**: 改用下方“`script!` 支持 JS 风格静态行为子集（版本 1.15）”。

### Requirement: 编译期诊断可测试
**Reason**: `style!` 新增 `scale(...)`、`transform-origin` 与 1.15 变换诊断，需要纳入合法通过/非法失败的编译测试矩阵。
**Migration**: 改用下方“编译期诊断可测试（版本 1.15）”。

### Requirement: `style!` 支持 CSS 风格静态子集及 1.14 有效 transform 映射
**Reason**: 1.15 新增受限 `scale(s)`/`scale(sx, sy)` 与 `transform-origin: <x> <y>`，并继续拒绝 `rotate`、`skew` 与未支持表达式，需更新语法、存在性与诊断契约。
**Migration**: 改用下方“`style!` 支持 CSS 风格静态子集、Translate/Scale 与 transform-origin 映射（版本 1.15）”。

## ADDED Requirements

### Requirement: 上层语法必须通过宏在编译期转换（版本 1.15）
系统 SHALL 使用 Rust 过程宏在编译期把 `view!`、`style!` 与 `script!` 转换为强类型 Rust 代码，包括新增 `Transform::Scale`、`Style.transform_origin` 与 `Point` 字面量；生成程序不得在运行期解析 HTML/CSS/JS 源码，也不得调用解释器、脚本引擎、动态执行器或 JIT。生成的 UI、样式数据与行为状态 SHALL 由 Rust 所有权、借用与普通 Rust 分配管理，不依赖 tracing GC 或外部 VM 堆。

#### Scenario: 含缩放与原点的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含 `translate`/`scale`/`transform-origin`）与 `script!` 的组件
- **THEN** 全部语法输入在编译期被解析并展开为普通 Rust 表达式、结构或闭包，最终二进制不包含对应源码解析器、解释器、脚本引擎、动态执行器或 JIT

#### Scenario: 生成状态由 Rust 管理

- **WHEN** 审查 `script!` 生成的状态、闭包与事件处理逻辑，以及扩展后的样式表/布局数据
- **THEN** 这些数据由 Rust 所有权与普通 Rust 分配管理，不依赖 tracing GC、GC 托管对象图或外部 VM 堆

#### Scenario: 审计运行期依赖

- **WHEN** 检查 `rgui-lang`、组件与应用包的依赖树和运行期 API
- **THEN** 不存在 JavaScript/CSS/HTML 解释器、脚本引擎、动态执行器、JIT、运行期语法解析器、tracing GC 或外部 VM 依赖

#### Scenario: 隔离编译期解析依赖

- **WHEN** 检查 `syn`、`quote`、`proc-macro2` 等解析与代码生成工具的依赖位置
- **THEN** 它们只出现在 `rgui-macros` 的编译期依赖中，不得进入运行期依赖图

### Requirement: `view!` 支持 HTML 风格静态子集（版本 1.15）
系统 SHALL 提供 `view!` 宏，支持受文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用；节点携带的 `Style` 可透明包含 1.15 新增 `transform_origin`、`Transform::Scale` 与受支持的 `transform` 声明。

#### Scenario: 编译合法视图

- **WHEN** 在组件中使用合法标签、嵌套结构、属性与样式编写 `view!`
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并能成功编译，节点可携带 `Scale`/`transform_origin` 样式而不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 中出现未支持标签、未知属性、不匹配闭合标签或非法嵌套
- **THEN** 编译失败，诊断包含出错位置与具体原因

### Requirement: `script!` 支持 JS 风格静态行为子集（版本 1.15）
系统 SHALL 提供 `script!` 宏，支持文档列出的状态与属性读取、赋值、算术/比较/逻辑运算、`if/else` 以及已声明处理函数调用，并将其转换为类型安全的 Rust 闭包或语句块，而非解析执行脚本。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数
- **THEN** 宏生成借用检查通过的 Rust 闭包，运行期仅执行编译后的本地代码

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告错误原因

### Requirement: 编译期诊断可测试（版本 1.15）
系统 SHALL 为三类宏提供合法输入编译通过与非法输入编译失败测试，覆盖 `style!` 新增 `scale(...)`、`transform-origin`、Translate/Scale 混合拒绝矩阵及属性语境诊断；诊断由 Rust 编译器直接产生且可定位到源码，不得延迟到运行期解析。

#### Scenario: 运行宏测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的测试
- **THEN** 合法 `translate`/`scale`/`transform-origin` 样例全部编译通过，非法缩放单位、百分比、关键字、表达式与错误原点数量按预期编译失败并匹配 `transform`/`transform-origin` 诊断语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法缩放或原点声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退或部分可执行代码

### Requirement: `style!` 支持 CSS 风格静态子集、Translate/Scale 与 transform-origin 映射（版本 1.15）
`style!` SHALL 在编译期把文档列出的静态选择器、盒模型、颜色、边框、圆角、间距、布局、溢出、定位与受限 `transform` 声明展开为强类型样式表，支持 `translate(...)`、`scale(s)`/`scale(sx, sy)` 与 `transform-origin: <x> <y>`。`transform` 与 `transform_origin` SHALL 独立保留为 `Option`：重复声明取最后一次、`-0.0` 归零，显式 `translate(0, 0)`、`scale(0)` 与负缩放保持 `Some`，仅 `transform_origin` 不得令 `Style.transform` 变为 `Some`。非法单位、百分比、关键字、表达式、非有限值或参数数量 MUST 在编译期失败，不得生成运行期解析路径。

#### Scenario: 编译合法 Translate、Scale 与原点

- **WHEN** 使用 `transform: translate(12px, -4.5px)`、`transform: scale(1.5)`、`transform: scale(+2, -0.25)`、`transform-origin: 12px -4.5` 或 `transform-origin: +10 -20px`，并包含重复声明与 `-0.0`
- **THEN** 宏在编译期展开为对应 `Some(Transform::Translate { .. })`、`Some(Transform::Scale { .. })` 与 `Some(Point { .. })` 字面量，单参数 scale 同时设置两轴，重复声明只保留最后一次且负零归一化为 `0.0`

#### Scenario: 显式零点保持有效 transform

- **WHEN** `style!` 分别声明 `translate(0, 0)`、`translate(0px)`、`scale(0)`、`scale(-0.0, -0.0)` 与不声明 `transform`
- **THEN** 前四种声明均展开为 `Some(Transform::{Translate, Scale} { .. })` 且分量归零，不声明时为 `None`；仅声明 `transform-origin` 时 `Style.transform` 仍为 `None`

#### Scenario: 拒绝非法变换与原点语法

- **WHEN** `style!` 包含 `rotate`、`skew`、多函数变换列表、`none`、`scale(50%)`、`scale(1px)`、`scale(1e2)`、`scale(NaN)`、`scale(infinite)`、`scale(calc(1 + 1))`、超出 `f32`、错误大小写、空参数、额外逗号或 token、畸形括号，或 `transform-origin` 单值/三值/四值、百分比、关键字、表达式、科学计数法、非 `px` 单位
- **THEN** 编译失败，诊断包含 `transform` 或 `transform-origin` 属性语境与具体原因，不生成可执行样式规则或运行期解析回退

#### Scenario: 拒绝非法样式

- **WHEN** `style!` 包含未知属性、非法值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
