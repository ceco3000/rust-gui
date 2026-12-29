# Design

## Context

当前 `rgui-lang/src/style.rs` 的 `Style` 以 `Option` 字段表达可级联样式，`Length::{Px, Percent}` 被既有盒模型和测试约定为非负长度。`rgui-lang/src/layout.rs` 在 `compute_layout` 中按正常流一次建立 `LayoutTree`，`LayoutBuilder::build_node` 使用父节点 `content_box` 计算子节点排布，随后写入裁剪、可见性与层叠顺序。`LayoutTree::display_list` 与 `hit_test` 只消费最终 `border_box`、`clip_rect`、`visible` 与 `stacking_order`。

本轮在现有布局管线上增加最小相对定位阶段，不引入绝对定位、滚动、变换矩阵、运行期解析器或新 crate。关键约束是：保留 `Length` 的非负契约；把布局求解与视觉平移分开；让最终视觉几何继续成为绘制、裁剪与命中的单一真值；并保证所有缺省路径逐项保持兼容。

## Goals / Non-Goals

**Goals:**

- 公开 `Position::{Static, Relative}`、`Inset::{Auto, Px(f32), Percent(f32)}` 与 `Style` 的 `position`/`top`/`right`/`bottom`/`left` 字段，支持逐字段级联与 `style!` 编译期静态语法。
- 实现相对偏移的方向、负值、同轴覆盖优先级、百分比包含块参照和自身/祖先累计视觉平移。
- 保持正常流布局、尺寸、兄弟位置、flex 分配、`order`、节点关系与层叠顺序不因相对定位改变。
- 在最终视觉几何上统一计算裁剪、可见性、显示列表与命中，并保证极端/非有限输入安全与缺省基线不变。

**Non-Goals:**

- 不实现绝对、固定、粘性定位，不实现完整 CSS 包含块选择、块格式化上下文、inset 自动对中、自动拉伸或自动外边距求解。
- 不实现 `transform`/`translate`、滚动、分轴 `overflow`、`clip-path`、逻辑属性、RTL、grid、文本/图片固有尺寸、增量布局、稳定节点身份、输入路由或焦点系统。
- 不改变既有层叠上下文创建规则，不让 `position: relative` 自动创建层叠上下文，也不改变 `Length` 的非负语义。
- 不引入运行期 CSS/HTML/JS 解析器、JIT、tracing GC、`unsafe`、反向依赖或新第三方依赖。

## Decisions

### 1. 公开类型、字段与逐字段级联

在 `rgui-lang/src/style.rs` 新增并由 `rgui-lang/src/lib.rs` 重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Inset {
    Auto,
    Px(f32),
    Percent(f32),
}

