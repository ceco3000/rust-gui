use rgui_graphics_core::{
    Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderError, RenderTarget, StrokeRect,
};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_lang::{compute_layout, style, view, LayoutNode, LayoutTree, ViewNode};

const TARGET: RenderTarget = RenderTarget::new(240, 160);
const RED: Color = Color::rgb(255, 0, 0);
const GREEN: Color = Color::rgb(0, 255, 0);
const BLUE: Color = Color::rgb(0, 0, 255);
const YELLOW: Color = Color::rgb(255, 255, 0);

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn render_scene() -> LayoutTree {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .clip { position: absolute; left: 22px; top: 18px; width: 96px; height: 68px; overflow: clip; transform-origin: 48px 34px; transform: matrix(1.02, 0.12, -0.08, 0.95, 8, 2); }
        .overhang { position: absolute; left: 8px; top: 6px; width: 124px; height: 82px; transform-origin: 62px 41px; transform: translate(4px, 2px) matrix(1.04, 0.06, -0.05, 0.92, 2, 1) skew(3deg, -1deg); background-color: #ff0000; }
        .rounded { position: absolute; left: 152px; top: 18px; width: 68px; height: 42px; transform-origin: 34px 21px; transform: matrix(0.95, 0.15, -0.1, 1.05, 10, 4) rotate(8deg); border-radius: 10px; background-color: #00ff00; }
        .ring { position: absolute; left: 158px; top: 96px; width: 56px; height: 40px; transform-origin: 28px 20px; transform: matrix(1.05, -0.08, 0.12, 0.88, 6, 3); border-width: 3px; border-color: #0000ff; border-radius: 6px; }
        .singular { position: absolute; left: 18px; top: 104px; width: 72px; height: 38px; transform-origin: 12px 8px; transform: matrix(1, 2, 2, 4, 0, 0) translate(4px, 3px); background-color: #ffff00; }
    " };
    let view_node: ViewNode<()> = view! {
        <Row class="root">
            <Row id="clip" class="clip">
                <Panel id="overhang" class="overhang" />
            </Row>
            <Panel id="rounded" class="rounded" />
            <Panel id="ring" class="ring" />
            <Panel id="singular" class="singular" />
        </Row>
    };
    compute_layout(&view_node, &sheet, TARGET)
}

fn fill_for_color(list: &DisplayList, color: Color) -> &FillRect {
    list.commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == color => Some(fill),
            DrawCommand::FillRect(_) | DrawCommand::StrokeRect(_) => None,
        })
        .unwrap_or_else(|| panic!("missing fill command for {color:?}"))
}

fn stroke_for_color(list: &DisplayList, color: Color) -> &StrokeRect {
    list.commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == color => Some(stroke),
            DrawCommand::FillRect(_) | DrawCommand::StrokeRect(_) => None,
        })
        .unwrap_or_else(|| panic!("missing stroke command for {color:?}"))
}

fn assert_command_matches_node(
    rect: Rect,
    affine: rgui_graphics_core::Affine2D,
    clip: &Option<Clip>,
    node: &LayoutNode,
) {
    assert_eq!(rect, node.local_border_box);
    assert_eq!(affine, node.local_to_final);
    assert_eq!(
        clip,
        &Some(Clip::from_polygon(
            node.clip_rect,
            node.clip_polygon.clone(),
        ))
    );
}

fn point_close(left: Point, right: Point) -> bool {
    (left.x - right.x).abs() <= 1e-3 && (left.y - right.y).abs() <= 1e-3
}

fn assert_exact_polygon_matches_mapped_local_corners(node: &LayoutNode) {
    let expected = ConvexPolygon::from_rect(node.local_border_box).transformed(node.local_to_final);
    assert_eq!(node.border_polygon, expected);
    let bounds = node.local_border_box;
    let corners = [
        Point::new(bounds.x, bounds.y),
        Point::new(bounds.right(), bounds.y),
        Point::new(bounds.right(), bounds.bottom()),
        Point::new(bounds.x, bounds.bottom()),
    ]
    .map(|corner| {
        node.local_to_final
            .map_point(corner)
            .expect("finite final affine must map local border corners")
    });
    for corner in corners {
        assert!(
            node.border_polygon
                .vertices()
                .iter()
                .any(|vertex| point_close(*vertex, corner)),
            "missing mapped local corner {corner:?} in {:?}",
            node.border_polygon.vertices()
        );
    }
    assert_ne!(
        node.border_polygon,
        ConvexPolygon::from_rect(node.border_polygon.bounds()),
        "matrix geometry must differ from its AABB polygon"
    );
}

