use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    Overflow, ScrollOffset, ViewNode,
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

fn viewport() -> RenderTarget {
    RenderTarget::new(100, 80)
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

fn assert_commands_use_final_node_clips(tree: &LayoutTree) {
    for command in tree.display_list().commands {
        assert!(
            tree.nodes()
                .iter()
                .any(|node| node.visible && command_matches_node(&command, node)),
            "command {command:?} does not match a final visible node"
        );
    }
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.height.is_finite());
            assert!(rect.right().is_finite() && rect.bottom().is_finite());
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right() + 1e-3);
        assert!(node.content_box.bottom() <= node.border_box.bottom() + 1e-3);
        if node.visible {
            assert!(node.border_box.intersects(node.clip_rect));
        }
    }
}

fn scroll_scene(overflow: Overflow) -> (ViewNode<()>, rgui_lang::StyleSheet) {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 50px; height: 40px; overflow: scroll; }
        .auto { width: 50px; height: 40px; overflow: auto; }
        .hidden { width: 50px; height: 40px; overflow: hidden; }
        .visible { width: 50px; height: 40px; overflow: visible; }
        .clip { width: 50px; height: 40px; overflow: clip; }
        .tall { width: 80px; height: 100px; flex-shrink: 0; }
        .small { width: 20px; height: 20px; flex-shrink: 0; }
        .sibling { width: 30px; height: 20px; flex-shrink: 0; }
    " };
    let (container_class, child_class) = match overflow {
        Overflow::Scroll => ("scroll", "tall"),
        Overflow::Auto => ("auto", "tall"),
        Overflow::Hidden => ("hidden", "tall"),
        Overflow::Visible => ("visible", "tall"),
        Overflow::Clip => ("clip", "tall"),
    };
    let view_node: ViewNode<()> = match (container_class, child_class) {
        ("scroll", _) => view! {
            <Row class="root">
                <Row id="scroll" class="scroll">
                    <Panel id="tall" class="tall" />
                    <Panel id="sibling" class="sibling" />
                </Row>
                <Panel id="outside" class="sibling" />
            </Row>
        },
        ("auto", _) => view! {
            <Row class="root">
                <Row id="scroll" class="auto">
                    <Panel id="tall" class="tall" />
                    <Panel id="sibling" class="sibling" />
                </Row>
                <Panel id="outside" class="sibling" />
            </Row>
        },
        ("hidden", _) => view! {
            <Row class="root">
                <Row id="scroll" class="hidden">
                    <Panel id="tall" class="tall" />
                    <Panel id="sibling" class="sibling" />
                </Row>
                <Panel id="outside" class="sibling" />
            </Row>
        },
        ("clip", _) => view! {
            <Row class="root">
                <Row id="scroll" class="clip">
                    <Panel id="tall" class="tall" />
                    <Panel id="sibling" class="sibling" />
                </Row>
                <Panel id="outside" class="sibling" />
            </Row>
        },
        _ => view! {
            <Row class="root">
                <Row id="scroll" class="visible">
                    <Panel id="tall" class="tall" />
                    <Panel id="sibling" class="sibling" />
                </Row>
                <Panel id="outside" class="sibling" />
            </Row>
        },
    };
    (view_node, sheet)
}

#[test]
fn explicit_scroll_offsets_are_clamped_to_normal_flow_range() {
    let (view_node, sheet) = scroll_scene(Overflow::Scroll);
    let base = compute_layout(&view_node, &sheet, viewport());
    let scroll = node_by_id(&base, "scroll");
    assert_eq!(scroll.overflow, Overflow::Scroll);
    let path = scroll.source_path.clone();

    let mut offsets = BTreeMap::new();
    offsets.insert(path.clone(), ScrollOffset { x: 999.0, y: -20.0 });
    offsets.insert(vec![9, 9], ScrollOffset { x: 4.0, y: 4.0 });
    let scrolled = compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets);
    assert_eq!(
        scrolled.applied_scroll_offset(&path),
        Some(ScrollOffset { x: 60.0, y: 0.0 })
    );
    assert_eq!(scrolled.applied_scroll_offset(&[9, 9]), None);
}

