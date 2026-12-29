use rgui_runtime::{
    FrameRequest, Invalidation, LogicalTime, ScheduleSource, ScheduledMessage, SchedulerError,
    SchedulerTick,
};

#[test]
fn logical_time_supports_zero_queries_and_checked_addition() {
    assert_eq!(LogicalTime::default(), LogicalTime::ZERO);
    assert_eq!(LogicalTime::ZERO.as_millis(), 0);
    assert_eq!(LogicalTime::from_millis(42).as_millis(), 42);
    assert_eq!(
        LogicalTime::from_millis(7).checked_add_millis(5),
        Some(LogicalTime::from_millis(12))
    );
    assert_eq!(
        LogicalTime::from_millis(u64::MAX).checked_add_millis(1),
        None
    );
    assert_eq!(
        LogicalTime::from_millis(u64::MAX - 5).checked_add_millis(10),
        None
    );
    assert!(LogicalTime::from_millis(2) < LogicalTime::from_millis(3));
}

#[test]
fn invalidation_mask_is_composable_and_empty_is_explicit() {
    let layout_and_paint = Invalidation::LAYOUT.union(Invalidation::PAINT);
    assert!(Invalidation::EMPTY.is_empty());
    assert!(Invalidation::EMPTY.contains(Invalidation::EMPTY));
    assert!(!Invalidation::LAYOUT.is_empty());
    assert!(!Invalidation::STYLE.is_empty());
    assert!(!Invalidation::PAINT.is_empty());
    assert!(!Invalidation::SEMANTICS.is_empty());
    assert!(layout_and_paint.contains(Invalidation::LAYOUT));
    assert!(layout_and_paint.contains(Invalidation::PAINT));
    assert!(!layout_and_paint.contains(Invalidation::STYLE));
    assert!(!Invalidation::LAYOUT.contains(layout_and_paint));
}

#[test]
fn scheduler_errors_and_ticks_expose_structured_public_fields() {
    let error = SchedulerError::TimeOverflow {
        now: LogicalTime::from_millis(9),
        delay_millis: 4,
    };
    assert_eq!(error, error.clone());

    let frame = FrameRequest {
        id: produced_frame_id(),
        requested_at: LogicalTime::from_millis(2),
        invalidation: Invalidation::PAINT,
    };
    assert_eq!(frame.requested_at.as_millis(), 2);

    let tick = SchedulerTick {
        now: LogicalTime::from_millis(2),
        messages: Vec::<ScheduledMessage<u32>>::new(),
    };
    assert!(tick.messages.is_empty());
    let source: Option<ScheduleSource> = None;
    assert_eq!(source, None);
}

fn produced_frame_id() -> rgui_runtime::FrameId {
    rgui_runtime::RuntimeScheduler::<u32>::new()
        .invalidate(Invalidation::PAINT)
        .expect("new scheduler accepts non-empty invalidation")
        .expect("non-empty invalidation creates a frame")
        .id
}
