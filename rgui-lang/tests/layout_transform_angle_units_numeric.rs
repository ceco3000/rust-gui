use rgui_graphics_core::{Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Position, Selector, SelectorPart,
    Style, StyleRule, StyleSheet, Tag, Transform, TransformFunction, TransformList, ViewNode,
};

const MAX_EXTENT: f32 = f32::MAX / 4.0;

fn rad_to_deg(radians: f64) -> f32 {
    ((radians * 180.0) / std::f64::consts::PI) as f32
}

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
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "expected finite value, got {value:?}");
    if value == 0.0 {
        assert_eq!(value.to_bits(), 0.0_f32.to_bits());
    }
}

fn assert_rect_safe(rect: Rect) {
    for value in [
        rect.x,
        rect.y,
        rect.width,
        rect.height,
        rect.right(),
        rect.bottom(),
    ] {
        assert_positive_zero(value);
    }
    assert!(rect.width >= 0.0 && rect.height >= 0.0);
}

fn assert_node_safe(node: &LayoutNode) {
    assert_rect_safe(node.local_border_box);
    assert_rect_safe(node.local_content_box);
    assert_rect_safe(node.border_box);
    assert_rect_safe(node.content_box);
    assert_rect_safe(node.clip_rect);
    for value in [
        node.translate.x,
        node.translate.y,
        node.scale.x,
        node.scale.y,
        node.rotate,
        node.skew_x_degrees,
        node.skew_y_degrees,
        node.transform_origin.x,
        node.transform_origin.y,
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
    ] {
        assert_positive_zero(value);
    }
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
    assert_eq!(node.border_box, node.border_polygon.bounds());
    assert_eq!(node.content_box, node.content_polygon.bounds());
    assert_eq!(node.clip_rect, node.clip_polygon.bounds());
}

fn assert_repeatable(
    view_node: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probes: &[Point],
) -> LayoutTree {
    let first = compute_layout(view_node, sheet, target);
    let second = compute_layout(view_node, sheet, target);
    assert_eq!(first, second);
    assert_eq!(first.nodes().len(), second.nodes().len());
    for (left, right) in first.nodes().iter().zip(second.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.transform_list, right.transform_list);
        assert_eq!(left.rotate, right.rotate);
        assert_eq!(left.skew_x_degrees, right.skew_x_degrees);
        assert_eq!(left.skew_y_degrees, right.skew_y_degrees);
        assert_eq!(left.local_to_final, right.local_to_final);
        assert_eq!(left.border_polygon, right.border_polygon);
        assert_eq!(left.content_polygon, right.content_polygon);
        assert_eq!(left.clip_polygon, right.clip_polygon);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.content_box, right.content_box);
        assert_eq!(left.clip_rect, right.clip_rect);
        assert_eq!(left.visible, right.visible);
        assert_node_safe(left);
    }
    assert_eq!(first.display_list(), second.display_list());
    for point in probes {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

fn single_skew_degrees(node: &LayoutNode) -> (f32, f32) {
    match node.transform_list.expect("transform list").as_slice() {
        [TransformFunction::Skew {
            x_degrees,
            y_degrees,
        }] => (*x_degrees, *y_degrees),
        other => panic!("expected single skew, got {other:?}"),
    }
}

fn absolute_style(left: f32, top: f32, transform: Transform) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(rgui_lang::Inset::Px(left)),
        top: Some(rgui_lang::Inset::Px(top)),
        width: Some(Length::Px(40.0)),
        height: Some(Length::Px(24.0)),
        transform: Some(transform),
        ..Style::default()
    }
}

