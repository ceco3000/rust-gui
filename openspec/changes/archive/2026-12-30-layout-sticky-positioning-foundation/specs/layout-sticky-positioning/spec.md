# layout-sticky-positioning Specification

## Purpose
定义粘性定位基础：公开 `Position::Sticky` 与编译期 `style!` 语法，让粘性节点保持完整正常流参与和源树关系，只在最终视觉几何阶段按目标视口与父节点正常流内容盒逐轴求解确定位移，并让嵌套传播、绝对定位包含块、固定子树隔离、裁剪、可见性、层叠、显示、命中与 CPU/GPU 双后端保持一致。

## ADDED Requirements

### Requirement: Position::Sticky 公开并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Position::{Static, Relative, Absolute, Fixed, Sticky}` 并由根模块重导出。`Position` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保持 `position: Option<Position>` 与 `top`/`right`/`bottom`/`left: Option<Inset>` 五个定位字段、缺省均为 `None`，并保持 `Default + Clone + PartialEq`。`Style::apply_over` SHALL 继续对五个字段分别使用 `other.field.or(self.field)` 逐字段覆盖，不改变 `Inset`、其他样式字段或 `Length` 的非负契约。

#### Scenario: 从根模块构造并匹配全部五种 Position
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Position` 与 `Inset`，并构造 `Position::Static`、`Position::Relative`、`Position::Absolute`、`Position::Fixed`、`Position::Sticky`、`Inset::Auto`、`Inset::Px(-4.5)` 与 `Inset::Percent(25.0)`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default()` 的五个定位字段均为 `None`，`Length::Px(-1.0)` 仍不属于合法非负长度语义

#### Scenario: 显式 Sticky 覆盖而 None 保留旧值
- **WHEN** 基础样式设置 `position: Some(Position::Relative)` 与四边非 `Auto` inset，覆盖规则分别设置 `Some(Position::Sticky)`、其他定位变体、`Some(Inset::Auto)` 与 `None`
- **THEN** 显式 `Sticky` 覆盖为 `Position::Sticky`，`None` 保留原字段值，五个定位字段互不串扰且其他样式字段保持不变

### Requirement: style! 编译期接受 position: sticky

`style!` SHALL 在编译期大小写敏感地接受 `position: static`、`position: relative`、`position: absolute`、`position: fixed` 与 `position: sticky`，并把 `sticky` 直接展开为 `rgui_lang::Position::Sticky`。既有有符号 `top`/`right`/`bottom`/`left` 的 `auto`、`Px` 和 `Percent` 语法 SHALL 保持不变，同规则重复声明 SHALL 以最后一次为准，且不得引入运行期解析。空值、错误大小写、附带额外 token 的值与未知关键字 SHALL 继续编译失败并给出包含 `position` 语境的诊断。

#### Scenario: 展开合法 sticky 声明与重复覆盖
- **WHEN** 在 `style!` 中声明 `position: sticky`，并在同一规则中依次声明 `position: relative`、`position: sticky` 与 `position: fixed`
- **THEN** 宏成功展开为对应的 `Some(Position::...)` 字面量，`sticky` 展开为 `Position::Sticky`，重复声明以最后一次为准，四边 inset 仍按既有规则展开

#### Scenario: 畸形或未支持的 sticky 声明编译失败
- **WHEN** `style!` 收到空 `position` 值、`position: STICKY`、`position: Sticky`、`position: sticky extra`、`position: stickyx`、`position: STICKY-CUSTOM` 或未知关键字
- **THEN** 编译失败并给出包含 `position` 语境的声明错误，不生成可执行样式规则

### Requirement: 粘性节点保持完整正常流参与与源树关系

系统 SHALL 让 `Position::Sticky` 节点在正常流构建、flex 行/列分组、主轴游标推进、`order`、`grow`/`shrink`、交叉轴拉伸、`gap` 计数、父容器尺寸和父级固有尺寸计算中与 `Position::Static` 等价。粘性节点 SHALL NOT 脱离正常流，也不得改变兄弟位置、父容器尺寸、节点 ID、直接父子关系、`children` 源顺序、`source_path`、根先序或重复布局确定性。粘性节点的正常流 `border_box` 与正常流 `content_box` SHALL 先按既有盒模型与正常流算法确定，其子节点 SHALL 按该未移位正常流内容盒排布。

