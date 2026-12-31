use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::{Color, ConvexPolygon, DisplayList, DrawCommand, Rect};
use rgui_lang::Tag;
use rgui_runtime::{InputEvent, Key, Modifiers};
use rgui_vertical_slice::VerticalSliceSession;

fn tab(shift: bool) -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Tab,
        modifiers: Modifiers { shift },
    }
}

fn key_down(key: Key) -> InputEvent {
    InputEvent::KeyDown {
        key,
        modifiers: Modifiers::default(),
    }
}

fn key_up(key: Key) -> InputEvent {
    InputEvent::KeyUp {
        key,
        modifiers: Modifiers::default(),
    }
}

fn find_button(
    session: &VerticalSliceSession,
) -> (rgui_lang::LayoutNodeId, Rect, rgui_graphics_core::Point) {
    let node = session
        .layout()
        .nodes()
        .iter()
        .find(|node| node.visible && node.tag == Tag::Button)
        .expect("vertical slice must contain a visible Button");
    let center = rgui_graphics_core::Point::new(
        node.border_box.x + node.border_box.width / 2.0,
        node.border_box.y + node.border_box.height / 2.0,
    );
    (node.id, node.border_box, center)
}

fn has_fill(list: &DisplayList, rect: Rect, color: Color) -> bool {
    list.commands.iter().any(|command| {
        matches!(command, DrawCommand::FillRect(fill) if fill.color == color
            && ConvexPolygon::from_rect(fill.rect).transformed(fill.affine).bounds() == rect)
    })
}

#[test]
fn pointer_click_on_real_button_geometry_updates_state_focus_and_display_list() {
    let mut session = VerticalSliceSession::new();
    let (_, button_box, center) = find_button(&session);
    assert_eq!(session.state().button.count, 0);
    assert_eq!(session.focused_node(), None);
    assert!(has_fill(
        &session.display_list(),
        button_box,
        Color::rgb(37, 99, 235)
    ));

    let press_event = InputEvent::PointerPress { position: center };
    let release_event = InputEvent::PointerRelease { position: center };
    assert!(session.handle_input(press_event).is_empty());
    assert_eq!(
        session.handle_input(release_event),
        vec![CounterCardEvent {
            button: ButtonEvent::Activate
        }]
    );

    assert_eq!(session.state().button.count, 1);
    assert!(has_fill(
        &session.display_list(),
        button_box,
        Color::rgb(22, 163, 74)
    ));
    let focus = session
        .focused_node()
        .expect("clicked button must be focused");
    let node = session.layout().node(focus).unwrap();
    assert!(node.visible);
    assert_eq!(node.tag, Tag::Button);
    assert_eq!(node.source_path, vec![0, 1]);
}

#[test]
fn keyboard_tab_enter_and_space_drive_session_and_preserve_focus_after_sync() {
    let mut session = VerticalSliceSession::default();
    let (button_id, _, _) = find_button(&session);

    assert!(session.handle_input(tab(false)).is_empty());
    assert_eq!(session.focused_node(), Some(button_id));

    assert_eq!(
        session.handle_input(key_down(Key::Enter)),
        vec![CounterCardEvent {
            button: ButtonEvent::Activate
        }]
    );
    assert_eq!(session.state().button.count, 1);
    let focus_after_enter = session.focused_node().unwrap();
    let node = session.layout().node(focus_after_enter).unwrap();
    assert!(node.visible);
    assert_eq!(node.tag, Tag::Button);

    assert!(session.handle_input(key_up(Key::Enter)).is_empty());
    assert_eq!(session.state().button.count, 1);

    let shifted_space = InputEvent::KeyDown {
        key: Key::Space,
        modifiers: Modifiers { shift: true },
    };
    assert_eq!(
        session.handle_input(shifted_space),
        vec![CounterCardEvent {
            button: ButtonEvent::Activate
        }]
    );
    assert_eq!(session.state().button.count, 2);
    assert!(session.handle_input(key_up(Key::Space)).is_empty());
    assert_eq!(session.state().button.count, 2);

    assert!(session.handle_input(tab(true)).is_empty());
    assert!(session.handle_input(tab(false)).is_empty());
    let single_focus = session.focused_node().unwrap();
    assert!(session.layout().node(single_focus).unwrap().visible);
}

#[test]
fn invalid_and_missed_pointer_input_does_not_change_session_state() {
    let mut session = VerticalSliceSession::new();
    let nan_press = InputEvent::PointerPress {
        position: rgui_graphics_core::Point::new(f32::NAN, 90.0),
    };
    let outside_press = InputEvent::PointerPress {
        position: rgui_graphics_core::Point::new(400.0, 300.0),
    };
    let outside_release = InputEvent::PointerRelease {
        position: rgui_graphics_core::Point::new(400.0, 300.0),
    };

    assert!(session.handle_input(nan_press).is_empty());
    assert!(session.handle_input(outside_press).is_empty());
    assert!(session.handle_input(outside_release).is_empty());
    assert_eq!(session.state().button.count, 0);
    assert_eq!(session.focused_node(), None);
}
