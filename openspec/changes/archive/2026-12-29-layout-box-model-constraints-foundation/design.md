# Design

## Context

当前 `rgui-lang/src/layout.rs` 已具备 `LayoutTree` 几何真值、统一 `margin`/`padding`、像素 `gap`、像素 `min/max`、flex 主轴 grow/shrink、`justify-content`、`align-items`/`align-self`、多行换行与 `align-content`。现有 `Style` 中 `gap`、`width`、`height` 与四向 `min/max` 均为 `Option<f32>`，`NormalizedStyle` 只保存单一 `gap` 与 `Option<f32>` 尺寸；`build_node` 与 `intrinsic_size` 的所有间距、尺寸和约束都直接按同一像素值计算。

本轮在现有管线内扩展盒模型基础，不引入外部布局引擎、运行期解析器或新 crate。设计难点集中在五处：第一，`Style` 七个旧长度字段从 `Option<f32>` 变为 `Option<Length>` 时必须诚实记录程序化 API 迁移，同时让 `style!` 旧写法与缺省几何保持兼容；第二，百分比尺寸在一层自动尺寸父容器上可能形成循环依赖，必须规定无包含块测量阶段的确定规则；第三，`box-sizing` 转换后，`min/max`、`content_box`、flex 初始尺寸与根尺寸必须使用同一顺序；第四，`row-gap`/`column-gap` 必须按物理轴解析并按 flex 主轴/交叉轴映射，同时保留 `gap` 回退；第五，所有新运算必须继续满足有限值、无溢出与确定性终止。

## Goals / Non-Goals

**Goals:**

- 公开 `Length::{Px(f32), Percent(f32)}` 与 `BoxSizing::{BorderBox, ContentBox}`，扩展 `Style` 与 `style!` 的静态长度子集。
- 支持 `width`、`height`、四向 `min/max` 与 `gap`/`row-gap`/`column-gap` 的像素和百分比值，并明确包含块参照。
- 支持 `row-gap`/`column-gap` 独立控制物理水平/垂直间距，`gap` 作为未设置具体轴时的兼容回退。
- 通过 `box-sizing: content-box` 让显式宽高定义内容盒，同时保持 `min/max` 与 flex 求解的边框盒约束语义一致。
- 保持缺省 `BorderBox`、缺省 `gap` 回退和既有 `320 x 200` 像素输出零回归，并让新场合同样由同一 `LayoutTree` 供给显示列表与命中测试。

**Non-Goals:**

- 不实现 `auto` margin/约束、`calc()`、`em`/`rem`/`vw`/`vh`、宽高比、基线对齐、wrap-aware 固有尺寸或完整 CSS 固有尺寸算法。
- 不改变 `padding`、`margin`、`border_width`、`border_radius` 的 `Option<f32>` 类型，也不支持它们的百分比；`flex-basis` 继续保持 `FlexBasis::Auto`/`FlexBasis::Px` 子集，不增加百分比，且本轮仍按边框盒基值解释。
- 不实现 grid、绝对/固定/粘性定位、`overflow`/滚动、嵌套裁剪、`z-index`/层叠上下文、RTL/逻辑属性、文本/图片测量、增量布局、稳定节点身份、DPI 与像素网格取整或原生窗口集成。
- 不引入运行期 CSS/HTML/JS 解析器、JIT、tracing GC、`unsafe` 或第三方依赖；不改变 `LayoutTree::children`、`source_path`、`stacking_order` 与视口裁剪定义。

## Decisions

### 1. 公开样式模型与 API 迁移

