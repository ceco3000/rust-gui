# Design

## Context

当前 `rgui-lang/src/layout.rs` 已把最终 `border_box`、`content_box`、`clip_rect`、`visible` 与 `stacking_order` 写入 `LayoutTree`。`LayoutTree::display_list` 为每个可见节点使用 `Clip::new(node.clip_rect)`，`hit_test` 也同时检查 `node.clip_rect` 与 `node.border_box`。但 `LayoutBuilder::append_node` 仍把每个节点的 `clip_rect` 直接设为目标视口，`Style` 与 `style!` 均无 `overflow` 属性，因此尚未建立容器裁剪与嵌套裁剪区。

本轮在现有建树链路内扩展静态溢出裁剪基础，不引入滚动引擎、新的布局求解阶段、运行期解析器或新 crate。设计重点是：保持样式字段逐项级联；让 `Hidden` 只影响后代；把有效裁剪区作为祖先上下文沿 `build_node` 向下传递；把无正面积交集统一为合法空矩形；并保证绘制与命中继续消费同一份 `LayoutTree` 几何。

## Goals / Non-Goals

**Goals:**

- 公开 `Overflow::{Visible, Hidden}` 与 `Style.overflow: Option<Overflow>`，支持 `style!` 编译期静态语法与非法值诊断。
- 实现 `overflow: hidden` 的后代裁剪、嵌套隐藏祖先逐层求交、视口裁剪组合与 `border_box` 近似。
- 保持自身不裁剪自身、布局几何不因裁剪改变、完全被裁掉节点不可见且不可命中。
- 保证 `clip_rect` 有限且宽高非负，空交集使用确定空矩形；保持缺省路径与现有像素基线兼容。

**Non-Goals:**

- 不实现滚动偏移、滚动容器、滚动条、`overflow-x`/`overflow-y`、自动/滚动/裁剪等其他关键字或 `clip-path`/遮罩。
- 不实现 `z-index`、层叠上下文、绝对/固定/粘性定位、grid、RTL/逻辑属性、文本与图片固有尺寸、增量布局、稳定节点身份、输入路由与焦点系统。
- 不改变 `padding`、`border_width` 与内容盒语义；不通过 `border_width` 缩减排布或裁剪盒。
- 不引入运行期 CSS/HTML/JS 解析器、JIT、tracing GC、`unsafe` 或新第三方依赖。

## Decisions

### 1. 公开类型与逐字段级联

在 `rgui-lang/src/style.rs` 增加并由 `rgui-lang/src/lib.rs` 重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
}

pub struct Style {
    pub overflow: Option<Overflow>,
    // 其余字段保持既有类型
}
```

`Style` 继续保持 `Default + Clone + PartialEq`，新字段缺省为 `None`。`Style::apply_over` 使用 `self.overflow = other.overflow.or(self.overflow)` 逐字段合并：显式 `Some(Overflow::Visible)` 或 `Some(Overflow::Hidden)` 覆盖前值，`None` 保留前值。布局解析阶段把 `None` 归一化为 `Overflow::Visible`，因此缺省视觉与裁剪行为不变。

### 2. style! 仅接受两个静态关键字

在 `rgui-macros/src/css.rs` 增加 `overflow: Option<OverflowSpec>`、`OverflowSpec::{Visible, Hidden}` 与分派分支。`visible` 与 `hidden` 分别展开为 `Some(::rgui_lang::Overflow::Visible)` 与 `Some(::rgui_lang::Overflow::Hidden)`；同规则重复声明以最后一次为准。空值、首尾缺失、带单位、大小写不符、`scroll`/`auto`/`clip` 以及 `overflow-x`/`overflow-y` 继续走现有编译期错误路径，不生成可执行规则，也不增加运行期解析。

### 3. 有效裁剪区沿建树链路传递

`compute_layout` 以目标视口作为根的祖先裁剪上下文。若视口本身没有正面积，根的有效裁剪区归一化为确定空矩形。`build_node` 接收继承来的祖先有效裁剪 `ancestor_clip`，计算节点自身有效裁剪并继续向子节点传递：

```text
node.clip_rect = normalize_non_positive(ancestor_clip)
node.visible = border_box 有正面积
            && node.clip_rect 有正面积
            && border_box.intersection(node.clip_rect).is_some()

