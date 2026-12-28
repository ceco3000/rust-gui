use rgui_graphics_core::{Color, DisplayList, Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;

fn scene() -> DisplayList {
    let target = RenderTarget::new(64, 48);
    let mut list = DisplayList::new(target, Color::rgb(15, 23, 42));
    list.fill_rect(
        Rect::new(8.0, 8.0, 48.0, 32.0),
        Color::rgb(37, 99, 235),
        8.0,
        None,
    );
    list.stroke_rect(
        Rect::new(12.0, 12.0, 40.0, 24.0),
        Color::rgb(255, 255, 255),
        2.0,
        4.0,
        None,
    );
    list
}

#[test]
fn cpu_and_gpu_match_on_solid_interiors_with_bounded_edge_difference() {
    let list = scene();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU conformance: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    assert_eq!(cpu.pixel(20, 20), gpu_frame.pixel(20, 20));
    assert_eq!(cpu.pixel(32, 24), gpu_frame.pixel(32, 24));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or(0);
    eprintln!("render_consistency max channel difference: {max_diff}");
    assert!(max_diff <= 3, "max channel difference was {max_diff}");
}
