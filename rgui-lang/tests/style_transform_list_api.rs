use rgui_lang::Length;
use rgui_lang::{
    Transform, TransformFunction, TransformList, TransformListError, MAX_TRANSFORM_FUNCTIONS,
};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}
fn assert_error_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}

fn translate(x: f32, y: f32) -> TransformFunction {
    TransformFunction::Translate {
        x: Length::Px(x),
        y: Length::Px(y),
    }
}

fn scale(x: f32, y: f32) -> TransformFunction {
    TransformFunction::Scale { x, y }
}

fn rotate(degrees: f32) -> TransformFunction {
    TransformFunction::Rotate { degrees }
}

fn skew(x_degrees: f32, y_degrees: f32) -> TransformFunction {
    TransformFunction::Skew {
        x_degrees,
        y_degrees,
    }
}

#[test]
fn new_rejects_empty_and_ninth_function() {
    assert_eq!(MAX_TRANSFORM_FUNCTIONS, 8);
    assert_transform_traits::<TransformFunction>();
    assert_transform_traits::<TransformList>();
    assert_error_traits::<TransformListError>();

    let empty = TransformList::new(&[]);
    assert_eq!(empty, Err(TransformListError::Empty));

    let nine = [translate(0.0, 0.0); 9];
    let too_many = TransformList::new(&nine);
    assert_eq!(too_many, Err(TransformListError::TooMany));

    let error = too_many.expect_err("nine items must be rejected");
    let copied = error;
    assert_eq!(error, copied);
}

#[test]
fn new_preserves_one_two_and_eight_functions() {
    let one = [translate(1.0, 2.0)];
    let two = [scale(2.0, -0.5), rotate(30.0)];
    let eight = [
        translate(1.0, 2.0),
        scale(2.0, 3.0),
        rotate(40.0),
        skew(10.0, -20.0),
        translate(-3.0, 4.0),
        rotate(180.0),
        scale(-1.0, 0.25),
        skew(0.0, 15.0),
    ];

    for input in [one.as_slice(), two.as_slice(), eight.as_slice()] {
        let list = TransformList::new(input).expect("valid transform list");
        let copied = list;
        assert_eq!(copied, list);
        assert_eq!(list.len(), input.len());
        assert!(!list.is_empty());
        assert_eq!(list.as_slice(), input);
    }

    let one = TransformList::new(&one).expect("one item");
    assert_eq!(one.as_slice(), &[translate(1.0, 2.0)]);
    let two = TransformList::new(&two).expect("two items");
    assert_eq!(two.as_slice(), &[scale(2.0, -0.5), rotate(30.0)]);
    let eight = TransformList::new(&eight).expect("eight items");
    assert_eq!(eight.len(), 8);
    assert_eq!(eight.as_slice(), eight.as_slice());
}

#[test]
fn new_normalizes_every_function_without_collapsing() {
    let max_signed = f32::MAX / 4.0;
    let input = [
        translate(f32::NAN, f32::INFINITY),
        scale(f32::NEG_INFINITY, f32::NAN),
        rotate(f32::NAN),
        skew(f32::INFINITY, f32::NEG_INFINITY),
        translate(-0.0, f32::NEG_INFINITY),
        scale(-0.0, f32::INFINITY),
        rotate(f32::NEG_INFINITY),
        skew(-0.0, 450.0),
    ];
    let list = TransformList::new(&input).expect("normalized list");
    let normalized = list.as_slice();
    assert_eq!(list.len(), 8);
    assert_eq!(normalized[0], translate(0.0, 0.0));
    assert_eq!(normalized[1], scale(1.0, 1.0));
    assert_eq!(normalized[2], rotate(0.0));
    assert_eq!(normalized[3], skew(0.0, 0.0));
    assert_eq!(normalized[4], translate(0.0, 0.0));
    assert_eq!(normalized[5], scale(0.0, 1.0));
    assert_eq!(normalized[6], rotate(0.0));
    assert_eq!(normalized[7], skew(0.0, 450.0));

    let extremes = TransformList::new(&[
        translate(f32::MAX, -f32::MAX),
        scale(f32::MAX, -f32::MAX),
        rotate(450.0),
        skew(f32::MAX, -f32::MAX),
    ])
    .expect("extreme finite values are clamped");
    assert_eq!(extremes.as_slice()[0], translate(max_signed, -max_signed));
    assert_eq!(extremes.as_slice()[1], scale(1_000_000.0, -1_000_000.0));
    assert_eq!(extremes.as_slice()[2], rotate(90.0));
    assert_eq!(extremes.as_slice()[3], skew(max_signed, -max_signed));

    let explicit_units =
        TransformList::new(&[scale(-0.0, -0.0), rotate(-0.0), translate(-0.0, -0.0)])
            .expect("explicit units are preserved");
    assert_eq!(explicit_units.len(), 3);
    assert_eq!(
        explicit_units.as_slice(),
        &[scale(0.0, 0.0), rotate(0.0), translate(0.0, 0.0)]
    );
    assert!(explicit_units
        .as_slice()
        .iter()
        .all(|function| match function {
            TransformFunction::Translate { x, y } =>
                [x, y].into_iter().all(|length| match length {
                    Length::Px(value) | Length::Percent(value) => value.is_sign_positive(),
                }),
            TransformFunction::Scale { x, y } => {
                x.is_sign_positive() && y.is_sign_positive()
            }
            TransformFunction::Rotate { degrees } => degrees.is_sign_positive(),
            TransformFunction::Skew {
                x_degrees,
                y_degrees,
            } => x_degrees.is_sign_positive() && y_degrees.is_sign_positive(),
            TransformFunction::Matrix { a, b, c, d, tx, ty } => {
                [*a, *b, *c, *d, *tx, *ty]
                    .iter()
                    .all(|component| *component != 0.0 || component.is_sign_positive())
            }
        }));

    let preserved = TransformList::new(&[scale(1.0, 1.0), rotate(0.0), translate(0.0, 0.0)])
        .expect("unit list");
    assert_eq!(
        preserved.as_slice(),
        &[scale(1.0, 1.0), rotate(0.0), translate(0.0, 0.0)]
    );

    let equivalent = TransformList::new(&[translate(-0.0, -0.0)]).expect("normalized zero");
    assert_eq!(
        equivalent.as_slice(),
        TransformList::new(&[translate(0.0, 0.0)])
            .expect("positive zero")
            .as_slice()
    );
}

#[test]
fn single_variants_and_programmatic_singleton_remain_compatible() {
    let variants = [
        Transform::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        },
        Transform::Scale { x: 2.0, y: 0.5 },
        Transform::Rotate { degrees: 30.0 },
        Transform::Skew {
            x_degrees: 10.0,
            y_degrees: -5.0,
        },
        Transform::Matrix {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            tx: 4.0,
            ty: -5.0,
        },
    ];
    for value in variants {
        let copied = value;
        assert_eq!(copied, value);
        match value {
            Transform::Translate { .. }
            | Transform::Scale { .. }
            | Transform::Rotate { .. }
            | Transform::Skew { .. }
            | Transform::Matrix { .. }
            | Transform::List(_) => {}
        }
    }

    let singleton = TransformList::new(&[translate(0.0, 0.0)]).expect("singleton");
    let value = Transform::List(singleton);
    let copied = value;
    assert_eq!(copied, value);
}
