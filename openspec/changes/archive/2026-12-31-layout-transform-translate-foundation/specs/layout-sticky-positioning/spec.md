# layout-sticky-positioning Specification

## Purpose
定义粘性定位基础：公开 `Position::Sticky` 与编译期 `style!` 语法，让粘性节点保持完整正常流参与和源树关系，只在最终视觉几何阶段按目标视口与父节点正常流内容盒逐轴求解确定位移，并按既定顺序叠加相对、粘性与受限 `translate`，让嵌套传播、绝对定位包含块、固定子树隔离、裁剪、可见性、层叠、显示、命中与 CPU/GPU 双后端保持一致。

## MODIFIED Requirements

### Requirement: Position::Sticky 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出，`Position` 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>`、四边 `top`/`right`/`bottom`/`left: Option<Inset>`、缺省 `None`、`Default + Clone + PartialEq`；`Style::apply_over` SHALL 继续逐字段使用 `other.field.or(self.field)`，不改变 `Inset`、`Style.transform`、五变体 `Overflow`、`Style.overflow_x`/`overflow_y`、`Style.overflow_clip_margin`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配全部五种 Position

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 与 `Inset`，构造并匹配五种 `Position` 与三种 `Inset`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default()` 五个定位字段均为 `None`，五变体 `Overflow` 与裁剪边距缺省值保持不变

#### Scenario: 显式 Sticky 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `Some(Position::Sticky)`、其他定位变体、`Some(Inset::Auto)` 与 `None`，同时基础样式设置五变体溢出与裁剪边距
- **THEN** 显式定位字段按字段覆盖，`None` 保留旧值，五个定位字段互不串扰，五变体溢出与裁剪边距保持不变

#### Scenario: 粘性定位样式不重置 transform

- **WHEN** 基础样式设置非零 `transform: Some(Transform::Translate { x: -8.0, y: 14.0 })`，覆盖规则只设置 `position: Some(Position::Sticky)` 与粘性 inset
- **THEN** `transform` 保留原值，粘性定位级联不覆盖、归零或重复累计平移

### Requirement: style! 编译期接受 position: sticky

`style!` SHALL 在编译期大小写敏感地接受 `position: static|relative|absolute|fixed|sticky`，把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`。四边有符号 `auto`、`Px` 与 `Percent` 语法保持不变，重复声明以最后一次为准，不引入运行期解析。空值、错误大小写、额外 token 与未知关键字 SHALL 编译失败并给出对应 `position` 诊断；五变体 `overflow`、`overflow-x`、`overflow-y` 与 `overflow-clip-margin` 的编译期语法、源码顺序折叠与非法输入由 `layout-overflow-clipping`、`layout-per-axis-overflow` 与 `layout-scroll-container` 规格定义。

#### Scenario: 展开合法 sticky 声明与重复覆盖

- **WHEN** 在 `style!` 中声明 `position: sticky`，并在同一规则中依次声明其他合法 `position`、`overflow: clip` 与 `overflow-clip-margin: 6px`
- **THEN** 宏把 `sticky` 展开为 `Some(Position::Sticky)`，其他定位声明展开为对应公开枚举字面量，重复定位保留最后一次，`overflow` 展开为 `Some(Overflow::Clip)`，边距展开为 `Some(6.0)`，四边 inset 仍按既有规则展开

#### Scenario: 畸形或未支持的 sticky 声明编译失败

- **WHEN** `style!` 收到空 `position` 值、`position: STICKY`、`position: Sticky`、`position: sticky extra`、`position: stickyx` 或未知关键字
- **THEN** 编译失败并给出包含 `position` 语境的诊断，不生成可执行规则

### Requirement: 粘性节点保持完整正常流参与与源树关系

系统 SHALL 让 `Position::Sticky` 在正常流构建、flex 分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父容器尺寸与固有尺寸计算中与 `Static` 等价。粘性节点 SHALL NOT 脱离正常流，也不得因自身定位、祖先逐轴 `Overflow` 模式、任一轴滚动偏移或祖先与自身受限 `translate` 改变兄弟位置、父尺寸、节点 ID、直接父子关系、`children` 顺序、`source_path`、根先序或重复布局确定性。其正常流 `border_box`/`content_box` 先按既有盒模型确定，子节点按未移位正常流 `content_box` 排布；各轴滚动范围、滚动偏移与粘性求解输入只统计这些未移位基础几何，不累计 `translate`。

