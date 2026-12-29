# 布局树、几何查询与命中测试基础实现计划

> **执行状态：已完成，等待交付确认。**

> **For agentic workers:** 必须使用 `superpowers:subagent-driven-development`（推荐）或 `superpowers:executing-plans` 按任务逐步实施。步骤使用复选框（`- [ ]`）跟踪。每个任务先写失败测试，再写最小实现并复跑验证；本仓库禁止在未获用户明确要求时执行 `git commit`、创建分支或推送。

**Goal / 目标：** 把当前一次性生成绘制命令的布局流程改造成“独立布局树真值 + 显示列表派生 + 基础几何查询 + 命中测试”的闭环，同时保持现有离屏渲染与架构不变。

**Architecture / 架构：** 在 `rgui-graphics-core` 中增加 `Point` 与安全的半开包含、正面积交集查询；在 `rgui-lang` 中以扁平节点表实现 `LayoutTree`，由 `compute_layout` 统一完成样式解析与几何计算，`LayoutTree::display_list` 和 `LayoutTree::hit_test` 只消费该树，`build_display_list` 保留为兼容包装。本轮不拆新 crate，不修改组件、CPU/GPU 后端或依赖拓扑。

**Tech Stack / 技术栈：** Rust 2021、MSRV 1.85、Cargo workspace、现有 `rgui-graphics-core` / `rgui-lang` 包；无新增依赖、无 `unsafe`、无运行期动态解释器、JIT 或 GC。

**Spec / 规格：**

- `openspec/changes/layout-tree-hit-testing-foundation/proposal.md`
- `openspec/changes/layout-tree-hit-testing-foundation/design.md`
- `openspec/changes/layout-tree-hit-testing-foundation/specs/layout-tree-foundation/spec.md`
- `openspec/changes/layout-tree-hit-testing-foundation/tasks.md`
- `docs/framework-blueprint.md` 第 6.1 与 6.4 节

## Global Constraints

- 仅实施已批准的“布局树、几何查询与命中测试基础”范围；不加入 margin、百分比、`min/max`、宽高比、完整 flex/grid、定位、`overflow`、滚动、`z-index`、RTL、DPI、文本测量、增量布局、窗口、输入路由、焦点、IME 或无障碍桥接。
- 保持 `unsafe_code = "deny"`；不得新增或间接引入运行期 HTML/CSS/JS 解析器、脚本引擎、JIT、tracing GC 或外部 VM。
- 不新增 workspace package，不修改组件依赖集合，不产生反向依赖或环。
- `rgui-graphics-core` 不依赖 `rgui-lang` 或任何上层、具体后端。
- 修改 Rust 源码前必须加载 ECC 的 `rust-patterns` 与 `rust-testing`；实现完成后加载并使用 `security-review` 与 Rust 专项审查，所有发现关闭后记录审查报告。
- 所有新增公开构造与无副作用查询方法必须加 `#[must_use]`。
- 所有文档、计划、审查和验证记录使用简体中文。
- 实现阶段不得修改或伪造 `.codex/delivery-state.json` 中的证据与审批；证据只能通过 Delivery Conductor 脚本记录。
- 计划获批前不得修改 `openspec/`、`docs/plans/`、`docs/superpowers/plans/`、`artifacts/design/` 之外的路径。
- 不得自行 `git commit`、创建分支、推送、发布或提前归档 OpenSpec；交付确认后再按 Delivery Conductor 流程归档。

## File Structure

| 路径 | 责任 |
|---|---|
| `rgui-graphics-core/src/geometry.rs` | 增加 `Point`、`Rect::contains`、`Rect::intersection`，让 `Rect::intersects` 复用正面积交集语义 |
| `rgui-graphics-core/src/lib.rs` | 公开导出 `Point` |
| `rgui-graphics-core/tests/geometry.rs` | 验证半开包含、正面积交集与非法几何值 |
| `rgui-lang/src/layout.rs` | 实现布局树模型、`compute_layout`、数值归一化、显示列表派生、兼容包装、命中测试及重叠兄弟节点单元测试 |
| `rgui-lang/src/lib.rs` | 公开导出 `compute_layout`、`LayoutTree`、`LayoutNode`、`LayoutNodeId` |
| `rgui-lang/tests/layout_tree.rs` | 验证布局树结构、来源路径、盒模型、确定性与非法/极端数值 |
| `rgui-lang/tests/layout_pipeline.rs` | 验证两步流程与兼容包装一致、视口裁剪与不可见节点绘制抑制 |
| `rgui-lang/tests/hit_testing.rs` | 验证父子/兄弟优先级、透明节点、半开边界、裁剪与非有限查询点 |
| `docs/layout-geometry.md` | 提供布局与几何查询公开契约、限制、示例和错误/归一化语义 |
| `docs/architecture.md` | 回写几何类型、布局树与显示列表的分层关系 |
| `docs/framework-blueprint.md` | 更新第 2.2、6.1、6.4、10 节的成熟度、剩余差距与证据链接，不宣称完整布局已实现 |
| `docs/verification.md` | 追加本轮实际执行的命令、退出码、测试数量与结果 |
| `docs/superpowers/reviews/2026-12-29-layout-tree-foundation-review.md` | 保存 ECC Rust 审查与安全审查结论、发现和关闭证据 |
| `openspec/changes/layout-tree-hit-testing-foundation/tasks.md` | 仅在实际验证通过后勾选已完成条目 |

## Public Interfaces

本计划最终形成以下公开契约，后续任务必须保持名称与类型一致：

```rust
// rgui-graphics-core
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self;

    #[must_use]
    pub fn is_finite(self) -> bool;
}

impl Rect {
    #[must_use]
    pub fn contains(self, point: Point) -> bool;

    #[must_use]
    pub fn intersection(self, other: Self) -> Option<Self>;

    #[must_use]
    pub fn intersects(self, other: Self) -> bool;
}

// rgui-lang
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutNodeId(u32);

impl LayoutNodeId {
    #[must_use]
    pub const fn index(self) -> usize;
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNode {
    pub id: LayoutNodeId,
    pub parent: Option<LayoutNodeId>,
    pub children: Vec<LayoutNodeId>,
    pub tag: Tag,
    pub source_id: Option<String>,
    pub source_path: Vec<usize>,
    pub border_box: Rect,
    pub content_box: Rect,
    pub clip_rect: Rect,
    pub visible: bool,
    pub stacking_order: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTree {
    target: RenderTarget,
    root: LayoutNodeId,
    nodes: Vec<LayoutNode>,
}

impl LayoutTree {
    #[must_use]
    pub fn target(&self) -> RenderTarget;

    #[must_use]
    pub fn root(&self) -> LayoutNodeId;

    #[must_use]
    pub fn nodes(&self) -> &[LayoutNode];

    #[must_use]
    pub fn node(&self, id: LayoutNodeId) -> Option<&LayoutNode>;

    #[must_use]
    pub fn parent(&self, id: LayoutNodeId) -> Option<LayoutNodeId>;

    #[must_use]
    pub fn children(&self, id: LayoutNodeId) -> Option<&[LayoutNodeId]>;

    #[must_use]
    pub fn display_list(&self) -> DisplayList;

    #[must_use]
    pub fn hit_test(&self, point: Point) -> Option<LayoutNodeId>;
}

#[must_use]
pub fn compute_layout<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> LayoutTree;

#[must_use]
pub fn build_display_list<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> DisplayList;
```

---

### Task 1: 核心几何 `Point`、半开包含与正面积交集

**Files:**
- Modify: `rgui-graphics-core/src/geometry.rs`
- Modify: `rgui-graphics-core/src/lib.rs`
- Test: `rgui-graphics-core/tests/geometry.rs`