#[test]
fn auto_scroll_uses_the_same_clamped_range() {
    let (view_node, sheet) = scroll_scene(Overflow::Auto);
    let base = compute_layout(&view_node, &sheet, viewport());
    let scroll = node_by_id(&base, "scroll");
    let path = scroll.source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(path.clone(), ScrollOffset { x: 12.0, y: 999.0 });
    let scrolled = compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets);
    assert_eq!(
        scrolled.applied_scroll_offset(&path),
        Some(ScrollOffset { x: 12.0, y: 60.0 })
    );
}

#[test]
fn hidden_and_visible_ignore_scroll_offsets() {
    for overflow in [Overflow::Hidden, Overflow::Visible] {
        let (view_node, sheet) = scroll_scene(overflow);
        let base = compute_layout(&view_node, &sheet, viewport());
        let scroll = node_by_id(&base, "scroll");
        let path = scroll.source_path.clone();
        let mut offsets = BTreeMap::new();
        offsets.insert(path.clone(), ScrollOffset { x: 10.0, y: 10.0 });
        let actual = compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets);
        assert_eq!(actual.applied_scroll_offset(&path), None);
        assert_eq!(
            node_by_id(&actual, "tall").border_box,
            node_by_id(&base, "tall").border_box
        );
    }
}

#[test]
fn compute_layout_matches_explicit_zero_scroll_layout() {
    let (view_node, sheet) = scroll_scene(Overflow::Scroll);
    let base = compute_layout(&view_node, &sheet, viewport());
    let explicit =
        compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &BTreeMap::new());
    assert_eq!(base, explicit);
    let path = node_by_id(&base, "scroll").source_path.clone();
    assert_eq!(
        explicit.applied_scroll_offset(&path),
        Some(ScrollOffset::default())
    );
}

#[test]
fn non_finite_negative_extreme_and_zero_range_offsets_are_normalized() {
    let (view_node, sheet) = scroll_scene(Overflow::Scroll);
    let base = compute_layout(&view_node, &sheet, viewport());
    let path = node_by_id(&base, "scroll").source_path.clone();
    let normalize = |x: f32, y: f32| {
        let mut offsets = BTreeMap::new();
        offsets.insert(path.clone(), ScrollOffset { x, y });
        compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets)
            .applied_scroll_offset(&path)
            .unwrap()
    };
    assert_eq!(
        normalize(f32::NAN, f32::INFINITY),
        ScrollOffset { x: 0.0, y: 0.0 }
    );
    assert_eq!(
        normalize(f32::NEG_INFINITY, -25.0),
        ScrollOffset { x: 0.0, y: 0.0 }
    );
    assert_eq!(
        normalize(f32::MAX, f32::MAX),
        ScrollOffset { x: 60.0, y: 60.0 }
    );
    assert_eq!(
        normalize(-0.0, f32::MIN_POSITIVE),
        ScrollOffset {
            x: 0.0,
            y: f32::MIN_POSITIVE
        }
    );

    let empty_sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 50px; height: 40px; overflow: scroll; }
        .small { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let empty_view: ViewNode<()> = view! {
        <Row class="root"><Row id="scroll" class="scroll"><Panel class="small" /></Row></Row>
    };
    let empty_base = compute_layout(&empty_view, &empty_sheet, viewport());
    let empty_path = node_by_id(&empty_base, "scroll").source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(empty_path.clone(), ScrollOffset { x: 100.0, y: 100.0 });
    let empty = compute_layout_with_scroll_offsets(&empty_view, &empty_sheet, viewport(), &offsets);
    assert_eq!(
        empty.applied_scroll_offset(&empty_path),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );

    let zero = compute_layout_with_scroll_offsets(
        &empty_view,
        &empty_sheet,
        RenderTarget::new(0, 0),
        &offsets,
    );
    assert_eq!(
        zero.applied_scroll_offset(&empty_path),
        Some(ScrollOffset { x: 0.0, y: 0.0 })
    );
}

