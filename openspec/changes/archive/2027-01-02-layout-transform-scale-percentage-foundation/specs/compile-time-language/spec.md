# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.23）
**Reason**: `1.24` 扩展 `scale`/`scaleX`/`scaleY` 的受限百分比语法并在宏编译期折算为既有 `f32` 比例字面量，需更新编译期展开、公开值等价与依赖边界描述。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.24）”。

### Requirement: `view!` HTML 静态子集与 1.23 百分比原点透明传递（版本 1.23）
**Reason**: `view!` 透明传递的 `Style` 将包含由 `style!` 编译期折算的百分比缩放的既有 `f32` 载荷，并继续保留平移/原点 `Length` 身份、显式零与列表顺序。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.24 百分比缩放透明传递（版本 1.24）”。

### Requirement: `script!` JS 静态行为子集与 1.23 原点状态驱动（版本 1.23）
**Reason**: 脚本驱动的布局修订需覆盖百分比缩放折算后的 `Transform::Scale`/`TransformFunction::Scale` 状态与混合列表，同时继续禁止运行期解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 1.24 缩放与原点状态驱动（版本 1.24）”。

### Requirement: 编译期诊断可测试与 1.23 百分比原点拒绝矩阵（版本 1.23）
**Reason**: `1.24` 将 `scale(50%)`、`scaleX(50%)`、`scaleY(50%)` 纳入合法语法，必须更新诊断矩阵并记录实际 UI 夹具迁移，同时保持 `scale` 的 `px`/其他单位与非缩放函数百分比继续失败。
**Migration**: 改用下方“编译期诊断可测试与 1.24 百分比缩放拒绝矩阵（版本 1.24）”。

### Requirement: `style!` CSS 静态子集、百分比平移与 transform-origin 映射（版本 1.23）
**Reason**: `style!` 不再对缩放百分比一律拒绝，而是在编译期把合法 `scale`/`scaleX`/`scaleY` 的紧邻 `%` 点数折算为有限 `f32` 比例并映射既有变体；平移与原点规则不变。
**Migration**: 改用下方“`style!` CSS 静态子集、百分比平移/原点与受限百分比缩放映射（版本 1.24）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.24）
系统 SHALL 用 Rust 过程宏把 `view!`、`style!`、`script!` 展开为强类型 Rust 代码，不运行期解析 HTML/CSS/JS 或变换/原点字符串，不使用解释器、JIT、tracing GC 或外部 VM；状态由 Rust 所有权管理。缩放的无单位值与紧邻小写 `%` 百分比 MUST 由 `style!` 在编译期折算为既有 `Transform::Scale`/`TransformFunction::Scale` 的有限 `f32` 字面量；百分比平移与 `transform-origin` 的像素/百分比 MUST 继续展开为既有 `Length`/`TransformOrigin` 精确字段，MUST NOT 新增重复坐标类型、`ScaleValue`、缩放百分比枚举、运行期依赖或运行期解析器；`unsafe_code = "deny"` 保持不变。

#### Scenario: 含百分比缩放、平移与原点的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含 `scale(50%)`、`scale(50%, 2)`、`scaleX(50%)`、`scaleY(-100%)`、`translate(10%, 20%)`、`translateX(50%)`、`translateY(-25%)`、px/% 混合平移、1 至 8 项混合列表、显式零、`transform-origin: 10% 20px`、百分比/像素原点及混合单位原点）和 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包；缩放只生成既有 `Transform::Scale`/`TransformFunction::Scale` 中的有限 `f32` 比例，平移只生成既有 `Translate` 中的 `Length::Px`/`Length::Percent`，原点只生成 `TransformOrigin` 中的精确 `Length` 字段，显式零与平移/原点单位身份保留，最终二进制不包含源码/矩阵/变换/原点字符串解析器、解释器、脚本引擎、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖；`1.24` 百分比缩放能力未新增公开 `ScaleValue`、枚举变体、重复坐标类型或第三方依赖，缩放百分比不产生 `Length` 或字符串载荷；运行期不存在 HTML/CSS/JS 解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.24 百分比缩放透明传递（版本 1.24）
系统 SHALL 提供 `view!` 宏，把文档约束的标签、属性、嵌套子节点、事件属性与 Rust 表达式插槽展开为原生 Rust 视图构建调用。节点携带的 `Style` SHALL 透明包含既有变换、由 `style!` 编译期折算后的 `f32` 缩放、`Length` 平移、完整 `TransformList` 顺序、`Style.transform_origin: Option<TransformOrigin>`、覆盖投影与受限属性，MUST NOT 在视图层重新解析、改写、二次归一化、折叠或重排序缩放比例、平移单位、原点单位与显式存在性。

