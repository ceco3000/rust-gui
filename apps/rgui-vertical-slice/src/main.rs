use std::env;
use std::fmt;
use std::path::Path;
use std::process::ExitCode;

use rgui_graphics_core::{DisplayList, RenderBackend, RenderError};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_vertical_slice::artifacts::write_png;
use rgui_vertical_slice::window_smoke::{self, WindowSmokeError};
use rgui_vertical_slice::VerticalSlice;
use rgui_window::{BackendKind, WindowError};

const USAGE: &str =
    "usage: rgui-vertical-slice [--backend cpu|gpu|both] [--window-smoke --backend cpu|gpu]";
const CPU_ARTIFACT: &str = "artifacts/renders/vertical-slice-cpu.png";
const GPU_ARTIFACT: &str = "artifacts/renders/vertical-slice-gpu.png";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackendChoice {
    Cpu,
    Gpu,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowBackend {
    Cpu,
    Gpu,
}

impl WindowBackend {
    fn as_kind(self) -> BackendKind {
        match self {
            Self::Cpu => BackendKind::Cpu,
            Self::Gpu => BackendKind::Gpu,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Invocation {
    Offscreen(BackendChoice),
    WindowSmoke(WindowBackend),
}

enum RunError {
    Render(RenderError),
    Artifact { path: String, message: String },
    WindowSmoke(WindowSmokeError),
}

impl fmt::Display for RunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(error) => write!(formatter, "render failed: {error:?}"),
            Self::Artifact { path, message } => {
                write!(formatter, "failed to write {path}: {message}")
            }
            Self::WindowSmoke(WindowSmokeError::Window(error)) => {
                write_window_error(formatter, error)
            }
            Self::WindowSmoke(error) => write!(formatter, "window smoke failed: {error}"),
        }
    }
}

fn write_window_error(formatter: &mut fmt::Formatter<'_>, error: &WindowError) -> fmt::Result {
    write!(
        formatter,
        "window smoke failed: category={:?}; primary_category={:?}; root_cause={}; message={}",
        error.category,
        error.primary_category,
        error.root_cause_message(),
        error
    )
}

fn main() -> ExitCode {
    let invocation = match parse_args(env::args().skip(1)) {
        Ok(invocation) => invocation,
        Err(()) => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    ExitCode::from(run_exit_code(run(invocation)))
}

fn run_exit_code(result: Result<(), RunError>) -> u8 {
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

fn parse_args<I>(args: I) -> Result<Invocation, ()>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let mut backend = None;
    let mut window_smoke = false;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--backend" if backend.is_none() => {
                let value = args.next().ok_or(())?;
                backend = Some(value);
            }
            "--window-smoke" if !window_smoke => {
                window_smoke = true;
            }
            _ => return Err(()),
        }
    }
    match (window_smoke, backend.as_deref()) {
        (true, Some("cpu")) => Ok(Invocation::WindowSmoke(WindowBackend::Cpu)),
        (true, Some("gpu")) => Ok(Invocation::WindowSmoke(WindowBackend::Gpu)),
        (true, _) => Err(()),
        (false, Some("cpu")) => Ok(Invocation::Offscreen(BackendChoice::Cpu)),
        (false, Some("gpu")) => Ok(Invocation::Offscreen(BackendChoice::Gpu)),
        (false, Some("both")) => Ok(Invocation::Offscreen(BackendChoice::Both)),
        (false, None) => Ok(Invocation::Offscreen(BackendChoice::Both)),
        (false, Some(_)) => Err(()),
    }
}

fn run(invocation: Invocation) -> Result<(), RunError> {
    match invocation {
        Invocation::Offscreen(choice) => run_offscreen(choice),
        Invocation::WindowSmoke(backend) => run_window_smoke(backend.as_kind()),
    }
}

fn run_offscreen(choice: BackendChoice) -> Result<(), RunError> {
    let slice = VerticalSlice::default();
    let list = slice.display_list();
    match choice {
        BackendChoice::Cpu => render_cpu(&list, Path::new(CPU_ARTIFACT)),
        BackendChoice::Gpu => render_gpu(&list, Path::new(GPU_ARTIFACT)),
        BackendChoice::Both => {
            render_cpu(&list, Path::new(CPU_ARTIFACT))?;
            match render_gpu(&list, Path::new(GPU_ARTIFACT)) {
                Ok(()) => Ok(()),
                Err(RunError::Render(RenderError::GpuUnavailable(reason))) => {
                    println!("GPU unavailable: {reason}");
                    Ok(())
                }
                Err(error) => Err(error),
            }
        }
    }
}

fn run_window_smoke(backend: BackendKind) -> Result<(), RunError> {
    let report = window_smoke::run(backend).map_err(RunError::WindowSmoke)?;
    println!(
        "window smoke succeeded: backend={} state=Stopped resources={}/{} active={} artifact={}",
        backend.as_str(),
        report.resource_counts.released,
        report.resource_counts.created,
        report.resource_counts.active,
        window_smoke::WINDOW_SMOKE_ARTIFACT
    );
    Ok(())
}

