use crate::metrics::validate_scale_factor;
use crate::{ErrorCategory, LogicalSize, MetricSnapshot, WindowError};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BackendKind {
    Cpu,
    Gpu,
}

impl BackendKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowConfig {
    pub title: String,
    pub initial_logical_size: LogicalSize,
    pub scale_factor: f64,
    pub backend: Option<BackendKind>,
}

impl WindowConfig {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        initial_logical_size: LogicalSize,
        scale_factor: f64,
        backend: Option<BackendKind>,
    ) -> Self {
        Self {
            title: title.into(),
            initial_logical_size,
            scale_factor,
            backend,
        }
    }

    pub(crate) fn validate(&self) -> Result<(MetricSnapshot, BackendKind), WindowError> {
        self.initial_logical_size.validate_initial()?;
        validate_scale_factor(self.scale_factor)?;
        let backend = self.backend.ok_or_else(|| {
            WindowError::new(
                ErrorCategory::InvalidConfiguration,
                "window configuration must explicitly select cpu or gpu",
            )
        })?;
        let snapshot =
            MetricSnapshot::from_logical_and_scale(self.initial_logical_size, self.scale_factor)?;
        Ok((snapshot, backend))
    }
}
