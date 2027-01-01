use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, LayoutNode, LayoutTree, Length, Point as LangPoint, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Tag, Transform, TransformFunction, TransformList,
    TransformOrigin, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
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

fn single_target_layout(sheet: &StyleSheet, class: &str) -> LayoutTree {
    let root: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Panel).id("target").class_str(class));
    compute_layout(&root, sheet, RenderTarget::new(240, 180))
}

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "non-finite value {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_node_safe(node: &LayoutNode) {
    for value in [
        node.border_box.x,
        node.border_box.y,
        node.border_box.width,
        node.border_box.height,
        node.border_box.right(),
        node.border_box.bottom(),
        node.content_box.x,
        node.content_box.y,
        node.content_box.width,
        node.content_box.height,
        node.content_box.right(),
        node.content_box.bottom(),
        node.clip_rect.x,
        node.clip_rect.y,
        node.clip_rect.width,
        node.clip_rect.height,
        node.clip_rect.right(),
        node.clip_rect.bottom(),
        node.local_border_box.x,
        node.local_border_box.y,
        node.local_border_box.width,
        node.local_border_box.height,
        node.local_content_box.x,
        node.local_content_box.y,
        node.local_content_box.width,
        node.local_content_box.height,
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
        node.transform_origin.x,
        node.transform_origin.y,
        node.scale.x,
        node.scale.y,
    ] {
        assert_positive_zero(value);
    }
    assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
    assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
    assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
    assert!(node.local_border_box.width >= 0.0 && node.local_border_box.height >= 0.0);
    assert!(node.local_content_box.width >= 0.0 && node.local_content_box.height >= 0.0);
    for polygon in [
        &node.border_polygon,
        &node.content_polygon,
        &node.clip_polygon,
    ] {
        for vertex in polygon.vertices() {
            assert_positive_zero(vertex.x);
            assert_positive_zero(vertex.y);
        }
    }
}

fn assert_equivalent_nodes(left: &LayoutNode, right: &LayoutNode) {
    assert_eq!(left.translate, right.translate);
    assert_eq!(left.scale, right.scale);
    assert_eq!(left.rotate, right.rotate);
    assert_eq!(left.skew_x_degrees, right.skew_x_degrees);
    assert_eq!(left.skew_y_degrees, right.skew_y_degrees);
    assert_eq!(left.transform_list, right.transform_list);
    assert_eq!(left.transform_origin, right.transform_origin);
    assert_eq!(left.local_border_box, right.local_border_box);
    assert_eq!(left.local_content_box, right.local_content_box);
    assert_eq!(left.local_to_final, right.local_to_final);
    assert_eq!(left.border_polygon, right.border_polygon);
    assert_eq!(left.content_polygon, right.content_polygon);
    assert_eq!(left.clip_polygon, right.clip_polygon);
    assert_eq!(left.border_box, right.border_box);
    assert_eq!(left.content_box, right.content_box);
    assert_eq!(left.clip_rect, right.clip_rect);
    assert_eq!(left.visible, right.visible);
}

