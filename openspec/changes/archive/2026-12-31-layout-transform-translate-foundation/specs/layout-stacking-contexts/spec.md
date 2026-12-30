# layout-stacking-contexts Specification

## Purpose
定义静态 `z-index` 与层叠上下文基础：公开 `ZIndex` 类型与 `Style.z_index` 级联，扩展 `style!` 编译期语法，明确根与显式整数节点创建层叠上下文、受限静态 `translate` 不创建上下文且不改变层叠或树关系、上下文内负/正常/正三组稳定排序、子上下文原子性与不逃逸、`LayoutNode` 可查询元数据，以及显示列表与命中测试共享最终 `stacking_order` 与最终视觉几何的契约。

## MODIFIED Requirements

### Requirement: ZIndex 类型与 Style 字段公开并逐字段级联

系统 SHALL 在 `rgui_lang` 公开 `ZIndex::{Auto, Integer(i32)}` 并由根模块重导出，`ZIndex` SHALL 支持 `Debug`、`Clone`、`Copy`、`PartialEq` 与 `Eq`。`Style` SHALL 新增 `z_index: Option<ZIndex>` 且缺省为 `None`，并继续保持 `Default + Clone + PartialEq`；`Style::apply_over` SHALL 使用 `other.z_index.or(self.z_index)` 逐字段覆盖。

#### Scenario: 从根模块构造与匹配 ZIndex

- **WHEN** 调用方从 `rgui_lang` 根模块导入 `ZIndex`，并构造 `ZIndex::Auto`、`ZIndex::Integer(-1)`、`ZIndex::Integer(0)`、`ZIndex::Integer(1)` 及 `i32::MIN`/`i32::MAX`
- **THEN** 所有值可复制、比较并按公开变体匹配，`Style::default().z_index` 为 `None`

#### Scenario: 显式 Auto 与 Integer 覆盖而 None 保留旧值

- **WHEN** 基础样式设置 `z_index: Some(ZIndex::Integer(3))`，覆盖规则分别设置 `Some(ZIndex::Auto)`、`Some(ZIndex::Integer(-2))` 与 `None`，再反向以 `Some(ZIndex::Integer(5))` 覆盖基础 `Some(ZIndex::Auto)`
- **THEN** 显式 `Auto` 合并为 `Some(ZIndex::Auto)`，显式整数合并为对应 `Some(ZIndex::Integer(_))`，`None` 保留原值，且级联不改变其他样式字段

### Requirement: style! 编译期接受 z-index auto 与有符号整数

`style!` SHALL 在编译期接受 `z-index: auto` 与十进制有符号整数，分别展开为 `Some(rgui_lang::ZIndex::Auto)` 与 `Some(rgui_lang::ZIndex::Integer(_))`。整数 SHALL 允许可选的前导 `+` 或 `-`，后接一个或多个 ASCII 十进制数字，并完整落在 `i32` 范围内；`+0` 与 `-0` SHALL 归一化为 `ZIndex::Integer(0)`，允许前导零。同规则内重复声明 SHALL 以最后一次为准。宏 SHALL 直接展开公开枚举字面量，不得引入运行期解析。

#### Scenario: 展开合法 z-index 声明

- **WHEN** 在 `style!` 中分别声明 `z-index: auto`、`z-index: -1`、`z-index: 0`、`z-index: +10`、`z-index: -0`、`z-index: 007`、`z-index: -2147483648` 与 `z-index: 2147483647`，并在同一规则中连续声明两个合法值
- **THEN** 宏成功展开为对应的 `Some(ZIndex::...)` 字面量，`+0` 与 `-0` 展开为 `Integer(0)`，重复声明以最后一次为准

#### Scenario: 非法 z-index 值编译失败

- **WHEN** `style!` 收到 `z-index:`、`z-index: `、`z-index: 1.5`、`z-index: 1e2`、`z-index: 1px`、`z-index: 10%`、`z-index: 0x10`、`z-index: 1_000`、`z-index: + 1`、`z-index: AUTO`、`z-index: none`、`z-index: initial`、`z-index: inherit`、`z-index: unset`、`z-index: 2147483648` 或 `z-index: -2147483649` 之一
- **THEN** 编译失败并给出包含 `z-index` 语境的声明错误，不生成可执行样式规则

### Requirement: 根节点与显式整数节点建立层叠上下文