#### Scenario: 粘性子节点与静态基线占用完全相同正常流空间

- **WHEN** 对同一行/列 flex 视图仅把某子节点从 `Static` 改为 `Sticky`，或同时对可滚动祖先设置任意逐轴 `Overflow` 与有限滚动偏移
- **THEN** 节点数量、ID、父子关系、来源路径、父尺寸、全部兄弟正常流位置、flex 分组、主轴推进与 gap 计数保持不变

#### Scenario: 自动尺寸父容器与固有尺寸计入粘性节点

- **WHEN** 自动尺寸父容器包含粘性子节点并设置 padding 与 gap，或粘性节点位于 `Scroll`/`Auto` 祖先内
- **THEN** 父尺寸与固有尺寸汇总计入粘性节点，结果与替换为静态节点一致，滚动偏移不回写父级尺寸

#### Scenario: 粘性节点源顺序、路径与身份确定

- **WHEN** 对含多个粘性兄弟和嵌套粘性的视图在相同条件下重复执行零偏移或显式滚动布局
- **THEN** 源先序、`source_path`、ID 与父子关系逐项相同且确定

### Requirement: 粘性位移按轴、视口、父内容盒与同轴优先级确定求解

系统 SHALL 只在最终视觉阶段逐轴求解粘性局部位移，使用 `f64` 中间精度与安全钳制。每个轴 SHALL 独立沿祖先链寻找最近且该轴为 `Scroll`/`Auto` 的容器：找到时，该轴约束视口为最近同轴可滚动容器该轴滚动后的边界，节点与父内容盒使用该轴滚动后的正常流几何；未找到时，该轴约束视口为目标视口、滚动为零并保持既有静态规则。`Clip`、`Hidden` 与 `Visible` SHALL NOT 成为任何轴的同轴滚动参考，祖先 `Clip` 与 `overflow-clip-margin` SHALL NOT 改变同轴参考选择、合法区间或粘性求解输入。x 与 y 轴可参考不同滚动祖先。系统 SHALL 对粘性节点未移位正常流 `border_box` 与父节点正常流 `content_box` 只应用祖先各轴滚动累计（不含相对偏移、粘性位移、祖先粘性位移或任何祖先及自身 `translate`），并把父节点内容盒作为该轴范围约束；无父节点时回退到该轴约束视口。横轴活动 inset 优先 `left` 后 `right`，纵轴优先 `top` 后 `bottom`；百分比参照该轴约束视口尺寸，非有限值按零保留已指定语义，空合法区间得到零位移。祖先与自身 `translate` SHALL NOT 改变约束视口、阈值、父内容盒、合法区间或粘性求解结果；嵌套粘性各自使用滚动后的正常流几何求解，不依赖祖先粘性位移或 `translate`。

#### Scenario: 起始侧与终点侧及同轴优先级

- **WHEN** 粘性节点在滚动容器内分别设置 `top`、`bottom`、`left`、`right` 与同轴双侧 inset，并滚动容器内容，同时测试对应的负值
- **THEN** 活动起始侧与终点侧按滚动后约束视口、节点滚动后几何与父内容盒确定区间，横轴只使用 `left`、纵轴只使用 `top`，负值、百分比与空区间遵循同一确定规则

#### Scenario: Clip 不作为同轴滚动参考

- **WHEN** 粘性节点最近祖先沿某轴设置为 `Clip`、外层另有 `Scroll` 或 `Auto` 祖先，祖先同时设置非零裁剪边距并传入滚动偏移
- **THEN** 该轴跳过 `Clip` 与 `Hidden` 祖先并只选择最近 `Scroll`/`Auto` 作为同轴滚动参考；若不存在 `Scroll`/`Auto`，该轴使用目标视口与零滚动，`Clip` 与裁剪边距不改变合法区间或求解输入

#### Scenario: 父内容盒约束、根节点视口约束与空区间零位移

- **WHEN** 一个粘性节点位于内容盒为 `(40, 30, 200, 100)` 的父节点内并在滚动容器内尝试越过父内容盒边缘；另一个粘性节点作为根节点；第三个场景中父内容盒高度小于粘性节点高度或约束视口尺寸小于 inset 与节点尺寸之和
- **THEN** 非根节点位移被钳制在父节点滚动后正常流 `content_box` 与约束视口共同给出的区间内，根节点只以目标视口为约束，空区间或父内容盒不足时该轴局部位移确定为零且不产生负尺寸或 panic

