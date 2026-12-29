use rgui_graphics_core::Point;
use rgui_runtime::{InputEvent, Key, Modifiers};

#[test]
fn input_events_are_debug_copy_and_partial_eq() {
    let event = InputEvent::KeyDown {
        key: Key::Tab,
        modifiers: Modifiers { shift: true },
    };
    let copied = event;

    assert_eq!(event, copied);
    assert_eq!(format!("{event:?}"), format!("{copied:?}"));
    assert_ne!(
        event,
        InputEvent::KeyDown {
            key: Key::Tab,
            modifiers: Modifiers { shift: false },
        }
    );
}

#[test]
fn input_events_cover_pointer_and_required_keys() {
    let position = Point::new(12.5, 24.0);
    assert_eq!(
        InputEvent::PointerMove { position },
        InputEvent::PointerMove {
            position: Point::new(12.5, 24.0)
        }
    );
    assert_eq!(
        InputEvent::PointerPress { position },
        InputEvent::PointerPress { position }
    );
    assert_eq!(
        InputEvent::PointerRelease { position },
        InputEvent::PointerRelease { position }
    );

    for key in [Key::Tab, Key::Enter, Key::Space] {
        let down = InputEvent::KeyDown {
            key,
            modifiers: Modifiers { shift: true },
        };
        let up = InputEvent::KeyUp {
            key,
            modifiers: Modifiers::default(),
        };
        assert_eq!(down, down);
        assert_eq!(up, up);
        assert_ne!(down, up);
    }
}