根节点 SHALL 始终建立根层叠上下文，且根节点的 `z-index` SHALL NOT 参与父级排序或向上逃逸。非根节点 SHALL 当且仅当其归一化 `z_index` 为 `ZIndex::Integer(_)` 时建立独立层叠上下文；负整数、`0` 与正整数均创建上下文，`ZIndex::Auto` 与缺省值不创建。`Position::Fixed` 与 `Position::Sticky` SHALL NOT 自动创建层叠上下文，也不得改变该判定；非根固定或粘性节点仅在其 `z_index` 为显式整数时创建上下文，使用缺省或 `ZIndex::Auto` 时 `stacking_context` 为 `false`，根节点即使为 `Position::Fixed`、`Position::Sticky` 或两者以外的定位仍因根身份令 `stacking_context` 为 `true`。受限 `Style.transform`（本轮仅支持 `Transform::Translate`）SHALL NOT 自动创建层叠上下文，也不得改写上述根身份或整数判定。`LayoutNode` SHALL 公开归一化后的 `pub z_index: ZIndex` 与 `pub stacking_context: bool`，其中根节点 `stacking_context` 恒为 `true`，非根节点等于其 `z_index` 是否为显式整数。

#### Scenario: 根节点始终为上下文且自身值不改变排序

- **WHEN** 根节点分别使用缺省 `z-index`、`z-index: auto`、`z-index: -10` 与 `z-index: 10`，其子节点均未设置显式整数，并分别测试静态根节点、`position: fixed` 根节点与 `position: sticky` 根节点
- **THEN** 所有布局的根节点 `stacking_context` 均为 `true` 且 `z_index` 保留对应归一化值，子节点顺序与缺省情况完全一致，固定或粘性根节点不因定位额外改变上下文规则

#### Scenario: 非根显式整数创建上下文而 Auto 不创建

- **WHEN** 根节点下的节点分别使用 `z-index: auto`、缺省值、`z-index: -1`、`z-index: 0` 与 `z-index: 1`，并分别覆盖静态、相对、绝对、固定与粘性定位
- **THEN** 所有缺省或 `Auto` 节点 `stacking_context` 为 `false` 且 `z_index == ZIndex::Auto`，所有显式整数节点 `stacking_context` 为 `true` 且 `z_index` 为对应的 `Integer` 值，`Position::Fixed` 与 `Position::Sticky` 不改变这一对应关系

#### Scenario: 固定定位不自动建立层叠上下文

- **WHEN** 根节点下同一父节点的两个固定子节点分别使用缺省 `z-index` 与显式 `z-index: auto`，另有第三个固定子节点使用 `z-index: 0`
- **THEN** 前两个固定子节点的 `stacking_context` 均为 `false` 且 `z_index == ZIndex::Auto`，第三个固定子节点的 `stacking_context` 为 `true` 且 `z_index == ZIndex::Integer(0)`

#### Scenario: 极值整数与不可见节点保留确定元数据

- **WHEN** 程序化样式为正常流、相对、绝对、固定或粘性节点设置 `ZIndex::Integer(i32::MIN)` 或 `ZIndex::Integer(i32::MAX)`，并将节点置于隐藏祖先裁剪之外或移出目标视口
- **THEN** 布局不 panic，节点保留对应 `z_index`、`stacking_context = true` 与确定排序位置，只因 `visible = false` 不进入显示列表和命中结果

#### Scenario: 粘性定位不自动创建层叠上下文并与显式 z-index 独立组合

- **WHEN** 同一父节点下包含多个设置非零粘性 inset 的 `Position::Sticky` 子节点，分别使用缺省 `z-index`、`z-index: auto`、`z-index: -1`、`z-index: 0` 与 `z-index: 1`
- **THEN** 缺省与 `Auto` 粘性节点的 `stacking_context` 为 `false`、`z_index` 为 `Auto`，显式整数粘性节点的 `stacking_context` 为 `true`、`z_index` 保留对应整数；粘性求解产生的最终视觉位移不改变上述元数据，两者按独立规则组合

#### Scenario: 受限 translate 不自动创建层叠上下文
- **WHEN** 根节点下的静态、相对、绝对、固定与粘性节点分别设置缺省 `z-index`、`z-index: auto` 与显式整数，并分别声明非零受限 `transform: translate(...)`
- **THEN** 缺省与 `Auto` 非根节点仍保持 `stacking_context = false`，显式整数节点仍保持 `stacking_context = true` 且 `z_index` 保持对应整数，根节点始终为上下文；受限平移不改变任何上下文判定或 `z_index`

### Requirement: 层叠上下文内部按负、正常、正三组稳定排序

