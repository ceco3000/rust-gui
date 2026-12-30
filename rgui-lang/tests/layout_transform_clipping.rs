use rgui_graphics_core::{Clip, DrawCommand, Point, Rect, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn command_clip(command: &DrawCommand) -> Option<Clip> {
    match command {
        DrawCommand::FillRect(fill) => fill.clip,
        DrawCommand::StrokeRect(stroke) => stroke.clip,
    }
}

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.height.is_finite());
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

#[test]
fn translate_updates_final_boxes_and_clips_non_fixed_descendants_by_final_ancestor_border() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 100px; height: 80px; overflow: clip; flex-shrink: 0; align-items: flex-start; background-color: #111111; transform: translate(20px, 10px); }
        .child { width: 80px; height: 40px; flex-shrink: 0; background-color: #ff0000; transform: translate(90px, 20px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let child = node_by_id(&tree, "child");
    assert_eq!(clip.border_box, Rect::new(20.0, 10.0, 100.0, 80.0));
    assert_eq!(clip.content_box, clip.border_box);
    assert_eq!(clip.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert_eq!(child.border_box, Rect::new(110.0, 30.0, 80.0, 40.0));
    assert_eq!(child.clip_rect, clip.border_box);
    assert!(child.visible);
    assert_geometry_safe(&tree);
    let list = tree.display_list();
    let child_command = list
        .commands
        .iter()
        .find(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect == child.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect == child.border_box,
        })
        .expect("visible translated child must emit a command");
    assert_eq!(
        command_clip(child_command),
        Some(Clip::new(child.clip_rect))
    );
    assert_eq!(tree.hit_test(Point::new(115.0, 40.0)), Some(child.id));
    assert_ne!(tree.hit_test(Point::new(30.0, 20.0)), Some(child.id));
}

#[test]
fn translated_node_moves_out_of_effective_clip_then_back_and_visibility_recovers() {
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let outside = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 80px; overflow: hidden; flex-shrink: 0; transform: translate(20px, 10px); }
        .child { width: 30px; height: 20px; flex-shrink: 0; transform: translate(300px, 20px); }
    " };
    let back = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip { width: 100px; height: 80px; overflow: hidden; flex-shrink: 0; transform: translate(20px, 10px); }
        .child { width: 30px; height: 20px; flex-shrink: 0; transform: translate(10px, 20px); }
    " };
    let out_tree = compute_layout(&view_node, &outside, RenderTarget::new(320, 200));
    let out_child = node_by_id(&out_tree, "child");
    assert!(!out_child.visible);
    assert_eq!(
        out_child.clip_rect,
        node_by_id(&out_tree, "clip").border_box
    );
    assert!(out_tree
        .display_list()
        .commands
        .iter()
        .all(|command| match command {
            DrawCommand::FillRect(fill) => fill.rect != out_child.border_box,
            DrawCommand::StrokeRect(stroke) => stroke.rect != out_child.border_box,
        }));
    assert_ne!(
        out_tree.hit_test(Point::new(35.0, 35.0)),
        Some(out_child.id)
    );

    let back_tree = compute_layout(&view_node, &back, RenderTarget::new(320, 200));
    let back_child = node_by_id(&back_tree, "child");
    assert!(back_child.visible);
    assert_eq!(
        back_tree.hit_test(Point::new(35.0, 35.0)),
        Some(back_child.id)
    );
    assert_geometry_safe(&back_tree);
}

