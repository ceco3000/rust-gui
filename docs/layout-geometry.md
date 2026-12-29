# 布局与几何查询基础契约

> 文档定位：说明当前布局树、几何查询、命中测试与多行像素 flex 约束求解的基础闭环，供框架迭代与验收对照。本文不把当前局部实现描述为完整布局系统。
> 前置阅读：[架构说明](architecture.md)、[框架开发蓝图](framework-blueprint.md) 第 6.4 节。
> 对应规格：`openspec/specs/layout-flex-wrap/spec.md`、`openspec/specs/layout-constraints-flex/spec.md` 与 `openspec/specs/layout-tree-foundation/spec.md`。
> 版本状态：2026-12-29，在布局树、像素约束与单行 flex 基础上新增多行 flex 子集（`flex-wrap`、`align-content`、`align-self`、`order` 与 `wrap-reverse`）；完整布局能力仍按蓝图继续迭代。

## 1. 当前基础闭环

当前流程以布局结果为统一几何真值：

```text
ViewNode + StyleSheet + RenderTarget
                  |
                  v
           compute_layout
                  |
                  v
              LayoutTree
             /          \
            v            v
   LayoutTree::    LayoutTree::
   display_list       hit_test
```

- `LayoutTree` 保存节点边框盒、内容盒、裁剪区域、可见性、层叠顺序与绘制属性快照。
- `LayoutTree::display_list` 和 `LayoutTree::hit_test` 都只消费同一份布局树，不再各自推算几何。
- `build_display_list` 保留原有函数签名，作为 `compute_layout(...).display_list()` 的兼容包装。
- 当前闭环覆盖固定像素、行/列排列、统一 `margin`/`padding`、`gap`、像素 `min/max` 约束、`flex-basis`/`flex-grow`/`flex-shrink`、`justify-content`、`align-items`、`flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、行盒 `align-content`、`align-self`、稳定视觉排序 `order`、视口裁剪和基础命中测试；不代表完整 CSS 布局、滚动系统或交互运行时已经完成。

## 2. 公开 API

所有无副作用查询和构造入口均标注 `#[must_use]`。

| API | 所属 crate | 当前语义 |
|---|---|---|
| `Point`、`Point::new(x, y)`、`Point::is_finite()` | `rgui-graphics-core` | 表示逻辑坐标点；`is_finite` 同时检查 `x` 与 `y` 是否为有限浮点值。 |
| `Rect::contains(Point)` | `rgui-graphics-core` | 按左/上包含、右/下不包含的半开区间 `[x, x + width) × [y, y + height)` 判断点是否在矩形内；非有限点或非正面积矩形返回 `false`。 |
| `Rect::intersection(Rect)` | `rgui-graphics-core` | 返回两个有限正面积矩形的交集；仅边界接触或零面积结果返回 `None`。 |
| `Rect::intersects(Rect)` | `rgui-graphics-core` | 复用 `intersection`，仅当交集具有正面积时返回 `true`。 |
| `compute_layout(root, sheet, target)` | `rgui-lang` | 解析样式并计算完整 `LayoutTree`；相同输入产生确定结果。 |
| `LayoutTree::target()` / `root()` / `nodes()` | `rgui-lang` | 查询目标视口、根节点 ID 和按先序插入顺序保存的扁平节点表。 |
| `LayoutTree::node(id)` / `parent(id)` / `children(id)` | `rgui-lang` | 按 ID 查询节点、父节点和直接子节点；未知 ID 返回 `None`。 |
| `LayoutTree::display_list()` | `rgui-lang` | 按层叠顺序升序仅遍历可见节点，从布局快照生成绘制列表；每条命令携带该节点的裁剪区域。 |
| `LayoutTree::hit_test(point)` | `rgui-lang` | 对有限点按层叠顺序降序查找首个同时满足可见、裁剪包含与边框盒包含的节点；无命中返回 `None`。 |
| `LayoutNode` | `rgui-lang` | 公开 `id`、`parent`、`children`、`tag`、`source_id`、`source_path`、`border_box`、`content_box`、`clip_rect`、`visible`、`stacking_order`；绘制属性为内部快照。 |
| `LayoutNodeId::index()` | `rgui-lang` | 返回当前节点表的密集 `usize` 下标，便于诊断与索引；不是跨树持久身份。 |
| `build_display_list(root, sheet, target)` | `rgui-lang` | 兼容入口，等价于 `compute_layout(root, sheet, target).display_list()`。 |