#### Scenario: 百分比、零视口与非有限 inset 保留已指定语义

- **WHEN** 粘性节点位于无滚动祖先、滚动容器或带 `Clip` 与裁剪边距的祖先内，分别声明 `top: 50%; left: 25%`，运行于零宽或零高视口/约束视口，或通过程序化样式把活动侧设置为 `Inset::Px(f32::NAN)`、`Inset::Px(f32::INFINITY)`、`Inset::Percent(f32::NEG_INFINITY)`
- **THEN** 百分比按对应约束视口轴换算，零视口贡献为零；非有限值按数值零参与合法区间与同轴优先级判断，但仍被视为已指定而不会回退到同轴另一侧，`Clip` 与裁剪边距不改变该判断，布局不 panic 且最终矩形有限

#### Scenario: 滚动后父内容盒与最近滚动视口共同约束

- **WHEN** 可滚动容器内容盒为 `(40, 30, 200, 300)`，内部粘性节点声明顶部 inset，容器纵向滚动使节点滚动后正常流位置接近或越过容器滚动后视口顶部，父内容盒可限制其位移，祖先另设置 `Clip` 与裁剪边距
- **THEN** 粘性求解使用容器滚动后的视口边界、节点滚动后的正常流几何与父节点滚动后的正常流 `content_box`，位移被钳制在有效区间内，`Clip` 与裁剪边距不改变参考选择或求解结果，空区间为零且不出现负尺寸或 panic

#### Scenario: 嵌套粘性阈值不依赖祖先位移

- **WHEN** 外层与内层粘性节点均位于同一滚动容器内且外层产生位移，路径上另有相对偏移祖先与 `Clip` 裁剪边距
- **THEN** 两层各自基于滚动后基础几何求解，内层阈值不因外层粘性位移、相对偏移或 `Clip` 裁剪边距改变

#### Scenario: 两轴分别参考最近的同轴可滚动祖先

- **WHEN** 祖先 A 仅 x 轴为 `Scroll` 且滚动 `30`，其内部祖先 B 仅 y 轴为 `Auto` 且滚动 `70`，B 内部还设置 `Clip` 与裁剪边距，粘性节点同时声明左右与上下 inset，且另有一个无滚动祖先的轴
- **THEN** x 轴使用 A、y 轴独立使用 B 的滚动后视口、几何与父内容盒求解；`Clip` 与裁剪边距不参与参考选择或位移求解，没有 `Scroll`/`Auto` 的轴使用目标视口与零滚动

#### Scenario: translate 不改变粘性求解与阈值

- **WHEN** 对同一滚动中的粘性节点分别设置零 `translate` 与非零祖先及自身 `translate`，同时保留相同 inset、父内容盒、滚动范围与滚动偏移
- **THEN** `LayoutNode.translate` 只记录各自自身归一化平移，粘性局部位移、阈值、合法区间、滚动范围与滚动偏移逐项不变，最终视觉几何仅在滚动、相对与粘性位移之后累计祖先和自身 `translate`

### Requirement: 粘性视觉位移仅进入最终视觉几何并向允许的后代传播

系统 SHALL 保持正常流、绝对与固定基础求解不变，只在最终视觉阶段按祖先滚动、本地相对偏移、本地逐轴粘性位移、祖先与自身 `translate` 的固定次序叠加位移。某轴滚动偏移增加时内容向该负轴方向平移；嵌套 `Scroll`/`Auto` 偏移 SHALL 逐轴逐层累计，另一个轴不受影响。`Clip`、`Hidden`、`Visible` 轴的滚动贡献与 `overflow-clip-margin` SHALL 恒为零，且不得改写粘性位移求解、正常流几何或绝对包含块。粘性位移与 `translate` SHALL NOT 回写正常流、父尺寸、绝对包含块或后续布局输入；`relative_offset` 保持 `(0, 0)`，滚动、粘性位移与 `translate` 只体现在最终 `border_box`/`content_box`。普通后代累计祖先各轴滚动、粘性位移及祖先和自身 `translate` 一次，并受祖先 `Clip`、裁剪边距与 `translate` 后的最终有效裁剪约束；`Position::Fixed` 节点及其固定子树同时隔离固定节点之上祖先两轴滚动、粘性位移、继承 `translate`、`Clip` 与裁剪边距，保留固定节点自身 `translate`，固定子树内部自己的 `Clip`、自有 `Scroll`/`Auto` 容器与裁剪边距仍独立生效；嵌套固定节点重新以目标视口求解并再次重置。`LayoutNode::position` 保持归一化 `Position::Sticky`。

