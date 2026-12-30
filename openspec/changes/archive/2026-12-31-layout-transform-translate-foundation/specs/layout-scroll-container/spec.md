# layout-scroll-container Specification

## Purpose
定义 rgui 确定性滚动容器基础：扩展 `Overflow` 与 `style!` 编译期语法，公开 `ScrollOffset` 与显式滚动布局入口，按稳定 `source_path` 对 `Scroll`/`Auto` 容器施加有限、可钳制的滚动偏移，并让包含受限静态 `translate` 的最终几何统一驱动粘性求解、固定隔离、裁剪、可见性、显示列表、命中和无窗口运行时滚轮状态。

## MODIFIED Requirements

### Requirement: Overflow 扩展为四变体并保持样式级联

系统 SHALL 在 `rgui_lang` 公开 `Overflow::{Visible, Clip, Hidden, Scroll, Auto}` 并由根模块重导出，`Overflow` SHALL 支持 `Debug + Clone + Copy + PartialEq + Eq`。`Style` SHALL 保留 `overflow`、`overflow_x`、`overflow_y` 并公开 `overflow_clip_margin: Option<f32>`，缺省均为 `None`。逐轴解析、跨规则覆盖与同规则轴字段优先 SHALL 保持既有顺序，`overflow_clip_margin` SHALL 独立执行 `other.field.or(self.field)`，任何溢出简写或长属性均不得重置该边距。

#### Scenario: 从根模块构造并匹配四变体 Overflow
- **WHEN** 调用方从 `rgui_lang` 根模块导入 `Overflow`，分别构造 `Visible`、`Clip`、`Hidden`、`Scroll` 与 `Auto`，并查询 `Style::default().overflow`、`overflow_x`、`overflow_y` 与 `overflow_clip_margin`
- **THEN** 五个值可复制、比较并按公开变体匹配，默认溢出与裁剪边距均为 `None`，既有 `Visible`/`Hidden` 调用保持兼容

#### Scenario: 显式覆盖四变体而 None 保留旧值
- **WHEN** 基础样式依次设置 `overflow: Some(Overflow::Hidden)`，覆盖规则分别传入五个显式溢出变体与 `None`
- **THEN** 显式变体逐项覆盖原值，`None` 保留旧的 `Hidden`，合并不影响其他样式字段或裁剪边距

#### Scenario: 逐轴字段与简写按顺序级联
- **WHEN** 较早规则设置 `overflow_x = Scroll`、`overflow_y = Hidden` 与 `overflow_clip_margin = Some(12.0)`，较晚规则设置 `overflow = Some(Visible)`；另一轮中较晚规则只设置 `overflow_x = Auto`
- **THEN** 较晚简写重置两轴为 `Visible`，只设置 `overflow_x` 时结果为 x=`Auto`、y=`Hidden`；单条 `Style` 内轴字段始终优先于同条简写，溢出声明不重置裁剪边距

#### Scenario: 五变体与边距级联

- **WHEN** 调用方构造与匹配五个 `Overflow` 变体，并依次合并溢出简写、逐轴字段与裁剪边距
- **THEN** 五个变体可复制、比较与匹配，逐轴覆盖顺序不变，裁剪边距只由后规则的非 `None` 边距覆盖且不被溢出声明重置

### Requirement: style! 编译期接受 overflow 四个关键字

`style!` SHALL 在编译期大小写敏感地接受 `overflow`、`overflow-x` 与 `overflow-y` 的 `visible`、`clip`、`hidden`、`scroll` 与 `auto`，并接受仅含无符号有限非负裸数字或小写 `px` 后缀的 `overflow-clip-margin`。声明 SHALL 直接展开为 `Style` 字段与枚举字面量，同一规则内溢出声明按源码顺序折叠，边距重复声明保留最后一次，不得引入运行期解析。非法或畸形声明 SHALL 编译失败并给出对应属性语境诊断。

#### Scenario: 展开 scroll 与 auto 并遵循重复覆盖顺序
- **WHEN** 在 `style!` 中分别声明 `overflow: scroll`、`overflow: auto`，并在同一规则中依次声明 `visible`、`clip`、`hidden`、`scroll`、`auto` 与 `overflow-clip-margin: 6px`
- **THEN** 宏成功展开为对应的 `Some(Overflow::...)` 与 `Some(6.0)` 字面量，重复溢出声明保留最后一次 `Auto`，不生成运行期解析逻辑

