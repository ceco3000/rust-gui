use rgui_lang::{Length, Style, TransformOrigin};

struct State {
    origin: TransformOrigin,
    style: Style,
}

fn main() {
    let mut state = State {
        origin: TransformOrigin {
            x: Length::Px(8.0),
            y: Length::Px(8.0),
        },
        style: Style::default(),
    };
    rgui_lang::script! {
        state.style.transform_origin = Some(state.origin);
        state.origin.x = Length::Percent(25.0);
        state.origin.y = Length::Px(9.0);
        state.style.transform_origin = Some(state.origin);
    }
    assert_eq!(state.style.transform_origin, Some(state.origin));
    assert_eq!(state.origin.x, Length::Percent(25.0));
    assert_eq!(state.origin.y, Length::Px(9.0));
}
