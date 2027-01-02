use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEventMask, NSScreen, NSViewController, NSWindow,
};
use objc2_foundation::{NSDate, NSSize, NSString};
use rgui_window::{
    BackendKind, ErrorCategory, LogicalSize, MetricSnapshot, ResourceHandle, ResourceKind,
    WindowAdapter, WindowConfig, WindowError, WindowEvent, WindowSession,
};

use crate::translate::{
    map_platform_error, translate_metrics_points, CloseNormalizer, MetricTracker, PlatformError,
};
use crate::{
    validate_window_smoke_report, BackendAvailability, WindowSmokeReport, WINDOW_SMOKE_TITLE,
};

const INITIAL_LOGICAL_WIDTH: f64 = 640.0;
const INITIAL_LOGICAL_HEIGHT: f64 = 420.0;
const RESIZE_STEPS: [(f64, f64); 2] = [(800.0, 520.0), (1024.0, 640.0)];
const TOTAL_TIMEOUT: Duration = Duration::from_secs(5);
const PUMP_SLICE: Duration = Duration::from_millis(20);
const MAX_PUMP_ITERATIONS: usize = 512;
const MAX_DRAIN_CALLS: usize = 4;
const SIZE_TOLERANCE_POINTS: f64 = 0.5;
const DEFAULT_RUN_LOOP_MODE_VALUE: &str = "kCFRunLoopDefaultMode";
static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

fn next_session_id() -> u64 {
    NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed)
}

struct PendingNativeWindow {
    controller: Retained<NSViewController>,
    window: Retained<NSWindow>,
}

impl PendingNativeWindow {
    fn rollback(&self) {
        self.window.orderOut(None);
    }
}

fn complete_pending<T, C, E>(
    pending: T,
    context: &mut C,
    initialize: impl FnOnce(&mut C, &T) -> Result<(), E>,
    commit: impl FnOnce(&mut C, T),
    rollback: impl FnOnce(&T),
) -> Result<(), E> {
    match initialize(context, &pending) {
        Ok(()) => {
            commit(context, pending);
            Ok(())
        }
        Err(error) => {
            rollback(&pending);
            Err(error)
        }
    }
}

struct MacosAdapter {
    session_id: u64,
    main_thread: MainThreadMarker,
    application: Option<Retained<NSApplication>>,
    view_controller: Option<Retained<NSViewController>>,
    window: Option<Retained<NSWindow>>,
    tracker: Option<MetricTracker>,
    close_normalizer: CloseNormalizer,
    observed_metrics: Vec<MetricSnapshot>,
    resize_index: usize,
    availability: BackendAvailability,
    deadline: Instant,
    backend_released: bool,
    surface_released: bool,
}

impl MacosAdapter {
    fn new(
        main_thread: MainThreadMarker,
        availability: BackendAvailability,
        initial_metrics: MetricSnapshot,
    ) -> Result<Self, WindowError> {
        Ok(Self {
            session_id: next_session_id(),
            main_thread,
            application: None,
            view_controller: None,
            window: None,
            tracker: Some(MetricTracker::new(initial_metrics)?),
            close_normalizer: CloseNormalizer::new(),
            observed_metrics: Vec::new(),
            resize_index: 0,
            availability,
            deadline: Instant::now() + TOTAL_TIMEOUT,
            backend_released: false,
            surface_released: false,
        })
    }

    fn require_application(&self) -> Result<&Retained<NSApplication>, WindowError> {
        self.application.as_ref().ok_or_else(|| {
            WindowError::new(
                ErrorCategory::EventLoop,
                "macOS application was not initialized before event loop access",
            )
        })
    }

    fn require_window(&self) -> Result<&Retained<NSWindow>, WindowError> {
        self.window.as_ref().ok_or_else(|| {
            WindowError::new(
                ErrorCategory::Surface,
                "macOS native window is not available",
            )
        })
    }

    fn remaining_timeout(&self) -> Result<Duration, WindowError> {
        let now = Instant::now();
        if now >= self.deadline {
            Err(WindowError::new(
                ErrorCategory::EventLoop,
                "macOS single-window smoke exceeded its bounded timeout",
            ))
        } else {
            Ok(self.deadline.saturating_duration_since(now))
        }
    }

