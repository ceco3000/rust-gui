# Design

## Context

当前布局管线已经覆盖统一 `margin`/`padding`、`gap`、像素 `min/max`、`flex-basis`/`flex-grow`/`flex-shrink`、`justify-content` 与 `align-items`，但 `rgui-lang/src/layout.rs` 的 `LayoutBuilder::build_node` 始终把所有子项放入同一行或同一列。本轮在现有 `Style`、`style!` 宏与 `compute_layout` 链路内增加多行 flex 子集，不引入外部布局引擎、运行期解析器或新的 crate。

设计难点有四个：第一，`flex-wrap: nowrap` 及所有新属性缺省时必须逐项保持既有几何、显示列表、命中与 CPU/GPU 像素输出；第二，换行分组、每行主轴求解、行盒交叉轴分布与单项交叉轴对齐必须形成确定且可终止的顺序；第三，`order` 只能改变视觉定位，不能悄悄改变布局树、来源路径或层叠顺序；第四，`wrap-reverse` 必须把“交叉轴起点/终点”的语义一起反转，而不只是倒序写入行数组。

## Goals / Non-Goals

**Goals:**

- 在 `Style` 与 `style!` 中新增 `flex-wrap`、`align-content`、`align-self` 与 `order` 的静态像素/枚举子集。
- 支持 `nowrap`、`wrap`、`wrap-reverse`，按 `order` 稳定排序后用初始外框主轴尺寸和 `gap` 贪心分行。
- 每行独立复用现有主轴 grow/shrink 与 `justify-content` 求解，避免某一行自由空间影响其他行。
- 用 `align-content` 分布或拉伸行盒，用 `align-self` 覆盖父级 `align-items`，并让自动交叉尺寸的 `stretch` 项贴合所在行的最终交叉尺寸。
- 保持缺省兼容、有限值安全、空/超宽/极端输入确定性终止，以及 `LayoutTree` 作为绘制、命中唯一几何真值。

**Non-Goals:**

- 不实现百分比、`em`/`rem`/`calc()`、`auto` margin/约束、独立 `row-gap`/`column-gap`、`grid`、定位、`overflow`、滚动或嵌套裁剪。
- 不实现 `flex-direction` 反向值、RTL/逻辑属性、基线对齐、`box-sizing`、宽高比、文本/图片固有尺寸或换行感知的固有尺寸推断。
- 不实现增量布局、稳定节点身份、像素网格取整、窗口平台集成、运行期解析器、JIT、GC、`unsafe` 或新依赖。
- 不改变 `LayoutTree::children`、`source_path`、`stacking_order` 的既有定义，也不在本轮定义焦点/无障碍遍历顺序。

## Decisions

### 1. 公开样式模型与枚举

