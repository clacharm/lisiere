//! The window of the game: shows a scenario, its map and its units.

mod bar;
mod board;
mod figures;
mod ground;
mod layout;
mod noise;
mod pages;
mod panel;
mod play;
mod sound;
mod texts;
mod troops;
mod ui;
mod view;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use clap::Parser;
use lisiere_rules::battle::{Battle, Order, choose};
use lisiere_rules::computer::Level;
use lisiere_rules::data::{Control, GameData, Scenario};
use lisiere_rules::map::{Map, parse_position};
use lisiere_rules::turn::Phase;

/// Jeu de plateau tactique au tour par tour, sur la Seconde Guerre mondiale
#[derive(Debug, Parser)]
#[command(version)]
struct Arguments {
    /// Scénario à ouvrir : nom de son fichier, sans « .toml »
    scenario: Option<String>,
    /// Niveau de l'ordinateur : facile, normal ou difficile
    #[arg(long, default_value_t)]
    niveau: Level,
    /// Montre une carte seule, sans bataille : nom de son fichier, sans « .toml »
    #[arg(long, conflicts_with = "scenario")]
    carte: Option<String>,
    /// Coupe le son
    #[arg(long)]
    muet: bool,
    /// Dossier des fichiers du jeu
    #[arg(long, default_value = "data")]
    data: PathBuf,
    /// Enregistre une image de la fenêtre dans ce fichier PNG, puis quitte
    #[arg(long)]
    capture: Option<PathBuf>,
    /// Choisit d'avance les unités d'un hexagone, pour essayer l'affichage
    #[arg(long, hide = true)]
    select: Option<String>,
    /// Fait comme si le curseur était sur cet hexagone, pour essayer l'affichage
    #[arg(long, hide = true)]
    hover: Option<String>,
    /// Amène la vue sur cet hexagone, pour essayer l'affichage
    #[arg(long, hide = true)]
    focus: Option<String>,
    /// Déplace d'avance les unités choisies, pour essayer l'affichage
    #[arg(long, hide = true, requires = "select")]
    go: Option<String>,
    /// Fait tirer d'avance les unités choisies, pour essayer l'affichage
    #[arg(long, hide = true, requires = "select")]
    fire: Option<String>,
    /// Finit d'avance la première phase, pour voir jouer l'ordinateur
    #[arg(long, hide = true)]
    pass: bool,
    /// Ouvre l'aide dès le départ
    #[arg(long, hide = true)]
    aide: bool,
    /// Ouvre les réglages dès le départ
    #[arg(long, hide = true)]
    reglages: bool,
    /// Ouvre la liste des troupes dès le départ
    #[arg(long, hide = true)]
    troupes: bool,
}

/// The battle shown and everything it refers to.
#[derive(Debug, Resource)]
pub struct Game {
    pub data: GameData,
    pub scenario: Scenario,
    pub battle: Battle,
    /// The side whose eyes the window shows.
    pub viewer: usize,
    /// How well the computer plays.
    pub level: Level,
    /// What is about to be heard.
    pub sounds: sound::Queue,
    /// What the last order or phase caused, line by line.
    pub news: Vec<play::News>,
}

impl Game {
    pub fn map(&self) -> &Map {
        // Loading the data has checked that the scenario names an existing map.
        &self.data.maps[&self.scenario.map]
    }
}

/// The fonts, included in the program: it never looks for them.
#[derive(Debug, Resource)]
pub struct Fonts {
    pub title: Handle<Font>,
    pub bold: Handle<Font>,
    pub medium: Handle<Font>,
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let mut fonts = world.resource_mut::<Assets<Font>>();
        let mut add = |bytes: &[u8]| fonts.add(Font::from_bytes(bytes.to_vec()));
        Self {
            title: add(include_bytes!("../assets/fonts/SpecialElite-Regular.ttf")),
            bold: add(include_bytes!("../assets/fonts/FiraSans-Bold.ttf")),
            medium: add(include_bytes!("../assets/fonts/FiraSans-Medium.ttf")),
        }
    }
}

#[derive(Debug, Resource)]
struct Capture(PathBuf);

/// The battle waits while a window covers the map.
fn no_page(opened: Res<ui::Opened>) -> bool {
    opened.page.is_none()
}