#### Scenario: 编译合法视图并传递 1.24 百分比缩放、平移与原点的公开样式

- **WHEN** 在组件中使用合法标签、属性、嵌套结构与样式编写 `view!`，节点携带已由 `style!` 折算的百分比/无单位缩放 `f32` 值、单 `Transform::Translate` 的 `Px`/`Percent`/混合坐标、含百分比缩放与百分比平移的混合列表、显式零项、`TransformOrigin` 的 `Px`/`Percent`/混合轴与 `transform-origin` 仅声明
- **THEN** 宏生成类型安全的原生 Rust 视图构建代码并可编译，节点保留精确 `Style` 值、缩放 `f32` 比例与 `50%`/`0.5` 等价结果、`Translate` 与 `TransformOrigin` 的 `Length` 身份、列表函数顺序、原点 `Option` 存在性与 transform 存在性，视图层不再次折算或归一化缩放，不影响其他属性

#### Scenario: 拒绝非法视图

- **WHEN** `view!` 出现未支持标签、未知属性、不匹配闭合标签、非法嵌套或非法样式输入（含缩放百分比/单位畸形语法、被拒绝的 `scale(1px)`、其他函数百分比、错误单位、关键字、括号、数值、额外 token 或列表超限）
- **THEN** 编译失败，诊断包含出错位置与具体原因，不生成部分视图、运行期解析回退或降级样式

### Requirement: `script!` JS 静态行为子集与 1.24 缩放与原点状态驱动（版本 1.24）
系统 SHALL 提供 `script!` 宏，把受限静态 JS 子集展开为强类型 Rust 闭包或块，支持已声明状态读写、函数调用、条件/循环与事件处理器绑定。脚本 SHALL 可经普通 Rust 状态更新驱动带有限 `f32` 比例的 `Transform::Scale`/`TransformFunction::Scale`、含百分比缩放的混合列表、带 `Length::Px`/`Length::Percent` 的 `Transform::Translate`、含百分比平移的有序列表、可切换 `Px`/`Percent` 轴的 `TransformOrigin`、其他函数列表与滚动/裁剪状态，生成的布局修订继续输出最终 `Affine2D` 与显示契约；脚本 MUST NOT 运行期解析 CSS/矩阵/几何/缩放百分比/原点字符串或构造运行期样式解析回退。

#### Scenario: 编译合法行为

- **WHEN** 组件使用 `script!` 更新已声明状态或调用已声明处理函数，包括切换或更新缩放 `f32` 分量与含百分比缩放的列表、在 `Length::Px` 与 `Length::Percent` 之间切换、驱动百分比平移单函数、混合列表、切换百分比/像素原点及滚动状态更新
- **THEN** 宏生成符合借用规则的 Rust 闭包，运行期只执行编译后的本地代码并触发正常布局/同步流程，缩放载荷保持有限 `f32`，平移与原点保持单位身份直到布局视觉几何解析

#### Scenario: 拒绝未声明标识符或类型错误

- **WHEN** `script!` 引用不存在的字段/函数、发生类型不匹配或使用未支持的 JS 语法，包括以字符串/非法比例向 `Transform::Scale` 字段写入，或以错误类型向 `Length` 平移字段或 `TransformOrigin` 字段写入
- **THEN** 编译失败，并在宏调用位置报告具体原因，不生成动态执行回退或百分比字符串解析器

