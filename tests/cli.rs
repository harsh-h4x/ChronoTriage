use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn cli_mixed_input_and_no_overwrite() {
    let root = std::env::temp_dir().join(format!(
        "chronotriage-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let json = root.join("input.json");
    let csv = root.join("input.csv");
    let output = root.join("report.json");
    fs::write(&json, br#"[{"timestamp":"2026-12-25T12:00:00Z","source":"demo","event":"test","detail":"synthetic"}]"#).unwrap();
    fs::write(
        &csv,
        b"timestamp,source,event,detail\n2026-12-25T17:30:00+05:30,demo,test,synthetic\n",
    )
    .unwrap();
    let cmd = || {
        let mut c = Command::new(env!("CARGO_BIN_EXE_chronotriage"));
        c.arg("--output").arg(&output).arg(&json).arg(&csv);
        c.output().unwrap()
    };
    assert!(cmd().status.success());
    let bytes = fs::read(&output).unwrap();
    let t: chronotriage::Timeline = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(t.unique_events, 1);
    assert_eq!(t.events[0].occurrences, 2);
    assert_eq!(cmd().status.code(), Some(2));
    assert_eq!(fs::read(&output).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn cli_invalid_args() {
    let o = Command::new(env!("CARGO_BIN_EXE_chronotriage"))
        .arg("--wrong")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
}

#[test]
fn cli_summary_json_only_and_detail_free() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/operations.csv");
    let out = Command::new(env!("CARGO_BIN_EXE_chronotriage"))
        .arg("--summary")
        .arg(&fixture)
        .output()
        .unwrap();
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["unique_events"], 2);
    assert_eq!(value["by_source"]["service-a"]["occurrences"], 2);
    assert!(!String::from_utf8_lossy(&out.stdout).contains("Synthetic change window"));
    let rejected = Command::new(env!("CARGO_BIN_EXE_chronotriage"))
        .args(["--summary", "--format", "csv"])
        .arg(&fixture)
        .output()
        .unwrap();
    assert_eq!(rejected.status.code(), Some(2));
}

#[test]
fn cli_quality_window_and_conflicting_modes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = root.join("examples/quality.csv");
    let out = Command::new(env!("CARGO_BIN_EXE_chronotriage"))
        .args([
            "--quality",
            "--from",
            "2026-12-25T05:30:00.500+05:30",
            "--until",
            "2026-12-25T00:00:03.250Z",
        ])
        .arg(&fixture)
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out);
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(parsed["input_occurrences"], 3);
    assert_eq!(parsed["unique_events"], 2);
    assert_eq!(parsed["simultaneous_instant_groups"], 1);
    for args in [
        vec!["--quality", "--summary"],
        vec!["--quality", "--format", "csv"],
        vec!["--from", "bad"],
        vec!["--format", "json", "--format", "csv"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_chronotriage"))
            .args(args)
            .arg(&fixture)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}
