use std::collections::BTreeMap;

use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, AlignItems, LayoutNode,
    LayoutTree, Length, Overflow, ScrollOffset, Selector, SelectorPart, Style, StyleRule,
    StyleSheet, ViewNode,
};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn assert_clips_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        let clip = node.clip_rect;
        assert!(clip.x.is_finite() && clip.y.is_finite());
        assert!(clip.width.is_finite() && clip.height.is_finite());
        assert!(clip.right().is_finite() && clip.bottom().is_finite());
        assert!(clip.width >= 0.0 && clip.height >= 0.0);
    }
}

fn command_clip(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

fn class_rule(class: &str, style: Style) -> StyleRule {
    StyleRule {
        selector: Selector {
            segments: vec![vec![SelectorPart::Class(class.to_owned())]],
        },
        style,
    }
}

fn make_box_model_sheet(overflow: Option<Overflow>) -> StyleSheet {
    StyleSheet::new(vec![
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
            "clip",
            Style {
                width: Some(Length::Px(100.0)),
                height: Some(Length::Px(100.0)),
                padding: Some(20.0),
                border_width: Some(5.0),
                overflow,
                ..Style::default()
            },
        ),
        class_rule(
            "child",
            Style {
                width: Some(Length::Px(120.0)),
                height: Some(Length::Px(100.0)),
                flex_shrink: Some(0.0),
                ..Style::default()
            },
        ),
    ])
}

#[test]
fn hidden_container_clips_only_descendants_and_keeps_full_layout_geometry() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 100px; height: 100px; overflow: hidden; background-color: #ff0000; border-width: 2px; border-color: #ffffff; }
        .child { width: 160px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");

    assert_eq!(clip.border_box, Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(clip.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(clip.visible);
    assert_eq!(child.border_box, Rect::new(0.0, 0.0, 160.0, 20.0));
    assert_eq!(child.clip_rect, clip.border_box);
    assert!(child.visible);
    assert_eq!(tree.hit_test(Point::new(50.0, 10.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(110.0, 10.0)), Some(root.id));
    assert_eq!(tree.hit_test(Point::new(80.0, 80.0)), Some(clip.id));

    let list = tree.display_list();
    let child_commands: Vec<_> = list
        .commands
        .iter()
        .filter(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == child.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == child.border_box,
        })
        .collect();
    assert_eq!(child_commands.len(), 1);
    for command in child_commands {
        assert_eq!(command_clip(command), Some(Clip::new(child.clip_rect)));
    }
    assert_clips_safe(&tree);
}

#[test]
fn fully_clipped_descendant_keeps_tree_relations_but_is_not_drawn_or_hit() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .spacer { width: 120px; height: 20px; flex-shrink: 0; }
        .target { width: 50px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="spacer" class="spacer" />
                <Panel id="target" class="target" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let target = node_by_id(&tree, "target");

    assert_eq!(target.border_box, Rect::new(120.0, 0.0, 50.0, 20.0));
    assert_eq!(target.clip_rect, clip.border_box);
    assert!(!target.visible);
    assert_eq!(target.parent, Some(clip.id));
    assert_eq!(target.source_path, vec![0, 1]);
    assert!(!tree
        .display_list()
        .commands
        .iter()
        .any(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == target.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
        }));
    assert_ne!(tree.hit_test(Point::new(125.0, 10.0)), Some(target.id));
}

#[test]
fn nested_hidden_ancestors_intersect_with_viewport_and_each_other() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; padding: 10px; align-items: flex-start; }
        .outer { width: 200px; height: 150px; padding: 40px; overflow: hidden; }
        .inner { width: 100px; height: 80px; overflow: hidden; }
        .leaf { width: 120px; height: 30px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="inner" class="inner">
                    <Panel id="leaf" class="leaf" />
                </Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");

    assert_eq!(outer.border_box, Rect::new(10.0, 10.0, 200.0, 150.0));
    assert_eq!(inner.border_box, Rect::new(50.0, 50.0, 100.0, 80.0));
    assert_eq!(inner.clip_rect, outer.border_box);
    assert_eq!(leaf.clip_rect, Rect::new(50.0, 50.0, 100.0, 80.0));
    assert!(leaf.visible);
    assert_eq!(tree.hit_test(Point::new(60.0, 60.0)), Some(leaf.id));
    assert_eq!(tree.hit_test(Point::new(160.0, 60.0)), Some(outer.id));
}

