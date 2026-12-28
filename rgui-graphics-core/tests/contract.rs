use rgui_graphics_core::{
    Color, DisplayList, Frame, Rect, RenderBackend, RenderError, RenderTarget, Size,
};

#[test]
fn display_list_records_target_clear_and_commands() {
    let target = RenderTarget::new(16, 12);
    let mut list = DisplayList::new(target, Color::TRANSPARENT);
    list.fill_rect(
        Rect::new(1.0, 2.0, 4.0, 3.0),
        Color::rgba(255, 0, 0, 255),
        2.0,
        None,
    );
    assert_eq!(list.target, target);
    assert_eq!(list.clear, Color::TRANSPARENT);
    assert_eq!(list.commands.len(), 1);
}

#[test]
fn display_list_can_replace_clear_color() {
    let mut list = DisplayList::new(RenderTarget::new(2, 2), Color::TRANSPARENT);
    list.set_clear(Color::rgb(1, 2, 3));
    assert_eq!(list.clear, Color::rgb(1, 2, 3));
}

#[test]
fn rect_reports_edges_and_intersection() {
    let rect = Rect::new(4.0, 5.0, 10.0, 20.0);
    assert_eq!(rect.right(), 14.0);
    assert_eq!(rect.bottom(), 25.0);
    assert!(rect.intersects(Rect::new(0.0, 0.0, 5.0, 6.0)));
    assert!(!rect.intersects(Rect::new(14.0, 5.0, 2.0, 2.0)));
}

#[test]
fn frame_exposes_rgba8_pixels_and_bounds_checks() {
    let target = RenderTarget::new(2, 1);
    let frame = Frame::from_pixels(target, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
    assert_eq!(frame.pixel(0, 0), Some([1, 2, 3, 4]));
    assert_eq!(frame.pixel(1, 0), Some([5, 6, 7, 8]));
    assert_eq!(frame.pixel(2, 0), None);
    assert_eq!(Size::new(2, 1).pixel_count(), 2);
}

#[test]
fn gpu_unavailable_error_preserves_reason() {
    let error = RenderError::GpuUnavailable("no adapter".to_owned());
    assert!(error.to_string().contains("no adapter"));
}

#[test]
fn render_backend_is_object_safe() {
    struct Dummy;
    impl RenderBackend for Dummy {
        fn backend_name(&self) -> &'static str {
            "dummy"
        }
        fn render(&mut self, list: &DisplayList) -> Result<Frame, RenderError> {
            Frame::transparent(list.target)
        }
    }
    let backend: Box<dyn RenderBackend> = Box::new(Dummy);
    assert_eq!(backend.backend_name(), "dummy");
}
