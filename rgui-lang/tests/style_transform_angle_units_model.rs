use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, Length, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag,
    Transform, TransformFunction, TransformList, ViewNode,
};

fn rad_to_deg(radians: f64) -> f32 {
    ((radians * 180.0) / std::f64::consts::PI) as f32
}

fn style_for<'a>(sheet: &'a StyleSheet, class: &str) -> &'a Style {
    sheet
        .rules()
        .iter()
        .find(|rule| {
            rule.selector.segments.iter().any(|segment| {
                segment
                    .iter()
                    .any(|part| matches!(part, SelectorPart::Class(value) if value == class))
            })
        })
        .map(|rule| &rule.style)
        .unwrap_or_else(|| panic!("missing class {class}"))
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn computed_transform_list(style: &Style) -> Option<TransformList> {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(80.0)),
                ..Style::default()
            },
        ),
        class_rule("target", style.clone()),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str("target"));
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(120, 80));
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("target"))
        .and_then(|node| node.transform_list)
}

fn assert_positive_zero(value: f32) {
    assert_eq!(value.to_bits(), 0.0_f32.to_bits());
}

fn assert_public_derives<T: std::fmt::Debug + Clone + PartialEq>() {}

#[test]
fn four_angle_units_produce_equivalent_public_styles_and_layout_lists() {
    let sheet = style! { "
        .deg { transform: rotate(180deg); }
        .turn { transform: rotate(0.5turn); }
        .grad { transform: rotate(200grad); }
        .rad { transform: rotate(3.141592653589793rad); }
        .skew_grad { transform: skew(50grad); }
        .skew_deg { transform: skew(45deg); }
        .skew_x_grad { transform: skewX(100grad); }
        .skew_x_deg { transform: skew(90deg, 0deg); }
        .skew_y_turn { transform: skewY(0.5turn); }
        .skew_y_deg { transform: skew(0deg, 180deg); }
        .mixed_rad { transform: skew(1rad, 0.5turn); }
    " };

    for (left, right) in [
        ("deg", "turn"),
        ("deg", "grad"),
        ("deg", "rad"),
        ("skew_grad", "skew_deg"),
        ("skew_x_grad", "skew_x_deg"),
        ("skew_y_turn", "skew_y_deg"),
    ] {
        let left_style = style_for(&sheet, left);
        let right_style = style_for(&sheet, right);
        assert_eq!(
            left_style.transform, right_style.transform,
            "{left} vs {right}"
        );
        assert_eq!(left_style, right_style, "{left} vs {right}");
        assert_eq!(
            computed_transform_list(left_style),
            computed_transform_list(right_style),
            "{left} vs {right} transform_list"
        );
    }
    assert_eq!(
        computed_transform_list(style_for(&sheet, "deg")),
        Some(
            TransformList::new(&[TransformFunction::Rotate { degrees: 180.0 }])
                .expect("single rotate list")
        )
    );
    assert_eq!(
        style_for(&sheet, "mixed_rad").transform,
        Some(Transform::Skew {
            x_degrees: rad_to_deg(1.0),
            y_degrees: 180.0,
        })
    );
    match style_for(&sheet, "skew_grad").transform {
        Some(Transform::Skew {
            x_degrees,
            y_degrees,
        }) => {
            assert_eq!(x_degrees, 45.0);
            assert_positive_zero(y_degrees);
        }
        other => panic!("expected skew, got {other:?}"),
    }
}

#[test]
fn one_two_and_eight_item_lists_and_repeated_declarations_keep_metadata() {
    let sheet = style! { "
        .two_units { transform: rotate(200grad) skewX(0.5turn); }
        .two_deg { transform: rotate(180deg) skewX(180deg); }
        .eight_units { transform:
            translate(1px, 2px) scale(2, 3) rotate(200grad) skew(1rad, 50grad)
            translate(-3px, 4px) rotate(0.5turn) scale(-1, 0.25) skewX(0.25turn); }
        .eight_deg { transform:
            translate(1px, 2px) scale(2, 3) rotate(180deg) skew(57.29577951308232deg, 45deg)
            translate(-3px, 4px) rotate(180deg) scale(-1, 0.25) skewX(90deg); }
        .repeat { transform: skew(0deg); transform: skew(50grad); }
    " };
    assert_eq!(
        style_for(&sheet, "two_units").transform,
        style_for(&sheet, "two_deg").transform
    );
    assert_eq!(
        computed_transform_list(style_for(&sheet, "two_units")),
        computed_transform_list(style_for(&sheet, "two_deg"))
    );
    let eight = match style_for(&sheet, "eight_units").transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected list, got {other:?}"),
    };
    assert_eq!(eight.len(), 8);
    assert_eq!(
        style_for(&sheet, "eight_units").transform,
        style_for(&sheet, "eight_deg").transform
    );
    assert_eq!(
        style_for(&sheet, "repeat").transform,
        Some(Transform::Skew {
            x_degrees: 45.0,
            y_degrees: 0.0,
        })
    );

    let one_item_list = TransformList::new(&[TransformFunction::Rotate {
        degrees: rad_to_deg(1.0),
    }])
    .expect("one-item list");
    let style = Style {
        transform: Some(Transform::List(one_item_list)),
        ..Style::default()
    };
    assert_eq!(computed_transform_list(&style), Some(one_item_list));

    let merged = StyleSheet::merge([
        StyleSheet::new(vec![class_rule(
            "repeat",
            Style {
                transform: Some(Transform::Skew {
                    x_degrees: 180.0,
                    y_degrees: 0.0,
                }),
                ..Style::default()
            },
        )]),
        StyleSheet::new(vec![class_rule(
            "repeat",
            Style {
                transform: Some(Transform::Skew {
                    x_degrees: 45.0,
                    y_degrees: 0.0,
                }),
                ..Style::default()
            },
        )]),
    ]);
    assert_eq!(
        merged.rules().last().map(|rule| rule.style.transform),
        Some(Some(Transform::Skew {
            x_degrees: 45.0,
            y_degrees: 0.0,
        }))
    );
}

#[test]
fn explicit_zero_and_programmatic_public_models_remain_compatible() {
    let sheet = style! { "
        .rotate_zero { transform: rotate(0turn); }
        .rotate_full { transform: rotate(1turn); }
        .skew_zero { transform: skew(0grad, 0turn); }
        .x_zero { transform: skewX(360deg); }
        .y_zero { transform: skewY(0rad); }
    " };
    for class in [
        "rotate_zero",
        "rotate_full",
        "skew_zero",
        "x_zero",
        "y_zero",
    ] {
        assert!(style_for(&sheet, class).transform.is_some(), "{class}");
    }
    assert_public_derives::<Transform>();
    assert_public_derives::<TransformFunction>();
    assert_public_derives::<TransformList>();
    let rotate = Transform::Rotate { degrees: 180.0 };
    let skew = Transform::Skew {
        x_degrees: 45.0,
        y_degrees: 0.0,
    };
    assert!(format!("{rotate:?}").contains("Rotate"));
    assert!(format!("{skew:?}").contains("Skew"));
    let function = TransformFunction::Skew {
        x_degrees: rad_to_deg(1.0),
        y_degrees: 180.0,
    };
    assert_eq!(function, function);
}
