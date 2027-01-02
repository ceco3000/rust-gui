use rgui_window::{ErrorCategory, LogicalSize, MetricSnapshot, WindowError, WindowEvent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformError {
    pub category: ErrorCategory,
    pub message: String,
    pub cause: Option<String>,
}

impl PlatformError {
    #[must_use]
    pub fn new(category: ErrorCategory, message: impl Into<String>) -> Self {
        Self {
            category,
            message: message.into(),
            cause: None,
        }
    }

    #[must_use]
    pub fn with_cause(mut self, cause: impl Into<String>) -> Self {
        self.cause = Some(cause.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetricTracker {
    current: MetricSnapshot,
}

impl MetricTracker {
    pub fn new(initial: MetricSnapshot) -> Result<Self, WindowError> {
        initial.validate()?;
        Ok(Self { current: initial })
    }

    #[must_use]
    pub fn current(&self) -> &MetricSnapshot {
        &self.current
    }

    pub fn try_apply(
        &mut self,
        width_points: f64,
        height_points: f64,
        scale_factor: f64,
    ) -> Result<Option<MetricSnapshot>, WindowError> {
        let next = translate_metrics_points(width_points, height_points, scale_factor)?;
        if next == self.current {
            Ok(None)
        } else {
            self.current = next.clone();
            Ok(Some(next))
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CloseNormalizer {
    emitted: bool,
}

impl CloseNormalizer {
    #[must_use]
    pub const fn new() -> Self {
        Self { emitted: false }
    }

    pub fn normalize(&mut self, native_close_observed: bool) -> Option<WindowEvent> {
        (native_close_observed && !self.emitted).then(|| {
            self.emitted = true;
            WindowEvent::CloseRequested
        })
    }

    #[must_use]
    pub const fn has_emitted(&self) -> bool {
        self.emitted
    }
}

pub fn translate_metrics_points(
    width_points: f64,
    height_points: f64,
    scale_factor: f64,
) -> Result<MetricSnapshot, WindowError> {
    MetricSnapshot::from_logical_and_scale(
        LogicalSize::new(width_points, height_points),
        scale_factor,
    )
}

#[must_use]
pub fn map_platform_error(error: PlatformError) -> WindowError {
    let mapped = WindowError::new(error.category, error.message);
    error
        .cause
        .map_or(mapped.clone(), |cause| mapped.with_source(cause))
}
