use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderTarget, StrokeRect,
};
use rgui_graphics_cpu::CpuRenderer;

#[derive(Debug, Clone, Copy)]
enum Transform {
    Translate(f32, f32),
    Scale(f32, f32),
    Rotate(f32),
    Skew(f32, f32),
}

impl Transform {
    fn affine(self) -> Affine2D {
        match self {
            Self::Translate(x, y) => Affine2D::translation(x, y),
            Self::Scale(x, y) => Affine2D::scaling(x, y),
            Self::Rotate(degrees) => Affine2D::rotation_degrees(degrees),
            Self::Skew(x_degrees, y_degrees) => Affine2D::skew_degrees(x_degrees, y_degrees),
        }
    }
}

fn final_affine(functions: &[Transform]) -> Affine2D {
    functions
        .iter()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            accumulator.after(function.affine())
        })
}

fn fill_for_color(list: &DisplayList, color: Color) -> &FillRect {
    list.commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == color => Some(fill),
            DrawCommand::FillRect(_) | DrawCommand::StrokeRect(_) => None,
        })
        .expect("expected fill command")
}

fn stroke_for_color(list: &DisplayList, color: Color) -> &StrokeRect {
    list.commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == color => Some(stroke),
            DrawCommand::FillRect(_) | DrawCommand::StrokeRect(_) => None,
        })
        .expect("expected stroke command")
}

fn render_cpu(list: &DisplayList) -> Frame {
    CpuRenderer::new().render(list).expect("CPU render")
}

fn find_pixel<F>(width: u32, height: u32, predicate: F) -> (u32, u32)
where
    F: Fn(Point) -> bool,
{
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .find(|&(x, y)| predicate(Point::new(x as f32 + 0.5, y as f32 + 0.5)))
        .expect("expected at least one matching pixel")
}

#[test]
fn single_function_commands_keep_local_fields_and_render_at_final_affine() {
    let affine = final_affine(&[Transform::Translate(4.0, 3.0)]);
    let rect = Rect::new(0.0, 0.0, 8.0, 6.0);
    let mut list = DisplayList::new(RenderTarget::new(20, 16), Color::TRANSPARENT);
    list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 0.0, None, affine);
    list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 1.0, 0.0, None, affine);

    let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.corner_radius, 0.0);
    assert_eq!(fill.clip, None);
    let stroke = stroke_for_color(&list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, rect);
    assert_eq!(stroke.affine, affine);
    assert_eq!(stroke.stroke_width, 1.0);
    assert_eq!(stroke.corner_radius, 0.0);
    assert_eq!(stroke.clip, None);

    let frame = render_cpu(&list);
    assert_eq!(frame.pixel(8, 6), Some([255, 0, 0, 255]));
    assert_eq!(frame.pixel(4, 3), Some([0, 0, 255, 255]));
    assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]));
}

#[test]
fn ordered_mixed_list_is_non_commutative_and_maps_points_as_f1_after_f2() {
    let forward = final_affine(&[
        Transform::Translate(24.0, 24.0),
        Transform::Translate(6.0, 4.0),
        Transform::Rotate(90.0),
    ]);
    let reverse = final_affine(&[
        Transform::Translate(24.0, 24.0),
        Transform::Rotate(90.0),
        Transform::Translate(6.0, 4.0),
    ]);
    assert_eq!(
        forward.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(30.0, 28.0))
    );
    assert_eq!(
        reverse.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(20.0, 30.0))
    );
    assert_ne!(forward, reverse);

    let rect = Rect::new(-8.0, -8.0, 16.0, 16.0);
    let mut forward_list = DisplayList::new(RenderTarget::new(64, 64), Color::TRANSPARENT);
    forward_list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 0.0, None, forward);
    let mut reverse_list = DisplayList::new(RenderTarget::new(64, 64), Color::TRANSPARENT);
    reverse_list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, reverse);

    let forward_fill = fill_for_color(&forward_list, Color::rgb(255, 0, 0));
    assert_eq!(forward_fill.rect, rect);
    assert_eq!(forward_fill.affine, forward);
    let reverse_fill = fill_for_color(&reverse_list, Color::rgb(0, 255, 0));
    assert_eq!(reverse_fill.rect, rect);
    assert_eq!(reverse_fill.affine, reverse);

    let forward_frame = render_cpu(&forward_list);
    let reverse_frame = render_cpu(&reverse_list);
    assert_eq!(forward_frame.pixel(30, 28), Some([255, 0, 0, 255]));
    assert_eq!(forward_frame.pixel(20, 30), Some([0, 0, 0, 0]));
    assert_eq!(reverse_frame.pixel(20, 30), Some([0, 255, 0, 255]));
    assert_eq!(reverse_frame.pixel(30, 28), Some([0, 0, 0, 0]));
    assert_ne!(forward_frame, reverse_frame);
}

