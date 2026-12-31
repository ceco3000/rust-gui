use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::{
    styles as counter_card_styles, update as update_counter_card, CounterCardEvent,
    CounterCardState,
};
use rgui_graphics_core::{
    Clip, Color, DisplayList, DrawCommand, Point, Rect, RenderBackend, RenderError, RenderTarget,
};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{
    compute_layout, style, view, LayoutNode, LayoutTree, ScrollOffset, StyleSheet, Tag, ViewNode,
    ZIndex,
};
use rgui_runtime::{InputEvent, InteractionRuntime};

const TARGET: RenderTarget = RenderTarget::new(240, 160);
const ACTIVATE: CounterCardEvent = CounterCardEvent {
    button: ButtonEvent::Activate,
};

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3,
        "x mismatch: actual={actual:?} expected={expected:?}"
    );
    assert!(
        (actual.y - expected.y).abs() <= 1e-3,
        "y mismatch: actual={actual:?} expected={expected:?}"
    );
    assert!(
        (actual.width - expected.width).abs() <= 1e-3,
        "width mismatch: actual={actual:?} expected={expected:?}"
    );
    assert!(
        (actual.height - expected.height).abs() <= 1e-3,
        "height mismatch: actual={actual:?} expected={expected:?}"
    );
}

fn visible_center(node: &LayoutNode) -> Point {
    let visible = node
        .border_box
        .intersection(node.clip_rect)
        .unwrap_or(node.border_box);
    Point::new(
        visible.x + visible.width * 0.5,
        visible.y + visible.height * 0.5,
    )
}

fn visible_button(tree: &LayoutTree) -> &LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.visible && node.tag == Tag::Button)
        .expect("scene must contain a visible Button")
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn assert_button_commands(list: &DisplayList, button: &LayoutNode, fill_color: Color) {
    let clip = Some(Clip::from_polygon(
        button.clip_rect,
        button.clip_polygon.clone(),
    ));
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == fill_color => Some(fill),
            _ => None,
        })
        .expect("button fill command must be present");
    assert_rect(fill.rect, button.local_border_box);
    assert_eq!(fill.affine, button.local_to_final);
    assert_eq!(fill.clip, clip);

    let stroke = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == Color::rgb(255, 255, 255) => {
                Some(stroke)
            }
            _ => None,
        })
        .expect("button stroke command must be present");
    assert_rect(stroke.rect, button.local_border_box);
    assert_eq!(stroke.affine, button.local_to_final);
    assert_eq!(stroke.clip, clip);
}

fn interactive_view(state: &CounterCardState) -> ViewNode<CounterCardEvent> {
    let class = if state.button.count == 0 {
        "rgui-button"
    } else {
        "rgui-button rgui-button-active"
    };
    let button =
        rgui_component_button::view(format!("Count: {}", state.button.count), class, ACTIVATE);
    view! {
        <Column id="root" class="interactive_root">
            <Column id="clip" class="interactive_clip">
                {vec![button]}
            </Column>
        </Column>
    }
}

