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

fn clip_parent(id: &str, class: &str, child: ViewNode<TestEvent>) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Row)
        .id(id)
        .class_str(class)
        .event(EventBinding {
            name: "click",
            message: TestEvent::Parent,
        })
        .extend_child(child)
}

fn find_viewport_point<F>(predicate: F) -> Point
where
    F: Fn(Point) -> bool,
{
    (0..VIEWPORT.size.height)
        .flat_map(|y| (0..VIEWPORT.size.width).map(move |x| (x, y)))
        .map(|(x, y)| Point::new(x as f32 + 0.5, y as f32 + 0.5))
        .find(|point| predicate(*point))
        .expect("expected at least one matching viewport pixel")
}

fn dispatch_invalid_inputs(runtime: &mut InteractionRuntime<TestEvent>) {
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
}

#[test]
fn axis_functions_with_origin_hit_exact_clip_focus_bubble_sync_and_ignore_invalid_inputs() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .clip { position: absolute; width: 80px; height: 40px; overflow: clip; }
        .clip_tx { left: 10px; top: 10px; }
        .clip_ty { left: 105px; top: 10px; }
        .clip_sx { left: 10px; top: 65px; }
        .clip_sy { left: 105px; top: 65px; }
        .button { position: absolute; left: 10px; top: 8px; width: 60px; height: 24px; transform-origin: 30px 12px; }
        .tx { transform: translateX(25px); }
        .ty { transform: translateY(16px); }
        .sx { transform: scaleX(3); }
        .sy { transform: scaleY(3); }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(EventBinding {
            name: "click",
            message: TestEvent::Root,
        })
        .extend_child(clip_parent(
            "clip_tx",
            "clip clip_tx",
            button("button_tx", "button tx", TestEvent::Target),
        ))
        .extend_child(clip_parent(
            "clip_ty",
            "clip clip_ty",
            button("button_ty", "button ty", TestEvent::TargetSecond),
        ))
        .extend_child(clip_parent(
            "clip_sx",
            "clip clip_sx",
            button("button_sx", "button sx", TestEvent::Other),
        ))
        .extend_child(clip_parent(
            "clip_sy",
            "clip clip_sy",
            button("button_sy", "button sy", TestEvent::ButtonA),
        ));
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let scale_x = node_by_id(runtime.layout(), "button_sx");
    assert_eq!(
        scale_x.local_to_final.map_point(Point::new(0.0, 12.0)),
        Some(Point::new(-40.0, 85.0))
    );

    let cases = [
        ("button_tx", "clip_tx", TestEvent::Target),
        ("button_ty", "clip_ty", TestEvent::TargetSecond),
        ("button_sx", "clip_sx", TestEvent::Other),
        ("button_sy", "clip_sy", TestEvent::ButtonA),
    ];
    let mut probes = Vec::new();
    for (button_id, clip_id, message) in cases {
        let node = node_by_id(runtime.layout(), button_id);
        assert!(node.visible, "{button_id} should be visible");
        let clip_id_value = node_by_id(runtime.layout(), clip_id).id;
        let center = node
            .local_to_final
            .map_point(Point::new(30.0, 12.0))
            .expect("non-singular axis transform maps local center");
        assert!(node.clip_polygon.contains(center));
        assert_eq!(runtime.layout().hit_test(center), Some(node.id));
        let outside_clip = find_viewport_point(|point| {
            node.border_polygon.contains(point) && !node.clip_polygon.contains(point)
        });
        assert!(node.border_polygon.contains(outside_clip));
        assert!(!node.clip_polygon.contains(outside_clip));
        let outside_hit = runtime.layout().hit_test(outside_clip);
        assert_ne!(outside_hit, Some(node.id));
        assert_ne!(outside_hit, Some(clip_id_value));
        probes.push((button_id, node.id, center, outside_clip, message));
    }

    let initial = runtime.layout().clone();
    dispatch_invalid_inputs(&mut runtime);
    assert_eq!(runtime.layout(), &initial);
    assert_eq!(runtime.focused_node(), None);

    for (button_id, node_id, center, outside_clip, message) in &probes {
        assert!(
            runtime
                .dispatch(press(outside_clip.x, outside_clip.y))
                .is_empty(),
            "{button_id} must not press outside its clip"
        );
        assert!(!runtime
            .dispatch(release(outside_clip.x, outside_clip.y))
            .contains(message));
        assert_ne!(runtime.focused_node(), Some(*node_id));

        assert!(runtime.dispatch(press(center.x, center.y)).is_empty());
        assert_eq!(
            runtime.dispatch(release(center.x, center.y)),
            vec![*message, TestEvent::Parent, TestEvent::Root]
        );
        assert_eq!(runtime.focused_node(), Some(*node_id));
        assert_eq!(runtime.layout().hit_test(*center), Some(*node_id));
    }

    let last_focus = probes
        .last()
        .map(|(_, node_id, _, _, _)| *node_id)
        .expect("axis button probes");
    let before_invalid_after_focus = runtime.layout().clone();
    dispatch_invalid_inputs(&mut runtime);
    assert_eq!(runtime.layout(), &before_invalid_after_focus);
    assert_eq!(runtime.focused_node(), Some(last_focus));

    let synced = runtime.layout().clone();
    runtime.sync(view_node.clone(), &sheet, VIEWPORT);
    assert_eq!(runtime.layout(), &synced);
    assert_eq!(runtime.focused_node(), Some(last_focus));
    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.layout(), &synced);
    assert_eq!(runtime.focused_node(), Some(last_focus));
    for (_, node_id, center, outside_clip, _) in probes {
        assert_eq!(runtime.layout().hit_test(center), Some(node_id));
        assert_ne!(runtime.layout().hit_test(outside_clip), Some(node_id));
    }
}

