use rgui_graphics_core::{Affine2D, Color, DrawCommand, Point, RenderTarget};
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
fn composed_singular_and_extreme_axis_skews_are_finite_invisible_skipped_and_unhittable() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .normal { position: absolute; left: 10px; top: 10px; width: 80px; height: 60px; background-color: #00aa00; }
        .singular_clip { position: absolute; left: 120px; top: 10px; width: 80px; height: 60px; transform: skewX(45deg) skew(45deg, 45deg); background-color: #ff0000; }
        .singular_matrix { position: absolute; left: 10px; top: 90px; width: 60px; height: 40px; transform: skewY(-30deg) matrix(1, 0, 0, 0, 0, 0); background-color: #0000ff; }
        .extreme { position: absolute; left: 120px; top: 90px; width: 60px; height: 40px; transform: skewX(90deg); background-color: #00ffff; }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Panel id="normal" class="normal" /><Panel id="singular_clip" class="singular_clip" />
        <Panel id="singular_matrix" class="singular_matrix" /><Panel id="extreme" class="extreme" />
    </Row> };
    let target = RenderTarget::new(260, 180);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    let normal = node_by_id(&tree, "normal");
    for id in ["singular_clip", "singular_matrix", "extreme"] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.local_to_final.inverse(), None, "{id}");
        assert!(!node.visible, "{id}");
        if let Some(point) = node.local_to_final.map_point(Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        )) {
            assert_ne!(tree.hit_test(point), Some(node.id), "{id}");
            assert_ne!(repeated.hit_test(point), Some(node.id), "{id}");
        }
    }
    for node in tree.nodes() {
        assert_node_safe(node);
    }
    let commands = tree.display_list().commands;
    assert_eq!(commands.len(), 1);
    match &commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.color, Color::rgb(0, 170, 0));
            assert_eq!(fill.rect, normal.local_border_box);
            assert_eq!(fill.affine, normal.local_to_final);
        }
        other => panic!("expected only normal fill command, got {other:?}"),
    }
    for point in [
        Point::new(40.0, 35.0),
        Point::new(150.0, 40.0),
        Point::new(0.0, 0.0),
        Point::new(f32::NAN, 1.0),
    ] {
        assert_eq!(tree.hit_test(point), repeated.hit_test(point));
    }
    assert_eq!(tree.hit_test(Point::new(40.0, 35.0)), Some(normal.id));
}

