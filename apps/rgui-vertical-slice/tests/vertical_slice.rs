use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::{Color, DisplayList, RenderBackend, RenderError};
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

#[test]
fn clipped_layout_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 100px; height: 100px; padding: 10px; align-items: flex-start; background-color: #000000; }
        .clip { width: 60px; height: 60px; overflow: hidden; background-color: #ff0000; }
        .child { width: 120px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root"><Row id="clip" class="clip"><Panel id="child" class="child" /></Row></Row>
    };
    let tree = compute_layout(&view_node, &styles, RenderTarget::new(100, 100));
    let list = tree.display_list();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(15, 15), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(80, 15), Some([0, 0, 0, 255]));
    assert_eq!(cpu.pixel(15, 50), Some([255, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU clipped layout: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    assert!(max_diff <= 3, "clipped layout max channel diff: {max_diff}");
}

#[test]
fn overlapping_z_index_contexts_render_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::{DrawCommand, RenderTarget};
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .wrap { width: 0px; height: 0px; flex-shrink: 0; }
        .neg { width: 90px; height: 90px; flex-shrink: 0; background-color: #0000ff; }
        .normal { width: 80px; height: 80px; flex-shrink: 0; background-color: #00ff00; }
        .pos-layer { width: 70px; height: 70px; flex-shrink: 0; background-color: #ff0000; }
        .inner-high { width: 60px; height: 60px; flex-shrink: 0; background-color: #ffff00; }
        .over { width: 45px; height: 45px; flex-shrink: 0; background-color: #ff00ff; }
        .neg-ctx { z-index: -1; }
        .pos-ctx { z-index: 1; }
        .inner-ctx { z-index: 999; }
        .over-ctx { z-index: 2; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="wrap neg-ctx"><Panel id="neg" class="neg" /></Row>
            <Row class="wrap"><Panel id="normal" class="normal" /></Row>
            <Row class="wrap pos-ctx">
                <Row class="wrap"><Panel id="pos_layer" class="pos-layer" /></Row>
                <Row class="wrap inner-ctx"><Panel id="inner_high" class="inner-high" /></Row>
            </Row>
            <Row class="wrap over-ctx"><Panel id="over" class="over" /></Row>
        </Row>
    };
    let tree = compute_layout(&view_node, &styles, RenderTarget::new(120, 100));
    let list = tree.display_list();
    let fill_colors: Vec<Color> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::FillRect(fill) => Some(fill.color),
            DrawCommand::StrokeRect(_) => None,
        })
        .collect();
    assert_eq!(
        fill_colors,
        vec![
            Color::rgb(0, 0, 0),
            Color::rgb(0, 0, 255),
            Color::rgb(0, 255, 0),
            Color::rgb(255, 0, 0),
            Color::rgb(255, 255, 0),
            Color::rgb(255, 0, 255),
        ]
    );

    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.pixel(5, 5), Some([255, 0, 255, 255]));
    assert_eq!(cpu.pixel(50, 50), Some([255, 255, 0, 255]));
    assert_eq!(cpu.pixel(65, 65), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(75, 75), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(85, 85), Some([0, 0, 255, 255]));
    assert_eq!(cpu.pixel(95, 95), Some([0, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU overlapping z-index: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("overlapping z-index max channel difference: {max_diff}");
    assert!(
        max_diff <= 3,
        "overlapping z-index max channel diff: {max_diff}"
    );
}

#[test]
fn relative_positioning_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .slot { width: 0px; height: 100px; flex-shrink: 0; }
        .neg { width: 70px; height: 70px; flex-shrink: 0; position: relative; left: -10px; top: 20px; background-color: #0000ff; z-index: -1; }
        .pos { width: 80px; height: 80px; flex-shrink: 0; position: relative; left: 20px; top: 10px; background-color: #ff0000; z-index: 1; }
        .clip { width: 60px; height: 60px; flex-shrink: 0; overflow: hidden; position: relative; left: 10px; top: 10px; background-color: #00ff00; z-index: 2; }
        .child { width: 100px; height: 30px; flex-shrink: 0; position: relative; left: 0px; top: 35px; background-color: #ffff00; z-index: 1; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="slot"><Panel id="neg" class="neg" /></Row>
            <Row class="slot"><Panel id="pos" class="pos" /></Row>
            <Row class="slot"><Row id="clip" class="clip"><Panel id="child" class="child" /></Row></Row>
        </Row>
    };
    let target = RenderTarget::new(120, 100);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert!(!list.commands.is_empty());

    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, target);
    assert_eq!(cpu.pixel(30, 50), Some([255, 255, 0, 255]));
    assert_eq!(cpu.pixel(30, 65), Some([255, 255, 0, 255]));
    assert_eq!(cpu.pixel(80, 50), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(30, 72), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(15, 15), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(5, 25), Some([0, 0, 255, 255]));
    assert_eq!(cpu.pixel(50, 80), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(5, 5), Some([0, 0, 0, 255]));
    assert_eq!(cpu.pixel(90, 95), Some([0, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU relative positioning: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("relative positioning max channel difference: {max_diff}");
    assert!(
        max_diff <= 3,
        "relative positioning max channel diff: {max_diff}"
    );
}

#[test]
fn absolute_positioning_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .rel { width: 0px; height: 0px; flex-shrink: 0; position: relative; left: 10px; top: 5px; }
        .clip { position: absolute; left: 0px; top: 0px; width: 40px; height: 30px; overflow: hidden; background-color: #ff0000; }
        .clip_child { position: absolute; left: 50px; top: 0px; width: 20px; height: 30px; background-color: #0000ff; }
        .stretch { position: absolute; left: 40px; top: 20px; right: 20px; bottom: 10px; background-color: #00ff00; }
        .badge { position: absolute; left: 30px; top: 30px; width: 20px; height: 10px; background-color: #ffff00; }
        .sliver { position: absolute; right: 10px; top: 20px; width: 20px; height: 30px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="rel" class="rel">
                <Row id="clip" class="clip"><Panel id="clip_child" class="clip_child" /></Row>
            </Row>
            <Row id="stretch" class="stretch"><Panel id="badge" class="badge" /></Row>
            <Panel id="sliver" class="sliver" />
        </Row>
    };
    let target = RenderTarget::new(120, 100);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert!(!list.commands.is_empty());

    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, target);
    assert_eq!(cpu.pixel(1, 25), Some([0, 0, 0, 255]));
    assert_eq!(cpu.pixel(20, 10), Some([255, 0, 0, 255]));
    assert_eq!(cpu.pixel(50, 30), Some([0, 255, 0, 255]));
    assert_eq!(cpu.pixel(75, 55), Some([255, 255, 0, 255]));
    assert_eq!(cpu.pixel(95, 25), Some([0, 0, 255, 255]));
    assert_eq!(cpu.pixel(115, 25), Some([0, 0, 0, 255]));
    assert_eq!(cpu.pixel(65, 10), Some([0, 0, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU absolute positioning: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    for (x, y) in [
        (1, 25),
        (20, 10),
        (50, 30),
        (75, 55),
        (95, 25),
        (115, 25),
        (65, 10),
    ] {
        assert_eq!(cpu.pixel(x, y), gpu_frame.pixel(x, y));
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("absolute positioning max channel difference: {max_diff}");
    assert!(
        max_diff <= 3,
        "absolute positioning max channel diff: {max_diff}"
    );
}

fn assert_fixed_scene_cpu_and_gpu(list: &DisplayList, samples: &[(u32, u32, [u8; 4])]) {
    assert_scene_cpu_and_gpu("fixed scene", list, samples);
}

fn assert_scene_cpu_and_gpu(scene: &str, list: &DisplayList, samples: &[(u32, u32, [u8; 4])]) {
    let cpu = CpuRenderer::new().render(list).unwrap();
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
            eprintln!("SKIP GPU {scene}: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU error: {other}"),
    };
    let gpu_frame = gpu.render(list).unwrap();
    assert_eq!(cpu.target, gpu_frame.target);
    for &(x, y, expected) in samples {
        assert_eq!(
            cpu.pixel(x, y),
            gpu_frame.pixel(x, y),
            "CPU/GPU sample mismatch at ({x}, {y}); CPU expected {expected:?}"
        );
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("{scene} max channel difference: {max_diff}");
    assert!(max_diff <= 3, "{scene} max channel diff: {max_diff}");
}

#[test]
fn fixed_viewport_stretch_single_anchor_and_offset_isolation_render_consistently() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .shifted { width: 0px; height: 0px; flex-shrink: 0; position: relative; left: 15px; top: 10px; }
        .stretch { position: fixed; left: 10px; top: 10px; right: 20px; bottom: 30px; background-color: #00ff00; }
        .right_anchor { position: fixed; right: 10px; top: 15px; width: 20px; height: 15px; background-color: #ff0000; }
        .bottom_anchor { position: fixed; left: 15px; bottom: 10px; width: 20px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="shifted">
                <Panel class="stretch" />
                <Panel class="right_anchor" />
                <Panel class="bottom_anchor" />
            </Row>
        </Row>
    };
    let target = RenderTarget::new(120, 100);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_fixed_scene_cpu_and_gpu(
        &list,
        &[
            (10, 10, [0, 255, 0, 255]),
            (89, 20, [0, 255, 0, 255]),
            (95, 20, [255, 0, 0, 255]),
            (99, 69, [0, 255, 0, 255]),
            (100, 70, [0, 0, 0, 255]),
            (20, 80, [0, 0, 255, 255]),
            (30, 85, [0, 0, 255, 255]),
            (10, 80, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn fixed_absolute_descendants_and_nested_fixed_escape_clipping_render_consistently() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 120px; height: 100px; align-items: flex-start; background-color: #000000; }
        .hidden_clip { width: 60px; height: 50px; overflow: hidden; flex-shrink: 0; align-items: flex-start; background-color: #202020; }
        .fixed_parent { position: fixed; left: 35px; top: 15px; width: 60px; height: 55px; overflow: hidden; align-items: flex-start; background-color: #ff0000; }
        .absolute_child { position: absolute; left: 10px; top: 10px; width: 20px; height: 20px; background-color: #ffff00; }
        .absolute_escape { position: absolute; left: 50px; top: 10px; width: 20px; height: 20px; background-color: #00ffff; }
        .nested_fixed { position: fixed; left: 80px; top: 65px; width: 30px; height: 25px; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row class="hidden_clip">
                <Row class="fixed_parent">
                    <Panel class="absolute_child" />
                    <Panel class="absolute_escape" />
                    <Panel class="nested_fixed" />
                </Row>
            </Row>
        </Row>
    };
    let target = RenderTarget::new(120, 100);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_fixed_scene_cpu_and_gpu(
        &list,
        &[
            (40, 20, [255, 0, 0, 255]),
            (50, 30, [255, 255, 0, 255]),
            (70, 50, [255, 0, 0, 255]),
            (40, 65, [255, 0, 0, 255]),
            (90, 30, [0, 255, 255, 255]),
            (100, 30, [0, 0, 0, 255]),
            (85, 68, [0, 255, 0, 255]),
            (90, 75, [0, 255, 0, 255]),
            (105, 85, [0, 255, 0, 255]),
            (115, 95, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn fixed_z_index_layers_render_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{compute_layout, style, view, ViewNode};

    let styles = style! { "
        .root { width: 100px; height: 80px; align-items: flex-start; background-color: #000000; }
        .negative { position: fixed; left: 10px; top: 10px; width: 50px; height: 50px; z-index: -1; background-color: #0000ff; }
        .automatic { position: fixed; left: 20px; top: 20px; width: 50px; height: 50px; background-color: #00ff00; }
        .positive_a { position: fixed; left: 30px; top: 30px; width: 40px; height: 40px; z-index: 2; background-color: #ff0000; }
        .positive_b { position: fixed; left: 50px; top: 40px; width: 20px; height: 20px; z-index: 2; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Panel class="negative" />
            <Panel class="automatic" />
            <Panel class="positive_a" />
            <Panel class="positive_b" />
        </Row>
    };
    let target = RenderTarget::new(100, 80);
    let tree = compute_layout(&view_node, &styles, target);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_fixed_scene_cpu_and_gpu(
        &list,
        &[
            (5, 5, [0, 0, 0, 255]),
            (15, 15, [0, 0, 255, 255]),
            (25, 25, [0, 255, 0, 255]),
            (40, 35, [255, 0, 0, 255]),
            (62, 50, [255, 255, 0, 255]),
            (67, 67, [255, 0, 0, 255]),
            (75, 75, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn scrolled_overflow_scene_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{
        compute_layout, compute_layout_with_scroll_offsets, style, view, ScrollOffset, ViewNode,
    };
    use std::collections::BTreeMap;

    let styles = style! { "
        .root { width: 100px; height: 100px; align-items: flex-start; background-color: #000000; }
        .scroll { width: 60px; height: 50px; overflow: scroll; flex-direction: column; align-items: flex-start; background-color: #ff0000; }
        .tall { width: 40px; height: 120px; flex-shrink: 0; background-color: #00ff00; }
        .fixed { position: fixed; left: 70px; top: 10px; width: 20px; height: 20px; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroll" class="scroll"><Panel class="tall" /></Column>
            <Panel class="fixed" />
        </Column>
    };
    let target = RenderTarget::new(100, 100);
    let base = compute_layout(&view_node, &styles, target);
    let scroll_path = base
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("scroll"))
        .unwrap()
        .source_path
        .clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_scene_cpu_and_gpu(
        "scrolled overflow scene",
        &list,
        &[
            (10, 10, [0, 255, 0, 255]),
            (45, 10, [255, 0, 0, 255]),
            (10, 55, [0, 0, 0, 255]),
            (80, 20, [0, 0, 255, 255]),
        ],
    );
}

#[test]
fn nested_scroll_scene_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{
        compute_layout, compute_layout_with_scroll_offsets, style, view, ScrollOffset, ViewNode,
    };
    use std::collections::BTreeMap;

    let styles = style! { "
        .root { width: 120px; height: 100px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .outer { width: 80px; height: 70px; overflow: scroll; flex-direction: column; align-items: flex-start; background-color: #ff0000; flex-shrink: 0; }
        .inner { width: 50px; height: 40px; overflow: auto; flex-direction: column; align-items: flex-start; background-color: #0000ff; flex-shrink: 0; }
        .tall { width: 40px; height: 100px; flex-shrink: 0; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="outer" class="outer">
                <Column id="inner" class="inner"><Panel class="tall" /></Column>
            </Column>
        </Column>
    };
    let target = RenderTarget::new(120, 100);
    let base = compute_layout(&view_node, &styles, target);
    let outer_path = base
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("outer"))
        .unwrap()
        .source_path
        .clone();
    let inner_path = base
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("inner"))
        .unwrap()
        .source_path
        .clone();
    let offsets = BTreeMap::from([
        (outer_path, ScrollOffset { x: 0.0, y: 5.0 }),
        (inner_path, ScrollOffset { x: 0.0, y: 20.0 }),
    ]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_scene_cpu_and_gpu(
        "nested scroll scene",
        &list,
        &[
            (10, 10, [0, 255, 0, 255]),
            (45, 10, [0, 0, 255, 255]),
            (60, 10, [255, 0, 0, 255]),
            (10, 40, [255, 0, 0, 255]),
            (10, 75, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn sticky_scroll_scene_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{
        compute_layout, compute_layout_with_scroll_offsets, style, view, ScrollOffset, ViewNode,
    };
    use std::collections::BTreeMap;

    let styles = style! { "
        .root { width: 100px; height: 80px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .scroll { width: 50px; height: 50px; overflow: scroll; flex-direction: column; align-items: flex-start; background-color: #ff0000; }
        .spacer { width: 40px; height: 20px; flex-shrink: 0; background-color: #00ff00; }
        .sticky { position: sticky; top: 0px; z-index: 1; width: 40px; height: 10px; flex-shrink: 0; background-color: #ffff00; }
        .tail { width: 40px; height: 100px; flex-shrink: 0; background-color: #0000ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroll" class="scroll">
                <Panel class="spacer" />
                <Panel class="sticky" />
                <Panel class="tail" />
            </Column>
        </Column>
    };
    let target = RenderTarget::new(100, 80);
    let base = compute_layout(&view_node, &styles, target);
    let scroll_path = base
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("scroll"))
        .unwrap()
        .source_path
        .clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_scene_cpu_and_gpu(
        "sticky scroll scene",
        &list,
        &[
            (10, 5, [255, 255, 0, 255]),
            (10, 15, [0, 0, 255, 255]),
            (45, 15, [255, 0, 0, 255]),
            (10, 55, [0, 0, 0, 255]),
        ],
    );
}

#[test]
fn fixed_escape_and_z_index_scroll_scene_renders_consistently_on_cpu_and_gpu() {
    use rgui_graphics_core::RenderTarget;
    use rgui_lang::{
        compute_layout, compute_layout_with_scroll_offsets, style, view, ScrollOffset, ViewNode,
    };
    use std::collections::BTreeMap;

    let styles = style! { "
        .root { width: 120px; height: 100px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .scroll { width: 60px; height: 50px; overflow: scroll; flex-direction: column; align-items: flex-start; background-color: #ff0000; }
        .tall { width: 40px; height: 120px; flex-shrink: 0; background-color: #00ff00; }
        .fixed_low { position: fixed; left: 70px; top: 15px; z-index: 1; width: 35px; height: 35px; background-color: #0000ff; }
        .fixed_high { position: fixed; left: 85px; top: 25px; z-index: 2; width: 25px; height: 25px; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="scroll" class="scroll">
                <Panel class="tall" />
                <Panel class="fixed_low" />
                <Panel class="fixed_high" />
            </Column>
        </Column>
    };
    let target = RenderTarget::new(120, 100);
    let base = compute_layout(&view_node, &styles, target);
    let scroll_path = base
        .nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some("scroll"))
        .unwrap()
        .source_path
        .clone();
    let offsets = BTreeMap::from([(scroll_path, ScrollOffset { x: 0.0, y: 30.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &styles, target, &offsets);
    let list = tree.display_list();
    assert_eq!(list.target, target);
    assert_scene_cpu_and_gpu(
        "fixed escape z-index scroll scene",
        &list,
        &[
            (10, 10, [0, 255, 0, 255]),
            (50, 10, [255, 0, 0, 255]),
            (10, 55, [0, 0, 0, 255]),
            (75, 20, [0, 0, 255, 255]),
            (95, 30, [255, 255, 0, 255]),
            (75, 45, [0, 0, 255, 255]),
            (110, 70, [0, 0, 0, 255]),
        ],
    );
}
