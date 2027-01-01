use rgui_graphics_core::{ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn assert_close(actual: f32, expected: f32) {
    let scale = actual.abs().max(expected.abs()).max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-4 * scale,
        "expected {expected}, got {actual}"
    );
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon) {
    assert_close(actual.area(), expected.area());
    assert_eq!(actual.vertices().len(), expected.vertices().len());
    for vertex in actual.vertices() {
        assert!(
            expected
                .vertices()
                .iter()
                .any(|candidate| (candidate.x - vertex.x).abs() <= 1e-4
                    && (candidate.y - vertex.y).abs() <= 1e-4),
            "vertex {vertex:?} missing from {expected:?}"
        );
    }
}

fn aabb_corners(rect: Rect, inset: f32) -> [Point; 4] {
    [
        Point::new(rect.x + inset, rect.y + inset),
        Point::new(rect.right() - inset, rect.y + inset),
        Point::new(rect.x + inset, rect.bottom() - inset),
        Point::new(rect.right() - inset, rect.bottom() - inset),
    ]
}

fn assert_exact_geometry(node: &LayoutNode, expected_clip: &ConvexPolygon) {
    assert!(node.local_border_box.width > 0.0 && node.local_border_box.height > 0.0);
    assert!(node.local_to_final.inverse().is_some());
    let expected_border =
        ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final);
    let expected_content =
        ConvexPolygon::from_rect(node.local_content_box).transformed(node.local_to_final);
    assert_eq!(node.border_polygon, expected_border);
    assert_eq!(node.content_polygon, expected_content);
    assert_eq!(node.border_box, node.border_polygon.bounds());
    assert_eq!(node.content_box, node.content_polygon.bounds());
    assert_polygon_close(&node.clip_polygon, expected_clip);
    assert_eq!(node.clip_rect, node.clip_polygon.bounds());
    assert!(node.visible);
    assert!(node.border_polygon.intersection(&node.clip_polygon).area() > 0.0);
}

fn assert_inverse_hit_probes(tree: &LayoutTree, node: &LayoutNode) {
    let inverse = node.local_to_final.inverse().expect("invertible node");
    let local_inside = Point::new(
        node.local_border_box.width / 2.0,
        node.local_border_box.height / 2.0,
    );
    let final_inside = node
        .local_to_final
        .map_point(local_inside)
        .expect("finite center mapping");
    assert!(node.border_polygon.contains(final_inside));
    assert!(node.clip_polygon.contains(final_inside));
    assert_eq!(tree.hit_test(final_inside), Some(node.id));

    let local_boundary = Point::new(
        node.local_border_box.x + 0.05,
        node.local_border_box.y + node.local_border_box.height / 2.0,
    );
    let final_boundary = node
        .local_to_final
        .map_point(local_boundary)
        .expect("finite boundary mapping");
    let round_trip = inverse
        .map_point(final_boundary)
        .expect("finite inverse boundary mapping");
    assert_close(round_trip.x, local_boundary.x);
    assert_close(round_trip.y, local_boundary.y);
    assert!(node.local_border_box.contains(round_trip));
    assert!(node.border_polygon.contains(final_boundary));
    assert!(node.clip_polygon.contains(final_boundary));
    assert_eq!(tree.hit_test(final_boundary), Some(node.id));

    for local_corner in [
        Point::new(node.local_border_box.x, node.local_border_box.y),
        Point::new(node.local_border_box.right(), node.local_border_box.y),
        Point::new(
            node.local_border_box.right(),
            node.local_border_box.bottom(),
        ),
        Point::new(node.local_border_box.x, node.local_border_box.bottom()),
    ] {
        let final_corner = node
            .local_to_final
            .map_point(local_corner)
            .expect("finite corner mapping");
        assert!(node.border_polygon.contains(final_corner));
        let inverse_corner = inverse
            .map_point(final_corner)
            .expect("finite inverse corner mapping");
        assert_close(inverse_corner.x, local_corner.x);
        assert_close(inverse_corner.y, local_corner.y);
    }

    let local_outside = Point::new(node.local_border_box.x - 1.0, local_inside.y);
    let final_outside = node
        .local_to_final
        .map_point(local_outside)
        .expect("finite outside mapping");
    assert!(!node.border_polygon.contains(final_outside));
    assert_ne!(tree.hit_test(final_outside), Some(node.id));
}

