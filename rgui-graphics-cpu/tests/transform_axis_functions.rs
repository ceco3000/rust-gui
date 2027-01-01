use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, DrawCommand, FillRect, Frame, Point, Rect,
    RenderBackend, RenderTarget, StrokeRect,
};
use rgui_graphics_cpu::CpuRenderer;

#[derive(Debug, Clone, Copy)]
enum AxisTransform {
    TranslateX(f32),
    TranslateY(f32),
    ScaleX(f32),
    ScaleY(f32),
    Translate(f32, f32),
    Scale(f32, f32),
    Rotate(f32),
    Skew(f32, f32),
}

impl AxisTransform {
    fn affine(self) -> Affine2D {
        match self {
            Self::TranslateX(x) => Affine2D::translation(x, 0.0),
            Self::TranslateY(y) => Affine2D::translation(0.0, y),
            Self::ScaleX(x) => Affine2D::scaling(x, 1.0),
            Self::ScaleY(y) => Affine2D::scaling(1.0, y),
            Self::Translate(x, y) => Affine2D::translation(x, y),
            Self::Scale(x, y) => Affine2D::scaling(x, y),
            Self::Rotate(degrees) => Affine2D::rotation_degrees(degrees),
            Self::Skew(x_degrees, y_degrees) => Affine2D::skew_degrees(x_degrees, y_degrees),
        }
    }
}

fn final_affine(functions: &[AxisTransform]) -> Affine2D {
    functions
        .iter()
        .fold(Affine2D::IDENTITY, |accumulator, function| {
            accumulator.after(function.affine())
        })
}

fn with_origin(transform: Affine2D, origin: Point) -> Affine2D {
    Affine2D::translation(origin.x, origin.y)
        .after(transform)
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

#[test]
fn axis_functions_keep_local_fields_and_render_around_transform_origin() {
    let cases = [
        ("translateX", AxisTransform::TranslateX(14.0)),
        ("translateY", AxisTransform::TranslateY(-8.0)),
        ("scaleX", AxisTransform::ScaleX(2.0)),
        ("scaleY", AxisTransform::ScaleY(0.5)),
    ];
    let rect = Rect::new(12.0, 9.0, 24.0, 18.0);
    let origin = Point::new(24.0, 18.0);
    let target = RenderTarget::new(96, 72);

    for (name, transform) in cases {
        let affine = with_origin(transform.affine(), origin);
        let mut list = DisplayList::new(target, Color::TRANSPARENT);
        list.fill_rect_with_affine(rect, Color::rgb(255, 0, 0), 4.0, None, affine);
        list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 4.0, None, affine);

        let fill = fill_for_color(&list, Color::rgb(255, 0, 0));
        assert_eq!(fill.rect, rect, "{name} fill rect");
        assert_eq!(fill.corner_radius, 4.0, "{name} fill radius");
        assert_eq!(fill.affine, affine, "{name} fill affine");
        assert_eq!(fill.clip, None, "{name} fill clip");
        let stroke = stroke_for_color(&list, Color::rgb(0, 0, 255));
        assert_eq!(stroke.rect, rect, "{name} stroke rect");
        assert_eq!(stroke.stroke_width, 2.0, "{name} stroke width");
        assert_eq!(stroke.corner_radius, 4.0, "{name} stroke radius");
        assert_eq!(stroke.affine, affine, "{name} stroke affine");
        assert_eq!(stroke.clip, None, "{name} stroke clip");

        let center = affine
            .map_point(origin)
            .expect("axis transform must map the local center");
        let frame = render_cpu(&list);
        assert_eq!(
            frame.pixel(center.x.floor() as u32, center.y.floor() as u32),
            Some([255, 0, 0, 255]),
            "{name} mapped center"
        );
        assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]), "{name} outside");
    }
}

