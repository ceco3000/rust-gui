use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Tag, Transform, ViewNode,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn root_style() -> Style {
    Style {
        width: Some(Length::Px(200.0)),
        height: Some(Length::Px(160.0)),
        ..Style::default()
    }
}

fn assert_node_safe(node: &LayoutNode) {
    for value in [
        node.rotate,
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
    ] {
        assert!(value.is_finite(), "non-finite public geometry in {node:?}");
        if value == 0.0 {
            assert_eq!(value.to_bits(), 0.0_f32.to_bits());
        }
    }
    for polygon in [
        &node.border_polygon,
        &node.content_polygon,
        &node.clip_polygon,
    ] {
        for vertex in polygon.vertices() {
            assert!(vertex.x.is_finite() && vertex.y.is_finite());
            if vertex.x == 0.0 {
                assert_eq!(vertex.x.to_bits(), 0.0_f32.to_bits());
            }
            if vertex.y == 0.0 {
                assert_eq!(vertex.y.to_bits(), 0.0_f32.to_bits());
            }
        }
    }
}

fn assert_repeatable(
    view: &ViewNode<()>,
    sheet: &StyleSheet,
    target: RenderTarget,
    probes: &[Point],
) -> LayoutTree {
    let first = compute_layout(view, sheet, target);
    let second = compute_layout(view, sheet, target);
    assert_eq!(first.nodes().len(), second.nodes().len());
    for (left, right) in first.nodes().iter().zip(second.nodes()) {
        assert_eq!(left.id, right.id);
        assert_eq!(left.rotate, right.rotate);
        assert_eq!(left.border_box, right.border_box);
        assert_eq!(left.local_border_box, right.local_border_box);
        assert_eq!(left.content_box, right.content_box);
        assert_eq!(left.local_content_box, right.local_content_box);
        assert_eq!(left.local_to_final, right.local_to_final);
        assert_eq!(left.border_polygon, right.border_polygon);
        assert_eq!(left.content_polygon, right.content_polygon);
        assert_eq!(left.clip_polygon, right.clip_polygon);
        assert_eq!(left.visible, right.visible);
        assert_node_safe(left);
    }
    assert_eq!(first.display_list(), second.display_list());
    for point in probes {
        assert_eq!(first.hit_test(*point), second.hit_test(*point));
    }
    first
}

#[test]
fn angle_normalization_is_half_open_and_deterministic() {
    let cases = [
        ("nan", f32::NAN, 0.0_f32),
        ("inf", f32::INFINITY, 0.0_f32),
        ("neg-inf", f32::NEG_INFINITY, 0.0_f32),
        ("neg-zero", -0.0_f32, 0.0_f32),
        ("exact-90", 90.0_f32, 90.0_f32),
        ("exact-180", 180.0_f32, 180.0_f32),
        ("minus-180", -180.0_f32, 180.0_f32),
        ("wrap-181", 181.0_f32, -179.0_f32),
        ("wrap-minus-181", -181.0_f32, 179.0_f32),
        ("wrap-720", 720.0_f32, 0.0_f32),
        ("wrap-minus-360", -360.0_f32, 0.0_f32),
    ];
    let mut rules = vec![class_rule("root", root_style())];
    let mut root = ViewNode::new(Tag::Row).id("root").class_str("root");
    for (class, angle, expected) in cases {
        rules.push(class_rule(
            class,
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Rotate { degrees: angle }),
                ..Style::default()
            },
        ));
        root = root.extend_child(
            ViewNode::new(Tag::Panel)
                .id(class)
                .class_str(class)
                .class_dynamic(format!("expected-{expected}")),
        );
    }
    let sheet = StyleSheet::new(rules);
    let tree = assert_repeatable(
        &root,
        &sheet,
        RenderTarget::new(200, 160),
        &[
            Point::new(0.0, 0.0),
            Point::new(100.0, 80.0),
            Point::new(f32::NAN, 1.0),
        ],
    );
    for (class, angle, expected) in cases {
        assert!(angle.is_nan() || angle.is_infinite() || angle.is_finite());
        let node = tree
            .nodes()
            .iter()
            .find(|node| node.source_id.as_deref() == Some(class))
            .unwrap();
        assert_eq!(
            node.rotate, expected,
            "unexpected normalized angle for {class}"
        );
    }
}

#[test]
fn zero_viewport_and_sixteen_nested_rotated_layers_are_finite_and_repeatable() {
    let sheet = style! { "
        .root { width: 200px; height: 160px; }
        .layer { width: 100px; height: 80px; transform-origin: 3px 4px; transform: rotate(15deg); overflow: clip; background-color: #00ff00; }
        .leaf { width: 20px; height: 10px; background-color: #ff0000; }
    " };
    let mut child = ViewNode::new(Tag::Panel).id("leaf").class_str("leaf");
    for depth in (0..16).rev() {
        child = ViewNode::new(Tag::Column)
            .id(format!("layer-{depth}"))
            .class_str("layer")
            .extend_child(child);
    }
    let root = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .extend_child(child);
    let target = RenderTarget::new(200, 160);
    let probes = [
        Point::new(0.0, 0.0),
        Point::new(100.0, 80.0),
        Point::new(199.0, 159.0),
        Point::new(f32::INFINITY, 1.0),
    ];
    let tree = assert_repeatable(&root, &sheet, target, &probes);
    assert_eq!(tree.nodes().len(), 18);

    let zero_view = compute_layout(&root, &sheet, RenderTarget::new(0, 0));
    assert!(zero_view.display_list().commands.is_empty());
    assert!(zero_view.nodes().iter().all(|node| !node.visible));
    for node in zero_view.nodes() {
        assert_node_safe(node);
    }
    for point in probes {
        assert_eq!(zero_view.hit_test(point), None);
    }
}
