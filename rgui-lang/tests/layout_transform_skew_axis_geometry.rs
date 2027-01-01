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
        (actual - expected).abs() <= 1e-5 * scale,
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

fn exact_clip_probes(node: &LayoutNode) -> (Point, Point) {
    let inverse = node.local_to_final.inverse().expect("invertible shape");
    let bounds = node.border_box;
    let clip_right = node.clip_polygon.bounds().right();
    (0..128)
        .find_map(|row| {
            let y = bounds.y + bounds.height * (row as f32 + 0.5) / 128.0;
            let inside = Point::new(clip_right - 0.25, y);
            let outside = Point::new(clip_right + 0.25, y);
            let inside_local = inverse.map_point(inside)?;
            let outside_local = inverse.map_point(outside)?;
            (node.local_border_box.contains(inside_local)
                && node.local_border_box.contains(outside_local)
                && node.border_polygon.contains(inside)
                && node.border_polygon.contains(outside)
                && node.clip_polygon.contains(inside)
                && !node.clip_polygon.contains(outside))
            .then_some((inside, outside))
        })
        .expect("fixture must straddle the clip edge while remaining inside the border")
}

#[test]
fn skew_axis_uses_exact_polygon_clip_aabb_and_inverse_hit_without_adding_layout_inputs() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 90px; height: 90px; overflow: clip; }
        .shape { position: absolute; left: 25px; top: 20px; width: 70px; height: 24px; transform-origin: 10px 5px; transform: skewX(-30deg); z-index: 5; }
    " };
    let control_sheet = style! { "
        .root { width: 260px; height: 180px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 90px; height: 90px; overflow: clip; }
        .shape { position: absolute; left: 25px; top: 20px; width: 70px; height: 24px; transform-origin: 10px 5px; z-index: 5; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root"><Column id="clip" class="clip"><Panel id="shape" class="shape" /></Column></Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(260, 180));
    let control = compute_layout(&view_node, &control_sheet, RenderTarget::new(260, 180));
    let clip = node_by_id(&tree, "clip");
    let shape = node_by_id(&tree, "shape");
    let control_shape = node_by_id(&control, "shape");

    assert_eq!(
        shape.border_polygon,
        ConvexPolygon::from_rect(shape.local_border_box).transformed(shape.local_to_final)
    );
    assert_eq!(shape.border_box, shape.border_polygon.bounds());
    assert_ne!(
        shape.border_polygon,
        ConvexPolygon::from_rect(shape.border_box)
    );
    let clip_border_polygon =
        ConvexPolygon::from_rect(clip.local_border_box).transformed(clip.local_to_final);
    let expected_clip = clip_border_polygon.intersection(&clip.clip_polygon);
    assert_polygon_close(&shape.clip_polygon, &expected_clip);

    let inside = shape
        .local_to_final
        .map_point(Point::new(35.0, 12.0))
        .expect("finite inverse mapping");
    assert!(shape.border_polygon.contains(inside));
    assert!(shape.clip_polygon.contains(inside));
    assert_eq!(tree.hit_test(inside), Some(shape.id));
    let outside = shape
        .local_to_final
        .map_point(Point::new(-1.0, 12.0))
        .expect("finite mapping");
    assert!(!shape.border_polygon.contains(outside));
    assert_ne!(tree.hit_test(outside), Some(shape.id));
    let corner = Point::new(shape.border_box.x + 0.5, shape.border_box.y + 0.5);
    assert!(!shape.border_polygon.contains(corner));
    assert_ne!(tree.hit_test(corner), Some(shape.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);

    let (clip_inside, clip_outside) = exact_clip_probes(shape);
    assert!(shape.border_polygon.contains(clip_inside));
    assert!(shape.border_polygon.contains(clip_outside));
    assert!(shape.clip_polygon.contains(clip_inside));
    assert!(!shape.clip_polygon.contains(clip_outside));
    assert_eq!(tree.hit_test(clip_inside), Some(shape.id));
    assert_ne!(tree.hit_test(clip_outside), Some(shape.id));

    assert_eq!(shape.local_border_box, control_shape.local_border_box);
    assert_eq!(shape.local_content_box, control_shape.local_content_box);
    assert_eq!(
        (shape.local_border_box.width, shape.local_border_box.height),
        (
            control_shape.local_border_box.width,
            control_shape.local_border_box.height
        )
    );
    assert_eq!(shape.local_border_box, Rect::new(0.0, 0.0, 70.0, 24.0));
}

#[test]
fn skew_y_and_mixed_axis_lists_keep_exact_polygons_and_conservative_aabbs() {
    let sheet = style! { "
        .root { width: 320px; height: 240px; }
        .skew_y { position: absolute; left: 30px; top: 30px; width: 60px; height: 30px; padding: 4px; transform-origin: 12px 7px; transform: skewY(25deg); }
        .mixed { position: absolute; left: 160px; top: 80px; width: 70px; height: 32px; transform-origin: 18px 9px; transform: translate(6px, -4px) rotate(25deg) skewX(-20deg) skewY(12deg) scale(1.1, 0.9); }
    " };
    let control_sheet = style! { "
        .root { width: 320px; height: 240px; }
        .skew_y { position: absolute; left: 30px; top: 30px; width: 60px; height: 30px; padding: 4px; transform-origin: 12px 7px; }
    " };
    let control_view: ViewNode<()> =
        view! { <Row class="root"><Panel id="skew_y" class="skew_y" /></Row> };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="skew_y" class="skew_y" /><Panel id="mixed" class="mixed" />
    </Row> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 240));
    let control = compute_layout(&control_view, &control_sheet, RenderTarget::new(320, 240));
    let skew_y = node_by_id(&tree, "skew_y");
    let mixed = node_by_id(&tree, "mixed");
    let control_skew_y = node_by_id(&control, "skew_y");

    for node in [skew_y, mixed] {
        assert_eq!(
            node.border_polygon,
            ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final)
        );
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_ne!(
            node.border_polygon,
            ConvexPolygon::from_rect(node.border_box)
        );
        let center = node
            .local_to_final
            .map_point(Point::new(
                node.local_border_box.width / 2.0,
                node.local_border_box.height / 2.0,
            ))
            .expect("non-singular center mapping");
        assert!(node.border_polygon.contains(center));
        assert!(node.clip_polygon.contains(center));
        assert_eq!(tree.hit_test(center), Some(node.id));
    }

    assert_eq!(skew_y.local_border_box, control_skew_y.local_border_box);
    assert_eq!(skew_y.local_content_box, control_skew_y.local_content_box);
    let skew_y_corner = aabb_corners(skew_y.border_box, 0.5)
        .into_iter()
        .find(|point| !skew_y.border_polygon.contains(*point))
        .expect("skewY AABB must contain non-polygon corners");
    assert_ne!(tree.hit_test(skew_y_corner), Some(skew_y.id));

    for corner in aabb_corners(mixed.border_box, 0.5) {
        assert!(
            !mixed.border_polygon.contains(corner),
            "mixed list AABB corner {corner:?} must not be inside the exact polygon"
        );
        assert_ne!(tree.hit_test(corner), Some(mixed.id));
    }
}
