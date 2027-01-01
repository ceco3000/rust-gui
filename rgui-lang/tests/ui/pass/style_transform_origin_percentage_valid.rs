use rgui_lang::{style, Length, TransformOrigin};

fn main() {
    let sheet = style! { "
        .a { transform-origin: 10% 20%; }
        .b { transform-origin: 10% 20px; }
        .c { transform-origin: -12.5% +4px; }
        .d { transform-origin: -0.0% -0.0px; }
        .e { transform-origin: 0px 100%; }
    " };
    assert_eq!(
        sheet.rules()[1].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(10.0),
            y: Length::Px(20.0),
        })
    );
}
