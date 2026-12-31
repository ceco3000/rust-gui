## REMOVED Requirements

### Requirement: 五变体 Overflow 公开类型与逐轴级联（版本 1.14）
**Reason**: 1.15 新增 Scale 与独立 `transform_origin`，需保持溢出、边距、变换与原点各自独立级联。
**Migration**: 改用下方“五变体 Overflow 公开类型与逐轴级联（版本 1.15）”。

### Requirement: style! 编译期五关键字溢出与有效 transform 映射（版本 1.14）
**Reason**: `style!` 现接受受限 `scale(...)` 与 `transform-origin`，并继续拒绝其余未支持语法。
**Migration**: 改用下方“style! 编译期五关键字溢出与 Translate/Scale/原点映射（版本 1.15）”。

### Requirement: ScrollOffset 公开类型与逐轴确定性归一化（版本 1.14）
**Reason**: 需明确 Translate/Scale/原点均不参与滚动范围或偏移归一化。
**Migration**: 改用下方“ScrollOffset 公开类型与逐轴确定性归一化（版本 1.15）”。

### Requirement: compute_layout 兼容入口与显式滚动布局确定性（版本 1.14）
**Reason**: 最终几何需按缩放/原点与固定条件重算，但正常流与滚动求解保持未缩放且入口兼容。
**Migration**: 改用下方“compute_layout 兼容入口与显式滚动布局确定性（版本 1.15）”。

### Requirement: Scroll/Auto 滚动身份、Clip 非滚动与有效 transform 独立（版本 1.14）
**Reason**: 有效 transform 集合扩展为 Translate/Scale（含零/负缩放），仅原点声明仍不构成有效 transform 或滚动身份。
**Migration**: 改用下方“Scroll/Auto 滚动身份、Clip 非滚动与有效 transform/Scale 独立（版本 1.15）”。

### Requirement: 滚动偏移仅进入最终几何且布局与 transform 上下文分层（版本 1.14）
**Reason**: 滚动基准之后还需按确定顺序消费自身与祖先缩放/原点链，且不得写回滚动或包含块求解。
**Migration**: 改用下方“滚动偏移仅进入最终几何且布局与缩放上下文分层（版本 1.15）”。

### Requirement: 滚动容器内粘性求解与有效 transform 条件固定组合（版本 1.14）
**Reason**: 粘性求解保持未缩放，最终粘性位移随自身/祖先缩放链与缩放裁剪统一消费。
**Migration**: 改用下方“滚动容器内未缩放粘性求解与有效 transform/Scale 条件固定组合（版本 1.15）”。

### Requirement: 固定节点在无有效 transform 祖先时隔离祖先滚动（版本 1.14）
**Reason**: 存在有效 Scale 祖先时固定节点需消费祖先滚动与缩放链，且无候选时同时重置缩放链与裁剪。
**Migration**: 改用下方“固定节点在无有效 transform 祖先时隔离祖先滚动并重置缩放链（版本 1.15）”。

### Requirement: 最终几何统一驱动滚动、条件固定、原子层叠显示与命中（版本 1.14）
**Reason**: 最终几何需处理负缩放归一化、零缩放不可见不可命中与缩放后裁剪交集。
**Migration**: 改用下方“缩放后最终几何统一驱动滚动、条件固定、原子层叠显示与命中（版本 1.15）”。

### Requirement: 滚动布局数值安全、条件固定、双后端一致与架构红线（版本 1.14）
**Reason**: 数值安全与双后端契约必须覆盖 Scale/原点、负/零缩放、先扩展后缩放裁剪和旧基线。
**Migration**: 改用下方“滚动布局数值安全、条件固定、双后端一致与架构红线（版本 1.15）”。

### Requirement: 交互运行时滚轮与同步消费 1.14 条件固定与原子层叠结果（版本 1.14）
**Reason**: 运行时需消费 1.15 缩放后最终几何、零/负缩放命中与一次性重算结果。
**Migration**: 改用下方“交互运行时滚轮与同步消费 1.15 条件固定、原子层叠与缩放结果（版本 1.15）”。

### Requirement: 文档与验证证据记录版本 1.14 滚动容器边界
**Reason**: 文档与验证需升级至 1.15 并记录缩放原点对滚动最终视觉的影响。
**Migration**: 改用下方“文档与验证证据记录版本 1.15 滚动容器边界”。