#[test]
fn hidden_container_beyond_viewport_clips_descendants_to_viewport_intersection() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .spacer { width: 240px; height: 10px; flex-shrink: 0; }
        .clip { width: 200px; height: 100px; overflow: hidden; background-color: #ff0000; }
        .child { width: 200px; height: 40px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="spacer" />
            <Row id="clip" class="clip">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");

    assert_eq!(clip.border_box, Rect::new(240.0, 0.0, 200.0, 100.0));
    assert_eq!(child.clip_rect, Rect::new(240.0, 0.0, 80.0, 100.0));
    assert!(child.visible);
    assert_eq!(tree.hit_test(Point::new(300.0, 20.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(321.0, 20.0)), None);
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.rect == child.border_box => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.clip, Some(Clip::new(child.clip_rect)));
}

#[test]
fn separated_touching_zero_area_and_empty_viewport_have_deterministic_empty_clips() {
    let separated = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .spacer { width: 120px; height: 10px; flex-shrink: 0; }
        .inner { width: 50px; height: 50px; overflow: hidden; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel class="spacer" />
                <Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &separated, RenderTarget::new(320, 200));
    assert_eq!(
        node_by_id(&tree, "inner").clip_rect,
        Rect::new(0.0, 0.0, 100.0, 100.0)
    );
    assert_eq!(
        node_by_id(&tree, "leaf").clip_rect,
        Rect::new(0.0, 0.0, 0.0, 0.0)
    );
    assert!(!node_by_id(&tree, "leaf").visible);
    assert_clips_safe(&tree);

    let touching = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .spacer { width: 100px; height: 10px; flex-shrink: 0; }
        .inner { width: 50px; height: 50px; overflow: hidden; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let touching_tree = compute_layout(&view_node, &touching, RenderTarget::new(320, 200));
    assert_eq!(
        node_by_id(&touching_tree, "leaf").clip_rect,
        Rect::new(0.0, 0.0, 0.0, 0.0)
    );

    let zero_area = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 100px; overflow: hidden; }
        .inner { width: 0px; height: 0px; overflow: hidden; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; }
    " };
    let zero_view: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row></Row></Row>
    };
    let zero_tree = compute_layout(&zero_view, &zero_area, RenderTarget::new(320, 200));
    assert_eq!(
        node_by_id(&zero_tree, "leaf").clip_rect,
        Rect::new(0.0, 0.0, 0.0, 0.0)
    );

    let empty_tree = compute_layout(&view_node, &separated, RenderTarget::new(0, 100));
    assert!(empty_tree
        .nodes()
        .iter()
        .all(|node| node.clip_rect == Rect::new(0.0, 0.0, 0.0, 0.0)));
    assert!(empty_tree.nodes().iter().all(|node| !node.visible));
    assert_clips_safe(&empty_tree);
}

#[test]
fn overflow_only_changes_clipping_and_uses_border_box_approximation() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="child" class="child" />
            </Row>
        </Row>
    };
    let hidden_sheet = make_box_model_sheet(Some(Overflow::Hidden));
    let visible_sheet = make_box_model_sheet(Some(Overflow::Visible));
    let hidden = compute_layout(&view_node, &hidden_sheet, RenderTarget::new(320, 200));
    let hidden_again = compute_layout(&view_node, &hidden_sheet, RenderTarget::new(320, 200));
    let visible = compute_layout(&view_node, &visible_sheet, RenderTarget::new(320, 200));

    assert_eq!(hidden.nodes().len(), visible.nodes().len());
    for (hidden_node, visible_node) in hidden.nodes().iter().zip(visible.nodes()) {
        assert_eq!(hidden_node.id, visible_node.id);
        assert_eq!(hidden_node.parent, visible_node.parent);
        assert_eq!(hidden_node.children, visible_node.children);
        assert_eq!(hidden_node.tag, visible_node.tag);
        assert_eq!(hidden_node.source_id, visible_node.source_id);
        assert_eq!(hidden_node.source_path, visible_node.source_path);
        assert_eq!(hidden_node.border_box, visible_node.border_box);
        assert_eq!(hidden_node.content_box, visible_node.content_box);
        assert_eq!(hidden_node.stacking_order, visible_node.stacking_order);
    }

    let child = node_by_id(&hidden, "child");
    assert_eq!(child.clip_rect, Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(hidden.hit_test(Point::new(98.0, 98.0)), Some(child.id));
    assert_eq!(hidden, hidden_again);
    assert_clips_safe(&hidden);
    assert_clips_safe(&visible);
}

