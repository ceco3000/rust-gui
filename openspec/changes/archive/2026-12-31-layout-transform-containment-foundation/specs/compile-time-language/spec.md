## REMOVED Requirements

### Requirement: `style!` 支持 CSS 风格静态子集
**Reason**: 版本 `1.14` 不增加新的 transform 语法，但需要明确编译期生成的 `Some(Transform::Translate { .. })`（包括显式零平移）是有效 transform 的存在性依据，并参与包含块与层叠上下文判定。
**Migration**: 改用下方“`style!` 支持 CSS 风格静态子集及 1.14 有效 transform 映射”。

## ADDED Requirements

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
