## REMOVED Requirements

### Requirement: Position::Sticky 公开并保持样式级联
**Reason**: 定位与溢出级联保持不变，但版本 `1.14` 还需明确 `Style.transform` 保留原始存在性，显式零平移不得在粘性样式级联中被折叠为缺省。
**Migration**: 改用下方“Position::Sticky 公开并保持级联与有效 transform 存在性（版本 1.14）”。

### Requirement: style! 编译期接受 position: sticky
**Reason**: 宏语法保持兼容，但需明确显式零平移 `transform` 的编译期展开仍为可区分的 `Some(Transform::Translate { .. })`，供 1.14 包含块与层叠判定使用。
**Migration**: 改用下方“style! 编译期支持 sticky 与 1.14 有效 transform 映射（版本 1.14）”。

### Requirement: 粘性节点保持完整正常流参与与源树关系
**Reason**: 有效 `transform` 现在参与包含块和层叠，但必须明确粘性节点及有效 `transform` 均不得改写正常流、源树、滚动范围/偏移或粘性求解输入。
**Migration**: 改用下方“粘性节点保持正常流、源树关系与 transform 不变量（版本 1.14）”。

### Requirement: 粘性位移按轴、视口、父内容盒与同轴优先级确定求解
**Reason**: 求解阈值、参考祖先与父内容盒规则保持不变，但需明确有效 `transform`（含显式零平移）不改变任何粘性求解输入，且固定条件隔离不反向污染求解。
**Migration**: 改用下方“粘性位移按轴、视口、父内容盒与同轴优先级求解（版本 1.14）”。

### Requirement: 粘性视觉位移仅进入最终视觉几何并向允许的后代传播
**Reason**: 粘性位移仍只进入最终视觉，但需与有效 `transform` 的包含块/层叠存在性、条件固定隔离及单一最终几何消费契约统一。
**Migration**: 改用下方“粘性视觉位移进入最终几何且与有效 transform 上下文分层（版本 1.14）”。

### Requirement: 粘性位移遵循隐藏裁剪且粘性容器自身使用最终边框盒裁剪后代
**Reason**: 固定后代仅在无有效 `transform` 祖先时逃逸裁剪；有有效 `transform` 祖先时须使用其 `content_box` 并按普通路径受滚动、视觉累计和裁剪约束。
**Migration**: 改用下方“粘性裁剪、有效 transform 祖先与条件固定隔离组合（版本 1.14）”。

### Requirement: 粘性节点作为最近定位祖先但包含块保持未移位正常流几何
**Reason**: 绝对包含块候选扩展为最近 `Position != Static` 或有效 `Style.transform` 祖先的 `content_box`，但粘性祖先作为定位候选时其参照仍保持未移位正常流几何。
**Migration**: 改用下方“粘性定位祖先与有效 transform 绝对包含块候选保持正常流几何（版本 1.14）”。

### Requirement: 粘性定位不自动创建层叠上下文并与 z-index 独立组合
**Reason**: 粘性定位本身仍不建上下文，但有效 `Style.transform` 会使 `z-index: auto` 的粘性节点建立原子上下文，旧条款错误地把 `translate` 与层叠元数据完全独立。
**Migration**: 改用下方“粘性定位不自动建上下文且按 z-index 与有效 transform 条件组合（版本 1.14）”。

### Requirement: 粘性边界保持有限确定、双后端一致与架构红线
**Reason**: 极端数值与兼容性边界现在还须覆盖显式零平移、有效 `transform` 祖先、根/自身候选、条件固定隔离及原子层叠顺序。
**Migration**: 改用下方“粘性边界数值安全、条件固定与双后端一致（版本 1.14）”。

### Requirement: 文档与蓝图记录粘性定位迭代边界
**Reason**: 文档必须升级至版本 `1.14`，移除固定始终逃逸祖先裁剪/滚动与 `transform` 不参与包含块或层叠上下文的过期声明。
**Migration**: 改用下方“文档与蓝图记录版本 1.14 粘性定位迭代边界”。

## ADDED Requirements

