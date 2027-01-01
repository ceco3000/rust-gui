use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, TransformFunction, TransformList, TransformOrigin, ViewNode,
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
        .unwrap_or_else(|| panic!("missing node {id}"))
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

fn assert_repeatable(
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
        assert_eq!(node.border_box, node.border_polygon.bounds());
        assert_eq!(node.content_box, node.content_polygon.bounds());
        assert_eq!(node.clip_rect, node.clip_polygon.bounds());
    }
    for point in probes {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

#[test]
fn non_finite_extreme_and_negative_zero_functions_normalize_to_safe_lists() {
    let non_finite = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(f32::NAN),
            y: Length::Px(f32::INFINITY),
        },
        TransformFunction::Scale {
            x: f32::NEG_INFINITY,
            y: f32::NAN,
        },
        TransformFunction::Rotate { degrees: f32::NAN },
        TransformFunction::Skew {
            x_degrees: f32::INFINITY,
            y_degrees: f32::NEG_INFINITY,
        },
    ])
    .unwrap();
    let expected_non_finite = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        },
        TransformFunction::Scale { x: 1.0, y: 1.0 },
        TransformFunction::Rotate { degrees: 0.0 },
        TransformFunction::Skew {
            x_degrees: 0.0,
            y_degrees: 0.0,
        },
    ])
    .unwrap();
    assert_eq!(non_finite, expected_non_finite);

    let negative_zero = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(-0.0),
            y: Length::Px(-0.0),
        },
        TransformFunction::Scale { x: -0.0, y: 1.0 },
        TransformFunction::Rotate { degrees: -0.0 },
        TransformFunction::Skew {
            x_degrees: -0.0,
            y_degrees: -0.0,
        },
    ])
    .unwrap();
    let normalized = negative_zero.as_slice();
    let zero_bits = 0.0_f32.to_bits();
    match normalized[0] {
        TransformFunction::Translate {
            x: Length::Px(x),
            y: Length::Px(y),
        } => {
            assert_eq!(x.to_bits(), zero_bits);
            assert_eq!(y.to_bits(), zero_bits);
        }
        other => panic!("unexpected function {other:?}"),
    }
    match normalized[1] {
        TransformFunction::Scale { x, y } => {
            assert_eq!(x.to_bits(), zero_bits);
            assert_eq!(y, 1.0);
        }
        other => panic!("unexpected function {other:?}"),
    }

    let extreme = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(f32::MAX),
            y: Length::Px(f32::MIN),
        },
        TransformFunction::Scale {
            x: f32::MAX,
            y: f32::MIN,
        },
        TransformFunction::Rotate { degrees: f32::MAX },
        TransformFunction::Skew {
            x_degrees: f32::MAX,
            y_degrees: f32::MIN,
        },
    ])
    .unwrap();
    match extreme.as_slice()[0] {
        TransformFunction::Translate { x, y } => {
            assert_eq!(x, Length::Px(f32::MAX / 4.0));
            assert_eq!(y, Length::Px(f32::MIN / 4.0));
        }
        other => panic!("unexpected function {other:?}"),
    }
    match extreme.as_slice()[1] {
        TransformFunction::Scale { x, y } => {
            assert_eq!(x, 1_000_000.0);
            assert_eq!(y, -1_000_000.0);
        }
        other => panic!("unexpected function {other:?}"),
    }
    match extreme.as_slice()[2] {
        TransformFunction::Rotate { degrees } => {
            assert!(degrees.is_finite() && degrees > -180.0 && degrees <= 180.0);
        }
        other => panic!("unexpected function {other:?}"),
    }

    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(260.0)),
                height: Some(Length::Px(180.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "non_finite",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(10.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(30.0)),
                transform: Some(Transform::List(non_finite)),
                background_color: Some(rgui_graphics_core::Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ),
        class_rule(
            "negative_zero",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(70.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(30.0)),
                transform: Some(Transform::List(negative_zero)),
                background_color: Some(rgui_graphics_core::Color::rgb(255, 0, 0)),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(130.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(30.0)),
                transform: Some(Transform::List(extreme)),
                background_color: Some(rgui_graphics_core::Color::rgb(0, 0, 255)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="non_finite" class="non_finite" />
            <Panel id="negative_zero" class="negative_zero" />
            <Panel id="extreme" class="extreme" />
        </Row>
    };
    let tree = assert_repeatable(
        &view_node,
        &sheet,
        RenderTarget::new(260, 180),
        &[
            Point::new(20.0, 25.0),
            Point::new(f32::NAN, 10.0),
            Point::new(f32::INFINITY, 10.0),
        ],
    );
    let node = node_by_id(&tree, "non_finite");
    assert_eq!(node.transform_list, Some(expected_non_finite));
    assert_eq!(
        node.local_to_final,
        rgui_graphics_core::Affine2D::translation(10.0, 20.0)
    );
    assert!(node.visible && node.local_to_final.inverse().is_some());
    assert_eq!(node.transform_origin, Point::new(20.0, 15.0));
    let zero_node = node_by_id(&tree, "negative_zero");
    assert_eq!(zero_node.local_to_final.inverse(), None);
    assert!(!zero_node.visible);
}

#[test]
fn extreme_and_non_finite_origins_stay_finite_with_list_transforms() {
    let list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Px(4.0),
            y: Length::Px(5.0),
        },
        TransformFunction::Scale { x: 1.25, y: 0.75 },
        TransformFunction::Rotate { degrees: 30.0 },
        TransformFunction::Skew {
            x_degrees: 15.0,
            y_degrees: -10.0,
        },
    ])
    .unwrap();
    let cases = [
        (
            "extreme",
            TransformOrigin {
                x: Length::Px(f32::MAX),
                y: Length::Px(f32::MIN),
            },
        ),
        (
            "non_finite",
            TransformOrigin {
                x: Length::Px(f32::NAN),
                y: Length::Px(f32::INFINITY),
            },
        ),
        (
            "negative_zero",
            TransformOrigin {
                x: Length::Px(-0.0),
                y: Length::Px(-0.0),
            },
        ),
    ];
    let mut rules = vec![class_rule(
        "root",
        Style {
            width: Some(Length::Px(240.0)),
            height: Some(Length::Px(180.0)),
            ..Style::default()
        },
    )];
    let mut root = ViewNode::new(rgui_lang::Tag::Row)
        .id("root")
        .class_str("root");
    for (index, (class, origin)) in cases.iter().enumerate() {
        rules.push(class_rule(
            class,
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(10.0 + index as f32 * 70.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(30.0)),
                transform_origin: Some(*origin),
                transform: Some(Transform::List(list)),
                background_color: Some(rgui_graphics_core::Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ));
        root = root.extend_child(
            ViewNode::new(rgui_lang::Tag::Panel)
                .id(*class)
                .class_str(class),
        );
    }
    let sheet = StyleSheet::new(rules);
    let tree = assert_repeatable(
        &root,
        &sheet,
        RenderTarget::new(240, 180),
        &[Point::new(0.0, 0.0), Point::new(120.0, 90.0)],
    );
    let extreme = node_by_id(&tree, "extreme");
    assert_eq!(
        extreme.transform_origin,
        Point::new(f32::MAX / 4.0, f32::MIN / 4.0)
    );
    let non_finite = node_by_id(&tree, "non_finite");
    assert_eq!(non_finite.transform_origin, Point::new(0.0, 0.0));
    let negative_zero = node_by_id(&tree, "negative_zero");
    assert_eq!(
        negative_zero.transform_origin.x.to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        negative_zero.transform_origin.y.to_bits(),
        0.0_f32.to_bits()
    );
}

