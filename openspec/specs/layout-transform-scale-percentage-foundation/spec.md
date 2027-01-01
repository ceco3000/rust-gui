# layout-transform-scale-percentage-foundation Specification

## Purpose

TBD

## Requirements


### Requirement: 受限编译期百分比缩放语法与 f64 到 f32 比例折算（版本 1.24）
`style!` SHALL 以严格十进制规则编译期解析 `scale`、`scaleX`、`scaleY` 参数：每个参数外围 ASCII 空白可忽略，数值与后缀必须紧邻；接受可选单个前导 `+`/`-`、至少一位 ASCII 数字、至多一个小数点且有限的十进制无单位值，或同一十进制点数紧邻小写 `%` 的百分比。`scale(a)` 同时设置两轴，`scale(a, b)` 分轴并允许混用无单位与百分比；`scaleX(a)` 固定 y 为 `1.0`，`scaleY(b)` 固定 x 为 `1.0`。百分比 MUST 在宏编译期以 `f64` 执行 `percent / 100.0` 后转为有限 `f32`，负零归 `+0.0`；宏 MUST 只生成既有 `Scale` 变体的 `f32` 字面量，不提前钳制，不新增公开类型或运行期解析。

#### Scenario: 合法百分比、无单位、混合与列表参数在编译期精确折算

- **WHEN** `style!` 使用 `scale(50%)`、`scale(-12.5%)`、`scale(+0.5)`、`scale(50%, 2)`、`scale(2, -25%)`、`scale(50%, 150%)`、`scaleX(50%)`、`scaleY(-100%)`、`scale(-0%)`、带合法外围 ASCII 空白的参数，以及 1、2、8 项含上述写法的有序列表
- **THEN** 编译通过，`scale(50%)` 展开为 `x = 0.5_f32, y = 0.5_f32`，`scale(50%, 2)` 展开为 `(0.5, 2)`，`scale(2, -25%)` 展开为 `(2, -0.25)`，`scale(50%, 150%)` 展开为 `(0.5, 1.5)`，`scaleX(50%)` 展开为 `(0.5, 1.0)`，`scaleY(-100%)` 展开为 `(1.0, -1.0)`，`scale(-0%)` 两轴归为 `+0.0`，全部载荷有限且列表保持顺序

#### Scenario: 非法单位、畸形百分比、数值、参数数量与相邻函数在编译期拒绝

- **WHEN** `style!` 尝试编译 `scale(1px)`、`scaleX(2px)`、`scaleY(50px)`、`scale(1em)`、`scale(50%px)`、`scale(%50)`、`scale(50 %)`、`scale(50 % )`、`scale(50%%)`、`scale(1e2)`、`scale(1e2%)`、`scale(calc(50%))`、`scale(NaN)`、`scale(inf)`、`scale()`、`scale(1,)`、`scale(1, 2, 3)`、`scaleX(1, 2)`、`scaleY()`、错误大小写函数或 `%` 以外的单位、嵌套括号、函数间无 ASCII 空白、错误列表分隔或第 9 项，以及 `rotate(10%)`、`skew(10%)`、`skewX(50%)`、`skewY(50%)`、`matrix` 百分比参数
- **THEN** 编译失败，诊断定位源码并包含 `transform` 与对应 `scale`/`scaleX`/`scaleY` 或其他函数语境及具体原因，不生成可执行样式、降级值、仅 `px` 缩放回退或运行期解析代码

### Requirement: 公开 f32 缩放兼容与百分比等价无单位值的源码身份取舍（版本 1.24）
`rgui_lang` SHALL 保持公开 `Transform::Scale { x: f32, y: f32 }`、`TransformFunction::Scale { x: f32, y: f32 }` 及其派生、`Style` 级联、独立最后声明覆盖和 `TransformList` 1 至 8 项容量与顺序不变，MUST NOT 新增 `ScaleValue`、百分比缩放枚举变体、`Length` 缩放坐标或重复公开类型。百分比缩放 MUST 在宏编译期折算为与等价值相同的 `f32` 比例：`scale(50%)` 与 `scale(0.5)`、`scaleX(50%)` 与 `scaleX(0.5)`、`scaleY(-100%)` 与 `scaleY(-1)` 的公开 `Style.transform`、`TransformFunction` 与 `transform_list` MUST 完全相等；源码 `%` 与无单位词法身份明确不保留。`scale(100%)`、`scale(0%)` 等显式值 MUST 保留 `Some` 变换身份，不折叠为缺省。

#### Scenario: 百分比与等价值公开字段完全一致且显式身份保留

- **WHEN** 分别编译并比较 `scale(50%)` 与 `scale(0.5)`、`scaleX(50%)` 与 `scaleX(0.5)`、`scaleY(-100%)` 与 `scaleY(-1)`、双轴混合 `scale(50%, 2)` 与 `scale(0.5, 2)`，以及 `scale(100%)`、`scale(0%)`、`scaleX(1)`、`scaleY(0)` 的公开 `Style` 与布局列表元数据
- **THEN** 每组等价值拥有逐字段相同的 `f32` 载荷、`Transform`/`TransformFunction` 与 `transform_list`，不存在源码 `%` 身份字段；`scale(100%)` 与 `scale(0%)` 仍为 `Some`，单位缩放保持存在性，零轴缩放保持显式奇异身份

