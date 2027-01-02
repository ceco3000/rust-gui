use rgui_window::{
    CleanupFailure, CleanupReport, ErrorCategory, ResourceHandle, ResourceKind, WindowError,
};

#[test]
fn every_public_error_category_is_stable_readable_and_an_error() {
    let categories = [
        ErrorCategory::InvalidConfiguration,
        ErrorCategory::InvalidTransition,
        ErrorCategory::PlatformInit,
        ErrorCategory::EventLoop,
        ErrorCategory::Surface,
        ErrorCategory::BackendUnavailable,
        ErrorCategory::UnknownResource,
        ErrorCategory::StaleResource,
        ErrorCategory::Cleanup,
        ErrorCategory::UnsupportedPlatformOrEnvironment,
    ];

    for category in categories {
        let error = WindowError::new(category, "synthetic failure").with_source("root cause");
        assert_eq!(error.category, category);
        assert!(!error.to_string().trim().is_empty());
        assert!(error.to_string().contains("synthetic failure"));
        let source = std::error::Error::source(&error).expect("source must be retained");
        assert!(source.to_string().contains("root cause"));
        let _: &dyn std::error::Error = &error;
    }
}

#[test]
fn cleanup_aggregation_preserves_primary_category_failure_identity_and_released_count() {
    let handle = ResourceHandle::new(7, ResourceKind::Window, 1);
    let primary = WindowError::new(ErrorCategory::PlatformInit, "cannot initialize AppKit")
        .with_source("WindowServer unavailable");
    let cleanup_error = WindowError::new(ErrorCategory::Cleanup, "release callback failed")
        .with_source("native close rejected");
    let report = CleanupReport {
        attempted: 2,
        released: vec![ResourceHandle::new(7, ResourceKind::EventLoop, 1), handle],
        failures: vec![CleanupFailure {
            handle,
            error: cleanup_error,
        }],
        remaining_active: 0,
        duplicate_release_rejections: 0,
    };

    let error = WindowError::cleanup(Some(primary), report.clone());
    assert_eq!(error.category, ErrorCategory::Cleanup);
    assert_eq!(error.primary_category, Some(ErrorCategory::PlatformInit));
    assert_eq!(error.cleanup_report(), Some(&report));
    assert_eq!(report.released_count(), 2);
    assert!(error.to_string().contains("cannot initialize AppKit"));
    assert!(error.to_string().contains("release callback failed"));
    assert!(error
        .root_cause_message()
        .contains("WindowServer unavailable"));
    assert!(std::error::Error::source(&error).is_some());
}

#[test]
fn cleanup_without_primary_source_keeps_cleanup_source_out_of_root_cause() {
    let handle = ResourceHandle::new(7, ResourceKind::Window, 1);
    let primary = WindowError::new(ErrorCategory::Surface, "surface binding failed");
    let cleanup_error = WindowError::new(ErrorCategory::Cleanup, "window release failed")
        .with_source("display link aborted");
    let report = CleanupReport {
        attempted: 1,
        released: vec![handle],
        failures: vec![CleanupFailure {
            handle,
            error: cleanup_error,
        }],
        remaining_active: 0,
        duplicate_release_rejections: 0,
    };

    let error = WindowError::cleanup(Some(primary), report.clone());

    assert_eq!(error.root_cause_message(), "surface binding failed");
    assert!(std::error::Error::source(&error).is_none());
    assert_eq!(error.cleanup_report(), Some(&report));
    assert_eq!(
        report.failures[0].error.root_cause_message(),
        "display link aborted"
    );
}

#[test]
fn cleanup_without_failures_keeps_primary_category() {
    let primary = WindowError::new(ErrorCategory::Surface, "surface creation failed");
    let report = CleanupReport {
        attempted: 1,
        released: vec![ResourceHandle::new(3, ResourceKind::Window, 1)],
        failures: Vec::new(),
        remaining_active: 0,
        duplicate_release_rejections: 0,
    };

    let error = WindowError::cleanup(Some(primary), report.clone());
    assert_eq!(error.category, ErrorCategory::Surface);
    assert_eq!(error.primary_category, Some(ErrorCategory::Surface));
    assert_eq!(error.cleanup_report(), Some(&report));
    assert!(error
        .root_cause_message()
        .contains("surface creation failed"));
}
