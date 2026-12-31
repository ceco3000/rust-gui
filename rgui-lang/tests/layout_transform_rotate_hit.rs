use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn hit_inverse_maps_to_local_box_and_skips_singular_or_zero_size() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; }
        .rot { position: absolute; left: 70px; top: 30px; width: 80px; height: 20px; transform-origin: 40px 10px; transform: rotate(45deg); z-index: 2; }
        .zero { position: absolute; left: 10px; top: 10px; width: 20px; height: 20px; transform: scale(0); z-index: 3; }
        .collapsed { position: absolute; left: 10px; top: 100px; width: 0px; height: 20px; z-index: 4; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="rot" class="rot" />
            <Panel id="zero" class="zero" />
            <Panel id="collapsed" class="collapsed" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));
    let rot = node_by_id(&tree, "rot");
    let zero = node_by_id(&tree, "zero");
    let collapsed = node_by_id(&tree, "collapsed");
    let local_center = Point::new(40.0, 10.0);
    let final_center = rot.local_to_final.map_point(local_center).unwrap();
    assert_eq!(tree.hit_test(final_center), Some(rot.id));
    let local = rot
        .local_to_final
        .inverse()
        .unwrap()
        .map_point(final_center)
        .unwrap();
    assert!(rot.local_border_box.contains(local));
    let corner = Point::new(rot.border_box.x + 0.5, rot.border_box.y + 0.5);
    assert_ne!(tree.hit_test(corner), Some(rot.id));
    assert!(!zero.visible);
    assert_eq!(tree.hit_test(Point::new(20.0, 20.0)), Some(tree.root()));
    assert!(!collapsed.visible);
    assert_ne!(tree.hit_test(Point::new(10.0, 110.0)), Some(collapsed.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
}
