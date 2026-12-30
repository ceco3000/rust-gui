# Design

## Context

当前 `rgui-lang/src/style.rs` 已公开 `Position::{Static, Relative}` 与 `Inset::{Auto, Px(f32), Percent(f32)}`，`Style::apply_over` 对 `position` 与四边 inset 逐字段级联。`rgui-macros/src/css.rs` 只接受 `position: static|relative`，并在编译期展开为公开枚举字面量。

`rgui-lang/src/layout.rs` 在 `compute_layout` 中按源树建立 `LayoutTree`：`LayoutBuilder::build_node` 使用父节点正常流 `content_box` 进行 flex 布局，`intrinsic_size` 汇总子节点贡献，`apply_visual_geometry` 在正常流几何上累计本地 `relative_offset` 并重算 `clip_rect`/`visible`，`apply_stacking_order` 只按源先序与显式整数 `z-index` 排序。`LayoutTree::display_list` 与 `hit_test` 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`。

本轮在相同管线上增加简化绝对定位阶段。核心是把“相对偏移参照”“绝对定位包含块”“正常流父内容盒”分开传递，避免把绝对节点放入 flex 分配后再回写几何；同时保留源树关系、节点身份和最终视觉几何单一真值。

## Goals / Non-Goals

**Goals:**

- 公开 `Position::Absolute`，让 `style!` 接受 `position: absolute`，保持类型 trait、级联、有符号 inset 与编译期诊断契约。
- 使用最近定位祖先的正常流 `content_box` 作为绝对定位包含块；无定位祖先或根节点绝对定位时回退到目标视口。
- 让绝对节点脱离 flex 正常流与父级固有尺寸，同时保留源树父子关系、`source_path`、子节点顺序和确定性身份。
- 实现确定性的横纵轴 inset 求解、自动拉伸、显式尺寸起始侧优先、单侧锚定、默认起始边定位与无负值 `margin` 计入。
- 让绝对节点后代基于其解析后的内容盒布局，让定位祖先相对偏移带动全部后代，并保持裁剪、可见性、显示、命中与层叠规则一致。
- 保证数值安全、缺省与相对定位兼容、CPU/GPU 双后端一致以及无新依赖/`unsafe`/动态引擎。

**Non-Goals:**

- 不实现固定、粘性定位、完整 CSS 包含块选择、自动外边距/自动居中、完整 shrink-to-fit、块格式化上下文或 CSS 过约束双向求解。
- 不实现 `transform`/`translate`、滚动容器/滚动偏移、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、输入路由或焦点系统。
- 不改变 `Length` 非负契约，不让绝对定位自动创建层叠上下文，不改变既有 `z-index` 分组规则，不引入新依赖或运行期解析。

## Decisions

### 1. 公开类型与编译期宏语法

在 `rgui-lang/src/style.rs` 将公开枚举扩展为：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
}
```

`Style`、`Inset` 与 `Style::apply_over` 的字段和逐字段 `or` 级联保持不变；显式 `Some(Position::Absolute)` 与既有 `Static`/`Relative` 一样覆盖旧值，`None` 保留前值。

在 `rgui-macros/src/css.rs` 为 `PositionSpec` 增加 `Absolute`，使 `parse_position` 大小写敏感地接受 `absolute` 并直接展开为 `rgui_lang::Position::Absolute`。`fixed`、`sticky`、空值、错误大小写与额外 token 继续编译失败；不保存源字符串，不引入运行期解析。`rgui-lang/tests/ui/fail/style_invalid_position_absolute.rs` 改为合法通过用例，并新增 `fixed`/`sticky` 等失败断言。

### 2. 最近定位祖先包含块与遍历状态

绝对定位需要一个独立于正常流父子关系的包含块。布局遍历维护两类参照：

- `parent_content_box`：供相对定位 inset、普通后代百分比尺寸/间距与既有 flex 计算使用。
- `absolute_containing_block: Rect`：供绝对节点的 inset 与百分比尺寸使用；初始值为目标视口。

解析某节点样式后：

