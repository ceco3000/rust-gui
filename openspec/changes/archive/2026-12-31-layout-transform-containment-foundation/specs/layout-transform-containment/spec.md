# layout-transform-containment Specification

## Purpose
定义版本 `1.14` 的有效 `Style.transform` 包含块与层叠上下文基础：以原始样式存在性判定有效 transform，建立原子层叠上下文，扩展绝对/固定定位包含块候选到最近有效 transform 祖先的 `content_box`，区分缺省 transform 与显式零平移，并保持正常流、滚动、粘性、过滤结果及 CPU/GPU 一致性。

## ADDED Requirements

### Requirement: 有效 transform 以原始 Style 存在性判定

系统 SHALL 将有效 `transform` 定义为 `Style.transform.is_some()`，包括 `Transform::Translate { x: 0.0, y: 0.0 }`。布局内部 SHALL 从原始 `Style` 读取有效性，并在祖先到后代的遍历中传递最近有效 `transform` 祖先信息；SHALL NOT 仅凭 `LayoutNode.translate == (0.0, 0.0)` 判断没有 `transform`，也不得把显式零平移归一化为缺省。`LayoutNode.translate` SHALL 继续只表示节点自身归一化平移贡献，公开字段与既有查询入口保持兼容。

#### Scenario: 显式零平移仍是有效 transform

- **WHEN** 对同一布局分别使用缺省 `Style.transform = None` 与 `Style.transform = Some(Transform::Translate { x: 0.0, y: 0.0 })`，其余样式与树结构相同
- **THEN** 两次布局的平移几何为零且正常流相同，但有效 transform 的节点参与层叠上下文与包含块候选判定，二者不能因 `LayoutNode.translate` 都等于零而被当作同一内部状态

#### Scenario: 祖先有效性经原始样式传播

- **WHEN** 中间祖先仅声明显式 `translate(0, 0)`，其后代没有自身 `transform`，并包含绝对或固定后代
- **THEN** 该中间祖先仍作为最近有效 `transform` 祖先被后继包含块和层叠上下文计算识别，后代不会因祖先平移值为零而丢失其包含块或原子上下文关系

### Requirement: 有效 transform 建立层叠上下文并原子化 Auto 节点

根节点 SHALL 始终建立根层叠上下文。非根节点 SHALL 在归一化 `z_index` 为 `ZIndex::Integer(_)` 或存在有效 `Style.transform` 时建立独立层叠上下文；仅由有效 `transform` 触发且 `z_index == ZIndex::Auto` 的上下文 SHALL 作为正常流组中的原子上下文参与父级排序，内部节点 SHALL NOT 逃逸到外层重新排序。`Position::Fixed`、`Position::Sticky` 本身不额外触发上下文，`overflow` 裁剪亦不创建上下文；层叠上下文与裁剪上下文保持独立。

#### Scenario: Auto transform 上下文原子化

- **WHEN** 一个 `z-index: auto` 且带有效 `transform` 的节点位于根下，内部包含负整数、正常流、正整数 `z-index` 后代，外层另有重叠兄弟节点
- **THEN** 该节点 `stacking_context = true` 并作为正常流组中的原子成员整体排序；内部后代只在该上下文内部按负、正常、正顺序排列，不能逃逸到根上下文与外部兄弟重新排序

#### Scenario: 显式零平移改变上下文而缺省不改变

- **WHEN** 两个非根节点分别声明 `z-index: auto` 与缺省 `z-index`，其中一个使用显式 `translate(0, 0)`，另一个未声明 `transform`
- **THEN** 显式零平移节点的 `stacking_context = true` 且成为原子上下文，未声明 `transform` 的节点保持 `stacking_context = false`，两者 `z_index` 均保持 `Auto`

#### Scenario: transform 不改变整数上下文和外层顺序

- **WHEN** 节点同时具有显式整数 `z-index` 与有效 `transform`，并与同 `z-index` 的兄弟重叠
- **THEN** 它仍按该整数所在负、正常或正组排序，同值按源树先序决胜，`transform` 不改变 `z_index` 或同值决胜顺序

