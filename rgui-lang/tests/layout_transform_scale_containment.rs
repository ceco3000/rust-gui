use std::collections::BTreeMap;

use rgui_graphics_core::{Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree, Point,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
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

fn assert_point(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3 && (actual.y - expected.y).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

#[test]
fn scale_does_not_change_layout_scroll_sticky_inputs_or_tree_relationships() {
    let baseline = style! { "
        .root { width: 240px; height: 180px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 80px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .tall { width: 60px; height: 160px; flex-shrink: 0; }
        .leaf { width: 20px; height: 10px; flex-shrink: 0; }
        .sibling { width: 30px; height: 15px; flex-shrink: 0; }
    " };
    let scaled = style! { "
        .root { width: 240px; height: 180px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 80px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(2); }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(0.5); }
        .tall { width: 60px; height: 160px; flex-shrink: 0; transform-origin: 0px 0px; transform: scale(3); }
        .leaf { width: 20px; height: 10px; flex-shrink: 0; }
        .sibling { width: 30px; height: 15px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="scroll" class="scroll">
                <Column id="sticky" class="sticky"><Panel id="leaf" class="leaf" /></Column>
                <Panel id="tall" class="tall" />
            </Column>
            <Panel id="sibling" class="sibling" />
        </Column>
    };
    let target = RenderTarget::new(240, 180);
    let base_tree = compute_layout(&view_node, &baseline, target);
    let scale_tree = compute_layout(&view_node, &scaled, target);

    assert_eq!(scale_tree.nodes().len(), base_tree.nodes().len());
    for base in base_tree.nodes() {
        let id = base.source_id.as_deref().unwrap();
        let transformed = node_by_id(&scale_tree, id);
        assert_eq!(transformed.id, base.id);
        assert_eq!(transformed.parent, base.parent);
        assert_eq!(transformed.children, base.children);
        assert_eq!(transformed.source_path, base.source_path);
        assert_eq!(transformed.position, base.position);
        assert_eq!(transformed.relative_offset, base.relative_offset);
    }

    let scroll_path = node_by_id(&base_tree, "scroll").source_path.clone();
    let mut offsets = BTreeMap::from([(scroll_path.clone(), ScrollOffset { x: 0.0, y: 500.0 })]);
    let base_clamped = compute_layout_with_scroll_offsets(&view_node, &baseline, target, &offsets);
    let scale_clamped = compute_layout_with_scroll_offsets(&view_node, &scaled, target, &offsets);
    assert_eq!(
        base_clamped.applied_scroll_offset(&scroll_path),
        Some(ScrollOffset { x: 0.0, y: 100.0 })
    );
    assert_eq!(
        scale_clamped.applied_scroll_offset(&scroll_path),
        base_clamped.applied_scroll_offset(&scroll_path)
    );

    offsets.insert(scroll_path.clone(), ScrollOffset { x: 0.0, y: 30.0 });
    let base_scrolled = compute_layout_with_scroll_offsets(&view_node, &baseline, target, &offsets);
    let scale_scrolled = compute_layout_with_scroll_offsets(&view_node, &scaled, target, &offsets);
    assert_eq!(
        scale_scrolled.applied_scroll_offset(&scroll_path),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );
    assert_eq!(
        scale_scrolled.applied_scroll_offset(&scroll_path),
        base_scrolled.applied_scroll_offset(&scroll_path)
    );
    assert_rect(
        node_by_id(&base_scrolled, "sticky").border_box,
        Rect::new(0.0, 10.0, 50.0, 20.0),
    );
    assert_rect(
        node_by_id(&scale_scrolled, "sticky").border_box,
        Rect::new(0.0, 20.0, 50.0, 20.0),
    );
    assert_rect(
        node_by_id(&scale_scrolled, "leaf").border_box,
        Rect::new(0.0, 20.0, 20.0, 10.0),
    );
    assert_rect(
        node_by_id(&scale_tree, "sibling").border_box,
        node_by_id(&base_tree, "sibling").border_box,
    );
    assert_point(
        node_by_id(&scale_tree, "scroll").scale,
        Point::new(2.0, 2.0),
    );
    assert_point(
        node_by_id(&scale_tree, "sticky").scale,
        Point::new(0.5, 0.5),
    );
    assert_point(node_by_id(&scale_tree, "tall").scale, Point::new(3.0, 3.0));
}

#[test]
fn scaled_static_ancestor_solves_absolute_child_from_unscaled_content_box() {
    let baseline = style! { "
        .root { width: 300px; height: 200px; align-items: flex-start; }
        .anchor { width: 120px; height: 80px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .absolute { position: absolute; left: 10%; top: 5px; width: 50%; height: 25%; }
        .sibling { width: 40px; height: 10px; flex-shrink: 0; }
    " };
    let scaled = style! { "
        .root { width: 300px; height: 200px; align-items: flex-start; }
        .anchor { width: 120px; height: 80px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(2); }
        .absolute { position: absolute; left: 10%; top: 5px; width: 50%; height: 25%; }
        .sibling { width: 40px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="anchor" class="anchor">
                <Panel id="absolute" class="absolute" />
                <Panel id="sibling" class="sibling" />
            </Column>
        </Row>
    };
    let target = RenderTarget::new(300, 200);
    let base_tree = compute_layout(&view_node, &baseline, target);
    let scale_tree = compute_layout(&view_node, &scaled, target);
    let base_absolute = node_by_id(&base_tree, "absolute");
    let scaled_absolute = node_by_id(&scale_tree, "absolute");

    assert_rect(base_absolute.border_box, Rect::new(30.0, 5.0, 150.0, 50.0));
    assert_point(base_absolute.transform_origin, Point::new(75.0, 25.0));
    assert_rect(
        scaled_absolute.border_box,
        Rect::new(40.0, 30.0, 100.0, 30.0),
    );
    assert_point(scaled_absolute.transform_origin, Point::new(25.0, 7.5));
    assert_eq!(scaled_absolute.parent, base_absolute.parent);
    assert_eq!(scaled_absolute.source_path, base_absolute.source_path);

    assert_point(
        node_by_id(&scale_tree, "sibling").transform_origin,
        Point::new(20.0, 5.0),
    );
    assert_rect(
        node_by_id(&scale_tree, "sibling").border_box,
        Rect::new(20.0, 20.0, 80.0, 20.0),
    );
}

#[test]
fn effective_transforms_create_contexts_and_containing_blocks_while_origin_alone_does_not() {
    let sheet = style! { "
        .root { width: 500px; height: 200px; align-items: flex-start; }
        .plain { width: 50px; height: 20px; flex-shrink: 0; }
        .origin_only { width: 100px; height: 60px; flex-shrink: 0; transform-origin: 10px 20px; }
        .unit { width: 100px; height: 60px; flex-shrink: 0; transform: scale(1); }
        .zero { width: 120px; height: 80px; flex-shrink: 0; transform: scale(0); }
        .shift { width: 80px; height: 40px; flex-shrink: 0; transform: translate(0px, 0px); }
        .absolute { position: absolute; left: 0px; top: 0px; width: 50%; height: 25%; }
        .fixed { position: fixed; right: 0px; bottom: 0px; width: 20px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="plain" class="plain">
                <Panel id="plain_abs" class="absolute" />
                <Panel id="plain_fixed" class="fixed" />
            </Column>
            <Column id="origin_only" class="origin_only">
                <Panel id="origin_abs" class="absolute" />
                <Panel id="origin_fixed" class="fixed" />
            </Column>
            <Column id="unit" class="unit">
                <Panel id="unit_abs" class="absolute" />
                <Panel id="unit_fixed" class="fixed" />
            </Column>
            <Column id="zero" class="zero">
                <Panel id="zero_abs" class="absolute" />
                <Panel id="zero_fixed" class="fixed" />
            </Column>
            <Column id="shift" class="shift">
                <Panel id="shift_abs" class="absolute" />
                <Panel id="shift_fixed" class="fixed" />
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(500, 200));

    assert!(node_by_id(&tree, "root").stacking_context);
    assert!(!node_by_id(&tree, "plain").stacking_context);
    assert!(!node_by_id(&tree, "origin_only").stacking_context);
    assert!(node_by_id(&tree, "unit").stacking_context);
    assert!(node_by_id(&tree, "zero").stacking_context);
    assert!(node_by_id(&tree, "shift").stacking_context);
    assert_point(
        node_by_id(&tree, "origin_only").transform_origin,
        Point::new(10.0, 20.0),
    );

    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "plain_fixed").id));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "origin_fixed").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "unit_fixed").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "zero_fixed").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "shift_fixed").id));

    assert_rect(
        node_by_id(&tree, "plain_abs").border_box,
        Rect::new(0.0, 0.0, 250.0, 50.0),
    );
    assert_rect(
        node_by_id(&tree, "origin_abs").border_box,
        Rect::new(0.0, 0.0, 250.0, 50.0),
    );
    assert_point(
        node_by_id(&tree, "origin_abs").transform_origin,
        Point::new(125.0, 25.0),
    );
    assert_rect(
        node_by_id(&tree, "plain_fixed").border_box,
        Rect::new(480.0, 190.0, 20.0, 10.0),
    );
    assert_rect(
        node_by_id(&tree, "origin_fixed").border_box,
        Rect::new(480.0, 190.0, 20.0, 10.0),
    );

    assert_rect(
        node_by_id(&tree, "unit_abs").border_box,
        Rect::new(150.0, 0.0, 50.0, 15.0),
    );
    assert_point(
        node_by_id(&tree, "unit_abs").transform_origin,
        Point::new(25.0, 7.5),
    );
    assert_rect(
        node_by_id(&tree, "unit_fixed").border_box,
        Rect::new(230.0, 50.0, 20.0, 10.0),
    );

    assert_point(
        node_by_id(&tree, "zero_abs").transform_origin,
        Point::new(30.0, 10.0),
    );
    assert_rect(
        node_by_id(&tree, "zero_abs").border_box,
        Rect::new(0.0, 0.0, 0.0, 0.0),
    );
    assert_eq!(
        node_by_id(&tree, "zero_abs")
            .local_to_final
            .map_point(Point::new(0.0, 0.0)),
        Some(Point::new(310.0, 40.0))
    );
    assert!(!node_by_id(&tree, "zero_abs").visible);
    assert_rect(
        node_by_id(&tree, "zero_fixed").border_box,
        Rect::new(0.0, 0.0, 0.0, 0.0),
    );
    assert_eq!(
        node_by_id(&tree, "zero_fixed")
            .local_to_final
            .map_point(Point::new(0.0, 0.0)),
        Some(Point::new(310.0, 40.0))
    );
    assert!(!node_by_id(&tree, "zero_fixed").visible);

    assert_rect(
        node_by_id(&tree, "shift_abs").border_box,
        Rect::new(370.0, 0.0, 40.0, 10.0),
    );
    assert_point(
        node_by_id(&tree, "shift_abs").transform_origin,
        Point::new(20.0, 5.0),
    );
    assert_rect(
        node_by_id(&tree, "shift_fixed").border_box,
        Rect::new(430.0, 30.0, 20.0, 10.0),
    );
}