系统 SHALL 使用布局树的根先序作为唯一稳定先序基准：根节点优先，随后按源子节点顺序递归遍历完整子树；flex `order` 的视觉定位 SHALL NOT 改变该先序。对每个层叠上下文 `C`，系统 SHALL 只把最近祖先层叠上下文为 `C` 的后代纳入 `C` 的排序成员；显式整数节点作为原子子上下文加入且不向内为 `C` 收集，`Auto` 节点自身加入且继续向内收集。`C` 的输出顺序 SHALL 为：上下文节点自身 → 负数组 → 正常流组 → 正数组。负数组 SHALL 按 `z-index` 升序、同值按节点先序；正数组 SHALL 按 `z-index` 升序、同值按节点先序；正常流组由 `Auto` 节点与 `Integer(0)` 子上下文组成，SHALL 统一按节点先序。定位类型（包括 `Position::Sticky`）和其最终视觉位移 SHALL NOT 改变上述分组、顺序或同值决胜规则。

#### Scenario: 负正常正三组按固定次序排列

- **WHEN** 同一层叠上下文包含重叠的 `Integer(-1)`、`Auto`、`Integer(0)` 与 `Integer(1)` 成员，其中包括产生非零粘性位移的节点，且节点先序与组次序冲突
- **THEN** 最终 `stacking_order` 严格满足负数组小于正常流组、正常流组小于正数组，负数和正数内部按数值升序排列，粘性位移不改变分组

#### Scenario: 相同 z-index 与正常流按先序决胜

- **WHEN** 上下文内存在两个 `Integer(2)`、两个 `Integer(-2)` 以及交错排列的多个 `Auto` 与 `Integer(0)` 成员，其中部分为粘性节点且视觉位置受粘性位移改变
- **THEN** 同值负/正子上下文按节点先序递增，`Auto` 与 `Integer(0)` 在正常流组中统一按节点先序递增，不因变体不同、粘性位移或视觉位置而额外分层

#### Scenario: 上下文节点自身先于其负整数后代

- **WHEN** 一个显式整数层叠上下文自身包含 `Integer(-100)` 后代，且该上下文作为另一上下文的子上下文参与排序
- **THEN** 在该子上下文自己的连续图层内，上下文节点自身先输出，随后才是负数组后代，上下文节点不会因其内部负值而退到自身后代之后

### Requirement: 子层叠上下文原子化且非上下文节点不阻断外层排序

显式整数子层叠上下文的全部节点 SHALL 在最终顺序中连续出现并作为整体参与父上下文排序；其内部任意负值或正值 SHALL NOT 与父上下文的其他成员交错或逃逸到父上下文之外。`Auto` 节点 SHALL NOT 创建隔离层；其显式整数后代 SHALL 归最近祖先层叠上下文分组，并可在该上下文内排到其他正常流成员之前或之后。`Integer(0)` 子上下文 SHALL 在正常流位置完整输出其内部顺序后再输出后续正常流成员。`Position::Sticky` 在缺省或 `Auto` `z-index` 时 SHALL 保持非上下文节点行为，不得阻断或隔离显式整数后代的外层排序。

#### Scenario: 子上下文内部极大正数不越过外层兄弟

- **WHEN** 外层上下文包含 `Integer(2)` 子树、该子树内部包含 `Integer(999)` 后代，并包含后续 `Integer(3)` 兄弟，其中包含粘性定位成员
- **THEN** 整棵 `Integer(2)` 子树（包括 `Integer(999)`）的最终顺序均小于 `Integer(3)` 兄弟，内部极值不逃逸，粘性定位不改变原子性

#### Scenario: Integer(0) 在正常流位置作为原子层输出

- **WHEN** 根上下文按先序包含 `Integer(0)` 节点 A、A 内部的 `Integer(5)` 后代以及后续 `Auto` 节点 B，其中 A 或其内部节点可产生粘性位移
- **THEN** A 与其内部 `Integer(5)` 后代连续输出，且均先于正常流中按先序排在 A 之后的 B，粘性位移不改变原子层位置

#### Scenario: Auto 祖先不阻断显式整数后代参与外层排序

- **WHEN** 根上下文包含一个 `Auto` 节点 A（可为粘性节点），A 的后代分别包含 `Integer(5)` 与 `Integer(-5)`，另有一个按先序排在 A 之后的 `Auto` 节点 B
- **THEN** `Integer(5)` 参与根上下文正数组并排在 A 与 B 的正常流绘制之后，`Integer(-5)` 参与根上下文负数组并排在正常流绘制之前，A 自身仍留在正常流先序位置，粘性位移不改变该结果