fn find_local_probe(node: &LayoutNode, want_inside_clip: bool, require_clip_aabb: bool) -> Point {
    let inverse = node.local_to_final.inverse().expect("invertible node");
    let local = node.local_border_box;
    (0..96)
        .find_map(|row| {
            (0..96).find_map(|column| {
                let point = Point::new(
                    local.x + local.width * (column as f32 + 0.5) / 96.0,
                    local.y + local.height * (row as f32 + 0.5) / 96.0,
                );
                let final_point = node.local_to_final.map_point(point)?;
                let local_round_trip = inverse.map_point(final_point)?;
                (local.contains(local_round_trip)
                    && node.border_polygon.contains(final_point)
                    && node.clip_polygon.contains(final_point) == want_inside_clip
                    && (!require_clip_aabb || node.clip_rect.contains(final_point)))
                .then_some(final_point)
            })
        })
        .expect("fixture must expose a local-border probe")
}

#[test]
fn axis_functions_mixed_lists_and_axis_ancestors_match_exact_convex_geometry() {
    let sheet = style! { "
        .root { width: 640px; height: 520px; }
        .slot { position: absolute; width: 84px; height: 42px; padding: 4px; background-color: #336699; transform-origin: 11px 7px; }
        .tx { left: 24px; top: 22px; transform: translateX(18px); }
        .ty { left: 150px; top: 22px; transform: translateY(-9px); }
        .sx { left: 280px; top: 22px; transform: scaleX(1.75); }
        .sy { left: 420px; top: 22px; transform: scaleY(0.6); }
        .mixed { position: absolute; left: 24px; top: 140px; width: 70px; height: 32px; padding: 4px; background-color: #884422; transform-origin: 18px 9px; transform: translateX(14px) translateY(-6px) scaleX(1.2) scaleY(0.85) rotate(25deg) skewX(-18deg); }
        .axis_outer { position: absolute; left: 300px; top: 140px; width: 180px; height: 120px; padding: 6px; overflow: clip; overflow-clip-margin: 14px; transform-origin: 15px 9px; transform: translateX(18px) scaleY(0.85) translateY(10px); }
        .axis_child { position: absolute; left: -24px; top: -16px; width: 260px; height: 180px; padding: 5px; background-color: #225577; transform-origin: 5px 4px; transform: scaleX(1.2) translateX(8px) translateY(-4px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="tx" class="slot tx" />
            <Panel id="ty" class="slot ty" />
            <Panel id="sx" class="slot sx" />
            <Panel id="sy" class="slot sy" />
            <Panel id="mixed" class="mixed" />
            <Column id="axis_outer" class="axis_outer"><Panel id="axis_child" class="axis_child" /></Column>
        </Row>
    };
    let target = RenderTarget::new(640, 520);
    let tree = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, compute_layout(&view_node, &sheet, target));
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 640.0, 520.0));

    for id in ["tx", "ty", "sx", "sy", "mixed"] {
        let node = node_by_id(&tree, id);
        assert_exact_geometry(node, &viewport);
        assert_inverse_hit_probes(&tree, node);
    }

    let mixed = node_by_id(&tree, "mixed");
    assert_ne!(
        mixed.border_polygon,
        ConvexPolygon::from_rect(mixed.border_box)
    );
    for corner in aabb_corners(mixed.border_box, 0.5) {
        assert!(mixed.border_box.contains(corner));
        assert!(
            !mixed.border_polygon.contains(corner),
            "mixed AABB corner {corner:?} must stay outside the exact polygon"
        );
        assert_ne!(tree.hit_test(corner), Some(mixed.id));
    }

    let ancestor = node_by_id(&tree, "axis_outer");
    let child = node_by_id(&tree, "axis_child");
    assert_exact_geometry(ancestor, &viewport);
    let margin = ancestor.overflow_clip_margin;
    assert_eq!(margin, 14.0);
    let local = ancestor.local_border_box;
    let expanded = Rect::new(
        local.x - margin,
        local.y - margin,
        local.width + 2.0 * margin,
        local.height + 2.0 * margin,
    );
    let inverse = ancestor
        .local_to_final
        .inverse()
        .expect("axis ancestor inverse");
    let expected_child_clip = viewport
        .transformed(inverse)
        .intersection(&ConvexPolygon::from_rect(expanded))
        .transformed(ancestor.local_to_final);
    assert_polygon_close(&child.clip_polygon, &expected_child_clip);
    assert_exact_geometry(child, &expected_child_clip);
    let clipped_inside = find_local_probe(child, true, false);
    let clipped_outside = find_local_probe(child, false, false);
    assert_eq!(tree.hit_test(clipped_inside), Some(child.id));
    assert_ne!(tree.hit_test(clipped_outside), Some(child.id));
}

