use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, AlignItems, FlexDirection,
    Inset, LayoutNode, LayoutTree, Length, Overflow, Position, ScrollOffset, Selector,
    SelectorPart, Style, StyleRule, StyleSheet, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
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
    }
}

fn command_clip_matches_visible_node(tree: &LayoutTree) {
    for command in tree.display_list().commands {
        let (rect, clip) = match command {
            DrawCommand::FillRect(fill) => (fill.rect, fill.clip),
            DrawCommand::StrokeRect(stroke) => (stroke.rect, stroke.clip),
        };
        assert!(tree.nodes().iter().any(|node| {
            node.visible && node.border_box == rect && clip == Some(Clip::new(node.clip_rect))
        }));
    }
}

fn has_command_for_rect(tree: &LayoutTree, rect: Rect) -> bool {
    tree.display_list().commands.iter().any(|command| {
        let command_rect = match command {
            DrawCommand::FillRect(fill) => fill.rect,
            DrawCommand::StrokeRect(stroke) => stroke.rect,
        };
        command_rect == rect
    })
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

#[test]
fn layout_node_exposes_clip_margin_and_five_variant_projection() {
    let sheet = style! { "
        .root { width: 200px; height: 140px; align-items: flex-start; flex-direction: column; }
        .cxv { width: 20px; height: 20px; overflow-x: clip; overflow-y: visible; flex-shrink: 0; }
        .vxc { width: 20px; height: 20px; overflow-x: visible; overflow-y: clip; flex-shrink: 0; }
        .cxh { width: 20px; height: 20px; overflow-x: clip; overflow-y: hidden; flex-shrink: 0; }
        .cxs { width: 20px; height: 20px; overflow-x: clip; overflow-y: scroll; flex-shrink: 0; }
        .margin { width: 20px; height: 20px; overflow: clip; overflow-clip-margin: 12px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="cxv" class="cxv" />
            <Panel id="vxc" class="vxc" />
            <Panel id="cxh" class="cxh" />
            <Panel id="cxs" class="cxs" />
            <Panel id="margin" class="margin" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 140));
    let cxv = node_by_id(&tree, "cxv");
    let vxc = node_by_id(&tree, "vxc");
    let cxh = node_by_id(&tree, "cxh");
    let cxs = node_by_id(&tree, "cxs");
    let margin = node_by_id(&tree, "margin");

    assert_eq!(
        (cxv.overflow_x, cxv.overflow_y, cxv.overflow),
        (Overflow::Clip, Overflow::Visible, Overflow::Clip)
    );
    assert_eq!(
        (vxc.overflow_x, vxc.overflow_y, vxc.overflow),
        (Overflow::Visible, Overflow::Clip, Overflow::Clip)
    );
    assert_eq!(
        (cxh.overflow_x, cxh.overflow_y, cxh.overflow),
        (Overflow::Clip, Overflow::Hidden, Overflow::Hidden)
    );
    assert_eq!(
        (cxs.overflow_x, cxs.overflow_y, cxs.overflow),
        (Overflow::Clip, Overflow::Scroll, Overflow::Scroll)
    );
    assert_eq!(tree.nodes()[0].overflow_clip_margin, 0.0);
    assert_eq!(margin.overflow_clip_margin, 12.0);
}

#[test]
fn clip_margin_expands_only_valid_clip_axes_across_five_variants() {
    let sheet = style! { "
        .root { width: 600px; height: 120px; padding: 20px; gap: 10px; align-items: flex-start; }
        .clip_visible { width: 60px; height: 40px; flex-shrink: 0; overflow-x: clip; overflow-y: visible; overflow-clip-margin: 10px; align-items: flex-start; flex-direction: column; }
        .clip_hidden { width: 60px; height: 40px; flex-shrink: 0; overflow-x: clip; overflow-y: hidden; overflow-clip-margin: 10px; align-items: flex-start; flex-direction: column; }
        .clip_scroll { width: 60px; height: 40px; flex-shrink: 0; overflow-x: clip; overflow-y: scroll; overflow-clip-margin: 10px; align-items: flex-start; flex-direction: column; }
        .clip_auto { width: 60px; height: 40px; flex-shrink: 0; overflow-x: clip; overflow-y: auto; overflow-clip-margin: 10px; align-items: flex-start; flex-direction: column; }
        .clip_clip { width: 60px; height: 40px; flex-shrink: 0; overflow-x: clip; overflow-y: clip; overflow-clip-margin: 10px; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 80px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="cv" class="clip_visible"><Panel id="cv_target" class="target" /></Column>
            <Column id="ch" class="clip_hidden"><Panel id="ch_target" class="target" /></Column>
            <Column id="cs" class="clip_scroll"><Panel id="cs_target" class="target" /></Column>
            <Column id="ca" class="clip_auto"><Panel id="ca_target" class="target" /></Column>
            <Column id="cc" class="clip_clip"><Panel id="cc_target" class="target" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(600, 120));

    for (id, aggregate, clip_rect) in [
        ("cv", Overflow::Clip, Rect::new(10.0, 0.0, 80.0, 120.0)),
        ("ch", Overflow::Hidden, Rect::new(80.0, 20.0, 80.0, 40.0)),
        ("cs", Overflow::Scroll, Rect::new(150.0, 20.0, 80.0, 40.0)),
        ("ca", Overflow::Auto, Rect::new(220.0, 20.0, 80.0, 40.0)),
        ("cc", Overflow::Clip, Rect::new(290.0, 10.0, 80.0, 60.0)),
    ] {
        let container = node_by_id(&tree, id);
        let target = node_by_id(&tree, &format!("{id}_target"));
        assert_eq!(container.overflow, aggregate);
        assert_eq!(container.overflow_clip_margin, 10.0);
        assert_rect(target.clip_rect, clip_rect);
        assert!(target.visible);
    }
    assert_geometry_safe(&tree);
}

#[test]
fn clip_container_does_not_clip_itself_and_nested_clip_intervals_intersect_per_axis() {
    let sheet = style! { "
        .root { width: 300px; height: 220px; align-items: flex-start; flex-direction: column; }
        .outer { width: 100px; height: 80px; overflow: clip; overflow-clip-margin: 20px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { position: relative; left: 70px; top: 50px; width: 50px; height: 30px; overflow: clip; overflow-clip-margin: 15px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .leaf { width: 120px; height: 60px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(300, 220));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");

    assert_rect(outer.border_box, Rect::new(0.0, 0.0, 100.0, 80.0));
    assert_rect(outer.clip_rect, Rect::new(0.0, 0.0, 300.0, 220.0));
    assert_rect(inner.border_box, Rect::new(70.0, 50.0, 50.0, 30.0));
    assert_rect(inner.clip_rect, Rect::new(0.0, 0.0, 120.0, 100.0));
    assert_rect(leaf.border_box, Rect::new(70.0, 50.0, 120.0, 60.0));
    assert_rect(leaf.clip_rect, Rect::new(55.0, 35.0, 65.0, 60.0));
    assert_eq!(outer.parent, Some(tree.root()));
    assert_eq!(inner.parent, Some(outer.id));
    assert_eq!(leaf.parent, Some(inner.id));
    assert_eq!(outer.source_path, vec![0]);
    assert_eq!(inner.source_path, vec![0, 0]);
    assert_eq!(leaf.source_path, vec![0, 0, 0]);
    assert!(outer.visible && inner.visible && leaf.visible);
    assert_geometry_safe(&tree);
}

#[test]
fn relative_absolute_and_sticky_descendants_consume_clip_margin_after_visual_offsets() {
    let positioned_expanded_sheet = style! { "
        .root { width: 260px; height: 160px; align-items: flex-start; flex-direction: column; }
        .clip { position: relative; left: 40px; top: 30px; width: 60px; height: 60px; overflow: clip; overflow-clip-margin: 15px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .relative { position: relative; left: 70px; width: 60px; height: 20px; flex-shrink: 0; background-color: #112233; }
        .absolute { position: absolute; left: 70px; top: 60px; width: 40px; height: 30px; background-color: #445566; }
    " };
    let positioned_collapsed_sheet = style! { "
        .root { width: 260px; height: 160px; align-items: flex-start; flex-direction: column; }
        .clip { position: relative; left: 40px; top: 30px; width: 60px; height: 60px; overflow: clip; overflow-clip-margin: 0px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .relative { position: relative; left: 70px; width: 60px; height: 20px; flex-shrink: 0; background-color: #112233; }
        .absolute { position: absolute; left: 70px; top: 60px; width: 40px; height: 30px; background-color: #445566; }
    " };
    let positioned_view: ViewNode<()> = view! {
        <Column class="root"><Column id="clip" class="clip"><Panel id="relative" class="relative" /><Panel id="absolute" class="absolute" /></Column></Column>
    };
    let expanded = compute_layout(
        &positioned_view,
        &positioned_expanded_sheet,
        RenderTarget::new(260, 160),
    );
    let collapsed = compute_layout(
        &positioned_view,
        &positioned_collapsed_sheet,
        RenderTarget::new(260, 160),
    );

    for id in ["clip", "relative", "absolute"] {
        assert_rect(
            node_by_id(&expanded, id).border_box,
            node_by_id(&collapsed, id).border_box,
        );
    }
    let relative = node_by_id(&expanded, "relative");
    let absolute = node_by_id(&expanded, "absolute");
    assert_rect(relative.border_box, Rect::new(110.0, 30.0, 60.0, 20.0));
    assert_rect(absolute.border_box, Rect::new(110.0, 90.0, 40.0, 30.0));
    assert_rect(relative.clip_rect, Rect::new(25.0, 15.0, 90.0, 90.0));
    assert_rect(absolute.clip_rect, Rect::new(25.0, 15.0, 90.0, 90.0));
    assert!(relative.visible && absolute.visible);
    assert!(!node_by_id(&collapsed, "relative").visible);
    assert!(!node_by_id(&collapsed, "absolute").visible);

    let sticky_expanded_sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .spacer { width: 60px; height: 1px; flex-shrink: 0; }
        .clip { width: 100px; height: 60px; overflow: clip; overflow-clip-margin: 20px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .sticky { position: sticky; left: 10px; top: 20px; width: 30px; height: 20px; flex-shrink: 0; }
    " };
    let sticky_collapsed_sheet = style! { "
        .root { width: 240px; height: 160px; align-items: flex-start; }
        .spacer { width: 60px; height: 1px; flex-shrink: 0; }
        .clip { width: 100px; height: 60px; overflow: clip; overflow-clip-margin: 0px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .sticky { position: sticky; left: 10px; top: 20px; width: 30px; height: 20px; flex-shrink: 0; }
    " };
    let sticky_view: ViewNode<()> = view! {
        <Row class="root"><Panel class="spacer" /><Row id="clip" class="clip"><Panel id="sticky" class="sticky" /></Row></Row>
    };
    let sticky_expanded = compute_layout(
        &sticky_view,
        &sticky_expanded_sheet,
        RenderTarget::new(240, 160),
    );
    let sticky_collapsed = compute_layout(
        &sticky_view,
        &sticky_collapsed_sheet,
        RenderTarget::new(240, 160),
    );
    let sticky = node_by_id(&sticky_expanded, "sticky");
    assert_rect(
        sticky.border_box,
        node_by_id(&sticky_collapsed, "sticky").border_box,
    );
    assert_rect(sticky.border_box, Rect::new(60.0, 20.0, 30.0, 20.0));
    assert_rect(sticky.clip_rect, Rect::new(40.0, 0.0, 140.0, 80.0));
    assert!(sticky.visible);

    let clipped_sticky_expanded_sheet = style! { "
        .root { width: 240px; height: 160px; padding: 20px; align-items: flex-start; }
        .spacer { width: 20px; height: 1px; flex-shrink: 0; }
        .clip { width: 40px; height: 30px; overflow: clip; overflow-clip-margin: 25px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .row { width: 200px; height: 20px; align-items: flex-start; flex-shrink: 0; }
        .sticky_spacer { width: 60px; height: 20px; flex-shrink: 0; }
        .sticky { position: sticky; left: 0px; top: 0px; width: 80px; height: 20px; flex-shrink: 0; background-color: #abcdef; }
    " };
    let clipped_sticky_collapsed_sheet = style! { "
        .root { width: 240px; height: 160px; padding: 20px; align-items: flex-start; }
        .spacer { width: 20px; height: 1px; flex-shrink: 0; }
        .clip { width: 40px; height: 30px; overflow: clip; overflow-clip-margin: 0px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .row { width: 200px; height: 20px; align-items: flex-start; flex-shrink: 0; }
        .sticky_spacer { width: 60px; height: 20px; flex-shrink: 0; }
        .sticky { position: sticky; left: 0px; top: 0px; width: 80px; height: 20px; flex-shrink: 0; background-color: #abcdef; }
    " };
    let clipped_sticky_view: ViewNode<()> = view! {
        <Row class="root"><Panel class="spacer" /><Row id="clip" class="clip"><Row class="row"><Panel class="sticky_spacer" /><Panel id="sticky" class="sticky" /></Row></Row></Row>
    };
    let clipped_expanded = compute_layout(
        &clipped_sticky_view,
        &clipped_sticky_expanded_sheet,
        RenderTarget::new(240, 160),
    );
    let clipped_collapsed = compute_layout(
        &clipped_sticky_view,
        &clipped_sticky_collapsed_sheet,
        RenderTarget::new(240, 160),
    );
    let sticky_expanded_node = node_by_id(&clipped_expanded, "sticky");
    let sticky_collapsed_node = node_by_id(&clipped_collapsed, "sticky");
    assert_rect(
        sticky_expanded_node.border_box,
        Rect::new(100.0, 20.0, 80.0, 20.0),
    );
    assert_rect(
        sticky_expanded_node.border_box,
        sticky_collapsed_node.border_box,
    );
    assert_rect(
        sticky_expanded_node.clip_rect,
        Rect::new(15.0, 0.0, 90.0, 75.0),
    );
    assert!(sticky_expanded_node.visible);
    assert!(!sticky_collapsed_node.visible);
    assert_geometry_safe(&expanded);
    assert_geometry_safe(&sticky_expanded);
    assert_geometry_safe(&clipped_expanded);
}

#[test]
fn fixed_subtrees_escape_ancestor_clip_margin_and_nested_fixed_resets_to_viewport() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer_scroll { width: 100px; height: 80px; overflow: scroll; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .clip { width: 60px; height: 60px; overflow: clip; overflow-clip-margin: 40px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .tail { width: 20px; height: 200px; flex-shrink: 0; }
        .fixed_box { position: fixed; left: 150px; top: 100px; width: 60px; height: 30px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .fixed_child { width: 120px; height: 20px; flex-shrink: 0; align-items: flex-start; }
        .nested_fixed { position: fixed; left: 240px; top: 40px; width: 40px; height: 20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer_scroll" class="outer_scroll">
                <Column id="clip" class="clip">
                    <Column id="fixed_box" class="fixed_box">
                        <Row id="fixed_child" class="fixed_child"><Panel id="nested_fixed" class="nested_fixed" /></Row>
                    </Column>
                </Column>
                <Panel class="tail" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let scroll_path = node_by_id(&base, "outer_scroll").source_path.clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 20.0 })]);
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(320, 200),
        &offsets,
    );
    let clip = node_by_id(&tree, "clip");
    let fixed_box = node_by_id(&tree, "fixed_box");
    let fixed_child = node_by_id(&tree, "fixed_child");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_rect(clip.border_box, Rect::new(0.0, -20.0, 60.0, 60.0));
    assert_rect(fixed_box.border_box, Rect::new(150.0, 100.0, 60.0, 30.0));
    assert_rect(fixed_child.border_box, Rect::new(150.0, 100.0, 120.0, 20.0));
    assert_rect(nested_fixed.border_box, Rect::new(240.0, 40.0, 40.0, 20.0));
    for node in [fixed_box, fixed_child, nested_fixed] {
        assert_rect(node.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
        assert!(node.visible);
    }
    assert_geometry_safe(&tree);
}

#[test]
fn fixed_node_own_clip_margin_still_clips_nonfixed_descendants() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .fixed_box { position: fixed; left: 40px; top: 30px; width: 60px; height: 50px; overflow: clip; overflow-clip-margin: 20px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .flow { width: 120px; height: 20px; flex-shrink: 0; }
        .inner_clip { width: 40px; height: 40px; overflow: clip; overflow-clip-margin: 5px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner_child { width: 90px; height: 20px; flex-shrink: 0; }
        .nested_fixed { position: fixed; left: 200px; top: 140px; width: 40px; height: 30px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="fixed_box" class="fixed_box">
                <Panel id="flow" class="flow" />
                <Column id="inner_clip" class="inner_clip">
                    <Panel id="inner_child" class="inner_child" />
                    <Panel id="nested_fixed" class="nested_fixed" />
                </Column>
            </Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let fixed_box = node_by_id(&tree, "fixed_box");
    let flow = node_by_id(&tree, "flow");
    let inner_clip = node_by_id(&tree, "inner_clip");
    let inner_child = node_by_id(&tree, "inner_child");
    let nested_fixed = node_by_id(&tree, "nested_fixed");

    assert_rect(fixed_box.border_box, Rect::new(40.0, 30.0, 60.0, 50.0));
    assert_rect(fixed_box.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_rect(flow.border_box, Rect::new(40.0, 30.0, 120.0, 20.0));
    assert_rect(flow.clip_rect, Rect::new(20.0, 10.0, 100.0, 90.0));
    assert_rect(inner_clip.border_box, Rect::new(40.0, 50.0, 40.0, 40.0));
    assert_rect(inner_clip.clip_rect, Rect::new(20.0, 10.0, 100.0, 90.0));
    assert_rect(inner_child.border_box, Rect::new(40.0, 50.0, 90.0, 20.0));
    assert_rect(inner_child.clip_rect, Rect::new(35.0, 45.0, 50.0, 50.0));
    assert_rect(nested_fixed.border_box, Rect::new(200.0, 140.0, 40.0, 30.0));
    assert_rect(nested_fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(flow.visible && inner_clip.visible && inner_child.visible && nested_fixed.visible);
    assert_geometry_safe(&tree);
}

#[test]
fn display_commands_and_hit_test_share_final_clip_rect_with_clip_margin() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; padding: 30px; align-items: flex-start; flex-direction: column; }
        .clip { width: 60px; height: 40px; overflow: clip; overflow-clip-margin: 20px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .target { width: 120px; height: 60px; flex-shrink: 0; background-color: #00ff00; border-width: 2px; border-color: #ffffff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="clip" class="clip"><Panel id="target" class="target" /></Column></Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(240, 160));
    let target = node_by_id(&tree, "target");

    assert_rect(target.border_box, Rect::new(30.0, 30.0, 120.0, 60.0));
    assert_rect(target.clip_rect, Rect::new(10.0, 10.0, 100.0, 80.0));
    assert!(target.visible);
    let target_commands: Vec<_> = tree
        .display_list()
        .commands
        .into_iter()
        .filter(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == target.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
        })
        .collect();
    assert_eq!(target_commands.len(), 2);
    assert!(target_commands.iter().all(|command| match command {
        DrawCommand::FillRect(fill) => fill.clip == Some(Clip::new(target.clip_rect)),
        DrawCommand::StrokeRect(stroke) => stroke.clip == Some(Clip::new(target.clip_rect)),
    }));
    command_clip_matches_visible_node(&tree);
    assert_eq!(tree.hit_test(Point::new(50.0, 35.0)), Some(target.id));
    assert_eq!(tree.hit_test(Point::new(105.0, 35.0)), Some(target.id));
    assert_eq!(tree.hit_test(Point::new(110.5, 35.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(15.0, 35.0)), Some(tree.root()));
    assert_geometry_safe(&tree);
}

#[test]
fn empty_clipped_descendant_keeps_geometry_but_has_no_command_or_hit() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; align-items: flex-start; flex-direction: column; }
        .outer { position: relative; left: 50px; top: 20px; width: 30px; height: 30px; overflow: clip; overflow-clip-margin: 10px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { position: relative; left: 60px; top: 30px; width: 20px; height: 20px; overflow: clip; overflow-clip-margin: 5px; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #223344; }
        .leaf { width: 40px; height: 20px; flex-shrink: 0; background-color: #445566; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="leaf" class="leaf" /></Column>
            </Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 120));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");

    assert_rect(outer.border_box, Rect::new(50.0, 20.0, 30.0, 30.0));
    assert_rect(inner.border_box, Rect::new(110.0, 50.0, 20.0, 20.0));
    assert_rect(leaf.border_box, Rect::new(110.0, 50.0, 40.0, 20.0));
    assert_rect(inner.clip_rect, Rect::new(40.0, 10.0, 50.0, 50.0));
    assert_rect(leaf.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!inner.visible && !leaf.visible);
    assert_eq!(inner.parent, Some(outer.id));
    assert_eq!(leaf.parent, Some(inner.id));
    assert_eq!(inner.source_path, vec![0, 0]);
    assert_eq!(leaf.source_path, vec![0, 0, 0]);
    assert!(!has_command_for_rect(&tree, inner.border_box));
    assert!(!has_command_for_rect(&tree, leaf.border_box));
    assert_eq!(tree.hit_test(Point::new(115.0, 55.0)), Some(tree.root()));
    command_clip_matches_visible_node(&tree);
    assert_geometry_safe(&tree);

    let viewport_sheet = style! { "
        .root { width: 80px; height: 80px; align-items: flex-start; flex-direction: column; }
        .overflow { position: relative; left: 100px; top: 10px; width: 20px; height: 20px; overflow: clip; overflow-clip-margin: 5px; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .leaf { width: 30px; height: 10px; flex-shrink: 0; background-color: #778899; }
    " };
    let viewport_view: ViewNode<()> = view! {
        <Column class="root"><Column id="overflow" class="overflow"><Panel id="leaf" class="leaf" /></Column></Column>
    };
    let viewport_tree = compute_layout(&viewport_view, &viewport_sheet, RenderTarget::new(80, 80));
    let viewport_leaf = node_by_id(&viewport_tree, "leaf");
    assert_rect(viewport_leaf.border_box, Rect::new(100.0, 10.0, 30.0, 10.0));
    assert_rect(viewport_leaf.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!viewport_leaf.visible);
    assert_eq!(viewport_leaf.source_path, vec![0, 0]);
    assert!(!has_command_for_rect(
        &viewport_tree,
        viewport_leaf.border_box
    ));
    assert_ne!(
        viewport_tree.hit_test(Point::new(105.0, 15.0)),
        Some(viewport_leaf.id)
    );
    command_clip_matches_visible_node(&viewport_tree);
    assert_geometry_safe(&viewport_tree);
}

#[test]
fn programmatic_clip_margin_is_normalized_for_negative_nan_infinite_and_huge_values() {
    let cases = [
        ("negative", -8.0, 0.0),
        ("nan", f32::NAN, 0.0),
        ("positive_infinity", f32::INFINITY, 0.0),
        ("negative_infinity", f32::NEG_INFINITY, 0.0),
        ("max", f32::MAX, f32::MAX / 4.0),
        ("large", 1.0e30, 1.0e30),
    ];
    let mut rules = vec![class_rule(
        "root",
        Style {
            width: Some(Length::Px(200.0)),
            height: Some(Length::Px(160.0)),
            flex_direction: Some(FlexDirection::Column),
            align_items: Some(AlignItems::FlexStart),
            ..Style::default()
        },
    )];
    for (id, margin, _) in cases {
        rules.push(class_rule(
            id,
            Style {
                width: Some(Length::Px(30.0)),
                height: Some(Length::Px(20.0)),
                flex_shrink: Some(0.0),
                overflow: Some(Overflow::Clip),
                overflow_clip_margin: Some(margin),
                flex_direction: Some(FlexDirection::Column),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ));
    }
    rules.push(class_rule(
        "target",
        Style {
            width: Some(Length::Px(120.0)),
            height: Some(Length::Px(20.0)),
            flex_shrink: Some(0.0),
            ..Style::default()
        },
    ));
    let sheet = StyleSheet::new(rules);
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="negative" class="negative"><Panel class="target" /></Column>
            <Column id="nan" class="nan"><Panel class="target" /></Column>
            <Column id="positive_infinity" class="positive_infinity"><Panel class="target" /></Column>
            <Column id="negative_infinity" class="negative_infinity"><Panel class="target" /></Column>
            <Column id="max" class="max"><Panel class="target" /></Column>
            <Column id="large" class="large"><Panel class="target" /></Column>
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(200, 160));

    for (id, _, expected) in cases {
        let node = node_by_id(&tree, id);
        assert_eq!(node.overflow_clip_margin, expected, "case {id}");
        assert_eq!(node.children.len(), 1, "case {id}");
        let target = tree.node(node.children[0]).unwrap();
        assert!(target.visible, "case {id}");
    }
    assert_geometry_safe(&tree);
}

#[test]
fn zero_viewport_extreme_box_constraints_and_mixed_five_variant_tree_are_finite_and_repeatable() {
    let sheet = StyleSheet::new(vec![
        class_rule(
            "root",
            Style {
                width: Some(Length::Px(f32::MAX)),
                height: Some(Length::Px(f32::INFINITY)),
                min_width: Some(Length::Px(f32::MAX)),
                max_width: Some(Length::Px(f32::NAN)),
                min_height: Some(Length::Percent(f32::MAX)),
                max_height: Some(Length::Px(f32::INFINITY)),
                padding: Some(f32::MAX),
                overflow: Some(Overflow::Clip),
                overflow_clip_margin: Some(f32::MAX),
                flex_direction: Some(FlexDirection::Column),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "nested_clip",
            Style {
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(70.0)),
                padding: Some(f32::INFINITY),
                overflow: Some(Overflow::Clip),
                overflow_clip_margin: Some(1.0e30),
                flex_shrink: Some(0.0),
                flex_direction: Some(FlexDirection::Column),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "mix_clip_visible",
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                overflow_x: Some(Overflow::Clip),
                overflow_y: Some(Overflow::Visible),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                flex_direction: Some(FlexDirection::Column),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "mix_visible_clip",
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                overflow_x: Some(Overflow::Visible),
                overflow_y: Some(Overflow::Clip),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                flex_direction: Some(FlexDirection::Column),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "mix_clip_hidden",
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                overflow_x: Some(Overflow::Clip),
                overflow_y: Some(Overflow::Hidden),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        class_rule(
            "mix_hidden_scroll",
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                overflow_x: Some(Overflow::Hidden),
                overflow_y: Some(Overflow::Scroll),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        class_rule(
            "mix_auto_clip",
            Style {
                width: Some(Length::Px(50.0)),
                height: Some(Length::Px(30.0)),
                overflow_x: Some(Overflow::Auto),
                overflow_y: Some(Overflow::Clip),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        class_rule(
            "relative",
            Style {
                position: Some(Position::Relative),
                width: Some(Length::Px(80.0)),
                height: Some(Length::Px(40.0)),
                left: Some(Inset::Px(f32::MAX)),
                top: Some(Inset::Px(f32::NEG_INFINITY)),
                overflow_x: Some(Overflow::Clip),
                overflow_y: Some(Overflow::Hidden),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        class_rule(
            "absolute",
            Style {
                position: Some(Position::Absolute),
                width: Some(Length::Px(40.0)),
                height: Some(Length::Px(30.0)),
                left: Some(Inset::Px(f32::MAX)),
                right: Some(Inset::Px(f32::NEG_INFINITY)),
                top: Some(Inset::Px(f32::NAN)),
                bottom: Some(Inset::Percent(f32::MAX)),
                ..Style::default()
            },
        ),
        class_rule(
            "sticky",
            Style {
                position: Some(Position::Sticky),
                width: Some(Length::Px(60.0)),
                height: Some(Length::Px(25.0)),
                left: Some(Inset::Px(f32::MAX)),
                top: Some(Inset::Px(f32::MAX)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
        class_rule(
            "fixed",
            Style {
                position: Some(Position::Fixed),
                width: Some(Length::Px(45.0)),
                height: Some(Length::Px(35.0)),
                left: Some(Inset::Px(f32::MAX)),
                top: Some(Inset::Px(f32::NEG_INFINITY)),
                overflow: Some(Overflow::Clip),
                overflow_clip_margin: Some(f32::MAX),
                flex_shrink: Some(0.0),
                flex_direction: Some(FlexDirection::Column),
                align_items: Some(AlignItems::FlexStart),
                ..Style::default()
            },
        ),
        class_rule(
            "leaf",
            Style {
                width: Some(Length::Px(140.0)),
                height: Some(Length::Px(30.0)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
    ]);
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="nested_clip" class="nested_clip">
                <Column id="mix_clip_visible" class="mix_clip_visible">
                    <Column id="relative" class="relative">
                        <Panel id="sticky" class="sticky" />
                        <Panel id="absolute" class="absolute" />
                        <Panel class="leaf" />
                    </Column>
                </Column>
                <Panel id="mix_visible_clip" class="mix_visible_clip"><Panel class="leaf" /></Panel>
                <Panel id="mix_clip_hidden" class="mix_clip_hidden"><Panel class="leaf" /></Panel>
                <Panel id="mix_hidden_scroll" class="mix_hidden_scroll"><Panel class="leaf" /></Panel>
                <Panel id="mix_auto_clip" class="mix_auto_clip"><Panel class="leaf" /></Panel>
                <Column id="fixed" class="fixed"><Panel class="leaf" /></Column>
            </Column>
        </Column>
    };
    let target = RenderTarget::new(0, 0);
    let first = compute_layout(&view_node, &sheet, target);
    let second = compute_layout(&view_node, &sheet, target);

    assert_eq!(first, second);
    assert_geometry_safe(&first);
    assert_eq!(
        node_by_id(&first, "mix_clip_visible").overflow_x,
        Overflow::Clip
    );
    assert_eq!(
        node_by_id(&first, "mix_clip_visible").overflow_y,
        Overflow::Visible
    );
    assert_eq!(
        node_by_id(&first, "mix_visible_clip").overflow_x,
        Overflow::Visible
    );
    assert_eq!(
        node_by_id(&first, "mix_visible_clip").overflow_y,
        Overflow::Clip
    );
    assert_eq!(
        node_by_id(&first, "mix_clip_hidden").overflow_y,
        Overflow::Hidden
    );
    assert_eq!(
        node_by_id(&first, "mix_hidden_scroll").overflow_x,
        Overflow::Hidden
    );
    assert_eq!(
        node_by_id(&first, "mix_hidden_scroll").overflow_y,
        Overflow::Scroll
    );
    assert_eq!(
        node_by_id(&first, "mix_auto_clip").overflow_x,
        Overflow::Auto
    );
    assert_eq!(
        node_by_id(&first, "mix_auto_clip").overflow_y,
        Overflow::Clip
    );
    assert!(first.nodes().iter().all(|node| !node.visible));
}

#[test]
fn clip_margin_defaults_preserve_four_variant_and_zero_offset_baseline() {
    let sheet = style! { "
        .root { width: 220px; height: 160px; align-items: flex-start; flex-direction: column; background-color: #000000; }
        .visible { width: 80px; height: 20px; overflow: visible; flex-shrink: 0; align-items: flex-start; }
        .hidden { width: 80px; height: 30px; overflow: hidden; flex-shrink: 0; align-items: flex-start; }
        .scroll { width: 80px; height: 30px; overflow: scroll; flex-shrink: 0; align-items: flex-start; }
        .auto { width: 80px; height: 30px; overflow: auto; flex-shrink: 0; align-items: flex-start; }
        .target { width: 140px; height: 15px; flex-shrink: 0; background-color: #336699; }
        .outside { position: relative; left: 300px; width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="visible" class="visible"><Panel class="target" /></Column>
            <Column id="hidden" class="hidden"><Panel class="target" /></Column>
            <Column id="scroll" class="scroll"><Panel class="target" /></Column>
            <Column id="auto" class="auto"><Panel class="target" /></Column>
            <Panel id="outside" class="outside" />
        </Column>
    };
    let target = RenderTarget::new(220, 160);
    let base = compute_layout(&view_node, &sheet, target);
    let zero_offset =
        compute_layout_with_scroll_offsets(&view_node, &sheet, target, &BTreeMap::new());

    assert_eq!(base, zero_offset);
    for (left, right) in base.nodes().iter().zip(zero_offset.nodes()) {
        assert_eq!(left.overflow_clip_margin, 0.0);
        assert_eq!(left.visible, right.visible);
        assert_eq!(left.clip_rect, right.clip_rect);
    }
    assert_rect(
        node_by_id(&base, "hidden").clip_rect,
        Rect::new(0.0, 0.0, 220.0, 160.0),
    );
    let visible_target = base.node(node_by_id(&base, "visible").children[0]).unwrap();
    let hidden_target = base.node(node_by_id(&base, "hidden").children[0]).unwrap();
    let scroll_target = base.node(node_by_id(&base, "scroll").children[0]).unwrap();
    let auto_target = base.node(node_by_id(&base, "auto").children[0]).unwrap();
    assert_rect(visible_target.clip_rect, Rect::new(0.0, 0.0, 220.0, 160.0));
    assert_rect(
        hidden_target.clip_rect,
        node_by_id(&base, "hidden").border_box,
    );
    assert_rect(
        scroll_target.clip_rect,
        node_by_id(&base, "scroll").border_box,
    );
    assert_rect(auto_target.clip_rect, node_by_id(&base, "auto").border_box);
    assert!(base.nodes().iter().any(|node| node.visible));
    assert!(!node_by_id(&base, "outside").visible);
    assert_rect(
        node_by_id(&base, "outside").clip_rect,
        Rect::new(0.0, 0.0, 220.0, 160.0),
    );
    assert_geometry_safe(&base);
}
