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

#[test]
fn simuler_counts_the_victories() {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let output = run(&["simuler", "farm", "--parties", "3", "--data", data]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && text.contains("parties sur 3"),
        "{text}"
    );
    assert!(!run(&["simuler", "inconnu", "--data", data]).status.success());
    assert!(!run(&["simuler", "--data", "/nowhere"]).status.success());
}

#[test]
fn generer_makes_maps_that_the_game_reads() {
    use std::path::Path;
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("generer-{}", std::process::id()));
    for part in ["maps", "scenarios"] {
        std::fs::create_dir_all(folder.join(part)).unwrap();
    }
    for file in ["nations", "terrains", "units", "fire"] {
        let name = format!("{file}.toml");
        std::fs::copy(source.join(&name), folder.join(&name)).unwrap();
    }
    let data = folder.to_str().unwrap();
    let make = |more: &[&str]| run(&[&["generer", "essai", "--data", data], more].concat());
    let size = ["--type", "riviere", "--largeur", "20", "--hauteur", "16"];
    assert!(make(&size).status.success());
    let path = folder.join("maps/essai.toml");
    let before = std::fs::read_to_string(&path).unwrap();
    assert!(
        !make(&size).status.success(),
        "never replaces a map without being told to"
    );
    assert!(make(&["--type", "foret", "--refaire", "D4:K10"]).status.success());
    let after = std::fs::read_to_string(&path).unwrap();
    assert_ne!(before, after);
    // The first line of the grid is outside the part made again.
    assert_eq!(before.lines().nth(2), after.lines().nth(2));
    assert!(!make(&["--refaire", "D4"]).status.success());
    assert!(!make(&["--largeur", "3", "--remplacer"]).status.success());
    assert!(run(&["verifier", data]).status.success());
    assert!(!run(&["generer", "../ailleurs", "--data", data]).status.success());
}
