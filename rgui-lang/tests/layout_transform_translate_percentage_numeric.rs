use rgui_graphics_core::{Point, RenderTarget};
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

fn absolute_style(width: f32, height: f32, transform: Transform) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(Inset::Px(0.0)),
        top: Some(Inset::Px(0.0)),
        width: Some(Length::Px(width)),
        height: Some(Length::Px(height)),
        transform: Some(transform),
        transform_origin: Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Px(0.0),
        }),
        ..Style::default()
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
        node.content_box.x,
        node.content_box.y,
        node.content_box.width,
        node.content_box.height,
        node.clip_rect.x,
        node.clip_rect.y,
        node.clip_rect.width,
        node.clip_rect.height,
        node.local_border_box.width,
        node.local_border_box.height,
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
    root: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probes: &[Point],
) -> LayoutTree {
    let first = compute_layout(root, sheet, target);
    let second = compute_layout(root, sheet, target);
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
fn border_box_basis_zero_axes_signed_zero_and_f64_precision_are_preserved() {
    let sheet = style! { "
        .root { width: 240px; height: 180px; }
        .padded { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; padding: 5px; border-width: 3px; transform-origin: 0px 0px; transform: translate(25%, -50%); }
        .positive { position: absolute; left: 110px; top: 10px; width: 80px; height: 40px; transform-origin: 0px 0px; transform: translate(33.333336%, 33.333336%); }
        .negative { position: absolute; left: 10px; top: 70px; width: 80px; height: 40px; transform-origin: 0px 0px; transform: translate(-66.666664%, -66.666664%); }
        .zero_w { position: absolute; left: 120px; top: 70px; width: 0px; height: 40px; transform-origin: 0px 0px; transform: translate(50%, 25%); }
        .zero_h { position: absolute; left: 150px; top: 70px; width: 40px; height: 0px; transform-origin: 0px 0px; transform: translate(50%, 25%); }
        .signed_zero { position: absolute; left: 20px; top: 130px; width: 80px; height: 40px; transform-origin: 0px 0px; transform: translate(-0%, -0.0px); }
        .positive_zero { position: absolute; left: 110px; top: 130px; width: 80px; height: 40px; transform-origin: 0px 0px; transform: translate(+0%, +0.0px); }
    " };
    let root: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="padded" class="padded" />
            <Panel id="positive" class="positive" />
            <Panel id="negative" class="negative" />
            <Panel id="zero_w" class="zero_w" />
            <Panel id="zero_h" class="zero_h" />
            <Panel id="signed_zero" class="signed_zero" />
            <Panel id="positive_zero" class="positive_zero" />
        </Row>
    };
    let tree = assert_repeatable(
        &root,
        &sheet,
        RenderTarget::new(240, 180),
        &[
            Point::new(25.0, 25.0),
            Point::new(135.0, 30.0),
            Point::new(f32::NAN, 0.0),
        ],
    );

    let padded = node_by_id(&tree, "padded");
    assert_eq!(padded.local_border_box.width, 80.0);
    assert_eq!(padded.local_border_box.height, 40.0);
    assert_eq!(padded.local_content_box.width, 70.0);
    assert_eq!(padded.local_content_box.height, 30.0);
    assert_eq!(padded.translate, Point::new(20.0, -20.0));
    assert_eq!(padded.local_to_final.tx, 30.0);
    assert_eq!(padded.local_to_final.ty, -10.0);

    let f64_x = ((80.0_f64 * 33.333336_f64) / 100.0) as f32;
    let f32_x = (80.0_f32 * 33.333336_f32) / 100.0;
    let f64_y = ((40.0_f64 * 33.333336_f64) / 100.0) as f32;
    let positive = node_by_id(&tree, "positive");
    assert_eq!(positive.local_to_final.tx, 110.0 + f64_x);
    assert_eq!(positive.local_to_final.ty, 10.0 + f64_y);
    assert_eq!(positive.translate, Point::new(f64_x, f64_y));
    assert_ne!(positive.translate.x, f32_x);

    let negative = node_by_id(&tree, "negative");
    let negative_x = ((80.0_f64 * -66.666664_f64) / 100.0) as f32;
    let negative_y = ((40.0_f64 * -66.666664_f64) / 100.0) as f32;
    assert_eq!(negative.translate, Point::new(negative_x, negative_y));
    assert_eq!(negative.local_to_final.tx, 10.0 + negative_x);
    assert_eq!(node_by_id(&tree, "zero_w").translate, Point::new(0.0, 10.0));
    assert_eq!(node_by_id(&tree, "zero_h").translate, Point::new(20.0, 0.0));

    for id in ["signed_zero", "positive_zero"] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.translate.x.to_bits(), 0.0_f32.to_bits());
        assert_eq!(node.translate.y.to_bits(), 0.0_f32.to_bits());
        match node.transform_list.unwrap().as_slice() {
            [TransformFunction::Translate {
                x: Length::Percent(x),
                y: Length::Px(y),
            }] => {
                assert_eq!(x.to_bits(), 0.0_f32.to_bits());
                assert_eq!(y.to_bits(), 0.0_f32.to_bits());
            }
            other => panic!("unexpected zero list for {id}: {other:?}"),
        }
    }
}