#### Scenario: 粘性视觉位移传播到正常流、相对与绝对后代

- **WHEN** 一个位于可滚动祖先内的粘性容器产生视觉位移，或可滚动祖先产生非零滚动偏移且粘性容器又产生局部粘性位移，祖先另设置 `Clip` 与裁剪边距，内部包含未定位正常流后代、相对偏移后代与绝对定位后代
- **THEN** 容器自身不因自身滚动移动，普通、相对与绝对后代累计允许的滚动、相对与粘性位移且只受祖先 `Clip` 扩展区间裁剪；`Clip` 与边距不改变位移值、正常流分配或绝对包含块

#### Scenario: 嵌套粘性传播不反馈子级求解

- **WHEN** 外层粘性节点位于滚动容器内并产生位移，其内部嵌套粘性子节点也根据自身正常流阈值产生另一方向位移，且另有相对偏移祖先与 `Clip` 裁剪边距
- **THEN** 内层粘性子节点最终视觉矩形累计允许的祖先滚动、外层与自身粘性位移，但其局部位移仍只根据自身未移位正常流几何求解，`relative_offset` 保持 `(0, 0)`，正常流尺寸与兄弟间隔不变

#### Scenario: 固定节点与固定子树隔离祖先粘性位移

- **WHEN** 一个可滚动、具有粘性位移并设置 `Clip` 与裁剪边距的祖先同时包含固定节点与普通后代，固定节点内部再包含正常流、相对、粘性与嵌套固定后代
- **THEN** 固定节点及其固定子树不累计固定节点之上的祖先滚动、粘性位移，也不继承祖先 `Clip` 与裁剪边距；固定子树内部相对、粘性与自有 `Clip`/滚动容器按本地规则生效，嵌套固定后代重新只由目标视口求解

#### Scenario: 混合轴祖先滚动与粘性位移仅作用对应轴

- **WHEN** 祖先 A 仅 x 轴滚动、祖先 B 仅 y 轴滚动且滚动偏移均非零，另一祖先设置 `overflow_x: clip; overflow_y: hidden` 与裁剪边距，粘性节点在两轴产生不同位移，其内部包含正常流与固定后代
- **THEN** 非固定后代分别累计 x、y 轴各自滚动与粘性位移，`Clip` 边距仅扩展 x 轴裁剪区间，y 轴不扩展；固定后代及其固定子树两轴均不累计祖先偏移或继承祖先 `Clip` 与边距

### Requirement: 粘性节点作为最近定位祖先但包含块保持未移位正常流几何

系统 SHALL 把 `Position::Sticky` 纳入 `Position::Absolute` 的最近定位祖先集合。粘性节点为绝对后代提供的包含块 SHALL 始终是其未受粘性位移、相对偏移、任一轴祖先滚动、祖先或自身 `translate`、`Clip` 或祖先裁剪边距改写的正常流 `content_box`；逐轴滚动偏移、`translate`、`Clip` 与裁剪边距不改变包含块选择或尺寸求解。绝对后代先基于该未移位包含块完成尺寸与位置求解，再在最终视觉阶段继承允许的祖先各轴滚动、粘性位移、祖先与自身 `translate` 及祖先 `Clip` 扩展裁剪。

#### Scenario: 绝对后代使用未移位粘性内容盒求解

- **WHEN** 粘性祖先位于滚动容器内且滚动偏移非零，粘性节点自身产生视觉位移并设置 `Clip` 与裁剪边距，其内部绝对后代使用百分比 inset 与尺寸
- **THEN** 绝对后代仍以粘性祖先未滚动、未移位的正常流 `content_box` 求解，最终视觉再叠加允许的滚动与粘性位移并受 `Clip` 扩展区间约束，包含块尺寸不因视觉平移或裁剪改变

