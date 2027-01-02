use std::error::Error;

use rgui_platform_macos::translate::{
    map_platform_error, translate_metrics_points, CloseNormalizer, MetricTracker, PlatformError,
};
#[cfg(not(target_os = "macos"))]
use rgui_platform_macos::{run_window_smoke, BackendAvailability};
#[cfg(not(target_os = "macos"))]
use rgui_window::BackendKind;
use rgui_window::{ErrorCategory, LogicalSize, MetricSnapshot, PhysicalSize, WindowEvent};

fn initial_snapshot() -> MetricSnapshot {
    translate_metrics_points(640.0, 420.0, 2.0).expect("initial metrics must translate")
}

#[test]
fn translates_points_and_scale_to_one_consistent_metric_snapshot() {
    let snapshot = translate_metrics_points(640.0, 420.0, 2.0).unwrap();

    assert_eq!(snapshot.physical, PhysicalSize::new(1280, 840));
    assert_eq!(snapshot.logical, LogicalSize::new(640.0, 420.0));
    assert_eq!(snapshot.scale_factor, 2.0);
    assert_eq!(snapshot.validate(), Ok(()));
}

#[test]
fn composite_metric_change_is_published_once_as_the_final_snapshot() {
    let mut tracker = MetricTracker::new(initial_snapshot()).unwrap();

    let published = tracker.try_apply(700.5, 451.25, 2.0).unwrap();

    assert_eq!(
        published,
        Some(translate_metrics_points(700.5, 451.25, 2.0).unwrap())
    );
    let snapshot = tracker.current();
    assert_eq!(snapshot.physical, PhysicalSize::new(1401, 903));
    assert_eq!(snapshot.scale_factor, 2.0);
    assert_eq!(snapshot.validate(), Ok(()));
}

#[test]
fn unchanged_observation_does_not_publish_a_duplicate_snapshot() {
    let mut tracker = MetricTracker::new(initial_snapshot()).unwrap();

    assert_eq!(tracker.try_apply(640.0, 420.0, 2.0), Ok(None));
    assert_eq!(tracker.current(), &initial_snapshot());
}

#[test]
fn zero_sized_transient_is_valid_and_then_restores() {
    let mut tracker = MetricTracker::new(initial_snapshot()).unwrap();

    let zero = tracker.try_apply(0.0, 0.0, 2.0).unwrap();
    assert_eq!(zero, Some(translate_metrics_points(0.0, 0.0, 2.0).unwrap()));
    assert!(tracker.current().physical.is_zero());

    let restored = tracker.try_apply(480.0, 320.0, 2.0).unwrap();
    assert_eq!(
        restored.and_then(|snapshot| WindowEvent::Restored(snapshot).snapshot().cloned()),
        Some(translate_metrics_points(480.0, 320.0, 2.0).unwrap())
    );
    assert!(!tracker.current().physical.is_zero());
}

#[test]
fn invalid_observations_keep_the_last_valid_snapshot() {
    let mut tracker = MetricTracker::new(initial_snapshot()).unwrap();
    let previous = tracker.current().clone();

    for (width, height, scale) in [
        (f64::NAN, 420.0, 2.0),
        (640.0, f64::INFINITY, 2.0),
        (-1.0, 420.0, 2.0),
        (640.0, 420.0, 0.0),
        (640.0, 420.0, -1.0),
        (f64::MAX, 420.0, 2.0),
    ] {
        let error = tracker.try_apply(width, height, scale).unwrap_err();
        assert_eq!(error.category, ErrorCategory::InvalidConfiguration);
        assert_eq!(tracker.current(), &previous);
    }
}

#[test]
fn native_close_is_normalized_exactly_once() {
    let mut normalizer = CloseNormalizer::new();

    assert_eq!(normalizer.normalize(false), None);
    assert_eq!(
        normalizer.normalize(true),
        Some(WindowEvent::CloseRequested)
    );
    assert_eq!(normalizer.normalize(true), None);
    assert_eq!(normalizer.normalize(false), None);
    assert!(normalizer.has_emitted());
}

#[test]
fn platform_errors_keep_category_message_and_source_chain() {
    let error = map_platform_error(
        PlatformError::new(ErrorCategory::Surface, "surface observation failed")
            .with_cause("display link did not report a backing scale"),
    );

    assert_eq!(error.category, ErrorCategory::Surface);
    assert_eq!(error.primary_category, None);
    assert_eq!(
        error.root_cause_message(),
        "display link did not report a backing scale"
    );
    assert_eq!(
        error.source().map(ToString::to_string).as_deref(),
        Some("display link did not report a backing scale")
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn non_macos_environment_returns_structured_unsupported_error() {
    let error = run_window_smoke(BackendKind::Cpu, BackendAvailability::Available).unwrap_err();
    assert_eq!(
        error.category,
        ErrorCategory::UnsupportedPlatformOrEnvironment
    );
}
