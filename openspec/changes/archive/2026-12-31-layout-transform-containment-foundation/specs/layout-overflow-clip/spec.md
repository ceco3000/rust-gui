## REMOVED Requirements

### Requirement: overflow clip 静态裁剪且不建立滚动容器
**Reason**: `Clip` 对固定后代的裁剪并非无条件生效；1.14 中固定节点及其子树仅在路径上不存在有效 `Style.transform` 祖先时逃逸祖先 `Clip`，存在有效 `transform` 祖先时按普通累计路径被裁剪。
**Migration**: 改用下方“overflow clip 保持静态非滚动身份且不建立层叠上下文”。

### Requirement: Clip 与定位、视口及固定子树组合
**Reason**: 固定定位包含块改为优先取最近有效 `Style.transform` 祖先的 `content_box`，且 `Clip` 裁剪隔离取决于路径上是否存在有效 `transform` 祖先；旧条款无条件重置固定边界。
**Migration**: 改用下方“Clip 按有效 transform 祖先 content_box 组合定位、视口与条件固定隔离”。

### Requirement: 五变体兼容、数值安全与双后端一致
**Reason**: 兼容性与数值边界现在还必须覆盖有效 `Style.transform` 判定、显式零平移、`Auto` 原子上下文、根/自身 `transform` 候选及条件固定隔离。
**Migration**: 改用下方“五变体兼容、条件固定、数值安全与双后端一致（版本 1.14）”。

### Requirement: 文档与验证证据记录 overflow clip 迭代边界
**Reason**: 文档必须升级至版本 `1.14`，移除固定始终以视口为包含块、固定始终逃逸祖先 `Clip` 以及 `transform` 不参与包含块或层叠上下文的过期声明。
**Migration**: 改用下方“文档与验证证据记录版本 1.14 overflow clip 迭代边界”。

## ADDED Requirements

### Requirement: overflow clip 保持静态非滚动身份且不建立层叠上下文
每个轴为 `Clip` 的节点 SHALL 只在该轴裁剪符合条件后代，SHALL NOT 裁剪自身，不施加任何滚动平移，该轴最大滚动范围恒为 `0`，且 SHALL NOT 被当作可滚动容器。固定后代仅在路径上不存在有效 `Style.transform` 祖先时逃逸祖先 `Clip`；存在有效 `Style.transform` 祖先时 SHALL 沿普通累计路径受祖先 `Clip` 约束。`Clip` SHALL NOT 进入滚动范围计算、粘性定位的同轴滚动祖先选择、运行时滚轮祖先选择或 `source_path` 滚动键保留条件；这些能力只接受 `Scroll`/`Auto`。`Clip` 与 `Hidden` 均不滚动，但 `Clip` 保持独立公开变体与确定性聚合身份，容器自身永不因自身溢出裁剪或移动。有效 `Style.transform` 严格由 `Style.transform.is_some()` 判定，包括显式 `translate(0, 0)`，不得由 `LayoutNode.translate == (0.0, 0.0)` 推断；有效 `transform` SHALL NOT 改变 `Clip` 身份、布局、滚动范围、滚动偏移或裁剪边距，只在既定包含块、层叠上下文与最终视觉裁剪中生效。`Clip` 等任何 `overflow` 模式本身 SHALL NOT 创建层叠上下文；非根节点仅在显式整数 `z-index` 或有效 `Style.transform` 时建立上下文，有效 `transform` 且 `z-index: auto` 时为原子正常流上下文。

#### Scenario: 有效 transform 不改变 Clip 静态身份与滚动边界

- **WHEN** 一个节点设置 `overflow_x: clip` 与 `overflow_y: hidden`，分别使用缺省 `transform`、显式 `translate(0, 0)` 和非零有效 `transform`，并对其派发滚轮事件与执行同步
- **THEN** 三种布局中该节点两轴最大滚动范围均为 `0`，滚轮与同步均不选择该节点，`Clip` 身份、裁剪边距与滚动偏移不变，有效 `transform` 只进入最终几何、包含块与层叠上下文判定

