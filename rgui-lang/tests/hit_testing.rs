use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, Length, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag,
    ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

#[test]
fn hit_test_returns_visible_child_and_respects_half_open_bounds() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Panel)],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(100.0)),
                padding: Some(10.0),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("child".to_owned())],
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(20.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> =
        ViewNode::new(Tag::Panel).extend_child(ViewNode::new(Tag::Button).id("child"));

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    let child = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("child"))
        .unwrap();
    assert_eq!(child.border_box, Rect::new(10.0, 10.0, 20.0, 20.0));

    assert_eq!(tree.hit_test(Point::new(10.0, 10.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(29.9, 29.9)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(30.0, 10.0)), Some(root.id));
    assert_eq!(tree.hit_test(Point::new(0.0, 0.0)), Some(root.id));
    assert_eq!(tree.hit_test(Point::new(100.0, 10.0)), None);
    assert_eq!(tree.hit_test(Point::new(10.0, 100.0)), None);
    assert_eq!(tree.hit_test(Point::new(-0.1, 0.0)), None);
}

#[test]
fn hit_test_ignores_invisible_nodes_and_clips_to_viewport() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Class("spacer".to_owned())],
            Style {
                width: Some(Length::Px(90.0)),
                height: Some(Length::Px(20.0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("partial".to_owned())],
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(20.0)),
                background_color: Some(Color::rgb(255, 0, 0)),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("offscreen".to_owned())],
            Style {
                width: Some(Length::Px(20.0)),
                height: Some(Length::Px(20.0)),
                background_color: Some(Color::rgb(0, 255, 0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Column).class_str("spacer"),
        ViewNode::new(Tag::Label).id("partial"),
        ViewNode::new(Tag::Label).id("offscreen"),
    ]);

    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let root = tree.node(tree.root()).unwrap();
    let partial = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("partial"))
        .unwrap();
    let offscreen = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("offscreen"))
        .unwrap();

    assert_eq!(tree.hit_test(Point::new(95.0, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(99.9, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(100.0, 5.0)), None);
    assert_eq!(tree.hit_test(Point::new(110.0, 5.0)), None);
    assert_eq!(tree.hit_test(Point::new(50.0, 50.0)), Some(root.id));
    assert!(!offscreen.visible);
}

#[test]
fn hit_test_geometry_matches_generated_draw_command() {
    let sheet = StyleSheet::new(vec![rule(
        vec![SelectorPart::Tag(Tag::Panel)],
        Style {
            width: Some(Length::Px(100.0)),
            height: Some(Length::Px(100.0)),
            background_color: Some(Color::rgb(10, 20, 30)),
            ..Style::default()
        },
    )]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let hit = tree.hit_test(Point::new(5.0, 5.0)).unwrap();
    let node = tree.node(hit).unwrap();
    let list = tree.display_list();
    let DrawCommand::FillRect(fill) = &list.commands[0] else {
        panic!("expected fill command");
    };
    assert_eq!(fill.rect, node.border_box);
    assert_eq!(fill.clip, Some(Clip::new(node.clip_rect)));
}

#[test]
fn hit_test_rejects_non_finite_points() {
    let view_node: ViewNode<()> = ViewNode::new(Tag::Panel);
    let tree = compute_layout(
        &view_node,
        &StyleSheet::default(),
        RenderTarget::new(100, 100),
    );
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 1.0)), None);
    assert_eq!(tree.hit_test(Point::new(1.0, f32::INFINITY)), None);
    assert_eq!(tree.hit_test(Point::new(f32::NEG_INFINITY, 1.0)), None);
}

#[test]
fn hit_test_does_not_add_parent_clipping_for_multi_line_children() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .wide { width: 150px; height: 20px; }
        .small { width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="wide" class="wide" />
            <Panel id="small" class="small" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    let wide = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("wide"))
        .unwrap();
    let small = tree
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("small"))
        .unwrap();
    assert_eq!(wide.border_box, Rect::new(0.0, 0.0, 150.0, 20.0));
    assert_eq!(small.border_box, Rect::new(0.0, 30.0, 40.0, 20.0));
    assert_eq!(tree.hit_test(Point::new(120.0, 10.0)), Some(wide.id));
    assert_eq!(tree.hit_test(Point::new(10.0, 35.0)), Some(small.id));
}
