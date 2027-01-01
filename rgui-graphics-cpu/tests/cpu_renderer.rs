use rgui_graphics_core::{
    Affine2D, Clip, Color, ConvexPolygon, DisplayList, Point, Rect, RenderBackend, RenderError,
    RenderTarget,
};
use rgui_graphics_cpu::CpuRenderer;

#[test]
fn clear_and_opaque_fill_are_deterministic() {
    let target = RenderTarget::new(4, 4);
    let mut list = DisplayList::new(target, Color::rgb(10, 20, 30));
    list.fill_rect(
        Rect::new(1.0, 1.0, 2.0, 2.0),
        Color::rgb(200, 100, 50),
        0.0,
        None,
    );
    let mut renderer = CpuRenderer::new();
    let first = renderer.render(&list).unwrap();
    let second = renderer.render(&list).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.pixel(0, 0), Some([10, 20, 30, 255]));
    assert_eq!(first.pixel(1, 1), Some([200, 100, 50, 255]));
}

#[test]
fn clip_limits_fill_to_intersection() {
    let target = RenderTarget::new(4, 4);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(0.0, 0.0, 4.0, 4.0),
        Color::rgb(255, 0, 0),
        0.0,
        Some(Clip::new(Rect::new(1.0, 1.0, 2.0, 2.0))),
    );
    let clip = list
        .commands
        .iter()
        .find_map(|command| match command {
            rgui_graphics_core::DrawCommand::FillRect(fill) => fill.clip.as_ref(),
            rgui_graphics_core::DrawCommand::StrokeRect(_) => None,
        })
        .expect("clip command must retain exact clip");
    assert_eq!(clip.rect, Rect::new(1.0, 1.0, 2.0, 2.0));
    assert_eq!(
        clip.polygon,
        ConvexPolygon::from_rect(Rect::new(1.0, 1.0, 2.0, 2.0))
    );
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(1, 1), Some([255, 0, 0, 255]));
    assert_eq!(frame.pixel(3, 3), Some([0, 0, 0, 0]));
}

#[test]
fn source_over_blending_writes_premultiplied_rgba8() {
    let target = RenderTarget::new(1, 1);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(0.0, 0.0, 1.0, 1.0),
        Color::rgba(255, 0, 0, 128),
        0.0,
        None,
    );
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([128, 0, 0, 128]));
}

#[test]
fn rounded_corner_clears_corner_pixel_and_keeps_center() {
    let target = RenderTarget::new(10, 10);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Color::rgb(0, 255, 0),
        5.0,
        None,
    );
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(5, 5), Some([0, 255, 0, 255]));
}

#[test]
fn stroke_draws_border_not_center() {
    let target = RenderTarget::new(6, 6);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.stroke_rect(
        Rect::new(0.0, 0.0, 6.0, 6.0),
        Color::rgb(0, 0, 255),
        1.0,
        0.0,
        None,
    );
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(&list).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 255, 255]));
    assert_eq!(frame.pixel(3, 3), Some([0, 0, 0, 0]));
}

#[test]
fn zero_sized_target_is_explicit_invalid_display_list_error() {
    let list = DisplayList::new(RenderTarget::new(0, 10), Color::TRANSPARENT);
    let mut renderer = CpuRenderer::new();
    let error = renderer.render(&list).unwrap_err();
    assert!(matches!(error, RenderError::InvalidDisplayList(_)));
}

#[test]
fn rotated_fill_shades_only_the_transformed_polygon_not_aabb_corners() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let rect = Rect::new(0.0, 0.0, 20.0, 20.0);
    let affine = Affine2D::translation(10.0, 10.0)
        .after(Affine2D::rotation_degrees(45.0))
        .after(Affine2D::translation(-10.0, -10.0));
    list.fill_rect_with_affine(rect, Color::rgb(0, 255, 0), 0.0, None, affine);
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(10, 10), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(0, 0), Some([0, 0, 0, 0]));
}

#[test]
fn exact_convex_clip_rejects_aabb_corner_inside_scissor_bounds() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let polygon = ConvexPolygon::from_rect(Rect::new(8.0, 8.0, 16.0, 16.0)).transformed(
        Affine2D::translation(16.0, 16.0)
            .after(Affine2D::rotation_degrees(45.0))
            .after(Affine2D::translation(-16.0, -16.0)),
    );
    assert!(polygon.bounds().contains(Point::new(5.5, 5.5)));
    assert!(!polygon.contains(Point::new(5.5, 5.5)));
    let clip = Clip::from_polygon(polygon.bounds(), polygon);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 32.0),
        Color::rgb(0, 255, 0),
        0.0,
        Some(clip),
        Affine2D::IDENTITY,
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(16, 16), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(5, 5), Some([0, 0, 0, 0]));
}

#[test]
fn undersized_clip_rect_is_expanded_to_polygon_bounds() {
    let target = RenderTarget::new(32, 32);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    let polygon = ConvexPolygon::from_rect(Rect::new(4.0, 4.0, 24.0, 24.0));
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 32.0, 32.0),
        Color::rgb(0, 255, 0),
        0.0,
        Some(Clip::from_polygon(
            Rect::new(0.0, 0.0, 1.0, 1.0),
            polygon.clone(),
        )),
        Affine2D::IDENTITY,
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(16, 16), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(2, 2), Some([0, 0, 0, 0]));
}