fn find_pixel<F>(predicate: F) -> (u32, u32, Point)
where
    F: Fn(Point) -> bool,
{
    (0..TARGET.size.height)
        .flat_map(|y| (0..TARGET.size.width).map(move |x| (x, y)))
        .find_map(|(x, y)| {
            let point = Point::new(x as f32 + 0.5, y as f32 + 0.5);
            predicate(point).then_some((x, y, point))
        })
        .expect("expected at least one matching pixel center")
}

fn local_at(node: &LayoutNode, point: Point) -> Option<Point> {
    node.local_to_final.inverse()?.map_point(point)
}

fn rounded_sdf(local: Point, rect: Rect, radius: f32) -> f32 {
    let half_width = rect.width * 0.5;
    let half_height = rect.height * 0.5;
    let center_x = rect.x + half_width;
    let center_y = rect.y + half_height;
    let radius = radius.min(half_width).min(half_height);
    let qx = (local.x - center_x).abs() - (half_width - radius);
    let qy = (local.y - center_y).abs() - (half_height - radius);
    qx.max(qy).min(0.0) + (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() - radius
}

fn rounded_coverage(local: Point, rect: Rect, radius: f32) -> f32 {
    (0.5 - rounded_sdf(local, rect, radius)).clamp(0.0, 1.0)
}

fn assert_cpu_samples(frame: &Frame, samples: &[((u32, u32), [u8; 4], &str)]) {
    for &((x, y), expected, label) in samples {
        assert_eq!(
            frame.pixel(x, y),
            Some(expected),
            "CPU pixel mismatch for {label} at ({x}, {y})"
        );
    }
}

fn assert_gpu_matches(list: &DisplayList, cpu: &Frame, samples: &[((u32, u32), [u8; 4], &str)]) {
    let mut gpu = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform matrix render: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU initialization error: {other}"),
    };
    let gpu_frame = match gpu.render(list) {
        Ok(frame) => frame,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!("SKIP GPU transform matrix render: explicit GpuUnavailable: {reason}");
            return;
        }
        Err(other) => panic!("unexpected GPU render error: {other}"),
    };
    assert_eq!(gpu_frame.target, cpu.target);
    for &((x, y), expected, label) in samples {
        assert_eq!(
            gpu_frame.pixel(x, y),
            Some(expected),
            "GPU pixel mismatch for {label} at ({x}, {y})"
        );
        assert_eq!(
            gpu_frame.pixel(x, y),
            cpu.pixel(x, y),
            "GPU/CPU sample mismatch for {label} at ({x}, {y})"
        );
    }
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(&gpu_frame.rgba8)
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    eprintln!("transform matrix render max channel difference: {max_diff}");
    assert!(
        max_diff <= 3,
        "transform matrix render max channel diff: {max_diff}"
    );
}

#[test]
fn display_commands_match_local_rect_final_matrix_affine_exact_clip_and_singular_skip() {
    let tree = render_scene();
    let overhang = node_by_id(&tree, "overhang");
    let rounded = node_by_id(&tree, "rounded");
    let ring = node_by_id(&tree, "ring");
    let singular = node_by_id(&tree, "singular");

    for node in [overhang, rounded, ring] {
        assert!(node.visible);
        assert_exact_polygon_matches_mapped_local_corners(node);
    }
    assert_eq!(
        overhang.transform_list.as_ref().map(|list| list.len()),
        Some(3)
    );
    assert_eq!(
        rounded.transform_list.as_ref().map(|list| list.len()),
        Some(2)
    );
    assert_eq!(ring.transform_list.as_ref().map(|list| list.len()), Some(1));
    assert!(singular.local_to_final.inverse().is_none());
    assert!(!singular.visible);
    assert_ne!(
        overhang.clip_polygon,
        ConvexPolygon::from_rect(overhang.clip_rect),
        "the matrix clipping ancestor must produce an exact non-AABB clip"
    );

    let list = tree.display_list();
    assert_eq!(list.target, TARGET);
    let red_fill = fill_for_color(&list, RED);
    assert_command_matches_node(red_fill.rect, red_fill.affine, &red_fill.clip, overhang);
    assert_eq!(red_fill.corner_radius, 0.0);

    let green_fill = fill_for_color(&list, GREEN);
    assert_command_matches_node(
        green_fill.rect,
        green_fill.affine,
        &green_fill.clip,
        rounded,
    );
    assert_eq!(green_fill.corner_radius, 10.0);

    let blue_stroke = stroke_for_color(&list, BLUE);
    assert_command_matches_node(
        blue_stroke.rect,
        blue_stroke.affine,
        &blue_stroke.clip,
        ring,
    );
    assert_eq!(blue_stroke.stroke_width, 3.0);
    assert_eq!(blue_stroke.corner_radius, 6.0);
    assert!(!list.commands.iter().any(|command| match command {
        DrawCommand::FillRect(fill) => fill.color == YELLOW,
        DrawCommand::StrokeRect(stroke) => stroke.color == YELLOW,
    }));
}

