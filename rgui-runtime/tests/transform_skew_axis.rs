mod support;

use rgui_graphics_core::Point;
use rgui_lang::{style, EventBinding, LayoutNode, LayoutTree, Tag, ViewNode};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, TestEvent, VIEWPORT};

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn button(id: &str, class: &str, message: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .id(id)
        .class_str(class)
        .event(EventBinding {
            name: "click",
            message,
        })
}

#[test]
fn axis_skewed_clipped_button_hits_exact_geometry_focuses_bubbles_replays_and_ignores_invalid_inputs(
) {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .clip { position: absolute; left: 20px; top: 20px; width: 80px; height: 80px; overflow: clip; }
        .button { position: absolute; left: 40px; top: 20px; width: 60px; height: 20px; transform-origin: 30px 10px; transform: skewX(30deg); }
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
    let button_node = node_by_id(runtime.layout(), "button");
    let button_id = button_node.id;
    let center = button_node
        .local_to_final
        .map_point(Point::new(30.0, 10.0))
        .expect("non-singular skew must map local center");
    assert!(button_node.clip_polygon.contains(center));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));

    let outside_clip = button_node
        .local_to_final
        .map_point(Point::new(58.0, 10.0))
        .expect("non-singular skew must map local point");
    assert!(button_node.border_polygon.contains(outside_clip));
    assert!(!button_node.clip_polygon.contains(outside_clip));
    assert_ne!(runtime.layout().hit_test(outside_clip), Some(button_id));

    let aabb_corner = (0..4)
        .map(|index| match index {
            0 => Point::new(
                button_node.border_box.x + 0.5,
                button_node.border_box.y + 0.5,
            ),
            1 => Point::new(
                button_node.border_box.right() - 0.5,
                button_node.border_box.y + 0.5,
            ),
            2 => Point::new(
                button_node.border_box.x + 0.5,
                button_node.border_box.bottom() - 0.5,
            ),
            _ => Point::new(
                button_node.border_box.right() - 0.5,
                button_node.border_box.bottom() - 0.5,
            ),
        })
        .find(|point| !button_node.border_polygon.contains(*point))
        .expect("AABB has a non-polygon corner");
    assert_ne!(runtime.layout().hit_test(aabb_corner), Some(button_id));

    let before = runtime.layout().clone();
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
    assert_eq!(runtime.layout(), &before);
    assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(center.x, center.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert_eq!(runtime.layout().hit_test(center), Some(button_id));
}

#[test]
fn singular_and_extreme_axis_skew_buttons_are_never_hit_focused_or_emitted() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .singular_button { position: absolute; left: 20px; top: 20px; width: 40px; height: 20px; transform: skewX(45deg) matrix(1, 0, 0, 0, 0, 0); background-color: #ff0000; }
        .extreme_button { position: absolute; left: 90px; top: 20px; width: 40px; height: 20px; transform: skewX(90deg); background-color: #00ff00; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(button(
            "singular_button",
            "singular_button",
            TestEvent::Target,
        ))
        .extend_child(button("extreme_button", "extreme_button", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
    let singular = node_by_id(runtime.layout(), "singular_button");
    let extreme = node_by_id(runtime.layout(), "extreme_button");
    let singular_id = singular.id;
    let extreme_id = extreme.id;
    for node in [singular, extreme] {
        assert!(!node.visible);
        assert_eq!(node.local_to_final.inverse(), None);
        if let Some(local_center) = node.local_to_final.map_point(Point::new(20.0, 10.0)) {
            assert_ne!(runtime.layout().hit_test(local_center), Some(node.id));
        }
    }
    let probes = [
        Point::new(25.0, 25.0),
        Point::new(45.0, 30.0),
        Point::new(95.0, 25.0),
        Point::new(110.0, 30.0),
    ];
    for point in probes {
        assert!(runtime.dispatch(press(point.x, point.y)).is_empty());
        let messages = runtime.dispatch(release(point.x, point.y));
        assert!(!messages.contains(&TestEvent::Target));
        assert!(!messages.contains(&TestEvent::Other));
        assert_ne!(runtime.focused_node(), Some(singular_id));
        assert_ne!(runtime.focused_node(), Some(extreme_id));
    }
}
