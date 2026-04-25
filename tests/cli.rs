use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn help_mentions_topology() {
    let mut cmd = Command::cargo_bin("knit").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Topology-aware"));
}

#[test]
fn non_tty_default_prints_hat_pattern() {
    let mut cmd = Command::cargo_bin("knit").unwrap();
    cmd.arg("--rows")
        .arg("6")
        .assert()
        .success()
        .stdout(predicate::str::contains("Knit topology pattern"))
        .stdout(predicate::str::contains("sphere-like closed cap"))
        .stdout(predicate::str::contains("Instructions"));
}

#[test]
fn cli_generates_torus_with_negative_curvature_warning() {
    let mut cmd = Command::cargo_bin("knit").unwrap();
    cmd.args(["--shape", "torus", "--rows", "10", "--no-tui"])
        .assert()
        .success()
        .stdout(predicate::str::contains("torus / donut"))
        .stdout(predicate::str::contains("negative / saddle-like"))
        .stdout(predicate::str::contains("Negative curvature"));
}

#[test]
fn cli_accepts_metric_panel_dimensions() {
    let mut cmd = Command::cargo_bin("knit").unwrap();
    cmd.args([
        "--shape",
        "panel",
        "--circumference",
        "30",
        "--height",
        "10",
        "--unit",
        "cm",
        "--rows",
        "3",
        "--no-tui",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains("open panel"))
    .stdout(predicate::str::contains("work even"));
}
