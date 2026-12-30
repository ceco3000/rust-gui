## REMOVED Requirements

### Requirement: 最近定位祖先或视口定义绝对定位包含块
**Reason**: 1.14 将具有有效 `Style.transform` 的 `Position::Static` 祖先也纳入绝对定位包含块候选，旧条款只考虑定位祖先或视口。
**Migration**: 改用下方“最近定位祖先或有效 transform 祖先或视口定义绝对定位包含块”。

### Requirement: 绝对节点后代布局与相对偏移累计分离
**Reason**: 绝对节点后代中的固定子树现在仅在无有效 `transform` 祖先时隔离祖先视觉累计与裁剪，存在候选时按普通路径累计。
**Migration**: 改用下方“绝对节点后代布局与条件固定隔离保持累计不变量”。

### Requirement: 最终几何统一驱动裁剪、可见性、显示与命中
**Reason**: 有效 `transform` 上下文、`Auto` 原子排序及固定条件隔离均需通过同一最终几何和层叠结果进入显示与命中。
**Migration**: 改用下方“最终几何统一驱动裁剪、可见性、显示与原子层叠命中”。

### Requirement: 绝对定位独立组合 z-index 层叠规则
**Reason**: 绝对定位本身不建层叠上下文，但有效 `transform` 可使其在 `z-index: auto` 时成为原子上下文。
**Migration**: 改用下方“绝对定位按 z-index 与有效 transform 条件建立或参与层叠上下文”。

### Requirement: 非有限 inset 与极端绝对几何保持有限确定
**Reason**: 极端测试还需覆盖有效 `transform` 祖先 `content_box`、根候选、固定后代条件隔离及 `Auto` 原子排序。
**Migration**: 改用下方“非有限 inset 与极端绝对包含块几何保持有限确定”。

### Requirement: 缺省兼容、双后端一致与架构红线
**Reason**: 旧条款未区分无 `transform` 的绝对定位缺省兼容路径与有效 `transform` 祖先参与包含块的新路径。
**Migration**: 改用下方“缺省绝对定位兼容、双后端一致与架构红线”。

### Requirement: 文档与蓝图记录绝对定位迭代边界
**Reason**: 文档需升级到版本 `1.14`，记录有效 `transform` 祖先作为包含块候选并清理旧的固定无条件逃逸声明。
**Migration**: 改用下方“文档与蓝图记录版本 1.14 绝对定位迭代边界”。

## ADDED Requirements

### Requirement: 最近定位祖先或有效 transform 祖先或视口定义绝对定位包含块
绝对定位节点的包含块 SHALL 取从父链向上最近的满足 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先的 `content_box`。节点自身的有效 `transform` SHALL NOT 使其成为自己的包含块，根节点及节点的有效 `transform` 可作为后代候选；不存在候选祖先时 SHALL 继续使用目标视口。命中同一祖先时仍使用其 `content_box`，不得迁移到 padding box。

#### Scenario: 静态 transform 祖先先于更外层定位祖先

- **WHEN** 绝对节点位于一个 `Position::Static` 且具有有效 `transform` 的祖先内，该祖先 `content_box` 为 `(10, 20, 120, 80)`，更外层还存在定位祖先
- **THEN** 绝对节点选择最近的静态定位 `transform` 祖先作为包含块并按该 `content_box` 求解 inset、百分比尺寸和自动尺寸

#### Scenario: 最近定位祖先与最近 transform 祖先按路径顺序选择

- **WHEN** 绝对节点路径上在不同深度分别存在 `Position::Relative` 祖先和带有效 `transform` 的 `Position::Static` 祖先
- **THEN** 系统选择距离节点最近的任一条件命中祖先，不固定优先定位类型或 `transform` 类型

#### Scenario: 节点自身与根节点候选边界

- **WHEN** 绝对节点自身具有有效 `transform`，且路径上可能只有根节点具有有效 `transform`
- **THEN** 绝对节点自身不成为自己的包含块，根节点有效 `transform` 可作为其祖先候选，无任何候选时才回退目标视口

### Requirement: 绝对节点后代布局与条件固定隔离保持累计不变量
绝对定位节点 SHALL 继续脱离正常流，其正常流/绝对/固定后代按各自规则布局；祖先相对偏移、滚动、粘性与 `translate` SHALL 按允许路径累计到最终视觉几何。绝对节点后代中的固定子树 SHALL 仅在不存在有效 `transform` 祖先时隔离祖先视觉累计与裁剪，存在有效 `transform` 祖先时 SHALL 按普通路径累计。包含块选择与 `transform` SHALL NOT 改变节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围/偏移或粘性求解输入。

#### Scenario: 绝对节点后代中固定子树的两种路径

- **WHEN** 绝对节点内部包含固定后代，分别位于无有效 `transform` 祖先与有有效 `transform` 祖先的路径
- **THEN** 前者固定子树重置祖先视觉状态并视口隔离，后者累计祖先滚动、相对/粘性、`translate` 与裁剪，两场景的正常流与树关系不变

#### Scenario: 绝对包含块不影响兄弟正常流

- **WHEN** 向容器加入或移除一个有效 `transform` 的祖先，从而改变内部绝对节点包含块，同时保持其他正常流样式不变
- **THEN** 绝对节点及其固定后代之外的正常流位置、父尺寸、flex 分配和树关系保持不变，仅允许的包含块与视觉结果变化

