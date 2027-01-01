# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.18）
**Reason**: 1.19 将 `Transform::Matrix`、`TransformFunction::Matrix` 与编译期六参数 `matrix(...)` 纳入同一强类型边界。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.19）”。

### Requirement: `view!` HTML 静态子集与 1.18 transform 列表透明传递（版本 1.18）
**Reason**: `view!` 透明传递的 `Style` 需保留新矩阵变体、含矩阵列表顺序及显式单位/零矩阵存在性。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.19 transform 矩阵透明传递（版本 1.19）”。

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.18）
**Reason**: 脚本驱动的布局修订需覆盖 1.19 矩阵及含矩阵列表样式和最终几何消费，同时继续禁止运行期解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 Rust 所有权（版本 1.19）”。

### Requirement: 编译期诊断可测试与 1.18 transform 列表拒绝矩阵（版本 1.18）
**Reason**: 1.19 新增 `matrix(...)` 合法形式与完整六参数拒绝矩阵，诊断测试需覆盖新函数与混合列表语境。
**Migration**: 改用下方“编译期诊断可测试与 1.19 matrix 拒绝矩阵（版本 1.19）”。

### Requirement: `style!` CSS 静态子集、受限 transform 列表与原点映射（版本 1.18）
**Reason**: `transform` 函数集合新增严格小写六参数 `matrix(...)`，需明确单函数/列表项展开和编译失败边界。
**Migration**: 改用下方“`style!` CSS 静态子集、受限 matrix 与 transform 列表映射（版本 1.19）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.19）
系统 SHALL 用 Rust 过程宏把 `view!`、`style!`、`script!` 在编译期展开为强类型 Rust 代码，覆盖 `Affine2D`、`ConvexPolygon`、`Point`、`Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`、`TransformFunction::{Translate, Scale, Rotate, Skew, Matrix}`、`TransformList`、`MAX_TRANSFORM_FUNCTIONS = 8`、`Style.transform_origin` 与受限字面量。生成程序 MUST NOT 运行期解析 HTML/CSS/JS、transform/矩阵/几何字符串或使用解释器、JIT、tracing GC/外部 VM；状态由 Rust 所有权管理。`syn`/`quote`/`proc-macro2` 仅限 `rgui-macros` 编译期依赖，不越过 `unsafe_code = "deny"`，不新增运行期依赖。

#### Scenario: 含矩阵的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含单个 `matrix(...)`、含矩阵的 1 至 8 项列表、旧四函数混合列表与 `transform-origin`）和 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包，`Transform::Matrix`/`TransformFunction::Matrix`/`TransformList` 只由已验证强类型字面量构造，最终二进制不包含源码/矩阵字符串解析器、解释器、脚本引擎、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖，1.19 矩阵能力未引入第三方依赖；运行期不存在 HTML/CSS/JS 解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.19 transform 矩阵透明传递（版本 1.19）
系统 SHALL 提供 `view!` 宏，支持文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。节点携带的 `Style` SHALL 透明包含 `Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`、完整 `TransformList` 函数顺序、`Style.transform_origin`、精确覆盖投影及受限 overflow/position/inset 属性，MUST NOT 因视图层解析而改写、归一化、折叠、去重、重新排序或重新解释矩阵与 transform 存在性；显式单位矩阵、零矩阵、旧单位函数与含矩阵单位列表均保持 `Some`。

#### Scenario: 编译合法视图并传递 1.19 矩阵样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带单矩阵、含矩阵混合列表、显式单位/零矩阵列表与 `transform-origin`
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 `Style` 值、矩阵分量、列表函数顺序与 transform 存在性，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入（含非法 matrix 参数、单位、括号、数值、额外 token 或列表超限）
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分视图、运行期解析回退或降级样式

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.19）
系统 SHALL 提供 `script!` 宏，把受限静态 JS 子集展开为强类型 Rust 闭包或块，支持已声明状态读写、函数调用、条件/循环与事件处理器绑定。脚本 SHALL 可经普通 Rust 状态更新驱动单矩阵、含矩阵有序列表、旧函数列表与滚动/裁剪状态，生成的布局修订继续输出最终 `Affine2D` 与显示契约；脚本 MUST NOT 运行期解析 CSS/矩阵/几何字符串或构造运行期样式解析回退。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括驱动单矩阵、含矩阵混合列表与滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退

