use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderTarget, StrokeRect,
};
use rgui_graphics_cpu::CpuRenderer;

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

fn render_cpu(list: &DisplayList) -> Frame {
    CpuRenderer::new().render(list).expect("CPU render")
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

#[test]
fn cpu_angle_equivalent_affines_render_identical_local_shapes_and_clear_targets() {
    let rect = Rect::new(0.0, 0.0, 12.0, 8.0);
    for (name, affine) in angle_scenes() {
        assert!(affine.inverse().is_some(), "{name} must be invertible");
        let list = painted_list(affine, Color::TRANSPARENT, None);
        let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
        assert_eq!(fill.rect, rect, "{name} fill rect");
        assert_eq!(fill.corner_radius, 3.0, "{name} fill radius");
        assert_eq!(fill.affine, affine, "{name} fill affine");
        let stroke = stroke_for_color(&list, Color::rgb(0, 0, 255));
        assert_eq!(stroke.rect, rect, "{name} stroke rect");
        assert_eq!(stroke.stroke_width, 2.0, "{name} stroke width");
        assert_eq!(stroke.corner_radius, 3.0, "{name} stroke radius");
        assert_eq!(stroke.affine, affine, "{name} stroke affine");

        let frame = render_cpu(&list);
        let center = affine
            .map_point(Point::new(6.0, 4.0))
            .expect("center must map");
        let center_x = center.x.floor() as u32;
        let center_y = center.y.floor() as u32;
        assert!(
            center_x < 96 && center_y < 72,
            "{name} mapped center must stay in target"
        );
        assert_eq!(
            frame.pixel(center_x, center_y),
            Some([255, 0, 0, 255]),
            "{name} mapped center"
        );
        let shape = ConvexPolygon::from_rect(rect).transformed(affine);
        let bounds = shape.bounds();
        let outside = find_pixel(96, 72, |point| {
            !shape.contains(point)
                && (point.x < bounds.x - 2.0
                    || point.x > bounds.right() + 2.0
                    || point.y < bounds.y - 2.0
                    || point.y > bounds.bottom() + 2.0)
        });
        assert_eq!(
            frame.pixel(outside.0, outside.1),
            Some([0, 0, 0, 0]),
            "{name} transparent outside"
        );

        let solid = painted_list(affine, Color::rgb(0, 0, 255), None);
        let solid_frame = render_cpu(&solid);
        assert_eq!(
            solid_frame.pixel(outside.0, outside.1),
            Some([0, 0, 255, 255]),
            "{name} cleared background"
        );
    }

    let forward = visual_affine(
        &[
            Transform::Translate(Length::Px(32.0), Length::Px(20.0)),
            Transform::Rotate(RAD_ONE_DEGREES),
            Transform::Scale(1.5, 0.5),
        ],
        Length::Percent(0.0),
        Length::Percent(0.0),
        12.0,
        12.0,
    );
    let reverse = visual_affine(
        &[
            Transform::Translate(Length::Px(32.0), Length::Px(20.0)),
            Transform::Scale(1.5, 0.5),
            Transform::Rotate(RAD_ONE_DEGREES),
        ],
        Length::Percent(0.0),
        Length::Percent(0.0),
        12.0,
        12.0,
    );
    assert_ne!(forward, reverse);
}

#[test]
fn cpu_angle_affines_preserve_exact_clip_rounded_fill_and_stroke_pixels() {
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
    assert_ne!(polygon, ConvexPolygon::from_rect(polygon.bounds()));
    let clip = Clip::from_polygon(polygon.bounds(), polygon.clone());
    let local_rect = Rect::new(-20.0, -20.0, 80.0, 80.0);
    let mut clipped = DisplayList::new(RenderTarget::new(96, 96), Color::TRANSPARENT);
    clipped.fill_rect_with_affine(
        local_rect,
        Color::rgb(0, 255, 0),
        0.0,
        Some(clip.clone()),
        clip_affine,
    );
    let fill = fill_for_color(&clipped, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, local_rect);
    assert_eq!(fill.affine, clip_affine);
    assert_eq!(fill.clip, Some(clip.clone()));
    let outside_clip = find_pixel(96, 96, |point| {
        clip.rect.contains(point) && !polygon.contains(point)
    });
    let inside_clip = find_pixel(96, 96, |point| polygon.contains(point));
    let clipped_frame = render_cpu(&clipped);
    assert_eq!(
        clipped_frame.pixel(inside_clip.0, inside_clip.1),
        Some([0, 255, 0, 255])
    );
    assert_eq!(
        clipped_frame.pixel(outside_clip.0, outside_clip.1),
        Some([0, 0, 0, 0])
    );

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
    let rounded_fill = fill_for_color(&fill_list, Color::rgb(0, 255, 0));
    assert_eq!(
        (
            rounded_fill.rect,
            rounded_fill.corner_radius,
            rounded_fill.affine
        ),
        (local, 3.0, rounded_affine)
    );
    let fill_frame = render_cpu(&fill_list);
    let center = rounded_affine
        .map_point(Point::new(5.0, 5.0))
        .expect("rounded center must map");
    let corner = rounded_affine
        .map_point(Point::new(0.2, 0.2))
        .expect("rounded corner must map");
    assert_eq!(
        fill_frame.pixel(center.x.floor() as u32, center.y.floor() as u32),
        Some([0, 255, 0, 255])
    );
    assert_eq!(
        fill_frame.pixel(corner.x.floor() as u32, corner.y.floor() as u32),
        Some([0, 0, 0, 0])
    );

    let mut stroke_list = DisplayList::new(RenderTarget::new(72, 72), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(
        local,
        Color::rgb(0, 0, 255),
        2.0,
        3.0,
        None,
        rounded_affine,
    );
    let rounded_stroke = stroke_for_color(&stroke_list, Color::rgb(0, 0, 255));
    assert_eq!(
        (
            rounded_stroke.rect,
            rounded_stroke.stroke_width,
            rounded_stroke.corner_radius,
            rounded_stroke.affine
        ),
        (local, 2.0, 3.0, rounded_affine)
    );
    let stroke_frame = render_cpu(&stroke_list);
    let edge = rounded_affine
        .map_point(Point::new(0.5, 5.0))
        .expect("stroke edge must map");
    assert_eq!(
        stroke_frame.pixel(edge.x.floor() as u32, edge.y.floor() as u32),
        Some([0, 0, 255, 255])
    );
    assert_eq!(
        stroke_frame.pixel(center.x.floor() as u32, center.y.floor() as u32),
        Some([0, 0, 0, 0])
    );
    assert_eq!(
        stroke_frame.pixel(corner.x.floor() as u32, corner.y.floor() as u32),
        Some([0, 0, 0, 0])
    );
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
fn cpu_singular_angle_commands_emit_no_pixels_and_preserve_clear_targets() {
    let transparent = render_cpu(&singular_display_list(
        Color::TRANSPARENT,
        Color::rgb(255, 0, 0),
    ));
    assert!(transparent.rgba8.iter().all(|channel| *channel == 0));
    let solid = render_cpu(&singular_display_list(
        Color::rgb(0, 0, 255),
        Color::rgb(255, 0, 0),
    ));
    assert!(solid
        .rgba8
        .chunks_exact(4)
        .all(|pixel| pixel == [0, 0, 255, 255]));
}
