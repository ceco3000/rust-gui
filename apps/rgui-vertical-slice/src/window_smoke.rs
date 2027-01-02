use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rgui_graphics_core::RenderError;
use rgui_graphics_gpu::GpuRenderer;
use rgui_platform_macos::{
    run_window_smoke, validate_window_smoke_report, BackendAvailability, WindowSmokeReport,
};
use rgui_window::{
    BackendKind, ErrorCategory, LogicalSize, MetricSnapshot, PhysicalSize, ResourceCounts,
    WindowError, WindowEvent,
};
use serde_json::{json, Value};

pub const WINDOW_SMOKE_ARTIFACT: &str = "artifacts/windows/macos-single-window-smoke.json";

#[derive(Debug)]
pub enum WindowSmokeError {
    Window(WindowError),
    Artifact { path: String, message: String },
}

impl fmt::Display for WindowSmokeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Window(error) => write!(formatter, "{error}"),
            Self::Artifact { path, message } => {
                write!(
                    formatter,
                    "failed to write window smoke artifact {path}: {message}"
                )
            }
        }
    }
}

impl Error for WindowSmokeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Window(error) => Some(error),
            Self::Artifact { .. } => None,
        }
    }
}

impl From<WindowError> for WindowSmokeError {
    fn from(error: WindowError) -> Self {
        Self::Window(error)
    }
}

#[must_use]
pub fn probe_backend(backend: BackendKind) -> BackendAvailability {
    probe_backend_with(backend, || {
        GpuRenderer::new().map(|renderer| {
            drop(renderer);
        })
    })
}

fn probe_backend_with<G>(backend: BackendKind, gpu_probe: G) -> BackendAvailability
where
    G: FnOnce() -> Result<(), RenderError>,
{
    match backend {
        BackendKind::Cpu => BackendAvailability::Available,
        BackendKind::Gpu => match gpu_probe() {
            Ok(()) => BackendAvailability::Available,
            Err(error) => BackendAvailability::Unavailable(
                WindowError::new(
                    ErrorCategory::BackendUnavailable,
                    "GPU backend probe failed; CPU fallback is forbidden",
                )
                .with_source(error),
            ),
        },
    }
}

pub fn run(backend: BackendKind) -> Result<WindowSmokeReport, WindowSmokeError> {
    run_with_paths(
        backend,
        Path::new(WINDOW_SMOKE_ARTIFACT),
        || {
            GpuRenderer::new().map(|renderer| {
                drop(renderer);
            })
        },
        run_window_smoke,
    )
}

fn run_with_paths<G, R>(
    backend: BackendKind,
    artifact_path: &Path,
    gpu_probe: G,
    runner: R,
) -> Result<WindowSmokeReport, WindowSmokeError>
where
    G: FnOnce() -> Result<(), RenderError>,
    R: FnOnce(BackendKind, BackendAvailability) -> Result<WindowSmokeReport, WindowError>,
{
    let temporary_path = temporary_artifact_path(artifact_path);
    clear_artifacts(artifact_path, &temporary_path)
        .map_err(|error| artifact_error(artifact_path, &error))?;

    let availability = probe_backend_with(backend, gpu_probe);
    let report = match runner(backend, availability) {
        Ok(report) => report,
        Err(error) => {
            let _ = clear_artifacts(artifact_path, &temporary_path);
            return Err(WindowSmokeError::Window(error));
        }
    };

    let validation = validate_window_smoke_report(&report).and_then(|()| {
        if report.backend == backend {
            Ok(())
        } else {
            Err(WindowError::new(
                ErrorCategory::InvalidConfiguration,
                format!(
                    "window smoke report backend {:?} does not match requested backend {:?}",
                    report.backend, backend
                ),
            ))
        }
    });
    if let Err(error) = validation {
        let _ = clear_artifacts(artifact_path, &temporary_path);
        return Err(WindowSmokeError::Window(error));
    }

    let serialized = serialize_report(&report).map_err(|error| {
        let _ = clear_artifacts(artifact_path, &temporary_path);
        WindowSmokeError::Artifact {
            path: artifact_path.display().to_string(),
            message: error.to_string(),
        }
    })?;
    write_atomic_json(artifact_path, &temporary_path, &serialized).map_err(|error| {
        let _ = clear_artifacts(artifact_path, &temporary_path);
        artifact_error(artifact_path, &error)
    })?;
    Ok(report)
}

