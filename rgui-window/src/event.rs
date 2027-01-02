use crate::{MetricSnapshot, WindowError};

#[derive(Debug, Clone, PartialEq)]
pub enum WindowEvent {
    Ready(MetricSnapshot),
    Resized(MetricSnapshot),
    ScaleChanged(MetricSnapshot),
    MetricsChanged(MetricSnapshot),
    ZeroSized(MetricSnapshot),
    Restored(MetricSnapshot),
    CloseRequested,
    FatalError(WindowError),
}

impl WindowEvent {
    #[must_use]
    pub const fn snapshot(&self) -> Option<&MetricSnapshot> {
        match self {
            Self::Ready(snapshot)
            | Self::Resized(snapshot)
            | Self::ScaleChanged(snapshot)
            | Self::MetricsChanged(snapshot)
            | Self::ZeroSized(snapshot)
            | Self::Restored(snapshot) => Some(snapshot),
            Self::CloseRequested | Self::FatalError(_) => None,
        }
    }

    #[must_use]
    pub const fn is_close_requested(&self) -> bool {
        matches!(self, Self::CloseRequested)
    }
}
