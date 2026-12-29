use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, AlignItems, FlexBasis, LayoutNode, LayoutTree, Length, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Tag, ViewNode,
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

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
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
                gap: Some(Length::Px(10.0)),
                border_width: Some(5.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("first".to_owned())],
            Style {
                width: Some(Length::Px(50.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("second".to_owned())],
            Style {
                width: Some(Length::Px(50.0)),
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
            width: Some(Length::Px(20.0)),
            height: Some(Length::Px(10.0)),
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
            width: Some(Length::Px(f32::NAN)),
            height: Some(Length::Px(f32::INFINITY)),
            padding: Some(-12.0),
            gap: Some(Length::Px(f32::NAN)),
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
                gap: Some(Length::Px(-5.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Class("invalid".to_owned())],
            Style {
                width: Some(Length::Px(-5.0)),
                height: Some(Length::Px(f32::NAN)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Class("valid".to_owned())],
            Style {
                width: Some(Length::Px(40.0)),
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
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                padding: Some(f32::MAX),
                gap: Some(Length::Px(f32::MAX)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Class("child".to_owned())],
            Style {
                width: Some(Length::Px(f32::MAX)),
                height: Some(Length::Px(f32::MAX)),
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

#[test]
fn root_margin_applies_to_origin_auto_size_and_keeps_explicit_size() {
    let auto_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            margin: Some(16.0),
            padding: Some(4.0),
            ..Style::default()
        },
    )]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column);
    let tree = compute_layout(&view_node, &auto_sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(16.0, 16.0, 288.0, 168.0));
    assert_eq!(root.content_box, Rect::new(20.0, 20.0, 280.0, 160.0));
    assert_eq!(root.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));

    let explicit_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            width: Some(Length::Px(120.0)),
            height: Some(Length::Px(50.0)),
            margin: Some(16.0),
            ..Style::default()
        },
    )]);
    let explicit_tree = compute_layout(&view_node, &explicit_sheet, RenderTarget::new(320, 200));
    let root = explicit_tree.node(explicit_tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(16.0, 16.0, 120.0, 50.0));
    assert_eq!(root.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
}

#[test]
fn min_max_conflict_prefers_min_on_auto_and_explicit_axes() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column);
    let auto_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            min_width: Some(Length::Px(80.0)),
            max_width: Some(Length::Px(20.0)),
            min_height: Some(Length::Px(90.0)),
            max_height: Some(Length::Px(10.0)),
            ..Style::default()
        },
    )]);
    let auto_tree = compute_layout(&view_node, &auto_sheet, RenderTarget::new(320, 200));
    let root = auto_tree.node(auto_tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 80.0, 90.0));

    let explicit_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            width: Some(Length::Px(10.0)),
            height: Some(Length::Px(5.0)),
            min_width: Some(Length::Px(80.0)),
            max_width: Some(Length::Px(20.0)),
            min_height: Some(Length::Px(90.0)),
            max_height: Some(Length::Px(10.0)),
            ..Style::default()
        },
    )]);
    let explicit_tree = compute_layout(&view_node, &explicit_sheet, RenderTarget::new(320, 200));
    let root = explicit_tree.node(explicit_tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 80.0, 90.0));
}

#[test]
fn invalid_and_extreme_programmatic_constraints_remain_finite() {
    let invalid_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            margin: Some(f32::NAN),
            min_width: Some(Length::Px(f32::NEG_INFINITY)),
            max_width: Some(Length::Px(f32::NAN)),
            min_height: Some(Length::Px(-20.0)),
            max_height: Some(Length::Px(f32::INFINITY)),
            ..Style::default()
        },
    )]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column);
    let invalid_tree = compute_layout(&view_node, &invalid_sheet, RenderTarget::new(320, 200));
    let root = invalid_tree.node(invalid_tree.root()).unwrap();
    assert_eq!(root.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));

    let child_invalid_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Id("child".to_owned())],
        Style {
            max_width: Some(Length::Px(f32::NAN)),
            ..Style::default()
        },
    )]);
    let row: ViewNode<()> =
        ViewNode::new(Tag::Row).extend_child(ViewNode::new(Tag::Label).id("child"));
    let row_tree = compute_layout(&row, &child_invalid_sheet, RenderTarget::new(300, 100));
    assert_eq!(node_by_id(&row_tree, "child").border_box.width, 0.0);

    let max_extent = f32::MAX / 4.0;
    let extreme_sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Column)],
        Style {
            width: Some(Length::Px(f32::MAX)),
            height: Some(Length::Px(f32::MAX)),
            margin: Some(f32::MAX),
            min_width: Some(Length::Px(f32::MAX)),
            max_height: Some(Length::Px(f32::MAX)),
            ..Style::default()
        },
    )]);
    let extreme_tree = compute_layout(&view_node, &extreme_sheet, RenderTarget::new(320, 200));
    let root = extreme_tree.node(extreme_tree.root()).unwrap();
    assert_eq!(
        root.border_box,
        Rect::new(max_extent, max_extent, max_extent, max_extent)
    );
    for rect in [root.border_box, root.content_box, root.clip_rect] {
        assert!(rect.x.is_finite());
        assert!(rect.y.is_finite());
        assert!(rect.width.is_finite());
        assert!(rect.height.is_finite());
        assert!(rect.right().is_finite());
        assert!(rect.bottom().is_finite());
        assert!(rect.width >= 0.0);
        assert!(rect.height >= 0.0);
    }
}

#[test]
fn margins_occupy_outer_space_without_entering_content_box() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                padding: Some(10.0),
                gap: Some(Length::Px(12.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("first".to_owned())],
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(20.0)),
                margin: Some(8.0),
                padding: Some(5.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("second".to_owned())],
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(20.0)),
                margin: Some(8.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Label).id("first"),
        ViewNode::new(Tag::Label).id("second"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let first = node_by_id(&tree, "first");
    let second = node_by_id(&tree, "second");
    assert_eq!(first.border_box, Rect::new(18.0, 18.0, 50.0, 20.0));
    assert_eq!(first.content_box, Rect::new(23.0, 23.0, 40.0, 10.0));
    assert_eq!(second.border_box, Rect::new(96.0, 18.0, 50.0, 20.0));
    assert_eq!(second.border_box.x - first.border_box.right(), 28.0);
}

#[test]
fn intrinsic_size_includes_child_basis_margin_and_constraints() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Id("root".to_owned())],
            Style {
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("auto".to_owned())],
            Style {
                padding: Some(4.0),
                gap: Some(Length::Px(7.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("a".to_owned())],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                margin: Some(5.0),
                flex_basis: Some(FlexBasis::Px(60.0)),
                max_width: Some(Length::Px(50.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("b".to_owned())],
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                margin: Some(3.0),
                min_width: Some(Length::Px(30.0)),
                min_height: Some(Length::Px(25.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("c".to_owned())],
            Style {
                width: Some(Length::Px(0.0)),
                height: Some(Length::Px(0.0)),
                margin: Some(2.0),
                ..Style::default()
            },
        ),
    ]);
    let auto_row = ViewNode::new(Tag::Row).id("auto").extend_child(vec![
        ViewNode::new(Tag::Label).id("a"),
        ViewNode::new(Tag::Label).id("b"),
        ViewNode::new(Tag::Label).id("c"),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).id("root").extend_child(auto_row);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    assert_eq!(
        node_by_id(&tree, "auto").border_box,
        Rect::new(0.0, 0.0, 122.0, 39.0)
    );
}