**Interfaces:**
- Consumes: 现有 `rgui-graphics-core::Rect`。
- Produces: `Point::new`、`Point::is_finite`、`Rect::contains(Point)`、`Rect::intersection(Rect)`、`Rect::intersects(Rect)`；`rgui_graphics_core::Point` 公开导出。

- [x] **Step 1: 写失败测试**

创建 `rgui-graphics-core/tests/geometry.rs`：

```rust
use rgui_graphics_core::{Point, Rect};

#[test]
fn rect_contains_uses_left_top_inclusive_right_bottom_exclusive_bounds() {
    let rect = Rect::new(10.0, 20.0, 30.0, 40.0);

    assert!(rect.contains(Point::new(10.0, 20.0)));
    assert!(rect.contains(Point::new(39.5, 59.5)));
    assert!(!rect.contains(Point::new(40.0, 20.0)));
    assert!(!rect.contains(Point::new(10.0, 60.0)));
    assert!(!rect.contains(Point::new(9.5, 20.0)));
    assert!(!rect.contains(Point::new(10.0, 19.5)));
}

#[test]
fn rect_intersection_requires_positive_area() {
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);

    assert_eq!(
        rect.intersection(Rect::new(5.0, 6.0, 10.0, 10.0)),
        Some(Rect::new(5.0, 6.0, 5.0, 4.0))
    );
    assert_eq!(rect.intersection(Rect::new(10.0, 0.0, 5.0, 5.0)), None);
    assert_eq!(rect.intersection(Rect::new(10.0, 10.0, 5.0, 5.0)), None);
    assert_eq!(rect.intersection(Rect::new(2.0, 2.0, 0.0, 5.0)), None);
    assert!(!rect.intersects(Rect::new(10.0, 0.0, 5.0, 5.0)));
}

#[test]
fn geometry_queries_reject_non_finite_and_overflowing_inputs() {
    let rect = Rect::new(0.0, 0.0, 20.0, 20.0);

    assert!(!rect.contains(Point::new(f32::NAN, 1.0)));
    assert!(!rect.contains(Point::new(1.0, f32::INFINITY)));
    assert!(!Rect::new(0.0, 0.0, f32::NAN, 20.0).contains(Point::new(1.0, 1.0)));
    assert!(!Rect::new(0.0, 0.0, -1.0, 20.0).contains(Point::new(1.0, 1.0)));
    assert_eq!(rect.intersection(Rect::new(1.0, 1.0, f32::INFINITY, 1.0)), None);
    assert_eq!(rect.intersection(Rect::new(1.0, 1.0, -2.0, 5.0)), None);
    assert_eq!(
        Rect::new(f32::MAX, 0.0, f32::MAX, 10.0).intersection(rect),
        None
    );
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-graphics-core --test geometry`

Expected: 编译失败，提示 `Point` 未导出以及 `Rect::contains`、`Rect::intersection` 不存在。

- [x] **Step 3: 写最小实现**

在 `rgui-graphics-core/src/geometry.rs` 顶部增加 `Point`：

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}
```

在 `Rect` 实现中增加私有判定和两个查询，并把 `intersects` 改为复用交集语义：

```rust
impl Rect {
    #[must_use]
    pub fn contains(self, point: Point) -> bool {
        if !point.is_finite() || !has_positive_finite_bounds(self) {
            return false;
        }
        point.x >= self.x
            && point.x < self.right()
            && point.y >= self.y
            && point.y < self.bottom()
    }

    #[must_use]
    pub fn intersection(self, other: Self) -> Option<Self> {
        if !has_positive_finite_bounds(self) || !has_positive_finite_bounds(other) {
            return None;
        }
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self.right().min(other.right());
        let bottom = self.bottom().min(other.bottom());
        if right > left && bottom > top {
            Some(Self::new(left, top, right - left, bottom - top))
        } else {
            None
        }
    }

    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.intersection(other).is_some()
    }
}

fn has_positive_finite_bounds(rect: Rect) -> bool {
    rect.x.is_finite()
        && rect.y.is_finite()
        && rect.width.is_finite()
        && rect.height.is_finite()
        && rect.width > 0.0
        && rect.height > 0.0
        && rect.right().is_finite()
        && rect.bottom().is_finite()
}
```

在 `rgui-graphics-core/src/lib.rs` 的 geometry 导出改为：

```rust
pub use geometry::{Clip, Point, Rect, RenderTarget, Size};
```

- [x] **Step 4: 运行核心测试与格式检查**

Run: `cargo test -p rgui-graphics-core`

Expected: 全通过，包括新增 3 个几何测试。

Run: `cargo fmt --all -- --check`

Expected: 退出码 `0`。

- [x] **Step 5: 验证检查点**

检查 `rgui-graphics-core/Cargo.toml` 无新增依赖，确认 `rgui-graphics-core` 仍未依赖 `rgui-lang`、CPU 或 GPU 后端。此步骤不提交 Git。

---

### Task 2: 独立布局树模型与当前盒模型几何

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Modify: `rgui-lang/src/lib.rs`
- Test: `rgui-lang/tests/layout_tree.rs`

**Interfaces:**
- Consumes: Task 1 的 `Rect` 查询、现有 `ViewNode<M>`、`StyleSheet`、`Style`、`Tag`、`FlexDirection`、`RenderTarget`。
- Produces: `LayoutNodeId`、`LayoutNode`、`LayoutTree`、`compute_layout`；`rgui_lang::{compute_layout, LayoutNode, LayoutNodeId, LayoutTree}` 公开导出。

- [x] **Step 1: 写失败测试**

创建 `rgui-lang/tests/layout_tree.rs`：

```rust
use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag,
    ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

fn node_at_path<M>(root: &ViewNode<M>, path: &[usize]) -> &ViewNode<M> {
    path.iter()
        .fold(root, |current, index| &current.children[*index])
}

