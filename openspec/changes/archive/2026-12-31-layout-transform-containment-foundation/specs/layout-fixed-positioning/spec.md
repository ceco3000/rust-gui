## REMOVED Requirements

### Requirement: 固定定位始终以目标视口为包含块
**Reason**: 1.14 规定固定节点优先以最近有效 `transform` 祖先的 `content_box` 为包含块，只有不存在候选时才回退目标视口。
**Migration**: 改用下方“固定定位优先取最近有效 transform 祖先 content_box 并回退目标视口”。

### Requirement: 固定节点复用确定性单轴 inset 求解
**Reason**: 求解器本身仍确定，但参照几何已从无条件视口改为最近有效 `transform` 祖先 `content_box` 或视口回退，旧条款未区分。
**Migration**: 改用下方“固定节点在选定包含块内复用确定性单轴 inset 求解”。

### Requirement: 固定节点后代布局、相对偏移隔离与嵌套固定定位
**Reason**: 祖先视觉累计与裁剪隔离现在取决于路径上是否存在有效 `transform` 祖先，且根节点/固定节点自身可作为后代候选。
**Migration**: 改用下方“固定节点后代布局与条件视觉隔离保持正常流和树不变量”。

### Requirement: 固定子树隔离祖先隐藏裁剪但自身仍裁剪内部
**Reason**: 固定子树仅在无有效 `transform` 祖先时逃逸祖先隐藏裁剪；存在候选时必须受祖先路径裁剪约束。
**Migration**: 改用下方“固定子树仅在无有效 transform 祖先时重置祖先隐藏裁剪”。

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中
**Reason**: 还需把有效 `transform` 祖先裁剪、`Auto` 原子上下文和条件固定隔离纳入同一最终几何与层叠消费契约。
**Migration**: 改用下方“最终几何统一驱动裁剪、可见性、显示与原子层叠命中”。

### Requirement: 固定定位独立组合 z-index 层叠规则
**Reason**: 固定定位本身不建上下文，但有效 `transform` 会使固定节点在 `z-index: auto` 时也成为原子上下文。
**Migration**: 改用下方“固定节点按 z-index 与有效 transform 条件建立层叠上下文”。

### Requirement: 非有限 inset 与极端固定几何保持有限确定
**Reason**: 极端场景现在还需包含有效 `transform` 祖先包含块、根/自身候选及嵌套固定条件隔离。
**Migration**: 改用下方“非有限 inset 与极端固定包含块几何保持有限确定”。

### Requirement: 缺省兼容、双后端一致与架构红线
**Reason**: 旧兼容条款把视口包含块和固定逃逸当作所有固定场景的固定基线，未覆盖无 `transform` 缺省与有 `transform` 新路径的区分。
**Migration**: 改用下方“缺省固定兼容、双后端一致与架构红线”。

### Requirement: 文档与蓝图记录固定定位迭代边界
**Reason**: 文档必须更新到版本 `1.14`，并移除固定始终以视口为包含块和始终逃逸祖先裁剪的声明。
**Migration**: 改用下方“文档与蓝图记录版本 1.14 固定定位迭代边界”。

## ADDED Requirements

### Requirement: 固定定位优先取最近有效 transform 祖先 content_box 并回退目标视口
固定节点的包含块 SHALL 取从其父链向上最近的、具有有效 `Style.transform` 的祖先的 `content_box`；不存在任何有效 `transform` 祖先时 SHALL 回退目标视口。节点自身的 `transform` SHALL NOT 使其成为自己的包含块，但根节点或固定节点自身的有效 `transform` SHALL 可作为其内部后代的候选。包含块 SHALL 保持 `content_box`，不得迁移到 padding box；正常定位祖先或静态定位祖先的 `transform` 参与候选，路径顺序以最近祖先为准。

#### Scenario: 最近 transform 祖先定义固定包含块

- **WHEN** 固定节点位于多个有效 `transform` 祖先内，最近候选的 `content_box` 为 `(10, 20, 120, 80)`，固定节点使用百分比 inset 与尺寸
- **THEN** 固定节点以该最近候选的 `content_box` 求解百分比和尺寸，不跳过候选祖先回退视口，也不使用候选的 padding box

#### Scenario: 无有效 transform 祖先时回退视口

- **WHEN** 固定节点路径上只有 `Static`/`Relative`/`Absolute`/`Sticky` 定位祖先但没有有效 `transform`
- **THEN** 固定节点继续以目标视口为包含块，保持旧视口求解结果

### Requirement: 固定节点在选定包含块内复用确定性单轴 inset 求解
固定节点 SHALL 在选定包含块内逐轴复用确定性 inset 求解：同时提供对应方向边界时在可用区间内求解，只提供单侧时按既有规则定位，其余冲突保持既有优先级。有效 `transform` 改变包含块候选时 SHALL 仅改变求解参照与后续允许的视觉累计，不改变单轴求解公式、树关系或正常流求解。

