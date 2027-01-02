use rgui_window::{
    BackendKind, ErrorCategory, LifecycleState, LogicalSize, MetricSnapshot, PhysicalSize,
    ResourceHandle, ResourceKind, ResourceLedgerSnapshot, ScriptedAdapter, ScriptedCall,
    ScriptedScript, WindowConfig, WindowError, WindowEvent, WindowSession,
};

fn config(backend: BackendKind) -> WindowConfig {
    WindowConfig::new(
        "RGUI M1-D1 scripted",
        LogicalSize::new(640.0, 400.0),
        2.0,
        Some(backend),
    )
}

#[derive(Debug, PartialEq)]
struct ReplayOutcome {
    trace: Vec<LifecycleState>,
    events: Vec<WindowEvent>,
    resources: ResourceLedgerSnapshot,
    window: Option<MetricSnapshot>,
    surface: Option<MetricSnapshot>,
    cleanup_invocations: usize,
    calls: Vec<ScriptedCall>,
    released: Vec<ResourceHandle>,
    applied: Vec<MetricSnapshot>,
}

fn run_normal_script() -> ReplayOutcome {
    let script = ScriptedScript::default()
        .with_native_events([WindowEvent::CloseRequested, WindowEvent::CloseRequested]);
    let mut session = WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(script));
    session.start().unwrap();
    session
        .submit_physical_size(PhysicalSize::new(1400, 900))
        .unwrap();
    session.submit_scale_factor(1.5).unwrap();
    session
        .submit_metrics(PhysicalSize::new(1000, 700), 1.25)
        .unwrap();
    session
        .submit_metrics(PhysicalSize::new(0, 0), 1.25)
        .unwrap();
    session
        .submit_metrics(PhysicalSize::new(800, 600), 1.25)
        .unwrap();

    assert_eq!(
        session.drain_events().unwrap(),
        vec![WindowEvent::CloseRequested]
    );
    session.native_close_requested().unwrap();
    session.request_close().unwrap();
    assert_eq!(session.drain_events().unwrap(), Vec::new());
    session.confirm_stop().unwrap();

    ReplayOutcome {
        trace: session.state_trace().to_vec(),
        events: session.events().to_vec(),
        resources: session.resource_snapshot(),
        window: session.window_snapshot().cloned(),
        surface: session.surface_snapshot().cloned(),
        cleanup_invocations: session.cleanup_invocations(),
        calls: session.adapter().calls().to_vec(),
        released: session.adapter().released().to_vec(),
        applied: session.adapter().applied().to_vec(),
    }
}

#[test]
fn same_script_replays_identically_across_two_independent_sessions() {
    let first = run_normal_script();
    let second = run_normal_script();
    assert_eq!(first, second);
    assert_eq!(
        first.trace,
        vec![
            LifecycleState::Starting,
            LifecycleState::Running,
            LifecycleState::CloseRequested,
            LifecycleState::Stopping,
            LifecycleState::Stopped,
        ]
    );
    assert_eq!(first.cleanup_invocations, 1);
    assert_eq!(first.resources.total.created, 4);
    assert_eq!(first.resources.total.released, 4);
    assert_eq!(first.resources.total.active, 0);
    assert_eq!(first.window, first.surface);
    assert_eq!(
        first.window.as_ref().unwrap().physical,
        PhysicalSize::new(800, 600)
    );
    assert_eq!(
        first
            .resources
            .release_order
            .iter()
            .map(|handle| handle.kind())
            .collect::<Vec<_>>(),
        vec![
            ResourceKind::Backend,
            ResourceKind::Surface,
            ResourceKind::Window,
            ResourceKind::EventLoop,
        ]
    );
    assert!(first.events.contains(&WindowEvent::Ready(
        MetricSnapshot::from_physical_and_scale(PhysicalSize::new(1280, 800), 2.0).unwrap()
    )));
    for predicate in [
        |event: &WindowEvent| matches!(event, WindowEvent::Resized(_)),
        |event: &WindowEvent| matches!(event, WindowEvent::ScaleChanged(_)),
        |event: &WindowEvent| matches!(event, WindowEvent::MetricsChanged(_)),
        |event: &WindowEvent| matches!(event, WindowEvent::ZeroSized(_)),
        |event: &WindowEvent| matches!(event, WindowEvent::Restored(_)),
    ] {
        assert!(first.events.iter().any(predicate));
    }
    assert_eq!(
        first
            .events
            .iter()
            .filter(|event| event.is_close_requested())
            .count(),
        1
    );
    assert_eq!(first.released.len(), 4);
    assert_eq!(first.released, first.resources.release_order);
    assert!(first.calls.contains(&ScriptedCall::DrainEvents));
}

