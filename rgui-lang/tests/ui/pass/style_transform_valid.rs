use rgui_lang::{style, Length, Transform};

fn main() {
    let sheet = style! { ".target { transform: translate(12px, -4.5px); }" };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Translate { x: Length::Px(12.0), y: Length::Px(-4.5) })
    );
}
