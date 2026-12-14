//! End-to-end checks of the binary's output and error contract (offline only).

use std::process::Command;

fn gdelt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gdelt"))
}

#[test]
fn usage_error_in_json_mode_is_a_json_envelope_with_exit_2() {
    let out = gdelt().args(["--json", "doc", "search"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "nothing on stdout for errors");
    let stderr = String::from_utf8(out.stderr).unwrap();
    let v: serde_json::Value =
        serde_json::from_str(stderr.trim()).expect("single JSON object on stderr");
    assert_eq!(v["error"]["code"], "USAGE_ERROR");
    assert_eq!(v["error"]["exit_code"], 2);
    assert!(v["error"]["message"].as_str().unwrap().contains("required"));
}

#[test]
fn usage_error_in_table_mode_is_human_text() {
    let out = gdelt().args(["--table", "doc", "search"]).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert!(stderr.starts_with("error:"), "{stderr}");
}

#[test]
fn help_goes_to_stdout_with_exit_0() {
    let out = gdelt().args(["--help"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Usage"));
}

#[test]
fn offline_command_writes_only_json_to_stdout() {
    let out = gdelt()
        .args(["doc", "themes", "--filter", "climate", "-vv"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    // stdout is not a TTY here, so auto mode yields JSON; logs must not leak in.
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("stdout is pure JSON");
    assert!(v["themes"].is_array());
}

#[test]
fn schema_codes_lists_documented_exit_codes() {
    let out = gdelt().args(["schema", "codes"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8(out.stdout).unwrap();
    for name in ["RATE_LIMITED", "TIMEOUT", "PARTIAL_SUCCESS", "USAGE_ERROR"] {
        assert!(text.contains(name), "missing {name}");
    }
}
