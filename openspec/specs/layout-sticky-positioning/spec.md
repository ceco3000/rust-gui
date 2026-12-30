# layout-sticky-positioning Specification

## Purpose
定义粘性定位基础：公开 `Position::Sticky` 与编译期 `style!` 语法，让粘性节点保持完整正常流参与和源树关系，只在最终视觉几何阶段按目标视口与父节点正常流内容盒逐轴求解确定位移，并让嵌套传播、绝对定位包含块、固定子树隔离、裁剪、可见性、层叠、显示、命中与 CPU/GPU 双后端保持一致。

## Requirements

### Requirement: Position::Sticky 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出，`Position` 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>`、四边 `top`/`right`/`bottom`/`left: Option<Inset>`、缺省 `None`、`Default + Clone + PartialEq`；`Style::apply_over` SHALL 继续逐字段使用 `other.field.or(self.field)`，不改变 `Inset`、`Overflow`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配全部五种 Position
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 与 `Inset`，构造并匹配五种 `Position` 与三种 `Inset`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default()` 五个定位字段均为 `None`，`Length` 非负契约不变

#### Scenario: 显式 Sticky 覆盖而 None 保留旧值
- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `Some(Position::Sticky)`、其他定位变体、`Some(Inset::Auto)` 与 `None`
- **THEN** 显式字段按字段覆盖，`None` 保留旧值，五个定位字段互不串扰且其他样式字段保持不变

### Requirement: style! 编译期接受 position: sticky

`style!` SHALL 在编译期大小写敏感地接受 `position: static|relative|absolute|fixed|sticky`，把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`。四边有符号 `auto`、`Px` 与 `Percent` 语法保持不变，重复声明以最后一次为准，不引入运行期解析。空值、错误大小写、额外 token 与未知关键字 SHALL 编译失败并给出对应 `position` 诊断；`overflow` 的滚动词法由 `layout-scroll-container` 规格定义。

#### Scenario: 展开合法 sticky 声明与重复覆盖
- **WHEN** 在 `style!` 中声明 `position: sticky`，并在同一规则中依次声明其他合法 `position`
- **THEN** 宏展开为对应公开枚举字面量，重复声明保留最后一次，四边 inset 仍按既有规则展开

#### Scenario: 畸形或未支持的 sticky 声明编译失败
- **WHEN** `style!` 收到空 `position` 值、`position: STICKY`、`position: Sticky`、`position: sticky extra`、`position: stickyx` 或未知关键字
- **THEN** 编译失败并给出包含 `position` 语境的诊断，不生成可执行规则

### Requirement: 粘性节点保持完整正常流参与与源树关系

系统 SHALL 让 `Position::Sticky` 在正常流构建、flex 分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父容器尺寸与固有尺寸计算中与 `Static` 等价。粘性节点 SHALL NOT 脱离正常流，也不得因自身定位、祖先 `Overflow` 模式或滚动偏移改变兄弟位置、父尺寸、节点 ID、直接父子关系、`children` 顺序、`source_path`、根先序或重复布局确定性。其正常流 `border_box`/`content_box` 先按既有盒模型确定，子节点按未移位正常流 `content_box` 排布；滚动范围只统计这些未移位基础几何。

#### Scenario: 粘性子节点与静态基线占用完全相同正常流空间
- **WHEN** 对同一行/列 flex 视图仅把某子节点从 `Static` 改为 `Sticky`，或同时对可滚动祖先设置任意 `Overflow` 与有限滚动偏移
- **THEN** 节点数量、ID、父子关系、来源路径、父尺寸、全部兄弟正常流位置、flex 分组、主轴推进与 gap 计数保持不变

#### Scenario: 自动尺寸父容器与固有尺寸计入粘性节点
- **WHEN** 自动尺寸父容器包含粘性子节点并设置 padding 与 gap，或粘性节点位于 `Scroll`/`Auto` 祖先内
- **THEN** 父尺寸与固有尺寸汇总计入粘性节点，结果与替换为静态节点一致，滚动偏移不回写父级尺寸

#### Scenario: 粘性节点源顺序、路径与身份确定
- **WHEN** 对含多个粘性兄弟和嵌套粘性的视图在相同条件下重复执行零偏移或显式滚动布局
- **THEN** 源先序、`source_path`、ID 与父子关系逐项相同且确定

### Requirement: 粘性位移按轴、视口、父内容盒与同轴优先级确定求解