### Requirement: Position::Sticky 公开并保持级联与有效 transform 存在性（版本 1.14）
系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出，`Position` 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>`、四边 `top`/`right`/`bottom`/`left: Option<Inset>`、缺省 `None`、`Default + Clone + PartialEq`；`Style::apply_over` SHALL 继续逐字段使用 `other.field.or(self.field)`，不改变 `Inset`、五变体 `Overflow`、`overflow_x`/`overflow_y`、`overflow_clip_margin`、其他样式字段或 `Length` 的非负契约。`Style.transform` SHALL 独立保留其原始 `Option`；显式 `Transform::Translate { x: 0.0, y: 0.0 }` 与 `None` 在粘性定位、溢出和 inset 级联后仍须可区分，任何定位声明不得改写或折叠 `transform`。

#### Scenario: 五类定位与逐字段覆盖不串扰

- **WHEN** 调用方从根模块构造并匹配五种 `Position` 与三种 `Inset`，基础样式设置 `Relative`、四边 inset、五变体溢出、裁剪边距、显式零平移 `transform`，覆盖规则分别设置 `Sticky`、`Inset::Auto` 与 `None`
- **THEN** 显式字段按字段覆盖，`None` 保留旧值，五类定位互不串扰，溢出与裁剪边距不变，显式零平移仍为 `Some(Transform::Translate { x: 0.0, y: 0.0 })` 而非被折叠为 `None`

#### Scenario: 非零 transform 与粘性样式独立组合

- **WHEN** 基础样式设置非零有限 `transform`，覆盖规则只设置 `position: Some(Position::Sticky)` 与粘性 inset
- **THEN** `transform` 保留原值，粘性定位不覆盖、归零、重复累计或改变其存在性

### Requirement: style! 编译期支持 sticky 与 1.14 有效 transform 映射（版本 1.14）
`style!` SHALL 在编译期大小写敏感地接受 `position: static|relative|absolute|fixed|sticky`，把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`。四边有符号 `auto`、`Px` 与 `Percent` 语法保持不变，重复声明以最后一次为准，不引入运行期解析。合法的 `transform: translate(...)` SHALL 继续按既有编译期语法展开为 `Some(Transform::Translate { .. })`；显式 `translate(0, 0)`、单参数零平移与 `-0.0` 归一化均须保留 `Some` 存在性，不得折叠为 `None`。空定位值、错误大小写、额外 token、未知关键字及非法 `transform` SHALL 编译失败并给出对应属性语境诊断；五变体 `overflow` 与 `overflow-clip-margin` 语法由溢出规格定义。

#### Scenario: 展开合法 sticky、inset 与零平移

- **WHEN** 在 `style!` 中声明 `position: sticky`、合法有符号 inset、`overflow: clip`、`overflow-clip-margin: 6px` 与 `transform: translate(0, 0)`，并在同一规则中重复声明 `position`
- **THEN** 宏展开为最后一次的 `Some(Position::Sticky)` 字面量、对应 `Some(Inset::...)`、`Some(Overflow::Clip)`、`Some(6.0)` 与 `Some(Transform::Translate { x: 0.0, y: 0.0 })`，不生成运行期解析

#### Scenario: 畸形定位或不支持 transform 编译失败

- **WHEN** `style!` 收到空 `position` 值、`position: STICKY`、`position: Sticky`、额外 token、未知关键字，或收到 `rotate`、`scale`、百分比、`calc`、多函数 `transform`
- **THEN** 编译失败并给出包含 `position` 或 `transform` 语境的诊断，不生成可执行规则

### Requirement: 粘性节点保持正常流、源树关系与 transform 不变量（版本 1.14）
系统 SHALL 让 `Position::Sticky` 在正常流构建、flex 分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父容器尺寸与固有尺寸计算中与 `Static` 等价。粘性节点 SHALL NOT 脱离正常流，也不得因自身定位、祖先逐轴 `Overflow` 模式、任一轴滚动偏移、有效 `Style.transform` 存在性或祖先与自身受限 `translate` 改变兄弟位置、父尺寸、节点 ID、直接父子关系、`children` 顺序、`source_path`、根先序或重复布局确定性。其正常流 `border_box`/`content_box` 先按既有盒模型确定，子节点按未移位正常流 `content_box` 排布；各轴滚动范围、滚动偏移与粘性求解输入只统计这些未移位基础几何，不累计 `translate`。有效 `transform` 仅作为包含块候选与层叠上下文判定输入，SHALL NOT 写回正常流、尺寸、滚动或粘性求解。

