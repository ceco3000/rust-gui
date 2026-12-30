# layout-overflow-clipping Specification

## Purpose
定义静态溢出裁剪基础：公开 `Overflow` 类型与 `Style.overflow` 级联，扩展 `style!` 静态语法，明确 `overflow: hidden` 只裁剪后代、裁剪盒采用边框盒近似、嵌套隐藏祖先逐层求交、空裁剪归一化、被裁节点保留布局但不可见不可命中，以及绘制与命中共享有效裁剪几何。

## Requirements

### Requirement: Overflow 类型与 Style 字段公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `Overflow::{Visible, Hidden}` 并由根模块重导出，`Overflow` SHALL 支持 `Debug`、`Clone`、`Copy`、`PartialEq` 与 `Eq`。`Style` SHALL 新增 `overflow: Option<Overflow>` 且缺省为 `None`；`Style::apply_over` SHALL 使用 `other.overflow.or(self.overflow)` 逐字段覆盖。

#### Scenario: 从根模块构造与匹配 Overflow

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Overflow`，并构造 `Overflow::Visible` 与 `Overflow::Hidden`
- **THEN** 两个值可复制、比较并按公开变体匹配，`Style::default().overflow` 为 `None`

#### Scenario: 显式溢出值覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `overflow: Some(Overflow::Hidden)`，覆盖规则分别设置 `Some(Overflow::Visible)` 与 `None`
- **THEN** 前者合并为 `Some(Overflow::Visible)`，后者保留 `Some(Overflow::Hidden)`，且级联不影响其他样式字段

### Requirement: style! 编译期接受 overflow 可见与隐藏关键字

`style!` SHALL 在编译期接受 `overflow: visible` 与 `overflow: hidden`，分别展开为 `Some(Overflow::Visible)` 与 `Some(Overflow::Hidden)`；同规则内重复声明以最后一次为准。宏 SHALL 直接展开公开枚举字面量，不得引入运行期解析。

#### Scenario: 展开合法 overflow 声明

- **WHEN** 在 `style!` 中声明 `overflow: visible` 或 `overflow: hidden`，并测试同一规则连续声明两个值
- **THEN** 宏成功展开为对应的 `Some(Overflow::...)` 字面量，重复声明以最后一次为准

#### Scenario: 非法 overflow 声明编译失败

- **WHEN** `style!` 收到 `overflow:`、`overflow: scroll`、`overflow: auto`、`overflow: clip`、`overflow: hidden 1px`、`overflow: HIDDEN`、`overflow-x: hidden` 或 `overflow-y: hidden` 之一
- **THEN** 编译失败并给出对应声明错误，不生成可执行样式规则

### Requirement: overflow hidden 只裁剪后代而不裁剪自身

有效 `Overflow::Hidden` 节点的自身 `clip_rect`、可见性、背景与边框 SHALL 只受目标视口与更早适用祖先裁剪约束；其子后代的有效裁剪区 SHALL 与该节点的最终视觉 `border_box`（包含允许的相对与粘性视觉位移后的位置）求交。隐藏节点本身 SHALL 在继承裁剪允许时保持可见、可绘制并可命中。有效裁剪路径遇到 `Position::Sticky` 节点时 SHALL NOT 重置继承裁剪基准，因此粘性节点及其正常流、相对、绝对与粘性后代继续受路径上祖先 `Overflow::Hidden` 的最终视觉 `border_box` 约束；粘性节点自身设置 `Overflow::Hidden` 时，其最终视觉 `border_box` SHALL 裁剪其后续正常流、相对、绝对与粘性后代，但不裁剪自身，且 SHALL NOT 阻止后续 `Position::Fixed` 后代重置裁剪基准。有效裁剪路径遇到 `Position::Fixed` 节点时 SHALL 以目标视口重置继承裁剪基准，因此固定节点及其内部正常流、相对、绝对与粘性后代 SHALL NOT 被固定节点之上的 `Overflow::Hidden` 祖先（包括粘性隐藏祖先）裁剪；固定节点自身设置 `Overflow::Hidden` 时，其最终视觉边框盒 SHALL 只裁剪其后续正常流、相对、绝对与粘性后代，后续 `Position::Fixed` 后代 SHALL 再次以目标视口重置裁剪基准而不被该固定祖先裁剪。固定节点自身 SHALL 不因自身 `Overflow::Hidden` 被裁剪，并继续按重置后的目标视口基准决定可见性、绘制与命中。

#### Scenario: 隐藏容器自身仍绘制并可命中

- **WHEN** 一个位于视口内且背景与边框非透明的容器设置 `overflow: hidden`，目标点位于容器边框盒内的继承裁剪区域中
- **THEN** 容器的 `visible` 为 `true`，显示列表保留其背景与边框命令，命中测试可返回容器节点，且其自身不因 `overflow: hidden` 被裁剪

#### Scenario: 超出隐藏容器的后代被裁剪但保留完整几何

- **WHEN** 隐藏容器边框盒为 `(0, 0, 100, 100)`，非固定后代边框盒为 `(50, 20, 100, 40)` 且无其他裁剪祖先
- **THEN** 后代仍保持完整 `border_box` 与布局关系，`visible` 为 `true`，`clip_rect` 为 `(0, 0, 100, 100)`，其绘制命令使用同一裁剪区域；命中点落在 `(110, 30)` 时不得命中该后代，落在 `(60, 30)` 时可命中

#### Scenario: 完全超出隐藏容器的后代不可见且不可命中

- **WHEN** 隐藏容器边框盒为 `(0, 0, 100, 100)`，非固定后代边框盒完全位于其右侧，例如 `(120, 10, 50, 20)`
- **THEN** 后代保留完整布局几何、父子关系、来源路径与层叠顺序，但 `visible` 为 `false`，不生成绘制命令，任何命中查询都不返回该后代

#### Scenario: 固定节点逃逸祖先隐藏裁剪

- **WHEN** 多层隐藏容器的边框盒均位于 `(0, 0, 100, 100)`，其中包含设置 `position: fixed` 与视口 inset 的节点及其正常流、粘性与相对后代，固定节点最终视觉矩形位于这些隐藏容器边框盒之外但仍在目标视口内
- **THEN** 固定节点及其内部正常流、相对、绝对与粘性后代的有效裁剪基准在固定节点处重置为目标视口，因此保持 `visible`、生成绘制命令并可命中，不被固定节点之上的隐藏容器（包括粘性隐藏容器）裁剪

#### Scenario: 隐藏固定容器裁剪正常与绝对后代但不裁剪后续固定后代

- **WHEN** 设置 `overflow: hidden` 的固定容器边框盒为 `(20, 20, 100, 80)`，其正常流、相对、绝对与粘性后代部分越过该边框盒，另一个嵌套固定后代设置视口 inset 并位于该边框盒外
- **THEN** 固定容器自身保持可见并可使用重置后的继承裁剪绘制与命中；正常流、相对、绝对与粘性后代的有效裁剪区与固定容器最终视觉 `(20, 20, 100, 80)` 求交，交集外不可见且不可命中；嵌套固定后代重新以目标视口为裁剪基准，保持可见、可绘制并可命中

### Requirement: 嵌套隐藏祖先的有效裁剪区逐层求交

系统 SHALL 以目标视口与从根到节点路径上全部适用 `Overflow::Hidden` 祖先的最终视觉 `border_box` 逐层求交得到节点有效裁剪区；祖先包含粘性位移时，使用其粘性位移后的最终视觉边框盒。遍历路径遇到 `Position::Sticky` 节点时 SHALL NOT 重置继承裁剪基准，也不得跳过路径上更早的隐藏祖先。遍历路径遇到 `Position::Fixed` 节点时，系统 SHALL 先将继承裁剪基准重置为目标视口，再对固定节点内部后续隐藏祖先（包括隐藏粘性祖先）继续逐层求交；若后续节点同样为 `Position::Fixed`，则 SHALL 再次重置裁剪基准，使其不受中间隐藏祖先（包括隐藏固定祖先与隐藏粘性祖先）裁剪。若任一步没有正面积交集，`clip_rect` SHALL 归一化为有限、零宽高的确定空矩形，不得产生负尺寸、非有限坐标或 panic。

#### Scenario: 多层隐藏容器与视口共同裁剪

- **WHEN** 目标视口为 `(0, 0, 320, 200)`，祖孙两个隐藏容器的边框盒分别为 `(10, 10, 200, 150)` 与 `(50, 40, 100, 80)`，查询其内部非固定子节点的 `clip_rect`
- **THEN** 子节点 `clip_rect` 为三层矩形的交集 `(50, 40, 100, 80)`，其可见性与绘制命令均使用该交集

#### Scenario: 无正面积交集产生确定空裁剪矩形

- **WHEN** 隐藏祖先的边框盒与继承裁剪区域完全分离、仅边界接触、宽高为零，或目标视口的宽或高为零
- **THEN** 后续节点的 `clip_rect` 为有限的确定空矩形，宽高均为零，`visible` 为 `false`，不产生负宽高、`NaN`、无穷或 panic

#### Scenario: 隐藏容器越出视口时仍与视口求交

- **WHEN** 隐藏容器边框盒为 `(-50, -20, 200, 120)` 且目标视口为 `(0, 0, 320, 200)`，其后代覆盖容器内的大范围区域
- **THEN** 后代的有效裁剪区域被限制在 `(0, 0, 150, 100)` 与容器边框盒的正面积交集中，不会绘制到视口外

#### Scenario: 固定节点重置多层祖先裁剪基准

- **WHEN** 目标视口为 `(0, 0, 320, 200)`，祖孙隐藏容器分别裁剪到 `(10, 10, 100, 100)` 与 `(20, 20, 60, 60)`，其中的固定节点解析到视口位置 `(150, 40, 80, 40)`
- **THEN** 固定节点及其内部正常流、相对、绝对与粘性后代的有效裁剪区从目标视口开始，不被上述祖先交集裁剪；若固定节点自身为 `overflow: hidden`，其内部正常流、相对、绝对与粘性后代仍与该固定节点最终视觉边框盒求交，而内部嵌套固定后代再次重置为目标视口基准

#### Scenario: 固定子树内部隐藏祖先继续逐层求交

- **WHEN** 一个固定容器内部包含隐藏中间容器（可为粘性节点）及其非固定后代，固定容器与隐藏中间容器的最终边框盒分别为 `(20, 20, 200, 120)` 与 `(50, 40, 80, 50)`
- **THEN** 非固定后代的有效裁剪区以目标视口为初始基准，并在固定子树内部依次与固定容器（若其 `overflow: hidden`）及隐藏中间容器边框盒求交，得到 `(50, 40, 80, 50)`；若交集无正面积则归一化为确定空矩形

#### Scenario: 粘性节点持续受祖先隐藏裁剪且不重置基准

- **WHEN** 隐藏祖先边框盒为 `(0, 0, 100, 100)`，其非固定粘性后代因视口 inset 产生视觉位移后边框盒为 `(80, 20, 60, 30)`，且祖先自身具有非零相对或粘性位移
- **THEN** 粘性后代的有效裁剪仍继承祖先经过视觉位移后的最终边框盒，不因粘性定位重置裁剪基准，也不因自身视觉位移调整裁剪基准；相交区域外不可见且不可命中，完整最终几何仍保留在布局树中

### Requirement: 隐藏裁剪盒采用边框盒近似且不改变布局

本轮 `Overflow::Hidden` 的裁剪边界 SHALL 使用最终视觉 `border_box`，不得改用 `content_box` 或按 `border_width` 缩减排布；该边框盒 SHALL 已包含节点允许的相对与粘性视觉位移，但裁剪求解不得反向改写粘性局部求解或正常流几何。`overflow` SHALL NOT 改变任何节点的正常流 `border_box`、粘性求解输入、父子关系、来源路径、层叠顺序或布局求解结果，也不提供滚动。

#### Scenario: padding 与 border_width 不缩小隐藏裁剪盒

- **WHEN** 隐藏容器设置非零 `padding` 与 `border_width`，其后代覆盖容器边框盒的内侧边缘区域
- **THEN** 后代的裁剪边界仍为最终 `border_box`，不按 `padding` 或 `border_width` 收紧，且所有布局矩形与未设置 `overflow` 时一致

#### Scenario: 仅改变 overflow 不改变布局几何与层叠

- **WHEN** 对同一含固定与粘性节点的非空视图与样式分别将某容器的 `overflow` 从 `Visible` 改为 `Hidden` 后重复执行 `compute_layout`
- **THEN** 两次布局的节点数量、标识、父子和来源路径、全部正常流与最终 `border_box`/`content_box`、粘性位移、固定隔离结果与 `stacking_order` 逐项相同，仅有效裁剪区域与可见性按隐藏祖先规则变化

### Requirement: 显示列表与命中测试共享有效裁剪几何

`LayoutTree::display_list` SHALL 仅为 `visible = true` 的节点生成命令，命令的 `Clip` SHALL 等于节点最终 `clip_rect`；`LayoutTree::hit_test` SHALL 忽略 `visible = false` 的节点，仅当查询点同时位于节点最终视觉 `border_box` 与 `clip_rect` 内时返回节点。两者 SHALL 只读取布局树写入的最终有效裁剪，包括粘性视觉位移后的最终边框盒、固定节点重置后的视口基准、固定节点自身隐藏裁剪以及嵌套固定后代再次重置后的结果，不得重新推算祖先交集或重新解析定位样式。

#### Scenario: 命令裁剪与节点有效裁剪逐项一致

- **WHEN** 对含隐藏祖先、粘性节点、固定节点、隐藏固定容器、嵌套固定后代与部分越界后代的布局树调用 `display_list`，并比对每个可见后代生成命令的裁剪字段
- **THEN** 每条对应命令的 `Clip` 与节点 `clip_rect` 完全一致，背景与边框命令都不超出该裁剪区域

#### Scenario: 裁剪区外的祖先或后代不可命中

- **WHEN** 目标点位于某粘性或其他节点完整 `border_box` 内但位于其有效 `clip_rect` 外，且不存在更高层可见节点覆盖该点
- **THEN** `hit_test` 不返回该节点，返回 `None` 或其他合法可见节点；被裁到 `visible = false` 的节点永远不参与命中排序

#### Scenario: 固定节点逃逸祖先裁剪后的显示与命中一致

- **WHEN** 固定节点及其正常流、相对、绝对与粘性后代最终位于祖先隐藏边框盒外但仍在目标视口内，另一嵌套固定后代位于隐藏固定容器的边框盒外
- **THEN** 两者的显示命令使用各自重置后的目标视口有效裁剪，命中测试在其最终边框盒与该裁剪的交集内可返回节点；隐藏固定容器内部越界的正常流、相对、绝对与粘性后代仍不可见且不可命中

### Requirement: 缺省可见保持兼容且新裁剪场景跨后端一致

`overflow: None` 与 `Some(Overflow::Visible)` SHALL 保持既有视口裁剪、可见性、布局坐标、显示列表、命中与 CPU/GPU 像素结果不变。含 `Position::Sticky` 与 `Hidden` 的场景产生的显示列表 SHALL 继续由 CPU 与 GPU 后端共同消费并保持一致性，不引入新第三方依赖、反向边、循环依赖、`unsafe` 或运行期动态引擎。

#### Scenario: 缺省与显式 Visible 结果一致

- **WHEN** 分别使用缺省 `overflow` 与显式 `overflow: visible` 对既有 `320 x 200` 垂直切片场景以及含粘性视觉位移的扩展场景执行布局、显示列表生成、命中与 CPU/GPU 渲染
- **THEN** 两次结果的节点几何、裁剪区域、可见性、命令、命中与像素输出完全一致，且与改动前基线一致；粘性场景由两个后端消费同一显示列表并保持一致

### Requirement: 文档与验证证据记录溢出裁剪迭代边界

系统 SHALL 更新 `docs/layout-geometry.md`、`docs/language-subset.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表与 `docs/verification.md`，准确记录 `Overflow` 子集、最终视觉 `border_box` 近似、空裁剪、粘性节点受祖先隐藏裁剪且不重置裁剪基准、粘性容器自身隐藏裁剪使用最终视觉边框盒且不裁剪后续固定后代、固定节点逃逸祖先（含粘性）隐藏裁剪、版本 `1.9`、实际通过的验证命令与仍未实现的滚动/分轴/高级定位能力。文档 SHALL NOT 再把固定定位、基础 `z-index` 或静态粘性定位基础写成未实现的能力，也不得把粘性基础描述为完整 CSS sticky 或滚动实现。

#### Scenario: 文档能力与真实证据一致

- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档一致说明已实现 `overflow: visible|hidden` 的后代裁剪、相对/绝对/固定/粘性定位与基础 `z-index` 层叠，明确粘性节点不逃逸祖先隐藏裁剪且自身隐藏裁剪使用最终视觉边框盒、固定裁剪重置边界；同时标明滚动偏移、滚动容器与滚动条、完整滚动驱动 sticky、分轴溢出、`clip-path`、完整 CSS 固定与粘性包含块条件（如 `transform`/`filter`/`contain`/滚动容器）、完整 CSS 绘制阶段、grid 与增量布局仍未实现，且所有测试数字与命令来自实际运行结果
