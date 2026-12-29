use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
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
