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
        .unwrap_or_else(|| panic!("missing node {id}"))
}

#[test]
fn final_affine_does_not_write_back_to_flow_or_scroll_solver() {
    let sheet = style! { "
        .root { width: 240px; height: 120px; align-items: flex-start; }
        .outer { width: 100px; height: 20px; flex-shrink: 0; transform: rotate(90deg); }
        .next { width: 50px; height: 20px; flex-shrink: 0; }
        .scroller { width: 40px; height: 30px; overflow: auto; flex-shrink: 0; }
        .wide { width: 120px; height: 10px; flex-shrink: 0; transform: rotate(90deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="outer" class="outer" />
            <Panel id="next" class="next" />
            <Column id="scroller" class="scroller"><Panel id="wide" class="wide" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 120));
    assert_eq!(
        node_by_id(&tree, "next")
            .local_to_final
            .map_point(Point::new(0.0, 0.0)),
        Some(Point::new(100.0, 0.0))
    );
    let scroller_path = node_by_id(&tree, "scroller").source_path.clone();
    let wide = node_by_id(&tree, "wide");
    let wide_local = wide.local_border_box;
    let center_before = wide
        .local_to_final
        .map_point(Point::new(60.0, 5.0))
        .expect("center maps");
    let mut offsets = BTreeMap::new();
    offsets.insert(scroller_path, ScrollOffset { x: 25.0, y: 0.0 });
    let scrolled = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(240, 120),
        &offsets,
    );
    let wide_scrolled = node_by_id(&scrolled, "wide");
    assert_eq!(wide_scrolled.local_border_box, wide_local);
    let center_after = wide_scrolled
        .local_to_final
        .map_point(Point::new(60.0, 5.0))
        .expect("center maps");
    assert_eq!(center_before, Point::new(210.0, 5.0));
    assert_eq!(center_after, Point::new(185.0, 5.0));
}

#[test]
fn fixed_is_isolated_only_without_effective_transform_ancestor() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; }
        .plain { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; }
        .transformed { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; transform: rotate(0deg); }
        .fixed { position: fixed; left: 5px; top: 6px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="plain" class="plain"><Panel id="fixed-plain" class="fixed" /></Column>
            <Column id="transformed" class="transformed"><Panel id="fixed-transformed" class="fixed" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    assert!(tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-plain").id));
    assert!(!tree.is_fixed_viewport_isolated(node_by_id(&tree, "fixed-transformed").id));
    assert_eq!(
        node_by_id(&tree, "fixed-plain")
            .local_to_final
            .map_point(Point::new(0.0, 0.0)),
        Some(Point::new(5.0, 6.0))
    );
}