fn assert_repeatable_queries(
    view_node: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probes: &[Point],
) -> LayoutTree {
    let first = compute_layout(view_node, sheet, target);
    let second = compute_layout(view_node, sheet, target);
    assert_eq!(first, second);
    for node in first.nodes() {
        assert_node_safe(node);
    }
    for point in probes {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

fn scale_fields(transform: Option<Transform>) -> (f32, f32) {
    match transform {
        Some(Transform::Scale { x, y }) => (x, y),
        other => panic!("expected direct scale transform, got {other:?}"),
    }
}

fn function_scale_fields(function: TransformFunction) -> (f32, f32) {
    match function {
        TransformFunction::Scale { x, y } => (x, y),
        other => panic!("expected scale transform function, got {other:?}"),
    }
}

#[test]
fn percentage_scale_matches_unitless_equivalent_across_origins_and_box_model() {
    let sheet = style! { "
        .root { width: 240px; height: 180px; align-items: flex-start; }
        .shape { position: absolute; left: 20px; top: 15px; width: 80px; height: 40px; padding: 6px; border-width: 2px; background-color: #336699; }
        .p_default { transform: scale(50%); }
        .u_default { transform: scale(0.5); }
        .p_px { transform-origin: 10px 20px; transform: scale(75%, -40%); }
        .u_px { transform-origin: 10px 20px; transform: scale(0.75, -0.4); }
        .p_pct_px { transform-origin: 10% 20px; transform: scale(60%); }
        .u_pct_px { transform-origin: 10% 20px; transform: scale(0.6); }
        .p_zero_pct { transform-origin: 0% 50%; transform: scale(125%, -60%); }
        .u_zero_pct { transform-origin: 0% 50%; transform: scale(1.25, -0.6); }
        .p_full_pct { transform-origin: 100% 100%; transform: scale(150%); }
        .u_full_pct { transform-origin: 100% 100%; transform: scale(1.5); }
        .p_outside_pct { transform-origin: -25% 150%; transform: scale(125%, 60%); }
        .u_outside_pct { transform-origin: -25% 150%; transform: scale(1.25, 0.6); }
    " };

    for (percent_class, plain_class) in [
        ("p_default", "u_default"),
        ("p_px", "u_px"),
        ("p_pct_px", "u_pct_px"),
        ("p_zero_pct", "u_zero_pct"),
        ("p_full_pct", "u_full_pct"),
        ("p_outside_pct", "u_outside_pct"),
    ] {
        let percent_tree = single_target_layout(&sheet, &format!("shape {percent_class}"));
        let plain_tree = single_target_layout(&sheet, &format!("shape {plain_class}"));
        let percent_node = node_by_id(&percent_tree, "target");
        let plain_node = node_by_id(&plain_tree, "target");

        assert_equivalent_nodes(percent_node, plain_node);
        assert_eq!(
            percent_node.transform_list, plain_node.transform_list,
            "{percent_class} vs {plain_class}"
        );
        assert_ne!(percent_node.transform_list, None);
        assert!(percent_node.visible, "{percent_class} must stay visible");
        assert!(percent_node.border_polygon.area() > 0.0);
        assert!(percent_node.content_polygon.area() > 0.0);
        assert!(percent_node.clip_polygon.area() > 0.0);

        let local_center = Point::new(
            percent_node.local_border_box.x + percent_node.local_border_box.width * 0.5,
            percent_node.local_border_box.y + percent_node.local_border_box.height * 0.5,
        );
        let center = percent_node
            .local_to_final
            .map_point(local_center)
            .expect("finite scale maps local center");
        assert!(percent_node.clip_polygon.contains(center));
        assert_eq!(percent_tree.hit_test(center), Some(percent_node.id));
        assert_eq!(plain_tree.hit_test(center), Some(plain_node.id));

        for local in [
            local_center,
            Point::new(percent_node.local_border_box.x + 0.5, local_center.y),
            Point::new(percent_node.local_border_box.right() - 0.5, local_center.y),
            Point::new(local_center.x, percent_node.local_border_box.y + 0.5),
            Point::new(local_center.x, percent_node.local_border_box.bottom() - 0.5),
        ] {
            let Some(point) = percent_node.local_to_final.map_point(local) else {
                continue;
            };
            assert_eq!(
                percent_tree.hit_test(point),
                plain_tree.hit_test(point),
                "{percent_class} probe {point:?}"
            );
        }
        for probe in [
            Point::new(0.0, 0.0),
            Point::new(240.0, 180.0),
            Point::new(-10.0, -10.0),
            Point::new(f32::NAN, 0.0),
        ] {
            assert_eq!(
                percent_tree.hit_test(probe),
                plain_tree.hit_test(probe),
                "{percent_class} probe {probe:?}"
            );
        }
        assert_node_safe(percent_node);
        assert_node_safe(plain_node);
    }
}

#[test]
fn negative_zero_percentage_scale_normalizes_macro_and_layout_bits() {
    let sheet = style! { "
        .root { width: 160px; height: 100px; align-items: flex-start; }
        .both { width: 40px; height: 20px; flex-shrink: 0; transform: scale(-0%); }
        .axis_x { width: 40px; height: 20px; flex-shrink: 0; transform: scaleX(-0%); }
        .axis_y { width: 40px; height: 20px; flex-shrink: 0; transform: scaleY(-0%); }
    " };

    let (both_x, both_y) = scale_fields(style_for(&sheet, "both").transform);
    assert_eq!(both_x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(both_y.to_bits(), 0.0_f32.to_bits());
    let (axis_x, axis_x_y) = scale_fields(style_for(&sheet, "axis_x").transform);
    assert_eq!(axis_x.to_bits(), 0.0_f32.to_bits());
    assert_eq!(axis_x_y.to_bits(), 1.0_f32.to_bits());
    let (axis_y_x, axis_y) = scale_fields(style_for(&sheet, "axis_y").transform);
    assert_eq!(axis_y_x.to_bits(), 1.0_f32.to_bits());
    assert_eq!(axis_y.to_bits(), 0.0_f32.to_bits());

    for (class, expected_x, expected_y) in [
        ("both", 0.0_f32, 0.0_f32),
        ("axis_x", 0.0_f32, 1.0_f32),
        ("axis_y", 1.0_f32, 0.0_f32),
    ] {
        let tree = single_target_layout(&sheet, class);
        let node = node_by_id(&tree, "target");
        assert_eq!(node.scale.x.to_bits(), expected_x.to_bits(), "{class} x");
        assert_eq!(node.scale.y.to_bits(), expected_y.to_bits(), "{class} y");
        assert_eq!(node.local_to_final.a.to_bits(), expected_x.to_bits());
        assert_eq!(node.local_to_final.d.to_bits(), expected_y.to_bits());
        assert!(!node.visible, "{class} zero axis must be invisible");
        assert_node_safe(node);
    }
}

#[test]
fn huge_percentage_scale_preserves_macro_value_then_layout_clamps_equally_to_unitless() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; align-items: flex-start; }
        .giant_pct { width: 30px; height: 20px; flex-shrink: 0; transform: scale(500000000%); }
        .giant_plain { width: 30px; height: 20px; flex-shrink: 0; transform: scale(5000000); }
        .giant_neg_pct { width: 30px; height: 20px; flex-shrink: 0; transform: scale(-500000000%); }
        .giant_neg_plain { width: 30px; height: 20px; flex-shrink: 0; transform: scale(-5000000); }
    " };

    let expected_positive = Some(Transform::Scale {
        x: 5_000_000.0,
        y: 5_000_000.0,
    });
    let expected_negative = Some(Transform::Scale {
        x: -5_000_000.0,
        y: -5_000_000.0,
    });
    assert_eq!(style_for(&sheet, "giant_pct").transform, expected_positive);
    assert_eq!(
        style_for(&sheet, "giant_plain").transform,
        expected_positive
    );
    assert_eq!(
        style_for(&sheet, "giant_neg_pct").transform,
        expected_negative
    );
    assert_eq!(
        style_for(&sheet, "giant_neg_plain").transform,
        expected_negative
    );

    for (percent_class, plain_class, expected_scale) in [
        ("giant_pct", "giant_plain", 1_000_000.0_f32),
        ("giant_neg_pct", "giant_neg_plain", -1_000_000.0_f32),
    ] {
        let percent_tree = single_target_layout(&sheet, percent_class);
        let plain_tree = single_target_layout(&sheet, plain_class);
        let percent_node = node_by_id(&percent_tree, "target");
        let plain_node = node_by_id(&plain_tree, "target");
        assert_eq!(
            percent_node.scale,
            LangPoint::new(expected_scale, expected_scale)
        );
        assert_eq!(percent_node.scale, plain_node.scale);
        assert_eq!(percent_node.transform_list, plain_node.transform_list);
        assert_equivalent_nodes(percent_node, plain_node);
        assert_node_safe(percent_node);
        assert_node_safe(plain_node);
    }
}

#[test]
fn programmatic_non_finite_and_extreme_scale_values_normalize_repeatably() {
    let base = style! { "
        .root { width: 200px; height: 140px; align-items: flex-start; }
        .shape { position: absolute; left: 12px; top: 10px; width: 40px; height: 20px; padding: 2px; border-width: 1px; background-color: #224466; }
    " };
    let non_finite_list = TransformList::new(&[TransformFunction::Scale {
        x: f32::NAN,
        y: f32::NEG_INFINITY,
    }])
    .expect("non-empty list");
    let mixed_extreme_list = TransformList::new(&[
        TransformFunction::Scale {
            x: f32::MAX,
            y: -f32::MAX,
        },
        TransformFunction::Scale {
            x: f32::NAN,
            y: f32::INFINITY,
        },
    ])
    .expect("non-empty list");
    let negative_zero_list = TransformList::new(&[
        TransformFunction::Scale { x: -0.0, y: -0.0 },
        TransformFunction::Scale { x: -0.0, y: 0.5 },
    ])
    .expect("non-empty list");

    assert_eq!(
        function_scale_fields(non_finite_list.as_slice()[0]),
        (1.0, 1.0)
    );
    assert_eq!(
        function_scale_fields(mixed_extreme_list.as_slice()[0]),
        (1_000_000.0, -1_000_000.0)
    );
    assert_eq!(
        function_scale_fields(mixed_extreme_list.as_slice()[1]),
        (1.0, 1.0)
    );
    for (function, expected_y) in negative_zero_list.as_slice().iter().zip([0.0_f32, 0.5_f32]) {
        let (x, y) = function_scale_fields(*function);
        assert_eq!(x.to_bits(), 0.0_f32.to_bits());
        assert_eq!(y.to_bits(), expected_y.to_bits());
    }

    let sheet = StyleSheet::merge([
        base,
        StyleSheet::new(vec![
            class_rule(
                "direct_nan",
                Style {
                    transform: Some(Transform::Scale {
                        x: f32::NAN,
                        y: f32::INFINITY,
                    }),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Px(f32::NEG_INFINITY),
                        y: Length::Px(f32::MAX),
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "direct_extreme",
                Style {
                    transform: Some(Transform::Scale {
                        x: f32::MAX,
                        y: -f32::MAX,
                    }),
                    transform_origin: Some(TransformOrigin {
                        x: Length::Percent(f32::NAN),
                        y: Length::Px(-f32::MAX),
                    }),
                    ..Style::default()
                },
            ),
            class_rule(
                "direct_negative_zero",
                Style {
                    transform: Some(Transform::Scale { x: -0.0, y: -0.0 }),
                    ..Style::default()
                },
            ),
            class_rule(
                "list_non_finite",
                Style {
                    transform: Some(Transform::List(non_finite_list)),
                    ..Style::default()
                },
            ),
            class_rule(
                "list_extreme",
                Style {
                    transform: Some(Transform::List(mixed_extreme_list)),
                    ..Style::default()
                },
            ),
            class_rule(
                "list_negative_zero",
                Style {
                    transform: Some(Transform::List(negative_zero_list)),
                    ..Style::default()
                },
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .class_str("root")
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("direct_nan")
                .class_str("shape direct_nan"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("direct_extreme")
                .class_str("shape direct_extreme"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("direct_negative_zero")
                .class_str("shape direct_negative_zero"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("list_non_finite")
                .class_str("shape list_non_finite"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("list_extreme")
                .class_str("shape list_extreme"),
        )
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("list_negative_zero")
                .class_str("shape list_negative_zero"),
        );
    let tree = assert_repeatable_queries(
        &view_node,
        &sheet,
        RenderTarget::new(200, 140),
        &[
            Point::new(0.0, 0.0),
            Point::new(32.0, 20.0),
            Point::new(200.0, 140.0),
            Point::new(f32::NAN, 0.0),
        ],
    );

    let direct_nan = node_by_id(&tree, "direct_nan");
    assert_eq!(direct_nan.scale, LangPoint::new(1.0, 1.0));
    assert_eq!(direct_nan.local_to_final, Affine2D::translation(12.0, 10.0));

    let direct_extreme = node_by_id(&tree, "direct_extreme");
    assert_eq!(
        direct_extreme.scale,
        LangPoint::new(1_000_000.0, -1_000_000.0)
    );

    let direct_negative_zero = node_by_id(&tree, "direct_negative_zero");
    for value in [
        direct_negative_zero.scale.x,
        direct_negative_zero.scale.y,
        direct_negative_zero.local_to_final.a,
        direct_negative_zero.local_to_final.d,
    ] {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
    assert!(!direct_negative_zero.visible);

    let list_non_finite_node = node_by_id(&tree, "list_non_finite");
    assert_eq!(list_non_finite_node.transform_list, Some(non_finite_list));
    assert_eq!(
        list_non_finite_node.local_to_final,
        Affine2D::translation(12.0, 10.0)
    );

    let list_extreme_node = node_by_id(&tree, "list_extreme");
    assert_eq!(list_extreme_node.transform_list, Some(mixed_extreme_list));
    let expected_extreme = Affine2D::translation(12.0, 10.0)
        .after(Affine2D::translation(
            list_extreme_node.transform_origin.x,
            list_extreme_node.transform_origin.y,
        ))
        .after(Affine2D::scaling(1_000_000.0, -1_000_000.0))
        .after(Affine2D::translation(
            -list_extreme_node.transform_origin.x,
            -list_extreme_node.transform_origin.y,
        ));
    assert_eq!(list_extreme_node.local_to_final, expected_extreme);

    let list_negative_zero_node = node_by_id(&tree, "list_negative_zero");
    assert_eq!(
        list_negative_zero_node.transform_list,
        Some(negative_zero_list)
    );
    assert_eq!(list_negative_zero_node.local_to_final.inverse(), None);
    assert!(!list_negative_zero_node.visible);
}
