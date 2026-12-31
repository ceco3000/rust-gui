use std::collections::BTreeMap;

use rgui_graphics_core::{Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, ViewNode,
};

const TARGET: RenderTarget = RenderTarget::new(240, 160);

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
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

fn scaled_scene_tree() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .anchor { position: relative; left: 20px; top: 10px; width: 120px; height: 90px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; background-color: #202020; transform: scale(1.25); }
        .relative { position: relative; left: 40px; top: 30px; width: 30px; height: 20px; flex-shrink: 0; background-color: #0000ff; transform-origin: 0px 0px; transform: scale(-1); }
        .child { width: 60px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .zero { width: 30px; height: 20px; flex-shrink: 0; background-color: #ffff00; transform: scale(0); }
        .scroller { width: 60px; height: 30px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #101010; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; background-color: #00ffff; }
        .sticky { position: sticky; top: 5px; width: 30px; height: 10px; flex-shrink: 0; background-color: #ff00ff; }
        .fixed_inside { position: fixed; left: 170px; top: 110px; width: 40px; height: 24px; background-color: #00ff00; }
        .fixed_root { position: fixed; left: 200px; top: 130px; width: 24px; height: 18px; background-color: #00ff00; transform: scale(0.5); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative" class="relative" />
                <Panel id="child" class="child" />
                <Panel id="zero" class="zero" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
                <Panel id="fixed_inside" class="fixed_inside" />
            </Column>
            <Panel id="fixed_root" class="fixed_root" />
        </Column>
    };
    let base = compute_layout(&view_node, &sheet, TARGET);
    let scroller_path = node_by_id(&base, "scroller").source_path.clone();
    let offsets = BTreeMap::from([(scroller_path, ScrollOffset { x: 0.0, y: 60.0 })]);
    compute_layout_with_scroll_offsets(&view_node, &sheet, TARGET, &offsets)
}

#[test]
fn cpu_and_gpu_consume_the_same_scaled_scene_display_list() {
    let tree = scaled_scene_tree();
    assert_rect(
        node_by_id(&tree, "anchor").border_box,
        Rect::new(5.0, -1.25, 150.0, 112.5),
    );
    assert_eq!(
        node_by_id(&tree, "anchor").clip_rect,
        Rect::new(0.0, 0.0, 240.0, 160.0)
    );
    assert_rect(
        node_by_id(&tree, "relative").border_box,
        Rect::new(17.5, 11.25, 37.5, 25.0),
    );
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(5.0, 23.75, 75.0, 25.0),
    );
    assert!(!node_by_id(&tree, "zero").visible);
    assert_rect(
        node_by_id(&tree, "scroller").border_box,
        Rect::new(5.0, 73.75, 75.0, 37.5),
    );
    assert_eq!(
        node_by_id(&tree, "scroller").clip_rect,
        Rect::new(5.0, 0.0, 150.0, 111.25)
    );
    assert_rect(
        node_by_id(&tree, "tall").border_box,
        Rect::new(5.0, -1.25, 50.0, 125.0),
    );
    assert_eq!(
        node_by_id(&tree, "tall").clip_rect,
        Rect::new(5.0, 73.75, 150.0, 37.5)
    );
    assert_rect(
        node_by_id(&tree, "sticky").border_box,
        Rect::new(5.0, 98.75, 37.5, 12.5),
    );
    assert!(node_by_id(&tree, "sticky").visible);
    assert_eq!(
        node_by_id(&tree, "sticky").clip_rect,
        Rect::new(5.0, 73.75, 150.0, 37.5)
    );
    let scroller_path = node_by_id(&tree, "scroller").source_path.clone();
    assert_eq!(
        tree.applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 60.0 })
    );
    assert_rect(
        node_by_id(&tree, "fixed_inside").border_box,
        Rect::new(217.5, 136.25, 50.0, 30.0),
    );
    assert!(!node_by_id(&tree, "fixed_inside").visible);
    assert_rect(
        node_by_id(&tree, "fixed_root").border_box,
        Rect::new(206.0, 134.5, 12.0, 9.0),
    );
    assert_eq!(
        node_by_id(&tree, "fixed_root").clip_rect,
        Rect::new(0.0, 0.0, 240.0, 160.0)
    );
    assert!(node_by_id(&tree, "fixed_root").visible);

    let list = tree.display_list();
    let frame_bytes = TARGET.size.pixel_count() * 4;
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, TARGET);
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    assert_eq!(cpu.pixel(20, 30), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(20, 20), Some([0, 0, 255, 255]));
    assert_eq!(cpu.pixel(20, 104), Some([255, 0, 255, 255]));
    assert_eq!(cpu.pixel(210, 138), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(220, 140), Some([0, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU scale scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, TARGET);
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.pixel(20, 30), Some([255, 0, 0, 255]));
    assert_eq!(gpu_frame.pixel(20, 20), Some([0, 0, 255, 255]));
    assert_eq!(gpu_frame.pixel(20, 104), Some([255, 0, 255, 255]));
    assert_eq!(gpu_frame.pixel(210, 138), Some([0, 255, 0, 255]));
    assert_eq!(gpu_frame.pixel(220, 140), Some([0, 0, 0, 255]));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("scale scene max channel diff: {max_diff}");
    assert!(max_diff <= 3, "scale scene max channel diff: {max_diff}");
}
