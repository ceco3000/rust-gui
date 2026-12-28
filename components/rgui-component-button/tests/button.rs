use rgui_component_button::{styles, update, view, ButtonEvent, ButtonState};
use rgui_graphics_core::RenderTarget;
use rgui_lang::ViewNode;

#[test]
fn script_compiled_update_handles_activate_and_reset() {
    let mut state = ButtonState::default();
    update(&mut state, ButtonEvent::Activate);
    update(&mut state, ButtonEvent::Activate);
    assert_eq!(state.count, 2);
    update(&mut state, ButtonEvent::Reset);
    assert_eq!(state.count, 0);
}

#[test]
fn button_view_carries_class_label_and_message() {
    let node: ViewNode<ButtonEvent> = view("Increment", "rgui-button", ButtonEvent::Activate);
    assert_eq!(node.label.as_deref(), Some("Increment"));
    assert!(node.classes.iter().any(|class| class == "rgui-button"));
    assert_eq!(node.events[0].message, ButtonEvent::Activate);
    assert!(styles().rules().len() >= 2);
}

#[test]
fn render_produces_requested_target() {
    let list = rgui_component_button::render(
        "Increment",
        "rgui-button",
        ButtonEvent::Activate,
        RenderTarget::new(180, 44),
    );
    assert_eq!(list.target, RenderTarget::new(180, 44));
}
