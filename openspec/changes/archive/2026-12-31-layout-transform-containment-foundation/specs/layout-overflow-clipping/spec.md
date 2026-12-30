## REMOVED Requirements

### Requirement: overflow hidden 只裁剪后代而不裁剪自身
**Reason**: 固定节点及其固定子树并非始终逃逸祖先 `Hidden` 裁剪；1.14 仅在路径上不存在有效 `Style.transform` 祖先时保留固定边界隔离，且 `overflow` 本身不创建层叠上下文。
**Migration**: 改用下方“overflow hidden 只裁剪符合条件的非固定后代且 overflow 不创建层叠上下文”。

### Requirement: 隐藏裁剪盒采用边框盒近似且不改变布局
**Reason**: 固定边界的裁剪重置现在取决于是否存在有效 `Style.transform` 祖先，且有效 `transform` 祖先的 `content_box` 可成为固定包含块；旧条款无条件声明固定子树重置裁剪基准。
**Migration**: 改用下方“隐藏裁剪盒基于最终视觉边框盒并仅在无有效 transform 祖先时重置固定边界”。

### Requirement: 显示列表与命中测试共享有效裁剪几何
**Reason**: 显示与命中还需在条件固定路径、有效 `transform` 祖先裁剪及 `Auto` 原子层叠上下文中保持同一最终几何与层叠结果。
**Migration**: 改用下方“显示列表与命中测试共享有效裁剪几何与条件固定路径”。

### Requirement: 缺省可见保持兼容且新裁剪场景跨后端一致
**Reason**: 兼容性边界需区分无有效 `transform` 的既有固定逃逸基线与存在有效 `transform` 祖先、零平移和 `Auto` 原子上下文的新路径。
**Migration**: 改用下方“缺省可见兼容、条件固定与双后端一致（版本 1.14）”。

### Requirement: 文档与验证证据记录溢出裁剪迭代边界
**Reason**: 文档必须更新到版本 `1.14`，移除固定始终逃逸祖先裁剪以及 `transform` 不参与包含块与层叠上下文的过期声明。
**Migration**: 改用下方“文档与验证证据记录版本 1.14 溢出裁剪迭代边界”。

## ADDED Requirements

### Requirement: overflow hidden 只裁剪符合条件的非固定后代且 overflow 不创建层叠上下文
逐轴解析后，`Clip`、`Hidden`、`Scroll` 与 `Auto` SHALL 只在对应非 `Visible` 轴裁剪符合条件后代，SHALL NOT 裁剪节点自身。固定节点及其固定子树仅在路径上不存在有效 `Style.transform` 祖先时逃逸祖先 `Hidden` 裁剪；存在有效 `Style.transform` 祖先时 SHALL 按普通累计路径受祖先 `Hidden` 裁剪。`Clip` 与 `Hidden` 该轴不施加滚动偏移，最大滚动范围为 `0`；`Scroll` 与 `Auto` 可施加有限、已钳制滚动偏移并按包含祖先与自身 `translate` 的最终边框盒裁剪。`overflow_clip_margin` SHALL 只对 `Clip` 轴生效，`Visible`、`Hidden`、`Scroll` 与 `Auto` 轴不得因该字段扩展裁剪区。`overflow` 本身 SHALL NOT 创建层叠上下文；非根节点仅在归一化 `z_index` 为 `ZIndex::Integer(_)` 或 `Style.transform.is_some()` 时建立层叠上下文，由有效 `transform` 触发且 `z-index: auto` 的上下文 SHALL 作为原子正常流上下文。祖先与自身 `translate` SHALL NOT 改变布局几何、溢出模式、滚动范围、滚动偏移或父子关系。

#### Scenario: 固定节点在无有效 transform 祖先时逃逸祖先隐藏裁剪

- **WHEN** 一个设置 `overflow: hidden` 的普通祖先包含固定节点，固定节点位于祖先裁剪区外但在目标视口内，且固定节点路径上不存在任何有效 `Style.transform` 祖先
- **THEN** 固定节点以目标视口为包含块并重置两轴裁剪基准，不被祖先 `Hidden` 裁剪，视口内最终边框盒与 `clip_rect` 交集可见且可命中

#### Scenario: 固定节点在有效 transform 祖先内时受祖先隐藏裁剪

- **WHEN** 一个 `Position::Static` 且声明有效 `transform`（包括显式 `translate(0, 0)`）的祖先同时设置 `overflow: hidden`，其 `content_box` 为 `(20, 30, 100, 80)`，内部固定节点部分越出该隐藏裁剪区
- **THEN** 固定节点以该祖先 `content_box` 为包含块并沿普通路径受祖先 `Hidden` 裁剪，越出部分不生成绘制命令且不可命中，不再无条件重置为目标视口

#### Scenario: overflow 本身不建立层叠上下文而有效 transform 建立原子上下文