#### Scenario: overflow clip 本身不建立层叠上下文而有效 transform 建立原子上下文

- **WHEN** 一个非根节点仅设置 `overflow: clip` 且没有整数 `z-index` 或有效 `transform`，另一个节点设置 `overflow: clip` 并声明显式 `translate(0, 0)`
- **THEN** 前者 `stacking_context = false`，后者 `stacking_context = true` 且作为正常流组中的原子上下文，内部负/正常/正后代不逃逸到外层

#### Scenario: 固定后代按有效 transform 祖先条件选择裁剪路径

- **WHEN** `Clip` 祖先内包含固定节点，分别构造路径上无有效 `transform` 祖先与存在显式零平移静态祖先两种布局
- **THEN** 无候选祖先时固定节点以目标视口裁剪并逃逸祖先 `Clip`，存在候选祖先时固定节点以该祖先 `content_box` 为包含块并按普通路径受祖先 `Clip` 与裁剪边距约束

### Requirement: Clip 按有效 transform 祖先 content_box 组合定位、视口与条件固定隔离
系统 SHALL 按祖先滚动、相对、粘性、祖先与自身 `translate` 的固定顺序得到最终视觉边框盒，再应用 `Clip` 与裁剪边距的逐轴有效裁剪；定位包含块、尺寸与原点求解 SHALL NOT 读取 `Clip`、裁剪边距或 `translate`。绝对定位包含块 SHALL 取最近满足 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先的 `content_box`；固定定位包含块 SHALL 取最近有效 `Style.transform` 祖先的 `content_box`，不存在候选时回退目标视口。根节点或节点自身的有效 `transform` SHALL 仅作为其内部后代候选，不使节点成为自己的包含块。固定节点及其固定子树仅在路径上不存在有效 `Style.transform` 祖先时 SHALL 将两轴裁剪区间重置为目标视口并隔离祖先 `Clip`、裁剪边距、其他裁剪与继承 `translate`；存在最近有效 `transform` 祖先时 SHALL 以该祖先 `content_box` 为包含块并沿普通路径累计祖先滚动、相对、粘性、`translate` 与裁剪，不重置祖先裁剪基准。固定节点自身 `translate` 始终保留，内部自有 `Clip` 与边距继续按最终边框盒裁剪，嵌套固定再次按最近候选判定。`Clip`、扩展区间、有效 `transform` 与条件固定隔离 SHALL NOT 改变 `z_index`、`stacking_order` 或父子关系；`Clip` 不创建层叠上下文，也不成为滚动参考，仅显式整数 `z-index` 或有效 `Style.transform` 按规范创建层叠上下文。

#### Scenario: 固定子树在无有效 transform 祖先时逃逸祖先 Clip 与裁剪边距

- **WHEN** 一个设置 `overflow: clip`、非零 `overflow-clip-margin` 与受限 `translate` 的祖先包含固定节点，固定节点位于祖先裁剪区外但在目标视口内，且路径上没有有效 `Style.transform` 祖先
- **THEN** 固定节点及其固定子树不继承祖先 `Clip` 或裁剪边距、不累计祖先 `translate`，保留自身 `translate` 并以目标视口裁剪，固定子树内部自有 `Clip` 与边距仍按本地规则生效

#### Scenario: 固定节点在有效 transform 祖先内使用其 content_box 并受 Clip 约束

- **WHEN** 一个 `Position::Static` 且声明显式 `translate(0, 0)` 的祖先设置 `overflow: clip` 与非零裁剪边距，其 `content_box` 为 `(10, 20, 120, 80)`，内部固定节点使用百分比 inset 并部分越出扩展裁剪区
- **THEN** 固定节点以该祖先 `content_box` 求解定位并沿普通累计路径受其 `Clip` 扩展区间裁剪，越出部分不可见且不可命中，不以目标视口重置裁剪或跳过候选祖先

#### Scenario: Clip 与有效 transform 独立于层叠顺序

