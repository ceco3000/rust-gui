use crate::{
    can_transition, transition, CleanupReport, ErrorCategory, LifecycleState, MetricSnapshot,
    PhysicalSize, ResourceKind, ResourceLedger, ResourceLedgerSnapshot, WindowAdapter,
    WindowConfig, WindowError, WindowEvent,
};

pub struct WindowSession<A> {
    config: WindowConfig,
    adapter: A,
    state: LifecycleState,
    state_trace: Vec<LifecycleState>,
    events: Vec<WindowEvent>,
    ledger: ResourceLedger,
    window_snapshot: Option<MetricSnapshot>,
    surface_snapshot: Option<MetricSnapshot>,
    cleanup_invocations: usize,
}

impl<A: WindowAdapter> WindowSession<A> {
    #[must_use]
    pub fn new(config: WindowConfig, adapter: A) -> Self {
        let session_id = adapter.session_id();
        Self {
            config,
            adapter,
            state: LifecycleState::Starting,
            state_trace: vec![LifecycleState::Starting],
            events: Vec::new(),
            ledger: ResourceLedger::new(session_id),
            window_snapshot: None,
            surface_snapshot: None,
            cleanup_invocations: 0,
        }
    }

    pub fn start(&mut self) -> Result<(), WindowError> {
        if self.state != LifecycleState::Starting {
            return Err(WindowError::invalid_transition(
                self.state,
                LifecycleState::Running,
            ));
        }

        let (initial_metrics, backend) = match self.config.validate() {
            Ok(validated) => validated,
            Err(error) => return Err(self.fail_without_event(error)),
        };

        if let Err(error) = self.adapter.create_event_loop() {
            return Err(self.fail_without_event(error));
        }
        self.ledger.allocate(ResourceKind::EventLoop);

        if let Err(error) = self.adapter.create_window(&self.config, &initial_metrics) {
            return Err(self.fail_without_event(error));
        }
        self.ledger.allocate(ResourceKind::Window);

        if let Err(error) = self.adapter.create_surface(&initial_metrics) {
            return Err(self.fail_without_event(error));
        }
        self.ledger.allocate(ResourceKind::Surface);

        if let Err(error) = self.adapter.create_backend(backend) {
            return Err(self.fail_without_event(error));
        }
        self.ledger.allocate(ResourceKind::Backend);

        self.window_snapshot = Some(initial_metrics.clone());
        self.surface_snapshot = Some(initial_metrics.clone());
        self.transition_to(LifecycleState::Running)?;
        self.events.push(WindowEvent::Ready(initial_metrics));
        Ok(())
    }

    #[must_use]
    pub const fn state(&self) -> LifecycleState {
        self.state
    }

    #[must_use]
    pub fn state_trace(&self) -> &[LifecycleState] {
        &self.state_trace
    }

    #[must_use]
    pub fn events(&self) -> &[WindowEvent] {
        &self.events
    }

    #[must_use]
    pub fn resource_snapshot(&self) -> ResourceLedgerSnapshot {
        self.ledger.snapshot()
    }

    #[must_use]
    pub fn window_snapshot(&self) -> Option<&MetricSnapshot> {
        self.window_snapshot.as_ref()
    }

    #[must_use]
    pub fn surface_snapshot(&self) -> Option<&MetricSnapshot> {
        self.surface_snapshot.as_ref()
    }

    #[must_use]
    pub const fn cleanup_invocations(&self) -> usize {
        self.cleanup_invocations
    }

    #[must_use]
    pub const fn adapter(&self) -> &A {
        &self.adapter
    }

    pub fn request_close(&mut self) -> Result<(), WindowError> {
        match self.state {
            LifecycleState::CloseRequested
            | LifecycleState::Stopping
            | LifecycleState::Stopped
            | LifecycleState::Failed => Ok(()),
            LifecycleState::Starting | LifecycleState::Running => {
                self.transition_to(LifecycleState::CloseRequested)?;
                self.events.push(WindowEvent::CloseRequested);
                Ok(())
            }
        }
    }