## 3. `320 x 200` 示例坐标

使用以下节点与样式：

```rust
let sheet = style! { "
    .root { padding: 16px; background-color: #0f172a; }
    .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
    .value { height: 24px; background-color: #e5e7eb; }
    .action { width: 180px; height: 44px; background-color: #2563eb; }
" };
let view_node: ViewNode<()> = view! {
    <Column class="root">
        <Panel class="panel">
            <Label class="value" label="Count: 0" />
            <Button class="action" label="Increment" />
        </Panel>
    </Column>
};

let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
```

对应几何结果：

| 节点 | `border_box` | `content_box` | `clip_rect` | `stacking_order` |
|---|---|---|---|---|
| 根 `Column` | `Rect::new(0.0, 0.0, 320.0, 200.0)` | `Rect::new(16.0, 16.0, 288.0, 168.0)` | `Rect::new(0.0, 0.0, 320.0, 200.0)` | `0` |
| `Panel` | `Rect::new(16.0, 16.0, 288.0, 168.0)` | `Rect::new(32.0, 32.0, 256.0, 136.0)` | 同上 | `1` |
| `Label` | `Rect::new(32.0, 32.0, 256.0, 24.0)` | 与边框盒相同 | 同上 | `2` |
| `Button` | `Rect::new(32.0, 68.0, 180.0, 44.0)` | 与边框盒相同 | 同上 | `3` |

其中 `Label` 在列布局中自动占满父内容宽度并采用固有高度 `24px`；相邻子节点之间插入 `12px` 间距，因此 `Button` 的顶部为 `32 + 24 + 12 = 68`。

## 4. 盒模型与布局语义

- 坐标原点在左上角，`x` 向右递增，`y` 向下递增，单位当前为逻辑像素。
- `border_box` 是布局、绘制与命中共同使用的统一边界；绘制命令矩形与命中测试都直接读取该字段。
- `content_box` 将 `border_box` 按四边相同的 `padding` 向内收缩；`border_width` 是绘制属性，当前不缩小内容盒。

### 4.1 外边距、外框与根节点

- `margin` 是统一四边外边距，位于边框盒之外：`outer_size = border_size + 2 * margin`；`margin` 不进入 `content_box`，也不参与 grow/shrink 权重。
- `gap` 位于相邻子项外框之间，末尾不追加；相邻项间的距离是基础 `gap` 与主轴分布额外间距之和。
- 根节点 `margin = m` 时，根边框原点为 `(m, m)`；未显式设置宽高时，自动尺寸为 `max(0, target_axis - 2 * m)` 后再应用该轴 `min/max`；显式尺寸直接应用 `min/max`，不再扣减 `margin`。
- 根的 `clip_rect` 始终保持完整视口 `Rect::new(0.0, 0.0, target.width, target.height)`，不随根 `margin` 收缩。

### 4.2 尺寸约束与固有尺寸

- 每个轴的有效约束是闭区间 `[min, max]`；`max` 缺省时有效上界为 `MAX_LAYOUT_EXTENT`；当 `max < min` 时以 `min` 优先，令有效上界不小于下界，结果等于 `min`。
- 约束统一作用于根尺寸、显式尺寸、固有尺寸与 flex 候选尺寸（含 `flex-basis` 与主轴/交叉轴分配结果）。
- 当前叶节点固有尺寸只包含自身 `padding`，不测量文本或图片；容器的固有尺寸由子项外框贡献、统一 `padding` 与 `gap` 合成，主轴累加子项外框，交叉轴取最大子项外框。
- 子项外框贡献包含 `margin`：`border_size + 2 * margin`；主轴方向优先使用 `flex-basis: Px`，其次显式主轴尺寸，再次递归固有尺寸，最后应用主轴 `min/max`。
- `320 x 200` 示例在未声明任何新属性时坐标保持不变，仍与第 3 节表格一致。

