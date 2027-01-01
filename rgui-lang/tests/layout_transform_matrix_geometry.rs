use rgui_graphics_core::{Affine2D, ConvexPolygon, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn assert_polygon_inside_rect(polygon: &ConvexPolygon, bounds: Rect) {
    for vertex in polygon.vertices() {
        assert!(vertex.x >= bounds.x && vertex.x <= bounds.right());
        assert!(vertex.y >= bounds.y && vertex.y <= bounds.bottom());
    }
}

fn assert_polygon_close(actual: &ConvexPolygon, expected: &ConvexPolygon) {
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

fn assert_rect_close(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3,
        "{actual:?} != {expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-3,
        "{actual:?} != {expected:?}"
    );
    assert!(
        (actual.width - expected.width).abs() <= 1e-3,
        "{actual:?} != {expected:?}"
    );
    assert!(
        (actual.height - expected.height).abs() <= 1e-3,
        "{actual:?} != {expected:?}"
    );
}

fn find_aabb_outside_polygon(polygon: &ConvexPolygon) -> Option<Point> {
    let bounds = polygon.bounds();
    (0..40).find_map(|row| {
        (0..40).find_map(|column| {
            let point = Point::new(
                bounds.x + bounds.width * (column as f32 + 0.5) / 40.0,
                bounds.y + bounds.height * (row as f32 + 0.5) / 40.0,
            );
            (bounds.contains(point) && !polygon.contains(point)).then_some(point)
        })
    })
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
    assert_eq!(node.clip_polygon, *expected_clip);
    assert_eq!(node.clip_rect, expected_clip.bounds());
    assert_polygon_inside_rect(&node.border_polygon, node.border_box);
    assert_polygon_inside_rect(&node.content_polygon, node.content_box);
    assert!(node.visible);
    assert!(node.border_polygon.intersection(&node.clip_polygon).area() > 0.0);
}

#[test]
fn matrix_reflection_shear_scale_lists_and_ancestors_match_exact_convex_geometry() {
    let sheet = style! { "
        .root { width: 560px; height: 420px; }
        .slot { position: absolute; width: 84px; height: 42px; padding: 4px; background-color: #336699; transform-origin: 11px 7px; }
        .rotate { left: 24px; top: 22px; transform: matrix(0.8660254, 0.5, -0.5, 0.8660254, 18, -9); }
        .shear { left: 190px; top: 22px; transform: matrix(1, 0.35, 0.2, 1, 14, -8); }
        .scale { left: 340px; top: 24px; transform: matrix(1.75, 0, 0, 0.6, 12, 8); }
        .reflect { left: 40px; top: 150px; transform: matrix(-1, 0.15, 0.1, 0.85, 125, 18); }
        .mixed_first { left: 190px; top: 170px; transform: matrix(1.2, 0.25, -0.2, 0.8, 10, -4) translate(12px, -6px) rotate(-18deg); }
        .mixed_tail { left: 350px; top: 180px; transform: translate(15px, -4px) skew(8deg, -5deg) matrix(0.9, 0.3, -0.25, 1.15, 12, 5); }
        .outer { position: absolute; left: 24px; top: 270px; width: 180px; height: 90px; padding: 6px; transform-origin: 15px 9px; transform: matrix(0.8, 0.3, -0.2, 1.1, 18, 10); }
        .child { position: absolute; left: 14px; top: 10px; width: 70px; height: 36px; background-color: #884422; transform-origin: 5px 4px; transform: translate(6px, -3px) matrix(1.15, 0.2, -0.15, 0.9, 7, 4) rotate(8deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="rotate" class="slot rotate" />
            <Panel id="shear" class="slot shear" />
            <Panel id="scale" class="slot scale" />
            <Panel id="reflect" class="slot reflect" />
            <Panel id="mixed_first" class="slot mixed_first" />
            <Panel id="mixed_tail" class="slot mixed_tail" />
            <Column id="outer" class="outer"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let target = RenderTarget::new(560, 420);
    let tree = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, compute_layout(&view_node, &sheet, target));
    let viewport = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 560.0, 420.0));
    let mut aabb_checked = 0;

    for id in [
        "rotate",
        "shear",
        "scale",
        "reflect",
        "mixed_first",
        "mixed_tail",
        "outer",
        "child",
    ] {
        let node = node_by_id(&tree, id);
        assert_exact_geometry(node, &viewport);
        let bounds_polygon = ConvexPolygon::from_rect(node.border_box);
        if node.border_polygon != bounds_polygon {
            let outside = find_aabb_outside_polygon(&node.border_polygon)
                .unwrap_or_else(|| panic!("{id} must expose a conservative AABB"));
            assert!(!node.border_polygon.contains(outside));
            assert!(node.border_box.contains(outside));
            aabb_checked += 1;
        }
    }
    assert!(
        aabb_checked >= 6,
        "matrix geometry must remain strictly tighter than AABBs"
    );

    let child = node_by_id(&tree, "child");
    let outer = node_by_id(&tree, "outer");
    let list_affine = Affine2D::translation(6.0, -3.0)
        .after(Affine2D {
            a: 1.15,
            b: 0.2,
            c: -0.15,
            d: 0.9,
            tx: 7.0,
            ty: 4.0,
        })
        .after(Affine2D::rotation_degrees(8.0));
    let own_affine = Affine2D::translation(5.0, 4.0)
        .after(list_affine)
        .after(Affine2D::translation(-5.0, -4.0));
    let expected_child = outer
        .local_to_final
        .after(Affine2D::translation(20.0, 16.0))
        .after(own_affine);
    assert_eq!(child.local_to_final, expected_child);
    let expected_border =
        ConvexPolygon::from_rect(child.local_border_box).transformed(expected_child);
    assert_eq!(child.border_polygon, expected_border);
    for local in [
        Point::new(0.0, 0.0),
        Point::new(child.local_border_box.right(), 0.0),
        Point::new(
            child.local_border_box.right(),
            child.local_border_box.bottom(),
        ),
        Point::new(0.0, child.local_border_box.bottom()),
    ] {
        let mapped = expected_child.map_point(local).expect("mapped corner");
        assert!(child.border_polygon.contains(mapped));
    }
}

#[test]
fn matrix_overflow_clip_margin_expands_locally_before_full_ancestor_affine() {
    let sheet = style! { "
        .root { width: 520px; height: 380px; }
        .ancestor { position: absolute; left: 110px; top: 60px; width: 160px; height: 120px; padding: 8px; overflow: clip; overflow-clip-margin: 14px; transform-origin: 12px 9px; transform: matrix(0.82, 0.34, -0.28, 1.08, 24, 18); }
        .child { position: absolute; left: -34px; top: -22px; width: 230px; height: 180px; background-color: #225577; transform-origin: 6px 4px; transform: matrix(1.1, 0.12, -0.1, 0.95, 5, 7); }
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
        .expect("matrix ancestor inverse");
    let expected_clip = viewport
        .transformed(inverse)
        .intersection(&ConvexPolygon::from_rect(expanded))
        .transformed(ancestor.local_to_final);
    assert_polygon_close(&child.clip_polygon, &expected_clip);
    assert_rect_close(child.clip_rect, expected_clip.bounds());
    assert_eq!(child.clip_rect, child.clip_polygon.bounds());
    assert_ne!(
        child.clip_polygon,
        ConvexPolygon::from_rect(child.clip_rect)
    );
    let mapped_local_corner = ancestor
        .local_to_final
        .map_point(Point::new(local.x, local.y))
        .expect("ancestor corner maps");
    assert!(ancestor.border_polygon.contains(mapped_local_corner));
    let naive_screen = ConvexPolygon::from_rect(Rect::new(
        ancestor.border_box.x - margin,
        ancestor.border_box.y - margin,
        ancestor.border_box.width + 2.0 * margin,
        ancestor.border_box.height + 2.0 * margin,
    ))
    .intersection(&viewport);
    assert_ne!(expected_clip, naive_screen);

    assert!(child.local_to_final.inverse().is_some());
    assert_eq!(
        child.border_polygon,
        ConvexPolygon::from_rect(child.local_border_box).transformed(child.local_to_final)
    );
    assert_eq!(child.border_box, child.border_polygon.bounds());
    assert!(child.visible);
    assert!(
        child
            .border_polygon
            .intersection(&child.clip_polygon)
            .area()
            > 0.0
    );
}

#[test]
fn positive_exact_intersection_positive_local_size_and_invertibility_gate_visibility() {
    let sheet = style! { "
        .root { width: 340px; height: 260px; }
        .visible { position: absolute; left: 80px; top: 60px; width: 100px; height: 60px; background-color: #118844; transform-origin: 0px 0px; transform: matrix(1.2, 0.2, -0.3, 0.9, 10, 8); }
        .zero_width { position: absolute; left: 20px; top: 20px; width: 0px; height: 60px; background-color: #884411; transform-origin: 0px 0px; transform: matrix(1, 0.2, -0.3, 1, 4, 8); }
        .singular { position: absolute; left: 20px; top: 100px; width: 60px; height: 50px; background-color: #441188; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 0, 0); }
        .stage { position: absolute; left: 52px; top: 20px; width: 180px; height: 180px; overflow: hidden; transform-origin: 0px 0px; transform: matrix(0.70710677, 0.70710677, -0.70710677, 0.70710677, 0, 0); }
        .outside_exact { position: absolute; left: 184px; top: 50px; width: 40px; height: 30px; background-color: #884488; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="visible" class="visible" />
            <Panel id="zero_width" class="zero_width" />
            <Panel id="singular" class="singular" />
            <Column id="stage" class="stage"><Panel id="outside_exact" class="outside_exact" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(340, 260));
    let visible = node_by_id(&tree, "visible");
    let zero_width = node_by_id(&tree, "zero_width");
    let singular = node_by_id(&tree, "singular");
    let outside = node_by_id(&tree, "outside_exact");

    assert!(visible.visible);
    assert!(visible.local_to_final.inverse().is_some());
    assert!(visible.local_border_box.width > 0.0 && visible.local_border_box.height > 0.0);
    assert!(
        visible
            .border_polygon
            .intersection(&visible.clip_polygon)
            .area()
            > 0.0
    );

    assert!(!zero_width.visible);
    assert_eq!(zero_width.local_border_box.width, 0.0);
    assert!(zero_width.local_to_final.inverse().is_some());

    assert!(!singular.visible);
    assert!(singular.local_to_final.inverse().is_none());

    assert!(outside.local_border_box.width > 0.0 && outside.local_border_box.height > 0.0);
    assert!(outside.local_to_final.inverse().is_some());
    assert!(outside.border_box.intersects(outside.clip_rect));
    assert!(
        outside
            .border_polygon
            .intersection(&outside.clip_polygon)
            .area()
            == 0.0
    );
    assert!(!outside.visible);
}
