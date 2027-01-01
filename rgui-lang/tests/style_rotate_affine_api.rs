use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, Rect, RenderTarget,
};
use rgui_lang::{LayoutNode, Length, Style, Transform, TransformOrigin};

fn assert_clone<T: Clone>() {}

#[test]
fn public_rotate_and_affine_surface_is_available() {
    assert_clone::<Clip>();
    let transform = Transform::Rotate { degrees: 0.0 };
    assert_eq!(transform, Transform::Rotate { degrees: 0.0 });
    let style = Style {
        transform: Some(transform),
        transform_origin: Some(TransformOrigin {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        }),
        ..Style::default()
    };
    assert_eq!(style.transform, Some(Transform::Rotate { degrees: 0.0 }));
    assert_eq!(
        style.transform_origin,
        Some(TransformOrigin {
            x: Length::Px(1.0),
            y: Length::Px(2.0),
        })
    );
    let _: fn(&LayoutNode) -> (f32, Rect, Affine2D, &ConvexPolygon) = |node| {
        (
            node.rotate,
            node.local_border_box,
            node.local_to_final,
            &node.border_polygon,
        )
    };
}

#[test]
fn clip_polygon_and_display_list_affine_methods_preserve_old_defaults() {
    let rect = Rect::new(1.0, 2.0, 30.0, 40.0);
    let clip = Clip::new(rect);
    assert_eq!(clip.polygon, ConvexPolygon::from_rect(rect));
    assert_eq!(clip.rect, clip.polygon.bounds());
    assert_eq!(clip.clone(), clip);

    let target = RenderTarget::new(64, 64);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(rect, Color::rgb(1, 2, 3), 4.0, None);
    let affine = Affine2D::translation(5.0, -2.0);
    list.fill_rect_with_affine(rect, Color::rgb(4, 5, 6), 4.0, None, affine);
    list.stroke_rect(rect, Color::rgb(7, 8, 9), 1.0, 2.0, None);
    list.stroke_rect_with_affine(rect, Color::rgb(10, 11, 12), 1.0, 2.0, None, affine);

    match &list.commands[0] {
        DrawCommand::FillRect(fill) => assert_eq!(fill.affine, Affine2D::IDENTITY),
        DrawCommand::StrokeRect(stroke) => panic!("expected fill, got {stroke:?}"),
    }
    match &list.commands[1] {
        DrawCommand::FillRect(fill) => assert_eq!(fill.affine, affine),
        DrawCommand::StrokeRect(stroke) => panic!("expected fill, got {stroke:?}"),
    }
    match &list.commands[2] {
        DrawCommand::StrokeRect(stroke) => assert_eq!(stroke.affine, Affine2D::IDENTITY),
        DrawCommand::FillRect(fill) => panic!("expected stroke, got {fill:?}"),
    }
    match &list.commands[3] {
        DrawCommand::StrokeRect(stroke) => assert_eq!(stroke.affine, affine),
        DrawCommand::FillRect(fill) => panic!("expected stroke, got {fill:?}"),
    }
}