#[test]
fn negative_and_non_uniform_scale_reflects_the_local_rect() {
    let affine = final_affine(&[Transform::Translate(32.0, 0.0), Transform::Scale(-2.0, 3.0)]);
    assert_eq!(
        affine.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(32.0, 0.0))
    );
    assert_eq!(
        affine.map_point(Point::new(10.0, 10.0)),
        Some(Point::new(12.0, 30.0))
    );
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
    let mut list = DisplayList::new(RenderTarget::new(44, 36), Color::TRANSPARENT);
    list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, affine);

    let fill = fill_for_color(&list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, affine);

    let frame = render_cpu(&list);
    assert_eq!(frame.pixel(22, 15), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(10, 15), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(34, 15), Some([0, 0, 0, 0]));
}

#[test]
fn rotated_and_skewed_list_clip_uses_exact_polygon_not_aabb_corners() {
    let affine = final_affine(&[
        Transform::Translate(16.0, 16.0),
        Transform::Rotate(45.0),
        Transform::Skew(12.0, 0.0),
        Transform::Translate(-16.0, -16.0),
    ]);
    let polygon = ConvexPolygon::from_rect(Rect::new(8.0, 8.0, 16.0, 16.0)).transformed(affine);
    assert_ne!(polygon, ConvexPolygon::from_rect(polygon.bounds()));
    let clip = Clip::from_polygon(polygon.bounds(), polygon.clone());
    let local_rect = Rect::new(-20.0, -20.0, 80.0, 80.0);
    let mut list = DisplayList::new(RenderTarget::new(32, 32), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        local_rect,
        Color::rgb(0, 255, 0),
        0.0,
        Some(clip.clone()),
        affine,
    );

    let fill = fill_for_color(&list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, local_rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.clip, Some(clip.clone()));
    assert_eq!(
        fill.clip.as_ref().map(|value| &value.polygon),
        Some(&polygon)
    );

    let outside = find_pixel(32, 32, |point| {
        clip.rect.contains(point) && !polygon.contains(point)
    });
    let inside = find_pixel(32, 32, |point| polygon.contains(point));
    let frame = render_cpu(&list);
    assert_eq!(frame.pixel(outside.0, outside.1), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(inside.0, inside.1), Some([0, 255, 0, 255]));
}

#[test]
fn local_corner_radius_and_stroke_width_deform_with_final_list_affine() {
    let affine = final_affine(&[Transform::Translate(4.0, 4.0), Transform::Scale(4.0, 2.0)]);
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);

    let mut fill_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 3.0, None, affine);
    let fill = fill_for_color(&fill_list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.corner_radius, 3.0);
    let fill_frame = render_cpu(&fill_list);
    assert_eq!(fill_frame.pixel(24, 14), Some([0, 255, 0, 255]));
    assert_eq!(fill_frame.pixel(4, 4), Some([0, 0, 0, 0]));

    let mut stroke_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 3.0, None, affine);
    let stroke = stroke_for_color(&stroke_list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, rect);
    assert_eq!(stroke.affine, affine);
    assert_eq!(stroke.stroke_width, 2.0);
    assert_eq!(stroke.corner_radius, 3.0);
    let stroke_frame = render_cpu(&stroke_list);
    assert_eq!(stroke_frame.pixel(8, 14), Some([0, 0, 255, 255]));
    assert_eq!(stroke_frame.pixel(24, 14), Some([0, 0, 0, 0]));
    assert_eq!(stroke_frame.pixel(4, 4), Some([0, 0, 0, 0]));
}

fn singular_display_list(clear: Color, paint: Color) -> DisplayList {
    let affines = [
        final_affine(&[Transform::Scale(0.0, 1.0)]),
        final_affine(&[Transform::Skew(45.0, 45.0)]),
        final_affine(&[
            Transform::Translate(4.0, 4.0),
            Transform::Scale(0.5, 2.0),
            Transform::Skew(45.0, 45.0),
            Transform::Rotate(30.0),
        ]),
    ];
    let mut list = DisplayList::new(RenderTarget::new(24, 24), clear);
    for affine in affines {
        assert!(affine.inverse().is_none());
        list.fill_rect_with_affine(Rect::new(0.0, 0.0, 24.0, 24.0), paint, 0.0, None, affine);
        list.stroke_rect_with_affine(
            Rect::new(0.0, 0.0, 24.0, 24.0),
            paint,
            2.0,
            0.0,
            None,
            affine,
        );
    }
    list
}

#[test]
fn zero_scale_singular_skew_and_composed_singular_commands_emit_no_pixels() {
    let transparent = render_cpu(&singular_display_list(
        Color::TRANSPARENT,
        Color::rgb(255, 0, 0),
    ));
    assert!(transparent.rgba8.iter().all(|channel| *channel == 0));

    let baseline = render_cpu(&singular_display_list(
        Color::rgb(0, 0, 255),
        Color::rgb(255, 0, 0),
    ));
    assert!(baseline
        .rgba8
        .chunks_exact(4)
        .all(|pixel| pixel == [0, 0, 255, 255]));
}