#### Scenario: 静态祖先被跳过而粘性祖先被选中

- **WHEN** 绝对节点位于静态中间容器内，中间祖先设置 `Clip` 与裁剪边距，最近定位祖先为滚动容器内的 `Position::Sticky`
- **THEN** 绝对节点跳过静态祖先并选择该粘性节点未移位正常流 `content_box` 作为包含块，滚动、`Clip`、裁剪或视觉位移不改变包含块身份

### Requirement: 粘性位移遵循隐藏裁剪且粘性容器自身使用最终边框盒裁剪后代

系统 SHALL 在按既定顺序求得包含祖先与自身 `translate` 的最终视觉 `border_box` 后计算 `clip_rect` 与 `visible`。粘性节点 SHALL NOT 重置祖先任一轴的 `Clip`、`Hidden`、`Scroll` 或 `Auto` 裁剪基准，自身及非固定后代继续受路径上容器在对应裁剪轴的最终视觉边框盒约束；祖先该轴为 `Clip` 时先以包含自身 `translate` 的最终边框盒向两端扩展归一化 `overflow_clip_margin` 再求交，其他非 `Visible` 轴不扩展，`Visible` 轴保持当前继承区间；滚动容器裁剪与内容平移使用同一最终几何。粘性节点自身任一轴设置 `Clip`、`Hidden`、`Scroll` 或 `Auto` 时 SHALL 不裁剪自身，而在对应轴用自身包含 `translate` 的最终边框盒裁剪正常流、相对、绝对与粘性后代；自身为 `Clip` 时按归一化裁剪边距扩展该轴最终边框盒，其余非 `Visible` 轴不扩展。其内部自有 `Clip` 与被扩展区间仍对非固定后代独立生效，单独 `Scroll`/`Auto` 容器仍施加滚动偏移，`Clip` 不成为同轴滚动参考。后续 `Position::Fixed` 后代 SHALL 同时重置两轴裁剪基准至目标视口并隔离祖先两轴滚动、继承 `translate`、`Clip` 与裁剪边距，但保留自身 `translate`；嵌套固定后代再次重置。节点在视口或有效裁剪任一轴无正面积交集时保留几何但 `visible = false`；显示与命中只消费最终几何、合成裁剪与 `stacking_order`。

#### Scenario: 粘性节点受祖先隐藏裁剪且不重置基准

- **WHEN** 祖先设置 `Clip` 与 `overflow-clip-margin: 8px`，其边框盒为 `(0, 0, 100, 100)`，粘性节点经滚动与粘性求解后最终边框盒位于原始边框盒外但在扩展区间内，另一位置完全越过扩展区间
- **THEN** 粘性节点保留完整最终几何，位于扩展区间内的部分按扩展交集可见、绘制与命中，完全越过时 `visible = false`；祖先 `Clip` 不改变粘性求解输入

#### Scenario: 粘性隐藏容器自身移动并裁剪后代

- **WHEN** 设置 `Clip` 与正裁剪边距的粘性容器产生视觉位移并具有逐轴滚动状态，其内部非固定后代分别位于原始最终边框盒外但在扩展区间内、以及完全越过扩展区间
- **THEN** 容器自身不因自身裁剪失去可见性；后代 `clip_rect` 与容器最终视觉边框盒扩展后的区间求交，扩展区间内后代可见且可命中，完全越过者保留几何但不可见且不可命中

#### Scenario: 粘性容器仅按自身裁剪轴约束后代

- **WHEN** 粘性容器设置 `overflow_x: clip; overflow_y: hidden` 与 `overflow_clip_margin: 10px`，其非固定后代在 x 轴位于扩展区间内并越过原始边框盒，在 y 轴越过原始边框盒
- **THEN** x 轴按容器最终视觉边框盒向两端扩展 `10.0` 后求交，y 轴使用容器原始最终边框盒且不扩展；后代仅在 y 轴无正面积交集时不可见，粘性节点自身不因自身溢出被裁剪

#### Scenario: 粘性隐藏容器不裁剪后续固定后代

- **WHEN** 设置 `Clip` 并具有正裁剪边距的粘性容器内部包含位于容器扩展区间外但位于目标视口内的固定后代
- **THEN** 固定后代重新以目标视口为裁剪基准并隔离祖先滚动、粘性位移、`Clip` 与裁剪边距，逃逸该粘性祖先的裁剪，按自身最终视口几何决定可见性、绘制与命中

