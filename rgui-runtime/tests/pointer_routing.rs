mod support;

use rgui_runtime::InteractionRuntime;
use support::{
    invalid_points, offscreen_target_view, pointer_move, pointer_styles, pointer_view,
    pointer_view_with_target_click, press, release, transparent_and_zero_view, TestEvent, VIEWPORT,
};

fn runtime() -> InteractionRuntime<TestEvent> {
    InteractionRuntime::new(pointer_view(), &pointer_styles(), VIEWPORT)
}

#[test]
fn press_and_release_same_target_emit_click_bubbles_in_order() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());
}

#[test]
fn sibling_targets_route_to_the_node_hit_by_layout() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 100.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 100.0)),
        vec![TestEvent::Other, TestEvent::Root]
    );

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn pointer_move_is_inert_and_preserves_pressed_state() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(pointer_move(80.0, 50.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn release_without_press_or_after_mismatch_does_not_click() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(release(80.0, 50.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(release(250.0, 150.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());
}

#[test]
fn valid_presses_replace_or_clear_previous_pressed_target() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(press(20.0, 100.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert!(runtime.dispatch(press(250.0, 150.0)).is_empty());
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());
}

#[test]
fn nonfinite_pointer_events_do_not_disturb_pressed_state() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    for position in invalid_points() {
        assert!(runtime
            .dispatch(rgui_runtime::InputEvent::PointerMove { position })
            .is_empty());
        assert!(runtime
            .dispatch(rgui_runtime::InputEvent::PointerPress { position })
            .is_empty());
        assert!(runtime
            .dispatch(rgui_runtime::InputEvent::PointerRelease { position })
            .is_empty());
    }
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn sync_clears_pressed_state_and_routes_with_new_view_bindings() {
    let mut runtime = runtime();

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    runtime.sync(pointer_view(), &pointer_styles(), VIEWPORT);
    assert!(runtime.dispatch(release(20.0, 20.0)).is_empty());

    runtime.sync(
        pointer_view_with_target_click(TestEvent::Other),
        &pointer_styles(),
        VIEWPORT,
    );
    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![
            TestEvent::Other,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
}

#[test]
fn transparent_nodes_remain_hittable_and_zero_size_nodes_are_skipped() {
    let mut runtime =
        InteractionRuntime::new(transparent_and_zero_view(), &pointer_styles(), VIEWPORT);

    assert!(runtime.dispatch(press(20.0, 20.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 20.0)),
        vec![TestEvent::Other, TestEvent::Root, TestEvent::Parent,]
    );

    assert!(runtime.dispatch(press(20.0, 40.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 40.0)),
        vec![TestEvent::Root, TestEvent::Parent]
    );
}

#[test]
fn offscreen_target_is_not_hit_and_does_not_emit_its_binding() {
    let mut runtime = InteractionRuntime::new(offscreen_target_view(), &pointer_styles(), VIEWPORT);

    assert!(runtime.dispatch(press(20.0, 100.0)).is_empty());
    assert_eq!(
        runtime.dispatch(release(20.0, 100.0)),
        vec![TestEvent::Root]
    );
}