## ADDED Requirements

### Requirement: 五变体 Overflow 公开类型与逐轴级联（版本 1.15）
系统 SHALL 公开五变体 `Overflow`、`ScrollOffset`、`Style.overflow/overflow_x/overflow_y/overflow_clip_margin/transform/transform_origin` 与 `LayoutNode` 对应权威及兼容字段。逐轴解析与跨规则级联 SHALL 保持轴字段优先于同规则简写、后简写重置两轴、后轴字段覆盖单轴、`None` 保留旧值；边距、`transform` 与 `transform_origin` SHALL 独立级联。显式 `Translate(0,0)`、`Scale(0)`、负缩放与 `None` SHALL 在原始 `Option` 层保持可区分，溢出级联不得改写。

#### Scenario: 五变体与边距、变换、原点独立合并

- **WHEN** 从根模块匹配五变体并合并溢出简写/轴字段/边距，同时保留显式 `scale(0)` 与独立 `transform-origin` 覆盖
- **THEN** 各溢出字段按声明顺序合并，边距、Scale 与原点分别只由各自字段覆盖，无任何字段被折叠或缺省化

#### Scenario: 显式零值与缺省保持区分

- **WHEN** 基础样式分别设置 `transform: None`、`translate(0, 0)` 与 `scale(0)`，再应用仅含溢出/边距/原点的规则
- **THEN** 溢出字段相同，但三种 `Style.transform` 仍分别为 `None`、`Some(Translate)` 与 `Some(Scale)`，原点规则不改变存在性

### Requirement: style! 编译期五关键字溢出与 Translate/Scale/原点映射（版本 1.15）
`style!` SHALL 编译期解析五关键字 `overflow`/`overflow-x`/`overflow-y`、受限非负 `overflow-clip-margin` 与受限 `transform: translate(...)`/`scale(...)` 及 `transform-origin: <x> <y>`，直接展开为公开字段与枚举字面量。溢出声明按源码顺序折叠，重复属性取最后，`-0.0` 归零，不得生成运行期解析。`scale(0)`、负缩放与显式零平移保持 `Some`；百分比、单位、关键字、表达式、科学计数法、非有限值、畸形参数及未支持的 `rotate`/`skew`/多函数 SHALL 编译失败并给出属性语境诊断。

#### Scenario: 溢出、缩放与原点按源码顺序展开

- **WHEN** `style!` 声明五个溢出关键字、`overflow-clip-margin: 6px`、`transform: scale(-1, 0.5)` 与 `transform-origin: 10px 20`，并在同规则重复覆盖溢出与原点
- **THEN** 宏展开为最后一次声明对应的字面量，溢出轴按源码顺序折叠，`scale(-1, 0.5)` 保持 `Some`，不产生运行期解析

#### Scenario: 畸形溢出与未支持变换编译失败

- **WHEN** `style!` 收到空溢出、错误大小写、负边距、`transform: scale(50%)`、`transform-origin: center` 或 `rotate`
- **THEN** 编译失败并给出对应属性语境错误

### Requirement: ScrollOffset 公开类型与逐轴确定性归一化（版本 1.15）
`ScrollOffset { pub x: f32, pub y: f32 }` SHALL 公开并重导出，支持既定 trait 与 `(0.0, 0.0)` 缺省。每轴 SHALL 独立归一化：非有限归零、负值归零、正有限先钳制到 `MAX_LAYOUT_EXTENT` 再钳制到该轴最大滚动范围，使用 `f64` 中间精度。滚动范围与归一化 SHALL 只读取未缩放基础几何，不读取 Translate、Scale、`transform_origin` 或它们的最终视觉尺寸；缩放不改变某轴滚动身份或范围。

#### Scenario: 非有限滚动与缩放独立归一化

- **WHEN** 可滚动容器同时带 `scale(3, -2)`、非零/非有限 Translate 与原点，并输入 `ScrollOffset { x: NaN, y: 40.0 }`、负值和超范围值
- **THEN** x/y 各按未缩放范围独立归一化，缩放/原点不参与滚动上限或偏移计算，结果有限、非负且不超过上限

#### Scenario: 零缩放不扩大滚动范围

