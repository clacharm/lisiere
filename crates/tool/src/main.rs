use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lisiere_outside::ask::{Player, Silence};
use lisiere_outside::report::{MOST_OPTIONS, report};
use lisiere_rules::battle::{Battle, BattleUnit, Order as BattleOrder, Refusal, choose};
use lisiere_rules::computer::Level;
use lisiere_rules::data::{GameData, Scenario, Text};
use lisiere_rules::generator::{self, Kind, Recipe};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{Map, parse_position};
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
    /// Fait jouer une IA extérieure contre l'ordinateur : voir docs/API.md
    Affronter(Duel),
    /// Écrit ce que reçoit une IA extérieure à son premier choix, en JSON
    Situation {
        /// Scénario : nom de son fichier, sans « .toml »
        scenario: Option<String>,
        /// Dossier des fichiers du jeu
        #[arg(long, default_value = "data")]
        data: PathBuf,
    },
    /// Fabrique une carte, ou refait une partie d'une carte
    Generer(Order),
    /// Vérifie les cartes, les unités et les scénarios
    Verifier {
        /// Dossier des fichiers du jeu
        #[arg(default_value = "data")]
        dossier: PathBuf,
    },
}

/// A battle between a player from outside and the computer.
#[derive(Debug, clap::Args)]
struct Duel {
    /// Scénario : nom de son fichier, sans « .toml »
    scenario: Option<String>,
    /// Adresse de l'IA. Sans elle, Ollama sur ce poste
    #[arg(long, value_name = "ADRESSE", required_unless_present = "modele")]
    ia: Option<String>,
    /// Modèle d'Ollama
    #[arg(long, value_name = "NOM")]
    modele: Option<String>,
    /// L'IA défend au lieu d'attaquer
    #[arg(long)]
    defend: bool,
    /// Niveau de l'ordinateur en face
    #[arg(long, default_value_t)]
    niveau: Level,
    /// Une autre graine donne d'autres dés
    #[arg(long, default_value_t = 1)]
    graine: u64,
    /// Dossier des fichiers du jeu
    #[arg(long, default_value = "data")]
    data: PathBuf,
}

/// Plays one battle against a player from outside. What to tell the user, or what went wrong.
fn duel(data: &GameData, order: Duel) -> Result<String, String> {
    let (key, scenario) = choose(data, order.scenario.as_deref()).ok_or("Scénario introuvable.")?;
    let player = Player::at(order.ia, order.modele);
    let mut battle = Battle::new(data, scenario, order.graine);
    let (mut asked, mut unclear, mut turn) = (0, 0, 0);
    while !battle.is_over() {
        if battle.clock.turn != turn {
            turn = battle.clock.turn;
            eprintln!("Tour {turn} sur {}", battle.turns);
        }
        let attacks = battle.teams[battle.clock.acting] == battle.attacker;
        let orders = if attacks == order.defend {
            vec![battle.decide(data, order.niveau)]
        } else {
            match player.orders(data, scenario, &battle) {
                Ok(orders) => {
                    asked += 1;
                    orders
                }
                Err(Silence::Unclear(_)) => {
                    unclear += 1;
                    vec![battle.decide(data, order.niveau)]
                }
                Err(silence) => return Err(silence.to_string()),
            }
        };
        let clock = battle.clock;
        for (rank, order) in orders.into_iter().enumerate() {
            // The first orders may have made the others impossible.
            if battle.clock != clock || battle.is_over() {
                break;
            }
            if let Err(refusal) = battle.apply(data, order)
                && rank == 0
            {
                return Err(refusal.to_string());
            }
        }
    }
    let won = battle.attackers_won() == Some(!order.defend);
    Ok(format!(
        "{key} : {} {}. {asked} décisions, {unclear} réponses incomprises.",
        player.name(),
        if won { "gagne" } else { "perd" }
    ))
}

/// The first report where there is something to choose.
fn situation(data: &GameData, scenario: Option<&str>) -> Result<String, String> {
    let (_, scenario) = choose(data, scenario).ok_or("Scénario introuvable.")?;
    let mut battle = Battle::new(data, scenario, 1);
    let mut options = battle.options(data, MOST_OPTIONS);
    while options.len() == 1 && !battle.is_over() {
        battle
            .apply(data, BattleOrder::EndPhase)
            .map_err(|refusal| refusal.to_string())?;
        options = battle.options(data, MOST_OPTIONS);
    }
    let report = report(data, scenario, &battle, &options);
    serde_json::to_string_pretty(&report).map_err(|error| error.to_string())
}

