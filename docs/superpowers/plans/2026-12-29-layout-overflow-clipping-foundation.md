# 溢出裁剪与嵌套裁剪区基础实现计划

> **执行状态：已完成实现、验证与归档。**

> **For agentic workers:** 必须在 `plan_approved` 通过后，按本计划逐任务实施。每个任务先写失败测试，再写最小实现并复跑验证；未获用户明确要求时不得执行 `git commit`、创建分支、推送或归档。

**Goal / 目标：** 在现有布局树、样式模型与 `style!` 静态子集上实现下一组独立能力：`Overflow::{Visible, Hidden}`、`Style.overflow` 级联、`style!` 编译期关键字、隐藏祖先对后代的有效裁剪、嵌套裁剪区交集、空裁剪归一化，以及显示列表和命中测试共享同一份有效裁剪几何；保持缺省样式与现有 `320 x 200`、CPU/GPU 基线不变。

**Architecture / 架构：** 公开类型位于 `rgui-lang/src/style.rs` 并由 `rgui-lang/src/lib.rs` 重导出；`rgui-macros/src/css.rs` 只做静态白名单解析并展开为 `rgui_lang::Overflow` 字面量，不引入运行期解析。`rgui-lang/src/layout.rs` 在 `compute_layout` 中以目标视口作为根的祖先裁剪上下文，沿 `build_node` 向下传递 `ancestor_clip`：节点自身先消费继承裁剪得到 `clip_rect`，仅在自身 `overflow == Hidden` 时把自身 `border_box` 与裁剪上下文求交后传给后代。`LayoutTree::display_list` 与 `hit_test` 继续只读取 `LayoutNode.visible`、`clip_rect` 与 `border_box`，不重新计算祖先交集。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-lang`、`rgui-macros`、`rgui-graphics-core`、`rgui-graphics-cpu`、`rgui-graphics-gpu`、`rgui-vertical-slice` 与 CPU/GPU 离屏验证；不新增 crate、第三方依赖、`unsafe`、运行期 HTML/CSS/JS 解析器、JIT 或 tracing GC。

**Spec / 规格：**

- `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/proposal.md`
- `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/design.md`
- `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/specs/layout-overflow-clipping/spec.md`
- `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1、6.4 节

## Global Constraints

- 仅实施已批准的 `layout-overflow-clipping-foundation` 范围；`plan_approved` 通过前不得修改任何 Rust 源码、测试、宏、`Cargo.toml` 或项目文档，但开始编码前必须加载 ECC `rust-patterns` 与 `rust-testing` 技能。
- 不修改已批准的 `proposal.md`、`design.md` 与 `specs/*/spec.md`；若需要调整需求，先停下并走规格重新审批，不用实现悄悄覆盖规格。
- `Overflow` 必须实现 `Debug + Clone + Copy + PartialEq + Eq`，由 `rgui_lang` 根模块重导出；`Style` 保持 `Default + Clone + PartialEq`，新增 `pub overflow: Option<Overflow>` 缺省为 `None`。
- `Style::apply_over` 使用 `self.overflow = other.overflow.or(self.overflow)`：`Some(Visible)`/`Some(Hidden)` 覆盖旧值，`None` 保留旧值；不得影响其他字段。
- `style!` 仅接受精确小写 `overflow: visible` 与 `overflow: hidden`；同规则重复声明以最后一次为准。空值、`scroll`、`auto`、`clip`、`hidden 1px`、`HIDDEN`、`overflow-x`、`overflow-y` 全部编译失败；宏只展开公开枚举字面量，不生成运行期解析。
- 语义固定为“隐藏容器只裁剪后代，不裁剪自身”；隐藏节点自身在继承裁剪允许时保持可见、可绘制、可命中。节点有效裁剪区等于目标视口与路径上全部隐藏祖先 `border_box` 的正面积交集；任意非正面积交集或非正面积视口统一写成 `Rect::new(0.0, 0.0, 0.0, 0.0)`。
- `Overflow` 不改变任何节点的 `border_box`、`content_box`、父子关系、`source_id`、`source_path`、`children`、`stacking_order`、节点数量和布局求解；完全被裁掉的后代仅置 `visible = false`，不生成绘制命令且不参与命中。
- 裁剪盒采用最终 `border_box` 近似；`padding` 不缩小裁剪盒，`border_width` 不改变裁剪盒。本轮不实现滚动偏移、滚动条、分轴溢出、`clip-path`、遮罩、`z-index`/层叠上下文、定位、grid、文本测量、增量布局、稳定节点身份、输入路由或焦点系统。
- `LayoutTree::display_list` 只为 `visible = true` 节点生成命令，命令 `Clip` 等于节点 `clip_rect`；`LayoutTree::hit_test` 只消费同一份 `visible`、`clip_rect`、`border_box`，不得重新遍历样式或祖先。
- 保持 `unsafe_code = "deny"` 与既有 crate DAG；不得修复第三方依赖链 `metal v0.31.0 -> wgpu-hal v24.0.4 -> wgpu v24.0.5` 的 `block v0.1.6` 提示，该提示不影响本仓库编译或 Clippy 退出码。
- 验证以真实命令结果为准；未运行不得写“已通过”。`tasks.md` 仅在对应实现与验证真实完成后勾选。未经用户明确要求不得 `git commit`、创建分支或推送。

