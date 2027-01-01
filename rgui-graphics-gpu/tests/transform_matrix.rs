use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderError, RenderTarget, StrokeRect,
};
use rgui_graphics_gpu::GpuRenderer;

fn matrix(a: f32, b: f32, c: f32, d: f32, tx: f32, ty: f32) -> Affine2D {
    Affine2D { a, b, c, d, tx, ty }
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

fn render_gpu_or_skip(list: &DisplayList, scene: &str) -> Option<Frame> {
    let mut renderer = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform matrix {scene}: explicit GpuUnavailable: {reason}");
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    match renderer.render(list) {
        Ok(frame) => Some(frame),
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform matrix {scene}: explicit GpuUnavailable: {reason}");
            None
        }
        Err(other) => panic!("unexpected GPU render error for {scene}: {other}"),
    }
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

fn rounded_sdf(local: Point, rect: Rect, radius: f32) -> f32 {
    let half_width = rect.width * 0.5;
    let half_height = rect.height * 0.5;
    let center_x = rect.x + half_width;
    let center_y = rect.y + half_height;
    let radius = radius.min(half_width).min(half_height);
    let qx = (local.x - center_x).abs() - (half_width - radius);
    let qy = (local.y - center_y).abs() - (half_height - radius);
    qx.max(qy).min(0.0) + (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - radius
}

#[test]
fn gpu_matrix_commands_keep_local_fields_exact_clip_rounding_stroke_and_transparency() {
    let target = RenderTarget::new(160, 120);
    let affine = matrix(-1.1, 0.25, 0.35, 0.95, 90.0, 10.0);
    let clip_polygon =
        ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 64.0, 44.0)).transformed(affine);
    let clip = Clip::from_polygon(clip_polygon.bounds(), clip_polygon.clone());
    let local_rect = Rect::new(-10.0, -10.0, 90.0, 70.0);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect_with_affine(
        local_rect,
        Color::rgb(255, 0, 0),
        0.0,
        Some(clip.clone()),
        affine,
    );
    let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
    assert_eq!(fill.rect, local_rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.corner_radius, 0.0);
    assert_eq!(fill.clip, Some(clip.clone()));
    assert_eq!(
        fill.clip.as_ref().map(|value| &value.polygon),
        Some(&clip_polygon)
    );

    let (inside_x, inside_y) = find_pixel(160, 120, |point| clip_polygon.contains(point));
    let (outside_x, outside_y) = find_pixel(160, 120, |point| {
        clip.rect.contains(point) && !clip_polygon.contains(point)
    });
    if let Some(frame) = render_gpu_or_skip(&list, "exact matrix clip") {
        assert_eq!(frame.target, target);
        assert_eq!(frame.pixel(inside_x, inside_y), Some([255, 0, 0, 255]));
        assert_eq!(frame.pixel(outside_x, outside_y), Some([0, 0, 0, 0]));
    }

    let local = Rect::new(0.0, 0.0, 60.0, 40.0);
    let mut rounded_list = DisplayList::new(target, Color::TRANSPARENT);
    rounded_list.fill_rect_with_affine(local, Color::rgb(0, 255, 0), 12.0, None, affine);
    let rounded = fill_for_color(&rounded_list, Color::rgb(0, 255, 0));
    assert_eq!(rounded.rect, local);
    assert_eq!(rounded.affine, affine);
    assert_eq!(rounded.corner_radius, 12.0);
    let inverse = affine.inverse().expect("non-singular matrix");
    let (rounded_in_x, rounded_in_y) = find_pixel(160, 120, |point| {
        let Some(local_point) = inverse.map_point(point) else {
            return false;
        };
        local.contains(local_point) && rounded_sdf(local_point, local, 12.0) < -1.0
    });
    let (rounded_out_x, rounded_out_y) = find_pixel(160, 120, |point| {
        let Some(local_point) = inverse.map_point(point) else {
            return false;
        };
        local.contains(local_point) && rounded_sdf(local_point, local, 12.0) > 1.0
    });
    if let Some(frame) = render_gpu_or_skip(&rounded_list, "local rounded sdf") {
        assert_eq!(
            frame.pixel(rounded_in_x, rounded_in_y),
            Some([0, 255, 0, 255])
        );
        assert_eq!(
            frame.pixel(rounded_out_x, rounded_out_y),
            Some([0, 0, 0, 0])
        );
    }

    let stroke_rect = Rect::new(0.0, 0.0, 54.0, 40.0);
    let mut stroke_list = DisplayList::new(target, Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(stroke_rect, Color::rgb(0, 0, 255), 2.0, 6.0, None, affine);
    let stroke = stroke_for_color(&stroke_list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, stroke_rect);
    assert_eq!(stroke.affine, affine);
    assert_eq!(stroke.stroke_width, 2.0);
    assert_eq!(stroke.corner_radius, 6.0);
    let (stroke_x, stroke_y) = find_pixel(160, 120, |point| {
        let Some(local_point) = inverse.map_point(point) else {
            return false;
        };
        local_point.x >= 0.55
            && local_point.x <= 1.45
            && local_point.y >= 12.0
            && local_point.y <= 28.0
    });
    let (center_x, center_y) = find_pixel(160, 120, |point| {
        let Some(local_point) = inverse.map_point(point) else {
            return false;
        };
        (local_point.x - 27.0).abs() <= 2.0 && (local_point.y - 20.0).abs() <= 2.0
    });
    if let Some(frame) = render_gpu_or_skip(&stroke_list, "local rounded stroke") {
        assert_eq!(frame.pixel(stroke_x, stroke_y), Some([0, 0, 255, 255]));
        assert_eq!(frame.pixel(center_x, center_y), Some([0, 0, 0, 0]));
    }
}

#[test]
fn gpu_ordered_matrix_and_translate_lists_are_non_commutative_and_singular_commands_skip() {
    let translate = Affine2D::translation(24.0, 24.0);
    let scale_matrix = matrix(2.0, 0.0, 0.0, 3.0, 0.0, 0.0);
    let forward = Affine2D::IDENTITY.after(translate).after(scale_matrix);
    let reverse = Affine2D::IDENTITY.after(scale_matrix).after(translate);
    assert_eq!(
        forward.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(24.0, 24.0))
    );
    assert_eq!(
        reverse.map_point(Point::new(0.0, 0.0)),
        Some(Point::new(48.0, 72.0))
    );
    assert_ne!(forward, reverse);

    let rect = Rect::new(0.0, 0.0, 8.0, 8.0);
    let mut forward_list = DisplayList::new(RenderTarget::new(96, 120), Color::TRANSPARENT);
    forward_list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 0.0, None, forward);
    let mut reverse_list = DisplayList::new(RenderTarget::new(96, 120), Color::TRANSPARENT);
    reverse_list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, reverse);
    assert_eq!(
        fill_for_color(&forward_list, Color::rgb(255, 0, 0)).rect,
        rect
    );
    assert_eq!(
        fill_for_color(&forward_list, Color::rgb(255, 0, 0)).affine,
        forward
    );
    assert_eq!(
        fill_for_color(&reverse_list, Color::rgb(0, 255, 0)).rect,
        rect
    );
    assert_eq!(
        fill_for_color(&reverse_list, Color::rgb(0, 255, 0)).affine,
        reverse
    );
    if let Some(frame) = render_gpu_or_skip(&forward_list, "ordered matrix forward") {
        assert_eq!(frame.pixel(30, 30), Some([255, 0, 0, 255]));
        assert_eq!(frame.pixel(56, 80), Some([0, 0, 0, 0]));
        let reverse_frame = render_gpu_or_skip(&reverse_list, "ordered matrix reverse")
            .expect("GPU availability must remain consistent within a test");
        assert_eq!(reverse_frame.pixel(56, 80), Some([0, 255, 0, 255]));
        assert_eq!(reverse_frame.pixel(30, 30), Some([0, 0, 0, 0]));
        assert_ne!(frame, reverse_frame);
    }

    let singular_affines = [
        matrix(1.0, 2.0, 2.0, 4.0, 0.0, 0.0),
        matrix(1.0, 0.0, 1.0, 0.0000001, 0.0, 0.0),
        Affine2D::scaling(0.0, 0.0),
        Affine2D::IDENTITY
            .after(translate)
            .after(Affine2D::scaling(0.5, 2.0))
            .after(scale_matrix)
            .after(Affine2D::scaling(0.0, 1.0)),
    ];
    let mut singular_list = DisplayList::new(RenderTarget::new(24, 24), Color::rgb(0, 0, 255));
    for affine in singular_affines {
        assert!(affine.inverse().is_none());
        singular_list.fill_rect_with_affine(
            Rect::new(0.0, 0.0, 24.0, 24.0),
            Color::rgb(255, 0, 0),
            0.0,
            None,
            affine,
        );
        singular_list.stroke_rect_with_affine(
            Rect::new(0.0, 0.0, 24.0, 24.0),
            Color::rgb(255, 0, 0),
            2.0,
            0.0,
            None,
            affine,
        );
    }
    if let Some(frame) = render_gpu_or_skip(&singular_list, "singular skip baseline") {
        assert!(frame
            .rgba8
            .chunks_exact(4)
            .all(|pixel| pixel == [0, 0, 255, 255]));
    }
}

