use rgui_lang::Length;
use rgui_lang::{style, Transform, TransformFunction, TransformList};

fn list(functions: &[TransformFunction]) -> Transform {
    Transform::List(TransformList::new(functions).expect("valid transform list"))
}

fn assert_positive_zero(value: f32) {
    assert_eq!(
        value.to_bits(),
        0.0_f32.to_bits(),
        "expected +0.0, got {value:?}"
    );
}

fn classify_legacy_transform(transform: Transform) -> u8 {
    match transform {
        Transform::Translate { .. } => 0,
        Transform::Scale { .. } => 1,
        Transform::Rotate { .. } => 2,
        Transform::Skew { .. } => 3,
        Transform::Matrix { .. } => 4,
        Transform::List(_) => 5,
    }
}

fn classify_legacy_function(function: TransformFunction) -> u8 {
    match function {
        TransformFunction::Translate { .. } => 0,
        TransformFunction::Scale { .. } => 1,
        TransformFunction::Rotate { .. } => 2,
        TransformFunction::Skew { .. } => 3,
        TransformFunction::Matrix { .. } => 4,
    }
}

#[test]
fn single_axis_functions_map_to_existing_translate_and_scale_variants() {
    let sheet = style! { "
        .tx { transform: translateX(12px); }
        .ty { transform: translateY(-4.5px); }
        .sx { transform: scaleX(2); }
        .sy { transform: scaleY(-0.5); }
        .spaced { transform: translateX( 8px ) scaleY( +1.25 ); }
        .zero_x { transform: translateX(-0.0px); }
        .zero_y { transform: translateY(-0px); }
        .zero_scale { transform: scaleX(-0.0) scaleY(-0); }
        .unit { transform: scaleX(1) scaleY(1); }
        .repeat { transform: translateX(1px); transform: scaleY(3); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(Transform::Translate {
            x: Length::Px(12.0),
            y: Length::Px(0.0)
        })
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(Transform::Translate {
            x: Length::Px(0.0),
            y: Length::Px(-4.5)
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform,
        Some(Transform::Scale { x: 2.0, y: 1.0 })
    );
    assert_eq!(
        sheet.rules()[3].style.transform,
        Some(Transform::Scale { x: 1.0, y: -0.5 })
    );
    assert_eq!(
        sheet.rules()[4].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Px(8.0),
                y: Length::Px(0.0)
            },
            TransformFunction::Scale { x: 1.0, y: 1.25 },
        ]))
    );
    for index in [5, 6, 7, 8] {
        assert!(sheet.rules()[index].style.transform.is_some());
    }
    assert_eq!(
        sheet.rules()[9].style.transform,
        Some(Transform::Scale { x: 1.0, y: 3.0 })
    );
    assert_eq!(
        classify_legacy_transform(Transform::Translate {
            x: Length::Px(1.0),
            y: Length::Px(0.0)
        }),
        0
    );
    assert_eq!(
        classify_legacy_transform(Transform::Scale { x: 1.0, y: 2.0 }),
        1
    );
    assert_eq!(
        classify_legacy_function(TransformFunction::Translate {
            x: Length::Px(1.0),
            y: Length::Px(0.0)
        }),
        0
    );
    assert_eq!(
        classify_legacy_function(TransformFunction::Scale { x: 1.0, y: 2.0 }),
        1
    );
    match sheet.rules()[5].style.transform {
        Some(Transform::Translate {
            x: Length::Px(x),
            y: Length::Px(y),
        }) => {
            assert_positive_zero(x);
            assert_positive_zero(y);
        }
        other => panic!("expected explicit zero translate, got {other:?}"),
    }
}

#[test]
fn axis_functions_keep_order_capacity_and_alias_mapping_in_lists() {
    let sheet = style! { "
        .pair { transform: translateX(20px) scaleY(2); }
        .reverse { transform: scaleY(2) translateX(20px); }
        .eight { transform:
            translate(1px, 2px) scaleX(2) rotate(30deg) skewX(10deg)
            scaleY(-0.5) translateY(7px) matrix(1, 0, 0, 1, 4, 5) scaleX(0); }
    " };

    assert_eq!(
        sheet.rules()[0].style.transform,
        Some(list(&[
            TransformFunction::Translate {
                x: Length::Px(20.0),
                y: Length::Px(0.0)
            },
            TransformFunction::Scale { x: 1.0, y: 2.0 },
        ]))
    );
    assert_eq!(
        sheet.rules()[1].style.transform,
        Some(list(&[
            TransformFunction::Scale { x: 1.0, y: 2.0 },
            TransformFunction::Translate {
                x: Length::Px(20.0),
                y: Length::Px(0.0)
            },
        ]))
    );
    let eight = match sheet.rules()[2].style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected eight-item list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(
        eight.as_slice()[1],
        TransformFunction::Scale { x: 2.0, y: 1.0 }
    );
    assert_eq!(
        eight.as_slice()[4],
        TransformFunction::Scale { x: 1.0, y: -0.5 }
    );
    assert_eq!(
        eight.as_slice()[5],
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(7.0)
        }
    );
    assert_eq!(
        eight.as_slice()[7],
        TransformFunction::Scale { x: 0.0, y: 1.0 }
    );
}
