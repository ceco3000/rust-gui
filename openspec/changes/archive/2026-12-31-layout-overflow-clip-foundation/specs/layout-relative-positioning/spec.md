# layout-relative-positioning Specification

## Purpose
定义五变体溢出基础下的相对定位契约：保留 `Position` 与 `Inset` 公开类型、编译期语法和相对偏移求解，只执行最终视觉平移并把 `Clip` 与裁剪边距纳入最终有效裁剪、可见性、显示、命中与双后端一致性。

## MODIFIED Requirements

### Requirement: Position 与 Inset 类型公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 与 `Inset::{Auto, Px(f32), Percent(f32)}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`，`Inset` SHALL 支持 `Debug + Clone + Copy + PartialEq`。`Style` SHALL 保持五个定位字段缺省为 `None`，`Style::apply_over` SHALL 对定位字段分别执行 `other.field.or(self.field)`，不改变 `Length` 的非负契约、五变体 `Overflow`、逐轴溢出字段或 `overflow_clip_margin`。

#### Scenario: 定位与溢出字段独立级联

- **WHEN** 基础样式设置相对定位、四边非 `Auto` inset、`overflow: Some(Overflow::Clip)` 与 `overflow_clip_margin: Some(8.0)`，覆盖规则只设置部分定位字段
- **THEN** 显式定位字段覆盖旧值，`None` 保留旧值，五个定位字段互不串扰，五变体溢出与裁剪边距保持不变

#### Scenario: 从根模块构造与匹配 Position 和 Inset

- **WHEN** 调用方从 crate 根导入 `Position`、`Inset` 并构造 `Style`
- **THEN** 五种 `Position` 与 `Auto`/长度 inset 均可构造、比较和匹配

#### Scenario: 显式值覆盖而 None 保留旧值

- **WHEN** 对已有定位属性的 `Style` 应用新的逐字段声明
- **THEN** `Some` 覆盖对应字段，`None` 保留原值，其余定位字段不受影响

#### Scenario: 相对定位样式不改变逐轴 Overflow 字段

- **WHEN** 在已声明溢出与裁剪边距的样式上应用相对定位声明
- **THEN** `overflow_x`、`overflow_y` 与 `overflow_clip_margin` 保持原值

### Requirement: 相对定位只做视觉平移并保持正常流不变

相对定位 SHALL 在正常流布局与定位求解完成后仅执行视觉平移，不得改变尺寸、兄弟位置、父容器尺寸、flex 分配、margin、`order`、节点 ID、父子关系、`source_path` 或正常流求解结果。最终视觉平移 SHALL 由节点自身相对偏移、相对祖先累计偏移与允许累计的祖先 `Scroll`/`Auto` 滚动偏移组成。`Visible`、`Clip`、`Hidden` 轴的滚动贡献 SHALL 恒为零，`Clip` 与裁剪边距 SHALL NOT 改变相对偏移求解输入或正常流参照。进入固定节点时 SHALL 隔离固定节点之上的滚动、相对偏移、`Clip` 与裁剪边距。

#### Scenario: Clip 与混合轴不改变相对偏移求解

- **WHEN** 祖先设置 `overflow_x: clip`、`overflow_y: scroll` 与裁剪边距，父节点内容盒为 `200 x 100`，相对子节点声明 `left: 50%; top: 25%`
- **THEN** 相对偏移仍按未滚动正常流内容盒解析为 `(100, 25)`，`Clip` 与边距不参与平移计算，只有允许的 y 轴滚动在最终视觉阶段累计

#### Scenario: 相对位移仅影响最终几何

- **WHEN** 同一 flex 视图仅给一个子节点添加相对偏移，并与全部静态基线比较
- **THEN** 节点数量、ID、关系、来源路径、全部宽高、父尺寸、兄弟正常流位置与层叠元数据保持不变，只有目标最终边框与内容盒平移

#### Scenario: 仅改变目标节点的最终坐标

- **WHEN** 父节点包含多个兄弟且仅一个子节点设置相对偏移
- **THEN** 仅该子节点及其后代的最终视觉几何平移，兄弟的正常流与最终坐标不变

