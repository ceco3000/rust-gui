use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderError, RenderTarget, StrokeRect,
};
use rgui_graphics_gpu::GpuRenderer;

const MAX_EXTENT: f32 = f32::MAX / 4.0;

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

fn normalize_signed(value: f32) -> f32 {
    if !value.is_finite() || value == 0.0 {
        0.0
    } else {
        value.clamp(-MAX_EXTENT, MAX_EXTENT)
    }
}

fn percent_scale(percent: f32) -> f32 {
    let scaled = (f64::from(percent) / 100.0) as f32;
    if scaled == 0.0 {
        0.0
    } else {
        scaled
    }
}

fn resolve(value: Length, base: f32) -> f32 {
    match value {
        Length::Px(value) => normalize_signed(value),
        Length::Percent(percent) => {
            let resolved =
                f64::from(normalize_signed(base)) * f64::from(normalize_signed(percent)) / 100.0;
            if !resolved.is_finite() {
                0.0
            } else {
                normalize_signed(
                    resolved.clamp(-f64::from(MAX_EXTENT), f64::from(MAX_EXTENT)) as f32,
                )
            }
        }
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
    if let [Transform::Translate(x, y)] = functions {
        return Affine2D::translation(resolve(*x, width), resolve(*y, height));
    }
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

fn render_gpu_or_skip(list: &DisplayList, scene: &str) -> Option<Frame> {
    let mut renderer = match GpuRenderer::new() {
        Ok(renderer) => renderer,
        Err(RenderError::GpuUnavailable(reason)) => {
            assert!(!reason.trim().is_empty());
            eprintln!(
                "SKIP GPU transform scale percentage {scene}: explicit GpuUnavailable: {reason}"
            );
            return None;
        }
        Err(other) => panic!("unexpected GPU initialization error for {scene}: {other}"),
    };
    Some(renderer.render(list).expect("GPU render"))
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

fn painted_list(affine: Affine2D, clip: Option<Clip>) -> DisplayList {
    let rect = Rect::new(0.0, 0.0, 12.0, 8.0);
    let mut list = DisplayList::new(RenderTarget::new(96, 72), Color::TRANSPARENT);
    list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 3.0, clip.clone(), affine);
    list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 3.0, clip, affine);
    list
}

#[test]
fn gpu_percentage_scale_matches_unitless_display_lists_and_deterministic_pixels() {
    let cases = [
        (
            vec![Transform::Scale(percent_scale(50.0), percent_scale(50.0))],
            vec![Transform::Scale(0.5, 0.5)],
            Length::Percent(50.0),
            Length::Percent(50.0),
        ),
        (
            vec![Transform::Scale(percent_scale(50.0), 1.0)],
            vec![Transform::Scale(0.5, 1.0)],
            Length::Percent(25.0),
            Length::Percent(50.0),
        ),
        (
            vec![Transform::Scale(1.0, percent_scale(-100.0))],
            vec![Transform::Scale(1.0, -1.0)],
            Length::Px(0.0),
            Length::Percent(50.0),
        ),
        (
            vec![Transform::Scale(percent_scale(50.0), 2.0)],
            vec![Transform::Scale(0.5, 2.0)],
            Length::Percent(0.0),
            Length::Percent(0.0),
        ),
        (
            vec![
                Transform::Translate(Length::Percent(10.0), Length::Percent(-5.0)),
                Transform::Scale(percent_scale(150.0), percent_scale(100.0)),
                Transform::Rotate(10.0),
            ],
            vec![
                Transform::Translate(Length::Percent(10.0), Length::Percent(-5.0)),
                Transform::Scale(1.5, 1.0),
                Transform::Rotate(10.0),
            ],
            Length::Percent(25.0),
            Length::Percent(50.0),
        ),
    ];

    for (percentage_functions, unitless_functions, origin_x, origin_y) in cases {
        let percentage = visual_affine(&percentage_functions, origin_x, origin_y, 30.0, 20.0);
        let unitless = visual_affine(&unitless_functions, origin_x, origin_y, 30.0, 20.0);
        assert_eq!(percentage, unitless);

        let clip = Clip::from_polygon(
            Rect::new(4.0, 4.0, 80.0, 56.0),
            ConvexPolygon::from_rect(Rect::new(4.0, 4.0, 80.0, 56.0)),
        );
        let percentage_list = painted_list(percentage, Some(clip.clone()));
        let unitless_list = painted_list(unitless, Some(clip));
        assert_eq!(percentage_list, unitless_list);

        let fill = fill_for_color(&percentage_list, Color::rgb(255, 0, 0));
        assert_eq!(fill.rect, Rect::new(0.0, 0.0, 12.0, 8.0));
        assert_eq!(fill.corner_radius, 3.0);
        assert_eq!(fill.affine, percentage);
        let stroke = stroke_for_color(&percentage_list, Color::rgb(0, 0, 255));
        assert_eq!(stroke.rect, Rect::new(0.0, 0.0, 12.0, 8.0));
        assert_eq!(stroke.stroke_width, 2.0);
        assert_eq!(stroke.corner_radius, 3.0);
        assert_eq!(stroke.affine, percentage);

        if let Some(frame) = render_gpu_or_skip(&percentage_list, "percentage scale baseline") {
            let unitless_frame = render_gpu_or_skip(&unitless_list, "unitless scale baseline")
                .expect("GPU availability must remain consistent within a test");
            let repeated_frame = render_gpu_or_skip(&percentage_list, "repeated scale baseline")
                .expect("GPU availability must remain consistent within a test");
            assert_eq!(frame, unitless_frame);
            assert_eq!(frame, repeated_frame);
            assert!(frame.rgba8.iter().any(|channel| *channel != 0));
        }
    }
}

#[test]
fn gpu_percentage_scale_reflection_and_ordered_lists_match_unitless_frames() {
    let reflected_percent = visual_affine(
        &[
            Transform::Translate(Length::Px(40.0), Length::Px(20.0)),
            Transform::Scale(percent_scale(-150.0), percent_scale(100.0)),
        ],
        Length::Px(5.0),
        Length::Px(4.0),
        10.0,
        8.0,
    );
    let reflected_unitless = visual_affine(
        &[
            Transform::Translate(Length::Px(40.0), Length::Px(20.0)),
            Transform::Scale(-1.5, 1.0),
        ],
        Length::Px(5.0),
        Length::Px(4.0),
        10.0,
        8.0,
    );
    assert_eq!(reflected_percent, reflected_unitless);
    assert!(
        reflected_percent.a * reflected_percent.d - reflected_percent.b * reflected_percent.c < 0.0
    );
    let rect = Rect::new(0.0, 0.0, 10.0, 8.0);
    let mut reflected_list = DisplayList::new(RenderTarget::new(64, 48), Color::TRANSPARENT);
    reflected_list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, reflected_percent);
    let mut reflected_baseline = DisplayList::new(RenderTarget::new(64, 48), Color::TRANSPARENT);
    reflected_baseline.fill_rect_with_affine(
        rect,
        Color::rgb(0, 255, 0),
        0.0,
        None,
        reflected_unitless,
    );
    assert_eq!(reflected_list, reflected_baseline);
    if let Some(frame) = render_gpu_or_skip(&reflected_list, "reflected percentage scale") {
        let baseline = render_gpu_or_skip(&reflected_baseline, "reflected unitless scale")
            .expect("GPU availability must remain consistent within a test");
        assert_eq!(frame, baseline);
        let inside = reflected_percent.map_point(Point::new(2.0, 4.0)).unwrap();
        assert_eq!(
            frame.pixel(inside.x.floor() as u32, inside.y.floor() as u32),
            Some([0, 255, 0, 255])
        );
        let outside = reflected_percent.map_point(Point::new(-2.0, 4.0)).unwrap();
        assert_eq!(
            frame.pixel(outside.x.floor() as u32, outside.y.floor() as u32),
            Some([0, 0, 0, 0])
        );
    }

    let forward_functions = [
        Transform::Translate(Length::Percent(25.0), Length::Percent(25.0)),
        Transform::Scale(percent_scale(150.0), percent_scale(50.0)),
        Transform::Rotate(90.0),
    ];
    let reverse_functions = [
        Transform::Translate(Length::Percent(25.0), Length::Percent(25.0)),
        Transform::Rotate(90.0),
        Transform::Scale(percent_scale(150.0), percent_scale(50.0)),
    ];
    let forward = visual_affine(
        &forward_functions,
        Length::Percent(0.0),
        Length::Percent(0.0),
        32.0,
        32.0,
    );
    let reverse = visual_affine(
        &reverse_functions,
        Length::Percent(0.0),
        Length::Percent(0.0),
        32.0,
        32.0,
    );
    assert_ne!(forward, reverse);
    assert_eq!(
        forward,
        visual_affine(
            &[
                Transform::Translate(Length::Percent(25.0), Length::Percent(25.0)),
                Transform::Scale(1.5, 0.5),
                Transform::Rotate(90.0),
            ],
            Length::Percent(0.0),
            Length::Percent(0.0),
            32.0,
            32.0,
        )
    );

    let mut forward_list = DisplayList::new(RenderTarget::new(64, 64), Color::TRANSPARENT);
    forward_list.fill_rect_with_affine(
        Rect::new(-8.0, -8.0, 16.0, 16.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
        forward,
    );
    let mut reverse_list = DisplayList::new(RenderTarget::new(64, 64), Color::TRANSPARENT);
    reverse_list.fill_rect_with_affine(
        Rect::new(-8.0, -8.0, 16.0, 16.0),
        Color::rgb(0, 0, 255),
        0.0,
        None,
        reverse,
    );
    if let Some(forward_frame) = render_gpu_or_skip(&forward_list, "forward percentage list") {
        let reverse_frame = render_gpu_or_skip(&reverse_list, "reverse percentage list")
            .expect("GPU availability must remain consistent within a test");
        let forward_center = forward.map_point(Point::new(0.0, 0.0)).unwrap();
        let reverse_center = reverse.map_point(Point::new(0.0, 0.0)).unwrap();
        assert_eq!(
            forward_frame.pixel(
                forward_center.x.floor() as u32,
                forward_center.y.floor() as u32
            ),
            Some([255, 0, 0, 255])
        );
        assert_eq!(
            reverse_frame.pixel(
                reverse_center.x.floor() as u32,
                reverse_center.y.floor() as u32
            ),
            Some([0, 0, 255, 255])
        );
        assert_ne!(forward_frame, reverse_frame);
    }
}

#[test]
fn gpu_percentage_scale_exact_convex_clip_and_local_rounded_sdf_match_pixels() {
    let functions = [
        Transform::Translate(Length::Percent(12.5), Length::Percent(9.375)),
        Transform::Scale(percent_scale(150.0), percent_scale(150.0)),
        Transform::Rotate(35.0),
        Transform::Skew(10.0, 0.0),
        Transform::Translate(Length::Percent(-12.5), Length::Percent(-9.375)),
    ];
    let affine = visual_affine(
        &functions,
        Length::Percent(50.0),
        Length::Percent(50.0),
        32.0,
        32.0,
    );
    let polygon = ConvexPolygon::from_rect(Rect::new(8.0, 8.0, 16.0, 16.0)).transformed(affine);
    assert_ne!(polygon, ConvexPolygon::from_rect(polygon.bounds()));
    let clip = Clip::from_polygon(polygon.bounds(), polygon.clone());
    let local_rect = Rect::new(-20.0, -20.0, 80.0, 80.0);
    let mut list = DisplayList::new(RenderTarget::new(32, 32), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        local_rect,
        Color::rgb(0, 255, 0),
        0.0,
        Some(clip.clone()),
        affine,
    );
    let fill = fill_for_color(&list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, local_rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.clip, Some(clip.clone()));
    let outside = find_pixel(32, 32, |point| {
        clip.rect.contains(point) && !polygon.contains(point)
    });
    let inside = find_pixel(32, 32, |point| polygon.contains(point));
    if let Some(frame) = render_gpu_or_skip(&list, "exact percentage scale clip") {
        assert_eq!(frame.pixel(outside.0, outside.1), Some([0, 0, 0, 0]));
        assert_eq!(frame.pixel(inside.0, inside.1), Some([0, 255, 0, 255]));
    }

    let rounded_percent = visual_affine(
        &[
            Transform::Translate(Length::Px(4.0), Length::Px(4.0)),
            Transform::Scale(percent_scale(400.0), percent_scale(200.0)),
        ],
        Length::Percent(0.0),
        Length::Percent(0.0),
        10.0,
        10.0,
    );
    let rounded_unitless = visual_affine(
        &[
            Transform::Translate(Length::Px(4.0), Length::Px(4.0)),
            Transform::Scale(4.0, 2.0),
        ],
        Length::Percent(0.0),
        Length::Percent(0.0),
        10.0,
        10.0,
    );
    assert_eq!(rounded_percent, rounded_unitless);
    let local = Rect::new(0.0, 0.0, 10.0, 10.0);
    let mut fill_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(local, Color::rgb(0, 255, 0), 3.0, None, rounded_percent);
    let mut fill_baseline = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    fill_baseline.fill_rect_with_affine(local, Color::rgb(0, 255, 0), 3.0, None, rounded_unitless);
    assert_eq!(fill_list, fill_baseline);
    let mut stroke_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(
        local,
        Color::rgb(0, 0, 255),
        2.0,
        3.0,
        None,
        rounded_percent,
    );
    let mut stroke_baseline = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    stroke_baseline.stroke_rect_with_affine(
        local,
        Color::rgb(0, 0, 255),
        2.0,
        3.0,
        None,
        rounded_unitless,
    );
    assert_eq!(stroke_list, stroke_baseline);
    let fill = fill_for_color(&fill_list, Color::rgb(0, 255, 0));
    assert_eq!(
        (fill.rect, fill.corner_radius, fill.affine),
        (local, 3.0, rounded_percent)
    );
    let stroke = stroke_for_color(&stroke_list, Color::rgb(0, 0, 255));
    assert_eq!(
        (
            stroke.rect,
            stroke.stroke_width,
            stroke.corner_radius,
            stroke.affine
        ),
        (local, 2.0, 3.0, rounded_percent)
    );
    if let Some(fill_frame) = render_gpu_or_skip(&fill_list, "rounded percentage fill") {
        let baseline = render_gpu_or_skip(&fill_baseline, "rounded unitless fill")
            .expect("GPU availability must remain consistent within a test");
        assert_eq!(fill_frame, baseline);
        assert_eq!(fill_frame.pixel(24, 14), Some([0, 255, 0, 255]));
        assert_eq!(fill_frame.pixel(4, 4), Some([0, 0, 0, 0]));
        let stroke_frame = render_gpu_or_skip(&stroke_list, "rounded percentage stroke")
            .expect("GPU availability must remain consistent within a test");
        let stroke_baseline_frame = render_gpu_or_skip(&stroke_baseline, "rounded unitless stroke")
            .expect("GPU availability must remain consistent within a test");
        assert_eq!(stroke_frame, stroke_baseline_frame);
        assert_eq!(stroke_frame.pixel(8, 14), Some([0, 0, 255, 255]));
        assert_eq!(stroke_frame.pixel(24, 14), Some([0, 0, 0, 0]));
        assert_eq!(stroke_frame.pixel(4, 4), Some([0, 0, 0, 0]));
    }
}

fn singular_display_list(clear: Color, paint: Color) -> DisplayList {
    let affines = [
        visual_affine(
            &[Transform::Scale(percent_scale(0.0), 1.0)],
            Length::Percent(50.0),
            Length::Percent(50.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[Transform::Scale(1.0, percent_scale(0.0))],
            Length::Percent(50.0),
            Length::Percent(50.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[Transform::Scale(percent_scale(0.0), percent_scale(0.0))],
            Length::Percent(50.0),
            Length::Percent(50.0),
            24.0,
            24.0,
        ),
        visual_affine(
            &[
                Transform::Translate(Length::Percent(10.0), Length::Percent(-10.0)),
                Transform::Scale(percent_scale(50.0), percent_scale(200.0)),
                Transform::Skew(45.0, 45.0),
                Transform::Rotate(30.0),
            ],
            Length::Percent(-25.0),
            Length::Percent(150.0),
            24.0,
            24.0,
        ),
    ];
    let mut list = DisplayList::new(RenderTarget::new(24, 24), clear);
    for affine in affines {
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
fn gpu_singular_percentage_scale_emits_no_pixels_against_empty_and_solid_backgrounds() {
    let transparent = singular_display_list(Color::TRANSPARENT, Color::rgb(255, 0, 0));
    let solid = singular_display_list(Color::rgb(0, 0, 255), Color::rgb(255, 0, 0));
    if let Some(frame) = render_gpu_or_skip(&transparent, "singular transparent background") {
        assert!(frame.rgba8.iter().all(|channel| *channel == 0));
        let solid_frame = render_gpu_or_skip(&solid, "singular solid background")
            .expect("GPU availability must remain consistent within a test");
        assert!(solid_frame
            .rgba8
            .chunks_exact(4)
            .all(|pixel| pixel == [0, 0, 255, 255]));
    }
}
