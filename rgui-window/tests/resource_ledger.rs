use rgui_window::{ErrorCategory, ResourceHandle, ResourceKind, ResourceLedger, WindowError};

#[test]
fn handles_are_unique_monotonic_and_sorted_by_session_kind_generation() {
    let mut ledger = ResourceLedger::new(11);
    let event_loop = ledger.allocate(ResourceKind::EventLoop);
    let window = ledger.allocate(ResourceKind::Window);
    let surface = ledger.allocate(ResourceKind::Surface);
    let backend = ledger.allocate(ResourceKind::Backend);
    let next_event_loop = ledger.allocate(ResourceKind::EventLoop);

    assert_eq!(event_loop.session_id(), 11);
    assert_eq!(event_loop.kind(), ResourceKind::EventLoop);
    assert_eq!(event_loop.generation(), 1);
    assert_eq!(next_event_loop.generation(), 2);
    assert_ne!(event_loop, next_event_loop);
    assert_eq!(window.kind(), ResourceKind::Window);
    assert_eq!(surface.kind(), ResourceKind::Surface);
    assert_eq!(backend.kind(), ResourceKind::Backend);

    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.total.created, 5);
    assert_eq!(snapshot.total.active, 5);
    assert_eq!(snapshot.by_kind[&ResourceKind::EventLoop].created, 2);
    assert!(snapshot.active.contains(&surface));
}

#[test]
fn resolve_distinguishes_unknown_stale_cross_session_and_cross_kind_handles() {
    let mut first = ResourceLedger::new(3);
    let mut second = ResourceLedger::new(4);
    let window = first.allocate(ResourceKind::Window);
    let other_session = second.allocate(ResourceKind::Window);
    let wrong_kind = ResourceHandle::new(3, ResourceKind::Surface, 1);
    let never_issued = ResourceHandle::new(3, ResourceKind::Window, 99);
    let unknown = ResourceHandle::new(77, ResourceKind::Window, 1);

    for handle in [other_session, wrong_kind, never_issued, unknown] {
        let error = first
            .resolve(handle)
            .expect_err("unresolvable handle must fail");
        assert_eq!(error.category, ErrorCategory::UnknownResource);
    }

    assert_eq!(first.resolve(window), Ok(window));
    assert_eq!(first.snapshot().total.resolved, 1);
    assert_eq!(first.release(window), Ok(()));
    assert_eq!(
        first.resolve(window).expect_err("stale").category,
        ErrorCategory::StaleResource
    );
    assert_eq!(first.snapshot().total.resolved, 1);
}

#[test]
fn release_is_idempotent_and_records_duplicate_rejections_without_dynamic_drain() {
    let mut ledger = ResourceLedger::new(8);
    let window = ledger.allocate(ResourceKind::Window);
    assert_eq!(ledger.release(window), Ok(()));
    assert_eq!(
        ledger.release(window).expect_err("duplicate").category,
        ErrorCategory::StaleResource
    );
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.total.created, 1);
    assert_eq!(snapshot.total.released, 1);
    assert_eq!(snapshot.total.active, 0);
    assert_eq!(snapshot.total.duplicate_release_rejections, 1);
}

#[test]
fn best_effort_release_is_reverse_creation_order_and_conserves_counts_on_failure() {
    let mut ledger = ResourceLedger::new(5);
    let event_loop = ledger.allocate(ResourceKind::EventLoop);
    let window = ledger.allocate(ResourceKind::Window);
    let surface = ledger.allocate(ResourceKind::Surface);
    let backend = ledger.allocate(ResourceKind::Backend);
    let failing = surface;
    let mut observed = Vec::new();

    let report = ledger.release_best_effort(|handle| {
        observed.push(handle);
        if handle == failing {
            Err(WindowError::new(
                ErrorCategory::Cleanup,
                "surface release rejected",
            ))
        } else {
            Ok(())
        }
    });

    assert_eq!(observed, vec![backend, surface, window, event_loop]);
    assert_eq!(report.attempted, 4);
    assert_eq!(report.released, observed);
    assert_eq!(report.remaining_active, 0);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].handle, surface);
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.total.created, 4);
    assert_eq!(snapshot.total.released, 4);
    assert_eq!(snapshot.total.active, 0);
    assert_eq!(snapshot.release_order, observed);
    assert_eq!(
        snapshot
            .counts_for(ResourceKind::Surface)
            .duplicate_release_rejections,
        0
    );
}

#[test]
fn later_repeated_drain_does_not_release_again_or_extend_order() {
    let mut ledger = ResourceLedger::new(9);
    let event_loop = ledger.allocate(ResourceKind::EventLoop);
    let first = ledger.release_best_effort(|_| Ok(()));
    let second = ledger.release_best_effort(|_| panic!("must not call callback twice"));
    assert_eq!(first.released, vec![event_loop]);
    assert_eq!(second.attempted, 0);
    assert_eq!(second.released, Vec::new());
    assert_eq!(ledger.snapshot().release_order, vec![event_loop]);
}
