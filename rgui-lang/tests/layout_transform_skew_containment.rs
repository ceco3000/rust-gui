use std::collections::BTreeMap;

use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .expect("missing node")
}

fn assert_same_layout_inputs(left: &LayoutTree, right: &LayoutTree) {
    assert_eq!(left.nodes().len(), right.nodes().len());
    for (a, b) in left.nodes().iter().zip(right.nodes()) {
        assert_eq!(
            (a.id, a.parent, &a.children, a.source_path.as_slice()),
            (b.id, b.parent, &b.children, b.source_path.as_slice())
        );
        assert_eq!(a.local_border_box, b.local_border_box);
        assert_eq!(a.local_content_box, b.local_content_box);
        assert_eq!(a.relative_offset, b.relative_offset);
        assert_eq!(
            (a.overflow_x, a.overflow_y, a.overflow_clip_margin),
            (b.overflow_x, b.overflow_y, b.overflow_clip_margin)
        );
    }
}

#[test]
fn skew_does_not_write_back_to_flow_scroll_or_relative_solver() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="outer" class="outer" /><Panel id="sibling" class="sibling" />
            <Column id="scroller" class="scroller"><Panel id="wide" class="wide" /></Column>
        </Row>
    };
    let plain = style! { "
        .root { width: 260px; height: 120px; align-items: flex-start; }
        .outer { width: 100px; height: 20px; flex-shrink: 0; }
        .sibling { width: 50px; height: 20px; flex-shrink: 0; }
        .scroller { width: 60px; height: 40px; overflow: auto; flex-shrink: 0; }
        .wide { width: 140px; height: 20px; flex-shrink: 0; position: relative; left: 8px; }
    " };
    let skewed = style! { "
        .root { width: 260px; height: 120px; align-items: flex-start; }
        .outer { width: 100px; height: 20px; flex-shrink: 0; transform-origin: 3px 4px; transform: skew(45deg, -10deg); }
        .sibling { width: 50px; height: 20px; flex-shrink: 0; }
        .scroller { width: 60px; height: 40px; overflow: auto; flex-shrink: 0; }
        .wide { width: 140px; height: 20px; flex-shrink: 0; position: relative; left: 8px; transform: skew(25deg, 0deg); }
    " };
    let plain_tree = compute_layout(&view_node, &plain, RenderTarget::new(260, 120));
    let skew_tree = compute_layout(&view_node, &skewed, RenderTarget::new(260, 120));
    assert_same_layout_inputs(&plain_tree, &skew_tree);
    assert_eq!(
        node_by_id(&plain_tree, "outer").transform_origin,
        Point::new(50.0, 10.0)
    );
    assert_eq!(
        node_by_id(&skew_tree, "outer").transform_origin,
        Point::new(3.0, 4.0)
    );
    assert_eq!(
        node_by_id(&skew_tree, "sibling")
            .local_to_final
            .map_point(Point::new(0.0, 0.0)),
        Some(Point::new(100.0, 0.0))
    );
    let scroller_path = node_by_id(&skew_tree, "scroller").source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(scroller_path, ScrollOffset { x: 30.0, y: 0.0 });
    let scrolled_plain = compute_layout_with_scroll_offsets(
        &view_node,
        &plain,
        RenderTarget::new(260, 120),
        &offsets,
    );
    let scrolled_skew = compute_layout_with_scroll_offsets(
        &view_node,
        &skewed,
        RenderTarget::new(260, 120),
        &offsets,
    );
    assert_same_layout_inputs(&scrolled_plain, &scrolled_skew);
    assert_eq!(
        node_by_id(&scrolled_skew, "wide").relative_offset,
        Point::new(8.0, 0.0)
    );
}

#[test]
fn zero_skew_establishes_transform_block_and_blocks_fixed_viewport_isolation() {
    let sheet = style! { "
        .root { width: 220px; height: 160px; }
        .plain { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; }
        .zero { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; transform: skew(0deg, 0deg); }
        .origin { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; transform-origin: 10px 10px; }
        .fixed { position: fixed; left: 5px; top: 6px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="plain" class="plain"><Panel id="fixed-plain" class="fixed" /></Column>
            <Column id="zero" class="zero"><Panel id="fixed-zero" class="fixed" /></Column>
            <Column id="origin" class="origin"><Panel id="fixed-origin" class="fixed" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(220, 160));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-plain").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-zero").id));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-origin").id));
}
