# 逐轴 Overflow 与确定性逐轴滚动基础实现计划

> **执行状态：已完成，待交付审批。**

> **For agentic workers:** 必须按本计划逐任务执行 TDD：先加入失败测试或失败夹具，运行并确认预期失败，再做最小实现，复跑并记录真实结果。未被人工批准前不得修改实现文件；获批后只执行本计划，不得模拟批准、不得修改已批准规格，也不得自行推进任何额外人工门禁。

**Goal / 目标：** 在保留既有单值 `overflow`、`ScrollOffset`、`compute_layout`、`compute_layout_with_scroll_offsets`、单个 `Rect` 型 `clip_rect` 与既有 CPU/GPU 基线兼容性的前提下，交付完整的逐轴溢出基础：公开 `Style.overflow_x`/`overflow_y` 与 `LayoutNode.overflow_x`/`overflow_y`，实现简写与轴长属性的规则间及规则内覆盖顺序，让滚动范围、偏移归一化、嵌套累计、裁剪、可见性、粘性、固定、相对/绝对定位、滚轮祖先查找与 `sync` 状态都读取逐轴权威字段，并把文档和验证证据推进到版本 `1.11`。

**Architecture / 架构：** `rgui-lang/src/style.rs` 为 `Style` 增加两个可选轴字段，并在 `Style::apply_over` 实现后简写重置两轴、后长属性只覆盖对应轴的级联语义。`rgui-macros/src/css.rs` 在编译期扩展 `StyleSpec` 与声明折叠器，遇到简写同时更新两轴，遇到 `overflow-x`/`overflow-y` 只更新对应轴，再展开为最终字段字面量。`rgui-lang/src/layout.rs` 将 `NormalizedStyle`、`NodeVisualMeta` 与 `LayoutNode` 的轴字段设为唯一布局权威，保留 `LayoutNode.overflow` 作为 `Scroll > Auto > Hidden > Visible` 的保守聚合投影；滚动范围、偏移归一化、祖先累计、裁剪区间、粘性祖先选择、固定重置、显示与命中均按轴计算。`rgui-runtime/src/runtime.rs` 保持公开状态形状，用命中目标分别沿 x/y 父链查找最近同轴滚动祖先，逐轴累加后只重算一次布局，并在 `sync` 中按同一 `source_path` 检查任一方可滚动以决定保留和钳制。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-runtime`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；使用 `trybuild`、集成测试和离屏 CPU/GPU 渲染。不新增 crate、第三方依赖、`unsafe`、运行期 CSS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-per-axis-overflow-foundation/proposal.md`
- `openspec/changes/layout-per-axis-overflow-foundation/design.md`
- `openspec/changes/layout-per-axis-overflow-foundation/tasks.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-per-axis-overflow/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-overflow-clipping/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-scroll-container/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-sticky-positioning/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-fixed-positioning/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/layout-absolute-positioning/spec.md`
- `openspec/changes/layout-per-axis-overflow-foundation/specs/headless-interaction-runtime/spec.md`

## Global Constraints

- 只实施已批准的 `layout-per-axis-overflow-foundation` 范围。计划获批前仅允许写入 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、宏、测试、`Cargo.toml` 或实现文档。
- 不修改已批准的范围、设计或规格文件。发现规格与实现冲突时停止并要求重新确认规格，不得用代码改变契约。
- 首次编辑任一 Rust 源文件前，必须先加载 ECC `rust-patterns` 与 `rust-testing`；审查阶段加载 ECC `security-review` 并覆盖数值边界、状态隔离、依赖方向和禁止 `unsafe`。
- `Overflow` 四变体、`Style.overflow`、`Style::default()`、`ScrollOffset { pub x: f32, pub y: f32 }`、`compute_layout`、`compute_layout_with_scroll_offsets`、`InputEvent::Wheel` 与 `LayoutTree::node/display_list/hit_test` 的既有公开签名保持不变。
- `Style.overflow_x` 与 `Style.overflow_y` 缺省为 `None`；单条样式每轴按“轴字段 → `overflow` 简写 → `Visible`”解析。`apply_over` 遇到非 `None` 简写必须覆盖两轴，遇到轴字段必须只覆盖对应轴；当同一后规则同时有简写和轴字段时，轴字段在该规则内优先。
- `style!` 只在编译期接受精确小写 `visible|hidden|scroll|auto` 与精确属性名 `overflow`、`overflow-x`、`overflow-y`；拒绝 `clip`、空值、错误大小写、额外 token 和未知关键字，并保留对应属性语境诊断。
- `LayoutNode.overflow_x` 与 `LayoutNode.overflow_y` 是所有布局、裁剪、滚动、粘性、固定、显示、命中与运行时路径的唯一权威。`LayoutNode.overflow` 只输出保守聚合投影：两轴相同取该值，否则按 `Scroll > Auto > Hidden > Visible`。
- `Visible` 轴不裁剪不滚动；`Hidden` 轴只裁剪不滚动；`Scroll` 与 `Auto` 轴可裁剪、可滚动、无滚动条。容器不因自身 overflow 裁自身；固定节点进入时同时重置两轴裁剪和滚动基准，但自身轴 overflow 继续作用于后代。
- 有效裁剪在两轴分别维护区间，只有该祖先对应轴非 `Visible` 时才与该轴最终视觉 `border_box` 求交；最终合成为单个 `clip_rect`，任一轴交集非正时归一化为确定空矩形；可见与命中都要求两轴正面积交集。
- 所有范围、累计、求交和钳制使用 `f64` 中间精度并受 `MAX_LAYOUT_EXTENT` 约束，结果不得包含 `NaN`、无穷、负宽高或越界内容盒。禁止新增依赖、反向边、解释器、JIT、tracing GC 或 `unsafe`。
- 每个任务必须真实运行失败与通过命令后再勾选步骤；验证文档只能写入实际命令、真实结果和已观察到的 GPU 状态。未通过最终质量门禁前不得声称完成。
- 到达最终人工交付门禁后立即停止并汇报证据，等待明确的人工决定；不得自行推进任何未获批准的治理动作。

## Task 1：公开 `Style` 逐轴字段并实现确定性级联

