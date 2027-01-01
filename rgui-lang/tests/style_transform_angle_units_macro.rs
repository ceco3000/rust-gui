use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn rad_to_deg(radians: f64) -> f32 {
    ((radians * 180.0) / std::f64::consts::PI) as f32
}

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid list"))
}

fn assert_positive_zero(value: f32) {
    assert_eq!(value.to_bits(), 0.0_f32.to_bits());
}

#[test]
fn macro_converts_all_four_units_and_preserves_rotate_normalization() {
    let sheet = style! { "
        .deg { transform: rotate(-180deg); }
        .rad { transform: rotate( 1rad ); }
        .grad { transform: rotate(200grad); }
        .half { transform: rotate(0.5turn); }
        .quarter { transform: rotate(-0.25turn); }
        .full { transform: rotate(1turn); }
        .zero { transform: rotate(-0deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Rotate { degrees: 180.0 })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Rotate {
            degrees: rad_to_deg(1.0)
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Rotate { degrees: 180.0 })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Rotate { degrees: 180.0 })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(Transform::Rotate { degrees: -90.0 })
    );
    assert_eq!(
        sheet.rules()[5].style.transform,
        Some(Transform::Rotate { degrees: 0.0 })
    );
    match sheet.rules()[6].style.transform {
        Some(Transform::Rotate { degrees }) => assert_positive_zero(degrees),
        other => panic!("expected explicit zero rotate, got {other:?}"),
    }
}

#[test]
fn macro_skew_and_single_axis_mapping_mix_units_without_periodic_rewrite() {
    let sheet = style! { "
        .both { transform: skew(1rad, 0.5turn); }
        .grad { transform: skew(50grad, -200grad); }
        .x { transform: skewX(100grad); }
        .y { transform: skewY(0.25turn); }
        .zero { transform: skew(-0grad, +0turn); }
        .ordered { transform: rotate(1rad) skew(50grad) skewX(0.25turn) skewY(-180deg); }
        .non_periodic_x { transform: skewX(1turn); }
        .non_periodic_y { transform: skewY(100grad); }
        .non_periodic_xy { transform: skew(225deg, 405deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Skew {
            x_degrees: rad_to_deg(1.0),
            y_degrees: 180.0,
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Skew {
            x_degrees: 45.0,
            y_degrees: -180.0,
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Skew {
            x_degrees: 90.0,
            y_degrees: 0.0,
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Skew {
            x_degrees: 0.0,
            y_degrees: 90.0,
        })
    );
    match sheet.rules()[4].style.transform {
        Some(Transform::Skew {
            x_degrees,
            y_degrees,
        }) => {
            assert_positive_zero(x_degrees);
            assert_positive_zero(y_degrees);
        }
        other => panic!("expected explicit zero skew, got {other:?}"),
    }
    assert_eq!(
        sheet.rules()[5].style.transform,
        Some(list(&[
            TransformFunction::Rotate {
                degrees: rad_to_deg(1.0)
            },
            TransformFunction::Skew {
                x_degrees: 45.0,
                y_degrees: 0.0,
            },
            TransformFunction::Skew {
                x_degrees: 90.0,
                y_degrees: 0.0,
            },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: -180.0,
            },
        ]))
    );
    assert_eq!(
        sheet.rules()[6].style.transform,
        Some(Transform::Skew {
            x_degrees: 360.0,
            y_degrees: 0.0,
        })
    );
    assert_eq!(
        sheet.rules()[7].style.transform,
        Some(Transform::Skew {
            x_degrees: 0.0,
            y_degrees: 90.0,
        })
    );
    assert_eq!(
        sheet.rules()[8].style.transform,
        Some(Transform::Skew {
            x_degrees: 225.0,
            y_degrees: 405.0,
        })
    );
}

#[test]
fn macro_preserves_list_order_capacity_and_last_declaration() {
    let sheet = style! { "
        .two { transform: rotate(200grad) skewX(0.5turn); }
        .eight { transform:
            rotate(180deg) skew(50grad) skewY(0.25turn) skewX(1rad)
            translate(2px, -3px) scale(2, 3) rotate(-0.25turn) skew(1rad, 0.5turn); }
        .one { transform: rotate(180deg); }
        .one { transform: rotate(0.5turn); }
        .list_one { transform: translate(1px, 2px) rotate(180deg); }
        .list_two { transform: translate(1px, 2px) rotate(0.5turn); }
        .explicit_zero { transform: rotate(0turn); }
        .full_turn { transform: rotate(1turn); }
        .zero_skew { transform: skew(0grad, 0turn); }
        .zero_x { transform: skewX(360deg); }
        .zero_y { transform: skewY(0rad); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Rotate { degrees: 180.0 },
            TransformFunction::Skew {
                x_degrees: 180.0,
                y_degrees: 0.0,
            },
        ]))
    );
    let eight = match sheet.rules()[1].style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected eight-item list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(
        eight.as_slice(),
        &[
            TransformFunction::Rotate { degrees: 180.0 },
            TransformFunction::Skew {
                x_degrees: 45.0,
                y_degrees: 0.0,
            },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 90.0,
            },
            TransformFunction::Skew {
                x_degrees: rad_to_deg(1.0),
                y_degrees: 0.0,
            },
            TransformFunction::Translate {
                x: rgui_lang::Length::Px(2.0),
                y: rgui_lang::Length::Px(-3.0),
            },
            TransformFunction::Scale { x: 2.0, y: 3.0 },
            TransformFunction::Rotate { degrees: -90.0 },
            TransformFunction::Skew {
                x_degrees: rad_to_deg(1.0),
                y_degrees: 180.0,
            },
        ]
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Rotate { degrees: 180.0 })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Rotate { degrees: 180.0 })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        sheet.rules()[5].style.transform
    );
    for index in 6..=10 {
        assert!(sheet.rules()[index].style.transform.is_some());
    }
}
