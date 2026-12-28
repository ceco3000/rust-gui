use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::{Color, RenderBackend, RenderError};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_vertical_slice::VerticalSlice;

#[test]
fn click_updates_state_display_list_and_cpu_frame() {
    let mut slice = VerticalSlice::default();
    let before = CpuRenderer::new().render(&slice.display_list()).unwrap();
    assert_eq!(before.pixel(40, 80), Some([37, 99, 235, 255]));
    assert_eq!(before.pixel(2, 2), Some([15, 23, 42, 255]));
    slice.dispatch(CounterCardEvent {
        button: ButtonEvent::Activate,
    });
    assert_eq!(slice.state.button.count, 1);
    let after = CpuRenderer::new().render(&slice.display_list()).unwrap();
    assert_eq!(after.target, before.target);
    assert_eq!(after.pixel(40, 80), Some([22, 163, 74, 255]));
    assert_eq!(after.pixel(2, 2), Some([15, 23, 42, 255]));
    assert!(after.rgba8.iter().any(|channel| *channel != 0));
    assert_eq!(Color::rgb(15, 23, 42).a, 255);
}

#[test]
fn cpu_and_gpu_render_same_slice_within_declared_tolerance() {
    let mut slice = VerticalSlice::default();
    slice.dispatch(CounterCardEvent {
        button: ButtonEvent::Activate,
    });
    let list = slice.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU vertical slice: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    assert_eq!(cpu.pixel(40, 80), gpu_frame.pixel(40, 80));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("vertical slice max channel difference: {max_diff}");
    assert!(max_diff <= 3, "vertical slice max channel diff: {max_diff}");
}