fn artifact_error(path: &Path, error: &io::Error) -> WindowSmokeError {
    WindowSmokeError::Artifact {
        path: path.display().to_string(),
        message: error.to_string(),
    }
}

fn temporary_artifact_path(path: &Path) -> PathBuf {
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(".tmp");
    PathBuf::from(temporary)
}

fn clear_artifacts(artifact_path: &Path, temporary_path: &Path) -> io::Result<()> {
    remove_if_exists(artifact_path)?;
    remove_if_exists(temporary_path)
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn write_atomic_json(
    artifact_path: &Path,
    temporary_path: &Path,
    contents: &[u8],
) -> io::Result<()> {
    if let Some(parent) = artifact_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(temporary_path, contents)?;
    fs::rename(temporary_path, artifact_path)
}

fn serialize_report(report: &WindowSmokeReport) -> Result<Vec<u8>, serde_json::Error> {
    let mut contents = serde_json::to_vec_pretty(&report_value(report))?;
    contents.push(b'\n');
    Ok(contents)
}

fn report_value(report: &WindowSmokeReport) -> Value {
    json!({
        "backend": report.backend.as_str(),
        "title": report.title,
        "initial_metrics": metric_value(&report.initial_metrics),
        "observed_metrics": report.observed_metrics.iter().map(metric_value).collect::<Vec<_>>(),
        "events": report.events.iter().map(event_value).collect::<Vec<_>>(),
        "state_trace": report.state_trace.iter().map(|state| format!("{state:?}")).collect::<Vec<_>>(),
        "resource_counts": resource_counts_value(report.resource_counts),
        "release_order": report.release_order.iter().map(|kind| format!("{kind:?}")).collect::<Vec<_>>(),
        "cleanup_invocations": report.cleanup_invocations,
        "cleanup_succeeded": report.cleanup_succeeded,
        "pixels_presented": report.pixels_presented,
        "screenshot": report.screenshot,
    })
}

fn metric_value(snapshot: &MetricSnapshot) -> Value {
    json!({
        "physical": physical_size_value(snapshot.physical),
        "logical": logical_size_value(snapshot.logical),
        "scale_factor": snapshot.scale_factor,
    })
}

fn physical_size_value(size: PhysicalSize) -> Value {
    json!({
        "width": size.width,
        "height": size.height,
    })
}

fn logical_size_value(size: LogicalSize) -> Value {
    json!({
        "width": size.width,
        "height": size.height,
    })
}

fn resource_counts_value(counts: ResourceCounts) -> Value {
    json!({
        "created": counts.created,
        "resolved": counts.resolved,
        "active": counts.active,
        "released": counts.released,
        "duplicate_release_rejections": counts.duplicate_release_rejections,
    })
}

fn event_value(event: &WindowEvent) -> Value {
    match event {
        WindowEvent::Ready(snapshot) => {
            json!({ "kind": "Ready", "metrics": metric_value(snapshot) })
        }
        WindowEvent::Resized(snapshot) => {
            json!({ "kind": "Resized", "metrics": metric_value(snapshot) })
        }
        WindowEvent::ScaleChanged(snapshot) => {
            json!({ "kind": "ScaleChanged", "metrics": metric_value(snapshot) })
        }
        WindowEvent::MetricsChanged(snapshot) => {
            json!({ "kind": "MetricsChanged", "metrics": metric_value(snapshot) })
        }
        WindowEvent::ZeroSized(snapshot) => {
            json!({ "kind": "ZeroSized", "metrics": metric_value(snapshot) })
        }
        WindowEvent::Restored(snapshot) => {
            json!({ "kind": "Restored", "metrics": metric_value(snapshot) })
        }
        WindowEvent::CloseRequested => json!({ "kind": "CloseRequested" }),
        WindowEvent::FatalError(error) => json!({
            "kind": "FatalError",
            "category": format!("{:?}", error.category),
            "primary_category": error.primary_category.map(|category| format!("{category:?}")),
            "root_cause": error.root_cause_message(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::fs;
    use std::path::PathBuf;

    use rgui_graphics_core::RenderError;
    use rgui_platform_macos::{BackendAvailability, WindowSmokeReport, WINDOW_SMOKE_TITLE};
    use rgui_window::{
        BackendKind, ErrorCategory, LifecycleState, LogicalSize, MetricSnapshot, PhysicalSize,
        ResourceCounts, ResourceKind, ScriptedAdapter, ScriptedCall, ScriptedScript, WindowConfig,
        WindowError, WindowEvent, WindowSession,
    };
    use serde_json::Value;

    use super::{probe_backend_with, run_with_paths, WindowSmokeError};

    fn snapshot(width: f64, height: f64, scale_factor: f64) -> MetricSnapshot {
        MetricSnapshot::from_logical_and_scale(LogicalSize::new(width, height), scale_factor)
            .unwrap()
    }

    fn valid_report(backend: BackendKind) -> WindowSmokeReport {
        let initial = snapshot(640.0, 420.0, 2.0);
        let first_resize = snapshot(800.0, 520.0, 2.0);
        let second_resize = snapshot(1024.0, 640.0, 2.0);
        WindowSmokeReport {
            backend,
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

    fn temp_artifact_path(label: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("rgui-window-smoke-{label}-{}", std::process::id()))
            .join("macos-single-window-smoke.json")
    }

    #[test]
    fn cpu_probe_is_available_without_probing_gpu() {
        let probed = Cell::new(false);
        let availability = probe_backend_with(BackendKind::Cpu, || {
            probed.set(true);
            Ok(())
        });
        assert!(matches!(availability, BackendAvailability::Available));
        assert!(!probed.get());
    }

    #[test]
    fn gpu_probe_failure_maps_to_explicit_backend_unavailable() {
        let availability = probe_backend_with(BackendKind::Gpu, || {
            Err(RenderError::GpuUnavailable("no adapter".to_owned()))
        });
        let BackendAvailability::Unavailable(error) = availability else {
            panic!("GPU probe failure must not be reported as available");
        };
        assert_eq!(error.category, ErrorCategory::BackendUnavailable);
        assert_eq!(error.root_cause_message(), "GPU unavailable: no adapter");
    }

    #[test]
    fn gpu_probe_success_is_available() {
        let availability = probe_backend_with(BackendKind::Gpu, || Ok(()));
        assert!(matches!(availability, BackendAvailability::Available));
    }

    #[test]
    fn successful_run_writes_atomic_report_without_presentation_claims() {
        let artifact = temp_artifact_path("success");
        let root = artifact.parent().unwrap().to_path_buf();
        let _ = fs::remove_dir_all(&root);

        let report = run_with_paths(
            BackendKind::Cpu,
            &artifact,
            || Ok(()),
            |backend, _availability| Ok(valid_report(backend)),
        )
        .unwrap();

        assert_eq!(report.backend, BackendKind::Cpu);
        let contents = fs::read_to_string(&artifact).unwrap();
        let json: Value = serde_json::from_str(&contents).unwrap();
        assert_eq!(json["backend"], "cpu");
        assert_eq!(json["pixels_presented"], false);
        assert!(json["screenshot"].is_null());
        assert_eq!(json["resource_counts"]["created"], 4);
        assert_eq!(json["resource_counts"]["released"], 4);
        assert_eq!(json["resource_counts"]["active"], 0);
        assert_eq!(json["cleanup_invocations"], 1);
        assert_eq!(json["cleanup_succeeded"], true);
        assert_eq!(json["state_trace"][4], "Stopped");
        assert!(!artifact.with_extension("json.tmp").exists());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_window_run_removes_previous_success_and_temporary_artifacts() {
        let artifact = temp_artifact_path("failure");
        let root = artifact.parent().unwrap().to_path_buf();
        let temporary = PathBuf::from(format!("{}.tmp", artifact.display()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(&artifact, b"stale success").unwrap();
        fs::write(&temporary, b"stale temporary").unwrap();

        let error = run_with_paths(
            BackendKind::Gpu,
            &artifact,
            || Err(RenderError::GpuUnavailable("no hardware GPU".to_owned())),
            |backend, availability| {
                assert_eq!(backend, BackendKind::Gpu);
                let BackendAvailability::Unavailable(error) = availability else {
                    panic!("GPU failure must be passed to the platform adapter explicitly");
                };
                Err(error)
            },
        )
        .unwrap_err();

        let WindowSmokeError::Window(error) = error else {
            panic!("window failure must remain a structured window error");
        };
        assert_eq!(error.category, ErrorCategory::BackendUnavailable);
        assert!(!artifact.exists());
        assert!(!temporary.exists());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unavailable_gpu_cleans_created_resources_without_cpu_fallback_or_success_artifact() {
        let artifact = temp_artifact_path("gpu-unavailable");
        let root = artifact.parent().unwrap().to_path_buf();
        let _ = fs::remove_dir_all(&root);

        let error = run_with_paths(
            BackendKind::Gpu,
            &artifact,
            || Err(RenderError::GpuUnavailable("no hardware GPU".to_owned())),
            |backend, availability| {
                let BackendAvailability::Unavailable(error) = availability else {
                    panic!("GPU failure must not be passed as available");
                };
                assert_eq!(error.category, ErrorCategory::BackendUnavailable);

                let script = ScriptedScript::default().with_backend_availability(true, false);
                let config = WindowConfig::new(
                    "RGUI M1-D1 scripted GPU failure",
                    LogicalSize::new(640.0, 420.0),
                    2.0,
                    Some(backend),
                );
                let mut session = WindowSession::new(config, ScriptedAdapter::new(script));
                let session_error = session.start().expect_err("GPU must be unavailable");

                assert_eq!(session_error.category, ErrorCategory::BackendUnavailable);
                assert_eq!(session.state(), LifecycleState::Failed);
                assert_eq!(session.cleanup_invocations(), 1);
                let resources = session.resource_snapshot();
                assert_eq!(resources.total.created, 3);
                assert_eq!(resources.total.released, 3);
                assert_eq!(resources.total.active, 0);
                assert!(session
                    .adapter()
                    .calls()
                    .contains(&ScriptedCall::BackendCreate(BackendKind::Gpu)));
                assert!(!session
                    .adapter()
                    .calls()
                    .contains(&ScriptedCall::BackendCreate(BackendKind::Cpu)));
                Err(session_error)
            },
        )
        .unwrap_err();

        let WindowSmokeError::Window(error) = error else {
            panic!("GPU failure must remain a structured window error");
        };
        assert_eq!(error.category, ErrorCategory::BackendUnavailable);
        assert!(!artifact.exists());
        assert!(!artifact.with_extension("json.tmp").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn invalid_report_is_rejected_before_artifact_write() {
        let artifact = temp_artifact_path("invalid-report");
        let root = artifact.parent().unwrap().to_path_buf();
        let _ = fs::remove_dir_all(&root);

        let error = run_with_paths(
            BackendKind::Cpu,
            &artifact,
            || Ok(()),
            |backend, _availability| {
                let mut report = valid_report(backend);
                report.pixels_presented = true;
                Ok(report)
            },
        )
        .unwrap_err();

        assert!(matches!(
            error,
            WindowSmokeError::Window(WindowError {
                category: ErrorCategory::InvalidConfiguration,
                ..
            })
        ));
        assert!(!artifact.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn artifact_write_failure_does_not_leave_temporary_file() {
        let root = temp_artifact_path("write-failure");
        let artifact = root.join("blocked").join("macos-single-window-smoke.json");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("blocked"), b"not a directory").unwrap();

        let error = run_with_paths(
            BackendKind::Cpu,
            &artifact,
            || Ok(()),
            |backend, _availability| Ok(valid_report(backend)),
        )
        .unwrap_err();

        assert!(matches!(error, WindowSmokeError::Artifact { .. }));
        assert!(!artifact.with_extension("json.tmp").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn physical_size_conversion_preserves_dimensions() {
        let size = PhysicalSize::new(1280, 840);
        assert_eq!(size.width, 1280);
        assert_eq!(size.height, 840);
    }
}