#[test]
fn implicit_none_and_explicit_visible_overflow_are_equivalent() {
    let implicit_sheet = style! { "
        .root { width: 320px; height: 200px; padding: 12px; gap: 8px; align-items: flex-start; background-color: #102030; border-width: 2px; border-color: #ffffff; }
        .card { width: 160px; height: 60px; background-color: #224466; border-width: 1px; border-color: #abcdef; }
        .child { width: 80px; height: 20px; background-color: #ff8800; }
    " };
    let explicit_sheet = style! { "
        .root { width: 320px; height: 200px; padding: 12px; gap: 8px; align-items: flex-start; overflow: visible; background-color: #102030; border-width: 2px; border-color: #ffffff; }
        .card { width: 160px; height: 60px; overflow: visible; background-color: #224466; border-width: 1px; border-color: #abcdef; }
        .child { width: 80px; height: 20px; overflow: visible; background-color: #ff8800; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="card" class="card">
                <Panel id="child" class="child" />
            </Row>
            <Panel id="sibling" class="card" />
        </Row>
    };
    let implicit_tree = compute_layout(&view_node, &implicit_sheet, RenderTarget::new(320, 200));
    let explicit_tree = compute_layout(&view_node, &explicit_sheet, RenderTarget::new(320, 200));
    assert_eq!(implicit_tree, explicit_tree);
    assert_eq!(implicit_tree.display_list(), explicit_tree.display_list());

    for point in [
        Point::new(-1.0, 0.0),
        Point::new(0.0, 0.0),
        Point::new(11.0, 11.0),
        Point::new(12.0, 12.0),
        Point::new(50.0, 30.0),
        Point::new(319.0, 199.0),
        Point::new(320.0, 200.0),
    ] {
        assert_eq!(implicit_tree.hit_test(point), explicit_tree.hit_test(point));
    }
    assert_clips_safe(&implicit_tree);
}

#[test]
fn relative_offsets_use_viewport_clip_and_restore_when_moved_back() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .item { width: 60px; height: 20px; flex-shrink: 0; position: relative; background-color: #00ff00; }
        .partial { left: 280px; }
        .outside { left: 360px; }
        .negative { left: -20px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Panel id="partial" class="item partial" />
            <Panel id="outside" class="item outside" />
            <Panel id="negative" class="item negative" />
        </Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);
    let partial = node_by_id(&tree, "partial");
    let outside = node_by_id(&tree, "outside");
    let negative = node_by_id(&tree, "negative");

    assert_eq!(partial.border_box, Rect::new(280.0, 0.0, 60.0, 20.0));
    assert_eq!(outside.border_box, Rect::new(360.0, 20.0, 60.0, 20.0));
    assert_eq!(negative.border_box, Rect::new(-20.0, 40.0, 60.0, 20.0));
    assert!(partial.visible);
    assert!(!outside.visible);
    assert!(negative.visible);
    for node in [partial, outside, negative] {
        assert_eq!(node.clip_rect, viewport);
    }
    assert_eq!(tree.hit_test(Point::new(300.0, 5.0)), Some(partial.id));
    assert_eq!(tree.hit_test(Point::new(0.0, 45.0)), Some(negative.id));
    assert_eq!(tree.hit_test(Point::new(380.0, 25.0)), None);
    assert_eq!(tree.hit_test(Point::new(100.0, 25.0)), Some(tree.root()));

    let fills: Vec<Rect> = tree
        .display_list()
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.rect),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert!(fills.contains(&partial.border_box));
    assert!(fills.contains(&negative.border_box));
    assert!(!fills.contains(&outside.border_box));
    assert_clips_safe(&tree);

    let restored_sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .item { width: 60px; height: 20px; flex-shrink: 0; position: relative; background-color: #00ff00; }
        .partial { left: 280px; }
        .outside { left: 20px; }
        .negative { left: -20px; }
    " };
    let restored = compute_layout(&view_node, &restored_sheet, RenderTarget::new(320, 200));
    let moved_back = node_by_id(&restored, "outside");
    assert_eq!(moved_back.border_box, Rect::new(20.0, 20.0, 60.0, 20.0));
    assert!(moved_back.visible);
    assert_eq!(
        restored.hit_test(Point::new(25.0, 25.0)),
        Some(moved_back.id)
    );
    assert_clips_safe(&restored);
}

#[test]
fn root_relative_offset_keeps_target_viewport_as_clip() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; position: relative; left: 30px; top: 10px; }
        .inside { width: 60px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .spacer { width: 250px; height: 0px; flex-shrink: 0; }
        .outside { width: 60px; height: 20px; flex-shrink: 0; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel id="inside" class="inside" />
            <Panel class="spacer" />
            <Panel id="outside" class="outside" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let root = tree.node(tree.root()).unwrap();
    let inside = node_by_id(&tree, "inside");
    let outside = node_by_id(&tree, "outside");
    let viewport = Rect::new(0.0, 0.0, 320.0, 200.0);

    assert_eq!(root.border_box, Rect::new(30.0, 10.0, 320.0, 200.0));
    assert_eq!(root.clip_rect, viewport);
    assert!(root.visible);
    assert_eq!(inside.border_box, Rect::new(30.0, 10.0, 60.0, 20.0));
    assert_eq!(inside.clip_rect, viewport);
    assert!(inside.visible);
    assert_eq!(outside.border_box, Rect::new(340.0, 10.0, 60.0, 20.0));
    assert_eq!(outside.clip_rect, viewport);
    assert!(!outside.visible);
    assert_eq!(tree.hit_test(Point::new(40.0, 15.0)), Some(inside.id));
    assert_eq!(tree.hit_test(Point::new(5.0, 5.0)), None);
    assert_eq!(tree.hit_test(Point::new(330.0, 30.0)), None);
    assert_clips_safe(&tree);
}

#[test]
fn hidden_ancestor_final_border_box_clips_relative_descendant() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 100px; height: 100px; flex-shrink: 0; overflow: hidden; position: relative; left: 80px; top: 10px; background-color: #ff0000; }
        .child { width: 120px; height: 20px; flex-shrink: 0; position: relative; left: 10px; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip"><Panel id="child" class="child" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");

    assert_eq!(clip.border_box, Rect::new(80.0, 10.0, 100.0, 100.0));
    assert_eq!(clip.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_eq!(child.border_box, Rect::new(90.0, 10.0, 120.0, 20.0));
    assert_eq!(child.clip_rect, clip.border_box);
    assert!(child.visible);
    assert_eq!(tree.hit_test(Point::new(100.0, 15.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(170.0, 15.0)), Some(child.id));
    assert_eq!(tree.hit_test(Point::new(185.0, 15.0)), Some(tree.root()));
    assert_eq!(tree.hit_test(Point::new(85.0, 15.0)), Some(clip.id));
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.rect == child.border_box => Some(fill),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.clip, Some(Clip::new(child.clip_rect)));
    assert_clips_safe(&tree);
}

#[test]
fn nested_hidden_ancestors_intersect_to_empty_after_relative_offsets() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .outer { width: 100px; height: 100px; flex-shrink: 0; overflow: hidden; background-color: #ff0000; }
        .inner { width: 100px; height: 100px; flex-shrink: 0; overflow: hidden; position: relative; left: 200px; background-color: #00ff00; }
        .leaf { width: 20px; height: 20px; flex-shrink: 0; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="outer" class="outer">
                <Row id="inner" class="inner"><Panel id="leaf" class="leaf" /></Row>
            </Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let outer = node_by_id(&tree, "outer");
    let inner = node_by_id(&tree, "inner");
    let leaf = node_by_id(&tree, "leaf");

    assert_eq!(outer.border_box, Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(inner.border_box, Rect::new(200.0, 0.0, 100.0, 100.0));
    assert_eq!(leaf.border_box, Rect::new(200.0, 0.0, 20.0, 20.0));
    assert!(outer.visible);
    assert!(!inner.visible);
    assert!(!leaf.visible);
    assert_eq!(inner.clip_rect, outer.border_box);
    assert_eq!(leaf.clip_rect, Rect::new(0.0, 0.0, 0.0, 0.0));
    for target in [inner, leaf] {
        assert!(!tree
            .display_list()
            .commands
            .iter()
            .any(|command| match command {
                DrawCommand::FillRect(fill) => fill.rect == target.border_box,
                DrawCommand::StrokeRect(stroke) => stroke.rect == target.border_box,
            }));
    }
    assert_eq!(tree.hit_test(Point::new(210.0, 10.0)), Some(tree.root()));
    assert_clips_safe(&tree);
}

#[test]
fn scroll_and_auto_shift_and_clip_descendants_while_visible_does_not_clip() {
    let sheet = style! { "
        .root { width: 140px; height: 80px; align-items: flex-start; }
        .scroll { width: 40px; height: 40px; overflow: scroll; align-items: flex-start; flex-direction: column; }
        .auto { width: 40px; height: 40px; overflow: auto; align-items: flex-start; flex-direction: column; }
        .visible { width: 40px; height: 40px; overflow: visible; align-items: flex-start; flex-direction: column; }
        .top { width: 20px; height: 10px; flex-shrink: 0; background-color: #ff0000; }
        .tall { width: 20px; height: 200px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="scroll" class="scroll"><Panel id="scroll_top" class="top" /><Panel id="scroll_tall" class="tall" /></Column>
            <Column id="auto" class="auto"><Panel id="auto_top" class="top" /><Panel id="auto_tall" class="tall" /></Column>
            <Column id="visible" class="visible"><Panel id="visible_top" class="top" /><Panel id="visible_tall" class="tall" /></Column>
        </Row>
    };
    let base = compute_layout(&view_node, &sheet, RenderTarget::new(140, 80));
    let mut offsets = BTreeMap::new();
    for id in ["scroll", "auto", "visible"] {
        offsets.insert(
            node_by_id(&base, id).source_path.clone(),
            ScrollOffset { x: 0.0, y: 75.0 },
        );
    }
    let tree = compute_layout_with_scroll_offsets(
        &view_node,
        &sheet,
        RenderTarget::new(140, 80),
        &offsets,
    );
    let viewport_clip = Rect::new(0.0, 0.0, 140.0, 80.0);
    for (container_id, top_id, tall_id, x) in [
        ("scroll", "scroll_top", "scroll_tall", 0.0),
        ("auto", "auto_top", "auto_tall", 40.0),
    ] {
        let container = node_by_id(&tree, container_id);
        let top = node_by_id(&tree, top_id);
        let tall = node_by_id(&tree, tall_id);
        assert_eq!(container.border_box, Rect::new(x, 0.0, 40.0, 40.0));
        assert_eq!(container.clip_rect, viewport_clip);
        assert!(container.visible);
        assert_eq!(top.border_box, Rect::new(x, -75.0, 20.0, 10.0));
        assert_eq!(top.clip_rect, Rect::new(x, 0.0, 40.0, 40.0));
        assert!(!top.visible);
        assert_eq!(tall.border_box, Rect::new(x, -65.0, 20.0, 200.0));
        assert_eq!(tall.clip_rect, Rect::new(x, 0.0, 40.0, 40.0));
        assert!(tall.visible);
    }

    let visible = node_by_id(&tree, "visible");
    let visible_top = node_by_id(&tree, "visible_top");
    let visible_tall = node_by_id(&tree, "visible_tall");
    assert_eq!(visible.border_box, Rect::new(80.0, 0.0, 40.0, 40.0));
    assert_eq!(visible.clip_rect, viewport_clip);
    assert_eq!(visible_top.border_box, Rect::new(80.0, 0.0, 20.0, 10.0));
    assert_eq!(visible_tall.border_box, Rect::new(80.0, 10.0, 20.0, 200.0));
    assert_eq!(visible_tall.clip_rect, viewport_clip);
    assert!(visible_top.visible && visible_tall.visible);

    let list = tree.display_list();
    assert!(!list.commands.iter().any(|command| match command {
        DrawCommand::FillRect(fill) => fill.rect == node_by_id(&tree, "scroll_top").border_box,
        DrawCommand::StrokeRect(stroke) =>
            stroke.rect == node_by_id(&tree, "scroll_top").border_box,
    }));
    let scroll_tall = node_by_id(&tree, "scroll_tall");
    let command = list
        .commands
        .iter()
        .find(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == scroll_tall.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == scroll_tall.border_box,
        })
        .unwrap();
    assert_eq!(
        command_clip(command),
        Some(Clip::new(scroll_tall.clip_rect))
    );
    assert_clips_safe(&tree);
}
