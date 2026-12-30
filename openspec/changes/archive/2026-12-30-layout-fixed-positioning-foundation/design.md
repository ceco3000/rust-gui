# Design

## Context

当前 `rgui-lang/src/style.rs` 已公开 `Position::{Static, Relative, Absolute}` 与 `Inset::{Auto, Px(f32), Percent(f32)}`，`Style::apply_over` 对 `position` 与四边 inset 逐字段级联。`rgui-macros/src/css.rs` 接受 `position: static|relative|absolute`，并在编译期展开为公开枚举字面量。

`rgui-lang/src/layout.rs` 在 `compute_layout` 中按源树建立 `LayoutTree`：`LayoutBuilder::build_node` 使用父节点正常流 `content_box` 进行 flex 布局，`intrinsic_size` 汇总子节点贡献，绝对定位节点通过最近定位祖先或视口的包含块求解，`apply_visual_geometry` 在正常流/绝对定位几何上累计本地 `relative_offset` 并重算 `clip_rect`/`visible`，`apply_stacking_order` 只按源先序与显式整数 `z-index` 排序。`LayoutTree::display_list` 与 `hit_test` 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`。

本轮在相同管线上增加固定定位阶段。核心是把“绝对定位包含块”“固定定位视口包含块”“正常流父内容盒”“祖先相对偏移累计”“祖先裁剪链”分开传递，避免把固定节点放入 flex 分配或让祖先视觉偏移/隐藏裁剪污染固定子树；同时保留源树关系、节点身份与最终视觉几何单一真值。

## Goals / Non-Goals

**Goals:**

- 公开 `Position::Fixed`，让 `style!` 接受 `position: fixed`，保持类型 trait、级联、有符号 inset 与编译期诊断契约。
- 让 `Position::Fixed` 始终使用目标视口作为包含块，不受任何祖先定位或盒模型影响；根节点固定同样使用目标视口。
- 让固定节点脱离 flex 正常流与父级固有尺寸，同时保留源树父子关系、`source_path`、子节点顺序和确定性身份。
- 复用绝对定位的确定性单轴 inset 求解、`box-sizing`、`min/max` 与百分比包含块规则，保持固定节点自身 `relative_offset` 恒为零。
- 让固定子树隔离祖先相对视觉偏移与祖先 `overflow: hidden` 裁剪；固定节点自身 `overflow: hidden` 只裁剪正常流与绝对定位后代，不裁剪后续固定定位后代；嵌套固定定位始终重新锚定视口。
- 让固定节点成为绝对定位后代的最近定位祖先，其解析后正常流 `content_box` 作为后代绝对定位包含块。
- 保持层叠、最终几何、裁剪、可见性、显示列表、命中与 CPU/GPU 双后端一致，保证数值安全、缺省兼容与无新依赖/`unsafe`/动态引擎。

**Non-Goals:**

- 不实现 `position: sticky`、完整 CSS 固定定位包含块选择（`transform`、`filter`、`contain`、滚动容器等）、自动外边距/自动居中、完整 shrink-to-fit、块格式化上下文或 CSS 过约束双向求解。
- 不实现 `transform`/`translate`、滚动偏移、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、输入路由或焦点系统。
- 不改变 `Length` 非负契约，不让固定定位自动创建层叠上下文，不改变既有 `z-index` 分组规则，不引入新依赖或运行期解析。

## Decisions

### 1. 公开类型与编译期宏语法

在 `rgui-lang/src/style.rs` 将公开枚举扩展为：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
}
```

`Style`、`Inset` 与 `Style::apply_over` 的字段和逐字段 `or` 级联保持不变；显式 `Some(Position::Fixed)` 与既有变体一样覆盖旧值，`None` 保留前值。`rgui-lang/src/lib.rs` 继续从根模块重导出 `Position`，保证调用方可直接构造与匹配 `Position::Fixed`。

在 `rgui-macros/src/css.rs` 为 `PositionSpec` 增加 `Fixed`，使 `parse_position` 大小写敏感地接受 `fixed` 并直接展开为 `rgui_lang::Position::Fixed`。`sticky`、空值、错误大小写与额外 token 继续编译失败；不保存源字符串，不引入运行期解析。原先把 `position: fixed` 视为失败的测试改为通过用例，并保留 `sticky` 等失败断言与诊断语境检查。

### 2. 固定定位始终以目标视口为包含块

