# Design

## Context

当前 `compute_layout` 在 `rgui-lang/src/layout.rs` 中先建父节点，再按 `FlexDirection` 直接顺序放置子节点：`Column` 的子项宽度默认占满父内容宽、高度取显式值或固有高度；`Row` 的子项宽度取显式值或固有宽、高度默认占满父内容高。相邻子项只加入一次 `gap`，尺寸由 `MAX_LAYOUT_EXTENT`、`normalize_length` 与钳制运算限制为有限值。`Style` 目前只有 `display_flex`、`flex_direction`、`gap`、`padding`、`width`、`height` 和绘制字段，`style!` 只接受这些声明。

这套实现没有外部布局 crate、增量布局或文本测量依赖，适合在本轮继续以确定性单次重算扩展。困难在于新属性必须同时满足三个条件：缺省时与旧坐标逐项一致；约束和自由空间分配有明确优先顺序；任何非法、极端或相互冲突输入都不能导致死循环、负尺寸或非有限坐标。

## Goals / Non-Goals

**Goals:**

- 为 `Style` 与 `style!` 增加统一四边像素 `margin`、`min-width`/`max-width`/`min-height`/`max-height`、`flex-grow`/`flex-shrink`/`flex-basis`、`justify-content` 与 `align-items`。
- 在新属性缺省时逐项保持现有布局几何、绘制命令、命中结果与 CPU/GPU 像素输出。
- 用可终止、可重复的两阶段求解（主轴尺寸分配、交叉轴拉伸与对齐）定义完整单行 flex 子集，并显式处理约束命中后的剩余空间。
- 保持 `LayoutTree` 是绘制与命中共享的唯一几何真值，不改变 `clip_rect`、可见性或层叠模型。
- 延续编译期拒绝非法宏输入、布局层对程序化样式做确定性有限值归一化的双层边界。

**Non-Goals:**

- 不实现百分比、`em`/`rem`、`calc()`、`auto` 关键字的外边距/约束解析、`flex-wrap`、`grid`、定位、`order`、`align-self`、`align-content` 或基线对齐。
- 不实现 `box-sizing`、以 `border_width` 收缩布局尺寸、容器溢出裁剪、滚动视口、RTL/逻辑属性或书写方向。
- 不实现文本/图片固有尺寸、宽高比、DPI 缩放、像素取整或亚像素对齐策略。
- 不实现增量布局、稳定节点身份、主题令牌、状态样式、动画，也不拆分新的布局 crate。
- 不引入运行期 CSS 解析器、动态脚本引擎、JIT、tracing GC、`unsafe` 或新第三方依赖。

## Decisions

### 1. 扩展当前语言层样式模型，不新增布局 crate

在 `rgui-lang/src/style.rs` 增加以下公开类型与字段，并由 `rgui-lang/src/lib.rs` 重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    Stretch,
    FlexStart,
    FlexEnd,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FlexBasis {
    Auto,
    Px(f32),
}