#### Scenario: 畸形或未支持 overflow 声明编译失败
- **WHEN** `style!` 收到空 `overflow` 值、`overflow: SCROLL`、`overflow: Auto`、`overflow: scroll extra`、`overflow-x: CLIP`、`overflow-y: Auto`、负裁剪边距、百分比边距、指数边距、非有限边距或畸形 `overflow-clip-margin`
- **THEN** 编译失败并给出包含相应声明语境的错误，不生成可执行样式规则

#### Scenario: 轴长属性与简写按规则内顺序折叠
- **WHEN** 一条规则依次声明 `overflow: hidden`、`overflow-x: visible`，另一条规则依次声明 `overflow-x: visible`、`overflow: hidden`，第三条规则依次声明 `overflow-x: scroll`、`overflow-y: auto`
- **THEN** 第一条展开为 x=`Visible`、y=`Hidden`，第二条为两轴 `Hidden`，第三条为 x=`Scroll`、y=`Auto`；折叠结果仅由编译期声明顺序决定

#### Scenario: 五关键字与边距展开

- **WHEN** 在 `style!` 中分别声明五个溢出关键字与合法 `overflow-clip-margin`，并在同一规则内覆盖溢出轴与边距
- **THEN** 宏展开为对应 `Some(Overflow::...)` 与 `Some(f32)` 字面量，折叠结果仅由源码顺序决定

### Requirement: ScrollOffset 公开类型与确定性归一化

系统 SHALL 在 `rgui_lang` 公开 `ScrollOffset { pub x: f32, pub y: f32 }` 并由根模块重导出，结构 SHALL 支持 `Debug + Clone + Copy + PartialEq + Default`，默认值为 `(0.0, 0.0)`。每个轴 SHALL 独立按确定顺序归一化：非有限值归一化为 `0.0`，负有限值钳制为 `0.0`，正有限值先钳制到 `MAX_LAYOUT_EXTENT`，再钳制到对应容器该轴的最大滚动范围 `[0, max_scroll]`。归一化与累计 SHALL 使用 `f64` 中间精度，最终分量保持有限、非负且不超过安全上限；一个轴归一化失败或为零 SHALL NOT 阻止另一轴保持独立结果。

#### Scenario: 默认值与常规正偏移保持确定

- **WHEN** 调用方构造 `ScrollOffset::default()` 与 `ScrollOffset { x: 12.5, y: 40.0 }`，并将其用于具有足够滚动范围的容器
- **THEN** 默认值表示 `(0, 0)`，常规正偏移保留为有限的非负滚动量，可复制、比较并查询两个公开字段

#### Scenario: 非有限、负值与超范围偏移安全归一化

- **WHEN** 传入的 `ScrollOffset` 分量分别为 `NaN`、正无穷、负无穷、`-25.0`、大于 `MAX_LAYOUT_EXTENT` 的有限值，或超过容器该轴 `max_scroll`
- **THEN** 非有限值归一化为 `0.0`，负值归一化为 `0.0`，过大值被钳制到安全上限与该轴 `max_scroll` 的较小值，结果不含 `NaN`/无穷且不 panic

#### Scenario: 两轴归一化互不干扰

- **WHEN** 一个容器 x、y 最大滚动范围分别为 `[0, 30]` 与 `[0, 80]`，输入 `ScrollOffset { x: NaN, y: 50.0 }` 或 `ScrollOffset { x: 100.0, y: -10.0 }`
- **THEN** 前者得到 `(0, 50)`，后者得到 `(30, 0)`；任一轴的异常值不改变另一轴的合法有限偏移

### Requirement: compute_layout 兼容且滚动偏移使用确定性显式入口

系统 SHALL 保持 `compute_layout(view, sheet, target)` 的原签名与零滚动偏移语义，并在 `rgui_lang` 公开 `compute_layout_with_scroll_offsets(view, sheet, target, &BTreeMap<Vec<usize>, ScrollOffset>) -> LayoutTree`。滚动偏移映射 SHALL 以稳定 `source_path` 为键，并使用有序 `BTreeMap` 保证确定遍历；映射中不存在的路径、指向两轴均非 `Scroll`/`Auto` 容器的键 SHALL 被忽略，仅部分轴可滚动时 SHALL 仅归一化并应用对应轴而不 panic。相同视图、样式、目标、偏移映射的重复计算 SHALL 产生逐项一致的布局树。

#### Scenario: 空偏移显式入口与 compute_layout 逐项一致

- **WHEN** 分别对同一视图、样式与目标调用 `compute_layout` 与传入空 `BTreeMap` 的 `compute_layout_with_scroll_offsets`
- **THEN** 两个 `LayoutTree` 的节点数量、标识、几何、裁剪、可见性、滚动最终位置与层叠顺序完全一致