#[test]
fn column_layout_exposes_border_content_and_clip_geometry() {
    let sheet = style! { "
        .root { padding: 16px; background-color: #0f172a; }
        .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
        .value { height: 24px; background-color: #e5e7eb; }
        .action { width: 180px; height: 44px; background-color: #2563eb; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="panel">
                <Label class="value" label="Count: 0" />
                <Button class="action" label="Increment" />
            </Panel>
        </Column>
    };

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);
    assert_eq!(tree.target(), RenderTarget::new(320, 200));
    assert_eq!(tree.root(), tree.nodes()[0].id);
    assert_eq!(tree.nodes().len(), 4);

    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.parent, None);
    assert_eq!(root.children.len(), 1);
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_eq!(root.content_box, Rect::new(16.0, 16.0, 288.0, 168.0));
    assert_eq!(root.clip_rect, viewport);
    assert!(root.visible);
    assert_eq!(root.stacking_order, 0);

    let panel = tree.nodes().iter().find(|node| node.source_path == vec![0]).unwrap();
    assert_eq!(panel.parent, Some(root.id));
    assert_eq!(panel.children.len(), 2);
    assert_eq!(panel.tag, Tag::Panel);
    assert_eq!(panel.border_box, Rect::new(16.0, 16.0, 288.0, 168.0));
    assert_eq!(panel.content_box, Rect::new(32.0, 32.0, 256.0, 136.0));
    assert_eq!(panel.stacking_order, 1);
    assert_eq!(tree.parent(panel.id), Some(root.id));
    assert_eq!(tree.children(root.id), Some(root.children.as_slice()));

    let label = tree.nodes().iter().find(|node| node.source_path == vec![0, 0]).unwrap();
    assert_eq!(label.parent, Some(panel.id));
    assert_eq!(label.border_box, Rect::new(32.0, 32.0, 256.0, 24.0));
    assert_eq!(label.content_box, label.border_box);
    assert_eq!(label.stacking_order, 2);

    let button = tree.nodes().iter().find(|node| node.source_path == vec![0, 1]).unwrap();
    assert_eq!(button.parent, Some(panel.id));
    assert_eq!(button.border_box, Rect::new(32.0, 68.0, 180.0, 44.0));
    assert_eq!(button.content_box, button.border_box);
    assert_eq!(button.stacking_order, 3);
    assert!(tree.children(button.id).is_some_and(|children| children.is_empty()));
}

#[test]
fn row_layout_uses_content_box_and_ignores_border_width_for_geometry() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                padding: Some(10.0),
                gap: Some(10.0),
                border_width: Some(5.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("first".to_owned())],
            Style {
                width: Some(50.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("second".to_owned())],
            Style {
                width: Some(50.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .id("root")
        .extend_child(vec![
            ViewNode::new(Tag::Column).id("first"),
            ViewNode::new(Tag::Column).id("second"),
        ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.source_id.as_deref(), Some("root"));
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 300.0, 100.0));
    assert_eq!(root.content_box, Rect::new(10.0, 10.0, 280.0, 80.0));

    let first = tree.nodes().iter().find(|node| node.source_id.as_deref() == Some("first")).unwrap();
    let second = tree.nodes().iter().find(|node| node.source_id.as_deref() == Some("second")).unwrap();
    assert_eq!(first.border_box, Rect::new(10.0, 10.0, 50.0, 80.0));
    assert_eq!(second.border_box, Rect::new(70.0, 10.0, 50.0, 80.0));
    assert_eq!(first.stacking_order, 1);
    assert_eq!(second.stacking_order, 2);
}

#[test]
fn layout_tree_is_deterministic_and_source_paths_resolve_duplicate_ids() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel)
        .id("duplicate")
        .extend_child(vec![
            ViewNode::new(Tag::Panel)
                .id("duplicate")
                .extend_child(ViewNode::new(Tag::Label).id("duplicate")),
            ViewNode::new(Tag::Button).id("duplicate"),
        ]);
    let sheet = StyleSheet::default();

    let first = compute_layout(&view_node, &sheet, RenderTarget::new(160, 120));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(160, 120));
    assert_eq!(first, second);
    assert_eq!(first.nodes().len(), 4);

    for (index, node) in first.nodes().iter().enumerate() {
        assert_eq!(node.id.index(), index);
        let source = node_at_path(&view_node, &node.source_path);
        assert_eq!(node.tag, source.tag);
        assert_eq!(node.source_id, source.id);
    }

    assert_eq!(first.nodes()[2].source_path, vec![0, 0]);
    assert_eq!(first.nodes()[3].source_path, vec![1]);
    assert_eq!(first.parent(first.nodes()[2].id), Some(first.nodes()[1].id));
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-lang --test layout_tree`

Expected: 编译失败，提示 `compute_layout`、`LayoutNodeId`、`LayoutTree` 等未定义。

- [x] **Step 3: 写最小实现**

在 `rgui-lang/src/layout.rs` 中增加公开模型、查询方法和 `compute_layout`。保留原 `build_display_list` 与 `layout_node` 直到 Task 4 切换，以免中间步骤破坏兼容入口：

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutNodeId(u32);

impl LayoutNodeId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNode {
    pub id: LayoutNodeId,
    pub parent: Option<LayoutNodeId>,
    pub children: Vec<LayoutNodeId>,
    pub tag: Tag,
    pub source_id: Option<String>,
    pub source_path: Vec<usize>,
    pub border_box: Rect,
    pub content_box: Rect,
    pub clip_rect: Rect,
    pub visible: bool,
    pub stacking_order: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTree {
    target: RenderTarget,
    root: LayoutNodeId,
    nodes: Vec<LayoutNode>,
}

impl LayoutTree {
    #[must_use]
    pub fn target(&self) -> RenderTarget {
        self.target
    }

    #[must_use]
    pub fn root(&self) -> LayoutNodeId {
        self.root
    }

    #[must_use]
    pub fn nodes(&self) -> &[LayoutNode] {
        &self.nodes
    }

    #[must_use]
    pub fn node(&self, id: LayoutNodeId) -> Option<&LayoutNode> {
        self.nodes.get(id.index()).filter(|node| node.id == id)
    }

    #[must_use]
    pub fn parent(&self, id: LayoutNodeId) -> Option<LayoutNodeId> {
        self.node(id).and_then(|node| node.parent)
    }

    #[must_use]
    pub fn children(&self, id: LayoutNodeId) -> Option<&[LayoutNodeId]> {
        self.node(id).map(|node| node.children.as_slice())
    }
}

#[must_use]
pub fn compute_layout<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> LayoutTree {
    let root_style = resolve_style(root, sheet, &[]);
    let width = root_style.width.unwrap_or(target.size.width as f32);
    let height = root_style.height.unwrap_or(target.size.height as f32);
    let viewport = Rect::new(
        0.0,
        0.0,
        target.size.width as f32,
        target.size.height as f32,
    );
    let mut builder = LayoutBuilder {
        sheet,
        viewport,
        nodes: Vec::new(),
    };
    let root_id = builder.build_node(
        root,
        Rect::new(0.0, 0.0, width, height),
        None,
        Vec::new(),
        &[],
        &root_style,
    );
    LayoutTree {
        target,
        root: root_id,
        nodes: builder.nodes,
    }
}

struct LayoutBuilder<'a> {
    sheet: &'a StyleSheet,
    viewport: Rect,
    nodes: Vec<LayoutNode>,
}

impl LayoutBuilder<'_> {
    fn append_node<M>(
        &mut self,
        node: &ViewNode<M>,
        border_box: Rect,
        parent: Option<LayoutNodeId>,
        source_path: Vec<usize>,
        style: &Style,
    ) -> LayoutNodeId {
        let id = LayoutNodeId(u32::try_from(self.nodes.len()).unwrap_or(u32::MAX));
        let stacking_order = u32::try_from(self.nodes.len()).unwrap_or(u32::MAX);
        let content_box = compute_content_box(border_box, style.padding.unwrap_or(0.0));
        let visible = border_box.width > 0.0
            && border_box.height > 0.0
            && border_box.intersects(self.viewport);
        self.nodes.push(LayoutNode {
            id,
            parent,
            children: Vec::new(),
            tag: node.tag,
            source_id: node.id.clone(),
            source_path,
            border_box,
            content_box,
            clip_rect: self.viewport,
            visible,
            stacking_order,
        });
        id
    }

    fn build_node<M>(
        &mut self,
        node: &ViewNode<M>,
        border_box: Rect,
        parent: Option<LayoutNodeId>,
        source_path: Vec<usize>,
        ancestors: &[AncestorQuery<'_>],
        style: &Style,
    ) -> LayoutNodeId {
        let id = self.append_node(
            node,
            border_box,
            parent,
            source_path.clone(),
            style,
        );
        if node.children.is_empty() {
            return id;
        }

        let content = self.nodes[id.index()].content_box;
        let gap = style.gap.unwrap_or(0.0);
        let direction = style
            .flex_direction
            .unwrap_or_else(|| node.tag.default_flex_direction());
        let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
        let mut child_ancestors = ancestors.to_vec();
        child_ancestors.push(AncestorQuery {
            tag: node.tag,
            id: node.id.as_deref(),
            classes: &classes,
        });

        let mut cursor_x = content.x;
        let mut cursor_y = content.y;
        let child_count = node.children.len();
        let mut child_ids = Vec::with_capacity(child_count);
        for (index, child) in node.children.iter().enumerate() {
            let child_style = resolve_style(child, self.sheet, &child_ancestors);
            let child_rect = match direction {
                FlexDirection::Column => {
                    let width = child_style.width.unwrap_or(content.width);
                    let height = child_style.height.unwrap_or_else(|| {
                        intrinsic_size(
                            child,
                            &child_style,
                            self.sheet,
                            &child_ancestors,
                            Axis::Height,
                        )
                    });
                    let rect = Rect::new(cursor_x, cursor_y, width, height);
                    cursor_y += height;
                    rect
                }
                FlexDirection::Row => {
                    let width = child_style.width.unwrap_or_else(|| {
                        intrinsic_size(
                            child,
                            &child_style,
                            self.sheet,
                            &child_ancestors,
                            Axis::Width,
                        )
                    });
                    let height = child_style.height.unwrap_or(content.height);
                    let rect = Rect::new(cursor_x, cursor_y, width, height);
                    cursor_x += width;
                    rect
                }
            };
            if index + 1 < child_count {
                match direction {
                    FlexDirection::Column => cursor_y += gap,
                    FlexDirection::Row => cursor_x += gap,
                }
            }
            let mut child_path = source_path.clone();
            child_path.push(index);
            let child_id = self.build_node(
                child,
                child_rect,
                Some(id),
                child_path,
                &child_ancestors,
                &child_style,
            );
            child_ids.push(child_id);
        }
        self.nodes[id.index()].children = child_ids;
        id
    }
}

fn compute_content_box(border_box: Rect, padding: f32) -> Rect {
    Rect::new(
        border_box.x + padding,
        border_box.y + padding,
        border_box.width - padding * 2.0,
        border_box.height - padding * 2.0,
    )
}
```

