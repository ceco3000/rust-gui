use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::{display_list, update, CounterCardEvent, CounterCardState};
use rgui_graphics_core::{Color, ConvexPolygon, DrawCommand, Rect, RenderTarget};

fn has_fill(list: &rgui_graphics_core::DisplayList, rect: Rect, color: Color) -> bool {
    list.commands.iter().any(|command| {
        matches!(command, DrawCommand::FillRect(fill) if fill.color == color
            && ConvexPolygon::from_rect(fill.rect).transformed(fill.affine).bounds() == rect)
    })
}

#[test]
fn initial_display_list_places_label_and_blue_button() {
    let state = CounterCardState::default();
    let list = display_list(&state, RenderTarget::new(320, 200));
    assert_eq!(list.target, RenderTarget::new(320, 200));
    assert!(has_fill(
        &list,
        Rect::new(16.0, 16.0, 288.0, 168.0),
        Color::rgb(17, 24, 39)
    ));
    assert!(has_fill(
        &list,
        Rect::new(32.0, 32.0, 256.0, 24.0),
        Color::rgb(229, 231, 235)
    ));
    assert!(has_fill(
        &list,
        Rect::new(32.0, 68.0, 180.0, 44.0),
        Color::rgb(37, 99, 235)
    ));
}

#[test]
fn script_update_changes_visible_button_color_after_activate() {
    let mut state = CounterCardState::default();
    update(
        &mut state,
        CounterCardEvent {
            button: ButtonEvent::Activate,
        },
    );
    assert_eq!(state.button.count, 1);
    let list = display_list(&state, RenderTarget::new(320, 200));
    assert!(has_fill(
        &list,
        Rect::new(32.0, 68.0, 180.0, 44.0),
        Color::rgb(22, 163, 74)
    ));
    assert!(!has_fill(
        &list,
        Rect::new(32.0, 68.0, 180.0, 44.0),
        Color::rgb(37, 99, 235)
    ));
}

#[test]
fn reset_restores_initial_button_color() {
    let mut state = CounterCardState::default();
    update(
        &mut state,
        CounterCardEvent {
            button: ButtonEvent::Activate,
        },
    );
    update(
        &mut state,
        CounterCardEvent {
            button: ButtonEvent::Reset,
        },
    );
    assert_eq!(state.button.count, 0);
    let list = display_list(&state, RenderTarget::new(320, 200));
    assert!(has_fill(
        &list,
        Rect::new(32.0, 68.0, 180.0, 44.0),
        Color::rgb(37, 99, 235)
    ));
}
