fn consumes(_value: rgui_graphics_core::Clip) {}

fn main() {
    let clip = rgui_graphics_core::Clip::new(rgui_graphics_core::Rect::new(
        0.0, 0.0, 10.0, 10.0,
    ));
    consumes(clip.clone());
    consumes(clip);
    consumes(clip);
}
