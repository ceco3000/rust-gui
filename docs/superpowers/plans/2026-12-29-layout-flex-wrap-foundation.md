# 多行 Flex 布局基础实现计划

> **执行状态：已完成并归档。**

> **For agentic workers:** 必须在 `plan_approved` 通过后，使用 `superpowers:subagent-driven-development`（推荐）或 `superpowers:executing-plans` 按任务逐步实施。步骤使用复选框（`- [ ]`）跟踪。每个任务先写失败测试，再写最小实现并复跑验证；本仓库未获用户明确要求时不得执行 `git commit`、创建分支或推送。

**Goal / 目标：** 在现有布局约束与单行 flex 求解之上增加 `flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、`align-content`、`align-self` 与 `order` 的静态样式子集和确定性多行求解；缺省新属性时保持既有坐标、显示列表、命中、组件与 CPU/GPU 像素结果完全兼容。

**Architecture / 架构：** 公开样式模型与枚举扩展位于 `rgui-lang/src/style.rs`，由 `rgui-lang/src/lib.rs` 重导出；编译期声明解析与 codegen 位于 `rgui-macros/src/css.rs`，只接受静态白名单关键字与可解析为 `i32` 的有符号十进制 `order`，不引入运行期解析。布局求解位于 `rgui-lang/src/layout.rs`：按 `(order, source_index)` 稳定确定视觉定位顺序，按初始外框主轴尺寸与统一 `gap` 贪心分组，每行独立复用既有 `resolve_flex_main`/`justify_offsets`，再按行盒交叉尺寸执行 `align-content`、`align-self` 与 `wrap-reverse` 映射，最后按原始 `source_index` 写回 `border_box` 并沿用现有递归建树、显示列表与命中链路。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`/`rgui-macros`/`rgui-graphics-core` 与 CPU/GPU 离屏渲染验证；不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-flex-wrap-foundation/proposal.md`
- `openspec/changes/layout-flex-wrap-foundation/design.md`
- `openspec/changes/layout-flex-wrap-foundation/specs/layout-flex-wrap/spec.md`
- `openspec/changes/layout-flex-wrap-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-flex-wrap` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏或 `Cargo.toml`。
- **规格算术勘误（按 `design.md` 公式实施）：** 已批准 `spec.md` 中“多行下 stretch 使用所在行高度而非容器高度”场景存在笔误。第一行仅含高 `30px` 的 `A`（`align-self: flex-end`）与初始固有高 `20px` 的 `B`（`align-self: stretch`）时，第一行最终行高为 `max(30, 20) = 30px`；`A` 的外框交叉尺寸等于行高，故其行内起点偏移应为 `30 - 30 = 0px`，而不是 `10px`。实现与测试按 `0px` 执行；不得静默修改已批准 OpenSpec 文件（否则 `spec_approved` 摘要失效），如确需修订规格必须重新走审批流程。
- `MAX_LAYOUT_EXTENT = f32::MAX / 4.0`；程序化样式中 `NaN`、正负无穷、负长度/权重归一化为 `0.0`，极大有限长度钳制到 `MAX_LAYOUT_EXTENT`；所有行分组、自由空间、行盒分布与坐标映射使用 `f64` 中间量，最终尺寸钳制到 `[0, MAX_LAYOUT_EXTENT]`、坐标钳制到 `[-MAX_LAYOUT_EXTENT, MAX_LAYOUT_EXTENT]`。
- 缺省语义：`flex_wrap = Nowrap`、`align_content = Stretch`、`align_self = Auto`、`order = 0`；既有缺省不变：`align_items = Stretch`、`justify_content = FlexStart`、`flex_shrink = 0`、`flex_basis = Auto`。
- `Nowrap` 始终生成单行并忽略 `align-content`；单行交叉空间直接使用容器内容交叉尺寸，以保持既有 `align-items: stretch` 与交叉轴定位结果。
- `Wrap`/`WrapReverse` 即使只生成一行也按 `align-content` 处理：缺省 `Stretch` 将正自由交叉空间均分给行盒且不增加行间额外距离；其他模式保持初始行高并按对应分布定位。
- `gap` 同时作为同一行相邻子项的主轴间距与相邻行盒之间的基础交叉间距；行首、行尾与容器端点不注入 `gap`；`space-*` 额外余量叠加在基础 `gap` 上，只加在相邻项/相邻行之间。
- 换行按视觉定位顺序单次前向扫描：空行无条件接收首个项（即使超宽或容器为零尺寸），行非空时仅当 `used + gap + outer_main <= container_main` 才并入，否则换行；空子项列表不建行。
- 每行独立调用 `resolve_flex_main` 与 `justify_offsets`；行内 `flex-grow`/`flex-shrink` 冻结迭代、正/非正自由空间回退、单/多子项 `justify-content` 语义沿用既有实现；一行结果不得影响其他行。
- 行盒初始交叉尺寸为该行子项假设外框交叉尺寸（显式交叉尺寸或递归 `intrinsic_size`，先不因 stretch 扩大）的最大值。
- `align-self` 有效对齐为 `Auto` 回退父级 `align_items`，其余值直接覆盖；仅未显式设置交叉尺寸且有效对齐为 `Stretch` 的项拉伸到所在行盒最终交叉尺寸减两侧 `margin` 后应用交叉轴 `min/max`；显式交叉尺寸项不拉伸；被 `max-*` 钳小的 stretch 项保持行内流向起点对齐。
- `wrap-reverse` 只反转交叉轴流向（从物理交叉轴终点向起点），不改变 `order`、换行分组、行内主轴顺序或 `justify-content`；首行靠近物理终点、后续行向物理起点堆叠，`align-content`/`align-self` 的 `flex-start`/`flex-end` 按反转后的流向解释。
- `order` 按 `(order, source_index)` 稳定排序，直接比较 `i32`，不做 `i32` 减法；只改变 `border_box` 定位，不改变 `LayoutTree::children`、`source_path`、`stacking_order`、节点插入顺序、绘制层叠或命中层叠。
- `intrinsic_size` 保持现有单行公式（主轴累加子项贡献与 `(n - 1) * gap`、交叉轴取最大值、再纳入 `padding` 与 `min/max`），不增加换行感知或 `order`/`align-self` 处理。
- 不实现：百分比、`em`/`rem`/`calc()`、`auto` margin/约束、独立 `row-gap`/`column-gap`、`grid`、绝对/固定/粘性定位、`overflow`/滚动/嵌套裁剪、`z-index`、RTL/逻辑属性、宽高比、`box-sizing`、基线对齐、文本/图片固有尺寸、增量布局、稳定节点身份、像素网格取整、窗口平台集成、运行期解析器、JIT、GC 或新依赖。

## Test Strategy

| 验收域 | 自动化测试 |
|---|---|
| `Style` 新字段、枚举重导出、缺省值、`apply_over` 级联（含 `order: Some(0)` 与 `AlignSelf::Auto` 覆盖） | `rgui-lang/tests/style_macro.rs` |
| `style!` 全部合法关键字、`order` 正负/零/`i32::MIN`/`i32::MAX`、重复声明 | `rgui-lang/tests/style_macro.rs`、`rgui-lang/tests/ui/pass/style_valid.rs` |
| `style!` 非法关键字/单位/小数/空值/溢出/额外 token 编译失败 | `rgui-lang/tests/compile_fail.rs` + `rgui-lang/tests/ui/fail/*.rs` + `*.stderr` |
| `order` 稳定排序、`source_index` 写回、树/层叠不变 | `rgui-lang/tests/layout_flex_wrap.rs`、`rgui-lang/tests/layout_tree.rs` |
| 换行分组：精确贴合、超出 1px、超宽单项、零容器、空子项、巨大 `gap` | `rgui-lang/tests/layout_flex_wrap.rs` |
| 每行独立 grow/shrink 与六种 `justify-content` | `rgui-lang/tests/layout_flex_wrap.rs` |
| 行盒交叉尺寸、`align-content` 七种模式、单行退化、非正自由空间 | `rgui-lang/tests/layout_flex_wrap.rs` |
| `align-self` 五种值、行级 stretch、显式尺寸与 `max-*` 钳制 | `rgui-lang/tests/layout_flex_wrap.rs` |
| `wrap-reverse` 在 Row/Column 下的行堆叠与行内 start/end | `rgui-lang/tests/layout_flex_wrap.rs` |
| 多行显示列表矩形与 `hit_test` 共用同一 `border_box` | `rgui-lang/tests/hit_testing.rs`、`rgui-lang/tests/layout_flex_wrap.rs` |
| 极端 `order`、巨大 `gap`、零尺寸、`NaN`/无穷/负数长度有限且终止 | `rgui-lang/tests/layout_flex_wrap.rs` |
| 缺省 `nowrap` 下旧 `320 x 200` 布局、显示列表、命中、组件、运行期与 CPU/GPU 基线零回归 | 既有测试 + `cargo test -p rgui-workspace-checks` + `cargo run -p rgui-vertical-slice -- --backend both` |
| 桌面/移动视口多行渲染证据与 CPU/GPU 一致 | `cargo run -p rgui-vertical-slice --example layout_viewports` + `artifacts/renders/layout-*-{cpu,gpu}.png` |
| 规格、代码、文档、证据一致性 | Task 7/8 与 Delivery Conductor 门禁 |

## Task 1：样式模型、公开枚举重导出与级联

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-lang/tests/style_macro.rs`

**Interfaces:**

- Consumes：现有 `Style`（`Default + Clone + PartialEq`）、`StyleRule`、`StyleSheet::resolve` 与 `Style::apply_over`。
- Produces：`rgui_lang::FlexWrap`、`rgui_lang::AlignContent`、`rgui_lang::AlignSelf` 三个 `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` 公开枚举；`Style` 新增 `pub flex_wrap: Option<FlexWrap>`、`pub align_content: Option<AlignContent>`、`pub align_self: Option<AlignSelf>`、`pub order: Option<i32>`；`apply_over` 逐字段以 `other.field.or(self.field)` 合并。

### Step 1：先写失败的样式模型与级联测试

在 `rgui-lang/tests/style_macro.rs` 导入新枚举并增加：

```rust
use rgui_lang::{AlignContent, AlignSelf, FlexWrap};

#[test]
fn multi_line_style_defaults_and_enums_are_public() {
    let style = Style::default();
    assert_eq!(style.flex_wrap, None);
    assert_eq!(style.align_content, None);
    assert_eq!(style.align_self, None);
    assert_eq!(style.order, None);
    assert_eq!(FlexWrap::Nowrap, FlexWrap::Nowrap);
    assert_eq!(FlexWrap::Wrap, FlexWrap::Wrap);
    assert_eq!(FlexWrap::WrapReverse, FlexWrap::WrapReverse);
    assert_eq!(AlignContent::Stretch, AlignContent::Stretch);
    assert_eq!(AlignContent::FlexStart, AlignContent::FlexStart);
    assert_eq!(AlignContent::FlexEnd, AlignContent::FlexEnd);
    assert_eq!(AlignContent::Center, AlignContent::Center);
    assert_eq!(AlignContent::SpaceBetween, AlignContent::SpaceBetween);
    assert_eq!(AlignContent::SpaceAround, AlignContent::SpaceAround);
    assert_eq!(AlignContent::SpaceEvenly, AlignContent::SpaceEvenly);
    assert_eq!(AlignSelf::Auto, AlignSelf::Auto);
    assert_eq!(AlignSelf::Stretch, AlignSelf::Stretch);
    assert_eq!(AlignSelf::FlexStart, AlignSelf::FlexStart);
    assert_eq!(AlignSelf::FlexEnd, AlignSelf::FlexEnd);
    assert_eq!(AlignSelf::Center, AlignSelf::Center);
}

#[test]
fn apply_over_cascades_multi_line_fields_and_resets_are_explicit() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("base".into())]] },
            style: Style {
                flex_wrap: Some(FlexWrap::Wrap),
                align_content: Some(AlignContent::SpaceBetween),
                align_self: Some(AlignSelf::FlexEnd),
                order: Some(5),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("override".into())]] },
            style: Style {
                align_self: Some(AlignSelf::Auto),
                order: Some(0),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Button,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    });
    assert_eq!(resolved.flex_wrap, Some(FlexWrap::Wrap));
    assert_eq!(resolved.align_content, Some(AlignContent::SpaceBetween));
    assert_eq!(resolved.align_self, Some(AlignSelf::Auto));
    assert_eq!(resolved.order, Some(0));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
```

预期编译失败：`AlignContent`/`AlignSelf`/`FlexWrap` 未导出且 `Style` 缺少四个新字段。

### Step 3：最小实现

- 在 `rgui-lang/src/style.rs` 新增三个公开枚举（`Copy + Eq`）与四个 `Option` 字段。
- 在 `Style::apply_over` 中追加四个 `other.field.or(self.field)` 赋值，显式 `Some(0)` 与 `Some(AlignSelf::Auto)` 作为有效值覆盖前值。
- 在 `rgui-lang/src/lib.rs` 的 `pub use style::{...}` 中重导出 `AlignContent, AlignSelf, FlexWrap`。
- 编译并确认所有既有 `Style { .. }` 字面量均已使用 `..Style::default()`；如发现缺字段的完整字面量，补齐 `flex_wrap: None, align_content: None, align_self: None, order: None`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_macro
```

**检查点：** 样式模型与级联测试通过，既有样式测试无回归。

## Task 2：`style!` 静态解析、codegen 与编译失败样例

**Files:**

- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Modify: `rgui-lang/tests/compile_fail.rs`（如新增 `.rs` 样例需要显式 `#[test]` 条目）
- Add: `rgui-lang/tests/ui/fail/style_invalid_flex_wrap.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_align_content.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_align_self.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_order_decimal.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_order_unit.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_order_overflow.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_order_empty.rs` + `.stderr`

**Interfaces:**

- Consumes：现有 `StyleSpec`、`CssParser::apply_declaration`、`parse_length`、`parse_weight`、`expand_style` 与 `expand_optional` 模式。
- Produces：解析静态声明 `flex-wrap`（`nowrap`/`wrap`/`wrap-reverse`）、`align-content`（七种关键字）、`align-self`（`auto`/`stretch`/`flex-start`/`flex-end`/`center`）与 `order`（`[+-]?[0-9]+` 且 `parse::<i32>()` 成功）；`expand_style` 直接生成 `rgui_lang::FlexWrap::*`、`rgui_lang::AlignContent::*`、`rgui_lang::AlignSelf::*` 与 `Some(i32)`/`None` 字面量，同规则重复声明以最后一次为准。

### Step 1：先写失败的宏解析测试

在 `rgui-lang/tests/style_macro.rs` 增加：

```rust
#[test]
fn style_macro_parses_multi_line_flex_declarations() {
    let sheet = style! { "
        .nowrap { flex-wrap: nowrap; align-content: stretch; align-self: auto; order: -2147483648; }
        .wrap { flex-wrap: wrap; align-content: space-between; align-self: stretch; order: +2147483647; }
        .reverse { flex-wrap: wrap-reverse; align-content: space-evenly; align-self: center; order: 0; }
        .override { flex-wrap: wrap; flex-wrap: nowrap; order: 3; order: -7; }
    " };
    let nowrap = &sheet.rules()[0].style;
    assert_eq!(nowrap.flex_wrap, Some(FlexWrap::Nowrap));
    assert_eq!(nowrap.align_content, Some(AlignContent::Stretch));
    assert_eq!(nowrap.align_self, Some(AlignSelf::Auto));
    assert_eq!(nowrap.order, Some(i32::MIN));
    let wrap = &sheet.rules()[1].style;
    assert_eq!(wrap.flex_wrap, Some(FlexWrap::Wrap));
    assert_eq!(wrap.align_content, Some(AlignContent::SpaceBetween));
    assert_eq!(wrap.align_self, Some(AlignSelf::Stretch));
    assert_eq!(wrap.order, Some(i32::MAX));
    let reverse = &sheet.rules()[2].style;
    assert_eq!(reverse.flex_wrap, Some(FlexWrap::WrapReverse));
    assert_eq!(reverse.align_content, Some(AlignContent::SpaceEvenly));
    assert_eq!(reverse.align_self, Some(AlignSelf::Center));
    assert_eq!(reverse.order, Some(0));
    assert_eq!(sheet.rules()[3].style.flex_wrap, Some(FlexWrap::Nowrap));
    assert_eq!(sheet.rules()[3].style.order, Some(-7));
}

#[test]
fn style_macro_remains_static_for_all_align_content_and_align_self_values() {
    let sheet = style! { "
        .a { align-content: flex-start; align-self: flex-start; }
        .b { align-content: flex-end; align-self: flex-end; }
        .c { align-content: center; align-self: auto; }
        .d { align-content: space-around; }
        .e { align-content: space-evenly; }
    " };
    assert_eq!(sheet.rules()[0].style.align_content, Some(AlignContent::FlexStart));
    assert_eq!(sheet.rules()[0].style.align_self, Some(AlignSelf::FlexStart));
    assert_eq!(sheet.rules()[1].style.align_content, Some(AlignContent::FlexEnd));
    assert_eq!(sheet.rules()[1].style.align_self, Some(AlignSelf::FlexEnd));
    assert_eq!(sheet.rules()[2].style.align_content, Some(AlignContent::Center));
    assert_eq!(sheet.rules()[2].style.align_self, Some(AlignSelf::Auto));
    assert_eq!(sheet.rules()[3].style.align_content, Some(AlignContent::SpaceAround));
    assert_eq!(sheet.rules()[4].style.align_content, Some(AlignContent::SpaceEvenly));
}
```

在 `rgui-lang/tests/ui/pass/style_valid.rs` 中追加一条带全部新合法声明的样式。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
```

预期失败：`style!` 报告 `不支持的 CSS 属性 'flex-wrap'` 等错误，编译失败。

### Step 3：最小实现

- 在 `rgui-macros/src/css.rs` 的 `StyleSpec` 增加 `flex_wrap`、`align_content`、`align_self`、`order` 四个 `Option` 字段；新增本地枚举及 `parse_order`。
- 在 `apply_declaration` 中按静态白名单分派；非法值错误信息分别包含 `不支持的 flex-wrap 值`、`不支持的 align-content 值`、`不支持的 align-self 值` 与 `非法 order`。
- `parse_order` 先验证 `value` 满足 `[+-]?[0-9]+`（首个字符可选 `+`/`-`，其余至少一位 ASCII 数字），再 `parse::<i32>()`，失败统一返回 `self.error(format!("非法 order '{value}'"))`。
- 在 `expand_style` 中把四个字段转成 `expand_optional(...)` 的 `rgui_lang::*::Variant` 字面量与 `Literal::i32_suffixed`，并补齐生成结构体字面量字段。
- 新增编译失败样例，覆盖非法关键字、小数、单位、空值、正负溢出与额外 token；使用 `TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail` 生成对应 `.stderr` 后人工核对每条诊断只指向 `style!` 声明错误。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**检查点：** 所有合法声明展开为公开枚举与 `i32` 字面量，非法声明均在编译期失败且无运行期解析路径。

## Task 3：`order` 稳定排序、换行分组与源索引写回

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_flex_wrap.rs`

**Interfaces:**

- Consumes：`NormalizedStyle`、`FlexItem`、`resolve_flex_main`、`justify_offsets`、`clamped_extent`、`clamped_coordinate`、`LayoutBuilder::build_node` 与 `append_node`。
- Produces：`NormalizedStyle` 扩展 `flex_wrap: FlexWrap`、`align_content: AlignContent`、`align_self: AlignSelf`、`order: i32`；`build_node` 内以 `source_index = 0..children.len()` 建立子项表与 `positioning_order`，完成按初始外框主轴尺寸的贪心分组，并先按原始 `source_index` 写回 `border_box`，再按原始子项顺序递归建树。

### Step 0：加载 Rust 专项技能

首次修改 Rust 源码前加载 ECC `rust-patterns` 与 `rust-testing`，按仓库既有风格实现并运行 `cargo fmt --check`/`clippy`/`test`。

### Step 1：先写失败的排序与分组测试

在 `rgui-lang/tests/layout_flex_wrap.rs` 增加测试辅助与首批测试：

```rust
use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Style, StyleSheet, Tag, ViewNode,
};

fn approx_eq(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1e-3
}

fn assert_rect_approx(actual: Rect, expected: Rect) {
    assert!(
        approx_eq(actual.x, expected.x)
            && approx_eq(actual.y, expected.y)
            && approx_eq(actual.width, expected.width)
            && approx_eq(actual.height, expected.height),
        "expected {expected:?}, got {actual:?}"
    );
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn order_stably_reorders_visual_positions_without_reordering_tree_or_stacking() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; flex-wrap: nowrap; align-items: flex-start; }
        .a { width: 40px; height: 20px; order: 1; background-color: #111111; }
        .b { width: 50px; height: 20px; order: 0; background-color: #222222; }
        .c { width: 60px; height: 20px; order: 1; background-color: #333333; }
        .d { width: 30px; height: 20px; order: -1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    assert_rect_approx(node_by_id(&tree, "d").border_box, Rect::new(0.0, 0.0, 30.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(30.0, 0.0, 50.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(80.0, 0.0, 40.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(120.0, 0.0, 60.0, 20.0));

    let root = tree.root();
    let child_ids = tree.children(root).unwrap();
    assert_eq!(
        child_ids
            .iter()
            .map(|id| tree.node(*id).unwrap().source_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("a"), Some("b"), Some("c"), Some("d")]
    );
    assert_eq!(
        tree.nodes()
            .iter()
            .map(|node| node.stacking_order)
            .collect::<Vec<_>>(),
        (0..tree.nodes().len() as u32).collect::<Vec<_>>()
    );
}

#[test]
fn wrap_groups_by_initial_outer_main_size_and_exact_fit_stays_on_line() {
    let sheet = style! { "
        .root { width: 180px; height: 200px; gap: 10px; flex-wrap: wrap; align-items: flex-start; align-content: flex-start; }
        .a { width: 40px; height: 20px; }
        .b { width: 40px; height: 20px; }
        .c { width: 100px; height: 20px; }
        .d { width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 40.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(50.0, 0.0, 40.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(0.0, 30.0, 100.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "d").border_box, Rect::new(110.0, 30.0, 40.0, 20.0));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

预期失败：`order`/`flex-wrap` 声明未支持、节点坐标仍按单行顺序排列。

### Step 3：最小实现

- 在 `NormalizedStyle::from_style` 解析四个新字段缺省值：`flex_wrap = style.flex_wrap.unwrap_or(FlexWrap::Nowrap)`、`align_content = style.align_content.unwrap_or(AlignContent::Stretch)`、`align_self = style.align_self.unwrap_or(AlignSelf::Auto)`、`order = style.order.unwrap_or(0)`。
- 为每个子项保留 `source_index`、`FlexItem`、初始交叉信息与 `NormalizedStyle`；用 `positioning_order: Vec<usize>` 表示视觉定位顺序：先 `0..child_count`，再 `sort_by_key(|index| (child_order[*index], *index))`（排序键为 `(i32, usize)`，不做减法）。
- 实现纯函数 `build_flex_lines(positioning_order: &[usize], outer_main: &[f64], container_main: f64, gap: f64, flex_wrap: FlexWrap) -> Vec<Vec<usize>>`：
  - `Nowrap`：若非空返回 `vec![positioning_order.to_vec()]`，否则空。
  - `Wrap`/`WrapReverse`：前向扫描；`current` 为空时无条件推入当前项；否则若 `used + gap + outer_main[index] <= container_main` 则并入（`used += gap + outer_main`），否则结束当前行并以当前项开启新行（`used = outer_main[index]`）。
  - 所有累加使用 `f64`，比较直接以 `<=` 处理精确贴合；空子项列表返回空 `Vec`。
- 先在 `build_node` 中保留既有递归顺序：创建 `geometries: Vec<Option<Rect>>`（长度 `child_count`），按行求解后以 `source_index` 写入，再按 `(0..child_count)` 顺序调用 `self.build_node` 并通过 `source_path.push(source_index)` 保持路径与 `children` 顺序。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

**检查点：** `order` 稳定排序与坐标正确，树顺序、`source_path`、`stacking_order` 保持原始顺序，精确贴合不换行、超出即换行。

## Task 4：每行独立主轴 flex 求解与 `justify-content`

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_flex_wrap.rs`

**Interfaces:**

- Consumes：Task 3 的 `positioning_order`、`FlexLine`/分组函数与既有 `resolve_flex_main(&[FlexItem], f64, f64) -> MainSolution`、`justify_offsets(JustifyContent, f64, usize) -> (f64, f64)`。
- Produces：每行独立的主轴尺寸、行自由空间、每项最终主轴边框尺寸与行内主轴坐标；所有行共用容器内容主轴尺寸与统一 `gap`；超宽单项保持行内负自由空间回退，不串行影响其他行。

### Step 1：先写失败的每行独立主轴测试

在 `rgui-lang/tests/layout_flex_wrap.rs` 增加：

```rust
#[test]
fn each_line_solves_grow_shrink_and_justify_independently() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 40px; height: 20px; flex-grow: 1; }
        .b { width: 40px; height: 20px; flex-grow: 1; }
        .c { width: 100px; height: 20px; flex-grow: 1; }
        .d { width: 40px; height: 20px; flex-grow: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 85.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(95.0, 0.0, 85.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(0.0, 30.0, 130.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "d").border_box, Rect::new(140.0, 30.0, 40.0, 20.0));
}

#[test]
fn each_line_applies_space_between_with_base_gap() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; justify-content: space-between; align-content: flex-start; align-items: flex-start; }
        .card { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child((0..4).map(|_| ViewNode::new(Tag::Panel).class_str("card")).collect());
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    let children = tree.children(tree.root()).unwrap();
    assert_rect_approx(tree.node(children[0]).unwrap().border_box, Rect::new(0.0, 0.0, 60.0, 20.0));
    assert_rect_approx(tree.node(children[1]).unwrap().border_box, Rect::new(120.0, 0.0, 60.0, 20.0));
    assert_rect_approx(tree.node(children[2]).unwrap().border_box, Rect::new(0.0, 30.0, 60.0, 20.0));
    assert_rect_approx(tree.node(children[3]).unwrap().border_box, Rect::new(120.0, 30.0, 60.0, 20.0));
}

#[test]
fn shrink_and_non_positive_free_space_are_per_line() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; gap: 10px; flex-wrap: wrap; justify-content: center; align-content: flex-start; align-items: flex-start; }
        .s1 { width: 130px; height: 20px; flex-shrink: 1; }
        .s2 { width: 150px; height: 20px; flex-shrink: 0; }
        .s3 { width: 40px; height: 20px; flex-shrink: 1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="s1" class="s1" />
            <Panel id="s2" class="s2" />
            <Panel id="s3" class="s3" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    assert_rect_approx(node_by_id(&tree, "s1").border_box, Rect::new(0.0, 0.0, 100.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "s2").border_box, Rect::new(-25.0, 30.0, 150.0, 20.0));
    assert_rect_approx(node_by_id(&tree, "s3").border_box, Rect::new(30.0, 60.0, 40.0, 20.0));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

预期失败：仍按单行总子项求解，第二行项落在第一行或尺寸错误。

### Step 3：最小实现

- 对 `lines` 中每一行按 `positioning_order` 顺序构造该行 `Vec<FlexItem>`（`initial_main`/`margin`/`grow`/`shrink`/`min_main`/`max_main` 均取该子项既有解析），调用 `resolve_flex_main(&line_items, content_main_size, gap)`。
- 调用 `justify_offsets(norm.justify_content, solution.free, line_items.len())` 得到 `(start_offset, extra_between)`。
- 从 `content_main_start + start_offset` 开始逐项定位：`border_main = clamped_coordinate(cursor + margin)`，记录该 `source_index` 的最终主轴边框与位置；`cursor = clamped_coordinate(cursor + border_main + 2 * margin)`，非行末项再 `cursor = clamped_coordinate(cursor + gap + extra_between)`。
- 保持既有单行缺省路径等值：当 `flex_wrap == Nowrap` 且行数为 1 时，上述计算与旧实现使用相同 `resolve_flex_main`/`justify_offsets`/坐标钳制顺序，确保旧几何逐项一致。
- 若单行存在多个超宽/负自由空间项，直接沿用 `resolve_flex_main` 与 `justify_offsets` 的既有无正自由空间回退，不新增特殊裁剪。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

**检查点：** 各行的 grow/shrink 与 `justify-content` 独立求解，基础 `gap` 始终保留，旧单行测试不回归。

## Task 5：行盒交叉轴、`align-content`、`align-self` 与 `wrap-reverse`

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_flex_wrap.rs`

**Interfaces:**

- Consumes：Task 3/4 的行分组与主轴结果；`NormalizedStyle` 的 `align_items`、`align_content`、`align_self`、`flex_wrap`；`intrinsic_size` 与 `clamp_axis_f64`/`clamped_extent`/`clamped_coordinate`。
- Produces：每行最终交叉尺寸、行间偏移与 `gap`、每个子项最终交叉边框尺寸与物理交叉坐标；实现 `Wrap`/`WrapReverse` 的 `align-content` 七种模式与 `align-self` 五种值，且 `Nowrap` 忽略 `align-content`。

### Step 1：先写失败的交叉轴与反向测试

在 `rgui-lang/tests/layout_flex_wrap.rs` 增加（覆盖七种 `align-content`、非正自由空间、单行退化、行级 stretch、`align-self` 覆盖与 `wrap-reverse` Row/Column）：

```rust
#[test]
fn align_content_distributes_two_lines_in_seven_modes() {
    let cases: [(AlignContent, f32); 7] = [
        (AlignContent::Stretch, 105.0),
        (AlignContent::FlexStart, 30.0),
        (AlignContent::FlexEnd, 180.0),
        (AlignContent::Center, 105.0),
        (AlignContent::SpaceBetween, 180.0),
        (AlignContent::SpaceAround, 142.5),
        (AlignContent::SpaceEvenly, 130.0),
    ];
    for (align_content, expected_second_y) in cases {
        let sheet = StyleSheet::new(vec![
            StyleRule {
                selector: Selector { segments: vec![vec![SelectorPart::Tag(Tag::Row)]] },
                style: Style {
                    width: Some(180.0),
                    height: Some(200.0),
                    gap: Some(10.0),
                    flex_wrap: Some(FlexWrap::Wrap),
                    align_content: Some(align_content),
                    align_items: Some(AlignItems::FlexStart),
                    ..Style::default()
                },
            },
            StyleRule {
                selector: Selector { segments: vec![vec![SelectorPart::Tag(Tag::Panel)]] },
                style: Style {
                    width: Some(60.0),
                    height: Some(20.0),
                    ..Style::default()
                },
            },
        ]);
        let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
            .extend_child((0..3).map(|_| ViewNode::new(Tag::Panel)).collect());
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
        let first_types = tree.children(tree.root()).unwrap();
        let second_y = tree.node(first_types[2]).unwrap().border_box.y;
        assert!(approx_eq(second_y, expected_second_y), "{align_content:?}: expected {expected_second_y}, got {second_y}");
    }
}

#[test]
fn align_content_non_positive_free_space_and_single_line_fallback() {
    let sheet = style! { "
        .root { width: 180px; height: 40px; gap: 10px; flex-wrap: wrap; align-content: center; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child((0..3).map(|_| ViewNode::new(Tag::Panel).class_str("item")).collect());
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 40));
    let children = tree.children(tree.root()).unwrap();
    assert_rect_approx(tree.node(children[0]).unwrap().border_box, Rect::new(0.0, -5.0, 60.0, 20.0));
    assert_rect_approx(tree.node(children[2]).unwrap().border_box, Rect::new(0.0, 25.0, 60.0, 20.0));
}

#[test]
fn align_self_overrides_align_items_and_line_stretch_uses_line_height() {
    let sheet = style! { "
        .root { width: 180px; height: 200px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 30px; align-self: flex-end; }
        .b { width: 60px; padding: 10px; align-self: stretch; }
        .c { width: 60px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 0.0, 60.0, 30.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(70.0, 0.0, 60.0, 30.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(0.0, 40.0, 60.0, 10.0));
}

#[test]
fn wrap_reverse_maps_row_and_column_to_physical_end() {
    let sheet = style! { "
        .row { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap-reverse; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 30px; }
        .b { width: 60px; height: 10px; }
        .c { width: 60px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="row">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(node_by_id(&tree, "a").border_box, Rect::new(0.0, 70.0, 60.0, 30.0));
    assert_rect_approx(node_by_id(&tree, "b").border_box, Rect::new(70.0, 90.0, 60.0, 10.0));
    assert_rect_approx(node_by_id(&tree, "c").border_box, Rect::new(0.0, 50.0, 60.0, 10.0));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

预期失败：`align_content`/`align_self`/`wrap-reverse` 尚未参与交叉轴求解，坐标仍按旧 `align_items` 与容器高度计算。

### Step 3：最小实现

- 对每个子项计算“未拉伸假设交叉边框尺寸”：显式交叉尺寸直接 `clamp(cross_axis, value)`；未显式则 `clamp(cross_axis, intrinsic_size(...))`。记 `hypothetical_cross[i]` 与 `outer_cross[i] = clamped_extent(hypothetical_cross[i] + 2 * margin[i])`。
- 每行初始交叉尺寸 `L_l = max(outer_cross[i] for i in line)`；空行不存在。
- `Nowrap`：唯一行最终交叉尺寸 = `content_cross_size`，不使用 `align-content`；`align_content` 任何值均被忽略。
- `Wrap`/`WrapReverse`：
  - `free = content_cross_size - sum(L_l) - gap * (lines.len() - 1)`（`f64`；`lines` 非空）。
  - `Stretch`：`free > 0` 时每行 `final_cross = L_l + free / line_count`，`(start_offset, extra_between) = (0, 0)`；否则 `final_cross = L_l`，`(0, 0)`。
  - 其余模式保持 `final_cross = L_l`，编写与 `justify_offsets` 同形的 `align_content_offsets(align_content, free, line_count)`：正自由空间按 `FlexStart/FlexEnd/Center/SpaceBetween(单行退化 0)/SpaceAround/SpaceEvenly`；`free <= 0` 时 `FlexStart`/`SpaceBetween = (0,0)`、`FlexEnd = (free,0)`、`Center`/`SpaceAround`/`SpaceEvenly = (free/2, 0)`。
- 行盒按流向累加：`flow_start` 初始为 `start_offset`，每行后 `flow_start += final_cross + gap + extra_between`；物理行起点：`Wrap` 为 `content_cross_start + flow_start`，`WrapReverse` 为 `content_cross_start + content_cross_size - flow_start - final_cross`。
- 每项有效对齐解析为 `AlignItems`：`AlignSelf::Auto` 取 `norm.align_items`，其余映射 `Stretch`/`FlexStart`/`FlexEnd`/`Center`。
  - 实际交叉边框：显式尺寸保持 `clamp`；未显式且有效对齐 `Stretch` 时 `clamp_axis_f64(max(0, final_cross - 2*m), min_cross, max_cross)`；其余用 `hypothetical_cross`。
  - 行内流向偏移 `d`：`FlexStart`/`Stretch` 为 `0`；`FlexEnd` 为 `final_cross - outer_cross_actual`；`Center` 为 `(final_cross - outer_cross_actual) / 2`。
  - 物理外框起点：`Wrap` 为 `line_start + d`；`WrapReverse` 为 `line_start + final_cross - d - outer_cross_actual`；边框起点为外框起点加 `margin`，最终 `clamped_coordinate`。
- 将每项的主轴与交叉轴坐标组合成 `Rect`（`Row` 时 `x=border_main, y=border_cross`；`Column` 时 `x=border_cross, y=border_main`）写回 `geometries[source_index]`。
- 保持 `intrinsic_size` 原样不改。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

**检查点：** 七种 `align-content`、负自由空间、单行退化、`align-self` 覆盖与 `wrap-reverse` 的行/列映射全部通过，`Nowrap` 忽略 `align-content`。

## Task 6：布局树、显示列表、命中与数值安全兼容

**Files:**

- Modify: `rgui-lang/tests/layout_flex_wrap.rs`
- Modify: `rgui-lang/tests/hit_testing.rs`
- Modify: `rgui-lang/tests/layout_tree.rs`

**Interfaces:**

- Consumes：`compute_layout`、`LayoutTree::display_list`、`LayoutTree::hit_test`、`append_node`/`build_node` 的既有几何不变量。
- Produces：多行最终 `border_box` 进入现有布局树、显示列表与命中链路；`order` 不改变 `stacking_order`；极端输入有限且确定终止；缺省 `nowrap` 下旧 `320 x 200` 场景与 CPU/GPU 输出零回归。

### Step 1：先写失败的跨层与数值安全测试

在 `rgui-lang/tests/layout_flex_wrap.rs` 增加：

```rust
#[test]
fn display_list_and_hit_test_share_multi_line_border_box() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; background-color: #0f172a; }
        .a { width: 60px; height: 20px; order: 1; background-color: #2563eb; }
        .b { width: 60px; height: 20px; order: 0; background-color: #16a34a; }
        .c { width: 60px; height: 20px; background-color: #f59e0b; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    let a = node_by_id(&tree, "a");
    assert_rect_approx(a.border_box, Rect::new(0.0, 30.0, 60.0, 20.0));
    let center = Point::new(a.border_box.x + 1.0, a.border_box.y + 1.0);
    assert_eq!(tree.hit_test(center), Some(a.id));
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) if fill.color == rgui_graphics_core::Color::rgb(37, 99, 235) => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.rect, a.border_box);
    assert_eq!(fill.clip, Some(rgui_graphics_core::Clip::new(Rect::new(0.0, 0.0, 180.0, 100.0))));
}

#[test]
fn extreme_order_gap_zero_size_and_invalid_lengths_are_finite() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("root".into())]] },
            style: Style {
                width: Some(0.0),
                height: Some(0.0),
                gap: Some(f32::MAX),
                flex_wrap: Some(FlexWrap::Wrap),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Tag(Tag::Panel)]] },
            style: Style {
                width: Some(f32::NAN),
                height: Some(-10.0),
                min_width: Some(f32::INFINITY),
                max_width: Some(-5.0),
                flex_grow: Some(f32::NAN),
                flex_shrink: Some(f32::INFINITY),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("min-order".into())]] },
            style: Style { order: Some(i32::MIN), ..Style::default() },
        },
        StyleRule {
            selector: Selector { segments: vec![vec![SelectorPart::Class("max-order".into())]] },
            style: Style { order: Some(i32::MAX), ..Style::default() },
        },
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Panel).class_str("max-order"),
        ViewNode::new(Tag::Panel).class_str("min-order"),
        ViewNode::new(Tag::Panel),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(64, 64));
    for node in tree.nodes() {
        assert!(node.border_box.x.is_finite() && node.border_box.y.is_finite());
        assert!(node.border_box.width.is_finite() && node.border_box.width >= 0.0);
        assert!(node.border_box.height.is_finite() && node.border_box.height >= 0.0);
        assert!(node.content_box.x >= node.border_box.x && node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_flex_wrap
```

预期失败：多行坐标、命中与数值用例尚未实现。

### Step 3：最小实现与兼容确认

- 确认 `build_node` 通过 `geometries[source_index]` 取得的 `Rect` 传给 `self.build_node(child, child_rect, Some(id), child_path, &child_ancestors, &child_style)`；`append_node` 继续计算 `content_box = clamped_content_box(border_box, padding)`、`visible` 与 `clip_rect = viewport`。
- 确认 `child_path.push(source_index)` 使用原始下标，`children` 列表按原始遍历顺序收集，`stacking_order` 仍由创建顺序分配。
- 对所有行内累计与分布使用 `f64`；除法前检查计数非零；对 `gap` 乘法使用 `f64` 后统一 `clamped_extent`/`clamped_coordinate`。
- 在 `rgui-lang/tests/hit_testing.rs`/`layout_tree.rs` 至少补充一条多行回归，覆盖裁剪与命中不新增父容器裁剪。
- 运行既有全部回归，确认 `nowrap` 缺省与旧 `320 x 200` 基线逐项不变。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang
cargo test -p rgui-runtime
cargo test -p rgui-workspace-checks
```

**检查点：** 多行几何在布局树、显示列表、命中三处一致；极端输入有限且终止；缺省回归全部通过。

## Task 7：多行垂直切片示例与桌面/移动 CPU/GPU 渲染证据

**Files:**

- Modify: `apps/rgui-vertical-slice/examples/layout_viewports.rs`

**Interfaces:**

- Consumes：`rgui_lang::{style, view, build_display_list}`、`rgui_graphics_cpu::CpuRenderer`、`rgui_graphics_gpu::GpuRenderer`、`rgui_vertical_slice::artifacts::write_png`。
- Produces：在 `320 x 200` 桌面与 `720 x 1280` 移动视口下渲染包含 `flex-wrap: wrap`、`order`、`align-content`、`align-self` 的确定场景；输出 `artifacts/renders/layout-desktop-{cpu,gpu}.png` 与 `artifacts/renders/layout-mobile-{cpu,gpu}.png`，并确认 CPU/GPU 帧逐字节一致。

### Step 1：先扩展示例并保留旧场景

- 保留既有 `showcase_styles()`/`showcase_view()` 的 `320 x 200` 主场景坐标与样式不变，作为旧基线。
- 在 `layout_viewports.rs` 新增多行标签流场景（例如 `.wrap-stage`、`.tag` 等类），仅在明确使用新属性的容器上启用 `flex-wrap: wrap; align-content: space-between;`，子项使用不同 `order`、`align-self` 与固定宽高，确保桌面与移动视口下都真实产生多行。
- 在 `render_viewport` 中同时渲染既有场景与多行场景，或为多行场景输出 `artifacts/renders/layout-wrap-{desktop,mobile}-{cpu,gpu}.png`，并继续检查 CPU/GPU `rgba8` 完全相等。

### Step 2：运行示例并确认新场景产生多行

```bash
cargo run -p rgui-vertical-slice --example layout_viewports
```

预期：生成全部 PNG 且无 CPU/GPU 差异错误。

### Step 3：检查产物与像素基线

```bash
cargo run -p rgui-vertical-slice -- --backend both
ls -lh artifacts/renders
```

人工检查桌面与移动 PNG（缩略图查看，遵循图片 ≤300KB 约束）确认多行布局可见、无重叠异常、带 `order` 子项按预期位置出现；记录文件路径与尺寸。

**检查点：** 桌面/移动视口均有多行渲染证据，CPU/GPU 一致，旧 `320 x 200` 像素基线未变化。

## Task 8：文档更新、ECC/安全审查、质量门禁与归档准备

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`（第 6.1、6.4 节）
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-flex-wrap-foundation/tasks.md`

**Interfaces:**

- Consumes：Task 1–7 实现与真实命令输出、`artifacts/renders/` 证据、OpenSpec 规格。
- Produces：与代码/测试一致的能力与限制文档、实际验证记录、已勾选任务清单、ECC/安全审查结论与可归档交付证据。

### Step 1：更新能力与边界文档

- `docs/language-subset.md`：记录 `flex-wrap`/`align-content`/`align-self`/`order` 合法静态值与 `order` 语法/`i32` 范围；缺省值；非法声明编译期失败；无运行期解析。
- `docs/layout-geometry.md`：记录 `order` 稳定视觉排序、贪心换行条件、每行独立主轴求解、统一 `gap` 作为项间距与行间距、`align-content` 七种模式与 `Stretch` 扩行、`align-self` 与行级 stretch/`max` 钳制、`wrap-reverse` 物理映射、`Nowrap` 忽略 `align-content`、`intrinsic_size` 仍为单行公式的限制、明确非目标。
- `docs/architecture.md`：说明 `rgui-lang` 仍是唯一布局求解者，`LayoutTree` 几何被显示列表与命中共享，`order` 不改树/层叠。
- `docs/framework-blueprint.md` 第 6.1、6.4 节：更新已实现的多行 flex 子集与仍缺失的完整布局能力（换行感知固有尺寸、`row-gap`/`column-gap`、定位、滚动、裁剪、grid 等）。

### Step 2：完成 ECC 专项与安全审查

- 使用 ECC `rust-patterns`/`rust-testing` 复核实现风格、错误处理与数值安全；执行 ECC 代码审查与 `security-review`，解决所有发现并记录结论。
- 检查无 `unsafe`、无新依赖、无反向依赖边、无运行期解析器/JIT/GC。

### Step 3：运行完整质量门禁并记录真实结果

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-flex-wrap-foundation --strict --no-interactive
git diff --check
```

按实际输出把命令、测试通过数量、垂直切片产物与桌面/移动视口证据写入 `docs/verification.md`；不得记录未实际运行的命令或未通过的结论。

### Step 4：更新任务清单并准备归档

- 仅对已完成且验证通过的条目在 `openspec/changes/layout-flex-wrap-foundation/tasks.md` 勾选，不回改已批准 `proposal.md`/`design.md`/`spec.md`。
- 在交付门禁前完成一致性复核：文档、规格、测试名、命令输出、渲染产物一致。
- 通过交付门禁后再执行 OpenSpec 规格同步与归档；归档前不得提交/推送（除非用户明确批准交付与提交）。

**检查点：** 文档准确、审查完成、全部门禁实际通过、验证记录与证据一致。

> **执行状态：已完成，等待交付确认。**
