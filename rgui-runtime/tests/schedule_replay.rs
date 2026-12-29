use rgui_runtime::{
    FrameRequest, Invalidation, LogicalTime, RuntimeScheduler, SchedulerError, SchedulerTick,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Payload {
    Timer(u8),
    Task(u8),
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    tick: SchedulerTick<Payload>,
    now: LogicalTime,
    timer_count: usize,
    task_count: usize,
    pending_frame: Option<FrameRequest>,
    backward_error: Option<SchedulerError>,
}

fn run_script() -> Vec<Snapshot> {
    let mut scheduler = RuntimeScheduler::<Payload>::new();
    let mut snapshots = Vec::new();

    let timer = scheduler.schedule_timer(10, Payload::Timer(10)).unwrap();
    let task = scheduler.create_task().unwrap();
    scheduler.complete_task(task, Payload::Task(1)).unwrap();
    let frame = scheduler.invalidate(Invalidation::LAYOUT).unwrap().unwrap();
    assert_eq!(frame.id.value(), 1);
    assert_eq!(timer.value(), 1);
    assert_eq!(task.value(), 1);

    let first = scheduler.tick().unwrap();
    snapshots.push(Snapshot {
        tick: first,
        now: scheduler.now(),
        timer_count: scheduler.pending_timer_count(),
        task_count: scheduler.pending_task_count(),
        pending_frame: scheduler.take_frame(),
        backward_error: None,
    });

    let cancelled_timer = scheduler.schedule_timer(1, Payload::Timer(9)).unwrap();
    assert_eq!(cancelled_timer.value(), 2);
    assert!(scheduler.cancel_timer(cancelled_timer));

    let second_timer = scheduler.schedule_timer(3, Payload::Timer(3)).unwrap();
    scheduler
        .invalidate(Invalidation::LAYOUT.union(Invalidation::PAINT))
        .unwrap();
    scheduler.advance_to(LogicalTime::from_millis(4)).unwrap();
    let second = scheduler.tick().unwrap();
    snapshots.push(Snapshot {
        tick: second,
        now: scheduler.now(),
        timer_count: scheduler.pending_timer_count(),
        task_count: scheduler.pending_task_count(),
        pending_frame: scheduler.invalidate(Invalidation::PAINT).unwrap(),
        backward_error: scheduler.advance_to(LogicalTime::from_millis(3)).err(),
    });
    assert_eq!(second_timer.value(), 3);
    scheduler.dispose();
    snapshots.push(Snapshot {
        tick: SchedulerTick {
            now: scheduler.now(),
            messages: Vec::new(),
        },
        now: scheduler.now(),
        timer_count: scheduler.pending_timer_count(),
        task_count: scheduler.pending_task_count(),
        pending_frame: scheduler.take_frame(),
        backward_error: scheduler.tick().err(),
    });
    snapshots
}

#[test]
fn independent_schedulers_replay_identical_history() {
    let first = run_script();
    let second = run_script();
    assert_eq!(first, second);
    assert_eq!(first.len(), 3);
    assert_eq!(first[2].backward_error, Some(SchedulerError::Disposed));
    assert_eq!(first[2].timer_count, 0);
    assert_eq!(first[2].task_count, 0);
    assert_eq!(first[2].pending_frame, None);
}

#[test]
fn replay_has_no_shared_state_between_instances() {
    let mut first = RuntimeScheduler::<Payload>::new();
    let mut second = RuntimeScheduler::<Payload>::new();
    let first_timer = first.schedule_timer(1, Payload::Timer(1)).unwrap();
    let second_timer = second.schedule_timer(1, Payload::Timer(2)).unwrap();

    assert_eq!(first_timer.value(), 1);
    assert_eq!(second_timer.value(), 1);
    assert_eq!(
        first
            .advance_to(LogicalTime::from_millis(1))
            .unwrap()
            .messages[0]
            .payload,
        Payload::Timer(1)
    );
    assert_eq!(
        second
            .advance_to(LogicalTime::from_millis(1))
            .unwrap()
            .messages[0]
            .payload,
        Payload::Timer(2)
    );
    assert!(first.tick().unwrap().messages.is_empty());
    assert!(second.tick().unwrap().messages.is_empty());
}
