use std::error::Error;
use std::fmt;
use std::sync::Arc;

use crate::resource::{ResourceHandle, ResourceKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrorCategory {
    InvalidConfiguration,
    InvalidTransition,
    PlatformInit,
    EventLoop,
    Surface,
    BackendUnavailable,
    UnknownResource,
    StaleResource,
    Cleanup,
    UnsupportedPlatformOrEnvironment,
}

impl ErrorCategory {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidConfiguration => "invalid configuration",
            Self::InvalidTransition => "invalid lifecycle transition",
            Self::PlatformInit => "platform initialization",
            Self::EventLoop => "event loop",
            Self::Surface => "surface",
            Self::BackendUnavailable => "backend unavailable",
            Self::UnknownResource => "unknown resource",
            Self::StaleResource => "stale resource",
            Self::Cleanup => "cleanup",
            Self::UnsupportedPlatformOrEnvironment => "unsupported platform or environment",
        }
    }
}

impl fmt::Display for ErrorCategory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupFailure {
    pub handle: ResourceHandle,
    pub error: WindowError,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CleanupReport {
    pub attempted: usize,
    pub released: Vec<ResourceHandle>,
    pub failures: Vec<CleanupFailure>,
    pub remaining_active: usize,
    pub duplicate_release_rejections: usize,
}

impl CleanupReport {
    #[must_use]
    pub fn released_count(&self) -> usize {
        self.released.len()
    }

    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.failures.is_empty() && self.remaining_active == 0
    }
}

#[derive(Debug, Clone)]
struct SourceMessage {
    message: String,
    cause: Option<Arc<SourceMessage>>,
}

impl SourceMessage {
    fn new(message: String) -> Self {
        Self {
            message,
            cause: None,
        }
    }

    fn root_message(&self) -> &str {
        self.cause
            .as_deref()
            .map_or(self.message.as_str(), Self::root_message)
    }
}

impl fmt::Display for SourceMessage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for SourceMessage {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

#[derive(Debug, Clone)]
pub struct WindowError {
    pub category: ErrorCategory,
    pub primary_category: Option<ErrorCategory>,
    message: String,
    primary_root_cause: Option<String>,
    source: Option<Arc<dyn Error + Send + Sync>>,
    cleanup_report: Option<Box<CleanupReport>>,
}

impl WindowError {
    #[must_use]
    pub fn new(category: ErrorCategory, message: impl Into<String>) -> Self {
        Self {
            category,
            primary_category: None,
            message: message.into(),
            primary_root_cause: None,
            source: None,
            cleanup_report: None,
        }
    }

    #[must_use]
    pub fn with_source<S: ToString>(mut self, source: S) -> Self {
        self.source = Some(Arc::new(SourceMessage::new(source.to_string())));
        self
    }

    #[must_use]
    pub fn with_error_source<E>(mut self, source: E) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        self.source = Some(Arc::new(source));
        self
    }

    #[must_use]
    pub fn cleanup(primary: Option<Self>, report: CleanupReport) -> Self {
        let primary_category = primary.as_ref().map(|error| error.category);
        let primary_root_cause = primary.as_ref().map(WindowError::root_cause_message);
        let category = if report.failures.is_empty() {
            primary_category.unwrap_or(ErrorCategory::Cleanup)
        } else {
            ErrorCategory::Cleanup
        };
        let message = match primary.as_ref() {
            Some(primary) if report.failures.is_empty() => primary.message.clone(),
            Some(primary) => format!(
                "{}; cleanup failed for {} resource(s): {}",
                primary.message,
                report.failures.len(),
                report
                    .failures
                    .iter()
                    .map(|failure| format!(
                        "{:?} generation {}: {}",
                        failure.handle.kind(),
                        failure.handle.generation(),
                        failure.error
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            None => format!(
                "cleanup failed for {} resource(s): {}",
                report.failures.len(),
                report
                    .failures
                    .iter()
                    .map(|failure| failure.error.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        let source = match primary.as_ref() {
            Some(primary) => primary.source.clone(),
            None => report
                .failures
                .first()
                .and_then(|failure| failure.error.source.clone()),
        };
        Self {
            category,
            primary_category,
            message,
            primary_root_cause,
            source,
            cleanup_report: Some(Box::new(report)),
        }
    }

    #[must_use]
    pub fn cleanup_report(&self) -> Option<&CleanupReport> {
        self.cleanup_report.as_deref()
    }

    #[must_use]
    pub fn root_cause_message(&self) -> String {
        self.primary_root_cause.clone().unwrap_or_else(|| {
            self.source
                .as_deref()
                .map(|source| match source.downcast_ref::<SourceMessage>() {
                    Some(message) => message.root_message().to_owned(),
                    None => root_error_message(source),
                })
                .or_else(|| {
                    self.cleanup_report
                        .as_ref()
                        .and_then(|report| report.failures.first())
                        .map(|failure| failure.error.root_cause_message())
                })
                .unwrap_or_else(|| self.message.clone())
        })
    }
}

fn root_error_message(error: &(dyn Error + 'static)) -> String {
    let mut current: &(dyn Error + 'static) = error;
    while let Some(source) = current.source() {
        current = source;
    }
    current.to_string()
}

impl fmt::Display for WindowError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.category, self.message)?;
        if let Some(report) = &self.cleanup_report {
            if !report.failures.is_empty() {
                write!(
                    formatter,
                    " (released {}/{}, {} cleanup failure(s))",
                    report.released_count(),
                    report.attempted,
                    report.failures.len()
                )?;
                for failure in &report.failures {
                    write!(
                        formatter,
                        "; {:?} cleanup failed: {}",
                        failure.handle.kind(),
                        failure.error
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl Error for WindowError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }
}

impl PartialEq for WindowError {
    fn eq(&self, other: &Self) -> bool {
        self.category == other.category
            && self.primary_category == other.primary_category
            && self.message == other.message
            && self.primary_root_cause == other.primary_root_cause
            && self.cleanup_report == other.cleanup_report
            && self.source.as_deref().map(ToString::to_string)
                == other.source.as_deref().map(ToString::to_string)
    }
}

impl Eq for WindowError {}

impl WindowError {
    pub(crate) fn invalid_transition(
        from: crate::LifecycleState,
        to: crate::LifecycleState,
    ) -> Self {
        Self::new(
            ErrorCategory::InvalidTransition,
            format!("cannot transition from {from:?} to {to:?}"),
        )
    }

    pub(crate) fn resource_error(category: ErrorCategory, handle: ResourceHandle) -> Self {
        Self::new(
            category,
            format!(
                "resource {:?} generation {} in session {} is not resolvable as required",
                handle.kind(),
                handle.generation(),
                handle.session_id()
            ),
        )
    }
}

#[allow(dead_code)]
pub(crate) fn resource_kind_label(kind: ResourceKind) -> &'static str {
    match kind {
        ResourceKind::EventLoop => "event loop",
        ResourceKind::Window => "window",
        ResourceKind::Surface => "surface",
        ResourceKind::Backend => "backend",
    }
}