fn render_cpu(list: &DisplayList, path: &Path) -> Result<(), RunError> {
    let mut renderer = CpuRenderer::new();
    let frame = renderer.render(list).map_err(RunError::Render)?;
    write_artifact(path, &frame)
}

fn render_gpu(list: &DisplayList, path: &Path) -> Result<(), RunError> {
    let mut renderer = GpuRenderer::new().map_err(RunError::Render)?;
    let frame = renderer.render(list).map_err(RunError::Render)?;
    write_artifact(path, &frame)
}

fn write_artifact(path: &Path, frame: &rgui_graphics_core::Frame) -> Result<(), RunError> {
    write_png(path, frame).map_err(|error| RunError::Artifact {
        path: path.display().to_string(),
        message: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use rgui_window::{ErrorCategory, WindowError};

    use super::{
        parse_args, run_exit_code, BackendChoice, Invocation, RunError, WindowBackend,
        WindowSmokeError, USAGE,
    };

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn defaults_to_both_backends() {
        assert_eq!(
            parse_args(args(&[])),
            Ok(Invocation::Offscreen(BackendChoice::Both))
        );
    }

    #[test]
    fn accepts_supported_backend_values() {
        assert_eq!(
            parse_args(args(&["--backend", "cpu"])),
            Ok(Invocation::Offscreen(BackendChoice::Cpu))
        );
        assert_eq!(
            parse_args(args(&["--backend", "gpu"])),
            Ok(Invocation::Offscreen(BackendChoice::Gpu))
        );
        assert_eq!(
            parse_args(args(&["--backend", "both"])),
            Ok(Invocation::Offscreen(BackendChoice::Both))
        );
    }

    #[test]
    fn accepts_window_smoke_with_explicit_single_backend_in_either_order() {
        assert_eq!(
            parse_args(args(&["--window-smoke", "--backend", "cpu"])),
            Ok(Invocation::WindowSmoke(WindowBackend::Cpu))
        );
        assert_eq!(
            parse_args(args(&["--backend", "gpu", "--window-smoke"])),
            Ok(Invocation::WindowSmoke(WindowBackend::Gpu))
        );
    }

    #[test]
    fn rejects_unsupported_arguments() {
        assert_eq!(parse_args(args(&["--backend"])), Err(()));
        assert_eq!(parse_args(args(&["--backend", "metal"])), Err(()));
        assert_eq!(parse_args(args(&["--unknown"])), Err(()));
        assert_eq!(
            parse_args(args(&["--backend", "cpu", "--backend", "gpu"])),
            Err(())
        );
        assert_eq!(parse_args(args(&["--window-smoke"])), Err(()));
        assert_eq!(
            parse_args(args(&["--window-smoke", "--backend", "both"])),
            Err(())
        );
        assert_eq!(
            parse_args(args(&[
                "--window-smoke",
                "--window-smoke",
                "--backend",
                "cpu"
            ])),
            Err(())
        );
        assert_eq!(parse_args(args(&["--window-smoke", "--backend"])), Err(()));
        assert_eq!(parse_args(args(&["--window-smoke", "--unknown"])), Err(()));
        assert_eq!(
            USAGE,
            "usage: rgui-vertical-slice [--backend cpu|gpu|both] [--window-smoke --backend cpu|gpu]"
        );
    }

    #[test]
    fn window_failure_display_exposes_category_primary_category_and_root_cause() {
        let error = WindowError::new(ErrorCategory::BackendUnavailable, "probe failed")
            .with_source("no hardware GPU adapter available");
        let run_error = RunError::WindowSmoke(WindowSmokeError::Window(error));
        let message = run_error.to_string();
        assert!(message.contains("category=BackendUnavailable"));
        assert!(message.contains("primary_category=None"));
        assert!(message.contains("root_cause=no hardware GPU adapter available"));

        let primary = WindowError::new(ErrorCategory::BackendUnavailable, "probe failed");
        let aggregated = WindowError::cleanup(
            Some(primary),
            rgui_window::CleanupReport {
                attempted: 4,
                released: Vec::new(),
                failures: Vec::new(),
                remaining_active: 0,
                duplicate_release_rejections: 0,
            },
        );
        let aggregated_message =
            RunError::WindowSmoke(WindowSmokeError::Window(aggregated)).to_string();
        assert!(aggregated_message.contains("category=BackendUnavailable"));
        assert!(aggregated_message.contains("primary_category=Some(BackendUnavailable)"));
        assert!(aggregated_message.contains("root_cause=probe failed"));
    }

    #[test]
    fn structured_window_failure_maps_to_nonzero_exit_code() {
        let error = WindowError::new(ErrorCategory::BackendUnavailable, "probe failed");
        let result = Err(RunError::WindowSmoke(WindowSmokeError::Window(error)));
        assert_eq!(run_exit_code(result), 1);
    }
}
