use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .expect("missing node")
}

#[test]
fn hit_test_uses_exact_clip_then_inverse_affine_then_local_border_box() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 70px; height: 70px; overflow: clip; }
        .skew { position: absolute; left: 30px; top: 20px; width: 70px; height: 24px; transform-origin: 10px 5px; transform: skew(-30deg, 12deg); z-index: 5; }
        .singular { position: absolute; left: 120px; top: 80px; width: 50px; height: 24px; transform: skew(45deg, 45deg); z-index: 8; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="clip" class="clip"><Panel id="skew" class="skew" /></Column><Panel id="singular" class="singular" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let skew = node_by_id(&tree, "skew");
    let singular = node_by_id(&tree, "singular");
    let inside = skew
        .local_to_final
        .map_point(Point::new(35.0, 12.0))
        .unwrap();
    assert!(skew.border_polygon.contains(inside) && skew.clip_polygon.contains(inside));
    assert_eq!(tree.hit_test(inside), Some(skew.id));
    let local_outside = skew
        .local_to_final
        .map_point(Point::new(-1.0, 12.0))
        .unwrap();
    assert_ne!(tree.hit_test(local_outside), Some(skew.id));
    let aabb_corner = Point::new(skew.border_box.x + 0.5, skew.border_box.y + 0.5);
    assert!(!skew.border_polygon.contains(aabb_corner));
    assert_ne!(tree.hit_test(aabb_corner), Some(skew.id));
    let center = singular
        .local_to_final
        .map_point(Point::new(25.0, 12.0))
        .expect("singular skew origin maps to a finite point");
    assert!(!singular.visible);
    assert_ne!(tree.hit_test(center), Some(singular.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
}