#### Scenario: 粘性子节点与静态基线占用完全相同正常流空间
- **WHEN** 对同一行/列 flex 视图仅把其中一个子节点的 `position` 从 `Static` 改为 `Sticky`，并保留 `order`、`grow`、`shrink`、交叉轴尺寸与 gap 配置
- **THEN** 节点数量、ID、父子关系、来源路径、父容器尺寸、全部兄弟位置、flex 分组、主轴推进结果与 gap 计数保持不变，粘性节点正常流占位与静态基线相同

#### Scenario: 自动尺寸父容器与固有尺寸计入粘性节点
- **WHEN** 自动尺寸行/列父容器只包含一个或多个粘性子节点，或同时包含正常流与粘性子节点，并设置非零 padding 与 gap
- **THEN** 父容器尺寸与固有尺寸汇总计入粘性节点，结果与把粘性节点替换为静态节点相同，粘性节点仍保留在父节点的直接 `children` 中

#### Scenario: 粘性节点源顺序、路径与身份确定
- **WHEN** 对按 `[正常流, 粘性节点, 正常流, 嵌套粘性节点, 绝对定位]` 源顺序构造的视图连续执行两次布局
- **THEN** 每次布局的节点 IDs、直接父子关系、`children` 顺序、`source_path`、节点数量与全部正常流几何均与源视图一致，两次结果逐项相同

### Requirement: 粘性位移按轴、视口、父内容盒与同轴优先级确定求解

系统 SHALL 只在最终视觉几何阶段逐轴独立求解 `Position::Sticky` 局部位移，并使用 `f64` 中间精度与既有安全上限钳制。对单轴，视口区间、父节点正常流 `content_box` 与节点未移位正常流 `border_box` SHALL 先归一化为有限非负几何；根节点以视口作为父约束。横轴活动 inset 优先 `left` 后 `right`，纵轴优先 `top` 后 `bottom`；`Auto` 与缺省值未指定，`Px`/`Percent` 已指定且只取同轴优先级更高者，百分比参照目标视口，非有限值按数值零保留已指定语义，无活动 inset 时位移为零。起始侧按 `[max(P_start, V_start + inset), P_end - N_size]`、终点侧按 `[P_start, min(P_end - N_size, V_end - inset - N_size)]` 求合法视觉起点区间；区间为空时位移为零，否则将未移位起点钳制到区间得到局部位移。嵌套节点阈值 SHALL 使用各自未移位正常流几何。

#### Scenario: 起始侧与终点侧及同轴优先级
- **WHEN** 四个同等尺寸粘性节点分别设置 `top: 10px`、`bottom: 10px`、`left: 10px` 与 `right: 10px`，另一个粘性节点同时设置 `top: 30px; bottom: 10px; left: 40px; right: 20px`，并再测试对应的负值
- **THEN** 活动起始侧在视口边界产生将节点推向视口内的确定位移，活动终点侧按终点边界反向约束；横轴只使用 `left`、纵轴只使用 `top`，负值按相反方向进入同一合法区间求解

#### Scenario: 百分比、零视口与非有限 inset 保留已指定语义
- **WHEN** 粘性节点分别声明 `top: 50%; left: 25%`，运行于零宽或零高视口，或通过程序化样式把活动侧设置为 `Inset::Px(f32::NAN)`、`Inset::Px(f32::INFINITY)`、`Inset::Percent(f32::NEG_INFINITY)`
- **THEN** 百分比按对应视口轴换算，零视口贡献为零；非有限值按数值零参与合法区间与同轴优先级判断，但仍被视为已指定而不会回退到同轴另一侧，布局不 panic 且最终矩形有限