#### Scenario: Transform 祖先包含块与视口回退分别求解

- **WHEN** 同一固定节点的四边 inset 在“最近有效 `transform` 祖先 `content_box`”和“无视口外 transform 祖先的目标视口”两种布局中分别求解
- **THEN** 两轴分别在各自包含块尺寸内按同一确定性规则得到位置与尺寸，不将祖先 `transform` 的位移改写为 inset 零点

#### Scenario: 固定节点自身 transform 不参与自身求解

- **WHEN** 固定节点自身设置非零或显式零 `transform` 并位于普通定位祖先或视口路径中
- **THEN** 该节点自身不作为自己的包含块，其 inset 求解不读取自身 `content_box`，但自身 `transform` 仍作用于最终视觉并成为其后代的候选

### Requirement: 固定节点后代布局与条件视觉隔离保持正常流和树不变量
`Position::Fixed` SHALL 继续脱离正常流并保持自身与兄弟的既有正常流布局不变量；固定节点内部正常流、绝对与嵌套固定后代 SHALL 按各自规则布局。存在有效 `transform` 祖先时，固定节点 SHALL 累计祖先滚动、相对/粘性位移、`translate` 和祖先裁剪；不存在有效 `transform` 祖先时 SHALL 在这些方面重置并隔离祖先视觉状态。固定节点与 `transform` SHALL NOT 改变节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。

#### Scenario: 有候选祖先时累计、无候选时重置

- **WHEN** 同一固定子树分别位于带祖先滚动、相对/粘性位移、非零 `translate` 和裁剪但无有效 `transform` 祖先的路径，以及带有效 `transform` 祖先的路径
- **THEN** 前者按旧规则以视口重置这些祖先视觉状态；后者按普通路径累计祖先位移与裁剪，同时两场景的节点树、`source_path`、`z_index` 与滚动输入保持一致

#### Scenario: 嵌套固定与自身 transform

- **WHEN** 固定节点自身具有有效 `transform`，内部包含正常流、绝对与嵌套固定后代
- **THEN** 外层固定节点作为内部绝对与嵌套固定后代的候选，嵌套固定继续以最近有效 `transform` 祖先的 `content_box` 求解，内部后代不泄漏外层祖先位移

### Requirement: 固定子树仅在无有效 transform 祖先时重置祖先隐藏裁剪
不存在有效 `transform` 祖先的固定节点及其固定子树 SHALL 继续逃逸祖先隐藏裁剪、滚动裁剪和继承平移并采用目标视口裁剪，保持 1.13 隔离结果。存在有效 `transform` 祖先时，固定节点 SHALL NOT 无条件重置祖先裁剪，其最终有效裁剪 SHALL 与祖先滚动、相对/粘性位移、`translate` 及祖先 `Clip`/隐藏裁剪求交。固定节点自身的裁剪规则 SHALL 继续裁剪其内部非隔离后代，嵌套固定节点按自身路径是否具有有效 `transform` 祖先重新判定。

#### Scenario: transform 祖先固定节点仍受祖先裁剪

- **WHEN** 带 `overflow: hidden` 或 `overflow: clip` 的祖先同时具有有效 `transform`，其固定后代位于祖先最终裁剪区之外但位于目标视口内
- **THEN** 固定节点不可见且不可命中，其 `clip_rect` 体现祖先最终有效裁剪，而不再无条件重置到视口

#### Scenario: 无 transform 祖先固定子树保持逃逸

- **WHEN** 固定子树位于无有效 `transform` 的裁剪/平移/滚动祖先中，且固定容器自身裁剪其内部非固定后代
- **THEN** 固定节点及固定子树重置祖先视觉累计与裁剪并使用视口裁剪，固定容器自身的内部越界非固定后代仍被固定容器裁剪

