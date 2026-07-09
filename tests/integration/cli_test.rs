use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("FreeCode"))
        .stdout(predicate::str::contains("AI-powered"));
}

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.arg("--version");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("freecode"));
}

#[test]
fn test_config_show() {
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.arg("config").arg("show");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("default_provider"));
}

#[test]
fn test_repo_info() {
    let temp = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.current_dir(&temp)
        .arg("repo")
        .arg("info");
    cmd.assert().success();
}

#[test]
fn test_file_list() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("test.txt"), "hello").unwrap();
    
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.current_dir(&temp)
        .arg("file")
        .arg("list");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("test.txt"));
}

#[test]
fn test_file_read() {
    let temp = TempDir::new().unwrap();
    fs::write(temp.path().join("hello.txt"), "Hello, FreeCode!").unwrap();
    
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.current_dir(&temp)
        .arg("file")
        .arg("read")
        .arg("hello.txt");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Hello, FreeCode!"));
}

#[test]
fn test_git_status_not_a_repo() {
    let temp = TempDir::new().unwrap();
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.current_dir(&temp)
        .arg("git")
        .arg("status");
    // Should fail gracefully when not in a git repo
    cmd.assert().failure();
}

#[test]
fn test_models_list() {
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.arg("models");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("anthropic"));
}

#[test]
fn test_status() {
    let mut cmd = Command::cargo_bin("freecode").unwrap();
    cmd.arg("status");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Version"));
}
