mod support;

use rgui_graphics_core::{Color, DisplayList, DrawCommand, Point, RenderTarget};
use rgui_lang::{
    style, EventBinding, LayoutNode, LayoutNodeId, LayoutTree, ScrollOffset, StyleSheet, Tag,
    ViewNode,
};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, tab, wheel, TestEvent};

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

fn assert_unscaled_layout_inputs_equal(expected: &LayoutTree, actual: &LayoutTree) {
    assert_eq!(actual.nodes().len(), expected.nodes().len());
    for (before, after) in expected.nodes().iter().zip(actual.nodes()) {
        assert_eq!(after.id, before.id);
        assert_eq!(after.parent, before.parent);
        assert_eq!(after.children, before.children);
        assert_eq!(after.tag, before.tag);
        assert_eq!(after.source_id, before.source_id);
        assert_eq!(after.source_path, before.source_path);
        assert_eq!(after.position, before.position);
        assert_eq!(after.overflow, before.overflow);
        assert_eq!(after.overflow_x, before.overflow_x);
        assert_eq!(after.overflow_y, before.overflow_y);
        assert_eq!(after.overflow_clip_margin, before.overflow_clip_margin);
        assert_eq!(after.z_index, before.z_index);
        assert_eq!(after.relative_offset, before.relative_offset);
        assert_eq!(after.translate, before.translate);
        assert_eq!(after.scale, before.scale);
        assert_eq!(after.rotate, before.rotate);
        assert_eq!(after.skew_x_degrees, before.skew_x_degrees);
        assert_eq!(after.skew_y_degrees, before.skew_y_degrees);
        assert_eq!(after.local_border_box, before.local_border_box);
        assert_eq!(after.local_content_box, before.local_content_box);
        assert_eq!(
            actual.applied_scroll_offset(&after.source_path),
            expected.applied_scroll_offset(&before.source_path)
        );
        assert_eq!(
            actual.is_fixed_viewport_isolated(after.id),
            expected.is_fixed_viewport_isolated(before.id)
        );
    }
}

