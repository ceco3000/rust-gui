use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    build_display_list, compute_layout, style, view, Length, Selector, SelectorPart, Style,
    StyleRule, StyleSheet, Tag, ViewNode,
};

fn node_clip(node: &rgui_lang::LayoutNode) -> Option<Clip> {
    Some(Clip::from_polygon(
        node.clip_rect,
        node.clip_polygon.clone(),
    ))
}

fn command_matches_node(command: &DrawCommand, node: &rgui_lang::LayoutNode) -> bool {
    let clip = node_clip(node);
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

fn rule(parts: Vec<SelectorPart>, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![parts],
        },
        style,
    }
}

fn clip_of(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip.clone(),
        DrawCommand::StrokeRect(stroke) => stroke.clip.clone(),
    }
}

#[test]
fn build_display_list_matches_compute_layout_then_display_list() {
    let sheet = style! { "
        .root { padding: 16px; background-color: #0f172a; }
        .panel { height: 168px; padding: 16px; gap: 12px; background-color: #111827; }
        .value { height: 24px; background-color: #e5e7eb; }
        .action { width: 180px; height: 44px; background-color: #2563eb; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel class="panel">
                <Label class="value" label="Count: 0" />
                <Button class="action" label="Increment" />
            </Panel>
        </Column>
    };
    let target = RenderTarget::new(320, 200);

    let explicit = compute_layout(&view_node, &sheet, target).display_list();
    let compatible = build_display_list(&view_node, &sheet, target);
    assert_eq!(compatible, explicit);

    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);
    assert_eq!(explicit.commands.len(), 4);
    assert!(explicit
        .commands
        .iter()
        .all(|command| clip_of(command) == Some(Clip::new(viewport))));
}

#[test]
fn partially_visible_node_keeps_full_geometry_and_offscreen_node_is_not_drawn() {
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
    let viewport = Rect::new(0.0, 0.0, 100.0, 100.0);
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

    assert!(partial.visible);
    assert_eq!(partial.border_box, Rect::new(90.0, 0.0, 20.0, 20.0));
    assert_eq!(partial.clip_rect, viewport);
    assert!(!offscreen.visible);
    assert_eq!(offscreen.border_box, Rect::new(110.0, 0.0, 20.0, 20.0));
    assert_eq!(offscreen.clip_rect, viewport);

    let list = tree.display_list();
    assert_eq!(list.target, RenderTarget::new(100, 100));
    assert_eq!(list.commands.len(), 1);
    match &list.commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.rect, partial.local_border_box);
            assert_eq!(fill.affine, partial.local_to_final);
            assert_eq!(fill.color, Color::rgb(255, 0, 0));
            assert_eq!(fill.clip, node_clip(partial));
        }
        DrawCommand::StrokeRect(_) => panic!("expected fill command"),
    }
}

use rgui_lang::{AlignItems, JustifyContent, LayoutNode, LayoutTree};

fn approx_eq(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= 1e-3
}

fn assert_rect_approx(actual: Rect, expected: Rect) {
    assert!(
        approx_eq(actual.x, expected.x)
            && approx_eq(actual.y, expected.y)
            && approx_eq(actual.width, expected.width)
            && approx_eq(actual.height, expected.height),
        "expected {expected:?}, got {actual:?}"
    );
}

fn child_rects(tree: &LayoutTree) -> Vec<Rect> {
    tree.children(tree.root())
        .unwrap()
        .iter()
        .map(|id| tree.node(*id).unwrap().border_box)
        .collect()
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn justified_row(
    justify: JustifyContent,
    child_count: usize,
    width: f32,
    gap: f32,
    child_width: f32,
) -> LayoutTree {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                width: Some(Length::Px(width)),
                height: Some(Length::Px(100.0)),
                gap: Some(Length::Px(gap)),
                justify_content: Some(justify),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Tag(Tag::Label)],
            Style {
                width: Some(Length::Px(child_width)),
                height: Some(Length::Px(10.0)),
                ..Style::default()
            },
        ),
    ]);
    let children: Vec<ViewNode<()>> = (0..child_count)
        .map(|_| ViewNode::new(Tag::Label))
        .collect();
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(children);
    compute_layout(&view_node, &sheet, RenderTarget::new(width as u32, 100))
}

