use rgui_graphics_core::{Affine2D, Clip, ConvexPolygon, Point, Rect};

fn assert_close(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-4,
        "x: {actual:?} != {expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-4,
        "y: {actual:?} != {expected:?}"
    );
}

#[test]
fn affine_after_order_inverse_and_exact_quadrants() {
    let outer = Affine2D::translation(10.0, 0.0);
    let inner = Affine2D::scaling(2.0, 2.0);
    assert_eq!(
        outer.after(inner).map_point(Point::new(1.0, 1.0)),
        Some(Point::new(12.0, 2.0))
    );
    assert_eq!(
        Affine2D::rotation_degrees(90.0).map_point(Point::new(2.0, 0.0)),
        Some(Point::new(0.0, 2.0))
    );
    assert_eq!(
        Affine2D::rotation_degrees(180.0).map_point(Point::new(2.0, -3.0)),
        Some(Point::new(-2.0, 3.0))
    );
    let composed = Affine2D::translation(7.0, -4.0)
        .after(Affine2D::rotation_degrees(90.0))
        .after(Affine2D::scaling(2.0, 0.5));
    let inverse = composed.inverse().expect("non-singular transform");
    assert_close(
        inverse
            .map_point(composed.map_point(Point::new(3.0, 4.0)).unwrap())
            .unwrap(),
        Point::new(3.0, 4.0),
    );
}

#[test]
fn clip_from_polygon_expands_undersized_rect_to_conservative_bounds() {
    let polygon = ConvexPolygon::from_rect(Rect::new(10.0, 20.0, 100.0, 50.0));
    let clip = Clip::from_polygon(Rect::new(0.0, 0.0, 1.0, 1.0), polygon.clone());
    assert_eq!(clip.rect, polygon.bounds());
    assert_eq!(clip.polygon, polygon);
    assert_eq!(clip.conservative_rect(), polygon.bounds());

    let larger = Rect::new(-10.0, -10.0, 200.0, 200.0);
    let preserved = Clip::from_polygon(larger, polygon.clone());
    assert_eq!(preserved.rect, larger);
    assert_eq!(preserved.conservative_rect(), larger);

    let invalid = Clip::from_polygon(Rect::new(f32::NAN, 0.0, 1.0, 1.0), polygon.clone());
    assert_eq!(invalid.rect, polygon.bounds());
    assert_eq!(
        Clip::from_polygon(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            ConvexPolygon::new(Vec::new()),
        )
        .rect,
        Rect::new(0.0, 0.0, 1.0, 1.0)
    );
}