### Requirement: 编译期诊断可测试与 1.19 matrix 拒绝矩阵（版本 1.19）
系统 SHALL 为三类宏提供合法编译通过与非法编译失败测试，覆盖旧单函数、单个 `matrix(...)`、1/2/8 项混合列表、仿射、凸裁剪与既有样式。合法测试 MUST 包含不同 ASCII 空白量、矩阵位于列表首/中/尾、重复声明整体替换、显式单位/零矩阵、六参数符号/小数形式与角度规范；非法测试 MUST 覆盖 `matrix()`、少于/多于 6 个参数、空项、尾随/双逗号、缺失逗号、`px`/`deg`/百分比/其他单位、`calc()`/表达式/嵌套括号、未闭合/多余括号、科学计数法、`NaN`/无限值、大写、`matrix3d`、额外 token、错误列表分隔与第 9 项。诊断 SHALL 由 Rust 编译器产生、定位源码并含 `transform` 与 `matrix` 或列表分隔语境。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法单矩阵、旧单函数与 1/2/8 项列表样例编译通过；空参数、错误数量、非法空白/逗号/括号/单位/数值、大写、`matrix3d`、额外 token 与超限按预期失败并匹配 `transform`/`matrix` 语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法 matrix、旧函数参数、列表分隔、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、受限 matrix 与 transform 列表映射（版本 1.19）
`style!` SHALL 在编译期把静态选择器、声明与受限 `transform` 展开为强类型样式表。`transform` 接受 1 至 8 个 ASCII 空白分隔的小写 `translate`、`scale`、`rotate`、`skew` 与 `matrix(a, b, c, d, tx, ty)`；矩阵 MUST 恰有六个有限十进制参数，仅允许可选符号、ASCII 数字、至多小数点和参数外围 ASCII 空白，禁止单位、百分比、表达式、指数、非有限值、空项、错误括号/数量/分隔或额外 token。单函数 SHALL 展开为对应旧变体或 `Transform::Matrix`，2 至 8 项展开保序 `Transform::List` 且矩阵项为 `TransformFunction::Matrix`；`transform` 与 `transform_origin` 独立保留 `Option`，重复声明整体替换，显式零/单位矩阵保持 `Some`。

#### Scenario: 合法矩阵及混合列表编译期展开

- **WHEN** 使用 `matrix(1, 0, 0, 1, 10, -4.5)`、带符号/小数/空白变体、`translate(10px, 0px) matrix(1, 2, 3, 4, 5, 6) rotate(30deg)`、8 项含矩阵列表、显式单位/零矩阵、重复声明与 `-0.0`
- **THEN** 单矩阵展开为 `Transform::Matrix`，多函数展开为有序 `TransformList`，重复声明只保留最后一次，负零归零且参数有限，显式单位/零矩阵仍为 `Some`

#### Scenario: matrix 与旧函数完整拒绝矩阵

- **WHEN** `style!` 包含空 `transform`、`matrix()`、1/5/7 个参数、空参数、尾随/双逗号、缺失逗号、`matrix(1px, 0, 0, 1, 0, 0)`、`matrix(1, 0, 0, 1, 10deg, 0)`、百分比、`calc()`/嵌套括号、`1e2`、`NaN`、`infinity`、大写 `MATRIX`、`matrix3d`、额外 token、错误列表分隔或 9 个函数
- **THEN** 编译失败，诊断包含 `transform` 与 `matrix` 或列表分隔语境及具体原因，不生成可执行样式、降级值或运行期解析回退

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
