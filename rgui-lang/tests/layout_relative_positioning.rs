use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, Color, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, AlignItems, Inset, LayoutNode,
    LayoutTree, Length, Position, ScrollOffset, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, ViewNode,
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
        .unwrap()
}

fn node_clip(node: &LayoutNode) -> Option<Clip> {
    Some(Clip::from_polygon(
        node.clip_rect,
        node.clip_polygon.clone(),
    ))
}

fn command_matches_node(command: &DrawCommand, node: &LayoutNode) -> bool {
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
        assert!(node.content_box.x >= node.border_box.x - 1e-3);
        assert!(node.content_box.y >= node.border_box.y - 1e-3);
        assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
        assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
    }
}

#[test]
fn relative_insets_resolve_directions_and_signs_for_each_edge() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .item { width: 20px; height: 20px; flex-shrink: 0; position: relative; }
        .top-pos { top: 10px; }
        .bottom-pos { bottom: 10px; }
        .left-pos { left: 10px; }
        .right-pos { right: 10px; }
        .top-neg { top: -10px; }
        .bottom-neg { bottom: -10px; }
        .left-neg { left: -10px; }
        .right-neg { right: -10px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="top_pos" class="item top-pos" />
            <Panel id="bottom_pos" class="item bottom-pos" />
            <Panel id="left_pos" class="item left-pos" />
            <Panel id="right_pos" class="item right-pos" />
            <Panel id="top_neg" class="item top-neg" />
            <Panel id="bottom_neg" class="item bottom-neg" />
            <Panel id="left_neg" class="item left-neg" />
            <Panel id="right_neg" class="item right-neg" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    assert_eq!(root.position, Position::Static);
    assert_point(root.relative_offset, Point::new(0.0, 0.0));

    for (id, expected) in [
        ("top_pos", Point::new(0.0, 10.0)),
        ("bottom_pos", Point::new(0.0, -10.0)),
        ("left_pos", Point::new(10.0, 0.0)),
        ("right_pos", Point::new(-10.0, 0.0)),
        ("top_neg", Point::new(0.0, -10.0)),
        ("bottom_neg", Point::new(0.0, 10.0)),
        ("left_neg", Point::new(-10.0, 0.0)),
        ("right_neg", Point::new(10.0, 0.0)),
    ] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.position, Position::Relative);
        assert_point(node.relative_offset, expected);
    }
}

#[test]
fn same_axis_priority_and_auto_fallback_are_deterministic() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .item { width: 20px; height: 20px; flex-shrink: 0; position: relative; }
        .both { top: 30px; bottom: 10px; left: 40px; right: 20px; }
        .fallback { top: auto; bottom: 10px; left: auto; right: 20px; }
        .top_zero { top: 0px; bottom: 30px; left: 0px; right: 30px; }
        .none {}
        .all_auto { top: auto; right: auto; bottom: auto; left: auto; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="both" class="item both" />
            <Panel id="fallback" class="item fallback" />
            <Panel id="top_zero" class="item top_zero" />
            <Panel id="none" class="item none" />
            <Panel id="all_auto" class="item all_auto" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));

    assert_point(
        node_by_id(&tree, "both").relative_offset,
        Point::new(40.0, 30.0),
    );
    assert_point(
        node_by_id(&tree, "fallback").relative_offset,
        Point::new(-20.0, -10.0),
    );
    assert_point(
        node_by_id(&tree, "top_zero").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_point(
        node_by_id(&tree, "none").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_point(
        node_by_id(&tree, "all_auto").relative_offset,
        Point::new(0.0, 0.0),
    );
}

#[test]
fn missing_or_static_position_ignores_insets() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .item { width: 20px; height: 20px; flex-shrink: 0; }
        .ignored { top: 10px; left: 20px; }
        .static_pos { position: static; right: 30px; bottom: 40px; }
        .relative_none { position: relative; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="no_position" class="item ignored" />
            <Panel id="static_pos" class="item static_pos" />
            <Panel id="relative_none" class="item relative_none" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));

    for id in ["no_position", "static_pos"] {
        let node = node_by_id(&tree, id);
        assert_eq!(node.position, Position::Static);
        assert_point(node.relative_offset, Point::new(0.0, 0.0));
    }
    let relative = node_by_id(&tree, "relative_none");
    assert_eq!(relative.position, Position::Relative);
    assert_point(relative.relative_offset, Point::new(0.0, 0.0));
}