把 `rgui-lang/src/lib.rs` 的布局导出改为：

```rust
pub use layout::{
    build_display_list, compute_layout, LayoutNode, LayoutNodeId, LayoutTree,
};
```

- [x] **Step 4: 运行布局树测试**

Run: `cargo test -p rgui-lang --test layout_tree`

Expected: 3 个测试全部通过。

Run: `cargo fmt --all -- --check`

Expected: 退出码 `0`。

- [x] **Step 5: 验证检查点**

确认原有 `rgui-lang/tests/layout.rs` 仍通过：`cargo test -p rgui-lang --test layout`。确认 `build_display_list` 签名与调用方未变化。此步骤不提交 Git。

---

### Task 3: padding 钳制、非法长度归一化与有限值运算

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Test: `rgui-lang/tests/layout_tree.rs`

**Interfaces:**
- Consumes: Task 2 的 `LayoutTree` 与 `compute_layout`。
- Produces: 所有长度贡献统一经过 `normalize_length`；所有累加/乘法经过有限值钳制；`content_box` 始终位于 `border_box` 内且宽高非负。

- [x] **Step 1: 写失败测试**

在 `rgui-lang/tests/layout_tree.rs` 末尾追加以下测试，并补充 `Color` 以外的必要类型已在文件中可用：

```rust
#[test]
fn excessive_padding_clamps_content_box_inside_border_box() {
    let sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            width: Some(20.0),
            height: Some(10.0),
            padding: Some(50.0),
            ..Style::default()
        },
    )]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 20.0, 10.0));
    assert_eq!(root.content_box.width, 0.0);
    assert_eq!(root.content_box.height, 0.0);
    assert!(root.content_box.x >= root.border_box.x);
    assert!(root.content_box.y >= root.border_box.y);
    assert!(root.content_box.right() <= root.border_box.right());
    assert!(root.content_box.bottom() <= root.border_box.bottom());
}

#[test]
fn non_finite_and_negative_lengths_normalize_to_zero() {
    let sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            width: Some(f32::NAN),
            height: Some(f32::INFINITY),
            padding: Some(-12.0),
            gap: Some(f32::NAN),
            ..Style::default()
        },
    )]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(root.content_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!root.visible);
}

#[test]
fn invalid_child_sizes_and_gap_do_not_produce_negative_geometry() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                padding: Some(f32::NAN),
                gap: Some(-5.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Class("invalid".to_owned())],
            Style {
                width: Some(-5.0),
                height: Some(f32::NAN),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Class("valid".to_owned())],
            Style {
                width: Some(40.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Label).class_str("invalid"),
        ViewNode::new(Tag::Label).class_str("valid"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite());
            assert!(rect.y.is_finite());
            assert!(rect.width.is_finite());
            assert!(rect.height.is_finite());
            assert!(rect.width >= 0.0);
            assert!(rect.height >= 0.0);
        }
    }
    let invalid = tree.nodes()[1];
    let valid = tree.nodes()[2];
    assert_eq!(invalid.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(valid.border_box, Rect::new(0.0, 0.0, 40.0, 80.0));
}

#[test]
fn extreme_finite_lengths_remain_finite_without_panicking() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Column)],
            Style {
                width: Some(320.0),
                height: Some(200.0),
                padding: Some(f32::MAX),
                gap: Some(f32::MAX),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Class("child".to_owned())],
            Style {
                width: Some(f32::MAX),
                height: Some(f32::MAX),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column).extend_child(vec![
        ViewNode::new(Tag::Label).class_str("child"),
        ViewNode::new(Tag::Label).class_str("child"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite());
            assert!(rect.y.is_finite());
            assert!(rect.width.is_finite());
            assert!(rect.height.is_finite());
            assert!(rect.width >= 0.0);
            assert!(rect.height >= 0.0);
            assert!(rect.right().is_finite());
            assert!(rect.bottom().is_finite());
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-lang --test layout_tree`

Expected: 新增测试失败：过量 padding 产生负尺寸，非有限/负值传播，极大值可能出现无穷右/下边界。

- [x] **Step 3: 写最小实现**

在 `rgui-lang/src/layout.rs` 增加常量与有限值辅助函数：

```rust
const MAX_LAYOUT_EXTENT: f32 = f32::MAX / 4.0;

fn normalize_length(value: f32) -> f32 {
    if value.is_finite() && value >= 0.0 {
        value.min(MAX_LAYOUT_EXTENT)
    } else {
        0.0
    }
}

fn normalized_length(value: Option<f32>) -> f32 {
    value.map_or(0.0, normalize_length)
}

fn length_or(value: Option<f32>, fallback: f32) -> f32 {
    value.map_or(fallback, normalize_length)
}

fn clamped_add(left: f32, right: f32) -> f32 {
    let sum = f64::from(left) + f64::from(right);
    sum.clamp(0.0, f64::from(MAX_LAYOUT_EXTENT)) as f32
}

fn clamped_mul(left: f32, count: usize) -> f32 {
    let product = f64::from(left) * count as f64;
    product.clamp(0.0, f64::from(MAX_LAYOUT_EXTENT)) as f32
}

fn clamped_content_box(border_box: Rect, padding: f32) -> Rect {
    let padding = f64::from(normalize_length(padding));
    let border_left = f64::from(border_box.x);
    let border_top = f64::from(border_box.y);
    let border_right = f64::from(border_box.right());
    let border_bottom = f64::from(border_box.bottom());
    let left = (border_left + padding).min(border_right);
    let top = (border_top + padding).min(border_bottom);
    let right = (border_right - padding).max(left);
    let bottom = (border_bottom - padding).max(top);
    Rect::new(
        left as f32,
        top as f32,
        (right - left).max(0.0) as f32,
        (bottom - top).max(0.0) as f32,
    )
}
```

把 `compute_layout` 中根尺寸改为区分 `None` 与非法 `Some`：

```rust
let width = root_style
    .width
    .map_or(target.size.width as f32, normalize_length);
let height = root_style
    .height
    .map_or(target.size.height as f32, normalize_length);
```

在 `LayoutBuilder::append_node` 中把内容盒和内联尺寸读取替换为：

```rust
let content_box = clamped_content_box(border_box, style.padding.unwrap_or(0.0));
let visible = border_box.width > 0.0
    && border_box.height > 0.0
    && border_box.intersects(self.viewport)
    && content_box.width >= 0.0
    && content_box.height >= 0.0;
```