### 4.3 主轴基准、自由空间与 grow/shrink

- 主轴基础边框尺寸优先级：`flex-basis: Px` 最高，其次是显式主轴尺寸，其次递归固有主轴尺寸；候选值随后应用主轴 `min/max`。
- 单行容器或换行后的每个非空行独立求解：初始自由空间为 `container_content_main - gap * (line_item_count - 1) - sum(child_outer_main)`，其中 `child_outer_main = initial_main + 2 * margin`，容量取容器内容主轴尺寸。
- 正自由空间按 `flex-grow` 权重分配给未冻结子项；子项命中 `min`/`max` 后冻结在边界值，剩余空间继续按权重分配给未冻结项，迭代上限为子项数量；全部增长权重为 `0` 时保留初始尺寸与溢出。
- 负自由空间仅对 `flex-shrink > 0` 且初始主轴边框尺寸为正的项收缩，权重为 `flex-shrink * initial_main`；命中 `min`/`max` 后冻结，迭代上限为子项数量；全部收缩权重为 `0` 或全部被 `min` 冻结时保留有限溢出。
- `flex-shrink` 缺省值为 `0`（不同于 CSS 缺省 `1`），因此未声明收缩的旧场景不会自动缩小；显式收缩才会消耗负自由空间。
- 换行容器中一行的 grow/shrink 结果与自由空间不会泄漏到其他行；分组发生在 grow/shrink 之前，依据初始外框主轴尺寸（见 4.7）。

### 4.4 `justify-content` 主轴分布

- `flex-start`：首项贴内容主轴起点；`flex-end`：余量移向首端，尾项贴内容主轴终点；`center`：余量左右各半。
- `space-between`：首尾贴边，剩余空间均分到相邻项之间；`space-around`：每项两侧各得半分槽位余量；`space-evenly`：首端、项间与末端均分全部余量。
- 自由空间为正时，`space-between` 单子项等价 `flex-start`，`space-around`/`space-evenly` 单子项等价居中；零子项无偏移。
- 自由空间小于等于零时：`flex-start`/`space-between` 使用零偏移，`flex-end` 使用原始自由空间，`center`/`space-around`/`space-evenly` 使用一半自由空间（可能产生有限负坐标与首端溢出）。
- 单行容器与多行中的每一行独立复用同一套 `justify_offsets` 规则，额外间距叠加在该行基础 `gap` 上，行首与行尾不注入 `gap`。
- **算例与规格笔误说明：** 容器内容主轴宽 `300px`、三个外框宽各 `50px`、`gap: 10px` 时，初始自由空间为 `300 - 150 - 20 = 130px`。`space-between` 每对相邻外框的额外间距为 `130 / (3 - 1) = 65px`；`space-evenly` 的首端/项间/末端额外间距均为 `130 / (3 + 1) = 32.5px`，基础 `gap: 10px` 始终保留。已批准规格中该场景的 `35px`/`12.5px` 为算术笔误，实现与测试按 `65px`/`32.5px` 执行；为保持已批准规格摘要不变，未修改 `spec.md`。

### 4.5 `align-items` 交叉轴对齐与拉伸

- 本节描述单行容器，以及换行容器内每个行盒中的交叉轴对齐；换行容器中的 `container_content_cross` 替换为所在行盒的最终交叉尺寸（见 4.8 与 4.9）。
- 交叉轴显式尺寸直接应用交叉轴 `min/max`，不参与拉伸；未显式设置交叉尺寸且 `align-items: stretch` 时，边框交叉尺寸取 `max(0, container_content_cross - 2 * margin)` 后再应用交叉轴 `min/max`。
- 被 `max` 钳小的 `stretch` 子项保持交叉轴起点对齐，不会因剩余空间自动居中。
- 非 `stretch` 子项及 `stretch` 下的显式尺寸子项按外框定位：`flex-start` 的边框起点为内容起点加 `margin`；`flex-end` 使外框终点贴合内容终点；`center` 使用 `(content_cross - outer_cross) / 2` 的偏移后再加 `margin`。
- `FlexDirection::Column` 中主轴为高度、交叉轴为宽度；`FlexDirection::Row` 中主轴为宽度、交叉轴为高度，两方向共用同一套求解规则。
- 超尺寸子项允许有限负坐标溢出，不产生负宽高，也不新增父容器裁剪；可见性仍由视口交集决定。

