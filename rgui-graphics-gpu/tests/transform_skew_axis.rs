use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Point, Rect,
    RenderBackend, RenderTarget, StrokeRect,
};

fn skew_affine() -> Affine2D {
    Affine2D::translation(24.0, 24.0)
        .after(Affine2D::skew_degrees(20.0, 0.0))
        .after(Affine2D::translation(-12.0, -12.0))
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

fn render_gpu_or_skip(
    list: &rgui_graphics_core::DisplayList,
    scene: &str,
) -> Option<rgui_graphics_core::Frame> {
    let mut renderer = match rgui_graphics_gpu::GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(rgui_graphics_core::RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU skew axis {scene}: explicit GpuUnavailable: {reason}");
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    Some(renderer.render(list).expect("GPU render"))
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
fn gpu_skew_axis_commands_keep_local_fields_and_render_at_final_affine() {
    let affine = skew_affine();
    let rect = Rect::new(0.0, 0.0, 24.0, 24.0);
    let target = RenderTarget::new(64, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 4.0, None, affine);
    list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 3.0, None, affine);

    let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.corner_radius, 4.0);
    assert_eq!(fill.affine, affine);
    let stroke = stroke_for_color(&list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, rect);
    assert_eq!(stroke.stroke_width, 2.0);
    assert_eq!(stroke.corner_radius, 3.0);
    assert_eq!(stroke.affine, affine);
    assert_eq!(
        affine.map_point(Point::new(12.0, 12.0)),
        Some(Point::new(24.0, 24.0))
    );

    if let Some(frame) = render_gpu_or_skip(&list, "local fields and center") {
        assert_eq!(frame.target, target);
        assert_eq!(frame.pixel(24, 24), Some([255, 0, 0, 255]));
        assert_eq!(frame.pixel(62, 30), Some([0, 0, 0, 0]));
    }
}

#[test]
fn gpu_exact_skew_clip_and_non_polygon_aabb_corners_are_transparent() {
    let affine = skew_affine();
    let target = RenderTarget::new(64, 32);
    let rect = Rect::new(0.0, 0.0, 24.0, 24.0);
    let shape = ConvexPolygon::from_rect(rect).transformed(affine);
    assert_ne!(shape, ConvexPolygon::from_rect(shape.bounds()));

    let mut unclipped = DisplayList::new(target, Color::TRANSPARENT);
    unclipped.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, affine);
    let inside_shape = find_pixel(64, 32, |point| shape.contains(point));
    let aabb_corner = find_pixel(64, 32, |point| {
        shape.bounds().contains(point) && !shape.contains(point)
    });
    if let Some(frame) = render_gpu_or_skip(&unclipped, "exact polygon AABB") {
        assert_eq!(
            frame.pixel(inside_shape.0, inside_shape.1),
            Some([0, 255, 0, 255])
        );
        assert_eq!(
            frame.pixel(aabb_corner.0, aabb_corner.1),
            Some([0, 0, 0, 0])
        );
    }

    let clip_polygon =
        ConvexPolygon::from_rect(Rect::new(4.0, 4.0, 16.0, 16.0)).transformed(affine);
    let clip = Clip::from_polygon(clip_polygon.bounds(), clip_polygon.clone());
    let mut clipped = DisplayList::new(target, Color::TRANSPARENT);
    clipped.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, Some(clip.clone()), affine);
    let fill = fill_for_color(&clipped, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.clip, Some(clip.clone()));
    let outside_clip = find_pixel(64, 32, |point| {
        shape.contains(point)
            && clip_polygon.bounds().contains(point)
            && !clip_polygon.contains(point)
    });
    let inside_clip = find_pixel(64, 32, |point| {
        shape.contains(point) && clip_polygon.contains(point)
    });
    if let Some(frame) = render_gpu_or_skip(&clipped, "exact skew clip polygon") {
        assert_eq!(
            frame.pixel(inside_clip.0, inside_clip.1),
            Some([0, 255, 0, 255])
        );
        assert_eq!(
            frame.pixel(outside_clip.0, outside_clip.1),
            Some([0, 0, 0, 0])
        );
    }
}

fn singular_display_list(clear: Color, paint: Color) -> DisplayList {
    let affines = [
        Affine2D::skew_degrees(45.0, 0.0).after(Affine2D::skew_degrees(45.0, 45.0)),
        Affine2D::skew_degrees(0.0, -30.0).after(Affine2D::scaling(1.0, 0.0)),
        Affine2D::skew_degrees(90.0, 0.0),
    ];
    let mut list = DisplayList::new(RenderTarget::new(32, 32), clear);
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
fn gpu_singular_skew_axis_combinations_emit_no_pixels() {
    let transparent = singular_display_list(Color::TRANSPARENT, Color::rgb(255, 0, 0));
    if let Some(frame) = render_gpu_or_skip(&transparent, "singular transparent baseline") {
        assert!(frame.rgba8.iter().all(|channel| *channel == 0));
        let baseline = singular_display_list(Color::rgb(0, 0, 255), Color::rgb(255, 0, 0));
        let baseline_frame = render_gpu_or_skip(&baseline, "singular solid baseline")
            .expect("GPU availability must remain consistent within a test");
        assert!(baseline_frame
            .rgba8
            .chunks_exact(4)
            .all(|pixel| pixel == [0, 0, 255, 255]));
    }
}