在 `LayoutBuilder::build_node` 中把 `padding`、`gap` 和子节点尺寸/游标运算替换为：

```rust
let gap = normalized_length(style.gap);
let mut cursor_x = content.x;
let mut cursor_y = content.y;
let child_count = node.children.len();
let mut child_ids = Vec::with_capacity(child_count);
for (index, child) in node.children.iter().enumerate() {
    let child_style = resolve_style(child, self.sheet, &child_ancestors);
    let child_rect = match direction {
        FlexDirection::Column => {
            let width = length_or(child_style.width, content.width);
            let height = child_style.height.map_or_else(
                || {
                    intrinsic_size(
                        child,
                        &child_style,
                        self.sheet,
                        &child_ancestors,
                        Axis::Height,
                    )
                },
                normalize_length,
            );
            let rect = Rect::new(cursor_x, cursor_y, width, height);
            cursor_y = clamped_add(cursor_y, height);
            rect
        }
        FlexDirection::Row => {
            let width = child_style.width.map_or_else(
                || {
                    intrinsic_size(
                        child,
                        &child_style,
                        self.sheet,
                        &child_ancestors,
                        Axis::Width,
                    )
                },
                normalize_length,
            );
            let height = length_or(child_style.height, content.height);
            let rect = Rect::new(cursor_x, cursor_y, width, height);
            cursor_x = clamped_add(cursor_x, width);
            rect
        }
    };
    if index + 1 < child_count {
        match direction {
            FlexDirection::Column => cursor_y = clamped_add(cursor_y, gap),
            FlexDirection::Row => cursor_x = clamped_add(cursor_x, gap),
        }
    }
    let mut child_path = source_path.clone();
    child_path.push(index);
    let child_id = self.build_node(
        child,
        child_rect,
        Some(id),
        child_path,
        &child_ancestors,
        &child_style,
    );
    child_ids.push(child_id);
}
```

把 `intrinsic_size` 的尺寸、padding、gap 与累加替换为有限值运算：

```rust
fn intrinsic_size<M>(
    node: &ViewNode<M>,
    style: &Style,
    sheet: &StyleSheet,
    ancestors: &[AncestorQuery<'_>],
    axis: Axis,
) -> f32 {
    if let Some(size) = match axis {
        Axis::Width => style.width,
        Axis::Height => style.height,
    } {
        return normalize_length(size);
    }
    let padding = normalized_length(style.padding);
    let padding_total = clamped_add(padding, padding);
    if node.children.is_empty() {
        return padding_total;
    }

    let classes: Vec<&str> = node.classes.iter().map(String::as_str).collect();
    let mut child_ancestors = ancestors.to_vec();
    child_ancestors.push(AncestorQuery {
        tag: node.tag,
        id: node.id.as_deref(),
        classes: &classes,
    });
    let gap = normalized_length(style.gap);
    let gaps_total = clamped_mul(gap, node.children.len().saturating_sub(1));
    let direction = style
        .flex_direction
        .unwrap_or_else(|| node.tag.default_flex_direction());

    let content_size = match (axis, direction) {
        (Axis::Height, FlexDirection::Column) | (Axis::Width, FlexDirection::Row) => node
            .children
            .iter()
            .map(|child| {
                let child_style = resolve_style(child, sheet, &child_ancestors);
                intrinsic_size(child, &child_style, sheet, &child_ancestors, axis)
            })
            .fold(0.0_f32, clamped_add),
        (Axis::Height, FlexDirection::Row) | (Axis::Width, FlexDirection::Column) => node
            .children
            .iter()
            .map(|child| {
                let child_style = resolve_style(child, sheet, &child_ancestors);
                intrinsic_size(child, &child_style, sheet, &child_ancestors, axis)
            })
            .fold(0.0_f32, f32::max),
    };
    clamped_add(padding_total, clamped_add(content_size, gaps_total))
}
```

在 Task 4 删除旧 `compute_content_box` 函数并统一使用 `clamped_content_box`；本任务先保持旧 `layout_node` 可编译，将其中的 padding/gap 也改为归一化值，避免中间路径出现非法算术。

- [x] **Step 4: 运行布局树测试**

Run: `cargo test -p rgui-lang --test layout_tree`

Expected: 原有 3 个与新增 4 个测试全部通过。

- [x] **Step 5: 验证检查点**

Run: `cargo test -p rgui-lang --test layout`

Expected: 现有布局坐标测试通过。此步骤不提交 Git。

---

### Task 4: `LayoutTree::display_list`、视口裁剪与兼容包装

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Test: `rgui-lang/tests/layout_pipeline.rs`

**Interfaces:**
- Consumes: Task 2/3 的 `LayoutTree`、`LayoutNode`、`compute_layout`。
- Produces: `LayoutTree::display_list() -> DisplayList` 与兼容包装 `build_display_list(...) -> DisplayList`；每个可见节点的绘制命令携带 `Some(Clip::new(node.clip_rect))`。

- [x] **Step 1: 写失败测试**

创建 `rgui-lang/tests/layout_pipeline.rs`：

```rust
use rgui_graphics_core::{Clip, Color, DrawCommand, Rect, RenderTarget};
use rgui_lang::{
    build_display_list, compute_layout, style, view, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, Tag, ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

fn clip_of(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

#[test]
fn build_display_list_matches_compute_layout_then_display_list() {
    let sheet = style! { "
        .root { padding: 16px; background-color: #0f172a; }
        .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
        .value { height: 24px; background-color: #e5e7eb; }
        .action { width: 180px; height: 44px; background-color: #2563eb; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="panel">
                <Label class="value" label="Count: 0" />
                <Button class="action" label="Increment" />
            </Panel>
        </Column>
    };
    let target = RenderTarget::new(320, 200);

    let explicit = compute_layout(&view_node, &sheet, target).display_list();
    let compatible = build_display_list(&view_node, &sheet, target);
    assert_eq!(compatible, explicit);

    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);
    assert_eq!(explicit.commands.len(), 4);
    assert!(explicit
        .commands
        .iter()
        .all(|command| clip_of(command) == Some(Clip::new(viewport))));
}

#[test]
fn partially_visible_node_keeps_full_geometry_and_offscreen_node_is_not_drawn() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Class("spacer".to_owned())],
            Style {
                width: Some(90.0),
                height: Some(20.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("partial".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                background_color: Some(Color::rgb(255, 0, 0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("offscreen".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                background_color: Some(Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Column).class_str("spacer"),
        ViewNode::new(Tag::Label).id("partial"),
        ViewNode::new(Tag::Label).id("offscreen"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let viewport = Rect::new(0.0, 0.0, 100.0, 100.0);
    let partial = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("partial"))
        .unwrap();
    let offscreen = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("offscreen"))
        .unwrap();

    assert!(partial.visible);
    assert_eq!(partial.border_box, Rect::new(90.0, 0.0, 20.0, 20.0));
    assert_eq!(partial.clip_rect, viewport);
    assert!(!offscreen.visible);
    assert_eq!(offscreen.border_box, Rect::new(110.0, 0.0, 20.0, 20.0));
    assert_eq!(offscreen.clip_rect, viewport);

    let list = tree.display_list();
    assert_eq!(list.target, RenderTarget::new(100, 100));
    assert_eq!(list.commands.len(), 1);
    match &list.commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.rect, partial.border_box);
            assert_eq!(fill.color, Color::rgb(255, 0, 0));
            assert_eq!(fill.clip, Some(Clip::new(viewport)));
        }
        DrawCommand::StrokeRect(_) => panic!("expected fill command"),
    }
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-lang --test layout_pipeline`

Expected: 编译失败，提示 `LayoutTree` 没有 `display_list` 方法；兼容包装仍使用旧路径，裁剪为 `None`。