#### Scenario: 父子相对偏移累计而正常流排布不重算

- **WHEN** 父节点与子节点都设置相对偏移
- **THEN** 后代累计祖先视觉位移，正常流尺寸和后续兄弟位置不因相对偏移重排

#### Scenario: 根节点相对偏移平移整棵树

- **WHEN** 根节点设置有限相对 inset
- **THEN** 根节点及全部后代的最终视觉几何累计该偏移，视口裁剪基准保持不变

#### Scenario: 祖先逐轴滚动只在最终视觉累计

- **WHEN** 祖先存在逐轴滚动偏移且后代设置相对偏移
- **THEN** 正常流几何不受影响，最终视觉几何按轴累计滚动与相对位移

#### Scenario: 固定子树同时隔离祖先两轴滚动

- **WHEN** 可滚动祖先包含固定节点及其后代
- **THEN** 固定子树不累计祖先两轴滚动或相对偏移，内部自身滚动仍按轴生效

### Requirement: 最终视觉几何驱动固定视口裁剪与可见性

相对定位节点的最终 `border_box`、`content_box`、`clip_rect` 与 `visible` SHALL 在最终视觉阶段统一计算。祖先每个轴 SHALL 按 `Visible`、`Clip`、`Hidden`、`Scroll`、`Auto` 应用裁剪，`Clip` 轴先扩展归一化 `overflow_clip_margin` 再与继承区间求交，其他非 `Visible` 轴不扩展。固定节点及其固定子树 SHALL 在固定边界同时重置两轴裁剪基准为目标视口，隔离祖先 `Clip`、裁剪边距、滚动与相对偏移，并在内部继续应用自身 `Clip` 与边距。

#### Scenario: 相对偏移后的 Clip 扩展区间裁剪

- **WHEN** 相对后代部分或完全位于 `Clip` 祖先原始边框盒外但仍位于其裁剪边距扩展区间内，且目标视口包含该位置
- **THEN** 后代保留相对平移后的完整最终几何，正边距时在扩展区间内可见，零边距或扩展交集无正面积时不可见，显示和命中使用同一 `clip_rect`

#### Scenario: 固定子树逃逸相对祖先的 Clip

- **WHEN** 具有相对偏移、`Clip`、裁剪边距与混合轴裁剪的祖先包含固定节点，固定节点位于祖先裁剪区外但在目标视口内
- **THEN** 固定节点及固定子树不累计祖先相对偏移与滚动、不继承祖先 `Clip` 或边距，以目标视口裁剪，固定节点自身 `Clip` 与边距仍作用于内部非固定后代

#### Scenario: 偏移移出与移回视口

- **WHEN** 节点通过相对偏移移出目标视口，再移回视口并产生正面积交集
- **THEN** 前一状态 `visible = false` 且不绘制不命中，后一状态 `visible = true` 并恢复显示与命中

#### Scenario: 隐藏祖先平移后裁剪后代

- **WHEN** `Hidden`/`Clip` 祖先设置相对偏移，其后代部分越出其最终视觉边框盒
- **THEN** 祖先按最终视觉边框盒及 `Clip` 边距裁剪后代的最终几何

#### Scenario: 视口外祖先与视口内后代独立判断可见性

- **WHEN** 祖先最终视觉边框盒位于视口外但其后代通过相对偏移或定位进入视口
- **THEN** 是否可见由每个节点自己的最终边框盒与有效裁剪交集分别判断

#### Scenario: 固定后代隔离祖先滚动与裁剪

- **WHEN** 可滚动且裁剪的祖先包含固定节点
- **THEN** 固定节点及其子树隔离祖先滚动、`Clip` 和裁剪边距，以视口作为新的裁剪基准

#### Scenario: 逐轴裁剪只约束对应轴并合成单个 clip_rect

- **WHEN** 祖先不同轴分别设置 `Clip`、`Hidden`、`Scroll` 或 `Auto`
- **THEN** 只约束对应轴并合成为一个 `clip_rect`，`Visible` 轴与 `Clip` 轴扩展边距互不污染

