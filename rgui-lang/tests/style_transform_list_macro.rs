use rgui_lang::Length;
use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

#[test]
fn single_functions_keep_legacy_variants() {
    let sheet = style! { "
        .translate { transform: translate(12px, -4.5px); }
        .scale { transform: scale(1.5, -0.5); }
        .rotate { transform: rotate(450deg); }
        .skew { transform: skew(20deg, -10deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Translate {
            x: Length::Px(12.0),
            y: Length::Px(-4.5)
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Scale { x: 1.5, y: -0.5 })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Rotate { degrees: 90.0 })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Skew {
            x_degrees: 20.0,
            y_degrees: -10.0,
        })
    );
}

#[test]
fn multi_function_lists_expand_in_order_with_migrated_scenarios() {
    let sheet = style! { "
        .mixed { transform: scale(1.5) rotate(45deg) skew(20deg, -10deg); }
        .translate_pair { transform: translate(1px, 2px) translate(3px, 4px); }
        .rotate_pair { transform: rotate(45deg) rotate(10deg); }
        .skew_combo { transform: skew(10deg) rotate(10deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Scale { x: 1.5, y: 1.5 },
            TransformFunction::Rotate { degrees: 45.0 },
            TransformFunction::Skew {
                x_degrees: 20.0,
                y_degrees: -10.0,
            },
        ]))
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Px(1.0),
                y: Length::Px(2.0)
            },
            TransformFunction::Translate {
                x: Length::Px(3.0),
                y: Length::Px(4.0)
            },
        ]))
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(list(&[
            TransformFunction::Rotate { degrees: 45.0 },
            TransformFunction::Rotate { degrees: 10.0 },
        ]))
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(list(&[
            TransformFunction::Skew {
                x_degrees: 10.0,
                y_degrees: 0.0,
            },
            TransformFunction::Rotate { degrees: 10.0 },
        ]))
    );
}

#[test]
fn eight_function_mixed_list_accepts_varied_ascii_whitespace() {
    let sheet = style! { "
        .eight { transform:
            translate(1px, 2px)	scale(2, 3)
            rotate(40deg)   skew(10deg, -20deg)
            translate(-3px, 4px) rotate(180deg) scale(-1, 0.25) skew(0deg, 15deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Px(1.0),
                y: Length::Px(2.0)
            },
            TransformFunction::Scale { x: 2.0, y: 3.0 },
            TransformFunction::Rotate { degrees: 40.0 },
            TransformFunction::Skew {
                x_degrees: 10.0,
                y_degrees: -20.0,
            },
            TransformFunction::Translate {
                x: Length::Px(-3.0),
                y: Length::Px(4.0)
            },
            TransformFunction::Rotate { degrees: 180.0 },
            TransformFunction::Scale { x: -1.0, y: 0.25 },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 15.0,
            },
        ]))
    );
}

#[test]
fn explicit_units_wrapping_negative_zero_and_repeated_declaration_are_preserved() {
    let sheet = style! { "
        .translate_rotate_zero { transform: translate(0, 0) rotate(0deg); }
        .scale_skew_units { transform: scale(1) skew(0deg, 0deg); }
        .normalized { transform: translate(-0.0px, -0.0) scale(-0.0, -0.0) rotate(450deg) skew(-0.0deg, 405deg); }
        .repeat { transform: translate(1px, 2px) rotate(10deg); transform: scale(2) skew(5deg); }
    " };
    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0)
            },
            TransformFunction::Rotate { degrees: 0.0 },
        ]))
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(list(&[
            TransformFunction::Scale { x: 1.0, y: 1.0 },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 0.0,
            },
        ]))
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0)
            },
            TransformFunction::Scale { x: 0.0, y: 0.0 },
            TransformFunction::Rotate { degrees: 90.0 },
            TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 405.0,
            },
        ]))
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(list(&[
            TransformFunction::Scale { x: 2.0, y: 2.0 },
            TransformFunction::Skew {
                x_degrees: 5.0,
                y_degrees: 0.0,
            },
        ]))
    );
}
