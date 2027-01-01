use rgui_graphics_core::{ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .expect("missing node")
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-5 * scale,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn skew_polygon_is_exact_and_bounds_only_conservative_aabb() {
    let sheet = style! { "
        .root { width: 240px; height: 180px; }
        .skew { position: absolute; left: 20px; top: 30px; width: 80px; height: 30px; transform-origin: 0px 0px; transform: skew(45deg, 0deg); }
    " };
    let view_node: ViewNode<()> =
        view! { <Row class="root"><Panel id="skew" class="skew" /></Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 180));
    let skew = node_by_id(&tree, "skew");
    let expected = ConvexPolygon::from_rect(skew.local_border_box).transformed(skew.local_to_final);
    assert_eq!(skew.border_polygon, expected);
    assert_close(skew.border_polygon.area(), 80.0 * 30.0);
    assert_eq!(skew.border_box, skew.border_polygon.bounds());
    assert!(skew.border_box.width > 80.0);
    let aabb_corner = Point::new(skew.border_box.right() - 0.5, skew.border_box.y + 0.5);
    assert!(skew.border_box.contains(aabb_corner));
    assert!(!skew.border_polygon.contains(aabb_corner));
    let inside = skew
        .local_to_final
        .map_point(Point::new(40.0, 15.0))
        .unwrap();
    assert!(skew.border_polygon.contains(inside));
}

#[test]
fn clip_margin_expands_local_axes_before_skew_and_nested_clips_intersect_exactly() {
    let sheet = style! { "
        .root { width: 280px; height: 220px; }
        .outer { position: absolute; left: 30px; top: 30px; width: 120px; height: 100px; overflow: hidden; transform: skew(25deg, -8deg); }
        .inner { position: absolute; left: 50px; top: 20px; width: 80px; height: 70px; overflow: clip; overflow-clip-margin: 12px; transform: skew(-15deg, 5deg); }
        .leaf { position: absolute; left: -20px; top: -10px; width: 180px; height: 140px; z-index: 10; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column></Column></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(280, 220));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");
    let outer_polygon =
        ConvexPolygon::from_rect(outer.local_border_box).transformed(outer.local_to_final);
    let inner_expanded = ConvexPolygon::from_rect(Rect::new(-12.0, -12.0, 104.0, 94.0))
        .transformed(inner.local_to_final);
    let expected = outer_polygon
        .intersection(&inner_expanded)
        .intersection(&ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 280.0, 220.0)));
    assert_close(leaf.clip_polygon.area(), expected.area());
    assert_eq!(leaf.clip_rect, leaf.clip_polygon.bounds());
    assert_ne!(leaf.clip_polygon, ConvexPolygon::from_rect(leaf.clip_rect));
    assert!(leaf.visible);
}

#[test]
fn singular_and_extreme_skew_are_finite_invisible_and_never_panic() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .pair { position: absolute; left: 20px; top: 20px; width: 40px; height: 20px; transform: skew(45deg, 45deg); background-color: #ff0000; border-color: #0000ff; border-width: 2px; }
        .relative { position: absolute; left: 80px; top: 20px; width: 40px; height: 20px; transform: skew(30deg, 60deg); background-color: #ff0000; }
        .extreme { position: absolute; left: 140px; top: 20px; width: 40px; height: 20px; transform: skew(90deg, 0deg); background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="pair" class="pair" /><Panel id="relative" class="relative" /><Panel id="extreme" class="extreme" /></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    assert_eq!(first, second);
    for id in ["pair", "relative", "extreme"] {
        let node = node_by_id(&first, id);
        assert!(node.local_to_final.a.is_finite() && node.local_to_final.c.is_finite());
        assert!(node.local_to_final.tx.is_finite() && node.local_to_final.ty.is_finite());
        assert_eq!(node.local_to_final.inverse(), None);
        assert!(!node.visible);
        let local_center = Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        );
        if let Some(point) = node.local_to_final.map_point(local_center) {
            assert_ne!(first.hit_test(point), Some(node.id));
        }
    }
    assert!(first.display_list().commands.is_empty());
}