child_ancestor_clip = if overflow == Hidden {
    intersect_or_empty(node.clip_rect, border_box)
} else {
    node.clip_rect
}
```

`intersect_or_empty(a, b)` 仅在两者具有正面积且 `Rect::intersection` 返回 `Some` 时返回交集；否则返回确定空矩形 `Rect::new(0.0, 0.0, 0.0, 0.0)`。这样可避免 `Rect::intersection` 在边界接触、零面积或非法输入时返回 `None` 后，由手工相减产生负宽高或非有限坐标。

关键顺序是“先计算节点自身有效裁剪，再根据自身 `overflow` 推导子节点裁剪上下文”。因此 `Hidden` 节点的自身 `clip_rect`、背景、边框、可见性与命中不受自己边框盒裁剪，只有它的后代才与它的 `border_box` 求交。

### 4. 边框盒近似与布局不变性

本轮隐藏容器的裁剪盒直接使用最终 `border_box`，不使用 `content_box`。原因是当前 `border_width` 仍只是绘制属性，内容盒只由 `padding` 内缩；若此时用 `content_box` 或按 `border_width` 手工收缩，会引入尚未定义的盒模型语义。该近似在文档中明确标注。

`overflow` 只影响布局树建立时的有效裁剪与可见性，不参与尺寸、间距、flex 换行、对齐或坐标求解。被隐藏祖先裁掉的后代仍保留完整 `border_box`、`content_box`、`source_id`、`source_path`、`parent`、`children` 与 `stacking_order`，只是 `visible = false`。节点由其自身可见性决定是否生成绘制命令与参与命中，因此无需跳过被裁子树的布局，也不得重排层叠顺序。

### 5. 空裁剪、数值安全与确定性

所有继承和求交结果必须是有限矩形，宽高非负。任何无正面积的交集或非正面积视口统一写成 `Rect::new(0.0, 0.0, 0.0, 0.0)`，因此相同输入重复计算会得到逐项相同的 `clip_rect` 与 `visible`。由于 `Rect` 构造前的布局管线已经完成数值归一化与钳制，本轮不新增浮点算术；求交直接复用 `rgui-graphics-core::Rect::intersection` 的有限性检查，并用空矩形替代 `None`。

### 6. 显示列表与命中测试共享同一裁剪几何

`LayoutTree::display_list` 继续只遍历 `visible` 节点，并把 `Clip::new(node.clip_rect)` 写入每条背景/边框绘制命令；`hit_test` 继续按 `stacking_order` 降序检查 `visible` 节点，要求查询点同时处于 `border_box` 与 `clip_rect` 内。两者都不得访问样式或重新遍历祖先计算裁剪。这样，隐藏容器的自身绘制命令使用其继承裁剪，后代的绘制与命中则共享已经与隐藏祖先边框盒求交后的 `clip_rect`。

### 7. 兼容性与验证矩阵

`None` 与 `Overflow::Visible` 的继承裁剪都等于原有祖先裁剪；在没有隐藏祖先时保持视口裁剪、可见性、显示列表与命中结果不变。验证覆盖：

1. 模型与级联：`Overflow` 变体、根模块重导出、`Style::default()`、`apply_over` 对 `Visible`/`Hidden`/`None` 的覆盖与保留。
2. 宏通过/失败：合法 `visible`/`hidden` 展开、重复声明覆盖；空值、单位值、未知关键字、大小写不符与分轴属性编译失败。
3. 单层裁剪：`Hidden` 节点自身保持可见、可绘制且可命中；后代在边框盒内可见，部分越界保持完整几何但裁剪绘制/命中，完全越界保留几何且 `visible = false`。
4. 嵌套与空裁剪：多层隐藏祖先、视口与祖先组合、边界接触、零面积祖先与空视口均产生确定、有限的空矩形或交集，无负宽高、无 panic。
5. 盒模型近似：`padding` 不缩小裁剪区，`border_width` 不改变裁剪区；同一视图仅切换 `overflow` 时所有节点几何、父子关系与层叠顺序不变。
6. 共享几何与兼容：显示命令裁剪等于节点 `clip_rect`，命中与可见性一致；缺省 `320 x 200` 场景、组件、垂直切片、CPU/GPU 输出与既有基线一致。
7. 文档与门禁：更新布局/语言/架构/蓝图/验证文档，运行格式、Clippy、workspace 测试、依赖策略、垂直切片双后端、OpenSpec 严格校验与差异检查，并在实现后完成代码审查与安全审查。

## Risks / Trade-offs

- [`border_box` 近似而非内容盒] → `padding` 不会收紧裁剪；隐藏后代的可见区域可能比完整 CSS 更宽。文档会明确这是当前盒模型的阶段性近似，避免宣称完整 CSS overflow。
- [空交集归一化为 `(0, 0, 0, 0)`] → 丢失空区域在原坐标中的位置。调用方只能观察到“无有效裁剪面积”与全部后代不可见；该确定性表示换取有限的零尺寸矩形与稳定快照。
- [只支持单一 `overflow` 关键字] → 不能分别控制横纵轴，也不支持滚动。后续滚动阶段需要在规格层扩展轴模型和滚动偏移，本轮不预埋未验证的字段。
- [裁剪不跳过布局] → 被裁子树仍参与布局计算，可能产生不可见但存在的几何。该选择保持布局几何独立于裁剪、简化未来滚动与可访问性框，且避免隐藏节点破坏布局树关系。
- [宏仍为大小写敏感静态子集] → 与现有 `style!` 保持一致，`VISIBLE` 等写法会在编译期失败；错误诊断会指向对应非法声明。