#[test]
fn gpu_matrix_non_uniform_scale_and_reflection_deform_rounding_and_stroke() {
    let affine = Affine2D::translation(4.0, 4.0).after(matrix(4.0, 0.0, 0.0, 2.0, 0.0, 0.0));
    assert_eq!(affine, matrix(4.0, 0.0, 0.0, 2.0, 4.0, 4.0));
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
    let mut fill_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 3.0, None, affine);
    let fill = fill_for_color(&fill_list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.corner_radius, 3.0);
    if let Some(frame) = render_gpu_or_skip(&fill_list, "non-uniform matrix rounded fill") {
        assert_eq!(frame.pixel(24, 14), Some([0, 255, 0, 255]));
        assert_eq!(frame.pixel(4, 4), Some([0, 0, 0, 0]));
    }

    let mut stroke_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 3.0, None, affine);
    let stroke = stroke_for_color(&stroke_list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, rect);
    assert_eq!(stroke.affine, affine);
    assert_eq!(stroke.stroke_width, 2.0);
    assert_eq!(stroke.corner_radius, 3.0);
    if let Some(frame) = render_gpu_or_skip(&stroke_list, "non-uniform matrix rounded stroke") {
        assert_eq!(frame.pixel(8, 14), Some([0, 0, 255, 255]));
        assert_eq!(frame.pixel(24, 14), Some([0, 0, 0, 0]));
        assert_eq!(frame.pixel(4, 4), Some([0, 0, 0, 0]));
    }
}