#[test]
fn zero_viewport_and_deep_nested_list_clips_are_finite_and_repeatable() {
    let sheet = style! { "
        .root { width: 300px; height: 240px; }
        .layer { width: 120px; height: 84px; overflow: clip; background-color: #00aa00; transform-origin: 4px 5px; transform: translate(1px, 2px) scale(0.98, 1.01) rotate(7deg) skew(3deg, -2deg); }
        .leaf { width: 20px; height: 10px; background-color: #ff0000; }
    " };
    let mut child = ViewNode::new(rgui_lang::Tag::Panel)
        .id("leaf")
        .class_str("leaf");
    for depth in (0..16).rev() {
        child = ViewNode::new(rgui_lang::Tag::Column)
            .id(format!("layer-{depth}"))
            .class_str("layer")
            .extend_child(child);
    }
    let root = ViewNode::new(rgui_lang::Tag::Column)
        .id("root")
        .class_str("root")
        .extend_child(child);
    let probes = [
        Point::new(0.0, 0.0),
        Point::new(120.0, 90.0),
        Point::new(299.0, 239.0),
        Point::new(f32::NAN, 1.0),
        Point::new(f32::INFINITY, 1.0),
    ];
    let tree = assert_repeatable(&root, &sheet, RenderTarget::new(300, 240), &probes);
    assert_eq!(tree.nodes().len(), 18);
    let layers: Vec<_> = (0..16)
        .map(|depth| node_by_id(&tree, &format!("layer-{depth}")))
        .collect();
    for pair in layers.windows(2) {
        assert!(pair[1].clip_polygon.area() <= pair[0].clip_polygon.area() + 1e-4);
    }
    for layer in layers {
        assert_eq!(layer.clip_rect, layer.clip_polygon.bounds());
    }

    let zero_target = RenderTarget::new(0, 0);
    let zero = assert_repeatable(&root, &sheet, zero_target, &probes);
    assert!(zero.display_list().commands.is_empty());
    assert!(zero.nodes().iter().all(|node| !node.visible));
    for point in probes {
        assert_eq!(zero.hit_test(point), None);
    }
}
