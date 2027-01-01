# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.16）
**Reason**: 1.17 将 `Transform::Skew`、`Affine2D::skew_degrees` 与受限 `skew(<angle>deg[, <angle>deg])` 纳入同一编译期展开边界。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.17）”。

### Requirement: `view!` HTML 静态子集与 1.16 变换样式透明传递（版本 1.16）
**Reason**: `view!` 透明传递的 `Style` 需扩展至四变体 `Transform`、显式零 skew 与新增节点自身元数据。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.17 变换样式透明传递（版本 1.17）”。

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.16）
**Reason**: 脚本驱动的布局修订需覆盖 skew 样式与 1.17 最终几何消费，同时继续禁止运行期脚本/样式解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 Rust 所有权（版本 1.17）”。

### Requirement: 编译期诊断可测试与 1.16 拒绝矩阵（版本 1.16）
**Reason**: `skew(...)` 从整类拒绝迁移为严格合法单函数；旧“拒绝 skew”夹具必须拆分为合法单/双参数与具体非法语法拒绝矩阵。
**Migration**: 改用下方“编译期诊断可测试与 1.17 skew 拒绝矩阵（版本 1.17）”。

### Requirement: `style!` CSS 静态子集、单函数 transform 与原点映射（版本 1.16）
**Reason**: 单函数 `transform` 需新增严格小写 `skew(<angle>deg[, <angle>deg])` 与 `Transform::Skew` 映射，并保持 Translate/Scale/Rotate 与原心规则。
**Migration**: 改用下方“`style!` CSS 静态子集、单函数 transform 与原点映射（版本 1.17）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.17）
系统 SHALL 使用 Rust 过程宏在编译期把 `view!`、`style!` 与 `script!` 转换为强类型 Rust 代码，包括 `Affine2D`（含 `skew_degrees`）、`ConvexPolygon` 的重导出、`Transform::{Translate, Scale, Rotate, Skew}`、`Style.transform_origin`、`Point` 与受限角度/长度字面量。生成程序 MUST NOT 在运行期解析 HTML/CSS/JS 源码，也不得调用解释器、脚本引擎、动态执行器、JIT、运行期 CSS/几何字符串解析器或 tracing GC/外部 VM；生成状态与行为由 Rust 所有权、借用和普通 Rust 分配管理。`syn`、`quote`、`proc-macro2` 等解析与代码生成工具 SHALL 仅位于 `rgui-macros` 的编译期依赖，不得进入运行期依赖图；系统不得新增不必要依赖或越过 workspace `unsafe_code = "deny"`。

#### Scenario: 含 affine/rotate/skew 的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含 translate/scale/rotate/skew/transform-origin 与五类定位）与 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包，最终二进制不包含对应源码解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖，新增 skew 未引入第三方依赖；运行期不存在 HTML/CSS/JS 解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.17 变换样式透明传递（版本 1.17）
系统 SHALL 提供 `view!` 宏，支持文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。节点携带的 `Style` SHALL 透明包含 `Transform::{Translate, Scale, Rotate, Skew}`、`Style.transform_origin`、精确覆盖投影及受限 overflow/position/inset 属性，MUST NOT 因视图层解析而改写、归一化、折叠或重新解释 transform 存在性；`skew(0deg)`、`skew(0deg, 0deg)`、`rotate(0deg)`、`translate(0, 0)` 与 `scale(0)` 仍保持 `Some`。

#### Scenario: 编译合法视图并传递 1.17 样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带 translate、scale、rotate、skew、显式零变换与 transform-origin
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 Style 值与 transform 存在性，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入（含非法 skew 语法）
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分可执行视图

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.17）
系统 SHALL 提供 `script!` 宏，支持文档列出的状态与属性读取、赋值、算术/比较/逻辑运算、`if/else` 以及已声明处理函数调用，并将其转换为类型安全、借用检查通过的 Rust 闭包或语句块，而非解析执行脚本。脚本驱动的布局/交互状态更新 SHALL 在后续同步或布局修订中消费 1.17 精确仿射与凸裁剪结果，包括 skew 后的最终位置、形状、裁剪和命中；脚本本身 MUST NOT 读取或重算运行期变换链、裁剪或层叠顺序，不得构造运行期 CSS/几何解析回退。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括驱动 skew/旋转/缩放样式与滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退

