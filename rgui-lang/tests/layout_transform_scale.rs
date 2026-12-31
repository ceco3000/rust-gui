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

#[test]
fn centered_explicit_translate_negative_and_zero_scales_are_normalized() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .centered { width: 100px; height: 60px; flex-shrink: 0; transform: scale(2); }
        .explicit { width: 100px; height: 60px; flex-shrink: 0; transform-origin: 10px 20px; transform: scale(2); }
        .translated { width: 40px; height: 20px; flex-shrink: 0; transform-origin: 10px 20px; transform: translate(5px, -3px); }
        .negative { width: 40px; height: 20px; flex-shrink: 0; transform: scale(-1, 0.5); }
        .zero { width: 100px; height: 60px; flex-shrink: 0; transform: scale(0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="centered" class="centered" />
            <Panel id="explicit" class="explicit" />
            <Panel id="translated" class="translated" />
            <Panel id="negative" class="negative" />
            <Panel id="zero" class="zero" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let centered = node_by_id(&tree, "centered");
    assert_eq!(centered.transform_origin, Point::new(50.0, 30.0));
    assert_rect(centered.border_box, Rect::new(-50.0, -30.0, 200.0, 120.0));
    assert_rect(centered.content_box, centered.border_box);
    let explicit = node_by_id(&tree, "explicit");
    assert_eq!(explicit.transform_origin, Point::new(10.0, 20.0));
    assert_rect(explicit.border_box, Rect::new(90.0, -20.0, 200.0, 120.0));
    let translated = node_by_id(&tree, "translated");
    assert_eq!(translated.transform_origin, Point::new(10.0, 20.0));
    assert_rect(translated.border_box, Rect::new(205.0, -3.0, 40.0, 20.0));
    let negative = node_by_id(&tree, "negative");
    assert_rect(negative.border_box, Rect::new(240.0, 5.0, 40.0, 10.0));
    let zero = node_by_id(&tree, "zero");
    assert_eq!((zero.border_box.width, zero.border_box.height), (0.0, 0.0));
    assert!(!zero.visible);
}

#[test]
fn child_own_translate_runs_before_parent_scale_chain() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .parent { width: 100px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: scale(2); }
        .child { width: 50px; height: 30px; flex-shrink: 0; transform: translate(10px, 0px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_rect(
        node_by_id(&tree, "parent").border_box,
        Rect::new(-50.0, -30.0, 200.0, 120.0),
    );
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(-30.0, -30.0, 100.0, 60.0),
    );
}

#[test]
fn parent_relative_displacement_is_applied_once_before_parent_scale_chain() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .parent { position: relative; left: 10px; top: 5px; width: 100px; height: 60px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: scale(2); }
        .child { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    assert_rect(
        node_by_id(&tree, "parent").border_box,
        Rect::new(-40.0, -25.0, 200.0, 120.0),
    );
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(-40.0, -25.0, 80.0, 40.0),
    );
}

#[test]
fn multiple_scaled_ancestors_compose_with_own_scale_and_relative_displacement() {
    let sheet = style! { "
        .root { width: 400px; height: 300px; align-items: flex-start; }
        .outer { width: 100px; height: 50px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(2); }
        .middle { position: relative; left: 10px; top: 5px; width: 60px; height: 40px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(0.5); }
        .leaf { width: 20px; height: 10px; flex-shrink: 0; transform-origin: 0px 0px; transform: scale(3); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="middle" class="middle"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(400, 300));
    assert_rect(
        node_by_id(&tree, "outer").border_box,
        Rect::new(0.0, 0.0, 200.0, 100.0),
    );
    assert_rect(
        node_by_id(&tree, "middle").border_box,
        Rect::new(20.0, 10.0, 60.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "leaf").border_box,
        Rect::new(20.0, 10.0, 60.0, 30.0),
    );
}

#[test]
fn explicit_unit_zero_and_zero_translate_record_normalized_own_fields() {
    let sheet = style! { "
        .root { width: 240px; height: 120px; align-items: flex-start; }
        .base { width: 40px; height: 20px; flex-shrink: 0; }
        .unit { width: 40px; height: 20px; flex-shrink: 0; transform: scale(1); }
        .zero { width: 40px; height: 20px; flex-shrink: 0; transform: scale(0); }
        .shift { width: 40px; height: 20px; flex-shrink: 0; transform: translate(0px, 0px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="base" class="base" />
            <Panel id="unit" class="unit" />
            <Panel id="zero" class="zero" />
            <Panel id="shift" class="shift" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    let base = node_by_id(&tree, "base");
    assert_eq!(base.translate, Point::new(0.0, 0.0));
    assert_eq!(base.scale, Point::new(1.0, 1.0));
    assert_eq!(base.transform_origin, Point::new(20.0, 10.0));

    let unit = node_by_id(&tree, "unit");
    assert_eq!(unit.translate, Point::new(0.0, 0.0));
    assert_eq!(unit.scale, Point::new(1.0, 1.0));
    assert_rect(unit.border_box, Rect::new(40.0, 0.0, 40.0, 20.0));

    let zero = node_by_id(&tree, "zero");
    assert_eq!(zero.translate, Point::new(0.0, 0.0));
    assert_eq!(zero.scale, Point::new(0.0, 0.0));
    assert_eq!(zero.transform_origin, Point::new(20.0, 10.0));
    assert_rect(zero.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(zero.border_polygon.area(), 0.0);
    assert!(!zero.visible);

    let shift = node_by_id(&tree, "shift");
    assert_eq!(shift.translate, Point::new(0.0, 0.0));
    assert_eq!(shift.scale, Point::new(1.0, 1.0));
    assert_rect(shift.border_box, Rect::new(120.0, 0.0, 40.0, 20.0));
}

#[test]
fn sticky_displacement_enters_scaled_chain_once_for_node_and_child() {
    let sheet = style! { "
        .root { width: 320px; height: 240px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 80px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(2); }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform-origin: 0px 0px; transform: scale(0.5); }
        .leaf { width: 20px; height: 10px; flex-shrink: 0; }
        .tall { width: 60px; height: 160px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroll" class="scroll">
                <Column id="sticky" class="sticky"><Panel id="leaf" class="leaf" /></Column>
                <Panel id="tall" class="tall" />
            </Column>
        </Column>
    };
    let target = RenderTarget::new(320, 240);
    let initial = compute_layout(&view_node, &sheet, target);
    let scroll_path = node_by_id(&initial, "scroll").source_path.clone();
    let offsets = BTreeMap::from([(scroll_path.clone(), ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &sheet, target, &offsets);
    assert_eq!(
        tree.applied_scroll_offset(&scroll_path),
        Some(ScrollOffset { x: 0.0, y: 30.0 })
    );
    assert_rect(
        node_by_id(&tree, "scroll").border_box,
        Rect::new(0.0, 0.0, 200.0, 160.0),
    );
    let sticky = node_by_id(&tree, "sticky");
    assert_eq!(sticky.relative_offset, Point::new(0.0, 0.0));
    assert_rect(sticky.border_box, Rect::new(0.0, 20.0, 50.0, 20.0));
    assert_rect(
        node_by_id(&tree, "leaf").border_box,
        Rect::new(0.0, 20.0, 20.0, 10.0),
    );
}
