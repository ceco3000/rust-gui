use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, Inset, LayoutNode, LayoutTree,
    Length, Position, ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, ViewNode,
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

fn node_clip(node: &LayoutNode) -> Option<Clip> {
    Some(Clip::from_polygon(
        node.clip_rect,
        node.clip_polygon.clone(),
    ))
}

fn command_matches_node(command: &DrawCommand, node: &LayoutNode) -> bool {
    let clip = node_clip(node);
    match command {
        DrawCommand::FillRect(fill) => {
            fill.rect == node.local_border_box
                && fill.affine == node.local_to_final
                && fill.clip == clip
        }
        DrawCommand::StrokeRect(stroke) => {
            stroke.rect == node.local_border_box
                && stroke.affine == node.local_to_final
                && stroke.clip == clip
        }
    }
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

#[test]
fn sticky_matches_static_normal_flow_for_flex_sizing_order_and_gap() {
    let sheet = style! { "
        .root { width: 220px; height: 90px; gap: 10px; align-items: flex-start; }
        .first { order: 2; width: 30px; height: 20px; flex-grow: 1; flex-shrink: 1; }
        .middle { order: 1; width: 40px; height: 20px; flex-grow: 0; flex-shrink: 0; }
        .last { order: 0; width: 50px; height: 20px; flex-grow: 2; flex-shrink: 2; }
        .sticky { position: sticky; left: 12px; top: 8px; }
    " };
    let static_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle" />
            <Panel id="last" class="last" />
        </Row>
    };
    let sticky_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle sticky" />
            <Panel id="last" class="last" />
        </Row>
    };
    let baseline = compute_layout(&static_view, &sheet, RenderTarget::new(220, 90));
    let actual = compute_layout(&sticky_view, &sheet, RenderTarget::new(220, 90));
    let base_middle = node_by_id(&baseline, "middle");
    let sticky_middle = node_by_id(&actual, "middle");
    assert_eq!(sticky_middle.position, Position::Sticky);
    assert_point(sticky_middle.relative_offset, Point::new(0.0, 0.0));
    let baseline_geometry = base_middle.border_box;
    let expected_shift = Point::new(0.0, 8.0);
    assert_rect(
        sticky_middle.border_box,
        Rect::new(
            baseline_geometry.x + expected_shift.x,
            baseline_geometry.y + expected_shift.y,
            baseline_geometry.width,
            baseline_geometry.height,
        ),
    );
    for id in ["first", "last"] {
        assert_rect(
            node_by_id(&actual, id).border_box,
            node_by_id(&baseline, id).border_box,
        );
    }
    assert_eq!(actual.nodes().len(), baseline.nodes().len());
    assert_eq!(
        node_by_id(&actual, "first").source_id.as_deref(),
        Some("first")
    );
    assert_eq!(node_by_id(&actual, "middle").parent, base_middle.parent);
    assert_geometry_safe(&actual);
}

#[test]
fn sticky_start_end_priority_percent_zero_and_non_finite_insets_resolve_deterministically() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .parent { width: 200px; height: 120px; align-items: flex-start; }
        .a { position: sticky; left: 10%; right: 50px; top: 20%; bottom: 10px; width: 20px; height: 20px; flex-shrink: 0; }
        .b { position: sticky; right: 25%; bottom: 15%; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="parent"><Panel id="a" class="a" /><Panel id="b" class="b" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let a = node_by_id(&tree, "a");
    assert_eq!(a.position, Position::Sticky);
    assert_point(a.relative_offset, Point::new(0.0, 0.0));
    assert_rect(a.border_box, Rect::new(32.0, 40.0, 20.0, 20.0));
    assert_geometry_safe(&tree);

    let zero_sheet = style! { "
        .root { width: 0px; height: 0px; }
        .s { position: sticky; left: 50%; top: 50%; width: 20px; height: 20px; }
    " };
    let zero_view: ViewNode<()> = view! { <Row class="root"><Panel id="s" class="s" /></Row> };
    let zero_tree = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(0, 0));
    assert_point(
        node_by_id(&zero_tree, "s").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_geometry_safe(&zero_tree);

    let non_finite = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(200.0)),
                height: Some(Length::Px(120.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "s",
            Style {
                position: Some(Position::Sticky),
                left: Some(Inset::Px(f32::NAN)),
                top: Some(Inset::Px(f32::INFINITY)),
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(20.0)),
                ..Style::default()
            },
        ),
    ]);
    let non_finite_view: ViewNode<()> =
        view! { <Row class="root"><Panel id="s" class="s" /></Row> };
    let non_finite_tree =
        compute_layout(&non_finite_view, &non_finite, RenderTarget::new(200, 120));
    assert_point(
        node_by_id(&non_finite_tree, "s").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_geometry_safe(&non_finite_tree);
}