fn interactive_styles() -> StyleSheet {
    let extra = style! { "
        .interactive_root { width: 180px; height: 100px; flex-direction: column; align-items: flex-start; }
        .interactive_clip { width: 140px; height: 80px; padding: 10px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; transform: translate(20px, 12px); }
        .rgui-button { width: 100px; height: 40px; flex-shrink: 0; z-index: 3; border-width: 2px; border-color: #ffffff; transform: translate(110px, 15px); }
    " };
    StyleSheet::merge([counter_card_styles(), extra])
}

fn mixed_scroll_view(state: &CounterCardState) -> ViewNode<CounterCardEvent> {
    let class = if state.button.count == 0 {
        "rgui-button"
    } else {
        "rgui-button rgui-button-active"
    };
    let button =
        rgui_component_button::view(format!("Count: {}", state.button.count), class, ACTIVATE);
    let content = view! {
        <Column id="content" class="mixed_content">
            {vec![button]}
        </Column>
    };
    let inner = view! {
        <Column id="inner_y" class="inner_y">
            {vec![content]}
        </Column>
    };
    view! {
        <Column id="root" class="mixed_root">
            <Column id="outer_x" class="outer_x">
                {vec![inner]}
            </Column>
        </Column>
    }
}

fn mixed_scroll_styles() -> StyleSheet {
    let extra = style! { "
        .mixed_root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; }
        .outer_x { width: 220px; height: 140px; flex-shrink: 0; overflow-x: scroll; overflow-y: visible; flex-direction: column; align-items: flex-start; transform: translate(10px, 5px); }
        .inner_y { width: 260px; height: 100px; flex-shrink: 0; overflow-x: visible; overflow-y: auto; flex-direction: column; align-items: flex-start; transform: translate(5px, 7px); }
        .mixed_content { width: 120px; height: 180px; flex-shrink: 0; flex-direction: column; align-items: flex-start; }
        .rgui-button { width: 90px; height: 30px; flex-shrink: 0; z-index: 2; border-width: 2px; border-color: #ffffff; transform: translate(15px, 10px); }
    " };
    StyleSheet::merge([counter_card_styles(), extra])
}

fn transform_scene() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .anchor { position: relative; left: 20px; top: 10px; width: 120px; height: 90px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; background-color: #202020; transform: translate(15px, 8px); }
        .relative { position: relative; left: 6px; top: 4px; width: 30px; height: 20px; flex-shrink: 0; background-color: #0000ff; transform: translate(-2px, 3px); }
        .absolute { position: absolute; left: 150px; top: 20px; width: 24px; height: 18px; background-color: #ffff00; transform: translate(4px, 6px); }
        .child { width: 60px; height: 20px; flex-shrink: 0; background-color: #ff0000; transform: translate(10px, 12px); }
        .fixed { position: fixed; left: 170px; top: 110px; width: 50px; height: 30px; background-color: #00ff00; transform: translate(-10px, -5px); }
        .scroller { width: 60px; height: 40px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #101010; }
        .tall { width: 40px; height: 80px; flex-shrink: 0; background-color: #00ffff; transform: translate(0px, 20px); }
        .sticky { position: sticky; top: 5px; width: 30px; height: 10px; flex-shrink: 0; background-color: #ff00ff; transform: translate(3px, 2px); }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative" class="relative" />
                <Panel id="child" class="child" />
                <Panel id="fixed" class="fixed" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
            </Column>
            <Panel id="absolute" class="absolute" />
        </Column>
    };
    compute_layout(&view_node, &sheet, TARGET)
}

#[test]
fn cpu_and_gpu_render_same_translated_display_list_within_existing_tolerance() {
    let tree = transform_scene();
    assert_rect(
        node_by_id(&tree, "anchor").border_box,
        Rect::new(35.0, 18.0, 120.0, 90.0),
    );
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(45.0, 50.0, 60.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed").border_box,
        Rect::new(195.0, 123.0, 50.0, 30.0),
    );
    assert_eq!(
        node_by_id(&tree, "fixed").clip_rect,
        Rect::new(35.0, 18.0, 120.0, 90.0)
    );
    assert!(!node_by_id(&tree, "fixed").visible);
    let list = tree.display_list();
    let frame_bytes = TARGET.size.pixel_count() * 4;
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, TARGET);
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    let child_x = (node_by_id(&tree, "child").border_box.x + 5.0) as u32;
    let child_y = (node_by_id(&tree, "child").border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    let fixed_x = (node_by_id(&tree, "fixed").border_box.x + 5.0) as u32;
    let fixed_y = (node_by_id(&tree, "fixed").border_box.y + 5.0) as u32;
    assert_ne!(cpu.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU transform scene: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.target, TARGET);
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.rgba8.len(), cpu.rgba8.len());
    assert_eq!(gpu_frame.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    assert_ne!(gpu_frame.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("transform scene max channel diff: {max_diff}");
    assert!(
        max_diff <= 3,
        "transform scene max channel diff: {max_diff}"
    );
}

fn zero_translate_baseline_scene() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .anchor { position: relative; left: 20px; top: 10px; width: 120px; height: 90px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; background-color: #202020; }
        .relative { position: relative; left: 6px; top: 4px; width: 30px; height: 20px; flex-shrink: 0; background-color: #0000ff; }
        .absolute { position: absolute; left: 150px; top: 20px; width: 24px; height: 18px; background-color: #ffff00; }
        .child { width: 60px; height: 20px; flex-shrink: 0; background-color: #ff0000; }
        .fixed { position: fixed; left: 170px; top: 110px; width: 50px; height: 30px; background-color: #00ff00; }
        .scroller { width: 60px; height: 40px; overflow-y: scroll; flex-shrink: 0; flex-direction: column; align-items: flex-start; background-color: #101010; }
        .tall { width: 40px; height: 80px; flex-shrink: 0; background-color: #00ffff; }
        .sticky { position: sticky; top: 5px; width: 30px; height: 10px; flex-shrink: 0; background-color: #ff00ff; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column class="root">
            <Column id="anchor" class="anchor">
                <Panel id="relative" class="relative" />
                <Panel id="child" class="child" />
                <Panel id="fixed" class="fixed" />
                <Column id="scroller" class="scroller">
                    <Panel id="tall" class="tall" />
                    <Panel id="sticky" class="sticky" />
                </Column>
            </Column>
            <Panel id="absolute" class="absolute" />
        </Column>
    };
    compute_layout(&view_node, &sheet, TARGET)
}

#[test]
fn zero_translate_baseline_keeps_untransformed_cpu_gpu_output() {
    let tree = zero_translate_baseline_scene();
    assert_rect(
        node_by_id(&tree, "anchor").border_box,
        Rect::new(20.0, 10.0, 120.0, 90.0),
    );
    assert_rect(
        node_by_id(&tree, "child").border_box,
        Rect::new(20.0, 30.0, 60.0, 20.0),
    );
    assert_rect(
        node_by_id(&tree, "fixed").border_box,
        Rect::new(170.0, 110.0, 50.0, 30.0),
    );
    assert_eq!(
        node_by_id(&tree, "fixed").clip_rect,
        Rect::new(0.0, 0.0, 240.0, 160.0)
    );
    let child = node_by_id(&tree, "child");
    assert_eq!((child.translate.x, child.translate.y), (0.0, 0.0));

    let list = tree.display_list();
    let frame_bytes = TARGET.size.pixel_count() * 4;
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.rgba8.len(), frame_bytes);
    let child_x = (child.border_box.x + 5.0) as u32;
    let child_y = (child.border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    let fixed_x = (node_by_id(&tree, "fixed").border_box.x + 5.0) as u32;
    let fixed_y = (node_by_id(&tree, "fixed").border_box.y + 5.0) as u32;
    assert_eq!(cpu.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));

    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU zero-translate baseline: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = gpu.render(&list).unwrap();
    assert_eq!(gpu_frame.rgba8.len(), frame_bytes);
    assert_eq!(gpu_frame.pixel(child_x, child_y), Some([255, 0, 0, 255]));
    assert_eq!(gpu_frame.pixel(fixed_x, fixed_y), Some([0, 255, 0, 255]));
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("zero-translate baseline max channel diff: {max_diff}");
    assert!(
        max_diff <= 3,
        "zero-translate baseline max channel diff: {max_diff}"
    );
}

#[test]
fn translated_clipped_z_index_button_uses_final_geometry_for_activation() {
    let mut state = CounterCardState::default();
    let mut runtime =
        InteractionRuntime::new(interactive_view(&state), &interactive_styles(), TARGET);
    let button = visible_button(runtime.layout());
    let button_id = button.id;
    let button_box = button.border_box;
    let button_clip = button.clip_rect;
    assert_rect(button_box, Rect::new(140.0, 37.0, 100.0, 40.0));
    assert_rect(
        node_by_id(runtime.layout(), "clip").border_box,
        Rect::new(20.0, 12.0, 140.0, 80.0),
    );
    assert_eq!(button_clip, Rect::new(20.0, 12.0, 140.0, 80.0));
    assert_eq!(button.z_index, ZIndex::Integer(3));
    assert_button_commands(
        &runtime.layout().display_list(),
        button,
        Color::rgb(37, 99, 235),
    );

    let old_center = Point::new(
        button_box.x - button.translate.x + button_box.width * 0.5,
        button_box.y - button.translate.y + button_box.height * 0.5,
    );
    assert_ne!(runtime.layout().hit_test(old_center), Some(button_id));
    assert!(runtime
        .dispatch(InputEvent::PointerPress {
            position: old_center
        })
        .is_empty());
    assert!(runtime
        .dispatch(InputEvent::PointerRelease {
            position: old_center
        })
        .is_empty());
    assert_eq!(state.button.count, 0);

    let hit = visible_center(visible_button(runtime.layout()));
    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));
    assert!(runtime
        .dispatch(InputEvent::PointerPress { position: hit })
        .is_empty());
    let messages = runtime.dispatch(InputEvent::PointerRelease { position: hit });
    assert_eq!(messages, vec![ACTIVATE]);
    for message in messages {
        update_counter_card(&mut state, message);
    }
    assert_eq!(state.button.count, 1);
    runtime.sync(interactive_view(&state), &interactive_styles(), TARGET);
    let active_button = visible_button(runtime.layout());
    assert_eq!(active_button.id, button_id);
    assert_button_commands(
        &runtime.layout().display_list(),
        active_button,
        Color::rgb(22, 163, 74),
    );
}

#[test]
fn mixed_axis_scroll_sync_preserves_final_button_activation() {
    let mut state = CounterCardState::default();
    let mut runtime =
        InteractionRuntime::new(mixed_scroll_view(&state), &mixed_scroll_styles(), TARGET);
    let button_id = visible_button(runtime.layout()).id;
    let outer_path = node_by_id(runtime.layout(), "outer_x").source_path.clone();
    let inner_path = node_by_id(runtime.layout(), "inner_y").source_path.clone();
    let initial_hit = visible_center(visible_button(runtime.layout()));
    assert_eq!(runtime.layout().hit_test(initial_hit), Some(button_id));

    let messages = runtime.dispatch(InputEvent::Wheel {
        position: initial_hit,
        delta: Point::new(20.0, 25.0),
    });
    assert!(messages.is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer_path),
        Some(ScrollOffset { x: 20.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );

    runtime.sync(mixed_scroll_view(&state), &mixed_scroll_styles(), TARGET);
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer_path),
        Some(ScrollOffset { x: 20.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );
    assert_ne!(runtime.layout().hit_test(initial_hit), Some(button_id));
    assert!(runtime
        .dispatch(InputEvent::PointerPress {
            position: initial_hit
        })
        .is_empty());
    assert!(runtime
        .dispatch(InputEvent::PointerRelease {
            position: initial_hit
        })
        .is_empty());
    assert_eq!(state.button.count, 0);

    let hit = visible_center(visible_button(runtime.layout()));
    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));
    assert!(runtime
        .dispatch(InputEvent::PointerPress { position: hit })
        .is_empty());
    let messages = runtime.dispatch(InputEvent::PointerRelease { position: hit });
    assert_eq!(messages, vec![ACTIVATE]);
    for message in messages {
        update_counter_card(&mut state, message);
    }
    assert_eq!(state.button.count, 1);
    runtime.sync(mixed_scroll_view(&state), &mixed_scroll_styles(), TARGET);
    assert_eq!(
        runtime.layout().applied_scroll_offset(&outer_path),
        Some(ScrollOffset { x: 20.0, y: 0.0 })
    );
    assert_eq!(
        runtime.layout().applied_scroll_offset(&inner_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );
    let button = visible_button(runtime.layout());
    assert_eq!(button.id, button_id);
    assert_button_commands(
        &runtime.layout().display_list(),
        button,
        Color::rgb(22, 163, 74),
    );
}
