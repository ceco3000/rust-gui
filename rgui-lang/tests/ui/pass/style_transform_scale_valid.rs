use rgui_lang::{style, Length, Transform, TransformOrigin};

fn main() {
    let sheet = style! { ".target { transform: scale(2, -0.5); transform-origin: 10px 20; }" };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Scale { x: 2.0, y: -0.5 })
    );
    assert_eq!(
        sheet.rules()[0].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(10.0),
            y: Length::Px(20.0),
        })
    );
}