### Requirement: 编译期诊断可测试与 1.17 skew 拒绝矩阵（版本 1.17）
系统 SHALL 为三类宏提供合法编译通过与非法编译失败测试，覆盖 translate、scale、rotate、skew、仿射、凸裁剪与既有样式。合法测试 MUST 包含单/双参数 skew、显式零、重复声明与角度规范；非法测试 MUST 覆盖裸数字、百分比、错误单位、`calc`/表达式、科学计数法、非有限值、错误大小写、`skewX`/`skewY`、参数分隔/数量错误、多函数、额外 token 与畸形括号。旧 `style_transform_skew` 整类拒绝夹具 MUST 迁移拆分，不得仅删除。诊断 SHALL 由 Rust 编译器产生、可定位到源码并含对应属性语境。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法 translate/scale/rotate/skew/overflow/position/inset/origin 样例编译通过，非法角度、单位、表达式、参数数量、非有限值、错误大小写、`skewX`/`skewY`、多函数与畸形参数按预期失败并匹配 `transform`/`skew` 等属性语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法 transform、skew、rotate、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、单函数 transform 与原点映射（版本 1.17）
`style!` SHALL 将静态选择器、样式声明与受限单函数 `transform` 在编译期展开为强类型样式表。`transform` 仅允许单个 `translate`、`scale`、严格小写 `rotate(<angle>deg)` 或严格小写 `skew(<angle>deg[, <angle>deg])`；`transform` 与 `transform_origin` 独立保留为 `Option`，负零归零并保持显式零变换。`rotate` 角度归一化到 `(-180, 180]`；`skew` 单参数设置 `y_degrees = 0.0`，双参数按 X、Y 顺序，角度仅允许可选 `+`/`-`、ASCII 数字、至多一个小数点与紧邻的小写 `deg`，至少包含一个数字且必须能表示为有限 `f32`，不按模 `180` 改写存储角度。所有非法语法 MUST 在编译期失败，不得生成运行期解析路径。

#### Scenario: 合法单函数变换与原心编译期展开

- **WHEN** 使用 `translate(12px, -4.5px)`、`scale(1.5)`、`scale(+2, -0.25)`、`rotate(45deg)`、`rotate(+90deg)`、`skew(20deg)`、`skew(-0.5deg, +30deg)` 或 `transform-origin: 12px -4.5`，并包含重复声明与 `-0.0`
- **THEN** 宏展开为对应 `Some(Transform::{Translate, Scale, Rotate, Skew})` 与 `Some(Point)` 字面量，单参数 scale 设置双轴、单参数 skew 设置 Y 角为零，重复声明只保留最后一次，负零归零且角度规范，90/180 旋转矩阵常量精确

#### Scenario: 显式零变换与仅原点身份

- **WHEN** `style!` 分别声明 `translate(0, 0)`、`scale(0)`、`scale(-0.0, -0.0)`、`rotate(0deg)`、`rotate(-0.0deg)`、`skew(0deg)`、`skew(0deg, 0deg)`、`skew(-0.0deg, -0.0deg)` 与仅 `transform-origin`
- **THEN** 前八种声明展开为 `Some` 且规范为零，仅原点时 `Style.transform` 保持 `None`；上述存在性后续传递到有效 transform 上下文与包含块判定

#### Scenario: 完整拒绝矩阵

- **WHEN** `style!` 包含 `rotate(45)`、`skew(20)`、`rotate(0.5rad)`、`skew(1turn)`、`rotate(100grad)`、`skew(50%)`、`rotate(calc(1deg + 2deg))`、`skew(calc(1deg + 2deg))`、`skew(1e2deg)`、`skew(NaNdeg)`、`skew(infinitedeg)`、`rotate(90DEG)`、`skew(90DEG)`、`SKEW(10deg)`、`skewX(10deg)`、`skewY(10deg)`、`skew()`、`skew(10deg,)`、`skew(10deg,,20deg)`、`skew(1deg,2deg,3deg)`、translate/rotate/skew 多函数列表、额外 token 或非法原点
- **THEN** 编译失败，诊断包含 `transform`/`rotate`/`skew`/`transform-origin` 语境与具体原因，不生成可执行样式、降级值或运行期解析回退

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法五类定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
