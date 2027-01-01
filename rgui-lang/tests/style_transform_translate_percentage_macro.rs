use rgui_lang::{style, Length, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

#[test]
fn translate_percentages_preserve_length_fields_and_axis_aliases() {
    let sheet = style! { "
        .both { transform: translate(10%, 20%); }
        .single { transform: translate(25%); }
        .px { transform: translate(12px, -4.5px); }
        .mixed { transform: translate(10%, 6px); }
        .mx { transform: translateX(-50%); }
        .my { transform: translateY(25%); }
        .spaced { transform: translate( -10% , +20px ); }
        .zero { transform: translate(0%, -0.0px); }
        .list { transform: translate(10%, 20%) translateX(5%) scaleY(2); }
        .repeat { transform: translate(1%, 2%); transform: translateX(3%); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(10.0),
            y: Length::Percent(20.0),
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(25.0),
            y: Length::Px(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Translate {
            x: Length::Px(12.0),
            y: Length::Px(-4.5),
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(10.0),
            y: Length::Px(6.0),
        })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(-50.0),
            y: Length::Px(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[5].style.transform,
        Some(Transform::Translate {
            x: Length::Px(0.0),
            y: Length::Percent(25.0),
        })
    );
    assert_eq!(
        sheet.rules()[6].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(-10.0),
            y: Length::Px(20.0),
        })
    );
    assert_eq!(
        sheet.rules()[7].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(0.0),
            y: Length::Px(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[8].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Percent(10.0),
                y: Length::Percent(20.0)
            },
            TransformFunction::Translate {
                x: Length::Percent(5.0),
                y: Length::Px(0.0)
            },
            TransformFunction::Scale { x: 1.0, y: 2.0 },
        ]))
    );
    assert_eq!(
        sheet.rules()[9].style.transform,
        Some(Transform::Translate {
            x: Length::Percent(3.0),
            y: Length::Px(0.0),
        })
    );
}

#[test]
fn translate_percentage_aliases_are_equivalent_and_lists_keep_capacity() {
    let sheet = style! { "
        .tx_a { transform: translateX(50%); }
        .tx_b { transform: translate(50%, 0px); }
        .ty_a { transform: translateY(-25%); }
        .ty_b { transform: translate(0px, -25%); }
        .eight { transform:
            translate(1%, 2px) scaleX(2) rotate(30deg) skewX(10deg)
            scaleY(-0.5) translateY(7%) matrix(1, 0, 0, 1, 4, 5) translateX(0%); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        sheet.rules()[1].style.transform
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        sheet.rules()[3].style.transform
    );
    match sheet.rules()[4].style.transform {
        Some(Transform::List(functions)) => assert_eq!(functions.len(), 8),
        other => panic!("expected eight-item list, got {other:?}"),
    }
}
