use std::collections::BTreeMap;

use rgui_window::{
    BackendKind, ErrorCategory, LifecycleState, LogicalSize, MetricSnapshot, PhysicalSize,
    ResourceHandle, ResourceKind, WindowAdapter, WindowConfig, WindowError, WindowEvent,
    WindowSession,
};

struct FaultAdapter {
    session_id: u64,
    cpu_available: bool,
    gpu_available: bool,
    fail_event_loop: Option<WindowError>,
    fail_window: Option<WindowError>,
    fail_surface: Option<WindowError>,
    fail_backend: Option<WindowError>,
    fail_apply: Option<WindowError>,
    fail_release: BTreeMap<ResourceKind, WindowError>,
    events: Vec<WindowEvent>,
    calls: Vec<String>,
    released: Vec<ResourceHandle>,
    applied: Vec<MetricSnapshot>,
}

impl Default for FaultAdapter {
    fn default() -> Self {
        Self {
            session_id: 1,
            cpu_available: false,
            gpu_available: false,
            fail_event_loop: None,
            fail_window: None,
            fail_surface: None,
            fail_backend: None,
            fail_apply: None,
            fail_release: BTreeMap::new(),
            events: Vec::new(),
            calls: Vec::new(),
            released: Vec::new(),
            applied: Vec::new(),
        }
    }
}

impl FaultAdapter {
    fn available(mut self, cpu: bool, gpu: bool) -> Self {
        self.cpu_available = cpu;
        self.gpu_available = gpu;
        self
    }

    fn with_session_id(mut self, session_id: u64) -> Self {
        self.session_id = session_id;
        self
    }
}

impl WindowAdapter for FaultAdapter {
    fn session_id(&self) -> u64 {
        self.session_id
    }

    fn create_event_loop(&mut self) -> Result<(), WindowError> {
        self.calls.push("create_event_loop".to_owned());
        if let Some(error) = self.fail_event_loop.clone() {
            return Err(error);
        }
        Ok(())
    }

    fn create_window(
        &mut self,
        _config: &WindowConfig,
        _metrics: &MetricSnapshot,
    ) -> Result<(), WindowError> {
        self.calls.push("create_window".to_owned());
        if let Some(error) = self.fail_window.clone() {
            return Err(error);
        }
        Ok(())
    }

    fn create_surface(&mut self, _metrics: &MetricSnapshot) -> Result<(), WindowError> {
        self.calls.push("create_surface".to_owned());
        if let Some(error) = self.fail_surface.clone() {
            return Err(error);
        }
        Ok(())
    }

    fn create_backend(&mut self, kind: BackendKind) -> Result<(), WindowError> {
        self.calls.push(format!("create_backend:{}", kind.as_str()));
        if let Some(error) = self.fail_backend.clone() {
            return Err(error);
        }
        let available = match kind {
            BackendKind::Cpu => self.cpu_available,
            BackendKind::Gpu => self.gpu_available,
        };
        if available {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::BackendUnavailable,
                format!("{} unavailable", kind.as_str()),
            ))
        }
    }

    fn apply_metrics(&mut self, metrics: &MetricSnapshot) -> Result<(), WindowError> {
        self.calls.push(format!(
            "apply_metrics:{}x{}@{}",
            metrics.physical.width, metrics.physical.height, metrics.scale_factor
        ));
        if let Some(error) = self.fail_apply.clone() {
            return Err(error);
        }
        self.applied.push(metrics.clone());
        Ok(())
    }

    fn drain_events(&mut self) -> Result<Vec<WindowEvent>, WindowError> {
        Ok(std::mem::take(&mut self.events))
    }

    fn release(&mut self, handle: ResourceHandle) -> Result<(), WindowError> {
        self.calls.push(format!(
            "release:{:?}:{}",
            handle.kind(),
            handle.generation()
        ));
        self.released.push(handle);
        if let Some(error) = self.fail_release.get(&handle.kind()).cloned() {
            return Err(error);
        }
        Ok(())
    }
}

fn config(backend: Option<BackendKind>) -> WindowConfig {
    WindowConfig::new("RGUI M1-D1", LogicalSize::new(640.0, 400.0), 2.0, backend)
}

