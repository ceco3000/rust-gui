# 布局与几何查询基础契约

> 文档定位：说明当前布局树、几何查询与命中测试的基础闭环，供框架迭代与验收对照。本文不把当前局部实现描述为完整布局系统。
> 前置阅读：[架构说明](architecture.md)、[框架开发蓝图](framework-blueprint.md) 第 6.4 节。
> 对应规格：`openspec/changes/layout-tree-hit-testing-foundation/specs/layout-tree-foundation/spec.md`。
> 版本状态：2026-12-29，布局树、几何查询与命中测试基础闭环已实现并验证；完整布局能力仍按蓝图继续迭代。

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
- 当前闭环只覆盖固定像素、行/列排列、统一 `padding`、`gap`、视口裁剪和基础命中测试，不代表完整 CSS 布局、滚动系统或交互运行时已经完成。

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
- 行/列布局从父节点 `content_box` 的左上角开始排列；`gap` 只添加在相邻子节点之间，末尾不追加。
- `FlexDirection::Column` 中，子节点有固定 `width` 时使用该宽度，否则占满父内容宽度；高度为固定值或固有高度。
- `FlexDirection::Row` 中，子节点有固定 `height` 时使用该高度，否则占满父内容高度；宽度为固定值或固有宽度。
- 当前叶节点固有尺寸只包含自身 `padding`，不测量文本或图片；容器的固有尺寸由子节点固有尺寸、统一 `padding` 与 `gap` 合成。
- 根节点未显式设置宽高时采用 `RenderTarget` 尺寸；若显式设置则使用样式值，但 `clip_rect` 仍以目标视口为准。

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

当前明确未实现：`margin`、百分比尺寸、`min/max`、宽高比、完整 `flex`（换行、`grow/shrink/basis`、主轴与交叉轴对齐）、`grid`、绝对/固定/粘性定位、`overflow`、滚动、嵌套裁剪、`z-index` 与独立层叠上下文、RTL/逻辑属性、DPI 与像素网格对齐、文本测量、图片固有尺寸、增量布局与稳定节点身份、输入路由、焦点与 IME，以及无障碍几何桥接。

这些能力的目标、契约和迭代判据见 [框架开发蓝图](framework-blueprint.md) 第 6.4 节；本轮实际验证证据见 [验证记录](verification.md) 第 11 节。