#[test]
fn non_uniform_and_negative_scales_follow_local_rect_and_inverse_mapping() {
    let mut list = DisplayList::new(RenderTarget::new(40, 40), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Color::rgb(0, 255, 0),
        0.0,
        None,
        Affine2D::scaling(2.0, 3.0),
    );
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
        Affine2D::translation(36.0, 0.0).after(Affine2D::scaling(-2.0, 2.0)),
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(10, 10), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(10, 27), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(14, 10), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(21, 10), Some([255, 0, 0, 255]));
    assert_eq!(frame.pixel(24, 10), Some([255, 0, 0, 255]));
    assert_eq!(frame.pixel(10, 35), Some([0, 0, 0, 0]));
    assert_eq!(frame.pixel(38, 10), Some([0, 0, 0, 0]));
}

#[test]
fn local_radius_and_stroke_width_deform_with_affine_instead_of_staying_screen_constant() {
    let mut fill_list = DisplayList::new(RenderTarget::new(40, 40), Color::TRANSPARENT);
    fill_list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Color::rgb(0, 255, 0),
        2.0,
        None,
        Affine2D::scaling(4.0, 4.0),
    );
    let fill_frame = CpuRenderer::new().render(&fill_list).unwrap();
    assert_eq!(fill_frame.pixel(7, 7), Some([0, 255, 0, 255]));
    assert_eq!(fill_frame.pixel(0, 0), Some([0, 0, 0, 0]));

    let mut stroke_list = DisplayList::new(RenderTarget::new(40, 40), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Color::rgb(0, 0, 255),
        2.0,
        0.0,
        None,
        Affine2D::scaling(4.0, 4.0),
    );
    let stroke_frame = CpuRenderer::new().render(&stroke_list).unwrap();
    assert_eq!(stroke_frame.pixel(5, 20), Some([0, 0, 255, 255]));
    assert_eq!(stroke_frame.pixel(10, 20), Some([0, 0, 0, 0]));
    assert_eq!(stroke_frame.pixel(20, 20), Some([0, 0, 0, 0]));
}

#[test]
fn singular_affine_is_skipped_without_panicking_or_drawing() {
    let mut list = DisplayList::new(RenderTarget::new(16, 16), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 16.0, 16.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
        Affine2D::scaling(0.0, 1.0),
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert!(frame.rgba8.iter().all(|channel| *channel == 0));
}

#[test]
fn non_finite_rect_origin_is_skipped_without_drawing() {
    let mut list = DisplayList::new(RenderTarget::new(8, 8), Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(f32::NAN, 0.0, 8.0, 8.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
    );
    list.stroke_rect(
        Rect::new(f32::NAN, 0.0, 8.0, 8.0),
        Color::rgb(0, 255, 0),
        1.0,
        0.0,
        None,
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert!(frame.rgba8.iter().all(|channel| *channel == 0));
}

#[test]
fn cpu_skew_draws_parallelogram_and_skips_conservative_aabb_corner() {
    let mut list = DisplayList::new(RenderTarget::new(48, 40), Color::TRANSPARENT);
    let affine = Affine2D::translation(4.0, 4.0).after(Affine2D::skew_degrees(45.0, 0.0));
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 20.0, 20.0),
        Color::rgb(0, 255, 0),
        0.0,
        None,
        affine,
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert_eq!(frame.pixel(24, 14), Some([0, 255, 0, 255]));
    assert_eq!(frame.pixel(5, 6), Some([0, 0, 0, 0]));
}

#[test]
fn cpu_skew_deforms_local_radius_and_stroke_with_affine() {
    let mut fill_list = DisplayList::new(RenderTarget::new(48, 40), Color::TRANSPARENT);
    let affine = Affine2D::translation(4.0, 4.0).after(Affine2D::skew_degrees(45.0, 0.0));
    fill_list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 20.0, 20.0),
        Color::rgb(0, 255, 0),
        6.0,
        None,
        affine,
    );
    let fill_frame = CpuRenderer::new().render(&fill_list).unwrap();
    assert_eq!(fill_frame.pixel(24, 20), Some([0, 255, 0, 255]));
    assert_eq!(fill_frame.pixel(5, 4), Some([0, 0, 0, 0]));

    let mut stroke_list = DisplayList::new(RenderTarget::new(48, 40), Color::TRANSPARENT);
    stroke_list.stroke_rect_with_affine(
        Rect::new(0.0, 0.0, 20.0, 20.0),
        Color::rgb(0, 0, 255),
        4.0,
        0.0,
        None,
        affine,
    );
    let stroke_frame = CpuRenderer::new().render(&stroke_list).unwrap();
    assert_eq!(stroke_frame.pixel(16, 14), Some([0, 0, 255, 255]));
    assert_eq!(stroke_frame.pixel(24, 14), Some([0, 0, 0, 0]));
}

#[test]
fn cpu_singular_skew_is_skipped_without_panicking_or_drawing() {
    let mut list = DisplayList::new(RenderTarget::new(24, 24), Color::TRANSPARENT);
    list.fill_rect_with_affine(
        Rect::new(0.0, 0.0, 24.0, 24.0),
        Color::rgb(255, 0, 0),
        0.0,
        None,
        Affine2D::skew_degrees(45.0, 45.0),
    );
    let frame = CpuRenderer::new().render(&list).unwrap();
    assert!(frame.rgba8.iter().all(|channel| *channel == 0));
}