#[test]
fn percentage_insets_reference_parent_normal_flow_content_box() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; padding: 20px; align-items: flex-start; }
        .parent { width: 200px; height: 100px; padding: 10px; flex-shrink: 0; align-items: flex-start; position: relative; left: 50%; top: 25%; }
        .child { width: 40px; height: 20px; flex-shrink: 0; position: relative; left: 50%; top: 25%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="parent" class="parent">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let root = tree.node(tree.root()).unwrap();
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");

    assert_rect(root.content_box, Rect::new(20.0, 20.0, 260.0, 160.0));
    assert_point(parent.relative_offset, Point::new(130.0, 40.0));
    assert_point(child.relative_offset, Point::new(90.0, 20.0));
    assert_rect(parent.border_box, Rect::new(150.0, 60.0, 200.0, 100.0));
    assert_rect(parent.content_box, Rect::new(160.0, 70.0, 180.0, 80.0));
    assert_rect(child.border_box, Rect::new(250.0, 90.0, 40.0, 20.0));
}

#[test]
fn root_percentage_and_zero_containing_block_resolve_predictably() {
    let root_sheet = style! { "
        .root { width: 300px; height: 200px; position: relative; left: 10%; top: 50%; }
    " };
    let root_view: ViewNode<()> = view! { <Row class="root" /> };
    let root_tree = compute_layout(&root_view, &root_sheet, RenderTarget::new(320, 200));
    let root = root_tree.node(root_tree.root()).unwrap();
    assert_eq!(root.position, Position::Relative);
    assert_point(root.relative_offset, Point::new(32.0, 100.0));
    assert_rect(root.border_box, Rect::new(32.0, 100.0, 300.0, 200.0));
    assert_rect(root.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));

    let zero_sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .zero { width: 0px; height: 0px; flex-shrink: 0; }
        .child { width: 20px; height: 20px; flex-shrink: 0; position: relative; left: 50%; top: 25%; }
    " };
    let zero_view: ViewNode<()> = view! {
        <Row class="root"><Row class="zero"><Panel id="child" class="child" /></Row></Row>
    };
    let zero_tree = compute_layout(&zero_view, &zero_sheet, RenderTarget::new(200, 100));
    assert_point(
        node_by_id(&zero_tree, "child").relative_offset,
        Point::new(0.0, 0.0),
    );
}

