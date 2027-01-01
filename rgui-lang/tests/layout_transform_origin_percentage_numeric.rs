use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Inset, LayoutNode, LayoutTree, Length, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, TransformOrigin, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn absolute_origin_style(width: f32, height: f32, origin: TransformOrigin) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(Inset::Px(0.0)),
        top: Some(Inset::Px(0.0)),
        width: Some(Length::Px(width)),
        height: Some(Length::Px(height)),
        transform_origin: Some(origin),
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
fn percentage_origins_use_final_local_border_box_zero_axes_and_f64_precision() {
    let sheet = style! { "
        .root { width: 320px; height: 240px; }
        .padded { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; padding: 5px; border-width: 3px; transform-origin: 0% 50%; }
        .zero_x { position: absolute; left: 10px; top: 10px; width: 0px; height: 60px; transform-origin: 0% 50%; }
        .bottom_right { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: 100% 100%; }
        .mixed { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: 50% 20px; }
        .negative_mixed { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: -12.5% 10%; }
        .negative { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: -25% 150%; }
        .overflow { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: 200% -10%; }
        .zero_w_axis { position: absolute; left: 10px; top: 10px; width: 0px; height: 40px; transform-origin: 0% 100%; }
        .zero_h_axis { position: absolute; left: 10px; top: 10px; width: 80px; height: 0px; transform-origin: 100% 0%; }
        .default { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; padding: 5px; border-width: 3px; }
        .center { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; padding: 5px; border-width: 3px; transform-origin: 50% 50%; }
        .explicit_zero { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: 0px 0%; }
        .precision { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: 33.333336% 33.333336%; }
        .signed_zero { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: -0% -0.0px; }
        .positive_zero { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform-origin: +0% +0.0px; }
    " };
    let root: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="padded" class="padded" />
            <Panel id="zero_x" class="zero_x" />
            <Panel id="bottom_right" class="bottom_right" />
            <Panel id="mixed" class="mixed" />
            <Panel id="negative_mixed" class="negative_mixed" />
            <Panel id="negative" class="negative" />
            <Panel id="overflow" class="overflow" />
            <Panel id="zero_w_axis" class="zero_w_axis" />
            <Panel id="zero_h_axis" class="zero_h_axis" />
            <Panel id="default" class="default" />
            <Panel id="center" class="center" />
            <Panel id="explicit_zero" class="explicit_zero" />
            <Panel id="precision" class="precision" />
            <Panel id="signed_zero" class="signed_zero" />
            <Panel id="positive_zero" class="positive_zero" />
        </Row>
    };
    let tree = assert_repeatable(
        &root,
        &sheet,
        RenderTarget::new(320, 240),
        &[
            Point::new(20.0, 20.0),
            Point::new(120.0, 90.0),
            Point::new(f32::NAN, 0.0),
        ],
    );

    let padded = node_by_id(&tree, "padded");
    assert_eq!(padded.local_border_box.width, 80.0);
    assert_eq!(padded.local_border_box.height, 40.0);
    assert_eq!(padded.local_content_box.width, 70.0);
    assert_eq!(padded.local_content_box.height, 30.0);
    assert_eq!(padded.transform_origin, Point::new(0.0, 20.0));
    assert_eq!(
        node_by_id(&tree, "zero_x").transform_origin,
        Point::new(0.0, 30.0)
    );
    assert_eq!(
        node_by_id(&tree, "bottom_right").transform_origin,
        Point::new(80.0, 40.0)
    );
    assert_eq!(
        node_by_id(&tree, "mixed").transform_origin,
        Point::new(40.0, 20.0)
    );
    assert_eq!(
        node_by_id(&tree, "negative_mixed").transform_origin,
        Point::new(-10.0, 4.0)
    );
    assert_eq!(
        node_by_id(&tree, "negative").transform_origin,
        Point::new(-20.0, 60.0)
    );
    assert_eq!(
        node_by_id(&tree, "overflow").transform_origin,
        Point::new(160.0, -4.0)
    );
    assert_eq!(
        node_by_id(&tree, "zero_w_axis").transform_origin,
        Point::new(0.0, 40.0)
    );
    assert_eq!(
        node_by_id(&tree, "zero_h_axis").transform_origin,
        Point::new(80.0, 0.0)
    );
    assert_eq!(
        node_by_id(&tree, "default").transform_origin,
        Point::new(40.0, 20.0)
    );
    assert_eq!(
        node_by_id(&tree, "center").transform_origin,
        Point::new(40.0, 20.0)
    );
    assert_eq!(
        node_by_id(&tree, "explicit_zero").transform_origin,
        Point::new(0.0, 0.0)
    );
    assert_eq!(sheet.rules()[10].style.transform_origin, None);
    assert_eq!(
        sheet.rules()[11].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(50.0),
            y: Length::Percent(50.0),
        })
    );
    assert_eq!(
        sheet.rules()[12].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Percent(0.0),
        })
    );
    assert_eq!(node_by_id(&tree, "default").transform_list, None);
    assert_eq!(node_by_id(&tree, "center").transform_list, None);

    let precision = node_by_id(&tree, "precision").transform_origin;
    let f64_x = ((80.0_f64 * 33.333336_f64) / 100.0) as f32;
    let f32_x = (80.0_f32 * 33.333336_f32) / 100.0;
    let f64_y = ((40.0_f64 * 33.333336_f64) / 100.0) as f32;
    assert_eq!(precision, Point::new(f64_x, f64_y));
    assert_ne!(precision.x, f32_x);

    for id in ["signed_zero", "positive_zero"] {
        let origin = node_by_id(&tree, id).transform_origin;
        assert_eq!(origin.x.to_bits(), 0.0_f32.to_bits());
        assert_eq!(origin.y.to_bits(), 0.0_f32.to_bits());
    }
}

