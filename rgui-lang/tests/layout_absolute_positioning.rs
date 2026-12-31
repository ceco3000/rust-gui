use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, AlignItems, BoxSizing, Inset,
    LayoutNode, LayoutTree, Length, Position, ScrollOffset, Selector, SelectorPart, Style,
    StyleQuery, StyleRule, StyleSheet, Tag, ViewNode, ZIndex,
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

fn node_by_source_path<'a>(tree: &'a LayoutTree, path: &[usize]) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_path == path)
        .unwrap()
}

fn node_by_path<'a, M>(root: &'a ViewNode<M>, path: &[usize]) -> &'a ViewNode<M> {
    path.iter()
        .fold(root, |current, index| &current.children[*index])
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

fn command_matches_node(
    rect: Rect,
    affine: rgui_graphics_core::Affine2D,
    node: &LayoutNode,
) -> bool {
    rect == node.local_border_box && affine == node.local_to_final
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
        if node.content_polygon.area() > 0.0 {
            assert!(node.content_box.x >= node.border_box.x - 1e-3);
            assert!(node.content_box.y >= node.border_box.y - 1e-3);
            assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
            assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
        }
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

fn assert_position_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}

#[test]
fn absolute_position_api_defaults_and_five_field_cascade_are_public() {
    assert_position_traits::<Position>();
    let absolute = Position::Absolute;
    assert_ne!(absolute, Position::Static);
    assert_ne!(absolute, Position::Relative);
    assert_eq!(
        match absolute {
            Position::Static => "static",
            Position::Relative => "relative",
            Position::Absolute => "absolute",
            Position::Fixed => "fixed",
            Position::Sticky => "sticky",
        },
        "absolute"
    );

    let defaults = Style::default();
    assert_eq!(defaults.position, None);
    assert_eq!(defaults.top, None);
    assert_eq!(defaults.right, None);
    assert_eq!(defaults.bottom, None);
    assert_eq!(defaults.left, None);

    let sheet = StyleSheet::new(vec![
        class_rule(
            "base",
            Style {
                position: Some(Position::Relative),
                top: Some(Inset::Px(1.0)),
                right: Some(Inset::Px(2.0)),
                bottom: Some(Inset::Auto),
                left: Some(Inset::Percent(25.0)),
                padding: Some(9.0),
                ..Style::default()
            },
        ),
        class_rule(
            "override",
            Style {
                position: Some(Position::Absolute),
                top: Some(Inset::Auto),
                left: Some(Inset::Px(-3.0)),
                ..Style::default()
            },
        ),
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override"],
        ancestors: &[],
    });
    assert_eq!(resolved.position, Some(Position::Absolute));
    assert_eq!(resolved.top, Some(Inset::Auto));
    assert_eq!(resolved.right, Some(Inset::Px(2.0)));
    assert_eq!(resolved.bottom, Some(Inset::Auto));
    assert_eq!(resolved.left, Some(Inset::Px(-3.0)));
    assert_eq!(resolved.padding, Some(9.0));
}

#[test]
fn nearest_relative_or_absolute_ancestor_content_box_defines_containing_block() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .relative_anchor { width: 220px; height: 120px; padding: 10px; flex-shrink: 0; position: relative; align-items: flex-start; }
        .absolute_anchor { width: 220px; height: 120px; padding: 10px; position: absolute; left: 20px; top: 10px; align-items: flex-start; }
        .static_middle { width: 50px; height: 40px; flex-shrink: 0; align-items: flex-start; }
        .target { position: absolute; left: 25%; top: 50%; width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="relative_anchor" class="relative_anchor">
                <Row class="static_middle"><Panel id="relative_child" class="target" /></Row>
            </Row>
            <Row id="absolute_anchor" class="absolute_anchor">
                <Row class="static_middle"><Panel id="absolute_child" class="target" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let relative_anchor = node_by_id(&tree, "relative_anchor");
    let absolute_anchor = node_by_id(&tree, "absolute_anchor");
    let relative_child = node_by_id(&tree, "relative_child");
    let absolute_child = node_by_id(&tree, "absolute_child");

    assert_rect(
        relative_anchor.content_box,
        Rect::new(10.0, 10.0, 200.0, 100.0),
    );
    assert_rect(
        absolute_anchor.content_box,
        Rect::new(30.0, 20.0, 200.0, 100.0),
    );
    assert_eq!(relative_child.position, Position::Absolute);
    assert_eq!(absolute_child.position, Position::Absolute);
    assert_point(relative_child.relative_offset, Point::new(0.0, 0.0));
    assert_point(absolute_child.relative_offset, Point::new(0.0, 0.0));
    assert_rect(
        relative_child.border_box,
        Rect::new(60.0, 60.0, 100.0, 50.0),
    );
    assert_rect(
        absolute_child.border_box,
        Rect::new(80.0, 70.0, 100.0, 50.0),
    );
    let first_static = node_by_source_path(&tree, &[0, 0]);
    let second_static = node_by_source_path(&tree, &[1, 0]);
    assert_eq!(relative_child.source_path, vec![0, 0, 0]);
    assert_eq!(relative_child.parent, Some(first_static.id));
    assert_ne!(relative_child.parent, Some(relative_anchor.id));
    assert_eq!(absolute_child.source_path, vec![1, 0, 0]);
    assert_eq!(absolute_child.parent, Some(second_static.id));
    assert_ne!(absolute_child.parent, Some(absolute_anchor.id));
}

