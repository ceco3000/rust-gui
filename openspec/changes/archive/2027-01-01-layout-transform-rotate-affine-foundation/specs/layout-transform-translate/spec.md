# layout-transform-translate Specification

## REMOVED Requirements

### Requirement: Transform 类型与 Style、LayoutNode 公开字段兼容（版本 1.15）
**Reason**: `Transform` 扩展为含 `Rotate` 的单函数仿射模型，`LayoutNode` 新增精确局部几何、仿射与多边形字段。
**Migration**: 改用下方“Transform::Rotate、公开仿射与兼容字段（版本 1.16）”。

### Requirement: style! 编译期接受受限 transform translate/scale 与 transform-origin 语法（版本 1.15）
**Reason**: 1.16 增加 `rotate(<angle>deg)`，同时保留 `translate`、`scale`、`transform-origin` 及严格拒绝矩阵。
**Migration**: 改用下方“style! 编译期 rotate/translate/scale/origin 语法（版本 1.16）”。

### Requirement: 有效 transform 进入最终视觉几何并保持未缩放布局与布局树不变量（版本 1.15）
**Reason**: 最终视觉由轴对齐平移/缩放升级为精确 `Affine2D`、凸多边形与局部/最终几何分离。
**Migration**: 改用下方“translate/scale/rotate 的仿射传播与布局隔离（版本 1.16）”。

### Requirement: 祖先 translate 与 scale 按固定顺序传播并仅在无有效 transform 固定边界重置（版本 1.15）
**Reason**: 祖先传播扩展为单函数仿射链 `parent ∘ own`，并精确影响后代形状与裁剪。
**Migration**: 改用下方“translate/scale/rotate 的仿射传播与布局隔离（版本 1.16）”。

### Requirement: 固定节点按有效 transform 候选选择未缩放包含块与缩放后视觉边界（版本 1.15）
**Reason**: 包含块仍取未缩放 `content_box`，最终视觉与裁剪改由精确仿射和凸多边形表达。
**Migration**: 改用下方“translate/scale/rotate 的仿射传播与布局隔离（版本 1.16）”。

### Requirement: 裁剪、可见性、显示列表与命中统一消费缩放后最终几何和原子层叠顺序（版本 1.15）
**Reason**: 裁剪与可见性改为精确凸交集和正面积判定，显示命令改为局部几何加仿射，命中改为逆仿射局部判断。
**Migration**: 改用下方“精确裁剪、局部显示、逆仿射命中与双后端（版本 1.16）”。

### Requirement: translate 与 scale 数值安全、版本 1.15 确定性与双后端一致
**Reason**: 数值安全、确定性与一致性扩展至旋转、仿射组合、逆变换、凸裁剪与 GPU 半平面。
**Migration**: 改用下方“版本 1.16 数值安全、兼容迁移与文档边界（版本 1.16）”。

### Requirement: 文档与蓝图记录版本 1.15 的 translate 与 scale 迭代边界
**Reason**: 文档与验证目标升级到 `1.16`，须记录旋转、精确仿射、局部 SDF 与 1.15 断言迁移。
**Migration**: 改用下方“版本 1.16 数值安全、兼容迁移与文档边界（版本 1.16）”。

### Requirement: 文档保留未实现 transform 函数与平台非目标边界（版本 1.15）
**Reason**: `rotate` 与受限二维仿射在 1.16 实现，剩余非目标需从“rotate 未实现”更新为 `skew`、多函数、百分比、三维、`clip-path` 等。
**Migration**: 改用下方“版本 1.16 数值安全、兼容迁移与文档边界（版本 1.16）”。

## ADDED Requirements

### Requirement: Transform::Rotate、公开仿射与兼容字段（版本 1.16）
`rgui_lang` 根模块 SHALL 公开并重导出含三变体的 `Transform` 与 `Affine2D`，并继续重导出 `Point`，全部保持 `Debug + Clone + Copy + PartialEq`。`Style.transform` 保持 `Option<Transform>` 独立级联与 `Debug + Clone + PartialEq`。`LayoutNode` SHALL 保留 `translate`/`scale`/`transform_origin`，新增 `rotate`、局部边框/内容盒、`local_to_final` 与边框/内容/裁剪多边形字段，并把 `border_box`/`content_box`/`clip_rect` 定义为对应多边形的保守最终 AABB；`rotate` 仅记录自身旋转。