系统 SHALL 只在最终视觉阶段逐轴求解粘性局部位移，使用 `f64` 中间精度与安全钳制。无 `Scroll`/`Auto` 祖先时，视口约束为目标视口，节点与父内容盒使用未滚动正常流几何，保持既有规则。位于一个或多个 `Scroll`/`Auto` 祖先内时，系统 SHALL 先对粘性节点未移位正常流 `border_box` 与父节点正常流 `content_box` 应用祖先滚动累计（不含相对偏移、粘性位移与祖先粘性位移），并把最近滚动容器滚动后的视口边界作为粘性约束视口；无父节点时回退到该视口。横轴活动 inset 优先 `left` 后 `right`，纵轴优先 `top` 后 `bottom`；百分比参照约束视口轴尺寸，非有限值按零保留已指定语义，空合法区间得到零位移。嵌套粘性各自使用滚动后的正常流几何求解，不依赖祖先粘性位移。

#### Scenario: 起始侧与终点侧及同轴优先级
- **WHEN** 粘性节点在滚动容器内分别设置 `top`、`bottom`、`left`、`right` 与同轴双侧 inset，并滚动容器内容，同时测试对应的负值
- **THEN** 活动起始侧与终点侧按滚动后约束视口、节点滚动后几何与父内容盒确定区间，横轴只使用 `left`、纵轴只使用 `top`，负值、百分比与空区间遵循同一确定规则

#### Scenario: 百分比、零视口与非有限 inset 保留已指定语义
- **WHEN** 粘性节点位于无滚动祖先或滚动容器内，分别声明 `top: 50%; left: 25%`，运行于零宽或零高视口/约束视口，或通过程序化样式把活动侧设置为 `Inset::Px(f32::NAN)`、`Inset::Px(f32::INFINITY)`、`Inset::Percent(f32::NEG_INFINITY)`
- **THEN** 百分比按对应约束视口轴换算，零视口贡献为零；非有限值按数值零参与合法区间与同轴优先级判断，但仍被视为已指定而不会回退到同轴另一侧，布局不 panic 且最终矩形有限

#### Scenario: 父内容盒约束、根节点视口约束与空区间零位移
- **WHEN** 一个粘性节点位于内容盒为 `(40, 30, 200, 100)` 的父节点内并在滚动容器内尝试越过父内容盒边缘；另一个粘性节点作为根节点；第三个场景中父内容盒高度小于粘性节点高度或约束视口尺寸小于 inset 与节点尺寸之和
- **THEN** 非根节点位移被钳制在父节点滚动后正常流 `content_box` 与约束视口共同给出的区间内，根节点只以目标视口为约束，空区间或父内容盒不足时该轴局部位移确定为零且不产生负尺寸或 panic

#### Scenario: 滚动后父内容盒与最近滚动视口共同约束
- **WHEN** 可滚动容器内容盒为 `(40, 30, 200, 300)`，内部粘性节点声明顶部 inset，容器纵向滚动使节点滚动后正常流位置接近或越过容器滚动后视口顶部，父内容盒可限制其位移
- **THEN** 粘性求解使用容器滚动后的视口边界、节点滚动后的正常流几何与父节点滚动后的正常流 `content_box`，位移被钳制在有效区间内，空区间为零且不出现负尺寸或 panic

#### Scenario: 嵌套粘性阈值不依赖祖先位移
- **WHEN** 外层与内层粘性节点均位于同一滚动容器内且外层产生位移，另有相对偏移祖先
- **THEN** 两层各自基于滚动后基础几何求解，内层阈值不因外层粘性位移或相对偏移改变

### Requirement: 粘性视觉位移仅进入最终视觉几何并向允许的后代传播

系统 SHALL 保持正常流、绝对与固定基础求解不变，只在最终视觉阶段按固定次序叠加祖先滚动累计、本地相对偏移与本地粘性位移。滚动偏移增加时内容向负轴方向平移；嵌套 `Scroll`/`Auto` 偏移逐层累计。粘性位移 SHALL NOT 回写正常流、父尺寸、绝对包含块或后续布局输入；`relative_offset` 保持 `(0, 0)`，滚动与粘性位移只体现在最终 `border_box`/`content_box`。普通后代累计祖先滚动与粘性位移一次；`Position::Fixed` 节点及其固定子树隔离固定节点之上的祖先滚动和粘性位移，固定子树内部自己的 `Scroll`/`Auto` 容器仍独立生效；嵌套固定节点重新以目标视口求解。`LayoutNode::position` 保持归一化 `Position::Sticky`。

