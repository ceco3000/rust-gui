# compile-time-language Specification

## REMOVED Requirements

### Requirement: 上层语法必须通过宏在编译期转换（版本 1.15）
**Reason**: 编译期宏转换与运行期禁止动态语言引擎的红线保持，1.16 将 `Affine2D`、`Transform::Rotate`、`transform-origin` 与局部几何映射纳入编译期展开范围。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.16）”。

### Requirement: `view!` 支持 HTML 风格静态子集（版本 1.15）
**Reason**: `view!` 静态子集保持，节点透明携带的样式扩展为 Translate/Scale/Rotate、原点与精确仿射公开类型。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.16 变换样式透明传递（版本 1.16）”。

### Requirement: `script!` 支持 JS 风格静态行为子集（版本 1.15）
**Reason**: `script!` 编译期行为子集保持，1.16 继续禁止运行期脚本解析、JIT、tracing GC 与外部 VM。
**Migration**: 改用下方“`script!` JS 静态行为子集与 Rust 所有权（版本 1.16）”。

### Requirement: 编译期诊断可测试（版本 1.15）
**Reason**: 诊断测试扩展至 rotate 合法/非法矩阵、角度单位/归一化、多函数拒绝以及既有 overflow/position/scale/origin 语境。
**Migration**: 改用下方“编译期诊断可测试与 1.16 拒绝矩阵（版本 1.16）”。

### Requirement: `style!` 支持 CSS 风格静态子集、Translate/Scale 与 transform-origin 映射（版本 1.15）
**Reason**: `style!` 需要新增严格 `rotate(<angle>deg)` 编译期解析与 `Transform::Rotate` 映射，同时保持 Translate/Scale/transform-origin 映射和完整拒绝矩阵。
**Migration**: 改用下方“`style!` CSS 静态子集、单函数 transform 与原点映射（版本 1.16）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.16）
系统 SHALL 使用 Rust 过程宏在编译期把 `view!`、`style!` 与 `script!` 转换为强类型 Rust 代码，包括 `Affine2D`、`ConvexPolygon` 的重导出、`Transform::{Translate, Scale, Rotate}`、`Style.transform_origin`、`Point` 与受限角度字面量。生成程序 MUST NOT 在运行期解析 HTML/CSS/JS 源码，也不得调用解释器、脚本引擎、动态执行器、JIT、运行期 CSS/几何字符串解析器或 tracing GC/外部 VM；生成状态与行为由 Rust 所有权、借用和普通 Rust 分配管理。`syn`、`quote`、`proc-macro2` 等解析与代码生成工具 SHALL 仅位于 `rgui-macros` 的编译期依赖，不得进入运行期依赖图；系统不得新增不必要依赖或越过 workspace `unsafe_code = "deny"`。

#### Scenario: 含 affine/rotate 的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含 translate/scale/rotate/transform-origin 与五类定位）与 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包，最终二进制不包含对应源码解析器、解释器、脚本引擎、动态执行器或 JIT

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖；运行期不存在 HTML/CSS/JS 解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.16 变换样式透明传递（版本 1.16）
系统 SHALL 提供 `view!` 宏，支持文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。节点携带的 `Style` SHALL 透明包含 `Transform::{Translate, Scale, Rotate}`、`Style.transform_origin`、精确覆盖投影及受限 overflow/position/inset 属性，MUST NOT 因视图层解析而改写、归一化或折叠 transform 存在性；`rotate(0deg)`、`translate(0, 0)` 与 `scale(0)` 仍保持 `Some`。

#### Scenario: 编译合法视图并传递 1.16 样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带 translate、scale、rotate、显式零变换与 transform-origin
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 Style 值与 transform 存在性，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分可执行视图

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.16）
系统 SHALL 提供 `script!` 宏，支持文档列出的状态与属性读取、赋值、算术/比较/逻辑运算、`if/else` 以及已声明处理函数调用，并将其转换为类型安全、借用检查通过的 Rust 闭包或语句块，而非解析执行脚本。脚本驱动的布局/交互状态更新 SHALL 在后续同步或布局修订中消费 1.16 精确仿射与凸裁剪结果；脚本本身 MUST NOT 读取或重算运行期变换链、裁剪或层叠顺序。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括驱动旋转/缩放样式与滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退

### Requirement: 编译期诊断可测试与 1.16 拒绝矩阵（版本 1.16）
系统 SHALL 为三类宏提供合法输入编译通过与非法输入编译失败测试，并覆盖旋转、仿射、凸裁剪关联样式与既有样式能力。`style!` 测试 MUST 覆盖合法 `rotate(45deg)`、`rotate(-0.5deg)`、`rotate(+90deg)`、`rotate(180deg)`、`rotate(-180deg)`、`rotate(-0.0deg)` 与重复声明，以及非法裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、非有限值、错误大小写、多函数 transform、额外 token、畸形括号、非法 overflow/position/inset/`transform-origin` 与未知属性；诊断 SHALL 由 Rust 编译器直接产生、可定位到源码并包含对应属性/函数语境。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法 translate/scale/rotate/overflow/position/inset/origin 样例编译通过，非法角度、单位、表达式、多函数、非有限值、错误大小写与畸形参数按预期失败并匹配属性语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法 transform、rotate、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、单函数 transform 与原点映射（版本 1.16）
`style!` SHALL 将静态选择器、样式声明与受限单函数 `transform` 在编译期展开为强类型样式表。`transform` 仅允许单个 `translate`、`scale` 或严格小写 `rotate(<angle>deg)`；`transform` 与 `transform_origin` 独立保留为 `Option`，角度归一化到 `(-180, 180]`，负零归零并保持显式零变换。所有非法语法 MUST 在编译期失败，不得生成运行期解析路径。

#### Scenario: 合法单函数变换与原心编译期展开

- **WHEN** 使用 `translate(12px, -4.5px)`、`scale(1.5)`、`scale(+2, -0.25)`、`rotate(45deg)`、`rotate(+90deg)` 或 `transform-origin: 12px -4.5`，并包含重复声明与 `-0.0`
- **THEN** 宏展开为对应 `Some(Transform::{Translate, Scale, Rotate})` 与 `Some(Point)` 字面量，单参数 scale 设置双轴，重复声明只保留最后一次，负零归零且角度规范，90/180 矩阵常量精确

#### Scenario: 显式零变换与仅原点身份

- **WHEN** `style!` 分别声明 `translate(0, 0)`、`scale(0)`、`scale(-0.0, -0.0)`、`rotate(0deg)`、`rotate(-0.0deg)` 与仅 `transform-origin`
- **THEN** 前五种声明展开为 `Some` 且规范为零，仅原点时 `Style.transform` 保持 `None`；上述存在性后续传递到有效 transform 上下文与包含块判定

#### Scenario: 完整拒绝矩阵

- **WHEN** `style!` 包含 `rotate(45)`、`rotate(0.5rad)`、`rotate(1turn)`、`rotate(100grad)`、`rotate(50%)`、`rotate(calc(1deg + 2deg))`、`rotate(1e2deg)`、`rotate(NaNdeg)`、`rotate(90DEG)`、`skew(...)`、translate/rotate 多函数列表、额外 token 或非法原点
- **THEN** 编译失败，诊断包含 `transform`/`rotate`/`transform-origin` 语境与具体原因，不生成可执行样式、降级值或运行期解析回退

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法五类定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