#[test]
fn creation_faults_clean_only_created_resources_and_gpu_never_falls_back() {
    let cases = [
        (
            ScriptedScript::default().with_event_loop_failure(WindowError::new(
                ErrorCategory::EventLoop,
                "scripted event loop failure",
            )),
            BackendKind::Cpu,
            ErrorCategory::EventLoop,
            0,
            vec![],
        ),
        (
            ScriptedScript::default().with_window_failure(WindowError::new(
                ErrorCategory::PlatformInit,
                "scripted window failure",
            )),
            BackendKind::Cpu,
            ErrorCategory::PlatformInit,
            1,
            vec![ResourceKind::EventLoop],
        ),
        (
            ScriptedScript::default().with_surface_failure(WindowError::new(
                ErrorCategory::Surface,
                "scripted surface failure",
            )),
            BackendKind::Cpu,
            ErrorCategory::Surface,
            2,
            vec![ResourceKind::Window, ResourceKind::EventLoop],
        ),
        (
            ScriptedScript::default().with_backend_failure(WindowError::new(
                ErrorCategory::BackendUnavailable,
                "scripted backend failure",
            )),
            BackendKind::Cpu,
            ErrorCategory::BackendUnavailable,
            3,
            vec![
                ResourceKind::Surface,
                ResourceKind::Window,
                ResourceKind::EventLoop,
            ],
        ),
    ];

    for (script, backend, category, created, released) in cases {
        let mut session = WindowSession::new(config(backend), ScriptedAdapter::new(script));
        let error = session.start().expect_err("injected startup failure");
        assert_eq!(error.category, category);
        assert_eq!(session.state(), LifecycleState::Failed);
        let snapshot = session.resource_snapshot();
        assert_eq!(snapshot.total.created, created);
        assert_eq!(snapshot.total.released, created);
        assert_eq!(snapshot.total.active, 0);
        assert_eq!(
            snapshot
                .release_order
                .iter()
                .map(|handle| handle.kind())
                .collect::<Vec<_>>(),
            released
        );
        assert_eq!(session.cleanup_invocations(), 1);
    }

    let script = ScriptedScript::default().with_backend_availability(true, false);
    let mut session = WindowSession::new(config(BackendKind::Gpu), ScriptedAdapter::new(script));
    let error = session.start().expect_err("GPU unavailable");
    assert_eq!(error.category, ErrorCategory::BackendUnavailable);
    assert_eq!(session.state(), LifecycleState::Failed);
    assert_eq!(session.resource_snapshot().total.created, 3);
    assert_eq!(session.resource_snapshot().total.released, 3);
    assert!(session
        .adapter()
        .calls()
        .contains(&ScriptedCall::BackendCreate(BackendKind::Gpu)));
    assert!(!session
        .adapter()
        .calls()
        .contains(&ScriptedCall::BackendCreate(BackendKind::Cpu)));
    assert!(session.adapter().applied().is_empty());
}