#[test]
fn sticky_parent_content_box_and_root_viewport_constrain_displacement() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; align-items: flex-start; }
        .parent { margin: 20px; padding: 10px; width: 120px; height: 80px; align-items: flex-start; flex-shrink: 0; }
        .spacer { width: 50px; height: 10px; flex-shrink: 0; }
        .constrained { position: sticky; left: 40px; top: 30px; width: 60px; height: 40px; flex-shrink: 0; }
        .overflowing { position: sticky; left: 80px; top: 10px; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="parent"><Panel class="spacer" /><Panel id="constrained" class="constrained" /><Panel id="overflowing" class="overflowing" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let parent = node_by_id(&tree, "constrained").parent.unwrap();
    assert_rect(
        tree.node(parent).unwrap().content_box,
        Rect::new(30.0, 30.0, 100.0, 60.0),
    );
    assert_rect(
        node_by_id(&tree, "constrained").border_box,
        Rect::new(70.0, 30.0, 60.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "overflowing").border_box,
        Rect::new(110.0, 30.0, 20.0, 20.0),
    );

    let root_sheet = style! { "
        .root { position: sticky; left: 24px; top: 16px; width: 120px; height: 80px; }
    " };
    let root_view: ViewNode<()> = view! { <Row class="root" /> };
    let root_tree = compute_layout(&root_view, &root_sheet, RenderTarget::new(200, 100));
    let root = root_tree.node(root_tree.root()).unwrap();
    assert_rect(root.border_box, Rect::new(24.0, 16.0, 120.0, 80.0));
    assert_geometry_safe(&root_tree);

    let small_parent = style! { "
        .root { width: 300px; height: 200px; align-items: flex-start; }
        .parent { width: 100px; height: 60px; align-items: flex-start; flex-shrink: 0; }
        .child { position: sticky; left: 10px; top: 10px; width: 120px; height: 80px; flex-shrink: 0; }
    " };
    let small_view: ViewNode<()> = view! {
        <Row class="root"><Row class="parent"><Panel id="child" class="child" /></Row></Row>
    };
    let small_tree = compute_layout(&small_view, &small_parent, RenderTarget::new(300, 200));
    assert_rect(
        node_by_id(&small_tree, "child").border_box,
        Rect::new(0.0, 0.0, 120.0, 80.0),
    );
    assert_geometry_safe(&tree);
    assert_geometry_safe(&small_tree);
}

#[test]
fn sticky_negative_insets_auto_and_same_axis_fallback_are_deterministic() {
    let sheet = style! { "
        .root { width: 300px; height: 120px; flex-direction: column; align-items: flex-start; }
        .row { width: 300px; height: 30px; align-items: flex-start; flex-shrink: 0; }
        .spacer { width: 200px; height: 20px; flex-shrink: 0; }
        .negative_px { position: sticky; right: -10px; width: 20px; height: 20px; flex-shrink: 0; }
        .negative_percent { position: sticky; right: -10%; width: 20px; height: 20px; flex-shrink: 0; }
        .auto_fallback { position: sticky; left: auto; right: 10px; width: 20px; height: 20px; flex-shrink: 0; }
        .unspecified { position: sticky; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="row"><Panel class="spacer" /><Panel id="negative_px" class="negative_px" /></Row>
            <Row class="row"><Panel class="spacer" /><Panel id="negative_percent" class="negative_percent" /></Row>
            <Row class="row"><Panel class="spacer" /><Panel id="auto_fallback" class="auto_fallback" /></Row>
            <Row class="row"><Panel class="spacer" /><Panel id="unspecified" class="unspecified" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 120));
    assert_rect(
        node_by_id(&tree, "negative_px").border_box,
        Rect::new(90.0, 0.0, 20.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "negative_percent").border_box,
        Rect::new(90.0, 30.0, 20.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "auto_fallback").border_box,
        Rect::new(70.0, 60.0, 20.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "unspecified").border_box,
        Rect::new(200.0, 90.0, 20.0, 20.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_column_gap_grow_shrink_stretch_and_intrinsic_sizes_match_static() {
    let sheet = style! { "
        .root { width: 180px; height: 160px; flex-direction: column; gap: 8px; align-items: stretch; }
        .first { order: 2; width: 40px; height: 30px; flex-grow: 1; flex-shrink: 1; }
        .middle { order: 1; height: 20px; flex-grow: 0; flex-shrink: 0; }
        .last { order: 0; height: 40px; flex-grow: 2; flex-shrink: 2; }
        .sticky { position: sticky; left: 0px; top: 0px; }
    " };
    let static_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle" />
            <Panel id="last" class="last" />
        </Row>
    };
    let sticky_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="first" class="first" />
            <Panel id="middle" class="middle sticky" />
            <Panel id="last" class="last" />
        </Row>
    };
    let baseline = compute_layout(&static_view, &sheet, RenderTarget::new(220, 200));
    let actual = compute_layout(&sticky_view, &sheet, RenderTarget::new(220, 200));
    for id in ["first", "middle", "last"] {
        assert_rect(
            node_by_id(&actual, id).border_box,
            node_by_id(&baseline, id).border_box,
        );
    }

    let intrinsic_sheet = style! { "
        .root { width: 240px; height: 150px; align-items: flex-start; }
        .auto_parent { padding: 7px; gap: 5px; align-items: stretch; }
        .auto_child { width: 30px; height: 20px; flex-shrink: 0; }
        .sticky { position: sticky; }
    " };
    let static_auto: ViewNode<()> = view! {
        <Row class="root"><Row id="auto_parent" class="auto_parent"><Panel class="auto_child" /><Panel class="auto_child" /><Panel class="auto_child" /></Row></Row>
    };
    let sticky_auto: ViewNode<()> = view! {
        <Row class="root"><Row id="auto_parent" class="auto_parent"><Panel class="auto_child" /><Panel class="auto_child sticky" /><Panel class="auto_child" /></Row></Row>
    };
    let static_tree = compute_layout(&static_auto, &intrinsic_sheet, RenderTarget::new(240, 150));
    let sticky_tree = compute_layout(&sticky_auto, &intrinsic_sheet, RenderTarget::new(240, 150));
    assert_rect(
        node_by_id(&sticky_tree, "auto_parent").border_box,
        node_by_id(&static_tree, "auto_parent").border_box,
    );
    assert_geometry_safe(&actual);
    assert_geometry_safe(&sticky_tree);
}

#[test]
fn sticky_retains_node_ids_source_paths_direct_children_and_source_order() {
    let sheet = style! { "
        .root { width: 220px; height: 120px; gap: 4px; align-items: flex-start; }
        .item { width: 30px; height: 20px; flex-shrink: 0; }
        .sticky { position: sticky; left: 0px; top: 0px; }
    " };
    let baseline_view: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="one" class="item" />
            <Row id="two" class="item"><Panel id="nested" class="item" /></Row>
            <Panel id="three" class="item" />
        </Row>
    };
    let sticky_view: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Panel id="one" class="item" />
            <Row id="two" class="item sticky"><Panel id="nested" class="item" /></Row>
            <Panel id="three" class="item" />
        </Row>
    };
    let baseline = compute_layout(&baseline_view, &sheet, RenderTarget::new(220, 120));
    let actual = compute_layout(&sticky_view, &sheet, RenderTarget::new(220, 120));
    assert_eq!(actual.nodes().len(), baseline.nodes().len());
    for (left, right) in actual.nodes().iter().zip(baseline.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.parent, right.parent);
        assert_eq!(left.children, right.children);
        assert_eq!(left.source_id, right.source_id);
        assert_eq!(left.source_path, right.source_path);
        assert_eq!(left.tag, right.tag);
    }
    let root = node_by_id(&actual, "root");
    assert_eq!(root.children.len(), 3);
    assert_eq!(root.children[1], node_by_id(&actual, "two").id);
    assert_eq!(node_by_id(&actual, "two").source_path, vec![1]);
    assert_eq!(node_by_id(&actual, "nested").source_path, vec![1, 0]);
    assert_eq!(node_by_id(&actual, "two").position, Position::Sticky);
    assert_eq!(
        actual,
        compute_layout(&sticky_view, &sheet, RenderTarget::new(220, 120))
    );
    assert_geometry_safe(&actual);
}

#[test]
fn nested_sticky_thresholds_use_unshifted_normal_flow_geometry() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .outer { position: sticky; left: 60px; top: 40px; width: 160px; height: 90px; padding: 5px; align-items: flex-start; flex-shrink: 0; }
        .inner { position: sticky; left: 20px; top: 20px; width: 30px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="outer" class="outer"><Panel id="inner" class="inner" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    assert_rect(outer.border_box, Rect::new(60.0, 40.0, 160.0, 90.0));
    assert_rect(outer.content_box, Rect::new(65.0, 45.0, 150.0, 80.0));
    assert_rect(inner.border_box, Rect::new(80.0, 60.0, 30.0, 20.0));
    assert_point(inner.relative_offset, Point::new(0.0, 0.0));
    assert_eq!(
        tree,
        compute_layout(&view_node, &sheet, RenderTarget::new(240, 160))
    );
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_displacement_propagates_to_flow_relative_and_absolute_descendants() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .sticky { position: sticky; left: 10px; top: 12px; width: 180px; height: 100px; padding: 5px; align-items: flex-start; }
        .flow { width: 30px; height: 20px; flex-shrink: 0; }
        .relative { position: relative; left: 4px; top: 3px; width: 30px; height: 20px; flex-shrink: 0; }
        .absolute { position: absolute; left: 20px; top: 25px; width: 25px; height: 15px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="sticky" class="sticky">
                <Panel id="flow" class="flow" />
                <Panel id="relative" class="relative" />
                <Panel id="absolute" class="absolute" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky = node_by_id(&tree, "sticky");
    let flow = node_by_id(&tree, "flow");
    let relative = node_by_id(&tree, "relative");
    let absolute = node_by_id(&tree, "absolute");
    assert_eq!(sticky.position, Position::Sticky);
    assert_point(sticky.relative_offset, Point::new(0.0, 0.0));
    assert_rect(sticky.border_box, Rect::new(10.0, 12.0, 180.0, 100.0));
    assert_rect(sticky.content_box, Rect::new(15.0, 17.0, 170.0, 90.0));
    assert_rect(flow.border_box, Rect::new(15.0, 17.0, 30.0, 20.0));
    assert_point(relative.relative_offset, Point::new(4.0, 3.0));
    assert_rect(relative.border_box, Rect::new(49.0, 20.0, 30.0, 20.0));
    assert_eq!(absolute.parent, Some(sticky.id));
    assert_rect(absolute.border_box, Rect::new(35.0, 42.0, 25.0, 15.0));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_ancestor_absolute_containing_block_uses_unshifted_content_box() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .sticky { position: sticky; left: 16px; top: 20px; width: 100px; height: 80px; padding: 10px; align-items: flex-start; }
        .absolute { position: absolute; left: 5px; top: 7px; width: 20px; height: 15px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="sticky" class="sticky"><Panel id="absolute" class="absolute" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky = node_by_id(&tree, "sticky");
    let absolute = node_by_id(&tree, "absolute");
    assert_eq!(absolute.parent, Some(sticky.id));
    assert_rect(sticky.border_box, Rect::new(16.0, 20.0, 100.0, 80.0));
    assert_rect(sticky.content_box, Rect::new(26.0, 30.0, 80.0, 60.0));
    assert_rect(absolute.border_box, Rect::new(31.0, 37.0, 20.0, 15.0));
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_subtree_isolates_ancestor_sticky_shift_but_internal_sticky_still_moves() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .outer { position: sticky; left: 15px; top: 20px; width: 200px; height: 130px; align-items: flex-start; }
        .fixed { position: fixed; left: 40px; top: 30px; width: 120px; height: 90px; align-items: flex-start; }
        .inner_sticky { position: sticky; left: 50px; top: 50px; width: 20px; height: 20px; flex-shrink: 0; }
        .nested_fixed { position: fixed; left: 100px; top: 55px; width: 30px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="outer" class="outer"><Row id="fixed" class="fixed"><Panel id="inner_sticky" class="inner_sticky" /><Panel id="nested_fixed" class="nested_fixed" /></Row></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let outer = node_by_id(&tree, "outer");
    let fixed = node_by_id(&tree, "fixed");
    let inner_sticky = node_by_id(&tree, "inner_sticky");
    let nested_fixed = node_by_id(&tree, "nested_fixed");
    assert_rect(outer.border_box, Rect::new(15.0, 20.0, 200.0, 130.0));
    assert_eq!(fixed.position, Position::Fixed);
    assert_rect(fixed.border_box, Rect::new(40.0, 30.0, 120.0, 90.0));
    assert_eq!(inner_sticky.position, Position::Sticky);
    assert_point(inner_sticky.relative_offset, Point::new(0.0, 0.0));
    assert_rect(inner_sticky.border_box, Rect::new(50.0, 50.0, 20.0, 20.0));
    assert_eq!(nested_fixed.position, Position::Fixed);
    assert_rect(nested_fixed.border_box, Rect::new(100.0, 55.0, 30.0, 20.0));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_clipping_and_stacking_preserve_final_geometry_contract() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; overflow: hidden; align-items: flex-start; }
        .sticky_clip { position: sticky; left: 18px; top: 22px; width: 70px; height: 50px; overflow: hidden; align-items: flex-start; }
        .child { width: 120px; height: 20px; flex-shrink: 0; }
        .z_low { position: sticky; z-index: -1; left: 20px; top: 20px; width: 40px; height: 40px; }
        .z_high { position: sticky; z-index: 1; left: 24px; top: 24px; width: 40px; height: 40px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="sticky_clip" class="sticky_clip"><Panel id="child" class="child" /></Row><Panel id="z_low" class="z_low" /><Panel id="z_high" class="z_high" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky_clip = node_by_id(&tree, "sticky_clip");
    let child = node_by_id(&tree, "child");
    let z_low = node_by_id(&tree, "z_low");
    let z_high = node_by_id(&tree, "z_high");
    assert_eq!(sticky_clip.position, Position::Sticky);
    assert!(!sticky_clip.stacking_context);
    assert_rect(sticky_clip.border_box, Rect::new(18.0, 22.0, 70.0, 50.0));
    assert_rect(child.border_box, Rect::new(18.0, 22.0, 120.0, 20.0));
    assert_rect(child.clip_rect, Rect::new(18.0, 22.0, 70.0, 50.0));
    assert_rect(z_low.border_box, Rect::new(70.0, 20.0, 40.0, 40.0));
    assert_rect(z_high.border_box, Rect::new(110.0, 24.0, 40.0, 40.0));
    assert!(z_high.stacking_order > z_low.stacking_order);
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_does_not_reset_ancestor_hidden_clip_and_moves_visibility_with_viewport() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; overflow: hidden; align-items: flex-start; background-color: #000000; }
        .spacer { width: 150px; height: 20px; flex-shrink: 0; }
        .sticky { position: sticky; left: 0px; width: 30px; height: 20px; flex-shrink: 0; background-color: #ff0000; align-items: flex-start; }
        .leaf { width: 20px; height: 10px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel class="spacer" /><Row id="sticky" class="sticky"><Panel id="leaf" class="leaf" /></Row></Row>
    };
    let large = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let large_sticky = node_by_id(&large, "sticky");
    let large_leaf = node_by_id(&large, "leaf");
    assert_rect(large_sticky.border_box, Rect::new(150.0, 0.0, 30.0, 20.0));
    assert!(large_sticky.visible && large_leaf.visible);
    assert_eq!(large.hit_test(Point::new(152.0, 2.0)), Some(large_leaf.id));
    assert!(large
        .display_list()
        .commands
        .iter()
        .any(|command| command_matches_node(command, large_leaf)));

    let small = compute_layout(&view_node, &sheet, RenderTarget::new(120, 120));
    let small_sticky = node_by_id(&small, "sticky");
    let small_leaf = node_by_id(&small, "leaf");
    assert_rect(small_sticky.clip_rect, Rect::new(0.0, 0.0, 120.0, 120.0));
    assert!(!small_sticky.visible && !small_leaf.visible);
    assert_eq!(small.hit_test(Point::new(152.0, 2.0)), None);
    assert!(!small
        .display_list()
        .commands
        .iter()
        .any(|command| command_matches_node(command, small_leaf)));
    assert_geometry_safe(&large);
    assert_geometry_safe(&small);
}

#[test]
fn sticky_hidden_clip_keeps_ancestor_clip_and_uses_final_border_box() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; align-items: flex-start; }
        .clip { width: 50px; height: 100px; overflow: hidden; align-items: flex-start; flex-shrink: 0; }
        .sticky { position: sticky; left: 10px; top: 0px; width: 80px; height: 40px; flex-shrink: 0; align-items: flex-start; background-color: #ff0000; overflow: hidden; }
        .leaf { width: 80px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Row id="sticky" class="sticky"><Panel id="leaf" class="leaf" /></Row></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    let clip = node_by_id(&tree, "clip");
    let sticky = node_by_id(&tree, "sticky");
    let leaf = node_by_id(&tree, "leaf");
    assert_rect(sticky.border_box, Rect::new(0.0, 0.0, 80.0, 40.0));
    assert_rect(sticky.clip_rect, clip.border_box);
    assert_rect(leaf.clip_rect, Rect::new(0.0, 0.0, 50.0, 40.0));
    assert_eq!(tree.hit_test(Point::new(40.0, 10.0)), Some(leaf.id));
    assert_eq!(tree.hit_test(Point::new(60.0, 10.0)), Some(tree.root()));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_overflow_hidden_final_border_clips_flow_but_fixed_child_escapes() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .sticky { position: sticky; left: 20px; top: 10px; width: 80px; height: 60px; overflow: hidden; align-items: flex-start; flex-shrink: 0; background-color: #0000ff; }
        .flow { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .fixed { position: fixed; left: 100px; top: 30px; width: 30px; height: 20px; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="sticky" class="sticky"><Panel id="flow" class="flow" /><Panel id="fixed" class="fixed" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky = node_by_id(&tree, "sticky");
    let flow = node_by_id(&tree, "flow");
    let fixed = node_by_id(&tree, "fixed");
    assert_rect(sticky.border_box, Rect::new(20.0, 10.0, 80.0, 60.0));
    assert_rect(flow.clip_rect, Rect::new(20.0, 10.0, 80.0, 60.0));
    assert_rect(fixed.border_box, Rect::new(100.0, 30.0, 30.0, 20.0));
    assert_rect(fixed.clip_rect, Rect::new(0.0, 0.0, 240.0, 160.0));
    assert!(fixed.visible);
    assert_eq!(tree.hit_test(Point::new(110.0, 35.0)), Some(fixed.id));
    let list = tree.display_list();
    let fixed_commands: Vec<_> = list
        .commands
        .iter()
        .filter(|command| {
            matches!(command, DrawCommand::FillRect(_)) && command_matches_node(command, fixed)
        })
        .collect();
    assert_eq!(fixed_commands.len(), 1);
    assert!(matches!(
        fixed_commands[0],
        DrawCommand::FillRect(fill) if fill.clip == node_clip(fixed)
    ));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_is_not_stacking_context_and_explicit_z_index_controls_display_and_hit() {
    let sheet = style! { "
        .root { width: 180px; height: 160px; align-items: flex-start; }
        .low { position: sticky; z-index: -1; left: 30px; top: 10px; width: 60px; height: 60px; flex-shrink: 0; background-color: #0000ff; }
        .high { position: sticky; z-index: 1; left: 20px; top: 10px; width: 60px; height: 60px; flex-shrink: 0; background-color: #ff0000; }
        .late { position: sticky; z-index: 1; left: 10px; top: 10px; width: 90px; height: 60px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="low" class="low" /><Panel id="high" class="high" /><Panel id="late" class="late" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 160));
    let low = node_by_id(&tree, "low");
    let high = node_by_id(&tree, "high");
    let late = node_by_id(&tree, "late");
    assert_rect(low.border_box, Rect::new(30.0, 10.0, 60.0, 60.0));
    assert_rect(high.border_box, Rect::new(60.0, 10.0, 60.0, 60.0));
    assert_rect(late.border_box, Rect::new(90.0, 10.0, 90.0, 60.0));
    assert!(low.stacking_context && high.stacking_context && late.stacking_context);
    assert!(late.stacking_order > high.stacking_order);
    assert!(high.stacking_order > low.stacking_order);
    assert_eq!(tree.hit_test(Point::new(100.0, 20.0)), Some(late.id));
    assert_eq!(tree.hit_test(Point::new(70.0, 20.0)), Some(high.id));
    assert_eq!(tree.hit_test(Point::new(40.0, 20.0)), Some(low.id));
    let list = tree.display_list();
    let rank = |node: &LayoutNode| {
        list.commands
            .iter()
            .position(|command| command_matches_node(command, node))
    };
    assert!(rank(low) < rank(high));
    assert!(rank(high) < rank(late));

    let auto_sheet = style! { "
        .root { width: 130px; height: 100px; align-items: flex-start; }
        .a { position: sticky; left: 20px; top: 10px; width: 60px; height: 40px; flex-shrink: 0; background-color: #ff0000; }
        .b { position: sticky; left: 20px; top: 10px; width: 60px; height: 40px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let auto_view: ViewNode<()> = view! {
        <Row class="root"><Panel id="a" class="a" /><Panel id="b" class="b" /></Row>
    };
    let auto_tree = compute_layout(&auto_view, &auto_sheet, RenderTarget::new(130, 100));
    let a = node_by_id(&auto_tree, "a");
    let b = node_by_id(&auto_tree, "b");
    assert!(!a.stacking_context && !b.stacking_context);
    assert!(b.stacking_order > a.stacking_order);
    assert_eq!(auto_tree.hit_test(Point::new(70.0, 20.0)), Some(b.id));
    assert_geometry_safe(&tree);
    assert_geometry_safe(&auto_tree);
}

#[test]
fn extremely_large_and_non_finite_sticky_inputs_remain_finite_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(240.0)),
                height: Some(Length::Px(160.0)),
                overflow: Some(rgui_lang::Overflow::Hidden),
                align_items: Some(rgui_lang::AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "outer",
            Style {
                position: Some(Position::Sticky),
                left: Some(Inset::Percent(f32::MAX)),
                top: Some(Inset::Px(f32::NEG_INFINITY)),
                width: Some(Length::Px(180.0)),
                height: Some(Length::Px(120.0)),
                padding: Some(f32::MAX),
                min_width: Some(Length::Px(f32::MAX)),
                max_height: Some(Length::Percent(f32::MAX)),
                align_items: Some(rgui_lang::AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "inner",
            Style {
                position: Some(Position::Sticky),
                right: Some(Inset::Px(f32::INFINITY)),
                bottom: Some(Inset::Percent(f32::MAX)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(30.0)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="outer" class="outer"><Panel id="inner" class="inner" /></Row></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    assert_eq!(first, second);
    let zero = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    assert_eq!(
        zero,
        compute_layout(&view_node, &sheet, RenderTarget::new(0, 0))
    );
    for tree in [&first, &zero] {
        assert_point(
            node_by_id(tree, "outer").relative_offset,
            Point::new(0.0, 0.0),
        );
        assert_point(
            node_by_id(tree, "inner").relative_offset,
            Point::new(0.0, 0.0),
        );
        assert_geometry_safe(tree);
    }
}

#[test]
fn hit_test_rejects_non_finite_points_and_uses_final_sticky_geometry() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .sticky { position: sticky; left: 40px; top: 30px; width: 80px; height: 60px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="sticky" class="sticky" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let sticky = node_by_id(&tree, "sticky");
    assert_rect(sticky.border_box, Rect::new(40.0, 30.0, 80.0, 60.0));
    assert_eq!(tree.hit_test(Point::new(41.0, 31.0)), Some(sticky.id));
    assert_ne!(tree.hit_test(Point::new(10.0, 10.0)), Some(sticky.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 0.0)), None);
    assert_eq!(tree.hit_test(Point::new(f32::INFINITY, 0.0)), None);
    assert_eq!(tree.hit_test(Point::new(0.0, f32::NEG_INFINITY)), None);
    assert!(tree
        .display_list()
        .commands
        .iter()
        .any(|command| command_matches_node(command, sticky)));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_scroll_container_uses_scrolled_base_geometry_and_clips_to_container() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 50px; height: 50px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .spacer { width: 40px; height: 20px; flex-shrink: 0; }
        .sticky { position: sticky; top: 0px; width: 40px; height: 10px; flex-shrink: 0; }
        .tail { width: 40px; height: 100px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll">
                <Panel id="spacer" class="spacer" />
                <Panel id="sticky" class="sticky" />
                <Panel id="tail" class="tail" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let scroll_path = node_by_id(&base, "scroll").source_path.clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 80),
        &offsets,
    );
    let scroll = node_by_id(&tree, "scroll");
    let sticky = node_by_id(&tree, "sticky");

    assert_rect(scroll.border_box, Rect::new(0.0, 0.0, 50.0, 50.0));
    assert_rect(sticky.border_box, Rect::new(0.0, 0.0, 40.0, 10.0));
    assert_rect(sticky.clip_rect, Rect::new(0.0, 0.0, 50.0, 50.0));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_inside_fixed_subtree_ignores_external_scroll_viewport() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .outer_scroll { width: 80px; height: 50px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .fixed_box { position: fixed; left: 0px; top: 0px; width: 80px; height: 100px; align-items: flex-start; flex-direction: column; }
        .spacer { width: 40px; height: 80px; flex-shrink: 0; }
        .sticky { position: sticky; bottom: 0px; width: 40px; height: 10px; flex-shrink: 0; }
        .tail { width: 40px; height: 100px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer_scroll" class="outer_scroll">
                <Column id="fixed_box" class="fixed_box">
                    <Panel class="spacer" />
                    <Panel id="sticky" class="sticky" />
                    <Panel class="tail" />
                </Column>
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let outer_path = node_by_id(&base, "outer_scroll").source_path.clone();
    let offsets = BTreeMap::from([(outer_path, ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 100),
        &offsets,
    );

    assert_rect(
        node_by_id(&tree, "fixed_box").border_box,
        Rect::new(0.0, 0.0, 80.0, 100.0),
    );
    assert_rect(
        node_by_id(&tree, "sticky").border_box,
        Rect::new(0.0, 80.0, 40.0, 10.0),
    );
    assert_geometry_safe(&tree);
}