fn aligned_row(align: AlignItems) -> LayoutTree {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                align_items: Some(align),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Tag(Tag::Label)],
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(40.0)),
                margin: Some(10.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(ViewNode::new(Tag::Label));
    compute_layout(&view_node, &sheet, RenderTarget::new(300, 200))
}

#[test]
fn flex_basis_precedes_explicit_and_falls_back_to_intrinsic_main_size() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; align-items: flex-start; }
        .basis { width: 100px; height: 20px; flex-basis: 60px; }
        .auto { width: 40px; height: 20px; flex-basis: auto; }
        .intrinsic { padding: 6px; height: 10px; flex-basis: auto; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("basis"),
        ViewNode::new(Tag::Label).class_str("auto"),
        ViewNode::new(Tag::Label).class_str("intrinsic"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 60.0, 20.0));
    assert_rect_approx(rects[1], Rect::new(60.0, 0.0, 40.0, 20.0));
    assert_rect_approx(rects[2], Rect::new(100.0, 0.0, 12.0, 10.0));
}

#[test]
fn flex_grow_shares_positive_free_space_by_weight_after_gap_and_margins() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; gap: 20px; align-items: flex-start; }
        .a { width: 80px; height: 20px; margin: 10px; flex-grow: 1; }
        .b { width: 80px; height: 20px; margin: 10px; flex-grow: 2; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("a"),
        ViewNode::new(Tag::Label).class_str("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(10.0, 10.0, 80.0 + 80.0 / 3.0, 20.0));
    assert_rect_approx(
        rects[1],
        Rect::new(
            10.0 + 80.0 + 80.0 / 3.0 + 20.0 + 20.0,
            10.0,
            80.0 + 160.0 / 3.0,
            20.0,
        ),
    );
}

#[test]
fn flex_grow_freezes_at_max_and_redistributes_remaining_space() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; align-items: flex-start; }
        .a { width: 100px; height: 20px; max-width: 120px; flex-grow: 1; }
        .b { width: 100px; height: 20px; flex-grow: 1; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("a"),
        ViewNode::new(Tag::Label).class_str("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 120.0, 20.0));
    assert_rect_approx(rects[1], Rect::new(120.0, 0.0, 180.0, 20.0));
}

#[test]
fn flex_grow_with_zero_weights_keeps_initial_sizes() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(100.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Tag(Tag::Label)],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row)
        .extend_child(vec![ViewNode::new(Tag::Label), ViewNode::new(Tag::Label)]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 100.0, 20.0));
    assert_rect_approx(rects[1], Rect::new(100.0, 0.0, 100.0, 20.0));
}

