# layout-transform-rotate-affine Specification

## REMOVED Requirements

### Requirement: style! 编译期轴函数、matrix、transform 列表与参数规则（版本 1.21）
**Reason**: `1.25` 为 `rotate` 增加 `deg`/`rad`/`grad`/`turn` 严格编译期角度单位换算，并为 `skew` 与单轴切变提供同类规则，需更新轴函数/矩阵/列表语法与诊断边界。
**Migration**: 改用下方“style! 编译期轴函数、matrix、角度单位、transform 列表与参数规则（版本 1.25）”。

### Requirement: 数值安全、确定性、兼容性与 1.21 文档证据（版本 1.21）
**Reason**: `1.25` 新增角度单位到 `f32` 度的 `f64` 中间换算、有限性/负零规则与受影响夹具迁移，需更新兼容性矩阵和文档证据。
**Migration**: 改用下方“数值安全、确定性、兼容性与 1.25 角度单位文档证据（版本 1.25）”。

## ADDED Requirements

### Requirement: style! 编译期轴函数、matrix、角度单位、transform 列表与参数规则（版本 1.25）
`style!` SHALL 在编译期按严格语法接受 1 至 8 个空白分隔的既有变换函数、四个轴函数、`skewX`/`skewY` 与 `matrix`。角度参数 MUST 为严格有限十进制紧邻严格小写 `deg`/`rad`/`grad`/`turn`，由宏用 `f64` 换算为有限 `f32` 度值并归一负零；`rotate`/`skewX`/`skewY` 恰有 1 个角度参数，`skew` 接受 1 或 2 个且可混用单位。其余平移/缩放/矩阵规则保持既有契约，非法语法 MUST 编译失败，合法单函数映射既有变体、多函数保序映射列表。

#### Scenario: 合法轴函数、角度单位、矩阵与旧函数列表精确展开

- **WHEN** `style!` 声明 `translateX(10px)`、`translateY(-4.5px)`、`scaleX(2)`、`scaleY(-0.5)`、`rotate(1rad)`、`rotate(0.5turn)`、`rotate(200grad)`、`skewX(100grad)`、`skewY(1rad)`、`matrix(1, 0, 0, 1, 10, -4.5)`、`translateX(10px) scaleY(2) matrix(1, 2, 3, 4, 5, 6) rotate(50grad) translateY(-10px)`、8 项含轴函数/角度单位/矩阵列表、显式零轴函数与单位/零矩阵及重复声明
- **THEN** 单函数展开对应既有变体，角度参数换算为有限 `f32` 度载荷且不保留单位源码身份，多函数展开有序 `TransformList`，参数负零归正零且按既有规则归一，重复声明整体替换，显式零/单位值仍为 `Some`，编译产物无运行期解析

#### Scenario: 非法轴函数、角度单位、矩阵参数与列表语法编译失败

- **WHEN** 编译错误大小写、函数名与 `(` 间空白、空/逗号/额外/尾随/双逗号参数、`rotate(10)`、`rotate(10%)`、`rotate(10 deg)`、`rotate(10DEG)`、`rotate(1e2rad)`、`rotate(calc(1rad))`、`skew(1rad, 2)`、`skewX(10)`、`skewY(10%)`、`skewY(calc(10deg))`、`translateX(10em)`、`scaleX(2px)`、`scaleY(180deg)`、`calc()`/表达式/指数、`NaN`/无穷、嵌套/畸形括号、`matrix3d`、无空白相邻函数、逗号分隔函数、额外 token 或 9 项列表
- **THEN** 编译失败，诊断包含 `transform` 与对应轴函数/角度单位/矩阵或列表分隔语境及具体原因，不生成可执行规则、降级值或运行期回退

### Requirement: 数值安全、确定性、兼容性与 1.25 角度单位文档证据（版本 1.25）
`TransformList::new` SHALL 保持空/第 9 项拒绝与既有轴函数、矩阵、缩放、平移归一规则；旋转继续执行 `(-180, 180]` 归一与特殊角规则。角度单位宏 MUST 以 `f64` 换算、检查可表示为有限 `f32`、负零归正，MUST NOT 提前改写旋转/切变归一。仿射/逆/凸交/AABB SHALL 使用 `f64` 中间精度、有限确定且无 panic。实现 SHALL 完成审查、成熟库评估、实际夹具复查和 `1.25` 文档与真实验证记录。

#### Scenario: 极端输入、重复布局与 1.24 基线回归

- **WHEN** 注入 `NaN`、无穷、极端有限角度/矩阵分量、不可表示大角度换算、0/1/2/8/9 项列表边界、零轴缩放/负行列式/奇异/极端组合、极端原点与多层含角度单位的轴函数/矩阵裁剪，连续布局两次并运行旧无变换、旧函数、百分比缩放、百分比平移/原点、轴切变、矩阵、列表与 `Clip` 基线
- **THEN** 不可表示角度与非法容量构造失败；合法场景所有公开列表元数据、仿射、多边形、AABB、裁剪与可见字段有限、按规则归一、负零归零、两次逐项一致且无 panic，等价单位写法公开值与几何一致，奇异组合不显示不可命中，1.24 基线不回归

#### Scenario: 文档准确反映 1.25 角度单位能力与剩余边界

- **WHEN** 实现完成后对照变更规格检查 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档记录 1.25 四角度单位的严格语法与 `f64` 到 `f32` 换算、到既有 `Rotate`/`Skew` 的映射、源单位身份不保留、旋转 `(-180, 180]` 归一与切变既有钳制、单轴等价、列表顺序/单一原点、元数据/显式零、精确裁剪、局部 SDF、双后端兼容、成熟库评估、实际夹具迁移结论、真实验证命令与结果，不再把 `rad`/`grad`/`turn` 列为未实现，并保留全部未实现非目标
