//! The menu: new games, campaigns, saved games. It changes the battle without closing the window.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use lisiere_rules::battle::{Battle, State};
use lisiere_rules::data::{Campaign, Control, GameData, Scenario};
use lisiere_rules::save::{Stage, Unusable, played_by};
use lisiere_rules::veterans::Roster;

use crate::draft::{self, Draft};
use crate::editor::{self, Editor, Source};
use crate::lang::Say;
use crate::play::{News, Selection, Tone, Tracer, next_decision};
use crate::store::{Kept, OWN, Store};
use crate::ui::{FADED, GREEN, INK, Opened, Page, Pen, RED, column, row, sheet, spread};
use crate::view::Pointed;
use crate::{Editing, Game, pages, texts};

/// What a button of the menu asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Begins a battle: the scenario, the side of the player, and the campaign.
    Start(String, usize, Option<Stage>),
    /// Goes on with the game under way.
    Resume,
    Load(PathBuf),
    Save,
    /// Asks once more before.
    Delete(PathBuf),
    /// Opens the map editor.
    Edit(Source),
    /// Asks once more before.
    DeleteMap(PathBuf),
    /// Opens the scenario editor.
    Draft(draft::Source),
    /// Asks once more before.
    DeleteScenario(String),
    /// Goes from the map editor to the scenario editor, or back.
    Swap,
    Quit,
}

/// What the menu shows, and what it has been asked.
#[derive(Debug, Default, Resource)]
pub struct Menu {
    pub asked: Option<Request>,
    pub saves: Vec<Kept>,
    pub current: Option<Kept>,
    pub won: BTreeMap<String, usize>,
    /// The veterans after each battle won, for each campaign.
    pub veterans: BTreeMap<String, BTreeMap<usize, Roster>>,
    /// The maps of the player: their files and their names, or why they cannot be read.
    pub maps: Vec<(PathBuf, Result<String, String>)>,
    /// The scenarios of the player: their keys, and what they hold or why they cannot be read.
    pub scenarios: Vec<(String, Result<Scenario, String>)>,
    /// The war shown: the key of an extension, or none for the Second World War.
    pub era: Option<String>,
    /// The file about to be deleted.
    sure: Option<PathBuf>,
    /// What went well, or not.
    said: Option<(String, bool)>,
}

impl Menu {
    /// A menu with something to do as soon as the window opens.
    pub fn asking(asked: Option<Request>) -> Self {
        Self { asked, ..default() }
    }

    /// Whether a scenario is about the war shown.
    pub fn shows(&self, game: &Game, scenario: &Scenario) -> bool {
        game.data.era(scenario) == self.era.as_deref()
    }

    /// Whether a battle of a campaign has been won, in any order.
    fn has_won(&self, campaign: &str, battle: usize) -> bool {
        let known = self.veterans.get(campaign);
        self.won.get(campaign).is_some_and(|won| battle < *won)
            || known.is_some_and(|known| known.contains_key(&battle))
    }

    /// Whether the player has already asked to delete this file.
    pub fn is_sure(&self, path: &Path) -> bool {
        self.sure.as_deref() == Some(path)
    }
}

/// The dice of a new battle.
pub fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs() ^ u64::from(time.subsec_nanos()))
}

/// The side of the player, as the scenario suggests.
pub fn usual_side(scenario: &Scenario) -> usize {
    let human = |side: &lisiere_rules::data::ScenarioSide| side.control == Control::Human;
    scenario.sides.iter().position(human).unwrap_or(0)
}

/// The next battle of the campaign, after a victory.
pub fn next_battle(game: &Game) -> Option<Request> {
    let stage = game.stage.as_ref()?;
    let campaign = game.data.campaigns.get(&stage.campaign)?;
    game.won()?.then_some(())?;
    battle_of(
        game,
        &stage.campaign,
        campaign,
        (stage.battle + 1, survivors(game)),
    )
}

/// The veterans of the player after the present battle.
pub fn survivors(game: &Game) -> Roster {
    let Some(stage) = &game.stage else {
        return Roster::new();
    };
    game.battle.veterans(&game.data, game.player, &stage.veterans)
}

/// The present battle of the campaign once more, with the same veterans.
pub fn same_battle(game: &Game) -> Option<Request> {
    let stage = game.stage.clone()?;
    Some(Request::Start(game.key.clone(), game.player, Some(stage)))
}

/// The place of a scenario in the first campaign that has it.
pub fn stage_of(data: &GameData, scenario: &str) -> Option<Stage> {
    data.campaigns.iter().find_map(|(key, campaign)| {
        let battle = campaign.battles.iter().position(|battle| battle == scenario)?;
        Some(Stage {
            campaign: key.clone(),
            battle,
            veterans: Roster::new(),
        })
    })
}

/// Whether nothing has been played yet in this battle of a campaign.
pub fn is_new(game: &Game) -> bool {
    game.stage.is_some() && game.battle.orders.len() <= game.untouched && !game.battle.is_over()
}

