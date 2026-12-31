use rgui_graphics_core::{Color, ConvexPolygon, DrawCommand, Point, RenderTarget};
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

#[test]
fn rotated_display_commands_use_local_rect_affine_and_exact_clip() {
    let sheet = style! { "
        .root { width: 220px; height: 180px; }
        .rot { position: absolute; left: 80px; top: 50px; width: 60px; height: 30px; background-color: #ff0000; border-color: #0000ff; border-width: 4px; border-radius: 8px; transform-origin: 30px 15px; transform: rotate(45deg); overflow: clip; z-index: 2; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Panel id="rot" class="rot" /></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(220, 180));
    let rot = node_by_id(&tree, "rot");
    let list = tree.display_list();
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
            _ => None,
        })
        .expect("rotated node must emit local-space fill");
    assert_eq!(fill.rect, rot.local_border_box);
    assert_eq!(fill.affine, rot.local_to_final);
    assert_eq!(fill.corner_radius, 8.0);
    let clip = fill
        .clip
        .as_ref()
        .expect("visible node must carry exact clip");
    assert_eq!(clip.rect, rot.clip_rect);
    assert_eq!(clip.polygon, rot.clip_polygon);
    let local = ConvexPolygon::new(vec![
        Point::new(rot.local_border_box.x, rot.local_border_box.y),
        Point::new(rot.local_border_box.right(), rot.local_border_box.y),
        Point::new(rot.local_border_box.right(), rot.local_border_box.bottom()),
        Point::new(rot.local_border_box.x, rot.local_border_box.bottom()),
    ]);
    assert_eq!(
        local.transformed(rot.local_to_final).bounds(),
        rot.border_box
    );
    let stroke = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == Color::rgb(0, 0, 255) => {
                Some(stroke)
            }
            _ => None,
        })
        .expect("border must emit local-space stroke");
    assert_eq!(stroke.rect, rot.local_border_box);
    assert_eq!(stroke.affine, rot.local_to_final);
    assert_eq!(stroke.stroke_width, 4.0);
    assert_eq!(stroke.corner_radius, 8.0);
    assert_eq!(
        stroke.clip.as_ref().map(|value| &value.polygon),
        Some(&rot.clip_polygon)
    );
}
