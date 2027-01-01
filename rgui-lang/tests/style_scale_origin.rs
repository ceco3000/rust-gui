use rgui_graphics_core::RenderTarget;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Point, Selector, SelectorPart,
    Style, StyleQuery, StyleRule, StyleSheet, Tag, Transform, TransformOrigin, ViewNode,
};

fn assert_transform_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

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

#[test]
fn point_and_scale_are_public_and_cascade_independently() {
    assert_transform_traits::<Transform>();
    assert_eq!(Style::default().transform_origin, None);
    let sheet = StyleSheet::new(vec![
        class_rule(
            "base",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(10.0),
                    y: Length::Px(20.0),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "scale",
            Style {
                transform: Some(Transform::Scale { x: 2.0, y: 0.5 }),
                ..Style::default()
            },
        ),
        class_rule("empty", Style::default()),
        class_rule(
            "later_origin",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(30.0),
                    y: Length::Px(40.0),
                }),
                ..Style::default()
            },
        ),
        class_rule(
            "origin_only",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(7.0),
                    y: Length::Px(9.0),
                }),
                ..Style::default()
            },
        ),
    ]);
    let retained = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "scale", "empty"],
        ancestors: &[],
    });
    assert_eq!(
        retained.transform,
        Some(Transform::Scale { x: 2.0, y: 0.5 })
    );
    assert_eq!(
        retained.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(10.0),
            y: Length::Px(20.0),
        })
    );

    let overridden = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base", "scale", "later_origin"],
        ancestors: &[],
    });
    assert_eq!(
        overridden.transform,
        Some(Transform::Scale { x: 2.0, y: 0.5 })
    );
    assert_eq!(
        overridden.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(30.0),
            y: Length::Px(40.0),
        })
    );

    let origin_only = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["empty", "origin_only"],
        ancestors: &[],
    });
    assert_eq!(origin_only.transform, None);
    assert_eq!(
        origin_only.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(7.0),
            y: Length::Px(9.0),
        })
    );
}

#[test]
fn layout_node_exposes_own_scale_target_origin_and_zero_translate() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .target { width: 100px; height: 60px; flex-shrink: 0; transform: scale(2); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="target" class="target" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let target = node_by_id(&tree, "target");
    assert_eq!(target.scale, Point::new(2.0, 2.0));
    assert_eq!(target.translate, Point::new(0.0, 0.0));
    assert_eq!(target.transform_origin, Point::new(50.0, 30.0));
}