fn battle_of(
    game: &Game,
    key: &str,
    campaign: &Campaign,
    (battle, veterans): (usize, Roster),
) -> Option<Request> {
    let scenario = campaign.battles.get(battle)?;
    let side = usual_side(game.data.scenarios.get(scenario)?);
    let stage = Stage {
        campaign: key.into(),
        battle,
        veterans,
    };
    Some(Request::Start(scenario.clone(), side, Some(stage)))
}

/// Reads the folder again when a page opens.
pub fn refresh(
    (opened, game): (Res<Opened>, Res<Game>),
    store: Res<Store>,
    mut menu: ResMut<Menu>,
    mut last: Local<Option<Page>>,
) {
    if opened.page == *last {
        return;
    }
    *last = opened.page;
    menu.sure = None;
    menu.said = None;
    read(&mut menu, &store, &game, opened.page);
}

fn read(menu: &mut Menu, store: &Store, game: &Game, page: Option<Page>) {
    // Reading maps takes time: only when they are shown.
    menu.maps = if matches!(page, Some(Page::Maps | Page::Drafts)) {
        store.maps(&game.data)
    } else {
        Vec::new()
    };
    menu.scenarios = store.scenarios();
    menu.saves = store.list();
    menu.current = store.current();
    menu.won = store.campaigns();
    menu.veterans = store.veterans();
}

/// Puts another battle in the place of the present one.
fn replace(game: &mut Game, key: String, scenario: Scenario, battle: Battle, seed: u64, player: usize) {
    game.key = key;
    game.scenario = scenario;
    game.battle = battle;
    game.seed = seed;
    game.viewer = player;
    game.player = player;
    game.news.clear();
    game.number += 1;
    game.playing = true;
    game.editing = None;
    game.untouched = 0;
    next_decision(game);
}

fn load(game: &mut Game, store: &Store, kept: &Kept) -> Result<(), String> {
    let save = kept.save.clone().map_err(texts::unusable)?;
    store.bring(&mut game.data, &save.scenario)?;
    let restored = save.restore(&game.data);
    let (scenario, battle) = restored.map_err(texts::unusable)?;
    game.level = save.level.parse().unwrap_or(game.level);
    game.stage = save.stage;
    replace(game, save.scenario, scenario, battle, save.seed, save.player);
    Ok(())
}

/// Does what the menu has been asked.
pub fn serve(
    mut game: ResMut<Game>,
    (mut menu, mut opened): (ResMut<Menu>, ResMut<Opened>),
    store: Res<Store>,
    (mut editor, mut draft): (ResMut<Editor>, ResMut<Draft>),
    (mut selection, mut pointed, mut tracer): (ResMut<Selection>, ResMut<Pointed>, ResMut<Tracer>),
    mut exit: MessageWriter<AppExit>,
) {
    if menu.asked.is_none() {
        return;
    }
    let Some(asked) = menu.asked.take() else {
        return;
    };
    menu.said = None;
    let sure = menu.sure.take();
    let failed = |error: &dyn std::fmt::Display| Some((texts::failed(error), false));
    let before = game.number;
    match asked {
        Request::Start(key, player, stage) => {
            if let Err(why) = store.bring(&mut game.data, &key) {
                menu.said = failed(&why);
                return;
            }
            let Some(scenario) = game.data.scenarios.get(&key) else {
                return;
            };
            let (scenario, seed) = (played_by(scenario, player), seed());
            let mut battle = Battle::new(&game.data, &scenario, seed);
            if let Some(stage) = &stage {
                battle.enlist(player, &stage.veterans);
            }
            // Without a folder there is nothing to put aside.
            let _ = store.set_aside();
            game.stage = stage;
            replace(&mut game, key, scenario, battle, seed, player);
            game.untouched = game.battle.orders.len();
        }
        Request::Resume => {
            if let Some(kept) = store.current()
                && let Err(why) = load(&mut game, &store, &kept)
            {
                menu.said = failed(&why);
            }
        }
        Request::Load(path) => {
            let kept = store.list().into_iter().find(|kept| kept.path == path);
            match kept.map(|kept| load(&mut game, &store, &kept)) {
                Some(Ok(())) => {
                    // The one just loaded is in memory, and written again at once.
                    let _ = store.set_aside();
                }
                Some(Err(why)) => menu.said = failed(&why),
                None => menu.said = failed(&Unusable::Unreadable),
            }
        }
        Request::Save => {
            let saved = store.add(&game.save());
            menu.said = match &saved {
                Ok(()) => Some((texts::SAVED.say().into(), true)),
                Err(error) => failed(error),
            };
            game.news = vec![News {
                what: texts::SAVE.say().into(),
                effect: saved.map_or_else(|error| texts::failed(&error), |()| texts::SAVED.say().into()),
                tone: Tone::Neutral,
            }];
        }
        Request::Delete(path) if sure.as_ref() == Some(&path) => {
            if let Err(error) = store.delete(&path) {
                menu.said = failed(&error);
            }
        }
        Request::Delete(path) => menu.sure = Some(path),
        Request::Edit(source) => match editor.open(&mut game, &store, &source) {
            Ok(()) => draft.part(),
            Err(why) => menu.said = Some((why, false)),
        },
        // It would be written again.
        Request::DeleteMap(path) if game.editing == Some(Editing::Map) && editor.holds(&path) => {
            menu.said = Some((texts::MAP_OPEN.say().into(), false));
        }
        Request::DeleteMap(path) if let Some(user) = store.user_of(&path) => {
            menu.said = Some((texts::map_used(&user), false));
        }
        Request::DeleteMap(path) if sure.as_ref() == Some(&path) => {
            if let Err(error) = store.delete_map(&path) {
                menu.said = failed(&error);
            }
        }
        Request::DeleteMap(path) => menu.sure = Some(path),
        Request::Draft(source) => {
            draft.era.clone_from(&menu.era);
            if let Err(why) = draft.open(&mut game, &store, &source) {
                menu.said = Some((why, false));
            }
        }
        Request::DeleteScenario(key)
            if draft.holds(&key)
                && (game.editing == Some(Editing::Scenario)
                    || game.editing == Some(Editing::Map) && draft.parked().is_some()) =>
        {
            menu.said = Some((texts::SCENARIO_OPEN.say().into(), false));
        }
        Request::DeleteScenario(key) if sure.as_deref() == Some(Path::new(&key)) => {
            if let Err(error) = store.delete_scenario(&key) {
                menu.said = failed(&error);
            }
        }
        Request::DeleteScenario(key) => menu.sure = Some(key.into()),
        Request::Swap if game.editing.is_some() => {
            if let Err(effect) = editor::swap(&mut editor, &mut draft, &mut game, &store) {
                game.news = vec![News {
                    what: texts::EDITOR.say().into(),
                    effect,
                    tone: Tone::Bad,
                }];
            }
        }
        Request::Swap => {}
        Request::Quit => {
            exit.write(AppExit::Success);
        }
    }
    if game.number != before {
        // A battle of a campaign begins with what it is about.
        opened.page = is_new(&game).then_some(Page::Mission);
        opened.troops &= game.editing.is_none();
        *selection = Selection::default();
        *tracer = Tracer::default();
        *pointed = Pointed::default();
    }
    read(&mut menu, &store, &game, opened.page);
}

