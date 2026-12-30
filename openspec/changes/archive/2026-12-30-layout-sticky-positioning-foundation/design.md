# Design

## Context

当前 `rgui-lang/src/style.rs` 公开 `Position::{Static, Relative, Absolute, Fixed}` 与 `Inset::{Auto, Px(f32), Percent(f32)}`，`Style::apply_over` 按字段逐项级联。`rgui-macros/src/css.rs` 只在编译期接受四个 `position` 关键字，并把 `sticky` 作为非法值拒绝。

`rgui-lang/src/layout.rs` 在 `compute_layout` 中完成正常流布局、绝对与固定定位求解，再在最终视觉阶段累计相对偏移、重置固定裁剪基准并计算 `clip_rect`/`visible`，最后按源先序与显式整数 `z-index` 生成 `stacking_order`。`LayoutTree::display_list` 和 `hit_test` 只消费最终布局树字段。

本轮把“正常流几何”“粘性局部视觉位移”“祖先视觉累计”“有效裁剪”分开。粘性节点继续占用正常流空间；其位移不写回布局求解输入，只进入最终视觉几何。这样可复用既有最终几何真值链路，同时避免污染兄弟位置、父尺寸和绝对包含块。

## Goals / Non-Goals

**Goals:**

- 公开 `Position::Sticky` 并在 `style!` 中编译期接受 `position: sticky`，保持既有 trait、级联、inset 语法与诊断。
- 粘性节点保持完整正常流参与、源树关系、直接父子、节点身份与确定性布局。
- 用确定、有限的约束区间规则逐轴求解粘性位移，支持同轴优先级、百分比、非有限 inset、零视口、无合法区间与父内容盒约束。
- 让粘性视觉位移在最终视觉阶段传播给相对、绝对和正常流后代，同时隔离固定节点及其固定子树。
- 让粘性节点成为其后代绝对定位的最近定位祖先，包含块始终使用未受粘性位移改写的正常流 `content_box`。
- 保持裁剪、可见性、显示列表、命中、层叠与 CPU/GPU 双后端一致，不改变既有场景基线。

**Non-Goals:**

- 不实现滚动偏移、滚动容器、滚动条、滚动驱动 sticky 生命周期或惯性/吸附效果。
- 不实现完整 CSS sticky 的复杂条件（`transform`/`filter`/`contain`/滚动容器等包含块条件、逻辑属性、RTL、过约束、负尺寸与完整 CSS 约束求解）。
- 不实现 `transform`/`translate`、自动对齐/自动外边距、完整 shrink-to-fit、块格式化上下文、分轴 `overflow`、`clip-path`、grid、文本/图片固有尺寸、增量布局、输入路由或焦点系统。
- 不改变 `Length` 非负契约，不让 `sticky` 自动创建层叠上下文，不引入新依赖、运行期解析、JIT、tracing GC 或 `unsafe`。

## Decisions

### 1. 公开类型与编译期语法

