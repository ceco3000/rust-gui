use rgui_lang::Length;
use rgui_lang::{style, Transform};

#[test]
fn style_macro_expands_single_pair_signed_decimal_px_and_repeated_declarations() {
    let sheet = style! { "
        .pair { transform: translate(12px, -4.5px); }
        .single { transform: translate(12px); }
        .signed { transform: translate(+2, .5); }
        .zeros { transform: translate(007px, -0.0px); }
        .spaced { transform: translate( +2.5px , -3.25px ); }
        .repeat { transform: translate(1px, 2px); transform: translate(-7.5px, 9px); }
    " };
    let transforms: Vec<Option<Transform>> = sheet
        .rules()
        .iter()
        .map(|rule| rule.style.transform)
        .collect();
    assert_eq!(
        transforms,
        vec![
            Some(Transform::Translate {
                x: Length::Px(12.0),
                y: Length::Px(-4.5)
            }),
            Some(Transform::Translate {
                x: Length::Px(12.0),
                y: Length::Px(0.0)
            }),
            Some(Transform::Translate {
                x: Length::Px(2.0),
                y: Length::Px(0.5)
            }),
            Some(Transform::Translate {
                x: Length::Px(7.0),
                y: Length::Px(0.0)
            }),
            Some(Transform::Translate {
                x: Length::Px(2.5),
                y: Length::Px(-3.25)
            }),
            Some(Transform::Translate {
                x: Length::Px(-7.5),
                y: Length::Px(9.0)
            }),
        ]
    );
}