/// Keeps the game under way after each order, and the victories of a campaign.
pub fn keep(game: Res<Game>, store: Res<Store>, mut last: Local<(u32, usize)>) {
    let now = (game.number, game.battle.orders.len());
    if !game.playing || game.editing.is_some() || store.0.is_none() || *last == now {
        return;
    }
    *last = now;
    let kept: io::Result<()> = if game.battle.is_over() {
        let won = match &game.stage {
            Some(stage) if game.won() == Some(true) => store.win(stage, survivors(&game)),
            _ => Ok(()),
        };
        won.and_then(|()| store.finish())
    } else if game.battle.orders.len() <= game.untouched {
        Ok(())
    } else {
        store.follow(&game.save())
    };
    if let Err(error) = kept {
        warn!("{error}");
    }
}

/// What a click on a button asks.
pub fn ask(request: Request) -> impl Bundle {
    observe(move |_: On<Activate>, mut menu: ResMut<Menu>| menu.asked = Some(request.clone()))
}

fn open(page: Page) -> impl Bundle {
    observe(move |_: On<Activate>, mut opened: ResMut<Opened>| opened.page = Some(page))
}

pub fn said(body: &mut ChildSpawnerCommands, pen: &Pen, menu: &Menu) {
    if let Some((text, good)) = &menu.said {
        body.spawn(pen.bold(text.clone(), 14.0, if *good { GREEN } else { RED }));
    }
}

/// The first page, also reached during a battle.
pub fn home(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    said(body, pen, menu);
    if game.playing {
        body.spawn((
            pen.choice(texts::GO_ON.say()),
            observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.page = None),
        ));
        if game.editing.is_none() && !game.battle.is_over() {
            body.spawn((pen.choice(texts::SAVE.say()), ask(Request::Save)));
        }
        // After having tried it.
        if game.editing.is_none() && game.key.starts_with(OWN) {
            let source = draft::Source::Own(game.key.clone());
            body.spawn((pen.choice(texts::EDIT_AGAIN.say()), ask(Request::Draft(source))));
        }
    }
    if (!game.playing || game.editing.is_some())
        && let Some(kept) = &menu.current
    {
        body.spawn((pen.choice(texts::RESUME.say()), ask(Request::Resume)));
        body.spawn(pen.plain(about(game, menu, kept), 13.0, FADED));
    }
    body.spawn((pen.choice(texts::NEW_GAME.say()), open(Page::Scenarios)));
    if !game.data.campaigns.is_empty() {
        body.spawn((pen.choice(texts::CAMPAIGNS.say()), open(Page::Campaigns)));
    }
    body.spawn((pen.choice(texts::LOAD.say()), open(Page::Saves)));
    body.spawn((pen.choice(texts::EDITOR.say()), open(Page::Maps)));
    body.spawn((pen.choice(texts::DRAFTS.say()), open(Page::Drafts)));
    body.spawn((pen.choice(texts::SETTINGS.say()), open(Page::Settings)));
    body.spawn((pen.choice(texts::HELP_TITLE.say()), open(Page::Help)));
    body.spawn((pen.choice(texts::RULES.say()), pages::read(None)));
    body.spawn((pen.choice(texts::QUIT.say()), ask(Request::Quit)));
    body.spawn(pen.plain(texts::VERSION.say(), 12.0, FADED));
}