- **WHEN** 对比两个仅具有相同 `Clip`、滚动与受限 `translate` 的节点，其中一个声明显式 `translate(0, 0)`，另一个不声明 `transform`，并组合显式整数 `z-index`
- **THEN** `Clip` 与裁剪边距不改变任何节点的 `z_index` 或 `stacking_context`，仅有效 `transform` 在 `z-index: auto` 时建立原子上下文，显式整数所在负/正常/正组及同值源先序保持不变

### Requirement: 五变体兼容、条件固定、数值安全与双后端一致（版本 1.14）
系统 SHALL 对有效 `Style.transform` 判定、包含块选择、`Auto` 原子排序、`Transform::Translate` 归一化、最终边框累计、裁剪边距归一化、最终边框区间两端扩展、视口与其他祖先逐轴求交、空交集与可见性使用有限、确定、无 panic 的算法。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零、有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；非有限或负 `overflow_clip_margin` SHALL 归一化为 `0.0`，正有限值 SHALL 安全钳制到 `MAX_LAYOUT_EXTENT`，中间累计、扩展与交集 SHALL 使用 `f64` 且所有公开坐标、边界、平移与裁剪保持有限、负零归零、宽高非负。无有效 `transform` 祖先的既有溢出兼容语义、缺省样式、零滚动偏移、零边距与零 `translate` 布局的几何、显示、命中与 CPU/GPU 像素基线 SHALL 保持兼容；存在有效 `transform` 祖先、根/自身候选、显式零平移、`Auto` 原子上下文与条件固定隔离的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端裁剪边距与条件固定重复布局确定有限

- **WHEN** 对包含零视口、负值/`NaN`/无穷/极大裁剪边距、五变体混合轴、嵌套 `Clip`、有效 `transform` 祖先、根/自身候选、条件固定与极大 padding/min/max 的视图连续执行两次布局
- **THEN** 边距与平移按规则归一化并钳制，两次节点、ID、关系、正常流与最终几何、`clip_rect`、可见性、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 非有限与极端 translate 归一化且决定条件固定路径

- **WHEN** `Clip` 容器、固定节点及其祖先分别设置含 `NaN`、正负无穷、`-0.0`、显式零平移与 `f32` 极值的 `Transform::Translate`，并连续执行两次布局
- **THEN** 非有限分量归零、有限极值钳制、负零归零；`Style.transform = Some(Translate { x: 0.0, y: 0.0 })` 仍触发有效 `transform` 包含块与上下文路径而 `None` 不触发，两次公开几何、裁剪与显示逐项一致且无 panic

#### Scenario: Clip 与条件固定双后端一致且无 transform 基线不回归

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含 `overflow: clip`、裁剪边距、嵌套混合轴裁剪、有效 `transform` 祖先、显式零平移、`Auto` 原子上下文与条件固定隔离的同一 `DisplayList`，并回归无 `transform` 的既有溢出、缺省样式与零平移基线
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，旧基线不回归，依赖拓扑与安全红线保持不变

### Requirement: 文档与验证证据记录版本 1.14 overflow clip 迭代边界
实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础语法与级联、仅 `Clip` 轴扩展、五变体聚合优先级、有效 `Style.transform.is_some()` 判定与显式零平移差异、`Auto` 原子上下文、绝对/固定 `content_box` 候选、条件固定裁剪隔离、包含受限 `translate` 的最终边框裁剪、版本 `1.14`、实际验证命令与结果。文档 SHALL 移除固定始终以视口为包含块、固定始终逃逸祖先 `Clip` 以及 `transform` 不参与包含块或层叠上下文的过期声明，不得把本轮描述为完整 CSS 溢出或 transform 系统，并保留 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`/scroll coupling、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform、grid 或增量布局等非目标。

#### Scenario: 文档与真实验证一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明 `Overflow::Clip`、`overflow-clip-margin` 基础子集、受限 `translate` 最终裁剪、静态裁剪与非滚动身份、有效 `transform` 包含块与原子上下文、条件固定隔离和混合轴裁剪规则，版本为 `1.14`，所有测试数字、双后端结果与命令均来自实际运行结果，非目标边界准确且无过期声明
