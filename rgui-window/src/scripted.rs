use std::collections::BTreeMap;

use crate::{
    BackendKind, ErrorCategory, MetricSnapshot, ResourceHandle, ResourceKind, WindowAdapter,
    WindowConfig, WindowError, WindowEvent,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptedCall {
    CreateEventLoop,
    CreateWindow,
    CreateSurface,
    BackendCreate(BackendKind),
    ApplyMetrics,
    DrainEvents,
    Release(ResourceHandle),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptedScript {
    native_events: Vec<WindowEvent>,
    event_loop_failure: Option<WindowError>,
    window_failure: Option<WindowError>,
    surface_failure: Option<WindowError>,
    backend_failure: Option<WindowError>,
    cpu_available: bool,
    gpu_available: bool,
    apply_failure: Option<WindowError>,
    drain_failure: Option<WindowError>,
    release_failures: BTreeMap<ResourceKind, WindowError>,
}

impl Default for ScriptedScript {
    fn default() -> Self {
        Self {
            native_events: Vec::new(),
            event_loop_failure: None,
            window_failure: None,
            surface_failure: None,
            backend_failure: None,
            cpu_available: true,
            gpu_available: true,
            apply_failure: None,
            drain_failure: None,
            release_failures: BTreeMap::new(),
        }
    }
}

impl ScriptedScript {
    #[must_use]
    pub fn with_native_events(mut self, events: impl IntoIterator<Item = WindowEvent>) -> Self {
        self.native_events = events.into_iter().collect();
        self
    }

    #[must_use]
    pub fn with_event_loop_failure(mut self, error: WindowError) -> Self {
        self.event_loop_failure = Some(error);
        self
    }

    #[must_use]
    pub fn with_window_failure(mut self, error: WindowError) -> Self {
        self.window_failure = Some(error);
        self
    }

    #[must_use]
    pub fn with_surface_failure(mut self, error: WindowError) -> Self {
        self.surface_failure = Some(error);
        self
    }

    #[must_use]
    pub fn with_backend_failure(mut self, error: WindowError) -> Self {
        self.backend_failure = Some(error);
        self
    }

    #[must_use]
    pub const fn with_backend_availability(mut self, cpu: bool, gpu: bool) -> Self {
        self.cpu_available = cpu;
        self.gpu_available = gpu;
        self
    }

    #[must_use]
    pub fn with_apply_failure(mut self, error: WindowError) -> Self {
        self.apply_failure = Some(error);
        self
    }

    #[must_use]
    pub fn with_drain_failure(mut self, error: WindowError) -> Self {
        self.drain_failure = Some(error);
        self
    }

    #[must_use]
    pub fn with_release_failure(mut self, kind: ResourceKind, error: WindowError) -> Self {
        self.release_failures.insert(kind, error);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScriptedAdapter {
    script: ScriptedScript,
    calls: Vec<ScriptedCall>,
    released: Vec<ResourceHandle>,
    applied: Vec<MetricSnapshot>,
}

impl ScriptedAdapter {
    #[must_use]
    pub fn new(script: ScriptedScript) -> Self {
        Self {
            script,
            calls: Vec::new(),
            released: Vec::new(),
            applied: Vec::new(),
        }
    }

    #[must_use]
    pub fn calls(&self) -> &[ScriptedCall] {
        &self.calls
    }

    #[must_use]
    pub fn released(&self) -> &[ResourceHandle] {
        &self.released
    }

    #[must_use]
    pub fn applied(&self) -> &[MetricSnapshot] {
        &self.applied
    }
}

impl Default for ScriptedAdapter {
    fn default() -> Self {
        Self::new(ScriptedScript::default())
    }
}

impl WindowAdapter for ScriptedAdapter {
    fn create_event_loop(&mut self) -> Result<(), WindowError> {
        self.calls.push(ScriptedCall::CreateEventLoop);
        self.script.event_loop_failure.clone().map_or(Ok(()), Err)
    }

    fn create_window(
        &mut self,
        _config: &WindowConfig,
        _metrics: &MetricSnapshot,
    ) -> Result<(), WindowError> {
        self.calls.push(ScriptedCall::CreateWindow);
        self.script.window_failure.clone().map_or(Ok(()), Err)
    }

    fn create_surface(&mut self, _metrics: &MetricSnapshot) -> Result<(), WindowError> {
        self.calls.push(ScriptedCall::CreateSurface);
        self.script.surface_failure.clone().map_or(Ok(()), Err)
    }

    fn create_backend(&mut self, kind: BackendKind) -> Result<(), WindowError> {
        self.calls.push(ScriptedCall::BackendCreate(kind));
        if let Some(error) = self.script.backend_failure.clone() {
            return Err(error);
        }
        let available = match kind {
            BackendKind::Cpu => self.script.cpu_available,
            BackendKind::Gpu => self.script.gpu_available,
        };
        if available {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::BackendUnavailable,
                format!("scripted {} backend is unavailable", kind.as_str()),
            ))
        }
    }

    fn apply_metrics(&mut self, metrics: &MetricSnapshot) -> Result<(), WindowError> {
        self.calls.push(ScriptedCall::ApplyMetrics);
        if let Some(error) = self.script.apply_failure.clone() {
            return Err(error);
        }
        self.applied.push(metrics.clone());
        Ok(())
    }

    fn drain_events(&mut self) -> Result<Vec<WindowEvent>, WindowError> {
        self.calls.push(ScriptedCall::DrainEvents);
        if let Some(error) = self.script.drain_failure.clone() {
            return Err(error);
        }
        Ok(std::mem::take(&mut self.script.native_events))
    }

    fn release(&mut self, handle: ResourceHandle) -> Result<(), WindowError> {
        self.calls.push(ScriptedCall::Release(handle));
        self.released.push(handle);
        self.script
            .release_failures
            .get(&handle.kind())
            .cloned()
            .map_or(Ok(()), Err)
    }
}
