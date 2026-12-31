use rgui_lang::{style, Point, Transform};

fn main() {
    let sheet = style! { ".target { transform: scale(2, -0.5); transform-origin: 10px 20; }" };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Scale { x: 2.0, y: -0.5 })
    );
    assert_eq!(
        sheet.rules()[0].style.transform_origin,
        Some(Point::new(10.0, 20.0))
    );
}
