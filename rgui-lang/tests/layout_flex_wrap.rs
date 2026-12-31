use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, style, view, AlignContent, AlignItems, FlexWrap, LayoutNode, LayoutTree,
    Length, Selector, SelectorPart, Style, StyleRule, StyleSheet, Tag, ViewNode,
};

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

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

#[test]
fn order_stably_reorders_visual_positions_without_reordering_tree_or_stacking() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; flex-wrap: nowrap; align-items: flex-start; }
        .a { width: 40px; height: 20px; order: 1; background-color: #111111; }
        .b { width: 50px; height: 20px; order: 0; background-color: #222222; }
        .c { width: 60px; height: 20px; order: 1; background-color: #333333; }
        .d { width: 30px; height: 20px; order: -1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    assert_rect_approx(
        node_by_id(&tree, "d").border_box,
        Rect::new(0.0, 0.0, 30.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(30.0, 0.0, 50.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(80.0, 0.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(120.0, 0.0, 60.0, 20.0),
    );

    let root = tree.root();
    let child_ids = tree.children(root).unwrap();
    assert_eq!(
        child_ids
            .iter()
            .map(|id| tree.node(*id).unwrap().source_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("a"), Some("b"), Some("c"), Some("d")]
    );
    assert_eq!(
        tree.nodes()
            .iter()
            .map(|node| node.source_path.clone())
            .collect::<Vec<_>>(),
        vec![vec![], vec![0], vec![1], vec![2], vec![3]]
    );
    assert_eq!(
        tree.nodes()
            .iter()
            .map(|node| node.stacking_order)
            .collect::<Vec<_>>(),
        (0..tree.nodes().len() as u32).collect::<Vec<_>>()
    );
}

#[test]
fn wrap_groups_by_initial_outer_main_size_and_exact_fit_stays_on_line() {
    let sheet = style! { "
        .root { width: 180px; height: 200px; gap: 10px; flex-wrap: wrap; align-items: flex-start; align-content: flex-start; }
        .a { width: 40px; height: 20px; }
        .b { width: 40px; height: 20px; }
        .c { width: 100px; height: 20px; }
        .d { width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(50.0, 0.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(0.0, 30.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "d").border_box,
        Rect::new(110.0, 30.0, 40.0, 20.0),
    );
}

#[test]
fn wrap_exact_fit_stays_on_line_and_one_pixel_over_wraps() {
    let exact_sheet = style! { "
        .root { width: 100px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 20px; }
        .b { width: 30px; height: 20px; }
    " };
    let overflow_sheet = style! { "
        .root { width: 100px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 20px; }
        .b { width: 31px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
        </Row>
    };

    let exact = compute_layout(&view_node, &exact_sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&exact, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&exact, "b").border_box,
        Rect::new(70.0, 0.0, 30.0, 20.0),
    );

    let overflow = compute_layout(&view_node, &overflow_sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&overflow, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&overflow, "b").border_box,
        Rect::new(0.0, 30.0, 31.0, 20.0),
    );
}

#[test]
fn oversized_items_in_zero_width_container_form_one_item_lines() {
    let sheet = style! { "
        .root { width: 0px; height: 200px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .item { width: 50px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(
        (0..3)
            .map(|_| ViewNode::new(Tag::Panel).class_str("item"))
            .collect::<Vec<_>>(),
    );
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
    let children = tree.children(tree.root()).unwrap();
    for (index, child_id) in children.iter().enumerate() {
        assert_rect_approx(
            tree.node(*child_id).unwrap().border_box,
            Rect::new(0.0, 30.0 * index as f32, 50.0, 20.0),
        );
    }
}

#[test]
fn each_line_solves_grow_shrink_and_justify_independently() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 40px; height: 20px; flex-grow: 1; }
        .b { width: 40px; height: 20px; flex-grow: 1; }
        .c { width: 100px; height: 20px; flex-grow: 1; }
        .d { width: 40px; height: 20px; flex-grow: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 85.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(95.0, 0.0, 85.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(0.0, 30.0, 130.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "d").border_box,
        Rect::new(140.0, 30.0, 40.0, 20.0),
    );
}

#[test]
fn each_line_applies_space_between_with_base_gap() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; justify-content: space-between; align-content: flex-start; align-items: flex-start; }
        .card { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(
        (0..4)
            .map(|_| ViewNode::new(Tag::Panel).class_str("card"))
            .collect::<Vec<_>>(),
    );
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    let children = tree.children(tree.root()).unwrap();
    assert_rect_approx(
        tree.node(children[0]).unwrap().border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        tree.node(children[1]).unwrap().border_box,
        Rect::new(120.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        tree.node(children[2]).unwrap().border_box,
        Rect::new(0.0, 30.0, 60.0, 20.0),
    );
    assert_rect_approx(
        tree.node(children[3]).unwrap().border_box,
        Rect::new(120.0, 30.0, 60.0, 20.0),
    );
}

#[test]
fn shrink_and_non_positive_free_space_are_per_line() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; gap: 10px; flex-wrap: wrap; justify-content: center; align-content: flex-start; align-items: flex-start; }
        .s1 { width: 130px; height: 20px; flex-shrink: 1; }
        .s2 { width: 150px; height: 20px; flex-shrink: 0; }
        .s3 { width: 40px; height: 20px; flex-shrink: 1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="s1" class="s1" />
            <Panel id="s2" class="s2" />
            <Panel id="s3" class="s3" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    assert_rect_approx(
        node_by_id(&tree, "s1").border_box,
        Rect::new(0.0, 0.0, 100.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "s2").border_box,
        Rect::new(-25.0, 30.0, 150.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "s3").border_box,
        Rect::new(30.0, 60.0, 40.0, 20.0),
    );
}

#[test]
fn align_content_distributes_two_lines_in_seven_modes() {
    let cases: [(AlignContent, f32); 7] = [
        (AlignContent::Stretch, 105.0),
        (AlignContent::FlexStart, 30.0),
        (AlignContent::FlexEnd, 180.0),
        (AlignContent::Center, 105.0),
        (AlignContent::SpaceBetween, 180.0),
        (AlignContent::SpaceAround, 142.5),
        (AlignContent::SpaceEvenly, 130.0),
    ];
    for (align_content, expected_second_y) in cases {
        let sheet = StyleSheet::new(vec![
            StyleRule {
                selector: Selector {
                    segments: vec![vec![SelectorPart::Tag(Tag::Row)]],
                },
                style: Style {
                    width: Some(Length::Px(180.0)),
                    height: Some(Length::Px(200.0)),
                    gap: Some(Length::Px(10.0)),
                    flex_wrap: Some(FlexWrap::Wrap),
                    align_content: Some(align_content),
                    align_items: Some(AlignItems::FlexStart),
                    ..Style::default()
                },
            },
            StyleRule {
                selector: Selector {
                    segments: vec![vec![SelectorPart::Tag(Tag::Panel)]],
                },
                style: Style {
                    width: Some(Length::Px(60.0)),
                    height: Some(Length::Px(20.0)),
                    ..Style::default()
                },
            },
        ]);
        let view_node: ViewNode<()> = ViewNode::new(Tag::Row).extend_child(
            (0..3)
                .map(|_| ViewNode::new(Tag::Panel))
                .collect::<Vec<_>>(),
        );
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
        let children = tree.children(tree.root()).unwrap();
        let second_y = tree.node(children[2]).unwrap().border_box.y;
        assert!(
            approx_eq(second_y, expected_second_y),
            "{align_content:?}: expected {expected_second_y}, got {second_y}"
        );
    }
}

#[test]
fn align_content_non_positive_free_space_and_single_line_fallback() {
    let center_sheet = style! { "
        .root { width: 180px; height: 40px; gap: 10px; flex-wrap: wrap; align-content: center; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let between_sheet = style! { "
        .root { width: 180px; height: 40px; gap: 10px; flex-wrap: wrap; align-content: space-between; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(
        (0..3)
            .map(|_| ViewNode::new(Tag::Panel).class_str("item"))
            .collect::<Vec<_>>(),
    );
    let center = compute_layout(&view_node, &center_sheet, RenderTarget::new(180, 40));
    let center_children = center.children(center.root()).unwrap();
    assert_rect_approx(
        center.node(center_children[0]).unwrap().border_box,
        Rect::new(0.0, -5.0, 60.0, 20.0),
    );
    assert_rect_approx(
        center.node(center_children[2]).unwrap().border_box,
        Rect::new(0.0, 25.0, 60.0, 20.0),
    );

    let between = compute_layout(&view_node, &between_sheet, RenderTarget::new(180, 40));
    let between_children = between.children(between.root()).unwrap();
    assert_rect_approx(
        between.node(between_children[0]).unwrap().border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        between.node(between_children[2]).unwrap().border_box,
        Rect::new(0.0, 30.0, 60.0, 20.0),
    );

    let single_sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: space-around; align-items: stretch; }
        .item { width: 60px; padding: 10px; }
    " };
    let single_view: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Panel).id("a").class_str("item"),
        ViewNode::new(Tag::Panel).id("b").class_str("item"),
    ]);
    let single = compute_layout(&single_view, &single_sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&single, "a").border_box,
        Rect::new(0.0, 40.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&single, "b").border_box,
        Rect::new(70.0, 40.0, 60.0, 20.0),
    );
}

#[test]
fn nowrap_ignores_explicit_align_content() {
    let default_sheet = style! { "
        .root { width: 180px; height: 100px; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let explicit_sheet = style! { "
        .root { width: 180px; height: 100px; flex-wrap: nowrap; align-content: flex-end; align-items: flex-start; }
        .item { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(
        (0..3)
            .map(|_| ViewNode::new(Tag::Panel).class_str("item"))
            .collect::<Vec<_>>(),
    );
    let default_tree = compute_layout(&view_node, &default_sheet, RenderTarget::new(180, 100));
    let explicit_tree = compute_layout(&view_node, &explicit_sheet, RenderTarget::new(180, 100));
    assert_eq!(default_tree, explicit_tree);
}

#[test]
fn align_self_overrides_align_items_and_line_stretch_uses_line_height() {
    let sheet = style! { "
        .root { width: 180px; height: 200px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 30px; align-self: flex-end; }
        .b { width: 60px; padding: 10px; align-self: stretch; }
        .c { width: 60px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 200));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 30.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(70.0, 0.0, 60.0, 30.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(0.0, 40.0, 60.0, 10.0),
    );

    let nowrap_sheet = style! { "
        .root { width: 300px; height: 100px; flex-wrap: nowrap; align-items: center; }
        .a { width: 40px; height: 20px; align-self: flex-end; }
        .b { width: 40px; height: 20px; align-self: auto; }
    " };
    let nowrap_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
        </Row>
    };
    let nowrap_tree = compute_layout(&nowrap_view, &nowrap_sheet, RenderTarget::new(300, 100));
    assert_rect_approx(
        node_by_id(&nowrap_tree, "a").border_box,
        Rect::new(0.0, 80.0, 40.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&nowrap_tree, "b").border_box,
        Rect::new(40.0, 40.0, 40.0, 20.0),
    );
}

#[test]
fn align_self_supports_all_values_and_max_clamps_stretched_item_to_line_start() {
    let sheet = style! { "
        .root { width: 300px; height: 100px; gap: 10px; flex-wrap: nowrap; align-items: flex-start; }
        .auto { width: 20px; height: 10px; align-self: auto; }
        .stretch { width: 20px; padding: 10px; align-self: stretch; }
        .start { width: 20px; height: 10px; align-self: flex-start; }
        .end { width: 20px; height: 10px; align-self: flex-end; }
        .center { width: 20px; height: 10px; align-self: center; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="auto" class="auto" />
            <Panel id="stretch" class="stretch" />
            <Panel id="start" class="start" />
            <Panel id="end" class="end" />
            <Panel id="center" class="center" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 100));
    assert_rect_approx(
        node_by_id(&tree, "auto").border_box,
        Rect::new(0.0, 0.0, 20.0, 10.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "stretch").border_box,
        Rect::new(30.0, 0.0, 20.0, 100.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "start").border_box,
        Rect::new(60.0, 0.0, 20.0, 10.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "end").border_box,
        Rect::new(90.0, 90.0, 20.0, 10.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "center").border_box,
        Rect::new(120.0, 45.0, 20.0, 10.0),
    );

    let max_sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 40px; }
        .b { width: 60px; padding: 10px; align-self: stretch; max-height: 30px; }
    " };
    let max_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
        </Row>
    };
    let max_tree = compute_layout(&max_view, &max_sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&max_tree, "b").border_box,
        Rect::new(70.0, 0.0, 60.0, 30.0),
    );
}

#[test]
fn wrap_reverse_maps_row_and_column_to_physical_end() {
    let row_sheet = style! { "
        .row { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap-reverse; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 30px; }
        .b { width: 60px; height: 10px; }
        .c { width: 60px; height: 10px; }
    " };
    let row_view: ViewNode<()> = view! {
        <Row class="row">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let row_tree = compute_layout(&row_view, &row_sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&row_tree, "a").border_box,
        Rect::new(0.0, 70.0, 60.0, 30.0),
    );
    assert_rect_approx(
        node_by_id(&row_tree, "b").border_box,
        Rect::new(70.0, 90.0, 60.0, 10.0),
    );
    assert_rect_approx(
        node_by_id(&row_tree, "c").border_box,
        Rect::new(0.0, 50.0, 60.0, 10.0),
    );

    let column_sheet = style! { "
        .col { width: 100px; height: 90px; gap: 10px; flex-wrap: wrap-reverse; align-content: flex-start; align-items: flex-start; }
        .cell { width: 20px; height: 40px; }
    " };
    let column_view: ViewNode<()> = ViewNode::new(Tag::Column)
        .class_str("col")
        .extend_child(vec![
            ViewNode::new(Tag::Panel).id("a").class_str("cell"),
            ViewNode::new(Tag::Panel).id("b").class_str("cell"),
            ViewNode::new(Tag::Panel).id("c").class_str("cell"),
        ]);
    let column_tree = compute_layout(&column_view, &column_sheet, RenderTarget::new(100, 90));
    assert_rect_approx(
        node_by_id(&column_tree, "a").border_box,
        Rect::new(80.0, 0.0, 20.0, 40.0),
    );
    assert_rect_approx(
        node_by_id(&column_tree, "b").border_box,
        Rect::new(80.0, 50.0, 20.0, 40.0),
    );
    assert_rect_approx(
        node_by_id(&column_tree, "c").border_box,
        Rect::new(50.0, 0.0, 20.0, 40.0),
    );
}

#[test]
fn wrap_reverse_reverses_inline_self_alignment() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap-reverse; align-content: flex-start; align-items: flex-start; }
        .a { width: 60px; height: 30px; }
        .b { width: 60px; height: 10px; align-self: flex-end; }
        .c { width: 60px; height: 10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 70.0, 60.0, 30.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(70.0, 70.0, 60.0, 10.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(0.0, 50.0, 60.0, 10.0),
    );
}

#[test]
fn display_list_and_hit_test_share_multi_line_border_box() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; background-color: #0f172a; }
        .a { width: 60px; height: 20px; order: 1; background-color: #2563eb; }
        .b { width: 60px; height: 20px; order: 0; background-color: #16a34a; }
        .c { width: 60px; height: 20px; background-color: #f59e0b; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    let a = node_by_id(&tree, "a");
    assert_rect_approx(a.border_box, Rect::new(0.0, 30.0, 60.0, 20.0));
    assert_eq!(a.stacking_order, 1);
    let center = Point::new(a.border_box.x + 1.0, a.border_box.y + 1.0);
    assert_eq!(tree.hit_test(center), Some(a.id));
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(37, 99, 235) => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.rect, a.local_border_box);
    assert_eq!(fill.affine, a.local_to_final);
    assert_eq!(
        fill.clip,
        Some(Clip::from_polygon(a.clip_rect, a.clip_polygon.clone()))
    );
}

#[test]
fn intrinsic_size_remains_single_line_wrap_unaware() {
    let sheet = style! { "
        .root { width: 180px; height: 100px; align-items: flex-start; }
        .wrap { gap: 10px; flex-wrap: wrap; }
        .card { width: 60px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="wrap" class="wrap">
                <Panel id="a" class="card" />
                <Panel id="b" class="card" />
                <Panel id="c" class="card" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(180, 100));
    let wrap = node_by_id(&tree, "wrap");
    assert_rect_approx(wrap.border_box, Rect::new(0.0, 0.0, 200.0, 20.0));
    assert_rect_approx(
        node_by_id(&tree, "a").border_box,
        Rect::new(0.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "b").border_box,
        Rect::new(70.0, 0.0, 60.0, 20.0),
    );
    assert_rect_approx(
        node_by_id(&tree, "c").border_box,
        Rect::new(140.0, 0.0, 60.0, 20.0),
    );
}

#[test]
fn extreme_order_gap_zero_size_and_invalid_lengths_are_finite() {
    let sheet = StyleSheet::new(vec![
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("root".into())]],
            },
            style: Style {
                width: Some(Length::Px(0.0)),
                height: Some(Length::Px(0.0)),
                gap: Some(Length::Px(f32::MAX)),
                flex_wrap: Some(FlexWrap::Wrap),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Tag(Tag::Panel)]],
            },
            style: Style {
                width: Some(Length::Px(f32::NAN)),
                height: Some(Length::Px(-10.0)),
                min_width: Some(Length::Px(f32::INFINITY)),
                max_width: Some(Length::Px(-5.0)),
                flex_grow: Some(f32::NAN),
                flex_shrink: Some(f32::INFINITY),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("min-order".into())]],
            },
            style: Style {
                order: Some(i32::MIN),
                ..Style::default()
            },
        },
        StyleRule {
            selector: Selector {
                segments: vec![vec![SelectorPart::Class("max-order".into())]],
            },
            style: Style {
                order: Some(i32::MAX),
                ..Style::default()
            },
        },
    ]);
    let view_node: ViewNode<()> = ViewNode::new(Tag::Row).class_str("root").extend_child(vec![
        ViewNode::new(Tag::Panel).class_str("max-order"),
        ViewNode::new(Tag::Panel).class_str("min-order"),
        ViewNode::new(Tag::Panel),
    ]);
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(64, 64));
    let repeat = compute_layout(&view_node, &sheet, RenderTarget::new(64, 64));
    assert_eq!(tree, repeat);
    for node in tree.nodes() {
        assert!(node.border_box.x.is_finite() && node.border_box.y.is_finite());
        assert!(node.border_box.width.is_finite() && node.border_box.width >= 0.0);
        assert!(node.border_box.height.is_finite() && node.border_box.height >= 0.0);
        if node.border_polygon.area() > 0.0 && node.content_polygon.area() > 0.0 {
            assert!(
                node.content_box.x >= node.border_box.x && node.content_box.y >= node.border_box.y
            );
            assert!(node.content_box.right() <= node.border_box.right());
            assert!(node.content_box.bottom() <= node.border_box.bottom());
        }
    }
}
