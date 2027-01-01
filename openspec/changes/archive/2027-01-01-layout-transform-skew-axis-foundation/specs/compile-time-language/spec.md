# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.19）
**Reason**: 1.20 将 `skewX(...)`/`skewY(...)` 纳入编译期单轴语法糖，同时复用既有 `Transform::Skew` 与 `TransformFunction::Skew`，需锁定无新公开模型和依赖边界。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.20）”。

### Requirement: `view!` HTML 静态子集与 1.19 transform 矩阵透明传递（版本 1.19）
**Reason**: `view!` 透明传递的 `Style` 需保留 `skewX`/`skewY` 展开后的既有 `Skew` 值、列表顺序与显式零存在性。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.20 skewX/skewY 透明传递（版本 1.20）”。

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.19）
**Reason**: 脚本驱动的布局修订需覆盖 `skewX`/`skewY` 样式与含单轴切变的混合列表，同时继续禁止运行期解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 Rust 所有权（版本 1.20）”。

### Requirement: 编译期诊断可测试与 1.19 matrix 拒绝矩阵（版本 1.19）
**Reason**: 1.20 新增单轴 `skewX`/`skewY` 合法形式与完整拒绝矩阵，旧非法别名夹具必须迁移。
**Migration**: 改用下方“编译期诊断可测试与 1.20 skewX/skewY 拒绝矩阵（版本 1.20）”。

### Requirement: `style!` CSS 静态子集、受限 matrix 与 transform 列表映射（版本 1.19）
**Reason**: `transform` 函数集合新增大小写敏感、单 `deg` 参数的 `skewX`/`skewY`，需明确其到既有 `Skew` 的编译期映射。
**Migration**: 改用下方“`style!` CSS 静态子集、受限 skewX/skewY 单轴函数与 transform 列表映射（版本 1.20）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.20）
系统 SHALL 用 Rust 过程宏把 `view!`、`style!`、`script!` 在编译期展开为强类型 Rust 代码，覆盖既有几何/变换类型、`MAX_TRANSFORM_FUNCTIONS = 8` 与 `Style.transform_origin`。`skewX(a)`/`skewY(b)` MUST 展开为既有 `Transform::Skew`（列表项为 `TransformFunction::Skew`），未指定轴为 `0.0`，MUST NOT 新增枚举变体、字段或运行期依赖。生成程序 MUST NOT 运行期解析 HTML/CSS/JS 或变换字符串，不得使用解释器、JIT、tracing GC 或外部 VM；状态由 Rust 所有权管理。`syn`/`quote`/`proc-macro2` 仅限 `rgui-macros` 编译期依赖，保持 `unsafe_code = "deny"`，不新增运行期依赖。

#### Scenario: 含单轴切变的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含单个 `skewX(...)`/`skewY(...)`、含两者的 1 至 8 项混合列表、矩阵与旧函数列表、`transform-origin`）和 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包，`skewX`/`skewY` 只生成既有 `Transform::Skew`/`TransformFunction::Skew`/`TransformList` 值，最终二进制不包含源码/矩阵/变换字符串解析器、解释器、脚本引擎、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖，1.20 单轴切变能力未新增公开枚举变体、字段或第三方依赖；运行期不存在 HTML/CSS/JS 解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.20 skewX/skewY 透明传递（版本 1.20）
系统 SHALL 提供 `view!` 宏，支持文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。节点携带的 `Style` SHALL 透明包含 `Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`、完整 `TransformList` 函数顺序、`Style.transform_origin`、精确覆盖投影及受限 overflow/position/inset 属性，MUST NOT 因视图层解析而改写、归一化、折叠、去重、重新排序或重新解释 `skewX`/`skewY`、矩阵与 transform 存在性；显式 `skewX(0deg)`/`skewY(0deg)`、单位矩阵、零矩阵、旧单位函数与含单轴切变单位列表均保持 `Some`。

#### Scenario: 编译合法视图并传递 1.20 单轴切变样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带单 `skewX`/`skewY`、含两者的混合列表、显式零单轴切变、矩阵与 `transform-origin`
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 `Style` 值、既有 `Skew` 字段、列表函数顺序与 transform 存在性，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入（含非法 `skewX`/`skewY` 大小写、参数、单位、括号、数值、额外 token 或列表超限）
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分视图、运行期解析回退或降级样式

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.20）
系统 SHALL 提供 `script!` 宏，把受限静态 JS 子集展开为强类型 Rust 闭包或块，支持已声明状态读写、函数调用、条件/循环与事件处理器绑定。脚本 SHALL 可经普通 Rust 状态更新驱动单 `skewX`/`skewY`、含两者的有序列表、矩阵/旧函数列表与滚动/裁剪状态，生成的布局修订继续输出最终 `Affine2D` 与显示契约；脚本 MUST NOT 运行期解析 CSS/矩阵/几何字符串或构造运行期样式解析回退。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括驱动单轴切变、含单轴切变混合列表与滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退