## File Structure

| 路径 | 操作 | 职责 |
|---|---|---|
| `rgui-lang/src/style.rs` | Modify | 新增公开 `Overflow`、`Style.overflow` 与级联 |
| `rgui-lang/src/lib.rs` | Modify | 根模块重导出 `Overflow` |
| `rgui-macros/src/css.rs` | Modify | `style!` 静态解析 `overflow: visible|hidden` 并展开枚举字面量 |
| `rgui-lang/src/layout.rs` | Modify | `NormalizedStyle.overflow`、继承裁剪传递、嵌套交集、空裁剪归一化 |
| `rgui-lang/tests/style_model.rs` | Modify | 公开类型、默认值与 `apply_over` 级联测试 |
| `rgui-lang/tests/style_macro.rs` | Modify | 宏合法展开与重复声明测试 |
| `rgui-lang/tests/ui/pass/style_valid.rs` | Modify | 增加合法 `overflow` 宏通过样例 |
| `rgui-lang/tests/ui/fail/style_invalid_overflow_*.rs` | Add | 8 个非法 `overflow` 编译失败夹具及 `.stderr` |
| `rgui-lang/tests/layout_overflow_clipping.rs` | Add | 单层/嵌套/视口/空裁剪/盒模型近似/布局不变性/显示列表/命中/缺省回归测试 |
| `apps/rgui-vertical-slice/tests/vertical_slice.rs` | Modify | 隐藏裁剪显示列表的 CPU/GPU 一致性验证 |
| `docs/layout-geometry.md` | Modify | 记录有效裁剪区、空矩形与 `border_box` 近似 |
| `docs/language-subset.md` | Modify | 记录 `Overflow`、`Style.overflow` 与 `style!` 子集及拒绝项 |
| `docs/architecture.md` | Modify | 更新样式、布局树、绘制与命中共享裁剪几何说明 |
| `docs/framework-blueprint.md` | Modify | 更新第 6.1、6.4 节已实现边界与剩余差距 |
| `docs/verification.md` | Modify | 记录实际执行命令与结果 |
| `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-review.md` | Add | ECC Rust 代码审查记录 |
| `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-consistency.md` | Add | 规格、实现、测试与文档一致性复核 |
| `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/tasks.md` | Modify | 真实验证完成后勾选任务 |

## Task 1：公开 `Overflow`、扩展 `Style` 与级联

**Files:**

- Modify: `rgui-lang/src/style.rs`
- Modify: `rgui-lang/src/lib.rs`
- Modify: `rgui-lang/tests/style_model.rs`

**Interfaces:**

- Consumes：现有 `Style`、`Style::apply_over`、`StyleSheet::resolve` 与根模块重导出结构。
- Produces：`pub enum Overflow { Visible, Hidden }`；`Style.overflow: Option<Overflow>`；`Overflow` 根模块重导出；`apply_over` 对 `overflow` 使用 `other.overflow.or(self.overflow)`。

### Step 1：先写失败的样式模型测试

在 `rgui-lang/tests/style_model.rs` 的导入中加入 `Overflow`，并追加：