#### Scenario: translate 更新粘性最终裁剪且保持显示命中一致

- **WHEN** 粘性节点受祖先 `Clip` 与裁剪边距约束并分别设置祖先与自身 `translate`，使非固定后代从扩展区间内移到区间外后再移回，同时包含固定后代与重叠节点
- **THEN** 祖先 `Clip` 使用包含自身 `translate` 的最终边框盒扩展区间，粘性节点自身 `Clip` 使用包含自身 `translate` 的最终边框盒裁剪非固定后代；移出后 `visible = false` 且无命令不可命中，移回后恢复，固定后代隔离祖先 `translate` 与裁剪但仍保留自身 `translate`，所有显示与命中使用同一最终几何

### Requirement: 粘性定位不自动创建层叠上下文并与 z-index 独立组合

系统 SHALL NOT 因 `Position::Sticky` 自动创建层叠上下文，也不得因逐轴 `Overflow` 模式、滚动偏移或受限 `translate` 改变任何节点的 `z_index`、`stacking_context` 或 `stacking_order`。根节点继续始终创建上下文，非根节点仅在显式整数 `z-index` 时创建；负/正常/正分组、同值源先序与子上下文原子规则保持不变。滚动、粘性位移与 `translate` 不改变源先序、排序分组或节点树关系；`z-index` 不改变逐轴滚动范围、粘性求解、裁剪、可见性或树关系。组合时显示顺序与命中优先级只由最终 `stacking_order` 决定，绘制与命中使用最终视觉几何。

#### Scenario: 粘性定位不改变层叠元数据与非上下文状态

- **WHEN** 对同一重叠视图只改变 `overflow`、滚动偏移、粘性 inset 或祖先与自身 `translate`，不修改 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与零偏移零平移静态基线一致

#### Scenario: 粘性节点与正负 z-index 重叠时显示与命中一致

- **WHEN** 两个经滚动和粘性位移后重叠的节点分别设置 `z-index: -1` 与 `z-index: 1`，另有两个同值节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组与同值源先序执行，命中重叠点返回上层可见节点，绘制与命中均使用滚动后的最终矩形与裁剪

### Requirement: 粘性边界保持有限确定、双后端一致与架构红线

系统 SHALL 对逐轴滚动范围、偏移钳制、滚动累计、粘性 inset 换算、合法区间、视觉与 `translate` 累计、padding 内缩、`overflow_clip_margin` 归一化与区间扩展、逐轴裁剪区间与最终几何使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。程序化 `Transform::Translate` 的非有限分量 SHALL 通过 `normalize_signed` 归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；负值或非有限裁剪边距 SHALL 归一化为 `0.0`，正有限边距 SHALL 钳制到安全上限；仅 `Clip` 轴扩展，其他非 `Visible` 轴不扩展。所有最终坐标、位移、矩形与裁剪 SHALL 有限且负零归零，宽高非负，`content_box` 不越出 `border_box`；任一轴裁剪区间无正面积时合成空 `clip_rect` 并令 `visible = false`。零视口、零滚动范围、极端或非有限滚动偏移、极端 inset、极端或非有限 `translate`、极大或非有限裁剪边距、父内容盒不足、嵌套逐轴滚动与粘性、`Clip`、固定逃逸及重复布局 SHALL NOT 导致 panic、非有限几何或不确定结果。含五变体溢出、`Clip`、裁剪边距、逐轴滚动、粘性与受限 `translate` 场景 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 共同消费，在既有容差内一致。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

#### Scenario: 极端粘性输入与嵌套累计保持有限

- **WHEN** 粘性节点位于多层 `Scroll`/`Auto`/`Clip` 容器内，使用接近或超过安全上限的正负 inset、极大 padding、min/max、负值或非有限及超范围裁剪边距，并传入非有限或超范围滚动偏移
- **THEN** 滚动偏移与裁剪边距归一化并钳制，粘性区间求解、累计与扩展求交产生有限结果，无 `NaN`、无穷、负尺寸或越界内容盒，空区间得到确定零位移且不 panic

#### Scenario: 复杂粘性视图重复布局逐项一致