- [x] **Step 3: 写最小实现**

在 `rgui-lang/src/layout.rs` 中增加私有绘制属性快照并挂到 `LayoutNode`：

```rust
use rgui_graphics_core::{Clip, Color, DisplayList, Point, Rect, RenderTarget};

#[derive(Debug, Clone, PartialEq, Default)]
struct LayoutPaint {
    background_color: Option<Color>,
    border_color: Option<Color>,
    border_width: f32,
    border_radius: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutNode {
    pub id: LayoutNodeId,
    pub parent: Option<LayoutNodeId>,
    pub children: Vec<LayoutNodeId>,
    pub tag: Tag,
    pub source_id: Option<String>,
    pub source_path: Vec<usize>,
    pub border_box: Rect,
    pub content_box: Rect,
    pub clip_rect: Rect,
    pub visible: bool,
    pub stacking_order: u32,
    paint: LayoutPaint,
}
```

在 `append_node` 中保存已解析的绘制属性，确保边框宽度与圆角同样经过有限非负归一化：

```rust
let paint = LayoutPaint {
    background_color: style.background_color,
    border_color: style.border_color,
    border_width: normalized_length(style.border_width),
    border_radius: normalized_length(style.border_radius),
};
```

并在节点构造中加入 `paint`。在 `LayoutTree` 中实现：

```rust
impl LayoutTree {
    #[must_use]
    pub fn display_list(&self) -> DisplayList {
        let mut list = DisplayList::new(self.target, Color::TRANSPARENT);
        let mut ordered: Vec<&LayoutNode> = self.nodes.iter().collect();
        ordered.sort_by_key(|node| node.stacking_order);
        for node in ordered {
            if !node.visible {
                continue;
            }
            let clip = Some(Clip::new(node.clip_rect));
            if let Some(color) = node.paint.background_color {
                list.fill_rect(
                    node.border_box,
                    color,
                    node.paint.border_radius,
                    clip,
                );
            }
            if node.paint.border_width > 0.0 {
                if let Some(color) = node.paint.border_color {
                    list.stroke_rect(
                        node.border_box,
                        color,
                        node.paint.border_width,
                        node.paint.border_radius,
                        clip,
                    );
                }
            }
        }
        list
    }
}
```

把原 `build_display_list` 函数体替换为兼容包装，并删除旧的 `layout_node` 递归与旧 `compute_content_box`，避免出现第二套几何计算路径：

```rust
#[must_use]
pub fn build_display_list<M>(
    root: &ViewNode<M>,
    sheet: &StyleSheet,
    target: RenderTarget,
) -> DisplayList {
    compute_layout(root, sheet, target).display_list()
}
```

同时把 `rgui-lang/src/layout.rs` 顶部的 `use rgui_graphics_core::...` 更新为包含 `Clip`、`Color`、`DisplayList`、`Point`、`Rect`、`RenderTarget`。本任务中 `Point` 只会在 Task 5 的 `hit_test` 中实际使用；若此时尚未实现 `hit_test`，先只导入 Task 4 实际使用的 `Clip`、`Color`、`DisplayList`、`Rect`、`RenderTarget`，在 Task 5 再加入 `Point`。

- [x] **Step 4: 运行绘制派生与现有布局测试**

Run: `cargo test -p rgui-lang --test layout_pipeline`

Expected: 2 个新增测试全部通过。

Run: `cargo test -p rgui-lang --test layout`

Expected: 现有 320×200 嵌套面板测试通过，4 条填充命令的矩形与颜色保持不变。

- [x] **Step 5: 运行组件与垂直切片检查**

Run: `cargo test -p rgui-component-panel -p rgui-component-button -p rgui-component-counter-card`

Expected: 组件测试全部通过。

Run: `cargo test -p rgui-vertical-slice`

Expected: CPU 像素断言与 vertical slice 测试通过。

- [x] **Step 6: 验证检查点**

运行 `cargo fmt --all -- --check`，退出码必须为 `0`。确认 `build_display_list` 的公开签名未变化，且 `display_list` 不访问 `ViewNode` 或 `StyleSheet`。此步骤不提交 Git。

---

### Task 5: `hit_test` 层叠顺序、透明节点与半开边界

**Files:**
- Modify: `rgui-lang/src/layout.rs`
- Test: `rgui-lang/tests/hit_testing.rs`
- Unit test: `rgui-lang/src/layout.rs` 内 `#[cfg(test)] mod tests`

**Interfaces:**
- Consumes: Task 1 的 `Point` 与 `Rect::contains`，Task 4 的 `LayoutNode`/`LayoutPaint`/`LayoutTree`。
- Produces: `LayoutTree::hit_test(Point) -> Option<LayoutNodeId>`，按 `stacking_order` 降序检查可见节点并同时验证 `clip_rect` 与 `border_box`。

- [x] **Step 1: 写失败测试**

创建 `rgui-lang/tests/hit_testing.rs`：

```rust
use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag, ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

#[test]
fn hit_test_returns_visible_child_and_respects_half_open_bounds() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Panel)],
            Style {
                width: Some(100.0),
                height: Some(100.0),
                padding: Some(10.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("child".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel)
        .extend_child(ViewNode::new(Tag::Button).id("child"));

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    let child = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("child"))
        .unwrap();
    assert_eq!(child.border_box, Rect::new(10.0, 10.0, 20.0, 20.0));

    assert_eq!(tree.hit_test(Point::new(10.0, 10.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(29.9, 29.9)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(30.0, 10.0)), Some(root.id));
    assert_eq!(tree.hit_test(Point::new(0.0, 0.0)), Some(root.id));
    assert_eq!(tree.hit_test(Point::new(100.0, 10.0)), None);
    assert_eq!(tree.hit_test(Point::new(10.0, 100.0)), None);
    assert_eq!(tree.hit_test(Point::new(-0.1, 0.0)), None);
}

#[test]
fn hit_test_ignores_invisible_nodes_and_clips_to_viewport() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Class("spacer".to_owned())],
            Style {
                width: Some(90.0),
                height: Some(20.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("partial".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                background_color: Some(Color::rgb(255, 0, 0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("offscreen".to_owned())],
            Style {
                width: Some(20.0),
                height: Some(20.0),
                background_color: Some(Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Column).class_str("spacer"),
        ViewNode::new(Tag::Label).id("partial"),
        ViewNode::new(Tag::Label).id("offscreen"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let root = tree.node(tree.root()).unwrap();
    let partial = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("partial"))
        .unwrap();
    let offscreen = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("offscreen"))
        .unwrap();

    assert_eq!(tree.hit_test(Point::new(95.0, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(99.9, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(100.0, 5.0)), None);
    assert_eq!(tree.hit_test(Point::new(110.0, 5.0)), None);
    assert_eq!(tree.hit_test(Point::new(50.0, 50.0)), Some(root.id));
    assert!(!offscreen.visible);
}

#[test]
fn hit_test_geometry_matches_generated_draw_command() {
    let sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Panel)],
        Style {
            width: Some(100.0),
            height: Some(100.0),
            background_color: Some(Color::rgb(10, 20, 30)),
            ..Style::default()
        },
    )]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let hit = tree.hit_test(Point::new(5.0, 5.0)).unwrap();
    let node = tree.node(hit).unwrap();
    let list = tree.display_list();
    let DrawCommand::FillRect(fill) = &list.commands[0] else {
        panic!("expected fill command");
    };
    assert_eq!(fill.rect, node.border_box);
    assert_eq!(fill.clip, Some(Clip::new(node.clip_rect)));
}

#[test]
fn hit_test_rejects_non_finite_points() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel);
    let tree = compute_layout(
        &view_node,
        &StyleSheet::default(),
        RenderTarget::new(100, 100),
    );
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 1.0)), None);
    assert_eq!(tree.hit_test(Point::new(1.0, f32::INFINITY)), None);
    assert_eq!(tree.hit_test(Point::new(f32::NEG_INFINITY, 1.0)), None);
}
```

