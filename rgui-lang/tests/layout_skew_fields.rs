use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, view, LayoutNode, LayoutTree, Length, Point, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, TransformOrigin, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .expect("node")
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn layout_records_only_own_skew_angles_without_periodic_rewrite_or_ancestor_accumulation() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(200.0)),
                height: Some(Length::Px(120.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "outer",
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(80.0)),
                transform: Some(Transform::Skew {
                    x_degrees: 225.0,
                    y_degrees: -45.0,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "inner",
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(10.0)),
                transform: Some(Transform::Skew {
                    x_degrees: -0.0,
                    y_degrees: 12.5,
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "none",
            Style {
                width: Some(Length::Px(10.0)),
                height: Some(Length::Px(10.0)),
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(3.0),
                    y: Length::Px(4.0),
                }),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer"><Panel id="inner" class="inner" /></Column>
            <Panel id="none" class="none" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let none = node_by_id(&tree, "none");
    assert_eq!((outer.skew_x_degrees, outer.skew_y_degrees), (225.0, -45.0));
    assert_eq!(
        (inner.skew_x_degrees.to_bits(), inner.skew_y_degrees),
        (0.0_f32.to_bits(), 12.5)
    );
    assert_eq!((none.skew_x_degrees, none.skew_y_degrees), (0.0, 0.0));
}

#[test]
fn programmatic_skew_normalizes_non_finite_and_extreme_components() {
    let programmatic = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(60.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "bad",
            Style {
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(60.0)),
                transform: Some(Transform::Skew {
                    x_degrees: f32::NAN,
                    y_degrees: f32::MAX,
                }),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! { <Row class="root"><Panel id="bad" class="bad" /></Row> };
    let tree = compute_layout(&view_node, &programmatic, RenderTarget::new(80, 60));
    let bad = node_by_id(&tree, "bad");
    assert_eq!(bad.skew_x_degrees.to_bits(), 0.0_f32.to_bits());
    assert_eq!(bad.skew_y_degrees, f32::MAX / 4.0);
    assert_eq!(bad.transform_origin, Point::new(40.0, 30.0));
}
