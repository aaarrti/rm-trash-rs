use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn help_succeeds() {
    let mut command = Command::cargo_bin("trash").expect("binary exists");

    command
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "moves files to the platform trash",
        ));
}

#[test]
fn missing_operand_fails_without_force() {
    let mut command = Command::cargo_bin("trash").expect("binary exists");

    command
        .assert()
        .failure()
        .stderr(predicate::str::contains("trash: missing operand"));
}

#[test]
fn missing_operand_succeeds_with_force() {
    let mut command = Command::cargo_bin("trash").expect("binary exists");

    command.arg("-f").assert().success().stdout("");
}

#[test]
fn unsupported_interactive_option_fails() {
    let mut command = Command::cargo_bin("trash").expect("binary exists");

    command
        .args(["-i", "target"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("option '-i' is not implemented"));
}

#[test]
fn no_preserve_root_is_never_implemented() {
    let mut command = Command::cargo_bin("trash").expect("binary exists");

    command
        .args(["--no-preserve-root", "/"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "option '--no-preserve-root' is not implemented",
        ));
}

#[test]
fn root_is_rejected_even_with_recursive() {
    let mut command = Command::cargo_bin("trash").expect("binary exists");

    command
        .args(["-r", "/"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "refusing to remove root directory '/'",
        ));
}
