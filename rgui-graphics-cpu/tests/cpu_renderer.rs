use rgui_graphics_core::{
    Clip, Color, DisplayList, Rect, RenderBackend, RenderError, RenderTarget,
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
