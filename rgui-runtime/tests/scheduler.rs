use rgui_runtime::{LogicalTime, RuntimeScheduler, ScheduleSource, SchedulerError};

#[test]
fn new_scheduler_starts_at_zero_without_pending_work() {
    let scheduler = RuntimeScheduler::<u32>::new();
    assert_eq!(scheduler.now(), LogicalTime::ZERO);
    assert!(!scheduler.is_disposed());
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(!scheduler.has_pending_frame());
}

#[test]
fn diagnostic_counts_track_cancelled_and_delivered_work() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let first = scheduler.schedule_timer(1, 1).unwrap();
    let second = scheduler.schedule_timer(2, 2).unwrap();
    assert_eq!(scheduler.pending_timer_count(), 2);
    assert!(scheduler.cancel_timer(first));
    assert_eq!(scheduler.pending_timer_count(), 1);

    let task = scheduler.create_task().unwrap();
    scheduler.complete_task(task, 3).unwrap();
    assert_eq!(scheduler.pending_task_count(), 1);

    let tick = scheduler.advance_to(LogicalTime::from_millis(2)).unwrap();
    assert_eq!(tick.messages.len(), 2);
    assert_eq!(tick.messages[0].source, ScheduleSource::Task(task));
    assert_eq!(tick.messages[1].source, ScheduleSource::Timer(second));
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(!scheduler.is_disposed());
}

#[test]
fn timers_use_stable_ids_and_deadline_then_creation_order() {
    let mut scheduler = RuntimeScheduler::<&'static str>::new();
    let ten = scheduler.schedule_timer(10, "ten").unwrap();
    let first_five = scheduler.schedule_timer(5, "first-five").unwrap();
    let second_five = scheduler.schedule_timer(5, "second-five").unwrap();

    assert_eq!(ten.value(), 1);
    assert_eq!(first_five.value(), 2);
    assert_eq!(second_five.value(), 3);
    assert_eq!(scheduler.pending_timer_count(), 3);

    let tick = scheduler.advance_to(LogicalTime::from_millis(10)).unwrap();
    assert_eq!(tick.now, LogicalTime::from_millis(10));
    assert_eq!(
        tick.messages
            .iter()
            .map(|message| (message.source, message.due_at, message.payload))
            .collect::<Vec<_>>(),
        vec![
            (
                ScheduleSource::Timer(first_five),
                LogicalTime::from_millis(5),
                "first-five"
            ),
            (
                ScheduleSource::Timer(second_five),
                LogicalTime::from_millis(5),
                "second-five"
            ),
            (
                ScheduleSource::Timer(ten),
                LogicalTime::from_millis(10),
                "ten"
            ),
        ]
    );
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert!(scheduler.tick().unwrap().messages.is_empty());
}

#[test]
fn zero_delay_timer_waits_for_explicit_tick_and_fires_once() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let timer = scheduler.schedule_timer(0, 7).unwrap();
    assert_eq!(scheduler.pending_timer_count(), 1);

    let first = scheduler.tick().unwrap();
    assert_eq!(first.messages.len(), 1);
    assert_eq!(first.messages[0].source, ScheduleSource::Timer(timer));
    assert_eq!(first.messages[0].due_at, LogicalTime::ZERO);
    assert_eq!(first.messages[0].payload, 7);

    let second = scheduler.tick().unwrap();
    assert!(second.messages.is_empty());
    assert_eq!(scheduler.pending_timer_count(), 0);
}

#[test]
fn cancel_timer_removes_only_pending_timer() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let timer = scheduler.schedule_timer(10, 1).unwrap();
    assert_eq!(scheduler.pending_timer_count(), 1);
    assert!(scheduler.cancel_timer(timer));
    assert!(!scheduler.cancel_timer(timer));
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert!(scheduler
        .advance_to(LogicalTime::from_millis(10))
        .unwrap()
        .messages
        .is_empty());
}

#[test]
fn backwards_time_is_rejected_without_mutating_state() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let timer = scheduler.schedule_timer(2, 5).unwrap();
    assert!(scheduler.advance_to(LogicalTime::from_millis(10)).is_ok());
    let pending = scheduler.schedule_timer(2, 6).unwrap();
    let error = scheduler
        .advance_to(LogicalTime::from_millis(9))
        .unwrap_err();
    assert_eq!(
        error,
        SchedulerError::TimeWentBackwards {
            current: LogicalTime::from_millis(10),
            requested: LogicalTime::from_millis(9),
        }
    );
    assert_eq!(scheduler.now(), LogicalTime::from_millis(10));
    assert_eq!(scheduler.pending_timer_count(), 1);
    assert_eq!(timer.value(), 1);
    let tick = scheduler.advance_to(LogicalTime::from_millis(12)).unwrap();
    assert_eq!(tick.messages.len(), 1);
    assert_eq!(tick.messages[0].source, ScheduleSource::Timer(pending));
}

#[test]
fn timer_overflow_does_not_allocate_an_identifier_or_change_counts() {
    let mut scheduler = RuntimeScheduler::<u8>::new();
    let now = LogicalTime::from_millis(u64::MAX - 5);
    scheduler.advance_to(now).unwrap();
    assert_eq!(
        scheduler.schedule_timer(10, 1),
        Err(SchedulerError::TimeOverflow {
            now,
            delay_millis: 10,
        })
    );
    assert_eq!(scheduler.now(), now);
    assert_eq!(scheduler.pending_timer_count(), 0);
    let first_valid = scheduler.schedule_timer(0, 2).unwrap();
    assert_eq!(first_valid.value(), 1);
}