### 4.6 `order` 稳定视觉排序

- `Style::order` 为 `Option<i32>`，布局缺省值为 `0`；仅改变子项视觉定位顺序，不改变 `LayoutTree::children`、`source_path`、`stacking_order`、节点插入顺序、绘制层叠或命中层叠。
- 布局按 `(order, source_index)` 对子项做稳定排序：`order` 小者先定位，相等 `order` 保持原始子项顺序；比较直接使用 `i32` 的字典序，不执行 `i32` 减法，因此 `i32::MIN` 与 `i32::MAX` 不会溢出。
- 求解完成后按原始 `source_index` 写回 `border_box`，递归建树仍按原始子项顺序进行；`order` 不改变层叠顺序。

### 4.7 换行分组与每行主轴求解

- `nowrap` 始终生成单行并忽略 `align-content`；`wrap` 与 `wrap-reverse` 按稳定视觉顺序对子项做单次前向贪心扫描分组。
- 分组前先计算每个子项的初始主轴边框尺寸（`flex-basis: Px` → 显式主轴尺寸 → 递归固有尺寸，再应用主轴 `min/max`）与外框主轴尺寸 `border_main + 2 * margin`；分组依据初始外框尺寸与统一 `gap`，不受后续 grow/shrink 影响。
- 当前行非空且 `current_outer + gap + item_outer > content_main_size` 时换行；相等（精确贴合）不换行。结果为空容器不建行；首个超宽子项无条件进入空行，后续同尺寸项各自新行；零尺寸容器中每个非空项独占一行，不产生空行或死循环。
- 每个非空行独立调用 `resolve_flex_main` 与 `justify_offsets`：以容器内容主轴尺寸与统一 `gap` 计算该行自由空间、grow/shrink 冻结迭代与六种 `justify-content` 分布。行内相邻项之间保留基础 `gap` 并叠加分布余量，行首/行尾不注入 `gap`。

### 4.8 `align-content` 行盒交叉尺寸与分布

- `align-content` 仅在 `wrap`/`wrap-reverse` 下生效；`nowrap` 忽略它并保持既有单行几何。空容器没有行盒，不产生偏移。
- 每行初始交叉尺寸取该行子项假设外框交叉尺寸的最大值；假设交叉尺寸来自显式交叉尺寸或递归固有交叉尺寸，外框尺寸为 `border_cross + 2 * margin`。交叉轴自由空间为 `free = content_cross - sum(initial_line_cross) - gap * (line_count - 1)`，行首、行尾与容器端点不注入 `gap`。
- `stretch`：`free > 0` 时把 `free / line_count` 平均加到每行最终交叉尺寸，不增加额外行间距；`free <= 0` 时保持初始行高并回退起点对齐。
- 其余六种模式保持初始行高并定位行盒：`flex-start` 起点偏移 `0`；`flex-end` 起点偏移 `free`；`center` 起点偏移 `free / 2`；`space-between` 行间额外间距 `free / (line_count - 1)`（单行退化为 `0`）；`space-around` 首端偏移 `free / (2 * line_count)`、行间额外间距 `free / line_count`；`space-evenly` 首端与行间额外间距均为 `free / (line_count + 1)`。
- 非正自由空间回退：`stretch`/`flex-start`/`space-between` 起点偏移 `0`；`flex-end` 起点偏移 `free`；`center`/`space-around`/`space-evenly` 起点偏移 `free / 2`，可能产生有限的负坐标或首端溢出。
- 单行容器启用 `wrap` 时仍按行盒语义处理：`space-between` 等价 `flex-start`，`space-around`/`space-evenly` 等价 `center`，`stretch` 将正自由空间分配给唯一行盒。
- 统一 `gap` 同时充当相邻行盒的基础交叉间距；行盒分布的额外余量叠加在基础 `gap` 上，不提供独立 `row-gap`/`column-gap`。