pub struct Style {
    // 现有字段保持不变
    pub margin: Option<f32>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    pub flex_grow: Option<f32>,
    pub flex_shrink: Option<f32>,
    pub flex_basis: Option<FlexBasis>,
    pub justify_content: Option<JustifyContent>,
    pub align_items: Option<AlignItems>,
}
```

`Style` 保持 `Default + Clone + PartialEq`。`Style::apply_over` 对新字段继续按“后匹配规则覆盖前匹配规则”逐字段覆盖；`FlexBasis::Auto` 必须能够覆盖之前规则的 `FlexBasis::Px`。布局求解读取解析后的 `Style`，不感知选择器或样式表。

选择显式 `FlexBasis` 枚举而不是 `Option<f32>`，是为了让 `flex-basis: auto` 能被后续规则覆盖先前像素值，并避免把“未声明”与“声明为自动”混为一谈。`Px` 保存像素值，使 `style!` 可直接构造，程序化 API 也可表达任意输入，再由布局层归一化。

### 2. 缺省值以兼容旧行为为第一原则

Numeric 与枚举缺省语义如下：

| 属性 | 缺省值 | 说明 |
|---|---|---|
| `margin` | `0px` | 四边统一外边距 |
| `min-width` / `min-height` | `0px` | 尺寸下界 |
| `max-width` / `max-height` | 无上限 | 仅受 `MAX_LAYOUT_EXTENT` 限制 |
| `flex-grow` | `0` | 不占用正自由空间 |
| `flex-shrink` | `0` | 保留当前“允许溢出、不自动收缩”的行为；显式设置才启用收缩 |
| `flex-basis` | `auto` | 回退到显式主轴尺寸或固有尺寸 |
| `justify-content` | `flex-start` | 与当前游标从内容盒起点开始一致 |
| `align-items` | `stretch` | 与当前未设置交叉轴尺寸时默认占满父内容宽/高一致 |

`flex-shrink` 缺省为 `0` 是本框架当前阶段的显式兼容裁决，不等同于网页 CSS 缺省值 `1`。文档与测试必须明确这一点，避免后续使用者误认为隐式收缩已经启用。

### 3. 宏只接受静态子集，布局层负责有限值归一化

`style!` 新增声明与值域：

- `margin`、`min-width`、`max-width`、`min-height`、`max-height` 使用现有非负像素长度语法（无符号 ASCII 十进制数，可带 `px` 后缀），拒绝负数、百分比、单位函数与非法符号。
- `flex-grow`、`flex-shrink` 接受非负有限十进制数，不接受单位后缀；负数、`auto`、百分比或其他文本编译失败。
- `flex-basis` 接受 `auto` 或非负像素长度。
- `justify-content` 接受 `flex-start | flex-end | center | space-between | space-around | space-evenly`。
- `align-items` 接受 `stretch | flex-start | flex-end | center`。
- 未知属性、缺少值、额外 token 与非法关键字继续产生 `style!` 编译错误；同一规则内重复声明沿用最后声明生效。

宏解析器仍只在过程宏展开期运行，生成原生 `Style` 字面量。对通过 Rust API 直接构造的 `Style`，布局层统一处理非法数值：所有长度、约束与 flex 权重若为 `NaN`、正负无穷或负数，一律按 `0.0` 归一化；有限值钳制到 `MAX_LAYOUT_EXTENT`。`max-*` 为 `None` 才表示无上限，显式非法 `max-*` 按 `0.0` 处理，不静默变成无上限。

### 4. 尺寸约束使用闭区间钳制，冲突时 `min` 优先

设某轴归一化后的最小值 `min` 与最大值 `max`。若最大值缺省，有效上界为 `MAX_LAYOUT_EXTENT`；否则先归一化显式最大值。有效区间定义为：

```text
lower = min
upper = max(max, lower)
constrained(value) = clamp(normalize(value), lower, upper)
```

因此当 `max-width < min-width`（或对应高度）时，最小值获胜，最终尺寸恰为 `min`，不会出现空区间或负尺寸。`min/max` 作用于边框盒尺寸，不改变 `padding` 向 `content_box` 的内缩规则，不因 `border_width` 调整，也不影响 `margin` 盒外占位。

约束同时应用于根节点、显式尺寸、固有尺寸与 flex 分配候选尺寸。若显式尺寸被 `max` 缩小，子项内容区域随之缩小；如果 `padding` 总量大于边框尺寸，继续使用现有 `clamped_content_box` 钳制为零宽高，不产生负值。

### 5. `margin` 占据边框盒外侧空间，不改变 `content_box`

`margin` 是四边统一、非负、有限像素值。一个节点的主轴/交叉轴外框尺寸为：

```text
outer_size = border_size + 2 * margin
```

在父容器中，`gap` 位于相邻子项的外框之间；子项边框盒距其外框起点和终点各 `margin`。节点自身的 `padding`、`content_box`、背景和边框绘制仍只围绕 `border_box`，不把 margin 画进背景或边框。负 margin 不支持，程序化负值归一化为 `0.0`。

主轴自由空间必须扣除子项 margin 与 `gap`：

```text
free_main = container_content_main
          - gap * (child_count - 1)
          - sum(child_final_or_base_main + 2 * child_margin)