#[test]
fn static_ancestors_and_static_root_do_not_capture_absolute_containing_block() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .wrap { width: 80px; height: 60px; padding: 10px; flex-shrink: 0; align-items: flex-start; }
        .viewport_child { position: absolute; right: 10px; bottom: 20px; width: 50px; height: 30px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="wrap"><Panel id="viewport_child" class="viewport_child" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "viewport_child").border_box,
        Rect::new(260.0, 150.0, 50.0, 30.0),
    );

    let root_sheet = style! { "
        .root { position: absolute; left: 10px; right: 20px; top: 5px; bottom: 15px; }
        .inside { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let root_view: ViewNode<()> = view! {
        <Row class="root"><Panel id="inside" class="inside" /></Row>
    };
    let root_tree = compute_layout(&root_view, &root_sheet, RenderTarget::new(320, 200));
    let root = root_tree.node(root_tree.root()).unwrap();
    assert_eq!(root.position, Position::Absolute);
    assert_point(root.relative_offset, Point::new(0.0, 0.0));
    assert_rect(root.border_box, Rect::new(10.0, 5.0, 290.0, 180.0));
    assert_rect(
        node_by_id(&root_tree, "inside").border_box,
        Rect::new(10.0, 5.0, 40.0, 20.0),
    );
}

#[test]
fn hidden_offscreen_and_zero_content_ancestors_keep_containing_block_identity() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .hidden_anchor { width: 100px; height: 80px; padding: 10px; overflow: hidden; position: relative; flex-shrink: 0; }
        .hidden_child { position: absolute; right: 0px; bottom: 0px; width: 30px; height: 20px; }
        .offscreen_anchor { width: 100px; height: 80px; padding: 10px; position: absolute; left: 400px; top: 20px; }
        .offscreen_child { position: absolute; right: 0px; bottom: 0px; width: 30px; height: 20px; }
        .zero_anchor { width: 20px; height: 20px; padding: 10px; position: relative; flex-shrink: 0; }
        .zero_child { position: absolute; left: 50%; top: 25%; width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="hidden_anchor" class="hidden_anchor"><Panel id="hidden_child" class="hidden_child" /></Row>
            <Row id="offscreen_anchor" class="offscreen_anchor"><Panel id="offscreen_child" class="offscreen_child" /></Row>
            <Row id="zero_anchor" class="zero_anchor"><Panel id="zero_child" class="zero_child" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let hidden_anchor = node_by_id(&tree, "hidden_anchor");
    let hidden_child = node_by_id(&tree, "hidden_child");
    let offscreen_anchor = node_by_id(&tree, "offscreen_anchor");
    let offscreen_child = node_by_id(&tree, "offscreen_child");
    let zero_anchor = node_by_id(&tree, "zero_anchor");
    let zero_child = node_by_id(&tree, "zero_child");

    assert_rect(hidden_anchor.content_box, Rect::new(10.0, 10.0, 80.0, 60.0));
    assert_rect(hidden_child.border_box, Rect::new(60.0, 50.0, 30.0, 20.0));
    assert_rect(hidden_child.clip_rect, hidden_anchor.border_box);
    assert!(hidden_child.visible);

    assert_rect(
        offscreen_anchor.content_box,
        Rect::new(410.0, 30.0, 80.0, 60.0),
    );
    assert_rect(
        offscreen_child.border_box,
        Rect::new(460.0, 70.0, 30.0, 20.0),
    );
    assert_rect(offscreen_child.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(!offscreen_child.visible);

    assert_rect(zero_anchor.content_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect(zero_child.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!zero_child.visible);
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_children_leave_flex_wrap_grow_shrink_gap_and_cursor_unchanged() {
    let wrap_sheet = style! { "
        .root { width: 100px; height: 120px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 20px; flex-shrink: 0; }
        .b { width: 40px; height: 20px; flex-shrink: 0; }
        .absolute { position: absolute; left: 0px; top: 0px; width: 500px; height: 70px; order: -100; flex-grow: 10; }
    " };
    let wrap_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel class="absolute" />
            <Panel id="b" class="b" />
        </Row>
    };
    let wrap_tree = compute_layout(&wrap_view, &wrap_sheet, RenderTarget::new(100, 120));
    assert_rect(
        node_by_id(&wrap_tree, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect(
        node_by_id(&wrap_tree, "b").border_box,
        Rect::new(0.0, 30.0, 40.0, 20.0),
    );

    let grow_sheet = style! { "
        .root { width: 200px; height: 80px; gap: 20px; align-items: flex-start; }
        .a { width: 40px; height: 20px; flex-grow: 1; }
        .b { width: 40px; height: 20px; flex-grow: 1; }
        .absolute { position: absolute; left: 0px; top: 0px; width: 600px; height: 600px; order: -10; flex-grow: 20; flex-shrink: 20; }
    " };
    let grow_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="absolute" />
            <Panel id="grow_a" class="a" />
            <Panel id="grow_b" class="b" />
        </Row>
    };
    let grow_tree = compute_layout(&grow_view, &grow_sheet, RenderTarget::new(200, 80));
    assert_rect(
        node_by_id(&grow_tree, "grow_a").border_box,
        Rect::new(0.0, 0.0, 90.0, 20.0),
    );
    assert_rect(
        node_by_id(&grow_tree, "grow_b").border_box,
        Rect::new(110.0, 0.0, 90.0, 20.0),
    );

    let shrink_sheet = style! { "
        .root { width: 100px; height: 40px; align-items: flex-start; }
        .item { width: 80px; height: 20px; flex-shrink: 1; }
        .absolute { position: absolute; left: 0px; top: 0px; width: 500px; height: 20px; flex-shrink: 10; }
    " };
    let shrink_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="shrink_a" class="item" />
            <Panel class="absolute" />
            <Panel id="shrink_b" class="item" />
        </Row>
    };
    let shrink_tree = compute_layout(&shrink_view, &shrink_sheet, RenderTarget::new(100, 40));
    assert_rect(
        node_by_id(&shrink_tree, "shrink_a").border_box,
        Rect::new(0.0, 0.0, 50.0, 20.0),
    );
    assert_rect(
        node_by_id(&shrink_tree, "shrink_b").border_box,
        Rect::new(50.0, 0.0, 50.0, 20.0),
    );
}

#[test]
fn absolute_children_do_not_contribute_to_parent_or_own_intrinsic_size() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .auto_parent { align-items: flex-start; }
        .flow { width: 40px; height: 30px; flex-shrink: 0; }
        .big { position: absolute; left: 0px; top: 0px; width: 500px; height: 400px; }
        .auto_absolute { position: absolute; left: 10px; top: 10px; align-items: flex-start; }
        .nested_flow { width: 50px; height: 25px; flex-shrink: 0; }
        .nested_big { position: absolute; left: 0px; top: 0px; width: 999px; height: 999px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="auto_parent" class="auto_parent">
                <Panel class="flow" />
                <Panel class="big" />
            </Row>
            <Row id="auto_absolute" class="auto_absolute">
                <Panel class="nested_flow" />
                <Panel class="nested_big" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "auto_parent").border_box,
        Rect::new(0.0, 0.0, 40.0, 30.0),
    );
    assert_rect(
        node_by_id(&tree, "auto_absolute").border_box,
        Rect::new(10.0, 10.0, 50.0, 25.0),
    );
    assert_rect(
        node_by_id(&tree, "auto_absolute").content_box,
        Rect::new(10.0, 10.0, 50.0, 25.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_nodes_preserve_parent_children_source_paths_ids_and_order() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; align-items: flex-start; }
        .abs { position: absolute; width: 20px; height: 20px; }
        .flow { width: 30px; height: 20px; flex-shrink: 0; }
        .branch { width: 60px; height: 40px; flex-shrink: 0; align-items: flex-start; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="flow_a" class="flow" />
            <Panel id="abs_a" class="abs" />
            <Row id="branch" class="branch">
                <Panel id="flow_b" class="flow" />
                <Panel id="abs_b" class="abs" />
            </Row>
            <Panel id="abs_c" class="abs" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let root = tree.root();
    let flow_a = node_by_id(&tree, "flow_a");
    let abs_a = node_by_id(&tree, "abs_a");
    let branch = node_by_id(&tree, "branch");
    let flow_b = node_by_id(&tree, "flow_b");
    let abs_b = node_by_id(&tree, "abs_b");
    let abs_c = node_by_id(&tree, "abs_c");

    assert_eq!(
        tree.nodes()
            .iter()
            .map(|node| node.source_id.as_deref())
            .collect::<Vec<_>>(),
        vec![
            None,
            Some("flow_a"),
            Some("abs_a"),
            Some("branch"),
            Some("flow_b"),
            Some("abs_b"),
            Some("abs_c"),
        ]
    );
    assert_eq!(flow_a.parent, Some(root));
    assert_eq!(abs_a.parent, Some(root));
    assert_eq!(branch.parent, Some(root));
    assert_eq!(flow_b.parent, Some(branch.id));
    assert_eq!(abs_b.parent, Some(branch.id));
    assert_eq!(abs_c.parent, Some(root));
    assert_eq!(node_by_id(&tree, "flow_a").source_path, vec![0]);
    assert_eq!(abs_a.source_path, vec![1]);
    assert_eq!(branch.source_path, vec![2]);
    assert_eq!(flow_b.source_path, vec![2, 0]);
    assert_eq!(abs_b.source_path, vec![2, 1]);
    assert_eq!(abs_c.source_path, vec![3]);
    for node in tree.nodes() {
        let source = node_by_path(&view_node, &node.source_path);
        assert_eq!(node.source_id, source.id);
    }
    assert_eq!(
        tree.node(root).unwrap().children,
        vec![flow_a.id, abs_a.id, branch.id, abs_c.id]
    );
    assert_eq!(branch.children, vec![flow_b.id, abs_b.id]);
    assert_eq!(tree.root(), repeated.root());
    assert_eq!(tree.nodes().len(), repeated.nodes().len());
    for (first, second) in tree.nodes().iter().zip(repeated.nodes()) {
        assert_eq!(first.id, second.id);
        assert_eq!(first.parent, second.parent);
        assert_eq!(first.children, second.children);
        assert_eq!(first.tag, second.tag);
        assert_eq!(first.source_id, second.source_id);
        assert_eq!(first.source_path, second.source_path);
        assert_eq!(first.position, second.position);
        assert_point(first.relative_offset, second.relative_offset);
        assert_rect(first.border_box, second.border_box);
        assert_rect(first.content_box, second.content_box);
        assert_rect(first.clip_rect, second.clip_rect);
        assert_eq!(first.visible, second.visible);
        assert_eq!(first.stacking_order, second.stacking_order);
        assert_eq!(first.stacking_context, second.stacking_context);
    }
}

#[test]
fn absolute_stretch_solves_origin_25_30_and_size_160_70() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; flex-direction: column; align-items: flex-start; }
        .spacer { width: 0px; height: 10px; flex-shrink: 0; }
        .anchor { width: 220px; height: 120px; padding: 10px; position: relative; flex-shrink: 0; align-items: flex-start; }
        .stretched { position: absolute; left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px; }
        .padded { position: absolute; left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 5px; padding: 7px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="spacer" />
            <Row id="anchor" class="anchor">
                <Panel id="stretched" class="stretched" />
                <Panel id="padded" class="padded" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let anchor = node_by_id(&tree, "anchor");
    assert_rect(anchor.content_box, Rect::new(10.0, 20.0, 200.0, 100.0));

    let stretched = node_by_id(&tree, "stretched");
    assert_eq!(stretched.position, Position::Absolute);
    assert_point(stretched.relative_offset, Point::new(0.0, 0.0));
    assert_rect(stretched.border_box, Rect::new(25.0, 30.0, 160.0, 70.0));

    let padded = node_by_id(&tree, "padded");
    assert_rect(padded.border_box, Rect::new(25.0, 30.0, 160.0, 70.0));
    assert_rect(padded.content_box, Rect::new(32.0, 37.0, 146.0, 56.0));
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_axis_constraints_box_sizing_and_zero_containing_block() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; flex-direction: column; align-items: flex-start; }
        .spacer { width: 0px; height: 10px; flex-shrink: 0; }
        .anchor { width: 220px; height: 120px; padding: 10px; position: relative; flex-shrink: 0; align-items: flex-start; }
        .explicit { position: absolute; left: 12px; right: 30px; top: 8px; bottom: 20px; width: 50px; height: 30px; }
        .content_box { position: absolute; left: 0px; top: 0px; width: 50px; height: 30px; padding: 5px; box-sizing: content-box; }
        .constrained { position: absolute; left: 50px; right: 50px; top: 10px; bottom: 10px; min-width: 150px; max-height: 40px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="spacer" />
            <Row id="anchor" class="anchor">
                <Panel id="explicit" class="explicit" />
                <Panel id="content_box" class="content_box" />
                <Panel id="constrained" class="constrained" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "explicit").border_box,
        Rect::new(22.0, 28.0, 50.0, 30.0),
    );
    let content_box = node_by_id(&tree, "content_box");
    assert_rect(content_box.border_box, Rect::new(10.0, 20.0, 60.0, 40.0));
    assert_rect(content_box.content_box, Rect::new(15.0, 25.0, 50.0, 30.0));
    assert_rect(
        node_by_id(&tree, "constrained").border_box,
        Rect::new(60.0, 30.0, 150.0, 40.0),
    );
    assert_geometry_safe(&tree);

    let zero_sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .zero_anchor { width: 20px; height: 20px; padding: 10px; position: relative; flex-shrink: 0; align-items: flex-start; }
        .zero_stretch { position: absolute; left: 10%; right: 20%; top: 5%; bottom: 5%; }
        .zero_explicit { position: absolute; left: 10%; top: 20%; width: 50%; height: 50%; }
    " };
    let zero_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="zero_anchor" class="zero_anchor">
                <Panel id="zero_stretch" class="zero_stretch" />
                <Panel id="zero_explicit" class="zero_explicit" />
            </Row>
        </Row>
    };
    let zero_tree = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(200, 100));
    let zero_anchor = node_by_id(&zero_tree, "zero_anchor");
    assert_rect(zero_anchor.content_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    let zero_stretch = node_by_id(&zero_tree, "zero_stretch");
    assert_rect(zero_stretch.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!zero_stretch.visible);
    let zero_explicit = node_by_id(&zero_tree, "zero_explicit");
    assert_rect(zero_explicit.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!zero_explicit.visible);
    assert_geometry_safe(&zero_tree);
}

#[test]
fn absolute_origin_end_anchor_default_auto_fallback_and_signed_percent_insets() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; flex-direction: column; align-items: flex-start; }
        .spacer { width: 0px; height: 10px; flex-shrink: 0; }
        .anchor { width: 220px; height: 120px; padding: 10px; position: relative; flex-shrink: 0; align-items: flex-start; }
        .end_only { position: absolute; right: 20px; bottom: 10px; width: 30px; height: 20px; margin: 4px; }
        .no_sides { position: absolute; width: 30px; height: 20px; margin: 4px; }
        .auto_fallback { position: absolute; left: auto; right: 20px; top: auto; bottom: 10px; width: 30px; height: 20px; margin: 4px; }
        .start_only { position: absolute; left: 12px; top: 8px; width: 30px; height: 20px; margin: 4px; }
        .signed_percent { position: absolute; left: -10px; right: 20px; top: 50%; bottom: 10px; width: 30px; height: 20px; }
        .signed_end { position: absolute; right: -20%; bottom: -10%; width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="spacer" />
            <Row id="anchor" class="anchor">
                <Panel id="end_only" class="end_only" />
                <Panel id="no_sides" class="no_sides" />
                <Panel id="auto_fallback" class="auto_fallback" />
                <Panel id="start_only" class="start_only" />
                <Panel id="signed_percent" class="signed_percent" />
                <Panel id="signed_end" class="signed_end" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "end_only").border_box,
        Rect::new(156.0, 86.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "no_sides").border_box,
        Rect::new(14.0, 24.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "auto_fallback").border_box,
        Rect::new(156.0, 86.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "start_only").border_box,
        Rect::new(26.0, 32.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "signed_percent").border_box,
        Rect::new(0.0, 70.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "signed_end").border_box,
        Rect::new(210.0, 110.0, 40.0, 20.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_root_defaults_to_intrinsic_size_while_end_insets_anchor_to_viewport() {
    let sheet = style! { "
        .root { position: absolute; padding: 5px; align-items: flex-start; }
        .child { width: 50px; height: 25px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="child" class="child" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.position, Position::Absolute);
    assert_rect(root.border_box, Rect::new(0.0, 0.0, 60.0, 35.0));
    assert_rect(root.content_box, Rect::new(5.0, 5.0, 50.0, 25.0));
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(5.0, 5.0, 50.0, 25.0),
    );

    let end_sheet = style! { "
        .root { position: absolute; right: 10px; bottom: 20px; width: 40px; height: 30px; align-items: flex-start; }
    " };
    let end_tree = compute_layout(&view_node, &end_sheet, RenderTarget::new(320, 200));
    let end_root = end_tree.node(end_tree.root()).unwrap();
    assert_rect(end_root.border_box, Rect::new(270.0, 150.0, 40.0, 30.0));
    assert_geometry_safe(&tree);
    assert_geometry_safe(&end_tree);
}

#[test]
fn nested_absolute_uses_solved_content_box_and_relative_ancestor_offset_once() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .relative_anchor { width: 220px; height: 140px; padding: 10px; position: relative; left: 12px; top: 8px; flex-shrink: 0; align-items: flex-start; }
        .outer_absolute { position: absolute; left: 20px; top: 10px; width: 100px; height: 60px; padding: 5px; align-items: flex-start; }
        .inner_absolute { position: absolute; right: 10px; bottom: 5px; width: 30px; height: 20px; }
        .flow_child { width: 20px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="relative_anchor" class="relative_anchor">
                <Row id="outer_absolute" class="outer_absolute">
                    <Panel id="flow_child" class="flow_child" />
                    <Panel id="inner_absolute" class="inner_absolute" />
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let relative_anchor = node_by_id(&tree, "relative_anchor");
    let outer_absolute = node_by_id(&tree, "outer_absolute");
    let inner_absolute = node_by_id(&tree, "inner_absolute");
    let flow_child = node_by_id(&tree, "flow_child");

    assert_point(relative_anchor.relative_offset, Point::new(12.0, 8.0));
    assert_point(outer_absolute.relative_offset, Point::new(0.0, 0.0));
    assert_point(inner_absolute.relative_offset, Point::new(0.0, 0.0));
    assert_rect(
        relative_anchor.border_box,
        Rect::new(12.0, 8.0, 220.0, 140.0),
    );
    assert_rect(
        relative_anchor.content_box,
        Rect::new(22.0, 18.0, 200.0, 120.0),
    );
    assert_rect(
        outer_absolute.border_box,
        Rect::new(42.0, 28.0, 100.0, 60.0),
    );
    assert_rect(
        outer_absolute.content_box,
        Rect::new(47.0, 33.0, 90.0, 50.0),
    );
    assert_rect(flow_child.border_box, Rect::new(47.0, 33.0, 20.0, 10.0));
    assert_rect(inner_absolute.border_box, Rect::new(97.0, 58.0, 30.0, 20.0));
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_content_box_drives_descendant_percentages_gap_and_relative_insets() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { width: 220px; height: 120px; padding: 10px; position: relative; flex-shrink: 0; align-items: flex-start; }
        .container { position: absolute; left: 0px; top: 0px; width: 220px; height: 120px; padding: 10px; box-sizing: border-box; gap: 10%; align-items: flex-start; }
        .item { width: 50%; height: 50%; flex-shrink: 0; position: relative; left: 25%; top: 10%; }
        .item2 { width: 20%; height: 25%; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="anchor" class="anchor">
                <Row id="container" class="container">
                    <Panel id="item" class="item" />
                    <Panel id="item2" class="item2" />
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let container = node_by_id(&tree, "container");
    assert_rect(container.border_box, Rect::new(10.0, 10.0, 220.0, 120.0));
    assert_rect(container.content_box, Rect::new(20.0, 20.0, 200.0, 100.0));
    let item = node_by_id(&tree, "item");
    assert_point(item.relative_offset, Point::new(50.0, 10.0));
    assert_rect(item.border_box, Rect::new(70.0, 30.0, 100.0, 50.0));
    let item2 = node_by_id(&tree, "item2");
    assert_rect(item2.border_box, Rect::new(140.0, 20.0, 40.0, 25.0));
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_visual_geometry_drives_clip_visibility_display_and_hit_test() {
    let green = Color::rgb(0, 255, 0);
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; background-color: #000000; }
        .clip_anchor { width: 100px; height: 80px; padding: 10px; overflow: hidden; position: relative; flex-shrink: 0; background-color: #ff0000; }
        .partial { position: absolute; left: 60px; top: 10px; width: 80px; height: 30px; background-color: #00ff00; }
        .outside { position: absolute; left: 120px; top: 10px; width: 50px; height: 30px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip_anchor" class="clip_anchor">
                <Panel id="partial" class="partial" />
                <Panel id="outside" class="outside" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let clip_anchor = node_by_id(&tree, "clip_anchor");
    let partial = node_by_id(&tree, "partial");
    let outside = node_by_id(&tree, "outside");
    let ancestor_clip = Rect::new(0.0, 0.0, 100.0, 80.0);
    assert_rect(clip_anchor.border_box, Rect::new(0.0, 0.0, 100.0, 80.0));
    assert_rect(partial.border_box, Rect::new(70.0, 20.0, 80.0, 30.0));
    assert_rect(partial.clip_rect, ancestor_clip);
    assert!(partial.visible);
    assert_rect(outside.border_box, Rect::new(130.0, 20.0, 50.0, 30.0));
    assert_rect(outside.clip_rect, ancestor_clip);
    assert!(!outside.visible);

    let list = tree.display_list();
    let partial_fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill)
                if command_matches_node(fill.rect, fill.affine, partial) =>
            {
                Some(fill)
            }
            _ => None,
        })
        .expect("partial absolute node should be painted");
    assert_eq!(partial_fill.color, green);
    assert_eq!(
        partial_fill.clip,
        Some(Clip::from_polygon(
            partial.clip_rect,
            partial.clip_polygon.clone()
        ))
    );
    assert!(!list.commands.iter().any(|command| match command {
        DrawCommand::FillRect(fill) => command_matches_node(fill.rect, fill.affine, outside),
        DrawCommand::StrokeRect(stroke) => {
            command_matches_node(stroke.rect, stroke.affine, outside)
        }
    }));
    assert_eq!(tree.hit_test(Point::new(80.0, 25.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(150.0, 25.0)), Some(tree.root()));
    assert_geometry_safe(&tree);

    let outer_sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .mover { position: absolute; left: 250px; top: 0px; width: 40px; height: 20px; background-color: #ff00ff; }
    " };
    let outer_view: ViewNode<()> = view! {
        <Row class="root"><Panel id="mover" class="mover" /></Row>
    };
    let outside_tree = compute_layout(&outer_view, &outer_sheet, RenderTarget::new(200, 120));
    let mover = node_by_id(&outside_tree, "mover");
    assert_rect(mover.border_box, Rect::new(250.0, 0.0, 40.0, 20.0));
    assert_rect(mover.clip_rect, Rect::new(0.0, 0.0, 200.0, 120.0));
    assert!(!mover.visible);
    assert_eq!(outside_tree.hit_test(Point::new(260.0, 10.0)), None);
    assert!(!outside_tree
        .display_list()
        .commands
        .iter()
        .any(|command| match command {
            DrawCommand::FillRect(fill) => command_matches_node(fill.rect, fill.affine, mover),
            DrawCommand::StrokeRect(stroke) =>
                command_matches_node(stroke.rect, stroke.affine, mover),
        }));

    let moved_sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .mover { position: absolute; left: 30px; top: 0px; width: 40px; height: 20px; background-color: #ff00ff; }
    " };
    let moved_tree = compute_layout(&outer_view, &moved_sheet, RenderTarget::new(200, 120));
    let moved = node_by_id(&moved_tree, "mover");
    assert_rect(moved.border_box, Rect::new(30.0, 0.0, 40.0, 20.0));
    assert!(moved.visible);
    assert_eq!(moved_tree.hit_test(Point::new(40.0, 10.0)), Some(moved.id));
    assert!(moved_tree
        .display_list()
        .commands
        .iter()
        .any(|command| match command {
            DrawCommand::FillRect(fill) => {
                command_matches_node(fill.rect, fill.affine, moved)
                    && fill.clip
                        == Some(Clip::from_polygon(
                            moved.clip_rect,
                            moved.clip_polygon.clone(),
                        ))
            }
            DrawCommand::StrokeRect(_) => false,
        }));
    assert_eq!(moved_tree.hit_test(Point::new(f32::NAN, 10.0)), None);
    assert_eq!(moved_tree.hit_test(Point::new(10.0, f32::INFINITY)), None);
    assert_geometry_safe(&moved_tree);
}

#[test]
fn making_last_flex_child_absolute_preserves_unaffected_flow_and_tree_identity() {
    let baseline_sheet = style! { "
        .root { width: 300px; height: 100px; align-items: flex-start; }
        .first { width: 30px; height: 20px; flex-shrink: 0; }
        .second { width: 30px; height: 20px; flex-shrink: 0; }
        .target { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let absolute_sheet = style! { "
        .root { width: 300px; height: 100px; align-items: flex-start; }
        .first { width: 30px; height: 20px; flex-shrink: 0; }
        .second { width: 30px; height: 20px; flex-shrink: 0; }
        .target { position: absolute; left: 100px; top: 50px; width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="second" class="second" />
            <Panel id="target" class="target" />
        </Row>
    };
    let baseline = compute_layout(&view_node, &baseline_sheet, RenderTarget::new(300, 100));
    let changed = compute_layout(&view_node, &absolute_sheet, RenderTarget::new(300, 100));
    for (left, right) in baseline.nodes().iter().zip(changed.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.source_id, right.source_id);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.stacking_order, right.stacking_order);
        assert_eq!(left.stacking_context, right.stacking_context);
        assert_eq!(left.z_index, right.z_index);
    }
    assert_rect(
        node_by_id(&changed, "first").border_box,
        node_by_id(&baseline, "first").border_box,
    );
    assert_rect(
        node_by_id(&changed, "second").border_box,
        node_by_id(&baseline, "second").border_box,
    );
    assert_rect(
        node_by_id(&changed, "first").border_box,
        Rect::new(0.0, 0.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&changed, "second").border_box,
        Rect::new(30.0, 0.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&changed, "target").border_box,
        Rect::new(100.0, 50.0, 40.0, 20.0),
    );
    assert_rect(
        node_by_id(&baseline, "target").border_box,
        Rect::new(60.0, 0.0, 40.0, 20.0),
    );
    assert_geometry_safe(&changed);
}

#[test]
fn absolute_nodes_follow_z_index_groups_and_source_preorder() {
    let sheet = style! { "
        .root { width: 200px; height: 200px; align-items: flex-start; background-color: #000000; }
        .node { position: absolute; left: 0px; top: 0px; width: 100px; height: 100px; }
        .neg { z-index: -1; background-color: #0000ff; }
        .normal { background-color: #00ff00; }
        .pos_a { z-index: 1; background-color: #ff0000; }
        .pos_b { z-index: 1; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="neg" class="node neg" />
            <Panel id="normal" class="node normal" />
            <Panel id="pos_a" class="node pos_a" />
            <Panel id="pos_b" class="node pos_b" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 200));
    assert_eq!(
        ordered_ids(&tree),
        vec!["<root>", "neg", "normal", "pos_a", "pos_b"]
    );
    let neg = node_by_id(&tree, "neg");
    let normal = node_by_id(&tree, "normal");
    let pos_a = node_by_id(&tree, "pos_a");
    let pos_b = node_by_id(&tree, "pos_b");
    assert_eq!(neg.z_index, ZIndex::Integer(-1));
    assert!(neg.stacking_context);
    assert_eq!(normal.z_index, ZIndex::Auto);
    assert!(!normal.stacking_context);
    assert_eq!(pos_a.z_index, ZIndex::Integer(1));
    assert!(pos_a.stacking_context);
    assert_eq!(pos_b.z_index, ZIndex::Integer(1));
    assert!(pos_b.stacking_context);
    assert!(neg.stacking_order < normal.stacking_order);
    assert!(normal.stacking_order < pos_a.stacking_order);
    assert!(pos_a.stacking_order < pos_b.stacking_order);

    let fills: Vec<Color> = tree
        .display_list()
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.color),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        fills,
        vec![
            Color::rgb(0, 0, 0),
            Color::rgb(0, 0, 255),
            Color::rgb(0, 255, 0),
            Color::rgb(255, 0, 0),
            Color::rgb(255, 255, 0),
        ]
    );
    assert_eq!(tree.hit_test(Point::new(50.0, 50.0)), Some(pos_b.id));
    assert_geometry_safe(&tree);
}

#[test]
fn non_finite_absolute_insets_stay_specified_zero_and_extremes_remain_finite() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                position: Some(Position::Relative),
                ..Style::default()
            },
        ),
        class_rule(
            "nonfinite_both",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(f32::NAN)),
                right: Some(Inset::Px(f32::INFINITY)),
                top: Some(Inset::Px(f32::NEG_INFINITY)),
                bottom: Some(Inset::Px(f32::NAN)),
                ..Style::default()
            },
        ),
        class_rule(
            "nonfinite_end",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(f32::NAN)),
                right: Some(Inset::Px(50.0)),
                top: Some(Inset::Px(f32::INFINITY)),
                bottom: Some(Inset::Px(20.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "nonfinite_percent",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Percent(f32::NAN)),
                right: Some(Inset::Percent(f32::INFINITY)),
                top: Some(Inset::Percent(f32::NAN)),
                bottom: Some(Inset::Px(0.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="nonfinite_both" class="nonfinite_both" />
            <Panel id="nonfinite_end" class="nonfinite_end" />
            <Panel id="nonfinite_percent" class="nonfinite_percent" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "nonfinite_both").border_box,
        Rect::new(0.0, 0.0, 320.0, 200.0),
    );
    assert_rect(
        node_by_id(&tree, "nonfinite_end").border_box,
        Rect::new(0.0, 0.0, 270.0, 180.0),
    );
    assert_rect(
        node_by_id(&tree, "nonfinite_percent").border_box,
        Rect::new(0.0, 0.0, 320.0, 200.0),
    );
    assert_geometry_safe(&tree);

    let extreme_sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "parent",
            Style {
                width: Some(Length::Px(200.0)),
                height: Some(Length::Px(100.0)),
                flex_shrink: Some(0.0),
                align_items: Some(AlignItems::FlexStart),
                position: Some(Position::Relative),
                left: Some(Inset::Px(f32::MAX)),
                top: Some(Inset::Px(-f32::MAX)),
                overflow: Some(rgui_lang::Overflow::Hidden),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(-f32::MAX)),
                right: Some(Inset::Px(f32::MAX)),
                top: Some(Inset::Px(f32::MAX)),
                bottom: Some(Inset::Px(-f32::MAX)),
                margin: Some(f32::MAX),
                padding: Some(f32::MAX),
                min_width: Some(Length::Px(f32::MAX)),
                max_width: Some(Length::Px(f32::MAX)),
                min_height: Some(Length::Percent(f32::MAX)),
                max_height: Some(Length::Percent(f32::MAX)),
                box_sizing: Some(BoxSizing::ContentBox),
                ..Style::default()
            },
        ),
        class_rule(
            "nested",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Percent(f32::MAX)),
                right: Some(Inset::Percent(-f32::MAX)),
                top: Some(Inset::Percent(f32::MAX)),
                bottom: Some(Inset::Percent(-f32::MAX)),
                width: Some(Length::Percent(f32::MAX)),
                height: Some(Length::Px(f32::MAX)),
                z_index: Some(ZIndex::Integer(3)),
                ..Style::default()
            },
        ),
    ]);
    let extreme_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="parent" class="parent">
                <Panel id="extreme" class="extreme" />
                <Panel id="nested" class="nested" />
            </Row>
        </Row>
    };
    let first = compute_layout(&extreme_view, &extreme_sheet, RenderTarget::new(300, 200));
    let second = compute_layout(&extreme_view, &extreme_sheet, RenderTarget::new(300, 200));
    assert_eq!(first, second);
    assert_geometry_safe(&first);
    assert_eq!(first.hit_test(Point::new(f32::NAN, 0.0)), None);
    assert_eq!(first.hit_test(Point::new(0.0, f32::NEG_INFINITY)), None);
}

