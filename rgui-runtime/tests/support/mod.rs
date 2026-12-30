#![allow(dead_code)]

use rgui_graphics_core::{Point, RenderTarget};
use rgui_lang::{style, EventBinding, StyleSheet, Tag, ViewNode};
use rgui_runtime::{InputEvent, Key, Modifiers};

pub const VIEWPORT: RenderTarget = RenderTarget::new(200, 120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestEvent {
    Target,
    TargetSecond,
    Parent,
    Root,
    Other,
    Container,
    ButtonA,
    ButtonB,
    ButtonC,
    OuterButton,
    InnerButton,
}

pub fn pointer_move(x: f32, y: f32) -> InputEvent {
    InputEvent::PointerMove {
        position: Point::new(x, y),
    }
}

pub fn press(x: f32, y: f32) -> InputEvent {
    InputEvent::PointerPress {
        position: Point::new(x, y),
    }
}

pub fn release(x: f32, y: f32) -> InputEvent {
    InputEvent::PointerRelease {
        position: Point::new(x, y),
    }
}

pub fn wheel(x: f32, y: f32, dx: f32, dy: f32) -> InputEvent {
    InputEvent::Wheel {
        position: Point::new(x, y),
        delta: Point::new(dx, dy),
    }
}

pub fn tab(shift: bool) -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Tab,
        modifiers: Modifiers { shift },
    }
}

pub fn tab_up(shift: bool) -> InputEvent {
    InputEvent::KeyUp {
        key: Key::Tab,
        modifiers: Modifiers { shift },
    }
}

pub fn enter_down() -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Enter,
        modifiers: Modifiers::default(),
    }
}

pub fn enter_up() -> InputEvent {
    InputEvent::KeyUp {
        key: Key::Enter,
        modifiers: Modifiers::default(),
    }
}

pub fn space_down(shift: bool) -> InputEvent {
    InputEvent::KeyDown {
        key: Key::Space,
        modifiers: Modifiers { shift },
    }
}

pub fn space_up(shift: bool) -> InputEvent {
    InputEvent::KeyUp {
        key: Key::Space,
        modifiers: Modifiers { shift },
    }
}

pub fn invalid_points() -> [Point; 4] {
    [
        Point::new(f32::NAN, 20.0),
        Point::new(20.0, f32::INFINITY),
        Point::new(f32::NEG_INFINITY, 20.0),
        Point::new(f32::NAN, f32::INFINITY),
    ]
}

pub fn pointer_styles() -> StyleSheet {
    style! { "
        .app { width: 200px; height: 120px; padding: 8px; }
        .shell { width: 100px; height: 80px; padding: 4px; }
        .target { width: 60px; height: 40px; border-radius: 4px; }
        .other { width: 60px; height: 40px; }
        .transparent { width: 40px; height: 30px; }
        .zero { width: 0px; height: 0px; }
        .spacer { width: 200px; height: 150px; }
    " }
}

pub fn pointer_view() -> ViewNode<TestEvent> {
    pointer_view_with_target_click(TestEvent::Target)
}

pub fn pointer_view_with_target_click(message: TestEvent) -> ViewNode<TestEvent> {
    let target = ViewNode::new(Tag::Button)
        .class_str("target")
        .event(EventBinding {
            name: "click",
            message,
        })
        .event(EventBinding {
            name: "focus",
            message: TestEvent::TargetSecond,
        })
        .event(EventBinding {
            name: "click",
            message: TestEvent::TargetSecond,
        });
    let shell = ViewNode::new(Tag::Panel)
        .class_str("shell")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        })
        .extend_child(target);
    let other = ViewNode::new(Tag::Panel)
        .class_str("other")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Other,
        });
    ViewNode::new(Tag::Column)
        .class_str("app")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(shell)
        .extend_child(other)
}

pub fn transparent_and_zero_view() -> ViewNode<TestEvent> {
    let transparent = ViewNode::new(Tag::Panel)
        .class_str("transparent")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Other,
        });
    let zero = ViewNode::new(Tag::Panel)
        .class_str("zero")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Target,
        });
    ViewNode::new(Tag::Column)
        .class_str("app")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        })
        .extend_child(transparent)
        .extend_child(zero)
}

pub fn offscreen_target_view() -> ViewNode<TestEvent> {
    let spacer = ViewNode::new(Tag::Panel).class_str("spacer");
    let target = ViewNode::new(Tag::Button)
        .class_str("target")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Target,
        });
    ViewNode::new(Tag::Column)
        .class_str("app")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(spacer)
        .extend_child(target)
}
