use rgui_graphics_core::{ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-5 * scale,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn rotated_ancestor_clip_is_exact_polygon_and_margin_expands_in_local_axis() {
    let view_node: ViewNode<()> = view! {
        <Row id="root" class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tight = style! { "
        .root { width: 200px; height: 200px; }
        .parent { position: absolute; left: 40px; top: 40px; width: 100px; height: 100px; overflow: hidden; transform: rotate(45deg); }
        .child { position: absolute; left: 90px; top: 0px; width: 30px; height: 30px; z-index: 10; }
    " };
    let expanded = style! { "
        .root { width: 200px; height: 200px; }
        .parent { position: absolute; left: 40px; top: 40px; width: 100px; height: 100px; overflow: clip; overflow-clip-margin: 12px; transform: rotate(45deg); }
        .child { position: absolute; left: 90px; top: 0px; width: 30px; height: 30px; z-index: 10; }
    " };
    let tight_tree = compute_layout(&view_node, &tight, RenderTarget::new(200, 200));
    let expanded_tree = compute_layout(&view_node, &expanded, RenderTarget::new(200, 200));
    let tight_child = node_by_id(&tight_tree, "child");
    let expanded_child = node_by_id(&expanded_tree, "child");
    assert_eq!(tight_child.clip_rect, tight_child.clip_polygon.bounds());
    assert!(expanded_child.clip_polygon.area() > tight_child.clip_polygon.area());
    assert_ne!(expanded_child.clip_polygon, tight_child.clip_polygon);
    assert!(tight_child.visible);
    let bounds = tight_child.border_polygon.bounds();
    let mut saw_exact_clip_rejection = false;
    for yi in 0..20 {
        for xi in 0..20 {
            let point = Point::new(
                bounds.x + bounds.width * (xi as f32 + 0.5) / 20.0,
                bounds.y + bounds.height * (yi as f32 + 0.5) / 20.0,
            );
            if tight_child.border_polygon.contains(point)
                && !tight_child.clip_polygon.contains(point)
            {
                saw_exact_clip_rejection = true;
                assert_ne!(tight_tree.hit_test(point), Some(tight_child.id));
            }
        }
    }
    assert!(
        saw_exact_clip_rejection,
        "fixture must include border-inside but clip-outside points"
    );
}

#[test]
fn nested_rotated_ancestors_intersect_clip_polygons_without_aabb_hit_fallbacks() {
    let sheet = style! { "
        .root { width: 280px; height: 260px; }
        .outer { position: absolute; left: 30px; top: 30px; width: 120px; height: 120px; overflow: hidden; transform-origin: 60px 60px; transform: rotate(30deg); }
        .inner { position: absolute; left: 70px; top: 30px; width: 80px; height: 80px; overflow: hidden; transform-origin: 40px 40px; transform: rotate(-15deg); }
        .leaf { position: absolute; left: -20px; top: -10px; width: 180px; height: 140px; z-index: 10; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(280, 260));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");
    let outer_polygon =
        ConvexPolygon::from_rect(outer.local_border_box).transformed(outer.local_to_final);
    let inner_polygon =
        ConvexPolygon::from_rect(inner.local_border_box).transformed(inner.local_to_final);
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 280.0, 260.0));
    let expected = outer_polygon
        .intersection(&inner_polygon)
        .intersection(&viewport);
    assert_close(leaf.clip_polygon.area(), expected.area());
    assert!(leaf.clip_polygon.area() < outer_polygon.area());
    assert!(leaf.clip_polygon.area() < inner_polygon.area());
    assert_eq!(leaf.clip_rect, leaf.clip_polygon.bounds());
    assert!(leaf.visible);

    let center = expected
        .vertices()
        .iter()
        .copied()
        .fold(Point::new(0.0, 0.0), |sum, point| {
            Point::new(sum.x + point.x, sum.y + point.y)
        });
    let center = Point::new(
        center.x / expected.vertices().len() as f32,
        center.y / expected.vertices().len() as f32,
    );
    assert!(expected.contains(center));
    assert!(leaf.clip_polygon.contains(center));
    assert!(leaf.border_polygon.contains(center));
    assert_eq!(tree.hit_test(center), Some(leaf.id));

    let aabb_corner = Point::new(leaf.border_box.x + 0.5, leaf.border_box.y + 0.5);
    assert!(!leaf.border_polygon.contains(aabb_corner));
    assert_ne!(tree.hit_test(aabb_corner), Some(leaf.id));
}

#[test]
fn per_axis_overflow_clips_independently_in_local_axes() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let x_clipped = style! { "
        .root { width: 300px; height: 200px; }
        .parent { position: absolute; left: 40px; top: 30px; width: 100px; height: 60px; overflow-x: hidden; overflow-y: visible; transform: rotate(30deg); }
        .child { position: absolute; left: -20px; top: -20px; width: 180px; height: 120px; z-index: 10; }
    " };
    let y_clipped = style! { "
        .root { width: 300px; height: 200px; }
        .parent { position: absolute; left: 40px; top: 30px; width: 100px; height: 60px; overflow-x: visible; overflow-y: hidden; transform: rotate(30deg); }
        .child { position: absolute; left: -20px; top: -20px; width: 180px; height: 120px; z-index: 10; }
    " };
    let x_tree = compute_layout(&view_node, &x_clipped, RenderTarget::new(300, 200));
    let y_tree = compute_layout(&view_node, &y_clipped, RenderTarget::new(300, 200));
    let x_parent = node_by_id(&x_tree, "parent");
    let y_parent = node_by_id(&y_tree, "parent");
    let x_child = node_by_id(&x_tree, "child");
    let y_child = node_by_id(&y_tree, "child");
    assert_ne!(x_child.clip_polygon, y_child.clip_polygon);

    let above_y_band = x_parent
        .local_to_final
        .map_point(Point::new(50.0, -20.0))
        .unwrap();
    assert!(x_child.clip_polygon.contains(above_y_band));
    assert!(!y_child.clip_polygon.contains(above_y_band));

    let beyond_x_band = y_parent
        .local_to_final
        .map_point(Point::new(120.0, 30.0))
        .unwrap();
    assert!(!x_child.clip_polygon.contains(beyond_x_band));
    assert!(y_child.clip_polygon.contains(beyond_x_band));
}

#[test]
fn clip_margin_expands_local_axes_before_affine_mapping() {
    let sheet = style! { "
        .root { width: 260px; height: 220px; }
        .parent { position: absolute; left: 60px; top: 40px; width: 100px; height: 70px; overflow: clip; overflow-clip-margin: 10px; transform-origin: 50px 35px; transform: rotate(45deg); }
        .child { position: absolute; left: 0px; top: 0px; width: 10px; height: 10px; z-index: 10; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 220));
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");
    let expected = ConvexPolygon::from_rect(Rect::new(-10.0, -10.0, 120.0, 90.0))
        .transformed(parent.local_to_final)
        .intersection(&ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 260.0, 220.0)));
    assert_close(child.clip_polygon.area(), expected.area());
    assert_eq!(child.clip_rect, child.clip_polygon.bounds());
    assert_ne!(
        child.clip_polygon,
        ConvexPolygon::from_rect(child.clip_rect),
        "clip margin must rotate with the local axes instead of expanding screen AABB"
    );
    for (local, expected_inside) in [
        (Point::new(-5.0, 35.0), true),
        (Point::new(105.0, 35.0), true),
        (Point::new(35.0, -5.0), true),
        (Point::new(35.0, 75.0), true),
        (Point::new(-11.0, 35.0), false),
        (Point::new(111.0, 35.0), false),
        (Point::new(35.0, -11.0), false),
        (Point::new(35.0, 81.0), false),
    ] {
        let point = parent.local_to_final.map_point(local).unwrap();
        assert_eq!(
            child.clip_polygon.contains(point),
            expected_inside,
            "unexpected clip membership for local point {local:?}"
        );
    }
}

#[test]
fn zero_area_clip_intersection_and_rotated_aabb_corners_are_not_hit() {
    let sheet = style! { "
        .root { width: 240px; height: 180px; }
        .parent { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; overflow: hidden; transform: rotate(30deg); }
        .outside { position: absolute; left: 90px; top: 5px; width: 30px; height: 20px; z-index: 10; }
        .rotated { position: absolute; left: 120px; top: 100px; width: 8px; height: 30px; transform-origin: 4px 15px; transform: rotate(45deg); z-index: 5; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="parent" class="parent"><Panel id="outside" class="outside" /></Column>
            <Panel id="rotated" class="rotated" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 180));
    let outside = node_by_id(&tree, "outside");
    let rotated = node_by_id(&tree, "rotated");
    assert_eq!(
        outside
            .border_polygon
            .intersection(&outside.clip_polygon)
            .area(),
        0.0
    );
    assert!(!outside.visible);
    let outside_center = outside
        .local_to_final
        .map_point(Point::new(15.0, 10.0))
        .unwrap();
    assert_ne!(tree.hit_test(outside_center), Some(outside.id));

    assert!(rotated.visible);
    let rotated_center = rotated
        .local_to_final
        .map_point(Point::new(
            rotated.local_border_box.width / 2.0,
            rotated.local_border_box.height / 2.0,
        ))
        .unwrap();
    assert_eq!(tree.hit_test(rotated_center), Some(rotated.id));
    let aabb_corner = Point::new(rotated.border_box.x + 0.5, rotated.border_box.y + 0.5);
    assert!(!rotated.border_polygon.contains(aabb_corner));
    assert_ne!(tree.hit_test(aabb_corner), Some(rotated.id));
}
