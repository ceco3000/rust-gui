# Design

## Context

当前 `rgui-lang/src/style.rs` 只公开 `Overflow::{Visible, Hidden}`；`rgui-macros/src/css.rs` 只接受 `overflow: visible|hidden`；`rgui-lang/src/lib.rs` 只公开 `compute_layout`。`rgui-lang/src/layout.rs` 已完成正常流、相对/绝对/固定/粘性定位、静态隐藏裁剪、层叠与最终视觉几何，而 `rgui-runtime` 的输入事件只有指针与键盘。

本轮把“基础正常流布局”“滚动范围与偏移归一化”“最终视觉滚动累计”“粘性与滚动组合”“裁剪/显示/命中消费”和“无窗口滚轮状态”分离。所有滚动计算只依赖有序、显式的输入，不修改正常流布局求解输入，也不把滚动偏移混入 `LayoutNodeId` 或无序容器。

## Goals / Non-Goals

**Goals:**

- 将 `Overflow` 与 `style!` 扩展到 `Visible`、`Hidden`、`Scroll`、`Auto`，保持 trait、级联、根模块重导出与编译期展开。
- 公开 `ScrollOffset` 与显式 `compute_layout_with_scroll_offsets`，保持 `compute_layout` 零偏移兼容。
- 用稳定 `source_path` 和确定有序结构表达每个滚动容器的偏移，完成有限归一化、范围计算、逐层累计和数值安全。
- 让滚动后的最终几何统一驱动裁剪、可见性、显示列表、命中、粘性与固定组合。
- 让交互运行时处理有限 `Wheel` 输入、按 `source_path` 保存滚动状态、重算布局并在 `sync` 中保留/清理滚动键。
- 保持零偏移、`Visible`、`Hidden`、既有定位、垂直切片与 CPU/GPU 像素基线兼容。

**Non-Goals:**

- 不实现滚动条绘制/占位、惯性、平滑动画、滚轮加速、平台滚轮映射、滚动链、滚动吸附或键盘滚动。
- 不实现滚动事件绑定/消息、`overflow-x`/`overflow-y`、`clip-path`、CSS `transform`/`translate`、网格、增量布局、稳定跨修订节点身份或原生窗口/IME/pointer capture。
- 不改变 `Length` 非负契约，不引入运行期解析器、JIT、tracing GC、`unsafe`、新依赖、反向边或循环依赖。

## Decisions

### 1. 公开四变体 Overflow 与编译期语法

在 `rgui-lang/src/style.rs` 将公开枚举扩展为：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
    Auto,
}
```

`Style.overflow: Option<Overflow>`、缺省 `None`、`Style::apply_over` 的逐字段 `other.overflow.or(self.overflow)` 与根模块重导出保持不变。`rgui-macros/src/css.rs` 的 `OverflowSpec` 增加 `Scroll` 与 `Auto`，大小写敏感地接受 `scroll`、`auto` 并直接展开 `rgui_lang::Overflow::Scroll`、`rgui_lang::Overflow::Auto`。`overflow:`、`overflow: clip`、`overflow: SCROLL`、`overflow: auto extra`、`overflow-x: scroll`、`overflow-y: auto` 及其他未知输入继续编译失败。

### 2. ScrollOffset 与确定性归一化

在 `rgui-lang` 公开：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollOffset {
    pub x: f32,
    pub y: f32,
}
```

`ScrollOffset` 由根模块重导出。每个轴按顺序归一化：非有限值（`NaN`、正负无穷）归一化为 `0.0`，负有限值钳制为 `0.0`，正有限值先钳制到 `MAX_LAYOUT_EXTENT`，再按对应容器该轴的最大滚动范围钳制到 `[0, max_scroll]`。归一化使用 `f64` 中间精度处理累计与上限，最终输出保持有限 `f32`。`ScrollOffset::default()` 为 `(0.0, 0.0)`。

### 3. 显式滚动布局入口与稳定键

`compute_layout` 保持原签名，并以空偏移表等价调用新入口。新公开入口为：

```rust
pub fn compute_layout_with_scroll_offsets<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
    scroll_offsets: &BTreeMap<Vec<usize>, ScrollOffset>,
) -> LayoutTree
```