#### Scenario: 父内容盒约束、根节点视口约束与空区间零位移
- **WHEN** 一个粘性节点位于内容盒为 `(40, 30, 200, 100)` 的父节点内并尝试越过父内容盒边缘；另一个粘性节点作为根节点；第三个场景中父内容盒高度小于粘性节点高度或视口尺寸小于 inset 与节点尺寸之和
- **THEN** 非根节点位移被钳制在父节点正常流 `content_box` 与视口共同给出的区间内，根节点只以目标视口为约束，空区间或父内容盒不足时该轴局部位移确定为零且不产生负尺寸或 panic

#### Scenario: 嵌套粘性阈值不依赖祖先位移
- **WHEN** 外层粘性节点因视口约束产生位移，其内部嵌套粘性后代同时接近自身起点或终点边界，且另有一个相对偏移祖先
- **THEN** 内外两层粘性局部位移均分别依据自身未移位的正常流 `border_box`、各自父节点正常流 `content_box` 与目标视口求解，内层阈值不因外层粘性位移或相对偏移改变

### Requirement: 粘性视觉位移仅进入最终视觉几何并向允许的后代传播

系统 SHALL 保持正常流、绝对与固定基础求解不变，只在最终视觉几何阶段叠加粘性视觉位移。粘性位移 SHALL NOT 回写正常流 `border_box`、父尺寸、固有尺寸、后续布局输入或绝对包含块；粘性节点 `relative_offset` SHALL 恒为 `(0, 0)`，位移只体现在最终 `border_box` 与 `content_box`。最终边框盒 SHALL 叠加允许的祖先相对偏移、祖先粘性位移与自身位移；普通后代各累计祖先相对与粘性位移一次。固定节点及其子树 SHALL NOT 累计其上祖先的相对偏移或粘性位移，内部后代继续按本地规则求解，嵌套固定节点重新以目标视口为包含块。`LayoutNode::position` SHALL 保留归一化 `Position::Sticky`。

#### Scenario: 粘性视觉位移传播到正常流、相对与绝对后代
- **WHEN** 一个粘性容器产生 `(18, 12)` 视觉位移，其内部包含未定位正常流后代、设置相对偏移 `(4, -3)` 的后代，以及设置视口或包含块 inset 的绝对定位后代
- **THEN** 粘性容器最终矩形平移 `(18, 12)`，未定位后代继承该位移，相对后代累计为 `(22, 9)`，绝对后代保留绝对定位求解结果并额外叠加粘性视觉位移；普通后代均只累计一次，祖先位移不重新分配正常流空间

#### Scenario: 嵌套粘性传播不反馈子级求解
- **WHEN** 外层粘性节点产生位移，其内部粘性子节点也根据自身正常流阈值产生另一方向位移
- **THEN** 内层粘性子节点最终视觉矩形累计外层与自身粘性位移，但其局部位移仍只根据自身未移位正常流几何求解，`relative_offset` 保持 `(0, 0)`，正常流尺寸与兄弟间隔不变

#### Scenario: 固定节点与固定子树隔离祖先粘性位移
- **WHEN** 一个具有粘性位移的祖先同时包含固定节点与普通后代，固定节点内部再包含正常流、相对、粘性后代与嵌套固定节点
- **THEN** 固定节点及其固定子树不累计固定节点之上的祖先粘性位移；固定子树内部相对与粘性后代只累计固定节点内部适用位移，嵌套固定后代重新仅由目标视口求解且不累计中间粘性位移

### Requirement: 粘性节点作为最近定位祖先但包含块保持未移位正常流几何

系统 SHALL 把 `Position::Sticky` 纳入 `Position::Absolute` 的最近定位祖先集合。粘性节点为其绝对定位后代提供的包含块 SHALL 始终使用该粘性节点未受粘性位移或相对偏移改写的正常流 `content_box`；包含块选择与尺寸求解 SHALL NOT 使用粘性节点最终平移后的内容盒。绝对后代 SHALL 先基于该未移位包含块完成尺寸与位置求解，再在最终视觉阶段继承适用的祖先粘性位移。

