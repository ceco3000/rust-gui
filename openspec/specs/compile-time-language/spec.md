# compile-time-language Specification

## Purpose
定义类 HTML、CSS、JS 语法在编译期通过 Rust 宏转换为原生 Rust 代码的行为边界；运行期禁止动态语言引擎、JIT、动态执行器、tracing GC 与外部 VM 堆。

## Requirements

### Requirement: 上层语法必须通过宏在编译期转换

系统 SHALL 使用 Rust 过程宏在编译期把视图标记、样式规则和行为片段转换为强类型 Rust 代码；生成的程序不得在运行期解析这些语法的源码，也不得调用解释器、脚本引擎、动态执行器或 JIT 执行它们。生成的 UI 与行为状态 SHALL 由 Rust 所有权、借用和普通 Rust 分配管理，不得依赖 tracing GC 或外部 VM 堆。

#### Scenario: 编译带宏的组件
- **WHEN** 编译使用 `view!`、`style!` 或 `script!` 的组件
- **THEN** 语法输入在编译期被解析并展开为普通 Rust 表达式、结构或闭包，最终二进制不包含对应源码解析器、解释器、脚本引擎、动态执行器或 JIT

#### Scenario: 生成状态由 Rust 管理
- **WHEN** 审查 `script!` 生成的状态、闭包与事件处理逻辑
- **THEN** 这些数据由 Rust 所有权和普通 Rust 分配管理，不依赖 tracing GC、GC 托管对象图或外部 VM 堆

#### Scenario: 审计运行期依赖
- **WHEN** 检查 `rgui-lang`、组件与应用包的依赖树和运行期 API
- **THEN** 不存在 JavaScript/CSS/HTML 解释器、脚本引擎、动态执行器、JIT、运行期语法解析器、tracing GC 或外部 VM 依赖

#### Scenario: 隔离编译期解析依赖
- **WHEN** 检查 `syn`、`quote`、`proc-macro2` 等解析与代码生成工具的依赖位置
- **THEN** 它们只出现在 `rgui-macros` 的编译期依赖中，不得进入运行期依赖图

### Requirement: `view!` 支持 HTML 风格静态子集

系统 SHALL 提供 `view!` 宏，支持受文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。

#### Scenario: 编译合法视图
- **WHEN** 在组件中使用合法标签、嵌套结构与属性编写 `view!`
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并能成功编译

#### Scenario: 拒绝非法视图
- **WHEN** `view!` 中出现未支持标签、未知属性、不匹配闭合标签或非法嵌套
- **THEN** 编译失败，诊断包含出错位置与具体原因

### Requirement: `script!` 支持 JS 风格静态行为子集

系统 SHALL 提供 `script!` 宏，支持文档列出的状态与属性读取、赋值、算术/比较/逻辑运算、`if/else` 以及已声明处理函数调用，并将其转换为类型安全的 Rust 闭包或语句块，而非解析执行脚本。

#### Scenario: 编译合法行为
- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数
- **THEN** 宏生成借用检查通过的 Rust 闭包，运行期仅执行编译后的本地代码

#### Scenario: 拒绝未声明标识符或类型错误
- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告错误原因

### Requirement: 编译期诊断可测试

系统 SHALL 为三类宏提供合法输入编译通过与非法输入编译失败测试，确保诊断由 Rust 编译器直接产生且可定位到源码。

#### Scenario: 运行宏测试套件
- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的测试
- **THEN** 合法样例全部编译通过，非法样例按预期编译失败并匹配关键诊断信息

### Requirement: `style!` 支持 CSS 风格静态子集及 1.14 有效 transform 映射
系统 SHALL 继续提供 `style!` 宏，支持文档列出的类、ID、标签与后代选择器以及盒模型、颜色、边框、圆角、间距、布局声明和受限静态 `transform: translate(...)` 声明，并将其转换为编译期静态类型样式表。`translate` SHALL 在编译期大小写敏感解析，接受一到两个像素参数、可选符号、ASCII 数字、至多一个小数点、可选小写 `px` 和参数周围 ASCII 空白；单参数等价 `y = 0`，重复声明取最后一次，`-0.0` 归一化为 `0.0`，不得生成运行期解析路径。每个合法 `transform` 声明 SHALL 展开为 `Style.transform = Some(Transform::Translate { .. })`；显式 `translate(0, 0)` 与 `None` 必须在类型层面保持可区分，即使归一化分量均为零也不得折叠为 `None`。该存在性 SHALL 作为版本 `1.14` 层叠上下文与定位包含块判定的唯一 transform 有效性来源。本轮 SHALL NOT 扩展语法、增加变换函数或引入运行期 CSS 解析器。

#### Scenario: 编译合法样式

- **WHEN** 使用受支持选择器和声明编写 `style!`
- **THEN** 宏生成静态 Rust 样式定义并可被视图或组件引用

#### Scenario: 编译合法 translate 子集

- **WHEN** 使用 `transform: translate(12px, -4.5px)`、`transform: translate(12px)`、裸数字、小数、前导符号、`px` 后缀、参数外围空白或重复 `transform` 声明编写 `style!`
- **THEN** 宏在编译期展开为对应 `Transform::Translate` 字面量，单参数设置 `y = 0.0`，重复声明只保留最后一次，且不保留原始字符串解析

#### Scenario: 显式零平移展开为有效 transform

- **WHEN** `style!` 分别声明 `transform: translate(0, 0)`、`transform: translate(0px)` 与 `transform: translate(-0.0, 0)`，以及不声明 `transform`
- **THEN** 前三种声明均展开为 `Some(Transform::Translate { x: 0.0, y: 0.0 })`，不声明时为 `None`，二者在 `Style.transform` 存在性上可区分

#### Scenario: 拒绝非法 transform 语法

- **WHEN** `style!` 包含 `rotate`、`scale`、`skew`、`transform-origin`、多函数变换列表、`none`、百分比、`calc`、表达式、科学计数法、`NaN`、`infinite`、超出 `f32`、错误大小写、非法空白、空参数、额外逗号或 token、畸形括号或函数名与括号间空白
- **THEN** 编译失败，诊断包含 `transform` 属性语境与具体原因，不生成可执行样式规则

#### Scenario: 拒绝非法样式

- **WHEN** `style!` 包含未知属性、非法值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