- **WHEN** 两个非根节点均无整数 `z-index`，一个仅分别设置 `overflow: hidden|clip|scroll|auto` 且无 `transform`，另一个设置同样溢出并声明显式 `translate(0, 0)`
- **THEN** 无 `transform` 节点的 `stacking_context = false`，有效 `transform` 节点 `stacking_context = true` 且作为正常流组中的原子层叠上下文，内部后代不逃逸到外层排序

### Requirement: 隐藏裁剪盒基于最终视觉边框盒并仅在无有效 transform 祖先时重置固定边界
`Clip`、`Hidden`、`Scroll` 与 `Auto` 的裁剪盒 SHALL 以祖先包含自身 `translate` 的最终视觉 `border_box` 为基准，`overflow_clip_margin` SHALL 仅扩展有效 `Clip` 轴的该基准区间，不改变边框盒、内容盒、正常流尺寸、兄弟分配、滚动范围、滚动偏移或父子关系。被祖先裁剪的节点 SHALL 保留完整最终布局几何，只有有效 `clip_rect` 与可见性反映裁剪结果。固定节点及其固定子树仅在路径上不存在有效 `Style.transform` 祖先时 SHALL 在不发生任何 `transform` 祖先候选的情况下将两轴裁剪基准重置为目标视口、隔离祖先 `Clip`、裁剪边距、其他裁剪、滚动与继承 `translate`，保留固定自身 `translate` 与逐轴溢出，并在内部继续应用自身 `Clip` 与边距，嵌套固定再次按最近候选判定。存在最近有效 `Style.transform` 祖先时，固定节点 SHALL 以该祖先 `content_box` 为包含块并沿普通路径累计祖先滚动、相对、粘性、`translate` 与祖先裁剪，不重置祖先裁剪基准。根节点或固定节点自身的有效 `transform` SHALL 作为内部后代的包含块候选，但 SHALL NOT 使节点成为自己的包含块；有效 `transform` 严格由 `Style.transform.is_some()` 判定，包括显式 `translate(0, 0)`，不得由 `LayoutNode.translate == (0.0, 0.0)` 推断。

#### Scenario: 无有效 transform 祖先时固定子树逃逸祖先 Clip 与裁剪边距

- **WHEN** 具有 `overflow: clip`、非零 `overflow-clip-margin`、`Scroll` 与受限 `translate` 的祖先包含带自身 `translate` 的固定节点，固定节点位于祖先裁剪区和滚动内容区外但在目标视口内，且路径上没有有效 `Style.transform` 祖先
- **THEN** 固定节点及其固定子树不累计祖先滚动或平移、不继承祖先 `Clip` 与裁剪边距，保留自身 `translate` 并以目标视口裁剪，固定子树内部自有 `Clip` 与边距仍独立生效

#### Scenario: 有有效 transform 祖先时固定子树受祖先 Clip 与裁剪边距约束

- **WHEN** 一个声明显式 `translate(0, 0)` 的静态祖先设置 `overflow_x: clip` 与非零裁剪边距，其 `content_box` 为 `(10, 20, 120, 80)`，内部固定节点部分位于扩展裁剪区之外
- **THEN** 固定节点以最近有效 `transform` 祖先的 `content_box` 为包含块并沿普通路径受祖先 `Clip` 扩展区间裁剪，不重置为目标视口裁剪，越出有效 `clip_rect` 的部分不可见且不可命中

#### Scenario: 固定节点自身有效 transform 作为后代候选但不作为自身包含块

- **WHEN** 固定节点自身声明显式 `translate(0, 0)` 或非零有效 `transform`，内部包含正常流、绝对与嵌套固定节点，且外层还存在有效 `transform` 祖先
- **THEN** 该固定节点自身不作为自己的包含块，但其有效 `transform` 成为内部绝对与嵌套固定后代的较近候选，并在 `z-index: auto` 时建立原子上下文；显式零平移与缺省 `transform` 的几何相同但包含块/上下文判定不同

### Requirement: 显示列表与命中测试共享有效裁剪几何与条件固定路径
系统 SHALL 将逐轴裁剪与边距扩展后的交集合成为公开唯一的 `Rect` 型 `clip_rect`。节点 SHALL 仅在包含祖先与自身 `translate` 的最终视觉 `border_box` 与有效 `clip_rect` 在 x、y 两轴均有正面积交集时 `visible = true`。`LayoutTree::display_list` SHALL 按最终 `stacking_order` 升序为可见节点输出命令，命令矩形使用最终 `border_box` 且裁剪等于节点 `clip_rect`。`LayoutTree::hit_test` SHALL 按最终 `stacking_order` 降序仅检查 `visible = true` 且查询点同时位于最终 `border_box` 与 `clip_rect` 内的节点。显示与命中 SHALL 共享条件固定路径、有效 `transform` 祖先裁剪与 `Auto` 原子上下文结果，且 SHALL NOT 重新读取原始样式、重新解析 `Clip`、重新扩展边距、重新累计 `translate`、重新选择包含块或再次执行定位和层叠求解。