#[test]
fn affine_rejects_singular_and_non_finite_and_normalizes_negative_zero() {
    assert_eq!(Affine2D::scaling(0.0, 2.0).inverse(), None);
    assert_eq!(Affine2D::scaling(2.0, 0.0).inverse(), None);
    assert_eq!(Affine2D::scaling(1e-30, 1.0).inverse(), None);
    assert_eq!(Affine2D::rotation_degrees(f32::NAN), Affine2D::IDENTITY);
    assert_eq!(
        Affine2D::translation(-0.0, -0.0).map_point(Point::new(0.0, 0.0)),
        Some(Point::new(0.0, 0.0))
    );
    let bits = Affine2D::rotation_degrees(-0.0)
        .map_point(Point::new(0.0, 0.0))
        .unwrap();
    assert_eq!(bits.x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(bits.y.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn convex_polygon_intersection_is_exact_not_aabb() {
    let subject = ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 10.0, 10.0));
    let clip = ConvexPolygon::from_rect(Rect::new(5.0, 5.0, 10.0, 10.0));
    let intersection = subject.intersection(&clip);
    assert_eq!(intersection.bounds(), Rect::new(5.0, 5.0, 5.0, 5.0));
    assert!((intersection.area() - 25.0).abs() <= 1e-4);
    assert!(intersection.contains(Point::new(6.0, 6.0)));
    assert!(!intersection.contains(Point::new(4.0, 4.0)));

    let diamond = ConvexPolygon::from_rect(Rect::new(-5.0, -5.0, 10.0, 10.0))
        .transformed(Affine2D::rotation_degrees(45.0));
    let bounds = diamond.bounds();
    let corner = Point::new(bounds.x + 0.1, bounds.y + 0.1);
    assert!(bounds.contains(corner));
    assert!(
        !diamond.contains(corner),
        "AABB corner must not be treated as polygon truth"
    );
}

#[test]
fn convex_polygon_half_planes_match_containment() {
    let polygon = ConvexPolygon::from_rect(Rect::new(2.0, 3.0, 8.0, 4.0));
    let planes = polygon.half_planes();
    assert_eq!(planes.len(), 4);
    for point in [
        Point::new(2.0, 3.0),
        Point::new(9.5, 6.5),
        Point::new(2.01, 3.01),
    ] {
        assert!(planes
            .iter()
            .all(|p| p[0] * point.x + p[1] * point.y <= p[2] + 1e-4));
    }
    assert!(planes.iter().any(|p| -p[0] + p[1] * 3.0 > p[2]));
    assert!(planes.iter().all(|p| p[3] == 0.0));
}

#[test]
fn angle_boundaries_are_exact_and_inverse_rejects_singular_or_non_finite() {
    assert_eq!(
        Affine2D::rotation_degrees(-180.0),
        Affine2D::rotation_degrees(180.0)
    );
    assert_eq!(
        Affine2D::rotation_degrees(90.0).map_point(Point::new(1.0, 0.0)),
        Some(Point::new(0.0, 1.0))
    );
    assert_eq!(
        Affine2D::rotation_degrees(180.0).map_point(Point::new(1.0, 0.0)),
        Some(Point::new(-1.0, 0.0))
    );
    assert_eq!(Affine2D::scaling(0.0, 1.0).inverse(), None);
    assert_eq!(Affine2D::scaling(1e-30, 1.0).inverse(), None);
    assert_eq!(
        Affine2D {
            a: f32::NAN,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
        .inverse(),
        None
    );
    let point = Affine2D::translation(-0.0, -0.0)
        .map_point(Point::new(0.0, 0.0))
        .unwrap();
    assert_eq!(point.x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(point.y.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn convex_polygon_rejects_concave_vertex_order() {
    let polygon = ConvexPolygon::new(vec![
        Point::new(0.0, 0.0),
        Point::new(6.0, 0.0),
        Point::new(6.0, 6.0),
        Point::new(4.0, 6.0),
        Point::new(4.0, 2.0),
        Point::new(2.0, 2.0),
        Point::new(2.0, 6.0),
        Point::new(0.0, 6.0),
    ]);
    assert!(polygon.vertices().is_empty());
    assert_eq!(polygon.bounds(), Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!polygon.contains(Point::new(3.0, 1.0)));
}

#[test]
fn convex_polygon_rejects_self_intersecting_vertex_order() {
    let polygon = ConvexPolygon::new(vec![
        Point::new(0.0, 10.0),
        Point::new(6.0, -8.0),
        Point::new(-10.0, 3.0),
        Point::new(10.0, 3.0),
        Point::new(-6.0, -8.0),
    ]);
    assert!(polygon.vertices().is_empty());
    assert_eq!(polygon.bounds(), Rect::new(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn convex_polygon_rejects_unrepresentable_extreme_bounds() {
    let polygon = ConvexPolygon::new(vec![
        Point::new(-f32::MAX, 0.0),
        Point::new(0.0, 1.0),
        Point::new(f32::MAX, 0.0),
        Point::new(0.0, -1.0),
    ]);
    assert!(polygon.vertices().is_empty());
    assert_eq!(polygon.bounds(), Rect::new(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn convex_polygon_bounds_conservatively_cover_rounded_span_endpoints() {
    let min_x = -1.284_826_3e26_f32;
    let max_x = 9_391.229_f32;
    let polygon = ConvexPolygon::new(vec![
        Point::new(min_x, -2.0),
        Point::new(max_x, -2.0),
        Point::new(max_x, 3.0),
        Point::new(min_x, 3.0),
    ]);
    let bounds = polygon.bounds();
    assert_eq!(polygon.vertices().len(), 4);
    assert!(bounds.x.is_finite() && bounds.width.is_finite());
    assert!(bounds.right().is_finite());
    assert!(bounds.x <= min_x && bounds.right() >= max_x);
    assert!(bounds.y <= -2.0 && bounds.bottom() >= 3.0);
}