在 `rgui-lang/src/style.rs` 增加并由 `rgui-lang/src/lib.rs` 重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexWrap {
    Nowrap,
    Wrap,
    WrapReverse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignContent {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignSelf {
    Auto,
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

pub struct Style {
    // 现有字段保持不变
    pub flex_wrap: Option<FlexWrap>,
    pub align_content: Option<AlignContent>,
    pub align_self: Option<AlignSelf>,
    pub order: Option<i32>,
}
```

`Style` 保持 `Default + Clone + PartialEq`。`order` 使用 `Option<i32>` 而不是以 `0` 代表“未声明”，因此后续规则可以显式用 `order: Some(0)` 覆盖先前的非零值。`AlignSelf::Auto` 是显式枚举值，后续规则可用 `Some(AlignSelf::Auto)` 把先前的 `FlexEnd` 等方式重置为继承父级 `align-items`。

`Style::apply_over` 继续逐字段以 `other.field.or(self.field)` 覆盖全部新字段；未声明字段保留前值，`Some(0)` 与 `Some(AlignSelf::Auto)` 都作为有效覆盖值参与级联。

### 2. `style!` 只扩展静态声明，不引入运行期解析

在 `rgui-macros/src/css.rs` 扩展 `StyleSpec`、声明分派与 `expand_style`，接受以下值并继续生成 `rgui_lang::Style` 结构体字面量与公开枚举：

| 声明 | 合法静态值 | 缺省语义 |
|---|---|---|
| `flex-wrap` | `nowrap`、`wrap`、`wrap-reverse` | `Nowrap` |
| `align-content` | `stretch`、`flex-start`、`flex-end`、`center`、`space-between`、`space-around`、`space-evenly` | `Stretch` |
| `align-self` | `auto`、`stretch`、`flex-start`、`flex-end`、`center` | `Auto` |
| `order` | 可带可选 `+` 或 `-` 的 ASCII 十进制整数，且可解析为 `i32` | `0` |

`order` 的语法等价于 `[+-]?[0-9]+`；小数、单位、百分比、空值、非法符号、超出 `i32` 范围的整数都在编译期失败。同规则内重复声明同一属性时以最后一次为准。所有关键字保持静态白名单，不生成字符串解析或动态查找路径。

### 3. 缺省值与兼容裁决

布局层将 `None` 解析为：`flex_wrap = Nowrap`、`align_content = Stretch`、`align_self = Auto`、`order = 0`。其余既有缺省不变，尤其是 `align_items = Stretch`、`justify_content = FlexStart` 与 `flex_shrink = 0`。

- `flex-wrap: nowrap` 始终生成单行并忽略 `align-content`；单行交叉空间直接使用容器内容交叉尺寸，从而保持既有 `align-items: stretch` 与交叉轴定位结果。
- 当所有子项 `order == 0` 且 `align-self` 为 `Auto` 时，`nowrap` 路径的尺寸、坐标、显示列表、命中与旧实现逐项一致。
- `flex-wrap: wrap` 即使只生成一行，也按 `align-content` 处理：缺省 `Stretch` 会把正自由交叉空间分给这一行，使自动 `stretch` 项继续占满容器交叉尺寸；显式 `flex-start` 等则保留行盒的固有交叉尺寸并把剩余空间放到对应位置。
- `align-content` 只在父容器解析为 `Wrap` 或 `WrapReverse` 时生效；在 `Nowrap` 下声明合法但不影响几何。

### 4. 数值归一化与可终止约束

沿用现有长度归一化：非有限或负数长度/权重归一化为 `0.0`，有效有限长度钳制到 `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`。`order` 为 `i32`，排序时直接比较整数值，不做 `i32` 减法，因此 `i32::MIN` 与 `i32::MAX` 不会溢出。

所有行分组、自由空间、行高分配与坐标计算使用 `f64` 中间值；`f32::MAX / 4.0` 与 `usize::MAX` 个项的乘积仍远小于 `f64::MAX`，可在比较阶段保留溢出判断，最终尺寸再钳制到 `[0, MAX_LAYOUT_EXTENT]`、坐标钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`。任何除法都以非零计数为守卫：空子项不建行；每个行盒至少包含一个子项；`space-between` 在计数为 `1` 时退化为起点对齐。

换行采用单次前向扫描，每个子项最多处理一次；主轴冻结迭代只遍历当前行子项且最多 `line.len()` 轮。因此最坏情况为一次稳定排序加线性求解，不存在依赖自由空间数值的循环等待。

### 5. `order` 只重映射定位，不重排树

解析子项时为每个子项保留 `source_index = 0..children.len()`，并生成定位顺序索引：

```text
positioning_order = stable_sort(source_indices, key = (child.order, source_index))
```

换行、主轴光标与交叉轴定位都按 `positioning_order` 进行；计算出的 `Rect` 再写回按 `source_index` 索引的几何表。递归建树仍按 `ViewNode::children` 的原始顺序遍历：

- `child.source_path.push(source_index)` 的路径语义不变。
- `LayoutNode::children` 仍按原始子项顺序插入。
- `stacking_order` 仍按先序节点创建顺序递增，绘制列表与命中测试的层叠规则不变。
- `order` 只影响节点最终 `border_box` 的位置，不改变 `intrinsic_size` 的求和/最大值逻辑。

这样可避免把视觉重排扩散到绘制层叠、来源诊断或未来的焦点/无障碍顺序；若后续需要独立逻辑顺序，应单独立项定义。

### 6. 初始主轴尺寸与换行分组

对每个子项沿用现有初始主轴尺寸计算：`flex-basis: Px` 优先；`Auto` 回退到显式主轴尺寸或递归 `intrinsic_size`；随后应用主轴 `min/max`，记边框主轴尺寸为 `B_i`、归一化统一外边距为 `m_i` 并定义外框主轴尺寸：

```text
O_i = clamp(B_i + 2 * m_i, 0, MAX_LAYOUT_EXTENT)
```

`Nowrap` 直接生成包含全部排序子项的单行。`Wrap`/`WrapReverse` 用内容主轴尺寸 `M` 与归一化 `gap = G` 贪心分组：

1. 新行初始为空；第一个子项无论 `O_i` 是否大于 `M` 都无条件进入该行，保证超宽单项不会产生空行或死循环。
2. 当前行非空时，若 `current_outer + G + O_i > M`，结束当前行并为该子项开启新行；否则保留同一行。
3. 同一行内 `G` 只出现在相邻项之间，行首和行尾不额外加入 `gap`。分组比较使用归一化后的有限 `f64` 值，最终累计外框钳制到安全范围。

分组使用换行前的初始外框尺寸，不先对整组子项做 grow/shrink；因此 `flex-grow` 与 `flex-shrink` 不会反过来改变哪些项处于哪一行。空子项列表直接得到零行，不进入分布公式。

### 7. 每行独立求解主轴 flex 与 `justify-content`

每个非空行分别调用现有 `resolve_flex_main(line_items, M, G)` 与 `justify_offsets(parent.justify_content, solution.free, line.len())`：

- 该行的自由空间只由本行子项外框、本行基础 `gap` 与容器内容主轴尺寸决定。
- `flex-grow` 只分配本行正自由空间，`flex-shrink` 只处理本行负自由空间，并在命中子项主轴 `min/max` 后冻结并重算剩余空间。
- `justify-content` 的六种模式、零/单/多子项退化与正/非正自由空间回退全部按既有单行规则逐行执行。
- 光标从 `content_main_start + start_offset` 开始，每个子项边框起点为外框光标加 `m_i`，推进量为 `border_main + 2 * m_i + G + extra_between`。

超宽单项单独成行且 `flex_shrink == 0` 时，行内仍允许有限负自由空间，由该行自己的 `justify-content` 回退规则定位；不会改变其他行。

### 8. 行盒初始交叉尺寸与最终交叉尺寸

对每个子项先计算“未拉伸的假设交叉边框尺寸”：显式交叉尺寸直接钳制；未显式设置时取递归 `intrinsic_size` 再钳制；此时不因 `align-self`/`align-items: stretch` 扩大。外框交叉尺寸为 `outer_cross_i = border_cross_i + 2 * m_i`。

每个行盒的初始交叉尺寸 `L_l` 为该行所有子项 `outer_cross_i` 的最大值。随后区分：

- `Nowrap`：唯一行盒的最终交叉尺寸直接等于容器内容交叉尺寸 `C`，不使用 `align-content`。
- `Wrap`/`WrapReverse`：行盒初始尺寸为 `L_l`，先按 `align-content` 计算 `C - sum(L_l) - G * (line_count - 1)` 的交叉轴自由空间并得到每行最终交叉尺寸，再定位行盒。

行盒最终尺寸确定后，再确定子项的实际交叉边框尺寸：

- 显式子项交叉尺寸保持原钳制值，从不因 `stretch` 被覆盖。
- 未显式设置交叉尺寸且有效对齐为 `Stretch` 时，边框交叉尺寸为 `clamp(max(0, final_line_cross - 2 * m_i), min_cross, max_cross)`，即贴合所在行的最终交叉尺寸。
- 未显式设置交叉尺寸且有效对齐不是 `Stretch` 时，使用假设交叉尺寸（递归固有值加钳制）。

因为初始行盒已包含全部假设外框尺寸，行盒只会因正自由空间而扩大，不会缩小到小于任何假设外框；`max-*` 把拉伸结果钳小时的子项保持行内起点对齐，不重新居中。

### 9. `align-content` 的行尺寸分配与定位

非空多行容器的交叉轴自由空间为：

```text
free = C - sum(L_l for l in 0..k) - G * (k - 1)
```

`AlignContent::Stretch` 的语义是“先扩行、不再加行间距”：当 `free > 0` 时每行最终尺寸为 `L_l + free / k`，行间只保留基础 `G`，起始偏移与额外间距均为 `0`；当 `free <= 0` 时行尺寸保持 `L_l`，回退为起点对齐。其余模式保持行尺寸 `L_l`，用与 `justify-content` 相同形状的规则得到 `(start_offset, extra_between)`：

- `free > 0`：`FlexStart = (0, 0)`；`FlexEnd = (free, 0)`；`Center = (free / 2, 0)`；`SpaceBetween` 在 `k > 1` 时为 `(0, free / (k - 1))`、`k == 1` 时为 `(0, 0)`；`SpaceAround = (free / (2k), free / k)`；`SpaceEvenly = (free / (k + 1), free / (k + 1))`。
- `free <= 0`：`FlexStart` 保持 `(0, 0)`；`FlexEnd` 使用 `(free, 0)`；`Center` 使用 `(free / 2, 0)`；`SpaceBetween` 回退为 `(0, 0)`；`SpaceAround`/`SpaceEvenly` 回退为 `(free / 2, 0)`。

最终相邻行盒之间的距离为 `G + extra_between`，且 `extra_between` 只加在相邻行之间，不加在首行前或末行后。`k == 0` 时不计算自由空间，避免除零。

### 10. `align-self` 覆盖行内交叉轴对齐

子项的有效交叉轴对齐为：`AlignSelf::Auto` 回退到父容器解析后的 `align-items`，其余值直接覆盖。子项外框在所在行盒内的“流向起点偏移” `d` 为：

- `FlexStart`、`Stretch`（包括显式尺寸未被拉伸的项，以及 `max-*` 钳小后保持起点对齐的项）：`d = 0`。
- `FlexEnd`：`d = final_line_cross - outer_cross`。
- `Center`：`d = (final_line_cross - outer_cross) / 2`。

非反向容器中，子项外框交叉起点为 `line_cross_start + d`，边框交叉起点再加 `m_i`。`align-self: stretch` 仍只拉伸未设置显式交叉尺寸的子项；显式尺寸项保持自身尺寸并按流向起点放置。`align-self: auto` 在 `nowrap` 下与现有 `align-items` 完全一致。

### 11. `wrap-reverse` 反转交叉轴坐标流向

`WrapReverse` 不改变 `order`、换行分组、行内主轴顺序或 `justify-content`，只把交叉轴流向定义为“从物理交叉轴终点指向物理交叉轴起点”。设容器内容交叉轴起点为 `S`、尺寸为 `C`、物理终点为 `E = S + C`。用与正向完全相同的 `align-content` 公式得到 `start_offset` 与行间额外距离，按流向累计行盒起点与行盒尺寸 `L`。

若某项在其行盒内按流向起点计算的外框偏移为 `d`、外框交叉尺寸为 `outer_cross`：

```text
Wrap:         outer_cross_start = S + line_flow_start + d
WrapReverse:  outer_cross_start = E - line_flow_start - d - outer_cross
border_cross_start = outer_cross_start + m_i
```

因此 `WrapReverse` 下首行的物理位置靠近交叉轴终点，后续行向交叉轴起点堆叠；`align-content: flex-start` 把剩余空间留在物理交叉轴起点侧，`flex-end` 把剩余空间留在物理终点侧；行内 `flex-start`/`flex-end` 也按反转后的流向解释。`FlexDirection::Column` 仍交换主轴/交叉轴，所以其 `wrap-reverse` 沿水平交叉轴从右向左堆叠。

### 12. `gap`、边距与边界场景

- 统一 `gap` 同时充当同一行相邻子项的主轴间距与相邻行盒之间的基础交叉轴间距；首端、末端不加 `gap`，`space-*` 的额外余量叠加在基础 `gap` 上。
- `margin` 在行分组、行盒初始交叉尺寸、行内主轴光标及交叉轴定位中均按外框占位计算；子项边框宽高始终非负。
- 空内容主轴或零尺寸容器仍可接收至少一个超宽单项到空行；只要行已非空，后续项在 `current + gap + outer > container` 时立即换行。
- 巨大 `gap` 大于容器尺寸时，每个后续子项各自换行；行盒之间的基础间距可产生有限交叉轴溢出，再由 `align-content` 的负自由空间回退规则定位。
- 极端 `order` 仅影响稳定排序相对次序；排序平局由原始 `source_index` 决定，结果可重复。
- 任意节点组合均不产生 `NaN`、无穷、负宽高或 panic；有限负坐标允许存在，由现有视口裁剪决定可见性。

### 13. 固有尺寸与非目标边界

`intrinsic_size` 保持现有单行公式：主轴累加各子项贡献与 `gap * (n - 1)`，交叉轴取最大值，再纳入当前节点 `padding` 与 `min/max`。本轮不把 `flex-wrap`、`align-content`、`align-self` 或 `order` 纳入固有尺寸推断，因此自动尺寸的换行容器在外层测量时仍可能得到单行宽度；只有父级给出有限内容主轴尺寸时才实际换行。该限制会在 `docs/layout-geometry.md` 与 `docs/language-subset.md` 中明确，不属于本轮缺陷。

### 14. 共享几何与验证矩阵

最终 `border_box` 写回按原始子项下标索引的几何表，再交给现有 `append_node`/`build_node` 递归链路。`content_box`、`visible`、`clip_rect`、`stacking_order`、`source_path` 与 `display_list`/`hit_test` 均不新增另一套几何推导。

验证分为六组：

1. 模型与宏：枚举、字段、重导出、级联覆盖（含 `order: 0` 与 `align-self: auto` 覆盖）、全部合法关键字、`i32::MIN`/`i32::MAX`，以及非法关键字/单位/小数/溢出编译失败。
2. 排序与换行：负/零/正 `order` 的稳定排序、树与层叠顺序不变；精确贴合边界不换行、超出 1px 换行、超宽单项、零尺寸容器、空子项与巨大 `gap`。
3. 每行主轴：不同行拥有不同自由空间时各自执行 grow/shrink 与六种 `justify-content`，确认互不串行影响。
4. 交叉轴：`align-content` 七种模式的正/零/负自由空间与单行退化；`Stretch` 的行高均分；`align-self` 五种值覆盖 `align-items`；`wrap-reverse` 在 `Row` 与 `Column` 下的行堆叠和行内 start/end 坐标。
5. 兼容与跨层：缺省 `nowrap` 下既有 `320 x 200` 坐标、显示列表、命中、组件、运行期与 CPU/GPU 垂直切片零回归；测试多行场景绘制命令矩形与命中共用同一 `border_box`，且 `order` 不改变 `stacking_order`。
6. 文档与门禁：更新 `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md` 第 6.1/6.4 节与 `docs/verification.md`；完成 Rust 语言专项、代码与安全审查，运行格式、Clippy、workspace 测试、依赖策略、CPU/GPU 垂直切片、OpenSpec 严格校验和双视口渲染证据后再同步与归档。

## Risks / Trade-offs

- [`gap` 同时承担两项间距] → 本轮不引入 `row-gap`/`column-gap`，用户在需要不同行距与列距时必须等待后续变更；该限制会写入文档。
- [`align-content` 缺省 `stretch` 会重分配交叉空间] → 这是与现有单行 `stretch` 兼容且接近 CSS flex 的行为；希望行盒贴合内容高度时应显式使用 `flex-start` 等模式。
- [固有尺寸不感知换行] → 自动尺寸的换行容器可能按单行总和测量，导致外观依赖父级可用宽度；本轮只记录为明确非目标，避免顺带改变旧固有尺寸测试。
- [`order` 不改变绘制/命中层叠与树顺序] → 满足当前架构不变量与零回归，但在未来允许兄弟节点重叠时可能出现视觉顺序与命中层叠不同；若引入无障碍/焦点遍历需另行定义逻辑顺序。
- [浮点布局仍为 `f32` 输出] → 中间使用 `f64` 并做容差断言，不承诺像素网格取整或亚像素稳定；像素取整策略留待 DPI 阶段统一解决。
