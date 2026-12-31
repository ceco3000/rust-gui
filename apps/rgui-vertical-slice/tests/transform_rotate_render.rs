use rgui_graphics_core::{RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{compute_layout, style, view, ViewNode};

#[test]
fn rotated_affine_clip_and_local_radius_match_between_cpu_and_gpu() {
    let sheet = style! { "
        .root { width: 100px; height: 100px; background-color: #000000; }
        .clip { position: absolute; left: 20px; top: 20px; width: 60px; height: 60px; overflow: clip; transform-origin: 30px 30px; transform: rotate(45deg); }
        .child { position: absolute; left: 0px; top: 0px; width: 60px; height: 60px; background-color: #ff0000; border-radius: 8px; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Panel id="child" class="child" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &sheet, RenderTarget::new(100, 100));
    let list = tree.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(50, 50), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(12, 12), Some([0, 0, 0, 255]));
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU rotated render: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("rotated render max channel difference: {max_diff}");
    assert!(max_diff <= 3, "rotated render max channel diff: {max_diff}");
}