#[test]
fn non_finite_insets_normalize_to_zero_without_becoming_auto() {
    let layout_style = |top: Option<Inset>,
                        right: Option<Inset>,
                        bottom: Option<Inset>,
                        left: Option<Inset>| Style {
        width: Some(Length::Px(20.0)),
        height: Some(Length::Px(20.0)),
        flex_shrink: Some(0.0),
        position: Some(Position::Relative),
        top,
        right,
        bottom,
        left,
        ..Style::default()
    };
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
            "nan_top",
            layout_style(Some(Inset::Px(f32::NAN)), None, Some(Inset::Px(20.0)), None),
        ),
        class_rule(
            "inf_bottom",
            layout_style(
                Some(Inset::Auto),
                None,
                Some(Inset::Px(f32::INFINITY)),
                None,
            ),
        ),
        class_rule(
            "neg_inf_left",
            layout_style(
                None,
                Some(Inset::Px(30.0)),
                None,
                Some(Inset::Percent(f32::NEG_INFINITY)),
            ),
        ),
        class_rule(
            "huge",
            layout_style(
                Some(Inset::Px(f32::MAX)),
                None,
                None,
                Some(Inset::Px(-f32::MAX)),
            ),
        ),
        class_rule(
            "nan_percent",
            layout_style(
                Some(Inset::Percent(f32::NAN)),
                None,
                None,
                Some(Inset::Percent(f32::NAN)),
            ),
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="nan_top" class="nan_top" />
            <Panel id="inf_bottom" class="inf_bottom" />
            <Panel id="neg_inf_left" class="neg_inf_left" />
            <Panel id="huge" class="huge" />
            <Panel id="nan_percent" class="nan_percent" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));

    assert_point(
        node_by_id(&tree, "nan_top").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_point(
        node_by_id(&tree, "inf_bottom").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_point(
        node_by_id(&tree, "neg_inf_left").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_point(
        node_by_id(&tree, "huge").relative_offset,
        Point::new(-(f32::MAX / 4.0), f32::MAX / 4.0),
    );
    assert_point(
        node_by_id(&tree, "nan_percent").relative_offset,
        Point::new(0.0, 0.0),
    );
    assert_geometry_safe(&tree);
}

#[test]
fn relative_offsets_do_not_change_normal_flow_relationships_or_flex_order() {
    let baseline = style! { "
        .root { width: 300px; height: 120px; gap: 10px; align-items: flex-start; }
        .item { width: 50px; height: 40px; flex-shrink: 0; }
        .a { order: 1; }
        .b { order: 0; }
        .c { order: 1; }
        .leaf { width: 20px; height: 10px; }
    " };
    let positioned = style! { "
        .root { width: 300px; height: 120px; gap: 10px; align-items: flex-start; }
        .item { width: 50px; height: 40px; flex-shrink: 0; }
        .a { order: 1; position: relative; right: 10px; bottom: 5px; }
        .b { order: 0; position: relative; left: 25px; top: -5px; }
        .c { order: 1; }
        .leaf { width: 20px; height: 10px; position: relative; left: 4px; top: 3px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="item a" />
            <Row id="b" class="item b"><Panel id="b_child" class="leaf" /></Row>
            <Panel id="c" class="item c" />
        </Row>
    };
    let base_tree = compute_layout(&view_node, &baseline, RenderTarget::new(300, 120));
    let moved_tree = compute_layout(&view_node, &positioned, RenderTarget::new(300, 120));

    assert_eq!(base_tree.nodes().len(), moved_tree.nodes().len());
    for (base, moved) in base_tree.nodes().iter().zip(moved_tree.nodes()) {
        assert_eq!(base.id, moved.id);
        assert_eq!(base.parent, moved.parent);
        assert_eq!(base.children, moved.children);
        assert_eq!(base.tag, moved.tag);
        assert_eq!(base.source_id, moved.source_id);
        assert_eq!(base.source_path, moved.source_path);
        assert_eq!(base.z_index, moved.z_index);
        assert_eq!(base.stacking_context, moved.stacking_context);
        assert_eq!(base.stacking_order, moved.stacking_order);
        assert_rect_size(moved.border_box, base.border_box);
    }

    let root = moved_tree.node(moved_tree.root()).unwrap();
    assert_rect(root.border_box, Rect::new(0.0, 0.0, 300.0, 120.0));
    assert_rect(
        node_by_id(&base_tree, "b").border_box,
        Rect::new(0.0, 0.0, 50.0, 40.0),
    );
    assert_rect(
        node_by_id(&moved_tree, "b").border_box,
        Rect::new(25.0, -5.0, 50.0, 40.0),
    );
    assert_rect(
        node_by_id(&base_tree, "b_child").border_box,
        Rect::new(0.0, 0.0, 20.0, 10.0),
    );
    assert_rect(
        node_by_id(&moved_tree, "b_child").border_box,
        Rect::new(29.0, -2.0, 20.0, 10.0),
    );
    assert_rect(
        node_by_id(&base_tree, "a").border_box,
        Rect::new(60.0, 0.0, 50.0, 40.0),
    );
    assert_rect(
        node_by_id(&moved_tree, "a").border_box,
        Rect::new(50.0, -5.0, 50.0, 40.0),
    );
    assert_rect(
        node_by_id(&base_tree, "c").border_box,
        Rect::new(120.0, 0.0, 50.0, 40.0),
    );
    assert_rect(
        node_by_id(&moved_tree, "c").border_box,
        Rect::new(120.0, 0.0, 50.0, 40.0),
    );
}

fn assert_rect_size(actual: Rect, expected: Rect) {
    assert!((actual.width - expected.width).abs() <= 1e-3);
    assert!((actual.height - expected.height).abs() <= 1e-3);
}

#[test]
fn flex_wrap_row_and_column_do_not_reflow_when_offsets_are_added() {
    let row_baseline = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 40px; height: 20px; }
        .b { width: 40px; height: 20px; }
        .c { width: 100px; height: 20px; }
        .d { width: 40px; height: 20px; }
    " };
    let row_positioned = style! { "
        .root { width: 180px; height: 100px; gap: 10px; flex-wrap: wrap; align-content: flex-start; align-items: flex-start; }
        .a { width: 40px; height: 20px; }
        .b { width: 40px; height: 20px; position: relative; left: 50px; top: -30px; }
        .c { width: 100px; height: 20px; position: relative; right: 20px; bottom: 10px; }
        .d { width: 40px; height: 20px; }
    " };
    let row_view: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="a" class="a" />
            <Panel id="b" class="b" />
            <Panel id="c" class="c" />
            <Panel id="d" class="d" />
        </Row>
    };
    let row_base = compute_layout(&row_view, &row_baseline, RenderTarget::new(180, 100));
    let row_moved = compute_layout(&row_view, &row_positioned, RenderTarget::new(180, 100));
    assert_rect(
        node_by_id(&row_moved, "a").border_box,
        Rect::new(0.0, 0.0, 40.0, 20.0),
    );
    assert_rect(
        node_by_id(&row_moved, "b").border_box,
        Rect::new(100.0, -30.0, 40.0, 20.0),
    );
    assert_rect(
        node_by_id(&row_moved, "c").border_box,
        Rect::new(-20.0, 20.0, 100.0, 20.0),
    );
    assert_rect(
        node_by_id(&row_moved, "d").border_box,
        Rect::new(110.0, 30.0, 40.0, 20.0),
    );
    assert_rect(
        row_moved.node(row_moved.root()).unwrap().border_box,
        Rect::new(0.0, 0.0, 180.0, 100.0),
    );
    for id in ["a", "b", "c", "d"] {
        assert_rect_size(
            node_by_id(&row_moved, id).border_box,
            node_by_id(&row_base, id).border_box,
        );
    }

    let column_baseline = style! { "
        .root { width: 100px; height: 160px; gap: 10px; align-items: flex-start; flex-direction: column; }
        .first { width: 30px; height: 30px; }
        .second { width: 40px; height: 30px; }
        .third { width: 20px; height: 30px; }
    " };
    let column_positioned = style! { "
        .root { width: 100px; height: 160px; gap: 10px; align-items: flex-start; flex-direction: column; }
        .first { width: 30px; height: 30px; }
        .second { width: 40px; height: 30px; position: relative; left: 15px; top: 20px; }
        .third { width: 20px; height: 30px; }
    " };
    let column_view: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="first" class="first" />
            <Panel id="second" class="second" />
            <Panel id="third" class="third" />
        </Column>
    };
    let column_base = compute_layout(&column_view, &column_baseline, RenderTarget::new(100, 160));
    let column_moved = compute_layout(
        &column_view,
        &column_positioned,
        RenderTarget::new(100, 160),
    );
    assert_rect(
        node_by_id(&column_moved, "first").border_box,
        Rect::new(0.0, 0.0, 30.0, 30.0),
    );
    assert_rect(
        node_by_id(&column_moved, "second").border_box,
        Rect::new(15.0, 60.0, 40.0, 30.0),
    );
    assert_rect(
        node_by_id(&column_moved, "third").border_box,
        Rect::new(0.0, 80.0, 20.0, 30.0),
    );
    assert_rect(
        column_moved.node(column_moved.root()).unwrap().border_box,
        Rect::new(0.0, 0.0, 100.0, 160.0),
    );
    for id in ["first", "second", "third"] {
        assert_rect_size(
            node_by_id(&column_moved, id).border_box,
            node_by_id(&column_base, id).border_box,
        );
    }
}

#[test]
fn ancestor_offsets_accumulate_in_final_geometry_but_not_local_metadata() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; padding: 10px; align-items: flex-start; }
        .parent { width: 100px; height: 80px; padding: 5px; flex-shrink: 0; align-items: flex-start; position: relative; left: 20px; top: 15px; }
        .child { width: 30px; height: 20px; flex-shrink: 0; position: relative; left: 4px; top: -3px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="parent" class="parent">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");

    assert_eq!(parent.position, Position::Relative);
    assert_point(parent.relative_offset, Point::new(20.0, 15.0));
    assert_rect(parent.border_box, Rect::new(30.0, 25.0, 100.0, 80.0));
    assert_rect(parent.content_box, Rect::new(35.0, 30.0, 90.0, 70.0));
    assert_eq!(child.position, Position::Relative);
    assert_point(child.relative_offset, Point::new(4.0, -3.0));
    assert_rect(child.border_box, Rect::new(39.0, 27.0, 30.0, 20.0));
    assert_rect(child.content_box, Rect::new(39.0, 27.0, 30.0, 20.0));
}

#[test]
fn static_intermediate_inherits_ancestor_offset_and_root_offset_moves_whole_tree() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; padding: 20px; overflow: hidden; position: relative; left: 30px; top: 10px; align-items: flex-start; }
        .middle { width: 100px; height: 50px; flex-shrink: 0; align-items: flex-start; }
        .leaf { width: 50px; height: 20px; flex-shrink: 0; position: relative; left: -2px; top: 3px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="middle" class="middle">
                <Panel id="leaf" class="leaf" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let root = tree.node(tree.root()).unwrap();
    let middle = node_by_id(&tree, "middle");
    let leaf = node_by_id(&tree, "leaf");

    assert_point(root.relative_offset, Point::new(30.0, 10.0));
    assert_rect(root.border_box, Rect::new(30.0, 10.0, 200.0, 100.0));
    assert_rect(root.clip_rect, Rect::new(0.0, 0.0, 300.0, 200.0));
    assert_eq!(middle.position, Position::Static);
    assert_point(middle.relative_offset, Point::new(0.0, 0.0));
    assert_rect(middle.border_box, Rect::new(50.0, 30.0, 100.0, 50.0));
    assert_rect(middle.clip_rect, Rect::new(30.0, 10.0, 200.0, 100.0));
    assert_point(leaf.relative_offset, Point::new(-2.0, 3.0));
    assert_rect(leaf.border_box, Rect::new(48.0, 33.0, 50.0, 20.0));
    assert_rect(leaf.clip_rect, Rect::new(30.0, 10.0, 200.0, 100.0));
}

#[test]
fn percentage_offsets_resolve_before_visual_translation() {
    let sheet = style! { "
        .root { width: 300px; height: 200px; padding: 10px; align-items: flex-start; }
        .parent { width: 200px; height: 100px; padding: 20px; flex-shrink: 0; align-items: flex-start; position: relative; left: 10%; top: 5%; }
        .child { width: 20px; height: 20px; flex-shrink: 0; position: relative; left: 25%; top: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="parent" class="parent">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let parent = node_by_id(&tree, "parent");
    let child = node_by_id(&tree, "child");

    assert_point(parent.relative_offset, Point::new(28.0, 9.0));
    assert_point(child.relative_offset, Point::new(40.0, 30.0));
    assert_rect(parent.border_box, Rect::new(38.0, 19.0, 200.0, 100.0));
    assert_rect(child.border_box, Rect::new(98.0, 69.0, 20.0, 20.0));
}

#[test]
fn extreme_offsets_remain_finite_and_deterministic() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(300.0)),
                height: Some(Length::Px(200.0)),
                padding: Some(10.0),
                align_items: Some(AlignItems::FlexStart),
                position: Some(Position::Relative),
                left: Some(Inset::Px(f32::MAX)),
                top: Some(Inset::Px(-f32::MAX)),
                ..Style::default()
            },
        ),
        class_rule(
            "parent",
            Style {
                width: Some(Length::Px(200.0)),
                height: Some(Length::Px(100.0)),
                padding: Some(10.0),
                flex_shrink: Some(0.0),
                align_items: Some(AlignItems::FlexStart),
                position: Some(Position::Relative),
                right: Some(Inset::Px(-f32::MAX)),
                bottom: Some(Inset::Px(f32::MAX)),
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(40.0)),
                padding: Some(f32::MAX),
                flex_shrink: Some(0.0),
                position: Some(Position::Relative),
                left: Some(Inset::Percent(f32::MAX)),
                top: Some(Inset::Percent(f32::MAX)),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="parent" class="parent"><Panel id="child" class="child" /></Row></Row>
    };
    let first = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    let second = compute_layout(&view_node, &sheet, RenderTarget::new(300, 200));
    assert_eq!(first, second);
    assert_geometry_safe(&first);
}