#### Scenario: 固定节点逃逸祖先裁剪后的显示与命中一致

- **WHEN** 路径上没有有效 `Style.transform` 祖先，一个 `Hidden` 或带裁剪边距的 `Clip` 祖先包含固定节点，固定节点在祖先裁剪区外但在目标视口内，随后调用 `display_list` 与 `hit_test`
- **THEN** 固定节点命令矩形等于其最终 `border_box`、裁剪等于其目标视口约束的 `clip_rect`，查询固定节点内部视口点时命中该节点，查询视口外点不命中，显示与命中完全一致

#### Scenario: 固定节点在有效 transform 祖先内时裁剪后显示与命中一致

- **WHEN** 一个有效 `transform` 祖先设置 `Clip` 与裁剪边距并包含部分越界的固定节点，调用 `display_list` 与 `hit_test` 分别查询扩展裁剪区内、外点
- **THEN** 命令矩形与命中均使用同一最终视觉 `border_box`、`clip_rect` 与 `visible`，扩展裁剪区内可见且可命中，区外无命令且不可命中

#### Scenario: Auto 原子上下文内嵌套裁剪的显示与命中一致

- **WHEN** 一个 `z-index: auto` 且带显式 `translate(0, 0)` 的原子上下文内部包含负整数、正整数、裁剪与不可见后代，外层另有重叠兄弟，并调用 `display_list` 与 `hit_test`
- **THEN** 显示顺序与命中优先级共同遵循最终 `stacking_order` 与最终有效几何，原子上下文内部排序不逃逸到外层，不可见后代无命令且不可命中

### Requirement: 缺省可见兼容、条件固定与双后端一致（版本 1.14）
缺省 `overflow`、显式 `Visible`、既有 `Hidden`、`Scroll`、`Auto`、零滚动偏移、零裁剪边距与零 `translate` 且不存在有效 `transform` 祖先的固定场景 SHALL 保持既有布局坐标、视口裁剪、显示列表、命中与 CPU/GPU 像素基线。含五变体混合轴、嵌套 `Clip` 与边距、有效 `transform` 包含块、显式零平移、`Auto` 原子上下文、条件固定隔离和固定祖先裁剪的布局 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内一致。系统 SHALL 对负值、非有限或极大裁剪边距完成归一化与安全钳制，程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零、有限极值钳制到 `±MAX_LAYOUT_EXTENT`，全部公开几何、平移与裁剪保持有限、负零归零、宽高非负且无 panic。工作区 SHALL NOT 引入新 crate、第三方依赖、反向边、循环依赖、`unsafe`、运行期动态引擎、JIT 或 tracing GC。

#### Scenario: 缺省与无 transform 固定基线不回归

- **WHEN** 分别以缺省溢出、显式 `Visible`、既有 `Hidden`/`Scroll`/`Auto` 零偏移、零边距、零 `translate` 及无有效 `transform` 祖先的固定逃逸场景执行布局、显示、命中与 CPU/GPU 渲染
- **THEN** 几何、裁剪、可见性、命令、命中与像素输出与 `1.13` 基线一致

#### Scenario: 有效 transform 裁剪与条件固定场景双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含有效 `transform` 祖先、显式 `translate(0, 0)`、`Auto` 原子上下文、嵌套 `Clip` 与边距、滚动及条件固定裁剪的同一 `DisplayList`
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，条件固定路径与层叠结果一致且全部公开数值有限

#### Scenario: 极端裁剪边距与零平移保持确定有限

- **WHEN** 对包含零视口、负值/非有限/极大裁剪边距、显式零平移、非有限/极值 `translate`、有效 `transform` 祖先与条件固定的视图连续执行两次布局
- **THEN** 边距与平移按既有规则归一化钳制，两次 `clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

### Requirement: 文档与验证证据记录版本 1.14 溢出裁剪迭代边界
实现完成后，系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础语法与级联、仅 `Clip` 轴扩展、五变体聚合优先级、有效 `Style.transform.is_some()` 判定与显式零平移差异、`Auto` 原子上下文、有效 `transform` 祖先 `content_box`、固定条件裁剪隔离、包含受限 `translate` 的最终边框盒裁剪、版本 `1.14`、实际验证命令与结果。文档 SHALL 移除固定始终逃逸祖先裁剪以及 `transform` 不参与包含块或层叠上下文的过期声明，不得把本轮描述为完整 CSS 溢出或 transform 系统，并保留 `clip-path`、圆角精确裁剪、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`、scroll coupling、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform、grid 或增量布局等非目标。

#### Scenario: 文档与真实验证一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明五变体、静态裁剪与非滚动身份、裁剪边距子集、有效 `transform` 包含块与 `Auto` 原子上下文、条件固定裁剪、混合轴规则与受限 `translate` 最终裁剪契约，版本为 `1.14`，所有测试数字、双后端结果与命令均来自实际运行结果且无过期声明
