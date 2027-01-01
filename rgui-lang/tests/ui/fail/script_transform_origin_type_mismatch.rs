use rgui_lang::{Point, Style};

fn main() {
    let mut state = Style::default();
    rgui_lang::script! {
        state.transform_origin = Some(Point::new(1.0, 2.0));
    }
}