### Requirement: 最终几何统一驱动裁剪、可见性、显示与原子层叠命中
固定节点最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` SHALL 统一由布局树写入，并由 `display_list`、`hit_test` 与后续运行时消费，不得在这些阶段重新解析样式或重算包含块/层叠/裁剪。有效 `transform` 且 `z-index: auto` 的固定节点 SHALL 作为正常流组中的原子上下文，其内部正负后代不得逃逸；固定节点自身 `transform`、祖先 `transform` 与显式整数 `z-index` 的组合结果 SHALL 与显示、命中和滚动查询一致。

#### Scenario: 固定节点显示与命中共享最终结果

- **WHEN** 对有/无有效 `transform` 祖先的固定节点执行布局后调用 `display_list` 与 `hit_test`
- **THEN** 命令矩形等于最终 `border_box`、命令裁剪等于最终 `clip_rect`，命中遵循同一最终验证可见性与 `stacking_order`，查询不重新计算视口回退或祖先累计

#### Scenario: 固定 Auto 上下文原子排序

- **WHEN** 固定节点使用 `z-index: auto` 且具有有效 `transform`，内部包含负整数与正整数后代并与外部兄弟重叠
- **THEN** 固定节点作为正常流原子上下文参与排序，内部后代不逃逸，外部兄弟不能插队到其内部层叠顺序

### Requirement: 固定节点按 z-index 与有效 transform 条件建立层叠上下文
固定定位本身 SHALL NOT 自动建立层叠上下文。非根固定节点 SHALL 仅在归一化 `z_index` 为 `ZIndex::Integer(_)` 或存在有效 `Style.transform` 时建立独立层叠上下文；两者同时存在时按整数所在负、正常、正组参与父级排序，同值按源树先序。有效 `transform` 且 `z-index: auto` 的固定节点 SHALL 作为正常流组原子上下文；根节点始终为根上下文。

#### Scenario: 固定定位的上下文组合

- **WHEN** 分别测试无 `z-index` 且无 `transform`、仅 `z-index: auto`、仅有效 `transform`、显式整数 `z-index` 且无 `transform`、以及显式整数与有效 `transform` 并存的固定节点
- **THEN** 前两者不为非根节点建立上下文，仅有效 `transform` 建立原子 `Auto` 上下文，显式整数建立整数上下文，二者并存时保持整数组与同值先序

#### Scenario: 根固定节点保持根上下文

- **WHEN** 根节点自身为 `Position::Fixed` 并分别设置缺省 `z-index` 与不同整数
- **THEN** 根节点 `stacking_context` 始终为 `true`，自身 `z-index` 不参与父级排序，子级与后代按根上下文规则稳定排序

### Requirement: 非有限 inset 与极端固定包含块几何保持有限确定
固定节点 inset、选定包含块、祖先视觉累计与裁剪 SHALL 使用有限、确定、无 panic 算法。程序化 `Inset` 与 `Transform::Translate` 的非有限值 SHALL 按既有归一化规则归零，有限极端值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，中间累计 SHALL 使用 `f64`；公开坐标与裁剪 SHALL 有限、负零归零、宽高非负且 `content_box` 不越出 `border_box`。零视口、极端 inset、多层有效 `transform` 候选、嵌套固定与空裁剪交集 SHALL 逐项确定且重复布局一致。

#### Scenario: 极端固定包含块重复布局一致

- **WHEN** 对包含零视口、非有限/极值 inset、非有限/极值 `translate`、多层有效 `transform` 候选、嵌套固定与裁剪组合的视图连续执行两次布局
- **THEN** 两次包含块、几何、`clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 缺失与零尺寸包含块安全

- **WHEN** 最近有效 `transform` 祖先的 `content_box` 为零尺寸或空裁剪，而目标视口仍有面积
- **THEN** 固定节点按已选定的空/零尺寸 `content_box` 得到确定有限结果与可见性，不私自回退视口或产生非有限坐标

### Requirement: 缺省固定兼容、双后端一致与架构红线
不存在有效 `transform` 的既有固定场景 SHALL 保持 `1.13` 的视口包含块、祖先视觉隔离、裁剪逃逸、显示、命中与 CPU/GPU 像素基线。包含有效 `transform` 祖先、根/自身候选、条件隔离与 `Auto` 原子上下文的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端在既有容差内一致消费，命中几何与绘制几何一致。工作区 SHALL 保持无环向下依赖，不引入新 crate、第三方依赖、反向边、`unsafe`、运行期动态解释器、JIT 或 tracing GC。

#### Scenario: 无 transform 固定基线不回归

- **WHEN** 对无 `transform` 的既有固定定位、滚动、裁剪、粘性、层叠与显示命中场景运行回归测试和 CPU/GPU 渲染
- **THEN** 包含块、祖先视觉隔离、视口裁剪、命令、命中与像素输出与 1.13 基线一致

#### Scenario: 新固定组合双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含有效 `transform` 祖先、嵌套固定、条件裁剪、显式/自动 `z-index` 与滚动粘性的同一 `DisplayList`
- **THEN** 两个后端在既有容差内产生一致的矩形、裁剪与像素结果，依赖与安全红线检查通过

### Requirement: 文档与蓝图记录版本 1.14 固定定位迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录固定定位脱离正常流、最近有效 `transform` 祖先 `content_box` 候选、无视口外候选时回退目标视口、根/自身候选、条件视觉累计与裁剪隔离、嵌套固定、层叠上下文组合、版本 `1.14` 和真实命令结果。文档 SHALL 移除“固定定位始终以视口为包含块”和“固定子树始终逃逸祖先裁剪”的过期声明，并保留完整 CSS 固定定位、完整 `transform` 与滚动系统等非目标。

#### Scenario: 固定定位文档与 1.14 证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明有效 `transform` 候选优先、无候选视口回退、条件隔离、嵌套固定、层叠组合、版本 `1.14` 和真实双后端结果，且无过期声明