### Requirement: z-index 不改变布局几何、裁剪、可见性、树关系与 flex order

`z-index` SHALL 只影响节点的 `z_index`、`stacking_context` 与最终 `stacking_order`，SHALL NOT 改变任何节点的正常流几何、粘性局部位移、最终 `border_box`、`content_box`、`clip_rect`、`visible`、`parent`、`children`、`source_id`、`source_path`、节点 ID、flex 布局求解或 `order` 定位结果。`z-index` SHALL NOT 改变 `Position::Sticky` 的逐轴求解、父内容盒约束、视口 inset 优先级、嵌套粘性阈值或祖先粘性位移传播，也 SHALL NOT 改变 `Position::Sticky` 受祖先隐藏裁剪或不重置裁剪基准的规则。`z-index` SHALL NOT 改变 `Position::Fixed` 的目标视口包含块、固定节点脱离正常流的规则、固定节点及其内部后代的相对与粘性视觉位移隔离，或固定子树遇到 `Position::Fixed` 时重置有效裁剪基准的规则。高 `z-index` SHALL NOT 使粘性或其他节点越过目标视口或其适用隐藏祖先裁剪；固定节点按照固定定位规则逃逸其上方祖先隐藏裁剪的行为 SHALL 与 `z-index` 取值无关，而固定节点内部的高 `z-index` 正常流、相对、绝对或粘性后代仍受该固定节点自身隐藏 `overflow` 约束。不可见节点 SHALL 继续不生成绘制命令且不参与命中。裁剪上下文与层叠上下文 SHALL 相互独立：`overflow: hidden` 不创建层叠上下文，显式整数 `z-index` 不创建裁剪区。受限 `translate` SHALL NOT 创建层叠上下文，也 SHALL NOT 改变 `z_index`、`stacking_context`、`stacking_order`、节点 ID、父子关系、`children` 顺序、`source_path`、flex 布局求解或 `order` 定位结果，只改变最终视觉几何。flex `order` SHALL NOT 改变根先序或相同 `z-index` 的决胜顺序。

#### Scenario: 仅改变 z-index 保持全部布局与树字段

- **WHEN** 对同一含嵌套节点、粘性节点、固定节点、固定子树内部绝对与粘性节点、隐藏祖先、隐藏固定祖先与 flex `order` 的视图，仅在缺省、负数、零、正数及不同上下文嵌套之间改变 `z-index` 并重复执行 `compute_layout`
- **THEN** 各次结果的节点数量、节点 ID、父子关系、来源 ID/路径、全部正常流与最终几何矩形、粘性位移、裁剪矩形、可见性与 flex 定位坐标逐项相同，仅 `z_index`、`stacking_context`、`stacking_order` 按规则变化，固定定位的视口求解与裁剪重置结果保持一致

#### Scenario: 高 z-index 仍被隐藏祖先与视口裁剪

- **WHEN** 一个设置 `z-index: 2147483647` 的粘性或其他后代部分或完全越出隐藏祖先边框盒或目标视口
- **THEN** 其粘性求解保持不变且有效 `clip_rect` 仍按原隐藏祖先与视口规则计算，越出裁剪区域不绘制且不可命中，完全被裁掉时 `visible = false`

#### Scenario: 高 z-index 固定节点逃逸普通隐藏祖先但受视口约束

- **WHEN** 一个设置 `z-index: 2147483647` 的固定节点位于普通或粘性隐藏祖先边框盒外但仍在目标视口内，另一个高 `z-index` 正常流、相对、绝对或粘性后代部分或完全越出隐藏固定节点边框盒或目标视口
- **THEN** 固定节点按固定定位规则逃逸普通与粘性隐藏祖先裁剪但仍受目标视口约束，且该行为在低 `z-index` 时相同；固定节点内部的正常流、相对、绝对或粘性后代仍按固定节点自身隐藏边框盒与视口规则求交，越界不绘制且不可命中，完全被裁掉时 `visible = false`

#### Scenario: flex order 只改变坐标而不改变先序决胜

- **WHEN** 两个同 `z-index` 兄弟通过 flex `order` 交换视觉位置，分别将两者设为 `Integer(2)` 或保持 `Auto`，并将其中一个改为固定或粘性定位
- **THEN** 固定节点脱离 flex 正常流且不再参与 `order` 排布，粘性节点继续占用正常流空间但视觉位移不回写 `order` 排布；所有节点最终 `stacking_order` 仍按源树先序决定，不把 flex 视觉位置或粘性位移当作层叠先序

