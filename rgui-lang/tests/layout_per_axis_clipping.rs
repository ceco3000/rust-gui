use rgui_graphics_core::{Clip, DrawCommand, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
}

fn command_matches_visible_node(tree: &LayoutTree) {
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

#[test]
fn single_axis_clip_preserves_the_other_axis_and_hit_area() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .clip_x { width: 50px; height: 20px; overflow-x: hidden; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #112233; }
        .target { width: 80px; height: 40px; flex-shrink: 0; background-color: #ff0000; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="clip" class="clip_x"><Panel id="target" class="target" /></Column></Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let target = node_by_id(&tree, "target");
    assert_eq!(target.clip_rect.x, 0.0);
    assert_eq!(target.clip_rect.width, 50.0);
    assert!(target.clip_rect.height >= 39.999);
    assert!(target.visible);
    assert_eq!(tree.hit_test(Point::new(10.0, 30.0)), Some(target.id));
    assert_ne!(tree.hit_test(Point::new(60.0, 10.0)), Some(target.id));
    command_matches_visible_node(&tree);
}

#[test]
fn nested_axes_intersect_separately_and_empty_intersection_is_normalized() {
    let sheet = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; flex-direction: column; }
        .outer { width: 30px; height: 40px; overflow-x: hidden; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; }
        .inner { width: 20px; height: 15px; overflow-x: visible; overflow-y: hidden; flex-shrink: 0; margin: 40px; align-items: flex-start; flex-direction: column; }
        .target { width: 20px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column class="outer"><Column id="inner" class="inner"><Panel id="target" class="target" /></Column></Column></Column>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 80));
    let target = node_by_id(&tree, "target");
    assert!(target.clip_rect.x.is_finite() && target.clip_rect.y.is_finite());
    assert!(target.clip_rect.width.is_finite() && target.clip_rect.height.is_finite());
    assert!(target.clip_rect.width >= 0.0 && target.clip_rect.height >= 0.0);
    assert!(!target.visible);
    assert_ne!(tree.hit_test(Point::new(45.0, 5.0)), Some(target.id));
    assert!(tree.display_list().commands.iter().all(|command| {
        let rect = match command {
            DrawCommand::FillRect(fill) => fill.rect,
            DrawCommand::StrokeRect(stroke) => stroke.rect,
        };
        rect != target.border_box
    }));
    command_matches_visible_node(&tree);
}