    pub fn native_close_requested(&mut self) -> Result<(), WindowError> {
        self.request_close()
    }

    pub fn confirm_stop(&mut self) -> Result<(), WindowError> {
        if self.state != LifecycleState::CloseRequested {
            return Err(WindowError::invalid_transition(
                self.state,
                LifecycleState::Stopping,
            ));
        }

        self.transition_to(LifecycleState::Stopping)?;
        let report = self.cleanup_resources();
        if report.succeeded() {
            self.transition_to(LifecycleState::Stopped)?;
            Ok(())
        } else {
            self.transition_to(LifecycleState::Failed)?;
            Err(WindowError::cleanup(None, report))
        }
    }

    pub fn submit_physical_size(&mut self, physical: PhysicalSize) -> Result<(), WindowError> {
        self.require_running()?;
        let current = self
            .window_snapshot
            .as_ref()
            .ok_or_else(missing_snapshot_error)?
            .clone();
        self.submit_metrics_in_running(physical, current.scale_factor)
    }

    pub fn submit_scale_factor(&mut self, scale_factor: f64) -> Result<(), WindowError> {
        self.require_running()?;
        let current = self
            .window_snapshot
            .as_ref()
            .ok_or_else(missing_snapshot_error)?
            .clone();
        let next = MetricSnapshot::from_physical_and_scale(current.physical, scale_factor)?;
        self.apply_and_publish_metrics(next)
    }

    pub fn submit_metrics(
        &mut self,
        physical: PhysicalSize,
        scale_factor: f64,
    ) -> Result<(), WindowError> {
        self.require_running()?;
        let next = MetricSnapshot::from_physical_and_scale(physical, scale_factor)?;
        self.apply_and_publish_metrics(next)
    }

    pub fn fail(&mut self, error: WindowError) -> Result<(), WindowError> {
        if !can_transition(self.state, LifecycleState::Failed) {
            return Err(WindowError::invalid_transition(
                self.state,
                LifecycleState::Failed,
            ));
        }

        self.transition_to(LifecycleState::Failed)?;
        self.events.push(WindowEvent::FatalError(error.clone()));
        let report = self.cleanup_resources();
        if report.succeeded() {
            Ok(())
        } else {
            Err(WindowError::cleanup(Some(error), report))
        }
    }

    pub fn drain_events(&mut self) -> Result<Vec<WindowEvent>, WindowError> {
        if self.state != LifecycleState::Running {
            return Ok(Vec::new());
        }

        let pending = match self.adapter.drain_events() {
            Ok(events) => events,
            Err(error) => return Err(self.fail_runtime_without_event(error)),
        };

        let mut accepted = Vec::new();
        for event in pending {
            if self.state.is_terminal() {
                break;
            }
            match event {
                WindowEvent::CloseRequested => {
                    if matches!(
                        self.state,
                        LifecycleState::Starting
                            | LifecycleState::Running
                            | LifecycleState::CloseRequested
                    ) {
                        let before = self.events.len();
                        self.request_close()?;
                        if self.events.len() > before {
                            accepted.push(WindowEvent::CloseRequested);
                        }
                    }
                }
                WindowEvent::FatalError(error) => {
                    if matches!(
                        self.state,
                        LifecycleState::Starting
                            | LifecycleState::Running
                            | LifecycleState::CloseRequested
                    ) {
                        return Err(self.fail_runtime_with_event(error));
                    }
                }
                event @ (WindowEvent::Ready(_)
                | WindowEvent::Resized(_)
                | WindowEvent::ScaleChanged(_)
                | WindowEvent::MetricsChanged(_)
                | WindowEvent::ZeroSized(_)
                | WindowEvent::Restored(_)) => {
                    if self.state == LifecycleState::Running {
                        if let Some(snapshot) = event.snapshot() {
                            if let Err(error) = snapshot.validate() {
                                return Err(self.fail_runtime_with_event(error));
                            }
                            self.window_snapshot = Some(snapshot.clone());
                            self.surface_snapshot = Some(snapshot.clone());
                        }
                        self.events.push(event.clone());
                        accepted.push(event);
                    }
                }
            }
        }
        Ok(accepted)
    }

