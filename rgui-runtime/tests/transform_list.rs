mod support;

use rgui_graphics_core::{Color, DisplayList, DrawCommand, Point, RenderTarget};
use rgui_lang::{
    style, EventBinding, LayoutNode, LayoutNodeId, LayoutTree, ScrollOffset, StyleSheet, Tag,
    ViewNode,
};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, pointer_move, press, release, tab, wheel, TestEvent};

fn root_event() -> EventBinding<TestEvent> {
    EventBinding {
        name: "click",
        message: TestEvent::Root,
    }
}

fn click(message: TestEvent) -> EventBinding<TestEvent> {
    EventBinding {
        name: "click",
        message,
    }
}

fn button(id: &str, class: &str, message: TestEvent) -> ViewNode<TestEvent> {
    ViewNode::new(Tag::Button)
        .id(id)
        .class_str(class)
        .event(click(message))
}

fn node_by_id<'a>(tree: &'a LayoutTree, id: &str) -> &'a LayoutNode {
    tree.nodes()
        .iter()
        .find(|node| node.source_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing layout node {id}"))
}

fn mapped(node: &LayoutNode, local: Point) -> Point {
    node.local_to_final
        .map_point(local)
        .unwrap_or_else(|| panic!("local point {local:?} must map for {node:?}"))
}

fn assert_point_close(actual: Point, expected: Point) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-3 && (actual.y - expected.y).abs() <= 1e-3,
        "expected {expected:?}, got {actual:?}"
    );
}

fn find_border_inside_clip(node: &LayoutNode) -> Point {
    let bounds = node.clip_rect;
    let inverse = node.local_to_final.inverse().unwrap();
    (0..96)
        .find_map(|row| {
            (0..96).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 96.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 96.0,
                );
                let local = inverse.map_point(point)?;
                (node.clip_polygon.contains(point)
                    && node.border_polygon.contains(point)
                    && node.local_border_box.contains(local))
                .then_some(point)
            })
        })
        .expect("fixture must contain a point inside both exact border and clip")
}

fn find_border_inside_clip_outside(node: &LayoutNode) -> Point {
    let bounds = node.clip_rect;
    let inverse = node.local_to_final.inverse().unwrap();
    (0..120)
        .find_map(|row| {
            (0..120).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 120.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 120.0,
                );
                let local = inverse.map_point(point)?;
                (node.border_polygon.contains(point)
                    && !node.clip_polygon.contains(point)
                    && node.local_border_box.contains(local))
                .then_some(point)
            })
        })
        .expect("fixture must contain a border-inside clip-outside point")
}

fn find_border_aabb_outside_polygon(node: &LayoutNode) -> Point {
    let bounds = node.border_box;
    (0..120)
        .find_map(|row| {
            (0..120).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 120.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 120.0,
                );
                (bounds.contains(point) && !node.border_polygon.contains(point)).then_some(point)
            })
        })
        .expect("fixture must contain an AABB point outside the exact border polygon")
}

fn command_color(command: &DrawCommand) -> Option<Color> {
    match command {
        DrawCommand::FillRect(fill) => Some(fill.color),
        DrawCommand::StrokeRect(stroke) => Some(stroke.color),
    }
}

fn scroll_offsets(layout: &LayoutTree) -> Vec<(Vec<usize>, ScrollOffset)> {
    layout
        .nodes()
        .iter()
        .filter_map(|node| {
            layout
                .applied_scroll_offset(&node.source_path)
                .map(|offset| (node.source_path.clone(), offset))
        })
        .collect()
}