同时在 `rgui-lang/src/layout.rs` 底部增加直接构造重叠兄弟节点的单元测试：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_node(
        id: u32,
        parent: Option<LayoutNodeId>,
        border_box: Rect,
        stacking_order: u32,
        visible: bool,
    ) -> LayoutNode {
        LayoutNode {
            id: LayoutNodeId(id),
            parent,
            children: Vec::new(),
            tag: Tag::Panel,
            source_id: None,
            source_path: Vec::new(),
            border_box,
            content_box: border_box,
            clip_rect: Rect::new(0.0, 0.0, 100.0, 100.0),
            visible,
            stacking_order,
            paint: LayoutPaint::default(),
        }
    }

    fn synthetic_tree() -> LayoutTree {
        let root_id = LayoutNodeId(0);
        let first_id = LayoutNodeId(1);
        let second_id = LayoutNodeId(2);
        let mut root = synthetic_node(0, None, Rect::new(0.0, 0.0, 100.0, 100.0), 0, true);
        root.children = vec![first_id, second_id];
        LayoutTree {
            target: RenderTarget::new(100, 100),
            root: root_id,
            nodes: vec![
                root,
                synthetic_node(1, Some(root_id), Rect::new(0.0, 0.0, 50.0, 50.0), 1, true),
                synthetic_node(2, Some(root_id), Rect::new(20.0, 20.0, 50.0, 50.0), 2, true),
            ],
        }
    }

    #[test]
    fn hit_test_prefers_later_overlapping_sibling() {
        let tree = synthetic_tree();
        assert_eq!(tree.hit_test(Point::new(25.0, 25.0)), Some(LayoutNodeId(2)));
        assert_eq!(tree.hit_test(Point::new(5.0, 5.0)), Some(LayoutNodeId(1)));
        assert_eq!(tree.hit_test(Point::new(99.9, 99.9)), Some(LayoutNodeId(0)));
    }

    #[test]
    fn hit_test_skips_invisible_layer_and_keeps_transparent_node_hittable() {
        let mut tree = synthetic_tree();
        tree.nodes[2].visible = false;
        assert_eq!(tree.hit_test(Point::new(25.0, 25.0)), Some(LayoutNodeId(1)));
        tree.nodes[1].visible = false;
        assert_eq!(tree.hit_test(Point::new(5.0, 5.0)), Some(LayoutNodeId(0)));
    }
}
```

- [x] **Step 2: 运行测试确认失败**

Run: `cargo test -p rgui-lang --test hit_testing`

Expected: 编译失败，提示 `LayoutTree` 没有 `hit_test` 方法。

- [x] **Step 3: 写最小实现**

更新 `rgui-lang/src/layout.rs` 的几何导入为 `Point` 同时存在，并在 `LayoutTree` 中实现：

```rust
#[must_use]
pub fn hit_test(&self, point: Point) -> Option<LayoutNodeId> {
    if !point.is_finite() {
        return None;
    }
    let mut ordered: Vec<&LayoutNode> = self
        .nodes
        .iter()
        .filter(|node| node.visible)
        .collect();
    ordered.sort_by(|left, right| right.stacking_order.cmp(&left.stacking_order));
    ordered
        .into_iter()
        .find(|node| node.clip_rect.contains(point) && node.border_box.contains(point))
        .map(|node| node.id)
}
```

- [x] **Step 4: 运行命中与布局相关测试**

Run: `cargo test -p rgui-lang --test hit_testing`

Expected: 4 个集成测试全部通过。

Run: `cargo test -p rgui-lang --lib`

Expected: 合成树单元测试通过，重叠兄弟节点由 `stacking_order` 更大者获胜，不可见层被跳过，透明可见节点仍可命中。

Run: `cargo test -p rgui-lang`

Expected: 所有 `rgui-lang` 集成测试、单元测试与既有 trybuild 测试通过。

- [x] **Step 5: 验证检查点**

Run: `cargo fmt --all -- --check`

Expected: 退出码 `0`。此步骤不提交 Git。

---

### Task 6: 兼容性、文档、蓝图证据、审查与全量门禁

**Files:**
- Create: `docs/layout-geometry.md`
- Modify: `docs/architecture.md`
- Modify: `docs/framework-blueprint.md`
- Modify: `docs/verification.md`
- Create: `docs/superpowers/reviews/2026-12-29-layout-tree-foundation-review.md`
- Modify: `openspec/changes/layout-tree-hit-testing-foundation/tasks.md`

**Interfaces:**
- Consumes: Task 1–5 的全部公开 API、测试与验证结果。
- Produces: 可执行的布局/几何文档、更新后的框架蓝图、完整验证记录、ECC 审查报告、已勾选的 OpenSpec 任务。

- [x] **Step 1: 运行兼容性与依赖策略验证**

Run: `cargo test -p rgui-graphics-core`

Expected: 核心几何测试通过。

Run: `cargo test -p rgui-lang`

Expected: 布局树、绘制派生、命中测试及既有布局测试全部通过。

Run: `cargo test -p rgui-workspace-checks`

Expected: 依赖拓扑、运行期依赖禁令与 CPU/GPU 一致性测试通过；若 GPU 依环境显式返回可用性原因，按既有测试语义记录，不得伪称 GPU 已执行。

Run: `cargo test -p rgui-component-panel -p rgui-component-button -p rgui-component-counter-card`

Expected: 组件测试通过，依赖集合未变化。

Run: `cargo test -p rgui-vertical-slice`

Expected: 状态更新显示列表与 CPU/GPU 垂直切片测试通过。

- [x] **Step 2: 撰写布局与几何查询文档**

创建 `docs/layout-geometry.md`，必须包含以下完整内容：

1. 文档定位与限制声明：本轮是布局真值与命中基础闭环，不是完整布局系统。
2. 公开 API 表：`Point`、`Rect::contains`、`Rect::intersection`、`compute_layout`、`LayoutTree::display_list`、`LayoutTree::hit_test`、兼容包装 `build_display_list`。
3. 代码示例：使用 `compute_layout` 计算 `320x200` 场景，读取根和子节点 `border_box`/`content_box`/`clip_rect`，调用 `display_list` 与 `hit_test`。
4. 坐标与盒模型：原点左上、`border_box` 为布局与命中/绘制几何、`content_box` 仅按 `padding` 内缩、当前 `border_width` 只用于描边不缩小内容盒、行/列按 `content_box` 排列且 `gap` 只加在相邻子节点之间。
5. 裁剪与可见性：`clip_rect` 本轮恒等于视口；完全越界节点 `visible = false` 不生成命令不参与命中；部分越界节点保留完整 `border_box`，命令和命中共同使用视口裁剪。
6. 层叠与命中：父先于子、靠后兄弟更上层；命中按 `stacking_order` 降序，透明节点可命中，半开区间为 `[x, x + width) × [y, y + height)`，不支持事件冒泡或祖先回退。
7. 标识与确定性：`LayoutNodeId` 仅在单次 `LayoutTree` 内唯一且重复计算确定一致，不承诺重排后的跨修订身份；`source_path` 可从根定位视图节点，不要求 `id` 唯一。
8. 数值归一化：非有限或负的长度归零；会溢出的有限累加/乘法钳制到有限范围；所有布局矩形有限、宽高非负，内容盒不越出边框盒；查询遇到非有限或非法矩形安全返回 `false`/`None`。
9. 尚未支持清单：margin、百分比、`min/max`、宽高比、完整 flex/grid、换行、grow/shrink、对齐、绝对/固定/粘性定位、`overflow`、滚动视口与滚动范围、嵌套裁剪、`z-index` 与层叠上下文、RTL/逻辑属性、DPI/像素网格取整、文本测量与排版、图片固有尺寸、增量布局与失效传播、窗口/输入路由/焦点/IME/无障碍桥接。

- [x] **Step 3: 更新架构说明与框架蓝图**

修改 `docs/architecture.md`：

1. 在 `rgui-graphics-core` 职责行加入 `Point`，并把布局树描述加入 `rgui-lang` 的共享模型说明。
2. 在共享绘制契约之后新增“布局树与几何查询”小节，记录 `compute_layout` 一次计算、`LayoutTree::display_list` / `hit_test` 共用几何、`build_display_list` 兼容包装，以及当前视口裁剪和尚未支持的完整布局能力。
3. 保持依赖图与组件规则不变，不新增 crate 或依赖。

修改 `docs/framework-blueprint.md`：

1. 第 2.2 节删除“`rgui-lang/src/layout.rs` 只有最终绘制列表、没有布局树”的过时事实，改为本轮已验证的布局树、半开几何查询、视口裁剪和命中测试基线，并保留尚未实现完整布局的说明。
2. 第 6.1 节“布局与几何查询”当前概览从 `L1` 更新为 `L2`，完整目标保持 `L4`，主要缺口改为“margin/百分比/约束、完整 flex/grid、定位、滚动与嵌套裁剪、z 序、增量布局、文本测量与 DPI 等”，不得写成完整布局已达成。
3. 第 6.4 节“当前差距”补充已验证子集：独立 `LayoutTree`、`Point`/半开 `Rect` 查询、`padding/gap` 有限像素盒、视口裁剪、确定性层叠顺序、透明节点命中和非法数值归一化；明确仍缺少蓝图目标中的其余能力。
4. 第 6.4 节增加本轮证据链接：`docs/layout-geometry.md` 与 `docs/verification.md` 的布局树迭代验证章节。
5. 第 10 节版本表追加 `1.1` 行，日期 `2026-12-29`，说明“布局树、几何查询与命中测试基础闭环；不改变完整布局目标与其余差距”。

- [x] **Step 4: 运行完整质量门禁并记录实际结果**

按顺序运行并记录每条命令的真实退出码与输出摘要：

```bash
cargo fmt --all -- --check
```

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

```bash
cargo test --workspace --all-features
```

```bash
openspec validate layout-tree-hit-testing-foundation --strict --no-interactive
```

```bash
git diff --check
```

Expected: 所有适用于当前环境的命令退出码为 `0`；`cargo test --workspace --all-features` 通过包含新增测试在内的全部测试，零失败；`openspec validate` 返回 `valid=true`；`git diff --check` 无空白错误。若 `trybuild` 因既有 Tuna 403 环境限制失败，记录失败原因为环境问题，使用 `docs/verification.md` 已记录的项目 rsproxy 配置重跑并在 `docs/verification.md` 同时保留原始失败与重跑的成功证据，不得隐去失败。

在 `docs/verification.md` 末尾追加“11. 布局树、几何查询与命中测试迭代验证”章节，写入：

- 验证日期、Route、变更范围、未提交/未推送状态；
- 上述每条命令的实际退出码与结果摘要；
- 新增测试文件与覆盖矩阵；
- CPU/GPU 与垂直切片的实际结果；若 GPU 不可用则记录原始可用性原因；
- `openspec validate` 结果与依赖 DAG 无变化结论；
- 尚未执行 `git commit`、`git push`、OpenSpec 归档与交付审批的边界说明。

- [x] **Step 5: 执行 ECC Rust 与安全审查**

基于 `git diff` 审查 `rgui-graphics-core/src/geometry.rs`、`rgui-graphics-core/tests/geometry.rs`、`rgui-lang/src/layout.rs`、`rgui-lang/src/lib.rs`、`rgui-lang/tests/layout_tree.rs`、`rgui-lang/tests/layout_pipeline.rs`、`rgui-lang/tests/hit_testing.rs` 与文档改动，重点检查：

- 所有公开构造/查询是否带 `#[must_use]`，是否有不必要的分配或重复样式解析；
- `display_list` 和 `hit_test` 是否只消费布局树几何与快照；
- 半开边界、正面积交集、透明节点、部分裁剪与逆序扫描是否符合规格；
- 非有限/负值/极端有限输入是否全程无 panic、无无穷矩形；
- 是否存在 `unsafe`、动态引擎、隐藏全局状态、依赖反向边或违反无环 DAG；
- 注释、文档与蓝图是否把局部能力误写为完整布局系统。

