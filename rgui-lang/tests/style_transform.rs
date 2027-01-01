use rgui_lang::Length;
use rgui_lang::{Style, StyleQuery, StyleRule, StyleSheet, Tag, Transform};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: rgui_lang::Selector {
            segments: vec![vec![rgui_lang::SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn transform_is_public_reexported_and_has_required_traits() {
    assert_transform_traits::<Transform>();
    let value = Transform::Translate {
        x: Length::Px(12.0),
        y: Length::Px(-4.5),
    };
    let copied = value;
    assert_eq!(value, copied);
    assert_eq!(
        format!("{value:?}"),
        "Translate { x: Px(12.0), y: Px(-4.5) }"
    );
    match value {
        Transform::Translate { x, y } => {
            assert_eq!(x, Length::Px(12.0));
            assert_eq!(y, Length::Px(-4.5));
        }
        Transform::Scale { .. }
        | Transform::Rotate { .. }
        | Transform::Skew { .. }
        | Transform::Matrix { .. }
        | Transform::List(_) => {
            panic!("expected translate transform")
        }
    }
    assert_eq!(Style::default().transform, None);
}

#[test]
fn rotate_cascades_independently_from_transform_origin() {
    assert_transform_traits::<Transform>();
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "rotate", "origin", "empty"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        class_rule(
            "base",
            Style {
                transform: Some(Transform::Rotate { degrees: 15.0 }),
                transform_origin: Some(rgui_lang::TransformOrigin {
                    x: rgui_lang::Length::Px(2.0),
                    y: rgui_lang::Length::Px(3.0),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "rotate",
            Style {
                transform: Some(Transform::Rotate { degrees: -45.0 }),
                ..Style::default()
            },
        ),
        class_rule(
            "origin",
            Style {
                transform_origin: Some(rgui_lang::TransformOrigin {
                    x: rgui_lang::Length::Px(7.0),
                    y: rgui_lang::Length::Px(9.0),
                }),
                ..Style::default()
            },
        ),
        class_rule("empty", Style::default()),
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Rotate { degrees: -45.0 })
    );
    assert_eq!(
        resolved.transform_origin,
        Some(rgui_lang::TransformOrigin {
            x: Length::Px(7.0),
            y: Length::Px(9.0),
        })
    );
}

#[test]
fn transform_cascades_independently_and_preserves_other_fields() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "override", "empty"],
        ancestors: &[],
    };
    let base = StyleSheet::new(vec![class_rule(
        "base",
        Style {
            width: Some(rgui_lang::Length::Px(120.0)),
            padding: Some(8.0),
            position: Some(rgui_lang::Position::Relative),
            transform: Some(Transform::Translate {
                x: Length::Px(8.0),
                y: Length::Px(-2.0),
            }),
            ..Style::default()
        },
    )]);
    let override_sheet = StyleSheet::new(vec![
        class_rule(
            "override",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(-5.0),
                    y: Length::Px(3.0),
                }),
                ..Style::default()
            },
        ),
        class_rule("empty", Style::default()),
    ]);
    let resolved = StyleSheet::merge([base, override_sheet]).resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Translate {
            x: Length::Px(-5.0),
            y: Length::Px(3.0)
        })
    );
    assert_eq!(resolved.width, Some(rgui_lang::Length::Px(120.0)));
    assert_eq!(resolved.padding, Some(8.0));
    assert_eq!(resolved.position, Some(rgui_lang::Position::Relative));
}

#[test]
fn none_transform_does_not_clear_existing_transform_in_lower_rule() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "empty"],
        ancestors: &[],
    };
    let base = StyleSheet::new(vec![class_rule(
        "base",
        Style {
            transform: Some(Transform::Translate {
                x: Length::Px(1.0),
                y: Length::Px(2.0),
            }),
            ..Style::default()
        },
    )]);
    let empty = StyleSheet::new(vec![class_rule("empty", Style::default())]);
    let resolved = StyleSheet::merge([base, empty]).resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Translate {
            x: Length::Px(1.0),
            y: Length::Px(2.0)
        })
    );
}
