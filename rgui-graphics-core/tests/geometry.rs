use rgui_graphics_core::{Point, Rect};

#[test]
fn rect_contains_uses_left_top_inclusive_right_bottom_exclusive_bounds() {
    let rect = Rect::new(10.0, 20.0, 30.0, 40.0);

    assert!(rect.contains(Point::new(10.0, 20.0)));
    assert!(rect.contains(Point::new(39.5, 59.5)));
    assert!(!rect.contains(Point::new(40.0, 20.0)));
    assert!(!rect.contains(Point::new(10.0, 60.0)));
    assert!(!rect.contains(Point::new(9.5, 20.0)));
    assert!(!rect.contains(Point::new(10.0, 19.5)));
}

#[test]
fn rect_intersection_requires_positive_area() {
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);

    assert_eq!(
        rect.intersection(Rect::new(5.0, 6.0, 10.0, 10.0)),
        Some(Rect::new(5.0, 6.0, 5.0, 4.0))
    );
    assert_eq!(rect.intersection(Rect::new(10.0, 0.0, 5.0, 5.0)), None);
    assert_eq!(rect.intersection(Rect::new(10.0, 10.0, 5.0, 5.0)), None);
    assert_eq!(rect.intersection(Rect::new(2.0, 2.0, 0.0, 5.0)), None);
    assert!(!rect.intersects(Rect::new(10.0, 0.0, 5.0, 5.0)));
}

#[test]
fn geometry_queries_reject_non_finite_and_overflowing_inputs() {
    let rect = Rect::new(0.0, 0.0, 20.0, 20.0);

    assert!(!rect.contains(Point::new(f32::NAN, 1.0)));
    assert!(!rect.contains(Point::new(1.0, f32::INFINITY)));
    assert!(!Rect::new(0.0, 0.0, f32::NAN, 20.0).contains(Point::new(1.0, 1.0)));
    assert!(!Rect::new(0.0, 0.0, -1.0, 20.0).contains(Point::new(1.0, 1.0)));
    assert_eq!(
        rect.intersection(Rect::new(1.0, 1.0, f32::INFINITY, 1.0)),
        None
    );
    assert_eq!(rect.intersection(Rect::new(1.0, 1.0, -2.0, 5.0)), None);
    assert_eq!(
        Rect::new(f32::MAX, 0.0, f32::MAX, 10.0).intersection(rect),
        None
    );
}