- **WHEN** 对包含嵌套 `Clip` 与滚动、滚动中粘性、粘性内绝对定位、固定子树隔离、裁剪边距、显式 `z-index` 与非有限 inset/边距的视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、位置、最终几何、裁剪、可见性、层叠顺序与显示结果逐项相同

#### Scenario: 非有限与极端粘性 translate 归一化且重复布局一致

- **WHEN** 粘性节点及祖先具有非有限、负零与有限极值 `Transform::Translate`，并位于含嵌套滚动、粘性位移与 `Clip` 的路径中，连续执行两次布局
- **THEN** 非有限分量通过 `normalize_signed` 归零，有限极值钳制到 `±MAX_LAYOUT_EXTENT`，负零归零，粘性求解与滚动范围不受 `translate` 影响，公开 `translate`、几何、裁剪和显示保持有限且两次逐项一致

#### Scenario: 粘性场景 CPU/GPU 双后端一致

- **WHEN** 运行包含正常流滚动、滚动中顶部/左侧粘性、父内容盒约束、`Clip` 与裁剪边距、固定逃逸、祖先与自身 `translate` 与 `z-index` 组合的场景并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，既有零偏移基线不回归

#### Scenario: 逐轴粘性极端组合有限且双后端一致

- **WHEN** 粘性节点位于 x、y 不同滚动祖先与 `Clip` 祖先下，传入极端或非有限双轴偏移、混合轴裁剪与极大裁剪边距，并连续布局及用 CPU/GPU 渲染两次
- **THEN** 各轴独立归一化、求解与扩展，所有节点、裁剪、可见性与显示命令两次一致且有限；两后端消费同一显示列表并在既有容差内一致

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 文档与蓝图记录粘性定位迭代边界

系统 SHALL 在实现完成后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录五种 `Position`、五变体 `Overflow`、粘性正常流参与、按轴选择最近同轴 `Scroll`/`Auto` 祖先、`Clip` 不作为滚动参考、无滚动祖先时的静态规则、逐轴约束视口与滚动后基础几何、祖先滚动/相对/粘性/祖先与自身 `translate` 的最终视觉累计、`translate` 不改变求解输入与滚动范围、祖先 `Clip` 与裁剪边距约束、粘性容器自身最终视觉边框盒与 `Clip` 扩展区间裁剪、固定逃逸与继承 `translate` 重置、显示命中与层叠规则、版本 `1.13` 与实际验证命令。文档 SHALL 明确完整 CSS sticky 条件、滚动条、惯性/吸附、滚动事件、完整 CSS `overflow-clip-margin` 或 scroll coupling、`clip-path`、圆角精确裁剪、`rotate`、`scale`、`skew`、`transform-origin`、多函数 transform list、百分比/`calc` 平移、完整 CSS transform 包含块或层叠上下文、grid 与增量布局仍未实现，不得把本轮描述为完整 CSS 定位、transform 或完整滚动系统，也不得继续声称 `overflow: clip`、基础裁剪边距或基础静态 `translate` 尚未实现。

#### Scenario: 文档能力与真实证据一致

- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明五变体溢出下粘性的同轴 `Scroll`/`Auto` 参考选择、`Clip` 不参与滚动参考、祖先 `Clip` 与边距约束、粘性自身 `Clip` 扩展裁剪、固定逃逸与包含受限 `translate` 的最终视觉累计规则，版本为 `1.13`，所有测试数字、后端一致性与命令均来自实际运行结果

#### Scenario: 粘性定位文档记录 Clip 边界且无过期声明

- **WHEN** 核对语言、几何、架构、蓝图与验证文档中的粘性定位和溢出能力声明
- **THEN** 文档明确五变体 `Overflow`、基础裁剪边距与受限静态 `translate` 已实现、`Clip` 不是同轴滚动参考、粘性节点受祖先 `Clip` 扩展区间裁剪、粘性自身 `Clip` 使用含平移的最终边框盒与边距裁剪非固定后代、固定子树逃逸祖先 `Clip` 并重置继承 `translate`，版本为 `1.13`；仍列明滚动条、惯性/吸附、滚动事件、完整 CSS sticky、完整 CSS 裁剪边距/滚动耦合、完整 CSS transform 的非目标、`clip-path`、grid 与增量布局未实现，且不再把 `overflow: clip`、基础裁剪边距或基础静态 `translate` 列入未实现能力