#[test]
fn near_singular_scale_lists_and_singular_ancestors_hide_descendants() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; }
        .singular_outer { position: absolute; left: 20px; top: 20px; width: 100px; height: 80px; transform: skewX(45deg) matrix(1, 0, 0, 0, 0, 0); }
        .singular_child { position: absolute; left: 10px; top: 10px; width: 50px; height: 40px; background-color: #ff0000; transform: skewY(20deg); }
        .near_parent { position: absolute; left: 160px; top: 20px; width: 100px; height: 80px; transform: scale(0.001, 1) scale(0.001, 1); }
        .near_child { position: absolute; left: 10px; top: 10px; width: 50px; height: 40px; background-color: #00ff00; transform: scale(0.001, 1); }
    " };
    let view_node: ViewNode<()> = view! { <Row class="root">
        <Column id="singular_outer" class="singular_outer"><Panel id="singular_child" class="singular_child" /></Column>
        <Column id="near_parent" class="near_parent"><Panel id="near_child" class="near_child" /></Column>
    </Row> };
    let target = RenderTarget::new(300, 200);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    let singular_outer = node_by_id(&tree, "singular_outer");
    let singular_child = node_by_id(&tree, "singular_child");
    let near_parent = node_by_id(&tree, "near_parent");
    let near_child = node_by_id(&tree, "near_child");
    assert_eq!(singular_outer.local_to_final.inverse(), None);
    assert_eq!(singular_child.local_to_final.inverse(), None);
    assert!(!singular_outer.visible && !singular_child.visible);
    assert!(singular_child.transform_list.is_some());
    assert!(near_parent.local_to_final.inverse().is_some());
    assert_eq!(near_child.local_to_final.inverse(), None);
    assert!(!near_child.visible);
    assert!(near_child.transform_list.is_some());
    assert!(tree.display_list().commands.is_empty());
    for id in ["singular_child", "near_child"] {
        let node = node_by_id(&tree, id);
        if let Some(point) = node.local_to_final.map_point(Point::new(
            node.local_border_box.width / 2.0,
            node.local_border_box.height / 2.0,
        )) {
            assert_ne!(tree.hit_test(point), Some(node.id));
            assert_eq!(tree.hit_test(point), repeated.hit_test(point));
        }
    }
    for node in tree.nodes() {
        assert_node_safe(node);
    }
}

#[test]
fn mapping_overflow_and_zero_viewport_stay_finite_and_deterministic() {
    let scale = TransformFunction::Scale {
        x: 1_000_000.0,
        y: 1_000_000.0,
    };
    let huge_list = TransformList::new(&[scale; 8]).unwrap();
    let huge_affine = (0..8).fold(Affine2D::IDENTITY, |accumulator, _| {
        accumulator.after(Affine2D::scaling(1_000_000.0, 1_000_000.0))
    });
    assert!(huge_affine.a.is_finite() && huge_affine.d.is_finite());
    assert_eq!(huge_affine.map_point(Point::new(60.0, 40.0)), None);
    let sheet = StyleSheet::new(vec![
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
                position: Some(Position::Absolute),
                left: Some(Inset::Px(20.0)),
                top: Some(Inset::Px(20.0)),
                width: Some(Length::Px(60.0)),
                height: Some(Length::Px(40.0)),
                transform: Some(Transform::List(huge_list)),
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                position: Some(Position::Absolute),
                width: Some(Length::Px(30.0)),
                height: Some(Length::Px(20.0)),
                background_color: Some(Color::rgb(0, 255, 0)),
                transform: Some(Transform::List(
                    TransformList::new(&[TransformFunction::Rotate { degrees: 30.0 }]).unwrap(),
                )),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Column id="outer" class="outer"><Panel id="child" class="child" /></Column></Row>
    };
    let target = RenderTarget::new(300, 200);
    let tree = compute_layout(&view_node, &sheet, target);
    let repeated = compute_layout(&view_node, &sheet, target);
    assert_eq!(tree, repeated);
    assert!(tree.node(tree.root()).unwrap().visible);
    assert!(tree.display_list().commands.is_empty());
    for id in ["outer", "child"] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.local_to_final.inverse(), None);
        assert!(!node.visible, "{id} must degrade to invisible");
    }
    for node in tree.nodes() {
        assert_node_safe(node);
    }

    let skew_sheet = style! { "
        .root { width: 240px; height: 160px; }
        .shape { position: absolute; left: 30px; top: 20px; width: 50px; height: 30px; background-color: #00ff00; transform-origin: 10px 8px; transform: skewX(25deg) skewY(-15deg); }
    " };
    let skew_view: ViewNode<()> =
        view! { <Row class="root"><Panel id="shape" class="shape" /></Row> };
    let zero = RenderTarget::new(0, 0);
    let zero_tree = compute_layout(&skew_view, &skew_sheet, zero);
    let zero_repeated = compute_layout(&skew_view, &skew_sheet, zero);
    assert_eq!(zero_tree, zero_repeated);
    assert!(zero_tree.display_list().commands.is_empty());
    for node in zero_tree.nodes() {
        assert_node_safe(node);
    }
    for point in [
        Point::new(0.0, 0.0),
        Point::new(40.0, 30.0),
        Point::new(f32::NAN, 1.0),
    ] {
        assert_eq!(zero_tree.hit_test(point), None);
        assert_eq!(zero_tree.hit_test(point), zero_repeated.hit_test(point));
    }
}