### Requirement: 编译期诊断可测试与 1.20 skewX/skewY 拒绝矩阵（版本 1.20）
系统 SHALL 为三类宏提供 compile-pass/compile-fail 测试，覆盖旧单函数、单 `skewX`/`skewY`、单 `matrix(...)`、1/2/8 项含单轴切变或矩阵的混合列表、仿射、凸裁剪与既有样式，以及大小写、空白、参数、单位、括号、数值、分隔、额外 token 与第 9 项等非法输入。诊断 SHALL 由 Rust 编译器产生、定位源码并含 `transform` 与对应函数或列表分隔语境；非法输入 MUST NOT 生成降级样式、运行期解析回退或部分可执行代码。旧 `style_transform_skew_x_alias`、`style_transform_skew_y_alias` 与 `style_transform_list_invalid_function` 夹具 MUST 迁移为真正不支持的函数样本，不得继续把 `skewX`/`skewY` 断言为非法。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法单轴切变、单矩阵、旧单函数与 1/2/8 项列表样例编译通过；大小写变体、空/多/逗号参数、非法空白/括号/单位/数值、`matrix3d`、额外 token 与超限按预期失败并匹配 `transform` 与对应函数或列表语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法 `skewX`/`skewY`、matrix 参数、旧函数参数、列表分隔、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、受限 skewX/skewY 单轴函数与 transform 列表映射（版本 1.20）
`style!` SHALL 在编译期把静态选择器、声明与受限 `transform` 展开为强类型样式表。`transform` 接受 1 至 8 个 ASCII 空白分隔的既有函数、`skewX(<angle>deg)`、`skewY(<angle>deg)` 与 `matrix(...)`；函数名 MUST 精确大小写并紧邻 `(`，单轴函数恰有 1 个无逗号有限 `deg` 角度，矩阵恰有 6 个有限十进制参数，非法语法 MUST 编译失败。单函数展开为对应旧变体、`Transform::Matrix` 或未指定轴为 `0.0` 的既有 `Transform::Skew`，多函数展开保序 `Transform::List`；`transform` 与 `transform_origin` 独立保留 `Option`，重复声明整体替换，显式零/单位矩阵保持 `Some`。

#### Scenario: 合法矩阵、单轴切变及混合列表编译期展开

- **WHEN** 使用 `matrix(1, 0, 0, 1, 10, -4.5)`、`skewX(20deg)`、`skewY(-30.5deg)`、`skewX( 12deg )`、`skewY(-0.0deg)`、`skewX(0deg)`、`skewY(0deg)`、`translate(10px, 0px) skewX(20deg) skewY(-10deg) matrix(1, 2, 3, 4, 5, 6) rotate(30deg)`、8 项含单轴切变列表、显式单位/零矩阵、重复声明与 `-0.0`
- **THEN** 单函数展开为既有 `Transform::Skew` 或对应旧变体/`Transform::Matrix`，未指定切变轴为 `0.0`，多函数展开为有序 `TransformList` 且单轴项为既有 `TransformFunction::Skew`，重复声明只保留最后一次，负零归正零且参数有限，显式零/单位矩阵仍为 `Some`

#### Scenario: 单轴切变、矩阵与旧函数完整拒绝矩阵

- **WHEN** `style!` 包含空 `transform`、`skewx`/`skewy`/`SKEWX`/`SkewX`/`SkewY`、`skew_X`、`skewX()`、`skewY(10deg, 20deg)`、`skewX(,10deg)`、`skewX(10deg,)`、`skewX(10deg`、`skewX (10deg)`、`skewX(10rad)`/`turn`/`grad`/`%`、`10DEG`、`calc()`/嵌套括号、`1e2`、`NaN`、`infinity`、`matrix()`、1/5/7 个矩阵参数、空参数、尾随/双逗号、缺失逗号、非法矩阵单位、`MATRIX`、`matrix3d`、额外 token、错误列表分隔或 9 个函数
- **THEN** 编译失败，诊断包含 `transform` 与 `skewX`/`skewY`/`matrix` 或列表分隔语境及具体原因，不生成可执行样式、降级值或运行期解析回退

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