#### Scenario: 重复声明、列表顺序与程序化 API 无迁移

- **WHEN** `style!` 先声明一个百分比缩放再以无单位缩放或反序覆盖，并编译 1、2、8 项含百分比缩放的混合列表；同时通过程序化 `Transform::Scale` / `TransformFunction::Scale` 构造公开 `Style`
- **THEN** 重复声明只保留最后一次且整体替换，列表保持 1 至 8 项容量限制与函数顺序，程序化调用点无需修改公开字段类型或新增转换分支

### Requirement: 归一顺序、显式零与数值安全（版本 1.24）
宏 SHALL 仅负责语法校验、无量纲比例折算与负零归正零，MUST NOT 提前执行缩放上限钳制；布局 SHALL 继续由既有 `normalize_transform_scale_component` 与 `TransformList::new` 逐轴将有限分量钳制到 `±1_000_000.0`、将非有限程序化值回退为 `1.0` 并将负零归为 `+0.0`。因此 `scale(p%)` 与 `scale(p / 100)` MUST 在宏输出和公开 `Style` 中一致并在布局归一阶段遵循同一顺序。所有公开缩放载荷、最终仿射、多边形、裁剪与命中结果 MUST 保持有限、确定、无 panic，负值 MUST 保持反射行列式，零值 MUST 保持奇异身份。

#### Scenario: 百分比与无单位值先等价展开再执行同一布局归一

- **WHEN** 比较 `scale(500000000%)` 与 `scale(5000000)`、`scale(-0%)` 与 `scale(0)`、`scale(-50%)` 与 `scale(-0.5)`，并通过程序化 API 注入 `NaN`、正负无穷、正负 `f32::MAX` 与负零缩放分量
- **THEN** 宏输出与公开 `Style` 中等价值逐字段相等，有限超限分量在布局中统一钳制到 `±1_000_000.0`，程序化非有限分量逐轴回退到 `1.0`，全部负零归为 `+0.0`；负百分比保持负行列式反射，`0%` 与程序化零保持奇异，结果有限且无 panic

#### Scenario: 超出 f32 有限字面量范围的源码仍被编译期拒绝

- **WHEN** `style!` 使用指数记号或具有有限十进制形状但折算后无法表示为有限 `f32` 的缩放百分比或数值
- **THEN** 宏在编译期拒绝该参数并报告非法数值或非有限值，不生成被截断为 0、无穷或回退值的可执行样式

### Requirement: 单次原点、列表、祖先组合与未缩放布局隔离（版本 1.24）
百分比缩放折算后 MUST 直接复用既有最终仿射路径：单个 `Scale` 与完整列表仅应用一次 `M_own = T(origin) ∘ M ∘ T(-origin)`，列表保持 `F1 ∘ ... ∘ Fn`，单个 `Translate` 保持不受原点影响的直接路径，后代保持 `parent ∘ own`。显式、缺省、像素、百分比与混合 `transform-origin` 以及 px/% 平移 MUST 继续使用同一节点最终本地 `border_box`；缩放百分比本身 MUST 作为无量纲比例参与计算，不得按元素尺寸延迟解析。添加、移除或切换百分比与无单位缩放写法 MUST NOT 改变正常流、flex、尺寸、定位、滚动范围/偏移、粘性输入、包含块尺寸、`source_path` 或布局修订。

#### Scenario: 百分比缩放与等价值在原点和祖先链中形成同一最终仿射

- **WHEN** 节点分别使用缺省、`10px 20px`、`10% 20px`、`0% 0%`、`100% 100%` 与负/越界原点，并声明单个 `scale(50%)`、`scaleX(50%)`、`scaleY(-100%)`、混合参数缩放、含百分比缩放的 2 至 8 项列表与单个 `translate`；祖先同时使用缩放、旋转、切变、矩阵、px/% 平移和百分比原点
- **THEN** 每个百分比缩放节点的最终仿射、精确多边形与祖先组合结果与其无单位等价值逐项一致，单个 `Scale` 与列表只应用一次原点，列表顺序保持 `F1 ∘ ... ∘ Fn`，后代严格为 `parent ∘ own`，单个 `Translate` 结果不受原点影响

#### Scenario: 百分比缩放写法不参与布局求解

- **WHEN** 在包含正常流、flex、相对/绝对/固定定位、滚动容器、粘性节点、百分比 inset 与嵌套裁剪的布局树中，把缩放从无单位改为等值百分比或移除该变换并重复布局
- **THEN** 正常流、尺寸、子节点顺序、margin/padding、定位、滚动范围/偏移、粘性输入、未缩放包含块尺寸、`source_path` 与布局修订保持不变，只有最终视觉仿射及其派生几何随缩放值变化