在 `rgui-lang/src/style.rs` 将公开枚举扩展为：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}
```

`Style` 的 `position: Option<Position>`、四边 `Option<Inset>`、缺省 `None`、`Default + Clone + PartialEq` 与逐字段 `other.field.or(self.field)` 覆盖规则保持不变；根模块继续重导出 `Position`。

`rgui-macros/src/css.rs` 为 `PositionSpec` 增加 `Sticky`，大小写敏感地接受 `sticky` 并展开为 `rgui_lang::Position::Sticky`。`STICKY`、`sticky extra`、空值与未知关键字继续编译失败并给出 `position` 语境诊断。原先把 `sticky` 断言为失败的测试改为合法用例，并补充错误大小写与额外 token 的失败断言。

### 2. 粘性节点保持正常流参与

`Position::Sticky` 在正常流构建、flex 行/列分组、主轴推进、`order`、`grow`/`shrink`、交叉轴拉伸、gap、父尺寸与固有尺寸计算中与 `Position::Static` 等价。粘性节点不脱离正常流，不改变兄弟位置、父容器尺寸、节点 ID、直接父子关系、`children` 源顺序或 `source_path`。

粘性节点的正常流 `border_box` 与正常流 `content_box` 先按既有盒模型与正常流算法确定；其子节点按该未移位正常流内容盒排布。粘性求解不得回写这些结果。

### 3. 确定性逐轴粘性位移

粘性位移在最终视觉几何阶段计算，逐轴独立求解。对单轴定义：

- `V_start..V_end`：目标视口该轴区间，先归一化为有限、非负尺寸。
- `P_start..P_end`：父节点正常流 `content_box` 该轴区间；根节点或无父节点时取 `V_start..V_end`。
- `N_start..N_end`：粘性节点未移位的正常流 `border_box` 该轴区间，`N_size = N_end - N_start`。
- 活动 inset：横轴优先 `left`，否则 `right`；纵轴优先 `top`，否则 `bottom`。`Inset::Auto` 与缺省均视为未指定；`Px`/`Percent` 视为已指定。同轴两侧均指定时只使用优先级更高的一侧。
- 百分比 inset 参照目标视口对应轴尺寸；零视口对应百分比贡献为零。非有限 `Px`/`Percent` 归一化为数值零但保留已指定语义，因此仍能参与合法区间计算。
- 若无活动 inset，该轴局部位移为零。
- 若活动 inset 为起始侧（`left`/`top`），合法视觉起点区间为 `[max(P_start, V_start + inset), P_end - N_size]`。
- 若活动 inset 为终点侧（`right`/`bottom`），合法视觉起点区间为 `[P_start, min(P_end - N_size, V_end - inset - N_size)]`。
- 若区间下界大于上界，视为不存在合法位移区间，该轴位移为零。
- 否则将 `N_start` 钳制到合法区间，局部粘性位移为 `clamped_start - N_start`。

该规则只依赖未移位的正常流几何，因此嵌套粘性节点的求解不依赖祖先粘性位移或相对偏移。区间为空、父内容盒小于粘性节点或视口无法容纳 inset 与节点尺寸时均得到确定零位移，不产生负尺寸或 panic。

### 4. 最终视觉累计与传播

正常流、绝对定位和固定定位求解仍先产生基础 `border_box`。最终视觉阶段按节点路径累计视觉平移量：

- `Position::Relative` 节点贡献其本地 `relative_offset`；非 `Relative` 节点不产生相对偏移。
- `Position::Sticky` 节点贡献其第 3 节求得的局部粘性位移；其公开 `relative_offset` 保持 `(0, 0)`。
- 普通视觉后代累计祖先相对偏移与祖先粘性位移；粘性位移向下传播一次，不反写正常流、绝对包含块或子布局输入。
- `Position::Fixed` 节点及其固定子树不累计固定节点之上的祖先相对偏移或粘性视觉位移；固定子树内部的正常流、相对、绝对与粘性后代继续按本地规则求解并累计内部视觉位移。
- 嵌套 `Position::Fixed` 继续始终以目标视口为包含块并重置裁剪基准。

最终 `border_box` 由基础边框盒叠加允许的累计视觉平移得到；最终 `content_box` 始终由最终 `border_box` 按 padding 内缩得到，宽高非负且不越出边框盒。

### 5. 绝对定位包含块与粘性祖先

最近定位祖先集合扩展为 `{Relative, Absolute, Fixed, Sticky}`。粘性祖先为其绝对定位后代提供未受粘性位移或相对偏移改写的正常流 `content_box` 作为包含块。

绝对后代先基于该包含块完成绝对定位求解，再在最终视觉阶段继承适用祖先的相对偏移和粘性视觉位移。这样粘性祖先移动时，其绝对后代视觉上随动，但再次布局不因粘性位移改变绝对求解输入。

固定节点始终以目标视口为包含块，不使用粘性祖先内容盒；其子树也不继承固定节点之上的粘性位移。

### 6. 裁剪、可见性与层叠

- 粘性节点不重置裁剪基准，因此继续受路径上祖先 `Overflow::Hidden` 的最终视觉 `border_box` 裁剪。
- 粘性容器自身设置 `Overflow::Hidden` 时，不裁剪自身，但使用其最终视觉 `border_box` 裁剪正常流、相对、绝对与粘性后代。
- `Position::Fixed` 仍按既有规则把裁剪基准重置为目标视口，固定节点自身隐藏裁剪不裁剪后续固定后代。
- 所有节点先得到最终视觉 `border_box`，再计算有效 `clip_rect` 与 `visible`；完全位于视口或裁剪区外时保留几何但不可见、不可命中。
- `Position::Sticky` 不自动创建层叠上下文，不改变 `z_index`；非根节点仍仅在显式整数 `z-index` 时创建上下文。粘性位移不改变源先序、负/正常/正分组或同值先序，显示与命中仅使用最终 `stacking_order` 与最终视觉几何。

### 7. 数值安全与确定性

- 视口、父内容盒与矩形尺寸先归一化为有限非负值；非有限粘性 inset 归一化为数值零但保留已指定语义。
- 百分比换算、合法区间端点、钳制、视觉累计、padding 内缩与裁剪交集使用 `f64` 中间精度，并钳制到 `MAX_LAYOUT_EXTENT`。
- 零视口、父内容盒小于节点、极端 inset、极大祖先偏移、嵌套粘性与重复布局均须得到有限、非负尺寸的确定结果，不 panic。
- 全部最终坐标、边界、位移与裁剪矩形有限；`content_box` 不越出 `border_box`。

### 8. 兼容性与双后端

不含 `Position::Sticky` 的既有场景在正常流、定位求解、最终几何、裁剪、层叠、命中与像素结果上保持完全兼容。含粘性节点的场景生成单一 `DisplayList` 并由 CPU 与 GPU 共同消费，在既有容差内保持一致。工作区不增加依赖、反向边、循环依赖或 `unsafe`。

## Risks / Trade-offs

- [无滚动模型] → 本轮以目标视口和父正常流内容盒定义静态粘性基础，不模拟滚动驱动生命周期；规则确定、可测，后续滚动能力可独立扩展。
- [单侧同轴优先] → 同轴同时声明 start/end 时仅使用优先级更高一侧，简化过约束语义；该边界将在规格和文档中明确。
- [正常流阈值不反馈] → 嵌套粘性节点使用未移位正常流几何求解，避免循环依赖与顺序差异；视觉累计仍体现祖先位移传播。
- [绝对包含块保持未移位] → 绝对后代包含块与视觉随动分离，保证布局确定性；测试需明确区分包含块尺寸与最终视觉位移。
- [全量布局] → 粘性求解增加最终视觉阶段计算，不做增量缓存；当前阶段以单一真值、确定性和兼容性为先。
