use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lisiere_rules::battle::{Battle, Refusal, choose};
use lisiere_rules::computer::Level;
use lisiere_rules::data::{GameData, Scenario};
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
        /// Nombre de parties jouées en même temps
        #[arg(long, default_value_t = 4)]
        taches: u32,
        /// Niveau de l'ordinateur qui attaque : facile, normal ou difficile
        #[arg(long, default_value_t)]
        attaque: Level,
        /// Niveau de l'ordinateur qui défend
        #[arg(long, default_value_t)]
        defense: Level,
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
            taches,
            attaque,
            defense,
            data,
        } => match GameData::load(&data) {
            Ok(data) => return simulate(&data, scenario.as_deref(), parties, taches, [attaque, defense]),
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

/// What several battles add up to.
struct Tally {
    victories: u32,
    /// Men of each side at the start and at the end.
    start: Vec<u32>,
    left: Vec<u32>,
}

/// Plays battles between computers, several at a time, and counts the victories and the losses.
fn simulate(
    data: &GameData,
    scenario: Option<&str>,
    battles: u32,
    tasks: u32,
    levels: [Level; 2],
) -> ExitCode {
    let Some((key, scenario)) = choose(data, scenario) else {
        eprintln!("Scénario introuvable.");
        return ExitCode::FAILURE;
    };
    let tasks = tasks.max(1);
    let tallies: Option<Vec<Tally>> = std::thread::scope(|scope| {
        let start =
            |task| scope.spawn(move || play(data, scenario, (task..battles).step_by(tasks as usize), levels));
        let running: Vec<_> = (0..tasks).map(start).collect();
        running.into_iter().map(|task| task.join().ok()?.ok()).collect()
    });
    let Some(tallies) = tallies else {
        eprintln!("L'ordinateur a donné un ordre interdit.");
        return ExitCode::FAILURE;
    };
    let victories: u32 = tallies.iter().map(|tally| tally.victories).sum();
    println!(
        "{key}, attaque {} contre défense {} : l'attaque gagne {victories} parties sur {battles} ({} %).",
        levels[0],
        levels[1],
        100 * victories / battles.max(1)
    );
    for (side, camp) in scenario.sides.iter().enumerate() {
        let start: u32 = tallies.iter().map(|tally| tally.start[side]).sum();
        let left: u32 = tallies.iter().map(|tally| tally.left[side]).sum();
        let lost = 100 - 100 * left / start.max(1);
        println!("{} : {lost} % des effectifs perdus.", camp.name.fr);
    }
    ExitCode::SUCCESS
}

/// Plays one battle for each seed.
fn play(
    data: &GameData,
    scenario: &Scenario,
    seeds: impl Iterator<Item = u32>,
    levels: [Level; 2],
) -> Result<Tally, Refusal> {
    let sides = scenario.sides.len();
    let mut tally = Tally {
        victories: 0,
        start: vec![0; sides],
        left: vec![0; sides],
    };
    for seed in seeds {
        let mut battle = Battle::new(data, scenario, u64::from(seed));
        for unit in &battle.units {
            tally.start[unit.side] += u32::from(unit.left);
        }
        while !battle.is_over() {
            let attacks = battle.teams[battle.clock.acting] == battle.attacker;
            let order = battle.decide(data, levels[usize::from(!attacks)]);
            battle.apply(data, order)?;
        }
        tally.victories += u32::from(battle.attackers_won() == Some(true));
        for unit in &battle.units {
            tally.left[unit.side] += u32::from(unit.left);
        }
    }
    Ok(tally)
}
