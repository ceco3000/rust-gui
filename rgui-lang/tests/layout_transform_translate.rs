use std::collections::BTreeMap;

use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_point(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3,
        "point x: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-3,
        "point y: actual={actual:?}, expected={expected:?}"
    );
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3,
        "rect x: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-3,
        "rect y: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.width - expected.width).abs() <= 1e-3,
        "rect width: actual={actual:?}, expected={expected:?}"
    );
    assert!(
        (actual.height - expected.height).abs() <= 1e-3,
        "rect height: actual={actual:?}, expected={expected:?}"
    );
}

#[test]
fn nested_translate_propagates_and_records_only_own_translate() {
    let base = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .a { width: 120px; height: 80px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .b { width: 90px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .c { width: 40px; height: 20px; flex-shrink: 0; }
        .sibling { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let shifted = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .a { width: 120px; height: 80px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(10px, 5px); }
        .b { width: 90px; height: 30px; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: translate(-3px, 7px); }
        .c { width: 40px; height: 20px; flex-shrink: 0; transform: translate(4.5px, -2.5px); }
        .sibling { width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="a" class="a">
                <Column id="b" class="b">
                    <Panel id="c" class="c" />
                </Column>
            </Column>
            <Panel id="sibling" class="sibling" />
        </Column>
    };
    let target = RenderTarget::new(200, 120);
    let baseline = compute_layout(&view_node, &base, target);
    let tree = compute_layout(&view_node, &shifted, target);

    assert_eq!(tree.nodes().len(), baseline.nodes().len());
    for id in ["root", "a", "b", "c", "sibling"] {
        let before = node_by_id(&baseline, id);
        let after = node_by_id(&tree, id);
        assert_eq!(after.id, before.id);
        assert_eq!(after.parent, before.parent);
        assert_eq!(after.children, before.children);
        assert_eq!(after.source_path, before.source_path);
        assert_eq!(after.position, before.position);
        assert_eq!(after.z_index, before.z_index);
        assert_eq!(after.border_box.width, before.border_box.width);
        assert_eq!(after.border_box.height, before.border_box.height);
    }

    assert!(node_by_id(&tree, "root").stacking_context);
    assert!(node_by_id(&tree, "a").stacking_context);
    assert!(node_by_id(&tree, "b").stacking_context);
    assert!(node_by_id(&tree, "c").stacking_context);
    assert!(!node_by_id(&tree, "sibling").stacking_context);

    assert_point(node_by_id(&tree, "root").translate, Point::new(0.0, 0.0));
    assert_point(node_by_id(&tree, "a").translate, Point::new(10.0, 5.0));
    assert_point(node_by_id(&tree, "b").translate, Point::new(-3.0, 7.0));
    assert_point(node_by_id(&tree, "c").translate, Point::new(4.5, -2.5));
    assert_rect(
        node_by_id(&tree, "a").border_box,
        Rect::new(10.0, 5.0, 120.0, 80.0),
    );
    assert_rect(
        node_by_id(&tree, "b").border_box,
        Rect::new(7.0, 12.0, 90.0, 30.0),
    );
    assert_rect(
        node_by_id(&tree, "c").border_box,
        Rect::new(11.5, 9.5, 40.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "sibling").border_box,
        node_by_id(&baseline, "sibling").border_box,
    );
}

#[test]
fn absolute_and_relative_descendants_add_translate_without_changing_solution_inputs() {
    let style_sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .anchor { position: relative; left: 20px; top: 10px; width: 180px; height: 100px; flex-shrink: 0; transform: translate(25px, 15px); }
        .relative_child { position: relative; left: 12px; top: -4px; width: 40px; height: 20px; flex-shrink: 0; transform: translate(-2px, 6px); }
        .absolute_child { position: absolute; left: 30px; top: 20px; width: 50px; height: 24px; transform: translate(4px, -3px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative_child" class="relative_child" />
                <Panel id="absolute_child" class="absolute_child" />
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &style_sheet, RenderTarget::new(240, 160));
    let anchor = node_by_id(&tree, "anchor");
    let relative = node_by_id(&tree, "relative_child");
    let absolute = node_by_id(&tree, "absolute_child");

    assert_point(anchor.relative_offset, Point::new(20.0, 10.0));
    assert_point(relative.relative_offset, Point::new(12.0, -4.0));
    assert_point(absolute.relative_offset, Point::new(0.0, 0.0));
    assert_rect(anchor.border_box, Rect::new(45.0, 25.0, 180.0, 100.0));
    assert_rect(relative.border_box, Rect::new(55.0, 27.0, 40.0, 20.0));
    assert_rect(absolute.border_box, Rect::new(79.0, 42.0, 50.0, 24.0));
}

#[test]
fn scroll_range_and_requested_offset_exclude_translate_and_sticky_remains_additive() {
    let sheet = style! { "
        .root { width: 160px; height: 200px; flex-direction: column; align-items: flex-start; }
        .scroll { width: 100px; height: 100px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .tall { width: 60px; height: 160px; flex-shrink: 0; transform: translate(0px, 300px); }
        .sticky { position: sticky; top: 10px; width: 50px; height: 20px; flex-shrink: 0; transform: translate(5px, 7px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroll" class="scroll">
                <Panel id="tall" class="tall" />
                <Panel id="sticky" class="sticky" />
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(160, 200));
    let path = node_by_id(&tree, "scroll").source_path.clone();
    let requested = BTreeMap::from([(path.clone(), ScrollOffset { x: 0.0, y: 500.0 })]);
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(160, 200),
        &requested,
    );
    let applied = scrolled.applied_scroll_offset(&path).unwrap();
    assert!((applied.y - 80.0).abs() <= 1e-3);
    assert_eq!(
        node_by_id(&scrolled, "tall").translate,
        Point::new(0.0, 300.0)
    );
    assert_eq!(
        node_by_id(&scrolled, "sticky").relative_offset,
        Point::new(0.0, 0.0)
    );
    assert!(node_by_id(&scrolled, "sticky").border_box.x.is_finite());
    assert!(node_by_id(&scrolled, "sticky").border_box.y.is_finite());
}

#[test]
fn fixed_under_transform_ancestor_accumulates_ancestor_visual_geometry_and_clip() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 200px; height: 120px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: scroll; transform: translate(40px, 30px); }
        .tall { width: 40px; height: 300px; flex-shrink: 0; }
        .fixed_main { position: fixed; left: 50px; top: 40px; width: 120px; height: 90px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; transform: translate(5px, -3px); }
        .fixed_child { width: 30px; height: 20px; flex-shrink: 0; transform: translate(2px, 1px); }
        .nested_fixed { position: fixed; left: 20px; top: 10px; width: 50px; height: 30px; transform: translate(-4px, 7px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="tall" class="tall" />
                <Column id="fixed_main" class="fixed_main">
                    <Panel id="fixed_child" class="fixed_child" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Column>
            </Column>
        </Column>
    };
    let baseline = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let anchor_path = node_by_id(&baseline, "anchor").source_path.clone();
    let requested = BTreeMap::from([(anchor_path.clone(), ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(320, 200),
        &requested,
    );
    let anchor = node_by_id(&tree, "anchor");
    let fixed_main = node_by_id(&tree, "fixed_main");
    let fixed_child = node_by_id(&tree, "fixed_child");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_eq!(tree.applied_scroll_offset(&anchor_path).unwrap().y, 30.0);
    assert_rect(anchor.border_box, Rect::new(70.0, 50.0, 200.0, 120.0));
    assert_rect(anchor.content_box, Rect::new(80.0, 60.0, 180.0, 100.0));
    assert_eq!(fixed_main.position, rgui_lang::Position::Fixed);
    assert_eq!(fixed_main.clip_rect, anchor.border_box);
    assert_rect(fixed_main.border_box, Rect::new(135.0, 67.0, 120.0, 90.0));
    assert_rect(fixed_main.content_box, Rect::new(135.0, 67.0, 120.0, 90.0));
    assert!(fixed_main.visible);
    assert_rect(fixed_child.border_box, Rect::new(137.0, 68.0, 30.0, 20.0));
    assert_eq!(fixed_child.clip_rect, fixed_main.border_box);
    assert!(fixed_child.visible);
    assert_eq!(nested_fixed.clip_rect, fixed_main.border_box);
    assert_rect(nested_fixed.border_box, Rect::new(151.0, 84.0, 50.0, 30.0));
    assert!(nested_fixed.visible);
    assert_point(fixed_main.translate, Point::new(5.0, -3.0));
    assert_point(fixed_child.translate, Point::new(2.0, 1.0));
    assert_point(nested_fixed.translate, Point::new(-4.0, 7.0));

    let base_fixed = node_by_id(&baseline, "fixed_main");
    assert_eq!(
        (base_fixed.border_box.y, base_fixed.border_box.height),
        (97.0, 90.0)
    );
}

#[test]
fn fixed_without_transform_ancestor_isolates_ancestor_translate_and_nested_fixed() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 200px; height: 120px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow-y: scroll; }
        .tall { width: 40px; height: 300px; flex-shrink: 0; }
        .fixed_main { position: fixed; left: 50px; top: 40px; width: 120px; height: 90px; flex-shrink: 0; flex-direction: column; align-items: flex-start; overflow: clip; }
        .fixed_child { width: 30px; height: 20px; flex-shrink: 0; }
        .nested_fixed { position: fixed; left: 20px; top: 10px; width: 50px; height: 30px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="tall" class="tall" />
                <Column id="fixed_main" class="fixed_main">
                    <Panel id="fixed_child" class="fixed_child" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Column>
            </Column>
        </Column>
    };
    let baseline = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let anchor_path = node_by_id(&baseline, "anchor").source_path.clone();
    let requested = BTreeMap::from([(anchor_path.clone(), ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(320, 200),
        &requested,
    );
    let anchor = node_by_id(&tree, "anchor");
    let fixed_main = node_by_id(&tree, "fixed_main");
    let fixed_child = node_by_id(&tree, "fixed_child");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_eq!(tree.applied_scroll_offset(&anchor_path).unwrap().y, 30.0);
    assert_rect(anchor.border_box, Rect::new(30.0, 20.0, 200.0, 120.0));
    assert_rect(anchor.content_box, Rect::new(40.0, 30.0, 180.0, 100.0));
    assert_eq!(fixed_main.position, rgui_lang::Position::Fixed);
    assert_eq!(fixed_main.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_rect(fixed_main.border_box, Rect::new(50.0, 40.0, 120.0, 90.0));
    assert!(fixed_main.visible);
    assert_rect(fixed_child.border_box, Rect::new(50.0, 40.0, 30.0, 20.0));
    assert_eq!(fixed_child.clip_rect, fixed_main.border_box);
    assert!(fixed_child.visible);
    assert_rect(nested_fixed.border_box, Rect::new(20.0, 10.0, 50.0, 30.0));
    assert_eq!(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(nested_fixed.visible);
    for id in ["anchor", "fixed_main", "fixed_child", "nested_fixed"] {
        let node = node_by_id(&tree, id);
        assert_point(node.translate, Point::new(0.0, 0.0));
    }

    let base_fixed = node_by_id(&baseline, "fixed_main");
    assert_eq!(base_fixed.border_box, fixed_main.border_box);
    assert_eq!(
        node_by_id(&baseline, "nested_fixed").border_box,
        nested_fixed.border_box
    );
}
