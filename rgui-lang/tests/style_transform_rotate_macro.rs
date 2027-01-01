use rgui_lang::{style, Length, Transform, TransformOrigin};

fn assert_positive_zero(value: f32) {
    assert_eq!(
        value.to_bits(),
        0.0_f32.to_bits(),
        "expected +0.0, got {value:?}"
    );
}

#[test]
fn style_macro_expands_rotate_literals_and_normalizes_angles() {
    let sheet = style! { "
        .zero { transform: rotate(0deg); transform-origin: 4px -3px; }
        .quarter { transform: rotate(+90deg); }
        .back { transform: rotate(-90deg); }
        .half { transform: rotate(-180deg); }
        .wrapped { transform: rotate(450deg); }
        .negzero { transform: rotate(-0.0deg); }
        .fraction { transform: rotate(-0.5deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Rotate { degrees: 0.0 })
    );
    assert_eq!(
        sheet.rules()[0].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(4.0),
            y: Length::Px(-3.0),
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Rotate { degrees: 90.0 })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Rotate { degrees: -90.0 })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Rotate { degrees: 180.0 })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(Transform::Rotate { degrees: 90.0 })
    );
    match sheet.rules()[5].style.transform {
        Some(Transform::Rotate { degrees }) => assert_positive_zero(degrees),
        other => panic!("expected zero rotate, got {other:?}"),
    }
    assert_eq!(
        sheet.rules()[6].style.transform,
        Some(Transform::Rotate { degrees: -0.5 })
    );
}

#[test]
fn zero_degree_rotate_remains_explicit_some_transform() {
    let sheet = style! { ".zero { transform: rotate(0deg); }" };
    let transform = sheet.rules()[0].style.transform;
    assert!(matches!(transform, Some(Transform::Rotate { degrees }) if degrees == 0.0));
}