#[test]
fn runtime_apply_drain_and_cleanup_failures_are_structured_and_conserved() {
    let drain_script = ScriptedScript::default()
        .with_drain_failure(WindowError::new(ErrorCategory::EventLoop, "drain failed"));
    let mut drain_session =
        WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(drain_script));
    drain_session.start().unwrap();
    let error = drain_session.drain_events().expect_err("drain failure");
    assert_eq!(error.category, ErrorCategory::EventLoop);
    assert_eq!(drain_session.state(), LifecycleState::Failed);
    assert_eq!(drain_session.resource_snapshot().total.active, 0);
    assert_eq!(drain_session.cleanup_invocations(), 1);

    let apply_script = ScriptedScript::default()
        .with_apply_failure(WindowError::new(ErrorCategory::Surface, "apply failed"));
    let mut apply_session =
        WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(apply_script));
    apply_session.start().unwrap();
    let before = apply_session.window_snapshot().cloned();
    let error = apply_session
        .submit_physical_size(PhysicalSize::new(11, 12))
        .expect_err("apply failure");
    assert_eq!(error.category, ErrorCategory::Surface);
    assert_eq!(apply_session.window_snapshot().cloned(), before);
    assert_eq!(apply_session.state(), LifecycleState::Failed);
    assert_eq!(apply_session.resource_snapshot().total.active, 0);
    assert_eq!(apply_session.cleanup_invocations(), 1);

    let cleanup_script = ScriptedScript::default()
        .with_surface_failure(WindowError::new(
            ErrorCategory::Surface,
            "surface init failed",
        ))
        .with_release_failure(
            ResourceKind::Window,
            WindowError::new(ErrorCategory::Cleanup, "window release failed")
                .with_source("native close rejected"),
        );
    let mut cleanup_session = WindowSession::new(
        config(BackendKind::Cpu),
        ScriptedAdapter::new(cleanup_script),
    );
    let error = cleanup_session.start().expect_err("cleanup failure");
    assert_eq!(error.category, ErrorCategory::Cleanup);
    assert_eq!(error.primary_category, Some(ErrorCategory::Surface));
    let report = error.cleanup_report().expect("cleanup report");
    assert_eq!(report.released_count(), 2);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].handle.kind(), ResourceKind::Window);
    assert_eq!(report.remaining_active, 0);
    assert!(error.to_string().contains("surface init failed"));
    assert!(error.to_string().contains("window release failed"));
    assert_eq!(cleanup_session.resource_snapshot().total.active, 0);
    assert_eq!(cleanup_session.cleanup_invocations(), 1);
}

#[test]
fn fatal_native_event_and_close_during_close_are_normalized_once() {
    let fatal =
        WindowError::new(ErrorCategory::EventLoop, "native fatal").with_source("root cause");
    let script = ScriptedScript::default().with_native_events([
        WindowEvent::CloseRequested,
        WindowEvent::MetricsChanged(
            MetricSnapshot::from_physical_and_scale(PhysicalSize::new(10, 10), 2.0).unwrap(),
        ),
        WindowEvent::FatalError(fatal.clone()),
    ]);
    let mut session = WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(script));
    session.start().unwrap();
    let error = session.drain_events().expect_err("fatal event");
    assert_eq!(error.category, ErrorCategory::EventLoop);
    assert_eq!(error.root_cause_message(), "root cause");
    assert_eq!(session.state(), LifecycleState::Failed);
    assert_eq!(session.resource_snapshot().total.active, 0);
    assert_eq!(session.cleanup_invocations(), 1);
    assert_eq!(
        session
            .events()
            .iter()
            .filter(|event| event.is_close_requested())
            .count(),
        1
    );
    assert!(session
        .events()
        .iter()
        .any(|event| matches!(event, WindowEvent::FatalError(candidate) if candidate.category == ErrorCategory::EventLoop)));
    assert_eq!(
        session.window_snapshot().unwrap().physical,
        PhysicalSize::new(1280, 800)
    );
}

#[test]
fn invalid_native_metric_snapshot_enters_failed_cleans_once_and_preserves_last_valid_metrics() {
    let initial =
        MetricSnapshot::from_physical_and_scale(PhysicalSize::new(1280, 800), 2.0).unwrap();
    let invalid = MetricSnapshot {
        physical: PhysicalSize::new(200, 100),
        logical: LogicalSize::new(99.0, 49.0),
        scale_factor: 2.0,
    };
    let script = ScriptedScript::default()
        .with_native_events([WindowEvent::Resized(invalid), WindowEvent::CloseRequested]);
    let mut session = WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(script));
    session.start().unwrap();

    let error = session
        .drain_events()
        .expect_err("invalid native metrics must terminate the session");

    assert_eq!(error.category, ErrorCategory::InvalidConfiguration);
    assert_eq!(session.state(), LifecycleState::Failed);
    assert_eq!(
        session.state_trace(),
        &[
            LifecycleState::Starting,
            LifecycleState::Running,
            LifecycleState::Failed,
        ]
    );
    assert_eq!(session.cleanup_invocations(), 1);
    let resources = session.resource_snapshot();
    assert_eq!(resources.total.created, 4);
    assert_eq!(resources.total.released, 4);
    assert_eq!(resources.total.active, 0);
    assert_eq!(session.window_snapshot(), Some(&initial));
    assert_eq!(session.surface_snapshot(), Some(&initial));
    assert!(
        matches!(session.events(), [WindowEvent::Ready(_), WindowEvent::FatalError(fatal)] if fatal.category == ErrorCategory::InvalidConfiguration)
    );
    assert!(!session
        .events()
        .iter()
        .any(|event| matches!(event, WindowEvent::Resized(_))));
    assert!(!session.events().iter().any(WindowEvent::is_close_requested));
}