#### Scenario: 按 source_path 选择容器且忽略未知键

- **WHEN** 映射同时包含一个实际 `Scroll` 容器的 `source_path`、一个不存在路径、一个 `Hidden` 容器路径与一个 `Visible` 容器路径
- **THEN** 只有 `Scroll` 容器应用对应偏移，未知路径与非可滚动容器不改变布局，其余场景保持零偏移结果且重复调用顺序一致

#### Scenario: 部分轴可滚动键按轴生效

- **WHEN** 映射为 x=`Visible`、y=`Scroll` 容器传入 `ScrollOffset { x: 40.0, y: 50.0 }`，并通过另一键向两轴均 `Hidden` 容器传入非零偏移
- **THEN** 前者仅 y 轴应用钳制后的偏移并使 x 轴保持零，后者两轴均忽略该键；未知路径与非滚动路径不影响其他容器

### Requirement: Hidden、Scroll 与 Auto 的滚动容器语义和范围

每个轴独立解析后，`Scroll` 与 `Auto` SHALL 作为可滚动容器按既有确定性算法计算最大滚动范围与钳制偏移。`Clip` 与 `Hidden` 的最大滚动范围 SHALL 恒为 `0` 且不得施加滚动偏移，其中 `Clip` SHALL NOT 建立滚动容器身份，SHALL NOT 参与滚动范围计算、粘性同轴滚动参考、运行时滚轮祖先选择或 `source_path` 滚动键保留。`Visible` 轴不裁剪且不滚动。节点的任一轴溢出 SHALL NOT 裁剪或移动节点自身。

#### Scenario: Visible、Hidden、Scroll 与 Auto 的裁剪和滚动差异
- **WHEN** 五个容器具有相同尺寸与越界正常流子节点，分别设置 `overflow: visible`、`clip`、`hidden`、`scroll` 与 `auto`，并向可滚动或非可滚动的容器传入相同的正偏移
- **THEN** `Visible` 与 `Hidden` 忽略偏移；`Clip` 仅按边框盒裁剪后代且不滚动；`Hidden` 仅按边框盒裁剪后代；`Scroll` 与 `Auto` 平移后代并按同一最终边框盒裁剪，容器自身在所有模式中都不被自己的溢出裁剪

#### Scenario: 滚动范围由正常流基础几何确定并钳制偏移
- **WHEN** 一个 `Scroll` 容器正常流内容在主轴超出容器边框盒 `120` 像素，同时含一个 `Relative` 偏移祖先、一个视觉偏移粘性后代、一个超出更远的绝对定位后代与一个固定子树
- **THEN** `max_scroll` 为 `120` 像素，只由正常流后代未移位基础几何决定；相对/粘性视觉偏移、绝对脱离正常流子树与固定子树不扩大范围，偏移大于 `120` 时被钳制到 `120`

#### Scenario: 空范围或非滚动容器保持零偏移
- **WHEN** 一个 `Scroll`/`Auto` 容器没有正常流后代、所有后代都位于容器内或目标视口为零尺寸，另一个 `Clip` 与一个 `Hidden` 容器接收正偏移
- **THEN** 所有可滚动容器 `max_scroll` 为零，最终几何与零偏移基线一致；`Clip` 与 `Hidden` 容器不产生滚动平移

#### Scenario: 两轴拥有独立模式与独立滚动范围
- **WHEN** 容器设置 `overflow_x: Visible`、`overflow_y: Scroll`，正常流后代在 x 超出 `150`、在 y 超出 `80`，输入 `ScrollOffset { x: 90.0, y: 200.0 }`
- **THEN** x 轴 `max_scroll = 0` 且不裁剪不滚动，y 轴 `max_scroll = 80` 并钳制到 `80`，后代仅沿 y 轴平移，x 轴位置保持基础几何

#### Scenario: Clip 与 Hidden 不滚动

- **WHEN** 容器只设置 `Clip` 或 `Hidden`，程序化提供非零滚动偏移并查询最大滚动范围
- **THEN** 对应轴最大范围为零，偏移归一化为零，内容不产生滚动平移，容器自身不被自身裁剪

#### Scenario: 只有 Scroll 与 Auto 保留滚动身份

- **WHEN** 同一容器分别将某轴设为 `Scroll`、`Auto`、`Clip` 与 `Hidden`，并查询范围、滚轮目标、同步保留条件与粘性同轴参考
- **THEN** 只有 `Scroll` 与 `Auto` 轴被识别为可滚动容器，`Clip` 与 `Hidden` 均被排除