#### Scenario: 粘性视觉位移传播到正常流、相对与绝对后代
- **WHEN** 一个位于可滚动祖先内的粘性容器产生视觉位移，或可滚动祖先产生非零滚动偏移且粘性容器又产生局部粘性位移，内部包含未定位正常流后代、设置相对偏移的后代与设置视口或包含块 inset 的绝对定位后代
- **THEN** 容器自身不因自身滚动移动，正常流与相对后代累计祖先滚动与粘性位移（相对后代再叠加本地相对偏移），绝对后代保留基础求解结果并叠加允许的视觉平移；普通后代均只累计一次，祖先位移不重新分配正常流空间

#### Scenario: 嵌套粘性传播不反馈子级求解
- **WHEN** 外层粘性节点位于滚动容器内并产生位移，其内部嵌套粘性子节点也根据自身正常流阈值产生另一方向位移，且另有相对偏移祖先
- **THEN** 内层粘性子节点最终视觉矩形累计允许的祖先滚动、外层与自身粘性位移，但其局部位移仍只根据自身未移位正常流几何求解，`relative_offset` 保持 `(0, 0)`，正常流尺寸与兄弟间隔不变

#### Scenario: 固定节点与固定子树隔离祖先粘性位移
- **WHEN** 一个可滚动且具有粘性位移的祖先同时包含固定节点与普通后代，固定节点内部再包含正常流、相对、粘性与嵌套固定后代
- **THEN** 固定节点及其固定子树不累计固定节点之上的祖先滚动或粘性位移；固定子树内部相对、粘性与自有滚动容器按本地规则生效，嵌套固定后代重新只由目标视口求解

### Requirement: 粘性节点作为最近定位祖先但包含块保持未移位正常流几何

系统 SHALL 把 `Position::Sticky` 纳入 `Position::Absolute` 的最近定位祖先集合。粘性节点为绝对后代提供的包含块 SHALL 始终是其未受粘性位移、相对偏移、祖先滚动或祖先粘性位移改写的正常流 `content_box`；滚动偏移不改变包含块选择或尺寸求解。绝对后代先基于该未移位包含块完成尺寸与位置求解，再在最终视觉阶段继承允许的祖先滚动与粘性位移。

#### Scenario: 绝对后代使用未移位粘性内容盒求解
- **WHEN** 粘性祖先位于滚动容器内且滚动偏移非零，同时粘性节点自身产生视觉位移，其内部绝对后代使用百分比 inset 与尺寸
- **THEN** 绝对后代仍以粘性祖先未滚动、未移位的正常流 `content_box` 求解，最终视觉再叠加允许的滚动与粘性位移，包含块尺寸不因视觉平移改变

#### Scenario: 静态祖先被跳过而粘性祖先被选中
- **WHEN** 绝对节点位于静态中间容器内，最近定位祖先为滚动容器内的 `Position::Sticky`
- **THEN** 绝对节点跳过静态祖先并选择该粘性节点未移位正常流 `content_box` 作为包含块，滚动、裁剪或视觉位移不改变包含块身份

### Requirement: 粘性位移遵循隐藏裁剪且粘性容器自身使用最终边框盒裁剪后代

系统 SHALL 在求得滚动与粘性最终视觉 `border_box` 后计算 `clip_rect` 与 `visible`。粘性节点 SHALL NOT 重置祖先 `Hidden`、`Scroll` 或 `Auto` 裁剪基准，自身及非固定后代继续受路径上容器最终边框盒裁剪；滚动容器裁剪与内容平移使用同一最终几何。粘性节点自身设置 `Hidden`/`Scroll`/`Auto` 时 SHALL 不裁剪自身，而用自身最终边框盒裁剪正常流、相对、绝对与粘性后代；其内部自有滚动容器仍对后代独立施加偏移。后续 `Position::Fixed` 后代 SHALL 重置裁剪基准至目标视口并隔离祖先滚动与裁剪。节点在视口或有效裁剪外时保留几何但 `visible = false`；显示与命中只消费最终几何、裁剪与 `stacking_order`。

#### Scenario: 粘性节点受祖先隐藏裁剪且不重置基准
- **WHEN** `Scroll` 或 `Auto` 容器边框盒为 `(0, 0, 100, 100)`，其内部粘性节点经滚动与粘性求解后最终边框盒部分或完全越出容器
- **THEN** 粘性节点 `clip_rect` 与容器最终边框盒求交，部分越界只在交集内可见、绘制与命中，完全越界时保留最终几何但 `visible = false`

#### Scenario: 粘性隐藏容器自身移动并裁剪后代
- **WHEN** 设置 `Scroll` 或 `Hidden` 的粘性容器产生视觉位移并具有滚动偏移，其内部正常流与绝对后代位于容器最终边框盒内外
- **THEN** 容器自身不因自身裁剪失去可见性；后代 `clip_rect` 与容器最终边框盒求交，滚动后的越界后代不可见且不可命中

