use rgui_graphics_core::{Rect, RenderBackend, RenderError, RenderTarget};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

const TARGET: RenderTarget = RenderTarget::new(440, 320);

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap()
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

fn assert_geometry_safe(tree: &LayoutTree) {
    for node in tree.nodes() {
        for rect in [node.border_box, node.content_box, node.clip_rect] {
            assert!(rect.x.is_finite() && rect.y.is_finite());
            assert!(rect.width.is_finite() && rect.height.is_finite());
            assert!(rect.width >= 0.0 && rect.height >= 0.0);
            assert!(rect.right().is_finite() && rect.bottom().is_finite());
        }
        assert!(node.content_box.x >= node.border_box.x);
        assert!(node.content_box.y >= node.border_box.y);
        assert!(node.content_box.right() <= node.border_box.right());
        assert!(node.content_box.bottom() <= node.border_box.bottom());
    }
}

fn clip_margin_scene() -> LayoutTree {
    let styles = style! { "
        .root { width: 440px; height: 320px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .mixed_section { width: 440px; height: 96px; flex-shrink: 0; padding: 12px; gap: 28px; align-items: center; background-color: #102030; border-width: 2px; border-color: #ffffff; }
        .clip_holder { width: 32px; height: 24px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .cxv { overflow-x: clip; overflow-y: visible; overflow-clip-margin: 8px; }
        .vxc { overflow-x: visible; overflow-y: clip; overflow-clip-margin: 8px; }
        .cxh { overflow-x: clip; overflow-y: hidden; overflow-clip-margin: 8px; }
        .cys { overflow-x: clip; overflow-y: scroll; overflow-clip-margin: 8px; }
        .axc { overflow-x: auto; overflow-y: clip; overflow-clip-margin: 8px; }
        .cxc { overflow: clip; overflow-clip-margin: 8px; }
        .target { width: 52px; height: 52px; flex-shrink: 0; }
        .target_border { background-color: #ff0000; border-width: 2px; border-color: #ffffff; }
        .green_target { background-color: #00ff00; }
        .blue_target { background-color: #0000ff; }
        .yellow_target { background-color: #ffff00; }
        .cyan_target { background-color: #00ffff; }
        .magenta_target { background-color: #ff00ff; }

        .nested_section { width: 440px; height: 112px; flex-shrink: 0; padding: 10px; gap: 20px; align-items: flex-start; background-color: #201020; border-width: 2px; border-color: #ffffff; }
        .outer_clip { width: 60px; height: 50px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 12px; flex-direction: column; align-items: flex-start; background-color: #404040; }
        .inner_clip { position: relative; left: 40px; top: 16px; width: 30px; height: 24px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 6px; flex-direction: column; align-items: flex-start; background-color: #505050; }
        .nested_target { width: 100px; height: 60px; flex-shrink: 0; background-color: #00ff00; border-width: 2px; border-color: #ffffff; }
        .relative_clip { width: 48px; height: 40px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 8px; background-color: #303030; }
        .relative_target { position: relative; left: 40px; top: 8px; width: 30px; height: 20px; background-color: #ff8800; }
        .absolute_clip { position: relative; width: 48px; height: 40px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 8px; background-color: #303030; }
        .absolute_target { position: absolute; left: 42px; top: 8px; width: 28px; height: 20px; background-color: #4488ff; }
        .sticky_clip { width: 80px; height: 60px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 10px; flex-direction: column; align-items: flex-start; background-color: #303030; }
        .sticky_target { position: sticky; top: 120px; width: 120px; height: 20px; flex-shrink: 0; background-color: #ffee00; }
        .fixed_host { width: 60px; height: 50px; flex-shrink: 0; overflow: clip; overflow-clip-margin: 8px; flex-direction: column; align-items: flex-start; background-color: #303030; }
        .fixed_host_flow { width: 90px; height: 20px; flex-shrink: 0; background-color: #ffaa00; }
        .fixed_escape { position: fixed; left: 360px; top: 268px; width: 56px; height: 28px; z-index: 1; background-color: #00d5ff; border-width: 2px; border-color: #ffffff; }

        .escape_section { width: 440px; height: 92px; flex-shrink: 0; background-color: #151515; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Row id="mixed_section" class="mixed_section">
                <Column id="cxv" class="clip_holder cxv"><Panel id="cxv_target" class="target target_border" /></Column>
                <Column id="vxc" class="clip_holder vxc"><Panel id="vxc_target" class="target green_target" /></Column>
                <Column id="cxh" class="clip_holder cxh"><Panel id="cxh_target" class="target blue_target" /></Column>
                <Column id="cys" class="clip_holder cys"><Panel id="cys_target" class="target yellow_target" /></Column>
                <Column id="axc" class="clip_holder axc"><Panel id="axc_target" class="target cyan_target" /></Column>
                <Column id="cxc" class="clip_holder cxc"><Panel id="cxc_target" class="target magenta_target" /></Column>
            </Row>
            <Row id="nested_section" class="nested_section">
                <Column id="outer_clip" class="outer_clip">
                    <Column id="inner_clip" class="inner_clip"><Panel id="nested_target" class="nested_target" /></Column>
                </Column>
                <Panel id="relative_clip" class="relative_clip"><Panel id="relative_target" class="relative_target" /></Panel>
                <Panel id="absolute_clip" class="absolute_clip"><Panel id="absolute_target" class="absolute_target" /></Panel>
                <Column id="sticky_clip" class="sticky_clip"><Panel id="sticky_target" class="sticky_target" /></Column>
                <Column id="fixed_host" class="fixed_host">
                    <Panel id="fixed_host_flow" class="fixed_host_flow" />
                    <Panel id="fixed_escape" class="fixed_escape" />
                </Column>
            </Row>
            <Panel id="escape_section" class="escape_section" />
        </Column>
    };
    compute_layout(&view_node, &styles, TARGET)
}

fn expected_samples() -> Vec<(u32, u32, [u8; 4])> {
    vec![
        (200, 0, [255, 255, 255, 255]),
        (200, 90, [16, 32, 48, 255]),
        (12, 50, [255, 255, 255, 255]),
        (30, 50, [255, 0, 0, 255]),
        (50, 50, [255, 0, 0, 255]),
        (56, 50, [16, 32, 48, 255]),
        (20, 80, [255, 0, 0, 255]),
        (118, 50, [0, 255, 0, 255]),
        (120, 64, [0, 255, 0, 255]),
        (120, 72, [16, 32, 48, 255]),
        (90, 80, [16, 32, 48, 255]),
        (168, 50, [0, 0, 255, 255]),
        (176, 50, [16, 32, 48, 255]),
        (150, 56, [0, 0, 255, 255]),
        (150, 64, [16, 32, 48, 255]),
        (228, 50, [255, 255, 0, 255]),
        (236, 50, [16, 32, 48, 255]),
        (210, 64, [16, 32, 48, 255]),
        (260, 64, [0, 255, 255, 255]),
        (260, 72, [16, 32, 48, 255]),
        (260, 80, [16, 32, 48, 255]),
        (292, 50, [16, 32, 48, 255]),
        (348, 64, [255, 0, 255, 255]),
        (348, 72, [16, 32, 48, 255]),
        (356, 50, [16, 32, 48, 255]),
        (330, 80, [16, 32, 48, 255]),
        (60, 140, [0, 255, 0, 255]),
        (50, 140, [255, 255, 255, 255]),
        (80, 140, [0, 255, 0, 255]),
        (84, 140, [32, 16, 32, 255]),
        (78, 150, [0, 255, 0, 255]),
        (78, 154, [32, 16, 32, 255]),
        (134, 124, [255, 136, 0, 255]),
        (142, 124, [255, 136, 0, 255]),
        (150, 124, [32, 16, 32, 255]),
        (204, 124, [68, 136, 255, 255]),
        (210, 124, [68, 136, 255, 255]),
        (218, 124, [32, 16, 32, 255]),
        (230, 110, [48, 48, 48, 255]),
        (230, 130, [255, 238, 0, 255]),
        (310, 130, [255, 238, 0, 255]),
        (318, 130, [32, 16, 32, 255]),
        (390, 116, [255, 170, 0, 255]),
        (410, 116, [32, 16, 32, 255]),
        (418, 116, [32, 16, 32, 255]),
        (380, 282, [0, 213, 255, 255]),
        (360, 280, [255, 255, 255, 255]),
        (350, 282, [21, 21, 21, 255]),
    ]
}

#[test]
fn clip_margin_scene_geometry_and_cpu_gpu_pixels_match() {
    let tree = clip_margin_scene();
    assert_geometry_safe(&tree);

    assert_rect(
        node_by_id(&tree, "cxv_target").border_box,
        Rect::new(12.0, 36.0, 52.0, 52.0),
    );
    assert_rect(
        node_by_id(&tree, "cxv_target").clip_rect,
        Rect::new(4.0, 0.0, 48.0, 320.0),
    );
    assert_rect(
        node_by_id(&tree, "vxc_target").clip_rect,
        Rect::new(0.0, 28.0, 440.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "cxh_target").clip_rect,
        Rect::new(124.0, 36.0, 48.0, 24.0),
    );
    assert_rect(
        node_by_id(&tree, "cys_target").clip_rect,
        Rect::new(184.0, 36.0, 48.0, 24.0),
    );
    assert_rect(
        node_by_id(&tree, "axc_target").clip_rect,
        Rect::new(252.0, 28.0, 32.0, 40.0),
    );
    assert_rect(
        node_by_id(&tree, "cxc_target").clip_rect,
        Rect::new(304.0, 28.0, 48.0, 40.0),
    );

    assert_rect(
        node_by_id(&tree, "inner_clip").border_box,
        Rect::new(50.0, 122.0, 30.0, 24.0),
    );
    assert_rect(
        node_by_id(&tree, "nested_target").clip_rect,
        Rect::new(44.0, 116.0, 38.0, 36.0),
    );
    assert_rect(
        node_by_id(&tree, "relative_target").border_box,
        Rect::new(130.0, 114.0, 30.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "relative_target").clip_rect,
        Rect::new(82.0, 98.0, 64.0, 56.0),
    );
    assert_rect(
        node_by_id(&tree, "absolute_target").border_box,
        Rect::new(200.0, 114.0, 28.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "absolute_target").clip_rect,
        Rect::new(150.0, 98.0, 64.0, 56.0),
    );
    assert_rect(
        node_by_id(&tree, "sticky_target").border_box,
        Rect::new(226.0, 120.0, 120.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "sticky_target").clip_rect,
        Rect::new(216.0, 96.0, 100.0, 80.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_host_flow").clip_rect,
        Rect::new(318.0, 98.0, 76.0, 66.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_escape").border_box,
        Rect::new(360.0, 268.0, 56.0, 28.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed_escape").clip_rect,
        Rect::new(0.0, 0.0, 440.0, 320.0),
    );

    let list = tree.display_list();
    assert_eq!(list.target, TARGET);
    assert!(!list.commands.is_empty());
    let samples = expected_samples();
    let frame_bytes = TARGET.size.pixel_count() * 4;

    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, TARGET);
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    for &(x, y, expected) in &samples {
        assert_eq!(
            cpu.pixel(x, y),
            Some(expected),
            "CPU pixel mismatch at ({x}, {y})"
        );
    }

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU clip margin scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, TARGET);
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.rgba8.len(), cpu.rgba8.len());
    for &(x, y, expected) in &samples {
        assert_eq!(
            gpu_frame.pixel(x, y),
            Some(expected),
            "GPU pixel mismatch at ({x}, {y})"
        );
    }

    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("clip margin scene max channel difference: {max_diff}");
    assert!(
        max_diff <= 3,
        "clip margin scene max channel diff: {max_diff}"
    );
}