fn assert_singular_nodes_invisible_and_unhittable(
    runtime: &InteractionRuntime<TestEvent>,
    ids: &[rgui_lang::LayoutNodeId],
) {
    for node_id in ids {
        let node = runtime.layout().node(*node_id).expect("singular node");
        assert!(!node.visible);
        assert_eq!(node.local_to_final.inverse(), None);
        for value in [
            node.border_box.x,
            node.border_box.y,
            node.border_box.width,
            node.border_box.height,
            node.content_box.x,
            node.content_box.y,
            node.content_box.width,
            node.content_box.height,
            node.clip_rect.x,
            node.clip_rect.y,
            node.clip_rect.width,
            node.clip_rect.height,
            node.local_to_final.a,
            node.local_to_final.b,
            node.local_to_final.c,
            node.local_to_final.d,
            node.local_to_final.tx,
            node.local_to_final.ty,
        ] {
            assert!(value.is_finite(), "singular node geometry must stay finite");
        }
        for y in 0..VIEWPORT.size.height {
            for x in 0..VIEWPORT.size.width {
                let point = Point::new(x as f32 + 0.5, y as f32 + 0.5);
                assert_ne!(runtime.layout().hit_test(point), Some(*node_id));
            }
        }
    }
}

#[test]
fn singular_axis_functions_ancestors_and_extreme_combinations_never_hit_focus_or_emit() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .singular { position: absolute; width: 40px; height: 20px; transform-origin: 20px 10px; }
        .zero_x { left: 20px; top: 20px; transform: scaleX(0); }
        .zero_y { left: 70px; top: 20px; transform: scaleY(0); }
        .ancestor { position: absolute; left: 120px; top: 20px; width: 60px; height: 50px; transform-origin: 30px 25px; transform: translateX(8px) scaleX(0); }
        .child { position: absolute; left: 8px; top: 8px; width: 40px; height: 20px; transform-origin: 20px 10px; transform: translateY(10px); }
        .extreme { position: absolute; left: 20px; top: 75px; width: 60px; height: 30px; transform-origin: 30px 15px; transform: scaleX(1000000) scaleY(1000000) rotate(45deg) matrix(1, 0, 0, 0, 0, 0); }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .extend_child(button("singular_x", "singular zero_x", TestEvent::Target))
        .extend_child(button("singular_y", "singular zero_y", TestEvent::Other))
        .extend_child(
            ViewNode::new(Tag::Row)
                .id("singular_ancestor")
                .class_str("ancestor")
                .event(EventBinding {
                    name: "click",
                    message: TestEvent::Container,
                })
                .extend_child(button("singular_child", "child", TestEvent::TargetSecond)),
        )
        .extend_child(button("extreme", "extreme", TestEvent::ButtonA));
    let mut runtime = InteractionRuntime::new(view_node.clone(), &sheet, VIEWPORT);
    let singular_ids = ["singular_x", "singular_y", "singular_child", "extreme"]
        .map(|id| node_by_id(runtime.layout(), id).id);
    let ancestor_id = node_by_id(runtime.layout(), "singular_ancestor").id;
    assert_singular_nodes_invisible_and_unhittable(&runtime, &singular_ids);

    let mut probes = vec![
        Point::new(40.0, 30.0),
        Point::new(90.0, 30.0),
        Point::new(148.0, 38.0),
        Point::new(50.0, 90.0),
        Point::new(0.5, 0.5),
        Point::new(199.5, 119.5),
    ];
    for id in ["singular_x", "singular_y", "singular_child", "extreme"] {
        let node = node_by_id(runtime.layout(), id);
        if let Some(center) = node.local_to_final.map_point(Point::new(20.0, 10.0)) {
            probes.push(center);
        }
    }
    let before = runtime.layout().clone();
    for point in probes {
        assert!(runtime.dispatch(press(point.x, point.y)).is_empty());
        let messages = runtime.dispatch(release(point.x, point.y));
        assert!(messages.is_empty());
        assert_eq!(runtime.focused_node(), None);
        assert_ne!(runtime.layout().hit_test(point), Some(ancestor_id));
    }
    dispatch_invalid_inputs(&mut runtime);
    assert_eq!(runtime.layout(), &before);
    assert_eq!(runtime.focused_node(), None);

    runtime.sync(view_node.clone(), &sheet, VIEWPORT);
    assert_eq!(runtime.layout(), &before);
    assert_eq!(runtime.focused_node(), None);
    assert_singular_nodes_invisible_and_unhittable(&runtime, &singular_ids);
    runtime.sync(view_node, &sheet, VIEWPORT);
    assert_eq!(runtime.layout(), &before);
    assert_singular_nodes_invisible_and_unhittable(&runtime, &singular_ids);
}