#[test]
fn mixed_list_exact_clip_and_polygon_drive_pointer_routing_focus_and_release_bubbles() {
    let sheet = style! { "
        .root { width: 320px; height: 240px; }
        .clip_parent { position: absolute; left: 20px; top: 20px; width: 110px; height: 90px; overflow: hidden; transform-origin: 55px 45px; transform: translate(4px, 2px) rotate(12deg) scale(1.1, 0.9) skew(4deg, -3deg); }
        .target { position: absolute; left: 20px; top: 10px; width: 90px; height: 50px; transform-origin: 10px 5px; transform: translate(14px, -6px) scale(1.4, 0.7) rotate(-22deg) skew(14deg, -9deg); z-index: 5; background-color: #ff0000; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("clip_parent")
                .class_str("clip_parent")
                .event(click(TestEvent::Parent))
                .extend_child(button("target", "target", TestEvent::Target)),
        );
    let mut runtime =
        InteractionRuntime::new(view_node.clone(), &sheet, RenderTarget::new(320, 240));
    let target = node_by_id(runtime.layout(), "target");
    let target_id = target.id;
    let inside = find_border_inside_clip(target);
    let clip_rejected = find_border_inside_clip_outside(target);
    let aabb_rejected = find_border_aabb_outside_polygon(target);
    let inverse = target.local_to_final.inverse().unwrap();

    assert!(target.clip_polygon.contains(inside));
    assert!(target
        .local_border_box
        .contains(inverse.map_point(inside).unwrap()));
    assert_eq!(runtime.layout().hit_test(inside), Some(target_id));
    assert_ne!(runtime.layout().hit_test(clip_rejected), Some(target_id));
    assert_ne!(runtime.layout().hit_test(aabb_rejected), Some(target_id));

    assert!(runtime.dispatch(press(inside.x, inside.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(inside.x, inside.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(target_id));
    assert!(runtime.dispatch(release(inside.x, inside.y)).is_empty());

    runtime.sync(view_node, &sheet, RenderTarget::new(320, 240));
    assert_eq!(runtime.focused_node(), Some(target_id));
    assert_eq!(runtime.layout().hit_test(inside), Some(target_id));
}

#[test]
fn unit_list_negative_scale_and_overlapping_stack_order_drive_hit_and_focus() {
    let sheet = style! { "
        .root { width: 260px; height: 160px; }
        .unit { position: absolute; left: 20px; top: 20px; width: 60px; height: 28px; transform-origin: 7px 9px; transform: translate(0px, 0px) rotate(0deg) scale(1, 1) skew(0deg, 0deg); z-index: 1; }
        .mirror { position: absolute; left: 140px; top: 20px; width: 60px; height: 32px; transform-origin: 30px 16px; transform: translate(12px, 5px) scale(-1.4, 0.75) rotate(20deg); z-index: 2; }
        .low { position: absolute; left: 20px; top: 95px; width: 80px; height: 30px; z-index: 1; }
        .high { position: absolute; left: 30px; top: 100px; width: 80px; height: 30px; z-index: 2; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(button("unit", "unit", TestEvent::Target))
        .extend_child(button("mirror", "mirror", TestEvent::Other))
        .extend_child(button("low", "low", TestEvent::ButtonA))
        .extend_child(button("high", "high", TestEvent::ButtonB));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(260, 160));
    let (unit_id, unit_point) = {
        let unit = node_by_id(runtime.layout(), "unit");
        assert_eq!(unit.transform_list.as_ref().map(|list| list.len()), Some(4));
        (unit.id, find_border_inside_clip(unit))
    };
    assert_point_close(
        mapped(node_by_id(runtime.layout(), "unit"), Point::new(0.0, 0.0)),
        Point::new(20.0, 20.0),
    );
    assert_eq!(runtime.layout().hit_test(unit_point), Some(unit_id));
    assert!(runtime
        .dispatch(press(unit_point.x, unit_point.y))
        .is_empty());
    assert_eq!(
        runtime.dispatch(release(unit_point.x, unit_point.y)),
        vec![TestEvent::Target, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(unit_id));

    let (mirror_id, mirror_center, left_reflected, right_reflected) = {
        let mirror = node_by_id(runtime.layout(), "mirror");
        (
            mirror.id,
            mapped(mirror, Point::new(30.0, 16.0)),
            mapped(mirror, Point::new(5.0, 16.0)),
            mapped(mirror, Point::new(55.0, 16.0)),
        )
    };
    assert_point_close(
        Point::new(
            (left_reflected.x + right_reflected.x) * 0.5,
            (left_reflected.y + right_reflected.y) * 0.5,
        ),
        mirror_center,
    );
    assert_eq!(runtime.layout().hit_test(mirror_center), Some(mirror_id));
    assert!(runtime
        .dispatch(press(mirror_center.x, mirror_center.y))
        .is_empty());
    assert_eq!(
        runtime.dispatch(release(mirror_center.x, mirror_center.y)),
        vec![TestEvent::Other, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(mirror_id));

    let (low_id, high_id, overlap) = {
        let low = node_by_id(runtime.layout(), "low");
        let high = node_by_id(runtime.layout(), "high");
        assert!(high.stacking_order > low.stacking_order);
        (low.id, high.id, mapped(high, Point::new(40.0, 15.0)))
    };
    assert_eq!(runtime.layout().hit_test(overlap), Some(high_id));
    assert!(runtime.dispatch(press(overlap.x, overlap.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(overlap.x, overlap.y)),
        vec![TestEvent::ButtonB, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(high_id));

    let low_only = Point::new(25.0, 100.0);
    assert_eq!(runtime.layout().hit_test(low_only), Some(low_id));
    assert!(runtime.dispatch(press(low_only.x, low_only.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(low_only.x, low_only.y)),
        vec![TestEvent::ButtonA, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(low_id));
}

#[test]
fn singular_and_composed_singular_buttons_are_not_displayed_hit_focused_or_emitted() {
    let sheet = style! { "
        .root { width: 240px; height: 120px; }
        .zero_scale { position: absolute; left: 20px; top: 20px; width: 50px; height: 25px; transform: translate(5px, 0px) scale(0, 1); z-index: 10; background-color: #ff0000; }
        .skew_pair { position: absolute; left: 90px; top: 20px; width: 50px; height: 25px; transform: translate(0px, 0px) skew(45deg, 45deg); z-index: 11; background-color: #00ff00; }
        .composed { position: absolute; left: 160px; top: 20px; width: 50px; height: 25px; transform: translate(4px, 0px) scale(0.001, 1) scale(0.001, 1) scale(0.001, 1); z-index: 12; background-color: #0000ff; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(button("zero_scale", "zero_scale", TestEvent::Target))
        .extend_child(button("skew_pair", "skew_pair", TestEvent::Other))
        .extend_child(button("composed", "composed", TestEvent::Container));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(240, 120));
    let singular = ["zero_scale", "skew_pair", "composed"]
        .into_iter()
        .map(|id| node_by_id(runtime.layout(), id))
        .collect::<Vec<_>>();
    let singular_ids = singular.iter().map(|node| node.id).collect::<Vec<_>>();
    let colors = [
        Color::rgb(255, 0, 0),
        Color::rgb(0, 255, 0),
        Color::rgb(0, 0, 255),
    ];

    for node in &singular {
        assert!(node.local_to_final.inverse().is_none());
        assert!(
            !node.visible,
            "{} must be invisible",
            node.source_id.as_deref().unwrap()
        );
    }
    let display_list = runtime.layout().display_list();
    for color in colors {
        assert!(!display_list
            .commands
            .iter()
            .filter_map(command_color)
            .any(|command| command == color));
    }
    for row in (0..=120).step_by(4) {
        for column in (0..=240).step_by(4) {
            let hit = runtime
                .layout()
                .hit_test(Point::new(column as f32, row as f32));
            assert!(!hit.is_some_and(|id| singular_ids.contains(&id)));
        }
    }
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), None);
    for (x, y) in [(45.0, 32.0), (115.0, 32.0), (185.0, 32.0)] {
        assert!(runtime.dispatch(press(x, y)).is_empty());
        let messages = runtime.dispatch(release(x, y));
        assert_eq!(messages, vec![TestEvent::Root]);
        assert_eq!(runtime.focused_node(), None);
    }
}

#[test]
fn singular_overlay_routes_wheel_to_scrollable_underlay_and_does_not_consume_click() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
        .overlay { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: translate(4px, 2px) scale(0, 1) rotate(30deg); z-index: 10; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall")),
        )
        .extend_child(button("overlay", "overlay", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(200, 120));
    let overlay = node_by_id(runtime.layout(), "overlay");
    let tall = node_by_id(runtime.layout(), "tall");
    let overlay_id = overlay.id;
    let tall_id = tall.id;
    let scroller_path = node_by_id(runtime.layout(), "scroller").source_path.clone();

    assert!(!overlay.visible);
    let point = Point::new(40.0, 40.0);
    assert_eq!(runtime.layout().hit_test(point), Some(tall_id));
    assert_ne!(runtime.layout().hit_test(point), Some(overlay_id));
    assert!(runtime
        .dispatch(wheel(point.x, point.y, 0.0, 35.0))
        .is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 35.0 })
    );
    assert!(runtime.dispatch(press(point.x, point.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(point.x, point.y)),
        vec![TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), None);
}

#[derive(Debug, Clone, PartialEq)]
struct RuntimeSnapshot {
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
    display_list: DisplayList,
    scroll_offsets: Vec<(Vec<usize>, ScrollOffset)>,
}

fn state_snapshot(runtime: &InteractionRuntime<TestEvent>) -> RuntimeSnapshot {
    let layout = runtime.layout();
    RuntimeSnapshot {
        focus: runtime.focused_node(),
        layout: layout.clone(),
        display_list: layout.display_list(),
        scroll_offsets: scroll_offsets(layout),
    }
}

fn invalid_event_script(valid_point: Point) -> Vec<InputEvent> {
    let mut events = Vec::new();
    for invalid in invalid_points() {
        events.push(InputEvent::PointerMove { position: invalid });
        events.push(InputEvent::PointerPress { position: invalid });
        events.push(InputEvent::PointerRelease { position: invalid });
        events.push(InputEvent::Wheel {
            position: invalid,
            delta: Point::new(0.0, 20.0),
        });
        events.push(InputEvent::Wheel {
            position: valid_point,
            delta: invalid,
        });
    }
    events
}

#[test]
fn invalid_coordinates_preserve_layout_focus_scroll_and_pressed_state_atomically() {
    let sheet = style! { "
        .root { width: 220px; height: 140px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; }
        .overlay { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: translate(4px, 2px) scale(0, 1) rotate(30deg); z-index: 10; }
        .button { position: absolute; left: 140px; top: 20px; width: 60px; height: 32px; transform-origin: 8px 5px; transform: translate(8px, -4px) scale(-1.2, 0.8) rotate(18deg) skew(6deg, -3deg); z-index: 5; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall")),
        )
        .extend_child(button("overlay", "overlay", TestEvent::Container))
        .extend_child(button("button", "button", TestEvent::Target));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(220, 140));
    let button = node_by_id(runtime.layout(), "button");
    let button_id = button.id;
    let button_point = find_border_inside_clip(button);
    let scroll_point = Point::new(40.0, 40.0);
    let scroller_path = node_by_id(runtime.layout(), "scroller").source_path.clone();

    assert!(runtime
        .dispatch(press(button_point.x, button_point.y))
        .is_empty());
    assert_eq!(
        runtime.dispatch(release(button_point.x, button_point.y)),
        vec![TestEvent::Target, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
    assert!(runtime
        .dispatch(wheel(scroll_point.x, scroll_point.y, 0.0, 25.0))
        .is_empty());
    let before = state_snapshot(&runtime);
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );

    for event in invalid_event_script(scroll_point) {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(state_snapshot(&runtime), before);
    }

    assert!(runtime
        .dispatch(press(button_point.x, button_point.y))
        .is_empty());
    for event in invalid_event_script(scroll_point) {
        assert!(runtime.dispatch(event).is_empty());
        assert_eq!(state_snapshot(&runtime), before);
    }
    assert_eq!(
        runtime.dispatch(release(button_point.x, button_point.y)),
        vec![TestEvent::Target, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(button_id));
}

#[derive(Debug, Clone, PartialEq)]
struct ReplaySnapshot {
    messages: Vec<TestEvent>,
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
    display_list: DisplayList,
    scroll_offsets: Vec<(Vec<usize>, ScrollOffset)>,
    hits: Vec<Option<LayoutNodeId>>,
}

fn replay_snapshot(
    messages: Vec<TestEvent>,
    runtime: &InteractionRuntime<TestEvent>,
    points: &[Point],
) -> ReplaySnapshot {
    let layout = runtime.layout();
    ReplaySnapshot {
        messages,
        focus: runtime.focused_node(),
        layout: layout.clone(),
        display_list: layout.display_list(),
        scroll_offsets: scroll_offsets(layout),
        hits: points.iter().map(|point| layout.hit_test(*point)).collect(),
    }
}

fn replay_fixture() -> (ViewNode<TestEvent>, StyleSheet) {
    let sheet = style! { "
        .root { width: 220px; height: 140px; }
        .scroller { position: absolute; left: 15px; top: 15px; width: 90px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 150px; flex-shrink: 0; background-color: #224466; }
        .ordered { position: absolute; left: 120px; top: 20px; width: 70px; height: 30px; transform-origin: 10px 5px; transform: translate(8px, -4px) scale(-1.2, 0.8) rotate(18deg) skew(6deg, -3deg); z-index: 3; background-color: #ff0000; }
        .unit { position: absolute; left: 120px; top: 70px; width: 60px; height: 24px; transform: translate(0px, 0px) rotate(0deg) scale(1, 1) skew(0deg, 0deg); z-index: 2; background-color: #00ff00; }
        .singular { position: absolute; left: 15px; top: 15px; width: 90px; height: 70px; transform: translate(3px, 2px) scale(0.001, 1) scale(0.001, 1) scale(0.001, 1); z-index: 10; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall")),
        )
        .extend_child(button("ordered", "ordered", TestEvent::Target))
        .extend_child(button("unit", "unit", TestEvent::Other))
        .extend_child(button("singular", "singular", TestEvent::Container));
    (view_node, sheet)
}

fn replay_history(points: &[Point], scroll_point: Point) -> Vec<ReplaySnapshot> {
    let (view_node, sheet) = replay_fixture();
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(220, 140));
    let mut history = vec![replay_snapshot(Vec::new(), &runtime, points)];

    let mut push = |event: InputEvent, history: &mut Vec<ReplaySnapshot>| {
        let messages = runtime.dispatch(event);
        history.push(replay_snapshot(messages, &runtime, points));
    };

    let ordered_point = points[0];
    let unit_point = points[1];
    push(press(ordered_point.x, ordered_point.y), &mut history);
    push(release(ordered_point.x, ordered_point.y), &mut history);
    push(tab(false), &mut history);
    push(
        wheel(scroll_point.x, scroll_point.y, 0.0, 25.0),
        &mut history,
    );
    push(press(unit_point.x, unit_point.y), &mut history);
    push(release(unit_point.x, unit_point.y), &mut history);
    push(pointer_move(f32::NAN, 10.0), &mut history);
    push(
        wheel(scroll_point.x, scroll_point.y, 0.0, 15.0),
        &mut history,
    );
    push(press(scroll_point.x, scroll_point.y), &mut history);
    push(release(scroll_point.x, scroll_point.y), &mut history);
    for event in invalid_event_script(scroll_point) {
        push(event, &mut history);
    }
    history
}

#[test]
fn independent_runtimes_replay_identical_messages_focus_layout_display_scroll_and_hits() {
    let (view_node, sheet) = replay_fixture();
    let initial = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(220, 140));
    let ordered = node_by_id(initial.layout(), "ordered");
    let unit = node_by_id(initial.layout(), "unit");
    let ordered_point = find_border_inside_clip(ordered);
    let unit_point = find_border_inside_clip(unit);
    let scroll_point = Point::new(40.0, 40.0);
    let points = [
        ordered_point,
        unit_point,
        scroll_point,
        Point::new(45.0, 45.0),
        Point::new(0.0, 0.0),
        Point::new(219.0, 139.0),
    ];

    let first = replay_history(&points, scroll_point);
    let second = replay_history(&points, scroll_point);
    assert_eq!(first, second);
    assert_eq!(first[2].messages, vec![TestEvent::Target, TestEvent::Root]);
    assert_eq!(first[6].messages, vec![TestEvent::Other, TestEvent::Root]);
    assert_eq!(first[10].messages, vec![TestEvent::Root]);
    assert_eq!(
        first[4]
            .scroll_offsets
            .iter()
            .map(|(_, offset)| *offset)
            .collect::<Vec<_>>(),
        vec![ScrollOffset { x: 0.0, y: 25.0 }]
    );
    assert_eq!(
        first[8]
            .scroll_offsets
            .iter()
            .map(|(_, offset)| *offset)
            .collect::<Vec<_>>(),
        vec![ScrollOffset { x: 0.0, y: 40.0 }]
    );
    for snapshot in [&first[2], &first[6]] {
        assert!(!snapshot.display_list.commands.is_empty());
    }
}
