use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, Color, ConvexPolygon, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    Length, ScrollOffset, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag, ViewNode,
};

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn visual_rect(rect: Rect, affine: rgui_graphics_core::Affine2D) -> Rect {
    ConvexPolygon::from_rect(rect).transformed(affine).bounds()
}

fn command_matches_node(
    rect: Rect,
    affine: rgui_graphics_core::Affine2D,
    node: &LayoutNode,
) -> bool {
    rect == node.local_border_box && affine == node.local_to_final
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
    assert_eq!(tree.hit_test(Point::new(100.0, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(100.1, 5.0)), None);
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

#[test]
fn z_index_orders_display_list_ascending_and_hit_testing_descending() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .layer { height: 40px; flex-shrink: 0; }
        .negative { width: 80px; background-color: #aa0000; z-index: -2; }
        .negative-child { width: 260px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .normal { width: 80px; background-color: #00aa00; }
        .normal-child { width: 260px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .positive { width: 80px; background-color: #0000aa; z-index: 3; }
        .positive-child { width: 260px; height: 20px; flex-shrink: 0; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="negative" class="negative layer">
                <Panel id="negative_child" class="negative-child" />
            </Row>
            <Row id="normal" class="normal layer">
                <Panel id="normal_child" class="normal-child" />
            </Row>
            <Row id="positive" class="positive layer">
                <Panel id="positive_child" class="positive-child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let fill_colors: Vec<Color> = tree
        .display_list()
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.color),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        fill_colors,
        vec![
            Color::rgb(170, 0, 0),
            Color::rgb(255, 0, 0),
            Color::rgb(0, 170, 0),
            Color::rgb(0, 255, 0),
            Color::rgb(0, 0, 170),
            Color::rgb(0, 0, 255),
        ]
    );

    let negative_child = node_by_id(&tree, "negative_child");
    let normal = node_by_id(&tree, "normal");
    let normal_child = node_by_id(&tree, "normal_child");
    let positive_child = node_by_id(&tree, "positive_child");
    assert_eq!(
        tree.hit_test(Point::new(10.0, 10.0)),
        Some(negative_child.id)
    );
    assert_eq!(tree.hit_test(Point::new(100.0, 30.0)), Some(normal.id));
    assert_eq!(
        tree.hit_test(Point::new(100.0, 10.0)),
        Some(normal_child.id)
    );
    assert_eq!(
        tree.hit_test(Point::new(180.0, 10.0)),
        Some(positive_child.id)
    );
}

#[test]
fn same_z_index_and_normal_flow_auto_zero_use_source_preorder() {
    let same_z_sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .group { width: 40px; height: 40px; flex-shrink: 0; }
        .first { background-color: #aa0000; z-index: 2; }
        .second { background-color: #00aa00; z-index: 2; }
        .first-child { width: 120px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .second-child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let same_z_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="first" class="group first">
                <Panel id="first_child" class="first-child" />
            </Row>
            <Row id="second" class="group second">
                <Panel id="second_child" class="second-child" />
            </Row>
        </Row>
    };
    let same_z_tree = compute_layout(&same_z_view, &same_z_sheet, RenderTarget::new(200, 100));
    let same_z_colors: Vec<Color> = same_z_tree
        .display_list()
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.color),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        same_z_colors,
        vec![
            Color::rgb(170, 0, 0),
            Color::rgb(255, 0, 0),
            Color::rgb(0, 170, 0),
            Color::rgb(0, 255, 0),
        ]
    );
    assert_eq!(
        same_z_tree.hit_test(Point::new(50.0, 10.0)),
        Some(node_by_id(&same_z_tree, "second_child").id)
    );

    let auto_zero_sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .group { width: 40px; height: 40px; flex-shrink: 0; }
        .zero { background-color: #000080; z-index: 0; }
        .auto { background-color: #008000; }
        .zero-child { width: 120px; height: 20px; flex-shrink: 0; background-color: #0000ff; }
        .auto-child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ffff; }
    " };
    let auto_zero_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="zero" class="group zero">
                <Panel id="zero_child" class="zero-child" />
            </Row>
            <Row id="auto" class="group auto">
                <Panel id="auto_child" class="auto-child" />
            </Row>
        </Row>
    };
    let auto_zero_tree = compute_layout(
        &auto_zero_view,
        &auto_zero_sheet,
        RenderTarget::new(200, 100),
    );
    let auto_zero_colors: Vec<Color> = auto_zero_tree
        .display_list()
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.color),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        auto_zero_colors,
        vec![
            Color::rgb(0, 0, 128),
            Color::rgb(0, 0, 255),
            Color::rgb(0, 128, 0),
            Color::rgb(0, 255, 255),
        ]
    );
    assert_eq!(
        auto_zero_tree.hit_test(Point::new(50.0, 10.0)),
        Some(node_by_id(&auto_zero_tree, "auto_child").id)
    );
}

#[test]
fn transparent_high_z_index_node_wins_hit_without_draw_commands() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .base-group { width: 40px; height: 40px; flex-shrink: 0; }
        .base-child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .transparent-high { width: 40px; height: 40px; flex-shrink: 0; z-index: 5; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="base_group" class="base-group">
                <Panel id="base_child" class="base-child" />
            </Row>
            <Panel id="transparent_high" class="transparent-high" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let high = node_by_id(&tree, "transparent_high");
    assert_eq!(high.border_box, Rect::new(40.0, 0.0, 40.0, 40.0));
    assert!(!tree
        .display_list()
        .commands
        .iter()
        .any(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == high.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == high.border_box,
        }));
    assert_eq!(tree.hit_test(Point::new(50.0, 10.0)), Some(high.id));
}

#[test]
fn high_z_index_nodes_respect_overflow_and_viewport_clipping() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; align-items: flex-start; }
        .top { width: 300px; height: 60px; flex-shrink: 0; align-items: flex-start; }
        .bottom { width: 300px; height: 20px; flex-shrink: 0; align-items: flex-start; }
        .low { width: 40px; height: 60px; flex-shrink: 0; background-color: #008000; }
        .low-overflow { width: 180px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .clip { width: 40px; height: 50px; flex-shrink: 0; overflow: hidden; }
        .high { width: 120px; height: 40px; flex-shrink: 0; background-color: #ff0000; z-index: 10; }
        .hidden-high { width: 20px; height: 20px; flex-shrink: 0; background-color: #ffff00; z-index: 20; }
        .spacer { width: 180px; height: 20px; flex-shrink: 0; }
        .viewport-high { width: 80px; height: 20px; flex-shrink: 0; background-color: #0000ff; z-index: 30; }
        .offscreen-high { width: 40px; height: 20px; flex-shrink: 0; background-color: #ff00ff; z-index: 40; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Row class="top">
                <Row id="low" class="low">
                    <Panel id="low_overflow" class="low-overflow" />
                </Row>
                <Row id="clip" class="clip">
                    <Panel id="high" class="high" />
                    <Panel id="hidden_high" class="hidden-high" />
                </Row>
            </Row>
            <Row class="bottom">
                <Panel class="spacer" />
                <Panel id="viewport_high" class="viewport-high" />
                <Panel id="offscreen_high" class="offscreen-high" />
            </Row>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let high = node_by_id(&tree, "high");
    let hidden_high = node_by_id(&tree, "hidden_high");
    let low_overflow = node_by_id(&tree, "low_overflow");
    let viewport_high = node_by_id(&tree, "viewport_high");
    let offscreen_high = node_by_id(&tree, "offscreen_high");

    assert!(high.visible);
    assert_eq!(high.clip_rect, Rect::new(40.0, 0.0, 40.0, 50.0));
    assert!(!hidden_high.visible);
    assert!(viewport_high.visible);
    assert_eq!(viewport_high.clip_rect, Rect::new(0.0, 0.0, 200.0, 100.0));
    assert!(!offscreen_high.visible);

    let list = tree.display_list();
    let low_command = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill)
            if command_matches_node(fill.rect, fill.affine, low_overflow) =>
        {
            Some(fill)
        }
        _ => None,
    });
    let high_command = list.commands.iter().find_map(|command| match command {
        DrawCommand::FillRect(fill) if command_matches_node(fill.rect, fill.affine, high) => {
            Some(fill)
        }
        _ => None,
    });
    assert!(low_command.is_some());
    assert_eq!(
        high_command.and_then(|fill| fill.clip.clone()),
        Some(Clip::from_polygon(
            high.clip_rect,
            high.clip_polygon.clone()
        ))
    );
    for target in [hidden_high, offscreen_high] {
        assert!(!list.commands.iter().any(|command| match command {
            DrawCommand::FillRect(fill) => {
                command_matches_node(fill.rect, fill.affine, target)
            }
            DrawCommand::StrokeRect(stroke) => {
                command_matches_node(stroke.rect, stroke.affine, target)
            }
        }));
    }

    assert_eq!(tree.hit_test(Point::new(60.0, 10.0)), Some(high.id));
    assert_eq!(
        tree.hit_test(Point::new(140.0, 10.0)),
        Some(low_overflow.id)
    );
    assert_eq!(
        tree.hit_test(Point::new(170.0, 10.0)),
        Some(low_overflow.id)
    );
    assert_eq!(
        tree.hit_test(Point::new(190.0, 70.0)),
        Some(viewport_high.id)
    );
    assert_eq!(tree.hit_test(Point::new(210.0, 70.0)), None);
}

#[test]
fn background_command_precedes_border_command_for_same_node() {
    let sheet = style! { "
        .box { width: 80px; height: 60px; background-color: #112233; border-width: 4px; border-color: #abcdef; }
    " };
    let view_node: ViewNode<()> = view! { <Panel id="box" class="box" /> };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let node = node_by_id(&tree, "box");
    let list = tree.display_list();
    assert_eq!(list.commands.len(), 2);
    let DrawCommand::FillRect(fill) = &list.commands[0] else {
        panic!("expected background fill first");
    };
    let DrawCommand::StrokeRect(stroke) = &list.commands[1] else {
        panic!("expected border stroke second");
    };
    assert_eq!(fill.rect, node.border_box);
    assert_eq!(fill.color, Color::rgb(17, 34, 51));
    assert_eq!(fill.clip, Some(Clip::new(node.clip_rect)));
    assert_eq!(stroke.rect, node.border_box);
    assert_eq!(stroke.color, Color::rgb(171, 205, 239));
    assert_eq!(stroke.clip, Some(Clip::new(node.clip_rect)));
}

#[test]
fn relative_offset_hit_testing_uses_final_rect_and_rejects_non_finite_points() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .box { width: 60px; height: 60px; flex-shrink: 0; position: relative; left: 40px; top: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="box" class="box" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let box_node = node_by_id(&tree, "box");

    assert_eq!(box_node.border_box, Rect::new(40.0, 20.0, 60.0, 60.0));
    assert_eq!(tree.hit_test(Point::new(40.0, 20.0)), Some(box_node.id));
    assert_eq!(tree.hit_test(Point::new(99.9, 79.9)), Some(box_node.id));
    assert_eq!(tree.hit_test(Point::new(100.0, 20.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(39.9, 20.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(50.0, 79.9)), Some(box_node.id));
    assert_eq!(tree.hit_test(Point::new(50.0, 80.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 30.0)), None);
    assert_eq!(tree.hit_test(Point::new(50.0, f32::INFINITY)), None);
    assert_eq!(tree.hit_test(Point::new(f32::NEG_INFINITY, f32::NAN)), None);
}

#[test]
fn relative_offsets_combine_with_z_index_for_hit_testing() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .slot { width: 0px; height: 80px; flex-shrink: 0; }
        .box { width: 80px; height: 50px; flex-shrink: 0; position: relative; }
        .high { left: 40px; top: 20px; z-index: 5; background-color: #ff0000; }
        .normal { left: 20px; top: 10px; z-index: 0; background-color: #00ff00; }
        .low { left: 10px; top: 5px; z-index: -2; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="slot"><Panel id="low" class="box low" /></Row>
            <Row class="slot"><Panel id="normal" class="box normal" /></Row>
            <Row class="slot"><Panel id="high" class="box high" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let low = node_by_id(&tree, "low");
    let normal = node_by_id(&tree, "normal");
    let high = node_by_id(&tree, "high");

    assert_eq!(low.border_box, Rect::new(10.0, 5.0, 80.0, 50.0));
    assert_eq!(normal.border_box, Rect::new(20.0, 10.0, 80.0, 50.0));
    assert_eq!(high.border_box, Rect::new(40.0, 20.0, 80.0, 50.0));
    assert!(high.stacking_order > normal.stacking_order);
    assert!(normal.stacking_order > low.stacking_order);

    let fills: Vec<(Rect, Color)> = tree
        .display_list()
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some((visual_rect(fill.rect, fill.affine), fill.color)),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        fills,
        vec![
            (low.border_box, Color::rgb(0, 0, 255)),
            (normal.border_box, Color::rgb(0, 255, 0)),
            (high.border_box, Color::rgb(255, 0, 0)),
        ]
    );
    assert_eq!(tree.hit_test(Point::new(50.0, 30.0)), Some(high.id));
    assert_eq!(tree.hit_test(Point::new(25.0, 15.0)), Some(normal.id));
    assert_eq!(tree.hit_test(Point::new(12.0, 52.0)), Some(low.id));
    assert_eq!(tree.hit_test(Point::new(95.0, 50.0)), Some(high.id));
    assert_eq!(tree.hit_test(Point::new(30.0, 57.0)), Some(normal.id));
    assert_eq!(tree.hit_test(Point::new(120.0, 30.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(150.0, 100.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(205.0, 30.0)), None);
}

#[test]
fn scrolling_hit_testing_uses_final_clipped_geometry_and_fixed_escapes() {
    let sheet = style! { "
        .root { width: 140px; height: 80px; align-items: flex-start; }
        .scroll { width: 40px; height: 40px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .clip_scroll { width: 40px; height: 40px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .spacer { width: 20px; height: 30px; flex-shrink: 0; }
        .target { width: 20px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .tail { width: 20px; height: 100px; flex-shrink: 0; }
        .oversized { width: 20px; height: 200px; flex-shrink: 0; background-color: #00ff00; }
        .fixed { position: fixed; left: 80px; top: 10px; width: 20px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll">
                <Panel class="spacer" />
                <Panel id="target" class="target" />
                <Panel class="tail" />
                <Panel id="fixed" class="fixed" />
            </Column>
            <Column id="clip_scroll" class="clip_scroll">
                <Panel id="oversized" class="oversized" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(140, 80));
    let mut offsets = BTreeMap::new();
    offsets.insert(
        node_by_id(&base, "scroll").source_path.clone(),
        ScrollOffset { x: 0.0, y: 30.0 },
    );
    offsets.insert(
        node_by_id(&base, "clip_scroll").source_path.clone(),
        ScrollOffset { x: 0.0, y: 75.0 },
    );
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(140, 80),
        &offsets,
    );
    let target = node_by_id(&tree, "target");
    let oversized = node_by_id(&tree, "oversized");
    let fixed = node_by_id(&tree, "fixed");

    assert_eq!(target.border_box, Rect::new(0.0, 0.0, 20.0, 20.0));
    assert_eq!(tree.hit_test(Point::new(5.0, 5.0)), Some(target.id));
    assert_ne!(tree.hit_test(Point::new(5.0, 35.0)), Some(target.id));
    assert_eq!(oversized.border_box, Rect::new(40.0, -75.0, 20.0, 200.0));
    assert_eq!(tree.hit_test(Point::new(45.0, 5.0)), Some(oversized.id));
    assert_ne!(tree.hit_test(Point::new(45.0, 55.0)), Some(oversized.id));
    assert_eq!(fixed.border_box, Rect::new(80.0, 10.0, 20.0, 20.0));
    assert_eq!(fixed.clip_rect, Rect::new(0.0, 0.0, 140.0, 80.0));
    assert_eq!(tree.hit_test(Point::new(85.0, 15.0)), Some(fixed.id));
    assert_eq!(tree.hit_test(Point::new(f32::NAN, 10.0)), None);
    assert_eq!(tree.hit_test(Point::new(f32::INFINITY, 10.0)), None);
}