- 若节点自身为 `Position::Absolute`，其包含块来自祖先传入的 `absolute_containing_block`；自身不会改变自己这次求解的参照。
- 若节点归一化 `position` 为 `Relative` 或 `Absolute`，它成为后代最近定位祖先；构建其子节点时，把该节点解析后的正常流 `content_box` 作为新的 `absolute_containing_block`。对绝对节点而言，“正常流内容盒”指完成绝对定位尺寸与位置求解后、尚未叠加祖先相对视觉偏移的内容盒；对相对节点而言，是正常流内容盒，不含相对偏移。
- 若节点为 `Static` 或 position 缺省，则不建立包含块，子节点继续继承传入的 `absolute_containing_block`。
- 根节点没有祖先，初始包含块为目标视口；根节点自身绝对定位时使用该视口，根节点静态不使后代以根内容盒为包含块。

裁剪、可见性或祖先是否位于视口内不改变包含块选择；包含块矩形的宽高先归一化为有限非负值，零尺寸包含块的百分比 inset 解析为零，但仍视为已指定侧。

### 3. 脱离正常流与源树关系不变量

在父节点的子项预处理中，按已解析的 `position` 把绝对子节点与正常流子节点分开：

- 绝对子节点不进入 `flex_items`、行分组、`resolve_flex_main`、交叉轴拉伸、`grow`/`shrink`、`gap` 计数、主轴游标推进或父级交叉轴尺寸汇总。
- `intrinsic_size` 在计算节点自动尺寸时跳过全部绝对子节点，并在计算主轴 gap 时只按正常流子节点数量扣除间距。仅有绝对子节点的自动父容器只保留 padding 贡献。
- 源视图顺序、直接父子关系、`source_path`、`LayoutTree::children` 顺序与源先序保持。实现先为全部子节点解析样式并确定各自矩形，再按源索引顺序调用 `build_node`，避免因绝对子节点后置而导致节点 ID 或 `source_path` 漂移。
- 绝对节点的 `order` 不参与父级 flex 排序；其 `children` 列表仍保留全部直接子节点，其中子节点自身若为绝对定位也按相同规则脱离其父级正常流。

### 4. 绝对定位尺寸与 inset 确定性求解

对每个轴独立使用相同算法。以下以横轴为例：包含块为 `cb`（`x`、`width`），有效起点 inset 为 `left`，终点 inset 为 `right`，无负值归一化 `margin` 为 `m`。

1. 将 `Inset::Px` 转为 `f64`，将 `Inset::Percent` 按包含块对应轴尺寸乘百分比（除以 `100`）求距离；`Inset::Auto` 与缺省值视为未指定。非有限程序化 inset 已被归一化为数值零，但仍保留“已指定”侧语义。
2. 尺寸是否明确以 `Style.width`/`height` 是否为 `Some` 判断。自动尺寸在两侧均指定时执行拉伸，否则沿用既有自动尺寸/固有尺寸路径。
3. 尺寸求解：
   - 两侧均指定且尺寸为自动：`stretch = max(0, cb.width - left - right - 2 * m)`，再用解析后的 `min-width`/`max-width`（百分比参照 `cb.width`）约束；该结果直接作为边框盒宽度，不再叠加 padding。
   - 其他情况：复用既有 `resolve_border_size` 语义。明确尺寸按 `BoxSizing` 与 `min/max` 求解；自动且不拉伸时以排除绝对子节点后的 `intrinsic_size` 作为候选，再受 `min/max` 约束。百分比尺寸参照 `cb.width`。
4. 原点求解（先按 `f64` 计算，再钳制）：
   - 只要起点侧已指定（包括两侧均指定但尺寸明确导致过约束），该侧优先：`x = cb.x + left + m`；对应纵轴 `left` 为 `top`。
   - 仅终点侧指定：`x = cb.x + cb.width - right - m - width`；对应纵轴使用 `bottom`。
   - 两侧都未指定：`x = cb.x + m`；对应纵轴使用 `cb.y + m`。
5. 纵轴以 `top`/`bottom`、`cb.y`/`cb.height` 执行相同规则：两侧均指定且高度自动时拉伸，宽度/高度下限均为零；显式高度时 `top` 优先于 `bottom`；仅指定一侧时按该侧锚定；两侧均未指定时落在 `cb.y + m`。

