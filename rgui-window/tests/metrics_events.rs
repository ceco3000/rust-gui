use rgui_window::{ErrorCategory, LogicalSize, MetricSnapshot, PhysicalSize, WindowEvent};

#[test]
fn physical_and_scale_publish_one_consistent_snapshot_and_derive_logical_size() {
    let snapshot =
        MetricSnapshot::from_physical_and_scale(PhysicalSize::new(1280, 720), 2.0).unwrap();
    assert_eq!(snapshot.physical, PhysicalSize::new(1280, 720));
    assert_eq!(snapshot.logical, LogicalSize::new(640.0, 360.0));
    assert_eq!(snapshot.scale_factor, 2.0);
    assert_eq!(snapshot.logical_width(), 640.0);
    assert_eq!(snapshot.logical_height(), 360.0);

    let resized = snapshot
        .with_physical_and_scale(PhysicalSize::new(1440, 900), 3.0)
        .unwrap();
    assert_eq!(resized.logical, LogicalSize::new(480.0, 300.0));
    assert_eq!(resized.scale_factor, 3.0);
}

#[test]
fn invalid_scale_is_rejected_without_mutating_previous_snapshot() {
    let previous =
        MetricSnapshot::from_physical_and_scale(PhysicalSize::new(800, 600), 2.0).unwrap();
    for scale in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -1.0,
        f64::MIN_POSITIVE / 2.0,
    ] {
        let error = previous
            .with_physical_and_scale(PhysicalSize::new(100, 100), scale)
            .expect_err("invalid scale must be rejected");
        assert_eq!(error.category, ErrorCategory::InvalidConfiguration);
    }
    assert_eq!(previous.physical, PhysicalSize::new(800, 600));
    assert_eq!(previous.logical, LogicalSize::new(400.0, 300.0));
}

#[test]
fn zero_physical_dimensions_are_valid_transient_and_recover() {
    for physical in [
        PhysicalSize::new(0, 100),
        PhysicalSize::new(100, 0),
        PhysicalSize::new(0, 0),
    ] {
        let zero = MetricSnapshot::from_physical_and_scale(physical, 2.0).unwrap();
        assert_eq!(zero.physical, physical);
        assert_eq!(zero.logical.width, physical.width as f64 / 2.0);
        assert_eq!(zero.logical.height, physical.height as f64 / 2.0);
        assert_eq!(zero.logical_width(), physical.width as f64 / 2.0);
    }
    let restored =
        MetricSnapshot::from_physical_and_scale(PhysicalSize::new(1024, 768), 1.5).unwrap();
    assert_eq!(restored.logical.width, 1024.0 / 1.5);
    assert_eq!(restored.logical.height, 768.0 / 1.5);
}

#[test]
fn initial_logical_configuration_rejects_zero_nonfinite_and_overflow() {
    for logical in [
        LogicalSize::new(0.0, 100.0),
        LogicalSize::new(100.0, 0.0),
        LogicalSize::new(-1.0, 100.0),
        LogicalSize::new(f64::NAN, 100.0),
        LogicalSize::new(f64::INFINITY, 100.0),
    ] {
        let error = logical
            .validate_initial()
            .expect_err("invalid logical size");
        assert_eq!(error.category, ErrorCategory::InvalidConfiguration);
    }
    assert_eq!(
        MetricSnapshot::from_logical_and_scale(LogicalSize::new(640.0, 400.0), 2.0)
            .unwrap()
            .physical,
        PhysicalSize::new(1280, 800)
    );
    assert_eq!(
        MetricSnapshot::from_logical_and_scale(LogicalSize::new(1.0e20, 100.0), 1.0)
            .expect_err("overflowing physical conversion")
            .category,
        ErrorCategory::InvalidConfiguration
    );
}

#[test]
fn lifecycle_events_are_narrow_and_carry_atomic_snapshots() {
    let first = MetricSnapshot::from_physical_and_scale(PhysicalSize::new(640, 400), 2.0).unwrap();
    let second = MetricSnapshot::from_physical_and_scale(PhysicalSize::new(800, 600), 2.0).unwrap();
    let events = [
        WindowEvent::Ready(first.clone()),
        WindowEvent::Resized(second.clone()),
        WindowEvent::ScaleChanged(second.with_scale_factor(1.0).unwrap()),
        WindowEvent::MetricsChanged(second.clone()),
        WindowEvent::ZeroSized(
            MetricSnapshot::from_physical_and_scale(PhysicalSize::new(0, 0), 2.0).unwrap(),
        ),
        WindowEvent::Restored(second.clone()),
        WindowEvent::CloseRequested,
    ];
    for event in &events {
        let _: &WindowEvent = event;
    }
    assert_eq!(events[0].snapshot(), Some(&first));
    assert!(events[6].is_close_requested());
}