#### Scenario: 粘性与有效 transform 不改变正常流空间

- **WHEN** 对同一行/列 flex 视图仅把某子节点从 `Static` 改为 `Sticky`，并分别添加缺省、显式 `translate(0, 0)` 与非零有限 `transform` 以及祖先滚动
- **THEN** 节点数量、ID、父子关系、来源路径、父尺寸、全部兄弟正常流位置、flex 分组、主轴推进、gap 计数、滚动范围与粘性求解输入逐项保持不变，显式零平移仍被识别为有效 `transform`

#### Scenario: 嵌套粘性与树身份稳定

- **WHEN** 对含嵌套粘性、逐轴滚动、`Clip` 与有效 `transform` 祖先的视图连续执行两次布局
- **THEN** 两次的节点身份、父子关系、`children` 顺序、`source_path`、正常流几何与滚动物理范围相同，差异只允许出现在包含块、层叠与最终视觉结果中

### Requirement: 粘性位移按轴、视口、父内容盒与同轴优先级求解（版本 1.14）
系统 SHALL 只在最终视觉阶段逐轴求解粘性局部位移，使用 `f64` 中间精度与安全钳制。每个轴 SHALL 独立沿祖先链寻找最近且该轴为 `Scroll`/`Auto` 的容器：找到时，该轴约束视口为最近同轴可滚动容器该轴滚动后的边界，节点与父内容盒使用该轴滚动后的正常流几何；未找到时，该轴约束视口为目标视口、滚动为零并保持既有静态规则。`Clip`、`Hidden` 与 `Visible` SHALL NOT 成为任何轴的同轴滚动参考，祖先 `Clip` 与 `overflow-clip-margin` SHALL NOT 改变参考选择、合法区间或粘性求解输入。x 与 y 可参考不同滚动祖先。系统 SHALL 对粘性节点未移位正常流 `border_box` 与父节点正常流 `content_box` 只应用祖先各轴滚动累计（不含相对偏移、粘性位移、祖先粘性位移或任何祖先及自身 `translate`），并把父节点内容盒作为该轴范围约束；无父节点时回退该轴约束视口。横轴活动 inset 优先 `left` 后 `right`，纵轴优先 `top` 后 `bottom`；百分比参照该轴约束视口尺寸，非有限值按零保留已指定语义，空合法区间得到零位移。有效 `Style.transform` 存在性与任何 `translate` SHALL NOT 改变约束视口、阈值、父内容盒、合法区间或粘性求解结果；嵌套粘性各自使用滚动后正常流几何求解。

#### Scenario: 逐轴参考选择不受有效 transform 或 translate 影响

- **WHEN** 粘性节点 x 与 y 轴分别位于不同 `Scroll`/`Auto` 祖先下，路径同时包含 `Clip`、`Hidden`、有效 `transform` 与祖先/自身 `translate`，并传入确定滚动偏移
- **THEN** 每轴独立选择最近同轴可滚动祖先，`Clip` 不参与参考，约束视口与父内容盒只按滚动后的正常流几何求解；`translate` 与有效 `transform` 不改变阈值、合法区间或位移结果

#### Scenario: 无滚动祖先与空区间回退

- **WHEN** 粘性节点没有同轴 `Scroll`/`Auto` 祖先，或父内容盒小于粘性节点导致合法区间为空，且祖先带有显式 `translate(0, 0)` 与 `Clip` 边距
- **THEN** 无滚动轴使用目标视口、零滚动和既有静态规则，空区间得到确定零位移；有效 `transform` 与 `Clip` 边距不改变回退或空区间判定