#### Scenario: 单函数三变体与公开几何字段

- **WHEN** 分别构造 `Transform::Translate`、`Transform::Scale` 与 `Transform::Rotate` 的 `Style` 并布局
- **THEN** 三者按公开单函数枚举匹配，`LayoutNode` 只记录自身对应分量，`local_border_box`/`local_content_box` 保存局部未缩放几何，`local_to_final` 与三个多边形精确反映最终仿射，AABB 字段保持保守

#### Scenario: 缺省 transform 与显式零值可区分

- **WHEN** 分别声明缺省、`translate(0, 0)`、`scale(1)` 与 `rotate(0deg)`
- **THEN** 四者 `Style.transform` 分别为 `None`、`Some`、`Some`、`Some`；缺省不建立有效 transform 上下文，三种显式值保持有效 transform 存在性，同时单位变换最终几何保持旧基线

### Requirement: style! 编译期 rotate/translate/scale/origin 语法（版本 1.16）
`style!` SHALL 在编译期严格大小写敏感地接受单函数 `transform: translate(...)`、`scale(...)`、`rotate(<angle>deg)` 与 `transform-origin: <x> <y>`；同规则与跨规则声明按既有最后覆盖规则展开为对应 `Option<Transform>`/`Option<Point>` 字面量，`-0.0` SHALL 归零。`rotate` 角度只允许可选 `+`/`-`、ASCII 数字与至多一个小数点并带小写 `deg`，有限角度归一化到 `(-180, 180]`，程序化非有限角度归 `0.0`。编译器 MUST 拒绝 `rotate` 的裸数字、`rad`/`turn`/`grad`、百分比、`calc()`、表达式、科学计数法、`NaN`、`infinite`、错误大小写、多函数列表、额外 token、畸形括号，以及既有非法 `translate`/`scale`/`transform-origin` 语法，并在诊断中包含对应属性语境；不得引入运行期 CSS 解析器。

#### Scenario: 合法单函数声明展开

- **WHEN** `style!` 声明 `transform: translate(12px, -4.5px)`、`scale(2, -0.5)`、`rotate(+90deg)`、`rotate(-0.5deg)` 与 `transform-origin: 10px -20`，并含同规则重复 `transform`
- **THEN** 宏直接展开对应公开枚举与 `Point` 字面量，重复声明只保留最后一次，角度规范化且 90 度使用精确矩阵常量，编译产物无运行期源码解析

#### Scenario: 非法语法编译期失败

- **WHEN** 尝试编译 `rotate(45)`、`rotate(1e2deg)`、`rotate(90DEG)`、`rotate(0.5rad)`、`translate(1px) rotate(90deg)` 或既有非法 `scale(50%)`/`transform-origin: center`
- **THEN** 编译失败，诊断指出 `transform`/`rotate` 或 `transform-origin` 语境，不生成降级样式、可执行规则或运行期解析回退

### Requirement: translate/scale/rotate 的仿射传播与布局隔离（版本 1.16）
正常流/定位、祖先滚动、相对偏移与粘性位移 SHALL 构成未缩放基准；`Translate` 不移动原点，`Scale` 与 `Rotate` 围绕节点本地未缩放 `transform_origin` 执行。`local_to_final` SHALL 先应用自身变换再按父到根顺序应用祖先仿射，严格满足 `parent ∘ own`，并使祖先平移、缩放、旋转和非均匀缩放影响后代最终位置、形状、裁剪与命中。父级与自身变换 MUST NOT 写回正常流、flex、尺寸、兄弟分配、margin/padding、滚动范围/偏移、粘性求解输入或绝对/固定未缩放包含块。有效 transform（含 `rotate(0deg)`、零平移、零缩放）按原始 `Style.transform.is_some()` 建立层叠上下文与包含块候选；固定边界仅在无有效 transform 祖先时重置祖先滚动、位移、仿射与裁剪。

#### Scenario: 三变体祖先链精确传播

