use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderTarget, StrokeRect,
};
use rgui_graphics_cpu::CpuRenderer;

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
        Length::Px(value) => value.clamp(-(f32::MAX / 4.0), f32::MAX / 4.0),
        Length::Percent(percent) => {
            let resolved = f64::from(base) * f64::from(percent) / 100.0;
            resolved.clamp(-f64::from(f32::MAX / 4.0), f64::from(f32::MAX / 4.0)) as f32
        }
    }
}

fn final_affine(functions: &[Transform], width: f32, height: f32) -> Affine2D {
    functions
        .iter()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            let next = match *function {
                Transform::Translate(x, y) => {
                    Affine2D::translation(resolve(x, width), resolve(y, height))
                }
                Transform::Scale(x, y) => Affine2D::scaling(x, y),
                Transform::Rotate(degrees) => Affine2D::rotation_degrees(degrees),
                Transform::Skew(x_degrees, y_degrees) => {
                    Affine2D::skew_degrees(x_degrees, y_degrees)
                }
            };
            accumulator.after(next)
        })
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

#[test]
fn percentage_translate_keeps_local_fields_and_matches_pixel_baseline() {
    let affine = final_affine(
        &[
            Transform::Translate(Length::Percent(20.0), Length::Px(0.0)),
            Transform::Translate(Length::Px(0.0), Length::Percent(30.0)),
        ],
        20.0,
        10.0,
    );
    let baseline = Affine2D::translation(4.0, 3.0);
    assert_eq!(affine, baseline);

    let rect = Rect::new(0.0, 0.0, 8.0, 6.0);
    let clip = Clip::new(Rect::new(1.0, 1.0, 6.0, 4.0));
    let mut list = DisplayList::new(RenderTarget::new(20, 16), Color::TRANSPARENT);
    list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 2.0, Some(clip.clone()), affine);
    list.stroke_rect_with_affine(
        rect,
        Color::rgb(0, 0, 255),
        1.0,
        2.0,
        Some(clip.clone()),
        affine,
    );
    let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.corner_radius, 2.0);
    assert_eq!(fill.clip, Some(clip.clone()));
    assert_eq!(fill.affine, affine);
    let stroke = stroke_for_color(&list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, rect);
    assert_eq!(stroke.stroke_width, 1.0);
    assert_eq!(stroke.corner_radius, 2.0);
    assert_eq!(stroke.clip, Some(clip));
    assert_eq!(stroke.affine, affine);

    let mut baseline_list = DisplayList::new(RenderTarget::new(20, 16), Color::TRANSPARENT);
    baseline_list.fill_rect_with_affine(
        rect,
        Color::rgb(255, 0, 0),
        2.0,
        fill.clip.clone(),
        baseline,
    );
    baseline_list.stroke_rect_with_affine(
        rect,
        Color::rgb(0, 0, 255),
        1.0,
        2.0,
        stroke.clip.clone(),
        baseline,
    );
    assert_eq!(render_cpu(&list), render_cpu(&baseline_list));
}

#[test]
fn exact_convex_clip_and_local_rounded_sdf_follow_resolved_percentage_affine() {
    let width = 32.0;
    let height = 32.0;
    let affine = final_affine(
        &[
            Transform::Translate(Length::Percent(12.5), Length::Percent(9.375)),
            Transform::Rotate(45.0),
            Transform::Skew(12.0, 0.0),
            Transform::Translate(Length::Percent(-12.5), Length::Percent(-9.375)),
        ],
        width,
        height,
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
    let outside = find_pixel(32, 32, |point| {
        clip.rect.contains(point) && !polygon.contains(point)
    });
    let inside = find_pixel(32, 32, |point| polygon.contains(point));
    let frame = render_cpu(&list);
    assert_eq!(frame.pixel(outside.0, outside.1), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(inside.0, inside.1), Some([0, 255, 0, 255]));

    let rounded = final_affine(
        &[
            Transform::Translate(Length::Percent(20.0), Length::Percent(10.0)),
            Transform::Scale(4.0, 2.0),
        ],
        20.0,
        20.0,
    );
    let baseline = Affine2D::translation(4.0, 2.0).after(Affine2D::scaling(4.0, 2.0));
    let local = Rect::new(0.0, 0.0, 10.0, 10.0);
    let mut percentage_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    percentage_list.fill_rect_with_affine(local, Color::rgb(0, 255, 0), 3.0, None, rounded);
    percentage_list.stroke_rect_with_affine(local, Color::rgb(0, 0, 255), 2.0, 3.0, None, rounded);
    let mut baseline_list = DisplayList::new(RenderTarget::new(48, 28), Color::TRANSPARENT);
    baseline_list.fill_rect_with_affine(local, Color::rgb(0, 255, 0), 3.0, None, baseline);
    baseline_list.stroke_rect_with_affine(local, Color::rgb(0, 0, 255), 2.0, 3.0, None, baseline);
    let fill = fill_for_color(&percentage_list, Color::rgb(0, 255, 0));
    assert_eq!((fill.rect, fill.corner_radius), (local, 3.0));
    let stroke = stroke_for_color(&percentage_list, Color::rgb(0, 0, 255));
    assert_eq!(
        (stroke.rect, stroke.stroke_width, stroke.corner_radius),
        (local, 2.0, 3.0)
    );
    assert_eq!(render_cpu(&percentage_list), render_cpu(&baseline_list));
}

fn singular_display_list(clear: Color, paint: Color) -> DisplayList {
    let affines = [
        final_affine(
            &[
                Transform::Translate(Length::Percent(25.0), Length::Percent(25.0)),
                Transform::Scale(0.0, 1.0),
            ],
            16.0,
            16.0,
        ),
        final_affine(
            &[
                Transform::Translate(Length::Percent(10.0), Length::Percent(-10.0)),
                Transform::Scale(0.5, 2.0),
                Transform::Skew(45.0, 45.0),
                Transform::Rotate(30.0),
            ],
            16.0,
            16.0,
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
fn percentage_singular_commands_emit_no_pixels_against_empty_and_solid_backgrounds() {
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
