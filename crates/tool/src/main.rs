use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lisiere_rules::battle::{Battle, choose};
use lisiere_rules::data::GameData;
use lisiere_rules::turn::Phase;

/// Jeu de plateau tactique au tour par tour, sur la Seconde Guerre mondiale
#[derive(Debug, Parser)]
#[command(version, arg_required_else_help = true)]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Affiche les phases d'un tour de joueur, dans l'ordre
    Phases,
    /// Fait jouer l'ordinateur contre lui-même, pour juger l'équilibre d'un scénario
    Simuler {
        /// Scénario : nom de son fichier, sans « .toml »
        scenario: Option<String>,
        /// Nombre de parties
        #[arg(long, default_value_t = 200)]
        parties: u32,
        /// Dossier des fichiers du jeu
        #[arg(long, default_value = "data")]
        data: PathBuf,
    },
    /// Vérifie les cartes, les unités et les scénarios
    Verifier {
        /// Dossier des fichiers du jeu
        #[arg(default_value = "data")]
        dossier: PathBuf,
    },
}

fn main() -> ExitCode {
    match Arguments::parse().command {
        Command::Phases => {
            for (number, phase) in (1..).zip(Phase::ALL) {
                println!("{number}. {phase}");
            }
        }
        Command::Simuler {
            scenario,
            parties,
            data,
        } => match GameData::load(&data) {
            Ok(data) => return simulate(&data, scenario.as_deref(), parties),
            Err(problems) => {
                for problem in &problems {
                    eprintln!("{problem}");
                }
                return ExitCode::FAILURE;
            }
        },
        Command::Verifier { dossier } => match GameData::load(&dossier) {
            Ok(data) => println!(
                "Fichiers corrects : {} nations, {} terrains, {} unités, {} carte(s), {} scénario(s).",
                data.nations.len(),
                data.terrains.len(),
                data.units.len(),
                data.maps.len(),
                data.scenarios.len()
            ),
            Err(problems) => {
                for problem in &problems {
                    eprintln!("{problem}");
                }
                eprintln!("{} problème(s) dans {}.", problems.len(), dossier.display());
                return ExitCode::FAILURE;
            }
        },
    }
    ExitCode::SUCCESS
}

/// Plays battles between computers and counts the victories and the losses.
fn simulate(data: &GameData, scenario: Option<&str>, battles: u32) -> ExitCode {
    let Some((key, scenario)) = choose(data, scenario) else {
        eprintln!("Scénario introuvable.");
        return ExitCode::FAILURE;
    };
    let mut victories = 0;
    let mut left = vec![0; scenario.sides.len()];
    let mut start = left.clone();
    for seed in 0..battles {
        let mut battle = Battle::new(data, scenario, u64::from(seed));
        for unit in &battle.units {
            start[unit.side] += u32::from(unit.left);
        }
        while !battle.is_over() {
            let order = battle.decide(data);
            if let Err(refusal) = battle.apply(data, order) {
                eprintln!("Ordre refusé à l'ordinateur : {refusal}");
                return ExitCode::FAILURE;
            }
        }
        victories += u32::from(battle.attackers_won() == Some(true));
        for unit in &battle.units {
            left[unit.side] += u32::from(unit.left);
        }
    }
    println!(
        "{key} : l'attaque gagne {victories} parties sur {battles} ({} %).",
        100 * victories / battles.max(1)
    );
    for (side, camp) in scenario.sides.iter().enumerate() {
        println!(
            "{} : {} % des effectifs perdus.",
            camp.name.fr,
            100 - 100 * left[side] / start[side].max(1)
        );
    }
    ExitCode::SUCCESS
}
