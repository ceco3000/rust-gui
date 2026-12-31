## REMOVED Requirements

### Requirement: Position 与 Inset 公开、逐字段级联并保留 transform 存在性（版本 1.14）
**Reason**: 1.15 公开 transform 扩充为 Translate/Scale 并新增独立级联原点，需更新版本化契约。
**Migration**: 改用下方“Position 与 Inset 公开、逐字段级联并保留 transform 存在性（版本 1.15）”。

### Requirement: style! 编译期 position/inset 语法与 1.14 有效 transform 映射
**Reason**: 宏语法新增 scale 与 transform-origin，并需保持与 position/inset 独立解析。
**Migration**: 改用下方“style! 编译期 position/inset 语法与 1.15 transform 映射”。

### Requirement: 相对偏移按方向、同轴优先级与包含块解析（版本 1.14）
**Reason**: 相对偏移求解保持未缩放，但其结果在最终视觉阶段先进入基准再受自身/祖先缩放消费。
**Migration**: 改用下方“相对偏移按方向、同轴优先级与未缩放包含块解析（版本 1.15）”。

### Requirement: 相对定位仅视觉平移且不回写正常流与有效 transform 上下文（版本 1.14）
**Reason**: 相对视觉位移在新的缩放链中位于自身变换之前并可能被祖先缩放，仍不得写回布局或包含块。
**Migration**: 改用下方“相对定位视觉位移先于缩放链且不回写正常流与有效 transform 上下文（版本 1.15）”。

### Requirement: LayoutNode 公开定位元数据、自身 translate 与最终视觉几何（版本 1.14）
**Reason**: `LayoutNode` 需同时公开 `scale`、`transform_origin` 与未缩放相对偏移，最终几何采用轴对齐归一化。
**Migration**: 改用下方“LayoutNode 公开定位元数据、transform 字段与缩放后最终视觉几何（版本 1.15）”。

### Requirement: 最终视觉几何驱动逐轴裁剪、条件固定与可见性（版本 1.14）
**Reason**: 裁剪需消费缩放后的最终边框与先本地扩展后缩放的边距，零缩放轴需不可见。
**Migration**: 改用下方“缩放后最终视觉几何驱动逐轴裁剪、条件固定与可见性（版本 1.15）”。

### Requirement: 显示列表与命中统一消费最终视觉几何与原子层叠顺序（版本 1.14）
**Reason**: 显示/命中还需处理负缩放归一化覆盖区和零缩放不可命中。
**Migration**: 改用下方“显示列表与命中统一消费缩放后最终几何与原子层叠顺序（版本 1.15）”。

### Requirement: 相对定位、z-index 与有效 transform 层叠规则组合（版本 1.14）
**Reason**: 有效 Scale 与 Translate 同样触发原子上下文，原点和相对位移不触发上下文。
**Migration**: 改用下方“相对定位、z-index 与有效 transform/Scale 层叠规则组合（版本 1.15）”。

### Requirement: 非有限与极端偏移保持有限确定且不污染有效 transform 判定（版本 1.14）
**Reason**: 数值安全需覆盖相对偏移与缩放/原点链组合，保持全字段有限和重复布局确定。
**Migration**: 改用下方“非有限与极端偏移/缩放保持有限确定且不污染有效 transform 判定（版本 1.15）”。

### Requirement: 缺省兼容、条件固定、双后端一致与架构红线（版本 1.14）
**Reason**: 兼容性需覆盖新增缩放/原点场景、零/负缩放查询与旧相对定位基线。
**Migration**: 改用下方“缺省兼容、条件固定、缩放双后端一致与架构红线（版本 1.15）”。

### Requirement: 文档与蓝图记录版本 1.14 相对定位迭代边界
**Reason**: 文档需升级至 1.15，说明相对位移与缩放链的顺序和剩余非目标。
**Migration**: 改用下方“文档与蓝图记录版本 1.15 相对定位迭代边界”。

