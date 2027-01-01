#[path = "../../rgui-graphics-cpu/src/raster.rs"]
mod cpu_raster;

use cpu_raster::CpuRenderer;
use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Point, Rect,
    RenderBackend, RenderError, RenderTarget, StrokeRect,
};
use rgui_graphics_gpu::GpuRenderer;

const RAD_ONE_DEGREES: f32 = 57.295_78;

#[derive(Debug, Clone, Copy)]
enum Length {
    Px(f32),
    Percent(f32),
}

#[derive(Debug, Clone, Copy)]
enum Transform {
    Translate(Length, Length),
    Scale(f32, f32),
    Rotate(f32),
    Skew(f32, f32),
}

fn resolve(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => value,
        Length::Percent(percent) => (f64::from(base) * f64::from(percent) / 100.0) as f32,
    }
}

fn function_affine(function: Transform, width: f32, height: f32) -> Affine2D {
    match function {
        Transform::Translate(x, y) => Affine2D::translation(resolve(x, width), resolve(y, height)),
        Transform::Scale(x, y) => Affine2D::scaling(x, y),
        Transform::Rotate(degrees) => Affine2D::rotation_degrees(degrees),
        Transform::Skew(x_degrees, y_degrees) => Affine2D::skew_degrees(x_degrees, y_degrees),
    }
}

fn list_affine(functions: &[Transform], width: f32, height: f32) -> Affine2D {
    functions
        .iter()
        .copied()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            accumulator.after(function_affine(function, width, height))
        })
}

fn visual_affine(
    functions: &[Transform],
    origin_x: Length,
    origin_y: Length,
    width: f32,
    height: f32,
) -> Affine2D {
    let origin = Point::new(resolve(origin_x, width), resolve(origin_y, height));
    Affine2D::translation(origin.x, origin.y)
        .after(list_affine(functions, width, height))
        .after(Affine2D::translation(-origin.x, -origin.y))
}

fn fill_for_color(list: &DisplayList, color: Color) -> &FillRect {
    list.commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == color => Some(fill),
            DrawCommand::FillRect(_) | DrawCommand::StrokeRect(_) => None,
        })
        .expect("expected fill command")
}

fn stroke_for_color(list: &DisplayList, color: Color) -> &StrokeRect {
    list.commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::StrokeRect(stroke) if stroke.color == color => Some(stroke),
            DrawCommand::FillRect(_) | DrawCommand::StrokeRect(_) => None,
        })
        .expect("expected stroke command")
}

fn gpu_renderer_or_skip(scene: &str) -> Option<GpuRenderer> {
    match GpuRenderer::new() {
        Ok(renderer) => Some(renderer),
        Err(RenderError::GpuUnavailable(reason)) if !reason.trim().is_empty() => {
            eprintln!("SKIP GPU transform angle units {scene}: explicit GpuUnavailable: {reason}");
            None
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    }
}

fn assert_gpu_matches_cpu(renderer: &mut GpuRenderer, list: &DisplayList, scene: &str) {
    let cpu = CpuRenderer::new()
        .render(list)
        .unwrap_or_else(|error| panic!("CPU render failed for {scene}: {error}"));
    let first = renderer
        .render(list)
        .unwrap_or_else(|error| panic!("GPU render failed for {scene}: {error}"));
    let second = renderer
        .render(list)
        .unwrap_or_else(|error| panic!("repeated GPU render failed for {scene}: {error}"));
    assert_eq!(first.target, cpu.target, "target mismatch for {scene}");
    assert_eq!(
        first.rgba8.len(),
        cpu.rgba8.len(),
        "frame size mismatch for {scene}"
    );
    assert_eq!(first, second, "repeated GPU render changed for {scene}");
    let max_diff = cpu
        .rgba8
        .iter()
        .zip(first.rgba8.iter())
        .map(|(left, right)| left.abs_diff(*right))
        .max()
        .unwrap_or(0);
    assert!(
        max_diff <= 3,
        "GPU/CPU max channel diff {max_diff} exceeds tolerance 3 for {scene}"
    );
}

fn find_pixel<F>(width: u32, height: u32, predicate: F) -> (u32, u32)
where
    F: Fn(Point) -> bool,
{
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .find(|&(x, y)| predicate(Point::new(x as f32 + 0.5, y as f32 + 0.5)))
        .expect("expected at least one matching pixel")
}

fn painted_list(affine: Affine2D, clear: Color, clip: Option<Clip>) -> DisplayList {
    let rect = Rect::new(0.0, 0.0, 12.0, 8.0);
    let mut list = DisplayList::new(RenderTarget::new(96, 72), clear);
    list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 3.0, clip.clone(), affine);
    list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 3.0, clip, affine);
    list
}