**Files:**
- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/tests/style_model.rs`

**Interfaces:**
- Consumes: 现有 `Overflow::{Visible, Hidden, Scroll, Auto}`、`Style`、`StyleSheet::resolve`、`StyleRule`。
- Produces: `Style.overflow_x: Option<Overflow>`、`Style.overflow_y: Option<Overflow>`、兼容保留的 `Style.overflow: Option<Overflow>`，以及满足逐轴覆盖顺序的 `Style::apply_over(&mut self, other: &Style)`。

- [x] 在首次编辑 Rust 文件前加载 ECC 语言技能，然后先向 `rgui-lang/tests/style_model.rs` 追加以下失败测试：

```rust
#[test]
fn overflow_axis_fields_default_and_cascade_without_cross_axis_leakage() {
    let defaults = Style::default();
    assert_eq!(defaults.overflow, None);
    assert_eq!(defaults.overflow_x, None);
    assert_eq!(defaults.overflow_y, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let long_only = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                overflow_x: Some(Overflow::Scroll),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                overflow_x: Some(Overflow::Auto),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(long_only.overflow_x, Some(Overflow::Auto));
    assert_eq!(long_only.overflow_y, Some(Overflow::Hidden));

    let shorthand_reset = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                overflow_x: Some(Overflow::Scroll),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                overflow: Some(Overflow::Visible),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(shorthand_reset.overflow, Some(Overflow::Visible));
    assert_eq!(shorthand_reset.overflow_x, None);
    assert_eq!(shorthand_reset.overflow_y, None);

    let shorthand_with_axis = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                overflow_x: Some(Overflow::Scroll),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                overflow: Some(Overflow::Visible),
                overflow_y: Some(Overflow::Hidden),
                ..Style::default()
            },
        },
    ])
    .resolve(&query);
    assert_eq!(shorthand_with_axis.overflow, Some(Overflow::Visible));
    assert_eq!(shorthand_with_axis.overflow_x, None);
    assert_eq!(shorthand_with_axis.overflow_y, Some(Overflow::Hidden));
}
```

- [x] 运行 `cargo test -p rgui-lang --test style_model`，预期编译失败，错误指出 `Style` 缺少 `overflow_x` 与 `overflow_y`。
- [x] 在 `Style` 的 `overflow` 旁新增 `pub overflow_x: Option<Overflow>` 与 `pub overflow_y: Option<Overflow>`，并保持 `#[derive(Debug, Clone, Default, PartialEq)]`。
- [x] 将 `apply_over` 的 overflow 分支替换为以下精确顺序：

```rust
if let Some(shorthand) = other.overflow {
    self.overflow = Some(shorthand);
    self.overflow_x = other.overflow_x;
    self.overflow_y = other.overflow_y;
} else {
    self.overflow_x = other.overflow_x.or(self.overflow_x);
    self.overflow_y = other.overflow_y.or(self.overflow_y);
}
```

- [x] 重新运行 `cargo test -p rgui-lang --test style_model`，预期全部通过，且其他样式字段级联测试不回归。

## Task 2：扩展 `style!` 逐轴语法与源码顺序折叠

**Files:**
- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Modify: `rgui-lang/tests/ui/fail/style_invalid_overflow_x.rs`
- Modify: `rgui-lang/tests/ui/fail/style_invalid_overflow_y.rs`
- Modify: `rgui-lang/tests/ui/fail/style_invalid_overflow_x_scroll.rs`
- Modify: `rgui-lang/tests/ui/fail/style_invalid_overflow_y_auto.rs`
- Update diagnostics: `rgui-lang/tests/ui/fail/*.stderr`

**Interfaces:**
- Consumes: 现有 `StyleSpec`、`apply_declaration`、`parse_overflow`、`expand_style` 与已有直方图式编译期错误诊断。
- Produces: 编译期支持 `overflow`、`overflow-x`、`overflow-y` 的四个精确小写关键字，按同一规则源码顺序折叠并展开 `Style { overflow, overflow_x, overflow_y, .. }`。

- [x] 先向 `rgui-lang/tests/style_macro.rs` 追加以下失败测试：

```rust
#[test]
fn style_macro_folds_per_axis_overflow_in_source_order() {
    let sheet = style! { "
        .shorthand_then_axis { overflow: hidden; overflow-x: visible; }
        .axis_then_shorthand { overflow-x: visible; overflow: hidden; }
        .independent_axes { overflow-x: scroll; overflow-y: auto; }
        .repeated_longhands { overflow-x: auto; overflow-y: hidden; overflow-x: scroll; }
    " };

    let shorthand_then_axis = &sheet.rules()[0].style;
    assert_eq!(shorthand_then_axis.overflow, Some(Overflow::Hidden));
    assert_eq!(shorthand_then_axis.overflow_x, Some(Overflow::Visible));
    assert_eq!(shorthand_then_axis.overflow_y, Some(Overflow::Hidden));

    let axis_then_shorthand = &sheet.rules()[1].style;
    assert_eq!(axis_then_shorthand.overflow, Some(Overflow::Hidden));
    assert_eq!(axis_then_shorthand.overflow_x, Some(Overflow::Hidden));
    assert_eq!(axis_then_shorthand.overflow_y, Some(Overflow::Hidden));

    let independent_axes = &sheet.rules()[2].style;
    assert_eq!(independent_axes.overflow, None);
    assert_eq!(independent_axes.overflow_x, Some(Overflow::Scroll));
    assert_eq!(independent_axes.overflow_y, Some(Overflow::Auto));

    let repeated_longhands = &sheet.rules()[3].style;
    assert_eq!(repeated_longhands.overflow_x, Some(Overflow::Scroll));
    assert_eq!(repeated_longhands.overflow_y, Some(Overflow::Hidden));
}
```

- [x] 在 `rgui-lang/tests/ui/pass/style_valid.rs` 的 `.overflow-*` 规则后加入合法声明，覆盖简写后长属性、长属性后简写、双轴独立声明和重复声明：

```rust
        .overflow-per-axis-shorthand-then-axis { overflow: hidden; overflow-x: visible; }
        .overflow-per-axis-axis-then-shorthand { overflow-x: scroll; overflow: auto; }
        .overflow-per-axis-mixed { overflow-x: hidden; overflow-y: visible; }
```