/// The wars to choose from, when there is an extension.
pub fn wars(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    if game.data.eras.is_empty() {
        return;
    }
    // An extension may only bring armies, for the battles between wars.
    let known = |key: &str| {
        let mut scenarios = game.data.scenarios.values();
        scenarios.any(|scenario| game.data.era(scenario) == Some(key))
    };
    let mut others: Vec<_> = game.data.eras.iter().filter(|(key, _)| known(key)).collect();
    others.sort_by_key(|(_, era)| era.year.unwrap_or(u16::MAX));
    let others = others.into_iter();
    let others = others.map(|(key, era)| (Some(key.clone()), era.name.say()));
    body.spawn(row(8.0)).with_children(|line| {
        for (era, name) in std::iter::once((None, texts::FIRST_ERA.say())).chain(others) {
            line.spawn((
                pen.button(name, menu.era == era),
                observe(move |_: On<Activate>, mut menu: ResMut<Menu>| menu.era.clone_from(&era)),
            ));
        }
    });
}

/// The place of a scenario in history, from the campaigns: a year and a rank. The others come last.
fn date(game: &Game, scenario: &str) -> (u16, usize) {
    let campaigns = game.data.campaigns.values();
    let places = campaigns.filter_map(|campaign| {
        let rank = campaign.battles.iter().position(|battle| battle == scenario)?;
        Some((campaign.year?, rank))
    });
    places.min().unwrap_or((u16::MAX, 0))
}

/// Every scenario of a war, in any order, with a button for each side.
pub fn scenarios(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    said(body, pen, menu);
    wars(body, pen, game, menu);
    body.spawn(pen.plain(texts::level_now(game.level, game.outside.as_ref()), 13.0, FADED));
    body.spawn(pen.plain(texts::ANY_ORDER.say(), 13.0, FADED));
    let own = menu.scenarios.iter();
    let own = own.filter_map(|(key, scenario)| Some((key, scenario.as_ref().ok()?)));
    // Those of the player are listed from their files, where they may have changed.
    let of_the_game = game.data.scenarios.iter();
    let mut of_the_game: Vec<_> = of_the_game.filter(|(key, _)| !key.starts_with(OWN)).collect();
    of_the_game.sort_by_key(|(key, _)| date(game, key));
    let all = own.chain(of_the_game);
    for (key, scenario) in all.filter(|(_, scenario)| menu.shows(game, scenario)) {
        body.spawn(sheet()).with_children(|card| {
            card.spawn(pen.bold(scenario.name.say().to_owned(), 17.0, INK));
            card.spawn(pen.plain(scenario.briefing.say().to_owned(), 13.0, INK));
            // The maps of the player are only read when they are needed.
            let size = match game.data.maps.get(&scenario.map) {
                Some(map) if !key.starts_with(OWN) => texts::size(map.size(), scenario.turns),
                _ => texts::own_size(scenario.turns),
            };
            card.spawn(pen.plain(size, 12.0, FADED));
            card.spawn(row(8.0)).with_children(|line| {
                line.spawn(pen.plain(texts::PLAY_AS.say(), 13.0, FADED));
                for (number, side) in scenario.sides.iter().enumerate() {
                    line.spawn((
                        pen.button(side.name.say(), false),
                        ask(Request::Start(key.clone(), number, None)),
                    ));
                }
            });
        });
    }
}

/// The name of a war: the key of an extension, or none for the Second World War.
pub fn war<'a>(game: &'a Game, era: Option<&str>) -> &'a str {
    let era = era.and_then(|era| game.data.eras.get(era));
    era.map_or(texts::FIRST_ERA.say(), |era| era.name.say())
}

/// The key of the extension of a war, if it has one, and its campaigns with their keys.
type War<'a> = (Option<String>, Vec<(&'a String, &'a Campaign)>);

/// The wars that have campaigns, in the order of history, with those campaigns.
fn wars_with_campaigns(game: &Game) -> Vec<War<'_>> {
    let mut wars: BTreeMap<Option<String>, Vec<_>> = BTreeMap::new();
    for (key, campaign) in &game.data.campaigns {
        let first = campaign.battles.first();
        if let Some(scenario) = first.and_then(|first| game.data.scenarios.get(first)) {
            let era = game.data.era(scenario).map(str::to_owned);
            wars.entry(era).or_default().push((key, campaign));
        }
    }
    let mut wars: Vec<_> = wars.into_iter().collect();
    for (_, campaigns) in &mut wars {
        campaigns.sort_by_key(|(_, campaign)| campaign.year.unwrap_or(u16::MAX));
    }
    wars.sort_by_key(|(_, campaigns)| campaigns[0].1.year.unwrap_or(u16::MAX));
    wars
}