#[test]
fn mixed_axis_function_list_is_ordered_and_matches_explicit_equivalents() {
    let forward = final_affine(&[
        AxisTransform::TranslateX(18.0),
        AxisTransform::TranslateY(12.0),
        AxisTransform::ScaleX(1.25),
        AxisTransform::ScaleY(0.8),
        AxisTransform::Rotate(18.0),
        AxisTransform::Skew(-12.0, 0.0),
    ]);
    let explicit = final_affine(&[
        AxisTransform::Translate(18.0, 0.0),
        AxisTransform::Translate(0.0, 12.0),
        AxisTransform::Scale(1.25, 1.0),
        AxisTransform::Scale(1.0, 0.8),
        AxisTransform::Rotate(18.0),
        AxisTransform::Skew(-12.0, 0.0),
    ]);
    let reverse = final_affine(&[
        AxisTransform::Skew(-12.0, 0.0),
        AxisTransform::Rotate(18.0),
        AxisTransform::ScaleY(0.8),
        AxisTransform::ScaleX(1.25),
        AxisTransform::TranslateY(12.0),
        AxisTransform::TranslateX(18.0),
    ]);
    assert_eq!(forward, explicit);
    assert_ne!(forward, reverse);

    let origin = Point::new(12.0, 8.0);
    let affine = with_origin(forward, origin);
    let rect = Rect::new(20.0, 20.0, 24.0, 16.0);
    let mut list = DisplayList::new(RenderTarget::new(160, 120), Color::TRANSPARENT);
    list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 3.0, None, affine);
    let fill = fill_for_color(&list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.corner_radius, 3.0);
    assert_eq!(fill.affine, affine);
    let center = affine
        .map_point(Point::new(32.0, 28.0))
        .expect("axis list maps local center");
    assert!(center.x.is_finite() && center.y.is_finite());
    let inverse = affine
        .inverse()
        .expect("mixed axis list remains invertible");
    let local_center = inverse
        .map_point(center)
        .expect("inverse maps local center");
    assert!((local_center.x - 32.0).abs() <= 1e-4);
    assert!((local_center.y - 28.0).abs() <= 1e-4);
    let frame = render_cpu(&list);
    assert_eq!(
        frame.pixel(center.x.floor() as u32, center.y.floor() as u32),
        Some([0, 255, 0, 255])
    );
}

#[test]
fn axis_function_ancestor_clip_uses_exact_polygons_not_aabb_corners() {
    let child = with_origin(
        final_affine(&[
            AxisTransform::TranslateX(34.0),
            AxisTransform::TranslateY(26.0),
            AxisTransform::ScaleX(1.35),
            AxisTransform::ScaleY(0.9),
            AxisTransform::Rotate(22.0),
            AxisTransform::Skew(-12.0, 0.0),
        ]),
        Point::new(12.0, 12.0),
    );
    let ancestor = with_origin(
        final_affine(&[
            AxisTransform::TranslateX(34.0),
            AxisTransform::TranslateY(26.0),
            AxisTransform::ScaleX(0.75),
            AxisTransform::ScaleY(0.8),
            AxisTransform::Rotate(22.0),
        ]),
        Point::new(12.0, 12.0),
    );
    let target = RenderTarget::new(128, 96);
    let rect = Rect::new(0.0, 0.0, 24.0, 24.0);
    let shape = ConvexPolygon::from_rect(rect).transformed(child);
    assert_ne!(shape, ConvexPolygon::from_rect(shape.bounds()));

    let mut unclipped = DisplayList::new(target, Color::TRANSPARENT);
    unclipped.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, child);
    let inside_shape = find_pixel(128, 96, |point| shape.contains(point));
    let aabb_corner = find_pixel(128, 96, |point| {
        shape.bounds().contains(point) && !shape.contains(point)
    });
    let frame = render_cpu(&unclipped);
    assert_eq!(
        frame.pixel(inside_shape.0, inside_shape.1),
        Some([0, 255, 0, 255])
    );
    assert_eq!(
        frame.pixel(aabb_corner.0, aabb_corner.1),
        Some([0, 0, 0, 0])
    );

    let clip_polygon =
        ConvexPolygon::from_rect(Rect::new(4.0, 4.0, 16.0, 16.0)).transformed(ancestor);
    let clip = Clip::from_polygon(clip_polygon.bounds(), clip_polygon.clone());
    let mut clipped = DisplayList::new(target, Color::TRANSPARENT);
    clipped.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, Some(clip.clone()), child);
    let fill = fill_for_color(&clipped, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, child);
    assert_eq!(fill.clip, Some(clip.clone()));
    let inside_clip = find_pixel(128, 96, |point| {
        shape.contains(point) && clip_polygon.contains(point)
    });
    let outside_clip = find_pixel(128, 96, |point| {
        shape.contains(point)
            && clip_polygon.bounds().contains(point)
            && !clip_polygon.contains(point)
    });
    let clipped_frame = render_cpu(&clipped);
    assert_eq!(
        clipped_frame.pixel(inside_clip.0, inside_clip.1),
        Some([0, 255, 0, 255])
    );
    assert_eq!(
        clipped_frame.pixel(outside_clip.0, outside_clip.1),
        Some([0, 0, 0, 0])
    );
}