#### Scenario: 粘性隐藏容器不裁剪后续固定后代
- **WHEN** 设置 `Hidden`、`Scroll` 或 `Auto` 的粘性容器内部包含位于容器边框盒外但位于目标视口内的固定后代
- **THEN** 固定后代重新以目标视口为裁剪基准并隔离祖先滚动，逃逸该粘性祖先的裁剪，按自身最终视口几何决定可见性、绘制与命中

### Requirement: 粘性定位不自动创建层叠上下文并与 z-index 独立组合

系统 SHALL NOT 因 `Position::Sticky` 自动创建层叠上下文，也不得因 `Overflow` 模式或滚动偏移改变任何节点的 `z_index`、`stacking_context` 或 `stacking_order`。根节点继续始终创建上下文，非根节点仅在显式整数 `z-index` 时创建；负/正常/正分组、同值源先序与子上下文原子规则保持不变。滚动与粘性位移不改变源先序或排序分组；`z-index` 不改变滚动范围、粘性求解、裁剪、可见性或树关系。组合时显示顺序与命中优先级只由最终 `stacking_order` 决定，绘制与命中使用最终视觉几何。

#### Scenario: 粘性定位不改变层叠元数据与非上下文状态
- **WHEN** 对同一重叠视图只改变 `overflow`、滚动偏移或粘性 inset，不修改 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与零偏移静态基线一致

#### Scenario: 粘性节点与正负 z-index 重叠时显示与命中一致
- **WHEN** 两个经滚动和粘性位移后重叠的节点分别设置 `z-index: -1` 与 `z-index: 1`，另有两个同值节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组与同值源先序执行，命中重叠点返回上层可见节点，绘制与命中均使用滚动后的最终矩形与裁剪

### Requirement: 粘性边界保持有限确定、双后端一致与架构红线

系统 SHALL 对滚动范围、偏移钳制、滚动累计、粘性 inset 换算、合法区间、视觉累计、padding 内缩、裁剪交集与最终几何使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。所有最终坐标、位移、矩形与裁剪 SHALL 有限，宽高非负，`content_box` 不越出 `border_box`。零视口、零滚动范围、极端或非有限滚动偏移、极端 inset、父内容盒不足、嵌套滚动与粘性、固定逃逸及重复布局 SHALL NOT 导致 panic、非有限几何或不确定结果。含滚动与粘性场景 SHALL 生成单一 `DisplayList` 并由 CPU/GPU 共同消费，在既有容差内一致。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

#### Scenario: 极端粘性输入与嵌套累计保持有限
- **WHEN** 粘性节点位于多层滚动容器内，使用接近或超过安全上限的正负 inset、极大 padding、min/max 与非有限或超范围滚动偏移
- **THEN** 滚动偏移归一化并钳制，粘性区间求解与累计产生有限结果，无 `NaN`、无穷、负尺寸或越界内容盒，空区间得到确定零位移且不 panic

#### Scenario: 复杂粘性视图重复布局逐项一致
- **WHEN** 对包含嵌套滚动、滚动中粘性、粘性内绝对定位、固定子树隔离、隐藏裁剪、显式 `z-index` 与非有限 inset 的视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、位置、最终几何、裁剪、可见性、层叠顺序与显示结果逐项相同

#### Scenario: 粘性场景 CPU/GPU 双后端一致
- **WHEN** 运行包含正常流滚动、滚动中顶部/左侧粘性、父内容盒约束、固定逃逸、隐藏裁剪与 `z-index` 组合的场景并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，既有零偏移基线不回归

#### Scenario: 依赖与安全红线保持
- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 文档与蓝图记录粘性定位迭代边界

系统 SHALL 在实现完成后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录五种 `Position`、粘性正常流参与、无滚动祖先时的静态规则、滚动容器内的约束视口与滚动后基础几何、滚动/粘性最终视觉累计、固定逃逸、裁剪与层叠规则、版本 `1.10` 与实际验证命令。文档 SHALL 明确完整 CSS sticky 条件、滚动条、惯性/吸附、滚动事件、分轴 `overflow`、`transform`/`translate`、grid 与增量布局仍未实现，不得把本轮描述为完整 CSS 定位或完整滚动系统。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明滚动容器内粘性的滚动后约束视口、基础几何与最终视觉累计规则，明确仍未实现完整 CSS sticky 与滚动系统，版本为 `1.10`，所有测试数字、后端一致性与命令均来自实际运行结果
