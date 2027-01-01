# layout-transform-list-foundation Specification

## Purpose
定义版本 `1.18` 的受限静态二维 `transform` 列表基础：在既有 translate、scale、rotate、skew 上提供 1 至 8 项固定内联有序列表、严格编译期空白分隔语法、`F1 ∘ F2 ∘ ... ∘ Fn` 矩阵顺序、整个列表单一 `transform-origin`、完整规范化节点元数据，并让祖先传播、精确凸裁剪、奇异列表不可见/不可命中、局部 SDF、显示列表与 CPU/GPU 或交互查询共享同一最终几何真值，同时保持布局与包含块求解不写回。

## ADDED Requirements

### Requirement: 受限二维 transform 列表公开模型与容量不变量（版本 1.18）
`rgui_lang` SHALL 重导出 `MAX_TRANSFORM_FUNCTIONS = 8`、四变体 `TransformFunction`、固定内联 `TransformList`、`TransformListError`、`Transform`、`Affine2D` 与 `Point`；`Transform` 保留原四变体与字段并新增 `List(TransformList)`，相关值类型保持 `Debug + Clone + Copy + PartialEq`。`TransformList::new` SHALL 拒绝空（`Empty`）与超 8 项（`TooMany`），合法项保序并提供 `len`/`is_empty`/`as_slice`，构造按既有规则归一，`Style.transform` 保持 `Option` 与最后声明整体替换。

#### Scenario: 安全构造 1、2、8 项列表并保序

- **WHEN** 使用 `TransformList::new` 分别传入 1、2、8 个混合 `Translate`/`Scale`/`Rotate`/`Skew` 项，并访问 `len`、`is_empty`、`as_slice` 或复制比较列表
- **THEN** 构造成功，长度为对应项数，`as_slice` 逐项等于按输入顺序规范化的函数，列表中无未初始化或占位项泄漏，`Copy` 与 `PartialEq` 结果稳定

#### Scenario: 拒绝空列表与第 9 项并保持单函数兼容

- **WHEN** 传入空切片或 9 个函数构造列表，并分别构造原四变体 `Transform` 与 `Transform::List`
- **THEN** 空切片返回 `Empty`、9 项返回 `TooMany`；既有 `Transform::{Translate, Scale, Rotate, Skew}` 字段与派生不变，单函数宏输入仍展开为旧单函数变体，程序化单元素 `TransformList` 合法

### Requirement: 受限编译期 transform 列表语法与诊断（版本 1.18）
`style!` SHALL 大小写敏感地在编译期解析 `transform`：去除首尾 ASCII 空白后为 1 至 8 个 ASCII 空白分隔的 `translate`、`scale`、`rotate`、`skew` 调用，函数名与 `(` 间无空白，内部参数复用单函数规则并归一有限值、负零与旋转角。违规分隔、逗号、括号层级、参数/单位/数值、错误大小写、`skewX`/`skewY`、额外 token 或第 9 项 MUST 编译失败并定位含 `transform` 语境的诊断，不得生成运行期解析、降级或部分样式。

#### Scenario: 合法单函数与多函数列表在编译期展开

- **WHEN** `style!` 分别声明 `translate(12px, -4.5px)`、`scale(1.5) rotate(45deg) skew(20deg, -10deg)`、8 项混合列表、`translate(0, 0) rotate(0deg)` 与同规则重复声明
- **THEN** 单函数展开为旧 `Transform` 单函数变体，2 至 8 项展开为有序 `Transform::List`，参数与负零规范化符合单函数规则，重复声明仅保留最后一次，显式全零/单位列表仍为 `Some`，编译产物不含字符串解析器

#### Scenario: 非法列表分隔、层级与数量在编译期失败

- **WHEN** 编译 `rotate(10deg), translate(1px, 0)`、`rotate(10deg)translate(1px, 0)`、`translate(1px, 0) rotate(10deg),`、`translate(1px 0)`、`translate(1px, 0) rotate(calc(1deg + 2deg))`、`rotate(90DEG)`、`skewX(10deg)`、额外 token、畸形括号或 9 个函数列表
- **THEN** 编译失败，诊断包含 `transform` 与出错函数或列表分隔原因，不生成可执行规则或运行期回退

### Requirement: 列表组合顺序与单一原点仿射（版本 1.18）
对列表 `[F1, ..., Fn]`，自身列表仿射 SHALL 严格等于 `F1 ∘ F2 ∘ ... ∘ Fn`，最右侧 `Fn` 先作用于点；实现 MUST 从 `Affine2D::IDENTITY` 开始按列表顺序执行 `acc = acc.after(function)`，不得逆序或重排平移与线性函数。`transform-origin` SHALL 仅对完整列表应用一次：`M_own = T(origin) ∘ M_list ∘ T(-origin)`，不得逐函数分别应用；缺省原点取本地未缩放边框盒中心，显式原点保持本地有限坐标。`local_to_final` SHALL 继续严格满足 `parent ∘ own`。所有组合 SHALL 复用 `Affine2D` 的 `f64` 中间精度、有限钳制、负零归一与相对奇异阈值；单函数 translate/scale/rotate/skew 的既有语义 MUST NOT 回归。

#### Scenario: translate 与 rotate 的顺序影响最终位置

- **WHEN** 对同一局部点比较 `translate(10px, 0px) rotate(90deg)` 与 `rotate(90deg) translate(10px, 0px)` 的列表仿射和节点多边形
- **THEN** 前者等于先旋转后平移，后者等于先平移后旋转，两者结果不同且分别符合各自 `F1 ∘ F2`，证明最右侧函数先作用且未重排