#[test]
fn complex_absolute_scene_repeats_identically_with_stacking_clipping_and_nonfinite_insets() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "hidden_relative",
            Style {
                width: Some(Length::Px(180.0)),
                height: Some(Length::Px(120.0)),
                padding: Some(10.0),
                flex_shrink: Some(0.0),
                align_items: Some(AlignItems::FlexStart),
                overflow: Some(rgui_lang::Overflow::Hidden),
                position: Some(Position::Relative),
                left: Some(Inset::Px(-15.0)),
                top: Some(Inset::Px(25.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "outer",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(10.0)),
                right: Some(Inset::Px(20.0)),
                top: Some(Inset::Px(10.0)),
                bottom: Some(Inset::Px(20.0)),
                padding: Some(5.0),
                align_items: Some(AlignItems::FlexStart),
                z_index: Some(ZIndex::Integer(-1)),
                ..Style::default()
            },
        ),
        class_rule(
            "inner",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(f32::NAN)),
                right: Some(Inset::Px(f32::INFINITY)),
                top: Some(Inset::Px(f32::MAX)),
                bottom: Some(Inset::Px(-f32::MAX)),
                width: Some(Length::Percent(50.0)),
                height: Some(Length::Px(15.0)),
                z_index: Some(ZIndex::Integer(2)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="hidden_relative" class="hidden_relative">
                <Row id="outer" class="outer">
                    <Panel id="inner" class="inner" />
                </Row>
            </Row>
        </Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    assert_eq!(first.nodes().len(), second.nodes().len());
    assert_eq!(first, second);
    assert_eq!(first.display_list(), second.display_list());
    assert_eq!(ordered_ids(&first), ordered_ids(&second));
    assert_geometry_safe(&first);
}

