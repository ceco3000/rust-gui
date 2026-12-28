use rgui_graphics_core::{Color, DisplayList, RenderTarget};
use rgui_lang::{build_display_list, script, style, view, StyleSheet, ViewNode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ButtonState {
    pub count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonEvent {
    Activate,
    Reset,
}

pub fn update(state: &mut ButtonState, event: ButtonEvent) {
    script! {
        if event == ButtonEvent::Activate {
            state.count += 1;
        } else {
            state.count = 0;
        }
    }
}

#[must_use]
pub fn styles() -> StyleSheet {
    style! { "
        .rgui-button {
            display: flex;
            flex-direction: row;
            width: 180px;
            height: 44px;
            padding: 4px;
            background-color: #2563eb;
            border-radius: 8px;
        }
        .rgui-button-active { background-color: #16a34a; }
    " }
}

#[must_use]
pub fn view<M>(label: impl Into<String>, class: impl Into<String>, message: M) -> ViewNode<M> {
    let label = label.into();
    let class = class.into();
    view! {
        <Button class={class} label={label} on-click={message} />
    }
}

#[must_use]
pub fn render<M>(
    label: impl Into<String>,
    class: impl Into<String>,
    message: M,
    target: RenderTarget,
) -> DisplayList {
    let mut list = build_display_list(&view(label, class, message), &styles(), target);
    list.set_clear(Color::TRANSPARENT);
    list
}