/// First the war.
pub fn conflicts(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    body.spawn(pen.plain(texts::CHOOSE_WAR.say(), 13.0, FADED));
    for (era, campaigns) in wars_with_campaigns(game) {
        let battles = campaigns.iter().map(|(_, campaign)| campaign.battles.len());
        let won = campaigns.iter().map(|(key, campaign)| {
            let ranks = 0..campaign.battles.len();
            ranks.filter(|rank| menu.has_won(key, *rank)).count()
        });
        let about = texts::campaigns(campaigns.len(), battles.sum(), won.sum());
        body.spawn(column(3.0)).with_children(|line| {
            line.spawn((
                pen.choice(war(game, era.as_deref())),
                observe(
                    move |_: On<Activate>, mut menu: ResMut<Menu>, mut opened: ResMut<Opened>| {
                        menu.era.clone_from(&era);
                        opened.page = Some(Page::Battles);
                    },
                ),
            ));
            line.spawn(pen.plain(about, 12.0, FADED));
        });
    }
}

/// Then the battles: those won, and the next one of each campaign of this war.
pub fn campaigns(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    body.spawn(pen.plain(texts::level_now(game.level, game.outside.as_ref()), 13.0, FADED));
    body.spawn(pen.plain(texts::VETERANS.say(), 13.0, FADED));
    let wars = wars_with_campaigns(game).into_iter();
    let shown = wars.filter(|(era, _)| *era == menu.era);
    for (key, campaign) in shown.flat_map(|(_, campaigns)| campaigns) {
        let next = (0..campaign.battles.len()).find(|rank| !menu.has_won(key, *rank));
        body.spawn(sheet()).with_children(|card| {
            card.spawn(spread()).with_children(|line| {
                line.spawn(pen.bold(campaign.name.say().to_owned(), 17.0, INK));
                if let Some(year) = campaign.year {
                    line.spawn(pen.chip(&texts::starts(year), FADED, false));
                }
            });
            card.spawn(pen.plain(campaign.briefing.say().to_owned(), 13.0, INK));
            for (rank, battle) in campaign.battles.iter().enumerate() {
                let before = rank.checked_sub(1);
                let roster = before.and_then(|before| menu.veterans.get(key)?.get(&before));
                let roster = roster.cloned().unwrap_or_default();
                let known = texts::veterans(&roster);
                let won = menu.has_won(key, rank);
                card.spawn(spread()).with_children(|line| {
                    let name = game.data.scenarios[battle].name.say();
                    let ink = if won || next == Some(rank) { INK } else { FADED };
                    line.spawn(pen.plain(format!("{}. {name}", rank + 1), 14.0, ink));
                    line.spawn(row(8.0)).with_children(|end| {
                        if won {
                            end.spawn(pen.chip(texts::BATTLE_WON.say(), GREEN, true));
                        }
                        if !won && next != Some(rank) {
                            end.spawn(pen.chip(&texts::locked(rank), FADED, false));
                        } else if let Some(start) = battle_of(game, key, campaign, (rank, roster)) {
                            let text = if won {
                                texts::REPLAY.say()
                            } else {
                                texts::PLAY.say()
                            };
                            end.spawn((pen.button(text, next == Some(rank)), ask(start)));
                        }
                    });
                });
                if let Some(known) = known {
                    card.spawn(pen.plain(known, 12.0, GREEN));
                }
            }
        });
    }
}

/// The campaign under way, if any.
fn under_way(game: &Game) -> Option<(&Stage, &Campaign)> {
    let stage = game.stage.as_ref()?;
    Some((stage, game.data.campaigns.get(&stage.campaign)?))
}

pub fn campaign_name(game: &Game) -> &str {
    under_way(game).map_or(texts::CAMPAIGNS.say(), |(_, campaign)| campaign.name.say())
}

/// Where the battle is in its campaign, and the veterans that it begins with.
pub fn place(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game) {
    let Some((stage, campaign)) = under_way(game) else {
        return;
    };
    let rank = texts::rank_of(campaign.name.say(), stage.battle + 1, campaign.battles.len());
    body.spawn(pen.plain(rank, 13.0, FADED));
    if let Some(veterans) = texts::veterans(&stage.veterans) {
        body.spawn(pen.plain(veterans, 13.0, GREEN));
    }
}

/// How the teams of the player, or of the enemy, have come through a battle.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Toll {
    /// Those that came.
    pub came: usize,
    /// Those out of action.
    pub lost: usize,
}

/// What the battle has cost to the side of the player, and to its enemies.
fn tolls(game: &Game) -> [Toll; 2] {
    let battle = &game.battle;
    let toll = |wanted: &dyn Fn(usize) -> bool| {
        let units = || battle.units.iter().filter(|unit| wanted(unit.side));
        Toll {
            came: units().count(),
            lost: units().filter(|unit| unit.state == State::Lost).count(),
        }
    };
    let team = battle.teams[game.player];
    [
        toll(&|side| side == game.player),
        toll(&|side| battle.teams[side] != team),
    ]
}