把审查范围、发现、修复、复跑命令与 `open findings = 0` 写入 `docs/superpowers/reviews/2026-12-29-layout-tree-foundation-review.md`。若发现问题，先修复并重跑 Task 6 Step 4 的全部门禁，再更新审查报告。

- [x] **Step 6: 更新 OpenSpec 任务与计划状态**

仅当 Task 6 Step 4 与 Step 5 全部通过后：

1. 把 `openspec/changes/layout-tree-hit-testing-foundation/tasks.md` 中实际完成的 16 个条目改为 `[x]`。
2. 把本计划所有已完成步骤改为 `[x]`，并将末尾执行状态更新为 `> **执行状态：已完成，等待交付确认。**`。
3. 使用 Delivery Conductor `record.py` 的 `plan`、`command`、`review` 证据类型记录真实路径与结果，再运行 `gate.py --advance`；不得手工编辑 `.codex/delivery-state.json`。
4. 执行交付前一致性审计并生成 `docs/superpowers/reviews/2026-12-29-layout-tree-foundation-consistency.md`；在 `delivery_approved` 前停止并请求用户验收。未获 `delivery_approved` 前不得 `git commit`、推送、发布或归档 OpenSpec。

---

## Self-Review

**1. 规格覆盖检查**

- `compute_layout` 与 `display_list` 分层、兼容包装：Task 2、Task 4。
- `LayoutTree`、`LayoutNode`、`LayoutNodeId`、父子/来源路径、确定性和单次修订标识限制：Task 2、Task 6 文档。
- 当前像素盒模型、`border_box`/`content_box`、`gap`、过量 padding 钳制：Task 2、Task 3。
- `clip_rect`、视口裁剪、可见性、层叠顺序、部分越界完整几何与命令裁剪：Task 2、Task 4。
- `Point`、半开 `Rect::contains`、正面积 `Rect::intersection`：Task 1。
- `hit_test` 逆序、透明节点、父子/兄弟覆盖、边界、裁剪和非有限点：Task 5。
- 非法/极端数值有限性与不 panic：Task 1、Task 3、Task 5。
- 现有布局、组件、垂直切片、CPU/GPU、依赖策略与运行期约束兼容：Task 4、Task 6。
- 布局文档、架构说明、蓝图成熟度/差距/证据与验证记录：Task 6。

**2. 占位符检查**

计划中每个代码步骤均给出可执行的测试、函数或替换片段；没有待补内容、泛化“处理边界情况”或依赖前文省略的代码引用。文档步骤列出全部必写条目与事实边界。

**3. 类型一致性检查**

- `Point` 与 `Rect` 的定义和导出名称在 Task 1 与后续任务一致。
- `LayoutNodeId`、`LayoutNode`、`LayoutTree`、`compute_layout` 的名称与字段与规格及 Task 2–5 一致。
- `display_list`、`hit_test` 的签名一致；`LayoutPaint` 只在 `layout.rs` 内部使用。
- `build_display_list` 始终保持原签名并最终只委托 `compute_layout(...).display_list()`。
- 测试中使用的 `ComputeLayout`、`LayoutNodeId::index`、`LayoutTree::parent/children/node` 均在公开接口中先定义。