fn angle_scenes() -> Vec<(&'static str, Affine2D)> {
    vec![
        (
            "rotate_1rad_pixel_origin",
            visual_affine(
                &[Transform::Rotate(RAD_ONE_DEGREES)],
                Length::Px(5.0),
                Length::Px(4.0),
                30.0,
                20.0,
            ),
        ),
        (
            "rotate_200grad_percent_origin",
            visual_affine(
                &[Transform::Rotate(180.0)],
                Length::Percent(50.0),
                Length::Percent(50.0),
                30.0,
                20.0,
            ),
        ),
        (
            "rotate_minus_quarter_turn_percent_origin",
            visual_affine(
                &[Transform::Rotate(-90.0)],
                Length::Percent(50.0),
                Length::Percent(75.0),
                30.0,
                20.0,
            ),
        ),
        (
            "rotate_full_turn_percent_origin",
            visual_affine(
                &[Transform::Rotate(0.0)],
                Length::Percent(50.0),
                Length::Percent(50.0),
                30.0,
                20.0,
            ),
        ),
        (
            "skew_rad_turn_percent_origin",
            visual_affine(
                &[Transform::Skew(RAD_ONE_DEGREES, 180.0)],
                Length::Percent(50.0),
                Length::Percent(50.0),
                30.0,
                20.0,
            ),
        ),
        (
            "skew_grad_pixel_origin",
            visual_affine(
                &[Transform::Skew(45.0, -180.0)],
                Length::Px(0.0),
                Length::Px(0.0),
                30.0,
                20.0,
            ),
        ),
        (
            "skew_x_rad_percent_origin",
            visual_affine(
                &[Transform::Skew(RAD_ONE_DEGREES, 0.0)],
                Length::Percent(25.0),
                Length::Percent(50.0),
                30.0,
                20.0,
            ),
        ),
        (
            "skew_y_eighth_turn_percent_origin",
            visual_affine(
                &[Transform::Skew(0.0, 45.0)],
                Length::Percent(25.0),
                Length::Percent(50.0),
                30.0,
                20.0,
            ),
        ),
        (
            "mixed_rad_grad_turn_list_percent_origin",
            visual_affine(
                &[
                    Transform::Translate(Length::Px(64.0), Length::Px(100.0)),
                    Transform::Rotate(RAD_ONE_DEGREES),
                    Transform::Scale(1.25, 0.8),
                    Transform::Skew(45.0, -180.0),
                    Transform::Skew(RAD_ONE_DEGREES, 0.0),
                    Transform::Skew(0.0, 45.0),
                    Transform::Translate(Length::Percent(-6.25), Length::Percent(-6.25)),
                ],
                Length::Percent(50.0),
                Length::Percent(50.0),
                32.0,
                24.0,
            ),
        ),
    ]
}

