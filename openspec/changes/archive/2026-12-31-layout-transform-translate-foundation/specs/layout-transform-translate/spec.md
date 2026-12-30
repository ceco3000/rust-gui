# layout-transform-translate Specification

## Purpose
定义受限静态 2D 平移基础：公开 `Transform::Translate`、`Style.transform`、`LayoutNode.translate` 与编译期 `style!` 语法，只改变最终视觉几何并保持正常流、包含块、滚动、粘性与层叠不变量，同时让固定边界、裁剪、可见性、显示列表与命中共享统一最终几何。

## ADDED Requirements

### Requirement: Transform 类型与 Style、LayoutNode 公开字段兼容

系统 SHALL 在 `rgui_lang` 根模块公开并重导出 `Transform`，本轮定义为 `Transform::Translate { x: f32, y: f32 }`，并支持 `Debug + Clone + Copy + PartialEq`。`Style` SHALL 新增公开字段 `transform: Option<Transform>`，缺省为 `None`，并保持既有 `Default + Clone + PartialEq` 与全部既有样式字段语义。`Style::apply_over` SHALL 对 `transform` 独立执行 `other.transform.or(self.transform)`，不得重置或改写其他样式字段。`LayoutNode` SHALL 新增公开归一化 `translate: Point` 字段，缺省为 `(0, 0)`，只记录节点自身的平移贡献，不包含祖先累计、滚动、相对定位或粘性位移；既有公开布局字段与布局入口签名 SHALL 保持不变。

