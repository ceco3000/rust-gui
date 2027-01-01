# layout-transform-skew-axis-foundation Specification

## REMOVED Requirements

### Requirement: 受限编译期 skewX/skewY 单轴语法与既有模型映射（版本 1.20）
**Reason**: `1.25` 将 `skewX`/`skewY` 的合法角度单位从仅 `deg` 扩展为严格小写 `deg`/`rad`/`grad`/`turn` 并在宏编译期换算为有限 `f32` 度值，需更新语法、换算与拒绝矩阵。
**Migration**: 改用下方“受限编译期 skewX/skewY 单轴角度单位语法与既有模型映射（版本 1.25）”。

### Requirement: 1.20 回归矩阵、夹具迁移、文档证据与非目标（版本 1.20）
**Reason**: `1.25` 新增单轴切变角度单位换算、确认冲突夹具迁移和文档证据更新，需替换回归与文档要求。
**Migration**: 改用下方“1.25 回归矩阵、夹具迁移、文档证据与非目标（版本 1.25）”。

## ADDED Requirements

### Requirement: 受限编译期 skewX/skewY 单轴角度单位语法与既有模型映射（版本 1.25）
`style!` SHALL 在编译期大小写敏感地解析 `skewX(<angle><unit>)` 与 `skewY(<angle><unit>)`：函数名 MUST 精确小写且紧邻 `(`，恰有 1 个无逗号角度参数；数值仅允许可选单个 `+`/`-`、至少一位 ASCII 数字、至多一个小数点且有限，单位 MUST 紧邻数值且只接受严格小写 `deg`、`rad`、`grad`、`turn`。宏 MUST 用 `f64` 按 `deg = n`、`rad = n * 180.0 / PI`、`grad = n * 0.9`、`turn = n * 360.0` 换算，转为有限可表示的 `f32` 度值并将负零归 `+0.0`，不可表示则编译失败。两者 MUST 可作为单函数或 1 至 8 项列表普通项，重复声明整体替换；`skewX(a)`/`skewY(b)` SHALL 展开为既有 `Transform::Skew`/`TransformFunction::Skew`，未指定轴为 `0.0`，MUST NOT 新增变体、字段、单位身份或运行期解析器。

#### Scenario: 合法四单位 skewX/skewY 单函数与混合列表在编译期展开

- **WHEN** `style!` 声明 `skewX(20deg)`、`skewX(100grad)`、`skewY(1rad)`、`skewY(0.5turn)`、`skewX( 50grad )`、`skewY(-0.0rad)`、`skewX(0deg)`、`skewX(50grad) skewY(0.5turn)`、`skewX`/`skewY` 位于首/中/尾且与 `translate`/`scale`/`rotate`/`skew`/`matrix` 混合的 2 至 8 项列表，以及同规则重复声明
- **THEN** 单独 `skewX`/`skewY` 展开为对应既有 `Transform::Skew` 且未指定轴为 `0.0`，四单位按公式换算为有限 `f32` 度值且不保留单位源码身份，多函数展开为保序 `Transform::List` 且各项为既有 `TransformFunction`（含对应 `Skew` 字段），负零归正零，重复声明只保留最后一次，显式零仍保持 `Some`，编译产物无运行期字符串解析器

#### Scenario: 非法 skewX/skewY 角度单位与语法在编译期失败

- **WHEN** `style!` 尝试编译 `skewx`/`skewy`/`SKEWX`/`SkewX`/`SkewY`、`skew_X`、`skewX`/`skewY` 缺参数、多于 1 个参数、空项、尾随/双逗号、裸数字、`10DEG`、`10Rad`、`10RAD`、数值与单位间空白、`10 %`、`10px`、`calc()`/表达式/嵌套括号、`1e2rad`、`NaN`/`infinity`、缺失/多余括号、函数间逗号、无空白相邻函数、额外 token 或第 9 项，以及 `scaleX(180deg)`/`scaleY(0.5turn)`/`translateX(1rad)`
- **THEN** 编译失败，诊断定位源码并包含 `transform` 与 `skewX`/`skewY` 或列表分隔语境及具体原因，不生成可执行样式、降级值、部分 AST 或运行期解析回退

### Requirement: 1.25 回归矩阵、夹具迁移、文档证据与非目标（版本 1.25）
实现 SHALL 完成 `skewX`/`skewY` 四角度单位与等价 `skew` 语义、列表、原点、奇异、精确几何命中及双后端回归，并保持 `1.24` 基线兼容。`style_transform_skew_axis_units.rs` 中确认变为合法的角度行 MUST 按实际复查迁移或拆分并同步 `.stderr`，其余非法样例继续失败。实现 SHALL 完成 ECC 审查、成熟库评估、真实命令验证及 `1.25` 文档；裸数字、`%`、错误单位/大小写/空白、`calc()`、运行期解析、新依赖、`unsafe`、JIT 与 GC 继续排除。

#### Scenario: 1.24 基线与 1.25 单轴切变角度单位完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端、格式/lint、metadata、diff 与目标体积检查，并回归旧 `skew`/`skewX`/`skewY`/`matrix`/列表夹具和新增/迁移的角度单位夹具
- **THEN** 旧单/双轴 `skew`、`matrix`、列表、`Clip`、GPU uniform/storage 与像素基线不回归；四单位编译、换算、别名等价、顺序、原点、元数据、奇异、精确几何/命中与双后端测试全部通过，目标目录未超过 5 GB，实际夹具清单与仓库改动一致

#### Scenario: 文档准确记录 1.25 单轴切变角度单位边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 及迁移后的失效夹具
- **THEN** 文档准确说明 `skewX`/`skewY` 的角度单位严格语法与 `f64` 到 `f32` 换算、与 `skew` 等价、未指定轴为 `0.0`、不保留单位源码身份、列表/单一原点、旧字段/存在性、存储角沿用既有有限钳制与 `Affine2D::skew_degrees` 周期规则、数值/奇异不变量、成熟库评估、实际夹具迁移、真实命令结果与全部剩余非目标
