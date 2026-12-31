use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, Rect, RenderTarget,
};

#[test]
fn affine_helpers_store_local_rect_affine_and_exact_clip() {
    let target = RenderTarget::new(64, 64);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let rect = Rect::new(0.0, 0.0, 20.0, 10.0);
    let affine = Affine2D::rotation_degrees(30.0);
    let polygon = ConvexPolygon::from_rect(Rect::new(4.0, 5.0, 30.0, 25.0));
    let clip = Clip::from_polygon(polygon.bounds(), polygon.clone());
    list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 2.0, Some(clip.clone()), affine);
    list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 3.0, 1.0, Some(clip), affine);
    assert_eq!(list.commands.len(), 2);
    match &list.commands[0] {
        DrawCommand::FillRect(fill) => {
            assert_eq!(fill.rect, rect);
            assert_eq!(fill.affine, affine);
            assert_eq!(fill.corner_radius, 2.0);
            assert_eq!(
                fill.clip.as_ref().map(|value| &value.polygon),
                Some(&polygon)
            );
        }
        DrawCommand::StrokeRect(_) => panic!("first command must be fill"),
    }
    match &list.commands[1] {
        DrawCommand::StrokeRect(stroke) => {
            assert_eq!(stroke.rect, rect);
            assert_eq!(stroke.affine, affine);
            assert_eq!(stroke.stroke_width, 3.0);
            assert_eq!(stroke.corner_radius, 1.0);
            assert_eq!(
                stroke.clip.as_ref().map(|value| &value.polygon),
                Some(&polygon)
            );
        }
        DrawCommand::FillRect(_) => panic!("second command must be stroke"),
    }
}

#[test]
fn legacy_helpers_delegate_with_identity_affine() {
    let mut list = DisplayList::new(RenderTarget::new(16, 16), Color::TRANSPARENT);
    let rect = Rect::new(1.0, 2.0, 4.0, 3.0);
    list.fill_rect(rect, Color::rgb(1, 2, 3), 1.0, None);
    list.stroke_rect(rect, Color::rgb(4, 5, 6), 1.0, 0.0, None);
    for command in &list.commands {
        match command {
            DrawCommand::FillRect(fill) => assert_eq!(fill.affine, Affine2D::IDENTITY),
            DrawCommand::StrokeRect(stroke) => assert_eq!(stroke.affine, Affine2D::IDENTITY),
        }
    }
}