### Requirement: 滚动偏移仅进入最终几何并保持布局不变量

逐轴滚动偏移 SHALL 只进入最终视觉几何阶段，并 SHALL NOT 改变正常流布局输入、节点正常流尺寸、父容器尺寸、兄弟正常流位置、`children` 源顺序、直接父子关系、`source_path`、节点身份、`stacking_order`、相对/绝对/固定/粘性基础求解结果或绝对定位包含块。`Scroll`/`Auto` 容器自身 SHALL NOT 因自身偏移移动，其正常流、相对、绝对与粘性后代 SHALL 在各可滚动轴上平移对应内容；嵌套滚动容器的偏移 SHALL 逐轴逐层累计。偏移增加时内容 SHALL 向对应负轴方向移动；不可滚动轴的偏移 SHALL 保持零。受限 `translate` SHALL NOT 改变容器滚动身份、正常流范围、滚动偏移或粘性求解输入；最终视觉累计 SHALL 按祖先滚动、相对位移、粘性视觉位移、祖先与自身 `translate` 的顺序组合。相同输入连续布局 SHALL 得到逐项一致的最终几何。

#### Scenario: 非零滚动不改变正常流与源树不变量

- **WHEN** 对同一含正常流、相对、绝对与粘性子节点的视图分别以零偏移和 `(25, 40)` 滚动偏移执行布局
- **THEN** 两次布局的节点数量、ID、父子关系、`children`、`source_path`、正常流尺寸、兄弟正常流位置、绝对包含块与 `stacking_order` 逐项相同，只有滚动容器适用后代的最终几何平移 `(-25, -40)` 并参与后续相对/粘性累计

#### Scenario: 嵌套滚动偏移累计且容器自身不移动

- **WHEN** 外层滚动容器偏移 `(10, 20)`，其内部正常流子容器再偏移 `(5, 7)`，并包含一个正常流后代与一个固定后代
- **THEN** 内层容器自身最终矩形只累计外层 `(-10, -20)` 平移而不受自身偏移影响；其正常流后代累计 `(-15, -27)`；外层固定后代不继承外层或内层滚动平移

#### Scenario: 部分轴滚动只累计该轴

- **WHEN** 外层容器 x=`Scroll`、y=`Visible` 且偏移 `(10, 20)`，内层容器 x=`Visible`、y=`Scroll` 且偏移 `(5, 7)`
- **THEN** 外层偏移仅作用于 x 轴，内层自身只累计外层 x 平移 `(-10, 0)`；内层正常流后代累计 `(-10, -7)`，两轴偏移不会互串

#### Scenario: translate 不改变滚动范围、身份与偏移并进入最终累计
- **WHEN** 外层 x=`Scroll`、y=`Clip` 容器与内层 y=`Auto` 容器均持有非零滚动偏移，其普通后代分别带有祖先与自身受限 `translate`，再以零平移场景对照
- **THEN** 平移不改变任一容器的滚动身份、正常流范围、粘性输入或钳制后偏移；最终边框盒按滚动、相对、粘性、祖先与自身 `translate` 顺序累计，裁剪、显示列表与命中均消费该最终几何

### Requirement: 滚动容器内粘性定位按滚动后几何求解