- **WHEN** 祖先依次声明 `translate`、非均匀 `scale` 与 `rotate`，后代声明自身 `rotate`/`scale` 和显式原点
- **THEN** 后代 `local_to_final` 严格按 `parent ∘ own` 组合，`border_polygon`/`content_polygon`/`clip_polygon` 精确输出，正常流、flex、滚动、粘性与包含块输入逐项不变

#### Scenario: 固定边界按有效 transform 条件重置

- **WHEN** 固定节点路径上分别只有 `transform-origin` 与存在 `rotate(0deg)`/`scale`/`translate` 祖先
- **THEN** 仅原点时固定节点回退目标视口并重置祖先滚动、位移、仿射与裁剪；存在有效 transform 候选时使用最近祖先未缩放 `content_box`，最终只消费其精确仿射与凸裁剪

### Requirement: 精确裁剪、局部显示、逆仿射命中与双后端（版本 1.16）
`clip_polygon` SHALL 为视口与有效祖先裁剪的精确凸交集，`clip_rect` 仅作保守 AABB/scissor；`overflow-clip-margin` 先本地扩展再随仿射变换。`visible` SHALL 依据精确边框与裁剪的正面积交集，不得使用旋转 AABB。矩形显示命令 SHALL 新增 `affine` 并保持旧 `fill_rect`/`stroke_rect` 签名兼容；布局命令消费局部几何、最终仿射与精确 `Clip`，圆角与描边在局部空间随仿射变形。命中 SHALL 先查精确裁剪再逆仿射到本地边框盒，奇异矩阵不可命中。CPU/GPU 共享逆仿射局部 SDF、精确半平面裁剪与保守 scissor，交互按同一 `stacking_order` 消费最终几何。

#### Scenario: 旋转显示与 AABB 角外误命中回归

- **WHEN** 对旋转节点生成显示列表并查询其旋转 AABB 角外点、精确多边形内点与裁剪边界外点
- **THEN** 命令携带局部矩形与仿射，经映射精确等于 `border_polygon` 而非字面等于最终 `border_box`；只有精确裁剪内且反仿射后位于本地边框内的点可命中

#### Scenario: 局部圆角描边与双后端精确裁剪

- **WHEN** CPU 与 GPU 渲染含旋转祖先裁剪、非均匀缩放、负缩放、局部圆角/描边的同一 `DisplayList`
- **THEN** GPU scissor 仅保守缩小范围，shader 使用全部凸半平面和逆仿射 SDF；两端在既有容差内一致，不可逆命令跳过，无裁剪与旧矩形裁剪基线不回归

### Requirement: 版本 1.16 数值安全、兼容迁移与文档边界（版本 1.16）
程序化 `Translate`/原点非有限分量归零、`Scale` 非有限分量归 `1.0`、`Rotate` 非有限角度归 `0.0`，有限极端值钳制到安全范围；仿射、逆变换、凸求交与 AABB 使用 `f64` 中间精度并保持公开结果有限、负零归零、宽高非负、无 panic。`Clip` 从 `Copy` 迁移为仅 `Clone`，保留 `Clip::new(rect)` 构造兼容并记录调用点 `.clone()` 迁移；`GPU UNIFORM_SIZE` 与绑定布局按新逆仿射/半平面数据结构同步更新。相同输入重复布局 SHALL 逐项确定。实现 SHALL 完成 ECC Rust 审查与安全审查，更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 `1.16`，记录真实验证命令结果与 1.15 显示/圆角描边断言迁移，并保留 `skew`、多函数、百分比/`calc`、三维、`clip-path`、文本缩放、grid、文本测量、增量布局、新依赖、`unsafe`、JIT 与 tracing GC 为非目标。

#### Scenario: 非有限矩阵、奇异矩阵与重复布局

- **WHEN** 注入非有限/极端 transform、零缩放、极端原点、嵌套旋转裁剪与零视口并连续布局两次
- **THEN** 所有公开矩阵、多边形、AABB、裁剪与命中结果有限、负零归零、无 panic，两次结果逐项一致，不可逆命令在 CPU/GPU 均不渲染

#### Scenario: 1.16 文档与实际证据一致

- **WHEN** 核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档准确说明 `rotate`、公开 `Affine2D`/`ConvexPolygon`、`Clip` 兼容迁移、局部 SDF、GPU storage buffer、旧断言迁移及全部剩余非目标，测试与命令结果来自实际执行