/// Between two battles of a campaign: how the last one ended, who goes on, and what comes next.
pub fn between(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game) {
    let Some((stage, campaign)) = under_way(game) else {
        return;
    };
    let won = game.won() == Some(true);
    let next = next_battle(game);
    body.spawn(sheet()).with_children(|card| {
        card.spawn(spread()).with_children(|line| {
            line.spawn(pen.bold(game.scenario.name.say(), 17.0, INK));
            let (text, color) = if won {
                (texts::WON.say(), GREEN)
            } else {
                (texts::LOST.say(), RED)
            };
            line.spawn(pen.bold(text, 17.0, color));
        });
        let [own, enemies] = tolls(game);
        card.spawn(pen.plain(texts::own_toll(own), 14.0, INK));
        card.spawn(pen.plain(texts::enemy_toll(enemies), 14.0, INK));
        if won {
            let roster = survivors(game);
            if let Some(veterans) = texts::veterans(&roster) {
                card.spawn(pen.bold(veterans, 14.0, GREEN));
            }
            let teams = roster.iter().filter_map(|(kind, ranks)| {
                let unit = game.data.units.get(kind)?;
                Some(texts::come_through(unit.name.say(), ranks))
            });
            let teams: Vec<String> = teams.collect();
            card.spawn(pen.plain(teams.join("  •  "), 13.0, FADED));
        }
    });
    body.spawn(column(3.0)).with_children(|list| {
        for (rank, key) in campaign.battles.iter().enumerate() {
            let Some(scenario) = game.data.scenarios.get(key) else {
                continue;
            };
            let name = format!("{}. {}", rank + 1, scenario.name.say());
            let done = rank < stage.battle || rank == stage.battle && won;
            let coming = rank == stage.battle + usize::from(won);
            list.spawn(spread()).with_children(|line| {
                line.spawn(if coming {
                    pen.bold(name, 14.0, INK)
                } else {
                    pen.plain(name, 14.0, if done { INK } else { FADED })
                });
                if done {
                    line.spawn(pen.chip(texts::BATTLE_WON.say(), GREEN, true));
                }
            });
        }
    });
    if let Some(Request::Start(key, side, _)) = &next
        && let Some(scenario) = game.data.scenarios.get(key)
    {
        body.spawn(sheet()).with_children(|card| {
            card.spawn(pen.plain(texts::NEXT_BATTLE.say(), 13.0, FADED));
            card.spawn(pen.bold(scenario.name.say(), 17.0, INK));
            card.spawn(pen.plain(scenario.briefing.say(), 14.0, INK));
            let attacks = scenario.sides[*side].team == scenario.attacker;
            card.spawn(pen.bold(texts::duty(attacks, scenario.turns), 13.0, INK));
        });
    }
    if let Some(next) = next {
        body.spawn((pen.choice(texts::GO_ON_CAMPAIGN.say()), ask(next)));
    } else if won {
        body.spawn(pen.bold(texts::CAMPAIGN_WON.say(), 17.0, GREEN));
        body.spawn((pen.choice(texts::CAMPAIGNS.say()), open(Page::Campaigns)));
    } else {
        body.spawn(pen.plain(texts::TRY_AGAIN.say(), 14.0, INK));
        if let Some(same) = same_battle(game) {
            body.spawn((pen.choice(texts::REPLAY.say()), ask(same)));
        }
    }
}

/// The scenario, the turn and the age of a saved game.
fn about(game: &Game, menu: &Menu, kept: &Kept) -> String {
    let what = match &kept.save {
        Ok(save) => {
            let own = menu.scenarios.iter().find(|(key, _)| *key == save.scenario);
            let own = own.and_then(|(_, scenario)| scenario.as_ref().ok());
            let scenario = own.or_else(|| game.data.scenarios.get(&save.scenario));
            let name = scenario.map_or(save.scenario.as_str(), |scenario| scenario.name.say());
            texts::saved_game(name, save.turn, save.stage.is_some())
        }
        Err(why) => texts::unusable(*why),
    };
    format!("{what}, {}", texts::age(kept.age))
}