键为节点的稳定 `source_path`，不是单次布局修订内的 `LayoutNodeId`。`BTreeMap` 提供确定迭代顺序；不存在的路径或被忽略的非滚动容器键不产生效果，不 panic。布局输出不包含对输入映射的隐式回写，调用方持有的偏移状态与布局重算分离。由于每个节点仅由其 `source_path` 标识，两个相同视图/样式/视口/偏移表必须产生逐项相同的布局。

### 4. Hidden、Scroll、Auto 语义与滚动范围

- `Visible`：不裁剪、不滚动，偏移忽略为零。
- `Hidden`：只裁剪后代，不滚动，偏移忽略为零。
- `Scroll` 与 `Auto`：作为可滚动容器，先对指定后代应用钳制后的滚动偏移，再按最终视觉 `border_box` 裁剪后代；容器自身不由自己的溢出裁剪；本轮两者采用相同规则且不绘制滚动条。
- 滚动范围使用容器未滚动正常流 `border_box` 作为滚动端口近似，并统计参与正常流的后代（包括 `Relative`/`Sticky` 的基础正常流几何，不含其视觉偏移）的未移位基础 `border_box`；排除 `Position::Absolute` 与 `Position::Fixed` 脱离正常流子树、排除固定子树以及所有相对/粘性/滚动视觉效果。每个轴：

```text
max_scroll = max(0, max_descendant_base_far_edge - container_base_far_edge)
```

- 无正常流后代、所有后代均位于容器内、范围为负或容器不是 `Scroll`/`Auto` 时 `max_scroll = 0`。偏移始终钳制到 `[0, max_scroll]`，重复施加相同偏移不会继续改变结果。
- 容器自身位置不因自身滚动偏移移动；其正常流后代、相对后代、绝对后代与粘性后代均随内容平移。

### 5. 最终几何中的滚动累计与不变量

正常流、绝对与固定基础求解完成后，按源树根先序遍历累计祖先滚动偏移。每遇到一个 `Scroll`/`Auto` 容器，其子后代累计该容器归一化偏移的负值（滚动偏移增加时内容向负轴方向移动）；嵌套滚动偏移逐层相加。`Position::Fixed` 节点及其固定子树重置祖先滚动累计和滚动/隐藏裁剪基准，固定子树内部自己的 `Scroll`/`Auto` 容器仍对内部后代独立生效。

基础平移次序固定为：基础正常流/绝对/固定几何 → 祖先滚动累计 → 相对本地偏移 → 粘性局部位移（按滚动后几何求解）→ 最终 `border_box`/`content_box` → 裁剪与可见性。所有累计使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`。

滚动偏移 SHALL NOT 改回正常流输入、节点尺寸/父尺寸、兄弟正常流位置、`children`、`source_path`、节点身份、`stacking_order` 或绝对定位包含块尺寸。相对、绝对与粘性求解仍以未滚动输入完成，滚动只作为最终几何平移参与。仅包含零偏移、`Visible` 或 `Hidden` 的既有场景必须保持原有几何结果。

### 6. 滚动容器内的粘性定位

无滚动祖先时，`Position::Sticky` 保持既有目标视口与未滚动正常流几何求解，不改变已归档的 `1.9` 行为。位于至少一个 `Scroll`/`Auto` 祖先内时，粘性求解使用最近滚动容器滚动后的视口边界、节点滚动后的正常流几何与父节点滚动后的正常流 `content_box`：

- 先对粘性节点和父内容盒应用祖先滚动偏移，得到不包含相对偏移、粘性位移和祖先粘性位移的滚动后基础几何。
- 最近滚动容器的滚动后视口边界作为粘性约束视口；父内容盒约束使用父节点的滚动后正常流 `content_box`；无父节点时回退到该视口。
- 使用既有同轴优先级、百分比、非有限值已指定零、空区间零位移与安全钳制规则求解局部位移；嵌套粘性仍以各自滚动后正常流几何求解，不依赖祖先粘性位移。
- 最终视觉几何同时包含祖先滚动累计与粘性位移，并继续受滚动容器和路径上其他隐藏/滚动祖先裁剪。

### 7. 裁剪、可见性、显示与命中

在完成滚动、相对和粘性最终几何后，计算 `content_box`、`clip_rect` 与 `visible`。有效裁剪从目标视口开始；路径上的 `Hidden`、`Scroll`、`Auto` 祖先均以其最终视觉 `border_box` 裁剪非固定后代；`Scroll`/`Auto` 的裁剪与内容平移使用同一最终几何。固定节点仍将裁剪基准重置为目标视口，固定子树逃逸祖先滚动与裁剪。容器自身不被自己的裁剪区裁剪。无正面积交集时归一化为确定空矩形，节点保留几何但 `visible = false`。

`LayoutTree::display_list` 与 `LayoutTree::hit_test` 只消费布局树写入的最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`，不再次求解滚动、粘性、裁剪或样式。显示列表的 `Clip` 与命中检查必须与同一最终有效裁剪逐项一致。