fn interaction_fixture() -> (ViewNode<TestEvent>, StyleSheet) {
    let sheet = style! { "
        .root { width: 360px; height: 240px; }
        .clip_parent { position: absolute; left: 20px; top: 20px; width: 110px; height: 90px; overflow: hidden; transform-origin: 50% 50%; transform: translate(4%, 2%) rotate(12deg) scale(1.1, 0.9) skew(4deg, -3deg); background-color: #112233; }
        .target { position: absolute; left: 20px; top: 10px; width: 90px; height: 50px; transform-origin: 10% 20%; transform: translate(10%, 12%) scale(1.4, 0.7) rotate(-22deg) skew(14deg, -9deg); z-index: 5; background-color: #ff0000; }
        .scroller { position: absolute; left: 230px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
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
        )
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .extend_child(ViewNode::new(Tag::Panel).id("tall").class_str("tall")),
        );
    (view_node, sheet)
}

#[test]
fn percentage_origin_display_hit_clip_bubbles_focus_and_repeated_sync() {
    let (view_node, sheet) = interaction_fixture();
    let mut runtime =
        InteractionRuntime::new(view_node.clone(), &sheet, RenderTarget::new(360, 240));
    let parent_id = node_by_id(runtime.layout(), "clip_parent").id;
    let target_id = node_by_id(runtime.layout(), "target").id;
    let (inside, original_corner) = {
        let parent = node_by_id(runtime.layout(), "clip_parent");
        let target = node_by_id(runtime.layout(), "target");
        assert!(target.visible);
        assert_eq!(parent.transform_origin, Point::new(55.0, 45.0));
        assert_eq!(target.transform_origin, Point::new(9.0, 10.0));
        assert_eq!(target.local_border_box.width, 90.0);
        assert_eq!(target.local_border_box.height, 50.0);

        let display_list = runtime.layout().display_list();
        let parent_fill = display_list
            .commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::FillRect(fill) if fill.color == Color::rgb(17, 34, 51) => Some(fill),
                _ => None,
            })
            .expect("clip parent fill command");
        assert_eq!(parent_fill.rect, parent.local_border_box);
        assert_eq!(parent_fill.affine, parent.local_to_final);

        let target_fill = display_list
            .commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
                _ => None,
            })
            .expect("target fill command");
        assert_eq!(target_fill.rect, target.local_border_box);
        assert_eq!(target_fill.affine, target.local_to_final);
        let original_corner = parent
            .local_to_final
            .map_point(Point::new(20.0, 10.0))
            .expect("parent must map the untransformed child corner");
        (find_border_inside_clip(target), original_corner)
    };
    let clip_rejected = find_border_inside_clip_outside(node_by_id(runtime.layout(), "target"));
    let aabb_rejected = find_border_aabb_outside_polygon(node_by_id(runtime.layout(), "target"));

    assert_eq!(runtime.layout().hit_test(inside), Some(target_id));
    assert_ne!(runtime.layout().hit_test(clip_rejected), Some(target_id));
    assert_ne!(runtime.layout().hit_test(aabb_rejected), Some(target_id));
    assert_ne!(runtime.layout().hit_test(original_corner), Some(target_id));
    assert_ne!(runtime.layout().hit_test(clip_rejected), Some(parent_id));

    assert!(runtime
        .dispatch(press(clip_rejected.x, clip_rejected.y))
        .is_empty());
    assert!(!runtime
        .dispatch(release(clip_rejected.x, clip_rejected.y))
        .contains(&TestEvent::Target));
    assert_ne!(runtime.focused_node(), Some(target_id));

    assert!(runtime.dispatch(press(inside.x, inside.y)).is_empty());
    assert_eq!(
        runtime.dispatch(release(inside.x, inside.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(runtime.focused_node(), Some(target_id));
    assert!(runtime.dispatch(release(inside.x, inside.y)).is_empty());

    let synced_layout = runtime.layout().clone();
    for _ in 0..3 {
        runtime.sync(view_node.clone(), &sheet, RenderTarget::new(360, 240));
        assert_eq!(runtime.layout(), &synced_layout);
        assert_eq!(runtime.focused_node(), Some(target_id));
        assert_eq!(runtime.layout().hit_test(inside), Some(target_id));
        assert_ne!(runtime.layout().hit_test(clip_rejected), Some(target_id));
        assert_ne!(runtime.layout().hit_test(aabb_rejected), Some(target_id));
    }
}

#[test]
fn invalid_coordinates_preserve_layout_focus_scroll_and_pressed_state_atomically() {
    let sheet = style! { "
        .root { width: 220px; height: 140px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; }
        .overlay { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform-origin: 40% 50%; transform: translate(10%, 4%) scale(0, 1) rotate(30deg); z-index: 10; }
        .button { position: absolute; left: 140px; top: 20px; width: 60px; height: 32px; transform-origin: 20% 30%; transform: translate(12%, -8%) scale(-1.2, 0.8) rotate(18deg) skew(6deg, -3deg); z-index: 5; }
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
    let button_node = node_by_id(runtime.layout(), "button");
    let button_id = button_node.id;
    let button_point = find_border_inside_clip(button_node);
    let scroll_point = Point::new(40.0, 40.0);
    let scroller_path = node_by_id(runtime.layout(), "scroller").source_path.clone();

    assert_eq!(
        node_by_id(runtime.layout(), "button").transform_origin,
        Point::new(12.0, 9.6)
    );
    assert_eq!(
        node_by_id(runtime.layout(), "overlay").transform_origin,
        Point::new(40.0, 35.0)
    );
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
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );
}

#[test]
fn equivalent_pixel_and_percentage_origins_match_display_hit_and_unscaled_layout_inputs() {
    let (view_node, percentage_sheet) = interaction_fixture();
    let pixel_sheet = style! { "
        .root { width: 360px; height: 240px; }
        .clip_parent { position: absolute; left: 20px; top: 20px; width: 110px; height: 90px; overflow: hidden; transform-origin: 55px 45px; transform: translate(4%, 2%) rotate(12deg) scale(1.1, 0.9) skew(4deg, -3deg); background-color: #112233; }
        .target { position: absolute; left: 20px; top: 10px; width: 90px; height: 50px; transform-origin: 9px 10px; transform: translate(10%, 12%) scale(1.4, 0.7) rotate(-22deg) skew(14deg, -9deg); z-index: 5; background-color: #ff0000; }
        .scroller { position: absolute; left: 230px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
    " };
    let alternate_sheet = style! { "
        .root { width: 360px; height: 240px; }
        .clip_parent { position: absolute; left: 20px; top: 20px; width: 110px; height: 90px; overflow: hidden; transform-origin: 0% 0%; transform: translate(4%, 2%) rotate(12deg) scale(1.1, 0.9) skew(4deg, -3deg); background-color: #112233; }
        .target { position: absolute; left: 20px; top: 10px; width: 90px; height: 50px; transform-origin: 100% 100%; transform: translate(10%, 12%) scale(1.4, 0.7) rotate(-22deg) skew(14deg, -9deg); z-index: 5; background-color: #ff0000; }
        .scroller { position: absolute; left: 230px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
    " };
    let percentage = InteractionRuntime::new(
        view_node.clone(),
        &percentage_sheet,
        RenderTarget::new(360, 240),
    );
    let pixel =
        InteractionRuntime::new(view_node.clone(), &pixel_sheet, RenderTarget::new(360, 240));
    let alternate =
        InteractionRuntime::new(view_node, &alternate_sheet, RenderTarget::new(360, 240));

    assert_eq!(percentage.layout(), pixel.layout());
    assert_eq!(
        percentage.layout().display_list(),
        pixel.layout().display_list()
    );
    for row in (0..=240).step_by(4) {
        for column in (0..=360).step_by(4) {
            let point = Point::new(column as f32, row as f32);
            assert_eq!(
                percentage.layout().hit_test(point),
                pixel.layout().hit_test(point)
            );
        }
    }

    assert_unscaled_layout_inputs_equal(percentage.layout(), alternate.layout());
}

#[test]
fn ordered_percentage_origin_list_is_non_commutative_for_geometry_and_hit_testing() {
    let sheet = style! { "
        .root { width: 260px; height: 180px; }
        .first { position: absolute; left: 20px; top: 20px; width: 80px; height: 40px; transform-origin: 25% 50%; transform: translate(25%, 10%) scale(2, 1); z-index: 2; background-color: #ff0000; }
        .second { position: absolute; left: 20px; top: 90px; width: 80px; height: 40px; transform-origin: 25% 50%; transform: scale(2, 1) translate(25%, 10%); z-index: 2; background-color: #00ff00; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .extend_child(button("first", "first", TestEvent::Target))
        .extend_child(button("second", "second", TestEvent::Other));
    let runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(260, 180));
    let first = node_by_id(runtime.layout(), "first");
    let second = node_by_id(runtime.layout(), "second");
    let first_center = mapped(first, Point::new(40.0, 20.0));
    let second_center = mapped(second, Point::new(40.0, 20.0));

    assert_eq!(first.transform_origin, Point::new(20.0, 20.0));
    assert_eq!(second.transform_origin, Point::new(20.0, 20.0));
    assert_eq!(
        first.transform_list.as_ref().map(|list| list.len()),
        Some(2)
    );
    assert_eq!(
        second.transform_list.as_ref().map(|list| list.len()),
        Some(2)
    );
    assert_point_close(first_center, Point::new(100.0, 44.0));
    assert_point_close(second_center, Point::new(120.0, 114.0));
    assert_ne!(first_center, second_center);
    assert_eq!(runtime.layout().hit_test(first_center), Some(first.id));
    assert_eq!(runtime.layout().hit_test(second_center), Some(second.id));

    let display_list = runtime.layout().display_list();
    for (color, node) in [
        (Color::rgb(255, 0, 0), first),
        (Color::rgb(0, 255, 0), second),
    ] {
        let fill = display_list
            .commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::FillRect(fill) if fill.color == color => Some(fill),
                _ => None,
            })
            .expect("list order fill command");
        assert_eq!(fill.rect, node.local_border_box);
        assert_eq!(fill.affine, node.local_to_final);
    }
}

#[test]
fn singular_percentage_origin_is_invisible_and_routes_wheel_without_consuming_input() {
    let sheet = style! { "
        .root { width: 200px; height: 120px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
        .overlay { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform-origin: 30% 40%; transform: translate(10%, 10%) scale(0, 1) rotate(30deg); z-index: 10; background-color: #ff0000; }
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
    let scroller_path = node_by_id(runtime.layout(), "scroller").source_path.clone();
    let tall = node_by_id(runtime.layout(), "tall");
    let overlay = node_by_id(runtime.layout(), "overlay");
    let overlay_id = overlay.id;
    let tall_id = tall.id;
    let point = Point::new(40.0, 40.0);

    assert_eq!(overlay.transform_origin, Point::new(30.0, 28.0));
    assert!(!overlay.visible);
    assert_eq!(overlay.local_to_final.inverse(), None);
    for value in [
        overlay.border_box.x,
        overlay.border_box.y,
        overlay.border_box.width,
        overlay.border_box.height,
        overlay.clip_rect.x,
        overlay.clip_rect.y,
        overlay.clip_rect.width,
        overlay.clip_rect.height,
        overlay.local_to_final.a,
        overlay.local_to_final.b,
        overlay.local_to_final.c,
        overlay.local_to_final.d,
        overlay.local_to_final.tx,
        overlay.local_to_final.ty,
    ] {
        assert!(value.is_finite(), "singular geometry must stay finite");
    }
    let display_list = runtime.layout().display_list();
    assert!(!display_list
        .commands
        .iter()
        .filter_map(command_color)
        .any(|color| color == Color::rgb(255, 0, 0)));
    assert!(display_list
        .commands
        .iter()
        .filter_map(command_color)
        .any(|color| color == Color::rgb(0, 255, 255)));
    for row in (0..=120).step_by(2) {
        for column in (0..=200).step_by(2) {
            assert_ne!(
                runtime
                    .layout()
                    .hit_test(Point::new(column as f32, row as f32)),
                Some(overlay_id)
            );
        }
    }

    assert_eq!(runtime.layout().hit_test(point), Some(tall_id));
    assert!(runtime.dispatch(tab(false)).is_empty());
    assert_eq!(runtime.focused_node(), None);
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

#[test]
fn percentage_origin_tracks_scroll_translation_without_changing_local_box_or_origin() {
    let sheet = style! { "
        .root { width: 240px; height: 160px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 120px; height: 80px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .card { width: 100px; height: 40px; flex-shrink: 0; transform-origin: 25% 50%; transform: translate(5%, 10%) rotate(15deg) scale(1.2, 0.8); background-color: #ff0000; }
        .spacer { width: 80px; height: 120px; flex-shrink: 0; background-color: #00ffff; }
    " };
    let view_node = ViewNode::new(Tag::Row)
        .id("root")
        .class_str("root")
        .event(root_event())
        .extend_child(
            ViewNode::new(Tag::Column)
                .id("scroller")
                .class_str("scroller")
                .extend_child(button("card", "card", TestEvent::Target))
                .extend_child(ViewNode::new(Tag::Panel).id("spacer").class_str("spacer")),
        );
    let mut runtime = InteractionRuntime::new(view_node, &sheet, RenderTarget::new(240, 160));
    let before = node_by_id(runtime.layout(), "card");
    let card_id = before.id;
    let local_center = Point::new(50.0, 20.0);
    let before_center = mapped(before, local_center);
    let before_box = before.local_border_box;
    let before_origin = before.transform_origin;
    let before_ty = before.local_to_final.ty;
    let scroller_path = node_by_id(runtime.layout(), "scroller").source_path.clone();

    assert_eq!(before_origin, Point::new(25.0, 20.0));
    assert!(runtime
        .dispatch(wheel(before_center.x, before_center.y, 0.0, 12.0))
        .is_empty());
    assert_eq!(
        runtime.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 12.0 })
    );
    let after = node_by_id(runtime.layout(), "card");
    let after_center = mapped(after, local_center);
    assert_eq!(after.local_border_box, before_box);
    assert_eq!(after.transform_origin, before_origin);
    assert!((after.local_to_final.ty - (before_ty - 12.0)).abs() <= 1e-3);
    assert_point_close(
        after_center,
        Point::new(before_center.x, before_center.y - 12.0),
    );
    assert_eq!(runtime.layout().hit_test(after_center), Some(card_id));
    let display_list = runtime.layout().display_list();
    let fill = display_list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(255, 0, 0) => Some(fill),
            _ => None,
        })
        .expect("scrolled card fill command");
    assert_eq!(fill.rect, after.local_border_box);
    assert_eq!(fill.affine, after.local_to_final);
}