### Requirement: 精确几何、裁剪、可见性、显示命中与 CPU/GPU 双后端契约（版本 1.24）
百分比缩放 MUST 继续通过同一最终 `Affine2D` 驱动精确 `border_polygon` / `content_polygon`、视口与有效祖先裁剪的精确凸交集 `clip_polygon`、保守 AABB、`overflow-clip-margin` 先本地扩展再随最终仿射映射、正面积且非奇异才可见、局部圆角/描边逆仿射 SDF 以及“精确裁剪 → 逆仿射 → 本地边框盒”的 `stacking_order` 命中。`scale(0%)`、零轴缩放、零矩阵及其组合后的奇异仿射 MUST 不可见、无显示命令且不可命中；负百分比 MUST 保持精确反射而不以变形 AABB 误判。CPU、GPU 与无窗口交互 MUST 消费同一最终几何真值，不得新增后端字段、分支、shader 布局或改变 `GpuUnavailable` 语义。

#### Scenario: 百分比缩放的反射、奇异、精确裁剪与命中不回归

- **WHEN** 对使用 `scale(50%)`、`scale(150%, -100%)`、`scaleX(0%)`、`scaleY(0%)`、混合参数缩放与含百分比缩放列表的节点和裁剪祖先查询变形 AABB 角外点、精确多边形内点、裁剪边界内外点及逆仿射后的本地边框边界点，并包含百分比或越界原点与 `overflow-clip-margin`
- **THEN** 精确多边形和裁剪凸交与无单位等价值一致，AABB 仅保守；仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，负比例保持精确反射，零轴缩放与组合奇异节点不可见且不可命中，局部圆角/描边随最终仿射正确变形

#### Scenario: CPU、GPU 与无窗口交互消费同一百分比缩放显示契约

- **WHEN** 将包含百分比缩放、百分比平移与原点、有序列表、旋转/切变/矩阵、裁剪、圆角/描边和不可逆命令的同一 `DisplayList` 分别交给 CPU、GPU 与无窗口命中重放
- **THEN** CPU 与 GPU 在既有容差内一致，GPU 继续消费保守 scissor、精确凸半平面与逆仿射局部 SDF，交互目标与显示顺序相同，不可逆命令无可见输出且不可命中；GPU 不可用时保持显式 `GpuUnavailable` 语义，不伪造通过，也不新增后端字段、分支或 shader 布局

### Requirement: 夹具迁移、成熟库边界与 1.24 验证文档（版本 1.24）
实现 MUST 按本规格复查并迁移确认变为合法的 UI 夹具，保留 `scale` 的 `px`/其他单位、畸形百分比、指数、表达式、非有限、空/多参数，以及其他变换函数百分比继续失败；MUST 在 OpenSpec 设计中保留成熟库候选评估与自研理由，MUST NOT 新增第三方依赖、`unsafe`、运行期 CSS/几何解析器、JIT 或 tracing GC。实现后 MUST 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md` 至 `1.24`，并只记录实际迁移的夹具、真实命令和真实退出结果。

#### Scenario: 已确认冲突夹具迁移且其余拒绝矩阵保留

- **WHEN** 复查并运行 `rgui-lang` UI compile-fail/compile-pass 套件，核对 `style_transform_scale_percent.rs` 的 `scale(50%)`、`style_transform_axis_functions_units.rs` 的 `scaleY(50%)` 与 `style_transform_translate_percent_invalid_units.rs` 的 `scale(50%)`/`scaleY(50%)`，以及 `style_transform_scale_unit.rs` 的 `scale(1px)`、`style_transform_scale_overflow.rs`、指数/表达式/额外 token/非有限/空参数与 `rotate`/`skew`/`matrix` 百分比夹具
- **THEN** 已变为合法的百分比缩放行从失败断言迁移或拆分为通过用例并同步 `.stderr`，`scale(1px)`、`scaleX(2px)`、`scaleX(2em)`、`scaleY(-1.5deg)`、非法平移单位与其余非目标继续失败且诊断保持 `transform`/函数语境；迁移清单与仓库实际改动一致，不虚构迁移

#### Scenario: 文档、成熟库评估与真实验证证据一致

- **WHEN** 核对 OpenSpec 设计中的成熟库候选评估与选择自研理由、`1.24` 语言/布局/架构/蓝图/验证文档，以及 OpenSpec 严格校验、格式、Clippy、workspace 测试、`rgui-workspace-checks`、垂直切面双后端、metadata、`git diff --check` 与目标体积检查记录
- **THEN** 文档准确记录缩放仅接受有限十进制无单位值与紧邻小写 `%`、编译期 `f64` 折算、公开 `f32` 模型不变、`50%` 与 `0.5` 等价且不保留源码身份、布局归一顺序、显式零/单位与奇异、单次原点/列表/祖先、精确几何/命中/CPU+GPU、实际夹具迁移和全部剩余非目标，命令结果与真实退出码一致且不存在把未运行或不可用检查宣称通过的内容
