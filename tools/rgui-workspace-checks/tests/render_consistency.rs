use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, Rect, RenderBackend, RenderError,
    RenderTarget,
};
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

fn matrix_scene() -> DisplayList {
    let target = RenderTarget::new(120, 96);
    let affine = Affine2D {
        a: -1.2,
        b: 0.2,
        c: 0.3,
        d: 0.9,
        tx: 55.0,
        ty: 10.0,
    };
    let polygon = ConvexPolygon::from_rect(Rect::new(4.0, 4.0, 60.0, 44.0)).transformed(affine);
    let clip = Clip::from_polygon(polygon.bounds(), polygon);
    let mut list = DisplayList::new(target, Color::rgb(15, 23, 42));
    list.fill_rect_with_affine(
        Rect::new(-10.0, -10.0, 90.0, 70.0),
        Color::rgb(220, 38, 38),
        10.0,
        Some(clip),
        affine,
    );
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 24.0),
        Color::rgb(22, 163, 74),
        7.0,
        None,
        Affine2D::translation(70.0, 48.0).after(Affine2D {
            a: 1.1,
            b: 0.2,
            c: -0.15,
            d: 0.85,
            tx: 0.0,
            ty: 0.0,
        }),
    );
    list.stroke_rect_with_affine(
        Rect::new(0.0, 0.0, 40.0, 28.0),
        Color::rgb(250, 204, 21),
        3.0,
        6.0,
        None,
        Affine2D {
            a: 1.4,
            b: -0.1,
            c: 0.2,
            d: 1.1,
            tx: 14.0,
            ty: 44.0,
        },
    );
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 20.0, 20.0),
        Color::rgb(255, 255, 255),
        0.0,
        None,
        Affine2D {
            a: 1.0,
            b: 2.0,
            c: 2.0,
            d: 4.0,
            tx: 0.0,
            ty: 0.0,
        },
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

#[test]
fn cpu_and_gpu_match_for_matrix_clipping_rounding_stroking_and_singular_skip() {
    let list = matrix_scene();
    let snapshot = list.clone();
    let cpu = CpuRenderer::new().render(&list).expect("CPU render");
    assert_eq!(list, snapshot);
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform matrix conformance: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = match gpu.render(&list) {
        Ok(frame) => frame,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform matrix conformance: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU render error: {other}"),
    };
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("transform matrix render consistency max channel difference: {max_diff}");
    assert!(
        max_diff <= 3,
        "transform matrix max channel difference was {max_diff}"
    );
}