#[test]
fn programmatic_origins_normalize_extremes_keep_units_and_stay_safe() {
    let max = f32::MAX / 4.0;
    let cases = [
        (
            "px_neg_zero",
            Length::Px(-0.0),
            Length::Px(-0.0),
            Point::new(0.0, 0.0),
        ),
        (
            "pct_neg_zero",
            Length::Percent(-0.0),
            Length::Percent(-0.0),
            Point::new(0.0, 0.0),
        ),
        (
            "px_nan",
            Length::Px(f32::NAN),
            Length::Px(f32::NAN),
            Point::new(0.0, 0.0),
        ),
        (
            "pct_nan",
            Length::Percent(f32::NAN),
            Length::Percent(f32::NAN),
            Point::new(0.0, 0.0),
        ),
        (
            "px_inf",
            Length::Px(f32::INFINITY),
            Length::Px(f32::NEG_INFINITY),
            Point::new(0.0, 0.0),
        ),
        (
            "pct_inf",
            Length::Percent(f32::INFINITY),
            Length::Percent(f32::NEG_INFINITY),
            Point::new(0.0, 0.0),
        ),
        (
            "px_max",
            Length::Px(f32::MAX),
            Length::Px(f32::MIN),
            Point::new(max, -max),
        ),
        (
            "pct_max",
            Length::Percent(f32::MAX),
            Length::Percent(f32::MIN),
            Point::new(max, ((40.0_f64 * f64::from(-max)) / 100.0) as f32),
        ),
        (
            "unit_identity",
            Length::Px(100.0),
            Length::Percent(25.0),
            Point::new(100.0, 10.0),
        ),
    ];
    let mut rules = vec![class_rule(
        "root",
        Style {
            width: Some(Length::Px(240.0)),
            height: Some(Length::Px(40.0)),
            ..Style::default()
        },
    )];
    let mut view_node = ViewNode::new(rgui_lang::Tag::Row).class_str("root");
    for (id, x, y, _) in cases {
        rules.push(class_rule(
            id,
            absolute_origin_style(240.0, 40.0, TransformOrigin { x, y }),
        ));
        view_node =
            view_node.extend_child(ViewNode::new(rgui_lang::Tag::Panel).id(id).class_str(id));
    }
    let sheet = StyleSheet::new(rules);
    let tree = assert_repeatable(
        &view_node,
        &sheet,
        RenderTarget::new(240, 40),
        &[Point::new(100.0, 20.0), Point::new(f32::INFINITY, 0.0)],
    );

    for (id, _, _, expected) in cases {
        let node = node_by_id(&tree, id);
        assert_eq!(node.transform_origin, expected, "{id}");
        assert_eq!(
            node.transform_origin.x.to_bits(),
            expected.x.to_bits(),
            "{id} x bits"
        );
        assert_eq!(
            node.transform_origin.y.to_bits(),
            expected.y.to_bits(),
            "{id} y bits"
        );
        assert_node_safe(node);
    }
}