#### Scenario: 绝对后代使用未移位粘性内容盒求解
- **WHEN** 一个粘性祖先的正常流内容盒为 `(40, 30, 200, 100)`，其粘性位移使最终矩形移动 `(25, 15)`，内部绝对后代声明 `left: 25%; top: 50%; width: 50%`
- **THEN** 绝对后代以未移位的 `(40, 30, 200, 100)` 内容盒为包含块，百分比 inset 与尺寸参照 `200 x 100` 求解；最终视觉矩形再随粘性祖先平移 `(25, 15)`，包含块尺寸与绝对求解结果不因粘性位移改变

#### Scenario: 静态祖先被跳过而粘性祖先被选中
- **WHEN** 一个绝对节点位于静态中间容器内，其最近定位祖先为 `Position::Sticky`，且该粘性祖先位于另一个静态容器内
- **THEN** 绝对节点跳过静态祖先并选择该粘性节点未移位的正常流 `content_box` 作为包含块，裁剪、可见性或粘性视觉位移不改变包含块身份

### Requirement: 粘性位移遵循隐藏裁剪且粘性容器自身使用最终边框盒裁剪后代

系统 SHALL 在求得粘性最终视觉 `border_box` 后计算 `clip_rect` 与 `visible`。粘性节点 SHALL NOT 重置祖先 `Overflow::Hidden` 裁剪基准，自身及非固定后代继续受祖先最终边框盒裁剪；隐藏的粘性节点 SHALL 不裁剪自身，但用自身最终边框盒裁剪正常流、相对、绝对与粘性后代。后续 `Position::Fixed` 后代 SHALL 重置裁剪基准到目标视口。节点完全位于视口或有效裁剪区外时保留几何与树关系但 `visible = false`；显示与命中 SHALL 只消费最终几何、裁剪与 `stacking_order`。

#### Scenario: 粘性节点受祖先隐藏裁剪且不重置基准
- **WHEN** 一个 `overflow: hidden` 容器边框盒为 `(0, 0, 100, 100)`，其内部粘性节点在目标视口与父内容盒约束下产生位移并使最终边框盒部分或完全越过容器隐藏边框盒
- **THEN** 粘性节点的 `clip_rect` 仍与祖先 `(0, 0, 100, 100)` 求交，部分越界时只在交集内可见、绘制与命中，完全越界时保留最终几何但 `visible = false` 且不命中

#### Scenario: 粘性隐藏容器自身移动并裁剪后代
- **WHEN** 一个设置 `overflow: hidden` 的粘性容器产生视觉位移，其最终边框盒为 `(50, 30, 100, 80)`，其正常流与绝对后代分别位于其最终边框盒内外
- **THEN** 粘性容器自身不因自身隐藏裁剪失去可见性；容器内后代 `clip_rect` 与最终 `(50, 30, 100, 80)` 边框盒求交，越界后代不可见且不命中

#### Scenario: 粘性隐藏容器不裁剪后续固定后代
- **WHEN** 一个设置 `overflow: hidden` 的粘性容器内部包含位于其最终边框盒外但位于目标视口内的固定后代
- **THEN** 固定后代重新以目标视口为裁剪基准，逃逸该粘性隐藏祖先的裁剪，按自身最终视口几何决定可见性、绘制与命中

### Requirement: 粘性定位不自动创建层叠上下文并与 z-index 独立组合

系统 SHALL NOT 因 `Position::Sticky` 自动创建层叠上下文，也不得改变任何节点的 `z_index`、`stacking_context` 或按既有规则计算的 `stacking_order`。根节点 SHALL 继续始终创建层叠上下文，非根节点 SHALL 仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组、同值源先序和子上下文原子规则 SHALL 保持不变。粘性位移 SHALL NOT 改变源先序或排序分组；`z-index` SHALL NOT 改变粘性位移求解、合法区间、裁剪、可见性、正常流几何或树关系。粘性定位与显式整数 `z-index` 组合时，显示顺序与命中优先级 SHALL 由最终 `stacking_order` 决定，绘制矩形、裁剪与命中范围 SHALL 由最终视觉几何决定。

