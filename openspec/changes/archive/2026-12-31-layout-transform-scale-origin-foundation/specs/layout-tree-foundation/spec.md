## REMOVED Requirements

### Requirement: 布局计算与显示列表生成保持分层并消费最终几何（版本 1.14）
**Reason**: 有效 transform 已扩展为 Translate/Scale 并新增 `transform_origin`，最终视觉计算由平移累计升级为受限变换链，显示列表仍只消费最终几何。
**Migration**: 改用下方“布局计算与显示列表生成保持分层并消费缩放后最终几何（版本 1.15）”。

### Requirement: 布局树提供完整的最终几何、上下文元数据与稳定标识（版本 1.14）
**Reason**: `LayoutNode` 新增 `translate`、`scale` 与 `transform_origin` 公开字段，需明确各自只含自身贡献或本地解析值，并保持现有标识与上下文元数据兼容。
**Migration**: 改用下方“布局树提供完整缩放几何、Translate/Scale/原点元数据与稳定标识（版本 1.15）”。

### Requirement: 当前像素盒模型产生可查询的边框盒、内容盒与定位包含块（版本 1.14）
**Reason**: 像素盒模型与包含块求解继续使用未缩放几何，Scale 与原点只进入最终视觉阶段，固定条件隔离还需重置祖先缩放链。
**Migration**: 改用下方“当前像素盒模型输出未缩放含块与缩放后最终边框盒/内容盒（版本 1.15）”。

### Requirement: 有效裁剪、可见性与原子层叠顺序由布局树统一表达（版本 1.14）
**Reason**: 裁剪需消费缩放后的祖先最终边框与先本地扩展再缩放的裁剪边距；有效 Scale（含零/负）建立原子上下文，单独原点不建立。
**Migration**: 改用下方“缩放后有效裁剪、可见性与原子层叠顺序由布局树统一表达（版本 1.15）”。

### Requirement: 基础几何类型提供一致、安全的包含与相交查询（版本 1.14）
**Reason**: 缩放、负缩放反射、零缩放与极端值归一化后，几何查询需统一消费已归一化且有限非负的最终矩形。
**Migration**: 改用下方“基础几何类型在缩放归一化后提供一致安全的包含与相交查询（版本 1.15）”。

### Requirement: 命中测试按最终几何与层叠顺序返回最上层可见节点（版本 1.14）
**Reason**: 命中需消费缩放/原点传播后的最终边框盒与裁剪，零缩放不可命中，负缩放使用归一化覆盖区且不得重算变换链。
**Migration**: 改用下方“命中测试按缩放后最终几何与层叠顺序返回最上层可见节点（版本 1.15）”。

### Requirement: 非法或极端数值不会污染布局树、上下文或查询结果（版本 1.14）
**Reason**: 数值安全边界需覆盖 Scale 非有限分量归 `1.0`、原点非有限归 `0.0`、缩放与原点安全钳制、负零和零/负缩放。
**Migration**: 改用下方“非法或极端 Translate/Scale/原点不会污染布局树、上下文或查询结果（版本 1.15）”。

### Requirement: 布局、命中与 transform 上下文保持现有渲染和架构兼容（版本 1.14）
**Reason**: 兼容契约需纳入新增 Scale、`transform_origin`、公开字段、缩放裁剪与旧零平移基线，同时保持单一显示列表和架构红线。
**Migration**: 改用下方“布局、命中与 Translate/Scale/原点上下文保持现有渲染和架构兼容（版本 1.15）”。

### Requirement: 布局真值与版本 1.14 限制具备可执行文档和验证证据
**Reason**: 文档与版本证据需升级到 `1.15`，补充受限缩放/原点语义、未缩放求解和剩余变换非目标。
**Migration**: 改用下方“布局真值与版本 1.15 限制具备可执行文档和验证证据”。

## ADDED Requirements

### Requirement: 布局计算与显示列表生成保持分层并消费缩放后最终几何（版本 1.15）
系统 SHALL 保持 `compute_layout`、`compute_layout_with_scroll_offsets` 与 `LayoutTree::display_list` 的分层契约。布局阶段 MUST 从原始 `Style.transform.is_some()` 判定有效 transform 并独立解析 `transform_origin`，不得用 `LayoutNode` 值反推存在性，并统一求解未缩放布局、受限变换链、缩放后几何、`clip_rect`、`visible` 与 `stacking_order`。显示列表阶段 SHALL NOT 重解析样式、几何、包含块、裁剪或层叠，只消费最终节点字段；`build_display_list` 等同零偏移布局后调用 `display_list`，CPU/GPU 消费同一 `DisplayList`。

#### Scenario: 同一缩放布局结果直接驱动显示列表

