## REMOVED Requirements

### Requirement: Overflow 类型与 Style 字段公开并逐字段级联
**Reason**: 版本 `1.15` 扩展有效 transform 为 Translate/Scale 并新增独立级联的 `transform_origin`，溢出字段需继续保持独立而不改写变换存在性。
**Migration**: 改用下方“Overflow 类型与 Style 字段公开并逐字段级联（版本 1.15）”。

### Requirement: style! 编译期接受 overflow 可见与隐藏关键字
**Reason**: `style!` 现在还需编译期接受受限 `translate`/`scale` 与 `transform-origin`，并拒绝剩余未支持变换函数。
**Migration**: 改用下方“style! 编译期接受 overflow 与受限 transform 关键字（版本 1.15）”。

### Requirement: 嵌套隐藏祖先的有效裁剪区逐层求交
**Reason**: 裁剪祖先边框需先消费 Translate/Scale/原点并归一化，`overflow-clip-margin` 需先在本地扩展再随节点和祖先缩放。
**Migration**: 改用下方“嵌套隐藏祖先的有效裁剪区按缩放后最终边框逐层求交（版本 1.15）”。

### Requirement: overflow hidden 只裁剪符合条件的非固定后代且 overflow 不创建层叠上下文
**Reason**: 有效 `Scale`（含零/负缩放）建立原子层叠上下文，而 `overflow` 与仅 `transform-origin` 仍不建立上下文。
**Migration**: 改用下方“overflow hidden 只裁剪符合条件的非固定后代且 overflow/transform_origin 不创建层叠上下文（版本 1.15）”。

### Requirement: 隐藏裁剪盒基于最终视觉边框盒并仅在无有效 transform 祖先时重置固定边界
**Reason**: 最终视觉边框现包含缩放与原点归一化，有有效 transform 祖先时固定子树还必须消费祖先缩放链和缩放后裁剪。
**Migration**: 改用下方“隐藏裁剪盒基于缩放后最终视觉边框盒并仅在无有效 transform 祖先时重置固定边界（版本 1.15）”。

### Requirement: 显示列表与命中测试共享有效裁剪几何与条件固定路径
**Reason**: 显示与命中需对负缩放使用归一化覆盖区、对零缩放轴拒绝显示与命中，并消费缩放后的唯一裁剪几何。
**Migration**: 改用下方“显示列表与命中测试共享缩放后有效裁剪几何与条件固定路径（版本 1.15）”。

### Requirement: 缺省可见兼容、条件固定与双后端一致（版本 1.14）
**Reason**: 数值安全、确定性与双后端基线需同时覆盖 Translate/Scale/原点、负缩放、零缩放与缩放裁剪。
**Migration**: 改用下方“缺省可见兼容、条件固定、数值安全与双后端一致（版本 1.15）”。

### Requirement: 文档与验证证据记录版本 1.14 溢出裁剪迭代边界
**Reason**: 文档与验证记录需升级至版本 `1.15`，补充缩放/原点与裁剪边距顺序。
**Migration**: 改用下方“文档与验证证据记录版本 1.15 溢出裁剪迭代边界”。

## ADDED Requirements

