mod support;

use rgui_lang::{LayoutNodeId, LayoutTree};
use rgui_runtime::{InputEvent, InteractionRuntime};
use support::{
    enter_down, enter_up, invalid_points, pointer_move, pointer_styles, pointer_view,
    pointer_view_with_target_click, press, release, space_down, space_up, tab, TestEvent, VIEWPORT,
};

#[derive(Debug, Clone, PartialEq)]
struct StepSnapshot {
    messages: Vec<TestEvent>,
    focus: Option<LayoutNodeId>,
    layout: LayoutTree,
}

fn push_step(
    history: &mut Vec<StepSnapshot>,
    runtime: &mut InteractionRuntime<TestEvent>,
    event: InputEvent,
) {
    let messages = runtime.dispatch(event);
    history.push(StepSnapshot {
        messages,
        focus: runtime.focused_node(),
        layout: runtime.layout().clone(),
    });
}

fn deterministic_script() -> Vec<StepSnapshot> {
    let mut runtime = InteractionRuntime::new(pointer_view(), &pointer_styles(), VIEWPORT);
    let mut history = Vec::new();

    push_step(&mut history, &mut runtime, tab(false));
    push_step(&mut history, &mut runtime, press(20.0, 20.0));
    push_step(&mut history, &mut runtime, enter_down());
    push_step(&mut history, &mut runtime, release(20.0, 20.0));
    push_step(&mut history, &mut runtime, enter_up());
    push_step(&mut history, &mut runtime, pointer_move(80.0, 50.0));
    push_step(&mut history, &mut runtime, press(250.0, 150.0));
    push_step(&mut history, &mut runtime, release(20.0, 20.0));

    runtime.sync(
        pointer_view_with_target_click(TestEvent::Other),
        &pointer_styles(),
        VIEWPORT,
    );
    push_step(&mut history, &mut runtime, space_down(false));
    for position in invalid_points() {
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerMove { position },
        );
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerPress { position },
        );
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerRelease { position },
        );
    }
    push_step(&mut history, &mut runtime, space_up(false));

    history
}

#[test]
fn identical_scripts_on_independent_runtimes_produce_identical_snapshots() {
    let first = deterministic_script();
    let second = deterministic_script();

    assert_eq!(first, second);
    assert_eq!(
        first[2].messages,
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert_eq!(
        first[3].messages,
        vec![
            TestEvent::Target,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert_eq!(
        first[8].messages,
        vec![
            TestEvent::Other,
            TestEvent::TargetSecond,
            TestEvent::Parent,
            TestEvent::Root,
        ]
    );
    assert!(first[0].focus.is_some());
    assert!(first[7].layout.node(first[7].focus.unwrap()).is_some());
}

fn boundary_script() -> Vec<StepSnapshot> {
    let mut runtime = InteractionRuntime::new(pointer_view(), &pointer_styles(), VIEWPORT);
    let mut history = Vec::new();

    push_step(&mut history, &mut runtime, release(20.0, 20.0));
    push_step(&mut history, &mut runtime, press(20.0, 20.0));
    push_step(&mut history, &mut runtime, release(80.0, 50.0));
    push_step(&mut history, &mut runtime, press(250.0, 150.0));
    push_step(&mut history, &mut runtime, release(250.0, 150.0));
    push_step(&mut history, &mut runtime, enter_down());
    for position in invalid_points() {
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerPress { position },
        );
        push_step(
            &mut history,
            &mut runtime,
            InputEvent::PointerRelease { position },
        );
    }
    runtime.sync(
        pointer_view_with_target_click(TestEvent::Other),
        &pointer_styles(),
        VIEWPORT,
    );
    push_step(&mut history, &mut runtime, enter_down());
    push_step(&mut history, &mut runtime, space_down(true));
    history
}

#[test]
fn boundary_and_failure_scripts_are_repeatable_and_emit_no_spurious_messages() {
    let first = boundary_script();
    let second = boundary_script();

    assert_eq!(first, second);
    assert!(first.iter().all(|step| step.messages.is_empty()));
    assert!(first.iter().all(|step| step.focus.is_none()));
}