#[test]
fn axis_function_list_preserves_local_corner_radius_and_stroke_width() {
    let affine = final_affine(&[
        AxisTransform::TranslateX(4.0),
        AxisTransform::TranslateY(4.0),
        AxisTransform::ScaleX(4.0),
        AxisTransform::ScaleY(2.0),
    ]);
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
    let target = RenderTarget::new(56, 32);

    let mut fill_list = DisplayList::new(target, Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 3.0, None, affine);
    let fill = fill_for_color(&fill_list, Color::rgb(0, 255, 0));
    assert_eq!(fill.rect, rect);
    assert_eq!(fill.affine, affine);
    assert_eq!(fill.corner_radius, 3.0);
    let fill_frame = render_cpu(&fill_list);
    assert_eq!(fill_frame.pixel(24, 14), Some([0, 255, 0, 255]));
    assert_eq!(fill_frame.pixel(4, 4), Some([0, 0, 0, 0]));

    let mut stroke_list = DisplayList::new(target, Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(rect, Color::rgb(0, 0, 255), 2.0, 3.0, None, affine);
    let stroke = stroke_for_color(&stroke_list, Color::rgb(0, 0, 255));
    assert_eq!(stroke.rect, rect);
    assert_eq!(stroke.affine, affine);
    assert_eq!(stroke.stroke_width, 2.0);
    assert_eq!(stroke.corner_radius, 3.0);
    let stroke_frame = render_cpu(&stroke_list);
    assert_eq!(stroke_frame.pixel(8, 14), Some([0, 0, 255, 255]));
    assert_eq!(stroke_frame.pixel(24, 14), Some([0, 0, 0, 0]));
    assert_eq!(stroke_frame.pixel(4, 4), Some([0, 0, 0, 0]));
}

fn singular_display_list(clear: Color, paint: Color) -> DisplayList {
    let zero_matrix = Affine2D {
        a: 0.0,
        b: 0.0,
        c: 0.0,
        d: 0.0,
        tx: 0.0,
        ty: 0.0,
    };
    let affines = [
        final_affine(&[AxisTransform::ScaleX(0.0)]),
        final_affine(&[AxisTransform::ScaleY(0.0)]),
        final_affine(&[AxisTransform::TranslateX(10.0), AxisTransform::ScaleY(0.0)]),
        with_origin(
            final_affine(&[AxisTransform::ScaleX(0.0), AxisTransform::Rotate(30.0)]),
            Point::new(12.0, 8.0),
        ),
        final_affine(&[
            AxisTransform::ScaleX(1_000_000.0),
            AxisTransform::ScaleY(1_000_000.0),
        ])
        .after(zero_matrix),
    ];
    let mut list = DisplayList::new(RenderTarget::new(32, 32), clear);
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
fn singular_axis_function_combinations_emit_no_pixels() {
    let transparent = render_cpu(&singular_display_list(
        Color::TRANSPARENT,
        Color::rgb(255, 0, 0),
    ));
    assert!(transparent.rgba8.iter().all(|channel| *channel == 0));
    let baseline = render_cpu(&singular_display_list(
        Color::rgb(0, 0, 255),
        Color::rgb(255, 0, 0),
    ));
    assert!(baseline
        .rgba8
        .chunks_exact(4)
        .all(|pixel| pixel == [0, 0, 255, 255]));
}