### Requirement: 粘性视觉位移进入最终几何且与有效 transform 上下文分层（版本 1.14）
系统 SHALL 保持正常流、绝对与固定基础求解不变，只在最终视觉阶段按祖先滚动、本地相对偏移、本地逐轴粘性位移、祖先与自身 `translate` 的固定次序叠加位移。某轴滚动偏移增加时内容向该负轴方向平移；嵌套 `Scroll`/`Auto` 偏移逐轴逐层累计，另一个轴不受影响。`Clip`、`Hidden`、`Visible` 轴的滚动贡献与 `overflow-clip-margin` 恒为零。粘性视觉位移 SHALL 按允许范围向正常流、相对、绝对与粘性后代传播，不改变源树、`z_index`、滚动范围/偏移或粘性求解结果。有效 `Style.transform` 的存在性 SHALL NOT 改变粘性位移求解或正常流，只按 1.14 规则改变包含块候选与层叠上下文；其归一化平移仍按上述顺序进入最终视觉。固定节点仅在路径上不存在有效 `transform` 祖先时隔离祖先滚动、相对/粘性位移与继承 `translate`，存在候选时按普通过程累计并保留自身 `translate`。

#### Scenario: 粘性位移与嵌套滚动和 translate 的固定顺序

- **WHEN** 嵌套滚动容器中存在粘性节点、相对偏移祖先、有效 `transform` 祖先与自身 `translate`，仅改变一个轴的滚动偏移
- **THEN** 该轴内容向负方向移动，另一轴不变；粘性位移按滚动后正常流求值，最终视觉按祖先滚动、相对、粘性、祖先及自身 `translate` 的顺序累计，树关系与滚动范围不改变

#### Scenario: 条件固定隔离取决于有效 transform 祖先

- **WHEN** 两个相同粘性/滚动视图分别移除与保留祖先的显式 `translate(0, 0)`，内部包含固定节点
- **THEN** 无有效 `transform` 祖先时固定节点重置祖先滚动、相对/粘性视觉位移、继承 `translate` 并回到视口基准；存在有效 `transform` 祖先时固定节点以最近候选 `content_box` 为包含块并沿普通路径累计这些视觉位移

### Requirement: 粘性裁剪、有效 transform 祖先与条件固定隔离组合（版本 1.14）
每个祖先轴 SHALL 按最终视觉边框盒应用 `Clip`、`Hidden`、`Scroll`、`Auto` 裁剪，仅 `Clip` 轴按归一化 `overflow_clip_margin` 扩展，其他非 `Visible` 轴不扩展，`Visible` 轴保留继承区间。粘性位移 SHALL 遵循有效隐藏裁剪；粘性节点自身任一轴设置 `Clip`、`Hidden`、`Scroll` 或 `Auto` 时 SHALL 不裁剪自身，而在对应轴用自身包含 `translate` 的最终边框盒裁剪符合条件的后代，自身 `Clip` 轴按边距扩展。祖先 `Clip` 与边距只约束最终裁剪，不进入滚动范围或粘性求解。固定后代 SHALL 仅在路径上不存在有效 `Style.transform` 祖先时同时重置两轴裁剪基准至目标视口并隔离祖先滚动、继承 `translate`、相对/粘性位移与裁剪；存在有效 `transform` 祖先时 SHALL 以最近有效 `transform` 祖先 `content_box` 为包含块并沿普通路径受祖先裁剪。其内部自有 `Clip` 与边距仍对符合条件的后代生效，嵌套固定按最近候选重复判定。节点在视口或有效裁剪任一轴无正面积交集时保留几何但 `visible = false`；显示与命中只消费最终几何、合成裁剪与 `stacking_order`。

#### Scenario: 粘性节点被祖先 Clip 裁剪且自身裁剪后继

- **WHEN** 粘性节点带有效 `translate(0, 0)` 与自身 `overflow_x: clip`、`overflow_y: hidden`、裁剪边距，位于祖先 `Clip` 区域内并滚动到部分越界位置
- **THEN** 粘性节点最终位置受祖先裁剪，且不裁剪自身；其最终视觉边框盒按 x 轴 `Clip` 扩展区间裁剪符合条件的后代，y 轴使用未扩展区间，空交集后代不可见