### Requirement: Overflow 类型与 Style 字段公开并逐字段级联（版本 1.15）
`rgui_lang` SHALL 公开五变体 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}`、`Style.overflow/overflow_x/overflow_y/overflow_clip_margin` 与 `LayoutNode` 对应权威字段，保持既有 trait、缺省与布局入口兼容。`Style.transform` SHALL 扩展为 `Translate`/`Scale` 且原始 `Option` 存在性独立保留；`Style.transform_origin` SHALL 独立按 `other.transform_origin.or(self.transform_origin)` 级联。任何溢出、边距或原点声明 SHALL NOT 重置、归零或折叠 `Style.transform`，显式 `translate(0, 0)`、`scale(0)` 与负缩放仍是有效 transform，仅 `transform_origin` 不构成有效 transform。

#### Scenario: 溢出与变换字段独立级联

- **WHEN** 基础样式设置 `overflow: hidden`、`overflow_clip_margin: 12px`、`transform: translate(0, 0)` 与 `transform-origin: 10px 20px`，后规则只更新逐轴溢出或 `scale(-1, 2)`
- **THEN** 未声明溢出字段保持原值，边距与原点只在各自非 `None` 时覆盖，`translate(0, 0)` 与 `scale(-1, 2)` 均保持 `Some` 且不被溢出规则改写

#### Scenario: 仅原点声明不改变溢出或上下文

- **WHEN** 静态节点只设置 `transform_origin`，另一节点设置 `scale(0)`
- **THEN** 两者溢出字段与缺省一致，仅原点节点不成为有效 transform 候选或上下文，零缩放节点保持有效 transform 语义

### Requirement: style! 编译期接受 overflow 与受限 transform 关键字（版本 1.15）
`style!` SHALL 在编译期大小写敏感地解析五变体 `overflow`/`overflow-x`/`overflow-y`、受限 `overflow-clip-margin`、`transform: translate(...)`、`transform: scale(...)` 与 `transform-origin: <x> <y>`，并直接展开为公开 `Style` 字段与枚举字面量。溢出按源码顺序折叠，重复属性以最后一次为准，`-0.0` 归一化为 `0.0`，不得生成运行期解析。未知关键字、错误大小写、非法单位/百分比/表达式/科学计数法/非有限值、额外 token，以及本轮未支持的 `rotate`、`skew`、多函数、百分比 transform 等 SHALL 编译失败并给出属性语境诊断。

#### Scenario: overflow 与 scale/origin 一并展开

- **WHEN** `style!` 声明 `overflow: clip`、`overflow-x: hidden`、`overflow-clip-margin: 6px`、`transform: scale(2, 0.5)` 与 `transform-origin: 10px 20`
- **THEN** 宏展开为对应 `Overflow`、边距、`Transform::Scale` 与原点字面量，重复声明取最后且无运行期解析代码

#### Scenario: 未支持变换与非法溢出均被拒绝

- **WHEN** `style!` 收到 `overflow: Clip`、负裁剪边距、`transform: rotate(10deg)`、`transform: scale(50%)` 或 `transform-origin: center`
- **THEN** 编译失败并给出对应 `overflow`、`overflow-clip-margin`、`transform` 或 `transform-origin` 语境错误

### Requirement: 嵌套隐藏祖先的有效裁剪区按缩放后最终边框逐层求交（版本 1.15）
每个裁剪祖先 SHALL 先按 Translate/Scale 与原点解析生成归一化最终 `border_box`；`Hidden`、`Scroll`、`Auto` 在该轴使用最终边框区间，`Clip` 轴 SHALL 先在祖先本地未缩放裁剪几何上向两端扩展归一化 `overflow-clip-margin`，再随祖先自身与更外层缩放链变换。目标 `clip_rect` SHALL 是视口与全部有效祖先逐轴区间交集形成的单个有限 `Rect`；后代保留完整最终 `border_box`/`content_box`，任一轴无正长度时 `visible = false`。

#### Scenario: 缩放祖先逐层求交且保留完整几何

- **WHEN** 多层带不同逐轴 `overflow` 与缩放/负缩放的祖先包裹部分越界后代
- **THEN** 祖先最终缩放边框逐轴求交得到唯一 `clip_rect`，后代完整最终几何保留，越出交集部分不可见且不可命中

#### Scenario: Clip 边距先本地扩展再缩放

- **WHEN** 节点设置 `overflow: clip`、`overflow-clip-margin: 10px` 与 `scale(2)`，其祖先再设置 `scale(0.5)`
- **THEN** 10px 先在本地边框裁剪几何扩展，再按自身与祖先缩放消费，结果不同于在最终缩放边框上直接相加 10px

### Requirement: overflow hidden 只裁剪符合条件的非固定后代且 overflow/transform_origin 不创建层叠上下文（版本 1.15）
`Hidden` 轴 SHALL 仅裁剪沿普通路径受其约束的后代；存在有效 transform 祖先时固定节点按普通缩放路径受该祖先最终边框裁剪，不存在有效 transform 祖先时固定子树继续重置祖先隐藏与缩放裁剪基准。仅 `overflow`、`Position::Sticky` 或 `transform_origin` SHALL NOT 建立层叠上下文；根、整数 `z-index` 或有效 `Translate`/`Scale`（含零/负缩放）建立上下文，缩放不改变正常流、尺寸、滚动范围或粘性求解输入。

#### Scenario: Scale 祖先裁剪固定节点而原点不建立上下文

- **WHEN** 一个带 `overflow: hidden` 与 `scale(2)` 的祖先包含越界固定节点，另一个静态节点仅声明 `transform-origin`
- **THEN** 固定节点受缩放后祖先边框裁剪，仅原点节点 `stacking_context = false`，缩放祖先本身按其原始有效 transform 规则参与上下文

#### Scenario: 零缩放与负缩放建立上下文但不裁剪正常流

- **WHEN** `z-index: auto` 节点声明 `scale(0)` 或 `scale(-1, 2)` 并带隐藏裁剪后代
- **THEN** 节点建立原子上下文，布局与滚动/粘性求解输入不变，最终几何按归一化缩放与裁剪计算

### Requirement: 隐藏裁剪盒基于缩放后最终视觉边框盒并仅在无有效 transform 祖先时重置固定边界（版本 1.15）
裁剪盒 SHALL 基于祖先缩放后最终视觉 `border_box`，不得回写正常流边框、滚动范围/偏移或未缩放包含块。固定节点存在最近有效 `Translate`/`Scale` 祖先时 SHALL 以该祖先未缩放 `content_box` 求解 box，再消费祖先滚动、相对/粘性视觉位移、缩放/平移链与缩放后隐藏裁剪；不存在任何有效 transform 祖先时 SHALL 以目标视口为裁剪与包含块基准，并重置祖先滚动、视觉位移、继承变换链和隐藏裁剪。`transform_origin` 单独声明不构成有效 transform 祖先。

#### Scenario: 有 Scale 候选祖先时固定节点消费缩放后裁剪

- **WHEN** 带 `scale(2)`、`overflow: hidden` 的祖先包含固定节点，固定节点位于视口内但缩放后祖先裁剪区外
- **THEN** 固定节点按祖先未缩放内容盒求解布局，最终受缩放后隐藏裁剪约束且不可命中，不重置为视口

#### Scenario: 无有效 transform 祖先时固定节点仍逃逸

- **WHEN** 祖先只有滚动、隐藏裁剪、相对/粘性位移或仅 `transform-origin`，不存在 Translate/Scale
- **THEN** 固定节点以视口边界求解与裁剪，重置祖先滚动、视觉位移、变换与隐藏裁剪

### Requirement: 显示列表与命中测试共享缩放后有效裁剪几何与条件固定路径（版本 1.15）
`display_list`、`hit_test` 与交互重放 SHALL 只消费最终 `border_box`、`content_box`、`clip_rect`、`visible`、`scale`、`transform_origin` 与 `stacking_order`。零缩放轴节点 SHALL `visible = false`、不生成显示命令且不可命中；负缩放 SHALL 按轴端点归一化覆盖区命中；`overflow-clip-margin` 按先本地扩展后缩放结果参与。显示与命中不得重新读取样式、重算裁剪、缩放链或层叠顺序，且不新增通用 `Affine` 命令。

#### Scenario: 缩放裁剪后的显示与命中一致

- **WHEN** 布局包含缩放隐藏裁剪、负缩放重叠兄弟、零缩放节点与固定条件隔离，调用显示列表、命中与交互重放
- **THEN** 命令矩形和裁剪等于最终布局字段，命中按同一 `stacking_order` 选择最上层可见节点，零缩放无命令且不可命中

#### Scenario: 固定节点的条件裁剪路径一致

- **WHEN** 两个固定按钮分别位于有、无有效 Scale 祖先的隐藏裁剪路径中，一个在祖先裁剪区外但视口内
- **THEN** 有有效祖先者在缩放后裁剪外不命中，无有效祖先者按视口隔离命中；显示与重放使用同一结果

### Requirement: 缺省可见兼容、条件固定、数值安全与双后端一致（版本 1.15）
非有限/极端数值 SHALL 按统一规则归一化：`Translate` 非有限分量归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`；`Scale` 非有限分量归一化为 `1.0`、有限极值钳制到安全上限；`transform_origin` 非有限分量归零、有限极值钳制到安全上限；裁剪边距非有限或负值归零并钳制正极值。公开坐标、尺寸、缩放、原点与裁剪 SHALL 有限、负零归零、宽高非负，重复布局逐项一致且无 panic。缺省可见、无 transform、无缩放与零平移基线 SHALL 保持兼容；含缩放/原点裁剪、条件固定与原子层叠的场景 SHALL 消费同一 `DisplayList`，CPU/GPU 在既有容差内一致。工作区 SHALL 不新增依赖、不引入 `unsafe`、动态解析器、JIT 或 tracing GC。

