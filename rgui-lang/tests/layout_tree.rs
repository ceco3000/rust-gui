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

fn node_at_path<'a, M>(root: &'a ViewNode<M>, path: &[usize]) -> &'a ViewNode<M> {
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

    let panel = tree
        .nodes()
        .iter()
        .find(|node| node.source_path == vec![0])
        .unwrap();
    assert_eq!(panel.parent, Some(root.id));
    assert_eq!(panel.children.len(), 2);
    assert_eq!(panel.tag, Tag::Panel);
    assert_eq!(panel.border_box, Rect::new(16.0, 16.0, 288.0, 168.0));
    assert_eq!(panel.content_box, Rect::new(32.0, 32.0, 256.0, 136.0));
    assert_eq!(panel.stacking_order, 1);
    assert_eq!(tree.parent(panel.id), Some(root.id));
    assert_eq!(tree.children(root.id), Some(root.children.as_slice()));

    let label = tree
        .nodes()
        .iter()
        .find(|node| node.source_path == vec![0, 0])
        .unwrap();
    assert_eq!(label.parent, Some(panel.id));
    assert_eq!(label.border_box, Rect::new(32.0, 32.0, 256.0, 24.0));
    assert_eq!(label.content_box, label.border_box);
    assert_eq!(label.stacking_order, 2);

    let button = tree
        .nodes()
        .iter()
        .find(|node| node.source_path == vec![0, 1])
        .unwrap();
    assert_eq!(button.parent, Some(panel.id));
    assert_eq!(button.border_box, Rect::new(32.0, 68.0, 180.0, 44.0));
    assert_eq!(button.content_box, button.border_box);
    assert_eq!(button.stacking_order, 3);
    assert!(tree
        .children(button.id)
        .is_some_and(|children| children.is_empty()));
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
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(vec![
        ViewNode::new(Tag::Column).id("first"),
        ViewNode::new(Tag::Column).id("second"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.source_id.as_deref(), Some("root"));
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 300.0, 100.0));
    assert_eq!(root.content_box, Rect::new(10.0, 10.0, 280.0, 80.0));

    let first = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("first"))
        .unwrap();
    let second = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("second"))
        .unwrap();
    assert_eq!(first.border_box, Rect::new(10.0, 10.0, 50.0, 80.0));
    assert_eq!(second.border_box, Rect::new(70.0, 10.0, 50.0, 80.0));
    assert_eq!(first.stacking_order, 1);
    assert_eq!(second.stacking_order, 2);
}

#[test]
fn layout_tree_is_deterministic_and_source_paths_resolve_duplicate_ids() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel).id("duplicate").extend_child(vec![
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
    let invalid = &tree.nodes()[1];
    let valid = &tree.nodes()[2];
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
