use std::fs;
use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rgui-vertical-slice"))
}

fn temporary_working_directory(label: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("rgui-window-cli-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn rejects_window_smoke_without_explicit_single_backend() {
    let working_directory = temporary_working_directory("missing-backend");
    for arguments in [
        &["--window-smoke"][..],
        &["--window-smoke", "--backend", "both"][..],
    ] {
        let output = binary()
            .current_dir(&working_directory)
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage: rgui-vertical-slice"));
        assert!(!working_directory
            .join("artifacts/windows/macos-single-window-smoke.json")
            .exists());
    }
    fs::remove_dir_all(working_directory).unwrap();
}

#[test]
fn rejects_duplicate_window_and_backend_flags_with_usage_exit_code() {
    let working_directory = temporary_working_directory("duplicates");
    for arguments in [
        &["--window-smoke", "--window-smoke", "--backend", "cpu"][..],
        &["--backend", "cpu", "--backend", "gpu"][..],
        &["--window-smoke", "--unknown"][..],
    ] {
        let output = binary()
            .current_dir(&working_directory)
            .args(arguments)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage: rgui-vertical-slice"));
    }
    fs::remove_dir_all(working_directory).unwrap();
}

#[test]
fn offscreen_cpu_succeeds_without_window_smoke_artifact() {
    let working_directory = temporary_working_directory("offscreen-cpu");
    let output = binary()
        .current_dir(&working_directory)
        .args(["--backend", "cpu"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    let png = working_directory.join("artifacts/renders/vertical-slice-cpu.png");
    assert!(fs::read(&png).unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(!working_directory
        .join("artifacts/windows/macos-single-window-smoke.json")
        .exists());
    fs::remove_dir_all(working_directory).unwrap();
}

#[test]
fn offscreen_write_failure_returns_exit_code_one() {
    let working_directory = temporary_working_directory("offscreen-failure");
    fs::write(
        working_directory.join("artifacts"),
        b"blocks directory creation",
    )
    .unwrap();
    let output = binary()
        .current_dir(&working_directory)
        .args(["--backend", "cpu"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("failed to write"));
    assert!(!working_directory
        .join("artifacts/windows/macos-single-window-smoke.json")
        .exists());
    fs::remove_dir_all(working_directory).unwrap();
}

#[test]
fn blocked_window_smoke_artifact_fails_before_launching_window() {
    let working_directory = temporary_working_directory("blocked-artifact");
    let artifact = working_directory.join("artifacts/windows/macos-single-window-smoke.json");
    fs::create_dir_all(&artifact).unwrap();
    fs::write(artifact.join("marker"), b"artifact path is a directory").unwrap();

    let output = binary()
        .current_dir(&working_directory)
        .args(["--window-smoke", "--backend", "cpu"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("failed to write window smoke artifact")
    );
    assert!(artifact.is_dir());
    assert!(artifact.join("marker").exists());
    assert!(!artifact.with_extension("json.tmp").exists());
    fs::remove_dir_all(working_directory).unwrap();
}
