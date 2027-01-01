//! The window of the game: shows a scenario, its map and its units.
// On Windows, no black console behind the game once it is installed.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod advice;
mod bar;
mod board;
mod defences;
mod draft;
mod editor;
mod figures;
mod ground;
mod landscape;
mod lang;
mod layout;
mod menu;
mod night;
mod noise;
mod options;
mod pages;
mod panel;
mod play;
mod relief;
mod rival;
mod rulebook;
mod scenery;
mod sky;
mod solid;
mod sound;
mod store;
mod texts;
mod tiles;
mod tips;
mod troops;
mod ui;
mod view;
mod works;
mod worlds;

use std::collections::VecDeque;
use std::env;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use clap::{FromArgMatches, Parser};
use lisiere_outside::ask::Player;
use lisiere_rules::air::Raid;
use lisiere_rules::battle::{Battle, Order, choose};
use lisiere_rules::computer::Level;
use lisiere_rules::data::{GameData, Lang, Scenario};
use lisiere_rules::map::{Map, parse_position};
use lisiere_rules::save::{Save, Stage};
use lisiere_rules::turn::{Clock, Phase};

/// Jeu de plateau tactique au tour par tour, de 1940 à une invasion venue d'ailleurs
#[derive(Debug, Parser)]
#[command(version)]
struct Arguments {
    /// Scénario à ouvrir sans passer par le menu : nom de son fichier, sans « .toml »
    scenario: Option<String>,
    /// Niveau de l'ordinateur : facile, normal ou difficile
    #[arg(long, default_value_t)]
    niveau: Level,
    /// Fait jouer l'adversaire par une IA extérieure, à cette adresse : voir docs/API.md
    #[arg(long, value_name = "ADRESSE")]
    ia: Option<String>,
    /// Modèle d'Ollama qui joue l'adversaire. Sans --ia, sur ce poste
    #[arg(long, value_name = "NOM")]
    modele: Option<String>,
    /// Montre une carte seule, sans bataille : nom de son fichier, sans « .toml »
    #[arg(long, conflicts_with = "scenario")]
    carte: Option<String>,
    /// Montre la bataille en relief ; la touche B passe d'une vue à l'autre
    #[arg(long)]
    relief: bool,
    /// Coupe le son
    #[arg(long)]
    muet: bool,
    /// Langue du jeu : fr ou en (par défaut, celle des réglages, sinon celle du système)
    #[arg(long, value_parser = language)]
    langue: Option<Lang>,
    /// Dossier des fichiers du jeu (par défaut, celui de l'installation, sinon « data »)
    #[arg(long)]
    data: Option<PathBuf>,
    /// Reprend la partie en cours sans passer par le menu
    #[arg(long, conflicts_with = "scenario")]
    reprendre: bool,
    /// Dossier des parties sauvegardées (par défaut, celui du système)
    #[arg(long)]
    parties: Option<PathBuf>,
    /// Enregistre une image de la fenêtre dans ce fichier PNG, puis quitte
    #[arg(long)]
    capture: Option<PathBuf>,
    /// Secondes avant l'image de « --capture », pour voir une bataille avancer
    #[arg(long, hide = true, requires = "capture", default_value_t = 4.0)]
    attente: f32,
    /// Attend ensuite le premier tir pour prendre l'image
    #[arg(long, hide = true, requires = "capture")]
    tir: bool,
    /// Choisit d'avance les unités d'un hexagone, pour essayer l'affichage
    #[arg(long, hide = true)]
    select: Option<String>,
    /// Fait comme si le curseur était sur cet hexagone, pour essayer l'affichage
    #[arg(long, hide = true)]
    hover: Option<String>,
    /// Amène la vue sur cet hexagone, pour essayer l'affichage
    #[arg(long, hide = true)]
    focus: Option<String>,
    /// Distance de la vue amenée avec « --focus », pour essayer l'affichage : 0,5 de très près
    #[arg(long, hide = true, requires = "focus")]
    distance: Option<f32>,
    /// Tourne d'avance la vue en relief, en degrés, pour essayer l'affichage
    #[arg(long, hide = true, default_value_t = 0.0, allow_negative_numbers = true)]
    tourner: f32,
    /// Déplace d'avance les unités choisies, pour essayer l'affichage
    #[arg(long, hide = true, requires = "select")]
    go: Option<String>,
    /// Fait tirer d'avance les unités choisies, pour essayer l'affichage
    #[arg(long, hide = true, requires = "select")]
    fire: Option<String>,
    /// Fait embarquer d'avance les unités choisies, pour essayer l'affichage
    #[arg(long, hide = true, requires = "select")]
    charge: bool,
    /// Va d'avance à la phase d'avance, pour essayer l'affichage des assauts
    #[arg(long, hide = true)]
    assaut: bool,
    /// Finit d'avance la première phase, pour voir jouer l'ordinateur
    #[arg(long, hide = true)]
    pass: bool,
    /// Ouvre l'aide dès le départ
    #[arg(long, hide = true)]
    aide: bool,
    /// Vise avec le premier avion, sans attendre son tour
    #[arg(long, hide = true)]
    avion: bool,
    /// Ouvre l'éditeur sur une copie de cette carte, ou sur une nouvelle avec « nouvelle »
    #[arg(long, conflicts_with_all = ["scenario", "carte", "reprendre"])]
    editer: Option<String>,
    /// Ouvre l'éditeur de scénarios sur une copie de ce scénario
    #[arg(long, conflicts_with_all = ["scenario", "carte", "reprendre", "editer"])]
    composer: Option<String>,
    /// Onglet de l'éditeur, pour essayer l'affichage : dessiner, generer ou refaire pour une carte,
    /// bataille, camps, unites, obstacles, avions ou objectifs pour un scénario
    #[arg(long, hide = true)]
    onglet: Option<String>,
    /// Ouvre une page du menu dès le départ : scenarios, campagnes ou parties
    #[arg(long, hide = true)]
    page: Option<String>,
    /// Ouvre les réglages dès le départ
    #[arg(long, hide = true)]
    reglages: bool,
    /// Demande conseil dès le départ, pour essayer l'affichage
    #[arg(long, hide = true)]
    conseil: bool,
    /// Ouvre la liste des troupes dès le départ
    #[arg(long, hide = true)]
    troupes: bool,
}

