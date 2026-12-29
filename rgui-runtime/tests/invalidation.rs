use rgui_runtime::{FrameRequest, Invalidation, LogicalTime, RuntimeScheduler, SchedulerError};

#[test]
fn empty_invalidation_does_not_create_or_modify_a_frame() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    assert_eq!(scheduler.invalidate(Invalidation::EMPTY), Ok(None));
    assert!(!scheduler.has_pending_frame());

    let style = scheduler.invalidate(Invalidation::STYLE).unwrap().unwrap();
    assert_eq!(scheduler.invalidate(Invalidation::EMPTY), Ok(None));
    assert_eq!(
        scheduler.take_frame(),
        Some(FrameRequest {
            id: style.id,
            requested_at: LogicalTime::ZERO,
            invalidation: Invalidation::STYLE,
        })
    );
    assert_eq!(scheduler.take_frame(), None);
}

#[test]
fn non_empty_invalidations_merge_identity_time_and_mask() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let first = scheduler.invalidate(Invalidation::LAYOUT).unwrap().unwrap();
    scheduler.advance_to(LogicalTime::from_millis(3)).unwrap();
    let second = scheduler.invalidate(Invalidation::PAINT).unwrap().unwrap();
    scheduler.advance_to(LogicalTime::from_millis(5)).unwrap();
    let third = scheduler
        .invalidate(Invalidation::SEMANTICS)
        .unwrap()
        .unwrap();

    assert_eq!(first.id.value(), 1);
    assert_eq!(first.requested_at, LogicalTime::ZERO);
    assert_eq!(second.id, first.id);
    assert_eq!(second.requested_at, LogicalTime::ZERO);
    assert_eq!(third.id, first.id);
    assert_eq!(third.requested_at, LogicalTime::ZERO);
    let expected = Invalidation::LAYOUT
        .union(Invalidation::PAINT)
        .union(Invalidation::SEMANTICS);
    assert_eq!(third.invalidation, expected);
    assert_eq!(scheduler.take_frame(), Some(third));
    assert_eq!(scheduler.take_frame(), None);
}

#[test]
fn consuming_a_frame_allows_a_new_id_and_request_time() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let first = scheduler.invalidate(Invalidation::STYLE).unwrap().unwrap();
    assert_eq!(scheduler.take_frame(), Some(first));
    scheduler.advance_to(LogicalTime::from_millis(2)).unwrap();
    let second = scheduler.invalidate(Invalidation::PAINT).unwrap().unwrap();
    assert_eq!(first.id.value(), 1);
    assert_eq!(second.id.value(), 2);
    assert_eq!(second.requested_at, LogicalTime::from_millis(2));
    assert_eq!(second.invalidation, Invalidation::PAINT);
}

#[test]
fn time_progress_does_not_implicitly_create_or_change_frames() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    let frame = scheduler.invalidate(Invalidation::PAINT).unwrap().unwrap();
    scheduler.schedule_timer(1, 1).unwrap();
    scheduler.schedule_timer(2, 2).unwrap();
    let tick = scheduler.advance_to(LogicalTime::from_millis(2)).unwrap();
    assert_eq!(tick.messages.len(), 2);
    assert_eq!(scheduler.take_frame(), Some(frame));
    assert_eq!(scheduler.invalidate(Invalidation::EMPTY), Ok(None));
}

#[test]
fn disposed_scheduler_rejects_invalidation_and_clears_pending_frame() {
    let mut scheduler = RuntimeScheduler::<u32>::new();
    scheduler.invalidate(Invalidation::LAYOUT).unwrap();
    scheduler.dispose();
    assert_eq!(
        scheduler.invalidate(Invalidation::PAINT),
        Err(SchedulerError::Disposed)
    );
    assert_eq!(scheduler.take_frame(), None);
}