fn main() -> AppExit {
    let arguments = Arguments::parse();
    let data = match GameData::load(&arguments.data) {
        Ok(data) => data,
        Err(problems) => {
            for problem in problems {
                eprintln!("{problem}");
            }
            return AppExit::error();
        }
    };
    let Some((_, scenario)) = choose(&data, arguments.scenario.as_deref()) else {
        let known: Vec<_> = data.scenarios.keys().map(String::as_str).collect();
        eprintln!("Scénario introuvable. Scénarios présents : {}", known.join(", "));
        return AppExit::error();
    };
    let mut scenario = scenario.clone();
    if let Some(key) = arguments.carte {
        let Some(map) = data.maps.get(&key) else {
            let known: Vec<_> = data.maps.keys().map(String::as_str).collect();
            eprintln!("Carte introuvable. Cartes présentes : {}", known.join(", "));
            return AppExit::error();
        };
        scenario.name = map.name.clone();
        scenario.map = key;
        scenario.objectives.clear();
        for side in &mut scenario.sides {
            side.units.clear();
        }
    }
    // Other dice for each battle.
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs() ^ u64::from(time.subsec_nanos()));
    let battle = Battle::new(&data, &scenario, seed);
    let viewer = scenario
        .sides
        .iter()
        .position(|side| side.control == Control::Human)
        .unwrap_or(0);

    let mut game = Game {
        data,
        scenario,
        battle,
        viewer,
        level: arguments.niveau,
        news: Vec::new(),
        sounds: sound::Queue::default(),
    };
    play::next_decision(&mut game);
    // To try the display of a movement.
    while arguments.go.is_some() && game.battle.clock.phase != Phase::Movement {
        if game.battle.apply(&game.data, Order::EndPhase).is_err() {
            break;
        }
    }
    let mut selection = play::Selection::default();
    if let Some(hex) = arguments.select.as_deref().and_then(parse_position) {
        let units = (0..game.battle.units.len()).filter(|unit| game.battle.units[*unit].hex == hex);
        let units: Vec<_> = units.collect();
        selection.choose(&game, units.clone(), units);
    }

    if let Some(to) = arguments.go.as_deref().and_then(parse_position) {
        let units = std::mem::take(&mut selection).units;
        if let Err(refusal) = game.battle.apply(&game.data, Order::Move { units, to }) {
            eprintln!("{refusal}");
        }
    }

    if let Some(at) = arguments.fire.as_deref().and_then(parse_position) {
        let targets = std::mem::take(&mut selection).targets;
        if let Some((units, _)) = targets.get(&at).cloned() {
            play::carry_out(&mut game, Order::Fire { units, at });
        }
    }

    if arguments.pass {
        while play::player_acts(&game) && !game.battle.is_over() {
            if game.battle.apply(&game.data, Order::EndPhase).is_err() {
                break;
            }
        }
        play::next_decision(&mut game);
    }

    let hovered = arguments.hover.as_deref().and_then(parse_position);
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Lisière".into(),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb_u8(0x4a, 0x45, 0x39)))
    .insert_resource(game)
    .insert_resource(selection)
    .init_resource::<play::EndAsked>()
    .insert_resource(ui::Opened {
        troops: arguments.troupes,
        page: arguments
            .aide
            .then_some(ui::Page::Help)
            .or(arguments.reglages.then_some(ui::Page::Settings)),
    })
    .init_resource::<play::Tracer>()
    .init_resource::<Fonts>()
    .init_resource::<board::Cards>()
    .insert_resource(sound::Volume {
        muted: arguments.muet || arguments.capture.is_some(),
        ..default()
    })
    .insert_resource(view::Pointed {
        hovered,
        chosen: None,
        focus: arguments.focus.as_deref().and_then(parse_position),
        frozen: hovered.is_some(),
    })
    .add_systems(
        Startup,
        (
            open_eyes,
            sound::prepare,
            board::draw_map,
            board::draw_objectives,
            board::draw_counters,
            panel::build,
            bar::build,
            troops::build,
            pages::build,
        ),
    )
    .add_systems(
        Update,
        (
            view::fit,
            view::navigate,
            view::focus,
            view::point,
            play::act.run_if(no_page),
            ui::keys,
            play::play_computer.run_if(no_page),
            board::draw_counters.run_if(resource_changed::<Game>),
            play::show_reach.run_if(resource_changed::<play::Selection>),
            play::preview,
            play::march,
            play::show_ready.run_if(resource_changed::<Game>),
            (board::count_men, board::show_facing).run_if(resource_changed::<Game>),
            view::highlight,
            play::outline_chosen,
            play::flash,
            (
                panel::follow,
                bar::follow.run_if(resource_changed::<Game>),
                troops::follow,
                troops::scroll,
                sound::keys,
                sound::play,
                pages::follow,
            ),
        )
            .chain(),
    );
    if let Some(path) = arguments.capture {
        app.insert_resource(Capture(path)).add_systems(Update, capture);
    }
    app.run()
}

fn open_eyes(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Waits until the graphics card has everything, saves an image, then leaves.
fn capture(
    mut commands: Commands,
    path: Res<Capture>,
    time: Res<Time>,
    mut waited: Local<f32>,
    mut exit: MessageWriter<AppExit>,
) {
    let before = *waited;
    *waited += time.delta_secs();
    if before < 4.0 && *waited >= 4.0 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path.0.clone()));
    }
    if *waited >= 6.0 {
        exit.write(AppExit::Success);
    }
}
