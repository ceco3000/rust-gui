use rgui_lang::{style, Transform};

fn assert_positive_zero(value: f32) {
    assert_eq!(
        value.to_bits(),
        0.0_f32.to_bits(),
        "expected +0.0, got {value:?}"
    );
}

#[test]
fn style_macro_expands_single_and_double_skew_without_periodic_rewrite() {
    let sheet = style! { "
        .x { transform: skew(45deg); }
        .xy { transform: skew(-30.5deg, +15deg); }
        .zero { transform: skew(0deg); }
        .bothzero { transform: skew(-0.0deg, +0.0deg); }
        .spaced { transform: skew( 12deg , -7.5deg ); }
        .wrapped { transform: skew(225deg, 405deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Skew {
            x_degrees: 45.0,
            y_degrees: 0.0,
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Skew {
            x_degrees: -30.5,
            y_degrees: 15.0,
        })
    );
    assert!(matches!(
        sheet.rules()[2].style.transform,
        Some(Transform::Skew {
            x_degrees,
            y_degrees,
        }) if x_degrees == 0.0 && y_degrees == 0.0
    ));
    match sheet.rules()[3].style.transform {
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
        sheet.rules()[4].style.transform,
        Some(Transform::Skew {
            x_degrees: 12.0,
            y_degrees: -7.5,
        })
    );
    assert_eq!(
        sheet.rules()[5].style.transform,
        Some(Transform::Skew {
            x_degrees: 225.0,
            y_degrees: 405.0,
        })
    );
}
