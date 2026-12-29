use rgui_component_button::ButtonEvent;
use rgui_component_counter_card::CounterCardEvent;
use rgui_graphics_core::Point;
use rgui_lang::Tag;
use rgui_runtime::{InputEvent, Invalidation, LogicalTime, ScheduleSource, SchedulerError};
use rgui_vertical_slice::VerticalSliceSession;

const ACTIVATE: CounterCardEvent = CounterCardEvent {
    button: ButtonEvent::Activate,
};

fn button_center(session: &VerticalSliceSession) -> Point {
    let node = session
        .layout()
        .nodes()
        .iter()
        .find(|node| node.visible && node.tag == Tag::Button)
        .expect("vertical slice must contain a visible Button");
    Point::new(
        node.border_box.x + node.border_box.width / 2.0,
        node.border_box.y + node.border_box.height / 2.0,
    )
}

fn click(session: &mut VerticalSliceSession) {
    let center = button_center(session);
    assert!(session
        .handle_input(InputEvent::PointerPress { position: center })
        .is_empty());
    assert_eq!(
        session.handle_input(InputEvent::PointerRelease { position: center }),
        vec![ACTIVATE]
    );
}

#[test]
fn new_session_and_noop_inputs_never_create_frames() {
    let mut session = VerticalSliceSession::new();
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);

    assert!(session
        .handle_input(InputEvent::PointerMove {
            position: Point::new(1.0, 1.0),
        })
        .is_empty());
    assert!(session
        .handle_input(InputEvent::PointerPress {
            position: Point::new(400.0, 300.0),
        })
        .is_empty());
    assert!(session
        .handle_input(InputEvent::PointerRelease {
            position: Point::new(400.0, 300.0),
        })
        .is_empty());
    assert!(session.tick().unwrap().messages.is_empty());
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);
}

#[test]
fn repeated_state_changes_merge_into_one_pending_frame() {
    let mut session = VerticalSliceSession::new();
    click(&mut session);
    click(&mut session);
    assert_eq!(session.state().button.count, 2);
    assert!(session.has_pending_frame());
    let frame = session
        .take_frame()
        .expect("changes must merge into one frame");
    assert_eq!(frame.id.value(), 1);
    assert_eq!(frame.requested_at, LogicalTime::ZERO);
    assert!(frame
        .invalidation
        .contains(Invalidation::LAYOUT.union(Invalidation::PAINT)));
    assert_eq!(session.take_frame(), None);

    click(&mut session);
    let next = session
        .take_frame()
        .expect("new change creates a new frame");
    assert_eq!(next.id.value(), 2);
}

#[test]
fn timers_and_tasks_apply_in_order_sync_layout_and_merge_frame() {
    let mut session = VerticalSliceSession::new();
    let timer = session.schedule_timer(0, ACTIVATE).unwrap();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();

    let tick = session.tick().unwrap();
    assert_eq!(tick.now, LogicalTime::ZERO);
    assert_eq!(tick.messages.len(), 2);
    assert_eq!(
        tick.messages
            .iter()
            .map(|message| message.source)
            .collect::<Vec<_>>(),
        vec![ScheduleSource::Timer(timer), ScheduleSource::Task(task)]
    );
    assert_eq!(session.state().button.count, 2);
    let frame = session.take_frame().expect("batch must request one frame");
    assert_eq!(frame.id.value(), 1);
    assert_eq!(frame.requested_at, LogicalTime::ZERO);
    assert_eq!(
        frame.invalidation,
        Invalidation::LAYOUT.union(Invalidation::PAINT)
    );
    assert_eq!(session.take_frame(), None);

    let active = rgui_graphics_core::Color::rgb(22, 163, 74);
    let stale_or_current = [session.layout().display_list(), session.display_list()];
    for list in &stale_or_current {
        assert!(list.commands.iter().any(|command| matches!(
            command,
            rgui_graphics_core::DrawCommand::FillRect(fill) if fill.color == active
        )));
    }
}

#[test]
fn cancelled_task_never_mutates_state_or_creates_a_frame() {
    let mut session = VerticalSliceSession::new();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();
    assert!(session.cancel_task(task));
    let tick = session.tick().unwrap();
    assert!(tick.messages.is_empty());
    assert_eq!(session.state().button.count, 0);
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);
}

#[test]
fn dispose_scheduler_stops_scheduled_writes_but_preserves_input_behavior() {
    let mut session = VerticalSliceSession::new();
    session.schedule_timer(1, ACTIVATE).unwrap();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();
    session.dispose_scheduler();

    assert_eq!(
        session.advance_to(LogicalTime::from_millis(1)),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(session.tick(), Err(SchedulerError::Disposed));
    assert_eq!(session.state().button.count, 0);
    assert_eq!(session.take_frame(), None);

    click(&mut session);
    assert_eq!(session.state().button.count, 1);
    assert!(!session.has_pending_frame());
    assert_eq!(session.take_frame(), None);
}

#[test]
fn failed_time_advance_leaves_queued_work_and_state_intact() {
    let mut session = VerticalSliceSession::new();
    let task = session.create_task().unwrap();
    session.complete_task(task, ACTIVATE).unwrap();
    session.schedule_timer(10, ACTIVATE).unwrap();
    let tick = session.advance_to(LogicalTime::from_millis(5)).unwrap();
    assert_eq!(tick.messages.len(), 1);
    assert_eq!(session.state().button.count, 1);
    assert!(session.has_pending_frame());
    let error = session.advance_to(LogicalTime::from_millis(4)).unwrap_err();
    assert_eq!(
        error,
        SchedulerError::TimeWentBackwards {
            current: LogicalTime::from_millis(5),
            requested: LogicalTime::from_millis(4),
        }
    );
    assert_eq!(session.state().button.count, 1);
    assert_eq!(session.scheduler_now(), LogicalTime::from_millis(5));
    assert!(session.has_pending_frame());
    let later = session.advance_to(LogicalTime::from_millis(10)).unwrap();
    assert_eq!(later.messages.len(), 1);
    assert_eq!(session.state().button.count, 2);
}
