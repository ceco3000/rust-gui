use std::collections::BTreeMap;

use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    Overflow, ScrollOffset, Style, StyleQuery, StyleRule, StyleSheet, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3,
        "x: {actual:?} != {expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-3,
        "y: {actual:?} != {expected:?}"
    );
    assert!((actual.width - expected.width).abs() <= 1e-3);
    assert!((actual.height - expected.height).abs() <= 1e-3);
}

fn translated(rect: Rect, dx: f32, dy: f32) -> Rect {
    Rect::new(rect.x + dx, rect.y + dy, rect.width, rect.height)
}

#[test]
fn layout_nodes_preserve_axes_and_expose_conservative_projection() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .x_visible_y_scroll { width: 50px; height: 30px; overflow-x: visible; overflow-y: scroll; flex-shrink: 0; }
        .x_hidden_y_visible { width: 50px; height: 30px; overflow-x: hidden; overflow-y: visible; flex-shrink: 0; }
        .same_auto { width: 50px; height: 30px; overflow: auto; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="mixed-one" class="x_visible_y_scroll" />
            <Column id="mixed-two" class="x_hidden_y_visible" />
            <Column id="same" class="same_auto" />
            <Column id="default" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let mixed_one = node_by_id(&tree, "mixed-one");
    assert_eq!(mixed_one.overflow_x, Overflow::Visible);
    assert_eq!(mixed_one.overflow_y, Overflow::Scroll);
    assert_eq!(mixed_one.overflow, Overflow::Scroll);
    let mixed_two = node_by_id(&tree, "mixed-two");
    assert_eq!(mixed_two.overflow_x, Overflow::Hidden);
    assert_eq!(mixed_two.overflow_y, Overflow::Visible);
    assert_eq!(mixed_two.overflow, Overflow::Hidden);
    assert_eq!(node_by_id(&tree, "same").overflow_x, Overflow::Auto);
    assert_eq!(node_by_id(&tree, "same").overflow_y, Overflow::Auto);
    assert_eq!(node_by_id(&tree, "same").overflow, Overflow::Auto);
    assert_eq!(node_by_id(&tree, "default").overflow_x, Overflow::Visible);
    assert_eq!(node_by_id(&tree, "default").overflow_y, Overflow::Visible);
}

#[test]
fn single_style_axis_fields_override_shorthand_during_normalization() {
    let query = StyleQuery {
        tag: rgui_lang::Tag::Panel,
        id: None,
        classes: &["priority"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![StyleRule {
        selector: rgui_lang::Selector {
            segments: vec![vec![rgui_lang::SelectorPart::Class("priority".into())]],
        },
        style: Style {
            width: Some(rgui_lang::Length::Px(50.0)),
            height: Some(rgui_lang::Length::Px(30.0)),
            overflow: Some(Overflow::Hidden),
            overflow_x: Some(Overflow::Visible),
            overflow_y: None,
            ..Style::default()
        },
    }]);
    let resolved = sheet.resolve(&query);
    assert_eq!(resolved.overflow_x, Some(Overflow::Visible));
    assert_eq!(resolved.overflow_y, None);
    let view_node: ViewNode<()> = view! { <Panel id="priority" class="priority" /> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let node = node_by_id(&tree, "priority");
    assert_eq!(node.overflow_x, Overflow::Visible);
    assert_eq!(node.overflow_y, Overflow::Hidden);
}

#[test]
fn per_axis_ranges_clamp_only_scrollable_axes() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .container { width: 50px; height: 40px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .wide_tall { width: 100px; height: 60px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="container" class="container"><Panel id="target" class="wide_tall" /></Column></Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let path = node_by_id(&base, "container").source_path.clone();
    let explicit = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 80),
        &BTreeMap::from([(path.clone(), ScrollOffset { x: 999.0, y: 999.0 })]),
    );
    assert_eq!(
        explicit.applied_scroll_offset(&path),
        Some(ScrollOffset { x: 50.0, y: 0.0 })
    );
    assert_rect(
        node_by_id(&explicit, "target").border_box,
        translated(node_by_id(&base, "target").border_box, -50.0, 0.0),
    );
}

#[test]
fn nested_axes_accumulate_independently_and_fixed_escapes_ancestor_scroll() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; flex-direction: column; }
        .outer { width: 80px; height: 60px; overflow-x: hidden; overflow-y: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 40px; height: 30px; overflow-x: auto; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .child { width: 100px; height: 120px; flex-shrink: 0; }
        .fixed { position: fixed; left: 60px; top: 10px; width: 30px; height: 20px; overflow-x: scroll; overflow-y: visible; align-items: flex-start; flex-direction: column; }
        .fixed_child { width: 90px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="child" class="child" /></Column>
                <Column id="fixed" class="fixed"><Panel id="fixed-child" class="fixed_child" /></Column>
            </Column>
        </Column>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer_path = node_by_id(&base, "outer").source_path.clone();
    let inner_path = node_by_id(&base, "inner").source_path.clone();
    let fixed_path = node_by_id(&base, "fixed").source_path.clone();
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &BTreeMap::from([
            (outer_path.clone(), ScrollOffset { x: 30.0, y: 20.0 }),
            (inner_path.clone(), ScrollOffset { x: 15.0, y: 50.0 }),
            (fixed_path.clone(), ScrollOffset { x: 10.0, y: 50.0 }),
        ]),
    );
    assert_eq!(
        scrolled.applied_scroll_offset(&outer_path),
        Some(ScrollOffset { x: 0.0, y: 20.0 })
    );
    assert_eq!(
        scrolled.applied_scroll_offset(&inner_path),
        Some(ScrollOffset { x: 15.0, y: 0.0 })
    );
    assert_eq!(
        scrolled.applied_scroll_offset(&fixed_path),
        Some(ScrollOffset { x: 10.0, y: 0.0 })
    );
    assert_rect(
        node_by_id(&scrolled, "fixed").border_box,
        node_by_id(&base, "fixed").border_box,
    );
    let fixed_child = node_by_id(&scrolled, "fixed-child").border_box;
    let expected_fixed_child = translated(node_by_id(&base, "fixed-child").border_box, -10.0, 0.0);
    assert_rect(fixed_child, expected_fixed_child);
    assert!(scrolled
        .hit_test(Point::new(
            node_by_id(&scrolled, "fixed").border_box.x + 2.0,
            node_by_id(&scrolled, "fixed").border_box.y + 2.0,
        ))
        .is_some());
}