    fn pump_for(&mut self, maximum: Duration) -> Result<(), WindowError> {
        let remaining = self.remaining_timeout()?;
        let end = Instant::now() + remaining.min(maximum);
        let application = self.require_application()?.clone();
        for _ in 0..MAX_PUMP_ITERATIONS {
            let now = Instant::now();
            if now >= end {
                return Ok(());
            }
            let wait = end
                .saturating_duration_since(now)
                .min(Duration::from_millis(25));
            let expiration = NSDate::dateWithTimeIntervalSinceNow(wait.as_secs_f64());
            let run_loop_mode = NSString::from_str(DEFAULT_RUN_LOOP_MODE_VALUE);
            if let Some(event) = application.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&expiration),
                &run_loop_mode,
                true,
            ) {
                application.sendEvent(&event);
            }
            application.updateWindows();
        }
        if Instant::now() >= end {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::EventLoop,
                "macOS event pump exceeded its bounded iteration count",
            ))
        }
    }

    fn observe_window_metrics(&self) -> Result<MetricSnapshot, WindowError> {
        let window = self.require_window()?;
        observe_window_metrics_for(window)
    }

    fn observe_until(
        &mut self,
        target_width: f64,
        target_height: f64,
    ) -> Result<MetricSnapshot, WindowError> {
        loop {
            let snapshot = self.observe_window_metrics()?;
            if sizes_match(
                snapshot.logical.width,
                snapshot.logical.height,
                target_width,
                target_height,
            ) {
                return Ok(snapshot);
            }
            self.pump_for(PUMP_SLICE)?;
        }
    }

    fn record_observed(&mut self, snapshot: MetricSnapshot) -> Result<(), WindowError> {
        snapshot.validate()?;
        let tracker = self.tracker.as_mut().ok_or_else(|| {
            WindowError::new(
                ErrorCategory::EventLoop,
                "macOS metric tracker is not initialized",
            )
        })?;
        let _ = tracker.try_apply(
            snapshot.logical.width,
            snapshot.logical.height,
            snapshot.scale_factor,
        )?;
        self.observed_metrics.push(snapshot);
        Ok(())
    }

    fn perform_resize_step(&mut self) -> Result<Option<MetricSnapshot>, WindowError> {
        let Some(&(width, height)) = RESIZE_STEPS.get(self.resize_index) else {
            return Ok(None);
        };
        let window = self.require_window()?.clone();
        window.setContentSize(NSSize::new(width, height));
        let application = self.require_application()?;
        application.updateWindows();
        let snapshot = self.observe_until(width, height)?;
        self.resize_index += 1;
        self.record_observed(snapshot.clone())?;
        Ok(Some(snapshot))
    }

    fn perform_close_and_observe(&mut self) -> Result<bool, WindowError> {
        let window = self.require_window()?.clone();
        if window.isVisible() {
            window.performClose(None);
        }
        let application = self.require_application()?.clone();
        application.updateWindows();
        loop {
            if !self.require_window()?.isVisible() {
                return Ok(true);
            }
            self.pump_for(PUMP_SLICE)?;
        }
    }

    fn build_native_window(
        &self,
        config: &WindowConfig,
    ) -> Result<PendingNativeWindow, WindowError> {
        let application = self.require_application()?.clone();
        let controller = NSViewController::new(self.main_thread);
        let window = NSWindow::windowWithContentViewController(&controller);
        window.setTitle(&NSString::from_str(&config.title));
        window.setContentSize(NSSize::new(
            config.initial_logical_size.width,
            config.initial_logical_size.height,
        ));
        window.center();
        window.makeKeyAndOrderFront(None);
        application.updateWindows();
        if !window.isVisible() {
            window.orderOut(None);
            return Err(map_platform_error(PlatformError::new(
                ErrorCategory::PlatformInit,
                "macOS did not make the smoke window visible",
            )));
        }
        if window.isReleasedWhenClosed() {
            window.orderOut(None);
            return Err(map_platform_error(PlatformError::new(
                ErrorCategory::PlatformInit,
                "macOS created a window that would be released before ledger cleanup",
            )));
        }
        Ok(PendingNativeWindow { controller, window })
    }
}

fn observe_window_metrics_for(window: &NSWindow) -> Result<MetricSnapshot, WindowError> {
    let content_rect = window.contentRectForFrameRect(window.frame());
    let scale_factor = window.backingScaleFactor();
    translate_metrics_points(
        content_rect.size.width,
        content_rect.size.height,
        scale_factor,
    )
}