#[test]
fn sessions_use_adapter_identity_and_keep_handle_namespaces_disjoint() {
    let first_adapter = FaultAdapter::default()
        .available(true, true)
        .with_session_id(41);
    let second_adapter = FaultAdapter::default()
        .available(true, true)
        .with_session_id(42);
    let mut first = WindowSession::new(config(Some(BackendKind::Cpu)), first_adapter);
    let mut second = WindowSession::new(config(Some(BackendKind::Cpu)), second_adapter);

    first.start().unwrap();
    second.start().unwrap();

    let first_snapshot = first.resource_snapshot();
    let second_snapshot = second.resource_snapshot();
    assert_eq!(first_snapshot.session_id, 41);
    assert_eq!(second_snapshot.session_id, 42);
    assert!(first_snapshot
        .issued
        .iter()
        .all(|handle| handle.session_id() == 41));
    assert!(second_snapshot
        .issued
        .iter()
        .all(|handle| handle.session_id() == 42));
    assert!(first_snapshot.issued.is_disjoint(&second_snapshot.issued));
}

#[test]
fn missing_or_invalid_configuration_fails_without_entering_running() {
    for invalid in [
        config(None),
        WindowConfig::new(
            "x",
            LogicalSize::new(0.0, 400.0),
            2.0,
            Some(BackendKind::Cpu),
        ),
        WindowConfig::new(
            "x",
            LogicalSize::new(640.0, 400.0),
            0.0,
            Some(BackendKind::Cpu),
        ),
    ] {
        let mut session =
            WindowSession::new(invalid, FaultAdapter::default().available(true, true));
        let error = session.start().expect_err("invalid config must fail");
        assert_eq!(error.category, ErrorCategory::InvalidConfiguration);
        assert_eq!(session.state(), LifecycleState::Failed);
        assert_eq!(session.resource_snapshot().total.created, 0);
        assert_eq!(session.resource_snapshot().total.active, 0);
        assert_eq!(session.cleanup_invocations(), 1);
    }
}

#[test]
fn explicit_gpu_unavailable_cleans_created_resources_and_never_falls_back() {
    let adapter = FaultAdapter::default().available(true, false);
    let mut session = WindowSession::new(config(Some(BackendKind::Gpu)), adapter);
    let error = session.start().expect_err("GPU must remain unavailable");
    assert_eq!(error.category, ErrorCategory::BackendUnavailable);
    assert_eq!(session.state(), LifecycleState::Failed);
    let snapshot = session.resource_snapshot();
    assert_eq!(snapshot.total.created, 3);
    assert_eq!(snapshot.total.released, 3);
    assert_eq!(snapshot.total.active, 0);
    assert_eq!(
        snapshot
            .release_order
            .iter()
            .map(|h| h.kind())
            .collect::<Vec<_>>(),
        vec![
            ResourceKind::Surface,
            ResourceKind::Window,
            ResourceKind::EventLoop
        ]
    );
    let adapter = session.adapter();
    assert!(adapter.calls.contains(&"create_backend:gpu".to_owned()));
    assert!(!adapter.calls.contains(&"create_backend:cpu".to_owned()));
    assert!(!adapter
        .applied
        .iter()
        .any(|snapshot| snapshot.scale_factor != 2.0));
}

#[test]
fn explicit_cpu_starts_in_creation_order_and_cleans_in_reverse_order() {
    let mut session = WindowSession::new(
        config(Some(BackendKind::Cpu)),
        FaultAdapter::default().available(true, false),
    );
    session.start().unwrap();
    assert_eq!(session.state(), LifecycleState::Running);
    let snapshot = session.resource_snapshot();
    assert_eq!(snapshot.total.created, 4);
    assert_eq!(snapshot.total.active, 4);
    assert_eq!(
        snapshot.by_kind.keys().copied().collect::<Vec<_>>(),
        ResourceKind::ALL
    );
    assert_eq!(
        session.state_trace(),
        &[LifecycleState::Starting, LifecycleState::Running]
    );
    assert_eq!(session.events().len(), 1);
    assert!(matches!(session.events()[0], WindowEvent::Ready(_)));

    session.request_close().unwrap();
    session.confirm_stop().unwrap();
    assert_eq!(session.state(), LifecycleState::Stopped);
    assert_eq!(
        session.state_trace(),
        &[
            LifecycleState::Starting,
            LifecycleState::Running,
            LifecycleState::CloseRequested,
            LifecycleState::Stopping,
            LifecycleState::Stopped,
        ]
    );
    assert_eq!(session.resource_snapshot().total.active, 0);
    assert_eq!(
        session
            .resource_snapshot()
            .release_order
            .iter()
            .map(|h| h.kind())
            .collect::<Vec<_>>(),
        vec![
            ResourceKind::Backend,
            ResourceKind::Surface,
            ResourceKind::Window,
            ResourceKind::EventLoop,
        ]
    );
}

