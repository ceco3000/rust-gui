# compile-time-language Specification

## REMOVED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.24）
**Reason**: `1.25` 扩展 `rotate`/`skew`/`skewX`/`skewY` 的受限角度单位语法并在宏编译期换算为既有 `f32` 度值，需更新编译期展开、公开值等价与依赖边界描述。
**Migration**: 改用下方“宏编译期转换、Rust 所有权与依赖边界（版本 1.25）”。

### Requirement: `view!` HTML 静态子集与 1.24 百分比缩放透明传递（版本 1.24）
**Reason**: `view!` 透明传递的 `Style` 将包含由 `style!` 编译期换算后的角度单位既有 `f32` 度载荷，并继续保留百分比缩放、平移/原点 `Length` 身份、显式零与列表顺序。
**Migration**: 改用下方“`view!` HTML 静态子集与 1.25 角度单位透明传递（版本 1.25）”。

### Requirement: `script!` JS 静态行为子集与 1.24 缩放与原点状态驱动（版本 1.24）
**Reason**: 脚本驱动的布局修订需覆盖角度单位换算后的 `Transform::Rotate`/`Skew` 与 `TransformFunction` 状态及混合单位列表，同时继续禁止运行期解析。
**Migration**: 改用下方“`script!` JS 静态行为子集与 1.25 角度单位状态驱动（版本 1.25）”。

### Requirement: 编译期诊断可测试与 1.24 百分比缩放拒绝矩阵（版本 1.24）
**Reason**: `1.25` 将 `deg`/`rad`/`grad`/`turn` 纳入 `rotate`/`skew`/`skewX`/`skewY` 合法角度语法，必须更新诊断矩阵并记录实际 UI 夹具迁移，同时保持裸数字、百分比、错误单位/大小写/空白及其他函数角度单位失败。
**Migration**: 改用下方“编译期诊断可测试与 1.25 角度单位拒绝矩阵（版本 1.25）”。

### Requirement: `style!` CSS 静态子集、百分比平移/原点与受限百分比缩放映射（版本 1.24）
**Reason**: `style!` 在保留百分比平移/原点与百分比缩放映射的同时，新增四个角度单位的编译期换算并映射既有旋转/切变 `f32` 度字段；需更新静态子集映射说明。
**Migration**: 改用下方“`style!` CSS 静态子集、受限角度单位与既有变换映射（版本 1.25）”。

## ADDED Requirements

### Requirement: 宏编译期转换、Rust 所有权与依赖边界（版本 1.25）
系统 SHALL 用 Rust 过程宏把 `view!`、`style!`、`script!` 展开为强类型 Rust 代码，不运行期解析 HTML/CSS/JS 或变换/原点/角度单位字符串，不使用解释器、JIT、tracing GC 或外部 VM；状态由 Rust 所有权管理。`rotate`/`skew`/`skewX`/`skewY` 的角度单位 MUST 由 `style!` 在编译期用 `f64` 换算为既有 `Transform::Rotate`/`Skew` 与 `TransformFunction::Rotate`/`Skew` 的有限 `f32` 度字面量；百分比缩放与平移/原点既有展开规则 MUST 保持，MUST NOT 新增 `Angle`/`AngleUnit`、单位字段、字符串载荷、缩放枚举、运行期依赖或运行期解析器；`unsafe_code = "deny"` 保持不变。

#### Scenario: 含角度单位、百分比缩放、平移与原点的宏输入在编译期展开

- **WHEN** 编译使用 `view!`、`style!`（含四个角度单位的 `rotate`/`skew`/`skewX`/`skewY`、混合单位列表、`scale(50%)`、`translate(10%, 20%)`、px/% 平移、`transform-origin: 10% 20px` 与显式零）和 `script!` 的组件
- **THEN** 全部语法输入在编译期展开为普通 Rust 表达式、结构或闭包；角度单位只生成既有 `Rotate`/`Skew` 变体中的有限 `f32` 度值，缩放只生成既有 `Scale` 变体的有限 `f32` 比例，平移/原点保持既有 `Length` 身份，最终二进制不包含源码/角度单位/矩阵/变换/原点字符串解析器、解释器、脚本引擎、JIT、tracing GC 或外部 VM