#[test]
fn overflow_clip_margin_expands_locally_before_full_axis_affine_and_exact_hit_testing() {
    let sheet = style! { "
        .root { width: 520px; height: 380px; }
        .ancestor { position: absolute; left: 110px; top: 60px; width: 160px; height: 120px; padding: 8px; overflow: clip; overflow-clip-margin: 14px; transform-origin: 12px 9px; transform: translateX(24px) translateY(18px) scaleY(0.9) rotate(12deg); }
        .child { position: absolute; left: -34px; top: -22px; width: 230px; height: 180px; background-color: #225577; transform-origin: 6px 4px; transform: scaleX(1.1) translateY(7px) rotate(-8deg) skewX(6deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="ancestor" class="ancestor"><Panel id="child" class="child" /></Column></Row>
    };
    let target = RenderTarget::new(520, 380);
    let tree = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, compute_layout(&view_node, &sheet, target));

    let ancestor = node_by_id(&tree, "ancestor");
    let child = node_by_id(&tree, "child");
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 520.0, 380.0));
    assert_eq!(ancestor.clip_polygon, viewport);
    assert_eq!(ancestor.clip_rect, Rect::new(0.0, 0.0, 520.0, 380.0));
    assert_exact_geometry(ancestor, &viewport);

    let margin = ancestor.overflow_clip_margin;
    let local = ancestor.local_border_box;
    let expanded = Rect::new(
        local.x - margin,
        local.y - margin,
        local.width + 2.0 * margin,
        local.height + 2.0 * margin,
    );
    let inverse = ancestor
        .local_to_final
        .inverse()
        .expect("axis ancestor inverse");
    let expected_child_clip = viewport
        .transformed(inverse)
        .intersection(&ConvexPolygon::from_rect(expanded))
        .transformed(ancestor.local_to_final);
    assert_polygon_close(&child.clip_polygon, &expected_child_clip);
    assert_eq!(child.clip_rect, child.clip_polygon.bounds());
    assert_ne!(
        child.clip_polygon,
        ConvexPolygon::from_rect(child.clip_rect)
    );
    assert_exact_geometry(child, &expected_child_clip);

    let naive_screen = ConvexPolygon::from_rect(Rect::new(
        ancestor.border_box.x - margin,
        ancestor.border_box.y - margin,
        ancestor.border_box.width + 2.0 * margin,
        ancestor.border_box.height + 2.0 * margin,
    ))
    .intersection(&viewport);
    assert_ne!(expected_child_clip, naive_screen);

    let inside = find_local_probe(child, true, false);
    let outside = find_local_probe(child, false, true);
    assert!(child.border_polygon.contains(inside));
    assert!(child.clip_polygon.contains(inside));
    assert!(child.border_polygon.contains(outside));
    assert!(!child.clip_polygon.contains(outside));
    assert_eq!(tree.hit_test(inside), Some(child.id));
    assert_ne!(tree.hit_test(outside), Some(child.id));
}