fn singular_affines() -> Vec<Affine2D> {
    vec![
        visual_affine(
            &[Transform::Skew(45.0, 45.0)],
            Length::Percent(50.0),
            Length::Percent(50.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[Transform::Skew(90.0, 0.0)],
            Length::Px(4.0),
            Length::Px(4.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[Transform::Skew(0.0, 90.0)],
            Length::Percent(50.0),
            Length::Percent(50.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[
                Transform::Rotate(RAD_ONE_DEGREES),
                Transform::Scale(0.0, 1.0),
            ],
            Length::Percent(50.0),
            Length::Percent(50.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[Transform::Skew(225.0, 405.0)],
            Length::Px(0.0),
            Length::Px(0.0),
            24.0,
            24.0,
        ),
    ]
}

fn singular_display_list(clear: Color, paint: Color) -> DisplayList {
    let mut list = DisplayList::new(RenderTarget::new(32, 32), clear);
    for affine in singular_affines() {
        assert!(affine.inverse().is_none());
        list.fill_rect_with_affine(Rect::new(0.0, 0.0, 24.0, 24.0), paint, 0.0, None, affine);
        list.stroke_rect_with_affine(
            Rect::new(0.0, 0.0, 24.0, 24.0),
            paint,
            2.0,
            0.0,
            None,
            affine,
        );
    }
    list
}

#[test]
fn gpu_angle_equivalent_affines_match_cpu_on_same_display_lists() {
    let Some(mut renderer) = gpu_renderer_or_skip("angle scene batch") else {
        return;
    };
    for (name, affine) in angle_scenes() {
        assert!(affine.inverse().is_some(), "{name} must be invertible");
        let list = painted_list(affine, Color::TRANSPARENT, None);
        let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
        assert_eq!(fill.rect, Rect::new(0.0, 0.0, 12.0, 8.0));
        assert_eq!(fill.corner_radius, 3.0);
        assert_eq!(fill.affine, affine);
        let stroke = stroke_for_color(&list, Color::rgb(0, 0, 255));
        assert_eq!(stroke.stroke_width, 2.0);
        assert_eq!(stroke.corner_radius, 3.0);
        assert_eq!(stroke.affine, affine);
        assert_gpu_matches_cpu(&mut renderer, &list, name);

        let solid = painted_list(affine, Color::rgb(0, 0, 255), None);
        assert_gpu_matches_cpu(&mut renderer, &solid, &format!("{name} solid clear"));
    }

    let clip_affine = visual_affine(
        &[
            Transform::Translate(Length::Px(32.0), Length::Px(24.0)),
            Transform::Rotate(RAD_ONE_DEGREES),
            Transform::Scale(1.2, 1.0),
            Transform::Skew(45.0, -180.0),
        ],
        Length::Percent(50.0),
        Length::Percent(50.0),
        32.0,
        32.0,
    );
    let polygon =
        ConvexPolygon::from_rect(Rect::new(8.0, 8.0, 16.0, 16.0)).transformed(clip_affine);
    let clip = Clip::from_polygon(polygon.bounds(), polygon.clone());
    let mut clipped = DisplayList::new(RenderTarget::new(96, 96), Color::TRANSPARENT);
    clipped.fill_rect_with_affine(
        Rect::new(-20.0, -20.0, 80.0, 80.0),
        Color::rgb(0, 255, 0),
        0.0,
        Some(clip.clone()),
        clip_affine,
    );
    assert_gpu_matches_cpu(&mut renderer, &clipped, "exact clip polygon");

    let rounded_affine = visual_affine(
        &[
            Transform::Translate(Length::Px(32.0), Length::Px(32.0)),
            Transform::Scale(3.0, 3.0),
            Transform::Rotate(RAD_ONE_DEGREES),
            Transform::Skew(0.0, 45.0),
        ],
        Length::Percent(50.0),
        Length::Percent(50.0),
        10.0,
        10.0,
    );
    let local = Rect::new(0.0, 0.0, 10.0, 10.0);
    let mut fill_list = DisplayList::new(RenderTarget::new(72, 72), Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(local, Color::rgb(0, 255, 0), 3.0, None, rounded_affine);
    assert_gpu_matches_cpu(&mut renderer, &fill_list, "rounded fill");
    let mut stroke_list = DisplayList::new(RenderTarget::new(72, 72), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(
        local,
        Color::rgb(0, 0, 255),
        2.0,
        3.0,
        None,
        rounded_affine,
    );
    assert_gpu_matches_cpu(&mut renderer, &stroke_list, "rounded stroke");

    let outside = find_pixel(72, 72, |point| {
        !ConvexPolygon::from_rect(local)
            .transformed(rounded_affine)
            .contains(point)
    });
    let fill_cpu = CpuRenderer::new().render(&fill_list).expect("CPU fill");
    assert_eq!(fill_cpu.pixel(outside.0, outside.1), Some([0, 0, 0, 0]));
}

#[test]
fn gpu_singular_angle_commands_emit_no_visible_pixels_and_do_not_error() {
    let Some(mut renderer) = gpu_renderer_or_skip("singular angle commands") else {
        return;
    };
    let transparent = singular_display_list(Color::TRANSPARENT, Color::rgb(255, 0, 0));
    let transparent_frame = renderer
        .render(&transparent)
        .unwrap_or_else(|error| panic!("GPU singular transparent render failed: {error}"));
    assert!(
        transparent_frame.rgba8.iter().all(|channel| *channel == 0),
        "singular commands must not emit visible pixels on transparent clear"
    );
    assert_gpu_matches_cpu(&mut renderer, &transparent, "singular transparent");

    let solid = singular_display_list(Color::rgb(0, 0, 255), Color::rgb(255, 0, 0));
    let solid_frame = renderer
        .render(&solid)
        .unwrap_or_else(|error| panic!("GPU singular solid render failed: {error}"));
    assert!(
        solid_frame
            .rgba8
            .chunks_exact(4)
            .all(|pixel| pixel == [0, 0, 255, 255]),
        "singular commands must preserve solid clear targets"
    );
    assert_gpu_matches_cpu(&mut renderer, &solid, "singular solid");
}
