use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, AlignItems, LayoutNode,
    LayoutTree, Length, Position, ScrollOffset, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, Transform, ViewNode, ZIndex,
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
        if node.local_border_box.width > 0.0 && node.local_border_box.height > 0.0 {
            assert!(node.local_content_box.x >= node.local_border_box.x - 1e-3);
            assert!(node.local_content_box.y >= node.local_border_box.y - 1e-3);
            assert!(node.local_content_box.right() <= node.local_border_box.right() + 1e-3);
            assert!(node.local_content_box.bottom() <= node.local_border_box.bottom() + 1e-3);
        }
        if node.content_box.width > 0.0 && node.content_box.height > 0.0 {
            assert!(node.content_box.x >= node.border_box.x - 1e-3);
            assert!(node.content_box.y >= node.border_box.y - 1e-3);
            assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
            assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
        }
    }
}

#[test]
fn absolute_uses_nearest_static_transform_ancestor_content_box() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { position: relative; width: 300px; height: 180px; padding: 5px; flex-shrink: 0; align-items: flex-start; }
        .transform_anchor { width: 200px; height: 120px; padding: 10px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .static_middle { width: 40px; height: 20px; flex-shrink: 0; align-items: flex-start; }
        .target { position: absolute; left: 10%; top: 20%; width: 50%; height: 25%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="transform_anchor" class="transform_anchor">
                    <Row class="static_middle"><Panel id="target" class="target" /></Row>
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let transform_anchor = node_by_id(&tree, "transform_anchor");
    let target = node_by_id(&tree, "target");

    assert_rect(
        transform_anchor.content_box,
        Rect::new(15.0, 15.0, 180.0, 100.0),
    );
    assert_rect(target.border_box, Rect::new(33.0, 35.0, 90.0, 25.0));
    assert_geometry_safe(&tree);
}

#[test]
fn absolute_chooses_nearest_positioned_or_transform_ancestor_by_path_order() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="inner" class="inner"><Panel id="target" class="target" /></Row>
            </Row>
        </Row>
    };
    let relative_nearer = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { width: 240px; height: 140px; padding: 10px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .inner { position: relative; width: 150px; height: 80px; padding: 5px; flex-shrink: 0; align-items: flex-start; }
        .target { position: absolute; left: 10%; top: 10%; width: 50%; height: 50%; }
    " };
    let transform_nearer = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { position: relative; width: 240px; height: 140px; padding: 10px; flex-shrink: 0; align-items: flex-start; }
        .inner { width: 150px; height: 80px; padding: 5px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .target { position: absolute; left: 10%; top: 10%; width: 50%; height: 50%; }
    " };
    let relative_tree = compute_layout(&view_node, &relative_nearer, RenderTarget::new(320, 200));
    let transform_tree = compute_layout(&view_node, &transform_nearer, RenderTarget::new(320, 200));
    let relative_target = node_by_id(&relative_tree, "target");
    let transform_target = node_by_id(&transform_tree, "target");

    assert_rect(
        node_by_id(&relative_tree, "inner").content_box,
        Rect::new(15.0, 15.0, 140.0, 70.0),
    );
    assert_rect(
        node_by_id(&transform_tree, "inner").content_box,
        Rect::new(15.0, 15.0, 140.0, 70.0),
    );
    assert_rect(
        relative_target.border_box,
        Rect::new(29.0, 22.0, 70.0, 35.0),
    );
    assert_rect(
        transform_target.border_box,
        Rect::new(29.0, 22.0, 70.0, 35.0),
    );
    assert_geometry_safe(&relative_tree);
    assert_geometry_safe(&transform_tree);
}

#[test]
fn absolute_self_transform_is_not_own_containing_block_while_root_transform_is_candidate() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="middle" class="middle"><Panel id="target" class="target" /></Row>
        </Row>
    };
    let root_transformed = style! { "
        .root { width: 300px; height: 200px; padding: 10px; align-items: flex-start; transform: translate(0px, 0px); }
        .middle { width: 100px; height: 60px; padding: 5px; flex-shrink: 0; align-items: flex-start; }
        .target { position: absolute; left: 25%; top: 25%; width: 50%; height: 50%; transform: translate(20px, 10px); }
    " };
    let root_untransformed = style! { "
        .root { width: 300px; height: 200px; padding: 10px; align-items: flex-start; }
        .middle { width: 100px; height: 60px; padding: 5px; flex-shrink: 0; align-items: flex-start; }
        .target { position: absolute; left: 25%; top: 25%; width: 50%; height: 50%; transform: translate(20px, 10px); }
    " };
    let target_without_transform = style! { "
        .root { width: 300px; height: 200px; padding: 10px; align-items: flex-start; }
        .middle { width: 100px; height: 60px; padding: 5px; flex-shrink: 0; align-items: flex-start; }
        .target { position: absolute; left: 25%; top: 25%; width: 50%; height: 50%; }
    " };
    let transformed_tree =
        compute_layout(&view_node, &root_transformed, RenderTarget::new(320, 200));
    let untransformed_tree =
        compute_layout(&view_node, &root_untransformed, RenderTarget::new(320, 200));
    let plain_tree = compute_layout(
        &view_node,
        &target_without_transform,
        RenderTarget::new(320, 200),
    );

    assert_rect(
        node_by_id(&transformed_tree, "target").border_box,
        Rect::new(100.0, 65.0, 140.0, 90.0),
    );
    assert_rect(
        node_by_id(&untransformed_tree, "target").border_box,
        Rect::new(100.0, 60.0, 160.0, 100.0),
    );
    assert_rect(
        node_by_id(&plain_tree, "target").border_box,
        Rect::new(80.0, 50.0, 160.0, 100.0),
    );
    assert_eq!(
        node_by_id(&untransformed_tree, "target").translate,
        Point::new(20.0, 10.0)
    );
    assert_eq!(
        node_by_id(&untransformed_tree, "target").border_box.width,
        node_by_id(&plain_tree, "target").border_box.width
    );
    assert_eq!(
        node_by_id(&untransformed_tree, "target").border_box.height,
        node_by_id(&plain_tree, "target").border_box.height
    );
    assert_eq!(
        node_by_id(&untransformed_tree, "target").border_box.x - 20.0,
        node_by_id(&plain_tree, "target").border_box.x
    );
    assert_eq!(
        node_by_id(&untransformed_tree, "target").border_box.y - 10.0,
        node_by_id(&plain_tree, "target").border_box.y
    );
    assert_geometry_safe(&transformed_tree);
    assert_geometry_safe(&untransformed_tree);
    assert_geometry_safe(&plain_tree);
}

#[test]
fn fixed_uses_nearest_transform_ancestor_content_box() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { width: 240px; height: 160px; padding: 6px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .nearest { width: 180px; height: 120px; padding: 10px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .target { position: fixed; left: 10%; top: 20%; width: 50%; height: 25%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="nearest" class="nearest"><Panel id="target" class="target" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let nearest = node_by_id(&tree, "nearest");
    let target = node_by_id(&tree, "target");

    assert_rect(nearest.content_box, Rect::new(16.0, 16.0, 160.0, 100.0));
    assert_rect(target.border_box, Rect::new(32.0, 36.0, 80.0, 25.0));
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_without_transform_ancestor_uses_viewport() {
    for ancestor in [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Sticky,
    ] {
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
                    width: Some(Length::Px(240.0)),
                    height: Some(Length::Px(140.0)),
                    padding: Some(10.0),
                    ..Style::default()
                },
            ),
            class_rule(
                "target",
                Style {
                    position: Some(Position::Fixed),
                    left: Some(rgui_lang::Inset::Percent(10.0)),
                    top: Some(rgui_lang::Inset::Percent(20.0)),
                    width: Some(Length::Percent(50.0)),
                    height: Some(Length::Percent(25.0)),
                    ..Style::default()
                },
            ),
        ]);
        let view_node: ViewNode<()> = view! {
            <Row class="root"><Row class="anchor"><Panel id="target" class="target" /></Row></Row>
        };
        let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
        assert_rect(
            node_by_id(&tree, "target").border_box,
            Rect::new(32.0, 40.0, 160.0, 50.0),
        );
        assert_geometry_safe(&tree);
    }
}

#[test]
fn fixed_root_and_fixed_self_transform_are_descendant_candidates() {
    let root_sheet = style! { "
        .root { width: 320px; height: 200px; padding: 10px; align-items: flex-start; transform: translate(0px, 0px); }
        .target { position: fixed; left: 10%; top: 20%; width: 50%; height: 25%; }
    " };
    let root_view: ViewNode<()> = view! {
        <Row class="root"><Panel id="target" class="target" /></Row>
    };
    let root_tree = compute_layout(&root_view, &root_sheet, RenderTarget::new(320, 200));
    assert_rect(
        node_by_id(&root_tree, "target").border_box,
        Rect::new(40.0, 46.0, 150.0, 45.0),
    );

    let nested_sheet = style! { "
        .root { width: 320px; height: 200px; padding: 20px; align-items: flex-start; transform: translate(0px, 0px); }
        .fixed_parent { position: fixed; left: 10px; top: 10px; width: 200px; height: 120px; padding: 10px; align-items: flex-start; transform: translate(0px, 0px); }
        .absolute_child { position: absolute; left: 10%; top: 20%; width: 50%; height: 25%; }
        .nested_fixed { position: fixed; left: 10%; top: 60%; width: 25%; height: 20%; }
    " };
    let nested_view: ViewNode<()> = view! {
        <Row class="root">
            <Row id="fixed_parent" class="fixed_parent">
                <Panel id="absolute_child" class="absolute_child" />
                <Panel id="nested_fixed" class="nested_fixed" />
            </Row>
        </Row>
    };
    let nested_tree = compute_layout(&nested_view, &nested_sheet, RenderTarget::new(320, 200));
    let fixed_parent = node_by_id(&nested_tree, "fixed_parent");
    assert_rect(fixed_parent.border_box, Rect::new(30.0, 30.0, 200.0, 120.0));
    assert_rect(
        fixed_parent.content_box,
        Rect::new(40.0, 40.0, 180.0, 100.0),
    );
    assert_rect(
        node_by_id(&nested_tree, "absolute_child").border_box,
        Rect::new(58.0, 60.0, 90.0, 25.0),
    );
    assert_rect(
        node_by_id(&nested_tree, "nested_fixed").border_box,
        Rect::new(58.0, 100.0, 45.0, 20.0),
    );
    assert_geometry_safe(&root_tree);
    assert_geometry_safe(&nested_tree);
}

#[test]
fn zero_size_transform_containing_block_does_not_fall_back() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { position: relative; width: 240px; height: 140px; padding: 10px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .zero { width: 20px; height: 20px; padding: 10px; flex-shrink: 0; transform: translate(0px, 0px); align-items: flex-start; }
        .absolute_child { position: absolute; left: 50%; top: 50%; width: 50%; height: 50%; }
        .fixed_child { position: fixed; left: 50%; top: 50%; width: 50%; height: 50%; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="zero" class="zero">
                    <Panel id="absolute_child" class="absolute_child" />
                    <Panel id="fixed_child" class="fixed_child" />
                </Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let zero = node_by_id(&tree, "zero");
    let absolute = node_by_id(&tree, "absolute_child");
    let fixed = node_by_id(&tree, "fixed_child");

    assert_rect(zero.content_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect(zero.local_content_box, Rect::new(10.0, 10.0, 0.0, 0.0));
    assert_rect(absolute.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_rect(fixed.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(
        zero.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(10.0, 10.0))
    );
    assert_eq!(
        absolute.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(20.0, 20.0))
    );
    assert_eq!(
        fixed.local_to_final.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(20.0, 20.0))
    );
    assert_point(absolute.relative_offset, Point::new(0.0, 0.0));
    assert_point(fixed.relative_offset, Point::new(0.0, 0.0));
    assert_geometry_safe(&tree);
}

#[test]
fn sticky_scroll_reference_crosses_fixed_ancestor_only_with_effective_transform() {
    let base = style! { "
        .root { width: 200px; height: 160px; flex-direction: column; align-items: flex-start; }
        .outer { width: 100px; height: 50px; flex-shrink: 0; overflow: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; }
        .fixed_box { position: fixed; left: 0px; top: 0px; width: 100px; height: 120px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .spacer { width: 40px; height: 60px; flex-shrink: 0; }
        .sticky { position: sticky; bottom: 10px; width: 40px; height: 20px; flex-shrink: 0; }
    " };
    let transformed = StyleSheet::merge([
        base.clone(),
        StyleSheet::new(vec![class_rule(
            "outer",
            Style {
                transform: Some(rgui_lang::Transform::Translate {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Panel id="tall" class="tall" />
                <Column id="fixed_box" class="fixed_box">
                    <Panel id="spacer" class="spacer" />
                    <Panel id="sticky" class="sticky" />
                </Column>
            </Column>
        </Column>
    };
    let baseline_tree = compute_layout(&view_node, &base, RenderTarget::new(200, 160));
    let transformed_tree = compute_layout(&view_node, &transformed, RenderTarget::new(200, 160));

    assert_rect(
        node_by_id(&baseline_tree, "sticky").border_box,
        Rect::new(0.0, 60.0, 40.0, 20.0),
    );
    assert_rect(
        node_by_id(&baseline_tree, "fixed_box").clip_rect,
        Rect::new(0.0, 0.0, 200.0, 160.0),
    );
    assert_rect(
        node_by_id(&transformed_tree, "sticky").border_box,
        Rect::new(0.0, 20.0, 40.0, 20.0),
    );
    assert_rect(
        node_by_id(&transformed_tree, "fixed_box").clip_rect,
        Rect::new(0.0, 0.0, 100.0, 50.0),
    );
    assert_geometry_safe(&baseline_tree);
    assert_geometry_safe(&transformed_tree);
}

#[test]
fn auto_transform_context_display_and_hit_follow_final_stacking_and_clip() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .outside_neg { position: absolute; left: 10px; top: 10px; width: 100px; height: 80px; z-index: -1; background-color: #111111; }
        .ctx { position: relative; left: 20px; top: 20px; width: 100px; height: 80px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; transform: translate(0px, 0px); }
        .ctx_neg { position: absolute; left: 10px; top: 10px; width: 70px; height: 40px; z-index: -2; background-color: #ff0000; }
        .ctx_normal { position: absolute; left: 15px; top: 15px; width: 70px; height: 40px; background-color: #00ff00; }
        .ctx_pos { position: absolute; left: 20px; top: 20px; width: 70px; height: 40px; z-index: 10; background-color: #0000ff; }
        .ctx_invisible { position: absolute; left: 120px; top: 0px; width: 30px; height: 30px; z-index: 20; background-color: #ffff00; }
        .outside_pos { position: absolute; left: 20px; top: 45px; width: 100px; height: 35px; z-index: 3; background-color: #00ffff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="outside_neg" class="outside_neg" />
            <Column id="ctx" class="ctx">
                <Panel id="ctx_neg" class="ctx_neg" />
                <Panel id="ctx_normal" class="ctx_normal" />
                <Panel id="ctx_pos" class="ctx_pos" />
                <Panel id="ctx_invisible" class="ctx_invisible" />
            </Column>
            <Panel id="outside_pos" class="outside_pos" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let ctx = node_by_id(&tree, "ctx");
    let ctx_neg = node_by_id(&tree, "ctx_neg");
    let ctx_normal = node_by_id(&tree, "ctx_normal");
    let ctx_pos = node_by_id(&tree, "ctx_pos");
    let ctx_invisible = node_by_id(&tree, "ctx_invisible");
    let outside_neg = node_by_id(&tree, "outside_neg");
    let outside_pos = node_by_id(&tree, "outside_pos");

    assert_eq!(ctx.z_index, ZIndex::Auto);
    assert!(ctx.stacking_context);
    assert!(!ctx_invisible.visible);
    assert!(outside_neg.stacking_order < ctx.stacking_order);
    assert!(ctx.stacking_order < ctx_neg.stacking_order);
    assert!(ctx_neg.stacking_order < ctx_normal.stacking_order);
    assert!(ctx_normal.stacking_order < ctx_pos.stacking_order);
    assert!(ctx_pos.stacking_order < outside_pos.stacking_order);
    assert_eq!(ctx_invisible.clip_rect, ctx.border_box);

    let commands = tree.display_list().commands;
    let fills: Vec<_> = commands
        .iter()
        .filter(|command| matches!(command, DrawCommand::FillRect(_)))
        .collect();
    let expected_nodes = [outside_neg, ctx_neg, ctx_normal, ctx_pos, outside_pos];
    assert_eq!(fills.len(), expected_nodes.len());
    assert!(expected_nodes
        .iter()
        .zip(fills.iter())
        .all(|(node, command)| command_matches_node(command, node)));
    assert!(!commands
        .iter()
        .any(|command| command_matches_node(command, ctx_invisible)));

    assert_eq!(
        tree.hit_test(Point::new(32.0, 32.0)),
        Some(ctx_neg.id),
        "the negative child stays inside the atomic context"
    );
    assert_eq!(
        tree.hit_test(Point::new(36.0, 36.0)),
        Some(ctx_normal.id),
        "the normal-flow child orders after the negative child"
    );
    assert_eq!(
        tree.hit_test(Point::new(105.0, 42.0)),
        Some(ctx_pos.id),
        "the high-z child stays inside the context"
    );
    assert_eq!(
        tree.hit_test(Point::new(65.0, 50.0)),
        Some(outside_pos.id),
        "an external positive sibling paints above the whole atomic context"
    );
    assert_ne!(
        tree.hit_test(Point::new(155.0, 30.0)),
        Some(ctx_invisible.id),
        "a clipped invisible descendant cannot be hit"
    );
    assert_geometry_safe(&tree);
}

#[test]
fn transform_containment_preserves_flow_tree_scroll_and_sticky_inputs() {
    let base = style! { "
        .root { width: 320px; height: 220px; flex-direction: column; align-items: flex-start; }
        .frame { width: 260px; height: 180px; padding: 10px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .badge { width: 40px; height: 20px; flex-shrink: 0; z-index: 2; }
        .scroller { width: 140px; height: 70px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 150px; flex-shrink: 0; }
        .sticky { position: sticky; top: 10px; width: 60px; height: 20px; flex-shrink: 0; z-index: 1; }
    " };
    let zero = StyleSheet::merge([
        base.clone(),
        StyleSheet::new(vec![class_rule(
            "frame",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(0.0),
                    y: Length::Px(0.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let shifted = StyleSheet::merge([
        base.clone(),
        StyleSheet::new(vec![class_rule(
            "frame",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(25.0),
                    y: Length::Px(-15.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="frame" class="frame">
                <Panel id="badge" class="badge" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
            </Column>
        </Column>
    };
    let target = RenderTarget::new(320, 220);
    let baseline = compute_layout(&view_node, &base, target);
    let zero_tree = compute_layout(&view_node, &zero, target);
    let shifted_tree = compute_layout(&view_node, &shifted, target);

    let assert_same_inputs = |expected: &LayoutTree, actual: &LayoutTree, offset: Point| {
        assert_eq!(actual.nodes().len(), expected.nodes().len());
        for (before, after) in expected.nodes().iter().zip(actual.nodes()) {
            assert_eq!(after.id, before.id);
            assert_eq!(after.parent, before.parent);
            assert_eq!(after.children, before.children);
            assert_eq!(after.tag, before.tag);
            assert_eq!(after.source_id, before.source_id);
            assert_eq!(after.source_path, before.source_path);
            assert_eq!(after.position, before.position);
            assert_eq!(after.overflow, before.overflow);
            assert_eq!(after.overflow_x, before.overflow_x);
            assert_eq!(after.overflow_y, before.overflow_y);
            assert_eq!(after.overflow_clip_margin, before.overflow_clip_margin);
            assert_eq!(after.z_index, before.z_index);
            assert_eq!(after.relative_offset, before.relative_offset);
            assert_eq!(after.border_box.width, before.border_box.width);
            assert_eq!(after.border_box.height, before.border_box.height);
            assert_eq!(after.content_box.width, before.content_box.width);
            assert_eq!(after.content_box.height, before.content_box.height);
            let expected_offset = if after.source_id.as_deref() == Some("root") {
                Point::new(0.0, 0.0)
            } else {
                offset
            };
            assert_rect(
                after.border_box,
                Rect::new(
                    before.border_box.x + expected_offset.x,
                    before.border_box.y + expected_offset.y,
                    before.border_box.width,
                    before.border_box.height,
                ),
            );
            assert_rect(
                after.content_box,
                Rect::new(
                    before.content_box.x + expected_offset.x,
                    before.content_box.y + expected_offset.y,
                    before.content_box.width,
                    before.content_box.height,
                ),
            );
        }
    };
    assert_same_inputs(&baseline, &zero_tree, Point::new(0.0, 0.0));
    assert_same_inputs(&baseline, &shifted_tree, Point::new(25.0, -15.0));
    assert!(!node_by_id(&baseline, "frame").stacking_context);
    assert!(node_by_id(&zero_tree, "frame").stacking_context);
    assert!(node_by_id(&shifted_tree, "frame").stacking_context);

    let scroller_path = node_by_id(&baseline, "scroller").source_path.clone();
    for requested_y in [40.0, 999.0] {
        let requested = BTreeMap::from([(
            scroller_path.clone(),
            ScrollOffset {
                x: 0.0,
                y: requested_y,
            },
        )]);
        let baseline_scrolled =
            compute_layout_with_scroll_offsets(&view_node, &base, target, &requested);
        let zero_scrolled =
            compute_layout_with_scroll_offsets(&view_node, &zero, target, &requested);
        let shifted_scrolled =
            compute_layout_with_scroll_offsets(&view_node, &shifted, target, &requested);
        let expected = baseline_scrolled
            .applied_scroll_offset(&scroller_path)
            .unwrap();
        assert_eq!(
            zero_scrolled.applied_scroll_offset(&scroller_path).unwrap(),
            expected
        );
        assert_eq!(
            shifted_scrolled
                .applied_scroll_offset(&scroller_path)
                .unwrap(),
            expected
        );
        assert_same_inputs(&baseline_scrolled, &zero_scrolled, Point::new(0.0, 0.0));
        assert_same_inputs(
            &baseline_scrolled,
            &shifted_scrolled,
            Point::new(25.0, -15.0),
        );
    }
    assert_geometry_safe(&baseline);
    assert_geometry_safe(&zero_tree);
    assert_geometry_safe(&shifted_tree);
}

#[test]
fn fixed_under_transform_ancestor_keeps_ancestor_scroll_and_clip_accumulation() {
    let base = style! { "
        .root { width: 320px; height: 200px; flex-direction: column; align-items: flex-start; }
        .scroller { width: 240px; height: 120px; padding: 10px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .clip_anchor { position: relative; left: 30px; top: 20px; width: 120px; height: 70px; padding: 10px; flex-shrink: 0; overflow: clip; }
        .tall { width: 20px; height: 200px; flex-shrink: 0; }
        .fixed { position: fixed; left: 150px; top: 50px; width: 40px; height: 30px; background-color: #00ff00; }
        .outside_fixed { position: fixed; left: 180px; top: 20px; width: 30px; height: 20px; z-index: 5; background-color: #ff00ff; }
    " };
    let transformed = StyleSheet::merge([
        base.clone(),
        StyleSheet::new(vec![class_rule(
            "clip_anchor",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(15.0),
                    y: Length::Px(5.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let moved_into_clip = StyleSheet::merge([
        transformed.clone(),
        StyleSheet::new(vec![class_rule(
            "fixed",
            Style {
                transform: Some(Transform::Translate {
                    x: Length::Px(-100.0),
                    y: Length::Px(-40.0),
                }),
                ..Style::default()
            },
        )]),
    ]);
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroller" class="scroller">
                <Column id="clip_anchor" class="clip_anchor">
                    <Panel id="fixed" class="fixed" />
                </Column>
                <Panel id="tall" class="tall" />
                <Panel id="outside_fixed" class="outside_fixed" />
            </Column>
        </Column>
    };
    let target = RenderTarget::new(320, 200);
    let initial = compute_layout(&view_node, &base, target);
    let scroller_path = node_by_id(&initial, "scroller").source_path.clone();
    let requested = BTreeMap::from([(scroller_path.clone(), ScrollOffset { x: 0.0, y: 20.0 })]);
    let baseline = compute_layout_with_scroll_offsets(&view_node, &base, target, &requested);
    let transformed =
        compute_layout_with_scroll_offsets(&view_node, &transformed, target, &requested);
    let moved =
        compute_layout_with_scroll_offsets(&view_node, &moved_into_clip, target, &requested);

    let baseline_fixed = node_by_id(&baseline, "fixed");
    let transformed_fixed = node_by_id(&transformed, "fixed");
    let moved_fixed = node_by_id(&moved, "fixed");
    assert!(baseline.is_fixed_viewport_isolated(baseline_fixed.id));
    assert!(!transformed.is_fixed_viewport_isolated(transformed_fixed.id));
    assert_eq!(
        baseline.applied_scroll_offset(&scroller_path).unwrap().y,
        20.0
    );
    assert_rect(
        baseline_fixed.border_box,
        Rect::new(150.0, 50.0, 40.0, 30.0),
    );
    assert_rect(baseline_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(baseline_fixed.visible);
    assert_eq!(
        baseline.hit_test(Point::new(170.0, 65.0)),
        Some(baseline_fixed.id)
    );

    let anchor = node_by_id(&transformed, "clip_anchor");
    assert_rect(anchor.border_box, Rect::new(55.0, 15.0, 120.0, 70.0));
    assert_rect(anchor.content_box, Rect::new(65.0, 25.0, 100.0, 50.0));
    assert_rect(
        transformed_fixed.border_box,
        Rect::new(215.0, 75.0, 40.0, 30.0),
    );
    assert_eq!(transformed_fixed.clip_rect, anchor.border_box);
    assert!(!transformed_fixed.visible);
    assert_ne!(
        transformed.hit_test(Point::new(235.0, 90.0)),
        Some(transformed_fixed.id)
    );
    assert!(transformed
        .display_list()
        .commands
        .iter()
        .all(|command| !command_matches_node(command, transformed_fixed)));

    assert_rect(moved_fixed.border_box, Rect::new(115.0, 35.0, 40.0, 30.0));
    assert_eq!(moved_fixed.clip_rect, anchor.border_box);
    assert!(moved_fixed.visible);
    assert_eq!(
        moved.hit_test(Point::new(135.0, 50.0)),
        Some(moved_fixed.id)
    );
    assert!(moved
        .display_list()
        .commands
        .iter()
        .any(|command| command_matches_node(command, moved_fixed)));
    assert_geometry_safe(&baseline);
    assert_geometry_safe(&transformed);
    assert_geometry_safe(&moved);
}