```

当 `child_count == 0` 时没有子项也没有 `gap` 消耗。margin 不参与 flex 权重分配，也不会被 grow/shrink 抵消；收缩只能在边框尺寸下界与 margin 之外释放空间。

### 6. 根节点的 margin、自动尺寸与视口关系

根节点是视口的直接 flex 容器，不引入新的定位语义：

- 根节点 `margin = m` 时，其边框盒原点为 `(m, m)`；目标视口与 `clip_rect` 仍从 `(0, 0)` 开始。
- 根未显式设置某轴尺寸时，自动边框尺寸为该轴 `max(0, target_axis - 2 * m)`，再应用该轴 `min/max` 约束。
- 根显式设置某轴尺寸时，直接对显式值应用 `min/max` 约束，不从显式尺寸中再减去 margin；如果显式尺寸加 margin 超出视口，允许溢出并由现有视口裁剪处理。
- 根无 margin 时，两个分支都退化为当前规则：显式尺寸优先，否则使用目标视口尺寸，因此兼容场景完全不变。

根节点未设置宽度/高度且 margin 过大导致自动尺寸为零时，边框盒宽高为零，继续按现有可见性规则不可绘制、不可命中，不 panic。

### 7. 固有尺寸保留现有递归形状，并纳入新约束与 margin

节点的固有尺寸表示在父容器没有给出该轴确定空间时的内容期望尺寸。为保持兼容，递归形状沿用当前实现：

- 有显式宽度/高度时从该显式边框尺寸出发并应用 `min/max`。
- 叶子节点基础的固有尺寸为 `2 * padding`。
- 容器的内容部分：主轴为子项贡献之和，交叉轴为子项贡献最大值；`gap * (child_count - 1)` 按现有实现继续加到两个轴，再叠加容器自身 `2 * padding`。

子项对父固有尺寸的贡献使用其“假设边框尺寸 + `2 * margin`”：

- 计算父容器主轴固有尺寸时，子项假设主轴尺寸取 `flex-basis: Px` 的像素值；若为 `auto`，取显式主轴尺寸；否则递归取其固有主轴尺寸，最后应用子项主轴 `min/max`。`flex-grow`/`flex-shrink` 不改变固有尺寸测量，只在容器内容尺寸确定后分配空间。
- 计算父容器交叉轴固有尺寸时忽略 `flex-basis` 与 `align-items: stretch`，取子项显式交叉尺寸或递归固有交叉尺寸，再应用交叉轴 `min/max` 与 margin。

该规则在全部新属性缺省时退化为当前 `intrinsic_size`，避免间接改变旧组件的自动高度/宽度。

### 8. 单行主轴求解：基准尺寸、迭代增长/收缩与冻结

每个容器只有一条主轴队列，求解步骤如下：

1. **计算内容盒**：由父分配的边框盒和自身 `padding` 得到 `content_box`；其宽高就是容器可分配的主轴/交叉轴内部空间。容器自身尺寸的 `min/max` 已在被父放置或根计算时生效。
2. **计算主轴假设尺寸**：对每个子项，按 `flex-basis` 求基础值：`Px(v)` 直接用归一化 `v`；`Auto` 使用显式主轴尺寸（Row 为 `width`，Column 为 `height`），未设置时使用决策 7 的递归固有主轴尺寸。然后对基础值应用子项主轴 `min/max`，得到初始假设主轴边框尺寸。记录其外框尺寸为假设尺寸加 `2 * margin`。
3. **计算初始自由空间**：用决策 5 的公式；`gap` 与 margin 均不作为可伸缩量。若容器没有子项，直接结束。
4. **正自由空间增长**：仅当 `free_main > 0` 且存在未冻结子项的 `flex-grow > 0` 时进入迭代。每轮按未冻结子项的 `grow_i` 比例分配剩余正自由空间，候选尺寸 = 当前尺寸 + `remaining * grow_i / sum_grow`，随后按子项主轴 `min/max` 钳制。候选被上界 `max` 钳制且无法继续增长、或下界使剩余空间符号改变的项按确定规则冻结；下一轮只对未冻结项重新计算剩余自由空间。冻结至少减少一个未冻结项，最多执行 `child_count` 轮；若所有可增长项冻结后仍有剩余，该剩余保留给 `justify-content`。
5. **负自由空间收缩**：仅当 `free_main < 0` 且存在未冻结子项的 `flex-shrink > 0` 且初始假设主轴边框尺寸大于零时进入迭代。每轮使用缩放权重 `weight_i = shrink_i * initial_hypothetical_main_i`，在未冻结且权重为正的子项间按 `weight_i / sum_weight` 分摊负自由空间；候选尺寸钳制到子项主轴 `min/max`。命中下界 `min` 的子项冻结，重新计算剩余负空间并只对未冻结项分配。最多执行 `child_count` 轮。若所有收缩权重为零或全部冻结后仍为负，保留溢出，不强行把子项压到非法负尺寸。
6. **最终自由空间**：以每个子项最终主轴边框尺寸重新套用决策 5 公式得到 `final_free_main`。该值可以是负数，供主轴分布使用；任何 grow/shrink 调整后仍受 `min/max` 约束，不再次突破约束。

自由空间与权重累计使用 `f64` 进行中间计算并钳制回 `MAX_LAYOUT_EXTENT`，分配结果保存为有限 `f32`。迭代必须由冻结集合或轮次上限保证终止；当权重和为零时直接跳过分配。`flex-basis: Px` 覆盖主轴 `width`/`height`，但交叉轴仍读取对应交叉属性；`flex-basis: auto` 时显式主轴尺寸优先于固有能力。

由于缺省 `grow = 0`、`shrink = 0`、`basis = auto`，旧场景不会进入增长或收缩分配，最终主轴尺寸就是显式尺寸或固有尺寸，保持当前坐标。

### 9. 主轴布局使用 `justify-content`

`final_free_main` 是主轴分布的唯一空间来源。设子项数为 `n`，子项主轴外框尺寸为 `outer_i = final_border_main_i + 2 * margin_i`，基础 cursor 从 `content_box` 主轴起点开始。`justify-content` 的间距与起始偏移如下：

| 值 | 正自由空间（`free > 0`） | `free <= 0` 或单子项退化 |
|---|---|---|
| `flex-start` | 起始偏移 `0`，项间只保留 `gap` | 起始偏移 `0`，允许向末端溢出 |
| `flex-end` | 起始偏移 `free` | 起始偏移 `free`，负值表示向首端溢出 |
| `center` | 起始偏移 `free / 2` | 起始偏移 `free / 2` |
| `space-between` | `n > 1` 时每两个相邻外框额外分配 `free / (n - 1)`；`n <= 1` 时按 `flex-start` | 按 `flex-start` |
| `space-around` | 每项槽位两侧各分配 `free / (2 * n)`，相邻项之间的总余量合计为 `free / n`；`n == 1` 时等价居中 | 按 `center` |
| `space-evenly` | 首端、每两个相邻项之间、末端各分配 `free / (n + 1)`；`n == 1` 时等价居中 | 按 `center` |

任何分布下，相邻子项间始终先保留样式 `gap`，额外的 `space-*` 余量叠加在 `gap` 上；`gap` 不会出现在首端或末端。自由空间可以为负：`flex-end` 与 `center` 使用原始负值产生首端溢出，`space-between` 回退到 `flex-start`，`space-around` 与 `space-evenly` 回退到 `center`。空子列表不做分布。最终边框起点等于主轴外框起点加该侧 `margin`。

### 10. 交叉轴尺寸与 `align-items`

单行交叉轴没有 flex 行换行。对每个子项先求交叉轴边框尺寸：

- 若设置了显式交叉尺寸（Row 为 `height`，Column 为 `width`），取归一化显式值并应用子项交叉轴 `min/max`。
- 若未设置显式交叉尺寸，先取决策 7 的递归固有交叉尺寸并应用 `min/max`。
- 当解析后的 `align-items == Stretch` 且子项没有显式交叉尺寸时，拉伸候选边框尺寸为 `max(0, container_content_cross - 2 * margin)`，再应用子项交叉轴 `min/max`。如果 `max` 将拉伸结果钳小，子项保持交叉轴起点对齐，不自动居中。
- 当 `align-items == Stretch` 但子项已经显式设置交叉尺寸时，不覆盖显式值，并按交叉轴起点对齐。其余 `flex-start`、`flex-end`、`center` 不拉伸任何子项。

完成尺寸后，以子项交叉轴外框尺寸 `outer_cross = border_cross + 2 * margin` 在容器 `content_box` 的交叉轴区间内定位外框：

- `flex-start`、以及 `stretch` 下显式尺寸/被约束钳小的项：外框起点等于内容盒交叉起点。
- `flex-end`：外框终点等于内容盒交叉终点，即外框起点 = `content_end - outer_cross`。
- `center`：外框起点 = `content_start + (content_cross - outer_cross) / 2`。

子项边框盒起点再从其外框起点加 `margin`。对于未设显式尺寸的 `stretch` 项，被拉伸到内容盒减两侧 margin 后，其边框起点为内容起点加 margin。交叉轴超尺寸不截断：`flex-end`/`center` 可使用有限负偏移产生首端溢出；仍由视口裁剪决定可见性，不引入父容器裁剪。

### 11. 布局树、绘制与命中共用结果，保持不变式

布局求解先确定所有子项的最终主轴/交叉轴边框盒，再把最终 `border_box` 交给现有 `build_node` 递归链路。因此：

- `content_box` 仍由最终 `border_box` 与 `padding` 经 `clamped_content_box` 得到。
- `visible`、`clip_rect`、`stacking_order`、`source_path`、节点标识顺序、背景/边框绘制与 `hit_test` 都不变；它们自然消费新的 `border_box`。
- 容器溢出仍不裁剪子项；`clip_rect` 仍为目标视口。没有显式交叉尺寸且 `stretch` 的默认路径在 margin 为 0 时与旧实现完全一致。
- 节点宽度/高度始终为非负有限值；坐标可以因 `flex-end`/`center` 负自由空间而为有限负值，但不会产生 `NaN`、无穷或负宽高。

### 12. 验证与治理

验证分为六组：

1. 宏与样式模型：所有新增合法声明通过，非法属性/关键字/单位/负值产生 trybuild 编译失败；规则覆盖与 `FlexBasis::Auto` 覆盖有单元测试。
2. 约束与 margin：显式/固有尺寸 clamp、`min > max`、根 margin、内容盒不越界、子项外框与 `gap` 有坐标断言。
3. 主轴 flex：basis 优先级、增长/收缩权重、约束命中后剩余自由空间重分配、默认不收缩、显式零权重、溢出和极端尺寸，包含迭代终止测试。
4. 分布与对齐：六种 `justify-content` 的正/零/负自由空间和零/单/多子项；四种 `align-items`、显式交叉尺寸、margin、stretch 的 max 钳制与溢出。
5. 兼容与跨层：既有 `320 x 200` 布局坐标、显示列表、命中、组件测试、运行期测试、依赖策略、CPU/GPU 垂直切片 PNG 尺寸与 SHA-256 均无回归；新属性场景确认绘制命令与命中共用同一 `border_box`。
6. 文档与审查：更新语言子集、布局几何、架构、蓝图与验证记录；修改 Rust 前按 ECC Rust 规范执行，完成后做安全与代码审查，最终运行 workspace 格式、Clippy、测试、垂直切片和 OpenSpec 严格校验。

本轮不新增 crate，不改变组件 DAG 或依赖方向。任何 GPU/CPU 输出差异都必须先判定为回归并修复，不得通过修改基线掩盖。

## Risks / Trade-offs

- [`flex-shrink` 缺省值与 CSS 不同] → 为保持旧场景的溢出行为，本轮显式采用 `0` 缺省值；文档、宏测试与蓝图必须醒目标注，若未来要改为 CSS 缺省 `1`，应通过版本化兼容变更处理。
- [约束与增长/收缩的迭代可能出现浮点边界抖动] → 使用 `f64` 中间计算、确定冻结顺序与最多 `child_count` 轮上限，并避免依赖哈希遍历顺序；测试关注有限精度容差与终止性。
- [固有尺寸在交叉轴保留既有 `gap` 加法，行为不完全是 CSS] → 这是当前实现的兼容约束，本轮只把 margin/flex-basis/min/max 纳入同一递归公式，并在文档中明确，不顺便重写固有尺寸模型。
- [拉伸只对显式未设交叉尺寸的项生效，显式尺寸在 stretch 下按起点对齐] → 与当前行/列行为及本轮边界一致；若需要 CSS 的 `align-self` 或复杂自动尺寸，留到后续迭代。
- [负自由空间的 `center`/`flex-end` 会产生负坐标] → 允许有限负坐标而保持宽高非负，符合现有半开矩形与视口裁剪模型，也保留溢出可见性；不得把坐标钳到零而改变对齐语义。
- [布局规则增长可能提高 `layout.rs` 复杂度] → 将约束归一化、固有尺寸、主轴弹性分配、交叉轴对齐拆成私有辅助结构与纯函数，保持公开 API 不变并优先通过表驱动测试覆盖。

## Migration Plan

1. 先扩展 `Style`、枚举、重导出与 `style!` 解析/展开，并通过样式级联和编译失败测试锁定语法与缺省值。
2. 在 `rgui-lang/src/layout.rs` 引入归一化约束与子项度量结构，实现 margin、min/max、固有尺寸与根规则；先用无 flex 属性场景确认旧坐标不变。
3. 实现单行主轴 basis、grow/shrink 迭代冻结与 `justify-content`，再实现交叉轴尺寸、stretch 与 `align-items`；补齐算例、冲突、溢出和极端值测试。
4. 运行既有布局、显示列表、命中、组件、运行期、依赖策略与 CPU/GPU 垂直切片回归，确认旧基线像素哈希不变。
5. 更新语言/布局/架构/验证文档与蓝图成熟度，执行 ECC 审查、安全审查和全部质量命令；通过后按 OpenSpec 流程同步和归档，暂不提交或推送。

回滚策略：新增枚举与 `Style` 字段为向后兼容扩展；布局内部求解可按阶段回退到旧游标实现而不改变旧宏语法。若某条实验性 flex 规则导致兼容或数值问题，应在规格批准前明确收敛，而不是在实现阶段静默改变已批准契约。

## Open Questions

无阻塞问题。本轮规格已经明确 `margin` 仅支持四边统一像素值、`flex-shrink` 缺省为 `0`、`flex-basis` 支持 `auto` 与像素值、`align-items` 不包含 `baseline`、溢出由视口裁剪而非父容器裁剪处理。若希望在实现前增加逐边 margin、`flex-wrap`、百分比或 `align-self`，应在规格审批时提出并修订规格。