```rust
fn assert_overflow_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}

#[test]
fn overflow_is_public_reexported_and_defaults_to_none() {
    assert_overflow_traits::<Overflow>();
    assert_eq!(Overflow::Visible, Overflow::Visible);
    assert_eq!(Overflow::Hidden, Overflow::Hidden);
    assert_ne!(Overflow::Visible, Overflow::Hidden);
    assert_eq!(Style::default().overflow, None);
}

#[test]
fn apply_over_overwrites_overflow_when_present_and_preserves_it_when_none() {
    let hidden_base = StyleRule {
        selector: class_selector("base"),
        style: Style {
            overflow: Some(Overflow::Hidden),
            ..Style::default()
        },
    };
    let visible_override = StyleRule {
        selector: class_selector("override"),
        style: Style {
            overflow: Some(Overflow::Visible),
            ..Style::default()
        },
    };
    let none_override = StyleRule {
        selector: class_selector("override"),
        style: Style::default(),
    };
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    };

    let overwritten = StyleSheet::new(vec![hidden_base.clone(), visible_override]).resolve(&query);
    assert_eq!(overwritten.overflow, Some(Overflow::Visible));

    let preserved = StyleSheet::new(vec![hidden_base, none_override]).resolve(&query);
    assert_eq!(preserved.overflow, Some(Overflow::Hidden));
}
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_model
```

预期编译失败：`rgui_lang::Overflow` 尚不存在，`Style` 缺少 `overflow` 字段。

### Step 3：最小实现

- 在 `rgui-lang/src/style.rs` 的 `BoxSizing` 后新增：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    Hidden,
}
```

- 在 `Style` 中新增 `pub overflow: Option<Overflow>`，保持 `#[derive(Debug, Clone, Default, PartialEq)]`。
- 在 `Style::apply_over` 中新增 `self.overflow = other.overflow.or(self.overflow);`，其余字段逻辑不变。
- 在 `rgui-lang/src/lib.rs` 的 `pub use style::{...}` 列表中加入 `Overflow`。

### Step 4：复跑并检查

```bash
cargo test -p rgui-lang --test style_model
cargo check --workspace --all-targets
```

**检查点：** `Overflow` 可从 `rgui_lang` 根模块导入并满足全部 trait；`Style::default().overflow == None`；显式 `Visible`/`Hidden` 覆盖旧值，`None` 保留旧值。

## Task 2：`style!` 静态解析与编译期诊断

**Files:**

