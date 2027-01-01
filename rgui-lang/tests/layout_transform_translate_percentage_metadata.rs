use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Inset, LayoutNode, LayoutTree, Length, Position, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, Transform, TransformFunction, TransformList,
    ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing node {id}"))
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn absolute_slot(transform: Transform) -> Style {
    Style {
        position: Some(Position::Absolute),
        left: Some(Inset::Px(10.0)),
        top: Some(Inset::Px(10.0)),
        width: Some(Length::Px(80.0)),
        height: Some(Length::Px(40.0)),
        transform: Some(transform),
        ..Style::default()
    }
}

#[test]
fn layout_metadata_preserves_translate_length_identity_and_explicit_zero_items() {
    let sheet = style! { "
        .root { width: 300px; height: 180px; }
        .both { position: absolute; left: 10px; top: 10px; width: 80px; height: 40px; transform: translate(25%, -50%); }
        .x_only { position: absolute; left: 10px; top: 60px; width: 100px; height: 20px; transform: translateX(-50%); }
        .zero_percent { position: absolute; left: 10px; top: 90px; width: 80px; height: 40px; transform: translate(0%, 0%); }
        .zero_pixel { position: absolute; left: 10px; top: 90px; width: 80px; height: 40px; transform: translate(0px, 0px); }
        .mixed_list { position: absolute; left: 10px; top: 130px; width: 80px; height: 40px; transform: translate(10%, 6px) translateY(25%) scaleX(2); }
        .repeat { position: absolute; left: 120px; top: 10px; width: 80px; height: 40px; transform: translate(10%, 20%); transform: translateX(12.5%); }
    " };
    let singleton = TransformList::new(&[TransformFunction::Translate {
        x: Length::Percent(25.0),
        y: Length::Percent(-50.0),
    }])
    .unwrap();
    let sheet = StyleSheet::merge([
        sheet,
        StyleSheet::new(vec![class_rule(
            "singleton_list",
            absolute_slot(Transform::List(singleton)),
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="both" class="both" />
            <Panel id="x_only" class="x_only" />
            <Panel id="zero_percent" class="zero_percent" />
            <Panel id="zero_pixel" class="zero_pixel" />
            <Panel id="singleton_list" class="singleton_list" />
            <Panel id="mixed_list" class="mixed_list" />
            <Panel id="repeat" class="repeat" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 180));

    let both = node_by_id(&tree, "both");
    assert_eq!(both.translate, Point::new(20.0, -20.0));
    assert_eq!(both.scale, Point::new(1.0, 1.0));
    assert_eq!(
        both.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Translate {
                x: Length::Percent(25.0),
                y: Length::Percent(-50.0),
            }])
            .unwrap()
        )
    );
    assert_eq!(both.local_to_final.tx, 30.0);
    assert_eq!(both.local_to_final.ty, -10.0);

    let x_only = node_by_id(&tree, "x_only");
    assert_eq!(x_only.translate, Point::new(-50.0, 0.0));
    assert_eq!(
        x_only.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Translate {
                x: Length::Percent(-50.0),
                y: Length::Px(0.0),
            }])
            .unwrap()
        )
    );

    for (id, expected) in [
        (
            "zero_percent",
            TransformFunction::Translate {
                x: Length::Percent(0.0),
                y: Length::Percent(0.0),
            },
        ),
        (
            "zero_pixel",
            TransformFunction::Translate {
                x: Length::Px(0.0),
                y: Length::Px(0.0),
            },
        ),
    ] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.translate, Point::new(0.0, 0.0), "{id}");
        let list = node
            .transform_list
            .unwrap_or_else(|| panic!("missing list for {id}"));
        assert_eq!(list.len(), 1, "{id}");
        assert_eq!(list.as_slice()[0], expected, "{id}");
    }

    let singleton_list = node_by_id(&tree, "singleton_list");
    assert_eq!(singleton_list.transform_list, Some(singleton));
    assert_eq!(singleton_list.translate, Point::new(0.0, 0.0));
    assert_eq!(singleton_list.scale, Point::new(1.0, 1.0));
    assert_eq!(singleton_list.local_to_final.tx, 30.0);
    assert_eq!(singleton_list.local_to_final.ty, -10.0);

    let mixed = node_by_id(&tree, "mixed_list");
    assert_eq!(
        mixed.transform_list,
        Some(
            TransformList::new(&[
                TransformFunction::Translate {
                    x: Length::Percent(10.0),
                    y: Length::Px(6.0),
                },
                TransformFunction::Translate {
                    x: Length::Px(0.0),
                    y: Length::Percent(25.0),
                },
                TransformFunction::Scale { x: 2.0, y: 1.0 },
            ])
            .unwrap()
        )
    );
    assert_eq!(mixed.translate, Point::new(0.0, 0.0));
    assert_eq!(mixed.scale, Point::new(1.0, 1.0));

    let repeat = node_by_id(&tree, "repeat");
    assert_eq!(repeat.translate, Point::new(10.0, 0.0));
    assert_eq!(
        repeat.transform_list,
        Some(
            TransformList::new(&[TransformFunction::Translate {
                x: Length::Percent(12.5),
                y: Length::Px(0.0),
            }])
            .unwrap()
        )
    );
}
