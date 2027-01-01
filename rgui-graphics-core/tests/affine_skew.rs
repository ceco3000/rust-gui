use rgui_graphics_core::{Affine2D, Point};

fn assert_close(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-4,
        "{actual:?} != {expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-4,
        "{actual:?} != {expected:?}"
    );
}

#[test]
fn skew_matrix_uses_css_component_order_and_after_semantics() {
    assert_eq!(Affine2D::skew_degrees(0.0, 0.0), Affine2D::IDENTITY);
    assert_eq!(
        Affine2D::skew_degrees(45.0, 0.0).map_point(Point::new(2.0, 3.0)),
        Some(Point::new(5.0, 3.0))
    );
    assert_eq!(
        Affine2D::skew_degrees(0.0, 45.0).map_point(Point::new(2.0, 3.0)),
        Some(Point::new(2.0, 5.0))
    );
    let composed = Affine2D::translation(10.0, -2.0)
        .after(Affine2D::skew_degrees(45.0, 0.0))
        .after(Affine2D::scaling(2.0, 1.0));
    assert_eq!(
        composed.map_point(Point::new(1.0, 2.0)),
        Some(Point::new(14.0, 0.0))
    );
    let inverse = Affine2D::skew_degrees(30.0, -10.0)
        .inverse()
        .expect("non-singular skew");
    let point = Point::new(3.5, -4.25);
    let mapped = Affine2D::skew_degrees(30.0, -10.0)
        .map_point(point)
        .unwrap();
    assert_close(inverse.map_point(mapped).unwrap(), point);
}

#[test]
fn skew_angles_are_periodic_exact_and_negative_zero_normalized() {
    assert_eq!(Affine2D::skew_degrees(45.0, 0.0).c, 1.0);
    assert_eq!(Affine2D::skew_degrees(135.0, 0.0).c, -1.0);
    assert_eq!(Affine2D::skew_degrees(225.0, 0.0).c, 1.0);
    assert_eq!(Affine2D::skew_degrees(-45.0, 0.0).c, -1.0);
    assert_eq!(Affine2D::skew_degrees(45.0, 45.0).b, 1.0);
    assert_eq!(Affine2D::skew_degrees(45.0, 135.0).b, -1.0);
    let negative_zero = Affine2D::skew_degrees(-0.0, -0.0);
    assert_eq!(negative_zero.c.to_bits(), 0.0_f32.to_bits());
    assert_eq!(negative_zero.b.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn skew_handles_non_finite_extreme_and_singular_inputs_without_panicking() {
    let nan_x = Affine2D::skew_degrees(f32::NAN, 45.0);
    assert_eq!(nan_x.c, 0.0);
    assert_eq!(nan_x.b, 1.0);
    let infinite_y = Affine2D::skew_degrees(45.0, f32::INFINITY);
    assert_eq!(infinite_y.c, 1.0);
    assert_eq!(infinite_y.b, 0.0);
    let ninety = Affine2D::skew_degrees(90.0, 0.0);
    assert!(ninety.a.is_finite() && ninety.b.is_finite());
    assert!(ninety.c.is_finite() && ninety.d.is_finite());
    assert_eq!(ninety.c, f32::MAX / 4.0);
    assert_eq!(ninety.inverse(), None);
    assert_eq!(ninety.map_point(Point::new(0.0, f32::MAX)), None);
    assert_eq!(Affine2D::skew_degrees(45.0, 45.0).inverse(), None);
    assert_eq!(Affine2D::skew_degrees(30.0, 60.0).inverse(), None);
    assert_eq!(
        Affine2D::skew_degrees(f32::MAX, f32::MIN),
        Affine2D::skew_degrees(f32::MAX, f32::MIN)
    );
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).a.is_finite());
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).b.is_finite());
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).c.is_finite());
    assert!(Affine2D::skew_degrees(f32::MAX, f32::MIN).d.is_finite());
}