#[test]
fn task_completion_is_delivered_once_and_late_completion_is_rejected() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    scheduler.advance_to(LogicalTime::from_millis(4)).unwrap();
    let task = scheduler.create_task().unwrap();
    assert_eq!(task.value(), 1);
    assert_eq!(scheduler.pending_task_count(), 1);

    assert_eq!(scheduler.complete_task(task, 99), Ok(()));
    assert_eq!(scheduler.pending_task_count(), 1);
    let tick = scheduler.tick().unwrap();
    assert_eq!(tick.messages.len(), 1);
    assert_eq!(tick.messages[0].source, ScheduleSource::Task(task));
    assert_eq!(tick.messages[0].due_at, LogicalTime::from_millis(4));
    assert_eq!(tick.messages[0].payload, 99);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert_eq!(
        scheduler.complete_task(task, 100),
        Err(SchedulerError::UnknownTask(task))
    );
    assert!(scheduler.tick().unwrap().messages.is_empty());
}

#[test]
fn cancel_task_removes_active_or_completed_work_and_closes_identity() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let active = scheduler.create_task().unwrap();
    assert!(scheduler.cancel_task(active));
    assert!(!scheduler.cancel_task(active));
    assert_eq!(scheduler.pending_task_count(), 0);
    assert_eq!(
        scheduler.complete_task(active, 1),
        Err(SchedulerError::UnknownTask(active))
    );

    let completed = scheduler.create_task().unwrap();
    scheduler.complete_task(completed, 2).unwrap();
    assert!(scheduler.cancel_task(completed));
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(scheduler.tick().unwrap().messages.is_empty());
    assert_eq!(
        scheduler.complete_task(completed, 3),
        Err(SchedulerError::UnknownTask(completed))
    );
}

#[test]
fn duplicate_completion_and_unknown_task_never_enqueue_messages() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let task = scheduler.create_task().unwrap();
    scheduler.complete_task(task, 1).unwrap();
    assert_eq!(
        scheduler.complete_task(task, 2),
        Err(SchedulerError::UnknownTask(task))
    );
    let cancelled = scheduler.create_task().unwrap();
    assert!(scheduler.cancel_task(cancelled));
    assert_eq!(
        scheduler.complete_task(cancelled, 3),
        Err(SchedulerError::UnknownTask(cancelled))
    );
    assert_eq!(scheduler.tick().unwrap().messages.len(), 1);
}

#[test]
fn timers_and_tasks_share_a_stable_total_order() {
    let mut first = RuntimeScheduler::<&'static str>::new();
    let timer = first.schedule_timer(0, "timer").unwrap();
    let task = first.create_task().unwrap();
    first.complete_task(task, "task").unwrap();
    let first_tick = first.tick().unwrap();
    assert_eq!(
        first_tick
            .messages
            .iter()
            .map(|message| message.source)
            .collect::<Vec<_>>(),
        vec![ScheduleSource::Timer(timer), ScheduleSource::Task(task)]
    );

    let mut second = RuntimeScheduler::<&'static str>::new();
    let task = second.create_task().unwrap();
    second.complete_task(task, "task").unwrap();
    let timer = second.schedule_timer(0, "timer").unwrap();
    let second_tick = second.tick().unwrap();
    assert_eq!(
        second_tick
            .messages
            .iter()
            .map(|message| message.source)
            .collect::<Vec<_>>(),
        vec![ScheduleSource::Task(task), ScheduleSource::Timer(timer)]
    );
}

#[test]
fn dispose_is_idempotent_and_rejects_all_mutating_operations() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    scheduler.advance_to(LogicalTime::from_millis(12)).unwrap();
    let timer = scheduler.schedule_timer(5, 1).unwrap();
    let task = scheduler.create_task().unwrap();
    scheduler.complete_task(task, 2).unwrap();
    scheduler
        .invalidate(rgui_runtime::Invalidation::PAINT)
        .unwrap();

    scheduler.dispose();
    scheduler.dispose();
    assert!(scheduler.is_disposed());
    assert_eq!(scheduler.now(), LogicalTime::from_millis(12));
    assert_eq!(scheduler.pending_timer_count(), 0);
    assert_eq!(scheduler.pending_task_count(), 0);
    assert!(!scheduler.has_pending_frame());
    assert!(!scheduler.cancel_timer(timer));
    assert!(!scheduler.cancel_task(task));
    assert_eq!(scheduler.take_frame(), None);
    assert_eq!(scheduler.tick(), Err(SchedulerError::Disposed));
    assert_eq!(
        scheduler.advance_to(LogicalTime::ZERO),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(
        scheduler.schedule_timer(u64::MAX, 3),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(scheduler.create_task(), Err(SchedulerError::Disposed));
    assert_eq!(
        scheduler.complete_task(task, 4),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(
        scheduler.invalidate(rgui_runtime::Invalidation::EMPTY),
        Err(SchedulerError::Disposed)
    );
}
