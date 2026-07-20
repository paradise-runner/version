use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;
use std::process::Command as StdCommand;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

#[test]
fn prints_name_and_version_for_single_match() {
    Command::cargo_bin("version")
        .unwrap()
        .arg(fixture("node/valid"))
        .assert()
        .success()
        .stdout(predicate::str::contains("my-app 1.4.2 (node, package.json)"));
}

#[test]
fn prints_one_line_per_match_when_multiple_manifests_present() {
    Command::cargo_bin("version")
        .unwrap()
        .arg(fixture("multi/node_and_rust"))
        .assert()
        .success()
        .stdout(predicate::str::contains("my-app 1.4.2 (node, package.json)"))
        .stdout(predicate::str::contains("my-lib 0.3.0 (rust, Cargo.toml)"));
}

#[test]
fn fails_with_message_when_no_manifest_found() {
    let dir = tempfile::tempdir().unwrap();
    Command::cargo_bin("version")
        .unwrap()
        .arg(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("no recognized project manifest found"));
}

#[test]
fn emits_valid_json_with_json_flag() {
    let output = Command::cargo_bin("version")
        .unwrap()
        .arg(fixture("node/valid"))
        .arg("--json")
        .output()
        .unwrap();

    assert!(output.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(parsed[0]["name"], "my-app");
    assert_eq!(parsed[0]["version"], "1.4.2");
    assert_eq!(parsed[0]["ecosystem"], "node");
}

#[test]
fn warns_and_skips_malformed_manifest_instead_of_crashing() {
    Command::cargo_bin("version")
        .unwrap()
        .arg(fixture("node/malformed"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("failed to parse"));
}

#[test]
fn falls_back_to_git_tag_when_manifest_has_no_version() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("go.mod"), "module github.com/example/tagged-service\n\ngo 1.22\n").unwrap();

    StdCommand::new("git").arg("init").arg("-q").current_dir(dir.path()).status().unwrap();
    StdCommand::new("git")
        .args(["-c", "user.email=test@test.com", "-c", "user.name=test", "commit", "--allow-empty", "-q", "-m", "init"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    StdCommand::new("git").args(["tag", "v9.9.9"]).current_dir(dir.path()).status().unwrap();

    Command::cargo_bin("version")
        .unwrap()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("tagged-service 9.9.9 (go, go.mod)"));
}