### Requirement: 有效 transform 成为绝对定位包含块候选

绝对定位节点的包含块 SHALL 取最近满足 `Position != Position::Static` 或具有有效 `Style.transform` 的祖先的 `content_box`；两类条件命中同一祖先时仍取该祖先 `content_box`。节点自身的有效 `transform` SHALL NOT 使其成为自己的包含块，`transform` SHALL NOT 把包含块从 `content_box` 迁移到 padding box。无候选祖先时继续使用目标视口。包含块选择 SHALL 只影响 inset、百分比尺寸和自动尺寸求解所参照的几何，不改变正常流求解和树关系。

#### Scenario: transform 祖先先于静态定位成为候选

- **WHEN** 绝对节点位于一个 `Position::Static` 且带有效 `transform` 的祖先内，该祖先 `content_box` 为 `(10, 20, 120, 80)`，绝对节点使用百分比 inset 与百分比宽高
- **THEN** 绝对节点以该有效 `transform` 祖先的 `content_box` 为包含块求解百分比与宽高，而不是跳过该祖先查找更外层定位祖先或视口

#### Scenario: 最近候选仍是最近定位祖先或 transform 祖先

- **WHEN** 绝对节点路径上先有 `Position::Relative` 祖先，后又有带有效 `transform` 的 `Position::Static` 祖先（从节点向根更近者为后者或前者）
- **THEN** 选择从节点向根遇到的最近一个 `Position != Static` 或有效 `transform` 祖先的 `content_box`，不使用更远候选

#### Scenario: 节点自身 transform 不成为自身包含块

- **WHEN** 一个绝对节点自身具有有效 `transform` 且其父级是没有定位语义的静态祖先
- **THEN** 节点自身的 `transform` 不改变该绝对节点自己的包含块；只有其祖先或自身作为后代祖先时才参与后代包含块候选

### Requirement: 固定定位按有效 transform 祖先选择包含块与隔离

固定定位节点存在最近有效 `Style.transform` 祖先时，SHALL 以该祖先的 `content_box` 作为包含块，并 SHALL NOT 无条件将祖先视觉累计和裁剪重置为目标视口基准；其视觉几何按路径累计允许的滚动、相对、粘性、`translate` 与祖先裁剪。不存在有效 `transform` 祖先时，SHALL 继续以目标视口为包含块并保持既有固定边界重置规则。根节点自身具有有效 `transform` 时也作为全部后代的候选；固定节点自身具有有效 `transform` 时作为其内部后代的候选，嵌套固定节点按最近候选祖先重复判定。

#### Scenario: 有 transform 祖先时固定使用其内容盒

- **WHEN** 固定节点位于具有有效 `transform` 的静态祖先内，该祖先 `content_box` 为 `(8, 12, 200, 100)`，固定节点使用百分比 inset 与宽高，并同时处于滚动/相对/裁剪路径中
- **THEN** 固定节点以该祖先 `content_box` 求解 inset、尺寸与百分比，不无条件切换为视口尺寸，且不重置该有效祖先及其内部路径的视觉累计和裁剪

#### Scenario: 无 transform 祖先时保持视口隔离

- **WHEN** 固定节点位于没有有效 `transform` 的滚动、相对、粘性或裁剪祖先内
- **THEN** 固定节点继续以目标视口为包含块，重置祖先滚动、相对、粘性视觉位移、继承 `translate` 与裁剪基准，保持 `1.13` 的隔离结果

#### Scenario: 根节点自身有效 transform 成为后代候选

- **WHEN** 根节点设置显式 `translate(0, 0)` 或非零有效 `transform`，其后代包含绝对与固定节点
- **THEN** 后代在向上查找最近候选时将根节点的有效 `transform` 与根身份纳入候选，固定后代使用根节点 `content_box` 而非无条件跳过根节点

#### Scenario: 固定节点自身 transform 与嵌套固定