## ADDED Requirements

### Requirement: Position 与 Inset 公开、逐字段级联并保留 transform 存在性（版本 1.15）
`Position` 五变体与 `Inset` 的公开 API、逐字段级联 SHALL 保持兼容。`Style.transform` 有效存在性继续仅由 `.is_some()` 判断，覆盖 Translate/Scale 零值与负值；`Style.transform_origin` SHALL 独立级联且单独存在不改变有效 transform、相对偏移或包含块判定。相对节点自身 transform 不成为自身绝对包含块。

#### Scenario: 原点与定位逐字段独立级联

- **WHEN** 前规则设置 `position: relative`、`left: 10px` 与 `transform-origin: 5px 6px`，后规则只设置 `top: 2px` 或 `scale(2)`
- **THEN** 未覆盖字段保持前值，transform 与 origin 各自独立覆盖，原点不使只有相对定位的节点变成有效 transform 候选

#### Scenario: Scale 不改变相对定位字段语义

- **WHEN** 相对节点添加 `scale(-1, 1)` 或显式 `scale(0)`
- **THEN** `Position`/`Inset` 级联结果与相对偏移正常流求解不变，节点仅进入有效 transform 上下文与最终缩放

### Requirement: style! 编译期 position/inset 语法与 1.15 transform 映射
`style!` SHALL 保留 position/inset 静态语法并接受 `translate`、`scale` 与 `transform-origin` 受限语法；重复声明取最后，`-0.0` 归一化，所有拒绝规则保持大小写敏感和编译期报错。相对定位相关诊断仍包含正确属性语境，且不得引入运行期解析器。

#### Scenario: 定位与 scale/origin 同规则编译

- **WHEN** 一条规则同时声明 `position: relative`、`left: -4px`、`transform: scale(2, -1)` 与 `transform-origin: 10 -2px`
- **THEN** 全部字段编译期展开为对应公开值，互不覆盖

#### Scenario: 非法 scale/origin 保持编译期失败

- **WHEN** 相对规则中声明 `transform: scale(50%)` 或 `transform-origin: auto 10px`
- **THEN** 编译失败并报告对应属性诊断，不生成可运行规则

### Requirement: 相对偏移按方向、同轴优先级与未缩放包含块解析（版本 1.15）
相对偏移 SHALL 继续按既有方向、同轴 start 优先级与未缩放包含块规则解析为有限规范偏移，正常流盒、包含块、百分比、绝对/固定求解与滚动/粘性输入 SHALL NOT 读取缩放几何或 `transform_origin`。自身及祖先 Scale 不影响相对偏移数值求解，只在后续最终视觉链中消费其已解析位置。

#### Scenario: 缩放祖先不改变相对偏移数值

- **WHEN** 相对节点同时设置 top/right/bottom/left，父级声明 `scale(2)` 且原点变化
- **THEN** 相对偏移解析数值与缺省缩放父级逐项相同，仅最终视觉位置/尺寸随祖先缩放变化

#### Scenario: 相对偏移求解保持同轴优先级

- **WHEN** 同一轴同时设置 start/end inset 并添加 scale 与原点
- **THEN** 仍按既有同轴 start 优先规则解析，缩放不参与选择

### Requirement: 相对定位视觉位移先于缩放链且不回写正常流与有效 transform 上下文（版本 1.15）
相对偏移 SHALL 仅进入未缩放视觉基准 `P = B + S + R + Q`，随后先应用节点自身变换，再按父到根逆序应用祖先 Translate/Scale 链。相对位移 SHALL NOT 改变正常流、布局尺寸、flex、margin、padding、滚动范围/偏移、粘性求解输入、绝对/固定包含块或有效 transform 判定；父级缩放可缩放该相对位移的最终视觉结果。

#### Scenario: 相对位移受祖先缩放但不被自身缩放反向改解

