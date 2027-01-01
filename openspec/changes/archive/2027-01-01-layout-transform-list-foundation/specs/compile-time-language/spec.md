# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.17）
**Reason**: 1.18 将固定容量 `TransformList`、`TransformFunction` 与最多 8 个受限二维函数的编译期列表展开纳入同一强类型边界。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.18）”。

### Requirement: `view!` HTML 静态子集与 1.17 变换样式透明传递（版本 1.17）
**Reason**: `view!` 透明传递的 `Style` 需覆盖 `Transform::List`、完整规范化列表元数据及显式单位列表存在性。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.18 transform 列表透明传递（版本 1.18）”。

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.17）
**Reason**: 脚本驱动的布局修订需覆盖 1.18 有序列表样式与最终几何消费，同时继续禁止运行期脚本/样式解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 Rust 所有权（版本 1.18）”。

### Requirement: 编译期诊断可测试与 1.17 skew 拒绝矩阵（版本 1.17）
**Reason**: 多函数列表从整类拒绝迁移为 1 至 8 项严格合法语法，原拒绝夹具需拆分为合法列表与具体分隔/重数/层级/参数拒绝矩阵。
**Migration**: 改用下方“编译期诊断可测试与 1.18 transform 列表拒绝矩阵（版本 1.18）”。

### Requirement: `style!` CSS 静态子集、单函数 transform 与原点映射（版本 1.17）
**Reason**: `transform` 从仅允许单函数扩展为 1 至 8 个 ASCII 空白分隔的受限二维函数，并需区分单函数旧变体与多函数 `Transform::List` 展开。
**Migration**: 改用下方“`style!` CSS 静态子集、受限 transform 列表与原点映射（版本 1.18）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.18）
系统 SHALL 用 Rust 过程宏把 `view!`、`style!`、`script!` 在编译期展开为强类型 Rust 代码，覆盖 `Affine2D`、`ConvexPolygon`、`Point`、`Transform::{Translate, Scale, Rotate, Skew, List}`、`TransformFunction`、`TransformList`、`MAX_TRANSFORM_FUNCTIONS = 8`、`Style.transform_origin` 与受限字面量。生成程序 MUST NOT 运行期解析 HTML/CSS/JS、transform/几何字符串或使用解释器、JIT、tracing GC/外部 VM；状态由 Rust 所有权管理。`syn`/`quote`/`proc-macro2` 仅限 `rgui-macros` 编译期依赖，不越过 `unsafe_code = "deny"`，不新增运行期依赖。

#### Scenario: 含受限列表的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含 1 至 8 项 translate/scale/rotate/skew 列表、`transform-origin` 与五类定位）和 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包，`TransformList` 只由已验证的强类型字面量构造，最终二进制不包含源码/列表字符串解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖，1.18 列表能力未引入第三方依赖；运行期不存在 HTML/CSS/JS 解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.18 transform 列表透明传递（版本 1.18）
系统 SHALL 提供 `view!` 宏，支持文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。节点携带的 `Style` SHALL 透明包含 `Transform::{Translate, Scale, Rotate, Skew, List}`、完整 `TransformList` 函数顺序、`Style.transform_origin`、精确覆盖投影及受限 overflow/position/inset 属性，MUST NOT 因视图层解析而改写、归一化、折叠、去重、重新排序或重新解释 transform 存在性；`translate(0, 0) rotate(0deg)`、`scale(1) skew(0deg, 0deg)` 等显式单位列表与单函数显式零仍保持 `Some`。

#### Scenario: 编译合法视图并传递 1.18 列表样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带单函数、混合列表、显式单位列表与 `transform-origin`
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 `Style` 值、列表函数顺序与 transform 存在性，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入（含非法 transform 列表分隔、参数、括号、单位或超限）
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分可执行视图

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.18）
系统 SHALL 提供 `script!` 宏，在编译期把受限 JS 静态子集展开为借用检查通过的 Rust 闭包，用于更新已声明状态、触发已声明事件处理函数并驱动布局/同步。脚本运行期 SHALL 仅消费 1.18 布局输出的最终几何结果，包括单函数或有序列表后的最终位置、形状、裁剪、可见性与命中；脚本本身 MUST NOT 读取或重算运行期 transform 列表、矩阵顺序、原点、裁剪或层叠顺序，不得构造运行期 CSS/几何列表解析回退。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括驱动单函数、混合 transform 列表与滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退