- [x] 运行 `cargo test -p rgui-lang --test style_macro`，预期失败，宏对 `overflow-x`/`overflow-y` 报告未知声明或属性错误。
- [x] 在 `StyleSpec` 增加 `overflow_x: Option<OverflowSpec>` 与 `overflow_y: Option<OverflowSpec>`；扩展 `apply_declaration` 识别精确属性名 `overflow`、`overflow-x`、`overflow-y`，复用大小写敏感的 `parse_overflow` 四关键字解析并拒绝额外 token。
- [x] 在 `expand_style` 中按源码声明顺序折叠局部变量 `overflow`、`overflow_x`、`overflow_y`：遇到 `overflow` 简写时把三个状态都更新为简写值；遇到 `overflow-x`/`overflow-y` 时只更新对应轴；最终把 `overflow`、`overflow_x`、`overflow_y` 的 `Option<Overflow>` 展开到 `Style` 字面量。
- [x] 将四个已合法的旧失败夹具迁移为真正畸形输入，并保持大小写与诊断语境：

```rust
// style_invalid_overflow_x.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow-x: clip; }" }; }

// style_invalid_overflow_y.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow-y: Auto; }" }; }

// style_invalid_overflow_x_scroll.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow-x: scroll extra; }" }; }

// style_invalid_overflow_y_auto.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow-y: hidden extra; }" }; }
```

- [x] 保留 `style_invalid_overflow_clip.rs`、`style_invalid_overflow_extra_token.rs`、`style_missing_value.rs` 与大小写失败夹具；运行 trybuild 获取真实诊断，逐项确认错误信息包含对应轴属性语境后，只更新受影响 `.stderr` 期望文件。
- [x] 重新运行 `cargo test -p rgui-lang --test style_macro`，预期新增合法展开测试和全部 trybuild 通过/失败夹具均通过。

## Task 3：公开 `LayoutNode` 逐轴权威字段与保守聚合投影

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_per_axis_overflow.rs`

**Interfaces:**
- Consumes: `Style.overflow`、`Style.overflow_x`、`Style.overflow_y`、`append_node` 与 `NodeVisualMeta` 构造路径。
- Produces: `NormalizedStyle.overflow_x: Overflow`、`NormalizedStyle.overflow_y: Overflow`、`LayoutNode.overflow_x: Overflow`、`LayoutNode.overflow_y: Overflow`、内部 `NodeVisualMeta` 轴字段，以及确定性保守 `LayoutNode.overflow` 投影。

- [x] 先创建 `rgui-lang/tests/layout_per_axis_overflow.rs`，加入以下失败测试：

```rust
use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Overflow, Style, StyleQuery, StyleRule,
    StyleSheet, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn layout_nodes_preserve_axes_and_expose_conservative_projection() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .x_visible_y_scroll { width: 50px; height: 30px; overflow-x: visible; overflow-y: scroll; flex-shrink: 0; }
        .x_hidden_y_visible { width: 50px; height: 30px; overflow-x: hidden; overflow-y: visible; flex-shrink: 0; }
        .same_auto { width: 50px; height: 30px; overflow: auto; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="mixed-one" class="x_visible_y_scroll" />
            <Column id="mixed-two" class="x_hidden_y_visible" />
            <Column id="same" class="same_auto" />
            <Column id="default" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let mixed_one = node_by_id(&tree, "mixed-one");
    assert_eq!(mixed_one.overflow_x, Overflow::Visible);
    assert_eq!(mixed_one.overflow_y, Overflow::Scroll);
    assert_eq!(mixed_one.overflow, Overflow::Scroll);
    let mixed_two = node_by_id(&tree, "mixed-two");
    assert_eq!(mixed_two.overflow_x, Overflow::Hidden);
    assert_eq!(mixed_two.overflow_y, Overflow::Visible);
    assert_eq!(mixed_two.overflow, Overflow::Hidden);
    assert_eq!(node_by_id(&tree, "same").overflow_x, Overflow::Auto);
    assert_eq!(node_by_id(&tree, "same").overflow_y, Overflow::Auto);
    assert_eq!(node_by_id(&tree, "same").overflow, Overflow::Auto);
    assert_eq!(node_by_id(&tree, "default").overflow_x, Overflow::Visible);
    assert_eq!(node_by_id(&tree, "default").overflow_y, Overflow::Visible);
}