#### Scenario: 固定节点同时重置两轴裁剪基准

- **WHEN** 混合轴裁剪祖先包含固定节点
- **THEN** 固定节点将 x、y 两轴裁剪基准同时重置为目标视口

### Requirement: 显示列表与命中统一消费最终视觉几何

`LayoutTree::display_list` SHALL 按最终 `stacking_order` 升序仅消费最终 `border_box`、`clip_rect` 与 `visible`，`LayoutTree::hit_test` SHALL 按最终 `stacking_order` 降序仅检查可见节点且查询点同时位于最终 `clip_rect` 与最终 `border_box` 内。显示与命中 SHALL NOT 重新求解相对偏移、滚动、定位、`Clip` 或裁剪边距。`clip_rect` SHALL 已包含 `Clip` 轴扩展后的逐轴交集。

#### Scenario: 显示与命中共享扩展后的最终裁剪

- **WHEN** 对含相对偏移、`Clip` 祖先与裁剪边距的布局树执行 `display_list` 与 `hit_test`
- **THEN** 每个可见命令矩形等于最终 `border_box` 且裁剪等于节点 `clip_rect`，扩展区间内且位于最终边框盒的点可命中，区间外点不可命中

#### Scenario: 显示列表与命中共享最终几何

- **WHEN** 对含相对偏移的布局树生成显示列表并测试最终边框盒内外点
- **THEN** 命令矩形、裁剪与命中判定共享同一最终视觉几何

#### Scenario: 显示与命中共享逐轴合成裁剪

- **WHEN** 节点同时受到不同轴的祖先裁剪与 `Clip` 边距扩展
- **THEN** 显示命令裁剪、节点 `clip_rect` 与命中区域使用同一个逐轴合成结果

### Requirement: 相对定位与 z-index 层叠规则独立组合

`position: relative` SHALL NOT 创建层叠上下文，也不得改变任何节点的 `z_index`、`stacking_context` 或 `stacking_order`。五变体溢出、`Clip` 静态裁剪、裁剪边距、滚动与相对偏移 SHALL ONLY 改变最终视觉几何及对应轴裁剪与可见性，不得改变层叠排序。显示顺序与命中优先级 SHALL 仍由最终 `stacking_order` 决定。

#### Scenario: Clip 与相对偏移不改变层叠元数据

- **WHEN** 对同一含重叠兄弟与嵌套节点的视图仅添加相对偏移、五变体混合轴、`Clip` 裁剪边距或滚动偏移，不改变任何 `z-index`
- **THEN** 每个节点的 `z_index`、`stacking_context` 与 `stacking_order` 与无偏移基线逐项一致，仅最终几何、裁剪与可见性可能变化

#### Scenario: 相对定位不改变层叠元数据与顺序

- **WHEN** 同一视图仅增加或改变相对 inset
- **THEN** 所有节点层叠元数据、显示顺序与命中优先级保持不变

#### Scenario: 偏移与正负 z-index 组合

- **WHEN** 带相对偏移的兄弟节点分别具有负、零和正 `z-index`
- **THEN** 绘制与命中仍按既有负/正常/正分组和源顺序确定

#### Scenario: 混合轴裁剪与滚动不改变层叠顺序

- **WHEN** 在层叠视图中加入混合轴溢出、滚动与 `Clip` 边距
- **THEN** 最终 `stacking_order` 与无裁剪基线完全一致

### Requirement: 非有限与极端偏移保持有限确定性

系统 SHALL 将非有限 `Inset` 归一化为零，并以 `f64` 与 `MAX_LAYOUT_EXTENT` 安全钳制极端像素、百分比、相对偏移累计、滚动累计与 `Clip` 边距扩展。负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到安全上限。所有最终坐标、边界与裁剪 SHALL 保持有限，宽高非负且 `content_box` 不越出 `border_box`，空交集 SHALL 归一化为确定空矩形且 `visible = false`。

#### Scenario: 极端相对偏移与 Clip 边距有限确定