#[test]
fn flex_shrink_uses_scaled_weights_and_freezes_at_min() {
    let sheet = style! { "
        .root { width: 140px; height: 100px; align-items: flex-start; }
        .a { width: 120px; height: 20px; min-width: 100px; flex-shrink: 1; }
        .b { width: 80px; height: 20px; flex-shrink: 2; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("a"),
        ViewNode::new(Tag::Label).class_str("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(140, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 100.0, 20.0));
    assert_rect_approx(rects[1], Rect::new(100.0, 0.0, 40.0, 20.0));
}

#[test]
fn flex_shrink_defaults_to_zero_and_allows_finite_overflow() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .a { width: 80px; height: 20px; flex-shrink: 1; }
        .b { width: 80px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("a"),
        ViewNode::new(Tag::Label).class_str("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 20.0, 20.0));
    assert_rect_approx(rects[1], Rect::new(20.0, 0.0, 80.0, 20.0));

    let default_sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .item { width: 80px; height: 20px; }
    " };
    let default_view: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("item"),
        ViewNode::new(Tag::Label).class_str("item"),
    ]);
    let default_tree = compute_layout(&default_view, &default_sheet, RenderTarget::new(300, 100));
    let default_rects = child_rects(&default_tree);
    assert_rect_approx(default_rects[0], Rect::new(0.0, 0.0, 80.0, 20.0));
    assert_rect_approx(default_rects[1], Rect::new(80.0, 0.0, 80.0, 20.0));
}

#[test]
fn flex_shrink_preserves_overflow_when_all_items_hit_minimums() {
    let sheet = style! { "
        .root { width: 50px; height: 100px; align-items: flex-start; }
        .a { width: 80px; height: 20px; min-width: 80px; flex-shrink: 1; }
        .b { width: 80px; height: 20px; flex-shrink: 1; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("a"),
        ViewNode::new(Tag::Label).class_str("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    for rect in child_rects(&tree) {
        assert!(rect.x.is_finite() && rect.y.is_finite());
        assert!(rect.width.is_finite() && rect.width >= 0.0);
        assert!(rect.height.is_finite() && rect.height >= 0.0);
    }
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 80.0, 20.0));
    let second = tree
        .node(tree.children(tree.root()).unwrap()[1])
        .expect("second child");
    assert_rect_approx(second.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect_approx(second.local_border_box, Rect::new(0.0, 0.0, 0.0, 20.0));
    assert_eq!(
        second.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(80.0, 0.0))
    );
}

#[test]
fn non_finite_and_negative_flex_weights_normalize_to_zero() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(100.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("a".to_owned())],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                flex_grow: Some(f32::NAN),
                flex_shrink: Some(f32::INFINITY),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("b".to_owned())],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                flex_grow: Some(-5.0),
                flex_shrink: Some(f32::NEG_INFINITY),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("c".to_owned())],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                flex_grow: Some(f32::INFINITY),
                flex_shrink: Some(f32::NAN),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Label).id("a"),
        ViewNode::new(Tag::Label).id("b"),
        ViewNode::new(Tag::Label).id("c"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(0.0, 0.0, 100.0, 20.0));
    assert_rect_approx(rects[1], Rect::new(100.0, 0.0, 100.0, 20.0));
    assert_rect_approx(rects[2], Rect::new(200.0, 0.0, 100.0, 20.0));
}