#[test]
fn single_style_axis_fields_override_shorthand_during_normalization() {
    let query = StyleQuery {
        tag: rgui_lang::Tag::Panel,
        id: None,
        classes: &["priority"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![StyleRule {
        selector: rgui_lang::Selector {
            segments: vec![vec![rgui_lang::SelectorPart::Class("priority".into())]],
        },
        style: Style {
            width: Some(rgui_lang::Length::Px(50.0)),
            height: Some(rgui_lang::Length::Px(30.0)),
            overflow: Some(Overflow::Hidden),
            overflow_x: Some(Overflow::Visible),
            overflow_y: None,
            ..Style::default()
        },
    }]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.overflow_x, Some(Overflow::Visible));
    assert_eq!(resolved.overflow_y, None);
    let view_node: ViewNode<()> = view! { <Panel id="priority" /> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let node = node_by_id(&tree, "priority");
    assert_eq!(node.overflow_x, Overflow::Visible);
    assert_eq!(node.overflow_y, Overflow::Hidden);
}
```

- [x] 运行 `cargo test -p rgui-lang --test layout_per_axis_overflow`，预期编译失败，指出 `LayoutNode` 缺少 `overflow_x`/`overflow_y`。
- [x] 在 `NormalizedStyle` 保存两个轴值；构造时使用 `style.overflow_x.or(style.overflow).unwrap_or(Overflow::Visible)` 与对应的 y 轴表达式，保持 `style.overflow` 不参与轴字段优先解析。
- [x] 在 `LayoutNode` 新增 `pub overflow_x: Overflow` 与 `pub overflow_y: Overflow`；新增私有聚合函数，在两轴相同时返回该值，不同时按 `Scroll > Auto > Hidden > Visible` 返回较强行为，并用它填入兼容的 `LayoutNode.overflow`。
- [x] 让 `NodeVisualMeta`、`AppendNodeContext`、`append_node` 与 `build_node` 显式传递 `overflow_x`/`overflow_y`；不得从聚合后的 `overflow` 反推任何轴字段。
- [x] 重新运行 `cargo test -p rgui-lang --test layout_per_axis_overflow`，预期两个测试通过；再运行 `cargo test -p rgui-lang --test layout_scroll_container`，预期既有单值兼容测试通过。

## Task 4：逐轴滚动范围、归一化、嵌套累计与固定隔离

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/tests/layout_per_axis_overflow.rs`

**Interfaces:**
- Consumes: Task 1–3 的 `Style` 轴字段、`NormalizedStyle` 轴字段、`LayoutNode` 轴字段和既有 `ScrollOffset`/`MAX_LAYOUT_EXTENT` 路径。
- Produces: 逐轴滚动范围与归一化、按 `source_path` 保存的逐轴最终偏移、只累计可滚动轴、固定节点重置两轴滚动基准、`applied_scroll_offset` 在任一轴可滚动时返回完整 `ScrollOffset` 且不可滚动轴为零。

- [x] 向 `rgui-lang/tests/layout_per_axis_overflow.rs` 追加以下失败测试：

```rust
use std::collections::BTreeMap;
use rgui_graphics_core::{Point, Rect};
use rgui_lang::{compute_layout_with_scroll_offsets, ScrollOffset};

fn assert_rect(actual: Rect, expected: Rect) {
    assert!((actual.x - expected.x).abs() <= 1e-3, "x: {actual:?} != {expected:?}");
    assert!((actual.y - expected.y).abs() <= 1e-3, "y: {actual:?} != {expected:?}");
    assert!((actual.width - expected.width).abs() <= 1e-3);
    assert!((actual.height - expected.height).abs() <= 1e-3);
}

#[test]
fn per_axis_ranges_clamp_only_scrollable_axes() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .container { width: 50px; height: 40px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .wide_tall { width: 100px; height: 60px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="container" class="container"><Panel id="target" class="wide_tall" /></Column></Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let path = node_by_id(&base, "container").source_path.clone();
    let explicit = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 80),
        &BTreeMap::from([(path.clone(), ScrollOffset { x: 999.0, y: 999.0 })]),
    );
    assert_eq!(
        explicit.applied_scroll_offset(&path),
        Some(ScrollOffset { x: 50.0, y: 0.0 })
    );
    assert_rect(
        node_by_id(&explicit, "target").border_box,
        node_by_id(&base, "target").border_box.translated(-50.0, 0.0),
    );
}

#[test]
fn nested_axes_accumulate_independently_and_fixed_escapes_ancestor_scroll() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 80px; height: 60px; overflow-x: hidden; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 40px; height: 30px; overflow-x: auto; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .child { width: 100px; height: 120px; flex-shrink: 0; }
        .fixed { position: fixed; left: 60px; top: 10px; width: 30px; height: 20px; overflow-x: scroll; overflow-y: visible; align-items: flex-start; flex-direction: column; }
        .fixed_child { width: 90px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="child" class="child" /></Column>
                <Column id="fixed" class="fixed"><Panel id="fixed-child" class="fixed_child" /></Column>
            </Column>
        </Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer_path = node_by_id(&base, "outer").source_path.clone();
    let inner_path = node_by_id(&base, "inner").source_path.clone();
    let fixed_path = node_by_id(&base, "fixed").source_path.clone();
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([
            (outer_path.clone(), ScrollOffset { x: 30.0, y: 20.0 }),
            (inner_path.clone(), ScrollOffset { x: 15.0, y: 50.0 }),
            (fixed_path.clone(), ScrollOffset { x: 10.0, y: 50.0 }),
        ]),
    );
    assert_eq!(scrolled.applied_scroll_offset(&outer_path), Some(ScrollOffset { x: 0.0, y: 20.0 }));
    assert_eq!(scrolled.applied_scroll_offset(&inner_path), Some(ScrollOffset { x: 15.0, y: 0.0 }));
    assert_eq!(scrolled.applied_scroll_offset(&fixed_path), Some(ScrollOffset { x: 10.0, y: 0.0 }));
    assert_rect(
        node_by_id(&scrolled, "fixed").border_box,
        node_by_id(&base, "fixed").border_box,
    );
    let fixed_child = node_by_id(&scrolled, "fixed-child").border_box;
    let expected_fixed_child = node_by_id(&base, "fixed-child").border_box.translated(-10.0, 0.0);
    assert_rect(fixed_child, expected_fixed_child);
    assert!(scrolled.hit_test(Point::new(
        node_by_id(&scrolled, "fixed").border_box.x + 2.0,
        node_by_id(&scrolled, "fixed").border_box.y + 2.0,
    )).is_some());
}
```

- [x] 如测试辅助 `Rect::translated` 不存在，则在测试文件内定义 `translated(rect, dx, dy)` 辅助函数，不修改生产公开 API。
- [x] 运行 `cargo test -p rgui-lang --test layout_per_axis_overflow`，预期新测试因仍按单一 `normalized.overflow` 计算范围、偏移或固定隔离而失败。
- [x] 在 `layout.rs` 将滚动范围建模为两轴独立值；每轴只在该轴模式为 `Scroll`/`Auto` 时计算 `(content_extent - viewport_extent).max(0.0)`，否则恒为 `0.0`，中间计算使用 `f64` 并受 `MAX_LAYOUT_EXTENT` 约束。
- [x] 将每轴偏移归一化实现为“非有限归零 → 负值归零 → 先钳制到安全上限 → 再钳制对应轴范围”，两轴分别计算；未知 `source_path` 不产生状态。
- [x] 更新滚动后基础几何与祖先累计：只把容器实际可滚动轴且已归一化的偏移施加到非固定后代；x、y 分别累计，一个轴为 `Visible`/`Hidden` 时该轴累计为零。
- [x] 进入 `Position::Fixed` 时同时把 x/y 祖先滚动累计和裁剪基准重置为目标视口；固定节点自身轴字段继续用于它内部后代的滚动与裁剪。
- [x] 更新 `LayoutTree::applied_scroll_offset`，仅当节点 x 或 y 至少一轴为 `Scroll`/`Auto` 时返回 `Some(ScrollOffset)`，不可滚动轴返回 `0.0`。
- [x] 重新运行 `cargo test -p rgui-lang --test layout_per_axis_overflow` 与 `cargo test -p rgui-lang --test layout_scroll_container`，预期新增测试和既有滚动兼容测试通过。

## Task 5：逐轴有效裁剪、空交集归一化、显示列表与命中一致

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_per_axis_clipping.rs`

**Interfaces:**
- Consumes: Task 3–4 的逐轴 overflow、最终几何与祖先累计结果，以及 `Rect`、`Clip`、`display_list`、`hit_test`。
- Produces: 两轴独立区间求交、条件裁剪、确定性空矩形归一化、两轴正面积可见性判定，以及显示命令和命中测试共享的最终 `clip_rect`。

- [x] 先创建 `rgui-lang/tests/layout_per_axis_clipping.rs`，加入以下失败测试：

```rust
use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap()
}

fn command_matches_visible_node(tree: &LayoutTree) {
    for command in tree.display_list().commands {
        let (rect, clip) = match command {
            DrawCommand::FillRect(fill) => (fill.rect, fill.clip),
            DrawCommand::StrokeRect(stroke) => (stroke.rect, stroke.clip),
        };
        assert!(tree.nodes().iter().any(|node| {
            node.visible && node.border_box == rect && clip == Some(Clip::new(node.clip_rect))
        }));
    }
}

#[test]
fn single_axis_clip_preserves_the_other_axis_and_hit_area() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .clip_x { width: 50px; height: 20px; overflow-x: hidden; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #112233; }
        .target { width: 80px; height: 40px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="clip" class="clip_x"><Panel id="target" class="target" /></Column></Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let target = node_by_id(&tree, "target");
    assert_eq!(target.clip_rect.x, 0.0);
    assert_eq!(target.clip_rect.width, 50.0);
    assert!(target.clip_rect.height >= 39.999);
    assert!(target.visible);
    assert_eq!(tree.hit_test(Point::new(10.0, 30.0)), Some(target.id));
    assert_ne!(tree.hit_test(Point::new(60.0, 10.0)), Some(target.id));
    command_matches_visible_node(&tree);
}

#[test]
fn nested_axes_intersect_separately_and_empty_intersection_is_normalized() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .outer { width: 30px; height: 40px; overflow-x: hidden; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 20px; height: 15px; overflow-x: visible; overflow-y: hidden; flex-shrink: 0; margin-left: 40px; align-items: flex-start; flex-direction: column; }
        .target { width: 20px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column class="outer"><Column id="inner" class="inner"><Panel id="target" class="target" /></Column></Column></Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let target = node_by_id(&tree, "target");
    assert!(target.clip_rect.x.is_finite() && target.clip_rect.y.is_finite());
    assert!(target.clip_rect.width.is_finite() && target.clip_rect.height.is_finite());
    assert!(target.clip_rect.width >= 0.0 && target.clip_rect.height >= 0.0);
    assert!(!target.visible);
    assert_ne!(tree.hit_test(Point::new(45.0, 5.0)), Some(target.id));
    assert!(tree.display_list().commands.iter().all(|command| {
        let rect = match command {
            DrawCommand::FillRect(fill) => fill.rect,
            DrawCommand::StrokeRect(stroke) => stroke.rect,
        };
        rect != target.border_box
    }));
    command_matches_visible_node(&tree);
}
```

- [x] 运行 `cargo test -p rgui-lang --test layout_per_axis_clipping`，预期测试因仍使用单值二维交集或单一裁剪模式而失败：x 裁剪误裁 y 可见后代，或空交集未归一化。
- [x] 在 `layout.rs` 以私有 `ClipInterval { start: f64, end: f64 }`（或等价私有类型）分别维护 x/y 裁剪区间，初始值均取自目标视口。
- [x] 沿非固定祖先传播时，仅当祖先 x 轴非 `Visible` 才把当前 x 区间与祖先最终视觉 `border_box` 的 x 区间求交；y 轴独立执行；`Sticky` 不重置区间，进入 `Fixed` 时两轴同时重置为目标视口。
- [x] 将 x/y 区间合成为唯一 `Rect` 型 `clip_rect`：当任一轴 `end <= start` 时归一化为确定空矩形，否则保留两轴交集；不得用普通二维 `Rect::intersection` 直接裁剪单轴祖先。
- [x] 节点 `visible` 判定为最终 `border_box` 与 `clip_rect` 在 x、y 两轴均具有严格正面积交集；显示列表只输出可见节点且每条命令裁剪使用该节点 `clip_rect`；命中测试跳过不可见节点并使用同一 `clip_rect`。
- [x] 重新运行 `cargo test -p rgui-lang --test layout_per_axis_clipping`、`cargo test -p rgui-lang --test layout_scroll_container` 和 `cargo test -p rgui-lang --test layout_overflow_clipping`，预期逐轴裁剪与旧单值裁剪均通过。

## Task 6：逐轴粘性、固定、相对与绝对定位组合

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_per_axis_positioning.rs`

**Interfaces:**
- Consumes: Task 3–5 的逐轴 overflow、滚动前/后基础几何、滚动累计与裁剪区间，以及既有 `Position::{Sticky, Fixed, Relative, Absolute}` 求解器。
- Produces: 每轴独立选择最近同轴可滚动祖先的粘性求解、固定两轴重置、相对/绝对后代逐轴最终累计，并保持正常流、层叠、来源路径与关系不变量不变。

- [x] 先创建 `rgui-lang/tests/layout_per_axis_positioning.rs`，加入以下失败测试：

```rust
use std::collections::BTreeMap;
use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap()
}

#[test]
fn sticky_selects_x_and_y_scroll_ancestors_independently() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 80px; height: 60px; overflow-x: scroll; overflow-y: hidden; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .wide { width: 110px; height: 10px; flex-shrink: 0; }
        .filler { width: 10px; height: 30px; flex-shrink: 0; }
        .sticky { position: sticky; left: 0px; top: 0px; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel class="wide" /><Panel class="filler" /><Panel id="sticky" class="sticky" /></Column></Column></Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer = node_by_id(&base, "outer").source_path.clone();
    let inner = node_by_id(&base, "inner").source_path.clone();
    let outer_only = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([(outer.clone(), ScrollOffset { x: 20.0, y: 0.0 })]),
    );
    let inner_only = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([(inner.clone(), ScrollOffset { x: 0.0, y: 20.0 })]),
    );
    assert_eq!(node_by_id(&outer_only, "sticky").border_box.y, node_by_id(&base, "sticky").border_box.y);
    assert_eq!(node_by_id(&inner_only, "sticky").border_box.x, node_by_id(&base, "sticky").border_box.x);
    let sticky = node_by_id(&inner_only, "sticky").border_box;
    let inner_box = node_by_id(&inner_only, "inner").border_box;
    assert!(sticky.y >= inner_box.y - 1e-3);
    assert!(sticky.bottom() <= inner_box.bottom() + 1e-3);
}

#[test]
fn fixed_resets_both_axes_and_relative_absolute_descendants_consume_axis_clips() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { position: relative; width: 60px; height: 40px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .wide { width: 120px; height: 20px; flex-shrink: 0; }
        .relative { position: relative; left: 5px; top: 30px; width: 80px; height: 15px; flex-shrink: 0; background-color: #ff0000; }
        .absolute { position: absolute; left: 10px; top: 45px; width: 20px; height: 10px; background-color: #00ff00; }
        .fixed { position: fixed; left: 90px; top: 10px; width: 25px; height: 25px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="outer" class="outer"><Panel class="wide" /><Panel id="relative" class="relative" /><Panel id="absolute" class="absolute" /><Panel id="fixed" class="fixed" /></Column></Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer = node_by_id(&base, "outer").source_path.clone();
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([(outer, ScrollOffset { x: 20.0, y: 20.0 })]),
    );
    assert_eq!(node_by_id(&scrolled, "fixed").border_box, node_by_id(&base, "fixed").border_box);
    let relative_base = node_by_id(&base, "relative").border_box;
    let relative_scrolled = node_by_id(&scrolled, "relative").border_box;
    assert!((relative_scrolled.x - (relative_base.x - 20.0)).abs() <= 1e-3);
    assert!((relative_scrolled.y - relative_base.y).abs() <= 1e-3);
    let absolute_base = node_by_id(&base, "absolute").border_box;
    let absolute_scrolled = node_by_id(&scrolled, "absolute").border_box;
    assert!((absolute_scrolled.x - (absolute_base.x - 20.0)).abs() <= 1e-3);
    assert!((absolute_scrolled.y - absolute_base.y).abs() <= 1e-3);
    let relative_node = node_by_id(&scrolled, "relative");
    assert_eq!(relative_node.clip_rect.width, 60.0);
    assert!(relative_node.clip_rect.height > 15.0);
    assert!(scrolled.hit_test(Point::new(relative_node.border_box.x + 2.0, relative_node.border_box.y + 2.0)).is_some());
}
```

- [x] 运行 `cargo test -p rgui-lang --test layout_per_axis_positioning`，预期测试因粘性仍按单一祖先/单一 overflow、固定仅重置一个轴或裁剪仍按单值而失败。
- [x] 将 `precompute_sticky_displacements` 改为按轴查找最近同轴可滚动祖先：x 轴查找 `overflow_x` 为 `Scroll`/`Auto` 的祖先，y 轴查找 `overflow_y` 为 `Scroll`/`Auto` 的祖先；每轴使用该祖先滚动后视口、滚动后节点正常流几何、滚动后父内容盒及对应轴偏移，未找到时使用目标视口与零滚动。
- [x] 保留每轴 `Inset` 百分比、空区间零位移和非有限 inset 规则；粘性最终位移只在最终视觉阶段累计，并继续服从逐轴有效裁剪；不得改写正常流几何。
- [x] 更新 `apply_visual_geometry` 中相对和绝对后代的最终累计：分别累计祖先 x/y 滚动，不回写布局求解阶段；固定分支同时隔离两轴祖先滚动和裁剪。
- [x] 核对正常流节点输入、父子关系、`source_path`、节点排序与层叠顺序不变，并将内部所有 `node.overflow` 判断替换为轴字段。
- [x] 重新运行 `cargo test -p rgui-lang --test layout_per_axis_positioning`、`cargo test -p rgui-lang --test layout_scroll_container`、`cargo test -p rgui-lang --test layout_per_axis_clipping`，预期全部通过。

## Task 7：运行时逐轴滚轮、状态保持与 `sync` 存活规则

**Files:**
- Modify: `rgui-runtime/src/runtime.rs`
- Add: `rgui-runtime/tests/wheel_per_axis.rs`

**Interfaces:**
- Consumes: Task 3–6 的 `LayoutNode.overflow_x`/`overflow_y`、`hit_test`、`parent`、`source_path`、`compute_layout_with_scroll_offsets` 与既有 `InputEvent::Wheel`、焦点/按下状态。
- Produces: 四分量有限性原子检查、按 x/y 分别查找最近同轴可滚动祖先、逐轴按 `source_path` 累加并一次重算、始终空消息且保持焦点/按下状态，以及 `sync` 按任一轴可滚动保留并逐轴钳制。

- [x] 先创建 `rgui-runtime/tests/wheel_per_axis.rs`，加入以下失败测试：

```rust
mod support;

use rgui_graphics_core::RenderTarget;
use rgui_lang::{style, view, LayoutTree, ScrollOffset, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{press, release, tab, wheel, TestEvent};

fn mixed_scroll_styles() -> rgui_lang::StyleSheet {
    style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: row; }
        .outer { width: 80px; height: 60px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 100px; flex-shrink: 0; background-color: #ff0000; }
        .button { width: 30px; height: 20px; flex-shrink: 0; }
    " }
}

fn mixed_scroll_view() -> ViewNode<TestEvent> {
    view! {
        <Row class="root">
            <Column id="outer" class="outer"><Column id="inner" class="inner"><Panel id="target" class="target" /></Column></Column>
            <Button id="action" class="button" label="Action" on-click={TestEvent::ButtonA} />
        </Row>
    }
}

fn path_for(tree: &LayoutTree, id: &str) -> Vec<usize> {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap().source_path.clone()
}

#[test]
fn wheel_routes_axes_to_different_ancestors_and_preserves_focus_and_press() {
    let styles = mixed_scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(mixed_scroll_view(), &styles, RenderTarget::new(120, 100));
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");
    assert!(runtime.dispatch(wheel(10.0, 10.0, 12.0, 30.0)).is_empty());
    assert_eq!(runtime.layout().applied_scroll_offset(&outer), Some(ScrollOffset { x: 12.0, y: 0.0 }));
    assert_eq!(runtime.layout().applied_scroll_offset(&inner), Some(ScrollOffset { x: 0.0, y: 30.0 }));

    assert_eq!(runtime.focused_node(), None);
    assert!(runtime.dispatch(tab(false)).is_empty());
    let focused = runtime.focused_node().expect("button receives focus");
    assert!(runtime.dispatch(press(90.0, 10.0)).is_empty());
    assert!(runtime.dispatch(wheel(10.0, 10.0, 1.0, 2.0)).is_empty());
    assert_eq!(runtime.focused_node(), Some(focused));
    assert_eq!(runtime.layout().applied_scroll_offset(&outer), Some(ScrollOffset { x: 13.0, y: 0.0 }));
    assert_eq!(runtime.layout().applied_scroll_offset(&inner), Some(ScrollOffset { x: 0.0, y: 32.0 }));
    assert_eq!(runtime.dispatch(release(90.0, 10.0)), vec![TestEvent::ButtonA]);
    assert_eq!(runtime.focused_node(), Some(focused));
}

#[test]
fn wheel_is_atomic_on_any_nonfinite_component_and_sync_keeps_either_scroll_axis() {
    let styles = mixed_scroll_styles();
    let mut runtime = InteractionRuntime::<TestEvent>::new(mixed_scroll_view(), &styles, RenderTarget::new(120, 100));
    let outer = path_for(runtime.layout(), "outer");
    let inner = path_for(runtime.layout(), "inner");
    assert!(runtime.dispatch(wheel(10.0, 10.0, 7.0, 9.0)).is_empty());
    let before_layout = runtime.layout().clone();
    for event in [
        wheel(10.0, 10.0, f32::NAN, 5.0),
        wheel(10.0, 10.0, 5.0, f32::INFINITY),
        wheel(f32::NEG_INFINITY, 10.0, 5.0, 5.0),
        wheel(10.0, f32::NAN, 5.0, 5.0),
    ] {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(runtime.layout(), &before_layout);
    }

    let sync_only_y_scroll = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 80px; height: 60px; overflow-x: hidden; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 50px; height: 40px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 100px; flex-shrink: 0; }
    " };
    let sync_view: ViewNode<TestEvent> = view! {
        <Column class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel id="target" class="target" /></Column></Column></Column>
    };
    runtime.sync(sync_view, &sync_only_y_scroll, RenderTarget::new(120, 100));
    assert_eq!(runtime.layout().applied_scroll_offset(&outer), Some(ScrollOffset { x: 0.0, y: 40.0 }));
    assert_eq!(runtime.layout().applied_scroll_offset(&inner), Some(ScrollOffset { x: 0.0, y: 9.0 }));
    assert!(runtime.dispatch(InputEvent::Wheel { position: rgui_graphics_core::Point::new(-10.0, -10.0), delta: rgui_graphics_core::Point::new(1.0, 1.0) }).is_empty());
}
```

- [x] 运行 `cargo test -p rgui-runtime --test wheel_per_axis`，预期测试因当前只找一个统一滚动容器、只读取单值 `overflow` 或按错误存活规则清理状态而失败。
- [x] 在 `runtime.rs` 增加私有轴向类型或辅助函数 `nearest_scroll_ancestor(layout, target, axis)`，从命中节点自身开始沿 `parent` 链查找最近节点，分别判断 `overflow_x` 或 `overflow_y` 为 `Scroll`/`Auto`。
- [x] 在 `InputEvent::Wheel` 分支首先同时检查 `position.x`、`position.y`、`delta.x`、`delta.y` 全部有限；任一非有限立即返回空消息且不命中、不改偏移、不重算布局、不改焦点或按下次态。
- [x] 对有效事件用当前 `LayoutTree::hit_test(position)` 获取目标；无目标返回空消息。分别查找 x 与 y 祖先，对存在祖先的非零增量按 `source_path` 更新对应轴；两轴可更新同一或不同容器，但所有轴写入完成后只调用一次 `compute_layout_with_scroll_offsets`。
- [x] 保持 `Wheel` 始终返回空 `Vec<M>`，不形成点击、不修改焦点、不清除或替换按下次态；正 `delta.x`/`delta.y` 使对应轴偏移增加、内容向负轴方向移动。
- [x] 更新 `InteractionRuntime::sync`：先以新视图计算临时布局，检查旧滚动状态中每个 `source_path`；节点存在且至少一轴为 `Scroll`/`Auto` 时保留并逐轴按新范围重新钳制，不可滚动轴归零；节点消失或两轴均不可滚动时移除。以最终状态重算一次布局，`sync` 返回空消息。
- [x] 重新运行 `cargo test -p rgui-runtime --test wheel_per_axis` 和 `cargo test -p rgui-runtime --test wheel_scroll`，预期逐轴滚轮、焦点/按下保持、有限性矩阵、同步与确定性重放全部通过。

## Task 8：混合轴 CPU/GPU 垂直切片与工作区质量验证

**Files:**
- Add: `apps/rgui-vertical-slice/tests/per_axis_overflow.rs`

**Interfaces:**
- Consumes: 全部逐轴样式、布局、裁剪、滚动、定位与运行时实现，及 `CpuRenderer`、`GpuRenderer`、`DisplayList`、`RenderBackend`。
- Produces: 混合轴场景的单一显示列表、CPU/GPU 像素一致性测试、零偏移兼容测试以及真实工作区质量结果。

- [x] 先创建 `apps/rgui-vertical-slice/tests/per_axis_overflow.rs`，加入以下失败测试：

```rust
use std::collections::BTreeMap;
use rgui_graphics_core::{RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutTree, ScrollOffset,
    ViewNode,
};

fn mixed_scene() -> (ViewNode<()>, rgui_lang::StyleSheet) {
    let styles = style! { "
        .root { width: 160px; height: 100px; align-items: flex-start; flex-direction: column; background-color: #000000; }
        .outer { width: 80px; height: 70px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #102030; }
        .inner { width: 50px; height: 35px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #223344; }
        .wide { width: 120px; height: 60px; flex-shrink: 0; background-color: #ff0000; }
        .sticky { position: sticky; left: 0px; top: 0px; width: 20px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .fixed { position: fixed; left: 100px; top: 10px; width: 20px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel class="wide" /><Panel class="sticky" /></Column><Panel id="fixed" class="fixed" /></Column></Column>
    };
    (view_node, styles)
}

fn path_for(tree: &LayoutTree, id: &str) -> Vec<usize> {
    tree.nodes().iter().find(|node| node.source_id.as_deref() == Some(id)).unwrap().source_path.clone()
}

#[test]
fn mixed_axis_scene_is_finite_repeatable_and_cpu_gpu_consistent() {
    let target = RenderTarget::new(160, 100);
    let (view_node, styles) = mixed_scene();
    let base = compute_layout(&view_node, &styles, target);
    let offsets = BTreeMap::from([
        (path_for(&base, "outer"), ScrollOffset { x: 20.0, y: 0.0 }),
        (path_for(&base, "inner"), ScrollOffset { x: 0.0, y: 15.0 }),
    ]);
    let first = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    let second = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    assert_eq!(first, second);
    assert_eq!(
        compute_layout(&view_node, &styles, target),
        compute_layout_with_scroll_offsets(&view_node, &styles, target, &BTreeMap::new()),
    );
    let list = first.display_list();
    assert!(!list.commands.is_empty());
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, target);
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU per-axis scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, target);
    let max_diff = cpu.rgba8.iter().zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right)).max().unwrap_or(0);
    eprintln!("per-axis scene max channel difference: {max_diff}");
    assert!(max_diff <= 3, "per-axis scene max channel diff: {max_diff}");
}
```

- [x] 运行 `cargo test -p rgui-vertical-slice --test per_axis_overflow`，作为混合轴 CPU/GPU 集成验收：检查布局可重复、零偏移与 `compute_layout` 等价且 CPU 渲染成功。若失败，按真实编译错误或断言定位并修复宏、布局、裁剪或渲染路径中的上游逐轴问题，不预写与当前任务阶段不符的失败结论。
- [x] 运行 `cargo test -p rgui-workspace-checks`，预期依赖方向、禁止 `unsafe`、组件与运行时边界检查全部通过；若新增失败，只修复本变更引入的问题，不修改无关规则。
- [x] 重新运行 `cargo test -p rgui-vertical-slice --test per_axis_overflow`，预期布局可重复、零偏移与 `compute_layout` 等价、CPU 渲染成功且存在 GPU 时最大通道差不超过 `3`；若输出明确 `GpuUnavailable`，记录真实原因并在验证文档中标注跳过。
- [x] 运行 `cargo run -p rgui-vertical-slice -- --backend both`，预期既有垂直切片 CPU/GPU 渲染流程成功，GPU 不可用时按程序现有规则打印明确原因并成功退出。

## Task 9：文档 `1.11`、ECC/安全审查、最终门禁与一致性复核

**Files:**
- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Add: `docs/superpowers/reviews/2026-12-30-layout-per-axis-overflow-foundation-review.md`
- Add: `docs/superpowers/reviews/2026-12-30-layout-per-axis-overflow-foundation-consistency.md`
- Modify: `openspec/changes/layout-per-axis-overflow-foundation/tasks.md`
- Modify: `docs/superpowers/plans/2026-12-30-layout-per-axis-overflow-foundation.md`

**Interfaces:**
- Consumes: Task 1–8 的最终实现、真实测试输出、实际渲染结果、ECC 审查发现与 12 份已批准规格。
- Produces: `1.11` 版语言/几何/架构/蓝图/验证文档、可复现的审查与一致性记录、与真实证据一致的已勾选任务和计划步骤。

- [x] 先运行已完成的定向测试，收集真实用例数与结果作为文档输入：

```bash
cargo test -p rgui-lang --test style_model --test style_macro --test layout_per_axis_overflow --test layout_per_axis_clipping --test layout_per_axis_positioning
cargo test -p rgui-runtime --test wheel_per_axis --test wheel_scroll
cargo test -p rgui-vertical-slice --test per_axis_overflow
```

**预期：** 全部定向测试通过；记录实际测试名、数量、GPU 可用或跳过原因，不预填结果。

- [x] 更新文档前，分别运行以下只读检索核对过期声明：

```bash
rg -n '1\.10' docs/framework-blueprint.md
rg -n '分轴|按轴|overflow-x|overflow-y' docs/language-subset.md docs/layout-geometry.md docs/architecture.md docs/framework-blueprint.md
rg -n 'active|活动变更|进行中' docs/layout-geometry.md docs/framework-blueprint.md
```

**要求：** 仅删除或改写当前结论、版本记录与能力表中与 `1.11` 实现冲突的版本号、分轴 overflow 未实现声明和旧活动变更描述；保留带历史日期与验证证据的历史记录，不删除历史证据。

- [x] 更新 `docs/language-subset.md`：加入 `Style.overflow_x`/`overflow_y` 公开字段、四变体逐轴语义、单条样式解析优先级、`apply_over` 简写重置规则、`style!` 三种属性名与规则内源码顺序、合法/非法声明边界及 `Overflow`/`ScrollOffset` 兼容性。
- [x] 更新 `docs/layout-geometry.md`：说明逐轴滚动范围与归一化、两轴独立嵌套累计、固定重置、逐轴裁剪区间与单 `clip_rect` 合成、空交集归一化、可见性与命中、逐轴粘性祖先选择、相对/绝对最终累计和 `f64` 安全约束，并删除分轴 overflow 尚未实现的旧声明。
- [x] 更新 `docs/architecture.md`：记录样式/宏到 `NormalizedStyle` 的逐轴解析、`LayoutNode` 权威轴字段与保守投影、最终几何/裁剪/显示/命中共享真值，以及运行时 x/y 独立祖先查找与 `source_path` 状态流。
- [x] 更新 `docs/framework-blueprint.md`：将版本推进到 `1.11`（日期 `2026-12-30`），把逐轴溢出基础标为已实现，更新第 6.1/6.4/6.8 节与成熟度表，移除已归档滚动变更仍为 active 的过期描述，并明确仍未实现滚动条、惯性/吸附、滚动事件、完整 CSS scroll coupling、`transform`/`translate`、grid、增量布局、原生窗口/IME/pointer capture 和完整无障碍。
- [x] 加载 ECC `security-review` 并完成语言与安全审查：核对 `f64` 数值钳制、空区间归一化、`overflow` 投影不驱动内部行为、固定两轴重置、滚轮四分量原子有限性、`sync` 键保留/清理、无 `unsafe`、无新依赖、无运行期解析和依赖无环。把实际发现、最小修复及复跑结果写入 `docs/superpowers/reviews/2026-12-30-layout-per-axis-overflow-foundation-review.md`；存在未解决发现时不得进入最终验证结论。
- [x] 运行完整最终质量门禁并逐条记录真实输出：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-per-axis-overflow-foundation --strict --no-interactive
git diff --check
```

**预期：** 所有命令退出码为 `0`；`cargo run -p rgui-vertical-slice -- --backend both` 在 GPU 不可用时可按既有行为打印明确原因并成功退出，验证文档必须如实记录。将实际命令、测试数量与双后端证据写入 `docs/verification.md`，不得编造未运行结果。
- [x] 对照 12 份规格逐条填写 `docs/superpowers/reviews/2026-12-30-layout-per-axis-overflow-foundation-consistency.md`，逐项映射要求、实现位置、测试证据、文档证据和实际结论；确认没有把 `LayoutNode.overflow` 投影用于内部布局、没有遗漏任一轴路径、没有过期 active 声明和未验证完成声明。
- [x] 仅在所有对应步骤真实通过且一致性复核无未解决发现后，更新 `openspec/changes/layout-per-axis-overflow-foundation/tasks.md` 与计划中的复选框；保持 `docs/verification.md` 与审查记录引用真实证据。完成后停在人工交付门禁，不执行任何超出已获批准范围的动作。
