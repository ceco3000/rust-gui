struct ButtonState {
    count: u32,
}

#[derive(Clone, Copy)]
enum ButtonEvent {
    Activate,
    Reset,
}

mod rgui_component_button {
    use super::{ButtonEvent, ButtonState};

    pub fn update(state: &mut ButtonState, event: ButtonEvent) {
        match event {
            ButtonEvent::Activate => state.count += 1,
            ButtonEvent::Reset => state.count = 0,
        }
    }
}

struct CounterCardState {
    button: ButtonState,
}

struct CounterCardEvent {
    button: ButtonEvent,
}

fn main() {
    let mut state = CounterCardState {
        button: ButtonState { count: 0 },
    };
    let event = CounterCardEvent {
        button: ButtonEvent::Activate,
    };
    rgui_lang::script! {
        if (state.button.count < 10) {
            rgui_component_button::update(&mut state.button, event.button);
            state.button.count += 1;
        } else {
            state.button.count = 0;
        }
    }
    let _ = state.button.count;
}