/// What the player makes instead of playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Editing {
    Map,
    Scenario,
}

/// The battle shown and everything it refers to.
#[derive(Debug, Resource)]
pub struct Game {
    pub data: GameData,
    pub scenario: Scenario,
    pub battle: Battle,
    /// Key of the scenario.
    pub key: String,
    /// The dice it began with.
    pub seed: u64,
    /// The campaign it belongs to.
    pub stage: Option<Stage>,
    /// Changes with each battle: what was drawn or thought for another one is out of date.
    pub number: u32,
    /// Changes when the whole map must be painted again, in the same place.
    pub redrawn: u32,
    /// Changes when the units or the objectives are no longer the same, in the scenario editor.
    pub relaid: u32,
    /// The editor that is open, without any battle.
    pub editing: Option<Editing>,
    /// Orders given before the player could do anything: until then, there is nothing to keep.
    pub untouched: usize,
    /// Whether the player has begun. Otherwise the battle is only there behind the menu.
    pub playing: bool,
    /// The side of the player.
    pub player: usize,
    /// The side whose eyes the window shows.
    pub viewer: usize,
    /// How well the computer plays.
    pub level: Level,
    /// Who plays from outside instead of the computer.
    pub outside: Option<Player>,
    /// The orders that this player has given at once, and when: those left to carry out.
    pub promised: Option<(Clock, VecDeque<Order>)>,
    /// What is about to be heard.
    pub sounds: sound::Queue,
    /// What the last order or phase caused, line by line.
    pub news: Vec<play::News>,
    /// What the player has been advised to do.
    pub advice: Option<advice::Advice>,
    /// The raids that have just struck, until the window shows them.
    pub raids: Vec<Raid>,
}

impl Game {
    pub fn new(data: GameData, scenario: Scenario, battle: Battle) -> Self {
        let player = menu::usual_side(&scenario);
        Self {
            data,
            scenario,
            battle,
            key: String::new(),
            seed: 0,
            stage: None,
            number: 0,
            redrawn: 0,
            relaid: 0,
            editing: None,
            untouched: 0,
            playing: true,
            player,
            viewer: player,
            level: Level::default(),
            outside: None,
            promised: None,
            sounds: sound::Queue::default(),
            news: Vec::new(),
            advice: None,
            raids: Vec::new(),
        }
    }

    /// Whether the player has won, once the battle is over.
    pub fn won(&self) -> Option<bool> {
        let attacks = self.battle.teams[self.player] == self.battle.attacker;
        self.battle.attackers_won().map(|won| won == attacks)
    }

