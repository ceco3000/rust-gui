use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, Length, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag,
    Transform, TransformFunction, TransformList, ViewNode,
};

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

fn scale_fields(transform: Transform) -> (f32, f32) {
    match transform {
        Transform::Scale { x, y } => {
            let _: f32 = x;
            let _: f32 = y;
            (x, y)
        }
        other => panic!("expected direct scale transform, got {other:?}"),
    }
}

fn function_scale_fields(function: TransformFunction) -> (f32, f32) {
    match function {
        TransformFunction::Scale { x, y } => {
            let _: f32 = x;
            let _: f32 = y;
            (x, y)
        }
        other => panic!("expected scale transform function, got {other:?}"),
    }
}

fn list_value(style: &Style) -> TransformList {
    match style.transform {
        Some(Transform::List(value)) => value,
        other => panic!("expected transform list, got {other:?}"),
    }
}

fn assert_scale(style: &Style, expected_x: f32, expected_y: f32) {
    let transform = style.transform.expect("expected explicit transform");
    assert_eq!(scale_fields(transform), (expected_x, expected_y));
}

#[test]
fn percentage_and_unitless_scale_styles_are_equivalent_without_source_identity() {
    let sheet = style! { "
        .percent { transform: scale(50%); }
        .plain { transform: scale(0.5); }
        .negative_percent { transform: scale(-12.5%); }
        .negative_plain { transform: scale(-0.125); }
        .axis_x_percent { transform: scaleX(50%); }
        .axis_x_plain { transform: scaleX(0.5); }
        .axis_y_percent { transform: scaleY(-100%); }
        .axis_y_plain { transform: scaleY(-1); }
        .mixed_percent { transform: scale(50%, 2); }
        .mixed_plain { transform: scale(0.5, 2); }
        .mixed_y_percent { transform: scale(2, -25%); }
        .mixed_y_plain { transform: scale(2, -0.25); }
        .list_percent { transform: scale(50%) rotate(10deg) scaleY(-100%); }
        .list_plain { transform: scale(0.5) rotate(10deg) scaleY(-1); }
    " };

    for (left, right) in [
        ("percent", "plain"),
        ("negative_percent", "negative_plain"),
        ("axis_x_percent", "axis_x_plain"),
        ("axis_y_percent", "axis_y_plain"),
        ("mixed_percent", "mixed_plain"),
        ("mixed_y_percent", "mixed_y_plain"),
        ("list_percent", "list_plain"),
    ] {
        let left_style = style_for(&sheet, left);
        let right_style = style_for(&sheet, right);
        let _: Option<Transform> = left_style.transform;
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
        scale_fields(style_for(&sheet, "percent").transform.unwrap()),
        (0.5, 0.5)
    );
    assert_eq!(
        function_scale_fields(TransformFunction::Scale { x: 0.5, y: 0.5 }),
        (0.5, 0.5)
    );

    let expected_list = TransformList::new(&[
        TransformFunction::Scale { x: 0.5, y: 0.5 },
        TransformFunction::Rotate { degrees: 10.0 },
        TransformFunction::Scale { x: 1.0, y: -1.0 },
    ])
    .expect("valid list");
    assert_eq!(list_value(style_for(&sheet, "list_percent")), expected_list);
    assert_eq!(list_value(style_for(&sheet, "list_plain")), expected_list);
}

#[test]
fn explicit_identity_repeated_declarations_and_unclamped_payloads_remain_compatible() {
    let sheet = style! { "
        .hundred { transform: scale(100%); }
        .zero { transform: scale(0%); }
        .unit_x { transform: scaleX(1); }
        .zero_y { transform: scaleY(0); }
        .repeat_unit { transform: scale(50%); transform: scale(0.75); }
        .repeat_percent { transform: scale(0.75); transform: scale(75%); }
        .huge_percent { transform: scale(500000000%); }
        .huge_plain { transform: scale(5000000); }
        .huge_negative_percent { transform: scale(-500000000%); }
    " };

    for class in ["hundred", "zero", "unit_x", "zero_y"] {
        assert!(style_for(&sheet, class).transform.is_some(), "{class}");
    }
    assert_scale(style_for(&sheet, "hundred"), 1.0, 1.0);
    assert_scale(style_for(&sheet, "zero"), 0.0, 0.0);
    assert_scale(style_for(&sheet, "unit_x"), 1.0, 1.0);
    assert_scale(style_for(&sheet, "zero_y"), 1.0, 0.0);

    let repeated_unit = style_for(&sheet, "repeat_unit");
    let repeated_percent = style_for(&sheet, "repeat_percent");
    assert_eq!(repeated_unit.transform, repeated_percent.transform);
    assert_scale(repeated_unit, 0.75, 0.75);

    let huge_percent = style_for(&sheet, "huge_percent");
    let huge_plain = style_for(&sheet, "huge_plain");
    assert_eq!(huge_percent.transform, huge_plain.transform);
    assert_scale(huge_percent, 5_000_000.0, 5_000_000.0);
    assert_scale(
        style_for(&sheet, "huge_negative_percent"),
        -5_000_000.0,
        -5_000_000.0,
    );
}