#[test]
fn viewport_clipping_and_visibility_follow_final_visual_geometry() {
    let sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .spacer { width: 180px; height: 10px; flex-shrink: 0; }
        .box { width: 0px; height: 20px; flex-shrink: 0; }
        .target { width: 40px; height: 20px; flex-shrink: 0; background-color: #ff0000; position: relative; }
        .back { right: 20px; }
        .partial { left: 5px; }
        .outside { left: 45px; }
        .edge { left: 20px; }
        .zero { width: 0px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="spacer" />
            <Row class="box"><Panel id="back" class="target back" /></Row>
            <Row class="box"><Panel id="partial" class="target partial" /></Row>
            <Row class="box"><Panel id="outside" class="target outside" /></Row>
            <Row class="box"><Panel id="edge" class="target edge" /></Row>
            <Row class="box"><Panel id="zero" class="target zero" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 100));
    let viewport = Rect::new(0.0, 0.0, 200.0, 100.0);
    let back = node_by_id(&tree, "back");
    let partial = node_by_id(&tree, "partial");
    let outside = node_by_id(&tree, "outside");
    let edge = node_by_id(&tree, "edge");
    let zero = node_by_id(&tree, "zero");

    assert_rect(back.border_box, Rect::new(160.0, 0.0, 40.0, 20.0));
    assert_rect(partial.border_box, Rect::new(185.0, 0.0, 40.0, 20.0));
    assert_rect(outside.border_box, Rect::new(225.0, 0.0, 40.0, 20.0));
    assert_rect(edge.border_box, Rect::new(200.0, 0.0, 40.0, 20.0));
    assert!(back.visible && partial.visible);
    assert!(!outside.visible && !edge.visible && !zero.visible);
    for node in [back, partial, outside, edge, zero] {
        assert_eq!(node.clip_rect, viewport);
    }
    let outside_parent = tree.node(outside.parent.unwrap()).unwrap();
    assert_eq!(outside_parent.source_path, vec![3]);
    assert_eq!(outside.source_path, vec![3, 0]);
    assert_eq!(tree.hit_test(Point::new(190.0, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(165.0, 5.0)), Some(back.id));
    assert_eq!(tree.hit_test(Point::new(230.0, 5.0)), None);
    assert_eq!(tree.hit_test(Point::new(200.0, 5.0)), Some(partial.id));
    let commands = tree.display_list().commands;
    assert!(commands
        .iter()
        .any(|command| command_matches_node(command, partial)));
    assert!(!commands
        .iter()
        .any(|command| command_matches_node(command, outside)));
    assert!(!commands
        .iter()
        .any(|command| command_matches_node(command, edge)));
    assert_geometry_safe(&tree);
}

#[test]
fn hidden_ancestor_clips_descendants_with_its_final_border_box() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; padding: 10px; align-items: flex-start; }
        .clip { width: 100px; height: 80px; flex-shrink: 0; overflow: hidden; position: relative; left: 50px; top: 10px; background-color: #ff0000; }
        .slot { width: 0px; height: 50px; flex-shrink: 0; }
        .inside { width: 120px; height: 50px; flex-shrink: 0; position: relative; left: 20px; background-color: #00ff00; }
        .escaped { width: 120px; height: 50px; flex-shrink: 0; position: relative; left: 150px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Row class="slot"><Panel id="inside" class="inside" /></Row>
                <Row class="slot"><Panel id="escaped" class="escaped" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let inside = node_by_id(&tree, "inside");
    let escaped = node_by_id(&tree, "escaped");

    assert_rect(clip.border_box, Rect::new(60.0, 20.0, 100.0, 80.0));
    assert_eq!(clip.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(clip.visible);
    assert_rect(inside.border_box, Rect::new(80.0, 20.0, 120.0, 50.0));
    assert_eq!(inside.clip_rect, clip.border_box);
    assert!(inside.visible);
    assert_eq!(tree.hit_test(Point::new(90.0, 30.0)), Some(inside.id));
    assert_eq!(tree.hit_test(Point::new(65.0, 30.0)), Some(clip.id));
    assert_eq!(tree.hit_test(Point::new(170.0, 30.0)), Some(tree.root()));
    assert_rect(escaped.border_box, Rect::new(210.0, 20.0, 120.0, 50.0));
    assert_eq!(escaped.clip_rect, clip.border_box);
    assert!(!escaped.visible);
    assert!(!tree
        .display_list()
        .commands
        .iter()
        .any(|command| command_matches_node(command, escaped)));
}

#[test]
fn nested_hidden_ancestors_intersect_and_become_empty_when_disjoint() {
    let nested_sheet = style! { "
        .root { width: 300px; height: 200px; padding: 10px; align-items: flex-start; }
        .outer { width: 150px; height: 120px; flex-shrink: 0; overflow: hidden; position: relative; left: 20px; top: 10px; }
        .inner { width: 100px; height: 80px; flex-shrink: 0; overflow: hidden; position: relative; left: 30px; top: 5px; }
        .leaf { width: 80px; height: 40px; flex-shrink: 0; position: relative; left: 70px; top: 10px; }
    " };
    let nested_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&nested_view, &nested_sheet, RenderTarget::new(300, 200));
    let leaf = node_by_id(&tree, "leaf");
    assert_rect(
        node_by_id(&tree, "outer").border_box,
        Rect::new(30.0, 20.0, 150.0, 120.0),
    );
    assert_rect(
        node_by_id(&tree, "inner").border_box,
        Rect::new(60.0, 25.0, 100.0, 80.0),
    );
    assert_rect(leaf.border_box, Rect::new(130.0, 35.0, 80.0, 40.0));
    assert_eq!(leaf.clip_rect, Rect::new(60.0, 25.0, 100.0, 80.0));
    assert!(leaf.visible);

    let disjoint_sheet = style! { "
        .root { width: 300px; height: 200px; align-items: flex-start; }
        .outer { width: 100px; height: 100px; flex-shrink: 0; overflow: hidden; position: relative; left: 100px; }
        .inner { width: 50px; height: 50px; flex-shrink: 0; overflow: hidden; position: relative; left: 150px; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let disjoint_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row>
            </Row>
        </Row>
    };
    let disjoint = compute_layout(&disjoint_view, &disjoint_sheet, RenderTarget::new(300, 200));
    let outer = node_by_id(&disjoint, "outer");
    let inner = node_by_id(&disjoint, "inner");
    let leaf = node_by_id(&disjoint, "leaf");
    assert!(outer.visible);
    assert!(!inner.visible);
    assert!(!leaf.visible);
    assert_eq!(inner.clip_rect, outer.border_box);
    assert_eq!(leaf.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_geometry_safe(&disjoint);
}

#[test]
fn display_list_and_hit_test_share_final_geometry_and_z_index_order() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; }
        .slot { width: 0px; height: 60px; flex-shrink: 0; }
        .layer { width: 80px; height: 60px; flex-shrink: 0; }
        .negative { position: relative; left: 20px; top: 10px; z-index: -1; background-color: #00ff00; }
        .positive { position: relative; left: 40px; top: 30px; z-index: 1; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="slot"><Panel id="positive" class="layer positive" /></Row>
            <Row class="slot"><Panel id="negative" class="layer negative" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let positive = node_by_id(&tree, "positive");
    let negative = node_by_id(&tree, "negative");
    assert_rect(positive.border_box, Rect::new(40.0, 30.0, 80.0, 60.0));
    assert_rect(negative.border_box, Rect::new(20.0, 10.0, 80.0, 60.0));
    assert!(positive.stacking_order > negative.stacking_order);

    let fills: Vec<(Rect, rgui_graphics_core::Affine2D, Color, Option<Clip>)> = tree
        .display_list()
        .commands
        .into_iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some((fill.rect, fill.affine, fill.color, fill.clip)),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        fills,
        vec![
            (
                negative.local_border_box,
                negative.local_to_final,
                Color::rgb(0, 255, 0),
                node_clip(negative),
            ),
            (
                positive.local_border_box,
                positive.local_to_final,
                Color::rgb(255, 0, 0),
                node_clip(positive),
            ),
        ]
    );
    assert_eq!(tree.hit_test(Point::new(50.0, 40.0)), Some(positive.id));
    assert_eq!(tree.hit_test(Point::new(25.0, 15.0)), Some(negative.id));

    let clipped_sheet = style! { "
        .root { width: 200px; height: 100px; align-items: flex-start; }
        .slot { width: 0px; height: 60px; flex-shrink: 0; }
        .clip { width: 80px; height: 60px; flex-shrink: 0; overflow: hidden; position: relative; left: 20px; top: 10px; }
        .high { width: 120px; height: 50px; flex-shrink: 0; position: relative; left: 30px; top: 5px; z-index: 5; background-color: #ff0000; }
    " };
    let clipped_view: ViewNode<()> = view! {
        <Row class="root">
            <Row class="slot"><Row id="clip" class="clip"><Panel id="high" class="high" /></Row></Row>
        </Row>
    };
    let clipped = compute_layout(&clipped_view, &clipped_sheet, RenderTarget::new(200, 100));
    let clip = node_by_id(&clipped, "clip");
    let high = node_by_id(&clipped, "high");
    assert_rect(clip.border_box, Rect::new(20.0, 10.0, 80.0, 60.0));
    assert_rect(high.border_box, Rect::new(50.0, 15.0, 120.0, 50.0));
    assert_eq!(high.clip_rect, clip.border_box);
    assert_eq!(clipped.hit_test(Point::new(60.0, 20.0)), Some(high.id));
    assert_eq!(
        clipped.hit_test(Point::new(110.0, 20.0)),
        Some(clipped.root())
    );
    assert_eq!(clipped.hit_test(Point::new(f32::NAN, 20.0)), None);
    let list = clipped.display_list();
    let command = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if command_matches_node(command, high) => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(command.clip, node_clip(high));
}

#[test]
fn relative_offset_adds_to_ancestor_scroll_without_changing_layout_references() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 60px; height: 50px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .relative { position: relative; left: 7px; top: 5px; width: 20px; height: 20px; padding: 3px; flex-shrink: 0; }
        .tail { width: 40px; height: 100px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll">
                <Panel id="relative" class="relative" />
                <Panel id="tail" class="tail" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let scroll_path = node_by_id(&base, "scroll").source_path.clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 20.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 80),
        &offsets,
    );
    let base_relative = node_by_id(&base, "relative");
    let relative = node_by_id(&tree, "relative");

    assert_point(relative.relative_offset, Point::new(7.0, 5.0));
    assert_point(relative.relative_offset, base_relative.relative_offset);
    assert_rect(relative.border_box, Rect::new(7.0, -15.0, 20.0, 20.0));
    assert_rect(relative.content_box, Rect::new(10.0, -12.0, 14.0, 14.0));
    assert_rect(
        node_by_id(&tree, "tail").border_box,
        Rect::new(0.0, 0.0, 40.0, 100.0),
    );
    assert_eq!(relative.border_box.width, base_relative.border_box.width);
    assert_eq!(relative.border_box.height, base_relative.border_box.height);
    assert_geometry_safe(&tree);
}