#[test]
fn fixed_node_isolates_untransformed_ancestor_but_consumes_scaled_ancestor_chain_and_clip() {
    let untransformed = style! { "
        .root { width: 600px; height: 400px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 200px; height: 120px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: scroll; }
        .tall { width: 40px; height: 300px; flex-shrink: 0; }
        .fixed { position: fixed; left: 50px; top: 40px; width: 120px; height: 90px; flex-shrink: 0; }
    " };
    let scaled = style! { "
        .root { width: 600px; height: 400px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 200px; height: 120px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: scroll; transform-origin: 0px 0px; transform: scale(2); }
        .tall { width: 40px; height: 300px; flex-shrink: 0; }
        .fixed { position: fixed; left: 50px; top: 40px; width: 120px; height: 90px; flex-shrink: 0; transform-origin: 0px 0px; transform: scale(0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="anchor" class="anchor">
                <Panel id="tall" class="tall" />
                <Panel id="fixed" class="fixed" />
            </Column>
        </Column>
    };
    let target = RenderTarget::new(600, 400);
    let base_tree = compute_layout(&view_node, &untransformed, target);
    let anchor_path = node_by_id(&base_tree, "anchor").source_path.clone();
    let offsets = BTreeMap::from([(anchor_path.clone(), ScrollOffset { x: 0.0, y: 30.0 })]);
    let base = compute_layout_with_scroll_offsets(&view_node, &untransformed, target, &offsets);
    let transformed = compute_layout_with_scroll_offsets(&view_node, &scaled, target, &offsets);

    assert_eq!(base.applied_scroll_offset(&anchor_path).unwrap().y, 30.0);
    assert_eq!(
        transformed.applied_scroll_offset(&anchor_path).unwrap().y,
        30.0
    );
    let base_fixed = node_by_id(&base, "fixed");
    assert!(base.is_fixed_viewport_isolated(base_fixed.id));
    assert_rect(base_fixed.border_box, Rect::new(50.0, 40.0, 120.0, 90.0));
    assert_rect(base_fixed.clip_rect, Rect::new(0.0, 0.0, 600.0, 400.0));
    assert_point(base_fixed.transform_origin, Point::new(60.0, 45.0));

    let anchor = node_by_id(&transformed, "anchor");
    let fixed = node_by_id(&transformed, "fixed");
    assert!(!transformed.is_fixed_viewport_isolated(fixed.id));
    assert_rect(anchor.border_box, Rect::new(30.0, 20.0, 400.0, 240.0));
    assert_rect(fixed.border_box, Rect::new(150.0, 60.0, 120.0, 90.0));
    assert_rect(fixed.clip_rect, anchor.border_box);
    assert_point(fixed.transform_origin, Point::new(0.0, 0.0));
    assert!(fixed.visible);
}