#[test]
fn extreme_finite_flex_weights_stay_finite() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Row)],
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(100.0)),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("a".to_owned())],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                flex_grow: Some(f32::MAX),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Id("b".to_owned())],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(20.0)),
                flex_grow: Some(1.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(vec![
        ViewNode::new(Tag::Label).id("a"),
        ViewNode::new(Tag::Label).id("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    let rects = child_rects(&tree);
    for rect in &rects {
        assert!(rect.x.is_finite() && rect.y.is_finite());
        assert!(rect.width.is_finite() && rect.width >= 0.0);
        assert!(rect.height.is_finite() && rect.height >= 0.0);
    }
    assert!(approx_eq(rects[0].width + rects[1].width, 300.0));
}

#[test]
fn justify_content_six_modes_share_positive_free_space() {
    let cases = [
        (JustifyContent::FlexStart, [0.0, 60.0, 120.0]),
        (JustifyContent::FlexEnd, [130.0, 190.0, 250.0]),
        (JustifyContent::Center, [65.0, 125.0, 185.0]),
        (JustifyContent::SpaceBetween, [0.0, 125.0, 250.0]),
        (
            JustifyContent::SpaceAround,
            [130.0 / 6.0, 125.0, 250.0 - 130.0 / 6.0],
        ),
        (JustifyContent::SpaceEvenly, [32.5, 125.0, 217.5]),
    ];
    for (justify, expected_xs) in cases {
        let tree = justified_row(justify, 3, 300.0, 10.0, 50.0);
        let rects = child_rects(&tree);
        assert_eq!(rects.len(), 3);
        for (rect, expected_x) in rects.iter().zip(expected_xs) {
            assert_rect_approx(*rect, Rect::new(expected_x, 0.0, 50.0, 10.0));
        }
    }
}

#[test]
fn justify_content_non_positive_free_space_falls_back() {
    let cases = [
        (JustifyContent::FlexStart, [-0.0, 70.0]),
        (JustifyContent::FlexEnd, [-40.0, 30.0]),
        (JustifyContent::Center, [-20.0, 50.0]),
        (JustifyContent::SpaceBetween, [0.0, 70.0]),
        (JustifyContent::SpaceAround, [-20.0, 50.0]),
        (JustifyContent::SpaceEvenly, [-20.0, 50.0]),
    ];
    for (justify, expected_xs) in cases {
        let tree = justified_row(justify, 2, 100.0, 0.0, 70.0);
        let rects = child_rects(&tree);
        for (rect, expected_x) in rects.iter().zip(expected_xs) {
            assert_rect_approx(*rect, Rect::new(expected_x, 0.0, 70.0, 10.0));
        }
        assert!(rects.iter().all(|rect| rect.x.is_finite()));
    }
}

#[test]
fn justify_content_zero_and_single_child_degeneracies() {
    let empty = justified_row(JustifyContent::SpaceBetween, 0, 300.0, 10.0, 50.0);
    assert!(empty.children(empty.root()).unwrap().is_empty());

    let single_cases = [
        (JustifyContent::FlexStart, 0.0),
        (JustifyContent::FlexEnd, 250.0),
        (JustifyContent::Center, 125.0),
        (JustifyContent::SpaceBetween, 0.0),
        (JustifyContent::SpaceAround, 125.0),
        (JustifyContent::SpaceEvenly, 125.0),
    ];
    for (justify, expected_x) in single_cases {
        let tree = justified_row(justify, 1, 300.0, 10.0, 50.0);
        let rects = child_rects(&tree);
        assert_rect_approx(rects[0], Rect::new(expected_x, 0.0, 50.0, 10.0));
    }

    let exact = justified_row(JustifyContent::Center, 1, 50.0, 10.0, 50.0);
    assert_rect_approx(child_rects(&exact)[0], Rect::new(0.0, 0.0, 50.0, 10.0));
}

#[test]
fn align_items_stretch_clamps_at_max_and_does_not_stretch_explicit_cross_size() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; align-items: stretch; }
        .auto { width: 50px; margin: 10px; max-height: 60px; }
        .explicit { width: 50px; height: 40px; margin: 10px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).class_str("auto"),
        ViewNode::new(Tag::Label).class_str("explicit"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(10.0, 10.0, 50.0, 60.0));
    assert_rect_approx(rects[1], Rect::new(80.0, 10.0, 50.0, 40.0));
}

#[test]
fn align_items_non_stretch_modes_position_outer_box_with_margin() {
    let cases = [
        (AlignItems::FlexStart, 10.0),
        (AlignItems::FlexEnd, 150.0),
        (AlignItems::Center, 80.0),
    ];
    for (align, expected_y) in cases {
        let tree = aligned_row(align);
        let rects = child_rects(&tree);
        assert_rect_approx(rects[0], Rect::new(10.0, expected_y, 50.0, 40.0));
    }
}

#[test]
fn align_items_center_overflow_keeps_finite_negative_coordinate() {
    let sheet = style! { "
        .root { width: 100px; height: 200px; align-items: center; }
        .wide { width: 160px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Label).class_str("wide"));
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(-30.0, 0.0, 160.0, 20.0));
    let child = tree.node(tree.children(tree.root()).unwrap()[0]).unwrap();
    assert_eq!(child.clip_rect, Rect::new(0.0, 0.0, 300.0, 200.0));
    assert!(child.visible);
}