#### Scenario: 从根模块构造并匹配 Transform
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Transform` 并构造 `Transform::Translate { x: 12.0, y: -4.5 }`
- **THEN** 该值可复制、比较、调试输出并按公开变体匹配，`Style::default()` 与缺省布局节点的 `transform` 为 `None`、`translate` 为 `(0.0, 0.0)`

#### Scenario: 样式字段独立级联
- **WHEN** 基础样式设置 `transform: Some(Transform::Translate { x: 8.0, y: -2.0 })` 与其他非默认样式字段，覆盖规则只设置 `transform: Some(...)` 或 `transform: None`
- **THEN** 显式 `Some` 覆盖旧 `transform`，`None` 保留旧值，其他样式字段不因 `transform` 级联而被重置或改写

#### Scenario: 没有 translate 时保持旧布局与查询契约
- **WHEN** 对既有缺省视图、显式 `Static`/`Relative`/`Absolute`/`Fixed`/`Sticky`、滚动与裁剪场景运行没有 `transform` 声明的布局
- **THEN** 所有节点的 `translate` 为零，既有公开字段、节点关系、滚动、裁剪、显示列表、命中与像素基线保持不变

### Requirement: style! 编译期接受受限 transform translate 语法

`style!` SHALL 在编译期大小写敏感地接受 `transform: translate(x)` 与 `transform: translate(x, y)`，单参数形式 SHALL 等价于 `y = 0`。每个参数 SHALL 允许可选前导 `+` 或 `-`、至少一个 ASCII 数字、至多一个小数点，并可选小写 `px` 后缀；无单位数字 SHALL 按像素解释。参数前后 SHALL 允许 ASCII 空白，两个参数之间 SHALL 使用逗号分隔；函数名必须精确为小写 `translate` 且函数名与 `(` 之间不得有空白。同规则内重复 `transform` 声明 SHALL 以最后一次为准，`-0.0` SHALL 归一化为 `0.0`，合法声明 SHALL 直接展开为 `Some(Transform::Translate { x, y })`，且不得引入运行期解析或运行期表达式求值。

#### Scenario: 展开合法 translate 声明
- **WHEN** 在 `style!` 中分别声明 `transform: translate(12px, -4.5px)`、`transform: translate(12px)`、`transform: translate(+2, .5)`、`transform: translate(007px, -0.0px)`，并在同一规则中重复声明 `transform`
- **THEN** 宏成功展开为对应的 `Some(Transform::Translate { x, y })` 字面量，单参数设置 `y = 0.0`，裸数字按像素处理，零与负零归一化为 `0.0`，重复声明只保留最后一次，生成的代码不解析原始字符串

#### Scenario: 拒绝未支持 transform 函数与表达
- **WHEN** `style!` 收到 `transform: rotate(10deg)`、`transform: scale(2)`、`transform: skew(10deg)`、`transform-origin: center`、多函数 transform list、`transform: none`、百分比参数、`calc(...)`、表达式或科学计数法
- **THEN** 编译失败并产生包含 `transform` 属性语境的诊断，不生成可执行样式规则

#### Scenario: 拒绝畸形参数、单位与空白
- **WHEN** `style!` 收到空参数、额外逗号或 token、畸形括号、错误大小写、数字与 `px` 间空格、符号与数字间空格、`translate (10px)`、`NaN`、`infinite`、超 `f32` 数值或任意未支持的 transform 属性语法
- **THEN** 编译失败并产生包含 `transform` 属性语境与具体错误的声明诊断，不生成可执行样式规则

### Requirement: translate 只进入最终视觉几何并保持布局不变量

系统 SHALL 将 `Style.transform` 的平移仅作为最终视觉阶段贡献，并写入归一化 `LayoutNode.translate: Point`。`translate` SHALL NOT 改变正常流、节点尺寸、兄弟分配、父尺寸、flex 布局、margin、padding、`order`、节点 ID、父子关系、`children` 顺序或 `source_path`，也 SHALL NOT 改变滚动范围、滚动偏移、粘性求解输入、绝对定位包含块、`z-index`、`stacking_context` 或 `stacking_order`。`translate` SHALL NOT 创建层叠上下文、绝对包含块或滚动容器。节点自身 `translate` SHALL 更新最终视觉 `border_box` 与 `content_box`，但其求解后的正常流几何与源树关系保持原值。

#### Scenario: translate 不改变正常流与层叠元数据
- **WHEN** 对同一视图仅添加祖先或节点的 `transform: translate(...)`，保持尺寸、margin、padding、flex 属性、定位字段与 `z-index` 不变
- **THEN** 节点数量、ID、父子关系、`children` 顺序、`source_path`、正常流几何、滚动范围与偏移、粘性输入、绝对包含块、`z_index`、`stacking_context` 与 `stacking_order` 逐项保持一致，只有最终视觉几何发生变化

#### Scenario: 自身 translate 更新最终边框与内容盒
- **WHEN** 节点设置有限正负 `Transform::Translate { x, y }`
- **THEN** 节点最终视觉 `border_box` 与 `content_box` 按相同平移量更新，矩形宽高仍非负，两个最终盒之间保持原有内缩关系

#### Scenario: 平移不建立滚动或包含块
- **WHEN** 节点同时具有祖先滚动容器、`overflow` 轴模式和 `transform: translate(...)`
- **THEN** 该节点不被视为可滚动容器，不改变滚动范围或锚点，不改变绝对/固定包含块选择，滚动容器与粘性参考仍只由既有定位与溢出规则决定

### Requirement: 祖先 translate 向非固定后代传播并嵌套累计

系统 SHALL 在最终视觉阶段按确定顺序累计：先应用祖先滚动，再应用相对定位位移，再应用粘性视觉位移，最后应用祖先与自身 `translate`。父节点的 `translate` SHALL 向所有非固定后代传播并与其祖先 `translate` 嵌套累加；`Absolute` 非固定后代同样累计祖先 `translate`，但不得因此改变绝对包含块、inset 求解、自动尺寸或滚动范围。粘性求解输入、活动 inset 与合法区间 SHALL NOT 包含 `translate`，粘性最终视觉位移与祖先 `translate` 只在最终视觉阶段累计。累计 SHALL 使用安全有限算法，重复布局结果确定一致。

#### Scenario: 嵌套 translate 按祖先顺序累积
- **WHEN** 三层非固定节点分别设置不同正负 `translate`，并位于具有相对偏移、粘性视觉位移或滚动偏移的祖先内
- **THEN** 每个后代的最终视觉几何依次包含允许的滚动、相对位移、粘性视觉位移及所有祖先与自身 `translate` 的总和，顺序与重复布局结果确定一致

#### Scenario: Absolute 非固定后代累计但不改求解
- **WHEN** 非固定 `Absolute` 节点位于具有 `translate` 的祖先内并使用 inset、自动宽高、margin 与百分比尺寸
- **THEN** 节点最终视觉几何包含祖先 `translate`，但包含块、inset、自动尺寸、margin、百分比换算与滚动范围求解结果不因 `translate` 改变

#### Scenario: 粘性与滚动输入排除 translate
- **WHEN** 粘性节点及其滚动祖先分别设置 `translate` 并存在显式滚动偏移
- **THEN** 粘性求解使用未包含 `translate` 的输入与合法区间，滚动范围只依据正常流与滚动偏移计算，`translate` 仅叠加到最终视觉几何

### Requirement: 固定定位边界重置 translate 并隔离嵌套固定

进入 `Position::Fixed` 时，系统 SHALL 重置祖先累计滚动、祖先相对定位位移、祖先粘性视觉位移、继承 `translate` 与继承裁剪基准。固定节点 SHALL 继续以目标视口作为包含块和裁剪基准，固定节点自身的 `translate` SHALL 作用于其自身及内部非固定后代；固定节点内部的自有 `overflow` 裁剪仍作用于其非固定后代。嵌套 `Position::Fixed` 节点 SHALL 再次重置外层固定节点传播下来的 `translate` 与祖先裁剪，保证外层固定节点的平移不泄漏到内层固定节点。

#### Scenario: 固定节点隔离祖先视觉平移
- **WHEN** 固定节点位于具有 `translate`、相对偏移、粘性位移和滚动偏移的祖先内
- **THEN** 固定节点的最终几何只以目标视口和自身定位/自身 `translate` 计算，不包含祖先滚动、相对、粘性或 `translate`，固定节点及其子树逃逸祖先裁剪

#### Scenario: 固定节点自身 translate 与内部后代
- **WHEN** 固定节点自身设置 `translate`，内部包含正常流、相对、绝对、粘性节点与 `overflow: clip` 容器
- **THEN** 固定节点及其非固定后代整体累计固定节点自身 `translate`，内部每个节点保持自身允许的定位与裁剪语义，固定边界之外的祖先平移不泄漏

#### Scenario: 嵌套固定再次重置
- **WHEN** 固定节点内部包含具有自身 `translate` 的嵌套固定节点，两个固定节点分别声明不同平移
- **THEN** 内层固定节点重新以目标视口为包含块和裁剪基准，不包含外层固定节点的 `translate`，只包含自身定位与自身 `translate`

### Requirement: 裁剪、可见性、显示列表与命中统一消费最终几何

节点自身 `translate` SHALL 更新其终态 `border_box` 与 `content_box`。被祖先裁剪的后代 SHALL 保留完整最终几何，不因裁剪回写布局。节点最终视觉 `border_box` SHALL 裁剪其非固定后代，固定节点及其固定子树 SHALL 按固定边界重置裁剪基准；`clip_rect` SHALL 继续作为唯一公开裁剪几何，`translate` 后的最终边框盒与祖先裁剪区和视口求交后 SHALL 决定 `visible`。移出有效区域的节点 SHALL 不可见且不可命中，移回后 SHALL 恢复。`display_list` 与 `hit_test` SHALL 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，不得重新解析 `transform`、重新累计 `translate` 或重新求交裁剪。

#### Scenario: 平移后裁剪与可见性一致
- **WHEN** 节点位于具有 `overflow: clip`、`Hidden`、`Scroll` 或 `Auto` 的祖先内，并设置使其部分或完全移出有效裁剪区与视口的正负 `translate`
- **THEN** 被裁节点仍保留完整最终几何，`clip_rect` 表示其与祖先有效裁剪区及视口的最终交集，移出无正面积交集时 `visible = false` 且不可命中，移回有正面积交集时恢复可见并可命中

#### Scenario: 显示列表与命中消费同一最终几何
- **WHEN** 对含 `translate`、相对/绝对/固定/粘性、滚动、裁剪边距、重叠兄弟与显式 `z-index` 的布局树调用 `display_list` 和 `hit_test`
- **THEN** 可见节点命令矩形等于最终 `border_box`、命令裁剪等于 `clip_rect`，显示顺序与命中优先级都遵循最终 `stacking_order`，不可见节点无命令且不可命中，查询点命中不因重新计算平移而产生偏移

#### Scenario: 平移节点裁剪非固定后代但不裁剪固定子树
- **WHEN** 具有 `translate` 和 `overflow: clip` 的祖先包含普通后代与固定后代
- **THEN** 祖先最终视觉边框盒按原有裁剪规则裁剪普通非固定后代，固定后代按固定边界重置祖先裁剪与平移并仍使用目标视口裁剪

### Requirement: translate 数值安全、确定性与双后端一致

系统 SHALL 将程序化 `Transform::Translate` 中的 `NaN`、正负无穷按既有 `normalize_signed` 规则归一化为零，将有限极端值钳制到 `±MAX_LAYOUT_EXTENT`，并以 `f64` 中间精度累计后安全转换为公开有限值。公开坐标 SHALL 有限且 `-0.0` 归零，矩形宽高 SHALL 非负，`content_box` SHALL 不越出 `border_box`。零视口、极端嵌套、极大或非有限平移、滚动与裁剪组合 SHALL NOT 导致 panic、非有限矩形或不确定结果。相同输入重复布局 SHALL 逐项一致，CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 并在既有容差内一致，旧零平移基线不得回归。

#### Scenario: 非有限与极端 translate 归一化
- **WHEN** 程序化设置 `Transform::Translate { x: f32::NAN, y: f32::INFINITY }`、负无穷、负零或接近/超过 `MAX_LAYOUT_EXTENT` 的有限值，并连续执行两次布局
- **THEN** 非有限值归零，有限极值被钳制，负零归一化为零，所有公开几何与裁剪有限且无 panic，两次节点、几何、裁剪、可见性、层叠与显示结果逐项相同

#### Scenario: 复杂嵌套场景确定性
- **WHEN** 对同时包含嵌套 `translate`、相对、绝对、固定、粘性、滚动、裁剪边距、空交集与极端视口的视图连续执行布局
- **THEN** 两次结果的节点数量、ID、关系、来源路径、正常流几何、最终几何、裁剪、可见性、层叠顺序与显示命令逐项相同

#### Scenario: CPU 与 GPU 消费同一平移显示列表
- **WHEN** 分别使用 CPU 与 GPU 后端渲染含受限 `translate`、嵌套传播、固定隔离、裁剪与滚动的同一 `DisplayList`
- **THEN** 两个后端在既有容差内产生一致的矩形、裁剪与像素结果，缺省零平移渲染与既有 CPU/GPU 基线不回归

### Requirement: 文档与蓝图记录版本 1.13 的 translate 迭代边界

实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录 `Transform` API、`Style.transform` 级联、`LayoutNode.translate`、受限 `style!` 语法、最终视觉累计、固定隔离、裁剪/命中/双后端证据与版本 `1.13`。文档 SHALL 移除“基础 `transform`/`translate` 完全未实现”的过期声明，所有测试数字与命令必须来自实际运行结果。

#### Scenario: 语言、几何与架构文档一致
- **WHEN** 实现完成后核对 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 与 `docs/verification.md`
- **THEN** 文档一致说明版本 `1.13`、合法与非法 `style!` 语法、`translate` 只影响最终视觉、固定隔离、裁剪/显示/命中消费与真实验证证据

#### Scenario: 过期未实现声明已移除
- **WHEN** 搜索文档中的 `transform`/`translate` 能力说明并核对验证证据
- **THEN** 不再声称基础静态 `translate` 未实现，也不夸大宣称已实现完整 CSS transform 能力

### Requirement: 文档保留完整 CSS transform 与平台非目标边界

文档 SHALL 明确本轮仅实现静态 `transform: translate(...)` 基础子集，并继续将 `rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比、`calc`、完整 CSS transform 包含块或层叠上下文、`clip-path`、grid、文本测量、增量布局、原生窗口、IME、pointer capture 与完整无障碍列为尚未实现。

#### Scenario: 非目标边界保持明确
- **WHEN** 开发者阅读语言、几何、架构与蓝图文档中的 transform 能力说明
- **THEN** 可以区分已实现的受限静态平移与未实现的旋转、缩放、矩阵、百分比、表达式、完整包含块/层叠上下文及平台能力，文档不夸大本轮覆盖范围