#[test]
fn cpu_and_gpu_share_exact_matrix_clipping_rounding_stroke_and_transparency() {
    let tree = render_scene();
    let overhang = node_by_id(&tree, "overhang");
    let rounded = node_by_id(&tree, "rounded");
    let ring = node_by_id(&tree, "ring");
    let list = tree.display_list();
    let snapshot = list.clone();
    let cpu = CpuRenderer::new().render(&list).expect("CPU render");
    assert_eq!(cpu.target, TARGET);
    assert_eq!(list, snapshot);
    assert!(cpu
        .rgba8
        .chunks_exact(4)
        .all(|pixel| pixel != [255, 255, 0, 255]));

    let (inside_x, inside_y, _) = find_pixel(|point| {
        let Some(local) = local_at(overhang, point) else {
            return false;
        };
        overhang.clip_polygon.contains(point)
            && overhang.border_polygon.contains(point)
            && local.x >= 24.0
            && local.x <= 100.0
            && local.y >= 24.0
            && local.y <= 58.0
    });
    let (clip_out_x, clip_out_y, clip_out_point) = find_pixel(|point| {
        let Some(local) = local_at(overhang, point) else {
            return false;
        };
        overhang.clip_rect.contains(point)
            && !overhang.clip_polygon.contains(point)
            && overhang.border_polygon.contains(point)
            && local.x >= 24.0
            && local.x <= 100.0
            && local.y >= 24.0
            && local.y <= 58.0
    });
    assert!(overhang.clip_rect.contains(clip_out_point));
    assert!(!overhang.clip_polygon.contains(clip_out_point));

    let (rounded_in_x, rounded_in_y, _) = find_pixel(|point| {
        let Some(local) = local_at(rounded, point) else {
            return false;
        };
        rounded.clip_polygon.contains(point)
            && rounded.border_polygon.contains(point)
            && local.x >= 18.0
            && local.x <= 50.0
            && local.y >= 15.0
            && local.y <= 27.0
    });
    let (rounded_out_x, rounded_out_y, _) = find_pixel(|point| {
        let Some(local) = local_at(rounded, point) else {
            return false;
        };
        rounded.clip_polygon.contains(point)
            && rounded.local_border_box.contains(local)
            && rounded_sdf(local, rounded.local_border_box, 10.0) > 1.0
    });

    let ring_inner = Rect::new(
        ring.local_border_box.x + 3.0,
        ring.local_border_box.y + 3.0,
        ring.local_border_box.width - 6.0,
        ring.local_border_box.height - 6.0,
    );
    let (stroke_x, stroke_y, _) = find_pixel(|point| {
        let Some(local) = local_at(ring, point) else {
            return false;
        };
        let outer = rounded_coverage(local, ring.local_border_box, 6.0);
        let inner = rounded_coverage(local, ring_inner, 3.0);
        ring.clip_polygon.contains(point)
            && ring.border_polygon.contains(point)
            && outer * (1.0 - inner) >= 0.999
    });
    let (ring_in_x, ring_in_y, _) = find_pixel(|point| {
        let Some(local) = local_at(ring, point) else {
            return false;
        };
        ring.clip_polygon.contains(point) && rounded_sdf(local, ring_inner, 3.0) < -1.5
    });

    let samples = [
        (
            (inside_x, inside_y),
            [255, 0, 0, 255],
            "matrix clip inside fill",
        ),
        (
            (clip_out_x, clip_out_y),
            [0, 0, 0, 0],
            "matrix clip outside / AABB inside",
        ),
        (
            (rounded_in_x, rounded_in_y),
            [0, 255, 0, 255],
            "matrix rounded interior fill",
        ),
        (
            (rounded_out_x, rounded_out_y),
            [0, 0, 0, 0],
            "matrix rounded transparent corner",
        ),
        (
            (stroke_x, stroke_y),
            [0, 0, 255, 255],
            "matrix deformed stroke",
        ),
        (
            (ring_in_x, ring_in_y),
            [0, 0, 0, 0],
            "matrix stroke-only interior transparency",
        ),
    ];
    assert_cpu_samples(&cpu, &samples);
    assert_gpu_matches(&list, &cpu, &samples);
}
