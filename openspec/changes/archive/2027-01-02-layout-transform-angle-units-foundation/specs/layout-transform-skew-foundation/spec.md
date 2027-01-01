# layout-transform-skew-foundation Specification

## REMOVED Requirements

### Requirement: 受限静态二维 skew、skewX/skewY、matrix 与列表公开模型及编译期契约（版本 1.20）
**Reason**: `1.25` 扩展 `skew`、`skewX`、`skewY` 的编译期角度单位为严格小写 `deg`/`rad`/`grad`/`turn` 并在宏中换算为有限 `f32` 度值，需更新合法输入、公开字段等价和拒绝矩阵。
**Migration**: 改用下方“受限静态二维 skew、skewX/skewY 角度单位、matrix 与列表公开模型及编译期契约（版本 1.25）”。

### Requirement: 1.20 回归矩阵、夹具迁移、文档证据与剩余非目标（版本 1.20）
**Reason**: `1.25` 新增角度单位换算、受影响切变夹具迁移与语言/几何/架构/蓝图/验证文档更新，需刷新回归证据和非目标边界。
**Migration**: 改用下方“1.25 回归矩阵、夹具迁移、文档证据与剩余非目标（版本 1.25）”。

## ADDED Requirements

### Requirement: 受限静态二维 skew、skewX/skewY 角度单位、matrix 与列表公开模型及编译期契约（版本 1.25）
`rgui_lang` SHALL 保持既有 `Transform::Skew`、`TransformFunction::Skew`、矩阵与列表的 `f32` 公开度字段和显式零/单位身份，不得新增单位字段、枚举变体或字符串载荷。`style!` MUST 在编译期严格校验 `skew`/`skewX`/`skewY`：有限十进制紧邻严格小写 `deg`/`rad`/`grad`/`turn`，由宏以 `f64` 换算为有限 `f32` 度值并归一负零；`skew` 接受 1 或 2 个角度并可混用单位，单轴函数恰有 1 个。非法输入 MUST 报含 `transform` 与函数语境的诊断，合法输入映射既有 `Skew`，`skewX`/`skewY` 未指定轴为 `0.0`。

#### Scenario: 合法四单位 skew、skewX/skewY 与 matrix 单函数及混合列表在编译期展开并保留显式零

- **WHEN** `style!` 声明 `skew(20deg)`、`skew(50grad)`、`skew(1rad)`、`skew(0.5turn)`、`skewX(100grad)`、`skewY(1rad)`、`matrix(1, 2, 3, 4, 5, 6)`、`skew(0turn, 0rad)`、`skewX(0grad)`、`skewY(0deg)`、`matrix(1, 0, 0, 1, 0, 0)`、`translate(10px, 0px) skewX(50grad) skew(1rad, -0.25turn) skewY(0.5turn) matrix(1, 2, 3, 4, 5, 6) rotate(30deg)`、8 项混合单位列表或同规则重复声明
- **THEN** 单函数分别展开为既有 `Transform::Skew`/`Transform::Matrix`，角度参数按 `f64` 公式换算为有限 `f32` 度值且不保留源码单位身份；`skewX(a)` 得到 `Skew { x_degrees: a, y_degrees: 0.0 }`、`skewY(b)` 得到 `Skew { x_degrees: 0.0, y_degrees: b }`；多函数展开为保持顺序的 `Transform::List` 且对应项为既有 `TransformFunction::Skew`/`Matrix`；重复声明只保留最后一次，负零归正零且参数有限，显式零/单位矩阵仍为 `Some`

#### Scenario: 非法 skew、skewX/skewY、matrix 或列表分隔在编译期失败

- **WHEN** `style!` 尝试编译 `skew(20)`、`skew(20%)`、`skew(20DEG)`、`skew(20 deg)`、`skew(1e2rad)`、`skew(calc(1rad))`、`skew(NaN deg)`、`skew(1rad, 2)`、`skew(1rad, 2turn, 3grad)`、`skewX(10)`、`skewX(10DEG)`、`skewX(10 deg)`、`skewY(10%)`、`skewY(calc(10deg))`、其他单位、错误大小写（含 `skewx`/`skewy`/`SKEWX`/`SkewX`）、`skew_X`、单轴多参数或逗号、函数名与括号间空白、`matrix3d`、空/缺失/尾随/双逗号、错误参数数量、非法函数间逗号/无空白/相邻括号、9 项列表、额外 token 或畸形括号
- **THEN** 编译失败，诊断定位到源码并包含 `transform` 与 `skew`/`skewX`/`skewY`/`matrix` 或列表分隔语境与具体原因，不生成可执行样式、降级值或运行期解析回退

### Requirement: 1.25 回归矩阵、夹具迁移、文档证据与剩余非目标（版本 1.25）
实现 SHALL 完成 `skew`/`skewX`/`skewY` 四角度单位单函数、混合列表、等价性、顺序、原点、元数据、奇异、精确裁剪命中与双后端回归，并保持 `1.24` 基线兼容。已确认变为合法的三个切变夹具及 `style_transform_skew_axis_units.rs` 中合法角度行 MUST 按实际复查迁移或拆分并同步 `.stderr`，其余非法样例继续失败。实现 SHALL 完成 ECC 审查、成熟库评估、真实命令验证与 `1.25` 文档；裸数字、`%`、错误单位/大小写/空白、`calc()`、运行期解析、新依赖、`unsafe`、JIT/GC 等仍为非目标。

#### Scenario: 1.24 基线与 1.25 角度单位切变完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端、格式/lint、metadata、diff 与目标体积检查，并回归旧 `skew`/`matrix`/列表/百分比缩放夹具和新增/迁移的角度单位夹具
- **THEN** 旧双轴/单轴 `skew`、`matrix`、列表、`Clip`、GPU uniform/storage 与像素基线不回归；新增/迁移的角度单位编译、等价性、顺序、原点、元数据、奇异、精确几何/命中与双后端测试全部通过，目标目录未超过 5 GB，实际夹具清单与仓库改动一致

#### Scenario: 文档准确记录 1.25 角度单位切变边界

- **WHEN** 核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 及迁移后的夹具
- **THEN** 文档准确说明 `skew`/`skewX`/`skewY` 的角度单位严格语法与 `f64` 到 `f32` 换算、到 `Skew` 公开度字段映射、单位源码身份不保留、存储角沿用既有有限钳制而非周期改写、`skewX`/`skewY` 与 `skew` 等价、列表/单一原点、旧字段/存在性、数值/奇异不变量、成熟库评估、夹具迁移、真实命令结果与全部剩余非目标