#### Scenario: translate 不改变堆叠、树关系与 flex order
- **WHEN** 对同一含嵌套节点、正常流、相对、绝对、固定与粘性后代、显式 `z-index` 与 flex `order` 的视图，分别以零平移和多层非零受限 `translate` 重复布局
- **THEN** 两次结果的节点数量、ID、父子关系、`children` 顺序、`source_path`、flex 定位结果、`z_index`、`stacking_context` 与 `stacking_order` 逐项相同；仅最终视觉几何随受限平移变化，任何平移节点都不新增层叠上下文

### Requirement: 显示列表与命中测试共享最终 stacking_order

`LayoutTree::display_list` SHALL 仅为 `visible = true` 节点生成命令，并按最终 `stacking_order` 升序输出；每个节点背景先于边框的既有命令结构保持不变。`LayoutTree::hit_test` SHALL 忽略非有限点与 `visible = false` 节点，按最终 `stacking_order` 降序检查，仅当查询点同时位于节点有效 `clip_rect` 与包含滚动、相对、粘性及受限 `translate` 的最终视觉 `border_box` 内时返回首个节点。两者 SHALL 只读取布局树写入的最终 `stacking_order` 与最终视觉几何，不得重新解析样式、判断上下文、计算排序、重新计算 `translate` 或重新求解粘性位移；透明节点 SHALL 继续可命中。

#### Scenario: 显示顺序与命中顺序互为逆序

- **WHEN** 根上下文包含重叠的负整数、正常流与正整数节点（其中包含产生粘性位移或受限 `translate` 的节点）并调用 `display_list` 与 `hit_test`
- **THEN** 显示命令按最终 `stacking_order` 升序排列，重叠点命中按同一顺序降序返回最上层可见节点，绘制矩形、裁剪与命中范围均使用粘性位移和 `translate` 后的最终几何，背景色或边框是否存在不改变命中资格

#### Scenario: 隐藏的最高层节点被跳过

- **WHEN** 重叠点同时位于一个低层可见节点与一个高层 `visible = false` 节点内，其中至少一个节点具有粘性位移
- **THEN** 高层节点不生成命令且命中测试跳过它，命中结果为次高可见节点

#### Scenario: 透明高 z-index 节点仍优先命中

- **WHEN** 一个无背景也无边框的可见正整数节点覆盖一个带背景的正常流节点，两者裁剪区域都包含目标点，且其中一个通过粘性位移或受限 `translate` 到达该位置
- **THEN** 显示列表不产生透明节点的矩形命令，但命中测试仍返回具有更高最终 `stacking_order` 的透明节点 ID，命中几何使用粘性位移和 `translate` 后的最终矩形

#### Scenario: 平移节点进入与离开裁剪区时显示和命中同步
- **WHEN** 两个不同 `z-index` 的兄弟节点分别通过受限 `translate` 移入目标点或移出自身 `clip_rect`，再以零平移对照
- **THEN** 移入节点按最终 `stacking_order` 优先绘制与命中，移出节点保持几何但 `visible = false`、无命令且不可命中；层叠顺序本身不因平移变化

### Requirement: 缺省与显式 Auto 保持既有先序和渲染基线

在无任何显式整数 `z-index` 时，根节点 SHALL 是唯一层叠上下文，所有其他节点 SHALL 作为正常流 `Auto` 成员按建树先序输出，最终 `stacking_order` SHALL 与原建树先序（根为 `0`、其余按先序递增）逐项一致。缺省 `None` 与显式 `Some(ZIndex::Auto)` SHALL 产生相同布局、显示列表、命中与像素结果；根节点单独设置整数 `z-index` 时子节点顺序 SHALL 仍保持先序。`Position::Fixed`、`Position::Sticky` 或带受限 `translate` 的节点在使用缺省或 `Auto` `z-index` 时 SHALL 保持其在源树先序中的确定位置，不因固定定位脱离正常流、粘性定位或受限 `translate` 产生最终视觉位移而被移动到另一个视觉位置而改变 `stacking_order`。既有 `320 x 200`、盒模型、多行 flex、`overflow`、相对定位、绝对定位与固定定位适例 SHALL 保持几何、裁剪、命令与 CPU/GPU 像素基线不变。

#### Scenario: 缺省与显式 Auto 结果完全一致