- **WHEN** 相对节点位于五变体混合轴与嵌套 `Clip` 祖先内，使用极大或非有限 inset、滚动偏移与裁剪边距，并连续执行两次布局
- **THEN** 两次偏移、几何、裁剪、可见性与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 非有限 inset 归一化为零

- **WHEN** 相对定位 inset 为 `NaN`、正负无穷或负长度
- **THEN** 对应相对偏移贡献归一化为零，布局不 panic 且不产生非有限几何

#### Scenario: 极大有限偏移与百分比安全钳制

- **WHEN** 相对 inset 使用极大有限像素或极大百分比
- **THEN** 百分比换算与累计结果钳制在有限范围内，矩形宽高保持非负

#### Scenario: 混合轴极端累计与裁剪保持有限确定

- **WHEN** 混合轴滚动、相对偏移、嵌套 `Clip` 与极端边距同时出现
- **THEN** 所有轴独立归一化，交集空时返回确定空矩形，重复布局逐项一致

### Requirement: 缺省兼容、双后端一致与架构红线

缺省定位、`Static` 与无 inset 的 `Relative` 场景 SHALL 保持既有零偏移几何、裁剪、可见性、显示、命中与 CPU/GPU 像素基线。单值 `overflow` 与零偏移的既有相对定位场景 SHALL 保持兼容。含相对定位、五变体混合轴、`Clip`、裁剪边距与滚动组合的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 在既有容差内一致消费。工作区 SHALL 不引入新 crate、第三方依赖、反向边、循环依赖、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 旧相对定位基线不回归

- **WHEN** 分别以缺省定位、显式 `Static` 与无 inset `Relative` 对既有垂直切片执行布局、显示、命中与 CPU/GPU 渲染
- **THEN** 全部偏移为零，几何、裁剪、可见性、命令、命中与像素输出与改动前基线一致

#### Scenario: 相对定位场景双后端一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含相对偏移、五变体混合轴、嵌套 `Clip`、裁剪边距、滚动与固定隔离的同一显示列表
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，旧缺省与零偏移基线不回归

#### Scenario: 缺省与显式 Static/Auto 基线一致

- **WHEN** 比较缺省样式与显式 `Position::Static`、`Inset::Auto` 的布局与像素结果
- **THEN** 两者最终几何、显示列表与渲染结果完全一致

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行依赖策略、静态检查与安全审计
- **THEN** 依赖保持向下无环，不引入 `unsafe`、动态解释器、JIT 或 tracing GC

#### Scenario: 混合轴相对定位场景 CPU/GPU 一致

- **WHEN** 对混合轴溢出祖先中的相对定位场景运行双后端渲染
- **THEN** CPU 与 GPU 消费同一显示列表并在既有容差内一致

### Requirement: 文档与蓝图记录相对定位迭代边界

实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`overflow_clip_margin`、相对定位最终视觉平移、`Clip` 与扩展区间裁剪、固定隔离、版本 `1.12`、实际验证命令与结果。文档 SHALL NOT 再把 `overflow: clip` 或基础裁剪边距描述为未实现，并继续明确滚动条、惯性/吸附、滚动事件、完整 CSS 定位与 scroll coupling、`clip-path`、圆角裁剪、`transform`/`translate`、grid 与增量布局等非目标。

#### Scenario: 相对定位文档与真实证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图、成熟度、版本与验证文档
- **THEN** 文档一致说明相对定位只在最终视觉平移、`Clip` 轴扩展区间参与最终裁剪、固定子树隔离祖先裁剪与边距、版本 `1.12`，所有测试数字与命令均来自实际运行结果

#### Scenario: 文档能力与真实证据一致

- **WHEN** 开发者阅读布局、语言、架构、蓝图和验证文档
- **THEN** 能确认相对定位、逐轴溢出、`Clip` 边距与固定逃逸的真实能力及未实现限制

#### Scenario: 相对定位文档记录逐轴溢出边界且无过期声明

- **WHEN** 完成迭代后检查文档与变更状态
- **THEN** 不得遗留相对定位或逐轴溢出未实现声明，并保留完整 CSS 裁剪与滚动耦合等非目标说明