- Modify: `rgui-macros/src/css.rs`
- Modify: `rgui-lang/tests/style_macro.rs`
- Modify: `rgui-lang/tests/ui/pass/style_valid.rs`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_empty.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_scroll.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_auto.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_clip.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_extra_token.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_uppercase.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_x.rs` + `.stderr`
- Add: `rgui-lang/tests/ui/fail/style_invalid_overflow_y.rs` + `.stderr`

**Interfaces:**

- Consumes：现有 `StyleSpec`、`CssParser::apply_declaration`、`parse_box_sizing` 与 `expand_style` 的 `expand_optional` 模式。
- Produces：本地 `OverflowSpec::{Visible, Hidden}`；`StyleSpec.overflow`；`style!` 展开为 `Some(rgui_lang::Overflow::Visible)` / `Some(rgui_lang::Overflow::Hidden)` 或 `None`。

### Step 1：先写失败的宏与编译失败测试

在 `rgui-lang/tests/style_macro.rs` 的导入加入 `Overflow`，并追加：

```rust
#[test]
fn style_macro_parses_overflow_keywords_and_last_declaration_wins() {
    let sheet = style! { "
        .visible { overflow: visible; }
        .hidden { overflow: hidden; }
        .override { overflow: visible; overflow: hidden; overflow: visible; }
    " };
    assert_eq!(sheet.rules()[0].style.overflow, Some(Overflow::Visible));
    assert_eq!(sheet.rules()[1].style.overflow, Some(Overflow::Hidden));
    assert_eq!(sheet.rules()[2].style.overflow, Some(Overflow::Visible));
}
```

在 `rgui-lang/tests/ui/pass/style_valid.rs` 的 `style!` 字面量中追加合法声明：

```css
.overflow-visible { overflow: visible; }
.overflow-hidden { overflow: hidden; }
.overflow-last-wins { overflow: visible; overflow: hidden; overflow: visible; }
```

新增失败夹具，每个文件仅包含一个 `main` 与一条非法声明：

```rust
// style_invalid_overflow_empty.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow: ; }" }; }

// style_invalid_overflow_scroll.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow: scroll; }" }; }

// style_invalid_overflow_auto.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow: auto; }" }; }

// style_invalid_overflow_clip.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow: clip; }" }; }

// style_invalid_overflow_extra_token.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow: hidden 1px; }" }; }

// style_invalid_overflow_uppercase.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow: HIDDEN; }" }; }

// style_invalid_overflow_x.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow-x: hidden; }" }; }

// style_invalid_overflow_y.rs
fn main() { let _ = rgui_lang::style! { ".x { overflow-y: hidden; }" }; }
```

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

预期失败：`style!` 尚不支持 `overflow`，且缺少对应 `.stderr` 快照。

### Step 3：最小实现

- 在 `rgui-macros/src/css.rs` 中新增：

```rust
#[derive(Clone, Copy)]
enum OverflowSpec {
    Visible,
    Hidden,
}
```

- 在 `StyleSpec` 中新增 `overflow: Option<OverflowSpec>`。
- 在 `CssParser::apply_declaration` 的属性分派中新增：

```rust
"overflow" => style.overflow = Some(self.parse_overflow(value)?),
```

- 增加严格白名单解析器：

```rust
fn parse_overflow(&self, value: &str) -> syn::Result<OverflowSpec> {
    match value {
        "visible" => Ok(OverflowSpec::Visible),
        "hidden" => Ok(OverflowSpec::Hidden),
        _ => Err(self.error(format!("不支持的 overflow 值 '{value}'"))),
    }
}
```

- 在 `expand_style` 中增加：

```rust
let overflow = expand_optional(style.overflow.map(|overflow| match overflow {
    OverflowSpec::Visible => quote! { rgui_lang::Overflow::Visible },
    OverflowSpec::Hidden => quote! { rgui_lang::Overflow::Hidden },
}));
```

- 在生成的 `rgui_lang::Style { ... }` 字面量中加入 `overflow: #overflow,`；不得生成字符串解析、`match` 运行期逻辑或 CSS 解释器。

### Step 4：生成并人工检查诊断，然后复跑

```bash
TRYBUILD=overwrite cargo test -p rgui-lang --test compile_fail
cargo test -p rgui-lang --test style_macro
cargo test -p rgui-lang --test compile_fail
```

逐个人工检查新增 `.stderr`：错误必须指向对应 `style!` 声明；`scroll`/`auto`/`clip`/带单位值/大写值报“不支持的 overflow 值”，`overflow-x`/`overflow-y` 报“不支持的 CSS 属性”，空值报空字符串值错误，不得误放行任何非法声明。

**检查点：** 两个合法关键字静态展开为公开枚举字面量；重复声明取最后值；所有非法声明编译失败且诊断稳定。

## Task 3：祖先裁剪传播、嵌套交集与空裁剪归一化

**Files:**

- Modify: `rgui-lang/src/layout.rs`
- Add: `rgui-lang/tests/layout_overflow_clipping.rs`

**Interfaces:**

- Consumes：`Overflow`、现有 `NormalizedStyle`、`LayoutBuilder::build_node`、`append_node`、`LayoutTree`、`Rect::intersection`。
- Produces：`NormalizedStyle.overflow: Overflow`；`normalize_clip_rect(Rect) -> Rect`；`intersect_or_empty(Rect, Rect) -> Rect`；`build_node` 的 `ancestor_clip: Rect` 上下文传播；正确的节点 `clip_rect` 与 `visible`。

### Step 1：先写失败布局测试

新增 `rgui-lang/tests/layout_overflow_clipping.rs`，先建立辅助函数与以下核心场景：

```rust
use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Overflow, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Tag, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_clips_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        let clip = node.clip_rect;
        assert!(clip.x.is_finite() && clip.y.is_finite());
        assert!(clip.width.is_finite() && clip.height.is_finite());
        assert!(clip.right().is_finite() && clip.bottom().is_finite());
        assert!(clip.width >= 0.0 && clip.height >= 0.0);
    }
}

fn command_clip(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

#[test]
fn hidden_container_clips_only_descendants_and_keeps_full_layout_geometry() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 100px; height: 100px; overflow: hidden; background-color: #ff0000; border-width: 2px; border-color: #ffffff; }
        .child { width: 160px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");

    assert_eq!(clip.border_box, Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(clip.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(clip.visible);
    assert_eq!(child.border_box, Rect::new(0.0, 0.0, 160.0, 20.0));
    assert_eq!(child.clip_rect, clip.border_box);
    assert!(child.visible);
    assert_eq!(tree.hit_test(Point::new(50.0, 10.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(110.0, 10.0)), Some(root.id));
    assert_eq!(tree.hit_test(Point::new(80.0, 80.0)), Some(clip.id));

    let list = tree.display_list();
    let child_fill = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if fill.rect == child.border_box => Some(fill),
        _ => None,
    }).unwrap();
    assert_eq!(child_fill.clip, Some(Clip::new(child.clip_rect)));
    assert_eq!(command_clip(&list.commands[2]), Some(Clip::new(child.clip_rect)));
    assert_clips_safe(&tree);
}

#[test]
fn fully_clipped_descendant_keeps_tree_relations_but_is_not_drawn_or_hit() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .spacer { width: 120px; height: 20px; flex-shrink: 0; }
        .target { width: 50px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="spacer" class="spacer" />
                <Panel id="target" class="target" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let target = node_by_id(&tree, "target");

    assert_eq!(target.border_box, Rect::new(120.0, 0.0, 50.0, 20.0));
    assert_eq!(target.clip_rect, clip.border_box);
    assert!(!target.visible);
    assert_eq!(target.parent, Some(clip.id));
    assert_eq!(target.source_path, vec![0, 1]);
    assert!(!tree.display_list().commands.iter().any(|command| match command {
        DrawCommand::FillRect(fill) => fill.rect == target.border_box,
        DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
    }));
    assert_ne!(tree.hit_test(Point::new(125.0, 10.0)), Some(target.id));
}

#[test]
fn nested_hidden_ancestors_intersect_with_viewport_and_each_other() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; padding: 10px; align-items: flex-start; }
        .outer { width: 200px; height: 150px; padding: 40px; overflow: hidden; }
        .inner { width: 100px; height: 80px; overflow: hidden; }
        .leaf { width: 120px; height: 30px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="inner" class="inner">
                    <Panel id="leaf" class="leaf" />
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");

    assert_eq!(outer.border_box, Rect::new(10.0, 10.0, 200.0, 150.0));
    assert_eq!(inner.border_box, Rect::new(50.0, 50.0, 100.0, 80.0));
    assert_eq!(inner.clip_rect, outer.border_box);
    assert_eq!(leaf.clip_rect, Rect::new(50.0, 50.0, 100.0, 80.0));
    assert!(leaf.visible);
    assert_eq!(tree.hit_test(Point::new(60.0, 60.0)), Some(leaf.id));
    assert_eq!(tree.hit_test(Point::new(160.0, 60.0)), Some(outer.id));
}

#[test]
fn hidden_container_beyond_viewport_clips_descendants_to_viewport_intersection() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .spacer { width: 240px; height: 10px; flex-shrink: 0; }
        .clip { width: 200px; height: 100px; overflow: hidden; background-color: #ff0000; }
        .child { width: 200px; height: 40px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="spacer" />
            <Row id="clip" class="clip">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");

    assert_eq!(clip.border_box, Rect::new(240.0, 0.0, 200.0, 100.0));
    assert_eq!(child.clip_rect, Rect::new(240.0, 0.0, 80.0, 100.0));
    assert!(child.visible);
    assert_eq!(tree.hit_test(Point::new(300.0, 20.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(321.0, 20.0)), None);
    let list = tree.display_list();
    let fill = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if fill.rect == child.border_box => Some(fill),
        _ => None,
    }).unwrap();
    assert_eq!(fill.clip, Some(Clip::new(child.clip_rect)));
}
```

再在同一测试文件追加三个测试：

```rust
#[test]
fn separated_touching_zero_area_and_empty_viewport_have_deterministic_empty_clips() {
    let separated = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .spacer { width: 120px; height: 10px; flex-shrink: 0; }
        .inner { width: 50px; height: 50px; overflow: hidden; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel class="spacer" />
                <Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &separated, RenderTarget::new(320, 200));
    assert_eq!(node_by_id(&tree, "inner").clip_rect, Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(node_by_id(&tree, "leaf").clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!node_by_id(&tree, "leaf").visible);
    assert_clips_safe(&tree);

    let touching = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .spacer { width: 100px; height: 10px; flex-shrink: 0; }
        .inner { width: 50px; height: 50px; overflow: hidden; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let touching_tree = compute_layout(&view_node, &touching, RenderTarget::new(320, 200));
    assert_eq!(node_by_id(&touching_tree, "leaf").clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));

    let zero_area = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .inner { width: 0px; height: 0px; overflow: hidden; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let zero_view: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row></Row></Row>
    };
    let zero_tree = compute_layout(&zero_view, &zero_area, RenderTarget::new(320, 200));
    assert_eq!(node_by_id(&zero_tree, "leaf").clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));

    let empty_tree = compute_layout(&view_node, &separated, RenderTarget::new(0, 100));
    assert!(empty_tree.nodes().iter().all(|node| node.clip_rect == Rect::new(0.0, 0.0, 0.0, 0.0)));
    assert!(empty_tree.nodes().iter().all(|node| !node.visible));
    assert_clips_safe(&empty_tree);
}
```

再追加布局不变性与盒模型近似测试，使用程序化样式构造 `make_sheet(overflow)`，其中 `.clip` 为 `width: 100, height: 100, padding: 20, border_width: 5, overflow`，`.child` 为 `width: 120, height: 100, flex_shrink: 0`：分别以 `Some(Overflow::Hidden)` 与 `Some(Overflow::Visible)` 布局同一视图，逐节点断言 `id`、`parent`、`children`、`source_path`、`border_box`、`content_box`、`stacking_order` 完全一致；隐藏版 `child.clip_rect == Rect::new(0.0, 0.0, 100.0, 100.0)`（不是内容盒 `(20,20,60,60)`，也不是按边框缩小的 `(5,5,90,90)`），`tree.hit_test(Point::new(98.0, 98.0)) == Some(child.id)`；重复执行两次 `compute_layout` 结果逐项相等且 `assert_clips_safe` 通过。

### Step 2：运行测试确认失败

```bash
cargo test -p rgui-lang --test layout_overflow_clipping
```

预期编译失败：`rgui_lang::Overflow` 尚未公开且 `NormalizedStyle` 无 `overflow`；同时现有 `clip_rect` 恒等于视口，所有隐藏祖先断言都会失败。

### Step 3：最小实现

在 `rgui-lang/src/layout.rs` 中完成以下精确修改：

1. 在 `NormalizedStyle` 中新增 `overflow: Overflow`，在 `NormalizedStyle::from_style` 中写 `overflow: style.overflow.unwrap_or(Overflow::Visible)`。
2. 新增纯函数：

```rust
fn normalize_clip_rect(rect: Rect) -> Rect {
    if rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width > 0.0
        && rect.height > 0.0
        && rect.right().is_finite()
        && rect.bottom().is_finite()
    {
        rect
    } else {
        Rect::new(0.0, 0.0, 0.0, 0.0)
    }
}

fn intersect_or_empty(first: Rect, second: Rect) -> Rect {
    normalize_clip_rect(first)
        .intersection(normalize_clip_rect(second))
        .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0))
}
```

3. 删除 `LayoutBuilder.viewport` 字段；`compute_layout` 仅保留 `let viewport = Rect::new(0.0, 0.0, target_width, target_height);`，以 `LayoutBuilder { sheet, nodes: Vec::new() }` 创建构建器，并在根 `build_node` 调用末尾传入 `viewport`。
4. 修改 `append_node` 签名为接收 `clip_rect: Rect`（由 `build_node` 传入），不再读取 `self.viewport`；节点写入 `clip_rect`，并将 `visible` 改为：

```rust
let visible = border_box.width > 0.0
    && border_box.height > 0.0
    && border_box.intersects(clip_rect)
    && content_box.width >= 0.0
    && content_box.height >= 0.0;
```

5. 修改 `build_node` 签名为在 `style: &Style` 后新增 `ancestor_clip: Rect`；在调用 `append_node` 前计算 `let clip_rect = normalize_clip_rect(ancestor_clip);`，并将 `clip_rect` 传给 `append_node`。
6. 在 `build_node` 取得 `norm` 后、递归子节点前计算：

```rust
let child_ancestor_clip = match norm.overflow {
    Overflow::Hidden => intersect_or_empty(clip_rect, border_box),
    Overflow::Visible => clip_rect,
};
```

7. 递归调用 `self.build_node(...)` 时在 `&child_style` 后追加传入 `child_ancestor_clip`。
8. 保持 `display_list` 与 `hit_test` 逻辑不变：两者继续只读取 `node.visible`、`node.clip_rect`、`node.border_box`，不重新遍历样式或祖先。

### Step 4：复跑布局与既有共享几何测试

```bash
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-lang --test layout_tree
cargo test -p rgui-lang --test hit_testing
cargo test -p rgui-lang --test layout_pipeline
```

**检查点：** 隐藏容器自身不裁剪；后代部分越界保留几何但绘制/命中受有效裁剪限制；完全越界后代保留布局关系但 `visible = false`；嵌套与视口逐层求交；空交集统一为 `(0,0,0,0)`；`padding`/`border_width` 不改变裁剪盒；仅切换 `overflow` 不改变布局几何、层级与层叠顺序。

## Task 4：缺省兼容与 CPU/GPU 裁剪一致性验证

**Files:**

- Modify: `rgui-lang/tests/layout_overflow_clipping.rs`
- Modify: `apps/rgui-vertical-slice/tests/vertical_slice.rs`

**Interfaces:**

- Consumes：Task 3 的 `LayoutTree` 裁剪结果、`display_list`、`hit_test` 与 CPU/GPU `RenderBackend::render`。
- Produces：缺省 `None` 与显式 `Visible` 的等价回归；隐藏裁剪显示列表在 CPU/GPU 上的一致像素验证。

### Step 1：增加缺省等价与后端测试

在 `rgui-lang/tests/layout_overflow_clipping.rs` 追加一个测试：构造同一套 `320 x 200` 视图与背景/边框场景，分别使用完全不写 `overflow` 的样式表与每个选择器都显式写 `overflow: visible` 的样式表，断言 `let implicit_tree = compute_layout(...); let explicit_tree = compute_layout(...); assert_eq!(implicit_tree, explicit_tree);`，`display_list()` 完全相等，并在若干视口内/边界点断言 `hit_test` 返回相同结果。

在 `apps/rgui-vertical-slice/tests/vertical_slice.rs` 追加 CPU/GPU 隐藏裁剪测试，使用现有依赖即可：

```rust
#[test]
fn clipped_layout_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 100px; height: 100px; padding: 10px; align-items: flex-start; background-color: #000000; }
        .clip { width: 60px; height: 60px; overflow: hidden; background-color: #ff0000; }
        .child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Panel id="child" class="child" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &styles, RenderTarget::new(100, 100));
    let list = tree.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(15, 15), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(80, 15), Some([0, 0, 0, 255]));
    assert_eq!(cpu.pixel(15, 50), Some([255, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU clipped layout: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu.rgba8.iter().zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right)).max().unwrap_or(0);
    assert!(max_diff <= 3, "clipped layout max channel diff: {max_diff}");
}
```

### Step 2：运行测试确认覆盖

```bash
cargo test -p rgui-lang --test layout_overflow_clipping
cargo test -p rgui-vertical-slice --test vertical_slice
```

**检查点：** `None` 与显式 `Visible` 的布局树、裁剪、可见性、显示列表与命中完全一致；隐藏裁剪像素验证通过，GPU 不可用时保留既有显式跳过路径并仍完成 CPU 断言。

## Task 5：文档、ECC 审查、完整验证与门禁收尾

**Files:**

- Modify: `docs/layout-geometry.md`
- Modify: `docs/language-subset.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Add: `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-review.md`
- Add: `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-consistency.md`
- Modify: `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/tasks.md`

**Interfaces:**

- Consumes：Task 1-4 的实现、测试与真实运行结果。
- Produces：能力/限制一致的文档、ECC Rust 与安全审查记录、一致性复核、真实验证记录与更新后的任务清单。

### Step 1：更新能力与架构文档

- `docs/layout-geometry.md`：把“`clip_rect` 始终等于视口”改为有效裁剪语义；明确隐藏只裁剪后代、嵌套隐藏祖先逐层交集、`border_box` 近似、空交集归一化为 `(0,0,0,0)`、完全被裁节点保留几何但 `visible = false`，并说明滚动与分轴裁剪未实现。
- `docs/language-subset.md`：补充 `Overflow::{Visible, Hidden}`、`Style.overflow: Option<Overflow>`、缺省 `None`、`apply_over` 规则、`style!` 仅接受 `overflow: visible|hidden` 及所有编译期拒绝项；注明不引入运行期解析。
- `docs/architecture.md`：说明 `rgui-lang` 在布局建树阶段传播祖先有效裁剪，`LayoutTree` 是绘制与命中的唯一裁剪事实源，CPU/GPU 继续消费同一 `DisplayList`。
- `docs/framework-blueprint.md`：更新第 6.1、6.4 节，把“溢出裁剪基础”标记为已实现子集，并明确滚动偏移、滚动条、`overflow-x`/`overflow-y`、`auto|scroll|clip`、`clip-path`、遮罩、`z-index`/层叠上下文等仍是后续差距。
- `docs/verification.md`：只填写实际执行过的命令、退出状态与关键结果，不提前填写未运行证据。

### Step 2：执行 ECC Rust 代码审查与安全审查

在实现完成后按 `rust-patterns`、`rust-testing` 与 `security-review` 检查：

1. `Overflow` 公开 API、derive 与根模块重导出完整，所有新增公开无副作用方法有 `#[must_use]`（本轮预计不新增公开方法）。
2. `layout.rs` 的裁剪传播无递归重算、无重复事实源、无非有限数/负尺寸路径、无 panic 分支；`display_list` 与 `hit_test` 不读取样式或祖先。
3. `rgui-macros/src/css.rs` 白名单严格、错误路径无运行期解析、无宏注入与未转义输入；非法值与分轴属性全部编译失败。
4. 保持 `unsafe_code = "deny"`，无新 crate、无新依赖、无 DAG 反向边、无 `unwrap` 用于不可信输入。
5. 将审查范围、发现与处理结果写入 `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-review.md`；任何阻塞发现必须修复并复跑相关验证后再继续。

### Step 3：运行完整质量门禁

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p rgui-workspace-checks
cargo run -p rgui-vertical-slice -- --backend both
cargo run -p rgui-vertical-slice --example layout_viewports
openspec validate layout-overflow-clipping-foundation --strict --no-interactive
git diff --check
cargo metadata --no-deps --format-version 1
```

将每条命令的真实退出状态与关键输出摘要写入 `docs/verification.md`。若 `cargo fmt --check` 报格式问题，最多迭代三次修复后再复跑；不得忽略 workspace 源码错误。第三方依赖 `block v0.1.6` 提示按用户指令忽略，不修改依赖链。

### Step 4：一致性复核与任务清单

在 `docs/superpowers/reviews/2026-12-29-layout-overflow-clipping-foundation-consistency.md` 逐项核对：

- 批准规格中的每条 Requirement/Scenario 都有对应实现与测试证据。
- `proposal.md`、`design.md`、`spec.md` 未被修改，能力边界与非目标表述一致。
- 实际验证命令均已运行，文档中的命令与数字与真实输出一致。
- `LayoutTree` 仍是绘制、命中的唯一真值源，CPU/GPU 结果一致。
- `docs/framework-blueprint.md`、语言、布局几何、架构与验证文档没有把局部溢出裁剪夸大为完整 CSS overflow 或滚动系统。

确认以上全部真实通过后，再更新 `openspec/changes/archive/2026-12-29-layout-overflow-clipping-foundation/tasks.md`，仅勾选已经完成并有证据的条目。随后通过交付门禁申请最终交付批准；未经 `delivery_approved` 或用户明确指令，不执行规格同步、归档、提交、分支或推送。

**检查点：** 格式、Clippy、workspace 测试、workspace 检查工具、垂直切片双后端、视口示例、OpenSpec 严格校验、差异检查与依赖元数据全部有真实结果；ECC/安全审查与一致性复核无未解决阻塞项；`tasks.md` 只勾选已验证条目。
