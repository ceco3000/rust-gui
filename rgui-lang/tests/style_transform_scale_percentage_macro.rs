use rgui_lang::{style, Length, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

fn assert_scale_bits(transform: Option<Transform>, expected_x: f32, expected_y: f32) {
    match transform {
        Some(Transform::Scale { x, y }) => {
            assert_eq!(x.to_bits(), expected_x.to_bits(), "x payload mismatch");
            assert_eq!(y.to_bits(), expected_y.to_bits(), "y payload mismatch");
        }
        other => panic!("expected scale transform, got {other:?}"),
    }
}

#[test]
fn scale_percentages_expand_to_exact_f32_ratios_and_default_axes() {
    let sheet = style! { "
        .percent { transform: scale(50%); }
        .negative_decimal { transform: scale(-12.5%); }
        .positive_plain { transform: scale(+0.5); }
        .mixed_x_percent { transform: scale(50%, 2); }
        .mixed_y_percent { transform: scale(2, -25%); }
        .both_percent { transform: scale(50%, 150%); }
        .axis_x { transform: scaleX(50%); }
        .axis_y { transform: scaleY(-100%); }
        .negative_zero { transform: scale(-0%); }
        .axis_x_negative_zero { transform: scaleX(-0%); }
        .axis_y_negative_zero { transform: scaleY(-0%); }
        .spaced { transform: scale(\t+50% ,\n -25% ); }
        .spaced_x { transform: scaleX( 50% ); }
        .spaced_y { transform: scaleY( -100% ); }
        .identity_percent { transform: scale(100%); }
        .zero_percent { transform: scale(0%); }
    " };

    let half = (50.0_f64 / 100.0) as f32;
    let negative_twelfth = (-12.5_f64 / 100.0) as f32;
    let negative_quarter = (-25.0_f64 / 100.0) as f32;
    let one_and_half = (150.0_f64 / 100.0) as f32;

    assert_scale_bits(sheet.rules()[0].style.transform, half, half);
    assert_scale_bits(
        sheet.rules()[1].style.transform,
        negative_twelfth,
        negative_twelfth,
    );
    assert_scale_bits(sheet.rules()[2].style.transform, 0.5_f32, 0.5_f32);
    assert_scale_bits(sheet.rules()[3].style.transform, half, 2.0_f32);
    assert_scale_bits(sheet.rules()[4].style.transform, 2.0_f32, negative_quarter);
    assert_scale_bits(sheet.rules()[5].style.transform, half, one_and_half);
    assert_scale_bits(sheet.rules()[6].style.transform, half, 1.0_f32);
    assert_scale_bits(sheet.rules()[7].style.transform, 1.0_f32, -1.0_f32);
    assert_scale_bits(sheet.rules()[8].style.transform, 0.0_f32, 0.0_f32);
    assert_scale_bits(sheet.rules()[9].style.transform, 0.0_f32, 1.0_f32);
    assert_scale_bits(sheet.rules()[10].style.transform, 1.0_f32, 0.0_f32);
    assert_scale_bits(sheet.rules()[11].style.transform, half, negative_quarter);
    assert_scale_bits(sheet.rules()[12].style.transform, half, 1.0_f32);
    assert_scale_bits(sheet.rules()[13].style.transform, 1.0_f32, -1.0_f32);
    assert_scale_bits(sheet.rules()[14].style.transform, 1.0_f32, 1.0_f32);
    assert_scale_bits(sheet.rules()[15].style.transform, 0.0_f32, 0.0_f32);
    assert!(sheet.rules()[14].style.transform.is_some());
    assert!(sheet.rules()[15].style.transform.is_some());
}

#[test]
fn scale_percentage_lists_preserve_order_capacity_and_aliases() {
    let sheet = style! { "
        .two { transform: scale(50%) scaleY(-100%); }
        .two_reverse { transform: scaleY(-100%) scale(50%); }
        .alias_x_percent { transform: scale(50%, 1); }
        .alias_x_axis { transform: scaleX(50%); }
        .alias_y_percent { transform: scale(1, -100%); }
        .alias_y_axis { transform: scaleY(-100%); }
        .eight { transform:
            scale(50%, 150%) translate(1px, 2%) scaleX(-25%) rotate(30deg)
            skewX(10deg) matrix(1, 0, 0, 1, 4, 5) scaleY(-100%) scale(2, -25%); }
    " };

    let half = (50.0_f64 / 100.0) as f32;
    let negative_quarter = (-25.0_f64 / 100.0) as f32;
    let one_and_half = (150.0_f64 / 100.0) as f32;

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Scale { x: half, y: half },
            TransformFunction::Scale { x: 1.0, y: -1.0 },
        ]))
    );
    assert_ne!(
        sheet.rules()[0].style.transform,
        sheet.rules()[1].style.transform
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        sheet.rules()[3].style.transform
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        sheet.rules()[5].style.transform
    );

    let eight = match sheet.rules()[6].style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected an eight-item list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(
        eight.as_slice(),
        &[
            TransformFunction::Scale {
                x: half,
                y: one_and_half,
            },
            TransformFunction::Translate {
                x: Length::Px(1.0),
                y: Length::Percent(2.0),
            },
            TransformFunction::Scale { x: -0.25, y: 1.0 },
            TransformFunction::Rotate { degrees: 30.0 },
            TransformFunction::Skew {
                x_degrees: 10.0,
                y_degrees: 0.0,
            },
            TransformFunction::Matrix {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                tx: 4.0,
                ty: 5.0,
            },
            TransformFunction::Scale { x: 1.0, y: -1.0 },
            TransformFunction::Scale {
                x: 2.0,
                y: negative_quarter,
            },
        ]
    );
}