#[test]
fn column_layout_maps_main_and_cross_axes_symmetrically() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; gap: 10px; justify-content: center; align-items: flex-end; }
        .a { width: 40px; height: 50px; }
        .b { width: 60px; height: 70px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column)
        .class_str("root")
        .extend_child(vec![
            ViewNode::new(Tag::Label).class_str("a"),
            ViewNode::new(Tag::Label).class_str("b"),
        ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let rects = child_rects(&tree);
    assert_rect_approx(rects[0], Rect::new(260.0, 35.0, 40.0, 50.0));
    assert_rect_approx(rects[1], Rect::new(240.0, 95.0, 60.0, 70.0));
}

#[test]
fn column_flex_basis_applies_to_height_not_width() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .item { width: 20px; height: 100px; flex-basis: 30px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Column)
        .class_str("root")
        .extend_child(ViewNode::new(Tag::Label).class_str("item"));
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    assert_rect_approx(child_rects(&tree)[0], Rect::new(0.0, 0.0, 20.0, 30.0));
}

#[test]
fn constrained_flex_geometry_drives_display_list_and_hit_testing() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; padding: 10px; gap: 20px; align-items: flex-start; background-color: #111111; }
        .a { width: 80px; height: 20px; margin: 10px; flex-grow: 1; background-color: #ff0000; }
        .b { width: 80px; height: 20px; margin: 10px; flex-grow: 1; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Label).id("a").class_str("a"),
        ViewNode::new(Tag::Label).id("b").class_str("b"),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let a = node_by_id(&tree, "a");
    let b = node_by_id(&tree, "b");
    assert_rect_approx(a.border_box, Rect::new(20.0, 20.0, 110.0, 20.0));
    assert_rect_approx(b.border_box, Rect::new(170.0, 20.0, 110.0, 20.0));

    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);
    let list = tree.display_list();
    let fills: Vec<_> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(fills.len(), 3);
    for (fill, node) in fills
        .iter()
        .filter(|fill| fill.color == Color::rgb(255, 0, 0) || fill.color == Color::rgb(0, 0, 255))
        .zip([a, b])
    {
        assert_eq!(fill.rect, node.local_border_box);
        assert_eq!(fill.affine, node.local_to_final);
        assert_eq!(fill.clip, node_clip(node));
        assert_eq!(node.clip_rect, viewport);
    }

    let a_center = Point::new(
        a.border_box.x + a.border_box.width / 2.0,
        a.border_box.y + a.border_box.height / 2.0,
    );
    let b_center = Point::new(
        b.border_box.x + b.border_box.width / 2.0,
        b.border_box.y + b.border_box.height / 2.0,
    );
    assert_eq!(tree.hit_test(a_center), Some(a.id));
    assert_eq!(tree.hit_test(b_center), Some(b.id));
}

#[test]
fn overflowing_child_is_not_clipped_by_parent_for_draw_or_hit() {
    let sheet = StyleSheet::new(vec![
        rule(
            vec![SelectorPart::Tag(Tag::Column)],
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(100.0)),
                align_items: Some(AlignItems::Center),
                ..Style::default()
            },
        ),
        rule(
            vec![SelectorPart::Tag(Tag::Label)],
            Style {
                width: Some(Length::Px(160.0)),
                height: Some(Length::Px(20.0)),
                background_color: Some(Color::rgb(255, 0, 0)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> =
        ViewNode::new(Tag::Column).extend_child(ViewNode::new(Tag::Label));
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let child_id = tree.children(tree.root()).unwrap()[0];
    let child = tree.node(child_id).unwrap();
    assert_rect_approx(child.border_box, Rect::new(-30.0, 0.0, 160.0, 20.0));

    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if command_matches_node(command, child) => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.clip, node_clip(child));
    assert_eq!(tree.hit_test(Point::new(110.0, 10.0)), Some(child_id));
}
