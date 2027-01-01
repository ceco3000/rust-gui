use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Length, Selector, SelectorPart, Style, StyleQuery, StyleRule,
    StyleSheet, Tag, TransformOrigin, ViewNode,
};

fn assert_traits<T: std::fmt::Debug + Clone + Copy + PartialEq>() {}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn transform_origin_is_public_copy_value_with_length_axes() {
    assert_traits::<TransformOrigin>();
    let origin = TransformOrigin {
        x: Length::Percent(25.0),
        y: Length::Px(-4.0),
    };
    assert_eq!(origin.clone(), origin);
    assert_eq!(Style::default().transform_origin, None);
    let style = Style {
        transform_origin: Some(origin),
        ..Style::default()
    };
    assert_eq!(style.transform_origin, Some(origin));
    assert_eq!(style.transform, None);
}

#[test]
fn transform_origin_cascades_independently_and_only_origin_has_no_transform_identity() {
    let sheet = StyleSheet::merge([
        StyleSheet::new(vec![class_rule(
            "base",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Percent(10.0),
                    y: Length::Percent(20.0),
                }),
                ..Style::default()
            },
        )]),
        StyleSheet::new(vec![class_rule(
            "base",
            Style {
                transform_origin: Some(TransformOrigin {
                    x: Length::Px(0.0),
                    y: Length::Percent(50.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let resolved = sheet.resolve(&StyleQuery {
        tag: Tag::Panel,
        id: None,
        classes: &["base"],
        ancestors: &[],
    });
    assert_eq!(
        resolved.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Percent(50.0),
        })
    );
    assert_eq!(resolved.transform, None);

    let only_origin = style! { "
        .root { width: 100px; height: 60px; }
        .only { width: 80px; height: 40px; transform-origin: 10% 20px; }
        .zero { width: 80px; height: 40px; transform-origin: 0px 0%; }
        .bottom_right { width: 80px; height: 40px; transform-origin: 100% 100%; }
    " };
    let root: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="only" class="only" />
            <Panel id="zero" class="zero" />
            <Panel id="bottom_right" class="bottom_right" />
        </Row>
    };
    let tree = compute_layout(&root, &only_origin, RenderTarget::new(100, 60));
    let only = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("only"))
        .expect("only-origin node");
    assert_eq!(only.transform_list, None);
    assert!(!only.stacking_context);
    assert_eq!(only.local_to_final, Affine2D::IDENTITY);
    assert_eq!(only.transform_origin, Point::new(8.0, 20.0));
    assert_eq!(
        only_origin
            .resolve(&StyleQuery {
                tag: Tag::Panel,
                id: Some("only"),
                classes: &["only"],
                ancestors: &[rgui_lang::AncestorQuery {
                    tag: Tag::Row,
                    id: None,
                    classes: &["root"],
                }],
            })
            .transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(10.0),
            y: Length::Px(20.0),
        })
    );
}

#[test]
fn explicit_zero_and_default_center_remain_distinct_public_states() {
    let sheet = style! { "
        .default { width: 80px; height: 40px; }
        .center { width: 80px; height: 40px; transform-origin: 50% 50%; }
        .zero_px_percent { width: 80px; height: 40px; transform-origin: 0px 0%; }
        .zero_percent { width: 80px; height: 40px; transform-origin: 0% 0%; }
        .bottom_right { width: 80px; height: 40px; transform-origin: 100% 100%; }
    " };
    let root: ViewNode<()> = view! {
        <Column class="default">
            <Panel id="center" class="center" />
            <Panel id="zero" class="zero_px_percent" />
            <Panel id="zero_percent" class="zero_percent" />
            <Panel id="bottom_right" class="bottom_right" />
        </Column>
    };
    let tree = compute_layout(&root, &sheet, RenderTarget::new(80, 240));
    assert_eq!(
        node_by_id(&tree, "center").transform_origin,
        Point::new(40.0, 20.0)
    );
    assert_eq!(
        node_by_id(&tree, "zero").transform_origin,
        Point::new(0.0, 0.0)
    );
    assert_eq!(
        node_by_id(&tree, "zero_percent").transform_origin,
        Point::new(0.0, 0.0)
    );
    assert_eq!(
        node_by_id(&tree, "bottom_right").transform_origin,
        Point::new(80.0, 40.0)
    );
    assert_eq!(node_by_id(&tree, "center").transform_list, None);
    assert_eq!(node_by_id(&tree, "zero").transform_list, None);
    assert_eq!(
        sheet.rules()[1].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(50.0),
            y: Length::Percent(50.0),
        })
    );
    assert_eq!(
        sheet.rules()[2].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(0.0),
            y: Length::Percent(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[3].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(0.0),
            y: Length::Percent(0.0),
        })
    );
    assert_eq!(
        sheet.rules()[4].style.transform_origin,
        Some(TransformOrigin {
            x: Length::Percent(100.0),
            y: Length::Percent(100.0),
        })
    );
}

fn node_by_id<'a>(tree: &'a rgui_lang::LayoutTree, id: &str) -> &'a rgui_lang::LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}