#### Scenario: 依赖边界与状态所有权审计

- **WHEN** 检查 `rgui-macros`、`rgui-lang`、组件与应用包的依赖图和运行期 API
- **THEN** 解析工具只存在于宏编译期依赖；`1.25` 角度单位能力未新增公开角度类型、单位字段、枚举变体或第三方依赖，角度单位不产生字符串载荷；运行期不存在 HTML/CSS/JS 或角度单位解析器、解释器、脚本引擎、动态执行器、JIT、tracing GC 或外部 VM，生成状态由普通 Rust 所有权管理

### Requirement: `view!` HTML 静态子集与 1.25 角度单位透明传递（版本 1.25）
系统 SHALL 提供 `view!` 宏，把文档约束的标签、属性、嵌套子节点、事件属性与 Rust 表达式插槽展开为原生 Rust 视图构建调用。节点携带的 `Style` SHALL 透明包含既有变换、由 `style!` 编译期换算后的 `f32` 旋转/切变度值、百分比缩放、`Length` 平移、完整 `TransformList` 顺序、`Style.transform_origin: Option<TransformOrigin>`、覆盖投影与受限属性，MUST NOT 在视图层重新解析、改写、二次归一化、折叠或按单位分组变换列表。

#### Scenario: view 节点透明传递角度单位展开后的 Style

- **WHEN** `view!` 节点附带 `style!` 生成的 `rotate(1rad) skewX(50grad) scale(50%)`、`skew(0.5turn, 200grad)`、混合单位 8 项列表、显式零与 `transform-origin: 10% 20px`
- **THEN** 视图节点获得同一 `Style` 值与完整 `TransformList`，旋转/切变字段为宏编译期换算后的 `f32` 度值且不保留角度单位字符串，`Scale` 比例与 `Length` 单位身份保留，显式零和列表顺序不变，`view!` 不执行任何运行期解析或单位转换

### Requirement: `script!` JS 静态行为子集与 1.25 角度单位状态驱动（版本 1.25）
系统 SHALL 提供受限 `script!` 宏，把支持的 JS 静态行为子集展开为 Rust 状态更新与布局修订，不引入运行期脚本解析器或动态执行。由任意合法角度单位写法的 `style!` 生成的 `Transform::Rotate`/`Skew` 与混合列表状态 SHALL 可被脚本状态驱动切换、重新布局与交互命中，单位换算只在编译期发生，运行期状态只保存既有 `f32` 度载荷与变换列表。

#### Scenario: 脚本切换不同角度单位的变换状态并触发布局修订

- **WHEN** 组件声明由 `rotate(0.5turn)`、`rotate(1rad)`、`skewX(100grad)`、`skewY(0.5turn)` 及混合单位列表生成的多个 `Style` 状态，并由 `script!` 状态切换触发重新布局
- **THEN** 状态切换只传递既有强类型 `Style`/`TransformList`，重新布局产出对应度值归一后的几何与命中结果，脚本不解析角度单位字符串，不新增运行期依赖、解释器、JIT 或 GC，显式零/整周值与列表顺序保持

### Requirement: 编译期诊断可测试与 1.25 角度单位拒绝矩阵（版本 1.25）
系统 SHALL 提供三类宏的 compile-pass/compile-fail 诊断测试；诊断 MUST 定位源码并含 `transform`/`transform-origin` 与对应 `rotate`/`skew`/`skewX`/`skewY`/缩放/平移/矩阵/原点、列表或坐标语境，非法输入 MUST NOT 生成降级样式、部分代码或运行期解析回退。实现 MUST 迁移确认变为合法的角度单位 UI 夹具与对应 `.stderr`，并保持非法角度、其他函数角度单位及既有百分比缩放拒绝矩阵继续失败。

#### Scenario: 运行宏诊断测试套件