pub struct Style {
    pub position: Option<Position>,
    pub top: Option<Inset>,
    pub right: Option<Inset>,
    pub bottom: Option<Inset>,
    pub left: Option<Inset>,
    // 其余字段保持既有类型
}
```

`Style` 继续保持 `Default + Clone + PartialEq`，五个新字段缺省均为 `None`。`Style::apply_over` 对五个字段分别使用 `other.field.or(self.field)`：显式 `Some(Position::Static)` 可覆盖旧 `Relative`，显式 `Some(Inset::Auto)` 可覆盖旧 `Px`/`Percent`，`None` 保留前值，五个字段之间不互相覆盖。

`Inset` 单独表达可负偏移，而不放宽 `Length`：`Length` 继续用于尺寸、间距和 padding 等非负贡献，避免破坏既有解析、归一化与公开契约。`Position` 与 `Inset` 的组合只描述静态样式，不携带运行时状态。

### 2. style! 编译期静态语法

在 `rgui-macros/src/css.rs` 增加 `position: Option<PositionSpec>`、四个 `Option<InsetSpec>` 字段与独立解析/展开函数。`position` 大小写敏感地接受 `static` 与 `relative`，直接展开为对应公开枚举字面量；`absolute`、`fixed`、`sticky`、空值、大小写不符与附带额外 token 的值在编译期失败。

四个 inset 属性共享独立的 `parse_inset` 规则，不复用会拒绝负数的 `parse_length`：

- `auto` 大小写敏感地展开为 `Inset::Auto`。
- 其余值允许可选前导 `+` 或 `-`，随后是包含至少一个 ASCII 数字且至多一个小数点的数值，再可带 `px` 或 `%` 后缀；无后缀按 `px` 解释。等价写法如 `0`、`+10`、`-1.5px`、`007px`、`.5%`、`-12.5%`。
- 数值必须可解析为有限 `f32`；空值、内部空白、多小数点、指数、十六进制、下划线、非 ASCII 数字、`calc()`、`em`/`rem`/`vw` 等单位、`AUTO`/`initial`/`inherit`/`unset`/`none`、溢出为无穷的数值与额外 token 均在编译期失败，并给出包含对应 inset 属性语境的诊断。
- 同一规则重复声明沿用现有行为，以最后一次为准；宏直接生成 `rgui_lang::Inset::{Auto, Px, Percent}` 字面量，不保留源字符串，不引入运行期解析。

### 3. 相对偏移方向、覆盖与包含块参照

布局归一化把 `position` 缺省为 `Position::Static`。仅当 `position == Position::Relative` 时解析 inset；`Static` 下即使样式保留 `top`/`right`/`bottom`/`left`，也全部忽略，本地偏移为零。

每轴独立解析，`Auto` 与缺省都视为未指定：

```text
dy = 若 top 为有效值则 +resolve(top)
     否则若 bottom 为有效值则 -resolve(bottom)
     否则 0

dx = 若 left 为有效值则 +resolve(left)
     否则若 right 为有效值则 -resolve(right)
     否则 0
```

因此 `top: 10px` 向下、`bottom: 10px` 向上、`left: 10px` 向右、`right: 10px` 向左；负值自然反向。同一轴同时有效时 `top` 优先于 `bottom`、`left` 优先于 `right`。`top: auto` 或 `left: auto` 不覆盖同轴另一侧的声明，只会使该侧回退到另一侧。

包含块参照采用当前框架已有的父子内容盒模型：

- 非根节点的水平 inset 百分比参照父节点正常流 `content_box` 的宽度，垂直 inset 百分比参照其高度。
- 根节点的水平/垂直百分比分别参照目标视口宽度/高度。
- 包含块对应轴尺寸为零或不存在可解析百分比时，百分比偏移解析为 `0px`。
- `Inset::Px` 直接使用像素值，百分比先以 `f64` 计算 `percent / 100 * containing_size` 再归一化为有限偏移。

父节点自身即使设置相对偏移，其 `content_box` 尺寸也不变，因此后代百分比参照不受偏移影响；后代的正常流排布仍以父节点未平移的内容盒为准。

### 4. 正常流求解与视觉平移分离

相对定位不参与 flex 尺寸分配、换行、对齐、gap、margin、`order` 或父内容盒求解。布局分为三个确定性阶段：

1. 按现有规则求解全部节点的正常流 `border_box` 与 `content_box`。
2. 为每个节点解析本地 `relative_offset`，再沿父子路径累计得到视觉平移 `cumulative_offset = parent_cumulative_offset + relative_offset`；根的父累计为零。
3. 用累计偏移平移每个节点的正常流矩形，写入最终公开 `border_box`/`content_box`，随后在最终视觉几何上重建裁剪与可见性。

对非根节点，`cumulative_offset` 等于自身与全部祖先的本地偏移之和。对根节点，`relative_offset` 以目标视口为包含块，平移根及其全部后代，等价于移动整棵树的视觉几何。节点的普通后代先按未平移的父内容盒正常流排布，再整体继承父级累计偏移，因此不会因祖先平移而重新做 flex 分配。

`LayoutNode` 增加两个公开查询字段：

```rust
pub position: Position,
pub relative_offset: Point,
```

`position` 是归一化后的有效值；`relative_offset` 是节点自身 inset 解析后的本地像素偏移，不包含祖先累计偏移；`Position::Static` 时 `relative_offset == Point::new(0.0, 0.0)`。最终 `border_box`/`content_box` 已包含自身与祖先的全部偏移，调用方无需自行相加才能绘制或命中。

### 5. 最终视觉几何上的裁剪、可见性与查询

目标视口 `(0, 0, target_width, target_height)` 保持固定，不随根节点相对偏移移动。最终视觉阶段按以下顺序计算：

```text
node.clip_rect = 目标视口与全部 Overflow::Hidden 祖先最终 border_box 的正面积交集
node.visible = node 最终 border_box 有正面积
            && node.clip_rect 有正面积
            && node 最终 border_box 与 node.clip_rect 有正面积交集