- **WHEN** 固定节点自身具有有效 `transform`，内部包含正常流、绝对与嵌套固定节点
- **THEN** 该固定节点自身不作为自己的包含块，但成为内部绝对与嵌套固定后代的候选；嵌套固定节点继续按最近有效 `transform` 祖先的 `content_box` 判定，不泄漏外层平移

### Requirement: 包含块与层叠扩展保持布局、裁剪和查询不变量

有效 `transform` SHALL NOT 改变正常流、节点尺寸、兄弟分配、父尺寸、flex 布局、margin、padding、`order`、节点 ID、父子关系、`children` 顺序、`source_path`、`z_index`、滚动范围、滚动偏移或粘性求解输入。包含块选择、上下文原子性、最终视觉累计与裁剪 SHALL 只通过布局树写入的最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 供显示列表和命中测试消费；`display_list`/`hit_test` 不得重新读取原始样式或重算包含块、裁剪与层叠。裁剪上下文与层叠上下文相互独立，`transform` 不创建裁剪区，引用 `overflow` 不创建层叠上下文。

#### Scenario: transform 不改变正常流和树不变量

- **WHEN** 对同一视图分别添加或移除有效 `transform`，保持尺寸、margin、padding、flex 属性、定位字段与 `z-index` 不变
- **THEN** 节点数量、ID、父子关系、`children` 顺序、`source_path`、正常流几何、滚动范围与偏移、粘性求解输入和 `z_index` 逐项保持不变，仅上下文、包含块相关求解及最终视觉/裁剪结果按规则变化

#### Scenario: Auto 上下文内显示与命中一致

- **WHEN** 一个有效 `transform` 的 `Auto` 上下文包含正负 `z-index` 后代和裁剪后代，外部存在重叠兄弟，并调用 `display_list` 与 `hit_test`
- **THEN** 上下文内显示与命中都遵循最终 `stacking_order` 和最终有效几何，不可见后代无命令且不可命中，外部兄弟不能穿透或抢占原子上下文内部的排序结果

### Requirement: 有效 transform 层叠与包含块结果保持有限确定和双后端一致

有效 `transform` 存在性、包含块选择、上下文原子性、最终视觉累计与裁剪 SHALL 使用有限、确定、无 panic 的算法。程序化非有限 `Translate` 继续按既有 `normalize_signed` 归零，有限极值按 `MAX_LAYOUT_EXTENT` 钳制，累计使用 `f64` 中间精度，公开坐标与裁剪有限且负零归零、宽高非负。相同输入重复布局 SHALL 逐项一致；CPU 与 GPU 后端 SHALL 消费同一 `DisplayList` 并在既有容差内一致，旧缺省无 transform 基线不得回归。

#### Scenario: 零平移与极端值都保持确定性

- **WHEN** 对包含显式 `translate(0, 0)`、非有限/极值 translate、transform 祖先包含块、Auto 上下文与嵌套固定的视图连续执行两次布局并分别使用 CPU/GPU 后端
- **THEN** 两次布局的 `stacking_context`、包含块结果、最终几何、`clip_rect`、`visible`、`stacking_order` 与显示命令逐项相同，CPU/GPU 在既有容差内一致且全程无 panic

### Requirement: 文档与验证证据记录 1.14 的 transform 包含块边界

实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录有效 `Style.transform.is_some()`、零平移与缺省差异、`Auto` 上下文原子化、绝对/固定 `content_box` 候选、根/自身候选、固定条件隔离、最终裁剪/显示/命中及版本 `1.14` 的真实命令和结果。文档 SHALL 移除“完整 CSS transform 包含块或层叠上下文尚未实现”或“固定始终以视口为包含块”等与 1.14 冲突的笼统表述，并保留旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc`、三维变换等剩余非目标。

#### Scenario: 文档与规格一致记录 1.14

- **WHEN** 实现完成后核对语言、几何、架构、蓝图、验证文档与本变更规格
- **THEN** 文档一致说明有效 transform 的判定、层叠上下文/原子性、绝对与固定包含块条件、无 transform 祖先时的固定隔离、零平移差异、测试命令与双后端证据，版本为 `1.14` 且无过期未实现声明
