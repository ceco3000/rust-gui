use rgui_graphics_core::{Affine2D, Point, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Transform, TransformFunction, TransformList, ViewNode,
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
        node.local_to_final.a,
        node.local_to_final.b,
        node.local_to_final.c,
        node.local_to_final.d,
        node.local_to_final.tx,
        node.local_to_final.ty,
    ] {
        assert!(value.is_finite(), "non-finite geometry in {node:?}");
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
    assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
    assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
    assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
}

#[test]
fn singular_variants_are_finite_invisible_unhittable_and_skip_commands() {
    let base = style! { "
        .root { width: 320px; height: 240px; }
        .normal { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; background-color: #00aa00; }
        .zero_x { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; z-index: 10; background-color: #ff0000; transform: translate(5px, 0px) scale(0, 1); }
        .zero_both { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; z-index: 10; background-color: #ff0000; transform: scale(0, 0) rotate(30deg); }
        .skew_pair { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; z-index: 10; background-color: #ff0000; transform: skew(45deg, 45deg); }
        .relative_skew { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; z-index: 10; background-color: #ff0000; transform: skew(30deg, 60deg); }
        .combined { position: absolute; left: 20px; top: 20px; width: 80px; height: 60px; z-index: 10; background-color: #ff0000; transform: scale(0.001, 1) scale(0.001, 1) scale(0.001, 1); }
    " };
    let near_singular = TransformList::new(&[
        TransformFunction::Skew {
            x_degrees: 44.999_996,
            y_degrees: 44.999_996,
        },
        TransformFunction::Scale { x: 0.25, y: 1.0 },
    ])
    .unwrap();
    let sheet = StyleSheet::merge([
        base,
        StyleSheet::new(vec![class_rule(
            "near_singular",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(20.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(60.0)),
                z_index: Some(rgui_lang::ZIndex::Integer(10)),
                background_color: Some(rgui_graphics_core::Color::rgb(255, 0, 0)),
                transform: Some(Transform::List(near_singular)),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="normal" class="normal" />
            <Panel id="zero_x" class="zero_x" />
            <Panel id="zero_both" class="zero_both" />
            <Panel id="skew_pair" class="skew_pair" />
            <Panel id="relative_skew" class="relative_skew" />
            <Panel id="combined" class="combined" />
            <Panel id="near_singular" class="near_singular" />
        </Row>
    };
    let target = RenderTarget::new(320, 240);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    let normal = node_by_id(&tree, "normal");
    assert!(normal.visible);
    let expected_commands = 1;
    assert_eq!(tree.display_list().commands.len(), expected_commands);

    for id in [
        "zero_x",
        "zero_both",
        "skew_pair",
        "relative_skew",
        "combined",
        "near_singular",
    ] {
        let node = node_by_id(&tree, id);
        assert!(node.local_to_final.a.is_finite());
        assert!(node.local_to_final.b.is_finite());
        assert!(node.local_to_final.c.is_finite());
        assert!(node.local_to_final.d.is_finite());
        assert!(node.local_to_final.tx.is_finite());
        assert!(node.local_to_final.ty.is_finite());
        assert_eq!(
            node.local_to_final.inverse(),
            None,
            "node {id} must be singular"
        );
        assert!(!node.visible, "node {id} must be invisible");
        assert!(
            tree.display_list()
                .commands
                .iter()
                .all(|command| match command {
                    rgui_graphics_core::DrawCommand::FillRect(fill) => {
                        fill.affine != node.local_to_final
                    }
                    rgui_graphics_core::DrawCommand::StrokeRect(stroke) => {
                        stroke.affine != node.local_to_final
                    }
                }),
            "node {id} must not emit commands"
        );
        let local_center = Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        );
        if let Some(point) = node.local_to_final.map_point(local_center) {
            assert_ne!(tree.hit_test(point), Some(node.id));
        }
        assert_node_safe(node);
    }
    let probes = [
        Point::new(60.0, 50.0),
        Point::new(0.0, 0.0),
        Point::new(f32::NAN, 1.0),
    ];
    assert_eq!(tree.hit_test(probes[0]), Some(normal.id));
    for point in probes {
        assert_eq!(tree.hit_test(point), repeated.hit_test(point));
    }
}

#[test]
fn individually_nonsingular_lists_can_become_singular_after_composition_or_overflow() {
    let parent_list = TransformList::new(&[
        TransformFunction::Scale { x: 0.001, y: 1.0 },
        TransformFunction::Scale { x: 0.001, y: 1.0 },
    ])
    .unwrap();
    let child_list = TransformList::new(&[TransformFunction::Scale { x: 0.001, y: 1.0 }]).unwrap();
    assert!(Affine2D::scaling(0.001, 1.0).inverse().is_some());
    let parent_sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "outer",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                left: Some(rgui_lang::Inset::Px(20.0)),
                top: Some(rgui_lang::Inset::Px(20.0)),
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(80.0)),
                transform: Some(Transform::List(parent_list)),
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(40.0)),
                background_color: Some(rgui_graphics_core::Color::rgb(255, 0, 0)),
                transform: Some(Transform::List(child_list)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="outer" class="outer"><Panel id="child" class="child" /></Column></Row>
    };
    let tree = compute_layout(&view_node, &parent_sheet, RenderTarget::new(300, 200));
    let outer = node_by_id(&tree, "outer");
    let child = node_by_id(&tree, "child");
    assert_eq!(outer.transform_list, Some(parent_list));
    assert_eq!(child.transform_list, Some(child_list));
    assert!(outer.local_to_final.inverse().is_some());
    assert_eq!(child.local_to_final.inverse(), None);
    assert!(!child.visible);
    assert!(tree.display_list().commands.is_empty());
    let center = child
        .local_to_final
        .map_point(Point::new(25.0, 20.0))
        .unwrap();
    assert_ne!(tree.hit_test(center), Some(child.id));
    assert_eq!(
        tree,
        compute_layout(&view_node, &parent_sheet, RenderTarget::new(300, 200))
    );
    for node in tree.nodes() {
        assert_node_safe(node);
    }

    let huge = TransformFunction::Scale {
        x: 1_000_000.0,
        y: 1_000_000.0,
    };
    let huge_list = TransformList::new(&[huge, huge, huge, huge, huge, huge, huge, huge]).unwrap();
    let huge_sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "outer",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                width: Some(Length::Px(60.0)),
                height: Some(Length::Px(40.0)),
                transform: Some(Transform::List(huge_list)),
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                position: Some(rgui_lang::Position::Absolute),
                width: Some(Length::Px(30.0)),
                height: Some(Length::Px(20.0)),
                transform: Some(Transform::List(
                    TransformList::new(&[
                        TransformFunction::Rotate { degrees: 30.0 },
                        TransformFunction::Scale { x: 2.0, y: 0.5 },
                    ])
                    .unwrap(),
                )),
                background_color: Some(rgui_graphics_core::Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ),
    ]);
    let huge_tree = compute_layout(&view_node, &huge_sheet, RenderTarget::new(300, 200));
    let huge_repeat = compute_layout(&view_node, &huge_sheet, RenderTarget::new(300, 200));
    assert_eq!(huge_tree, huge_repeat);
    assert!(huge_tree.display_list().commands.is_empty());
    assert!(huge_tree.node(huge_tree.root()).unwrap().visible);
    for node in huge_tree.nodes() {
        assert_node_safe(node);
    }
    for id in ["outer", "child"] {
        assert!(
            !node_by_id(&huge_tree, id).visible,
            "{id} must degrade to invisible"
        );
    }
}