impl WindowAdapter for MacosAdapter {
    fn session_id(&self) -> u64 {
        self.session_id
    }

    fn create_event_loop(&mut self) -> Result<(), WindowError> {
        let application = NSApplication::sharedApplication(self.main_thread);
        if !application.setActivationPolicy(NSApplicationActivationPolicy::Regular) {
            return Err(map_platform_error(PlatformError::new(
                ErrorCategory::PlatformInit,
                "macOS rejected regular application activation policy",
            )));
        }
        application.finishLaunching();
        application.activate();
        application.updateWindows();
        self.application = Some(application);
        Ok(())
    }

    fn create_window(
        &mut self,
        config: &WindowConfig,
        _metrics: &MetricSnapshot,
    ) -> Result<(), WindowError> {
        let pending = self.build_native_window(config)?;
        complete_pending(
            pending,
            self,
            |adapter, pending| {
                adapter.pump_for(Duration::from_millis(20))?;
                let observed = observe_window_metrics_for(&pending.window)?;
                adapter.record_observed(observed)
            },
            |adapter, pending| {
                adapter.view_controller = Some(pending.controller);
                adapter.window = Some(pending.window);
            },
            PendingNativeWindow::rollback,
        )
    }

    fn create_surface(&mut self, metrics: &MetricSnapshot) -> Result<(), WindowError> {
        metrics.validate()?;
        let window = self.require_window()?;
        if !window.isVisible() {
            return Err(map_platform_error(PlatformError::new(
                ErrorCategory::Surface,
                "macOS window surface binding requires a visible window",
            )));
        }
        Ok(())
    }

    fn create_backend(&mut self, _kind: BackendKind) -> Result<(), WindowError> {
        match &self.availability {
            BackendAvailability::Available => Ok(()),
            BackendAvailability::Unavailable(error) => Err(error.clone()),
        }
    }

    fn apply_metrics(&mut self, metrics: &MetricSnapshot) -> Result<(), WindowError> {
        metrics.validate()?;
        let window = self.require_window()?.clone();
        window.setContentSize(NSSize::new(metrics.logical.width, metrics.logical.height));
        self.require_application()?.updateWindows();
        let observed = self.observe_until(metrics.logical.width, metrics.logical.height)?;
        self.record_observed(observed)?;
        Ok(())
    }

    fn drain_events(&mut self) -> Result<Vec<WindowEvent>, WindowError> {
        let mut events = Vec::new();
        if self.resize_index < RESIZE_STEPS.len() {
            if let Some(snapshot) = self.perform_resize_step()? {
                events.push(WindowEvent::Resized(snapshot));
            }
        }
        if self.resize_index >= RESIZE_STEPS.len() && !self.close_normalizer.has_emitted() {
            let closed = self.perform_close_and_observe()?;
            if let Some(event) = self.close_normalizer.normalize(closed) {
                events.push(event);
            }
        }
        Ok(events)
    }

    fn release(&mut self, handle: ResourceHandle) -> Result<(), WindowError> {
        let stale = || {
            WindowError::new(
                ErrorCategory::StaleResource,
                format!(
                    "macOS adapter received duplicate or stale release for {:?} generation {}",
                    handle.kind(),
                    handle.generation()
                ),
            )
        };
        match handle.kind() {
            ResourceKind::Backend => {
                if self.backend_released {
                    Err(stale())
                } else {
                    self.backend_released = true;
                    Ok(())
                }
            }
            ResourceKind::Surface => {
                if self.surface_released {
                    Err(stale())
                } else {
                    self.surface_released = true;
                    Ok(())
                }
            }
            ResourceKind::Window => {
                let Some(window) = self.window.take() else {
                    return Err(stale());
                };
                if window.isVisible() {
                    window.orderOut(None);
                }
                self.view_controller.take();
                Ok(())
            }
            ResourceKind::EventLoop => {
                if self.application.take().is_none() {
                    Err(stale())
                } else {
                    Ok(())
                }
            }
        }
    }
}