布局遍历为每个节点传递两个不同的包含块参照：

- `absolute_containing_block`：供 `Position::Absolute` 节点使用；由最近 `Relative`/`Absolute`/`Fixed` 祖先的正常流 `content_box` 或目标视口提供，`Fixed` 祖先也参与建立该参照。
- 目标视口 `viewport_rect`：供 `Position::Fixed` 节点直接使用，不随祖先定位、祖先相对偏移、祖先绝对偏移、裁剪或可见性变化。

解析某节点样式后：

- 若节点自身为 `Position::Fixed`，其包含块无条件取 `viewport_rect`，不使用传入的 `absolute_containing_block`，也不受父级或任意祖先的 `Relative`/`Absolute`/`Fixed` 影响。根节点为 `Fixed` 时同样以目标视口求解。
- 固定节点的 inset、百分比尺寸、百分比 `min/max` 全部参照目标视口宽高；零尺寸视口的百分比贡献为零，布局仍有限并确定。
- 固定节点自身是定位节点：构建其子节点时，把固定节点完成视口求解后的正常流 `content_box` 作为新的 `absolute_containing_block`，供其绝对定位后代使用；固定节点自身绝不再反过来使用该包含块。
- `Position::Static` 或 position 缺省的祖先继续不建立绝对定位包含块；绝对定位节点仍按既有规则选择最近 `Relative`/`Absolute`/`Fixed` 祖先或视口。

### 3. 脱离正常流并保留源树关系

布局遍历把 `Position::Fixed` 子节点与 `Position::Absolute` 子节点一并从父级正常流参与集合中排除：

- 不参与 flex 行分组、主轴游标推进、`grow`/`shrink`、交叉轴拉伸、`order` 重排、gap 计数、父容器自动尺寸与父级固有尺寸汇总。
- 自动尺寸父容器仅含固定/绝对子节点时，只保留自身 padding 等正常流贡献。
- 每个固定节点仍保留直接父节点、在 `LayoutTree::children` 中的源顺序、`source_path`、源先序与确定性 `LayoutNodeId`。
- 固定节点自身的正常流子节点继续基于其解析后的正常流 `content_box` 排布，百分比尺寸、gap 与相对 inset 参照该内容盒；父子关系与节点身份不因后置求解漂移。

### 4. 复用绝对定位的确定性单轴 inset 求解

固定节点横轴与纵轴分别独立求解，直接复用绝对定位既有规则与辅助函数，避免第二套求解语义：

1. `Inset::Auto` 与缺省 inset 视为未指定；`Some(Inset::Px(..))` 与 `Some(Inset::Percent(..))` 视为已指定，即使底层数值非有限也保留“已指定”语义。
2. 两侧均指定且该轴尺寸为自动时，先按 `max(0, viewport_axis - start_inset - end_inset - 2 * margin)` 求拉伸候选，再应用解析后的 `min/max` 与 `box-sizing`，结果直接作为边框盒尺寸且不叠加 padding。
3. 两侧均指定且尺寸明确时使用明确尺寸，不拉伸；过约束时起始侧优先（`left` 优先于 `right`，`top` 优先于 `bottom`）。
4. 仅一侧指定时按该侧锚定；仅终点侧指定时使用 `viewport_axis - end_inset - margin - border_size`。
5. 两侧均未指定时落在视口起始边并计入非负 `margin`；横轴为 `viewport.x + margin`，纵轴为 `viewport.y + margin`。
6. 零尺寸视口仍执行两侧指定与尺寸求解判断，百分比贡献为零，宽高保持非负；极端输入经 `f64` 中间精度与安全范围钳制后有限。

固定节点自身的 `NormalizedStyle::relative_offset` 恒为 `(0, 0)`；固定节点位置只由视口求解表达，不通过相对偏移重复计入。

### 5. 固定子树隔离祖先相对偏移与隐藏裁剪

最终视觉几何阶段区分“祖先相对偏移累计”和“有效裁剪基准”：