#[test]
fn direct_translate_and_lists_normalize_extremes_consistently_and_stay_safe() {
    let max = f32::MAX / 4.0;
    let direct = Transform::Translate {
        x: Length::Percent(f32::MAX),
        y: Length::Percent(f32::NAN),
    };
    let normalized_list = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(f32::MAX),
            y: Length::Percent(f32::NAN),
        },
        TransformFunction::Translate {
            x: Length::Px(f32::MIN),
            y: Length::Px(-0.0),
        },
    ])
    .unwrap();
    match normalized_list.as_slice()[0] {
        TransformFunction::Translate {
            x: Length::Percent(x),
            y: Length::Percent(y),
        } => {
            assert_eq!(x, max);
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unit identity lost: {other:?}"),
    }
    match normalized_list.as_slice()[1] {
        TransformFunction::Translate {
            x: Length::Px(x),
            y: Length::Px(y),
        } => {
            assert_eq!(x, -max);
            assert_eq!(y.to_bits(), 0.0_f32.to_bits());
        }
        other => panic!("unit identity lost: {other:?}"),
    }

    let mixed = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(50.0),
            y: Length::Percent(-25.0),
        },
        TransformFunction::Scale { x: 2.0, y: 0.5 },
        TransformFunction::Rotate { degrees: 30.0 },
    ])
    .unwrap();
    let singular = TransformList::new(&[
        TransformFunction::Translate {
            x: Length::Percent(50.0),
            y: Length::Percent(-50.0),
        },
        TransformFunction::Scale { x: 0.0, y: 1.0 },
    ])
    .unwrap();
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(260.0)),
                height: Some(Length::Px(180.0)),
                ..Style::default()
            },
        ),
        class_rule("direct", absolute_style(80.0, 40.0, direct)),
        class_rule("clamped", absolute_style(240.0, 40.0, direct)),
        class_rule(
            "single_list",
            absolute_style(
                80.0,
                40.0,
                Transform::List(
                    TransformList::new(&[TransformFunction::Translate {
                        x: Length::Percent(f32::MAX),
                        y: Length::Percent(f32::NAN),
                    }])
                    .unwrap(),
                ),
            ),
        ),
        class_rule("mixed", absolute_style(80.0, 40.0, Transform::List(mixed))),
        class_rule(
            "scale",
            absolute_style(80.0, 40.0, Transform::Scale { x: 1.5, y: 0.75 }),
        ),
        class_rule(
            "singular",
            absolute_style(80.0, 40.0, Transform::List(singular)),
        ),
    ]);
    let root: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="direct" class="direct" />
            <Panel id="clamped" class="clamped" />
            <Panel id="single_list" class="single_list" />
            <Panel id="mixed" class="mixed" />
            <Panel id="scale" class="scale" />
            <Panel id="singular" class="singular" />
        </Row>
    };
    let tree = assert_repeatable(
        &root,
        &sheet,
        RenderTarget::new(260, 180),
        &[
            Point::new(30.0, 20.0),
            Point::new(120.0, 80.0),
            Point::new(f32::INFINITY, 10.0),
        ],
    );

    let direct_node = node_by_id(&tree, "direct");
    let resolved_max = ((80.0_f64 * f64::from(max)) / 100.0) as f32;
    assert_eq!(direct_node.local_to_final.tx, resolved_max);
    assert_eq!(direct_node.local_to_final.ty.to_bits(), 0.0_f32.to_bits());
    let clamped_node = node_by_id(&tree, "clamped");
    assert_eq!(clamped_node.local_to_final.tx, max);
    let list_node = node_by_id(&tree, "single_list");
    assert_eq!(
        list_node.transform_list.unwrap().as_slice()[0],
        TransformFunction::Translate {
            x: Length::Percent(max),
            y: Length::Percent(0.0),
        }
    );
    assert_eq!(list_node.local_to_final, direct_node.local_to_final);
    assert!(direct_node.local_to_final.inverse().is_some());

    assert_eq!(node_by_id(&tree, "mixed").translate, Point::new(0.0, 0.0));
    assert_eq!(node_by_id(&tree, "mixed").scale, Point::new(1.0, 1.0));
    assert_eq!(node_by_id(&tree, "scale").scale, Point::new(1.5, 0.75));
    let singular_node = node_by_id(&tree, "singular");
    assert_eq!(singular_node.local_to_final.inverse(), None);
    assert!(!singular_node.visible);
}
