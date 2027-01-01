# layout-transform-angle-units-foundation Specification

## Purpose
TBD - created by archiving change layout-transform-angle-units-foundation. Update Purpose after archive.

## Requirements

### Requirement: 受限编译期二维角度单位语法与 f64 到 f32 度换算（版本 1.25）
`style!` SHALL 以严格十进制规则编译期解析 `rotate`、`skew`、`skewX`、`skewY` 的角度参数：每个角度参数外围 ASCII 空白可忽略，数值与角度单位必须紧邻；数值接受可选单个前导 `+`/`-`、至少一位 ASCII 数字、至多一个小数点且有限的十进制数；单位只接受严格小写的 `deg`、`rad`、`grad`、`turn`。`rotate(angle)`、`skewX(angle)`、`skewY(angle)` 必须恰有 1 个角度参数，`skew(angle)` 同时设置两轴，`skew(a, b)` 分轴并允许混用四单位。单位 MUST 在宏编译期用 `f64` 按 `deg = n`、`rad = n * 180.0 / PI`、`grad = n * 0.9`、`turn = n * 360.0` 换算后转为有限 `f32` 度值，负零归 `+0.0`，换算结果不可表示为有限 `f32` 时编译失败；宏 MUST 只生成既有 `Rotate`/`Skew` 变体的 `f32` 字面量，不新增公开类型、单位身份或运行期解析。

#### Scenario: 四种单位在 rotate 与双轴/单轴 skew 中编译期精确展开

- **WHEN** `style!` 使用 `rotate(180deg)`、`rotate(1rad)`、`rotate(0.5turn)`、`rotate(200grad)`、`rotate(+1rad)`、`rotate(-0.25turn)`、`rotate(-0deg)`、`skew(20deg, 0.5turn)`、`skew(1rad, 50grad)`、`skewX(100grad)`、`skewY(1rad)`、带合法外围 ASCII 空白的参数，以及 1、2、8 项含上述写法的有序列表
- **THEN** 编译通过，四单位按上式以 `f64` 换算并转为有限 `f32` 度值，`deg` 保持原值，`grad` 使用 `n * 0.9`，`turn` 使用 `n * 360.0`，`rad` 使用 `n * 180.0 / PI`；单函数展开为既有 `Transform::Rotate`/`Transform::Skew`，`skewX(a)` 的 y 与 `skewY(b)` 的 x 精确为 `0.0`，列表中各项展开为对应既有 `TransformFunction` 且顺序不变，负零归 `+0.0`

#### Scenario: 非法角度单位、数值、参数数量与相邻函数在编译期拒绝