### Requirement: 编译期诊断可测试与 1.24 百分比缩放拒绝矩阵（版本 1.24）
系统 SHALL 提供三类宏的 compile-pass/compile-fail 诊断测试；诊断 MUST 定位源码并含 `transform`/`transform-origin` 与对应 `scale`/`scaleX`/`scaleY` 或其他函数、列表或坐标语境，非法输入 MUST NOT 生成降级样式、部分代码或运行期解析回退。实现 MUST 迁移确认变为合法的缩放百分比 UI 夹具与对应 `.stderr`，并保持 `scale` 的 `px`/其他单位、畸形百分比、数值/参数错误以及其他变换函数百分比继续失败。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 全部合法无单位/% 缩放、混合轴参数、1/2 个缩放参数、单轴缺省轴、显式零与 1/2/8 项列表，以及既有百分比平移与原点样例编译通过；`scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(1em)`、`scale(50%px)`、`scale(%50)`、`scale(50 %)`、`scale(50%%)`、`scale(1e2)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、空/多/尾随逗号参数、错误大小写、嵌套括号、非法列表/原点单位与表达式、`rotate(10%)`、`skew(10%)`、`matrix` 百分比、`translateX(10em)`、`transform-origin: center`、单值/三值原点、相邻函数无空白与超限按预期失败，并匹配 `transform`/`transform-origin` 与对应语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法缩放参数（特别是 `px` 或畸形 `%`）、其他函数百分比、matrix 参数、旧函数参数、列表分隔、overflow、position 或 origin 声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、百分比平移/原点与受限百分比缩放映射（版本 1.24）
`style!` SHALL 编译期展开静态选择器与受限 `transform`/`transform-origin`：`translate`/轴函数 MUST 支持像素、`%` 及按轴混合，`transform-origin` MUST 支持恰好两个 ASCII 空白分隔的像素/`%` 及按轴混合坐标；`scale` MUST 接受 1 或 2 个独立有限十进制无单位值或紧邻小写 `%` 的百分比并在编译期折算为 `f32`，`scaleX`/`scaleY` MUST 接受 1 个同类值且未指定轴固定为 `1.0`，两轴参数可混用无单位与 `%`；`rotate`/`skew`/`matrix` MUST 继续拒绝百分比。单函数映射既有变体，多函数保序映射 `Transform::List`，缩放百分比 MUST NOT 生成 `Length` 或保留源码身份，重复声明整体替换，显式零保持 `Some`，平移/原点百分比 MUST 保留 `Length::Percent`。

#### Scenario: 合法百分比缩放、平移、原点、混合坐标与列表编译期展开

- **WHEN** 使用 `scale(50%)`、`scale(50%, 2)`、`scale(2, -25%)`、`scaleX(50%)`、`scaleY(-100%)`、`scale(-0%)`、`translate(10%, 20%)`、`translate(-12.5%, +4px)`、`translateX(50%)`、`translateY(-25%)`、`matrix(1, 0, 0, 1, 10, -4.5)`、8 项含百分比缩放与百分比平移的混合列表，以及 `transform-origin: 10% 20px`、`0% 50%`、`100% 100%`、`-12.5% +4px`、`0px 0%`、`1.25px 2.5%`、重复声明与负零
- **THEN** 缩放单函数/列表项展开为既有 `Transform::Scale`/`TransformFunction::Scale` 的精确有限 `f32` 比例，`scaleX`/`scaleY` 未指定轴为 `1.0`，两轴可混合单位，百分比与等价值相同且不保留 `%` 身份；平移保持 `Length::Px`/`Length::Percent` 身份且缺省轴为 `Length::Px(0.0)`，原点展开为 `TransformOrigin { x: Length, y: Length }` 并精确保留两轴身份与顺序，重复声明只保留最后一次，负零载荷归正零，显式零仍为 `Some`

#### Scenario: 缩放与其他变换完整拒绝矩阵

- **WHEN** `style!` 包含空 `transform`、缩放/平移/原点函数错误大小写、`scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(1em)`、`scale(50%px)`、`scale(%50)`、`scale(50 %)`、`scale(50%%)`、`scale(1e2)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、`scale()`、`scale(1,)`、`scale(1, 2, 3)`、`rotate(10%)`、`skew(10%)`、`matrix` 百分比、函数间逗号、无空白相邻函数、9 个 transform 项，或原点 `center`、`top left`、空值、单值 `10px`、三值 `1px 2px 3px`、`calc(10%) 20px`、`1e2% 20px`、`NaN 0`、`10em 20%`、`10rem 0`、`10pt 20px`、`10vw 0%`、`10PX 20px`、`10%% 20%`、`10 % 20px`、缺失第二坐标与畸形标点
- **THEN** 编译失败，诊断包含 `transform`/`transform-origin` 与对应函数、列表或坐标语境及具体原因，不生成可执行样式、降级值、`px` 缩放回退或运行期解析代码

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
