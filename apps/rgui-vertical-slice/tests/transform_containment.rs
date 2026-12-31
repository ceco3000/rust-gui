use std::collections::BTreeMap;

use rgui_graphics_core::{
    Clip, Color, DisplayList, DrawCommand, Rect, RenderBackend, RenderError, RenderTarget,
};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{
    compute_layout, compute_layout_with_scroll_offsets, style, view, LayoutNode, LayoutTree,
    ScrollOffset, StyleSheet, ViewNode, ZIndex,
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

fn fill_index(list: &DisplayList, color: Color) -> usize {
    list.commands
        .iter()
        .position(|command| matches!(command, DrawCommand::FillRect(fill) if fill.color == color))
        .unwrap_or_else(|| panic!("missing fill command with color {color:?}"))
}

fn assert_fill_command(
    list: &DisplayList,
    node: &LayoutNode,
    color: Color,
    expected_clip: Option<Clip>,
) {
    let fill = list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == color => Some(fill),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing fill command for {:?}", node.source_id));
    assert_rect(fill.rect, node.local_border_box);
    assert_eq!(fill.affine, node.local_to_final);
    assert_eq!(
        fill.clip,
        expected_clip.map(|clip| Clip::from_polygon(clip.rect, clip.polygon))
    );
    assert_eq!(
        fill.clip,
        Some(Clip::from_polygon(
            node.clip_rect,
            node.clip_polygon.clone()
        ))
    );
}

fn assert_samples(cpu: &rgui_graphics_core::Frame, samples: &[(u32, u32, [u8; 4])]) {
    for &(x, y, expected) in samples {
        assert_eq!(
            cpu.pixel(x, y),
            Some(expected),
            "CPU pixel mismatch at ({x}, {y})"
        );
    }
}

fn assert_gpu_available_scene(
    list: &DisplayList,
    cpu: &rgui_graphics_core::Frame,
    samples: &[(u32, u32, [u8; 4])],
    scene_name: &str,
) {
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            eprintln!("SKIP GPU {scene_name}: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene_name}: {other}"),
    };
    let gpu_frame = gpu.render(list).unwrap();
    assert_eq!(gpu_frame.target, TARGET);
    for &(x, y, expected) in samples {
        assert_eq!(
            gpu_frame.pixel(x, y),
            Some(expected),
            "GPU pixel mismatch at ({x}, {y}) in {scene_name}"
        );
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("{scene_name} max channel diff: {max_diff}");
    assert!(max_diff <= 3, "{scene_name} max channel diff: {max_diff}");
}

fn transform_containment_scene() -> (LayoutTree, Vec<usize>) {
    let sheet: StyleSheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .clip_anchor { position: relative; left: 12px; top: 8px; width: 150px; height: 100px; padding: 10px; flex-shrink: 0; overflow: clip; flex-direction: column; align-items: flex-start; transform: translate(8px, 4px); background-color: #102030; }
        .ctx { width: 110px; height: 62px; flex-shrink: 0; overflow: scroll; flex-direction: column; align-items: flex-start; transform: translate(0px, 0px); background-color: #203040; }
        .sticky { position: sticky; top: 4px; width: 46px; height: 12px; flex-shrink: 0; z-index: 4; background-color: #ff00ff; }
        .tall { width: 120px; height: 70px; flex-shrink: 0; background-color: #224466; }
        .inner_high { position: absolute; left: 20px; top: 30px; width: 28px; height: 18px; z-index: 5; background-color: #ff8800; }
        .fixed { position: fixed; left: 95px; top: 40px; width: 44px; height: 24px; z-index: 6; transform: translate(4px, 3px); background-color: #00ff00; }
        .clipped_away { position: absolute; left: 220px; top: 0px; width: 16px; height: 16px; z-index: 7; background-color: #ffcccc; }
        .outside { position: absolute; left: 50px; top: 30px; width: 40px; height: 20px; z-index: 1; background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="clip_anchor" class="clip_anchor">
                <Column id="ctx" class="ctx">
                    <Panel id="sticky" class="sticky" />
                    <Panel id="tall" class="tall" />
                    <Panel id="inner_high" class="inner_high" />
                    <Panel id="fixed" class="fixed" />
                    <Panel id="clipped_away" class="clipped_away" />
                </Column>
            </Column>
            <Panel id="outside" class="outside" />
        </Column>
    };
    let unscrolled = compute_layout(&view_node, &sheet, TARGET);
    let ctx_path = node_by_id(&unscrolled, "ctx").source_path.clone();
    let requested = BTreeMap::from([(ctx_path, ScrollOffset { x: 8.0, y: 20.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &sheet, TARGET, &requested);
    let ctx_path = node_by_id(&tree, "ctx").source_path.clone();
    assert_eq!(ctx_path, *requested.keys().next().unwrap());
    (tree, ctx_path)
}

#[test]
fn transform_containment_scene_shared_display_list_matches_cpu_and_gpu() {
    let (tree, ctx_path) = transform_containment_scene();
    assert_eq!(
        tree.applied_scroll_offset(&ctx_path),
        Some(ScrollOffset { x: 8.0, y: 20.0 })
    );

    let clip_anchor = node_by_id(&tree, "clip_anchor");
    let ctx = node_by_id(&tree, "ctx");
    let sticky = node_by_id(&tree, "sticky");
    let tall = node_by_id(&tree, "tall");
    let inner_high = node_by_id(&tree, "inner_high");
    let fixed = node_by_id(&tree, "fixed");
    let clipped_away = node_by_id(&tree, "clipped_away");
    let outside = node_by_id(&tree, "outside");

    assert_rect(clip_anchor.border_box, Rect::new(20.0, 12.0, 150.0, 100.0));
    assert_rect(clip_anchor.content_box, Rect::new(30.0, 22.0, 130.0, 80.0));
    assert_rect(ctx.border_box, Rect::new(30.0, 22.0, 110.0, 62.0));
    assert_rect(ctx.content_box, Rect::new(30.0, 22.0, 110.0, 62.0));
    assert!(ctx.stacking_context);
    assert_eq!(ctx.z_index, ZIndex::Auto);

    assert_rect(sticky.border_box, Rect::new(22.0, 26.0, 46.0, 12.0));
    assert_rect(sticky.clip_rect, ctx.border_box);
    assert!(sticky.visible);
    assert_rect(tall.border_box, Rect::new(22.0, 14.0, 120.0, 70.0));
    assert_rect(tall.clip_rect, ctx.border_box);
    assert!(tall.visible);

    assert_rect(inner_high.border_box, Rect::new(42.0, 32.0, 28.0, 18.0));
    assert_rect(inner_high.clip_rect, ctx.border_box);
    assert!(inner_high.visible);

    assert_rect(fixed.border_box, Rect::new(121.0, 45.0, 44.0, 24.0));
    assert_rect(fixed.clip_rect, ctx.border_box);
    assert!(fixed.visible);
    assert_eq!(fixed.z_index, ZIndex::Integer(6));
    assert!(!tree.is_fixed_viewport_isolated(fixed.id));

    assert!(!clipped_away.visible);
    assert_rect(outside.border_box, Rect::new(50.0, 30.0, 40.0, 20.0));
    assert!(sticky.stacking_order < inner_high.stacking_order);
    assert!(inner_high.stacking_order < fixed.stacking_order);
    assert!(fixed.stacking_order < outside.stacking_order);

    let list = tree.display_list();
    assert_eq!(list.target, TARGET);
    let sticky_fill = fill_index(&list, Color::rgb(255, 0, 255));
    let inner_fill = fill_index(&list, Color::rgb(255, 136, 0));
    let outside_fill = fill_index(&list, Color::rgb(255, 255, 0));
    assert!(sticky_fill < inner_fill);
    assert!(inner_fill < outside_fill);
    assert_fill_command(
        &list,
        fixed,
        Color::rgb(0, 255, 0),
        Some(Clip::new(ctx.border_box)),
    );
    assert!(fill_index(&list, Color::rgb(0, 255, 0)) < outside_fill);
    assert!(!list.commands.iter().any(|command| {
        matches!(command, DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 204, 204))
    }));

    let snapshot = list.clone();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(cpu.target, TARGET);
    assert_eq!(cpu.rgba8.len(), TARGET.size.pixel_count() * 4);
    let samples = [
        (5, 5, [0, 0, 0, 255]),
        (34, 34, [255, 0, 255, 255]),
        (46, 35, [255, 136, 0, 255]),
        (60, 40, [255, 255, 0, 255]),
        (35, 65, [34, 68, 102, 255]),
        (125, 60, [0, 255, 0, 255]),
        (145, 60, [16, 32, 48, 255]),
        (200, 150, [0, 0, 0, 255]),
    ];
    assert_samples(&cpu, &samples);
    assert_eq!(list, snapshot);
    assert_gpu_available_scene(&list, &cpu, &samples, "transform containment scene");
}

fn untransformed_fixed_baseline_scene() -> (LayoutTree, Vec<usize>) {
    let sheet: StyleSheet = style! { "
        .root { width: 240px; height: 160px; flex-direction: column; align-items: flex-start; background-color: #000000; }
        .scroller { width: 100px; height: 80px; flex-shrink: 0; overflow-y: scroll; flex-direction: column; align-items: flex-start; background-color: #223344; }
        .tall { width: 40px; height: 120px; flex-shrink: 0; background-color: #445566; }
        .fixed_button { position: fixed; left: 60px; top: 70px; width: 30px; height: 20px; background-color: #00ff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Column id="root" class="root">
            <Column id="scroller" class="scroller">
                <Panel id="tall" class="tall" />
                <Panel id="fixed_button" class="fixed_button" />
            </Column>
        </Column>
    };
    let unscrolled = compute_layout(&view_node, &sheet, TARGET);
    let scroller_path = node_by_id(&unscrolled, "scroller").source_path.clone();
    let requested = BTreeMap::from([(scroller_path.clone(), ScrollOffset { x: 0.0, y: 35.0 })]);
    let tree = compute_layout_with_scroll_offsets(&view_node, &sheet, TARGET, &requested);
    (tree, scroller_path)
}

#[test]
fn untransformed_fixed_baseline_keeps_viewport_isolation_and_backend_consistency() {
    let (tree, scroller_path) = untransformed_fixed_baseline_scene();
    assert_eq!(
        tree.applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 35.0 })
    );
    let fixed = node_by_id(&tree, "fixed_button");
    assert_rect(fixed.border_box, Rect::new(60.0, 70.0, 30.0, 20.0));
    assert_rect(fixed.clip_rect, Rect::new(0.0, 0.0, 240.0, 160.0));
    assert!(fixed.visible);
    assert!(tree.is_fixed_viewport_isolated(fixed.id));
    assert_eq!(
        tree.hit_test(rgui_graphics_core::Point::new(70.0, 78.0)),
        Some(fixed.id)
    );

    let list = tree.display_list();
    assert_eq!(list.target, TARGET);
    assert_fill_command(
        &list,
        fixed,
        Color::rgb(0, 255, 0),
        Some(Clip::new(Rect::new(0.0, 0.0, 240.0, 160.0))),
    );
    let snapshot = list.clone();
    let cpu = CpuRenderer::new().render(&list).unwrap();
    let samples = [
        (70, 78, [0, 255, 0, 255]),
        (10, 10, [68, 85, 102, 255]),
        (105, 75, [0, 0, 0, 255]),
        (200, 150, [0, 0, 0, 255]),
    ];
    assert_samples(&cpu, &samples);
    assert_eq!(list, snapshot);
    assert_gpu_available_scene(&list, &cpu, &samples, "untransformed fixed baseline");
}