- **WHEN** 分别使用缺省 `z-index` 与显式 `z-index: auto` 对既有 `320 x 200` 垂直切片场景以及包含固定节点和粘性节点的扩展场景执行布局、显示列表生成、命中与 CPU/GPU 渲染
- **THEN** 两次结果的节点字段、先序 `stacking_order`、裁剪、可见性、命令、命中与像素输出完全一致，并与改动前基线一致

#### Scenario: 固定节点在 Auto 下保持源先序

- **WHEN** 一个父节点的源子节点顺序为正常流节点、固定节点、粘性节点、另一个正常流节点，三者均未设置显式整数 `z-index`，且固定节点或粘性节点的视觉位置与兄弟重叠
- **THEN** 最终 `stacking_order` 仍按源树先序递增，固定节点与粘性节点均保持源位置，`stacking_context` 为 `false`，不因脱离 flex 正常流或粘性视觉位移而被重排到末尾

#### Scenario: 重复计算产生确定的层叠顺序

- **WHEN** 对含嵌套层叠上下文、固定节点、粘性节点、受限 `translate`、相同 `z-index` 与 flex `order` 的视图连续执行两次布局计算
- **THEN** 两次结果的 `z_index`、`stacking_context`、`stacking_order` 及全部既有布局字段逐项相同

#### Scenario: 零平移与缺省层叠渲染基线一致
- **WHEN** 对同一含固定、粘性与重叠节点的场景分别使用缺省 `transform`、显式 `translate(0, 0)` 与显式 `z-index: auto` 执行布局、显示列表、命中与 CPU/GPU 渲染
- **THEN** 三者保持相同 `stacking_order`、裁剪、可见性、显示命令、命中结果与像素输出，平移只更新最终视觉几何，不改变 Auto 先序

### Requirement: 层叠排序保持 CPU/GPU 一致与架构红线

含 `z-index`、层叠上下文、粘性位移与受限 `translate` 的场景 SHALL 继续产生单一 `DisplayList` 并被 CPU 与 GPU 后端共同消费，两个后端的目标尺寸、命令与重叠像素结果 SHALL 保持现有 CPU/GPU 一致性契约与容差。工作区 SHALL NOT 引入新 crate/第三方依赖、反向边、循环依赖、`unsafe`、运行期 CSS/HTML/JS 解释器、JIT 或 tracing GC。

#### Scenario: 重叠 z-index 场景双后端一致

- **WHEN** 运行含负整数、正常流、正整数、嵌套层叠上下文、粘性视觉位移与受限 `translate` 的垂直切片或集成渲染场景，并分别使用 CPU 与 GPU 后端
- **THEN** 两个后端消费同一显示列表并在现有容差内产生一致的重叠像素结果，同时既有缺省场景基线不回归

#### Scenario: 依赖与安全红线保持

- **WHEN** 执行工作区依赖策略、元数据检查与源码静态检查
- **THEN** 依赖拓扑仍向下无环，组件直接依赖集合未扩张，不出现 `unsafe`、动态解释器、JIT 或 GC 依赖

### Requirement: 文档与蓝图记录层叠上下文迭代边界

系统 SHALL 更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节、成熟度/版本表与 `docs/verification.md`，准确记录静态 `ZIndex`/`z-index` 子集、根与显式整数上下文、负/正常/正三组排序、原子性、化简边界、`Position::Fixed`、`Position::Sticky` 与受限静态 `translate` 均不自动创建层叠上下文并与显式整数 `z-index` 独立组合、`z-index` 不改变粘性求解、滚动或裁剪、`translate` 只改变最终视觉几何并保持 `z_index`/`stacking_context`/`stacking_order`/树关系/flex `order` 不变量、版本 `1.13`、实际通过的验证命令与仍未实现的完整 CSS 层叠/滚动/变换能力。

#### Scenario: 文档能力与真实证据一致

- **WHEN** 本轮实现完成后核对文档、蓝图、规格与验证记录
- **THEN** 文档一致说明已实现静态 `z-index: auto|<integer>` 与层叠上下文基础，以及相对、绝对、固定、粘性定位与受限静态 `translate` 如何参与最终排序和最终视觉几何，明确固定、粘性定位与 `translate` 均不自动创建层叠上下文，并标明完整 CSS 绘制阶段、完整 CSS `transform` 上下文（旋转、缩放、倾斜、transform-origin、多函数列表、百分比/calc 及 transform 触发上下文）、`opacity`/`isolation`/`filter`/`contain` 上下文、完整 CSS 滚动与粘性行为、grid、文本与增量布局仍未实现，且所有测试数字与命令来自实际运行结果