最终 `border_box = Rect::new(x, y, width, height)`，`content_box` 继续由最终 `border_box` 经 padding 内缩钳制得到。根节点若为 `Absolute`，以目标视口为 `cb` 执行同一求解；其自动且不拉伸尺寸使用自身固有尺寸，而非默认填充整个视口。

### 5. 本地偏移、后代内容盒与嵌套绝对定位

`NormalizedStyle::relative_offset` 改为仅在 `Position::Relative` 时解析；`Static` 与 `Absolute` 的本地 `relative_offset` 恒为 `(0, 0)`。绝对节点的最终位置来自其 `border_box` 的绝对定位求解，不通过 `relative_offset` 双重表达。

绝对节点的子节点使用“该绝对节点解析后的正常流 `content_box`”作为父内容盒：

- 正常流子节点仍按既有行/列 flex 算法排布，百分比 `width`/`height`、百分比 gap 与相对定位 inset 均参照该内容盒。
- 子节点若为 `Absolute`，其包含块取最近定位祖先；若当前绝对节点自身为定位节点，则其解析后的 `content_box` 即子节点的包含块。
- 祖先定位节点的本地 `relative_offset` 不改写任何后代正常流内容盒，只在 `apply_visual_geometry` 阶段累计；因此相对祖先的视觉偏移会带动其正常流后代与绝对定位后代，绝对祖先的绝对放置也会通过正常流内容盒传递到后代，而相对偏移累计不重复叠加。

### 6. 最终几何、裁剪、显示、命中与层叠

`apply_visual_geometry` 继续以节点正常流 `border_box`（绝对节点已含绝对放置）为基础，叠加自身与全部祖先的本地 `relative_offset`，再生成最终 `content_box`、`clip_rect` 与 `visible`。绝对节点自身 `relative_offset` 为零，因此祖先相对偏移只累计一次。

- 目标视口保持固定；`clip_rect` 为目标视口与路径上全部 `Overflow::Hidden` 祖先最终 `border_box` 的正面积交集，隐藏祖先继续裁剪绝对后代。
- 最终边框盒完全移出裁剪区时保留几何与树关系但 `visible = false`；`display_list` 与 `hit_test` 不重新解析定位。
- `position: absolute` 不自动创建层叠上下文。根节点始终创建，非根节点只有显式整数 `z-index` 创建；绝对节点不改变自身 `z_index`、`stacking_context` 或同值源先序，显示列表与命中继续使用最终 `stacking_order` 与最终几何。

### 7. 数值安全与确定性

- `normalize_inset` 继续把非有限 `Px`/`Percent` 变为数值零并保留 `Some(...)` 的已指定语义，因此非有限边仍可参与两侧拉伸/起始侧优先判断，但贡献为零。
- 百分比 inset/尺寸乘法、拉伸空间、坐标求解、padding 内缩与视觉累计使用 `f64` 中间值；坐标钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`，尺寸/边界钳制到有限安全范围，宽高下限为零。
- 最终矩形所有字段有限，允许负坐标表达向左/向上定位，宽度与高度非负，`content_box` 不越出 `border_box`。极端输入、零尺寸包含块、重复布局不得 panic 或产生非确定结果。

## Risks / Trade-offs

- [简化包含块模型] → 只按最近 `Relative`/`Absolute` 祖先的正常流内容盒选择；不处理滚动容器、`transform`、`filter`、`contain` 等完整 CSS 条件，并在文档中明确。
- [简化过约束与自动尺寸] → 两侧均指定时起始侧优先；自动尺寸仅在同轴两侧均指定时拉伸，否则使用现有固有尺寸路径；不实现自动外边距、自动居中或完整 shrink-to-fit。规则确定、易于测试，后续可单独扩展。
- [隐藏祖先继续裁剪绝对后代] → 沿用当前布局树祖先裁剪链，不实现 CSS 逃逸裁剪的完整条件；保证至少一个明确、可验证且与命中一致的裁剪真值。
- [保留源先序与直接树关系] → 绝对节点虽脱离 flex 正常流，仍按源视图顺序建立节点与层叠先序；调用方可查询真实父子关系，代价是布局器需把“位置求解”与“节点建树顺序”分开处理。
- [全量布局阶段] → 绝对定位增加包含块传递、正常流筛选与后置求解，但不做增量布局或缓存优化；当前阶段以确定性、兼容性与单一真值为先。
