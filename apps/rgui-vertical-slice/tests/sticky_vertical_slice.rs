use rgui_graphics_core::{Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::LayoutTree;
use rgui_vertical_slice::{sticky_positioning_display_list, sticky_positioning_layout, VIEWPORT};

fn node_border_box(layout: &LayoutTree, id: &str) -> Rect {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
        .border_box
}

fn node_clip_rect(layout: &LayoutTree, id: &str) -> Rect {
    layout
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
        .clip_rect
}

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn assert_sticky_scene_cpu_and_gpu(samples: &[(u32, u32, [u8; 4])]) {
    let list = sticky_positioning_display_list(VIEWPORT);
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, list.target);
    for &(x, y, expected) in samples {
        assert_eq!(
            cpu.pixel(x, y),
            Some(expected),
            "CPU pixel mismatch at ({x}, {y})"
        );
    }
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU sticky scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    for &(x, y, expected) in samples {
        assert_eq!(
            gpu_frame.pixel(x, y),
            Some(expected),
            "GPU sample mismatch at ({x}, {y})"
        );
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("sticky scene max channel difference: {max_diff}");
    assert!(max_diff <= 3, "sticky scene max channel diff: {max_diff}");
}

#[test]
fn sticky_scene_displays_expected_final_geometry_and_is_cpu_gpu_consistent() {
    let layout = sticky_positioning_layout(VIEWPORT);
    assert_rect(
        node_border_box(&layout, "sticky_top_left"),
        Rect::new(12.0, 16.0, 60.0, 60.0),
    );
    assert_rect(
        node_border_box(&layout, "bounded_parent"),
        Rect::new(60.0, 0.0, 150.0, 110.0),
    );
    assert_rect(
        node_border_box(&layout, "sticky_bounded"),
        Rect::new(60.0, 30.0, 80.0, 80.0),
    );
    assert_rect(
        node_border_box(&layout, "clipped_child"),
        Rect::new(60.0, 30.0, 120.0, 20.0),
    );
    assert_rect(
        node_clip_rect(&layout, "clipped_child"),
        Rect::new(60.0, 30.0, 80.0, 80.0),
    );
    assert_rect(
        node_border_box(&layout, "z_positive"),
        Rect::new(220.0, 80.0, 80.0, 80.0),
    );
    assert_rect(
        node_border_box(&layout, "z_negative"),
        Rect::new(240.0, 100.0, 80.0, 80.0),
    );
    assert_sticky_scene_cpu_and_gpu(&[
        (2, 2, [0, 0, 0, 255]),
        (5, 20, [0, 0, 0, 255]),
        (20, 10, [0, 0, 0, 255]),
        (20, 68, [255, 0, 0, 255]),
        (70, 40, [0, 255, 0, 255]),
        (150, 40, [0, 51, 102, 255]),
        (70, 100, [0, 0, 255, 255]),
        (230, 90, [255, 0, 255, 255]),
        (260, 120, [255, 0, 255, 255]),
        (310, 150, [255, 255, 0, 255]),
        (300, 10, [0, 0, 0, 255]),
    ]);
}

#[test]
fn sticky_scene_ports_derive_from_target_dimensions() {
    let target = RenderTarget::new(180, 120);
    let layout = sticky_positioning_layout(target);
    let display_list = sticky_positioning_display_list(target);
    assert_eq!(layout.target(), target);
    assert_eq!(display_list.target, target);
}