在 `rgui-lang/src/style.rs` 增加并由 `rgui-lang/src/lib.rs` 重导出：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    Px(f32),
    Percent(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxSizing {
    BorderBox,
    ContentBox,
}

pub struct Style {
    pub box_sizing: Option<BoxSizing>,
    pub gap: Option<Length>,
    pub row_gap: Option<Length>,
    pub column_gap: Option<Length>,
    pub padding: Option<f32>,
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub margin: Option<f32>,
    pub min_width: Option<Length>,
    pub max_width: Option<Length>,
    pub min_height: Option<Length>,
    pub max_height: Option<Length>,
    // 其余字段保持既有类型
}
```

`Style` 继续满足 `Default + Clone + PartialEq`。所有新增字段缺省为 `None`；`padding`、`margin`、`border_width`、`border_radius` 保持 `Option<f32>`，`flex_basis` 保持 `Option<FlexBasis>`。

这是明确的程序化 API 迁移：旧代码中的 `gap: Some(12.0)`、`width: Some(180.0)` 与四向 `min/max: Some(...)` 需要改为 `Some(Length::Px(...))`；`style!` 中的 `gap: 12px` 与裸数字 `12` 仍编译为 `Length::Px(12.0)`。测试与组件调用方同步迁移，但迁移后的缺省几何必须逐项不变。该差异写入 `docs/language-subset.md` 与 `docs/layout-geometry.md`，不伪装为源码级完全兼容。

### 2. 逐字段级联与独立间距优先级

`Style::apply_over` 对 `box_sizing`、`row_gap`、`column_gap` 与改造后的长度字段继续使用逐字段 `other.field.or(self.field)`。显式 `Some(Length::Px(0.0))`、`Some(Length::Percent(0.0))` 与 `Some(BoxSizing::ContentBox)` 都是有效覆盖值。

`gap`、`row_gap`、`column_gap` 是三个独立属性，不做 CSS 简写重置：后续规则只声明 `gap` 时不会清空先前已声明的 `row_gap`/`column_gap`；布局解析时始终满足：

```text
effective_row_gap    = row_gap.or(gap).unwrap_or(0)
effective_column_gap = column_gap.or(gap).unwrap_or(0)
```

因此具体轴间距的优先级只取决于该字段是否存在，与规则声明顺序无关。该行为与逐字段级联一致，并作为本框架的静态样式契约写入文档。

### 3. `style!` 静态语法与编译期拒绝

`rgui-macros/src/css.rs` 扩展 `StyleSpec`、长度解析类型与展开函数，仍直接生成 `rgui_lang::Style` 结构体字面量及公开枚举。语法表如下：

| 属性 | 合法静态值 | 展开结果 |
|---|---|---|
| `box-sizing` | `border-box`、`content-box` | `Some(BoxSizing::...)` |
| `width`、`height`、`min-width`、`max-width`、`min-height`、`max-height`、`gap`、`row-gap`、`column-gap` | 非负 ASCII 十进制数字，可带 `px` 或 `%` | 裸数字/`px` -> `Length::Px(f32)`，`%` -> `Length::Percent(f32)` |
| `padding`、`margin`、`border-width`、`border-radius` | 非负 ASCII 十进制数字，可带 `px` | `Option<f32>`，百分比继续编译失败 |
| `flex-basis` | `auto` 或非负像素值 | `FlexBasis::Auto` / `FlexBasis::Px(f32)`，百分比继续编译失败 |

数值字形沿用现有像素解析规则：至少包含一个数字、至多一个小数点、只允许 ASCII 数字与 `.`，不接受正负号、指数形式、空值、空白内嵌单位或未知后缀。`%` 只能作为完整后缀；`50%` 合法，`%`、`50%%`、`px`、`1.2.3%`、`-5%` 与 `calc(50%)` 均非法。数值经 `f32` 解析后必须有限，溢出为无穷的极大数字在编译期失败。`box-sizing` 仅接受两个规定关键字；`width: auto` 与 `min-width: auto` 本轮仍不在静态语法中。

同规则内同一属性重复声明以最后一次为准；`gap`、`row-gap` 与 `column-gap` 作为三个独立属性分别保存。

### 4. 长度归一化与百分比包含块

在 `rgui-lang/src/layout.rs` 增加概念上的长度解析层，所有尺寸/约束/间距先解析为有限非负像素值，再进入既有几何算法：

```text
normalize(Length::Px(v))       = finite_nonnegative(v).min(MAX_LAYOUT_EXTENT)
normalize(Length::Percent(p))  = finite_nonnegative(p).min(MAX_LAYOUT_EXTENT)

resolve(Px(v), _)              = Some(normalize(Px(v)))
resolve(Percent(p), Some(base)) = Some(clamp(base * p / 100))
resolve(Percent(p), None)      = None
```

其中 `base` 为包含块同一物理轴的内容盒尺寸，使用 `f64` 计算后再钳制到 `MAX_LAYOUT_EXTENT`。根节点的包含块为目标视口：`width`/`min-width`/`max-width` 相对 `target_width`，`height`/`min-height`/`max-height` 相对 `target_height`。非根节点相对直接父容器的 `content_box` 同物理轴尺寸；**物理轴不变换**：即使父容器是列方向 flex，子项 `width: 50%` 仍相对父内容宽度，`height: 50%` 仍相对父内容高度。

实际布局开始时父节点 `border_box` 已确定，因此其 `content_box` 对子项是确定包含块；父节点若为自动尺寸，其边框尺寸先由无包含块的固有尺寸测量得到，再作为子项解析的确定包含块。百分比大于 `100%` 合法，允许溢出并由视口裁剪处理；结果仍钳制到 `MAX_LAYOUT_EXTENT`。负值与非有限值按 `0` 归一化。

`row_gap`/`gap` 的百分比以容器**内容高度**为基准，`column_gap`/`gap` 的百分比以容器**内容宽度**为基准。`gap: 10%` 因此分别得到“内容宽度 10% 的水平间距”和“内容高度 10% 的垂直间距”，而不是把同一比例同时乘到两个不同轴上。

### 5. `box-sizing` 转换与 `min/max` 顺序

`box_sizing` 缺省为 `BorderBox`。各尺寸来源按以下顺序转成边框盒候选值，再统一应用 `min/max`：

1. 先按包含块解析显式的 `width`/`height`（若有），得到物理轴上的显式像素值。
2. 若 `BoxSizing::BorderBox`，显式值就是边框盒候选尺寸，与现有行为一致。
3. 若 `BoxSizing::ContentBox`，显式值是内容盒尺寸，边框盒候选值为 `content_size + 2 * padding`；加法使用有限钳制。
4. 未设置显式尺寸（`auto`）时，两种 `box_sizing` 使用相同路径：固有内容尺寸加 `2 * padding` 得到边框盒候选值。
5. 对边框盒候选值应用该轴解析后的 `min/max` 闭区间约束；`max < min` 时仍按既有规则令 `min` 获胜。`min/max` 无论 `box_sizing` 为何都约束边框盒。
6. 建树时 `content_box` 继续由最终 `border_box` 按 `padding` 内缩得到；若 `max-*` 把内容盒模式的边框盒钳小，最终 `content_box` 随之收缩，绝不越出边框盒或出现负宽高。

`border_width` 继续只参与绘制，不缩小内容盒。`flex-basis` 的既有像素值仍按边框盒基值参与 flex 求解；`box-sizing` 只转换显式 `width`/`height`（包括百分比解析后的显式值）。`flex-basis: auto` 回退显式主轴尺寸时使用上述转换后的边框尺寸。该限制明确写入文档，避免暗示已实现完整 CSS `flex-basis` 盒模型。

根节点自动尺寸仍为 `max(0, target_axis - 2 * margin)` 后再应用解析后的根 `min/max`；根显式尺寸走上述 `box-sizing` 转换，原点仍为 `(margin, margin)`，裁剪仍为完整视口。

### 6. 独立间距与 flex 求解的物理轴映射

布局层从 `NormalizedStyle` 解析出 `row_gap` 与 `column_gap` 两个物理轴间距，再按 `FlexDirection` 映射：

| 方向 | 主轴项间距（行分组/自由空间/justify） | 折行行间间距（行盒/align-content） |
|---|---|---|
| `Row` | `column_gap`（内容宽度百分比） | `row_gap`（内容高度百分比） |
| `Column` | `row_gap`（内容高度百分比） | `column_gap`（内容宽度百分比） |

`Row` 下若只设置 `gap: 10px`，两个物理间距都为 `10px`，因此与旧实现逐项一致；只设置 `column-gap` 时仅改变主轴项间距，行间仍回退 `gap`/`0`；只设置 `row-gap` 时仅改变折行行间距离。`Column` 下物理映射自动交换。

以下路径必须全部改用对应轴的解析值，不能在任一环节残留单一 `gap`：

- 贪心换行比较 `current_outer + main_gap + item_outer <= content_main_size`。
- 每行 `resolve_flex_main` 的自由空间扣除 `(items - 1) * main_gap`。
- `justify-content` 的 `space-between`/`space-around`/`space-evenly` 额外间隙叠加在 `main_gap` 上。
- `align-content` 的交叉自由空间扣除 `(lines - 1) * cross_gap`；行间基础间距与 `space-*` 额外余量使用 `cross_gap`。
- 光标推进只在相邻子项或相邻行之间加对应 `gap`；行首、行尾、容器起点与终点不加间距。

空容器与单子项不消耗行/列间距；零尺寸容器、空行保护与既有负自由空间回退规则保持不变。

### 7. 固有尺寸测量中的百分比与物理轴间距

`intrinsic_size` 保持现有递归形状，但在“没有确定包含块”的测量上下文中采用确定规则，避免自动尺寸父容器与百分比子项互相依赖：

- 百分比 `width`/`height` 作为显式尺寸贡献 `0`，不回退到该节点的子项固有内容。
- 百分比 `min-*` 贡献 `0`（不提高固有下界）；百分比 `max-*` 视为无上限（不钳制固有候选），避免把测量结果错误压成 `0`。
- 百分比 `gap`/`row-gap`/`column-gap` 贡献 `0`。
- 像素间距按物理轴取 `column_gap` 回退 `gap` 计算宽度固有尺寸，按 `row_gap` 回退 `gap` 计算高度固有尺寸；沿用原有“主轴累加、交叉取最大，再纳入间距与 `2 * padding`”的公式形状，从而在缺省独立间距时与旧单个 `gap` 公式逐项一致。
- 显式像素尺寸在 `ContentBox` 下仍要加 `2 * padding` 得到边框盒候选后再应用 `min/max`；`BorderBox` 下直接使用候选值。

当实际布局为根节点或父容器内容盒提供确定包含块后，百分比尺寸、约束与间距才按第 4 节正常解析。该“先以百分比 0 测量自动父级，再以最终内容盒解析子项百分比”的顺序是确定且单次完成的，不会迭代到不动点，也不会因父子百分比形成死循环。该限制写入 `docs/layout-geometry.md`，不属于完整 CSS 固有尺寸实现。

### 8. 数值安全、极端输入与确定性

所有长度在进入几何算法前归一化：`NaN`、正负无穷与负数按 `0`，极大有限值钳制到 `MAX_LAYOUT_EXTENT`。百分比解析使用 `f64` 中间量，`base * percent / 100` 若产生非有限值按 `MAX_LAYOUT_EXTENT` 处理；加 padding、加 margin、累加间距与坐标推进均沿用有限钳制辅助函数。最终写入 `Rect` 的坐标与尺寸仍为有限 `f32`。

`ContentBox` 的 `content + 2 * padding`、百分比 `width: 1000000%`、零内容宽度、空容器、`gap: 0%`、单子项、非有限程序化 `Length::Percent` 与 `Length::Px` 均须有限完成。任何节点宽高非负，`content_box` 不越出 `border_box`，同一输入重复计算结果逐项相同。

### 9. 共享几何、宏与跨层验证

求解后的 `border_box` 仍按原始 `source_index` 写回并交给既有 `append_node`/`build_node`；`content_box` 不新增第二套计算，`clip_rect` 仍为视口，`stacking_order` 仍按节点插入顺序。`LayoutTree::display_list` 与 `hit_test` 不感知 `box_sizing`、百分比或独立间距，只消费最终布局树几何。

验证矩阵分为七组：

1. 模型与级联：`Length`/`BoxSizing` 变体与重导出、`Style::default()`、七字段类型迁移、`apply_over` 对 `Px(0)`/`Percent(0)`/`ContentBox` 的显式覆盖、`gap` 与具体轴字段互不清除。
2. 宏通过/失败：全部合法盒子关键字、像素/百分比长度、`row-gap`/`column-gap`、重复属性；负数、空值、未知单位、`em`/`rem`/`calc()`、畸形小数、溢出、`padding`/`margin`/`flex-basis` 百分比与非法规格编译失败。
3. 百分比与盒模型：父内容盒与根视口参照、行/列方向物理轴不交换、`>100%` 溢出、`BorderBox`/`ContentBox` 差异、`auto` 两模式一致、`min/max` 约束边框盒、`content_box` 钳制与过量 padding。
4. 独立间距：`row-gap`/`column-gap` 覆盖 `gap` 回退、`gap` 百分比按物理轴解析、Row/Column 映射、换行与 `align-content` 行间距离、`justify-content` 额外余量、端点和单子项无间距。
5. 固有尺寸与数值：无包含块时百分比宽高/约束/间距规则、像素物理轴间距、自动父容器二次实际解析、`NaN`/无穷/负数/极大长度、空与零尺寸容器、确定性与无 panic。
6. 共享几何与兼容：缺省 `box-sizing`、回退 `gap` 与既有 `320 x 200` 坐标/显示列表/命中/组件/运行期零回归；新场景显示命令矩形等于 `border_box`、命中返回对应节点；CPU/GPU 输出一致。
7. 文档与门禁：更新五份文档与蓝图第 6.1/6.4 节，运行 Rust 格式、Clippy、workspace 测试、依赖策略、垂直切片双后端、OpenSpec 严格校验与 `git diff --check`，完成代码审查与安全审查后再同步规格。

## Risks / Trade-offs

- [`Style` 长度字段签名迁移] → 直接以 Rust 构造 `Style` 的调用方需要改写为 `Length::Px`；`style!` 与解析后的几何保持兼容。这是引入类型化百分比不可避免的 API 迁移，会在文档和版本说明中明确。
- [`gap` 不重置具体轴间距] → 与 CSS 简写顺序语义不同，但严格符合本框架逐字段级联；文档明确“具体轴字段存在即优先”，避免规则顺序产生隐式清空。
- [`min/max` 仍约束边框盒] → `ContentBox` 与较小 `max-*` 组合时最终内容盒会被压缩；这是保持既有约束契约的裁决，测试和文档会给出明确数值示例。
- [`flex-basis: Px` 仍按边框盒解释] → `ContentBox` 下的 flex 基值尚不具备完整 CSS 语义；本轮将其列为明确非目标，避免悄悄改变既有 flex 求解与组件回归。
- [百分比在无包含块固有测量中按零贡献] → 自动尺寸父容器可能先得到较小固有尺寸，再在确定包含块后解析子项百分比；该单次规则保证终止，但不等同浏览器完整固有尺寸算法，文档明确限制。
- [交叉轴固有尺寸沿用现有公式形状] → 为不破坏统一 `gap` 的历史像素结果，物理轴间距仍按既有公式纳入宽度/高度测量；后续 wrap-aware/完整固有尺寸阶段再统一重构。