#### Scenario: 极端缩放裁剪重复布局确定

- **WHEN** 对含零视口、非有限/极值 Translate/Scale/原点、负缩放、零缩放、嵌套裁剪与条件固定的视图连续布局两次
- **THEN** 两次节点、几何、裁剪、可见性、层叠顺序与显示命令逐项相同，所有数值有限且无 panic

#### Scenario: CPU 与 GPU 共享缩放后显示列表

- **WHEN** CPU 与 GPU 后端消费同一包含缩放、原点、隐藏裁剪、裁剪边距与条件固定的 `DisplayList`，并回归无 transform 基线
- **THEN** 两后端在既有容差内一致，旧基线不回归，不存在后端特异的缩放/裁剪解释

### Requirement: 文档与验证证据记录版本 1.15 溢出裁剪迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图第 6.1/6.4 节与成熟度/版本表、验证文档至版本 `1.15`，准确记录 Translate/Scale/`transform_origin`、缩放后最终边框裁剪、先本地扩展再缩放的 Clip 边距、零/负缩放、固定条件隔离、显示/命中/双后端结果与实际验证命令。文档 SHALL 移除“Scale/transform-origin 未实现”和“裁剪边距在最终矩形上直接相加”等过期表述，保留 `rotate`、`skew`、多函数、百分比/calc、三维、通用仿射、绘制缩放等非目标。

#### Scenario: 溢出裁剪文档与 1.15 实测一致

- **WHEN** 实现后核对语言、几何、架构、蓝图、验证文档与变更规格
- **THEN** 文档一致说明 1.15 缩放裁剪语义、真实测试结果和剩余非目标，版本记录为 `1.15`