pub(crate) fn run_window_smoke(
    backend: BackendKind,
    availability: BackendAvailability,
) -> Result<WindowSmokeReport, WindowError> {
    let main_thread = MainThreadMarker::new().ok_or_else(|| {
        map_platform_error(PlatformError::new(
            ErrorCategory::UnsupportedPlatformOrEnvironment,
            "macOS window smoke must run on the application main thread",
        ))
    })?;
    let screen = NSScreen::mainScreen(main_thread).ok_or_else(|| {
        map_platform_error(PlatformError::new(
            ErrorCategory::UnsupportedPlatformOrEnvironment,
            "no macOS WindowServer screen is available for the single-window smoke",
        ))
    })?;
    let scale_factor = screen.backingScaleFactor();
    let initial_logical_size = LogicalSize::new(INITIAL_LOGICAL_WIDTH, INITIAL_LOGICAL_HEIGHT);
    let initial_metrics =
        MetricSnapshot::from_logical_and_scale(initial_logical_size, scale_factor)?;
    let config = WindowConfig::new(
        WINDOW_SMOKE_TITLE,
        initial_logical_size,
        scale_factor,
        Some(backend),
    );
    let adapter = MacosAdapter::new(main_thread, availability, initial_metrics.clone())?;
    let mut session = WindowSession::new(config, adapter);
    session.start()?;

    let mut drained = 0;
    while session.state() == rgui_window::LifecycleState::Running && drained < MAX_DRAIN_CALLS {
        session.drain_events()?;
        drained += 1;
    }
    if session.state() == rgui_window::LifecycleState::Running {
        let timeout = WindowError::new(
            ErrorCategory::EventLoop,
            "macOS window smoke did not observe the native close request before its drain bound",
        );
        return match session.fail(timeout.clone()) {
            Ok(()) => Err(timeout),
            Err(cleanup) => Err(cleanup),
        };
    }
    if session.state() != rgui_window::LifecycleState::CloseRequested {
        return Err(WindowError::new(
            ErrorCategory::InvalidTransition,
            format!(
                "macOS window smoke stopped draining in unexpected state {:?}",
                session.state()
            ),
        ));
    }
    session.confirm_stop()?;

    let resource_snapshot = session.resource_snapshot();
    let release_order = resource_snapshot
        .release_order
        .iter()
        .map(|handle| handle.kind())
        .collect();
    let report = WindowSmokeReport {
        backend,
        title: WINDOW_SMOKE_TITLE.to_owned(),
        initial_metrics,
        observed_metrics: session.adapter().observed_metrics.clone(),
        events: session.events().to_vec(),
        state_trace: session.state_trace().to_vec(),
        resource_counts: resource_snapshot.total,
        release_order,
        cleanup_invocations: session.cleanup_invocations(),
        cleanup_succeeded: session.state() == rgui_window::LifecycleState::Stopped,
        pixels_presented: false,
        screenshot: None,
    };
    validate_window_smoke_report(&report)?;
    Ok(report)
}

fn sizes_match(
    actual_width: f64,
    actual_height: f64,
    target_width: f64,
    target_height: f64,
) -> bool {
    (actual_width - target_width).abs() <= SIZE_TOLERANCE_POINTS
        && (actual_height - target_height).abs() <= SIZE_TOLERANCE_POINTS
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{complete_pending, next_session_id};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct SyntheticPending {
        id: u32,
    }

    struct SyntheticContext {
        committed: Cell<Option<u32>>,
    }

    #[test]
    fn failed_window_initialization_rolls_back_without_committing_fields() {
        let mut context = SyntheticContext {
            committed: Cell::new(None),
        };
        let rolled_back = Cell::new(false);

        let result = complete_pending(
            SyntheticPending { id: 7 },
            &mut context,
            |_, _| Err::<(), _>("pump failed"),
            |context, pending| context.committed.set(Some(pending.id)),
            |_| rolled_back.set(true),
        );

        assert_eq!(result, Err("pump failed"));
        assert!(rolled_back.get());
        assert_eq!(context.committed.get(), None);
    }

    #[test]
    fn successful_window_initialization_commits_without_rollback() {
        let mut context = SyntheticContext {
            committed: Cell::new(None),
        };
        let rolled_back = Cell::new(false);

        let result = complete_pending(
            SyntheticPending { id: 9 },
            &mut context,
            |_, _| Ok::<(), &'static str>(()),
            |context, pending| context.committed.set(Some(pending.id)),
            |_| rolled_back.set(true),
        );

        assert_eq!(result, Ok(()));
        assert!(!rolled_back.get());
        assert_eq!(context.committed.get(), Some(9));
    }

    #[test]
    fn macos_session_ids_are_not_reused_within_the_process() {
        assert_ne!(next_session_id(), next_session_id());
    }
}