#[test]
fn each_start_stage_failure_only_cleans_already_created_resources() {
    let error = |category| WindowError::new(category, "injected stage failure");
    for (stage, expected_created, expected_released) in [
        ("event_loop", 0usize, vec![]),
        ("window", 1, vec![ResourceKind::EventLoop]),
        (
            "surface",
            2,
            vec![ResourceKind::Window, ResourceKind::EventLoop],
        ),
        (
            "backend",
            3,
            vec![
                ResourceKind::Surface,
                ResourceKind::Window,
                ResourceKind::EventLoop,
            ],
        ),
    ] {
        let mut adapter = FaultAdapter::default().available(true, true);
        match stage {
            "event_loop" => adapter.fail_event_loop = Some(error(ErrorCategory::EventLoop)),
            "window" => adapter.fail_window = Some(error(ErrorCategory::PlatformInit)),
            "surface" => adapter.fail_surface = Some(error(ErrorCategory::Surface)),
            "backend" => adapter.fail_backend = Some(error(ErrorCategory::BackendUnavailable)),
            _ => unreachable!(),
        }
        let mut session = WindowSession::new(config(Some(BackendKind::Cpu)), adapter);
        let result = session.start().expect_err("stage must fail");
        assert_eq!(session.state(), LifecycleState::Failed, "stage {stage}");
        let snapshot = session.resource_snapshot();
        assert_eq!(snapshot.total.created, expected_created, "stage {stage}");
        assert_eq!(snapshot.total.released, expected_created, "stage {stage}");
        assert_eq!(snapshot.total.active, 0, "stage {stage}");
        assert_eq!(
            snapshot
                .release_order
                .iter()
                .map(|h| h.kind())
                .collect::<Vec<_>>(),
            expected_released,
            "stage {stage}"
        );
        assert_eq!(result.category, error(result.category).category);
    }
}

#[test]
fn cleanup_failure_is_aggregated_without_leaking_or_hiding_primary_error() {
    let mut adapter = FaultAdapter::default().available(true, true);
    adapter.fail_surface = Some(WindowError::new(
        ErrorCategory::Surface,
        "surface init failed",
    ));
    adapter.fail_release.insert(
        ResourceKind::Window,
        WindowError::new(ErrorCategory::Cleanup, "window release failed")
            .with_source("native close rejected"),
    );
    let mut session = WindowSession::new(config(Some(BackendKind::Cpu)), adapter);
    let error = session.start().expect_err("start must fail");
    assert_eq!(error.category, ErrorCategory::Cleanup);
    assert_eq!(error.primary_category, Some(ErrorCategory::Surface));
    let report = error.cleanup_report().expect("cleanup report");
    assert_eq!(report.released_count(), 2);
    assert_eq!(report.failures.len(), 1);
    assert_eq!(report.failures[0].handle.kind(), ResourceKind::Window);
    assert_eq!(report.remaining_active, 0);
    assert!(error.to_string().contains("surface init failed"));
    assert!(error.to_string().contains("window release failed"));
    assert_eq!(session.resource_snapshot().total.active, 0);
    assert_eq!(session.cleanup_invocations(), 1);
}

