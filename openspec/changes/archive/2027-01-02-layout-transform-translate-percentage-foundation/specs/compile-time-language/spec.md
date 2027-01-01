# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.21）
**Reason**: 1.22 将平移坐标迁移为 `Length::{Px, Percent}` 并在编译期保留百分比身份，需更新宏展开、无运行期解析与依赖边界。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.22）”。

### Requirement: `view!` HTML 静态子集与 1.21 单轴 translate/scale 透明传递（版本 1.21）
**Reason**: `view!` 透明传递的 `Style` 需保留百分比与像素平移的 `Length` 身份、混合列表顺序和显式零存在性。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.22 百分比平移透明传递（版本 1.22）”。

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.21）
**Reason**: 脚本驱动的布局修订需能够通过强类型 `Length` 状态驱动百分比平移与混合列表，同时继续禁止运行期解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 Rust 所有权（版本 1.22）”。

### Requirement: 编译期诊断可测试与 1.21 单轴函数拒绝矩阵（版本 1.21）
**Reason**: 1.22 将 `translate(10%, 20%)` 与 `translateX(10%)` 纳入合法语法，必须更新拒绝矩阵并记录实际 UI 夹具迁移。
**Migration**: 改用下方“编译期诊断可测试与 1.22 百分比平移拒绝矩阵（版本 1.22）”。

### Requirement: `style!` CSS 静态子集、受限单轴 translate/scale 函数与 transform 列表映射（版本 1.21）
**Reason**: `translate`/`translateX`/`translateY` 坐标新增百分比与混合单位规则并映射到 `Length`，需更新编译期解析与拒绝边界。
**Migration**: 改用下方“`style!` CSS 静态子集、百分比平移函数与 transform 列表映射（版本 1.22）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.22）
系统 SHALL 用 Rust 过程宏把 `view!`、`style!`、`script!` 在编译期展开为强类型 Rust 代码，不运行期解析 HTML/CSS/JS 或变换字符串，不使用解释器、JIT、tracing GC 或外部 VM；状态由 Rust 所有权管理。`translate`、`translateX`、`translateY` 的合法百分比坐标 MUST 展开为既有 `Length::Percent`，合法像素坐标 MUST 展开为 `Length::Px`，列表项 MUST 展开为既有 `Transform::Translate`/`TransformFunction::Translate`；MUST NOT 新增枚举变体、重复坐标类型或运行期依赖；`syn`/`quote`/`proc-macro2` 仅限 `rgui-macros` 编译期依赖，保持 `unsafe_code = "deny"`。

#### Scenario: 含百分比平移的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含 `translate(10%, 20%)`、`translateX(50%)`、`translateY(-25%)`、px/% 混合坐标、1 至 8 项混合列表、显式零与 `transform-origin`）和 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包，平移坐标只生成既有 `Transform::Translate`/`TransformFunction::Translate` 中的 `Length::Px`/`Length::Percent` 值，最终二进制不包含源码/矩阵/变换字符串解析器、解释器、脚本引擎、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖，1.22 百分比平移能力未新增公开枚举变体、重复坐标类型、字段或第三方依赖；运行期不存在 HTML/CSS/JS 解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.22 百分比平移透明传递（版本 1.22）
系统 SHALL 提供 `view!` 宏，支持文档约束的标签、属性、嵌套子节点、事件属性和 `{...}` Rust 表达式插槽，并将标签解析为编译期已知的 Rust 组件或元素构造调用。节点携带的 `Style` SHALL 透明包含既有 `Transform::{Translate, Scale, Rotate, Skew, Matrix, List}`、其中 `Translate` 的 `Length::Px`/`Length::Percent` 坐标、完整 `TransformList` 函数顺序、`Style.transform_origin`、精确覆盖投影及受限 overflow/position/inset 属性，MUST NOT 因视图层解析而提前解析百分比、改写、归一化、折叠、去重、重新排序或重新解释百分比平移、像素平移、混合列表或 transform 存在性；显式 `translate(0%, 0%)`、`translateX(0%)`、`translateY(0%)`、混合零项、单位矩阵、旧单位函数与含百分比单位列表均保持 `Some`。

#### Scenario: 编译合法视图并传递 1.22 百分比平移样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带单 `Transform::Translate` 的 `Px`/`Percent`/混合坐标、`translateX(50%)`、`translateY(-25%)`、含百分比平移的混合列表、显式零项与 `transform-origin`
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 `Style` 值、`Translate` 的 `Length` 身份、列表函数顺序与 transform 存在性，百分比不被提前折算，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入（含平移百分比畸形语法、其他函数百分比、错误单位、括号、数值、额外 token 或列表超限）
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分视图、运行期解析回退或降级样式