- **WHEN** 对同一容器分别使用缺省与 `scale(0)`，滚动内容布局尺寸相同
- **THEN** 两轴滚动范围相同、偏移归一化相同，仅最终视觉缩放几何不同

### Requirement: compute_layout 兼容入口与显式滚动布局确定性（版本 1.15）
系统 SHALL 保持 `compute_layout`、`compute_layout_with_scroll_offsets` 与 `LayoutTree::display_list` 分层和签名兼容。布局阶段 SHALL 从未缩放基础几何求解正常流、五类定位、滚动范围/偏移、粘性、包含块与条件固定，再以确定顺序生成缩放/原点归一化后的最终边框、裁剪、可见性与 `stacking_order`；显示阶段不得重新解析样式或重算缩放、原点、滚动、包含块、裁剪和层叠。相同视图、样式、视口与偏移映射重复布局 SHALL 逐项一致。

#### Scenario: 兼容入口与显式流程一致

- **WHEN** 分别通过 `compute_layout`、零偏移显式入口与 `build_display_list` 处理含缩放、滚动、粘性和条件固定的视图
- **THEN** 三者最终节点、几何、裁剪、可见性、层叠顺序与显示命令完全一致

#### Scenario: 显式滚动加缩放重复布局确定

- **WHEN** 使用非零偏移对含祖先/自身 Scale、负缩放、原点、Trim Clip 边距与固定节点的视图连续布局两次
- **THEN** 滚动偏移只施加一次且最终缩放链顺序固定，两次全部输出逐项一致

### Requirement: Scroll/Auto 滚动身份、Clip 非滚动与有效 transform/Scale 独立（版本 1.15）
滚动身份 SHALL 仅由该轴 `Scroll`/`Auto` 产生；`Clip`/`Hidden`/`Visible` SHALL 不建立滚动键、范围或滚轮目标。根、整数 `z-index` 或有效 Translate/Scale（含零/负缩放）SHALL 建立层叠上下文与包含块候选，仅 `transform_origin` 或 `Sticky` SHALL NOT；有效 transform 存在性 SHALL NOT 改写任意溢出字段、边距、滚动身份或范围。固定节点无有效 transform 祖先时回退视口并隔离祖先滚动，有候选时使用其未缩放 `content_box` 并消费祖先滚动与缩放链。

#### Scenario: Clip 与原点不产生滚动身份

- **WHEN** 节点分别使用两轴 `Clip`、`Hidden`、`Visible` 并声明 `scale(2)`，另一节点声明 `transform-origin` 与 y=`Scroll`
- **THEN** 仅后者 y 轴建立滚动身份；前者即使有缩放也不是滚动容器；原点不使任何轴可滚动

#### Scenario: 有效 Scale 祖先成为固定候选但不改写滚动

- **WHEN** 带 `scale(2)` 与滚动内容的静态祖先包含固定节点，并另有一个无有效 transform 祖先的固定节点
- **THEN** 前者固定节点以祖先未缩放内容盒求解并消费祖先滚动/缩放，后者隔离祖先滚动并重置变换链；两祖先滚动状态本身不变

### Requirement: 滚动偏移仅进入最终几何且布局与缩放上下文分层（版本 1.15）
`compute_scrolled_base_borders` 及滚动求解 SHALL 保持未缩放，滚动偏移、嵌套累计、粘性求解与未缩放包含块不得读取 Translate/Scale/原点或最终缩放尺寸。最终视觉 SHALL 依次以“正常流盒 + 祖先滚动 + 相对偏移 + 粘性位移”为未缩放视觉基准，应用节点自身 Translate 或围绕解析原点的 Scale，再从直接父到根逆序应用祖先变换链；轴对齐归一化后生成非负宽高最终矩形。父级缩放 SHALL 影响后代最终位置、尺寸、相对/粘性/滚动后视觉位置，但不写回任何布局/滚动/粘性/包含块输入。

#### Scenario: 父级缩放影响滚动后视觉而不改滚动输入

- **WHEN** 对同一滚动视图仅给祖先添加 `scale(2, 0.5)` 并保持滚动偏移，子节点另有相对偏移、粘性与自身翻译
- **THEN** 滚动范围、偏移、相对/粘性求解输入和未缩放包含块逐项不变；子节点最终位置与尺寸按固定组合顺序消费滚动、相对、粘性、自身变换和祖先缩放