#[test]
fn metrics_publish_atomically_and_reject_invalid_without_overwrite() {
    let mut session = WindowSession::new(
        config(Some(BackendKind::Cpu)),
        FaultAdapter::default().available(true, true),
    );
    session.start().unwrap();
    let initial = session.window_snapshot().unwrap().clone();
    assert_eq!(initial.physical, PhysicalSize::new(1280, 800));

    session
        .submit_physical_size(PhysicalSize::new(1400, 900))
        .unwrap();
    assert_eq!(
        session.window_snapshot().unwrap().physical,
        PhysicalSize::new(1400, 900)
    );
    assert_eq!(session.window_snapshot(), session.surface_snapshot());

    let before = session.window_snapshot().unwrap().clone();
    for scale in [f64::NAN, 0.0, -2.0, f64::INFINITY] {
        let error = session
            .submit_scale_factor(scale)
            .expect_err("invalid scale");
        assert!(matches!(
            error.category,
            ErrorCategory::InvalidConfiguration | ErrorCategory::Surface
        ));
        assert_eq!(session.window_snapshot(), Some(&before));
    }

    session
        .submit_metrics(PhysicalSize::new(0, 0), 2.0)
        .unwrap();
    assert_eq!(
        session.window_snapshot().unwrap().physical,
        PhysicalSize::new(0, 0)
    );
    session
        .submit_metrics(PhysicalSize::new(1000, 700), 1.5)
        .unwrap();
    assert_eq!(
        session.window_snapshot().unwrap(),
        session.surface_snapshot().unwrap()
    );
    assert_eq!(
        session.window_snapshot().unwrap().logical_width(),
        1000.0 / 1.5
    );
    assert!(session
        .events()
        .iter()
        .any(|event| matches!(event, WindowEvent::ZeroSized(_))));
    assert!(session
        .events()
        .iter()
        .any(|event| matches!(event, WindowEvent::Restored(_))));
}

#[test]
fn metrics_apply_failure_cleans_once_and_enters_failed() {
    let mut adapter = FaultAdapter::default().available(true, true);
    adapter.fail_apply = Some(WindowError::new(ErrorCategory::Surface, "apply failed"));
    let mut session = WindowSession::new(config(Some(BackendKind::Cpu)), adapter);
    session.start().unwrap();
    let before = session.window_snapshot().unwrap().clone();
    let error = session
        .submit_physical_size(PhysicalSize::new(11, 12))
        .expect_err("apply failure");
    assert_eq!(error.category, ErrorCategory::Surface);
    assert_eq!(session.state(), LifecycleState::Failed);
    assert_eq!(session.window_snapshot(), Some(&before));
    assert_eq!(session.resource_snapshot().total.active, 0);
    assert_eq!(session.cleanup_invocations(), 1);
}

#[test]
fn repeated_close_is_idempotent_and_terminal_operations_have_no_side_effects() {
    let mut session = WindowSession::new(
        config(Some(BackendKind::Cpu)),
        FaultAdapter::default().available(true, true),
    );
    session.start().unwrap();
    session.request_close().unwrap();
    let after_first = (
        session.state(),
        session.events().to_vec(),
        session.resource_snapshot(),
        session.cleanup_invocations(),
    );
    session.native_close_requested().unwrap();
    session.request_close().unwrap();
    assert_eq!(session.state(), after_first.0);
    assert_eq!(session.events(), after_first.1.as_slice());
    assert_eq!(session.resource_snapshot(), after_first.2);
    assert_eq!(session.cleanup_invocations(), after_first.3);

    session.confirm_stop().unwrap();
    let stopped = (
        session.state(),
        session.events().to_vec(),
        session.resource_snapshot(),
        session.window_snapshot().cloned(),
        session.cleanup_invocations(),
    );
    session.request_close().unwrap();
    assert_eq!(session.state(), LifecycleState::Stopped);
    assert_eq!(session.events(), stopped.1.as_slice());
    assert_eq!(session.resource_snapshot(), stopped.2);
    assert_eq!(session.window_snapshot().cloned(), stopped.3);
    assert_eq!(session.cleanup_invocations(), stopped.4);
    assert_eq!(
        session.start().expect_err("restart").category,
        ErrorCategory::InvalidTransition
    );
    assert_eq!(
        session
            .submit_physical_size(PhysicalSize::new(1, 1))
            .expect_err("terminal metric")
            .category,
        ErrorCategory::InvalidTransition
    );
    assert_eq!(
        session
            .fail(WindowError::new(ErrorCategory::EventLoop, "late error"))
            .expect_err("late fatal")
            .category,
        ErrorCategory::InvalidTransition
    );
}