#### Scenario: 粘性定位不改变层叠元数据与非上下文状态
- **WHEN** 对同一含重叠父子与兄弟的视图只把部分节点改为 `Position::Sticky` 并设置 inset，不修改任何 `z-index`
- **THEN** 对应节点的 `z_index`、`stacking_context` 与 `stacking_order` 与静态定位基线逐项一致，非根粘性节点在缺省或 `Auto` 时 `stacking_context` 为 `false`，仅显式整数 `z-index` 时创建上下文

#### Scenario: 粘性节点与正负 z-index 重叠时显示与命中一致
- **WHEN** 两个最终视觉矩形重叠的粘性节点分别设置 `z-index: -1` 与 `z-index: 1`，并另有两个同值显式 `z-index` 的粘性节点按源顺序重叠
- **THEN** 显示按负整数、正常流、正整数分组与同值源先序执行，命中重叠点返回 `z-index: 1` 或同值中靠后的可见节点，且两者绘制与命中都使用粘性位移后的最终矩形与裁剪

### Requirement: 粘性边界保持有限确定、双后端一致与架构红线

系统 SHALL 对粘性 inset 换算、合法区间端点、钳制、视觉累计、padding 内缩、裁剪交集与最终几何使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。所有最终坐标、位移、矩形边界与裁剪矩形 SHALL 有限，宽度与高度 SHALL 非负，`content_box` SHALL 不越出 `border_box`；零视口、极端 inset、极大百分比、父内容盒不足、极大祖先偏移、嵌套粘性与重复布局 SHALL NOT 导致 panic、非有限几何或不确定结果。含粘性节点的场景 SHALL 生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，在既有容差内产生一致结果。工作区 SHALL NOT 引入新 crate 或第三方依赖、反向边、循环依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

#### Scenario: 极端粘性输入与嵌套累计保持有限
- **WHEN** 粘性节点使用接近或超过安全上限的正负像素/百分比 inset、极大 padding 与 min/max，位于具有极大相对或粘性偏移的多个祖先内，或运行于零尺寸视口与父内容盒小于节点的场景
- **THEN** 所有求解、累计与裁剪经中间精度与安全钳制产生有限结果，不出现 `NaN`、无穷、负尺寸或越界内容盒，区间为空时得到确定零位移且不 panic

#### Scenario: 复杂粘性视图重复布局逐项一致
- **WHEN** 对包含嵌套粘性、粘性内绝对定位、固定子树隔离、隐藏祖先裁剪、显式 `z-index` 与非有限 inset 的视图连续执行两次布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、位置、全部最终几何、裁剪、可见性、层叠顺序与显示结果逐项相同

#### Scenario: 粘性场景 CPU/GPU 双后端一致
- **WHEN** 运行包含顶部/左侧粘性位移、父内容盒约束、粘性传播、隐藏裁剪与 `z-index` 组合的垂直切片或集成渲染场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，既有缺省场景基线不回归

#### Scenario: 依赖与安全红线保持
- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑无环且组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 文档与蓝图记录粘性定位迭代边界

系统 SHALL 在实现完成后更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，记录五变体 `Position`、`sticky` 语法、粘性正常流参与、逐轴求解、父内容盒约束、嵌套传播、绝对包含块、固定隔离、裁剪与层叠规则、版本 `1.9` 和实际验证命令。文档 SHALL 明确当前仅为静态粘性基础，不包含滚动偏移、滚动容器、滚动驱动的粘性生命周期、完整 CSS sticky、`transform`/`translate`、分轴 `overflow`、`clip-path`、grid、增量布局、稳定跨修订节点身份、输入路由与焦点系统，也不得描述为完整 CSS 定位系统。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明五变体 `Position`、`style!` 的 `sticky` 语法、粘性正常流参与与最终视觉位移规则，明确滚动与完整 CSS sticky 仍未实现，版本为 `1.9`，所有测试数字、后端一致性与命令均来自实际运行结果