#[test]
fn ancestor_scroll_translates_absolute_visual_geometry_without_changing_containing_block() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .scroll { position: relative; width: 60px; height: 50px; padding: 5px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .tall { width: 40px; height: 200px; flex-shrink: 0; }
        .absolute { position: absolute; left: 10px; top: 20px; width: 15px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll">
                <Panel id="tall" class="tall" />
                <Panel id="absolute" class="absolute" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let scroll_path = node_by_id(&base, "scroll").source_path.clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 40.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 100),
        &offsets,
    );
    let base_scroll = node_by_id(&base, "scroll");
    let base_absolute = node_by_id(&base, "absolute");
    let scroll = node_by_id(&tree, "scroll");
    let absolute = node_by_id(&tree, "absolute");

    assert_rect(scroll.border_box, base_scroll.border_box);
    assert_rect(scroll.content_box, base_scroll.content_box);
    assert_rect(base_absolute.border_box, Rect::new(15.0, 25.0, 15.0, 10.0));
    assert_rect(absolute.border_box, Rect::new(15.0, -15.0, 15.0, 10.0));
    assert_rect(
        absolute.border_box,
        Rect::new(
            base_absolute.border_box.x,
            base_absolute.border_box.y - 40.0,
            base_absolute.border_box.width,
            base_absolute.border_box.height,
        ),
    );
    assert_geometry_safe(&tree);
}
