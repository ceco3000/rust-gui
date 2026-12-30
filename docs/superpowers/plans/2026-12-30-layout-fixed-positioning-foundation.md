# 固定定位与视口包含块基础实现计划

> **执行状态：已完成（待交付审批与归档）。**

> **For agentic workers:** 按本计划逐任务执行 TDD：先写失败测试，再做最小实现，复跑后记录真实结果。默认不得执行 `git commit`、创建分支、推送、同步规格或归档；只有用户另行明确要求时才允许提交。未通过 `plan_approved` 门禁前不得修改本计划之外的实现文件。

**Goal / 目标：** 在现有 `position: static|relative|absolute`、五字段样式级联、正常流 flex、最终视觉几何、隐藏裁剪、显示列表、命中测试与静态 `z-index` 基础上，交付固定定位基础：公开 `Position::Fixed`、编译期 `style!` 语法、始终以目标视口为包含块的单轴 inset 求解、脱离父级正常流、固定子树的相对偏移与祖先隐藏裁剪隔离、固定节点作为绝对定位祖先、层叠规则独立组合、数值安全以及 CPU/GPU 一致性。缺省、既有定位与 `320 x 200` 垂直切片必须保持兼容。

**Architecture / 架构：** `rgui-lang/src/style.rs` 扩展公开 `Position` 枚举，`rgui-macros/src/css.rs` 在编译期白名单解析 `fixed` 并展开为 `rgui_lang::Position::Fixed`。`rgui-lang/src/layout.rs` 在遍历上下文中同时携带目标视口、最近绝对定位包含块、正常流内容盒与裁剪状态：固定节点无条件使用目标视口求解，不进入父级 flex 分配和固有尺寸；固定节点求解后的正常流 `content_box` 成为后代绝对定位的最近定位祖先包含块。最终视觉阶段在遇到固定节点时重置祖先相对偏移累计与裁剪基准，固定子树内部的相对偏移与隐藏裁剪继续按既有规则累计；`display_list`、`hit_test` 与 `apply_stacking_order` 只消费最终几何、裁剪、可见性和层叠元数据。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、`rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice`；沿用 `trybuild`、集成测试与 CPU/GPU 离屏渲染验证。不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/layout-fixed-positioning-foundation/proposal.md`
- `openspec/changes/layout-fixed-positioning-foundation/design.md`
- `openspec/changes/layout-fixed-positioning-foundation/tasks.md`
- `openspec/changes/layout-fixed-positioning-foundation/specs/layout-fixed-positioning/spec.md`
- `openspec/changes/layout-fixed-positioning-foundation/specs/layout-relative-positioning/spec.md`
- `openspec/changes/layout-fixed-positioning-foundation/specs/layout-absolute-positioning/spec.md`
- `openspec/changes/layout-fixed-positioning-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-fixed-positioning-foundation/specs/layout-overflow-clipping/spec.md`
- `openspec/changes/layout-fixed-positioning-foundation/specs/layout-stacking-contexts/spec.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-fixed-positioning-foundation` 范围。`plan_approved` 通过前，只允许写入 `openspec/`、`docs/plans/`、`docs/superpowers/plans/` 与 `artifacts/design/`；不得修改 Rust 源码、宏、测试、`Cargo.toml` 或实现文档。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`。实现若发现规格冲突，必须停止并走规格重新审批，不能用代码静默覆盖规格。
- 不模拟用户批准，不手写审批证据，不执行同步规格、归档、提交、创建分支、推送或部署；到达人工门禁立即停止。
- `Position` 保持 `Debug + Clone + Copy + PartialEq + Eq` 并由根模块重导出；`Style` 保持 `position` 与 `top`/`right`/`bottom`/`left` 五个定位字段、`Default + Clone + PartialEq` 与逐字段 `other.field.or(self.field)` 级联；`Inset` 与 `Length` 非负契约不变。
- `style!` 大小写敏感地接受 `static|relative|absolute|fixed`；`fixed` 直接展开为 `rgui_lang::Position::Fixed`，重复声明取最后一次。`sticky`、`FIXED`、`fixed extra`、`fixedx` 与空值继续编译失败并包含 `position` 语境；不引入运行期解析。
- 每个 `Position::Fixed` 节点（包括根节点与嵌套固定节点）始终以目标视口为包含块；忽略所有祖先的 `Static|Relative|Absolute|Fixed` 定位、相对偏移、绝对求解位置、裁剪、可见性和 flex 方向。目标视口宽高先归一化为有限非负值，零视口百分比贡献为零。
- 固定节点完全脱离父级正常流：不参与 flex 行分组、主轴游标、`grow`/`shrink`、交叉轴拉伸、`order`、gap、父尺寸或父固有尺寸；保留直接父子关系、`children` 源顺序、`source_path`、节点 ID、源先序与确定性重复布局。
- 固定节点复用 `resolve_absolute_axis`：两侧指定且尺寸自动时拉伸并应用 `min/max`；两侧指定且尺寸明确时 `left` 优先于 `right`、`top` 优先于 `bottom`；仅一侧指定按该侧锚定；无侧落在视口起点并计入非负 `margin`；遵守 `box-sizing`、百分比和零视口规则。固定节点自身 `relative_offset` 恒为 `(0, 0)`。
- 固定节点及其固定子树不累计固定节点之上的祖先相对偏移；固定子树内部相对偏移正常累计；每个嵌套固定节点重新以目标视口求解并重置裁剪与偏移累计。祖先 `Overflow::Hidden` 不裁剪固定节点；固定节点自身 `Overflow::Hidden` 裁剪其正常流与绝对定位后代，但不裁剪后续固定定位后代。
- 固定节点求解后的正常流 `content_box` 是其后代绝对定位的最近定位祖先包含块；其正常流子节点基于该内容盒布局。
- `position: fixed` 不自动创建层叠上下文；根节点始终创建，非根节点仅在显式整数 `z-index` 时创建；负整数、正常流、正整数分组与同值源先序规则不变。
- 非有限 `Inset::Px`/`Inset::Percent` 归一化为数值零但保留“已指定”语义；百分比换算、拉伸空间、margin、坐标、padding、裁剪与视觉累计使用 `f64` 中间值并钳制到 `MAX_LAYOUT_EXTENT`。所有最终几何必须有限、宽高非负、`content_box` 不越出 `border_box`，连续布局结果一致且不 panic。
- 首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`；实现后加载 `security-review` 并完成 ECC 审查。所有测试数字与验证结论必须来自真实命令结果，GPU 不可用时只记录 `GpuUnavailable`，不得声称已完成 GPU 像素验证。

---

## 文件结构与职责

- `rgui-lang/src/style.rs`：公开 `Position::Fixed`，不改变五字段级联。
- `rgui-macros/src/css.rs`：扩展 `PositionSpec` 与 `fixed` 编译期解析。
- `rgui-lang/src/layout.rs`：视口包含块、固定节点流排除与单轴求解、固定子树视觉偏移/裁剪隔离、数值安全。
- `rgui-lang/tests/style_model.rs` 与 `rgui-lang/tests/style_macro.rs`：公开 API、级联与宏单元测试。
- `rgui-lang/tests/ui/pass/*.rs` 与 `rgui-lang/tests/ui/fail/*.rs`：编译期通过/失败夹具及人工核对后的 `.stderr`。
- `rgui-lang/tests/layout_fixed_positioning.rs`：固定定位完整布局、裁剪、层叠、命中与数值安全集成测试。
- `apps/rgui-vertical-slice/tests/vertical_slice.rs`：单一 `DisplayList` 的 CPU/GPU 固定定位渲染场景。
- `docs/language-subset.md`、`docs/layout-geometry.md`、`docs/architecture.md`、`docs/framework-blueprint.md`、`docs/verification.md`：实现文档与真实验证证据。

## Task 1：公开类型、五字段级联、`style!` 宏与 UI 夹具迁移

**Files:**

- Modify: `rgui-lang/src/style.rs`（`Position` 定义）
- Modify: `rgui-macros/src/css.rs`（`PositionSpec`、`parse_position` 与展开分支）
- Modify: `rgui-lang/tests/style_model.rs`（公开构造、全变体匹配、覆盖与 `None` 保留）
- Modify: `rgui-lang/tests/style_macro.rs`（`fixed` 展开与最后声明生效）
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Create: `rgui-lang/tests/ui/pass/style_position_fixed.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_position_fixed.rs`
- Delete: `rgui-lang/tests/ui/fail/style_invalid_position_fixed.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_fixed_case.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_fixed_extra_token.rs` 与 `.stderr`
- Create: `rgui-lang/tests/ui/fail/style_invalid_position_fixedx.rs` 与 `.stderr`

**Interfaces:**

- Consumes: 现有 `Position::{Static, Relative, Absolute}`、`Style::apply_over` 逐字段 `or` 级联、`StyleSpec.position: Option<PositionSpec>` 与 `trybuild` 夹具入口 `rgui-lang/tests/compile_fail.rs`。
- Produces: 公开 `rgui_lang::Position::Fixed`；`style!` 的 `position: fixed` 编译期展开为 `Some(rgui_lang::Position::Fixed)`；继续拒绝 `sticky`、`FIXED`、`fixed extra`、`fixedx` 与空值。

### Step 1：先写失败测试与夹具

- [x] 在 `rgui-lang/tests/style_model.rs` 增加以下测试，并更新所有对 `Position` 的穷举 `match`，显式加入 `Position::Fixed` 分支。

```rust
#[test]
fn fixed_position_is_public_reexported_and_cascades_independently() {
    assert_position_traits::<Position>();
    let fixed = Position::Fixed;
    let copied = fixed;
    assert_eq!(fixed, copied);
    assert_ne!(fixed, Position::Static);
    assert_ne!(fixed, Position::Relative);
    assert_ne!(fixed, Position::Absolute);
    let label = match copied {
        Position::Static => "static",
        Position::Relative => "relative",
        Position::Absolute => "absolute",
        Position::Fixed => "fixed",
    };
    assert_eq!(label, "fixed");

    let defaults = Style::default();
    assert_eq!(defaults.position, None);
    assert_eq!(defaults.top, None);
    assert_eq!(defaults.right, None);
    assert_eq!(defaults.bottom, None);
    assert_eq!(defaults.left, None);

    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: class_selector("base"),
            style: Style {
                position: Some(Position::Relative),
                top: Some(Inset::Px(1.0)),
                right: Some(Inset::Px(2.0)),
                bottom: Some(Inset::Auto),
                left: Some(Inset::Percent(25.0)),
                width: Some(Length::Px(40.0)),
                ..Style::default()
            },
        },
        StyleRule {
            selector: class_selector("override"),
            style: Style {
                position: Some(Position::Fixed),
                top: Some(Inset::Auto),
                left: Some(Inset::Px(-3.0)),
                ..Style::default()
            },
        },
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.position, Some(Position::Fixed));
    assert_eq!(resolved.top, Some(Inset::Auto));
    assert_eq!(resolved.right, Some(Inset::Px(2.0)));
    assert_eq!(resolved.bottom, Some(Inset::Auto));
    assert_eq!(resolved.left, Some(Inset::Px(-3.0)));
    assert_eq!(resolved.width, Some(Length::Px(40.0)));
}
```

- [x] 在 `rgui-lang/tests/style_macro.rs` 增加以下测试。

```rust
#[test]
fn style_macro_expands_fixed_and_last_position_wins() {
    let sheet = style! { "
        .item {
            position: relative;
            top: -1.5;
            right: +12px;
            bottom: auto;
            left: -25%;
            position: absolute;
            position: fixed;
        }
    " };
    let style = &sheet.rules()[0].style;
    assert_eq!(style.position, Some(Position::Fixed));
    assert_eq!(style.top, Some(Inset::Px(-1.5)));
    assert_eq!(style.right, Some(Inset::Px(12.0)));
    assert_eq!(style.bottom, Some(Inset::Auto));
    assert_eq!(style.left, Some(Inset::Percent(-25.0)));
}
```

- [x] 在 `rgui-lang/tests/ui/pass/style_valid.rs` 增加 `position: fixed` 声明，并新建 `rgui-lang/tests/ui/pass/style_position_fixed.rs`。

```rust
fn main() {
    let _ = rgui_lang::style! { "
        .fixed {
            position: relative;
            top: +8px;
            right: auto;
            bottom: -25%;
            left: 10px;
            position: fixed;
        }
    " };
}
```

- [x] 删除原先把合法 `fixed` 视为错误的 `style_invalid_position_fixed.rs` 与 `.stderr`。保留 `sticky`、`RELATIVE`、`ABSOLUTE`、空值与额外 token 的失败夹具，并新增以下三个失败夹具；对应 `.stderr` 必须由真实编译输出得到，逐条确认诊断包含 `position` 语境与实际非法值后再写入，禁止盲目运行 `TRYBUILD=overwrite` 覆盖已有诊断。

```rust
// rgui-lang/tests/ui/fail/style_invalid_position_fixed_case.rs
fn main() {
    let _ = rgui_lang::style! { ".x { position: FIXED; }" };
}
```

```rust
// rgui-lang/tests/ui/fail/style_invalid_position_fixed_extra_token.rs
fn main() {
    let _ = rgui_lang::style! { ".x { position: fixed extra; }" };
}
```

```rust
// rgui-lang/tests/ui/fail/style_invalid_position_fixedx.rs
fn main() {
    let _ = rgui_lang::style! { ".x { position: fixedx; }" };
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

**预期：** `style_model` 与新增宏测试因缺少 `Position::Fixed` 或 `fixed` 变体无法编译；迁移后的合法通过夹具被旧解析器拒绝；新增非法夹具尚无经人工核对的 `.stderr`，`compile_fail` 报告不匹配。

### Step 3：最小实现

- [x] 在 `rgui-lang/src/style.rs` 的 `Position` 增加 `Fixed`，保持派生 trait 与根模块 `pub use` 不变；不修改 `Style` 字段、`Inset` 或 `apply_over`。
- [x] 在 `rgui-macros/src/css.rs` 的 `PositionSpec` 增加 `Fixed`；`parse_position` 仅在精确匹配小写 `"fixed"` 时返回该变体，并直接展开为 `rgui_lang::Position::Fixed`。保持 `sticky`、错误大小写、空值、额外 token 和前缀变体进入现有声明错误路径，不保存源字符串。
- [x] 搜索并更新 Rust 源码与测试中所有穷举 `Position` 的匹配，加入 `Fixed`；不改变 `NormalizedStyle` 或布局语义，留给 Task 2 与 Task 3 驱动。
- [x] 完成合法通过夹具与原失败夹具迁移；运行 `compile_fail` 获取真实诊断，人工确认上下文和行号后，用 `apply_patch` 写入/更新对应 `.stderr`。不得把合法 `fixed` 留在 `tests/ui/fail/`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
cargo fmt --all -- --check
```

**检查点：** `Position::Fixed` 可从根模块构造、复制、比较与全变体匹配；`Some(Fixed)` 覆盖旧值且 `None` 保留字段；`position: fixed` 编译期展开成功并取最后声明；`sticky`、`FIXED`、`fixed extra`、`fixedx` 与空值仍失败且诊断清晰。

## Task 2：视口包含块、脱离正常流、固定节点求解与基础测试

**Files:**

- Modify: `rgui-lang/src/layout.rs`（`descendant_absolute_containing_block`、`TraversalContext`、`compute_layout`、`LayoutBuilder::build_node`、`intrinsic_size`）
- Create: `rgui-lang/tests/layout_fixed_positioning.rs`

**Interfaces:**

- Consumes: Task 1 的 `Position::Fixed`；现有 `NormalizedStyle::{from_style, relative_offset}`、`normalize_inset`、`resolve_absolute_axis`、`descendant_absolute_containing_block`、`LayoutBuilder::build_node`、`intrinsic_size` 与 `Rect` 归一化辅助。
- Produces: `TraversalContext.viewport_rect: Rect` 保存始终不变的目标视口；`Position::Fixed` 不进入父级正常流、固有尺寸、flex 分组与 `intrinsic_size`；每个固定节点以 `viewport_rect` 经 `resolve_absolute_axis` 求得正常流边框盒；固定节点的 `content_box` 成为后代绝对定位的最近定位祖先包含块；固定节点 `relative_offset == (0, 0)`。

### Step 1：先写失败测试

- [x] 新建 `rgui-lang/tests/layout_fixed_positioning.rs`，先加入以下真实辅助函数与测试代码。

```rust
use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, AlignItems, Inset, LayoutNode, LayoutTree, Length, Position,
    Selector, SelectorPart, Style, StyleRule, StyleSheet, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_point(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3 && (actual.y - expected.y).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.relative_offset.x,
            node.relative_offset.y,
            node.border_box.x,
            node.border_box.y,
            node.border_box.width,
            node.border_box.height,
            node.border_box.right(),
            node.border_box.bottom(),
            node.content_box.x,
            node.content_box.y,
            node.content_box.width,
            node.content_box.height,
            node.content_box.right(),
            node.content_box.bottom(),
            node.clip_rect.x,
            node.clip_rect.y,
            node.clip_rect.width,
            node.clip_rect.height,
            node.clip_rect.right(),
            node.clip_rect.bottom(),
        ] {
            assert!(value.is_finite(), "non-finite geometry value {value:?}");
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
        assert!(node.content_box.x >= node.border_box.x - 1e-3);
        assert!(node.content_box.y >= node.border_box.y - 1e-3);
        assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
        assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
    }
}

fn fixed_layout_with_ancestor(ancestor: Position) -> LayoutTree {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "anchor",
            Style {
                position: Some(ancestor),
                left: Some(Inset::Px(30.0)),
                top: Some(Inset::Px(20.0)),
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(50.0)),
                padding: Some(10.0),
                ..Style::default()
            },
        ),
        class_rule(
            "target",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Percent(10.0)),
                top: Some(Inset::Percent(25.0)),
                width: Some(Length::Percent(50.0)),
                height: Some(Length::Px(20.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="anchor"><Panel id="target" class="target" /></Row></Row>
    };
    compute_layout(&view_node, &sheet, RenderTarget::new(320, 200))
}

#[test]
fn fixed_node_always_uses_viewport_for_every_ancestor_position() {
    for ancestor in [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Fixed,
    ] {
        let tree = fixed_layout_with_ancestor(ancestor);
        let target = node_by_id(&tree, "target");
        assert_eq!(target.position, Position::Fixed);
        assert_point(target.relative_offset, Point::new(0.0, 0.0));
        assert_rect(target.border_box, Rect::new(32.0, 50.0, 160.0, 20.0));
        assert_geometry_safe(&tree);
    }
}

#[test]
fn fixed_root_and_zero_viewport_percentages_stay_finite() {
    let sheet = style! { "
        .root { position: fixed; left: 12px; top: 8px; width: 50%; height: 25%; }
        .child { width: 40px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="child" class="child" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.position, Position::Fixed);
    assert_point(root.relative_offset, Point::new(0.0, 0.0));
    assert_rect(root.border_box, Rect::new(12.0, 8.0, 160.0, 50.0));
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(12.0, 8.0, 40.0, 10.0),
    );

    let zero_sheet = style! { "
        .root { position: fixed; left: 50%; top: 50%; width: 50%; height: 50%; padding: 10px; }
    " };
    let zero_view: ViewNode<()> = view! { <Row class="root" /> };
    let zero_tree = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(0, 0));
    assert_rect(
        zero_tree.node(zero_tree.root()).unwrap().border_box,
        Rect::new(0.0, 0.0, 0.0, 0.0),
    );
    assert_geometry_safe(&zero_tree);
}

#[test]
fn fixed_children_leave_flex_flow_and_keep_source_identity() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .auto_row { column-gap: 10px; align-items: flex-start; }
        .normal { width: 30px; height: 20px; flex-shrink: 0; }
        .fixed { position: fixed; left: 50px; top: 20px; width: 200px; height: 40px; flex-grow: 20; flex-shrink: 20; order: -100; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="auto_row" class="auto_row">
                <Panel id="first" class="normal" />
                <Panel id="fixed" class="fixed" />
                <Panel id="second" class="normal" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let parent = node_by_id(&tree, "auto_row");
    let first = node_by_id(&tree, "first");
    let fixed = node_by_id(&tree, "fixed");
    let second = node_by_id(&tree, "second");
    assert_rect(parent.border_box, Rect::new(0.0, 0.0, 70.0, 20.0));
    assert_rect(first.border_box, Rect::new(0.0, 0.0, 30.0, 20.0));
    assert_rect(second.border_box, Rect::new(40.0, 0.0, 30.0, 20.0));
    assert_rect(fixed.border_box, Rect::new(50.0, 20.0, 200.0, 40.0));
    assert_eq!(fixed.parent, Some(parent.id));
    assert_eq!(fixed.source_path, vec![0, 1]);
    assert_eq!(parent.children, vec![first.id, fixed.id, second.id]);
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(tree, repeated);
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_axis_solver_reuses_absolute_constraints_and_viewport_percentages() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .viewport_pct { position: fixed; left: 10%; top: 25%; width: 50%; height: 20px; }
        .stretch { position: fixed; left: 20px; right: 30px; top: 10px; bottom: 40px; min-width: 100px; max-width: 140px; min-height: 30px; max-height: 120px; padding: 8px; }
        .border_box { position: fixed; left: 5px; top: 5px; width: 50px; height: 25px; padding: 10px; box-sizing: border-box; }
        .content_box { position: fixed; left: 60px; top: 5px; width: 30px; height: 25px; padding: 10px; box-sizing: content-box; }
        .explicit_start { position: fixed; left: 10px; right: 20px; top: 15px; bottom: 25px; width: 40px; height: 30px; }
        .one_side { position: fixed; right: 10px; bottom: 20px; width: 30px; height: 40px; }
        .no_side { position: fixed; margin: 5px; width: 30px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="viewport_pct" class="viewport_pct" />
            <Panel id="stretch" class="stretch" />
            <Panel id="border_box" class="border_box" />
            <Panel id="content_box" class="content_box" />
            <Panel id="explicit_start" class="explicit_start" />
            <Panel id="one_side" class="one_side" />
            <Panel id="no_side" class="no_side" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(node_by_id(&tree, "viewport_pct").border_box, Rect::new(32.0, 50.0, 160.0, 20.0));
    assert_rect(node_by_id(&tree, "stretch").border_box, Rect::new(20.0, 10.0, 140.0, 120.0));
    let border_box = node_by_id(&tree, "border_box");
    assert_rect(border_box.border_box, Rect::new(5.0, 5.0, 50.0, 25.0));
    assert_rect(border_box.content_box, Rect::new(15.0, 15.0, 30.0, 5.0));
    let content_box = node_by_id(&tree, "content_box");
    assert_rect(content_box.border_box, Rect::new(60.0, 5.0, 50.0, 45.0));
    assert_rect(content_box.content_box, Rect::new(70.0, 15.0, 30.0, 25.0));
    assert_rect(node_by_id(&tree, "explicit_start").border_box, Rect::new(10.0, 15.0, 40.0, 30.0));
    assert_rect(node_by_id(&tree, "one_side").border_box, Rect::new(280.0, 140.0, 30.0, 40.0));
    assert_rect(node_by_id(&tree, "no_side").border_box, Rect::new(5.0, 5.0, 30.0, 20.0));
    for id in ["viewport_pct", "stretch", "border_box", "content_box", "explicit_start", "one_side", "no_side"] {
        assert_point(node_by_id(&tree, id).relative_offset, Point::new(0.0, 0.0));
    }
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_content_box_is_absolute_containing_block_for_descendants() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .fixed_parent { position: fixed; left: 40px; top: 30px; width: 100px; height: 80px; padding: 10px; align-items: flex-start; }
        .flow_child { width: 20px; height: 10px; flex-shrink: 0; }
        .absolute_child { position: absolute; left: 20px; top: 15px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="fixed_parent" class="fixed_parent">
                <Panel id="flow_child" class="flow_child" />
                <Panel id="absolute_child" class="absolute_child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let parent = node_by_id(&tree, "fixed_parent");
    assert_rect(parent.border_box, Rect::new(40.0, 30.0, 100.0, 80.0));
    assert_rect(parent.content_box, Rect::new(50.0, 40.0, 80.0, 60.0));
    assert_rect(node_by_id(&tree, "flow_child").border_box, Rect::new(50.0, 40.0, 20.0, 10.0));
    assert_rect(node_by_id(&tree, "absolute_child").border_box, Rect::new(70.0, 55.0, 10.0, 10.0));
    assert_geometry_safe(&tree);
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_flex_wrap
```

**预期：** 新测试可编译但固定节点仍按普通节点参与 flex 或按普通根节点铺满视口，视口包含块、脱离正常流、单侧锚定与根固定断言失败；既有绝对与换行测试保持绿灯。

### Step 3：最小实现

- [x] 在 `TraversalContext` 增加 `viewport_rect: Rect`，`compute_layout` 初始化为 `normalize_clip_rect(viewport)`，所有后代递归原样传递，不随祖先定位或裁剪变化。
- [x] 在 `descendant_absolute_containing_block` 中把 `Position::Fixed` 与 `Relative|Absolute` 一样视为定位祖先；后代使用该固定节点尚未叠加视觉偏移的正常流 `content_box`。固定节点自身绝不使用继承的 `absolute_containing_block`。
- [x] 在 `compute_layout` 根节点分支中让 `Position::Fixed` 与 `Position::Absolute` 一样从目标视口横向与纵向调用 `resolve_absolute_axis`；非定位根保持既有视口填充逻辑。
- [x] 在 `build_node` 的子项预处理中把 `Position::Fixed` 与 `Position::Absolute` 一起从 `normal_indices` 排除，分别记录固定子项索引；保持 `resolved_children` 原始索引与最终 `child_layouts.sort_by_key(source_index)`，从而保留 `children` 顺序、`source_path` 与源先序节点 ID。固定子项不进入 `flex_items`、`outer_main`、`hypothetical_cross`、`outer_cross`、`positioning_order`、`build_flex_lines`、`resolve_flex_main` 或游标推进。
- [x] 在 `intrinsic_size` 中跳过 `Position::Fixed` 与 `Position::Absolute` 子节点，使父级自动尺寸与固有尺寸不接收固定节点贡献；固定节点自身的固有尺寸可用于无显式尺寸且无两侧锚定时的回退。
- [x] 对每个固定子项使用 `normalize_containing_block(traversal.viewport_rect)` 作为单轴求解的 `containing_start`/`containing_size`，调用现有 `resolve_absolute_axis` 传入其 `left`/`right`、`width`、`intrinsic_size`、`margin`、`padding`、`box_sizing` 与 `min/max`；纵向使用 `top`/`bottom`/`height`。不复制第二套求解公式。
- [x] 让固定节点递归时接收其求解后的 `border_box`；`append_node` 生成正常流 `content_box`，`next_absolute_containing_block` 对固定节点取该内容盒，正常流子节点基于该内容盒继续布局。
- [x] 保持 `NormalizedStyle::relative_offset` 仅对 `Position::Relative` 非零，使固定节点（含程序化 inset）始终得到 `(0, 0)`，不改变非有限 inset 的“已指定”判断。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_flex_wrap
cargo fmt --all -- --check
```

**检查点：** 固定节点忽略全部祖先定位并始终参照目标视口；根固定和零视口安全；固定子项不改变 flex 兄弟、游标、gap、父尺寸或固有尺寸且保留源树身份；单轴求解覆盖拉伸、约束、`box-sizing`、起始侧优先、单侧与无侧 margin；固定节点内容盒正确作为绝对后代包含块。

---

## Task 3：最终视觉几何、相对偏移隔离、裁剪、层叠与数值安全

**Files:**

- Modify: `rgui-lang/src/layout.rs`（最终视觉阶段、裁剪基准、调试断言与数值安全）
- Create: `rgui-lang/tests/layout_fixed_positioning.rs`（固定定位综合集成测试）

**Interfaces:**

- Consumes: Task 2 产出的最终正常流 `border_box`、`content_box`、`position`、`relative_offset`、`viewport_rect` 遍历上下文，以及现有 `apply_visual_geometry`、`apply_stacking_order`、`LayoutTree::display_list`、`LayoutTree::hit_test`。
- Produces: 固定节点视觉坐标始终以目标视口为基准；固定子树隔离祖先相对偏移与隐藏裁剪；固定节点自身 `overflow: hidden` 只裁剪正常流与绝对后代；`display_list`、`hit_test` 与 `stacking_order` 共享最终布局元数据；全路径有限、确定性几何。

### Step 1：先写失败集成测试

创建 `rgui-lang/tests/layout_fixed_positioning.rs` 并写入以下完整测试。共享断言保持与绝对定位测试相同的 `1e-3` 浮点容差，并对每次布局调用 `assert_geometry_safe`。

```rust
use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, AlignItems, Inset, LayoutNode, LayoutTree, Length, Overflow,
    Position, Selector, SelectorPart, Style, StyleRule, StyleSheet, ViewNode, ZIndex,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_point(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3 && (actual.y - expected.y).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.relative_offset.x,
            node.relative_offset.y,
            node.border_box.x,
            node.border_box.y,
            node.border_box.width,
            node.border_box.height,
            node.border_box.right(),
            node.border_box.bottom(),
            node.content_box.x,
            node.content_box.y,
            node.content_box.width,
            node.content_box.height,
            node.content_box.right(),
            node.content_box.bottom(),
            node.clip_rect.x,
            node.clip_rect.y,
            node.clip_rect.width,
            node.clip_rect.height,
            node.clip_rect.right(),
            node.clip_rect.bottom(),
        ] {
            assert!(value.is_finite(), "non-finite geometry value {value:?}");
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
        assert!(node.content_box.x >= node.border_box.x - 1e-3);
        assert!(node.content_box.y >= node.border_box.y - 1e-3);
        assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
        assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
    }
}

fn ordered_ids(tree: &LayoutTree) -> Vec<&str> {
    let mut nodes: Vec<&LayoutNode> = tree.nodes().iter().collect();
    nodes.sort_by_key(|node| node.stacking_order);
    nodes
        .into_iter()
        .map(|node| {
            if node.parent.is_none() {
                "<root>"
            } else {
                node.source_id.as_deref().unwrap_or("<unnamed>")
            }
        })
        .collect()
}

fn command_clip(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

#[test]
fn fixed_subtree_isolates_ancestor_relative_offset_and_nested_fixed_reanchors_viewport() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 250px; height: 150px; flex-shrink: 0; align-items: flex-start; }
        .fixed_main { position: fixed; left: 40px; top: 30px; width: 120px; height: 100px; align-items: flex-start; }
        .inside_relative { position: relative; left: 7px; top: 5px; width: 30px; height: 20px; flex-shrink: 0; }
        .mid_relative { position: relative; left: 15px; top: 10px; width: 20px; height: 20px; flex-shrink: 0; align-items: flex-start; }
        .nested_fixed { position: fixed; left: 200px; top: 60px; width: 50px; height: 30px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="anchor">
                <Row id="fixed_main" class="fixed_main">
                    <Panel id="inside_relative" class="inside_relative" />
                    <Row id="mid_relative" class="mid_relative">
                        <Panel id="nested_fixed" class="nested_fixed" />
                    </Row>
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let fixed_main = node_by_id(&tree, "fixed_main");
    let inside_relative = node_by_id(&tree, "inside_relative");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_point(fixed_main.relative_offset, Point::new(0.0, 0.0));
    assert_rect(fixed_main.border_box, Rect::new(40.0, 30.0, 120.0, 100.0));
    assert_rect(fixed_main.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_point(inside_relative.relative_offset, Point::new(7.0, 5.0));
    assert_rect(
        inside_relative.border_box,
        Rect::new(47.0, 35.0, 30.0, 20.0),
    );
    assert_point(nested_fixed.relative_offset, Point::new(0.0, 0.0));
    assert_rect(nested_fixed.border_box, Rect::new(200.0, 60.0, 50.0, 30.0));
    assert_rect(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_geometry_safe(&tree);
}

#[test]
fn hidden_ancestors_skip_fixed_subtrees_while_fixed_overflow_clips_only_non_fixed_descendants() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .hidden_ancestor { width: 60px; height: 60px; overflow: hidden; flex-shrink: 0; align-items: flex-start; }
        .fixed_escape { position: fixed; left: 10px; top: 10px; width: 100px; height: 80px; overflow: hidden; align-items: flex-start; }
        .flow_overflow { width: 120px; height: 20px; flex-shrink: 0; }
        .absolute_overflow { position: absolute; left: 110px; top: 30px; width: 30px; height: 20px; }
        .nested_fixed { position: fixed; left: 70px; top: 50px; width: 60px; height: 40px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="hidden_ancestor">
                <Row id="fixed_escape" class="fixed_escape">
                    <Panel id="flow_overflow" class="flow_overflow" />
                    <Panel id="absolute_overflow" class="absolute_overflow" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let fixed_escape = node_by_id(&tree, "fixed_escape");
    let flow_overflow = node_by_id(&tree, "flow_overflow");
    let absolute_overflow = node_by_id(&tree, "absolute_overflow");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_rect(fixed_escape.border_box, Rect::new(10.0, 10.0, 100.0, 80.0));
    assert_rect(fixed_escape.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(fixed_escape.visible);
    assert_rect(flow_overflow.border_box, Rect::new(10.0, 10.0, 120.0, 20.0));
    assert_rect(flow_overflow.clip_rect, fixed_escape.border_box);
    assert!(flow_overflow.visible);
    assert_rect(
        absolute_overflow.border_box,
        Rect::new(120.0, 40.0, 30.0, 20.0),
    );
    assert_rect(absolute_overflow.clip_rect, fixed_escape.border_box);
    assert!(!absolute_overflow.visible);
    assert_rect(nested_fixed.border_box, Rect::new(70.0, 50.0, 60.0, 40.0));
    assert_rect(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(nested_fixed.visible);
    assert_eq!(tree.hit_test(Point::new(100.0, 75.0)), Some(nested_fixed.id));
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .target { position: fixed; left: 120px; top: 50px; width: 60px; height: 30px; background-color: #00ff00; border-width: 2px; border-color: #ffffff; }
        .offscreen { position: fixed; left: 400px; top: 20px; width: 60px; height: 30px; background-color: #ff0000; }
        .offscreen_negative { position: fixed; left: -100px; top: 20px; width: 60px; height: 30px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="target" class="target" />
            <Panel id="offscreen" class="offscreen" />
            <Panel id="offscreen_negative" class="offscreen_negative" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let target = node_by_id(&tree, "target");
    let offscreen = node_by_id(&tree, "offscreen");
    let offscreen_negative = node_by_id(&tree, "offscreen_negative");
    assert!(target.visible);
    assert!(!offscreen.visible);
    assert!(!offscreen_negative.visible);
    assert_rect(offscreen.border_box, Rect::new(400.0, 20.0, 60.0, 30.0));
    assert_rect(
        offscreen_negative.border_box,
        Rect::new(-100.0, 20.0, 60.0, 30.0),
    );
    assert_rect(offscreen.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_rect(offscreen_negative.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_eq!(tree.hit_test(Point::new(150.0, 65.0)), Some(target.id));
    assert_ne!(tree.hit_test(Point::new(100.0, 120.0)), Some(target.id));

    let list = tree.display_list();
    let target_commands: Vec<_> = list
        .commands
        .iter()
        .filter(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == target.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
        })
        .collect();
    assert_eq!(target_commands.len(), 2);
    assert!(target_commands.iter().any(|command| matches!(
        command,
        DrawCommand::FillRect(_)
    )));
    assert!(target_commands.iter().any(|command| matches!(
        command,
        DrawCommand::StrokeRect(_)
    )));
    assert!(target_commands
        .iter()
        .all(|command| command_clip(command) == Some(Clip::new(target.clip_rect))));
    for hidden in [offscreen, offscreen_negative] {
        assert!(!list.commands.iter().any(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == hidden.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == hidden.border_box,
        }));
    }
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_position_does_not_create_stacking_context_and_preserves_z_order() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .normal { width: 50px; height: 50px; flex-shrink: 0; background-color: #111111; }
        .negative { position: fixed; left: 20px; top: 20px; width: 80px; height: 80px; z-index: -1; background-color: #0000ff; }
        .auto_fixed { position: fixed; left: 25px; top: 25px; width: 80px; height: 80px; background-color: #00ff00; }
        .positive_a { position: fixed; left: 30px; top: 30px; width: 70px; height: 70px; z-index: 2; background-color: #ff0000; }
        .positive_b { position: fixed; left: 50px; top: 50px; width: 30px; height: 30px; z-index: 2; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="normal" class="normal" />
            <Panel id="negative" class="negative" />
            <Panel id="auto_fixed" class="auto_fixed" />
            <Panel id="normal_second" class="normal" />
            <Panel id="positive_a" class="positive_a" />
            <Panel id="positive_b" class="positive_b" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let auto_fixed = node_by_id(&tree, "auto_fixed");
    let positive_a = node_by_id(&tree, "positive_a");
    let positive_b = node_by_id(&tree, "positive_b");

    assert!(!auto_fixed.stacking_context);
    assert_eq!(auto_fixed.z_index, ZIndex::Auto);
    assert!(positive_a.stacking_context);
    assert_eq!(positive_a.z_index, ZIndex::Integer(2));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "negative",
            "normal",
            "auto_fixed",
            "normal_second",
            "positive_a",
            "positive_b",
        ]
    );
    assert_eq!(tree.hit_test(Point::new(60.0, 60.0)), Some(positive_b.id));
    assert_eq!(tree.hit_test(Point::new(35.0, 35.0)), Some(positive_a.id));

    let list = tree.display_list();
    let command_position = |node: &LayoutNode| {
        list.commands
            .iter()
            .position(|command| match command {
                DrawCommand::FillRect(fill) => fill.rect == node.border_box,
                DrawCommand::StrokeRect(stroke) => stroke.rect == node.border_box,
            })
            .unwrap()
    };
    assert!(command_position(node_by_id(&tree, "negative")) < command_position(auto_fixed));
    assert!(command_position(auto_fixed) < command_position(positive_a));
    assert!(command_position(positive_a) < command_position(positive_b));
    assert_geometry_safe(&tree);
}

#[test]
fn non_finite_fixed_insets_remain_specified_zero_values_during_axis_solving() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "stretch",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Px(f32::NAN)),
                right: Some(Inset::Px(30.0)),
                top: Some(Inset::Percent(f32::NEG_INFINITY)),
                bottom: Some(Inset::Percent(20.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "explicit",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Percent(f32::NAN)),
                right: Some(Inset::Auto),
                top: Some(Inset::Px(f32::INFINITY)),
                bottom: Some(Inset::Auto),
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="stretch" class="stretch" />
            <Panel id="explicit" class="explicit" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "stretch").border_box,
        Rect::new(0.0, 0.0, 290.0, 160.0),
    );
    assert_rect(
        node_by_id(&tree, "explicit").border_box,
        Rect::new(0.0, 0.0, 50.0, 30.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn extreme_fixed_geometry_and_zero_viewport_are_finite_clamped_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Px(-f32::MAX)),
                right: Some(Inset::Percent(f32::MAX)),
                top: Some(Inset::Px(f32::MAX)),
                bottom: Some(Inset::Percent(-f32::MAX)),
                width: Some(Length::Px(f32::MAX)),
                height: Some(Length::Px(f32::MAX)),
                margin: Some(f32::MAX),
                padding: Some(f32::MAX),
                overflow: Some(Overflow::Hidden),
                ..Style::default()
            },
        ),
        class_rule(
            "nested",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Percent(f32::MAX)),
                right: Some(Inset::Px(-f32::MAX)),
                top: Some(Inset::Px(-f32::MAX)),
                bottom: Some(Inset::Percent(f32::MAX)),
                width: Some(Length::Px(-f32::MAX)),
                height: Some(Length::Px(f32::MAX)),
                margin: Some(-f32::MAX),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="extreme" class="extreme"><Panel id="nested" class="nested" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(tree, repeated);
    assert!(!node_by_id(&tree, "extreme").visible);
    assert!(!node_by_id(&tree, "nested").visible);
    assert_geometry_safe(&tree);

    let zero_tree = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    let zero_repeated = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    assert_eq!(zero_tree, zero_repeated);
    assert_geometry_safe(&zero_tree);
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-lang --test layout_relative_positioning
```

**预期：** 固定相对偏移隔离、嵌套固定重锚定、固定 `overflow` 与后续固定后代隔离以及显示列表断言失败；既有相对定位测试保持绿灯。

### Step 3：最小实现

- [x] 在 `TraversalContext` 中把 `viewport_rect` 传入 `apply_visual_geometry`，将视觉遍历栈扩展为 `(index, ancestor_offset_x, ancestor_offset_y, inherited_clip, clip_base)`；`clip_base` 初始为归一化目标视口，普通节点继承父节点裁剪基准，固定节点进入时把累计父偏移重置为 `(0, 0)` 且把裁剪基准重置为 `viewport_rect`。
- [x] 在 `apply_visual_geometry` 中先在正常流 `border_box` 上检测 `Position::Fixed`：固定节点的最终 `x/y` 仅取自身求解后的 `border_box.x/y`，不累加祖先相对偏移；其自身 `relative_offset` 保持 `(0, 0)`。固定节点内部的 `Position::Relative` 子节点仍在新的局部累计值上正常累加；嵌套 `Position::Fixed` 再次命中重置分支，从而忽略中间所有相对偏移。
- [x] 让固定节点把重置后的裁剪基准传给后续子节点：祖先 `Overflow::Hidden` 的裁剪矩形不得进入固定节点的继承裁剪；固定节点无隐藏裁剪时，其固定子树继承视口裁剪。固定节点自身 `Overflow::Hidden` 仅更新普通/绝对后继的最终继承裁剪，后续 `Position::Fixed` 子节点进入时再次重置到视口。
- [x] 统一在最终视觉阶段根据更新后的 `border_box` 计算 `relative_offset`、`content_box`、`clip_rect`、`visible`；保留 padding 内缩与 `content_box ⊆ border_box`，不改变 `border_box` 的宽高钳制。非有限归一化、`f64` 中间累计与 `MAX_LAYOUT_EXTENT` 钳制必须覆盖 `border_box`、`content_box`、相对偏移累计、裁剪交集和可见性测试点。
- [x] 不在固定定位分支修改 `z_index`、`stacking_context` 或层叠排序输入。`apply_stacking_order` 继续仅依据根节点、显式整数 `z-index`、负/正常/正分组和源先序产生稠密稳定序；`display_list` 与 `hit_test` 只读取最终 `border_box`、`clip_rect`、`visible` 和 `stacking_order`，不得各自重算固定坐标或裁剪。
- [x] 对移出视口的固定节点保留布局树节点与源关系，但由最终可见性排除显示命令与命中；移回视口时同一路径恢复可见。固定节点被自身隐藏祖先覆盖时，命中应遵循固定节点最终 `stacking_order` 而非 DOM 深度。

### Step 4：复跑固定定位与相关回归

```bash
cargo test -p rgui-lang --test layout_fixed_positioning
cargo test -p rgui-lang --test layout_relative_positioning
cargo test -p rgui-lang --test layout_absolute_positioning
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test layout_stacking_contexts
cargo fmt --all -- --check
```

**检查点：** 固定子树只继承自身内部相对偏移与隐藏裁剪；嵌套固定重新锚定视口；固定节点内容盒与裁剪保持安全；显示列表、命中与层叠顺序统一消费最终几何；非有限、极值、零视口与重复布局全部有限且确定。

---

## Task 4：垂直切片 CPU/GPU 固定场景与回归

**Files:**

- Modify: `apps/rgui-vertical-slice/tests/vertical_slice.rs`（新增固定定位双后端场景与共享采样断言）

**Interfaces:**

- Consumes: `compute_layout` 产出的单一 `LayoutTree::display_list()`、`CpuRenderer::new().render(&list)`、`GpuRenderer::new().render(&list)` 与现有 `RenderError::GpuUnavailable` 跳过约定。
- Produces: 覆盖视口拉伸、单侧锚定、嵌套固定、固定节点内绝对定位、隐藏祖先裁剪逃逸、相对偏移隔离与固定 `z-index` 的 CPU/GPU 像素断言；整帧最大通道差不超过 `3`。

### Step 1：先写失败垂直切片测试

在 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 顶部补充 `DisplayList` 导入：

```rust
use rgui_graphics_core::DisplayList;
```

在文件末尾追加以下共享断言与三组场景：

```rust
fn assert_fixed_scene_cpu_and_gpu(
    list: &DisplayList,
    samples: &[(u32, u32, [u8; 4])],
) {
    let cpu = CpuRenderer::new().render(list).unwrap();
    assert_eq!(cpu.target, list.target);
    for &(x, y, expected) in samples {
        assert_eq!(
            cpu.pixel(x, y),
            Some(expected),
            "CPU pixel mismatch at ({x}, {y})"
        );
    }

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU fixed scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    for &(x, y, expected) in samples {
        assert_eq!(
            cpu.pixel(x, y),
            gpu_frame.pixel(x, y),
            "CPU/GPU sample mismatch at ({x}, {y}); CPU expected {expected:?}"
        );
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("fixed scene max channel difference: {max_diff}");
    assert!(max_diff <= 3, "fixed scene max channel diff: {max_diff}");
}

#[test]
fn fixed_viewport_stretch_single_anchor_and_offset_isolation_render_consistently() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .shifted { width: 0px; height: 0px; flex-shrink: 0; position: relative; left: 15px; top: 10px; }
        .stretch { position: fixed; left: 10px; top: 10px; right: 20px; bottom: 30px; background-color: #00ff00; }
        .right_anchor { position: fixed; right: 10px; top: 15px; width: 20px; height: 15px; background-color: #ff0000; }
        .bottom_anchor { position: fixed; left: 15px; bottom: 10px; width: 20px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="shifted">
                <Panel class="stretch" />
                <Panel class="right_anchor" />
                <Panel class="bottom_anchor" />
            </Row>
        </Row>
    };
    let target = RenderTarget::new(120, 100);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_fixed_scene_cpu_and_gpu(
        &list,
        &[
            (10, 10, [0, 255, 0, 255]),
            (89, 20, [0, 255, 0, 255]),
            (95, 20, [255, 0, 0, 255]),
            (99, 69, [0, 255, 0, 255]),
            (100, 70, [0, 0, 0, 255]),
            (20, 80, [0, 0, 255, 255]),
            (30, 85, [0, 0, 255, 255]),
            (10, 80, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn fixed_absolute_descendants_and_nested_fixed_escape_clipping_render_consistently() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .hidden_clip { width: 60px; height: 50px; overflow: hidden; flex-shrink: 0; align-items: flex-start; background-color: #202020; }
        .fixed_parent { position: fixed; left: 35px; top: 15px; width: 60px; height: 55px; overflow: hidden; align-items: flex-start; background-color: #ff0000; }
        .absolute_child { position: absolute; left: 10px; top: 10px; width: 20px; height: 20px; background-color: #ffff00; }
        .absolute_escape { position: absolute; left: 50px; top: 10px; width: 20px; height: 20px; background-color: #00ffff; }
        .nested_fixed { position: fixed; left: 80px; top: 65px; width: 30px; height: 25px; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="hidden_clip">
                <Row class="fixed_parent">
                    <Panel class="absolute_child" />
                    <Panel class="absolute_escape" />
                    <Panel class="nested_fixed" />
                </Row>
            </Row>
        </Row>
    };
    let target = RenderTarget::new(120, 100);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_fixed_scene_cpu_and_gpu(
        &list,
        &[
            (40, 20, [255, 0, 0, 255]),
            (50, 30, [255, 255, 0, 255]),
            (70, 50, [255, 0, 0, 255]),
            (40, 65, [255, 0, 0, 255]),
            (90, 30, [0, 255, 255, 255]),
            (100, 30, [0, 0, 0, 255]),
            (85, 68, [0, 255, 0, 255]),
            (90, 75, [0, 255, 0, 255]),
            (105, 85, [0, 255, 0, 255]),
            (115, 95, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn fixed_z_index_layers_render_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; background-color: #000000; }
        .negative { position: fixed; left: 10px; top: 10px; width: 50px; height: 50px; z-index: -1; background-color: #0000ff; }
        .automatic { position: fixed; left: 20px; top: 20px; width: 50px; height: 50px; background-color: #00ff00; }
        .positive_a { position: fixed; left: 30px; top: 30px; width: 40px; height: 40px; z-index: 2; background-color: #ff0000; }
        .positive_b { position: fixed; left: 50px; top: 40px; width: 20px; height: 20px; z-index: 2; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="negative" />
            <Panel class="automatic" />
            <Panel class="positive_a" />
            <Panel class="positive_b" />
        </Row>
    };
    let target = RenderTarget::new(100, 80);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_fixed_scene_cpu_and_gpu(
        &list,
        &[
            (5, 5, [0, 0, 0, 255]),
            (15, 15, [0, 0, 255, 255]),
            (25, 25, [0, 255, 0, 255]),
            (40, 35, [255, 0, 0, 255]),
            (62, 50, [255, 255, 0, 255]),
            (67, 67, [255, 0, 0, 255]),
            (75, 75, [0, 0, 0, 255]),
        ],
    );
}
```

### Step 2：运行新场景核对固定定位结果

```bash
cargo test -p rgui-vertical-slice --test vertical_slice fixed_viewport_stretch_single_anchor_and_offset_isolation_render_consistently
```

**预期：** 若提前在 Task 1 与 Task 3 实现前落盘，测试应因 `Position::Fixed` 或固定几何尚未可用而失败；按本计划顺序在 Task 3 后运行时，三个场景应全部通过。任何失败都按 TDD 回到对应实现修复根因，不得用像素容差掩盖布局或裁剪错误。

### Step 3：执行垂直切片与全量回归

- [x] 确认三个场景均由同一个 `LayoutTree::display_list()` 同时供 CPU 与 GPU 消费，不构造后端专用显示列表，不降低既有 `max_diff <= 3` 容差。
- [x] 确认只有 `RenderError::GpuUnavailable(reason)` 允许记录明确跳过原因后返回；其他 GPU 初始化或渲染错误直接失败。CPU 像素断言必须先于 GPU 跳过执行，避免无 GPU 时遗漏布局与裁剪验证。
- [x] 保留既有默认垂直切片、CPU/GPU 初始场景、裁剪、层叠、相对定位与绝对定位场景，逐个复跑并核对输出。

```bash
cargo test -p rgui-vertical-slice --test vertical_slice
cargo run -p rgui-vertical-slice -- --backend both
```

**检查点：** CPU 的关键像素与固定场景几何完全一致；GPU 可用时全部采样一致且整帧最大通道差不超过 `3`，GPU 不可用时仅记录 `GpuUnavailable`，不得宣称完成 GPU 像素验证。

---

## Task 5：文档、ECC 审查与质量门禁

**Files:**

- Modify: `docs/language-subset.md`
- Modify: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Modify: `openspec/changes/layout-fixed-positioning-foundation/tasks.md`
- Create: `docs/superpowers/reviews/2026-12-30-layout-fixed-positioning-foundation-review.md`
- Create: `docs/superpowers/reviews/2026-12-30-layout-fixed-positioning-foundation-consistency.md`

**Interfaces:**

- Consumes: Task 1 至 Task 4 的真实实现、测试输出、CPU/GPU 渲染结果与 ECC 审查发现。
- Produces: 与代码一致的公开文档、真实验证记录、零未解决发现的 ECC 审查报告与一致性复核报告。

### Step 1：同步实现文档

- [x] 更新 `docs/language-subset.md`：在 3.2 定位能力中加入 `position: fixed`、`Position::Fixed`、编译期展开规则、始终参照目标视口、脱离正常流、固定子树偏移/裁剪隔离、固定节点作为绝对定位祖先与不自动创建层叠上下文；更新第 5 节失败诊断，移除 `position: fixed` 的“不支持”描述，继续保留 `sticky`、空值、大小写错误和额外 token 的失败说明，并记录 `FIXED`、`fixed extra`、`fixedx` 的编译失败夹具；同步“未实现对象”列表，只保留真实未实现的 `sticky` 与后续能力。
- [x] 更新 `docs/layout-geometry.md`：把过期活动变更引用改为 `layout-fixed-positioning-foundation`；将定位类型矩阵更新为 `Static|Relative|Absolute|Fixed`；补充固定节点视口包含块、复用确定性单轴 inset 求解、正常流与固有尺寸排除、固定节点 `content_box` 作为绝对后代包含块、最终视觉偏移隔离、祖先隐藏裁剪跳过固定节点、固定节点自身隐藏裁剪仅约束普通/绝对后代、嵌套固定重锚定、层叠规则独立组合及数值钳制；明确仍不支持 `sticky`、完整 CSS 包含块规则、`transform`/`filter`/`contain`、滚动视口变化、grid 与增量布局。
- [x] 更新 `docs/architecture.md`：同步布局能力摘要、定位枚举、布局遍历状态、最终视觉几何与显示/命中共享元数据；删除“fixed 尚未实现”的过期表述，并保留架构边界。
- [x] 更新 `docs/framework-blueprint.md`：同步 6.1 能力范围、6.4 布局路线、成熟度概览与差距说明；将版本表追加 `1.8`，日期为 `2026-12-30`，记录固定定位与视口包含块基础交付，同时保留 `sticky`、完整 CSS 包含块、滚动和增量布局等未实现项。
- [x] 在所有文档中只写已验证行为与明确边界；不得把 `GpuUnavailable` 写成 GPU 验证通过，不得把尚未运行的命令写成通过，不得提前声称 OpenSpec 已归档。

### Step 2：首次 Rust 编辑前加载语言技能，完成后执行 ECC 审查

- [x] 首次修改任何 Rust 文件前，加载 ECC `rust-patterns` 与 `rust-testing`，并按其中的 Rust 错误处理、所有权、数值、测试组织与确定性约束执行后续实现。
- [x] 全部实现与测试完成后，加载 ECC `security-review`，并加载 `rust-patterns` 完成专项代码审查；审查范围至少包括：`TraversalContext` 状态传播不串扰、固定节点脱离 flex 与固有尺寸的全部分支、立即及嵌套固定重新锚定、祖先相对偏移和裁剪隔离、固定节点自身裁剪边界、`f64` 转换与钳制无溢出或非有限值外泄、重复布局确定性、源顺序/父子关系/节点 ID 不漂移、显示列表与命中不重复计算几何。
- [x] 将全部真实发现、修复过程、复跑结果与剩余边界写入 `docs/superpowers/reviews/2026-12-30-layout-fixed-positioning-foundation-review.md`；所有发现关闭后将 `open_findings` 记为 `0`。`ui=false`，无需浏览器桌面/移动截图或 UI 可访问性检查。

### Step 3：执行项目质量门禁并记录真实结果

- [x] 按以下顺序运行完整质量命令；任何失败都必须修复并重跑，不得通过放宽断言或降低容差绕过：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo metadata --no-deps --format-version 1
openspec validate layout-fixed-positioning-foundation --strict --no-interactive
git diff --check
```

- [x] 将每条命令的实际执行时间、退出码、通过/失败结果、关键测试数量、`rgui-workspace-checks` 结论、垂直切片 CPU/GPU 结果与 `GpuUnavailable` 原因（如发生）追加为 `docs/verification.md` 第 21 节；不得修改历史章节的既有结果。
- [x] 将每条实际质量命令通过 delivery-conductor `record.py --kind command` 记录，字段包含真实 command、result 与 exit code；只记录实际运行过且结果匹配的命令。
- [x] 更新 `openspec/changes/layout-fixed-positioning-foundation/tasks.md` 中已完成条目为 `[x]`；逐项核对本计划 `[ ]`，仅把实际完成并验证的步骤改为 `[x]`。若出现规格冲突，停止并重新进入规格审批，不在任务清单中静默改写范围。

### Step 4：一致性复核与交付审批边界

- [x] 创建 `docs/superpowers/reviews/2026-12-30-layout-fixed-positioning-foundation-consistency.md`，记录规格条目、计划步骤、任务清单、实现接口、测试证据与文档声明的一致性核对结果，确保无未勾选任务、无过期“fixed 未实现”声明、无伪造 GPU 结果、无超出规格范围的功能。
- [x] 通过交付门禁记录 ECC 审查、命令证据与零发现一致性审计；一致性审计必须检查 `tasks.md` 与计划中不再存在未完成条目、`docs/verification.md` 最新章节与真实命令一致、`docs/language-subset.md`/`docs/layout-geometry.md`/`docs/architecture.md`/`docs/framework-blueprint.md` 不再声明固定定位未实现。
- [x] 在 `delivery_approved` 通过前禁止 `openspec-sync-specs`、`openspec-archive-change`、`git commit`、创建分支、推送或部署。`delivery_approved` 通过后，才同步规格并归档变更，再按 delivery-conductor 要求重跑归档后一致性审计并记录最终状态。

---

## 自检清单

- [x] 覆盖 `openspec/changes/layout-fixed-positioning-foundation/tasks.md` 的全部 5 组任务：公开类型与宏、视口包含块与脱离正常流、最终视觉几何/裁剪/层叠/数值安全、测试矩阵、文档与审查门禁。
- [x] 固定节点包含块、根固定、单侧/双侧/无侧求解、约束、`box-sizing`、margin、百分比与零视口均直接规划到既有 `resolve_absolute_axis` 和 `TraversalContext`，不引入第二套求解器。
- [x] 固定子树偏移隔离、嵌套固定重锚定、祖先隐藏裁剪跳过、固定节点自身隐藏裁剪只影响普通/绝对后代、固定节点作为绝对祖先包含块均同时有布局元数据测试、显示/命中测试与 CPU/GPU 场景。
- [x] 公开接口名称与现有代码一致：`Position::Fixed`、`style!`、`compute_layout`、`LayoutNode`、`LayoutTree::display_list`、`LayoutTree::hit_test`、`Clip::new`、`DrawCommand::FillRect`、`DrawCommand::StrokeRect`。
- [x] 所有新增测试均为可编译 Rust 代码片段，遵循先失败后实现，包含真实几何、裁剪、顺序与像素断言，没有无条件通过分支或未填写步骤。
- [x] 计划正文没有未完成标记、空白占位定义或套用其他任务步骤的引用；未把尚未执行的实现或验证写成已完成。
- [x] 计划仅修改 `docs/superpowers/plans/` 下的计划文件，遵守 `plan_approved` 前的写入隔离与人工门禁。

## 执行门禁

1. 在 `plan_approved` 通过前，不得修改 `rgui-lang/`、`rgui-macros/`、`apps/`、`Cargo.toml`、测试或实现文档；只能继续修订计划、规格文档，或执行门禁检查与审批握手。
2. `plan_approved` 通过后严格按 Task 1 → Task 2 → Task 3 → Task 4 → Task 5 执行；每个 Task 先运行失败测试确认红灯，再做最小实现并复跑。首次编辑 Rust 源码前必须加载 ECC `rust-patterns` 与 `rust-testing`。
3. 保持规格权威：若实现需要改变已批准的公开 API、用户可见行为、验收标准或数值语义，停止实现并重新走 OpenSpec 与规格审批，不通过代码静默覆盖规格。
4. 每个 Task 完成后更新对应计划步骤与 `openspec/changes/layout-fixed-positioning-foundation/tasks.md`，并记录真实测试命令结果；不得跳过失败或仅凭代码阅读声明通过。
5. 完成全部实现、ECC 审查、质量命令与一致性复核后，到达 `delivery_approved` 人工门禁立即停止；未经用户明确交付批准，不执行同步规格、归档、提交、建分支、推送或部署。

## 计划完成后的记录与审批步骤

以下命令用于本计划定稿后的总控流程，不属于实现步骤，也不得在计划文本尚未完成前执行。

1. 记录真实计划路径与测试策略：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/record.py \
  --state /Users/chenchao/Documents/code/rust/RUST-GUI/.codex/delivery-state.json \
  --kind plan \
  --data '{"path":"docs/superpowers/plans/2026-12-30-layout-fixed-positioning-foundation.md","test_strategy":["样式模型与编译期宏测试","视口包含块与脱离正常流测试","固定 inset 求解与嵌套定位测试","裁剪、相对偏移隔离、层叠与数值安全测试","CPU/GPU 回归与垂直切片验证"],"source":"docs/superpowers/plans/2026-12-30-layout-fixed-positioning-foundation.md"}'
```

2. 检查 `plan_ready` 门禁，确认阶段进入 `PLAN_READY`：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/gate.py \
  --state /Users/chenchao/Documents/code/rust/RUST-GUI/.codex/delivery-state.json
```

3. 创建 `plan_approved` 人工审批请求后立即停止，等待用户明确回复审批令牌：

```bash
python3 /Users/chenchao/.codex/plugins/cache/delivery-conductor/delivery-conductor/0.5.2/scripts/approve.py \
  --state /Users/chenchao/Documents/code/rust/RUST-GUI/.codex/delivery-state.json \
  --gate plan_approved --request
```
