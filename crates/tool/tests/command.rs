//! Runs the real program.

// clippy.toml only allows it inside `#[test]` functions, not in their helpers.
#![allow(clippy::unwrap_used)]

use std::process::{Command, Output};

fn run(arguments: &[&str]) -> Output {
    let program = env!("CARGO_BIN_EXE_lisiere-tool");
    Command::new(program).args(arguments).output().unwrap()
}

#[test]
fn it_prints_the_eight_phases() {
    let output = run(&["phases"]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert_eq!(text.lines().count(), 8);
    assert!(text.starts_with("1. Ralliement\n"));
}

#[test]
fn it_refuses_an_unknown_command() {
    assert!(!run(&["inconnue"]).status.success());
}

#[test]
fn it_checks_the_data_folder() {
    let output = run(&["verifier", concat!(env!("CARGO_MANIFEST_DIR"), "/../../data")]);
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .starts_with("Fichiers corrects")
    );
}

#[test]
fn it_reports_a_missing_data_folder() {
    let output = run(&["verifier", "/nowhere"]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("units.toml : fichier illisible")
    );
}