/// The saved games, to load or to delete.
pub fn saves(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    said(body, pen, menu);
    if menu.saves.is_empty() {
        body.spawn(pen.plain(texts::NO_SAVE.say(), 14.0, FADED));
    }
    for kept in &menu.saves {
        body.spawn(sheet()).with_children(|card| {
            card.spawn(spread()).with_children(|line| {
                line.spawn(column(1.0)).with_children(|text| {
                    if kept.previous {
                        text.spawn(pen.plain(texts::PREVIOUS.say(), 12.0, FADED));
                    }
                    text.spawn(pen.plain(about(game, menu, kept), 14.0, INK));
                });
                line.spawn(row(8.0)).with_children(|end| {
                    if kept.save.is_ok() {
                        end.spawn((
                            pen.button(texts::LOAD.say(), false),
                            ask(Request::Load(kept.path.clone())),
                        ));
                    }
                    let sure = menu.sure.as_ref() == Some(&kept.path);
                    let text = if sure {
                        texts::SURE.say()
                    } else {
                        texts::DELETE.say()
                    };
                    end.spawn((pen.button(text, sure), ask(Request::Delete(kept.path.clone()))));
                });
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::empty;
    use lisiere_rules::battle::Order;
    use std::path::Path;

    fn app(name: &str) -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data, scenario, battle);
        game.playing = false;
        let mut app = App::new();
        app.insert_resource(game)
            .insert_resource(empty(name))
            .insert_resource(Opened {
                page: Some(Page::Home),
                ..default()
            })
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .init_resource::<Draft>()
            .init_resource::<Selection>()
            .init_resource::<Pointed>()
            .init_resource::<Tracer>()
            .add_message::<AppExit>()
            .add_systems(Update, (serve, refresh, keep).chain());
        app.update();
        app
    }

    fn asks(app: &mut App, request: Request) {
        app.world_mut().resource_mut::<Menu>().asked = Some(request);
        app.update();
    }

    fn game(app: &App) -> &Game {
        app.world().resource::<Game>()
    }

    #[test]
    fn a_game_is_begun_saved_and_found_again() {
        let mut app = app("menu");
        assert!(app.world().resource::<Menu>().current.is_none(), "nothing yet");
        asks(&mut app, Request::Start("village".into(), 0, None));
        assert_eq!((game(&app).key.as_str(), game(&app).number), ("village", 1));
        assert!(game(&app).playing && app.world().resource::<Opened>().page.is_none());
        assert!(
            app.world().resource::<Store>().current().is_none(),
            "nothing played, nothing kept"
        );
        asks(&mut app, Request::Save);
        let saved = game(&app).battle.clone();
        // On goes the battle, then another one takes its place.
        let mut now = app.world_mut().resource_mut::<Game>();
        let Game { data, battle, .. } = &mut *now;
        battle.apply(data, Order::EndPhase).expect("next phase");
        let later = battle.clone();
        app.update();
        asks(&mut app, Request::Start("farm".into(), 1, None));
        assert_eq!(game(&app).viewer, 1, "the other side");
        let saves = app.world().resource::<Menu>().saves.clone();
        assert_eq!(saves.len(), 2);
        for kept in saves {
            asks(&mut app, Request::Load(kept.path.clone()));
            let expected = if kept.previous { &later } else { &saved };
            assert_eq!(&game(&app).battle, expected);
        }
        // As after closing the window.
        let last = game(&app).battle.clone();
        asks(&mut app, Request::Resume);
        assert_eq!(game(&app).battle, last);
    }

    #[test]
    fn each_war_only_shows_its_own_battles() {
        let app = app("wars");
        let game = game(&app);
        let mut menu = Menu::default();
        let shown = |menu: &Menu, key: &str| menu.shows(game, &game.data.scenarios[key]);
        assert!(shown(&menu, "farm") && !shown(&menu, "valley"));
        menu.era = Some("vietnam".into());
        assert!(shown(&menu, "valley") && !shown(&menu, "farm"));
        menu.era = Some(lisiere_rules::data::MIXED.into());
        assert!(shown(&menu, "gate") && !shown(&menu, "valley") && !shown(&menu, "farm"));
    }

    #[test]
    fn a_new_scenario_begins_with_the_nations_of_the_war_shown() {
        let mut app = app("war_draft");
        app.world_mut().resource_mut::<Menu>().era = Some("vietnam".into());
        asks(&mut app, Request::Draft(draft::Source::On("valley".into())));
        let game = game(&app);
        assert_eq!(game.editing, Some(Editing::Scenario));
        assert_eq!(game.data.era(&game.scenario), Some("vietnam"));
    }

    #[test]
    fn a_new_scenario_can_make_two_wars_meet() {
        let mut app = app("mixed_draft");
        let mixed = lisiere_rules::data::MIXED;
        app.world_mut().resource_mut::<Menu>().era = Some(mixed.into());
        asks(&mut app, Request::Draft(draft::Source::On("gate".into())));
        let game = game(&app);
        assert_eq!(game.data.era(&game.scenario), Some(mixed));
    }

    #[test]
    fn a_new_scenario_of_the_invasion_opposes_the_earth_and_the_swarm() {
        let mut app = app("invasion_draft");
        app.world_mut().resource_mut::<Menu>().era = Some("invasion".into());
        asks(&mut app, Request::Draft(draft::Source::On("gate".into())));
        let game = game(&app);
        let sides: Vec<_> = game.scenario.sides.iter().map(|side| &side.nation).collect();
        assert_eq!(sides, ["earth", "swarm"]);
        assert_eq!(game.data.era(&game.scenario), Some("invasion"));
    }

    #[test]
    fn deleting_asks_twice() {
        let mut app = app("delete");
        asks(&mut app, Request::Start("farm".into(), 0, None));
        asks(&mut app, Request::Save);
        let path = app.world().resource::<Menu>().saves[0].path.clone();
        asks(&mut app, Request::Delete(path.clone()));
        assert!(path.exists());
        asks(&mut app, Request::Delete(path.clone()));
        assert!(!path.exists() && app.world().resource::<Menu>().saves.is_empty());
    }

    #[test]
    fn campaigns_are_sorted_by_war() {
        let app = app("conflicts");
        let game = game(&app);
        let wars = wars_with_campaigns(game);
        let names: Vec<_> = wars.iter().map(|(era, _)| war(game, era.as_deref())).collect();
        assert_eq!(names[..2], [texts::FIRST_ERA.say(), "Indochine 1946-1954"]);
        let all = wars.iter().map(|(_, campaigns)| campaigns.len()).sum::<usize>();
        assert_eq!(all, game.data.campaigns.len());
        for (key, campaign) in wars.iter().flat_map(|(_, campaigns)| campaigns) {
            for rank in 0..campaign.battles.len() {
                assert!(battle_of(game, key, campaign, (rank, Roster::new())).is_some());
            }
        }
        let mut menu = Menu::default();
        menu.won.insert("may1940".into(), 1);
        let last = BTreeMap::from([(2, Roster::new())]);
        menu.veterans.insert("may1940".into(), last);
        let won = [0, 1, 2].map(|rank| menu.has_won("may1940", rank));
        assert_eq!(won, [true, false, true]);
        assert!(date(game, "farm") < date(game, "village") && date(game, "village") < date(game, "beach"));
    }

    #[test]
    fn winning_opens_the_next_battle_of_the_campaign() {
        let mut app = app("campaign");
        let campaign = game(&app).data.campaigns["may1940"].clone();
        let first = battle_of(game(&app), "may1940", &campaign, (0, Roster::new())).expect("a battle");
        asks(&mut app, first);
        assert_eq!(next_battle(game(&app)), None, "not won yet");
        let mut now = app.world_mut().resource_mut::<Game>();
        for unit in &mut now.battle.units {
            if unit.side != 0 {
                unit.state = lisiere_rules::battle::State::Lost;
            }
        }
        now.battle.orders.push(Order::EndPhase);
        app.update();
        let store = app.world().resource::<Store>();
        assert_eq!(store.campaigns()["may1940"], 1);
        assert!(store.current().is_none(), "a finished game is not resumed");
        let Some(Request::Start(next, _, stage)) = next_battle(game(&app)) else {
            panic!("no next battle");
        };
        let stage = stage.expect("a stage");
        assert_eq!((next.as_str(), stage.battle), ("village", 1));
        assert!(!stage.veterans.is_empty());
        let kept = store.veterans()["may1940"][&0].clone();
        assert_eq!(kept, stage.veterans);
        asks(&mut app, Request::Start(next, 0, Some(stage)));
        let units = &game(&app).battle.units;
        assert!(units.iter().any(|unit| unit.side == 0 && unit.rank == 1));
        assert!(units.iter().all(|unit| unit.side == 0 || unit.rank == 0));
        assert_eq!(app.world().resource::<Opened>().page, Some(Page::Mission));
    }

    #[test]
    fn a_battle_lost_in_a_campaign_can_be_played_again() {
        let mut app = app("again");
        let campaign = game(&app).data.campaigns["may1940"].clone();
        let roster = Roster::from([("french_assault".to_owned(), vec![1])]);
        let second = battle_of(game(&app), "may1940", &campaign, (1, roster.clone())).expect("a battle");
        asks(&mut app, second);
        assert!(is_new(game(&app)));
        let mut now = app.world_mut().resource_mut::<Game>();
        let player = now.player;
        now.battle.arrivals.clear();
        for unit in &mut now.battle.units {
            if unit.side == player {
                unit.state = State::Lost;
            }
        }
        assert_eq!(now.won(), Some(false));
        assert_eq!(next_battle(&now), None);
        let [own, enemies] = tolls(&now);
        assert!(own.lost == own.came && own.came > 0 && enemies.lost == 0 && enemies.came > 0);
        let again = same_battle(&now).expect("once more");
        asks(&mut app, again);
        let now = game(&app);
        let stage = now.stage.as_ref().expect("a stage");
        assert_eq!((now.key.as_str(), stage.battle), ("village", 1));
        assert_eq!(stage.veterans, roster, "with the same veterans");
        assert!(is_new(now) && now.won().is_none());
    }

    #[test]
    fn every_page_between_two_battles_can_be_shown() {
        let mut app = app("between");
        let fonts = crate::Fonts {
            title: Handle::default(),
            bold: Handle::default(),
            medium: Handle::default(),
        };
        for lost in [0, 1] {
            for rank in [0, game(&app).data.campaigns["may1940"].battles.len() - 1] {
                let campaign = game(&app).data.campaigns["may1940"].clone();
                let start = battle_of(game(&app), "may1940", &campaign, (rank, Roster::new()));
                asks(&mut app, start.expect("a battle"));
                let mut now = app.world_mut().resource_mut::<Game>();
                now.battle.arrivals.clear();
                let player = now.player;
                for unit in &mut now.battle.units {
                    if (unit.side == player) == (lost == 0) {
                        unit.state = State::Lost;
                    }
                }
                assert_eq!(now.won(), Some(lost == 1));
                let page = app.world_mut().spawn_empty().id();
                app.world_mut().resource_scope(|world, game: Mut<Game>| {
                    let mut commands = world.commands();
                    let mut page = commands.entity(page);
                    page.with_children(|body| between(body, &Pen(&fonts), &game));
                });
                app.update();
                let shown = app.world().get::<Children>(page).expect("a page");
                assert!(shown.len() >= 4, "{}", shown.len());
            }
        }
    }
}