child_clip_context = 若 node 为 Overflow::Hidden
                     则 intersect_or_empty(node.clip_rect, node 最终 border_box)
                     否则 node.clip_rect
```

顺序保证 `Overflow::Hidden` 节点仍只裁剪后代、不裁剪自身；区别在于其裁剪盒和继承的祖先裁剪都来自最终视觉几何。节点完全移出视口或隐藏祖先裁剪区时，保留完整最终 `border_box`/`content_box`、父子关系与层叠顺序，但 `visible = false`。每个节点的可见性独立依据自身最终视觉盒判断：没有隐藏祖先且后代被单独平移回视口内时，即使其正常流祖先自身在视口外，该后代仍可因自身最终盒位于视口内而可见。

`LayoutTree::display_list` 继续只输出 `visible` 节点，按最终 `stacking_order` 升序使用最终 `border_box` 与 `clip_rect`；`hit_test` 继续按降序检查，要求点同时位于最终 `clip_rect` 与最终 `border_box` 内。两者不重新推算 inset、累计偏移或祖先裁剪。

### 6. 与 z-index 层叠规则独立组合

`position: relative` 本身不设置 `z_index`、不创建层叠上下文、不改变 `stacking_context` 或 `stacking_order`。显式整数 `z-index` 仍按既有 `layout-stacking-contexts` 规格创建上下文并参与负/正常/正分组排序；相对偏移只改变最终 `border_box`/`content_box`，从而改变节点的绘制位置与可命中区域，不改变谁排在谁之上。

因此，可视化结果由“最终视觉几何 + 最终 `stacking_order`”共同决定：先按 `stacking_order` 决定显示列表顺序和命中的优先级，再用各节点最终 `border_box`/`clip_rect` 决定绘制矩形、裁剪与命中范围。`z-index` 不得影响偏移解析，偏移也不得影响层叠排序。

### 7. 数值安全、确定性与边界

`Inset::Px`/`Percent` 允许负数，但运行时仍须防御非法程序化样式：

- `NaN`、正负无穷等非有限 inset 归一化为零偏移，不传播到几何。
- 极大有限像素/百分比在解析与累计阶段使用 `f64` 中间值，并钳制到现有 `MAX_LAYOUT_EXTENT` 安全范围。
- 平移后的坐标使用现有有限坐标钳制，允许负坐标以表达向左/向上偏移，但结果必须有限且不超过安全范围；宽度和高度保持非负，`content_box` 始终由最终 `border_box` 按 padding 内缩得到且不越出边框盒。
- 空裁剪继续归一化为确定的有限零面积矩形；视口零面积、隐藏祖先零面积或边界接触均不会产生负宽高、`NaN`、无穷或 panic。
- 相同视图、样式与视口连续计算两次，`position`、`relative_offset`、最终矩形、裁剪、可见性、`stacking_order`、显示列表与命中结果必须逐项相同。

### 8. 缺省兼容、文档与验证矩阵

`position: None`/`Position::Static` 且四个 inset 均为 `None`/`Auto` 时，所有节点的本地与累计偏移均为零，最终几何、裁剪、显示列表、命中与 CPU/GPU 像素输出必须与改动前基线一致。验证覆盖：

1. 模型与级联：`Position`/`Inset` 公共变体、根模块重导出、`Style::default()`、五字段逐项覆盖与 `None` 保留、显式 `Auto` 覆盖旧值。
2. 宏通过/失败：`static`/`relative`、`auto`、正负 px/百分比/裸数字、重复声明；非法定位关键字、单位、空白、大小写、非有限值、多小数点与额外 token 的编译失败诊断。
3. 方向与覆盖：四方向正负值、`top` 覆盖 `bottom`、`left` 覆盖 `right`、`Auto` 回退另一侧、无有效 inset 为零偏移、`Static` 忽略 inset。
4. 百分比与包含块：父级 `content_box` 宽高参照、根参照目标视口、零尺寸包含块解析为零、偏移不改变父内容盒尺寸；flex 行/列子项的相对偏移不重新分配空间。
5. 正常流不变量：同一视图仅添加相对偏移时，节点 ID、父子关系、来源路径、尺寸、兄弟位置、父容器矩形、flex 换行、对齐、`order` 与 `stacking_order` 不变，仅目标节点及后代的最终视觉几何平移。
6. 祖先累计：父与子均相对偏移时最终偏移为两者之和；中间节点 `Static` 仍继承祖先累计；根节点相对偏移平移全树；`relative_offset` 只报告本地偏移。
7. 裁剪、可见性与查询：偏移后越过视口边界、移出视口再移回、隐藏祖先自身平移后裁剪后代、后代越过隐藏祖先边界、零尺寸/边界接触、`display_list` 与命中使用同一最终矩形和裁剪、不可见节点保留视觉几何但不生成命令且不参与命中。
8. 层叠组合：相对平移不创建上下文且不改变 `stacking_order`；与正负/正常 `z-index` 组合时显示顺序与命中优先级仍按层叠规则，几何与裁剪仍按最终视觉盒。
9. 数值安全与确定：非有限 inset、极大有限 px/百分比、负值、重复计算与非法命中点均安全；CPU/GPU 双后端消费同一显示列表并在既有容差内一致。
10. 文档与门禁：更新语言、布局、架构、蓝图第 6.1/6.4 节与验证文档，运行格式、Clippy、workspace 测试、依赖策略、垂直切片双后端、OpenSpec 严格校验与差异检查，并在实现后完成 ECC 代码审查与 `security-review`。

## Risks / Trade-offs

- [简化包含块模型] → 非根节点统一以父节点正常流 `content_box` 为参照，不实现完整 CSS 包含块、块格式化上下文或绝对定位链；根节点特例以视口为参照。文档会明确该阶段只支持相对定位。
- [同轴覆盖而非 CSS 过约束自动解算] → `top` 优先于 `bottom`、`left` 优先于 `right`，不实现自动居中或拉伸；该规则简单、确定且可测试，未来绝对定位阶段再单独定义完整求解。
- [最终几何替代正常流几何对外暴露] → 公开 `border_box`/`content_box` 直接表示最终视觉几何，同时增加 `relative_offset` 便于查询本地偏移；正常流位置不单独公开，调用方不需要也不能从最终几何反推布局约束。该选择保持绘制/命中真值单一。
- [相对偏移可能把节点移出裁剪区] → 最终视觉几何参与可见性，节点可能因偏移变为不可见或不可命中，但其布局关系与几何仍保留。这与当前溢出裁剪的收敛方式一致，后续滚动/变换需要扩展同一视觉阶段。
- [新增完整布局后处理遍历] → 每次完整布局增加偏移解析、累计与裁剪重建，暂不做增量优化；当前非增量阶段以确定性、单一真值和可验证性为先。