#### Scenario: 自身 Scale 围绕原点且与 Translate 互斥记录

- **WHEN** 节点分别声明 `Translate` 与围绕显式/缺省原点的 `Scale`
- **THEN** `LayoutNode.translate` 只记录 Translate 贡献，`LayoutNode.scale` 只记录 Scale 贡献，平移不受原点影响，缩放围绕本地解析原点且祖先链后消费

### Requirement: 滚动容器内未缩放粘性求解与有效 transform/Scale 条件固定组合（版本 1.15）
粘性节点 SHALL 按目标视口、最近同轴可滚动祖先及父正常流内容盒逐轴求解，求解输入保持未缩放且不含 Translate/Scale/原点；粘性位移 SHALL 作为未缩放视觉基准的一部分，之后才消费节点自身与祖先变换链。固定节点仅在缺省有效 transform 祖先时重置祖先滚动、相对/粘性、变换链与裁剪；存在 Translate/Scale 祖先时 SHALL 按未缩放内容盒求解并消费祖先滚动、粘性位移、缩放链与缩放后裁剪。原点单独不构成候选。

#### Scenario: 滚动粘性与祖先缩放组合顺序

- **WHEN** 粘性节点位于滚动容器内，容器与更外层均声明缩放，粘性节点另有自身 offset 和 Translate
- **THEN** 先按未缩放滚动与内容盒求解粘性位移，再依序消费自身 Translate、祖先缩放，最终裁剪按缩放后边框与本地先扩展后缩放边距计算

#### Scenario: 条件固定与缩放祖先裁剪

- **WHEN** 固定节点分别位于有 `scale(2)` 与仅有滚动、裁剪、`transform-origin` 的祖先内，且位于祖先裁剪区外但视口内
- **THEN** 有 Scale 候选者按祖先未缩放内容盒求解并受缩放后裁剪约束，无有效候选者以视口为基准隔离并恢复命中

### Requirement: 固定节点在无有效 transform 祖先时隔离祖先滚动并重置缩放链（版本 1.15）
当固定节点路径不存在任何原始 `Style.transform.is_some()` 祖先时，固定节点及固定子树 SHALL 以目标视口为包含块与裁剪基准，并重置祖先滚动、相对/粘性视觉位移、继承 Translate/Scale 链与祖先裁剪；仅 `transform_origin` 不阻止重置。存在有效 Translate/Scale 祖先时 SHALL 按普通路径消费祖先滚动、视觉位移、缩放链与缩放后裁剪；固定节点自身 transform 不成为自身包含块，但成为内部后代的候选，嵌套固定重复判定。

#### Scenario: 仅原点祖先不阻止固定重置

- **WHEN** 祖先仅声明 `transform-origin`、滚动与 `overflow: hidden`，另一样本祖先额外声明 `scale(0.5)`
- **THEN** 前一样本固定节点重置祖先滚动/裁剪并以视口为基准；后一样本固定节点消费祖先滚动、缩放链与缩放后裁剪

#### Scenario: 固定自身缩放不成为自身包含块

- **WHEN** 固定节点声明 `scale(2)` 并包含绝对与嵌套固定后代
- **THEN** 该节点为后代提供未缩放 `content_box` 候选，但自身 inset 求解不读取自身缩放，最终几何按自身与祖先链缩放

### Requirement: 缩放后最终几何统一驱动滚动、条件固定、原子层叠显示与命中（版本 1.15）
最终缩放/原点归一化后的 `border_box`、`content_box`、`clip_rect`、`visible`、`scale`、`transform_origin` 与 `stacking_order` SHALL 是显示列表、命中与交互运行时唯一真值。缩放祖先最终边框逐轴求交生成唯一 `clip_rect`；Clip 边距先在本地扩展再随节点/祖先缩放。零缩放轴节点不可见不可命中，负缩放按归一化覆盖区命中；显示与命中不得重算滚动、缩放、裁剪或层叠。

#### Scenario: 滚动、负缩放与条件固定显示命中一致

- **WHEN** 显式滚动布局包含条件固定、负缩放原子上下文、缩放裁剪边距与重叠兄弟
- **THEN** 显示命令与命中按最终缩放几何及同一 `stacking_order` 返回最上层可见节点，零缩放无命令且不可命中

