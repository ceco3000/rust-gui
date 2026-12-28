use rgui_graphics_core::{Color, DisplayList, Rect, RenderBackend, RenderError, RenderTarget};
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