#[test]
fn zero_target_viewport_forces_zero_offsets_even_when_content_overflows() {
    let (view_node, sheet) = scroll_scene(Overflow::Scroll);
    for target in [
        RenderTarget::new(0, 0),
        RenderTarget::new(0, 80),
        RenderTarget::new(100, 0),
    ] {
        let base = compute_layout(&view_node, &sheet, target);
        let path = node_by_id(&base, "scroll").source_path.clone();
        let mut offsets = BTreeMap::new();
        offsets.insert(path.clone(), ScrollOffset { x: 60.0, y: 60.0 });
        let scrolled = compute_layout_with_scroll_offsets(&view_node, &sheet, target, &offsets);
        assert_eq!(
            scrolled.applied_scroll_offset(&path),
            Some(ScrollOffset::default())
        );
        assert_eq!(scrolled, base);
    }
}

#[test]
fn scrolling_preserves_structural_identity_and_normal_flow_layout() {
    let (view_node, sheet) = scroll_scene(Overflow::Scroll);
    let base = compute_layout(&view_node, &sheet, viewport());
    let path = node_by_id(&base, "scroll").source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(path, ScrollOffset { x: 18.0, y: 42.0 });
    let scrolled = compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets);

    assert_eq!(base.nodes().len(), scrolled.nodes().len());
    for (before, after) in base.nodes().iter().zip(scrolled.nodes()) {
        assert_eq!(before.id, after.id);
        assert_eq!(before.parent, after.parent);
        assert_eq!(before.children, after.children);
        assert_eq!(before.tag, after.tag);
        assert_eq!(before.source_id, after.source_id);
        assert_eq!(before.source_path, after.source_path);
        assert_eq!(before.position, after.position);
        assert_eq!(before.z_index, after.z_index);
        assert_eq!(before.stacking_context, after.stacking_context);
        assert_eq!(before.stacking_order, after.stacking_order);
        assert_eq!(before.border_box.width, after.border_box.width);
        assert_eq!(before.border_box.height, after.border_box.height);
    }
    assert_rect(
        node_by_id(&scrolled, "scroll").border_box,
        node_by_id(&base, "scroll").border_box,
    );
    assert_rect(
        node_by_id(&scrolled, "outside").border_box,
        node_by_id(&base, "outside").border_box,
    );
    let first = node_by_id(&scrolled, "scroll");
    let second = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        viewport(),
        &BTreeMap::from([(first.source_path.clone(), ScrollOffset { x: 18.0, y: 42.0 })]),
    );
    assert_eq!(scrolled, second);
}