    pub fn save(&self) -> Save {
        let (level, stage) = (self.level.to_string(), self.stage.clone());
        Save::new(&self.battle, &self.key, self.seed, self.player, &level, stage)
    }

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
struct Capture {
    path: PathBuf,
    after: f32,
    /// Waits for a shot.
    shot: bool,
}

/// The data that came with the program: inside the Mac application, beside `bin` once installed,
/// or next to the program in the folder that is downloaded.
fn installed(program: &Path) -> Option<PathBuf> {
    let beside = program.parent()?;
    let above = beside.parent()?;
    let mut folders = ["Resources/data", "share/lisiere-data/data"]
        .into_iter()
        .map(|folder| above.join(folder))
        .chain([beside.join("data")]);
    folders.find(|folder| folder.is_dir())
}

/// The language asked for on the command line.
fn language(code: &str) -> Result<Lang, String> {
    let known = Lang::ALL.into_iter().find(|lang| lang.code() == code);
    known.ok_or_else(|| "langues possibles : fr, en".into())
}

/// The battle waits while a window covers the map.
fn no_page(opened: Res<ui::Opened>) -> bool {
    opened.page.is_none()
}

fn main() -> AppExit {
    let asked = options::command(lang::of_the_system()).get_matches();
    let arguments = Arguments::from_arg_matches(&asked).unwrap_or_else(|error| error.exit());
    // Before the first text: even what goes wrong is said in the language of the player.
    let folder_of_the_player = arguments.parties.clone().or_else(store::usual);
    let language = lang::first(arguments.langue, &store::Store(folder_of_the_player));
    lang::set(language);
    let folder = arguments.data.or_else(|| installed(&env::current_exe().ok()?));
    let data = match GameData::load(&folder.unwrap_or_else(|| "data".into())) {
        Ok(data) => data,
        Err(problems) => {
            for problem in problems {
                eprintln!("{}", problem.say(lang::now()));
            }
            return AppExit::error();
        }
    };
    let Some((key, scenario)) = choose(&data, arguments.scenario.as_deref()) else {
        let known: Vec<_> = data.scenarios.keys().map(String::as_str).collect();
        eprintln!("{}", texts::unknown_scenario(&known));
        return AppExit::error();
    };
    let (key, mut scenario) = (key.clone(), scenario.clone());
    let map_alone = arguments.carte.is_some();
    if let Some(key) = arguments.carte {
        let Some(map) = data.maps.get(&key) else {
            let known: Vec<_> = data.maps.keys().map(String::as_str).collect();
            eprintln!("{}", texts::unknown_map(&known));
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
    let seed = menu::seed();
    let battle = Battle::new(&data, &scenario, seed);
    let mut game = Game::new(data, scenario, battle);
    game.key = key;
    game.seed = seed;
    game.level = arguments.niveau;
    if arguments.ia.is_some() || arguments.modele.is_some() {
        game.outside = Some(Player::at(arguments.ia, arguments.modele));
    }
    // Without anything to open, the menu comes first.
    game.playing = arguments.scenario.is_some() || map_alone;
    // Images and maps alone are not games.
    let kept = arguments.capture.is_none() && !map_alone || arguments.parties.is_some();
    let store = store::Store(arguments.parties.or_else(store::usual).filter(|_| kept));
    if arguments.scenario.is_some() {
        let _ = store.set_aside();
    }
    play::next_decision(&mut game);
    game.untouched = game.battle.orders.len();
    // To try the display of a movement.
    while (arguments.go.is_some() || arguments.charge) && game.battle.clock.phase != Phase::Movement {
        if game.battle.apply(&game.data, Order::EndPhase).is_err() {
            break;
        }
    }
    // To try the display of an assault.
    while arguments.assaut && !game.battle.is_over() && game.battle.clock.phase != Phase::Advance {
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

    // To try the page between two battles, the scenario takes its place in its campaign.
    if arguments.page.as_deref().and_then(ui::Page::named) == Some(ui::Page::Between) {
        game.stage = menu::stage_of(&game.data, &game.key);
    }

    if arguments.charge {
        play::load(&mut game, &mut selection);
    }

    if let Some(to) = arguments.go.as_deref().and_then(parse_position) {
        let units = std::mem::take(&mut selection).units;
        if let Err(refusal) = game.battle.apply(&game.data, Order::Move { units, to }) {
            eprintln!("{}", texts::refusal(refusal));
        }
    }

    if arguments.avion {
        for support in &mut game.battle.air {
            support.turn = 1;
        }
        selection.call(&game);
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

    let mut editor = editor::Editor::default();
    if let Some(key) = arguments.editer {
        let source = if key == "nouvelle" {
            editor::Source::New
        } else {
            editor::Source::Game(key)
        };
        if let Err(why) = editor.open(&mut game, &store, &source) {
            eprintln!("{why}");
            return AppExit::error();
        }
        match arguments.onglet.as_deref() {
            Some("generer") => editor.tab = editor::Tab::Make,
            Some("refaire") => editor.tab = editor::Tab::Again,
            _ => {}
        }
    }

    let mut draft = draft::Draft::default();
    if let Some(key) = arguments.composer {
        if let Err(why) = draft.open(&mut game, &store, &draft::Source::Game(key)) {
            eprintln!("{why}");
            return AppExit::error();
        }
        if let Some(tab) = arguments.onglet.as_deref().and_then(draft::Tab::named) {
            draft.tab = tab;
        }
    }

    let hovered = arguments.hover.as_deref().and_then(parse_position);
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Lisière".into(),
            // Same identifier as the .desktop file: Linux desktops use it to find the icon.
            name: Some("io.github.clacharm.lisiere".into()),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb_u8(0x4a, 0x45, 0x39)))
    .insert_resource(store)
    .insert_resource(lang::Language(language))
    .insert_resource(menu::Menu::asking(
        arguments.reprendre.then_some(menu::Request::Resume),
    ))
    .init_resource::<play::EndAsked>()
    .insert_resource(editor)
    .init_resource::<editor::Samples>()
    .insert_resource(draft)
    .insert_resource(ui::Opened {
        troops: arguments.troupes,
        sort: ui::Sort::default(),
        page: arguments
            .aide
            .then_some(ui::Page::Help)
            .or(arguments.reglages.then_some(ui::Page::Settings))
            .or(arguments.page.as_deref().and_then(ui::Page::named))
            .or((!game.playing).then_some(ui::Page::Home)),
        rules: selection
            .units
            .first()
            .map(|unit| game.battle.units[*unit].kind.clone()),
    })
    .insert_resource(selection)
    .insert_resource(advice::Adviser::asking(arguments.conseil))
    .insert_resource(game)
    .insert_resource(relief::Relief {
        turn: arguments.tourner.to_radians(),
        ..relief::Relief::new(arguments.relief)
    })
    .init_resource::<play::Tracer>()
    .init_resource::<rival::Rivals>()
    .add_systems(Update, rival::look)
    .add_observer(ui::flash)
    .add_systems(Update, (ui::hover, ui::fade))
    .init_resource::<Fonts>()
    .init_resource::<board::Cards>()
    .insert_resource(sound::Volume {
        muted: arguments.muet || arguments.capture.is_some(),
        ..default()
    })
    .insert_resource(view::Pointed {
        hovered,
        chosen: None,
        focus: arguments
            .focus
            .as_deref()
            .and_then(parse_position)
            .map(|hex| match arguments.distance {
                Some(scale) => view::Goal::View(layout::centre(hex), scale),
                None => view::Goal::at(hex),
            }),
        followed: None,
        frozen: hovered.is_some(),
    })
    .add_systems(
        Startup,
        (
            open_eyes,
            relief::open_eye,
            relief::hang,
            sound::prepare,
            panel::build,
            bar::build,
            troops::build,
            pages::build,
            pages::hang.run_if(|game: Res<Game>| !game.playing),
        ),
    )
    .add_systems(
        Update,
        (
            (
                // Before anything is written.
                lang::follow,
                editor::type_name,
                draft::type_text,
                // Before anything that counts on the counters: the units change here.
                (draft::draw, draft::save).chain().run_if(draft::drafting),
            )
                .chain(),
            (
                menu::serve,
                menu::refresh,
                board::clear.run_if(board::another),
                board::draw_map.run_if(board::another),
                (board::draw_objectives, board::lift_counters).run_if(board::laid_again),
                board::draw_counters.run_if(resource_changed::<Game>),
            )
                .chain(),
            (board::finish_map, view::fit).chain(),
            (relief::turn.run_if(relief::shown), view::navigate).chain(),
            (
                view::focus,
                view::come_back,
                tiles::lay,
                relief::switch,
                relief::place_handles,
                relief::look.run_if(relief::shown),
            )
                .chain(),
            view::point,
            (
                play::act.run_if(no_page).run_if(editor::not_editing),
                advice::serve,
            )
                .chain(),
            (
                editor::draw,
                editor::follow_recipe,
                editor::save,
                editor::show_area,
                editor::paint_samples,
            )
                .chain()
                .run_if(editor::editing),
            ui::keys,
            play::play_computer.run_if(no_page).run_if(editor::not_editing),
            board::draw_counters.run_if(resource_changed::<Game>),
            play::show_reach.run_if(resource_changed::<play::Selection>),
            play::preview,
            play::march,
            (play::show_ready.run_if(resource_changed::<Game>), board::face).chain(),
            (
                board::count_men,
                board::show_facing,
                works::show,
                night::fall,
                board::draw_changes,
            )
                .run_if(resource_changed::<Game>),
            (
                view::highlight,
                (play::outline_chosen, play::frame_shot).run_if(not(relief::shown)),
                advice::draw,
            ),
            (play::flash, sky::take_off, sky::fly, sky::drift).chain(),
            (
                (
                    relief::lay,
                    relief::repaint,
                    relief::lay_pictures,
                    relief::fortify,
                    relief::wave,
                    relief::lay_marks,
                    relief::fly,
                    relief::darken,
                    relief::carve,
                    relief::follow,
                    relief::ring,
                    relief::tell,
                    relief::caption,
                )
                    .chain()
                    .run_if(relief::shown),
                relief::hush.run_if(not(relief::shown)),
            ),
            (
                menu::keep.run_if(resource_changed::<Game>),
                pages::scroll,
                pages::cover,
                panel::follow,
                bar::follow.run_if(resource_changed::<Game>),
                troops::follow,
                (troops::scroll, troops::reveal, panel::fit, panel::scroll).chain(),
                sound::keys,
                sound::play,
                pages::follow,
            ),
        )
            .chain(),
    );
    if let Some(path) = arguments.capture {
        app.insert_resource(Capture {
            path,
            after: arguments.attente,
            shot: arguments.tir,
        })
        .add_systems(Update, capture);
    }
    app.run()
}

fn open_eyes(mut commands: Commands) {
    // Without a mark, the panels could go to the camera of the relief view, which is off.
    commands.spawn((Camera2d, IsDefaultUiCamera));
}

/// Waits until the graphics card has everything, saves an image, then leaves.
fn capture(
    mut commands: Commands,
    asked: Res<Capture>,
    (time, tracer): (Res<Time>, Res<play::Tracer>),
    painting: Query<(), With<board::Painting>>,
    (mut waited, mut taken): (Local<f32>, Local<Option<f32>>),
    mut exit: MessageWriter<AppExit>,
) {
    // The first shots come before the fine picture of the map.
    if !painting.is_empty() && !asked.shot {
        return;
    }
    *waited += time.delta_secs();
    let now = *waited >= asked.after && (!asked.shot || tracer.is_plain());
    if taken.is_none() && now {
        *taken = Some(*waited);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(asked.path.clone()));
    }
    if taken.is_some_and(|taken| *waited >= taken + 2.0) {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_panels_belong_to_the_flat_view_at_the_start() {
        let mut app = App::new();
        app.add_systems(Startup, (relief::open_eye, open_eyes));
        app.update();
        let mut marked = app
            .world_mut()
            .query_filtered::<Has<Camera2d>, With<IsDefaultUiCamera>>();
        let marked: Vec<bool> = marked.iter(app.world()).collect();
        assert_eq!(marked, [true]);
    }

    #[test]
    fn an_installed_game_finds_its_data() {
        let root = env::temp_dir().join(format!("lisiere-installed-{}", std::process::id()));
        for (program, data) in [
            ("Contents/MacOS/lisiere", "Contents/Resources/data"),
            ("local/bin/lisiere", "local/share/lisiere-data/data"),
            ("Lisiere/lisiere", "Lisiere/data"),
        ] {
            let program = root.join(program);
            assert_eq!(installed(&program), None);
            fs::create_dir_all(root.join(data)).expect("folder");
            assert_eq!(installed(&program), Some(root.join(data)));
        }
        fs::remove_dir_all(root).expect("cleaned");
    }
}
