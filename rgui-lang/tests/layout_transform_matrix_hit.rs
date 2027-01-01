use rgui_graphics_core::{Color, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn mapped(node: &LayoutNode, local: Point) -> Point {
    node.local_to_final
        .map_point(local)
        .unwrap_or_else(|| panic!("local point {local:?} must map"))
}

fn find_aabb_outside_polygon(node: &LayoutNode) -> Option<Point> {
    let bounds = node.border_box;
    (0..64).find_map(|row| {
        (0..64).find_map(|column| {
            let point = Point::new(
                bounds.x + bounds.width * (column as f32 + 0.5) / 64.0,
                bounds.y + bounds.height * (row as f32 + 0.5) / 64.0,
            );
            (bounds.contains(point)
                && !node.border_polygon.contains(point)
                && node.clip_polygon.contains(point))
            .then_some(point)
        })
    })
}

fn assert_polygon_close(
    actual: &rgui_graphics_core::ConvexPolygon,
    expected: &rgui_graphics_core::ConvexPolygon,
) {
    assert_eq!(actual.vertices().len(), expected.vertices().len());
    for (actual, expected) in actual.vertices().iter().zip(expected.vertices()) {
        assert!(
            (actual.x - expected.x).abs() <= 1e-3,
            "{actual:?} != {expected:?}"
        );
        assert!(
            (actual.y - expected.y).abs() <= 1e-3,
            "{actual:?} != {expected:?}"
        );
    }
}

fn local_contains(node: &LayoutNode, point: Point) -> bool {
    node.local_to_final
        .inverse()
        .and_then(|inverse| inverse.map_point(point))
        .is_some_and(|local| node.local_border_box.contains(local))
}

#[test]
fn matrix_reflection_shear_scale_and_mixed_lists_hit_by_exact_polygon_and_inverse() {
    let sheet = style! { "
        .root { width: 760px; height: 480px; }
        .reflect { position: absolute; left: 30px; top: 30px; width: 100px; height: 60px; transform-origin: 0px 0px; transform: matrix(-1.25, 0.2, 0.15, 0.8, 180, 18); }
        .shear { position: absolute; left: 300px; top: 30px; width: 100px; height: 60px; transform-origin: 10px 6px; transform: matrix(1, 0.35, 0.2, 1, 14, -8); }
        .scale { position: absolute; left: 60px; top: 170px; width: 100px; height: 60px; transform-origin: 8px 4px; transform: matrix(1.8, 0, 0, 0.6, 12, 8); }
        .mixed { position: absolute; left: 280px; top: 190px; width: 100px; height: 70px; transform-origin: 8px 5px; transform: translate(14px, -7px) matrix(0.9, 0.3, -0.25, 1.15, 12, 5) rotate(-14deg); }
        .binary { position: absolute; left: 500px; top: 330px; width: 60px; height: 30px; transform-origin: 0px 0px; transform: matrix(-2, 0, 0, 4, 120, 20); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="reflect" class="reflect" />
            <Panel id="shear" class="shear" />
            <Panel id="scale" class="scale" />
            <Panel id="mixed" class="mixed" />
            <Panel id="binary" class="binary" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(760, 480));
    for id in ["reflect", "shear", "scale", "mixed"] {
        let node = node_by_id(&tree, id);
        assert!(node.visible);
        assert_ne!(
            node.border_polygon,
            rgui_graphics_core::ConvexPolygon::from_rect(node.border_box)
        );
        let center_local = Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        );
        let center = mapped(node, center_local);
        assert!(node.border_polygon.contains(center));
        assert!(node.clip_polygon.contains(center));
        let recovered = node
            .local_to_final
            .inverse()
            .unwrap()
            .map_point(center)
            .unwrap();
        assert!((recovered.x - center_local.x).abs() < 1e-3);
        assert!((recovered.y - center_local.y).abs() < 1e-3);
        assert_eq!(tree.hit_test(center), Some(node.id));
        assert_eq!(tree.hit_test(center), tree.hit_test(center));

        let outside_local = Point::new(
            node.local_border_box.width + 3.0,
            node.local_border_box.height / 2.0,
        );
        let outside = mapped(node, outside_local);
        if node.clip_polygon.contains(outside) {
            assert_ne!(tree.hit_test(outside), Some(node.id));
        }
        let bounds_polygon = rgui_graphics_core::ConvexPolygon::from_rect(node.border_box);
        if let Some(aabb_only) = find_aabb_outside_polygon(node) {
            assert!(node.border_box.contains(aabb_only));
            assert!(!node.border_polygon.contains(aabb_only));
            assert_ne!(tree.hit_test(aabb_only), Some(node.id));
        } else {
            assert_polygon_close(&node.border_polygon, &bounds_polygon);
        }
    }

    let binary = node_by_id(&tree, "binary");
    let center = mapped(binary, Point::new(30.0, 15.0));
    assert_eq!(tree.hit_test(center), Some(binary.id));
    let top_boundary = mapped(binary, Point::new(30.0, 0.0));
    assert!(binary.clip_polygon.contains(top_boundary));
    assert!(binary.border_polygon.contains(top_boundary));
    assert!(local_contains(binary, top_boundary));
    assert_eq!(tree.hit_test(top_boundary), Some(binary.id));
    let left_boundary = mapped(binary, Point::new(0.0, 15.0));
    assert!(binary.border_polygon.contains(left_boundary));
    assert!(local_contains(binary, left_boundary));
    assert_eq!(tree.hit_test(left_boundary), Some(binary.id));
    let right_boundary = mapped(binary, Point::new(60.0, 15.0));
    assert!(binary.clip_polygon.contains(right_boundary));
    assert!(binary.border_polygon.contains(right_boundary));
    assert!(!local_contains(binary, right_boundary));
    assert_ne!(tree.hit_test(right_boundary), Some(binary.id));
    let bottom_boundary = mapped(binary, Point::new(30.0, 30.0));
    assert!(binary.border_polygon.contains(bottom_boundary));
    assert!(!local_contains(binary, bottom_boundary));
    assert_ne!(tree.hit_test(bottom_boundary), Some(binary.id));
}

#[test]
fn stacking_order_upper_matrix_hit_and_singular_top_do_not_block_lower_nodes() {
    let sheet = style! { "
        .root { width: 420px; height: 320px; }
        .backdrop { position: absolute; left: 20px; top: 20px; width: 380px; height: 280px; z-index: 1; background-color: #00aa00; }
        .lower { position: absolute; left: 60px; top: 60px; width: 220px; height: 160px; z-index: 2; background-color: #1188aa; transform-origin: 0px 0px; transform: matrix(1.1, 0.15, -0.1, 0.9, 10, 8); }
        .upper { position: absolute; left: 130px; top: 80px; width: 110px; height: 80px; z-index: 6; background-color: #dd2200; transform-origin: 0px 0px; transform: matrix(-0.9, 0.25, 0.2, 0.8, 60, 35); }
        .singular_top { position: absolute; left: 70px; top: 190px; width: 180px; height: 80px; z-index: 9; background-color: #0000ff; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 0, 0); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="backdrop" class="backdrop" />
            <Panel id="lower" class="lower" />
            <Panel id="upper" class="upper" />
            <Panel id="singular_top" class="singular_top" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(420, 320));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(420, 320));
    assert_eq!(tree, repeated);
    let lower = node_by_id(&tree, "lower");
    let upper = node_by_id(&tree, "upper");
    let singular = node_by_id(&tree, "singular_top");
    assert!(upper.stacking_order > lower.stacking_order);
    assert!(singular.stacking_order > upper.stacking_order);
    assert!(!singular.visible);
    assert!(singular.local_to_final.inverse().is_none());

    let overlap = mapped(upper, Point::new(55.0, 40.0));
    assert!(upper.clip_polygon.contains(overlap));
    assert!(local_contains(upper, overlap));
    assert!(lower.clip_polygon.contains(overlap));
    assert!(local_contains(lower, overlap));
    assert_eq!(tree.hit_test(overlap), Some(upper.id));
    assert_eq!(tree.hit_test(overlap), repeated.hit_test(overlap));

    let aabb_only = find_aabb_outside_polygon(upper).expect("upper must have an AABB-only probe");
    let lower_inverse = lower.local_to_final.inverse().unwrap();
    let lower_local = lower_inverse.map_point(aabb_only).unwrap();
    assert!(lower.clip_polygon.contains(aabb_only));
    assert!(lower.local_border_box.contains(lower_local));
    assert_eq!(tree.hit_test(aabb_only), Some(lower.id));

    let singular_probe = mapped(lower, Point::new(30.0, 150.0));
    assert!(lower.clip_polygon.contains(singular_probe));
    assert!(local_contains(lower, singular_probe));
    assert_eq!(tree.hit_test(singular_probe), Some(lower.id));
    let blue = Color::rgb(0, 0, 255);
    assert!(!tree
        .display_list()
        .commands
        .iter()
        .any(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) => fill.color == blue,
            rgui_graphics_core::DrawCommand::StrokeRect(stroke) => stroke.color == blue,
        }));
}

#[test]
fn matrix_ancestor_exact_clip_boundary_and_aabb_corners_control_hit_order() {
    let sheet = style! { "
        .root { width: 520px; height: 380px; }
        .lower { position: absolute; left: 20px; top: 20px; width: 480px; height: 340px; z-index: 1; background-color: #00aa00; }
        .clip_ancestor { position: absolute; left: 90px; top: 45px; width: 160px; height: 120px; overflow: hidden; transform-origin: 0px 0px; transform: matrix(0.8, 0.6, -0.6, 0.8, 180, 50); z-index: 3; }
        .large_child { position: absolute; left: 0px; top: 0px; width: 200px; height: 150px; z-index: 4; background-color: #dd2200; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="lower" class="lower" />
            <Column id="clip_ancestor" class="clip_ancestor"><Panel id="large_child" class="large_child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(520, 380));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(520, 380));
    assert_eq!(tree, repeated);
    let lower = node_by_id(&tree, "lower");
    let ancestor = node_by_id(&tree, "clip_ancestor");
    let child = node_by_id(&tree, "large_child");
    assert!(ancestor.visible && child.visible);
    assert_eq!(child.clip_polygon, ancestor.border_polygon);
    assert_ne!(
        child.clip_polygon,
        rgui_graphics_core::ConvexPolygon::from_rect(child.clip_rect)
    );

    let inside = mapped(child, Point::new(80.0, 60.0));
    assert!(child.clip_polygon.contains(inside));
    assert!(local_contains(child, inside));
    assert_eq!(tree.hit_test(inside), Some(child.id));

    let clip_boundary = mapped(child, Point::new(160.0, 60.0));
    assert!(child.clip_polygon.contains(clip_boundary));
    assert!(local_contains(child, clip_boundary));
    assert_eq!(tree.hit_test(clip_boundary), Some(child.id));
    assert_eq!(
        tree.hit_test(clip_boundary),
        repeated.hit_test(clip_boundary)
    );

    let just_outside_clip = mapped(child, Point::new(164.0, 60.0));
    assert!(!child.clip_polygon.contains(just_outside_clip));
    assert!(child.clip_rect.contains(just_outside_clip));
    assert!(child.border_polygon.contains(just_outside_clip));
    assert!(local_contains(child, just_outside_clip));
    assert!(lower.clip_polygon.contains(just_outside_clip));
    assert_eq!(tree.hit_test(just_outside_clip), Some(lower.id));

    let aabb_bounds = child.border_box;
    let aabb_only = (0..64)
        .find_map(|row| {
            (0..64).find_map(|column| {
                let point = Point::new(
                    aabb_bounds.x + aabb_bounds.width * (column as f32 + 0.5) / 64.0,
                    aabb_bounds.y + aabb_bounds.height * (row as f32 + 0.5) / 64.0,
                );
                (child.clip_rect.contains(point)
                    && !child.clip_polygon.contains(point)
                    && local_contains(child, point)
                    && lower.clip_polygon.contains(point))
                .then_some(point)
            })
        })
        .expect("fixture must include an in-box point outside the exact rotated clip");
    assert!(lower.local_border_box.contains(
        lower
            .local_to_final
            .inverse()
            .and_then(|inverse| inverse.map_point(aabb_only))
            .expect("lower inverse maps the AABB-only probe")
    ));
    assert_ne!(tree.hit_test(aabb_only), Some(child.id));
    assert_eq!(tree.hit_test(aabb_only), Some(lower.id));
}