#[test]
fn transform_clip_ancestor_clips_fixed_subtree_and_preserves_order() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { width: 80px; height: 60px; overflow: clip; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #202020; transform: translate(30px, 20px); }
        .flow { width: 140px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .fixed_clipped { position: fixed; left: 240px; top: 150px; width: 50px; height: 30px; z-index: 2; background-color: #00ff00; transform: translate(-5px, -4px); }
        .top { position: absolute; left: 55px; top: 35px; width: 70px; height: 40px; z-index: 1; background-color: #0000ff; transform: translate(6px, 4px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip">
                <Panel id="flow" class="flow" />
                <Panel id="fixed_clipped" class="fixed_clipped" />
            </Column>
            <Panel id="top" class="top" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let flow = node_by_id(&tree, "flow");
    let fixed = node_by_id(&tree, "fixed_clipped");
    let top = node_by_id(&tree, "top");
    assert_eq!(clip.border_box, Rect::new(30.0, 20.0, 80.0, 60.0));
    assert_eq!(flow.border_box, Rect::new(30.0, 20.0, 140.0, 20.0));
    assert_eq!(flow.clip_rect, clip.border_box);
    assert_eq!(fixed.border_box, Rect::new(265.0, 166.0, 50.0, 30.0));
    assert_eq!(fixed.clip_rect, clip.border_box);
    assert!(!fixed.visible);
    assert_ne!(tree.hit_test(Point::new(290.0, 181.0)), Some(fixed.id));
    assert_eq!(top.border_box, Rect::new(61.0, 39.0, 70.0, 40.0));
    assert!(fixed.stacking_order < top.stacking_order);
    let list = tree.display_list();
    let fill_order: Vec<Rect> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.rect),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    let top_index = fill_order
        .iter()
        .position(|rect| *rect == top.border_box)
        .unwrap();
    assert!(fill_order.iter().all(|rect| *rect != fixed.border_box));
    assert!(top_index > 0);
    assert_geometry_safe(&tree);
}

#[test]
fn untransformed_clip_ancestor_does_not_clip_fixed_subtree() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; background-color: #000000; }
        .clip { position: relative; left: 30px; top: 20px; width: 80px; height: 60px; overflow: clip; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #202020; }
        .flow { width: 140px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .fixed_escape { position: fixed; left: 240px; top: 150px; width: 50px; height: 30px; z-index: 2; background-color: #00ff00; transform: translate(-5px, -4px); }
        .top { position: absolute; left: 55px; top: 35px; width: 70px; height: 40px; z-index: 1; background-color: #0000ff; transform: translate(6px, 4px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip" class="clip">
                <Panel id="flow" class="flow" />
                <Panel id="fixed_escape" class="fixed_escape" />
            </Column>
            <Panel id="top" class="top" />
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip = node_by_id(&tree, "clip");
    let flow = node_by_id(&tree, "flow");
    let fixed = node_by_id(&tree, "fixed_escape");
    let top = node_by_id(&tree, "top");
    assert_eq!(clip.border_box, Rect::new(30.0, 20.0, 80.0, 60.0));
    assert_eq!(flow.border_box, Rect::new(30.0, 20.0, 140.0, 20.0));
    assert_eq!(flow.clip_rect, clip.border_box);
    assert_eq!(fixed.border_box, Rect::new(235.0, 146.0, 50.0, 30.0));
    assert_eq!(fixed.clip_rect, Rect::new(0.0, 0.0, 320.0, 200.0));
    assert!(fixed.visible);
    assert_eq!(tree.hit_test(Point::new(245.0, 155.0)), Some(fixed.id));
    assert!(top.stacking_order < fixed.stacking_order);
    let list = tree.display_list();
    let fill_order: Vec<Rect> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.rect),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    let top_index = fill_order
        .iter()
        .position(|rect| *rect == top.border_box)
        .unwrap();
    let fixed_index = fill_order
        .iter()
        .position(|rect| *rect == fixed.border_box)
        .unwrap();
    assert!(top_index < fixed_index);
    assert_geometry_safe(&tree);
}

#[test]
fn translate_composes_with_per_axis_clip_margin_without_changing_overflow_modes() {
    let sheet = style! { "
        .root { width: 320px; height: 200px; align-items: flex-start; }
        .clip_x { width: 80px; height: 70px; overflow-x: clip; overflow-y: hidden; overflow-clip-margin: 6px; flex-shrink: 0; transform: translate(20px, 10px); }
        .child { width: 40px; height: 30px; flex-shrink: 0; transform: translate(80px, 0px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Column id="clip_x" class="clip_x"><Panel id="child" class="child" /></Column>
        </Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(320, 200));
    let clip_x = node_by_id(&tree, "clip_x");
    let child = node_by_id(&tree, "child");
    assert_eq!(clip_x.overflow_x, rgui_lang::Overflow::Clip);
    assert_eq!(clip_x.overflow_y, rgui_lang::Overflow::Hidden);
    assert_eq!(child.border_box, Rect::new(100.0, 10.0, 40.0, 30.0));
    assert_eq!(child.clip_rect.x, 14.0);
    assert_eq!(child.clip_rect.width, 92.0);
    assert_eq!(child.clip_rect.y, 10.0);
    assert_eq!(child.clip_rect.height, 70.0);
    assert!(child.visible);
    assert_geometry_safe(&tree);
}
