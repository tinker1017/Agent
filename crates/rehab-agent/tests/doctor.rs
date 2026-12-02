use std::path::{Path, PathBuf};
use std::process::Command;

fn agent() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_rehab-agent"));
    command.env_remove("REHAB_SOURCES");
    command
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/sources")
}

#[test]
fn bare_doctor_reports_native_platform() {
    let result = agent().arg("doctor").output().unwrap();
    assert!(result.status.success());
    let report = String::from_utf8(result.stdout).unwrap();
    assert!(report.lines().any(|s| s == "sources=unconfigured"));
    assert!(report.contains(&format!("os={}", std::env::consts::OS)));
    assert!(report.contains(&format!("arch={}", std::env::consts::ARCH)));
}

#[test]
fn explicit_directory_overrides_environment_and_reads_nested_sources() {
    let result = agent()
        .env("REHAB_SOURCES", sample().join("missing"))
        .args(["doctor", "--sources"])
        .arg(sample())
        .output()
        .unwrap();
    assert!(result.status.success());
    let report = String::from_utf8(result.stdout).unwrap();
    assert!(report.lines().any(|s| s == "markdown=1"));
    assert!(report.lines().any(|s| s == "html=1"));
}

#[test]
fn environment_accepts_unicode_directory_with_spaces() {
    let result = agent()
        .env("REHAB_SOURCES", sample().join("中文 目录"))
        .arg("doctor")
        .output()
        .unwrap();
    assert!(result.status.success());
    let report = String::from_utf8(result.stdout).unwrap();
    assert!(report.lines().any(|s| s == "markdown=0"));
    assert!(report.lines().any(|s| s == "html=1"));
}

#[test]
fn missing_directory_and_invalid_syntax_have_distinct_exit_codes() {
    let missing = agent()
        .args(["doctor", "--sources"])
        .arg(sample().join("missing"))
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(!missing.stderr.is_empty());

    let invalid = agent().args(["doctor", "--sources"]).output().unwrap();
    assert_eq!(invalid.status.code(), Some(2));
}