#### Scenario: 原点只对完整列表应用一次并随祖先传播

- **WHEN** 列表为 `translate(10px, 0px) rotate(90deg) skew(20deg)`、显式或不足时缺省 `transform-origin`，节点位于含 scale/rotate 的祖先下
- **THEN** 自身矩阵等于 `T(origin) ∘ translate ∘ rotate ∘ skew ∘ T(-origin)`，祖先下 `local_to_final = parent ∘ own`，精确多边形、裁剪与命中符合最终仿射

### Requirement: transform_list 元数据、存在性与布局隔离（版本 1.18）
`LayoutNode` SHALL 新增仅记录自身规范化完整列表的 `transform_list: Option<TransformList>`，不累计祖先：无 transform 为 `None`，单函数为单元素 `Some`，列表保序并保留显式单位项。恰一项时旧标量字段沿用 1.17 规则，2 至 8 项时全部回退默认值，不得由旧字段反推有效性。有效 transform、原子层叠上下文与包含块候选 SHALL 仅依原始 `Style.transform.is_some()` 等既定条件判定；列表、原点与祖先仿射 MUST NOT 写回正常流、flex、尺寸、margin/padding、滚动、粘性、相对偏移或未缩放包含块。

#### Scenario: transform_list 保留顺序且旧字段按数量兼容

- **WHEN** 分别布局缺省、单函数 `scale(2)`、二函数 `translate(10px, 0px) rotate(90deg)`、`Transform::List` 单位函数、仅 `transform-origin` 节点
- **THEN** 缺省与仅原点节点 `transform_list = None`；单函数为单元素列表且旧 `scale=(2,2)`；多函数保留原顺序且旧字段为默认值；显式单位列表为 `Some` 并建立原子层叠上下文与包含块候选

#### Scenario: 列表不改变布局求解输入

- **WHEN** 给祖先或节点添加、移除或重排列表函数，改变 `transform-origin`，同时包含 flex、滚动、粘性、相对定位、绝对与固定子节点
- **THEN** 正常流、尺寸、子节点顺序、定位结果、滚动范围/偏移、粘性输入、包含块尺寸与 `source_path` 逐项不变，仅最终仿射、精确多边形、裁剪、显示和命中变化

### Requirement: 精确几何、奇异列表与显示命中不变量（版本 1.18）
非奇异列表 SHALL 输出有限精确 `local_to_final`、由本地盒映射的 `border_polygon`/`content_polygon`、精确凸交的 `clip_polygon` 与保守 AABB；`overflow-clip-margin` 先本地扩展再变换。任一项、组合或祖先传播后奇异/近奇异、溢出或退化时，公开几何 SHALL 有限确定、`inverse()` 为 `None`、`visible = false`、无显示命令且不可命中。`hit_test` SHALL 按 `stacking_order` 逆序执行精确裁剪→逆仿射→本地边框盒；显示、CPU/GPU 与无窗口交互 MUST 消费同一最终真值，不得重解析样式或仿射链，不新增后端特定分支或 GPU 字段。

#### Scenario: 非奇异列表精确裁剪与命中

- **WHEN** 节点声明 `translate rotate scale skew` 混合列表或位于旋转/非均匀缩放裁剪祖先下，查询 AABB 角外区域、裁剪边界内外点与逆仿射后本地边框盒边界点
- **THEN** 仅精确裁剪内且逆仿射后位于本地边框盒内的点可命中，AABB 角外不误命中；CPU/GPU 在既有容差内渲染一致的变形圆角/描边与精确裁剪边缘

#### Scenario: 列表奇异或组合后奇异一致降级

- **WHEN** 列表含奇异 `skew(45deg, 45deg)`、含零缩放函数、单项极端溢出，或非奇异列表与祖先组合后落入相对奇异阈值，并有重叠可见节点
- **THEN** 该节点所有公开几何有限、`inverse()` 为 `None`、`visible = false`，显示无其命令且命中返回下方可见节点或空，重复布局/命中结果逐项一致

### Requirement: 1.18 数值安全、回归矩阵、文档证据与剩余非目标（版本 1.18）
列表构造、仿射、逆、映射、凸交与 AABB SHALL 有限、负零归一、使用 `f64` 中间精度、宽高非负、可重复且无 panic；空与超 8 项在构造边界拒绝。实现 SHALL 覆盖列表 API、语法、顺序/原点/传播、元数据、布局隔离、奇异/极端与 CPU/GPU 回归，保持 1.17 无变换/单函数、`Clip` 与 GPU 布局基线。验证后 SHALL 更新语言、几何、架构、蓝图与验证文档至 `1.18`，记录成熟库评估、真实命令与夹具迁移；`skewX`/`skewY`、百分比/`calc()`、三维、`clip-path`、动画、完整 CSS、grid、文本测量、增量布局、运行期解析、新依赖、`unsafe`、JIT、tracing GC 仍为非目标。

#### Scenario: 1.17 基线不回归且完整验证闭环

- **WHEN** 运行 OpenSpec 严格校验、完整 workspace 测试、`rgui-workspace-checks`、垂直切面双后端检查、格式/lint、metadata 与 diff 检查，并核对文档和任务证据
- **THEN** 1.17 单函数及无变换基线不回归，新增列表测试全部通过，文档准确记录 1.18 公共模型、语法、顺序/原点、元数据、成熟库评估、剩余非目标与真实命令结果
