mod support;

use rgui_graphics_core::{Color, DisplayList, DrawCommand, Point, RenderTarget};
use rgui_lang::{
    style, view, LayoutNode, LayoutNodeId, LayoutTree, ScrollOffset, StyleSheet, ViewNode,
};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{invalid_points, press, release, tab, wheel, TestEvent};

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

fn find_border_inside_viewport(node: &LayoutNode, width: u32, height: u32) -> Point {
    let bounds = node.border_box;
    let inverse = node.local_to_final.inverse().unwrap();
    let x0 = bounds.x.max(0.0);
    let y0 = bounds.y.max(0.0);
    let x1 = bounds.right().min(width as f32);
    let y1 = bounds.bottom().min(height as f32);
    (0..160)
        .find_map(|row| {
            (0..160).find_map(|column| {
                let point = Point::new(
                    x0 + (x1 - x0) * (column as f32 + 0.5) / 160.0,
                    y0 + (y1 - y0) * (row as f32 + 0.5) / 160.0,
                );
                let local = inverse.map_point(point)?;
                (node.border_polygon.contains(point) && node.local_border_box.contains(local))
                    .then_some(point)
            })
        })
        .expect("fixture must contain a hittable point inside the viewport")
}

fn find_border_aabb_outside_polygon(node: &LayoutNode) -> Point {
    let bounds = node.border_box;
    (0..140)
        .find_map(|row| {
            (0..140).find_map(|column| {
                let point = Point::new(
                    bounds.x + bounds.width * (column as f32 + 0.5) / 140.0,
                    bounds.y + bounds.height * (row as f32 + 0.5) / 140.0,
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

fn hit_targets(layout: &LayoutTree) -> Vec<Option<LayoutNodeId>> {
    (0..=260)
        .step_by(8)
        .flat_map(|row| {
            (0..=390)
                .step_by(8)
                .map(move |column| Point::new(column as f32, row as f32))
        })
        .map(|point| layout.hit_test(point))
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
struct RuntimeSnapshot {
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
    display_list: DisplayList,
    scroll_offsets: Vec<(Vec<usize>, ScrollOffset)>,
    hit_targets: Vec<Option<LayoutNodeId>>,
}

fn state_snapshot(runtime: &InteractionRuntime<TestEvent>) -> RuntimeSnapshot {
    let layout = runtime.layout();
    RuntimeSnapshot {
        focus: runtime.focused_node(),
        layout: layout.clone(),
        display_list: layout.display_list(),
        scroll_offsets: scroll_offsets(layout),
        hit_targets: hit_targets(layout),
    }
}

fn dispatch_both(
    unit: &mut InteractionRuntime<TestEvent>,
    degrees: &mut InteractionRuntime<TestEvent>,
    event: InputEvent,
) -> Vec<TestEvent> {
    let unit_events = unit.dispatch(event);
    let degrees_events = degrees.dispatch(event);
    assert_eq!(unit_events, degrees_events);
    assert_eq!(state_snapshot(unit), state_snapshot(degrees));
    unit_events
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

fn assert_invalid_preserves_state(
    unit: &mut InteractionRuntime<TestEvent>,
    degrees: &mut InteractionRuntime<TestEvent>,
    valid_point: Point,
) {
    let before = state_snapshot(unit);
    assert_eq!(before, state_snapshot(degrees));
    for event in invalid_event_script(valid_point) {
        assert!(dispatch_both(unit, degrees, event).is_empty());
        assert_eq!(state_snapshot(unit), before);
        assert_eq!(state_snapshot(degrees), before);
    }
}

fn angle_interaction_fixture() -> (ViewNode<TestEvent>, StyleSheet, StyleSheet) {
    let unit_sheet = style! { "
        .root { width: 390px; height: 260px; }
        .parent { position: absolute; left: 60px; top: 30px; width: 150px; height: 120px; transform-origin: 50% 50%; transform: translate(4%, 2%) rotate(0.5rad) scale(125%, 75%) skew(50grad, -200grad); background-color: #112233; }
        .target { position: absolute; left: 20px; top: 20px; width: 70px; height: 50px; transform-origin: 18px 36px; transform: translate(8%, 6%) scale(-100%, 100%) rotate(-0.25turn) skew(50grad, -200grad) skewX(1rad) skewY(0.125turn); z-index: 5; background-color: #ff0000; }
        .scroller { position: absolute; left: 240px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
    " };
    let degree_sheet = style! { "
        .root { width: 390px; height: 260px; }
        .parent { position: absolute; left: 60px; top: 30px; width: 150px; height: 120px; transform-origin: 50% 50%; transform: translate(4%, 2%) rotate(28.64788975654116deg) scale(125%, 75%) skew(45deg, -180deg); background-color: #112233; }
        .target { position: absolute; left: 20px; top: 20px; width: 70px; height: 50px; transform-origin: 18px 36px; transform: translate(8%, 6%) scale(-100%, 100%) rotate(-90deg) skew(45deg, -180deg) skewX(57.29577951308232deg) skewY(45deg); z-index: 5; background-color: #ff0000; }
        .scroller { position: absolute; left: 240px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
    " };
    let view_node = view! {
        <Row id="root" class="root" on-click={TestEvent::Root}>
            <Column id="parent" class="parent" on-click={TestEvent::Parent}>
                <Button id="target" class="target" label="Target" on-click={TestEvent::Target} />
            </Column>
            <Column id="scroller" class="scroller">
                <Panel id="tall" class="tall" />
            </Column>
        </Row>
    };
    (view_node, unit_sheet, degree_sheet)
}

#[test]
fn angle_units_match_equivalent_degrees_through_windowless_interaction_replay() {
    let (view_node, unit_sheet, degree_sheet) = angle_interaction_fixture();
    let mut unit =
        InteractionRuntime::new(view_node.clone(), &unit_sheet, RenderTarget::new(390, 260));
    let mut degrees = InteractionRuntime::new(
        view_node.clone(),
        &degree_sheet,
        RenderTarget::new(390, 260),
    );
    assert_eq!(unit.layout(), degrees.layout());
    assert_eq!(
        unit.layout().display_list(),
        degrees.layout().display_list()
    );
    assert_eq!(state_snapshot(&unit), state_snapshot(&degrees));

    let target = node_by_id(unit.layout(), "target").clone();
    let parent = node_by_id(unit.layout(), "parent").clone();
    let target_id = target.id;
    let parent_id = parent.id;
    assert!(target.visible);
    assert_eq!(target.local_border_box.width, 70.0);
    assert_eq!(target.local_border_box.height, 50.0);
    let center = mapped(&target, Point::new(35.0, 25.0));
    assert!(target.border_polygon.contains(center));
    assert_eq!(unit.layout().hit_test(center), Some(target_id));
    let inside = find_border_inside_viewport(&target, 390, 260);
    let aabb_rejected = find_border_aabb_outside_polygon(&target);
    assert_eq!(unit.layout().hit_test(inside), Some(target_id));
    assert_ne!(unit.layout().hit_test(aabb_rejected), Some(target_id));
    assert_eq!(
        unit.layout().hit_test(inside),
        degrees.layout().hit_test(inside)
    );
    assert_eq!(
        unit.layout().hit_test(aabb_rejected),
        degrees.layout().hit_test(aabb_rejected)
    );

    let display_list = unit.layout().display_list();
    let parent_fill = display_list
        .commands
        .iter()
        .find_map(|command| match command {
            DrawCommand::FillRect(fill) if fill.color == Color::rgb(17, 34, 51) => Some(fill),
            _ => None,
        })
        .expect("parent fill command");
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

    assert!(dispatch_both(&mut unit, &mut degrees, pointer_move_inside(inside)).is_empty());
    assert!(dispatch_both(
        &mut unit,
        &mut degrees,
        release(aabb_rejected.x, aabb_rejected.y)
    )
    .is_empty());
    assert!(dispatch_both(&mut unit, &mut degrees, press(inside.x, inside.y)).is_empty());
    let pressed = state_snapshot(&unit);
    for event in invalid_event_script(inside) {
        assert!(dispatch_both(&mut unit, &mut degrees, event).is_empty());
        assert_eq!(state_snapshot(&unit), pressed);
        assert_eq!(state_snapshot(&degrees), pressed);
    }
    assert_eq!(
        dispatch_both(&mut unit, &mut degrees, release(inside.x, inside.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(unit.focused_node(), Some(target_id));
    assert_eq!(degrees.focused_node(), Some(target_id));

    let _ = dispatch_both(&mut unit, &mut degrees, tab(false));
    let _ = dispatch_both(&mut unit, &mut degrees, tab(true));
    assert_eq!(unit.focused_node(), degrees.focused_node());

    let scroller_path = node_by_id(unit.layout(), "scroller").source_path.clone();
    let scroll_point = Point::new(270.0, 45.0);
    assert!(dispatch_both(
        &mut unit,
        &mut degrees,
        wheel(scroll_point.x, scroll_point.y, 0.0, 25.0)
    )
    .is_empty());
    assert_eq!(
        unit.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );
    assert_eq!(
        degrees.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 25.0 })
    );
    assert!(dispatch_both(
        &mut unit,
        &mut degrees,
        wheel(scroll_point.x, scroll_point.y, 0.0, 15.0)
    )
    .is_empty());
    assert_eq!(
        unit.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 40.0 })
    );
    assert_invalid_preserves_state(&mut unit, &mut degrees, scroll_point);
    assert_invalid_preserves_state(&mut unit, &mut degrees, inside);

    assert!(dispatch_both(&mut unit, &mut degrees, press(inside.x, inside.y)).is_empty());
    for event in invalid_event_script(inside) {
        assert!(dispatch_both(&mut unit, &mut degrees, event).is_empty());
    }
    assert_eq!(
        dispatch_both(&mut unit, &mut degrees, release(inside.x, inside.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(unit.focused_node(), Some(target_id));
    assert_eq!(degrees.focused_node(), Some(target_id));

    unit.sync(view_node.clone(), &unit_sheet, RenderTarget::new(390, 260));
    degrees.sync(
        view_node.clone(),
        &degree_sheet,
        RenderTarget::new(390, 260),
    );
    assert_eq!(state_snapshot(&unit), state_snapshot(&degrees));
    assert_eq!(unit.layout().hit_test(inside), Some(target_id));
    assert_ne!(unit.layout().hit_test(aabb_rejected), Some(target_id));
    assert_eq!(
        unit.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 40.0 })
    );
    assert!(dispatch_both(&mut unit, &mut degrees, press(inside.x, inside.y)).is_empty());
    assert_eq!(
        dispatch_both(&mut unit, &mut degrees, release(inside.x, inside.y)),
        vec![TestEvent::Target, TestEvent::Parent, TestEvent::Root]
    );
    assert_eq!(unit.focused_node(), Some(target_id));
    assert_eq!(degrees.focused_node(), Some(target_id));
    assert_eq!(parent_id, node_by_id(unit.layout(), "parent").id);
}

fn pointer_move_inside(point: Point) -> InputEvent {
    InputEvent::PointerMove { position: point }
}

fn singular_angle_fixture() -> (ViewNode<TestEvent>, StyleSheet, StyleSheet) {
    let unit_sheet = style! { "
        .root { width: 200px; height: 120px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
        .overlay_zero { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: rotate(1rad) scale(0); z-index: 10; background-color: #ff0000; }
        .overlay_singular { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: rotate(200grad) skew(50grad, 50grad); z-index: 11; background-color: #00ff00; }
        .overlay_x { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: skewX(100grad); z-index: 12; background-color: #0000ff; }
        .overlay_y { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: skewY(0.25turn); z-index: 13; background-color: #ffff00; }
    " };
    let degree_sheet = style! { "
        .root { width: 200px; height: 120px; }
        .scroller { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; overflow-y: scroll; flex-direction: column; align-items: flex-start; }
        .tall { width: 80px; height: 160px; flex-shrink: 0; background-color: #00ffff; }
        .overlay_zero { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: rotate(57.29577951308232deg) scale(0); z-index: 10; background-color: #ff0000; }
        .overlay_singular { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: rotate(180deg) skew(45deg, 45deg); z-index: 11; background-color: #00ff00; }
        .overlay_x { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: skewX(90deg); z-index: 12; background-color: #0000ff; }
        .overlay_y { position: absolute; left: 20px; top: 20px; width: 100px; height: 70px; transform: skewY(90deg); z-index: 13; background-color: #ffff00; }
    " };
    let view_node = view! {
        <Row id="root" class="root" on-click={TestEvent::Root}>
            <Column id="scroller" class="scroller">
                <Panel id="tall" class="tall" />
            </Column>
            <Button id="overlay_zero" class="overlay_zero" label="Zero" on-click={TestEvent::Other} />
            <Button id="overlay_singular" class="overlay_singular" label="Singular" on-click={TestEvent::Other} />
            <Button id="overlay_x" class="overlay_x" label="Skew X" on-click={TestEvent::Other} />
            <Button id="overlay_y" class="overlay_y" label="Skew Y" on-click={TestEvent::Other} />
        </Row>
    };
    (view_node, unit_sheet, degree_sheet)
}

#[test]
fn singular_angle_buttons_stay_unhittable_and_scroller_keeps_wheel_routing() {
    let (view_node, unit_sheet, degree_sheet) = singular_angle_fixture();
    let mut unit =
        InteractionRuntime::new(view_node.clone(), &unit_sheet, RenderTarget::new(200, 120));
    let mut degrees = InteractionRuntime::new(
        view_node.clone(),
        &degree_sheet,
        RenderTarget::new(200, 120),
    );
    assert_eq!(unit.layout(), degrees.layout());
    assert_eq!(
        unit.layout().display_list(),
        degrees.layout().display_list()
    );
    assert_eq!(state_snapshot(&unit), state_snapshot(&degrees));

    let scroller_path = node_by_id(unit.layout(), "scroller").source_path.clone();
    let tall_id = node_by_id(unit.layout(), "tall").id;
    let overlay_ids: Vec<_> = ["overlay_zero", "overlay_singular", "overlay_x", "overlay_y"]
        .iter()
        .map(|id| node_by_id(unit.layout(), id))
        .map(|node| {
            assert!(!node.visible);
            assert_eq!(node.local_to_final.inverse(), None);
            for value in [
                node.border_box.x,
                node.border_box.y,
                node.border_box.width,
                node.border_box.height,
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
                assert!(value.is_finite(), "singular geometry must stay finite");
            }
            node.id
        })
        .collect();
    let display_list = unit.layout().display_list();
    for color in [
        Color::rgb(255, 0, 0),
        Color::rgb(0, 255, 0),
        Color::rgb(0, 0, 255),
        Color::rgb(255, 255, 0),
    ] {
        assert!(!display_list
            .commands
            .iter()
            .filter_map(command_color)
            .any(|painted| painted == color));
    }
    assert!(display_list
        .commands
        .iter()
        .filter_map(command_color)
        .any(|color| color == Color::rgb(0, 255, 255)));
    for row in (0..=120).step_by(2) {
        for column in (0..=200).step_by(2) {
            let hit = unit
                .layout()
                .hit_test(Point::new(column as f32, row as f32));
            assert!(!hit.is_some_and(|id| overlay_ids.contains(&id)));
            assert_eq!(
                hit,
                degrees
                    .layout()
                    .hit_test(Point::new(column as f32, row as f32))
            );
        }
    }

    let point = Point::new(40.0, 40.0);
    assert_eq!(unit.layout().hit_test(point), Some(tall_id));
    assert_eq!(degrees.layout().hit_test(point), Some(tall_id));
    assert!(dispatch_both(&mut unit, &mut degrees, tab(false)).is_empty());
    assert_eq!(unit.focused_node(), None);
    assert_eq!(degrees.focused_node(), None);
    assert!(dispatch_both(&mut unit, &mut degrees, wheel(point.x, point.y, 0.0, 35.0)).is_empty());
    assert_eq!(
        unit.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 35.0 })
    );
    assert_eq!(
        degrees.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 35.0 })
    );
    assert_invalid_preserves_state(&mut unit, &mut degrees, point);
    assert!(dispatch_both(&mut unit, &mut degrees, press(point.x, point.y)).is_empty());
    assert_eq!(
        dispatch_both(&mut unit, &mut degrees, release(point.x, point.y)),
        vec![TestEvent::Root]
    );
    assert_eq!(unit.focused_node(), None);
    assert_eq!(degrees.focused_node(), None);

    unit.sync(view_node.clone(), &unit_sheet, RenderTarget::new(200, 120));
    degrees.sync(view_node, &degree_sheet, RenderTarget::new(200, 120));
    assert_eq!(state_snapshot(&unit), state_snapshot(&degrees));
    assert_eq!(
        unit.layout().applied_scroll_offset(&scroller_path),
        Some(ScrollOffset { x: 0.0, y: 35.0 })
    );
    assert_eq!(unit.layout().hit_test(point), Some(tall_id));
}