- **WHEN** 运行 `rgui-macros` 与 `rgui-lang` 的 compile-fail/compile-pass 测试
- **THEN** 四个角度单位的单函数、双轴/单轴切变、负号、外围空白、负零与 1/2/8 项混合单位列表编译通过；裸数字、`%`、错误单位、大小写错误、数值与单位间空白、`calc()`、表达式、指数、`NaN`/无穷、空/多参数、尾随/双逗号、缺失/畸形括号、函数名与括号间空白、相邻函数无空白、函数间逗号、额外 token、第 9 项、`scale`/平移/矩阵/原点角度单位，以及既有非法百分比缩放/平移/原点按预期失败并保持对应语境

#### Scenario: 错误不生成可执行样式

- **WHEN** 编译含非法角度单位/数值/参数、`scale` 等函数角度单位、其他非法变换参数、列表分隔或原点声明的 `style!`
- **THEN** 编译器拒绝该规则，不生成降级样式、运行期解析回退、部分可执行代码或不完整布局节点

### Requirement: `style!` CSS 静态子集、受限角度单位与既有变换映射（版本 1.25）
`style!` SHALL 编译期展开静态选择器与受限 `transform`/`transform-origin`：`rotate`、`skew`、`skewX`、`skewY` MUST 接受有限十进制数紧邻严格小写 `deg`/`rad`/`grad`/`turn`，按 `f64` 中间精度换算为有限 `f32` 度值映射既有 `Rotate`/`Skew` 变体；`rotate`/`skewX`/`skewY` 恰有 1 个角度参数，`skew` 接受 1 或 2 个且两轴可混用四单位，未指定轴为 `0.0`。`translate`/轴函数 MUST 保持像素、`%` 及按轴混合；`scale` MUST 保持无单位/紧邻 `%` 的受限比例映射；`matrix` MUST 继续保持六个有限十进制参数。单函数映射既有变体，多函数保序映射 `Transform::List`，角度单位 MUST NOT 保留源码身份，重复声明整体替换，显式零保持 `Some`。

#### Scenario: 合法角度单位、百分比缩放、平移、原点、混合坐标与列表编译期展开

- **WHEN** 使用 `rotate(180deg)`、`rotate(1rad)`、`rotate(0.5turn)`、`skew(1rad, 50grad)`、`skewX(100grad)`、`skewY(0.5turn)`、混合单位 8 项列表、`scale(50%, 2)`、`scaleY(-100%)`、`translate(10%, 20%)`、`matrix(1, 0, 0, 1, 10, -4.5)` 及 `transform-origin: 10% 20px`、重复声明与负零
- **THEN** 角度单位按 `deg`/`rad`/`grad`/`turn` 公式在编译期换算为有限 `f32` 度载荷并展开为既有旋转/切变变体，未指定切变轴为 `0.0`，角度单位与等价值公开字段一致且不保留单位身份；百分比缩放、平移与原点继续映射既有 `f32` 比例与 `Length` 身份，列表保持顺序，重复声明只保留最后一次，负零归正零，显式零仍为 `Some`

#### Scenario: 角度单位与其他变换完整拒绝矩阵

- **WHEN** `style!` 包含裸数字角度、角度 `%`、`px`/`em`/`rem`/`pt` 角度单位、错误大小写、数值与单位空白、`calc()`、表达式、指数、非有限角度、空/多/尾随逗号参数、嵌套/畸形括号、错误函数大小写、函数名与 `(` 间空白、函数间逗号、无空白相邻函数、9 个项，以及 `scale(1rad)`、`translateX(1rad)`、`matrix` 角度单位或其他既有非法缩放/平移/原点声明
- **THEN** 编译失败，诊断包含 `transform`/`transform-origin` 与对应函数、列表或坐标语境及具体原因，不生成可执行样式、降级值、裸数字或运行期解析回退代码

#### Scenario: 拒绝其他非法样式

- **WHEN** `style!` 包含未知属性、非法定位/overflow/Clip 边距值、未支持选择器或语法错误
- **THEN** 编译失败，诊断指出对应选择器或声明位置