### Requirement: 最终几何统一驱动裁剪、可见性、显示与原子层叠命中
绝对定位节点及其后代的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` SHALL 由布局树统一写入并供 `display_list` 与 `hit_test` 消费，不得在查询阶段重新读取样式或重算包含块、层叠、裁剪与位移。有效 `transform` 且 `z-index: auto` 的绝对节点 SHALL 作为正常流组中的原子上下文，内部正负后代不得逃逸；固定后代的裁剪则按最近有效 `transform` 祖先条件消费。

#### Scenario: 绝对定位显示与命中共享最终几何

- **WHEN** 对包含有效 `transform` 包含块、重叠绝对节点、原子上下文与可选固定后代的布局树执行布局、显示和命中
- **THEN** 命令矩形和裁剪与节点最终 `border_box`、`clip_rect` 一致，命中遵循最终可见性与 `stacking_order`，且不重新计算祖先包含块

#### Scenario: 绝对 Auto 上下文不逃逸

- **WHEN** 绝对节点使用 `z-index: auto` 且具有有效 `transform`，内部包含负整数与正整数后代，外层存在重叠节点
- **THEN** 绝对节点作为原子上下文整体按正常流组排序，内部后代仅在内部排序，不能逃逸到根上下文

### Requirement: 绝对定位按 z-index 与有效 transform 条件建立或参与层叠上下文
绝对定位本身 SHALL NOT 自动创建层叠上下文。非根绝对节点 SHALL 在显式整数 `z_index` 或有效 `Style.transform` 时建立独立上下文；有效 `transform` 且 `z-index: auto` 时形成正常流组原子上下文；同时具有整数 `z-index` 与有效 `transform` 时按整数组和同值源先序排序。根节点始终为根上下文，节点 `transform` 不改变自身 `z_index` 或树顺序。

#### Scenario: 绝对定位上下文条件组合

- **WHEN** 分别测试无 `z-index` 且无 `transform`、仅 `z-index: auto`、仅有效 `transform`、显式整数 `z-index`、以及两者并存的非根绝对节点
- **THEN** 前两者不建立上下文，仅有效 `transform` 建立原子 `Auto` 上下文，显式整数建立整数上下文，两者并存时仍按该整数与同值先序参与父级排序

#### Scenario: 根绝对节点与后代候选

- **WHEN** 根节点为 `Position::Absolute` 或具有有效 `transform`，并包含绝对节点
- **THEN** 根节点始终为根层叠上下文且自身整数不参与父级排序，其有效 `transform` 仅作为后代包含块候选而不改变根身份

### Requirement: 非有限 inset 与极端绝对包含块几何保持有限确定
绝对节点 inset、选定 `content_box`、相对偏移、滚动、粘性、`translate` 与裁剪累计 SHALL 使用有限、确定、无 panic 算法。非有限程序化 `Inset` 与 `Transform` 分量 SHALL 按既有规则归零，有限极端值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`，中间累计 SHALL 使用 `f64`；公开几何与裁剪 SHALL 有限、负零归零、宽高非负且 `content_box` 不越出 `border_box`。零视口、零尺寸候选、极端 inset、多层 `transform` 与裁剪空交集 SHALL 重复布局逐项一致。

#### Scenario: 极端绝对包含块重复布局一致

- **WHEN** 对含零视口、零尺寸有效 `transform` 祖先、根/自身候选、非有限/极值 inset 与 `translate`、滚动裁剪和固定后代的视图连续执行两次布局
- **THEN** 两次包含块、正常流/最终几何、`clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，全部公开值有限且无 panic

#### Scenario: 空候选几何安全

- **WHEN** 最近有效 `transform` 或定位祖先的 `content_box` 为零尺寸，且更外层存在非空候选或视口
- **THEN** 绝对节点按最近候选的有限零尺寸几何完成确定性求解，不跳过候选，不产生非有限值或 panic

### Requirement: 缺省绝对定位兼容、双后端一致与架构红线
无有效 `transform` 的既有绝对定位、定位祖先、视口回退、固定后代隔离、显示、命中与 CPU/GPU 像素基线 SHALL 保持兼容。包含有效 `transform` 祖先包含块、根/自身候选、条件固定隔离与 `Auto` 原子上下文的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端在既有容差内一致消费，命中几何与绘制几何一致。工作区 SHALL 保持无环向下依赖，不引入新 crate、第三方依赖、反向边、`unsafe`、运行期动态解释器、JIT 或 tracing GC。

#### Scenario: 无 transform 绝对基线不回归

- **WHEN** 对无 `transform` 的既有定位祖先、视口回退、固定子树隔离、滚动裁剪与层叠场景执行回归和 CPU/GPU 渲染
- **THEN** 包含块、最终几何、裁剪、显示、命中与像素结果与 1.13 基线一致

#### Scenario: 新绝对包含块场景双后端一致

- **WHEN** 使用 CPU 与 GPU 后端渲染含静态 `transform` 祖先、最近候选、根候选、条件固定裁剪与 `Auto` 原子上下文的同一 `DisplayList`
- **THEN** 两个后端在既有容差内产生一致的矩形、裁剪与像素结果，依赖与安全红线检查通过

### Requirement: 文档与蓝图记录版本 1.14 绝对定位迭代边界
实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录绝对定位包含块候选扩展为最近定位祖先或有效 `transform` 祖先的 `content_box`、无视口外候选时回退视口、根/自身边界、条件固定隔离、层叠上下文组合、版本 `1.14` 和真实命令结果。文档 SHALL 移除“`transform` 不参与绝对定位包含块或层叠上下文”“固定子树始终逃逸祖先裁剪”的过期声明，并保留完整 CSS 定位、完整 `transform` 与平台能力等非目标。

#### Scenario: 绝对定位文档与 1.14 证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本表与验证记录
- **THEN** 文档一致说明最近定位/`transform` 候选、`content_box`、视口回退、条件隔离、层叠组合、版本 `1.14` 和真实双后端结果，且无过期声明
