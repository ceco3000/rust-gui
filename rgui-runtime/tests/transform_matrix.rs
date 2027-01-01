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

fn display_contains_color(layout: &LayoutTree, color: Color) -> bool {
    layout
        .display_list()
        .commands
        .iter()
        .filter_map(command_color)
        .any(|command| command == color)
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
fn reflected_sheared_and_non_uniform_matrix_drive_clip_polygon_pointer_move_press_release_and_focus(
) {
    let sheet = style! { "
        .root { width: 360px; height: 260px; }
        .clip_parent { position: absolute; left: 20px; top: 20px; width: 130px; height: 100px; overflow: hidden; transform-origin: 65px 50px; transform: matrix(0.92, 0.18, -0.24, 1.06, 8, 4); }
        .target { position: absolute; left: 22px; top: 12px; width: 96px; height: 56px; transform-origin: 12px 7px; transform: matrix(-1.15, 0.35, 0.22, 0.78, 14, -6); z-index: 5; background-color: #ff0000; }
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
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(360, 260));
    let target = node_by_id(runtime.layout(), "target");
    let target_id = target.id;
    let inside = find_border_inside_clip(target);
    let clip_rejected = find_border_inside_clip_outside(target);
    let aabb_rejected = find_border_aabb_outside_polygon(target);

    assert!(target.local_to_final.inverse().is_some());
    assert!(target.border_polygon.contains(clip_rejected));
    assert!(!target.clip_polygon.contains(clip_rejected));
    assert!(target.border_box.contains(aabb_rejected));
    assert!(!target.border_polygon.contains(aabb_rejected));
    assert_eq!(runtime.layout().hit_test(inside), Some(target_id));
    assert_ne!(runtime.layout().hit_test(clip_rejected), Some(target_id));
    assert_ne!(runtime.layout().hit_test(aabb_rejected), Some(target_id));

    assert!(runtime
        .dispatch(pointer_move(inside.x, inside.y))
        .is_empty());
    assert!(runtime.dispatch(press(inside.x, inside.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(inside.x, inside.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(target_id));
}

#[test]
fn explicit_unit_zero_overlapping_siblings_and_tab_focus_share_stacked_final_geometry() {
    let sheet = style! { "
        .root { width: 300px; height: 180px; }
        .unit { position: absolute; left: 20px; top: 20px; width: 64px; height: 30px; transform-origin: 8px 6px; transform: matrix(1, 0, 0, 1, 0, 0); z-index: 1; background-color: #00aa00; }
        .low { position: absolute; left: 20px; top: 90px; width: 92px; height: 38px; transform-origin: 0px 0px; transform: matrix(1.05, 0.12, -0.1, 0.92, 4, 2); z-index: 2; }
        .high { position: absolute; left: 34px; top: 96px; width: 92px; height: 38px; transform-origin: 0px 0px; transform: matrix(1.08, -0.16, 0.12, 0.94, 2, 3); z-index: 3; }
        .zero { position: absolute; left: 20px; top: 20px; width: 64px; height: 30px; transform-origin: 0px 0px; transform: matrix(0, 0, 0, 0, 0, 0); z-index: 20; background-color: #ff0000; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(button("unit", "unit", TestEvent::Target))
        .extend_child(button("low", "low", TestEvent::ButtonA))
        .extend_child(button("high", "high", TestEvent::ButtonB))
        .extend_child(button("zero", "zero", TestEvent::Other));
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(300, 180));
    let (unit_id, unit_point) = {
        let unit = node_by_id(runtime.layout(), "unit");
        assert_eq!(unit.transform_list.as_ref().map(|list| list.len()), Some(1));
        assert!(unit.visible);
        (unit.id, find_border_inside_clip(unit))
    };
    let (low_id, low_stacking) = {
        let low = node_by_id(runtime.layout(), "low");
        (low.id, low.stacking_order)
    };
    let (high_id, high_stacking, overlap) = {
        let high = node_by_id(runtime.layout(), "high");
        (
            high.id,
            high.stacking_order,
            high.local_to_final
                .map_point(Point::new(40.0, 19.0))
                .expect("high matrix must map"),
        )
    };
    let zero = node_by_id(runtime.layout(), "zero");
    assert_eq!(zero.transform_list.as_ref().map(|list| list.len()), Some(1));
    assert!(zero.local_to_final.inverse().is_none());
    assert!(!zero.visible);
    assert!(!display_contains_color(
        runtime.layout(),
        Color::rgb(255, 0, 0)
    ));
    assert!(display_contains_color(
        runtime.layout(),
        Color::rgb(0, 170, 0)
    ));

    assert_eq!(runtime.focused_node(), None);
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(unit_id));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(low_id));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(high_id));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), Some(unit_id));

    assert_eq!(runtime.layout().hit_test(unit_point), Some(unit_id));
    assert!(runtime
        .dispatch(press(unit_point.x, unit_point.y))
        .is_empty());
    assert_eq!(
        runtime.dispatch(release(unit_point.x, unit_point.y)),
        vec![TestEvent::Target, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(unit_id));

    assert!(high_stacking > low_stacking);
    assert_eq!(runtime.layout().hit_test(overlap), Some(high_id));
    assert!(runtime.dispatch(press(overlap.x, overlap.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(overlap.x, overlap.y)),
        vec![TestEvent::ButtonB, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(high_id));

    let low_only = {
        let low = node_by_id(runtime.layout(), "low");
        let bounds = low.border_box;
        (0..96)
            .find_map(|row| {
                (0..96).find_map(|column| {
                    let point = Point::new(
                        bounds.x + bounds.width * (column as f32 + 0.5) / 96.0,
                        bounds.y + bounds.height * (row as f32 + 0.5) / 96.0,
                    );
                    (runtime.layout().hit_test(point) == Some(low_id)).then_some(point)
                })
            })
            .expect("low sibling must retain an uncovered hit region")
    };
    assert!(runtime.dispatch(press(low_only.x, low_only.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(low_only.x, low_only.y)),
        vec![TestEvent::ButtonA, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(low_id));
}

#[test]
fn zero_list_singular_and_singular_ancestor_nodes_are_hidden_unhittable_passive_and_unfocusable() {
    let sheet = style! { "
        .root { width: 300px; height: 180px; }
        .backdrop { position: absolute; left: 0px; top: 0px; width: 300px; height: 180px; z-index: 0; background-color: #123456; }
        .zero { position: absolute; left: 20px; top: 20px; width: 64px; height: 28px; transform-origin: 0px 0px; transform: matrix(0, 0, 0, 0, 0, 0); z-index: 10; background-color: #ff0000; }
        .list_singular { position: absolute; left: 100px; top: 20px; width: 64px; height: 28px; transform-origin: 0px 0px; transform: matrix(1, 0, 1, 1, 0, 0) scale(0, 1); z-index: 11; background-color: #00ff00; }
        .outer_singular { position: absolute; left: 180px; top: 20px; width: 90px; height: 80px; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 4, -2); z-index: 12; }
        .inner { position: absolute; left: 8px; top: 8px; width: 56px; height: 28px; transform-origin: 0px 0px; transform: matrix(-1, 0.2, 0.1, 0.9, 3, -1); background-color: #0000ff; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(
            ViewNode::new(Tag::Panel)
                .id("backdrop")
                .class_str("backdrop"),
        )
        .extend_child(button("zero", "zero", TestEvent::Target))
        .extend_child(button("list_singular", "list_singular", TestEvent::Other))
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("outer_singular")
                .class_str("outer_singular")
                .extend_child(button("inner", "inner", TestEvent::Container)),
        );
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(300, 180));
    let singular = ["zero", "list_singular", "outer_singular", "inner"]
        .into_iter()
        .map(|id| node_by_id(runtime.layout(), id))
        .collect::<Vec<_>>();
    let singular_ids = singular.iter().map(|node| node.id).collect::<Vec<_>>();
    let backdrop_id = node_by_id(runtime.layout(), "backdrop").id;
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
    assert!(display_contains_color(
        runtime.layout(),
        Color::rgb(0x12, 0x34, 0x56)
    ));
    for color in colors {
        assert!(!display_contains_color(runtime.layout(), color));
    }
    for row in (0..=180).step_by(4) {
        for column in (0..=300).step_by(4) {
            let hit = runtime
                .layout()
                .hit_test(Point::new(column as f32, row as f32));
            assert!(!hit.is_some_and(|id| singular_ids.contains(&id)));
        }
    }
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), None);
    for (x, y) in [(45.0, 32.0), (125.0, 32.0), (215.0, 50.0), (290.0, 170.0)] {
        let point = Point::new(x, y);
        assert_eq!(runtime.layout().hit_test(point), Some(backdrop_id));
        assert!(runtime.dispatch(pointer_move(x, y)).is_empty());
        assert!(runtime.dispatch(press(x, y)).is_empty());
        assert_eq!(runtime.dispatch(release(x, y)), vec![TestEvent::Root]);
        assert_eq!(runtime.focused_node(), None);
    }
}

#[test]
fn singular_matrix_overlay_routes_wheel_to_scrollable_underlay_and_does_not_consume_pointer() {
    let sheet = style! { "
        .root { width: 220px; height: 140px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 110px; height: 75px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 90px; height: 170px; flex-shrink: 0; background-color: #00ffff; }
        .overlay { position: absolute; left: 20px; top: 20px; width: 110px; height: 75px; transform-origin: 0px 0px; transform: matrix(1, 2, 2, 4, 10, -3); z-index: 10; }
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
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(220, 140));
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
    assert!(runtime.dispatch(pointer_move(point.x, point.y)).is_empty());
    assert!(runtime.dispatch(press(point.x, point.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(point.x, point.y)),
        vec![TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), None);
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

fn replay_fixture() -> (ViewNode<TestEvent>, StyleSheet) {
    let sheet = style! { "
        .root { width: 260px; height: 170px; }
        .scroller { position: absolute; left: 15px; top: 15px; width: 95px; height: 75px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 85px; height: 170px; flex-shrink: 0; background-color: #224466; }
        .mirrored { position: absolute; left: 130px; top: 20px; width: 80px; height: 34px; transform-origin: 10px 5px; transform: matrix(-1.12, 0.26, 0.2, 0.84, 12, -4); z-index: 3; background-color: #ff0000; }
        .mixed { position: absolute; left: 130px; top: 70px; width: 72px; height: 26px; transform-origin: 0px 0px; transform: matrix(1.03, 0.14, -0.16, 0.96, 5, -2) rotate(11deg) translate(3px, -2px); z-index: 2; background-color: #00aa00; }
        .unit { position: absolute; left: 130px; top: 112px; width: 70px; height: 24px; transform-origin: 0px 0px; transform: matrix(1, 0, 0, 1, 0, 0); z-index: 4; background-color: #0000ff; }
        .zero { position: absolute; left: 15px; top: 15px; width: 95px; height: 75px; transform-origin: 0px 0px; transform: matrix(0, 0, 0, 0, 0, 0); z-index: 10; }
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
        .extend_child(button("mirrored", "mirrored", TestEvent::Target))
        .extend_child(button("mixed", "mixed", TestEvent::Other))
        .extend_child(button("unit", "unit", TestEvent::Container))
        .extend_child(button("zero", "zero", TestEvent::ButtonB));
    (view_node, sheet)
}

fn replay_history(points: &[Point], scroll_point: Point) -> Vec<ReplaySnapshot> {
    let (view_node, sheet) = replay_fixture();
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(260, 170));
    let mut history = vec![replay_snapshot(Vec::new(), &runtime, points)];

    let mut push = |event: InputEvent, history: &mut Vec<ReplaySnapshot>| {
        let messages = runtime.dispatch(event);
        history.push(replay_snapshot(messages, &runtime, points));
    };

    let mirrored_point = points[0];
    let mixed_point = points[1];
    let unit_point = points[2];
    push(press(mirrored_point.x, mirrored_point.y), &mut history);
    push(release(mirrored_point.x, mirrored_point.y), &mut history);
    push(tab(false), &mut history);
    push(
        wheel(scroll_point.x, scroll_point.y, 0.0, 25.0),
        &mut history,
    );
    push(press(mixed_point.x, mixed_point.y), &mut history);
    push(release(mixed_point.x, mixed_point.y), &mut history);
    push(pointer_move(f32::NAN, 10.0), &mut history);
    push(
        wheel(scroll_point.x, scroll_point.y, 0.0, 15.0),
        &mut history,
    );
    push(press(unit_point.x, unit_point.y), &mut history);
    push(release(unit_point.x, unit_point.y), &mut history);
    push(press(scroll_point.x, scroll_point.y), &mut history);
    push(release(scroll_point.x, scroll_point.y), &mut history);
    for event in invalid_event_script(scroll_point) {
        push(event, &mut history);
    }
    history
}

#[test]
fn independent_runtimes_replay_identical_matrix_messages_focus_layout_display_scroll_and_hits() {
    let (view_node, sheet) = replay_fixture();
    let initial = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(260, 170));
    let mirrored = node_by_id(initial.layout(), "mirrored");
    let mixed = node_by_id(initial.layout(), "mixed");
    let unit = node_by_id(initial.layout(), "unit");
    let mirrored_point = find_border_inside_clip(mirrored);
    let mixed_point = find_border_inside_clip(mixed);
    let unit_point = find_border_inside_clip(unit);
    let scroll_point = Point::new(40.0, 40.0);
    let points = [
        mirrored_point,
        mixed_point,
        unit_point,
        scroll_point,
        Point::new(250.0, 165.0),
        Point::new(0.0, 0.0),
    ];

    let first = replay_history(&points, scroll_point);
    let second = replay_history(&points, scroll_point);
    assert_eq!(first, second);
    assert_eq!(first[2].messages, vec![TestEvent::Target, TestEvent::Root]);
    assert_eq!(first[6].messages, vec![TestEvent::Other, TestEvent::Root]);
    assert_eq!(
        first[10].messages,
        vec![TestEvent::Container, TestEvent::Root]
    );
    assert_eq!(first[12].messages, vec![TestEvent::Root]);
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