粘性节点在每个轴 SHALL 只选择祖先链上最近且该轴为 `Scroll` 或 `Auto` 的节点作为同轴滚动参考。`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 成为可滚动参考。粘性位移 SHALL 基于滚动后基础几何、对应约束视口与父节点正常流内容盒求解，不回写正常流或包含块。祖先 `Clip` 与裁剪边距 SHALL 只约束最终有效裁剪，不进入滚动范围或粘性求解输入。受限 `translate` SHALL NOT 改变粘性参考祖先、阈值、视口、父内容盒约束或求解输入，并 SHALL 在粘性视觉位移之后累计进入最终几何。

#### Scenario: 滚动后粘性节点停留在滚动容器可见边界
- **WHEN** 一个高 `300` 的 `Scroll` 容器滚动偏移为 `120`，其内部位于正常流 `y = 180` 的粘性子节点声明 `top: 10px`，且父内容盒足以容纳
- **THEN** 粘性求解基于滚动后的正常流几何与容器滚动后视口，节点最终视觉位置停在容器顶部 `10` 像素约束内，正常流占位、父尺寸和兄弟位置不变，最终几何同时体现 `-120` 滚动平移与本地粘性位移

#### Scenario: 父内容盒约束与滚动容器裁剪共同生效
- **WHEN** 滚动容器内粘性节点的父节点滚动后内容盒高度小于粘性节点或限制其移动范围，另一粘性节点因滚动移出容器最终边框盒
- **THEN** 前者合法区间为空或以滚动后父内容盒为边界得到确定位移，后者保留最终几何但受滚动容器最终边框盒裁剪，交集外不可见且不可命中

#### Scenario: 无滚动容器时静态粘性基线不回归
- **WHEN** 对既有零滚动粘性基线以 `compute_layout` 或空偏移显式入口布局
- **THEN** 目标视口、未滚动正常流几何、父内容盒约束、嵌套传播与最终几何与既有基线逐项一致

#### Scenario: 粘性两轴参考不同滚动祖先
- **WHEN** 路径上祖先 A 仅 x 轴为 `Scroll`，祖先 B 仅 y 轴为 `Auto` 且位于 A 内部，粘性节点声明双轴 inset，A 与 B 分别有非零滚动偏移
- **THEN** x 轴粘性约束参考 A 的滚动后视口与对应滚动后父内容盒，y 轴参考 B 的滚动后视口与对应滚动后父内容盒；任一轴未找到可滚动祖先时该轴使用目标视口与零滚动

#### Scenario: Clip 祖先不作为粘性滚动参考

- **WHEN** 粘性节点位于只有 `Clip` 与 `Hidden` 祖先的路径中，再与存在外层 `Scroll`/`Auto` 祖先的场景对照
- **THEN** `Clip` 与 `Hidden` 都不提供滚动参考，只有 `Scroll`/`Auto` 参与对应轴滚动后几何求解，粘性节点仍可被祖先 `Clip` 与扩展区间裁剪

#### Scenario: translate 不改变粘性求解并叠加在粘性位移之后
- **WHEN** 同一滚动容器与粘性后代分别使用零平移、自身 `translate` 与祖先 `translate` 执行布局
- **THEN** 三种布局的滚动范围、偏移、粘性参考、阈值、父内容盒约束与本地粘性位移逐项相同；最终视觉位置在滚动与粘性位移之后叠加祖先与自身平移，显示与命中使用同一最终几何

### Requirement: 固定节点及固定子树隔离祖先滚动

固定节点及其固定子树 SHALL 隔离固定节点之上的祖先两轴滚动、相对与粘性视觉位移及祖先受限 `translate`，并 SHALL 同时隔离祖先的 `Clip`、`Hidden`、`Scroll`、`Auto` 裁剪及 `overflow-clip-margin`。进入固定节点时祖先累计视觉位移与两轴裁剪基准 SHALL 重置，恢复目标视口基准，同时保留固定节点自身的受限 `translate` 与逐轴溢出；其内部非固定后代继续受固定节点自身平移、裁剪与溢出约束，后续嵌套固定节点再次重置祖先累计平移、滚动、相对、粘性、继承裁剪与扩展区间。

#### Scenario: 固定节点不受滚动容器与滚动内容影响
- **WHEN** 一个滚动偏移为 `(40, 80)` 且带受限 `translate` 的容器内部包含视口固定节点及其相对、绝对与粘性后代，固定节点自身也带受限 `translate`
- **THEN** 固定节点及其固定子树不累计祖先 `(-40, -80)` 滚动平移或祖先 `translate`，仅保留自身 `translate`；固定节点不作为滚动容器的裁剪后代，内部相对/绝对/粘性后代只按固定子树本地规则求解

#### Scenario: 固定子树内部自有滚动容器独立工作
- **WHEN** 固定节点内部包含一个带越界正常流子节点的 `Scroll` 容器，并为该内部容器指定正偏移，同时外层普通滚动容器也有非零偏移
- **THEN** 固定节点逃逸外层滚动，内部 `Scroll` 容器仍按自身正常流范围钳制并平移其内部后代，两层滚动互不串扰

#### Scenario: 固定边界同时重置两轴并保留自身逐轴溢出
- **WHEN** 外层容器仅 x 轴可滚动且偏移 `(25, 0)` 并带有受限 `translate`，其内部固定节点自身带受限 `translate`、设置 `overflow_x: hidden`、`overflow_y: visible`，并含 x、y 两轴均越界的正常流后代及另一个固定后代
- **THEN** 固定节点及其固定子树不累计祖先 x 偏移或祖先平移且裁剪基准恢复目标视口两轴范围；固定节点自身平移仍进入其最终边框盒与裁剪起点，正常流后代仅在 x 轴被固定节点裁剪，y 轴保持视口区间，嵌套固定后代再次重置两轴与继承平移

#### Scenario: 固定子树逃逸祖先 Scroll 与 Clip

- **WHEN** 具有 `Scroll`、`Clip`、混合轴裁剪、裁剪边距与受限 `translate` 的祖先包含带自身 `translate` 的固定节点，固定节点位于祖先裁剪区和滚动内容区外但在目标视口内
- **THEN** 固定节点及其固定子树不累计祖先滚动或平移、不继承祖先裁剪或边距，保留自身平移并以目标视口裁剪，固定节点内部自有 `Clip`、滚动容器与嵌套固定规则仍独立生效

### Requirement: 调度最终几何统一驱动滚动后的裁剪、显示与命中

布局树 SHALL 在最终视觉阶段按祖先滚动、相对位移、粘性视觉位移、祖先与自身受限 `translate` 的顺序累计最终视觉位移，并按轴应用 `Clip` 与 `Hidden` 的静态裁剪、仅对 `Clip` 轴扩展归一化裁剪边距、与其他祖先及目标视口求交。最终边框盒 SHALL 包含上述受限 `translate` 与视觉位移，`clip_rect` SHALL 为唯一公开裁剪几何。`display_list` 与 `hit_test` SHALL 只消费最终视觉 `border_box`、`clip_rect`、`visible` 与 `stacking_order`，不得重新解析样式或 `Clip`、重新计算 `translate`/粘性、重新扩展边距或再次计算滚动。

#### Scenario: 部分与完全滚出容器的后代裁剪一致
- **WHEN** 可滚动容器最终边框盒为 `(0, 0, 100, 100)`，一个正常流后代滚动后部分位于容器内，另一个完全滚到容器外但仍在目标视口内
- **THEN** 部分后代保留完整最终边框盒但 `clip_rect` 被限制到容器最终边框盒，只在交集内绘制与命中；完全在外的后代保留几何但 `visible = false`，不生成命令且不命中

#### Scenario: 显示列表与命中共享滚动后最终几何
- **WHEN** 对含嵌套滚动、滚动中粘性、受限 `translate`、相对偏移、绝对定位、固定逃逸、`Clip` 边距与重叠 `z-index` 节点的同一布局树调用 `display_list` 与 `hit_test`
- **THEN** 每个可见节点对应命令的矩形等于包含平移后的最终 `border_box`、裁剪等于最终 `clip_rect`，命中仅检查可见节点并沿最终 `stacking_order` 降序返回最上层节点

#### Scenario: 单轴滚动裁剪另一轴保持视口
- **WHEN** 容器设置 `overflow_x: Scroll`、`overflow_y: Visible`，其后代因 x 滚动平移后部分位于容器 x 范围外，同时 y 轴超出容器底部但仍在目标视口内
- **THEN** 最终 `clip_rect` 仅把 x 区间收窄到容器最终边框盒，保留 y 轴的视口区间；后代的显示命令与命中均使用同一矩形，x 外区域不可命中而 y 区域不因容器被误裁

#### Scenario: 滚动、静态裁剪与边距共同调度

- **WHEN** 对包含 `Scroll`、`Auto`、`Clip`、`Hidden`、裁剪边距、受限 `translate`、粘性、固定逃逸与嵌套容器的视图执行显式滚动布局，再调用 `display_list` 与 `hit_test`
- **THEN** 可见节点命令矩形等于包含平移后的最终 `border_box`，命令裁剪等于节点 `clip_rect`，命中只在最终边框盒与 `clip_rect` 交集内发生，平移移出裁剪或空交集的节点无命令且不可命中

### Requirement: 滚动布局保持有限确定、双后端一致与架构红线

系统 SHALL 对滚动范围、偏移归一化、嵌套累计、`Clip` 区间两端扩展、边距归一化、受限 `translate` 归一化与累计、裁剪交集和最终几何使用有限、确定且无 panic 的算法。非有限或负裁剪边距 SHALL 归一化为 `0.0`，正有限值 SHALL 钳制到 `MAX_LAYOUT_EXTENT`；程序化 `Transform::Translate` 的 `NaN` 与正负无穷 SHALL 按既有 `normalize_signed` 规则归零，有限极值 SHALL 钳制到 `±MAX_LAYOUT_EXTENT`；中间运算使用 `f64`，公开坐标有限且 `-0.0` 归零，公开宽高非负且 `content_box` 不越出 `border_box`。既有五变体兼容语义、缺省样式与零偏移零平移基线 SHALL 保持兼容，含 `Clip`、边距与受限 `translate` 的布局 SHALL 生成单一 `DisplayList` 供 CPU/GPU 在既有容差内一致消费。工作区 SHALL 保持向下无环依赖，不引入新 crate、`unsafe`、动态解释器、JIT 或 tracing GC。

#### Scenario: 极端滚动输入与嵌套组合保持有限
- **WHEN** 对包含零视口、极大正负/非有限 `ScrollOffset`、受限/非有限 `translate`、嵌套 `Scroll` 容器、滚动中粘性、固定逃逸、`Clip` 边距、隐藏裁剪与极大 padding/min/max 的视图执行布局
- **THEN** 每个偏移与平移经归一化、范围钳制与累计处理，所有最终坐标、矩形、粘性和裁剪结果有限且不 panic，宽高非负，`content_box` 不越出 `border_box`，空范围得到确定零偏移

#### Scenario: 复杂滚动视图重复布局逐项一致
- **WHEN** 对包含多层滚动、受限 `translate`、相对/绝对/粘性/固定节点、显式 `z-index`、`Clip` 与边距、隐藏/滚动裁剪与非有限偏移键的同一视图连续执行两次显式滚动布局
- **THEN** 两次布局的节点数量、ID、关系、来源路径、正常流与最终几何、平移、裁剪、可见性、层叠顺序与显示命令逐项相同

#### Scenario: 滚动场景 CPU/GPU 双后端一致且依赖红线保持
- **WHEN** 运行包含正常流滚动、嵌套滚动、滚动中粘性、受限 `translate`、固定逃逸、`Clip` 与裁剪边距、裁剪与 `z-index` 组合的垂直切片或集成场景，并分别使用 CPU 与 GPU 后端，同时执行依赖/源码静态检查
- **THEN** 两个后端消费同一显示列表并在既有容差内产生一致的矩形、裁剪与像素结果，既有缺省基线不回归；依赖拓扑无环、组件直接依赖集合未扩张且源码无 `unsafe`、动态解释器、JIT 或 GC 依赖

#### Scenario: 混合轴极端场景确定且双后端一致
- **WHEN** 对 x/y 使用不同溢出模式、独立范围、非有限分量、受限 `translate`、嵌套逐轴滚动与 `Clip` 边距的视图连续布局两次，并分别用 CPU 与 GPU 渲染
- **THEN** 所有节点、偏移、平移、裁剪、可见性与显示命令两次逐项一致且有限；两后端消费同一显示列表并在既有容差内结果一致，五变体兼容基线与零平移基线不回归

#### Scenario: 极端滚动与 Clip 边距有限确定

- **WHEN** 对含零视口、极端或非有限偏移、受限/非有限 `translate`、五变体混合轴、嵌套 `Clip` 与极大裁剪边距、粘性和固定子树的视图连续执行两次布局
- **THEN** 两次结果逐项相同，所有公开数值有限且无 panic，空交集归一化为空裁剪

#### Scenario: 滚动与 Clip 场景双后端一致

- **WHEN** 分别使用 CPU 与 GPU 后端渲染含滚动、受限 `translate`、嵌套 `Clip`、裁剪边距、粘性与固定隔离的同一显示列表
- **THEN** 两后端在既有容差内产生一致的矩形、裁剪与像素结果，五变体与零平移滚动基线不回归

### Requirement: 交互运行时滚轮事件按 source_path 更新滚动并跨同步保持

`InteractionRuntime` 的 `Wheel` 处理 SHALL 仅在每个轴沿父链选择最近且该轴为 `Scroll` 或 `Auto` 的容器，`Clip`、`Hidden` 与 `Visible` 轴 SHALL NOT 成为滚轮目标。有效输入 SHALL 按稳定 `source_path` 累加、归一化并钳制对应轴偏移，再以显式滚动布局入口重算最终几何。一个轴无滚动祖先不得阻止另一轴更新。`Wheel` SHALL 始终返回空消息且不改变焦点、点击状态或按下次态。`sync` SHALL 仅保留新视图中至少一轴仍为 `Scroll`/`Auto` 的 `source_path` 键，节点改为仅 `Clip`、`Hidden` 与 `Visible` 或消失时 SHALL 移除该键。

#### Scenario: 滚轮命中后代滚动最近可滚动容器并更新布局
- **WHEN** 当前布局包含可滚动容器及其内部正常流子节点，向子节点最终矩形内派发有限 `Wheel { delta: (0, 30) }`，再向容器自身派发另一有限 `Wheel`
- **THEN** 两次事件均找到最近 `Scroll`/`Auto` 容器，按源路径累加并钳制偏移，`layout()` 反映滚动后的最终几何，`dispatch` 返回空消息，焦点与点击状态不因滚轮改变

#### Scenario: 非有限滚轮、无命中或无滚动祖先安全无效
- **WHEN** 派发含 `NaN`/无穷 `position` 或 `delta` 的 `Wheel`，向视口空白处派发有限 `Wheel`，或向路径上只有 `Clip`/`Hidden`/`Visible` 或没有任何 `Scroll`/`Auto` 祖先的节点派发有限 `Wheel`
- **THEN** 每次返回空消息，滚动偏移表、当前布局、焦点与按下次态保持不变，不 panic 也不命中任意节点

#### Scenario: sync 保留仍存在滚动键并清除消失键
- **WHEN** 运行时先对两个可滚动容器累计偏移，然后调用 `sync`：一个容器仍存在且仍可滚动，第二个被移除或改为 `Hidden`/`Clip`
- **THEN** 保留键在同步后继续按新视图范围与当前偏移重算布局，已消失或不再可滚动的键由滚动状态中移除，不沿用旧布局节点身份，且同步本身不产生消息

#### Scenario: 两轴滚轮分别选择不同祖先并保留按下状态
- **WHEN** 目标父链上祖先 A 仅 x 可滚动、祖先 B 仅 y 可滚动，运行时当前有按下的指针状态与焦点节点，派发有限 `Wheel { delta: (12, 30) }`
- **THEN** x 增量更新 A 的 `source_path` 偏移，y 增量更新 B 的 `source_path` 偏移，两者按各自轴钳制并反映到布局；返回空消息，焦点与按下次态保持不变

#### Scenario: sync 保留任一轴仍可滚动的键
- **WHEN** 同步后容器保持 x=`Hidden`、y=`Scroll`，另一容器两轴均为 `Clip`/`Visible` 或从视图消失
- **THEN** 前者键保留且 x 偏移归零、y 偏移按新范围钳制；后者键被移除，同步不产生消息

#### Scenario: Clip 路径滚轮安全无副作用

- **WHEN** 目标父链上只有 `Clip`、`Hidden` 与 `Visible` 节点，派发有限 `Wheel`
- **THEN** 返回空消息，滚动状态、布局、焦点与按下次态保持不变，不 panic

#### Scenario: sync 清理改为仅 Clip 的滚动键

- **WHEN** 运行时先前保存可滚动容器的 `source_path` 偏移，同步后该容器只剩 `Clip`、`Hidden` 与 `Visible`，另一容器至少一轴仍为 `Scroll`/`Auto`
- **THEN** 前者键被移除，后者键保留并按新范围逐轴重新钳制，不可滚动轴归零，同步不产生消息

### Requirement: 文档与验证证据记录滚动容器迭代边界

实现完成后，系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与成熟度/版本表、`docs/verification.md`，准确记录五变体 `Overflow`、`Clip` 静态非滚动身份、`overflow-clip-margin` 基础子集、仅 `Scroll`/`Auto` 可滚动、逐轴粘性与固定隔离、受限静态 `translate` 的最终视觉累计与裁剪命中共用、运行时滚轮与同步规则、版本 `1.13`、实际验证命令与结果。文档 SHALL NOT 再把 `overflow: clip` 或受限静态 `transform: translate(...)` 描述为未实现或把本轮描述为完整 CSS 滚动系统，并继续明确滚动条、惯性/吸附、滚动事件、完整 CSS scroll coupling、完整 CSS `transform`（旋转、缩放、倾斜、transform-origin、多函数 transform list、百分比/calc、完整 transform 包含块与层叠上下文）、grid 与增量布局等非目标。

#### Scenario: 文档能力与真实证据一致
- **WHEN** 本轮实现完成后核对语言、几何、架构、蓝图、成熟度、版本和验证文档
- **THEN** 文档一致说明滚动容器基础与 `Clip` 静态裁剪、裁剪边距、程序化偏移、逐轴滚轮、受限静态 `translate` 的最终几何累计与固定隔离、最终裁剪/命中共用契约，明确滚动条、惯性/吸附、滚动事件、完整 CSS 滚动包含块、完整 CSS `transform`、grid、增量布局与稳定跨修订节点身份仍未实现，版本为 `1.13`，所有测试数字、双后端结果和命令均来自实际运行结果

#### Scenario: 滚动文档与真实证据一致

- **WHEN** 实现完成后核对语言、几何、架构、蓝图、成熟度、版本与验证文档
- **THEN** 文档一致说明 `Clip` 与裁剪边距不建立滚动容器、滚轮与同步只接受 `Scroll`/`Auto`、受限 `translate` 不改写滚动且进入最终裁剪与命中、固定逃逸及版本 `1.13`，所有测试数字、双后端结果与命令均来自实际运行结果