- **WHEN** 节点偏移 `(10, 5)`，父级声明 `scale(2)` 且节点自身声明 `scale(0.5)` 围绕中心原点
- **THEN** 相对偏移先加入未缩放基准，节点自身围绕其原点缩放，父级再整体缩放，结果不同于把相对偏移写入布局或先缩放偏移

#### Scenario: 相对节点原点不建立上下文

- **WHEN** `z-index: auto` 相对节点只声明 `transform-origin` 且无 transform
- **THEN** 它不自建层叠上下文、不作为绝对包含块候选，正常流与相对偏移保持基线

### Requirement: LayoutNode 公开定位元数据、transform 字段与缩放后最终视觉几何（版本 1.15）
`LayoutNode` SHALL 保持公开相对偏移/定位元数据，并正确提供归一化 `translate`、`scale`、`transform_origin` 与最终缩放后 `border_box`/`content_box`。缩放后矩形 SHALL 按轴端点 `min/max` 归一化，宽高非负；负缩放反射、零缩放轴宽高为零。`content_box` 由最终边框按 padding 内缩派生，不改变 padding 数值语义。

#### Scenario: 负缩放相对节点最终字段

- **WHEN** 相对节点偏移后以本地非中心原点声明 `scale(-1, 2)`
- **THEN** `border_box` 保持非负宽高并位于镜像覆盖区，`scale=(-1,2)`，`transform_origin` 为本地解析坐标，`content_box` 从最终边框派生

#### Scenario: 零缩放轴公开零尺寸

- **WHEN** 相对节点声明 `scale(2, 0)`
- **THEN** 最终高度为 0、`visible=false`，相对偏移元数据仍保持解析值且无负零

### Requirement: 缩放后最终视觉几何驱动逐轴裁剪、条件固定与可见性（版本 1.15）
`clip_rect` SHALL 由视口与缩放后祖先最终边框逐轴求交；`overflow-clip-margin` 仅扩展 Clip 轴并先在本地几何应用，再随节点/祖先缩放。无有效 transform 祖先时固定节点重置裁剪基准；有候选时消费缩放链。`visible` 要求最终宽高为正、有效裁剪交集为正、内容盒宽高非负；零缩放轴不可见。

#### Scenario: 相对位移与缩放裁剪边距组合

- **WHEN** 相对节点声明 `overflow: clip`、边距与缩放，祖先也声明缩放并裁剪
- **THEN** 本地边距先扩展裁剪盒再乘自身与祖先缩放，最终 `clip_rect` 为逐轴交集，越界部分不可见且相对完整最终几何仍保留

#### Scenario: 固定边界受相对与缩放条件影响

- **WHEN** 固定节点路径上有相对/缩放祖先和滚动，且祖先是否含有效 transform 有两种情况
- **THEN** 无有效 transform 时重置相对/滚动/缩放链与裁剪；有候选时使用未缩放内容盒求解并消费缩放链和裁剪

### Requirement: 显示列表与命中统一消费缩放后最终几何与原子层叠顺序（版本 1.15）
`display_list`、`hit_test` 与交互 SHALL 只消费最终缩放/裁剪字段和 `stacking_order`，不得重算相对偏移、缩放、原点或裁剪。负缩放命中采用归一化最终覆盖区；零缩放轴不可命中；不可见节点无显示命令。显示与命中顺序保持完全一致，且不新增通用 Affine 命令。

#### Scenario: 相对、负缩放、裁剪的显示命中一致

- **WHEN** 对含相对偏移、负缩放、祖先裁剪边距与重叠兄弟的布局调用显示与命中
- **THEN** 显示命令矩形/裁剪等于最终字段，最上层命中节点与显示顺序一致，完全移出裁剪区或零面积节点不可命中

#### Scenario: 交互重放消费同一结果

- **WHEN** 在缩放后覆盖区与裁剪区外分别触发指针事件并重放
- **THEN** 指针目标、焦点可见性与事件序列由同一最终几何决定，重复重放逐项一致

