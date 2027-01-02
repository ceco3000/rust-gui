//! Isolated macOS adapter for RGUI single-window lifecycle contracts.

pub mod translate;

use std::collections::BTreeSet;

use rgui_window::{
    BackendKind, ErrorCategory, LifecycleState, MetricSnapshot, ResourceCounts, ResourceKind,
    WindowError, WindowEvent,
};

#[cfg(not(target_os = "macos"))]
use translate::PlatformError;

#[cfg(target_os = "macos")]
mod macos;

pub const WINDOW_SMOKE_TITLE: &str = "RGUI M1-D1 single-window smoke";

#[derive(Debug, Clone, PartialEq)]
pub struct WindowSmokeReport {
    pub backend: BackendKind,
    pub title: String,
    pub initial_metrics: MetricSnapshot,
    pub observed_metrics: Vec<MetricSnapshot>,
    pub events: Vec<WindowEvent>,
    pub state_trace: Vec<LifecycleState>,
    pub resource_counts: ResourceCounts,
    pub release_order: Vec<ResourceKind>,
    pub cleanup_invocations: usize,
    pub cleanup_succeeded: bool,
    pub pixels_presented: bool,
    pub screenshot: Option<String>,
}

#[derive(Debug, Clone)]
pub enum BackendAvailability {
    Available,
    Unavailable(WindowError),
}

pub fn run_window_smoke(
    backend: BackendKind,
    availability: BackendAvailability,
) -> Result<WindowSmokeReport, WindowError> {
    #[cfg(target_os = "macos")]
    {
        macos::run_window_smoke(backend, availability)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (backend, availability);
        Err(translate::map_platform_error(PlatformError::new(
            rgui_window::ErrorCategory::UnsupportedPlatformOrEnvironment,
            "single-window smoke is only available on macOS with a WindowServer session",
        )))
    }
}

