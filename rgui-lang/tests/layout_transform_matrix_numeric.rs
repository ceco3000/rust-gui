use rgui_graphics_core::{Color, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Inset, LayoutNode, LayoutTree, Length, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Transform, TransformFunction, TransformList,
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
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn matrix(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> TransformFunction {
    TransformFunction::Matrix { a, b, c, d, tx, ty }
}

fn assert_positive_zero(value: f32) {
    assert!(value.is_finite(), "non-finite value {value:?}");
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
    for rect in [
        node.border_box,
        node.content_box,
        node.clip_rect,
        node.local_border_box,
        node.local_content_box,
    ] {
        assert!(rect.width >= 0.0 && rect.height >= 0.0);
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
    assert_eq!(first.display_list(), second.display_list());
    for node in first.nodes() {
        assert_node_safe(node);
        assert_rect_safe(node.border_box);
        assert_rect_safe(node.content_box);
        assert_rect_safe(node.clip_rect);
    }
    for point in probes {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

fn assert_singular_node(tree: &LayoutTree, id: &str) {
    let node = node_by_id(tree, id);
    assert!(
        node.local_to_final.inverse().is_none(),
        "{id} must be non-invertible"
    );
    assert!(!node.visible, "{id} must be invisible");
    assert_node_safe(node);
    assert!(!display_contains_color(tree, Color::rgb(0x11, 0x22, 0x33)));
}

fn display_contains_color(tree: &LayoutTree, color: Color) -> bool {
    tree.display_list()
        .commands
        .iter()
        .any(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) => fill.color == color,
            rgui_graphics_core::DrawCommand::StrokeRect(stroke) => stroke.color == color,
        })
}

fn absolute_matrix_style(transform: Transform, color: Color, index: usize) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(Inset::Px(10.0 + index as f32 * 90.0)),
        top: Some(Inset::Px(20.0)),
        width: Some(Length::Px(72.0)),
        height: Some(Length::Px(46.0)),
        transform_origin: Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        }),
        transform: Some(transform),
        background_color: Some(color),
        ..Style::default()
    }
}

#[test]
fn direct_matrix_components_normalize_and_preserve_single_transform_list_item() {
    let max_signed = f32::MAX / 4.0;
    let fallback = matrix(
        f32::NAN,
        f32::INFINITY,
        -0.0,
        f32::MAX,
        f32::NEG_INFINITY,
        f32::MAX,
    );
    let clamped = matrix(
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE,
        -f32::MIN_POSITIVE,
        f32::MAX,
        f32::MIN,
    );
    let negative_zero = matrix(-0.0, -0.0, -0.0, -0.0, -0.0, -0.0);
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(180.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "fallback",
            absolute_matrix_style(
                Transform::Matrix {
                    a: f32::NAN,
                    b: f32::INFINITY,
                    c: -0.0,
                    d: f32::MAX,
                    tx: f32::NEG_INFINITY,
                    ty: f32::MAX,
                },
                Color::rgb(255, 0, 0),
                0,
            ),
        ),
        class_rule(
            "clamped",
            absolute_matrix_style(
                Transform::Matrix {
                    a: f32::MAX,
                    b: f32::MIN,
                    c: f32::MIN_POSITIVE,
                    d: -f32::MIN_POSITIVE,
                    tx: f32::MAX,
                    ty: f32::MIN,
                },
                Color::rgb(0, 255, 0),
                1,
            ),
        ),
        class_rule(
            "negative_zero",
            absolute_matrix_style(
                Transform::Matrix {
                    a: -0.0,
                    b: -0.0,
                    c: -0.0,
                    d: -0.0,
                    tx: -0.0,
                    ty: -0.0,
                },
                Color::rgb(0, 0, 255),
                2,
            ),
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="fallback" class="fallback" />
            <Panel id="clamped" class="clamped" />
            <Panel id="negative_zero" class="negative_zero" />
        </Row>
    };
    let tree = assert_repeatable(
        &view_node,
        &sheet,
        RenderTarget::new(320, 180),
        &[
            Point::new(20.0, 30.0),
            Point::new(120.0, 90.0),
            Point::new(f32::NAN, 10.0),
            Point::new(f32::INFINITY, 20.0),
        ],
    );
    let fallback_node = node_by_id(&tree, "fallback");
    assert_eq!(
        fallback_node.transform_list,
        Some(TransformList::new(&[fallback]).unwrap())
    );
    assert_eq!(
        fallback_node.transform_list.unwrap().as_slice(),
        &[matrix(1.0, 0.0, 0.0, max_signed, 0.0, max_signed)]
    );
    let clamped_node = node_by_id(&tree, "clamped");
    assert_eq!(
        clamped_node.transform_list,
        Some(TransformList::new(&[clamped]).unwrap())
    );
    assert_eq!(
        clamped_node.transform_list.unwrap().as_slice(),
        &[matrix(
            max_signed,
            -max_signed,
            f32::MIN_POSITIVE,
            -f32::MIN_POSITIVE,
            max_signed,
            -max_signed,
        )]
    );
    let zero_node = node_by_id(&tree, "negative_zero");
    let expected_zero = TransformList::new(&[negative_zero]).unwrap();
    assert_eq!(zero_node.transform_list, Some(expected_zero));
    match zero_node.transform_list.unwrap().as_slice()[0] {
        TransformFunction::Matrix { a, b, c, d, tx, ty } => {
            for component in [a, b, c, d, tx, ty] {
                assert_eq!(component.to_bits(), 0.0_f32.to_bits());
            }
        }
        other => panic!("expected normalized matrix item, got {other:?}"),
    }
    assert!(zero_node.local_to_final.inverse().is_none());
    assert!(!zero_node.visible);
}

