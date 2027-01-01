use rgui_lang::{style, Length, Transform, TransformOrigin};

#[test]
fn style_macro_expands_scale_and_transform_origin_literals() {
    let sheet = style! { "
        .one { transform: scale(1.5); transform-origin: 12px -4.5; }
        .two { transform: scale(+2, -0.25); transform-origin: 10 20; }
        .zeros { transform: scale(-0.0, 0); transform-origin: -0.0px +0; }
        .repeat { transform: scale(3); transform-origin: 1px 2px; transform-origin: 3px 4px; }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Scale { x: 1.5, y: 1.5 })
    );
    assert_eq!(
        sheet.rules()[0].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(12.0),
            y: Length::Px(-4.5),
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Scale { x: 2.0, y: -0.25 })
    );
    assert_eq!(
        sheet.rules()[1].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(10.0),
            y: Length::Px(20.0),
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Scale { x: 0.0, y: 0.0 })
    );
    assert_eq!(
        sheet.rules()[2].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(3.0),
            y: Length::Px(4.0),
        })
    );
}
