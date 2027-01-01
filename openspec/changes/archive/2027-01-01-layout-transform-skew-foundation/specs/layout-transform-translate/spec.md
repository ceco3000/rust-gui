# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform::Rotate、公开仿射与兼容字段（版本 1.16）
**Reason**: 1.17 将公开 `Transform` 扩展为四变体并新增 `LayoutNode.skew_x_degrees`/`skew_y_degrees` 自身元数据。
**Migration**: 改用下方“Transform::Skew、公开仿射与兼容字段（版本 1.17）”。

### Requirement: style! 编译期 rotate/translate/scale/origin 语法（版本 1.16）
**Reason**: 单函数 `transform` 集合新增严格编译期 `skew(<angle>deg[, <angle>deg])` 映射。
**Migration**: 改用下方“style! 编译期 skew/rotate/translate/scale/origin 语法（版本 1.17）”。

### Requirement: translate/scale/rotate 的仿射传播与布局隔离（版本 1.16）
**Reason**: 自身原心仿射与祖先 `parent ∘ own` 传播需覆盖第四个 `Skew` 变体并验证布局隔离。
**Migration**: 改用下方“translate/scale/rotate/skew 的仿射传播与布局隔离（版本 1.17）”。

### Requirement: 精确裁剪、局部显示、逆仿射命中与双后端（版本 1.16）
**Reason**: 显示、精确裁剪、局部圆角/描边与逆仿射命中需增加 skew 形状、双轴平行四边形与奇异节点覆盖。
**Migration**: 改用下方“精确裁剪、局部显示、逆仿射命中与双后端（版本 1.17）”。

### Requirement: 版本 1.16 数值安全、兼容迁移与文档边界（版本 1.16）
**Reason**: 1.17 增加 skew 数值归一与非目标迁移，同时保留 `Clip`、局部 SDF、GPU storage buffer 与 1.16 基线。
**Migration**: 改用下方“版本 1.17 数值安全、兼容迁移与文档边界（版本 1.17）”。

## ADDED Requirements

### Requirement: Transform::Skew、公开仿射与兼容字段（版本 1.17）
`rgui_lang` SHALL 重导出四变体 `Transform`（Translate/Scale/Rotate/Skew，保持 `Debug + Clone + Copy + PartialEq`）、`Affine2D` 与 `Point`；既有三变体字段名不变。`Style.transform` 保持 `Option<Transform>` 独立级联。`LayoutNode` SHALL 保留既有变换/原点/局部几何字段，新增仅记录自身规范角的 `skew_x_degrees`/`skew_y_degrees`（否则 `0.0`）及 `local_to_final`、精确多边形与保守 AABB 字段；workspace 穷尽匹配与结构体字面量按 additive 迁移同步更新。

#### Scenario: 单函数四变体与公开几何字段

- **WHEN** 分别构造 `Transform::Translate`、`Transform::Scale`、`Transform::Rotate` 与 `Transform::Skew` 的 `Style` 并布局
- **THEN** 四者按公开单函数枚举匹配，`LayoutNode` 只记录自身对应分量（`Skew` 记录各自 X/Y 角），`local_border_box`/`local_content_box` 保存局部未缩放几何，`local_to_final` 与三个多边形精确反映最终仿射，AABB 字段保持保守

#### Scenario: 缺省 transform 与显式零值可区分

- **WHEN** 分别声明缺省、`translate(0, 0)`、`scale(1)`、`rotate(0deg)`、`skew(0deg)` 与 `skew(0deg, 0deg)`
- **THEN** 缺省 `Style.transform` 为 `None` 且不建立有效 transform 上下文，其余五种为 `Some` 并保持有效 transform 存在性，同时单位变换最终几何保持旧基线

### Requirement: style! 编译期 skew/rotate/translate/scale/origin 语法（版本 1.17）
`style!` SHALL 严格大小写敏感地在编译期接受单个 `translate`、`scale`、`rotate(<angle>deg)`、`skew(<angle>deg[, <angle>deg])` 与 `transform-origin: <x> <y>`，并按最后声明覆盖展开为 `Option` 字面量。角度只允许可选符号、ASCII 数字、至多一个小数点与紧邻小写 `deg`；rotate 归一化到 `(-180, 180]`，skew 单参数 Y 角为零、双参数按 X/Y、须为有限 `f32` 且存储角不取模。裸数字、错误单位、百分比、`calc`/表达式、科学计数法、非有限值、错误大小写、`skewX`/`skewY`、参数分隔/数量错误、多函数、额外 token 与畸形括号 MUST 编译失败；不得引入运行期 CSS 解析器。

#### Scenario: 合法单函数声明展开

- **WHEN** `style!` 声明 `transform: translate(12px, -4.5px)`、`scale(2, -0.5)`、`rotate(+90deg)`、`rotate(-0.5deg)`、`skew(20deg)`、`skew(-0.5deg, +30deg)` 与 `transform-origin: 10px -20`，并含同规则重复 `transform`
- **THEN** 宏直接展开对应四变体枚举与 `Point` 字面量，重复声明只保留最后一次，旋转角度规范化、skew 存储角度不取模且负零归零，90 度旋转使用精确矩阵常量，编译产物无运行期源码解析

#### Scenario: 非法语法编译期失败

