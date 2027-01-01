use rgui_lang::{
    LayoutNode, Length, Style, StyleQuery, StyleRule, StyleSheet, Tag, Transform, TransformOrigin,
};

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
fn transform_skew_surface_keeps_traits_and_explicit_zero_identity() {
    assert_transform_traits::<Transform>();
    let zero = Transform::Skew {
        x_degrees: 0.0,
        y_degrees: 0.0,
    };
    let copied = zero;
    assert_eq!(zero, copied);
    assert_ne!(Some(zero), None::<Transform>);
    match zero {
        Transform::Skew {
            x_degrees,
            y_degrees,
        } => {
            assert_eq!(x_degrees, 0.0);
            assert_eq!(y_degrees, 0.0);
        }
        Transform::Translate { .. }
        | Transform::Scale { .. }
        | Transform::Rotate { .. }
        | Transform::Matrix { .. }
        | Transform::List(_) => {
            panic!("expected skew transform")
        }
    }
    let _: fn(&LayoutNode) -> (f32, f32) = |node| (node.skew_x_degrees, node.skew_y_degrees);
}

#[test]
fn skew_cascades_independently_from_transform_origin() {
    let query = StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "skew", "origin", "empty"],
        ancestors: &[],
    };
    let sheet = StyleSheet::new(vec![
        class_rule(
            "base",
            Style {
                transform: Some(Transform::Skew {
                    x_degrees: 10.0,
                    y_degrees: -5.0,
                }),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(2.0),
                    y: Length::Px(3.0),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "skew",
            Style {
                transform: Some(Transform::Skew {
                    x_degrees: -25.0,
                    y_degrees: 15.0,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "origin",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(7.0),
                    y: Length::Px(9.0),
                }),
                ..Style::default()
            },
        ),
        class_rule("empty", Style::default()),
    ]);
    let resolved = sheet.resolve(&query);
    assert_eq!(
        resolved.transform,
        Some(Transform::Skew {
            x_degrees: -25.0,
            y_degrees: 15.0
        })
    );
    assert_eq!(
        resolved.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(7.0),
            y: Length::Px(9.0),
        })
    );
}