### 4.9 `align-self` 行内交叉轴对齐与行级拉伸

- `AlignSelf::Auto` 回退父级 `align-items`；`Stretch`/`FlexStart`/`FlexEnd`/`Center` 分别映射到对应 `AlignItems` 行为并覆盖父级默认值。
- 显式交叉尺寸项直接应用交叉轴 `min/max`，不参与拉伸；未显式设置交叉尺寸且有效对齐为 `stretch` 时，边框交叉尺寸取 `max(0, final_line_cross - 2 * margin)` 后再应用交叉轴 `min/max`，拉伸相对所在行盒的最终尺寸而非容器高度。
- `stretch`/`flex-start` 在行内以交叉轴流向起点对齐；`flex-end` 使外框终点贴合行盒流向终点；`center` 使用 `(final_line_cross - outer_cross_actual) / 2`。被 `max` 钳小或显式交叉尺寸的 `stretch` 项保持流向起点对齐，不会自动居中。
- **算例与规格笔误说明：** 已批准规格的“多行下 stretch 使用所在行高度而非容器高度”场景中，第一行最终行高为 `30px`，子项 `A` 高 `30px`、`align-self: flex-end` 且 `margin` 为 `0`，其相对行起点的偏移为 `30 - 30 = 0px`；规格文本写成 `10px` 为笔误。实现、测试与文档按 `0px` 执行；为保持已批准规格摘要不变，未修改 `spec.md`。

### 4.10 `wrap-reverse` 反向交叉轴

- `wrap-reverse` 保持 `order`、换行分组、行内主轴顺序与 `justify-content` 不变，把交叉轴流向定义为从物理交叉轴终点指向起点：`Row` 中首行靠近内容盒物理底部、后续行向上堆叠；`Column` 中首行靠近内容盒物理右侧、后续行向左堆叠。
- 物理映射：`line_start = content_cross_start + content_cross_size - flow_start - final_line_cross`，其中 `flow_start` 从 `align-content` 流向起点偏移开始，并在每行后增加 `final_line_cross + gap + cross_extra_between`。`align-content` 的 `flex-start`/`flex-end`/`center`/`stretch` 与分布余量均按反转后的流向解释，`direction: row-reverse` 不在本轮范围内。
- 行内子项同样按反转流向解释：`flex-start`/`stretch` 贴行盒物理终点侧（Row 为底部、Column 为右侧），`flex-end` 贴物理起点侧（Row 为顶部、Column 为左侧），`center` 在行盒范围内居中。
- 规格算例：Row 内容盒 `180 x 100`、`gap: 10px`、`wrap-reverse`、`align-content: flex-start`、`align-items: flex-start`，三个宽 `60px` 子项高依次 `30px`、`10px`、`10px`；首行两项位于物理纵坐标 `70..100`（高 `30px` 项 `y = 70`、高 `10px` 项 `y = 90`），第二行位于 `50..60`，剩余 `50px` 留在物理顶部。Column 下方向对称映射到物理右侧向左堆叠。

### 4.11 统一 `gap` 与固有尺寸边界

- 统一 `gap` 同时作为同一行相邻子项的主轴间距与相邻行盒之间的基础交叉间距；行首、行尾及容器端点不注入 `gap`。`justify-content` 的额外主轴余量叠加在行内基础 `gap` 上，`align-content` 的额外交叉余量叠加在行间基础 `gap` 上。
- `intrinsic_size` 保持既有单行公式且不感知换行：主轴累加各子项外框贡献并加上 `(n - 1) * gap`，交叉轴取最大子项外框贡献但既有实现同样计入 `(n - 1) * gap`，两轴再统一加 `2 * padding` 并应用 `min/max`；显式宽高直接钳制返回。`flex-wrap`、`align-content`、`align-self` 与 `order` 不改变固有尺寸推断。
- 自动尺寸容器在获得有限内容主轴尺寸前不会按父级可用宽度宣称完成换行拟合；只有实际布局容器拥有有限内容主轴尺寸后才按 4.7 分组。例如无内边距、`gap: 10px`、三个外框 `60 x 20` 子项的自动尺寸 `wrap` Row，固有尺寸为 `200 x 40`（交叉轴高度包含两个 `10px` 间隔），其 `border_box` 为 `200 x 40`。

