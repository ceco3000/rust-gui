use rgui_lang::{
    Transform, TransformFunction, TransformList, TransformListError, MAX_TRANSFORM_FUNCTIONS,
};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn matrix(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> TransformFunction {
    TransformFunction::Matrix { a, b, c, d, tx, ty }
}

#[test]
fn matrix_api_preserves_order_normalizes_and_limits_capacity() {
    assert_transform_traits::<Transform>();
    assert_transform_traits::<TransformFunction>();
    assert_transform_traits::<TransformList>();
    assert_eq!(MAX_TRANSFORM_FUNCTIONS, 8);

    let max_signed = f32::MAX / 4.0;
    let one = TransformList::new(&[matrix(
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -0.0,
        f32::MAX,
    )])
    .expect("single matrix list");
    assert_eq!(
        one.as_slice()[0],
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, max_signed)
    );

    let unit = matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    let zero = matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let eight = TransformList::new(&[
        unit,
        zero,
        matrix(2.0, -0.0, 0.5, 3.0, -0.0, -0.0),
        matrix(1.0, 0.0, 0.0, 1.0, 4.0, -5.0),
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(0.0, 1.0, -1.0, 0.0, 10.0, 20.0),
        matrix(-1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(1.0, 0.0, 0.0, 1.0, -0.0, 0.0),
    ])
    .expect("eight matrix list items");
    assert_eq!(eight.len(), 8);
    assert_eq!(eight.as_slice()[0], unit);
    assert_eq!(eight.as_slice()[1], zero);
    assert_eq!(eight.as_slice()[2], matrix(2.0, 0.0, 0.5, 3.0, 0.0, 0.0));
    assert_eq!(eight.as_slice()[6], matrix(-1.0, 0.0, 0.0, 1.0, 0.0, 0.0));
    assert!(eight.as_slice().iter().all(|item| match item {
        TransformFunction::Matrix { a, b, c, d, tx, ty } => [*a, *b, *c, *d, *tx, *ty]
            .iter()
            .all(|component| *component != 0.0 || component.is_sign_positive()),
        _ => true,
    }));

    assert_eq!(TransformList::new(&[]), Err(TransformListError::Empty));
    let nine = [unit; 9];
    assert_eq!(TransformList::new(&nine), Err(TransformListError::TooMany));

    let single = Transform::Matrix {
        a: 2.0,
        b: 0.5,
        c: -0.25,
        d: 3.0,
        tx: 10.0,
        ty: -4.5,
    };
    let copied = single;
    assert_eq!(copied, single);
}