#[test]
fn four_angle_units_match_equivalent_degrees_in_layout_payloads() {
    let sheet = style! { "
        .root { width: 360px; height: 280px; }
        .item { position: absolute; width: 52px; height: 28px; }
        .half_unit { left: 10px; top: 10px; transform: rotate(0.5turn); }
        .half_deg { left: 10px; top: 10px; transform: rotate(180deg); }
        .full_unit { left: 80px; top: 10px; transform: rotate(1turn); }
        .full_deg { left: 80px; top: 10px; transform: rotate(0deg); }
        .quarter_unit { left: 150px; top: 10px; transform: rotate(-0.25turn); }
        .quarter_deg { left: 150px; top: 10px; transform: rotate(-90deg); }
        .rad_unit { left: 220px; top: 10px; transform: rotate(1rad); }
        .rad_deg { left: 220px; top: 10px; transform: rotate(57.29577951308232deg); }
        .grad_unit { left: 290px; top: 10px; transform: rotate(200grad); }
        .grad_deg { left: 290px; top: 10px; transform: rotate(180deg); }
        .skew_unit { left: 10px; top: 80px; transform: skew(50grad, -0.25turn); }
        .skew_deg { left: 10px; top: 80px; transform: skew(45deg, -90deg); }
        .skew_x_unit { left: 80px; top: 80px; transform: skewX(100grad); }
        .skew_x_deg { left: 80px; top: 80px; transform: skew(90deg, 0deg); }
        .skew_y_unit { left: 150px; top: 80px; transform: skewY(1rad); }
        .skew_y_deg { left: 150px; top: 80px; transform: skew(0deg, 57.29577951308232deg); }
        .non_periodic { left: 220px; top: 80px; transform: skew(225grad, 1turn); }
        .non_periodic_deg { left: 220px; top: 80px; transform: skew(202.5deg, 360deg); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="half_unit" class="item half_unit" /><Panel id="half_deg" class="item half_deg" />
            <Panel id="full_unit" class="item full_unit" /><Panel id="full_deg" class="item full_deg" />
            <Panel id="quarter_unit" class="item quarter_unit" /><Panel id="quarter_deg" class="item quarter_deg" />
            <Panel id="rad_unit" class="item rad_unit" /><Panel id="rad_deg" class="item rad_deg" />
            <Panel id="grad_unit" class="item grad_unit" /><Panel id="grad_deg" class="item grad_deg" />
            <Panel id="skew_unit" class="item skew_unit" /><Panel id="skew_deg" class="item skew_deg" />
            <Panel id="skew_x_unit" class="item skew_x_unit" /><Panel id="skew_x_deg" class="item skew_x_deg" />
            <Panel id="skew_y_unit" class="item skew_y_unit" /><Panel id="skew_y_deg" class="item skew_y_deg" />
            <Panel id="non_periodic" class="item non_periodic" /><Panel id="non_periodic_deg" class="item non_periodic_deg" />
        </Row>
    };
    let tree = assert_repeatable(
        &view_node,
        &sheet,
        RenderTarget::new(360, 280),
        &[Point::new(25.0, 20.0), Point::new(120.0, 95.0)],
    );

    for (unit, deg) in [
        ("half_unit", "half_deg"),
        ("full_unit", "full_deg"),
        ("quarter_unit", "quarter_deg"),
        ("rad_unit", "rad_deg"),
        ("grad_unit", "grad_deg"),
        ("skew_unit", "skew_deg"),
        ("skew_x_unit", "skew_x_deg"),
        ("skew_y_unit", "skew_y_deg"),
        ("non_periodic", "non_periodic_deg"),
    ] {
        let left = node_by_id(&tree, unit);
        let right = node_by_id(&tree, deg);
        assert_eq!(left.transform_list, right.transform_list, "{unit} vs {deg}");
        assert_eq!(left.rotate, right.rotate, "{unit} vs {deg}");
        assert_eq!(left.skew_x_degrees, right.skew_x_degrees, "{unit} vs {deg}");
        assert_eq!(left.skew_y_degrees, right.skew_y_degrees, "{unit} vs {deg}");
        assert_eq!(left.local_to_final, right.local_to_final, "{unit} vs {deg}");
    }

    assert_eq!(node_by_id(&tree, "half_unit").rotate, 180.0);
    assert_eq!(node_by_id(&tree, "grad_unit").rotate, 180.0);
    assert_eq!(node_by_id(&tree, "full_unit").rotate, 0.0);
    assert_positive_zero(node_by_id(&tree, "full_unit").rotate);
    assert_eq!(node_by_id(&tree, "quarter_unit").rotate, -90.0);
    assert_eq!(node_by_id(&tree, "rad_unit").rotate, rad_to_deg(1.0));

    let skew = single_skew_degrees(node_by_id(&tree, "skew_unit"));
    assert_eq!(skew, (45.0, -90.0));
    let skew_x = single_skew_degrees(node_by_id(&tree, "skew_x_unit"));
    assert_eq!(skew_x, (90.0, 0.0));
    assert_positive_zero(skew_x.1);
    let skew_y = single_skew_degrees(node_by_id(&tree, "skew_y_unit"));
    assert_eq!(skew_y, (0.0, rad_to_deg(1.0)));
    assert_positive_zero(skew_y.0);
    assert_eq!(
        single_skew_degrees(node_by_id(&tree, "non_periodic")),
        (202.5, 360.0)
    );
}

#[test]
fn programmatic_extreme_and_singular_angles_are_safe_deterministic_and_unpainted() {
    let cases = [
        ("rotate_nan", Transform::Rotate { degrees: f32::NAN }),
        (
            "rotate_inf",
            Transform::Rotate {
                degrees: f32::INFINITY,
            },
        ),
        (
            "skew_nan",
            Transform::Skew {
                x_degrees: f32::NAN,
                y_degrees: f32::NAN,
            },
        ),
        (
            "skew_nonfinite",
            Transform::Skew {
                x_degrees: f32::NEG_INFINITY,
                y_degrees: f32::INFINITY,
            },
        ),
        (
            "negative_zero_skew",
            Transform::Skew {
                x_degrees: -0.0,
                y_degrees: -0.0,
            },
        ),
        ("negative_zero_rotate", Transform::Rotate { degrees: -0.0 }),
        (
            "near_max_skew",
            Transform::Skew {
                x_degrees: MAX_EXTENT * 1.5,
                y_degrees: -MAX_EXTENT * 1.5,
            },
        ),
        (
            "extreme_skew",
            Transform::Skew {
                x_degrees: f32::MAX,
                y_degrees: f32::MIN,
            },
        ),
        (
            "skew_45_45",
            Transform::Skew {
                x_degrees: 45.0,
                y_degrees: 45.0,
            },
        ),
        (
            "skew_30_60",
            Transform::Skew {
                x_degrees: 30.0,
                y_degrees: 60.0,
            },
        ),
        (
            "skew_90_0",
            Transform::Skew {
                x_degrees: 90.0,
                y_degrees: 0.0,
            },
        ),
    ];
    let singular = ["skew_45_45", "skew_30_60", "skew_90_0"];
    let mut rules = vec![class_rule(
        "root",
        Style {
            width: Some(Length::Px(360.0)),
            height: Some(Length::Px(240.0)),
            ..Style::default()
        },
    )];
    let mut root = ViewNode::new(Tag::Row).class_str("root");
    for (index, (id, transform)) in cases.iter().enumerate() {
        let left = 10.0 + (index % 4) as f32 * 85.0;
        let top = 20.0 + (index / 4) as f32 * 70.0;
        let mut style = absolute_style(left, top, *transform);
        style.background_color = singular
            .contains(id)
            .then_some(rgui_graphics_core::Color::rgb(255, 0, 0));
        rules.push(class_rule(id, style));
        root = root.extend_child(ViewNode::new(Tag::Panel).id(*id).class_str(id));
    }
    let sheet = StyleSheet::new(rules);
    let target = RenderTarget::new(360, 240);
    let probes = cases
        .iter()
        .map(|(id, _)| {
            let left =
                10.0 + (cases.iter().position(|(name, _)| name == id).unwrap() % 4) as f32 * 85.0;
            let top =
                20.0 + (cases.iter().position(|(name, _)| name == id).unwrap() / 4) as f32 * 70.0;
            Point::new(left + 20.0, top + 12.0)
        })
        .collect::<Vec<_>>();
    let tree = assert_repeatable(&root, &sheet, target, &probes);

    for id in ["rotate_nan", "rotate_inf", "negative_zero_rotate"] {
        let node = node_by_id(&tree, id);
        assert_eq!(
            node.transform_list,
            Some(TransformList::new(&[TransformFunction::Rotate { degrees: 0.0 }]).unwrap())
        );
        assert_eq!(node.rotate.to_bits(), 0.0_f32.to_bits());
    }
    for id in ["skew_nan", "skew_nonfinite", "negative_zero_skew"] {
        let node = node_by_id(&tree, id);
        let (x, y) = single_skew_degrees(node);
        assert_eq!(x.to_bits(), 0.0_f32.to_bits());
        assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        assert_eq!(
            node.transform_list,
            TransformList::new(&[TransformFunction::Skew {
                x_degrees: 0.0,
                y_degrees: 0.0,
            }])
            .ok()
        );
    }
    for id in ["near_max_skew", "extreme_skew"] {
        let node = node_by_id(&tree, id);
        assert_eq!(single_skew_degrees(node), (MAX_EXTENT, -MAX_EXTENT));
        assert_eq!(node.skew_x_degrees, MAX_EXTENT);
        assert_eq!(node.skew_y_degrees, -MAX_EXTENT);
    }
    for id in [
        "rotate_nan",
        "rotate_inf",
        "skew_nan",
        "skew_nonfinite",
        "negative_zero_skew",
        "negative_zero_rotate",
        "near_max_skew",
        "extreme_skew",
    ] {
        let node = node_by_id(&tree, id);
        assert!(node.visible, "{id}");
        assert!(node.local_to_final.inverse().is_some(), "{id}");
    }

    for id in singular {
        let node = node_by_id(&tree, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
        assert!(tree
            .display_list()
            .commands
            .iter()
            .all(|command| match command {
                rgui_graphics_core::DrawCommand::FillRect(fill) =>
                    fill.affine != node.local_to_final,
                rgui_graphics_core::DrawCommand::StrokeRect(stroke) =>
                    stroke.affine != node.local_to_final,
            }));
        if let Some(point) = node.local_to_final.map_point(Point::new(20.0, 12.0)) {
            assert_ne!(tree.hit_test(point), Some(node.id));
        }
        assert_node_safe(node);
    }
    assert!(tree.display_list().commands.is_empty());
}