### Requirement: 编译期诊断可测试与 1.18 transform 列表拒绝矩阵（版本 1.18）
系统 SHALL 为三类宏提供合法编译通过与非法编译失败测试，覆盖单函数、1/2/8 项混合列表、仿射、凸裁剪与既有样式。合法测试 MUST 包含不同空白量、单函数与多函数、重复声明整体替换、显式单位/零值、各函数参数形式与角度规范；非法测试 MUST 覆盖 0 项/空值、第 9 项超限、函数间无空白、逗号分隔函数、尾随逗号、空项/双逗号、嵌套 `calc()`/额外括号、未闭合/多余括号、参数数量、错误单位/百分比/表达式/科学计数法/非有限值、错误大小写、`skewX`/`skewY` 与额外 token。原“多函数列表”整类拒绝夹具 MUST 迁移拆分为合法列表与具体非法语法测试，不得仅删除。诊断 SHALL 由 Rust 编译器产生、可定位源码并含 `transform` 与对应函数/列表语境。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法单函数与 1/2/8 项列表样例编译通过，空列表、超限、非法空白/逗号/括号层级、参数、单位、表达式、非有限值、错误大小写、`skewX`/`skewY` 与额外 token 按预期失败并匹配 `transform` 等属性语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法 transform 列表、单函数参数、rotate、skew、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、受限 transform 列表与原点映射（版本 1.18）
`style!` SHALL 在编译期把静态选择器、声明与受限 `transform` 展开为强类型样式表。`transform` 接受 1 至 8 个 ASCII 空白分隔的 `translate`、`scale`、小写 `rotate`/`skew`，参数复用单函数规则并规范有限值、负零与角度；空格、逗号、括号、单位、大小写、额外 token 或超限违规 MUST 编译失败，不得生成运行期解析。单函数 SHALL 展开旧变体，2 至 8 项展开保序 `Transform::List`；`transform` 与 `transform_origin` 独立保留 `Option`，重复声明整体替换，显式零与单位列表保持 `Some`。

#### Scenario: 合法单函数与列表及原心编译期展开

- **WHEN** 使用 `translate(12px, -4.5px)`、`scale(1.5)`、`rotate(+90deg)`、`skew(-0.5deg, +30deg)`、`translate(10px, 0px) rotate(90deg)`、8 项混合列表，以及 `transform-origin: 12px -4.5`，并包含重复声明与 `-0.0`
- **THEN** 单函数展开为对应旧变体，多函数展开为有序 `TransformList`，重复声明只保留最后一次，负零归零且角度规范，90/180 度旋转矩阵常量精确，显式单位列表仍为 `Some`

#### Scenario: 显式零/单位列表与仅原点身份

- **WHEN** `style!` 分别声明 `translate(0, 0) rotate(0deg)`、`scale(1) skew(0deg, 0deg)`、`translate(0, 0)`、`rotate(0deg)`、`skew(0deg, 0deg)` 与仅 `transform-origin`
- **THEN** 前五类声明展开为 `Some` 且规范为单位函数，仅原点时 `Style.transform` 保持 `None`；前述存在性后续传递到有效 transform 上下文与包含块判定

#### Scenario: 完整列表拒绝矩阵

- **WHEN** `style!` 包含 `transform:` 空值、`translate(1px, 0) rotate(10deg),`、`translate(1px, 0), rotate(10deg)`、`translate(1px, 0)rotate(10deg)`、`translate(1px, 0) rotate(10deg) junk`、9 个函数、`translate(1px 0)`、`rotate(45)`、`skew(20)`、`rotate(0.5rad)`、`skew(1turn)`、百分比、`calc()`/嵌套括号、`1e2deg`、`NaNdeg`、`infinitedeg`、`90DEG`、`SKEW(10deg)`、`skewX(10deg)`、`skewY(10deg)`、空参数、尾随/双逗号、超过参数数量、未闭合/多余括号
- **THEN** 编译失败，诊断包含 `transform` 与对应函数或列表分隔语境及具体原因，不生成可执行样式、降级值或运行期解析回退

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法五类定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