#[test]
fn explicit_unit_zero_and_singular_matrix_compositions_degrade_together() {
    let sheet = style! { "
        .root { width: 340px; height: 260px; }
        .unit { position: absolute; left: 20px; top: 20px; width: 70px; height: 36px; transform-origin: 0px 0px; transform: matrix(1, 0, 0, 1, 0, 0); z-index: 1; background-color: #00aa00; }
        .zero { position: absolute; left: 110px; top: 20px; width: 70px; height: 36px; transform-origin: 0px 0px; transform: matrix(0, 0, 0, 0, 0, 0); z-index: 10; background-color: #ff0000; }
        .composed { position: absolute; left: 200px; top: 20px; width: 70px; height: 36px; transform-origin: 0px 0px; transform: matrix(1, 0, 1, 1, 0, 0) scale(0, 1); z-index: 11; background-color: #00ffff; }
        .list_singular { position: absolute; left: 20px; top: 90px; width: 70px; height: 36px; transform-origin: 0px 0px; transform: matrix(42, 0, 0, 42, 0, 0) rotate(12deg) matrix(0, 0, 0, 0, 0, 0); z-index: 12; background-color: #0000ff; }
        .outer_singular { position: absolute; left: 130px; top: 90px; width: 120px; height: 80px; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 0, 0); z-index: 13; }
        .inner_matrix { position: absolute; left: 10px; top: 8px; width: 60px; height: 34px; transform-origin: 0px 0px; transform: matrix(-1, 0.3, 0.2, 0.8, 4, -2); background-color: #112233; }
        .backdrop { position: absolute; left: 0px; top: 0px; width: 340px; height: 260px; z-index: 0; background-color: #123456; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="backdrop" class="backdrop" />
            <Panel id="unit" class="unit" />
            <Panel id="zero" class="zero" />
            <Panel id="composed" class="composed" />
            <Panel id="list_singular" class="list_singular" />
            <Column id="outer_singular" class="outer_singular">
                <Panel id="inner_matrix" class="inner_matrix" />
            </Column>
        </Row>
    };
    let probes = [
        Point::new(35.0, 30.0),
        Point::new(135.0, 35.0),
        Point::new(220.0, 50.0),
        Point::new(150.0, 120.0),
        Point::new(180.0, 130.0),
    ];
    let tree = assert_repeatable(&view_node, &sheet, RenderTarget::new(340, 260), &probes);
    let unit = node_by_id(&tree, "unit");
    let backdrop = node_by_id(&tree, "backdrop");
    assert!(unit.visible && unit.local_to_final.inverse().is_some());
    assert_eq!(unit.transform_list.unwrap().len(), 1);
    assert_eq!(
        unit.local_to_final,
        rgui_graphics_core::Affine2D::translation(20.0, 20.0)
    );
    assert!(display_contains_color(&tree, Color::rgb(0, 170, 0)));
    for id in [
        "zero",
        "composed",
        "list_singular",
        "outer_singular",
        "inner_matrix",
    ] {
        assert_singular_node(&tree, id);
    }
    let singular_ids = [
        "zero",
        "composed",
        "list_singular",
        "outer_singular",
        "inner_matrix",
    ]
    .into_iter()
    .map(|id| node_by_id(&tree, id).id)
    .collect::<Vec<_>>();
    for probe in probes {
        let hit = tree.hit_test(probe);
        assert!(!hit.is_some_and(|id| singular_ids.contains(&id)));
    }
    assert_eq!(tree.hit_test(Point::new(250.0, 220.0)), Some(backdrop.id));
    assert_eq!(
        node_by_id(&tree, "inner_matrix")
            .transform_list
            .unwrap()
            .as_slice()[0],
        matrix(-1.0, 0.3, 0.2, 0.8, 4.0, -2.0)
    );
}

#[test]
fn matrix_lists_one_two_eight_and_legacy_mix_preserve_items_and_geometry() {
    let one = TransformList::new(&[matrix(1.5, -0.0, 0.0, 2.0, 4.0, -3.0)]).unwrap();
    let two = TransformList::new(&[
        matrix(-1.0, 0.3, 0.2, 0.8, 0.0, 0.0),
        matrix(2.0, 0.0, 0.0, 1.5, 5.0, 2.0),
    ])
    .unwrap();
    let eight = TransformList::new(&[
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        TransformFunction::Translate {
            x: Length::Px(3.0),
            y: Length::Px(-2.0),
        },
        TransformFunction::Scale { x: 1.2, y: 0.8 },
        TransformFunction::Rotate { degrees: 18.0 },
        TransformFunction::Skew {
            x_degrees: 6.0,
            y_degrees: -3.0,
        },
        matrix(1.0, 0.2, -0.1, 1.0, 2.0, 1.0),
        matrix(0.9, 0.0, 0.0, 1.1, -2.0, 3.0),
        matrix(1.0, 0.0, 0.0, 1.0, 4.0, -5.0),
    ])
    .unwrap();
    let singular_eight = TransformList::new(&[
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(2.0, 0.0, 0.0, 2.0, 4.0, -4.0),
        matrix(0.0, 1.0, -1.0, 0.0, 10.0, 20.0),
        matrix(-1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(1.0, 0.0, 0.0, 1.0, -0.0, 0.0),
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
        matrix(0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
        matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0),
    ])
    .unwrap();
    let sheet = StyleSheet::merge([
        style! { "
            .root { width: 420px; height: 220px; }
            .legacy { position: absolute; left: 10px; top: 140px; width: 64px; height: 32px; transform-origin: 0px 0px; transform: translate(4px, -3px) scale(1.2, 0.8) rotate(0deg) skew(0deg, 0deg); }
        " },
        StyleSheet::new(vec![
            class_rule(
                "one",
                absolute_matrix_style(Transform::List(one), Color::rgb(255, 0, 0), 0),
            ),
            class_rule(
                "two",
                absolute_matrix_style(Transform::List(two), Color::rgb(0, 255, 0), 1),
            ),
            class_rule(
                "eight",
                absolute_matrix_style(Transform::List(eight), Color::rgb(0, 0, 255), 2),
            ),
            class_rule(
                "singular_eight",
                absolute_matrix_style(
                    Transform::List(singular_eight),
                    Color::rgb(0xaa, 0xbb, 0xcc),
                    3,
                ),
            ),
        ]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="one" class="one" />
            <Panel id="two" class="two" />
            <Panel id="eight" class="eight" />
            <Panel id="singular_eight" class="singular_eight" />
            <Panel id="legacy" class="legacy" />
        </Row>
    };
    let tree = assert_repeatable(
        &view_node,
        &sheet,
        RenderTarget::new(420, 220),
        &[
            Point::new(20.0, 25.0),
            Point::new(120.0, 35.0),
            Point::new(230.0, 45.0),
            Point::new(330.0, 50.0),
            Point::new(40.0, 160.0),
        ],
    );
    let one_node = node_by_id(&tree, "one");
    let two_node = node_by_id(&tree, "two");
    let eight_node = node_by_id(&tree, "eight");
    let singular_node = node_by_id(&tree, "singular_eight");
    let legacy = node_by_id(&tree, "legacy");
    assert_eq!(one_node.transform_list, Some(one));
    assert_eq!(one_node.transform_list.unwrap().len(), 1);
    assert_eq!(two_node.transform_list, Some(two));
    assert_eq!(two_node.transform_list.unwrap().len(), 2);
    assert_eq!(eight_node.transform_list, Some(eight));
    assert_eq!(eight_node.transform_list.unwrap().len(), 8);
    assert_eq!(singular_node.transform_list, Some(singular_eight));
    assert_eq!(singular_node.transform_list.unwrap().len(), 8);
    assert_eq!(legacy.transform_list.unwrap().len(), 4);
    for node in [one_node, two_node, eight_node, legacy] {
        assert!(
            node.visible,
            "{} should remain visible",
            node.source_id.as_deref().unwrap()
        );
        assert!(node.local_to_final.inverse().is_some());
    }
    assert_eq!(
        one_node.transform_list.unwrap().as_slice()[0],
        matrix(1.5, 0.0, 0.0, 2.0, 4.0, -3.0)
    );
    assert!(singular_node.local_to_final.inverse().is_none());
    assert!(!singular_node.visible);
    let singular_ids = [singular_node.id];
    for probe in [Point::new(340.0, 40.0), Point::new(380.0, 70.0)] {
        assert!(!tree
            .hit_test(probe)
            .is_some_and(|id| singular_ids.contains(&id)));
    }
}

#[test]
fn finite_extreme_matrix_mapping_overflow_stays_finite_deterministic_and_unhittable() {
    let base = style! { "
        .root { width: 320px; height: 220px; }
        .backdrop { position: absolute; left: 0px; top: 0px; width: 320px; height: 220px; z-index: 1; background-color: #00aa00; }
    " };
    let overflow_color = Color::rgb(0x44, 0x22, 0x99);
    let sheet = StyleSheet::merge([
        base,
        StyleSheet::new(vec![class_rule(
            "overflow_matrix",
            Style {
                position: Some(Position::Absolute),
                left: Some(Inset::Px(0.0)),
                top: Some(Inset::Px(0.0)),
                width: Some(Length::Px(f32::MAX / 4.0)),
                height: Some(Length::Px(60.0)),
                background_color: Some(overflow_color),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                transform: Some(Transform::Matrix {
                    a: 8.0,
                    b: 0.0,
                    c: 4.0,
                    d: 4.0,
                    tx: 0.0,
                    ty: 0.0,
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="backdrop" class="backdrop" />
            <Panel id="overflow" class="overflow_matrix" />
        </Row>
    };
    let probes = [
        Point::new(120.0, 90.0),
        Point::new(0.0, 0.0),
        Point::new(f32::NAN, 90.0),
        Point::new(120.0, f32::INFINITY),
    ];
    let tree = assert_repeatable(&view_node, &sheet, RenderTarget::new(320, 220), &probes);
    let overflow = node_by_id(&tree, "overflow");
    let backdrop = node_by_id(&tree, "backdrop");
    assert!(overflow.local_border_box.width > 0.0);
    assert!(overflow.local_to_final.a.is_finite() && overflow.local_to_final.c.is_finite());
    assert!(overflow.local_to_final.inverse().is_none());
    assert!(!overflow.visible);
    assert_node_safe(overflow);
    assert!(!display_contains_color(&tree, overflow_color));
    assert_eq!(tree.hit_test(Point::new(120.0, 90.0)), Some(backdrop.id));
}