#### Scenario: 有有效 transform 祖先时固定后代不再逃逸粘性裁剪

- **WHEN** 粘性/滚动/`Clip` 路径中插入一个显式 `translate(0, 0)` 的静态祖先，固定节点部分位于祖先裁剪区外但在视口内
- **THEN** 固定节点以最近有效 `transform` 祖先 `content_box` 为包含块并沿普通路径受祖先裁剪，越界部分无命令且不可命中；移除全部有效 `transform` 后才按视口隔离规则逃逸

### Requirement: 粘性定位祖先与有效 transform 绝对包含块候选保持正常流几何（版本 1.14）
粘性节点作为最近定位祖先时 SHALL 为其绝对定位后代提供未移位正常流 `content_box` 作为包含块，不因粘性最终视觉位移改写绝对定位基础求解。系统 SHALL 同时把具有有效 `Style.transform` 的祖先纳入绝对包含块候选：绝对包含块统一取最近满足 `Position != Position::Static` 或 `Style.transform.is_some()` 的祖先的 `content_box`，无候选时回退目标视口；节点自身有效 `transform` 不使其成为自己的包含块，根或粘性节点自身的有效 `transform` 可作为后代候选。有效 `transform` 不把包含块从 `content_box` 迁移到 padding box，也不改写粘性祖先的未移位正常流参照。固定定位包含块 SHALL 取最近有效 `transform` 祖先的 `content_box`，不存在时回退目标视口。

#### Scenario: 粘性祖先与静态 transform 祖先竞争最近候选

- **WHEN** 绝对节点位于粘性祖先内，路径更近或更远位置另有带显式 `translate(0, 0)` 的 `Static` 祖先，粘性祖先已产生视觉位移
- **THEN** 绝对包含块取最近满足 `Position != Static` 或有效 `transform` 的祖先 `content_box`；若最近候选为粘性祖先，其参照仍为未移位正常流 `content_box`，视觉位移仅按允许路径进入后代最终几何

#### Scenario: 根与自身 transform 候选

- **WHEN** 根节点、粘性节点或固定节点自身声明显式 `translate(0, 0)`，内部包含绝对或固定后代
- **THEN** 声明节点自身不作为自己的包含块，但成为内部后代的最近有效 `transform` 候选；嵌套定位节点继续按最近候选 `content_box` 判定

### Requirement: 粘性定位不自动建上下文且按 z-index 与有效 transform 条件组合（版本 1.14）
系统 SHALL NOT 因 `Position::Sticky` 自动创建层叠上下文，也不得因逐轴 `Overflow` 模式、滚动偏移或可见性模板改变 `z_index`。根节点始终建立根上下文；非根节点仅在归一化 `z_index == ZIndex::Integer(_)` 或有效 `Style.transform` 时建立独立上下文。由有效 `transform` 触发且 `z-index: auto` 的粘性节点 SHALL 作为正常流组中的原子上下文，内部负/正常/正后代不得逃逸到父级；同时存在显式整数 `z-index` 与有效 `transform` 时，仍按该整数所在负、正常、正组与同值源树先序排序，不额外变成普通 `Auto` 组。`Position::Fixed`、`Position::Relative`、`Position::Sticky` 与 `overflow` 本身均不创建上下文，`z-index` 不改变滚动范围、粘性求解、裁剪、可见性或树关系。组合时显示顺序与命中优先级只由最终 `stacking_order` 决定，绘制与命中使用最终视觉几何。

#### Scenario: 粘性节点的层叠上下文组合

- **WHEN** 分别测试仅 `Position::Sticky`、仅 `overflow: clip|hidden|scroll|auto`、仅显式整数 `z-index`、仅有效 `translate(0, 0)`、以及有效 `transform` 与显式整数并存的非根粘性节点
- **THEN** 仅粘性、仅溢出与悬空缺省均 `stacking_context = false`；仅有效 `transform` 建立原子 `Auto` 上下文；显式整数建立整数上下文；整数与 `transform` 并存时仍按整数组与同值源先序，内部后代不逃逸

#### Scenario: 滚动与粘性不改写层叠和命中优先级