#[test]
fn nested_scroll_offsets_accumulate_and_fixed_subtrees_escape() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; }
        .outer { width: 50px; height: 50px; overflow: scroll; align-items: flex-start; }
        .inner { width: 50px; height: 50px; overflow: auto; align-items: flex-start; }
        .tall { width: 200px; height: 200px; flex-shrink: 0; }
        .fixed { position: fixed; left: 0px; top: 0px; width: 20px; height: 10px; }
        .fixed-scroll { position: fixed; left: 60px; top: 0px; width: 30px; height: 30px; overflow: auto; align-items: flex-start; }
        .fixed-tall { width: 20px; height: 90px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="tall" class="tall" /></Column>
                <Panel id="fixed" class="fixed" />
            </Column>
            <Column id="fixed_scroll" class="fixed-scroll"><Panel id="fixed_tall" class="fixed-tall" /></Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let outer_path = node_by_id(&base, "outer").source_path.clone();
    let inner_path = node_by_id(&base, "inner").source_path.clone();
    let fixed_scroll_path = node_by_id(&base, "fixed_scroll").source_path.clone();
    let mut offsets = BTreeMap::new();
    offsets.insert(outer_path, ScrollOffset { x: 0.0, y: 10.0 });
    offsets.insert(inner_path, ScrollOffset { x: 0.0, y: 20.0 });
    offsets.insert(fixed_scroll_path, ScrollOffset { x: 0.0, y: 15.0 });
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(100, 100),
        &offsets,
    );

    assert_rect(
        node_by_id(&tree, "outer").border_box,
        Rect::new(0.0, 0.0, 50.0, 50.0),
    );
    assert_rect(
        node_by_id(&tree, "inner").border_box,
        Rect::new(0.0, -10.0, 50.0, 50.0),
    );
    assert_rect(
        node_by_id(&tree, "tall").border_box,
        Rect::new(0.0, -30.0, 200.0, 200.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed").border_box,
        Rect::new(0.0, 0.0, 20.0, 10.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_scroll").border_box,
        Rect::new(60.0, 0.0, 30.0, 30.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_tall").border_box,
        Rect::new(60.0, -15.0, 20.0, 90.0),
    );
    assert_eq!(
        tree.applied_scroll_offset(&node_by_id(&tree, "outer").source_path),
        Some(ScrollOffset { x: 0.0, y: 10.0 })
    );
    assert_eq!(
        tree.applied_scroll_offset(&node_by_id(&tree, "fixed_scroll").source_path),
        Some(ScrollOffset { x: 0.0, y: 15.0 })
    );
    assert_eq!(tree.applied_scroll_offset(&[]), None);
    assert_eq!(tree.applied_scroll_offset(&[99]), None);
    assert_geometry_safe(&tree);
    assert_commands_use_final_node_clips(&tree);
}

#[test]
fn scroll_range_excludes_absolute_fixed_and_visual_offsets() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { position: relative; width: 50px; height: 40px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .small { width: 20px; height: 10px; flex-shrink: 0; }
        .relative { position: relative; left: 300px; top: 300px; width: 20px; height: 10px; flex-shrink: 0; }
        .sticky { position: sticky; top: 0px; width: 20px; height: 10px; flex-shrink: 0; }
        .absolute { position: absolute; left: 300px; top: 300px; width: 120px; height: 120px; }
        .fixed { position: fixed; left: 400px; top: 400px; width: 100px; height: 100px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll">
                <Panel id="small" class="small" />
                <Panel id="relative" class="relative" />
                <Panel id="sticky" class="sticky" />
                <Panel id="absolute" class="absolute" />
                <Panel id="fixed" class="fixed" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, viewport());
    let path = node_by_id(&base, "scroll").source_path.clone();
    let offsets = BTreeMap::from([(path.clone(), ScrollOffset { x: 50.0, y: 50.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &sheet, viewport(), &offsets);

    assert_eq!(
        tree.applied_scroll_offset(&path),
        Some(ScrollOffset::default())
    );
    assert!(node_by_id(&tree, "relative").border_box.x > 250.0);
    assert!(node_by_id(&tree, "absolute").border_box.x > 250.0);
    assert!(node_by_id(&tree, "fixed").border_box.x > 350.0);
    assert_geometry_safe(&tree);
}

#[test]
fn scroll_clipping_visibility_and_hit_testing_share_final_geometry_boundaries() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; }
        .scroll { width: 50px; height: 40px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .target { width: 20px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .spacer { width: 20px; height: 220px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll">
                <Panel id="target" class="target" />
                <Panel id="spacer" class="spacer" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, viewport());
    let path = node_by_id(&base, "scroll").source_path.clone();

    let partial = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        viewport(),
        &BTreeMap::from([(path.clone(), ScrollOffset { x: 0.0, y: 10.0 })]),
    );
    let partial_target = node_by_id(&partial, "target");
    assert_eq!(partial_target.border_box, Rect::new(0.0, -10.0, 20.0, 20.0));
    assert!(partial_target.visible);
    assert_eq!(
        partial.hit_test(Point::new(5.0, 9.99)),
        Some(partial_target.id)
    );
    assert_ne!(
        partial.hit_test(Point::new(5.0, 10.0)),
        Some(partial_target.id)
    );
    assert_ne!(
        partial.hit_test(Point::new(20.0, 5.0)),
        Some(partial_target.id)
    );
    assert_geometry_safe(&partial);
    assert_commands_use_final_node_clips(&partial);

    let fully_clipped = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        viewport(),
        &BTreeMap::from([(path, ScrollOffset { x: 0.0, y: 25.0 })]),
    );
    let clipped_target = node_by_id(&fully_clipped, "target");
    assert_eq!(clipped_target.border_box, Rect::new(0.0, -25.0, 20.0, 20.0));
    assert!(!clipped_target.visible);
    assert_ne!(
        fully_clipped.hit_test(Point::new(5.0, 5.0)),
        Some(clipped_target.id)
    );
    assert!(!fully_clipped
        .display_list()
        .commands
        .iter()
        .any(|command| command_matches_node(command, clipped_target)));
    assert_geometry_safe(&fully_clipped);
    assert_commands_use_final_node_clips(&fully_clipped);
}

#[test]
fn extreme_nested_scroll_scene_is_finite_and_repeatable() {
    let sheet = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .outer { position: relative; width: 60px; height: 50px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .inner { width: 40px; height: 30px; overflow: auto; align-items: flex-start; flex-direction: column; flex-shrink: 0; }
        .tall { width: 200px; height: 200px; flex-shrink: 0; }
        .sticky { position: sticky; left: 999999px; top: -999999px; width: 30px; height: 10px; flex-shrink: 0; }
        .fixed_scroll { position: fixed; left: 60px; top: 0px; width: 30px; height: 30px; overflow: auto; align-items: flex-start; flex-direction: column; }
        .fixed_tall { width: 30px; height: 90px; flex-shrink: 0; }
        .fixed_escape { position: fixed; left: 80px; top: 60px; width: 20px; height: 10px; }
        .hidden_clip { width: 30px; height: 20px; overflow: hidden; align-items: flex-start; flex-direction: column; }
        .relative { position: relative; left: -999999px; top: 999999px; width: 20px; height: 10px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel id="tall" class="tall" /></Column>
                <Panel id="sticky" class="sticky" />
                <Row id="hidden_clip" class="hidden_clip"><Panel id="relative" class="relative" /></Row>
                <Column id="fixed_scroll" class="fixed_scroll"><Panel id="fixed_tall" class="fixed_tall" /></Column>
                <Panel id="fixed_escape" class="fixed_escape" />
            </Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(120, 100));
    let outer = node_by_id(&base, "outer").source_path.clone();
    let inner = node_by_id(&base, "inner").source_path.clone();
    let fixed_scroll = node_by_id(&base, "fixed_scroll").source_path.clone();
    let offsets = BTreeMap::from([
        (
            outer.clone(),
            ScrollOffset {
                x: f32::NAN,
                y: f32::MAX,
            },
        ),
        (
            inner.clone(),
            ScrollOffset {
                x: f32::INFINITY,
                y: -25.0,
            },
        ),
        (
            fixed_scroll.clone(),
            ScrollOffset {
                x: f32::NEG_INFINITY,
                y: f32::MAX,
            },
        ),
        (vec![42], ScrollOffset { x: 1.0, y: 1.0 }),
    ]);
    let first = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &offsets,
    );
    let second = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(120, 100),
        &offsets,
    );

    assert_eq!(first, second);
    for path in [&outer, &inner, &fixed_scroll] {
        let offset = first.applied_scroll_offset(path).unwrap();
        assert!(offset.x.is_finite() && offset.y.is_finite());
        assert!(offset.x >= 0.0 && offset.y >= 0.0);
    }
    assert_geometry_safe(&first);
    assert_commands_use_final_node_clips(&first);
}

#[test]
fn scroll_foundation_public_contract_smoke_test() {
    let sheet = style! { ".root { width: 80px; height: 60px; } .scroll { overflow: auto; }" };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="s" class="scroll" /></Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(80, 60));
    let node = node_by_id(&tree, "s");
    assert_eq!(node.overflow, Overflow::Auto);
    assert_eq!(
        tree.applied_scroll_offset(&node.source_path),
        Some(ScrollOffset::default())
    );
}