- **WHEN** 对含 Translate/Scale、显式原点、零/负缩放、五类定位、混合轴溢出、滚动、粘性、裁剪边距与条件固定的视图布局后调用 `display_list`
- **THEN** 每个可见命令只使用布局树最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order`，显示阶段不重新解析样式、祖先链、缩放、原点、裁剪或层叠

#### Scenario: 兼容入口与显式滚动布局一致

- **WHEN** 分别调用 `build_display_list`、`compute_layout(...).display_list()` 与空偏移映射的显式滚动布局再生成显示列表
- **THEN** 三者的目标、清屏颜色、命令数量、顺序、几何、颜色与裁剪字段完全一致

### Requirement: 布局树提供完整缩放几何、Translate/Scale/原点元数据与稳定标识（版本 1.15）
系统 SHALL 提供公开 `LayoutTree`、`LayoutNode` 与 `LayoutNodeId`。每个节点 SHALL 可查询唯一标识、树关系、来源视图快照、`source_path`、未缩放与缩放后几何、`clip_rect`、`visible`、层叠、定位/滚动/溢出元数据，以及 `translate`（仅自身 Translate）、`scale`（仅自身 Scale）与本地已解析 `transform_origin`。`LayoutNode.overflow` SHALL 保持 `Visible < Clip < Hidden < Auto < Scroll` 聚合投影。变换、原点、滚动与裁剪 SHALL NOT 改变树关系、`children` 顺序、`source_path`、`z_index` 或单次修订内节点身份，相同输入重复布局须逐项确定。

#### Scenario: LayoutNode 公开自身缩放、原点与上下文元数据

- **WHEN** 对含缺省、Translate、Scale、负/零缩放、缺省/显式原点、祖先滚动与混合轴溢出的视图连续执行两次布局
- **THEN** 两次结果逐项相同，`translate` 只反映自身 Translate，`scale` 只反映自身 Scale，`transform_origin` 为本地已解析原点，最终几何、裁剪、可见性、层叠上下文与顺序均完整公开

#### Scenario: 缩放不改变树身份与来源结构

- **WHEN** 对含正常流、五类定位、滚动、粘性、嵌套缩放与原点切换的视图计算布局
- **THEN** 每个节点的父节点、子节点顺序、`source_path`、`z_index` 与当前修订内身份保持稳定，视觉缩放、归一化与包含块切换不改变源树结构

### Requirement: 当前像素盒模型输出未缩放含块与缩放后最终边框盒/内容盒（版本 1.15）
系统 SHALL 保持既有像素盒模型、flex、自动尺寸、`box-sizing`、`min/max`、gap 与百分比求解；`Sticky` 与 `Static` 等价参与正常流，`Absolute`/`Fixed` 不贡献父级正常流尺寸。正常流、滚动、粘性求解、相对偏移与绝对/固定包含块 MUST 使用未缩放几何；固定包含块取最近有效 transform 祖先的未缩放 `content_box`，否则回退视口。`Translate`/`Scale` 只进入最终视觉阶段，最终 `border_box` 按轴端点归一化，`content_box` 按 padding 从最终边框内缩且不越界；无有效 transform 祖先的固定节点隔离祖先滚动、视觉位移、变换链与裁剪。

#### Scenario: 正常流与包含块在缩放前后保持未缩放求解

- **WHEN** 对同一布局分别应用 Translate、Scale、负/零缩放和不同 `transform_origin`，并包含 Absolute/Fixed/Sticky 后代与滚动
- **THEN** 正常流位置、父尺寸、flex 布局、margin/padding、滚动范围/偏移、粘性输入及绝对/固定包含块逐项不变，只有最终视觉几何、裁剪与层叠结果按 transform 变化

#### Scenario: 缩放后边框盒与内容盒归一化

- **WHEN** 节点声明负缩放、零轴缩放、显式原点与 padding，并位于缩放祖先内
- **THEN** 最终 `border_box` 四端点按轴取 min/max、宽高非负、负零归零；`content_box` 从最终边框按 padding 内缩且不越界；含零缩放轴或空裁剪时 `visible = false`

### Requirement: 缩放后有效裁剪、可见性与原子层叠顺序由布局树统一表达（版本 1.15）
布局树 SHALL 在最终视觉阶段统一计算 `clip_rect`、`visible`、层叠上下文与 `stacking_order`。每个非 `Visible` 轴 SHALL 使用缩放后祖先边界求交，其中 `Clip` 轴先在本地未缩放边框按归一化边距扩展再随节点与祖先缩放；固定节点仅在无有效 transform 祖先时重置为视口裁剪。节点 SHALL 仅在最终边框与 `clip_rect` 均有正面积且内容盒非负时可见。根始终建立上下文；非根仅由整数 `z-index` 或有效 `Translate`/`Scale` 建立，单独 `transform_origin` 与定位/溢出/滚动 MUST NOT 建立；自动 transform 上下文作为正常流原子组。

#### Scenario: 缩放祖先裁剪与裁剪边距顺序

- **WHEN** 多层缩放祖先使用混合逐轴溢出与 `overflow-clip-margin`，后代位于本地扩展区但部分超出缩放后祖先边界
- **THEN** 裁剪边距只在本地 `Clip` 轴扩展并随节点/祖先缩放，最终 `clip_rect` 为各缩放后边界逐轴交集；完整节点几何保留，`visible` 仅在正交集与非零宽高时成立

#### Scenario: 零/负缩放与层叠上下文组合

- **WHEN** 测试仅 `transform_origin`、`translate(0, 0)`、`scale(0)`、负缩放、整数 z-index 与溢出祖先的非根节点
- **THEN** 仅原点与溢出不建立上下文，三种有效 transform 建立原子或整数组上下文；零缩放节点可见性为 false 但仍保持上下文结果，负缩放按归一化范围参与排序与显示

### Requirement: 基础几何类型在缩放归一化后提供一致安全的包含与相交查询（版本 1.15）
`rgui-graphics-core` SHALL 提供 `Point` 并由 `rgui_lang` 根模块重导出，`Rect` 提供点包含与矩形相交查询。`Rect::contains(Point)` 使用左/上包含、右/下不包含的半开语义；`Rect::intersection(Rect)` 仅在两矩形具正面积重叠时返回交集，边界接触不视为相交。逐轴裁剪、缩放后祖先最终边框、`Clip` 边距本地扩展、条件固定、零/负缩放归一化后的最终 `clip_rect` 与命中/显示命令 SHALL 复用同一几何语义；非有限输入安全返回 `false`/`None`。所有公开矩形 SHALL 保持有限、宽高非负且 `-0.0` 归零。

#### Scenario: 半开包含、正面积相交与缩放归一化

- **WHEN** 对普通、负缩放反射和零轴缩放得到的矩形调用边界点包含与边界接触/正面积相交查询
- **THEN** 仅左/上边界被包含、右/下不包含；接触或零面积返回 `None`、正面积返回有限交集；零轴矩形不包含任何点且端点顺序归一化

#### Scenario: 非法几何与逐轴裁剪保留 Visible 轴

- **WHEN** 对含 `NaN`/无穷的矩形或点查询，以及混合 `Visible`/`Clip`/`Hidden`/`Scroll`/`Auto` 且带缩放边距的祖先执行裁剪
- **THEN** 非法输入安全返回 `false`/`None`；每个非 `Visible` 轴缩放后独立求交，仅 `Clip` 轴在本地先扩展，`Visible` 轴保留继承区间

### Requirement: 命中测试按缩放后最终几何与层叠顺序返回最上层可见节点（版本 1.15）
系统 SHALL 提供 `LayoutTree::hit_test(Point) -> Option<LayoutNodeId>`。命中 SHALL 忽略非有限查询点、不可见节点与零面积节点，按最终 `stacking_order` 从高到低检查，仅当点同时位于最终有效 `clip_rect` 与最终视觉 `border_box` 内时返回最上层唯一可见节点。负缩放使用端点归一化后的最终覆盖区；含零缩放轴的节点宽/高为零、不可命中；`clip_rect` 已包含缩放后裁剪、本地先扩展后缩放的边距、条件固定与祖先/自身变换链。命中阶段 SHALL NOT 重新解析样式、`scale`/`transform_origin`、推断零平移、重算包含块或裁剪；背景色与边框存在性不影响资格，命中几何与 `display_list` 最终几何逐项一致。

#### Scenario: 缩放、裁剪与层叠命中一致

- **WHEN** 多个含整数 z-index、自动原子上下文、负缩放、零缩放、原点与缩放裁剪的节点在查询点重叠
- **THEN** 命中按 `stacking_order` 返回唯一最上层可见节点，命令矩形与裁剪逐项匹配；零缩放或空交集节点不命中，负缩放命中归一化覆盖区

#### Scenario: 非法查询点与非有限输入安全

- **WHEN** 以含 `NaN`/无穷的查询点调用 `hit_test`，或查询原缩放前位置、仅位于缩放后被裁剪区域外的点
- **THEN** 返回 `None`，不 panic，也不触发显示、焦点或交互副作用

### Requirement: 非法或极端 Translate/Scale/原点不会污染布局树、上下文或查询结果（版本 1.15）
系统 SHALL 对所有布局求解、滚动/粘性、包含块判定、Translate/Scale/原点、变换链、缩放裁剪、层叠与几何查询使用 `f64` 中间精度并做有限检查与安全钳制。Translate 非有限分量经 `normalize_signed` 归零、有限极端值钳制到 `±MAX_LAYOUT_EXTENT`；Scale 非有限分量归一化为 `1.0`、有限极端值钳制到安全上限；`transform_origin` 非有限分量归一化为 `0.0`、有限极端值钳制到安全上限；`overflow_clip_margin` 负值/非有限归零、正有限钳制，仅 `Clip` 轴扩展。全部公开坐标、尺寸、缩放、原点、矩形与裁剪 SHALL 有限、负零归零、宽高非负，`content_box` 不越界；零视口、极端嵌套、零/负缩放、显式零点与重复布局不得产生 `NaN`、无穷、panic 或非确定结果。

#### Scenario: 非有限/极值程序化变换归一化

- **WHEN** 程序化构造含 `NaN`、正负无穷与 `f32` 极值的 Translate、Scale、`transform_origin` 及极端 padding/滚动/裁剪组合
- **THEN** Translate 非有限归零、Scale 非有限归 `1.0`、原点非有限归 `0.0`，有限极值钳制到安全上限，全部公开字段有限、负零归零且宽高非负

#### Scenario: 极端嵌套重复布局与查询确定

- **WHEN** 对含零视口、极端/非有限 inset/偏移、多层正负/零缩放、原点、缩放裁剪、条件固定与粘性的视图连续布局两次并查询显示和命中
- **THEN** 两次节点、ID、关系、正常流/最终几何、裁剪、可见性、层叠顺序、显示命令与命中结果逐项一致且无 panic

### Requirement: 布局、命中与 Translate/Scale/原点上下文保持现有渲染和架构兼容（版本 1.15）
系统 SHALL 保持现有组件包、垂直切片、CPU/GPU 渲染契约与向下无环依赖不变。既有 `Style`、`LayoutNode` 与布局入口 SHALL 通过新增兼容字段扩展 `transform_origin`、`translate`、`scale`、`Transform::Scale` 与根模块 `Point` 重导出；缺省样式、无 transform、零滚动、零边距、显式 `translate(0, 0)` 与 `scale(1)` 的旧几何/命中/像素基线保持兼容（有效 transform 上下文差异除外）。含 Translate/Scale/原点、零/负缩放、裁剪边距、混合轴、五类定位、滚动、粘性、条件固定与原子上下文的布局 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 共同消费，在既有容差内一致；命中与绘制使用同一最终几何。工作区 SHALL NOT 引入新 crate/第三方依赖、反向/循环依赖、运行期 HTML/CSS/JS 解析器、`unsafe`、JIT 或 tracing GC。

#### Scenario: 旧基线与 1.15 缩放场景均保持兼容

- **WHEN** 运行既有布局、组件、垂直切片与双后端测试，并加入含 Scale、原点、负/零缩放、缩放裁剪、条件固定与混合轴的场景
- **THEN** 无 transform 零偏移基线不回归，新场景生成单一显示列表且 CPU/GPU 在既有容差内一致，命中几何与命令矩形/裁剪一致

#### Scenario: 依赖与安全红线通过

- **WHEN** 执行 workspace 依赖策略、运行期依赖审计与源码静态检查
- **THEN** 依赖保持向下无环、无新增 crate 与禁用运行期引擎，源码无 `unsafe`，CPU/GPU 不存在后端特异的缩放解释

### Requirement: 布局真值与版本 1.15 限制具备可执行文档和验证证据
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录版本 `1.15` 的 `Transform::Scale`、`transform_origin`、受限宏语法、原点解析、非交换组合链、未缩放布局/滚动/包含块、负/零缩放归一化、裁剪边距顺序、显示/命中/双后端结果、实际验证命令与剩余差距。文档 SHALL 移除“缩放与原点完全未实现”等过期声明，并明确 `rotate`、`skew`、多函数列表、百分比/`calc`、三维、边框/圆角/文本/描边缩放、`clip-path`、滚动条、grid、文本测量与增量布局仍未实现。

#### Scenario: 文档准确描述 1.15 布局真值

- **WHEN** 开发者阅读语言、几何、架构、蓝图与验证文档
- **THEN** 可确认 Scale/原点公开模型、编译期语法、未缩放求解、最终视觉顺序、负/零缩放与裁剪/命中语义，版本记录为 `1.15`，非目标无过期声明

#### Scenario: 蓝图与实测验证证据一致

- **WHEN** 验证完成后核对蓝图第 6.1/6.4 节、成熟度/版本表、验证记录与真实命令输出
- **THEN** 能力、剩余差距、版本 `1.15`、测试数量、CPU/GPU 一致性、审查与安全门禁结果均与实际执行一致
