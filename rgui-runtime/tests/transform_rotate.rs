mod support;

use rgui_graphics_core::Point;
use rgui_lang::{style, EventBinding, LayoutNode, LayoutTree, Tag, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, TestEvent, VIEWPORT};

fn button(id: &str, class: &str, message: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .id(id)
        .class_str(class)
        .event(EventBinding {
            name: "click",
            message,
        })
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

#[test]
fn rotated_clipped_button_hits_exact_polygon_focuses_bubbles_replays_and_ignores_invalid_inputs() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 80px; height: 80px; overflow: clip; }
        .button { position: absolute; left: 40px; top: 20px; width: 60px; height: 20px; transform-origin: 30px 10px; transform: rotate(45deg); }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Row)
                .id("clip")
                .class_str("clip")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(button("button", "button", TestEvent::Target)),
        );
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let button = node_by_id(runtime.layout(), "button");
    let button_id = button.id;
    let local_center = Point::new(
        button.local_border_box.x + button.local_border_box.width * 0.5,
        button.local_border_box.y + button.local_border_box.height * 0.5,
    );
    let center = button.local_to_final.map_point(local_center).unwrap();
    assert!(button.clip_polygon.contains(center));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));

    let inside_border_outside_clip = button
        .local_to_final
        .map_point(Point::new(58.0, 10.0))
        .unwrap();
    assert!(button.border_polygon.contains(inside_border_outside_clip));
    assert!(!button.clip_polygon.contains(inside_border_outside_clip));
    assert_ne!(
        runtime.layout().hit_test(inside_border_outside_clip),
        Some(button_id)
    );
    let aabb_corner = Point::new(button.border_box.x + 0.5, button.border_box.y + 0.5);
    assert!(!button.border_polygon.contains(aabb_corner));
    assert_ne!(runtime.layout().hit_test(aabb_corner), Some(button_id));

    let before_layout = runtime.layout().clone();
    let before_focus = runtime.focused_node();
    for point in invalid_points() {
        assert!(runtime
            .dispatch(InputEvent::PointerMove { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::PointerPress { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::PointerRelease { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::Wheel {
                position: point,
                delta: Point::new(0.0, 10.0),
            })
            .is_empty());
    }
    assert_eq!(runtime.layout(), &before_layout);
    assert_eq!(runtime.focused_node(), before_focus);

    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(center.x, center.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert!(runtime.dispatch(release(center.x, center.y)).is_empty());

    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));
    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(center.x, center.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
}

#[test]
fn singular_and_zero_scale_buttons_are_not_hit_focusable_or_emitting_events() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .singular { position: absolute; left: 20px; top: 20px; width: 40px; height: 20px; transform: scale(0, 1); }
        .zero { position: absolute; left: 90px; top: 20px; width: 40px; height: 20px; transform: scale(0); }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .extend_child(button("singular", "singular", TestEvent::Target))
        .extend_child(button("zero", "zero", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
    let singular = node_by_id(runtime.layout(), "singular");
    let zero = node_by_id(runtime.layout(), "zero");
    let singular_id = singular.id;
    let zero_id = zero.id;
    assert!(!singular.visible);
    assert!(!zero.visible);
    assert_ne!(
        runtime.layout().hit_test(Point::new(40.0, 30.0)),
        Some(singular_id)
    );
    assert_ne!(
        runtime.layout().hit_test(Point::new(110.0, 30.0)),
        Some(zero_id)
    );
    assert!(runtime.dispatch(press(40.0, 30.0)).is_empty());
    let singular_messages = runtime.dispatch(release(40.0, 30.0));
    assert!(!singular_messages.contains(&TestEvent::Target));
    assert_ne!(runtime.focused_node(), Some(singular_id));
    assert!(runtime.dispatch(press(110.0, 30.0)).is_empty());
    let zero_messages = runtime.dispatch(release(110.0, 30.0));
    assert!(!zero_messages.contains(&TestEvent::Other));
    assert_ne!(runtime.focused_node(), Some(zero_id));
}
