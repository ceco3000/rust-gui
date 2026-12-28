use rgui_component_button::{ButtonEvent, ButtonState};
use rgui_graphics_core::{Color, DisplayList, RenderTarget};
use rgui_lang::{build_display_list, script, style, view, StyleSheet, ViewNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CounterCardState {
    pub button: ButtonState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterCardEvent {
    pub button: ButtonEvent,
}

pub fn update(state: &mut CounterCardState, event: CounterCardEvent) {
    script! {
        rgui_component_button::update(&mut state.button, event.button);
    }
}

fn card_styles() -> StyleSheet {
    style! { "
        .rgui-counter-card {
            display: flex;
            flex-direction: column;
            width: 320px;
            height: 200px;
            padding: 16px;
            background-color: #0f172a;
        }
        .rgui-panel {
            width: 288px;
            height: 168px;
        }
        .rgui-counter-value {
            width: 256px;
            height: 24px;
            background-color: #e5e7eb;
            border-radius: 4px;
        }
    " }
}

#[must_use]
pub fn styles() -> StyleSheet {
    StyleSheet::merge([
        rgui_component_panel::styles(),
        rgui_component_button::styles(),
        card_styles(),
    ])
}

#[must_use]
pub fn view(state: &CounterCardState) -> ViewNode<CounterCardEvent> {
    let value_label = format!("Count: {}", state.button.count);
    let button_class = if state.button.count == 0 {
        "rgui-button"
    } else {
        "rgui-button rgui-button-active"
    };
    let button = rgui_component_button::view(
        value_label.clone(),
        button_class,
        CounterCardEvent {
            button: ButtonEvent::Activate,
        },
    );
    let value = view! { <Label class="rgui-counter-value" label={value_label} /> };
    let panel = rgui_component_panel::view(vec![value, button]);
    view! { <Column class="rgui-counter-card">{panel}</Column> }
}

#[must_use]
pub fn display_list(state: &CounterCardState, target: RenderTarget) -> DisplayList {
    let mut list = build_display_list(&view(state), &styles(), target);
    list.set_clear(Color::rgb(15, 23, 42));
    list
}