/// Says how a command went.
fn tell(done: Result<String, String>) -> ExitCode {
    match done {
        Ok(done) => {
            println!("{done}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn load(folder: &Path) -> Result<GameData, String> {
    GameData::load(folder).map_err(|problems| {
        let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })
}

/// What to make, and how.
#[derive(Debug, clap::Args)]
struct Order {
    /// Nom du fichier de la carte, sans « .toml »
    carte: String,
    /// Paysage : plaine, foret, riviere, cote, montagne, desert ou ville
    #[arg(long = "type", default_value_t)]
    kind: Kind,
    /// Colonnes
    #[arg(long, default_value_t = 34)]
    largeur: usize,
    /// Lignes
    #[arg(long, default_value_t = 22)]
    hauteur: usize,
    /// Une autre graine donne une autre carte
    #[arg(long, default_value_t = 1)]
    graine: u64,
    /// Part de bois, sur 100 (par défaut, celle du type ; de même pour les suivantes)
    #[arg(long)]
    bois: Option<u8>,
    /// Part de champs
    #[arg(long)]
    champs: Option<u8>,
    /// Part de maisons
    #[arg(long)]
    maisons: Option<u8>,
    /// Part de rochers
    #[arg(long)]
    rochers: Option<u8>,
    /// Part de sable
    #[arg(long)]
    sable: Option<u8>,
    /// Part de mer, le long d'un côté
    #[arg(long)]
    mer: Option<u8>,
    /// Part de collines, quel que soit ce qui les couvre
    #[arg(long)]
    collines: Option<u8>,
    /// Une rivière traverse la carte, ou non
    #[arg(long)]
    riviere: Option<bool>,
    /// Nombre de routes
    #[arg(long)]
    routes: Option<u8>,
    /// Refait seulement une partie d'une carte existante, d'un coin à l'autre : « D3:K9 »
    #[arg(long)]
    refaire: Option<String>,
    /// Remplace le fichier s'il existe
    #[arg(long)]
    remplacer: bool,
    /// Dossier des fichiers du jeu
    #[arg(long, default_value = "data")]
    data: PathBuf,
}

/// Makes a map and writes its file. What to tell the user, or what went wrong.
fn make(data: &GameData, order: &Order) -> Result<String, String> {
    let name = &order.carte;
    let simple =
        |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || "_-".contains(letter);
    if name.is_empty() || !name.chars().all(simple) {
        return Err("nom de carte : lettres minuscules sans accent, chiffres, « - » et « _ »".into());
    }
    let mut recipe = Recipe::new(order.kind, order.largeur, order.hauteur, order.graine);
    for (share, wanted) in [
        (&mut recipe.woods, order.bois),
        (&mut recipe.fields, order.champs),
        (&mut recipe.houses, order.maisons),
        (&mut recipe.rocks, order.rochers),
        (&mut recipe.sand, order.sable),
        (&mut recipe.sea, order.mer),
        (&mut recipe.hills, order.collines),
        (&mut recipe.roads, order.routes),
    ] {
        *share = wanted.unwrap_or(*share);
    }
    recipe.river = order.riviere.unwrap_or(recipe.river);
    let path = order.data.join("maps").join(format!("{name}.toml"));
    let map = if let Some(area) = &order.refaire {
        let map = data
            .maps
            .get(name)
            .ok_or_else(|| format!("carte « {name} » inconnue"))?;
        generator::redraw(map, &rectangle(map, area)?, &recipe, &data.terrains)
    } else {
        // Drawing again a part of a map is meant to change its file.
        if path.exists() && !order.remplacer {
            return Err(format!("{} existe déjà : ajouter --remplacer", path.display()));
        }
        let name = Text {
            fr: name.clone(),
            en: None,
        };
        generator::generate(name, &recipe, &data.terrains)
    };
    let map = map.map_err(|trouble| trouble.to_string())?;
    write(&path, &map.to_file(&data.terrains))?;
    let (width, height) = map.size();
    Ok(format!("{} : {width} × {height} hexagones.", path.display()))
}

/// The hexagons between two corners, such as `D3:K9`.
fn rectangle(map: &Map, area: &str) -> Result<HashSet<Hex>, String> {
    let corners = area.split_once(':').and_then(|(one, other)| {
        let grid = |text| parse_position(text).map(|hex| (hex.q, hex.r + hex.q / 2));
        Some((grid(one)?, grid(other)?))
    });
    let (one, other) = corners.ok_or_else(|| format!("zone « {area} » mal écrite : attendu D3:K9"))?;
    let between = |value: i16, one: i16, other: i16| (one.min(other)..=one.max(other)).contains(&value);
    let hexes = map.hexes().map(|(hex, _)| hex);
    Ok(hexes
        .filter(|hex| between(hex.q, one.0, other.0) && between(hex.r + hex.q / 2, one.1, other.1))
        .collect())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| format!("{} : {error}", path.display()))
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
        Command::Affronter(order) => return tell(load(&order.data).and_then(|data| duel(&data, order))),
        Command::Situation { scenario, data } => {
            return tell(load(&data).and_then(|data| situation(&data, scenario.as_deref())));
        }
        Command::Generer(order) => {
            return tell(load(&order.data).and_then(|data| make(&data, &order)));
        }
        Command::Verifier { dossier } => match GameData::load(&dossier) {
            Ok(data) => println!(
                "Fichiers corrects : {} nations, {} terrains, {} unités, {} avions, {} carte(s), {} scénario(s), {} campagne(s).",
                data.nations.len(),
                data.terrains.len(),
                data.units.len(),
                data.aircraft.len(),
                data.maps.len(),
                data.scenarios.len(),
                data.campaigns.len()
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

/// Every unit of a battle, with the reinforcements still expected.
fn men(battle: &Battle) -> impl Iterator<Item = &BattleUnit> {
    let expected = battle.arrivals.iter().map(|arrival| &arrival.unit);
    battle.units.iter().chain(expected)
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
        for unit in men(&battle) {
            tally.start[unit.side] += u32::from(unit.left);
        }
        while !battle.is_over() {
            let attacks = battle.teams[battle.clock.acting] == battle.attacker;
            let order = battle.decide(data, levels[usize::from(!attacks)]);
            battle.apply(data, order)?;
        }
        tally.victories += u32::from(battle.attackers_won() == Some(true));
        for unit in men(&battle) {
            tally.left[unit.side] += u32::from(unit.left);
        }
    }
    Ok(tally)
}
