use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, Point, Rect, RenderBackend, RenderError,
    RenderTarget,
};
use rgui_graphics_gpu::GpuRenderer;

#[test]
fn gpu_renders_or_returns_explicit_unavailable_error() {
    let target = RenderTarget::new(8, 8);
    let mut list = DisplayList::new(target, Color::rgb(1, 2, 3));
    list.fill_rect(
        Rect::new(2.0, 2.0, 4.0, 4.0),
        Color::rgb(0, 255, 0),
        1.0,
        None,
    );
    match GpuRenderer::new() {
        Ok(mut renderer) => {
            assert_eq!(renderer.backend_name(), "gpu-wgpu");
            let frame = renderer.render(&list).unwrap();
            assert_eq!(frame.target, target);
            assert_eq!(frame.pixel(4, 4), Some([0, 255, 0, 255]));
        }
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU render: explicit GpuUnavailable: {reason}");
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    }
}

#[test]
fn gpu_renders_exact_rotated_clip_and_rejects_aabb_corner() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let polygon = ConvexPolygon::from_rect(Rect::new(8.0, 8.0, 16.0, 16.0)).transformed(
        Affine2D::translation(16.0, 16.0)
            .after(Affine2D::rotation_degrees(45.0))
            .after(Affine2D::translation(-16.0, -16.0)),
    );
    assert!(polygon.bounds().contains(Point::new(5.5, 5.5)));
    assert!(!polygon.contains(Point::new(5.5, 5.5)));
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 32.0),
        Color::rgb(0, 255, 0),
        0.0,
        Some(Clip::from_polygon(polygon.bounds(), polygon)),
        Affine2D::IDENTITY,
    );
    match GpuRenderer::new() {
        Ok(mut renderer) => {
            let frame = renderer.render(&list).unwrap();
            assert_eq!(frame.pixel(16, 16), Some([0, 255, 0, 255]));
            assert_eq!(frame.pixel(5, 5), Some([0, 0, 0, 0]));
        }
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU rotated clip render: explicit GpuUnavailable: {reason}");
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    }
}

#[test]
fn gpu_undersized_clip_rect_is_expanded_to_polygon_bounds() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let polygon = ConvexPolygon::from_rect(Rect::new(4.0, 4.0, 24.0, 24.0));
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 32.0),
        Color::rgb(0, 255, 0),
        0.0,
        Some(Clip::from_polygon(Rect::new(0.0, 0.0, 1.0, 1.0), polygon)),
        Affine2D::IDENTITY,
    );
    match GpuRenderer::new() {
        Ok(mut renderer) => {
            let frame = renderer.render(&list).unwrap();
            assert_eq!(frame.pixel(16, 16), Some([0, 255, 0, 255]));
            assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]));
        }
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU undersized clip rect render: explicit GpuUnavailable: {reason}");
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    }
}

#[test]
fn gpu_renders_skew_parallelogram_exact_clip_and_skips_singular() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let affine = Affine2D::translation(4.0, 4.0).after(Affine2D::skew_degrees(30.0, -10.0));
    let clip_polygon =
        ConvexPolygon::from_rect(Rect::new(0.0, 0.0, 20.0, 16.0)).transformed(affine);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 20.0, 16.0),
        Color::rgb(0, 255, 0),
        0.0,
        Some(Clip::from_polygon(clip_polygon.bounds(), clip_polygon)),
        affine,
    );
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 32.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
        Affine2D::skew_degrees(45.0, 45.0),
    );
    match GpuRenderer::new() {
        Ok(mut renderer) => {
            let frame = renderer.render(&list).unwrap();
            assert_eq!(frame.pixel(12, 10), Some([0, 255, 0, 255]));
            assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]));
        }
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU skew render: explicit GpuUnavailable: {reason}");
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    }
}
