use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

fn assert_positive_zero(value: f32) {
    assert_eq!(
        value.to_bits(),
        0.0_f32.to_bits(),
        "expected +0.0, got {value:?}"
    );
}

fn classify_legacy_transform(transform: Transform) -> u8 {
    match transform {
        Transform::Translate { .. } => 0,
        Transform::Scale { .. } => 1,
        Transform::Rotate { .. } => 2,
        Transform::Skew { .. } => 3,
        Transform::Matrix { .. } => 4,
        Transform::List(_) => 5,
    }
}

fn classify_legacy_function(function: TransformFunction) -> u8 {
    match function {
        TransformFunction::Translate { .. } => 0,
        TransformFunction::Scale { .. } => 1,
        TransformFunction::Rotate { .. } => 2,
        TransformFunction::Skew { .. } => 3,
        TransformFunction::Matrix { .. } => 4,
    }
}

#[test]
fn single_axis_functions_map_to_existing_skew_variant() {
    let sheet = style! { "
        .x { transform: skewX(20deg); }
        .y { transform: skewY(-30.5deg); }
        .spaced { transform: skewX( 12deg ); }
        .signed { transform: skewY(+15.25deg); }
        .wrapped { transform: skewX(225deg); }
        .zero_x { transform: skewX(-0.0deg); }
        .zero_y { transform: skewY(+0.0deg); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Skew {
            x_degrees: 20.0,
            y_degrees: 0.0,
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Skew {
            x_degrees: 0.0,
            y_degrees: -30.5,
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Skew {
            x_degrees: 12.0,
            y_degrees: 0.0,
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Skew {
            x_degrees: 0.0,
            y_degrees: 15.25,
        })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(Transform::Skew {
            x_degrees: 225.0,
            y_degrees: 0.0,
        })
    );
    for rule in [&sheet.rules()[5], &sheet.rules()[6]] {
        match rule.style.transform {
            Some(Transform::Skew {
                x_degrees,
                y_degrees,
            }) => {
                assert_positive_zero(x_degrees);
                assert_positive_zero(y_degrees);
            }
            other => panic!("expected explicit zero skew, got {other:?}"),
        }
    }
    assert_eq!(
        classify_legacy_transform(Transform::Skew {
            x_degrees: 1.0,
            y_degrees: 0.0,
        }),
        3
    );
    assert_eq!(
        classify_legacy_function(TransformFunction::Skew {
            x_degrees: 1.0,
            y_degrees: 0.0,
        }),
        3
    );
}

#[test]
fn single_axis_functions_participate_in_ordered_mixed_lists_and_replacement() {
    let sheet = style! { "
        .pair { transform: skewX(20deg) skewY(-10deg); }
        .eight { transform:
            translate(1px, 2px) skewX(10deg) rotate(30deg) skew(5deg, -4deg)
            scale(2, 3) skewY(-15deg) matrix(1, 0, 0, 1, 4, 5) skewX(2deg); }
        .repeat { transform: skewY(10deg); transform: skewX(25deg) skewY(-5deg); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Skew {
                x_degrees: 20.0,
                y_degrees: 0.0,
            },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: -10.0,
            },
        ]))
    );
    let eight = match sheet.rules()[1].style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected eight-item list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(
        eight.as_slice()[1],
        TransformFunction::Skew {
            x_degrees: 10.0,
            y_degrees: 0.0,
        }
    );
    assert_eq!(
        eight.as_slice()[5],
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: -15.0,
        }
    );
    assert_eq!(
        eight.as_slice()[7],
        TransformFunction::Skew {
            x_degrees: 2.0,
            y_degrees: 0.0,
        }
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(list(&[
            TransformFunction::Skew {
                x_degrees: 25.0,
                y_degrees: 0.0,
            },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: -5.0,
            },
        ]))
    );
}