### 8. 交互运行时滚轮与同步状态

`rgui-runtime/src/input.rs` 扩展：

```rust
InputEvent::Wheel { position: Point, delta: Point }
```

`InteractionRuntime` 持有 `BTreeMap<Vec<usize>, ScrollOffset>` 滚动状态。创建、同步、派发滚轮和布局复核均使用 `compute_layout_with_scroll_offsets`。`Wheel` 处理规则：

1. `position` 或 `delta` 任一含非有限值时返回空消息，不改变滚动状态、焦点、按下次态或布局。
2. 通过当前 `LayoutTree::hit_test(position)` 获取目标；无命中时返回空消息且不改状态。
3. 从目标节点自身开始沿 `parent` 链向上查找最近归一化 `overflow` 为 `Scroll` 或 `Auto` 的节点；不存在可滚动祖先时不改变布局并返回空消息。
4. 对命中的容器，以 `source_path` 为键将有限 `delta` 累加到已保存偏移，规范化并钳制后调用显式滚动布局入口重算当前 `LayoutTree`。正的 `delta.x`/`delta.y` 增加对应轴滚动偏移，使内容向负轴方向移动。
5. `Wheel` 始终返回空消息，不形成点击、不改变焦点，也不产生滚动事件消息；其更新只改变当前布局中的最终滚动几何与可观察的滚动状态。

`sync` 重新计算布局时保留新视图中仍存在且仍为 `Scroll`/`Auto` 容器的 `source_path` 滚动键，清除已消失或不再可滚动的键；布局重新按新视图的正常流内容范围归一化并钳制保留的偏移。旧布局节点 ID 不作为滚动状态键。

### 9. 数值安全、兼容性与双后端

- 所有偏移归一化、范围计算、累计、粘性求解、裁剪交集和最终几何使用 `f64` 中间精度并钳制到 `MAX_LAYOUT_EXTENT`；禁止 `NaN`、无穷、负宽高和越界 `content_box`。
- 零视口、零范围、极端输入、嵌套滚动、滚动与极端粘性偏移组合、重复布局和缺失路径键均必须确定、有限且不 panic。
- 零偏移、`Visible`、`Hidden`、既有定位、垂直切片、命中与 CPU/GPU 像素基线保持兼容；含滚动场景生成单一 `DisplayList` 并由 CPU/GPU 共同消费，在既有容差内一致。
- 不新增 crate/第三方依赖，不改变依赖方向、组件边界和安全红线。

## Risks / Trade-offs

- [边框盒滚动端口近似] → `Scroll`/`Auto` 使用最终 `border_box` 近似滚动端口与裁剪，而非完整 padding box/滚动条几何；规则确定、与既有 `Hidden` 裁剪一致，后续可在完整 CSS 滚动模型中细化。
- [范围仅取正常流基础几何] → 绝对脱离正常流子树和所有视觉偏移暂不决定滚动范围，降低首轮复杂度并避免循环依赖；未来扩展时需保持确定性和顺序。
- [无滚动条与惯性] → 本轮只提供可程序化滚动的视口几何与最简滚轮状态，不实现产品级滚动控件；不会将能力描述为完整滚动系统。
- [全量重布局] → 每次滚轮都重算布局，不引入增量缓存；优先保证布局真值单一与确定，性能优化留待后续阶段。
- [滚动键随源路径变化] → 运行时只跨仍存在的 `source_path` 保留偏移；节点增删或重排可能需要调用方自行决定业务滚动状态，本轮不承诺跨修订节点身份。
