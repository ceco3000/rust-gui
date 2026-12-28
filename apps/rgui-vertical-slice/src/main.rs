use std::env;
use std::fmt;
use std::path::Path;
use std::process::ExitCode;

use rgui_graphics_core::{DisplayList, RenderBackend, RenderError};
use rgui_graphics_cpu::CpuRenderer;
use rgui_graphics_gpu::GpuRenderer;
use rgui_vertical_slice::artifacts::write_png;
use rgui_vertical_slice::VerticalSlice;

const USAGE: &str = "usage: rgui-vertical-slice [--backend cpu|gpu|both]";
const CPU_ARTIFACT: &str = "artifacts/renders/vertical-slice-cpu.png";
const GPU_ARTIFACT: &str = "artifacts/renders/vertical-slice-gpu.png";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackendChoice {
    Cpu,
    Gpu,
    Both,
}

enum RunError {
    Render(RenderError),
    Artifact { path: String, message: String },
}

impl fmt::Display for RunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(error) => write!(formatter, "render failed: {error:?}"),
            Self::Artifact { path, message } => {
                write!(formatter, "failed to write {path}: {message}")
            }
        }
    }
}

fn main() -> ExitCode {
    let choice = match parse_args(env::args().skip(1)) {
        Ok(choice) => choice,
        Err(()) => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };

    match run(choice) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}

fn parse_args<I>(args: I) -> Result<BackendChoice, ()>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    let mut backend = None;
    while let Some(argument) = args.next() {
        if argument != "--backend" || backend.is_some() {
            return Err(());
        }
        let value = args.next().ok_or(())?;
        backend = Some(match value.as_str() {
            "cpu" => BackendChoice::Cpu,
            "gpu" => BackendChoice::Gpu,
            "both" => BackendChoice::Both,
            _ => return Err(()),
        });
    }
    Ok(backend.unwrap_or(BackendChoice::Both))
}

fn run(choice: BackendChoice) -> Result<(), RunError> {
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
    use super::{parse_args, BackendChoice, USAGE};

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn defaults_to_both_backends() {
        assert_eq!(parse_args(args(&[])), Ok(BackendChoice::Both));
    }

    #[test]
    fn accepts_supported_backend_values() {
        assert_eq!(
            parse_args(args(&["--backend", "cpu"])),
            Ok(BackendChoice::Cpu)
        );
        assert_eq!(
            parse_args(args(&["--backend", "gpu"])),
            Ok(BackendChoice::Gpu)
        );
        assert_eq!(
            parse_args(args(&["--backend", "both"])),
            Ok(BackendChoice::Both)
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
        assert_eq!(USAGE, "usage: rgui-vertical-slice [--backend cpu|gpu|both]");
    }
}