- **WHEN** 尝试编译 `rotate(45)`、`skew(20)`、`rotate(1e2deg)`、`skew(1e2deg)`、`rotate(90DEG)`、`skew(90DEG)`、`rotate(0.5rad)`、`skew(0.5rad)`、`skewX(10deg)`、`skewY(10deg)`、`translate(1px) rotate(90deg)`、`skew(10deg) rotate(10deg)` 或既有非法 `scale(50%)`/`transform-origin: center`
- **THEN** 编译失败，诊断指出 `transform`/`rotate`/`skew` 或 `transform-origin` 语境，不生成降级样式、可执行规则或运行期解析回退

### Requirement: translate/scale/rotate/skew 的仿射传播与布局隔离（版本 1.17）
正常流/定位、滚动、相对偏移与粘性位移构成未缩放基准；`Translate` 不移动原点，`Scale`/`Rotate`/`Skew` 围绕本地未缩放 `transform_origin` 执行，其中 `Skew` 自身矩阵为 `T(origin) ∘ skew_degrees(x, y) ∘ T(-origin)`。`local_to_final` SHALL 严格满足 `parent ∘ own`，祖先四类变换影响后代最终位置、形状、裁剪与命中，但 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动、粘性输入或绝对/固定未缩放包含块。有效 transform（含显式零）按 `Style.transform.is_some()` 建立层叠上下文与包含块候选；固定边界仅在无有效 transform 祖先时重置。

#### Scenario: 四变体祖先链精确传播

- **WHEN** 祖先依次声明 `translate`、非均匀 `scale`、`rotate` 与 `skew`，后代声明自身 `skew`/`rotate`/`scale` 和显式或不足时缺省的原点
- **THEN** 后代 `local_to_final` 严格按 `parent ∘ own` 组合，`border_polygon`/`content_polygon`/`clip_polygon` 精确输出倾斜后的凸多边形，正常流、flex、滚动、粘性与包含块输入逐项不变

#### Scenario: 固定边界按有效 transform 条件重置

- **WHEN** 固定节点路径上分别只有 `transform-origin` 与存在 `skew(0deg)`/`skew`/`rotate(0deg)`/`scale`/`translate` 祖先
- **THEN** 仅原点时固定节点回退目标视口并重置祖先滚动、位移、仿射与裁剪；存在有效 transform 候选时使用最近祖先未缩放 `content_box`，最终只消费其精确仿射与凸裁剪

### Requirement: 精确裁剪、局部显示、逆仿射命中与双后端（版本 1.17）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随仿射变换。`visible` SHALL 依据精确边框与裁剪的正面积交集、正本地宽高与有效非奇异仿射判定，不得使用倾斜或旋转后的 AABB。矩形显示命令 SHALL 保持 `affine` 字段并兼容旧 `fill_rect`/`stroke_rect` 签名；布局命令消费局部几何、最终仿射与精确 `Clip`，圆角与描边在局部空间随仿射（含 skew）变形。命中 SHALL 先查精确裁剪再逆仿射到本地边框盒，奇异矩阵（含 `skew(45deg, 45deg)`、`skew(30deg, 60deg)` 或组合奇异）不可命中；布局/显示跳过不可逆或不可见命令。CPU/GPU 共享逆仿射局部 SDF、精确半平面裁剪与保守 scissor，交互按同一 `stacking_order` 消费最终几何。

#### Scenario: skew 显示与 AABB 角外误命中回归

- **WHEN** 对单轴/双轴 skew 或旋转节点生成显示列表并查询其倾斜后 AABB 角外点、精确平行四边形内点、裁剪边界外点与奇异节点点
- **THEN** 命令携带局部矩形与仿射，经映射精确等于 `border_polygon` 而非字面等于最终 `border_box`；只有精确裁剪内且反仿射后位于本地边框内的点可命中，奇异节点无命令且不可命中

#### Scenario: 局部圆角描边与双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含 skew/旋转祖先裁剪、非均匀缩放、负缩放、局部圆角/描边的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面和逆仿射 SDF；两端在既有容差内一致，不可逆命令跳过，无裁剪与旧矩形裁剪基线不回归

### Requirement: 版本 1.17 数值安全、兼容迁移与文档边界（版本 1.17）
程序化 `Translate`/原点非有限分量 SHALL 归零、`Scale` 归 `1.0`、`Rotate`/`Skew` 非有限角归 `0.0`，极端有限值 SHALL 钳制；仿射、逆、凸求交与 AABB MUST 使用 `f64` 中间精度，公开结果 SHALL 有限、负零归零、宽高非负且无 panic，重复布局 SHALL 确定。实现 SHALL 保留 `Clip` 仅 `Clone`、`Clip::new(rect)`、局部 SDF 与 GPU storage buffer 兼容，MUST NOT 新增后端特定 skew 字段；完成 ECC Rust/安全审查并更新文档至 `1.17`，记录真实证据与夹具迁移，保留多函数、百分比/`calc`、三维、`clip-path` 等剩余非目标。

#### Scenario: 非有限矩阵、奇异矩阵与重复布局

- **WHEN** 注入非有限/极端 transform（含 skew）、零缩放、极端原点、嵌套 skew/旋转裁剪与零视口并连续布局两次
- **THEN** 所有公开矩阵、多边形、AABB、裁剪与命中结果有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均不渲染

#### Scenario: 1.17 文档与实际证据一致

- **WHEN** 核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档准确说明 `skew`、四变体 `Transform`、公开 `Affine2D::skew_degrees`、`Clip` 兼容迁移、局部 SDF、GPU storage buffer、旧断言迁移及全部剩余非目标，测试与命令结果来自实际执行
