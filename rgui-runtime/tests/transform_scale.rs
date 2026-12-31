mod support;

use rgui_graphics_core::{Point, Rect};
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

fn assert_rect(actual: Rect, expected: Rect) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3
            && (actual.y - expected.y).abs() <= 1e-3
            && (actual.width - expected.width).abs() <= 1e-3
            && (actual.height - expected.height).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn visible_center(node: &LayoutNode) -> Point {
    assert!(node.visible, "visible_center requires a visible node");
    assert!(node
        .clip_polygon
        .contains(node.border_polygon.vertices()[0]));
    let local = Point::new(
        node.local_border_box.x + node.local_border_box.width * 0.5,
        node.local_border_box.y + node.local_border_box.height * 0.5,
    );
    let final_center = node
        .local_to_final
        .map_point(local)
        .expect("finite visible affine must map local center");
    assert!(
        node.clip_polygon.contains(final_center),
        "mapped local center must be inside exact clip polygon"
    );
    final_center
}

#[test]
fn scaled_clipped_button_hits_final_box_focuses_bubbles_and_replays() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .clip { width: 60px; height: 40px; overflow: clip; flex-shrink: 0; flex-direction: column; align-items: flex-start; transform: scale(2); }
        .button { position: relative; top: 10px; width: 20px; height: 10px; flex-shrink: 0; z-index: 3; transform: translate(50px, 0px); }
    " };
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("clip")
                .class_str("clip")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Parent,
                })
                .extend_child(button("button", "button", TestEvent::Target)),
        );
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let clip = node_by_id(runtime.layout(), "clip");
    let button = node_by_id(runtime.layout(), "button");
    let button_id = button.id;
    assert_rect(clip.border_box, Rect::new(-30.0, -20.0, 120.0, 80.0));
    assert_rect(button.border_box, Rect::new(70.0, 0.0, 40.0, 20.0));
    assert_rect(button.clip_rect, Rect::new(0.0, 0.0, 90.0, 60.0));
    assert!(button.visible);
    let hit = visible_center(button);
    assert_eq!(hit, Point::new(90.0, 10.0));
    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));

    let stale = Point::new(10.0, 5.0);
    assert_ne!(runtime.layout().hit_test(stale), Some(button_id));
    assert!(runtime.dispatch(press(stale.x, stale.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(stale.x, stale.y)),
        vec![TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), None);

    assert!(runtime.dispatch(press(hit.x, hit.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(hit.x, hit.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert!(runtime.dispatch(release(hit.x, hit.y)).is_empty());

    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert_eq!(runtime.layout().hit_test(hit), Some(button_id));
    assert!(runtime.dispatch(press(hit.x, hit.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(hit.x, hit.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
}

#[test]
fn negative_and_zero_scales_use_final_hit_geometry_and_ignore_invalid_inputs() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; flex-direction: column; align-items: flex-start; }
        .mirror { position: absolute; left: 120px; top: 20px; width: 40px; height: 20px; transform-origin: 0px 0px; transform: scale(-1); }
        .collapsed { position: absolute; left: 20px; top: 70px; width: 30px; height: 20px; transform: scale(0); }
    " };
    let view_node = ViewNode::new(Tag::Column)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(button("mirror", "mirror", TestEvent::Target))
        .extend_child(button("collapsed", "collapsed", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, VIEWPORT);
    let mirror = node_by_id(runtime.layout(), "mirror");
    let mirror_id = mirror.id;
    let collapsed = node_by_id(runtime.layout(), "collapsed");
    let collapsed_id = collapsed.id;
    assert_rect(mirror.border_box, Rect::new(80.0, 0.0, 40.0, 20.0));
    assert_eq!(collapsed.border_polygon.vertices().len(), 0);
    assert_rect(collapsed.border_box, Rect::new(0.0, 0.0, 0.0, 0.0));
    assert!(!collapsed.visible);

    let reflected_center = visible_center(mirror);
    assert_eq!(reflected_center, Point::new(100.0, 10.0));
    assert_eq!(runtime.layout().hit_test(reflected_center), Some(mirror_id));
    assert_ne!(
        runtime.layout().hit_test(Point::new(140.0, 30.0)),
        Some(mirror_id)
    );
    assert_ne!(
        runtime.layout().hit_test(Point::new(35.0, 80.0)),
        Some(collapsed_id)
    );

    let before = runtime.layout().clone();
    let focused_before = runtime.focused_node();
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
        assert!(runtime
            .dispatch(InputEvent::Wheel {
                position: reflected_center,
                delta: point,
            })
            .is_empty());
    }
    assert_eq!(runtime.layout(), &before);
    assert_eq!(runtime.focused_node(), focused_before);

    assert!(runtime
        .dispatch(press(reflected_center.x, reflected_center.y))
        .is_empty());
    for point in invalid_points() {
        assert!(runtime
            .dispatch(InputEvent::PointerPress { position: point })
            .is_empty());
        assert!(runtime
            .dispatch(InputEvent::PointerRelease { position: point })
            .is_empty());
    }
    assert_eq!(
        runtime.dispatch(release(reflected_center.x, reflected_center.y)),
        vec![TestEvent::Target, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(mirror_id));

    assert!(runtime.dispatch(press(140.0, 30.0)).is_empty());
    let stale_messages = runtime.dispatch(release(140.0, 30.0));
    assert!(!stale_messages.contains(&TestEvent::Target));
    assert_ne!(runtime.focused_node(), Some(collapsed_id));
    assert!(runtime.dispatch(press(35.0, 80.0)).is_empty());
    let collapsed_messages = runtime.dispatch(release(35.0, 80.0));
    assert!(!collapsed_messages.contains(&TestEvent::Other));
    assert_ne!(runtime.focused_node(), Some(collapsed_id));
}