### Requirement: `script!` JS 静态行为子集与 Rust 所有权（版本 1.22）
系统 SHALL 提供 `script!` 宏，把受限静态 JS 子集展开为强类型 Rust 闭包或块，支持已声明状态读写、函数调用、条件/循环与事件处理器绑定。脚本 SHALL 可经普通 Rust 状态更新驱动带 `Length::Px`/`Length::Percent` 的 `Transform::Translate`、含百分比平移的有序列表、其他函数列表与滚动/裁剪状态，生成的布局修订继续输出最终 `Affine2D` 与显示契约；脚本 MUST NOT 运行期解析 CSS/矩阵/几何字符串或构造运行期样式解析回退。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括在 `Length::Px` 与 `Length::Percent` 之间切换、驱动百分比平移单函数、混合列表与滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程，百分比保持单位身份直到布局视觉几何解析

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法，包括以错误类型向 `Length` 平移字段写入
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退

### Requirement: 编译期诊断可测试与 1.22 百分比平移拒绝矩阵（版本 1.22）
系统 SHALL 提供三类宏的 compile-pass/compile-fail 诊断测试；诊断 MUST 定位源码并含 `transform` 与对应函数或列表语境，非法输入 MUST NOT 生成降级样式、部分代码或运行期解析回退。实现 MUST 迁移确认变为合法的 UI 夹具并保持其余非法百分比、单位与语法继续失败。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法百分比平移、px/% 混合坐标、旧单函数与 1/2/8 项列表样例编译通过；错误大小写、空/多/逗号参数、非法空白/括号/单位/表达式/数值、`scale(50%)`、`scaleX(50%)`、`scaleY(50%)`、`rotate(10%)`、`skew(10%)`、`matrix` 百分比、`translateX(10em)`、相邻函数无空白、错误列表分隔、额外 token 与超限按预期失败并匹配 `transform` 与对应函数或列表语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法百分比平移参数、其他函数百分比、matrix 参数、旧函数参数、列表分隔、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、百分比平移函数与 transform 列表映射（版本 1.22）
`style!` SHALL 编译期展开静态选择器与受限 `transform`：`translate`/轴函数 MUST 支持像素、`%` 及按轴混合，`scale`/`rotate`/`skew`/`matrix` MUST 继续拒绝百分比；单函数映射既有变体，多函数保序映射 `Transform::List`，重复声明整体替换，显式零保持 `Some` 且百分比 MUST 保留 `Length::Percent`。

#### Scenario: 合法百分比平移、混合坐标、矩阵及混合列表编译期展开

- **WHEN** 使用 `translate(10%, 20%)`、`translate(-12.5%, +4px)`、`translate(25%)`、`translate(0%, 10px)`、`translateX(50%)`、`translateY(-25%)`、`translateX( 12% )`、`translateY(-0.0%)`、`scaleX(2)`、`scaleY(-0.5)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translate(10%, -5px) scaleY(2) rotate(30deg) matrix(1, 2, 3, 4, 5, 6)`、8 项含百分比平移列表、重复声明与 `-0.0`
- **THEN** 单函数展开为既有 `Transform::Translate`/`Scale`/`Matrix` 或对应旧变体，多函数展开为有序 `TransformList` 且平移项字段精确保留 `Length::Px`/`Length::Percent`，单参数与单轴函数未指定轴为 `Length::Px(0.0)`，重复声明只保留最后一次，负零载荷归正零且参数有限，显式零/单位值仍为 `Some`

#### Scenario: 百分比平移、其他函数与旧函数完整拒绝矩阵

- **WHEN** `style!` 包含空 `transform`、平移函数错误大小写、`translateX (10%)`、`translateX()`、`translate(10%,)`、`translate(10%, 20%, 30%)`、`translateX(10%, 20%)`、`translateX(10em)`、`translateY(10rem)`、`translate(10pt, 0)`、`translateX(10vw)`、`translateX(calc(10%))`、`translateY(1e1%)`、`translateX(NaN%)`、`translate(10 % , 20%)`、`scale(50%)`、`scaleX(2px)`、`scaleY(50%)`、`rotate(10%)`、`skew(10%)`、`skewX(10%)`、`skewY(10%)`、`matrix` 百分比、畸形/嵌套括号、函数间逗号、无空白相邻函数、额外 token、错误列表分隔或 9 个函数
- **THEN** 编译失败，诊断包含 `transform` 与对应函数或列表分隔语境及具体原因，不生成可执行样式、降级值或运行期解析回退

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