## 5. 裁剪与可见性

- 当前每个节点的 `clip_rect` 都等于目标视口 `Rect::new(0.0, 0.0, target.width, target.height)`，尚未引入祖先裁剪、`overflow` 或滚动视口。
- 节点边框盒必须同时具有正宽高并与视口产生正面积交集，才会标记为 `visible = true`。
- 完全越界的节点为 `visible = false`，不产生绘制命令，也不参与命中。
- 部分越界的节点保持完整原始 `border_box`，但绘制使用视口裁剪、命中同时检查视口裁剪，因此裁剪区外的部分既不可见也不可命中。
- 仅与视口边界接触、没有正面积交集的节点视为完全越界；零尺寸节点同样不可见。

## 6. 层叠顺序与命中测试

- 节点按先序插入顺序获得递增的 `stacking_order`；根节点为 `0`，后续节点依次递增。
- 绘制列表按 `stacking_order` 升序生成，后插入的节点覆盖先插入的节点。
- 命中测试按 `stacking_order` 降序扫描，因此重叠的兄弟节点由靠后的节点胜出，子节点覆盖父节点时由子节点胜出。
- 命中条件为：查询点有限、节点可见、`clip_rect.contains(point)` 为真、`border_box.contains(point)` 为真。
- 左右边界按半开语义处理：恰好位于左边界或上边界可以命中，恰好位于右边界或下边界不命中。
- 是否设置背景色、边框或透明度不影响命中资格；透明节点仍可命中。
- 命中只返回单个 `LayoutNodeId`，当前不执行事件冒泡、祖先回退、捕获、禁用判定或焦点处理。

## 7. 标识与确定性

- `LayoutNodeId` 仅在单次 `LayoutTree` 内唯一，类型表示当前节点表中的密集下标。
- `LayoutNode::source_path` 是从视图根到该节点的子节点下标路径；`source_id` 可以重复，不能单独作为节点身份。
- 相同 `ViewNode`、`StyleSheet` 与 `RenderTarget` 重复执行 `compute_layout`，产生相同的节点顺序、几何、可见性与层叠顺序。
- `LayoutNodeId` 不承诺跨重算、跨重排或跨状态更新稳定；稳定业务身份与增量复用留待后续迭代。

## 8. 数值归一化与安全行为

- 非有限（`NaN`、正负无穷）或负的长度值统一归一化为 `0.0`。
- 单项长度上限为 `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`；累加与乘法先提升到 `f64` 再钳制到 `[0, MAX_LAYOUT_EXTENT]`，避免有限输入溢出成无穷。
- 过量 `padding` 时，内容盒左右、上下边界分别钳制在边框盒内部，必要时宽高收缩为 `0.0`。
- 结果中的所有布局矩形保持有限，宽高非负，`content_box` 不越出 `border_box`。
- `Rect::contains` 与 `Rect::intersection` 对非法矩形或非有限值返回 `false` / `None`；`hit_test` 对非有限查询点返回 `None`，不 panic。

## 9. 尚未实现的完整布局能力

当前明确未实现：百分比尺寸与百分比边距/约束、`em`/`rem`/`calc()`、`auto` 外边距与约束、宽高比、完整 `flex` 的剩余能力（基线对齐、`box-sizing`、独立 `row-gap`/`column-gap`、wrap-aware 固有尺寸、`direction`/书写模式等）、`grid`、绝对/固定/粘性定位、`overflow`、滚动、嵌套裁剪、`z-index` 与独立层叠上下文、RTL/逻辑属性、DPI 与像素网格对齐、文本测量、图片固有尺寸、增量布局与稳定节点身份、输入路由、焦点与 IME，以及无障碍几何桥接。

这些能力的目标、契约和迭代判据见 [框架开发蓝图](framework-blueprint.md) 第 6.4 节；本轮实际验证证据见 [验证记录](verification.md) 第 15 节。