pub fn validate_window_smoke_report(report: &WindowSmokeReport) -> Result<(), WindowError> {
    let invalid = |message: &str| {
        Err(WindowError::new(
            ErrorCategory::InvalidConfiguration,
            message,
        ))
    };

    if report.title != WINDOW_SMOKE_TITLE {
        return invalid("window smoke report has an unexpected native window title");
    }
    if report.pixels_presented {
        return invalid("M1-D1 window smoke must not present pixels");
    }
    if report.screenshot.is_some() {
        return invalid("M1-D1 window smoke must not claim screenshot evidence");
    }

    let expected_states = [
        LifecycleState::Starting,
        LifecycleState::Running,
        LifecycleState::CloseRequested,
        LifecycleState::Stopping,
        LifecycleState::Stopped,
    ];
    if report.state_trace != expected_states {
        return invalid("window smoke state trace does not match the approved lifecycle path");
    }
    if report.cleanup_invocations != 1 || !report.cleanup_succeeded {
        return invalid("window smoke must complete exactly one successful cleanup");
    }
    if report.resource_counts.created != 4
        || report.resource_counts.released != 4
        || report.resource_counts.active != 0
        || !report.resource_counts.is_conserved()
    {
        return invalid("window smoke resource ledger is not conserved");
    }

    let expected_release_order = [
        ResourceKind::Backend,
        ResourceKind::Surface,
        ResourceKind::Window,
        ResourceKind::EventLoop,
    ];
    if report.release_order != expected_release_order {
        return invalid("window smoke resources were not released in reverse creation order");
    }

    report.initial_metrics.validate()?;
    if report.initial_metrics.physical.is_zero() {
        return invalid("window smoke initial metrics must be non-zero");
    }

    for snapshot in &report.observed_metrics {
        snapshot.validate()?;
    }
    let distinct_observed = report
        .observed_metrics
        .iter()
        .filter(|snapshot| !snapshot.physical.is_zero())
        .map(metric_key)
        .collect::<BTreeSet<_>>();
    if distinct_observed.len() < 2 {
        return invalid("window smoke must observe at least two distinct non-zero metrics");
    }

    let ready_count = report
        .events
        .iter()
        .filter(|event| matches!(event, WindowEvent::Ready(_)))
        .count();
    let close_count = report
        .events
        .iter()
        .filter(|event| event.is_close_requested())
        .count();
    let distinct_resize_events = report
        .events
        .iter()
        .filter_map(|event| match event {
            WindowEvent::Resized(snapshot) | WindowEvent::MetricsChanged(snapshot) => {
                (!snapshot.physical.is_zero()).then(|| metric_key(snapshot))
            }
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    if ready_count != 1 || close_count != 1 || distinct_resize_events.len() < 2 {
        return invalid(
            "window smoke events must contain one ready, two distinct resize observations, and one close request",
        );
    }

    Ok(())
}

fn metric_key(snapshot: &MetricSnapshot) -> (u32, u32, u64) {
    (
        snapshot.physical.width,
        snapshot.physical.height,
        snapshot.scale_factor.to_bits(),
    )
}

#[cfg(test)]
mod tests {
    use super::{validate_window_smoke_report, WindowSmokeReport, WINDOW_SMOKE_TITLE};
    use rgui_window::{
        BackendKind, LifecycleState, LogicalSize, MetricSnapshot, ResourceCounts, ResourceKind,
        WindowEvent,
    };

    fn snapshot(width: f64, height: f64) -> MetricSnapshot {
        MetricSnapshot::from_logical_and_scale(LogicalSize::new(width, height), 2.0).unwrap()
    }

    fn valid_report() -> WindowSmokeReport {
        let initial = snapshot(640.0, 420.0);
        let first_resize = snapshot(800.0, 520.0);
        let second_resize = snapshot(1024.0, 640.0);
        WindowSmokeReport {
            backend: BackendKind::Cpu,
            title: WINDOW_SMOKE_TITLE.to_owned(),
            initial_metrics: initial.clone(),
            observed_metrics: vec![initial.clone(), first_resize.clone(), second_resize.clone()],
            events: vec![
                WindowEvent::Ready(initial),
                WindowEvent::Resized(first_resize),
                WindowEvent::Resized(second_resize),
                WindowEvent::CloseRequested,
            ],
            state_trace: vec![
                LifecycleState::Starting,
                LifecycleState::Running,
                LifecycleState::CloseRequested,
                LifecycleState::Stopping,
                LifecycleState::Stopped,
            ],
            resource_counts: ResourceCounts {
                created: 4,
                resolved: 0,
                active: 0,
                released: 4,
                duplicate_release_rejections: 0,
            },
            release_order: vec![
                ResourceKind::Backend,
                ResourceKind::Surface,
                ResourceKind::Window,
                ResourceKind::EventLoop,
            ],
            cleanup_invocations: 1,
            cleanup_succeeded: true,
            pixels_presented: false,
            screenshot: None,
        }
    }

    #[test]
    fn accepts_a_complete_m1_d1_smoke_report() {
        assert_eq!(validate_window_smoke_report(&valid_report()), Ok(()));
    }

    #[test]
    fn rejects_presentation_screenshot_or_resource_leak_claims() {
        let mut presented = valid_report();
        presented.pixels_presented = true;
        assert!(validate_window_smoke_report(&presented).is_err());

        let mut screenshot = valid_report();
        screenshot.screenshot = Some("fake.png".to_owned());
        assert!(validate_window_smoke_report(&screenshot).is_err());

        let mut leaked = valid_report();
        leaked.resource_counts.active = 1;
        leaked.resource_counts.released = 3;
        assert!(validate_window_smoke_report(&leaked).is_err());
    }

    #[test]
    fn rejects_wrong_lifecycle_order_or_duplicate_close_events() {
        let mut reversed = valid_report();
        reversed.state_trace.swap(2, 3);
        assert!(validate_window_smoke_report(&reversed).is_err());

        let mut duplicate_close = valid_report();
        duplicate_close.events.push(WindowEvent::CloseRequested);
        assert!(validate_window_smoke_report(&duplicate_close).is_err());
    }
}
