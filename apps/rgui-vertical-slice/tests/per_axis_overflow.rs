use rgui_graphics_core::{RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutTree, ScrollOffset,
    ViewNode,
};
use std::collections::BTreeMap;

fn mixed_scene() -> (ViewNode<()>, rgui_lang::StyleSheet) {
    let styles = style! { "
        .root { width: 160px; height: 100px; align-items: flex-start; flex-direction: column; background-color: #000000; }
        .outer { width: 80px; height: 70px; overflow-x: scroll; overflow-y: visible; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #102030; }
        .inner { width: 50px; height: 35px; overflow-x: visible; overflow-y: auto; flex-shrink: 0; align-items: flex-start; flex-direction: column; background-color: #223344; }
        .wide { width: 120px; height: 60px; flex-shrink: 0; background-color: #ff0000; }
        .sticky { position: sticky; left: 0px; top: 0px; width: 20px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .fixed { position: fixed; left: 100px; top: 10px; width: 20px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root"><Column id="outer" class="outer"><Column id="inner" class="inner"><Panel class="wide" /><Panel class="sticky" /></Column><Panel id="fixed" class="fixed" /></Column></Column>
    };
    (view_node, styles)
}

fn path_for(tree: &LayoutTree, id: &str) -> Vec<usize> {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
        .source_path
        .clone()
}

#[test]
fn mixed_axis_scene_is_finite_repeatable_and_cpu_gpu_consistent() {
    let target = RenderTarget::new(160, 100);
    let (view_node, styles) = mixed_scene();
    let base = compute_layout(&view_node, &styles, target);
    let offsets = BTreeMap::from([
        (path_for(&base, "outer"), ScrollOffset { x: 20.0, y: 0.0 }),
        (path_for(&base, "inner"), ScrollOffset { x: 0.0, y: 15.0 }),
    ]);
    let first = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    let second = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    assert_eq!(first, second);
    assert_eq!(
        compute_layout(&view_node, &styles, target),
        compute_layout_with_scroll_offsets(&view_node, &styles, target, &BTreeMap::new()),
    );
    let list = first.display_list();
    assert!(!list.commands.is_empty());
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, target);
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU per-axis scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, target);
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("per-axis scene max channel difference: {max_diff}");
    assert!(max_diff <= 3, "per-axis scene max channel diff: {max_diff}");
}