    fn require_running(&self) -> Result<(), WindowError> {
        if self.state == LifecycleState::Running {
            Ok(())
        } else {
            Err(WindowError::invalid_transition(
                self.state,
                LifecycleState::Running,
            ))
        }
    }

    fn submit_metrics_in_running(
        &mut self,
        physical: PhysicalSize,
        scale_factor: f64,
    ) -> Result<(), WindowError> {
        let next = MetricSnapshot::from_physical_and_scale(physical, scale_factor)?;
        self.apply_and_publish_metrics(next)
    }

    fn apply_and_publish_metrics(&mut self, next: MetricSnapshot) -> Result<(), WindowError> {
        if let Err(error) = self.adapter.apply_metrics(&next) {
            return Err(self.fail_runtime_without_event(error));
        }

        let previous = self
            .window_snapshot
            .as_ref()
            .ok_or_else(missing_snapshot_error)?
            .clone();
        self.window_snapshot = Some(next.clone());
        self.surface_snapshot = Some(next.clone());
        if let Some(event) = classify_metric_event(&previous, &next) {
            self.events.push(event);
        }
        Ok(())
    }

    fn fail_without_event(&mut self, primary: WindowError) -> WindowError {
        let _ = transition(self.state, LifecycleState::Failed);
        self.state = LifecycleState::Failed;
        self.state_trace.push(LifecycleState::Failed);
        let report = self.cleanup_resources();
        WindowError::cleanup(Some(primary), report)
    }

    fn fail_runtime_without_event(&mut self, primary: WindowError) -> WindowError {
        let _ = transition(self.state, LifecycleState::Failed);
        self.state = LifecycleState::Failed;
        self.state_trace.push(LifecycleState::Failed);
        let report = self.cleanup_resources();
        WindowError::cleanup(Some(primary), report)
    }

    fn fail_runtime_with_event(&mut self, primary: WindowError) -> WindowError {
        let _ = transition(self.state, LifecycleState::Failed);
        self.state = LifecycleState::Failed;
        self.state_trace.push(LifecycleState::Failed);
        self.events.push(WindowEvent::FatalError(primary.clone()));
        let report = self.cleanup_resources();
        WindowError::cleanup(Some(primary), report)
    }

    fn cleanup_resources(&mut self) -> CleanupReport {
        self.cleanup_invocations += 1;
        let adapter = &mut self.adapter;
        self.ledger
            .release_best_effort(|handle| adapter.release(handle))
    }

    fn transition_to(&mut self, target: LifecycleState) -> Result<(), WindowError> {
        let next = transition(self.state, target)?;
        self.state = next;
        self.state_trace.push(next);
        Ok(())
    }
}

fn missing_snapshot_error() -> WindowError {
    WindowError::new(
        ErrorCategory::InvalidTransition,
        "window session has no published metric snapshot",
    )
}

fn classify_metric_event(previous: &MetricSnapshot, next: &MetricSnapshot) -> Option<WindowEvent> {
    let size_changed = previous.physical != next.physical;
    let scale_changed = previous.scale_factor != next.scale_factor;
    if !previous.physical.is_zero() && next.physical.is_zero() {
        return Some(WindowEvent::ZeroSized(next.clone()));
    }
    if previous.physical.is_zero() && !next.physical.is_zero() {
        return Some(WindowEvent::Restored(next.clone()));
    }
    match (size_changed, scale_changed) {
        (true, true) => Some(WindowEvent::MetricsChanged(next.clone())),
        (true, false) => Some(WindowEvent::Resized(next.clone())),
        (false, true) => Some(WindowEvent::ScaleChanged(next.clone())),
        (false, false) => None,
    }
}