- 普通节点累计全部祖先的本地 `relative_offset`；固定节点及其固定子树不累计位于该固定节点之上的任何祖先相对偏移，固定节点自身偏移为零，固定子树内部的相对定位节点仍按既有规则累计自身及其内部祖先偏移。
- 嵌套固定定位后代始终重新以目标视口为包含块，并忽略中间祖先（包括固定祖先）的相对偏移；固定子树内部的正常流/绝对节点仍使用固定节点解析后的内容盒完成内部布局。
- 每个节点的有效裁剪链在遇到 `Position::Fixed` 节点时重置为以目标视口为初始基准，祖先 `Overflow::Hidden` 裁剪不再作用于该固定节点及其固定子树；固定子树内部若存在 `Overflow::Hidden` 祖先，仍按既有规则裁剪其正常流与绝对定位后代。
- 固定节点自身的 `Overflow::Hidden` 仍裁剪其正常流后代和绝对定位后代，但遇到后续 `Position::Fixed` 后代时该固定后代重新以视口为初始裁剪基准，因此不被该隐藏固定祖先裁剪。
- 固定节点的定位属性、相对偏移、隐藏裁剪与是否位于视口内均不改变固定包含块身份；固定节点自身仍按目标视口与自身裁剪链（目标视口起始）判断 `visible`。

### 6. 固定节点作为绝对定位祖先与最终几何

固定节点完成视口求解后，其正常流 `content_box` 成为后代绝对定位的最近定位祖先包含块；该内容盒不包含祖先视觉偏移。绝对定位后代按既有规则求解，再与固定子树内部的相对偏移按最终视觉阶段累计；固定节点之上的祖先相对偏移不参与。

最终 `border_box` 由“正常流或绝对/固定定位求解后的边框盒 + 允许范围内的相对偏移累计”产生；`content_box` 始终由最终 `border_box` 按 padding 内缩，宽高非负且不越出边框盒。`visible`、`clip_rect`、`display_list` 与 `hit_test` 只消费同一布局树最终数据，不重新解析样式或重复应用定位。

### 7. 层叠规则独立组合

`Position::Fixed` SHALL NOT 自动创建层叠上下文，与 `Position::Relative`、`Position::Absolute` 一致；根节点始终创建根层叠上下文，非根节点仅在显式整数 `z-index` 时创建。负整数、正常流、正整数分组，同值源先序，以及子上下文原子规则保持不变。固定定位只改变最终几何、裁剪与可见性，不改变 `z_index`、`stacking_context` 或 `stacking_order`。

### 8. 数值安全、确定性与兼容性

- `normalize_inset` 继续把非有限 `Px`/`Percent` 变为数值零并保留 `Some(...)` 的已指定语义，因此固定节点非有限边仍可参与两侧拉伸/起始侧优先判断，但贡献为零。
- 百分比 inset/尺寸乘法、拉伸空间、坐标求解、padding 内缩、裁剪交集与视觉累计使用 `f64` 中间值；坐标与尺寸钳制到 `MAX_LAYOUT_EXTENT`，宽高下限为零。
- 零视口、极端 inset、极大 margin/偏移、嵌套固定定位与连续两次布局不得 panic 或产生非确定、非有限矩形；所有最终坐标、边界与裁剪矩形有限，`content_box` 不越出 `border_box`。
- 缺省样式、相对定位、绝对定位与既有 `320 x 200` 垂直切片、裁剪、层叠和 CPU/GPU 像素基线保持兼容；固定场景继续生成单一 `DisplayList` 并由 CPU 与 GPU 后端共同消费，容差保持一致。

## Risks / Trade-offs

- [简化固定包含块] → 按本轮规格始终使用目标视口，不处理 `transform`/`filter`/`contain`/滚动容器等完整 CSS 条件；规则简单、确定且可测，文档明确边界。
- [固定子树裁剪重置] → 遇到固定节点即重置祖先隐藏裁剪与相对偏移累计基准，保证固定浮层可逃逸祖先裁剪；不实现滚动容器与滚动偏移，后续可单独扩展。
- [嵌套固定定位重复锚定] → 每个固定后代均重新以视口为包含块并忽略中间祖先偏移，可能与完整 CSS 的复杂条件存在差异，但当前阶段语义明确、可验证且与最终几何单一真值一致。
- [固定节点作为绝对祖先] → 固定节点内容盒成为后代绝对包含块，使固定容器内绝对排布可组合；代价是布局遍历需同时传递绝对包含块、视口、裁剪基准与相对偏移累计基准。
- [全量布局阶段] → 固定定位增加视口求解、正常流筛选与子树隔离，不做增量布局或缓存优化；当前阶段以确定性、兼容性与单一真值为先。