#[test]
fn repeated_close_and_terminal_operations_do_not_change_state_or_resources() {
    let script = ScriptedScript::default().with_native_events([WindowEvent::CloseRequested]);
    let mut session = WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(script));
    session.start().unwrap();
    session.request_close().unwrap();
    let before = (
        session.state(),
        session.events().to_vec(),
        session.resource_snapshot(),
        session.cleanup_invocations(),
        session.adapter().calls().to_vec(),
    );
    session.native_close_requested().unwrap();
    session.request_close().unwrap();
    assert_eq!(session.drain_events().unwrap(), Vec::new());
    assert_eq!(session.state(), before.0);
    assert_eq!(session.events(), before.1.as_slice());
    assert_eq!(session.resource_snapshot(), before.2);
    assert_eq!(session.cleanup_invocations(), before.3);
    assert_eq!(session.adapter().calls(), before.4.as_slice());

    session.confirm_stop().unwrap();
    let stopped = (
        session.state(),
        session.events().to_vec(),
        session.resource_snapshot(),
        session.window_snapshot().cloned(),
        session.cleanup_invocations(),
        session.adapter().calls().to_vec(),
    );
    session.request_close().unwrap();
    session.native_close_requested().unwrap();
    assert_eq!(session.drain_events().unwrap(), Vec::new());
    assert_eq!(
        session.start().expect_err("restart").category,
        ErrorCategory::InvalidTransition
    );
    assert_eq!(
        session
            .submit_physical_size(PhysicalSize::new(1, 1))
            .expect_err("terminal metrics")
            .category,
        ErrorCategory::InvalidTransition
    );
    assert_eq!(
        session
            .fail(WindowError::new(ErrorCategory::EventLoop, "late fatal"))
            .expect_err("terminal fatal")
            .category,
        ErrorCategory::InvalidTransition
    );
    assert_eq!(
        session.confirm_stop().expect_err("terminal stop").category,
        ErrorCategory::InvalidTransition
    );
    assert_eq!(session.state(), stopped.0);
    assert_eq!(session.events(), stopped.1.as_slice());
    assert_eq!(session.resource_snapshot(), stopped.2);
    assert_eq!(session.window_snapshot().cloned(), stopped.3);
    assert_eq!(session.cleanup_invocations(), stopped.4);
    assert_eq!(session.adapter().calls(), stopped.5.as_slice());
}

#[test]
fn closing_during_starting_and_failed_repeats_remain_idempotent() {
    let mut starting = WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::default());
    starting.request_close().unwrap();
    assert_eq!(starting.state(), LifecycleState::CloseRequested);
    starting.confirm_stop().unwrap();
    assert_eq!(starting.state(), LifecycleState::Stopped);
    assert_eq!(starting.resource_snapshot().total.created, 0);
    assert_eq!(starting.cleanup_invocations(), 1);
    assert!(starting.adapter().calls().is_empty());

    let failing = ScriptedScript::default()
        .with_event_loop_failure(WindowError::new(ErrorCategory::EventLoop, "failed"));
    let mut failed = WindowSession::new(config(BackendKind::Cpu), ScriptedAdapter::new(failing));
    failed.start().expect_err("event loop failure");
    let before = (
        failed.state(),
        failed.events().to_vec(),
        failed.resource_snapshot(),
        failed.cleanup_invocations(),
    );
    failed.request_close().unwrap();
    failed.native_close_requested().unwrap();
    assert_eq!(failed.state(), before.0);
    assert_eq!(failed.events(), before.1.as_slice());
    assert_eq!(failed.resource_snapshot(), before.2);
    assert_eq!(failed.cleanup_invocations(), before.3);
}

#[test]
fn scripted_adapter_source_has_no_external_time_threads_or_unordered_collections() {
    let source = include_str!("../src/scripted.rs");
    for forbidden in [
        "std::time",
        "Instant",
        "SystemTime",
        "std::thread",
        "thread::spawn",
        "sleep(",
        "HashMap",
        "HashSet",
    ] {
        assert!(
            !source.contains(forbidden),
            "scripted adapter must not contain {forbidden}"
        );
    }
}