### Requirement: 相对定位、z-index 与有效 transform/Scale 层叠规则组合（版本 1.15）
`Position::Relative` 与 `transform_origin` 本身 SHALL NOT 建立层叠上下文；根、整数 z-index 或有效 Translate/Scale（含零/负）建立上下文。仅由 transform 触发且 `z-index: auto` 的上下文作为原子正常流上下文，内部后代不逃逸；相对偏移不改变源树先序或同值 z-index 决胜。

#### Scenario: 相对负缩放原子上下文

- **WHEN** 相对节点 `z-index: auto` 声明 `scale(-1, 2)`，内部包含正负 z-index 后代，外层有重叠兄弟
- **THEN** 该节点为原子上下文并整体参与正常流组，内部排序不逃逸；相对偏移不改变 z-index 决胜

#### Scenario: 缺省与显式零缩放先序差异

- **WHEN** 两个相对节点分别缺省 transform 与 `scale(0)`
- **THEN** 缺省节点无上下文且按基线可见，零缩放节点建立原子上下文但不可见不可命中

### Requirement: 非有限与极端偏移/缩放保持有限确定且不污染有效 transform 判定（版本 1.15）
相对偏移、Translate、Scale 与原点 SHALL 按各自归一化/钳制规则产生有限公开值：Translate 非有限归零、Scale 非有限归 `1.0`、原点非有限归 `0.0`，有限极端值钳制到安全上限；负零归零、矩形宽高非负。相对偏移缩放链组合不得把非有限值写入 `source_path`、层叠或查询，重复布局逐项确定且无 panic。

#### Scenario: 极端相对偏移与缩放组合

- **WHEN** 相对偏移与非有限/极值 Translate、Scale、原点及零视口组合，连续布局两次
- **THEN** 所有公开字段有限、负零归零、宽高非负，两次最终几何/裁剪/可见/层叠/显示逐项一致

#### Scenario: 非有限值不污染有效 transform

- **WHEN** 相对节点仅有无 transform 的原点，或程序化 Scale 分量含 NaN
- **THEN** 仅原点不构成有效 transform，Scale 虽归一化后仍保留 `Style.transform.is_some()` 的有效上下文判定

### Requirement: 缺省兼容、条件固定、缩放双后端一致与架构红线（版本 1.15）
缺省相对定位、零偏移、无 transform 场景 SHALL 保持 1.14 布局/命中基线；新增 Translate/Scale/原点、负/零缩放、裁剪边距与条件固定场景 SHALL 生成单一 `DisplayList`，CPU 与 GPU 在既有容差内一致。工作区 SHALL NOT 引入新 crate、第三方依赖、反向/循环依赖、`unsafe`、运行期动态引擎、JIT 或 tracing GC。

#### Scenario: 相对定位旧基线不回归

- **WHEN** 执行缺省 Position、零偏移、显式零 translate、无 Scale 的场景
- **THEN** 布局、最终边框/裁剪、可见、层叠、命中与 CPU/GPU 像素与 1.14 基线一致

#### Scenario: 缩放相对场景双后端一致

- **WHEN** CPU 与 GPU 渲染含相对偏移、祖先/自身 Scale、负缩放、原点、裁剪与条件固定的同一显示列表
- **THEN** 两后端误差在既有容差内，不存在后端特定变换或解析路径

### Requirement: 文档与蓝图记录版本 1.15 相对定位迭代边界
实现完成后，系统 SHALL 更新语言、几何、架构、蓝图（6.1/6.4 与成熟度/版本表）和验证文档，记录相对偏移与 Translate/Scale 的组合顺序、未缩放求解、负/零缩放与版本 `1.15` 真实命令结果，并移除过期未实现声明。

#### Scenario: 文档与 1.15 规格一致

- **WHEN** 实现后核对相对定位、几何和验证文档
- **THEN** 文档如实记录 1.15 相对偏移与缩放链语义、剩余非目标及实测结果