#### Scenario: 交互重放消费最终滚动缩放结果

- **WHEN** 在滚动后缩放区域内外连续派发点击与滚轮事件并重放
- **THEN** 每步目标、焦点、滚动偏移与消息由当前布局最终结果决定，重复重放逐项一致

### Requirement: 滚动布局数值安全、条件固定、双后端一致与架构红线（版本 1.15）
Translate 非有限归零并钳制有限极值，Scale 非有限归 `1.0` 并钳制有限极值，原点非有限归 `0.0` 并钳制有限极值，裁剪边距非有限/负值归零并钳制正极值；中间累计使用 `f64`。公开坐标、尺寸、缩放、原点、范围、偏移与裁剪 SHALL 有限、负零归零、宽高非负，极端嵌套重复布局逐项一致无 panic。缺省滚动/零偏移/无 transform 基线保持兼容；含缩放、原点、条件固定、原子上下文与裁剪边距的场景 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 在既有容差内一致消费；工作区不得新增依赖、反向/循环依赖、`unsafe`、运行期解析器、JIT 或 tracing GC。

#### Scenario: 极端滚动缩放重复布局一致

- **WHEN** 对含零视口、非有限/极端滚动、Translate、Scale、原点、嵌套裁剪与条件固定的视图连续布局两次
- **THEN** 两次节点、ID、来源路径、范围、偏移、最终几何、裁剪、可见性、层叠与显示命令逐项相同且全部有限

#### Scenario: 双后端与旧基线不回归

- **WHEN** CPU 与 GPU 消费含滚动、粘性、缩放、原点、Clip 边距与条件固定的同一 `DisplayList`，并回归缺省滚动基线
- **THEN** 两后端在既有容差内一致，旧基线不回归，依赖与安全红线通过

### Requirement: 交互运行时滚轮与同步消费 1.15 条件固定、原子层叠与缩放结果（版本 1.15）
运行时 `Wheel` SHALL 逐轴沿最终父链选择最近 `Scroll`/`Auto` 祖先，按稳定 `source_path` 累加、归一化并钳制偏移，再以显式滚动入口重算最终布局；`Clip`/`Hidden`/`Visible` 不作目标，一轴无祖先不阻止另一轴更新。`sync` SHALL 仅保留至少一轴仍为 `Scroll`/`Auto` 的键并按新范围钳制，不可滚动或消失则移除；平移/缩放/原点改变不改变存活判定。命中、滚轮目标、焦点复核与重放 SHALL 只消费最终 `stacking_order`、缩放后几何、`clip_rect` 与 `visible`，不得重新读取样式或重算包含块/条件固定/缩放链。

#### Scenario: 滚轮与点击消费缩放后原子上下文和条件固定

- **WHEN** 显式滚动布局中存在负缩放原子上下文、缩放裁剪祖先与固定节点，分别派发点击和滚轮，另有一个零缩放节点覆盖同一点
- **THEN** 运行时跳过零缩放节点，按最终缩放后命中与 `stacking_order` 选取目标和滚动祖先，滚轮更新后重算缩放几何，消息顺序稳定

#### Scenario: 同步保留滚动键并按新缩放布局重算

- **WHEN** 同步后容器 A 至少一轴仍可滚动且缩放/原点改变，容器 B 改为仅 Clip，容器 C 消失
- **THEN** A 键保留并钳制，B/C 键移除；同步返回空消息，后续事件消费按新缩放和条件固定生成的最终布局

### Requirement: 文档与验证证据记录版本 1.15 滚动容器边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图 6.1/6.4 与成熟度/版本表、验证文档至 `1.15`，记录五变体、Scroll/Auto 身份、Clip 非滚动、未缩放滚动与粘性求解、Translate/Scale/原点最终组合、条件固定、缩放裁剪、运行时滚轮/同步和真实双后端结果；移除 Scale/transform-origin 未实现等过期声明，保留完整 CSS transform、滚动条、惯性/吸附、滚动事件、通用仿射、grid 与增量布局等非目标。

#### Scenario: 滚动文档与 1.15 实测一致

- **WHEN** 实现后核对语言、几何、架构、蓝图与验证文档
- **THEN** 文档一致说明 1.15 滚动容器与缩放组合边界、真实命令结果与剩余非目标