- **WHEN** `style!` 尝试编译 `rotate(10)`、`rotate(10%)`、`rotate(10DEG)`、`rotate(10Rad)`、`rotate(10 rad)`、`rotate(10px)`、`rotate(1e2rad)`、`rotate(calc(1rad))`、`rotate(NaN deg)`、`rotate(infrad)`、`rotate()`、`rotate(1rad, 2rad)`、`rotate(1rad,)`、`rotate(1radrad)`、`skew(10)`、`skew(1rad, 2)``、`skew(1rad, 2turn, 3grad)`、`skewX(10)`、`skewX(10DEG)`、`skewX(10 deg)`、`skewY(10%)`、`skewY(calc(10deg))`、嵌套括号、错误函数大小写、函数名与 `(` 间空白、函数间无 ASCII 空白、函数间逗号、额外 token 或第 9 项，以及 `scale(1rad)`、`scaleX(180deg)`、`scaleY(0.5turn)`、`translateX(1rad)`、`matrix(1, 0, 0, 1, 1rad, 0)` 与 `transform-origin: 1rad 0turn`
- **THEN** 编译失败，诊断定位源码并含 `transform`/`transform-origin` 与对应 `rotate`/`skew`/`skewX`/`skewY`/缩放/平移/矩阵/原点或列表语境及具体原因，不生成可执行样式、降级值、裸数字度回退或运行期解析代码

### Requirement: 公开 f32 度模型兼容与四单位等价源码的度载荷（版本 1.25）
`rgui_lang` SHALL 保持公开 `Transform::Rotate`/`Skew` 与 `TransformFunction` 的既有 `f32` 度字段、派生、`Style` 级联和 `TransformList` 1 至 8 项容量/顺序不变，MUST NOT 新增角度单位类型、字段、字符串载荷或枚举变体。角度单位 MUST 仅在宏编译期换算为有限 `f32` 度值，使规格列明的等价值产生相同公开 `Style` 与 `transform_list`，源码单位身份不保留；显式零/单位角度仍保留 `Some` 身份。

#### Scenario: 四单位及等价度数产生一致公开 Style 与列表元数据

- **WHEN** 分别编译并比较 `rotate(180deg)` 与 `rotate(0.5turn)`、`rotate(180deg)` 与 `rotate(200grad)`、`rotate(3.141592653589793rad)` 与 `rotate(180deg)`、`skew(50grad)` 与 `skew(45deg)`、`skewX(100grad)` 与 `skewX(90deg)`、`skewY(0.5turn)` 与 `skewY(180deg)`、双轴混合单位 `skew(1rad, 0.5turn)` 与等价度数，以及 1、2、8 项混合单位列表
- **THEN** 每组明确等价写法拥有逐字段相同的 `f32` 度载荷、`Transform`/`TransformFunction` 与 `transform_list`，不存在单位身份字段；`rotate` 的公开归一结果与等价度数一致，`skewX`/`skewY` 未指定轴精确为 `0.0`，列表保持输入顺序与全部显式项

#### Scenario: 重复声明、显式零与程序化 API 无迁移

- **WHEN** `style!` 先声明一种角度单位的变换再以另一单位或反序覆盖，并编译 `rotate(0turn)`、`rotate(1turn)`、`skew(0grad, 0turn)`、`skewX(360deg)`、`skewY(0rad)` 等显式值；同时通过程序化 `Transform::Rotate`/`Skew` 构造公开 `Style`
- **THEN** 重复声明只保留最后一次且整体替换，显式零/整周旋转与单位切变保留 `Some` 及显式列表项，程序化调用点无需修改公开字段类型或新增转换分支

### Requirement: 旋转与切变各自的既有归一、数值安全与异常降级（版本 1.25）
宏 SHALL 只执行严格语法校验、`f64` 单位换算、有限可表示检查与负零归正零，MUST NOT 提前执行旋转周期归一或切变存储角钳制。`rotate` MUST 继续使用既有 `(-180, 180]` 角度归一与特殊角规则；`skew`、`skewX`、`skewY` 的公开存储角 MUST 继续使用既有有限钳制、非有限回退与负零归一，不改为周期存储。`Affine2D::skew_degrees` MUST 保持既有 `f64` 中间计算、周期角 `[0,180)` 与 `0/45/135/90deg` 特殊规则；单位换算不得改变 `skewX(a) == skew(a, 0)` 与 `skewY(b) == skew(0, b)` 语义。组合后行列式为零、接近相对奇异阈值、映射溢出、非有限或退化时，节点 MUST 公开有限确定几何、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中，重复布局与命中结果一致且无 panic。

#### Scenario: 旋转周期归一、切变存储角与特殊角保持既有规则

- **WHEN** 编译并布局 `rotate(1turn)`、`rotate(0.5turn)`、`rotate(-0.25turn)`、`rotate(2turn)`、`rotate(180deg)`、`rotate(-180deg)`、`rotate(0rad)`、`rotate(-0rad)`、`skew(45deg)`、`skew(50grad)`、`skew(-1turn)`、`skew(90deg, 0deg)`、`skew(135deg, 0deg)`，并构造程序化非有限与极端有限旋转/切变载荷
- **THEN** `rotate` 宏输出先换算为有限度值再由既有归一置入 `(-180, 180]` 并保持特殊角结果；`skew` 不按周期改写公开存储角而保持既有钳制/非有限回退/负零归正，`Affine2D::skew_degrees` 对周期角与 `0/45/135/90deg` 继续输出既有精确/有限矩阵，所有结果无 panic

#### Scenario: 单位换算极端值、不可表示与奇异组合安全退化

- **WHEN** 编译极端有限角度并尝试不可表示的大 `turn`/`grad`/`rad` 值，布局 `skew(45deg, 45deg)`、`skew(50grad, 50grad)`、`skewX(30deg) skewY(60deg)`、`rotate(90deg) skewX(45deg)`、零缩放/奇异矩阵/列表组合及不可逆祖先，并连续布局与命中两次
- **THEN** 不可表示或换算后非有限的宏输入编译失败；合法极端有限输入遵循既有布局归一，奇异或映射溢出节点的公开元数据/仿射/AABB/裁剪有限确定、`inverse()` 为 `None`、`visible = false`、显示跳过且不可命中，两次结果逐项一致且无 panic

### Requirement: 列表、原点、祖先传播与精确几何/裁剪/显示命中不回归（版本 1.25）
角度单位换算后的 `Rotate`/`Skew` 载荷 MUST 作为既有 `TransformFunction` 普通项参与 1 至 8 项列表，保持 `F1 ∘ ... ∘ Fn`、整表单次 `T(origin) ∘ M ∘ T(-origin)`、单 `Translate` 直接路径与祖先 `parent ∘ own`；单位写法变化 MUST NOT 改变正常流、布局、滚动、粘性或包含块输入。非奇异结果 SHALL 复用既有精确几何、裁剪、可见性、显示命中、局部 SDF 与 CPU/GPU 统一显示契约，不得新增后端字段、分支或 shader 布局。

#### Scenario: 混合单位列表、原点与祖先传播与等价度数一致

- **WHEN** 比较 `rotate(1rad) skewX(50grad) translate(10px, 0px)` 与等价度数、反序列表及含四单位的 8 项混合列表，分别使用缺省、像素、百分比与混合 `transform-origin`，并置于旋转/切变/非均匀缩放/矩阵祖先下
- **THEN** 每组等价单位的公开 `transform_list`、`local_to_final`、精确多边形与裁剪逐项一致，不同顺序符合各自 `F1 ∘ ... ∘ Fn` 且最右先作用，整表原点仅应用一次，祖先传播为 `parent ∘ own`，布局、滚动、粘性与包含块输入不变

#### Scenario: 精确裁剪、命中、局部 SDF 与 CPU/GPU 一致

- **WHEN** 对四单位旋转/切变、单轴切变、混合列表及其裁剪祖先查询变形 AABB 角外点、裁剪边界内外点与逆仿射后的本地边框盒边界点，并将含角度单位变换、精确 `Clip`、圆角/描边与不可逆命令的同一 `DisplayList` 分别交给 CPU、GPU 和无窗口命中重放
- **THEN** 精确多边形/裁剪交集与等价度数一致，AABB 仅保守且角外不误命中，仅精确裁剪内且反仿射后位于本地边框盒的点可命中，圆角/描边随最终仿射变形；CPU/GPU 在既有容差内一致，交互目标与显示顺序相同，不可逆命令无可见输出且不可命中，GPU 不可用时保持显式 `GpuUnavailable` 语义

### Requirement: 夹具迁移、成熟库边界与 1.25 验证文档（版本 1.25）
实现 MUST 按本规格复查并迁移确认变为合法的角度单位 UI 夹具，保留裸数字、`%`、其他单位、错误大小写/空白、`calc()`、表达式、非有限、空/多参数、畸形括号/标点、列表错误及缩放/平移/矩阵/原点角度单位继续失败；MUST 在 OpenSpec 设计中保留成熟库候选评估与自研理由，MUST NOT 新增第三方依赖、`unsafe`、运行期 CSS/几何解析器、JIT 或 tracing GC。实现后 MUST 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.25`，并只记录实际迁移的夹具、真实命令和真实退出结果。

#### Scenario: 已确认冲突夹具迁移且其余拒绝矩阵保留

- **WHEN** 复查并运行 `rgui-lang` UI compile-fail/compile-pass 套件，核对 `style_transform_rotate_rad.rs`、`style_transform_rotate_turn.rs`、`style_transform_skew_rad.rs`、`style_transform_skew_turn.rs`、`style_transform_skew_grad.rs`、`style_transform_skew_axis_units.rs` 中确认变为合法的角度单位行，以及保留的 `skewX(10)`、`skewX(10DEG)`、`skewX(10 deg)`、`skewY(10%)`、`skewY(calc(10deg))`、非法语法与其他函数单位夹具
- **THEN** 已变为合法的角度单位行从失败断言迁移或拆分为通过用例并同步 `.stderr`，仍非法的单位/数值/语法与缩放/平移/矩阵/原点拒绝矩阵继续失败且诊断保持 `transform` 语境；迁移清单与仓库实际改动一致，不虚构迁移

#### Scenario: 文档、成熟库评估与真实验证证据一致

- **WHEN** 核对设计中的成熟库评估与选择自研理由、`1.25` 语言/布局/架构/蓝图/验证文档，以及 OpenSpec 严格校验、格式、Clippy、workspace 测试、`rgui-workspace-checks`、垂直切面双后端、metadata、`git diff --check` 与目标体积检查记录
- **THEN** 文档准确记录 `rotate`/`skew`/`skewX`/`skewY` 仅接受有限十进制紧邻严格小写 `deg`/`rad`/`grad`/`turn`、`f64` 到有限 `f32` 换算、公开 `f32` 度模型不变且不保留源码单位身份、旋转 `(-180, 180]` 归一与切变既有钳制、单轴等价、列表/原点/祖先、精确几何/命中/CPU+GPU、实际夹具迁移和全部剩余非目标，命令结果与真实退出码一致且不存在把未运行或不可用检查宣称通过的内容
