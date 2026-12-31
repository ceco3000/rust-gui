use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, AlignItems, Inset, LayoutNode,
    LayoutTree, Length, Overflow, Position, ScrollOffset, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, ViewNode, ZIndex,
};

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn ordered_ids(tree: &LayoutTree) -> Vec<&str> {
    let mut nodes: Vec<&LayoutNode> = tree.nodes().iter().collect();
    nodes.sort_by_key(|node| node.stacking_order);
    nodes
        .into_iter()
        .map(|node| {
            if node.parent.is_none() {
                "<root>"
            } else {
                node.source_id.as_deref().unwrap_or("<unnamed>")
            }
        })
        .collect()
}

fn command_matches_node(command: &DrawCommand, node: &LayoutNode) -> bool {
    let clip = Some(Clip::from_polygon(
        node.clip_rect,
        node.clip_polygon.clone(),
    ));
    match command {
        DrawCommand::FillRect(fill) => {
            fill.rect == node.local_border_box
                && fill.affine == node.local_to_final
                && fill.clip == clip
        }
        DrawCommand::StrokeRect(stroke) => {
            stroke.rect == node.local_border_box
                && stroke.affine == node.local_to_final
                && stroke.clip == clip
        }
    }
}

#[test]
fn fixed_subtree_isolates_ancestor_relative_offset_and_nested_fixed_reanchors_viewport() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .anchor { position: relative; left: 30px; top: 20px; width: 250px; height: 150px; flex-shrink: 0; align-items: flex-start; }
        .fixed_main { position: fixed; left: 40px; top: 30px; width: 120px; height: 100px; align-items: flex-start; }
        .inside_relative { position: relative; left: 7px; top: 5px; width: 30px; height: 20px; flex-shrink: 0; }
        .mid_relative { position: relative; left: 15px; top: 10px; width: 20px; height: 20px; flex-shrink: 0; align-items: flex-start; }
        .nested_fixed { position: fixed; left: 200px; top: 60px; width: 50px; height: 30px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="anchor">
                <Row id="fixed_main" class="fixed_main">
                    <Panel id="inside_relative" class="inside_relative" />
                    <Row id="mid_relative" class="mid_relative">
                        <Panel id="nested_fixed" class="nested_fixed" />
                    </Row>
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let fixed_main = node_by_id(&tree, "fixed_main");
    let inside_relative = node_by_id(&tree, "inside_relative");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_point(fixed_main.relative_offset, Point::new(0.0, 0.0));
    assert_rect(fixed_main.border_box, Rect::new(40.0, 30.0, 120.0, 100.0));
    assert_rect(fixed_main.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_point(inside_relative.relative_offset, Point::new(7.0, 5.0));
    assert_rect(
        inside_relative.border_box,
        Rect::new(47.0, 35.0, 30.0, 20.0),
    );
    assert_point(nested_fixed.relative_offset, Point::new(0.0, 0.0));
    assert_rect(nested_fixed.border_box, Rect::new(200.0, 60.0, 50.0, 30.0));
    assert_rect(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_geometry_safe(&tree);
}

#[test]
fn hidden_ancestors_skip_fixed_subtrees_while_fixed_overflow_clips_only_non_fixed_descendants() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .hidden_ancestor { width: 60px; height: 60px; overflow: hidden; flex-shrink: 0; align-items: flex-start; }
        .fixed_escape { position: fixed; left: 10px; top: 10px; width: 100px; height: 80px; overflow: hidden; align-items: flex-start; }
        .flow_overflow { width: 120px; height: 20px; flex-shrink: 0; }
        .absolute_overflow { position: absolute; left: 110px; top: 30px; width: 30px; height: 20px; }
        .nested_fixed { position: fixed; left: 70px; top: 50px; width: 60px; height: 40px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="hidden_ancestor">
                <Row id="fixed_escape" class="fixed_escape">
                    <Panel id="flow_overflow" class="flow_overflow" />
                    <Panel id="absolute_overflow" class="absolute_overflow" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let fixed_escape = node_by_id(&tree, "fixed_escape");
    let flow_overflow = node_by_id(&tree, "flow_overflow");
    let absolute_overflow = node_by_id(&tree, "absolute_overflow");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_rect(fixed_escape.border_box, Rect::new(10.0, 10.0, 100.0, 80.0));
    assert_rect(fixed_escape.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(fixed_escape.visible);
    assert_rect(flow_overflow.border_box, Rect::new(10.0, 10.0, 120.0, 20.0));
    assert_rect(flow_overflow.clip_rect, fixed_escape.border_box);
    assert!(flow_overflow.visible);
    assert_rect(
        absolute_overflow.border_box,
        Rect::new(120.0, 40.0, 30.0, 20.0),
    );
    assert_rect(absolute_overflow.clip_rect, fixed_escape.border_box);
    assert!(!absolute_overflow.visible);
    assert_rect(nested_fixed.border_box, Rect::new(70.0, 50.0, 60.0, 40.0));
    assert_rect(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(nested_fixed.visible);
    assert_eq!(
        tree.hit_test(Point::new(100.0, 75.0)),
        Some(nested_fixed.id)
    );
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_display_list_and_hit_test_share_final_geometry_clip_visibility_and_order() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .target { position: fixed; left: 120px; top: 50px; width: 60px; height: 30px; background-color: #00ff00; border-width: 2px; border-color: #ffffff; }
        .offscreen { position: fixed; left: 400px; top: 20px; width: 60px; height: 30px; background-color: #ff0000; }
        .offscreen_negative { position: fixed; left: -100px; top: 20px; width: 60px; height: 30px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="target" class="target" />
            <Panel id="offscreen" class="offscreen" />
            <Panel id="offscreen_negative" class="offscreen_negative" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let target = node_by_id(&tree, "target");
    let offscreen = node_by_id(&tree, "offscreen");
    let offscreen_negative = node_by_id(&tree, "offscreen_negative");
    assert!(target.visible);
    assert!(!offscreen.visible);
    assert!(!offscreen_negative.visible);
    assert_rect(offscreen.border_box, Rect::new(400.0, 20.0, 60.0, 30.0));
    assert_rect(
        offscreen_negative.border_box,
        Rect::new(-100.0, 20.0, 60.0, 30.0),
    );
    assert_rect(offscreen.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_rect(
        offscreen_negative.clip_rect,
        Rect::new(0.0, 0.0, 320.0, 200.0),
    );
    assert_eq!(tree.hit_test(Point::new(150.0, 65.0)), Some(target.id));
    assert_ne!(tree.hit_test(Point::new(100.0, 120.0)), Some(target.id));

    let list = tree.display_list();
    let target_commands: Vec<_> = list
        .commands
        .iter()
        .filter(|command| command_matches_node(command, target))
        .collect();
    assert_eq!(target_commands.len(), 2);
    assert!(target_commands
        .iter()
        .any(|command| matches!(command, DrawCommand::FillRect(_))));
    assert!(target_commands
        .iter()
        .any(|command| matches!(command, DrawCommand::StrokeRect(_))));
    for hidden in [offscreen, offscreen_negative] {
        assert!(!list
            .commands
            .iter()
            .any(|command| command_matches_node(command, hidden)));
    }
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_position_does_not_create_stacking_context_and_preserves_z_order() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .normal { width: 50px; height: 50px; flex-shrink: 0; background-color: #111111; }
        .negative { position: fixed; left: 20px; top: 20px; width: 80px; height: 80px; z-index: -1; background-color: #0000ff; }
        .auto_fixed { position: fixed; left: 25px; top: 25px; width: 80px; height: 80px; background-color: #00ff00; }
        .positive_a { position: fixed; left: 30px; top: 30px; width: 70px; height: 70px; z-index: 2; background-color: #ff0000; }
        .positive_b { position: fixed; left: 50px; top: 50px; width: 30px; height: 30px; z-index: 2; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="normal" class="normal" />
            <Panel id="negative" class="negative" />
            <Panel id="auto_fixed" class="auto_fixed" />
            <Panel id="normal_second" class="normal" />
            <Panel id="positive_a" class="positive_a" />
            <Panel id="positive_b" class="positive_b" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let auto_fixed = node_by_id(&tree, "auto_fixed");
    let positive_a = node_by_id(&tree, "positive_a");
    let positive_b = node_by_id(&tree, "positive_b");

    assert!(!auto_fixed.stacking_context);
    assert_eq!(auto_fixed.z_index, ZIndex::Auto);
    assert!(positive_a.stacking_context);
    assert_eq!(positive_a.z_index, ZIndex::Integer(2));
    assert_eq!(
        ordered_ids(&tree),
        vec![
            "<root>",
            "negative",
            "normal",
            "auto_fixed",
            "normal_second",
            "positive_a",
            "positive_b",
        ]
    );
    assert_eq!(tree.hit_test(Point::new(60.0, 60.0)), Some(positive_b.id));
    assert_eq!(tree.hit_test(Point::new(35.0, 35.0)), Some(positive_a.id));

    let list = tree.display_list();
    let command_position = |node: &LayoutNode| {
        list.commands
            .iter()
            .position(|command| command_matches_node(command, node))
            .unwrap()
    };
    assert!(command_position(node_by_id(&tree, "negative")) < command_position(auto_fixed));
    assert!(command_position(auto_fixed) < command_position(positive_a));
    assert!(command_position(positive_a) < command_position(positive_b));
    assert_geometry_safe(&tree);
}

#[test]
fn non_finite_fixed_insets_remain_specified_zero_values_during_axis_solving() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "stretch",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Px(f32::NAN)),
                right: Some(Inset::Px(30.0)),
                top: Some(Inset::Percent(f32::NEG_INFINITY)),
                bottom: Some(Inset::Percent(20.0)),
                ..Style::default()
            },
        ),
        class_rule(
            "explicit",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Percent(f32::NAN)),
                right: Some(Inset::Auto),
                top: Some(Inset::Px(f32::INFINITY)),
                bottom: Some(Inset::Auto),
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="stretch" class="stretch" />
            <Panel id="explicit" class="explicit" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "stretch").border_box,
        Rect::new(0.0, 0.0, 290.0, 160.0),
    );
    assert_rect(
        node_by_id(&tree, "explicit").border_box,
        Rect::new(0.0, 0.0, 50.0, 30.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn extreme_fixed_geometry_and_zero_viewport_are_finite_clamped_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "extreme",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Px(-f32::MAX)),
                right: Some(Inset::Percent(f32::MAX)),
                top: Some(Inset::Px(f32::MAX)),
                bottom: Some(Inset::Percent(-f32::MAX)),
                width: Some(Length::Px(f32::MAX)),
                height: Some(Length::Px(f32::MAX)),
                margin: Some(f32::MAX),
                padding: Some(f32::MAX),
                overflow: Some(Overflow::Hidden),
                ..Style::default()
            },
        ),
        class_rule(
            "nested",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Percent(f32::MAX)),
                right: Some(Inset::Px(-f32::MAX)),
                top: Some(Inset::Px(-f32::MAX)),
                bottom: Some(Inset::Percent(f32::MAX)),
                width: Some(Length::Px(-f32::MAX)),
                height: Some(Length::Px(f32::MAX)),
                margin: Some(-f32::MAX),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="extreme" class="extreme"><Panel id="nested" class="nested" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(tree, repeated);
    assert!(!node_by_id(&tree, "extreme").visible);
    assert!(!node_by_id(&tree, "nested").visible);
    assert_geometry_safe(&tree);

    let zero_tree = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    let zero_repeated = compute_layout(&view_node, &sheet, RenderTarget::new(0, 0));
    assert_eq!(zero_tree, zero_repeated);
    assert_geometry_safe(&zero_tree);
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_point(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3 && (actual.y - expected.y).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for value in [
            node.relative_offset.x,
            node.relative_offset.y,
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
        ] {
            assert!(value.is_finite(), "non-finite geometry value {value:?}");
        }
        assert!(node.border_box.width >= 0.0 && node.border_box.height >= 0.0);
        assert!(node.content_box.width >= 0.0 && node.content_box.height >= 0.0);
        assert!(node.clip_rect.width >= 0.0 && node.clip_rect.height >= 0.0);
        if node.border_polygon.area() > 0.0 && node.content_polygon.area() > 0.0 {
            assert!(node.content_box.x >= node.border_box.x - 1e-3);
            assert!(node.content_box.y >= node.border_box.y - 1e-3);
            assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
            assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
        }
    }
}

fn fixed_layout_with_ancestor(ancestor: Position) -> LayoutTree {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(320.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "anchor",
            Style {
                position: Some(ancestor),
                left: Some(Inset::Px(30.0)),
                top: Some(Inset::Px(20.0)),
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(50.0)),
                padding: Some(10.0),
                ..Style::default()
            },
        ),
        class_rule(
            "target",
            Style {
                position: Some(Position::Fixed),
                left: Some(Inset::Percent(10.0)),
                top: Some(Inset::Percent(25.0)),
                width: Some(Length::Percent(50.0)),
                height: Some(Length::Px(20.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row class="anchor"><Panel id="target" class="target" /></Row></Row>
    };
    compute_layout(&view_node, &sheet, RenderTarget::new(320, 200))
}

#[test]
fn fixed_node_always_uses_viewport_for_every_ancestor_position() {
    for ancestor in [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Fixed,
    ] {
        let tree = fixed_layout_with_ancestor(ancestor);
        let target = node_by_id(&tree, "target");
        assert_eq!(target.position, Position::Fixed);
        assert_point(target.relative_offset, Point::new(0.0, 0.0));
        assert_rect(target.border_box, Rect::new(32.0, 50.0, 160.0, 20.0));
        assert_geometry_safe(&tree);
    }
}

#[test]
fn fixed_root_and_zero_viewport_percentages_stay_finite() {
    let sheet = style! { "
        .root { position: fixed; left: 12px; top: 8px; width: 50%; height: 25%; }
        .child { width: 40px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="child" class="child" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.position, Position::Fixed);
    assert_point(root.relative_offset, Point::new(0.0, 0.0));
    assert_rect(root.border_box, Rect::new(12.0, 8.0, 160.0, 50.0));
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(12.0, 8.0, 40.0, 10.0),
    );

    let zero_sheet = style! { "
        .root { position: fixed; left: 50%; top: 50%; width: 50%; height: 50%; padding: 10px; }
    " };
    let zero_view: ViewNode<()> = view! { <Row class="root" /> };
    let zero_tree = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(0, 0));
    assert_rect(
        zero_tree.node(zero_tree.root()).unwrap().border_box,
        Rect::new(0.0, 0.0, 0.0, 0.0),
    );
    assert_geometry_safe(&zero_tree);
}

#[test]
fn single_axis_zero_viewport_preserves_non_zero_axis_for_fixed_percentages() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .fixed { position: fixed; left: 10%; top: 25%; width: 50%; height: 50%; background-color: #ffffff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="fixed" class="fixed" /></Row>
    };

    let wide = compute_layout(&view_node, &sheet, RenderTarget::new(320, 0));
    let wide_fixed = node_by_id(&wide, "fixed");
    assert_rect(wide_fixed.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect(wide_fixed.local_border_box, Rect::new(0.0, 0.0, 160.0, 0.0));
    assert_eq!(
        wide_fixed.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(32.0, 0.0))
    );
    assert_rect(wide_fixed.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!wide_fixed.visible);
    assert!(wide.display_list().commands.is_empty());
    assert_eq!(wide.hit_test(Point::new(32.0, 0.0)), None);
    assert_geometry_safe(&wide);

    let tall = compute_layout(&view_node, &sheet, RenderTarget::new(0, 200));
    let tall_fixed = node_by_id(&tall, "fixed");
    assert_rect(tall_fixed.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect(tall_fixed.local_border_box, Rect::new(0.0, 0.0, 0.0, 100.0));
    assert_eq!(
        tall_fixed.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(0.0, 50.0))
    );
    assert_rect(tall_fixed.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!tall_fixed.visible);
    assert!(tall.display_list().commands.is_empty());
    assert_eq!(tall.hit_test(Point::new(0.0, 50.0)), None);
    assert_geometry_safe(&tall);
}

#[test]
fn fixed_children_leave_flex_flow_and_keep_source_identity() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .auto_row { column-gap: 10px; align-items: flex-start; }
        .normal { width: 30px; height: 20px; flex-shrink: 0; }
        .fixed { position: fixed; left: 50px; top: 20px; width: 200px; height: 40px; flex-grow: 20; flex-shrink: 20; order: -100; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="auto_row" class="auto_row">
                <Panel id="first" class="normal" />
                <Panel id="fixed" class="fixed" />
                <Panel id="second" class="normal" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let parent = node_by_id(&tree, "auto_row");
    let first = node_by_id(&tree, "first");
    let fixed = node_by_id(&tree, "fixed");
    let second = node_by_id(&tree, "second");
    assert_rect(parent.border_box, Rect::new(0.0, 0.0, 70.0, 20.0));
    assert_rect(first.border_box, Rect::new(0.0, 0.0, 30.0, 20.0));
    assert_rect(second.border_box, Rect::new(40.0, 0.0, 30.0, 20.0));
    assert_rect(fixed.border_box, Rect::new(50.0, 20.0, 200.0, 40.0));
    assert_eq!(fixed.parent, Some(parent.id));
    assert_eq!(fixed.source_path, vec![0, 1]);
    assert_eq!(parent.children, vec![first.id, fixed.id, second.id]);
    let repeated = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_eq!(tree, repeated);
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_only_auto_parent_keeps_padding_and_ignores_fixed_children() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .auto_parent { padding: 7px; align-items: flex-start; }
        .fixed { position: fixed; width: 180px; height: 90px; margin: 11px; flex-grow: 5; order: -10; }
        .first { left: 25px; top: 15px; }
        .second { left: 40px; top: 30px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="auto_parent" class="auto_parent">
                <Panel id="first_fixed" class="fixed first" />
                <Panel id="second_fixed" class="fixed second" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let parent = node_by_id(&tree, "auto_parent");
    let first = node_by_id(&tree, "first_fixed");
    let second = node_by_id(&tree, "second_fixed");
    assert_rect(parent.border_box, Rect::new(0.0, 0.0, 14.0, 14.0));
    assert_rect(parent.content_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect(parent.local_content_box, Rect::new(7.0, 7.0, 0.0, 0.0));
    assert_eq!(parent.children, vec![first.id, second.id]);
    assert_rect(first.border_box, Rect::new(36.0, 26.0, 180.0, 90.0));
    assert_rect(second.border_box, Rect::new(51.0, 41.0, 180.0, 90.0));
    assert_eq!(first.parent, Some(parent.id));
    assert_eq!(second.parent, Some(parent.id));
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_percentage_min_max_constraints_reference_viewport_axes() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .min_width { position: fixed; left: 20px; right: 20px; top: 10px; bottom: 10px; min-width: 90%; }
        .max_height { position: fixed; left: 10px; top: 10px; width: 100px; height: 150px; max-height: 40%; }
        .min_height { position: fixed; left: 10px; bottom: 10px; width: 50px; height: 20px; min-height: 35%; }
        .max_width { position: fixed; right: 10px; top: 10px; width: 250px; height: 30px; max-width: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="min_width" class="min_width" />
            <Panel id="max_height" class="max_height" />
            <Panel id="min_height" class="min_height" />
            <Panel id="max_width" class="max_width" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "min_width").border_box,
        Rect::new(20.0, 10.0, 288.0, 180.0),
    );
    assert_rect(
        node_by_id(&tree, "max_height").border_box,
        Rect::new(10.0, 10.0, 100.0, 80.0),
    );
    assert_rect(
        node_by_id(&tree, "min_height").border_box,
        Rect::new(10.0, 120.0, 50.0, 70.0),
    );
    assert_rect(
        node_by_id(&tree, "max_width").border_box,
        Rect::new(150.0, 10.0, 160.0, 30.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_children_leave_column_flex_flow_without_affecting_grow_or_gap() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; flex-direction: column; align-items: flex-start; }
        .column_parent { width: 300px; height: 150px; flex-direction: column; row-gap: 10px; align-items: flex-start; flex-shrink: 0; }
        .normal { width: 30px; height: 20px; flex-grow: 1; flex-shrink: 0; }
        .fixed { position: fixed; left: 200px; top: 40px; width: 80px; height: 30px; flex-grow: 20; order: -100; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="column_parent" class="column_parent">
                <Panel id="first" class="normal" />
                <Panel id="fixed" class="fixed" />
                <Panel id="second" class="normal" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let parent = node_by_id(&tree, "column_parent");
    let first = node_by_id(&tree, "first");
    let fixed = node_by_id(&tree, "fixed");
    let second = node_by_id(&tree, "second");
    assert_rect(parent.border_box, Rect::new(0.0, 0.0, 300.0, 150.0));
    assert_rect(first.border_box, Rect::new(0.0, 0.0, 30.0, 70.0));
    assert_rect(second.border_box, Rect::new(0.0, 80.0, 30.0, 70.0));
    assert_rect(fixed.border_box, Rect::new(200.0, 40.0, 80.0, 30.0));
    assert_eq!(parent.children, vec![first.id, fixed.id, second.id]);
    assert_eq!(fixed.source_path, vec![0, 1]);
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_axis_solver_reuses_absolute_constraints_and_viewport_percentages() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .viewport_pct { position: fixed; left: 10%; top: 25%; width: 50%; height: 20px; }
        .stretch { position: fixed; left: 20px; right: 30px; top: 10px; bottom: 40px; min-width: 100px; max-width: 140px; min-height: 30px; max-height: 120px; padding: 8px; }
        .border_box { position: fixed; left: 5px; top: 5px; width: 50px; height: 25px; padding: 10px; box-sizing: border-box; }
        .content_box { position: fixed; left: 60px; top: 5px; width: 30px; height: 25px; padding: 10px; box-sizing: content-box; }
        .explicit_start { position: fixed; left: 10px; right: 20px; top: 15px; bottom: 25px; width: 40px; height: 30px; }
        .one_side { position: fixed; right: 10px; bottom: 20px; width: 30px; height: 40px; }
        .no_side { position: fixed; margin: 5px; width: 30px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="viewport_pct" class="viewport_pct" />
            <Panel id="stretch" class="stretch" />
            <Panel id="border_box" class="border_box" />
            <Panel id="content_box" class="content_box" />
            <Panel id="explicit_start" class="explicit_start" />
            <Panel id="one_side" class="one_side" />
            <Panel id="no_side" class="no_side" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&tree, "viewport_pct").border_box,
        Rect::new(32.0, 50.0, 160.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "stretch").border_box,
        Rect::new(20.0, 10.0, 140.0, 120.0),
    );
    let border_box = node_by_id(&tree, "border_box");
    assert_rect(border_box.border_box, Rect::new(5.0, 5.0, 50.0, 25.0));
    assert_rect(border_box.content_box, Rect::new(15.0, 15.0, 30.0, 5.0));
    let content_box = node_by_id(&tree, "content_box");
    assert_rect(content_box.border_box, Rect::new(60.0, 5.0, 50.0, 45.0));
    assert_rect(content_box.content_box, Rect::new(70.0, 15.0, 30.0, 25.0));
    assert_rect(
        node_by_id(&tree, "explicit_start").border_box,
        Rect::new(10.0, 15.0, 40.0, 30.0),
    );
    assert_rect(
        node_by_id(&tree, "one_side").border_box,
        Rect::new(280.0, 140.0, 30.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "no_side").border_box,
        Rect::new(5.0, 5.0, 30.0, 20.0),
    );
    for id in [
        "viewport_pct",
        "stretch",
        "border_box",
        "content_box",
        "explicit_start",
        "one_side",
        "no_side",
    ] {
        assert_point(node_by_id(&tree, id).relative_offset, Point::new(0.0, 0.0));
    }
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_content_box_is_absolute_containing_block_for_descendants() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .fixed_parent { position: fixed; left: 40px; top: 30px; width: 100px; height: 80px; padding: 10px; align-items: flex-start; }
        .flow_child { width: 20px; height: 10px; flex-shrink: 0; }
        .absolute_child { position: absolute; left: 20px; top: 15px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="fixed_parent" class="fixed_parent">
                <Panel id="flow_child" class="flow_child" />
                <Panel id="absolute_child" class="absolute_child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let parent = node_by_id(&tree, "fixed_parent");
    assert_rect(parent.border_box, Rect::new(40.0, 30.0, 100.0, 80.0));
    assert_rect(parent.content_box, Rect::new(50.0, 40.0, 80.0, 60.0));
    assert_rect(
        node_by_id(&tree, "flow_child").border_box,
        Rect::new(50.0, 40.0, 20.0, 10.0),
    );
    assert_rect(
        node_by_id(&tree, "absolute_child").border_box,
        Rect::new(70.0, 55.0, 10.0, 10.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_descendants_escape_outer_scroll_and_internal_scroll_stays_local() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .outer_scroll { width: 60px; height: 50px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .tall { width: 40px; height: 200px; flex-shrink: 0; }
        .fixed_box { position: fixed; left: 70px; top: 10px; width: 50px; height: 40px; overflow: auto; align-items: flex-start; flex-direction: column; }
        .fixed_child { width: 30px; height: 100px; flex-shrink: 0; }
        .nested_fixed { position: fixed; left: 85px; top: 30px; width: 10px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer_scroll" class="outer_scroll">
                <Panel id="tall" class="tall" />
                <Column id="fixed_box" class="fixed_box">
                    <Panel id="fixed_child" class="fixed_child" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Column>
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let outer_path = node_by_id(&base, "outer_scroll").source_path.clone();
    let fixed_path = node_by_id(&base, "fixed_box").source_path.clone();
    let offsets = BTreeMap::from([
        (outer_path, ScrollOffset { x: 0.0, y: 40.0 }),
        (fixed_path, ScrollOffset { x: 0.0, y: 25.0 }),
    ]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 100),
        &offsets,
    );

    assert_rect(
        node_by_id(&tree, "outer_scroll").border_box,
        Rect::new(0.0, 0.0, 60.0, 50.0),
    );
    assert_rect(
        node_by_id(&tree, "tall").border_box,
        Rect::new(0.0, -40.0, 40.0, 200.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_box").border_box,
        Rect::new(70.0, 10.0, 50.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_box").clip_rect,
        Rect::new(0.0, 0.0, 100.0, 100.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_child").border_box,
        Rect::new(70.0, -15.0, 30.0, 100.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_child").clip_rect,
        Rect::new(70.0, 10.0, 30.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "nested_fixed").border_box,
        Rect::new(85.0, 30.0, 10.0, 10.0),
    );
    assert_rect(
        node_by_id(&tree, "nested_fixed").clip_rect,
        Rect::new(0.0, 0.0, 100.0, 100.0),
    );
    assert_geometry_safe(&tree);
}