- **WHEN** 粘性节点在滚动与视觉位移后与外部兄弟重叠，且同时存在原子 `Auto` 上下文与整数上下文
- **THEN** 滚动、粘性位移和 `translate` 不改变 `z_index` 或源先序，显示列表与命中测试共同按最终 `stacking_order` 和最终裁剪/边框选择唯一最上层可见节点

### Requirement: 粘性边界数值安全、条件固定与双后端一致（版本 1.14）
系统 SHALL 对逐轴滚动范围、偏移钳制、滚动累计、粘性 inset 换算、合法区间、视觉与 `translate` 累计、padding 内缩、`overflow_clip_margin` 归一化、逐轴裁剪、有效 `transform` 存在性传递、包含块候选、条件固定路径与原子层叠顺序使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限边距 SHALL 钳制到安全上限；仅 `Clip` 轴扩展。所有最终坐标、位移、矩形与裁剪 SHALL 有限且负零归零，宽高非负，`content_box` 不越出 `border_box`；任一轴裁剪区间无正面积时合成空 `clip_rect` 并令 `visible = false`。零视口、零滚动范围、极端/非有限偏移、极端 inset、非有限/极值 `translate`、显式零平移、有效 `transform` 祖先、嵌套滚动与粘性、条件固定及重复布局 SHALL NOT 导致 panic、非有限几何或不确定结果。含五变体溢出、`Clip`、边距、逐轴滚动、粘性、有效 `transform` 与条件固定场景 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 共同消费，在既有容差内一致。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

#### Scenario: 极端粘性与条件固定重复布局一致

- **WHEN** 对包含零视口、非有限/极值滚动偏移、非有限/极值 inset 与 `translate`、显式零平移、有效 `transform` 祖先、根/自身候选、嵌套滚动粘性与条件固定的视图连续执行两次布局
- **THEN** 两次节点、ID、关系、几何、裁剪、可见性、`stacking_context`、`stacking_order` 与显示命令逐项相同，全部数值有限且无 panic

#### Scenario: 粘性场景双后端一致且无 transform 基线不回归

- **WHEN** 使用 CPU 与 GPU 后端渲染含正常流滚动、逐轴粘性、`Clip` 边距、有效 `transform`、显式零平移、原子上下文、条件固定与外层无 `transform` 固定逃逸的同一 `DisplayList`
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，无 `transform` 的旧基线不回归，依赖和安全红线检查通过

### Requirement: 文档与蓝图记录版本 1.14 粘性定位迭代边界
系统 SHALL 在实现完成后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录五种 `Position`、五变体 `Overflow`、粘性正常流参与、按轴选择最近同轴 `Scroll`/`Auto` 祖先、`Clip` 不作为滚动参考、无滚动祖先时的静态规则、逐轴约束视口与滚动后基础几何、祖先滚动/相对/粘性/祖先与自身 `translate` 的最终视觉累计、`translate` 不改变求解输入与滚动范围、有效 `Style.transform.is_some()`（含显式零平移）、`Auto` 原子上下文、绝对/固定 `content_box` 候选、祖先裁剪、粘性自身最终边框盒与 `Clip` 扩展裁剪、固定条件隔离、显示命中与层叠规则、版本 `1.14` 与实际验证命令。文档 SHALL 移除“固定无条件逃逸祖先裁剪/滚动”和“`transform` 不参与包含块或层叠上下文”等过期声明，明确完整 CSS sticky 条件、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin`/scroll coupling、`clip-path`、圆角精确裁剪、完整 CSS `transform`（旋转、缩放、倾斜、`transform-origin`、多函数列表、百分比/`calc`、三维）、grid 与增量布局仍未实现，不得把本轮描述为完整 CSS 定位、`transform` 或滚动系统。

#### Scenario: 粘性定位文档与 1.14 证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图成熟度/版本与验证文档
- **THEN** 文档一致说明五变体溢出、粘性同轴参考、有效 `transform` 包含块与原子上下文、条件固定隔离、自身最终边框盒裁剪、版本 `1.14` 与真实双后端结果，无过期未实现声明
