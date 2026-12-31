//! The scenario editor: a map, sides, units, reinforcements, obstacles, aircraft and objectives.
//! Every change is written at once in the folder of the player.

use std::collections::BTreeMap;

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use lisiere_rules::battle::Battle;
use lisiere_rules::data::{Aircraft, MIXED, Nation, Obstacle, Scenario, Text as Words};
use lisiere_rules::draft::SIDES;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::position_name;

use crate::editor::{NAME, Typed, line, of_the_game, wrapped, write};
use crate::lang::{self, Say};
use crate::menu::{Menu, Request, ask, said, wars};
use crate::play::{News, Tone};
use crate::store::{OWN, Store, own_key};
use crate::ui::{FADED, INK, Opened, Pen, RED, column, grid, row, sheet, spread};
use crate::view::Pointed;
use crate::{Editing, Game, texts};

/// How many changes can be taken back.
const UNDONE: usize = 50;
/// Longest text that introduces a battle.
const BRIEFING: usize = 400;
/// Longest battle, and most aircraft of a type.
const TURNS: u32 = 40;
const AIRCRAFT: u8 = 9;
/// Mistakes listed at once.
const LISTED: usize = 5;
const OBSTACLES: [Obstacle; 5] = [
    Obstacle::Wire,
    Obstacle::Mines,
    Obstacle::Trap,
    Obstacle::Shelter,
    Obstacle::Tunnel,
];

/// What the panel offers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Battle,
    Sides,
    Units,
    Works,
    Air,
    Goals,
}

impl Tab {
    const ALL: [Self; 6] = [
        Self::Battle,
        Self::Sides,
        Self::Units,
        Self::Works,
        Self::Air,
        Self::Goals,
    ];

    /// For the command line.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "bataille" => Some(Self::Battle),
            "camps" => Some(Self::Sides),
            "unites" => Some(Self::Units),
            "obstacles" => Some(Self::Works),
            "avions" => Some(Self::Air),
            "objectifs" => Some(Self::Goals),
            _ => None,
        }
    }

    /// Whether the mouse changes something on the map.
    pub const fn is_on_the_map(self) -> bool {
        matches!(self, Self::Units | Self::Works | Self::Goals)
    }
}

/// A text of the scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Briefing,
    Side(usize),
    Goal(usize),
}

impl Field {
    fn of(self, scenario: &mut Scenario) -> Option<&mut Words> {
        let text = match self {
            Self::Name => &mut scenario.name,
            Self::Briefing => &mut scenario.briefing,
            Self::Side(side) => &mut scenario.sides.get_mut(side)?.name,
            Self::Goal(goal) => &mut scenario.objectives.get_mut(goal)?.name,
        };
        Some(text)
    }

    const fn longest(self) -> usize {
        match self {
            Self::Briefing => BRIEFING,
            _ => NAME,
        }
    }
}

/// The mouse button held down.
#[derive(Debug, Clone, Copy)]
struct Stroke {
    last: Hex,
    /// Whether it takes obstacles away.
    erasing: bool,
    /// Whether the scenario as it was before is already kept.
    kept: bool,
}

/// The tools. The scenario itself is the one of [`Game`].
#[derive(Debug, Resource)]
pub struct Draft {
    pub tab: Tab,
    /// The side being filled.
    pub side: usize,
    /// The turn when the units put down arrive. Only those of this turn are shown.
    pub turn: u32,
    /// Whether the units are listed with their turns, instead of being put down.
    pub listing: bool,
    /// The key of the unit to put down, or none to take some away.
    pub unit: Option<String>,
    /// The obstacle to lay, or none to take some away.
    pub work: Option<Obstacle>,
    /// The text being typed.
    pub typing: Option<(Field, String)>,
    /// The scenarios before each change, the last one at the end.
    past: Vec<Scenario>,
    /// Its key, once it has been written.
    key: Option<String>,
    /// Something is not written yet.
    unsaved: bool,
    /// The war of the scenarios begun from nothing, as the menu shows it.
    pub era: Option<String>,
    /// The scenario, while its map is being edited.
    parked: Option<Scenario>,
    stroke: Option<Stroke>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            tab: Tab::default(),
            side: 0,
            turn: 1,
            listing: false,
            unit: None,
            work: Some(Obstacle::Wire),
            typing: None,
            past: Vec::new(),
            key: None,
            unsaved: false,
            era: None,
            parked: None,
            stroke: None,
        }
    }
}

/// Where a scenario to edit comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A new one, on the map with this key.
    On(String),
    /// One of the player's, by key.
    Own(String),
    /// A copy of one of the game's.
    Game(String),
}

impl Draft {
    /// Opens a scenario in the place of the battle.
    ///
    /// # Errors
    /// What to tell the player.
    pub fn open(&mut self, game: &mut Game, store: &Store, source: &Source) -> Result<(), String> {
        let mut fresh = Self {
            era: self.era.clone(),
            ..default()
        };
        let scenario = match source {
            Source::On(map) => {
                let nations = &game.data.nations;
                let of = |chosen: &dyn Fn(&Nation) -> bool, rank: usize| {
                    let mut found = nations.iter().filter(|(_, nation)| chosen(nation));
                    found.nth(rank).map(|(key, _)| key.as_str())
                };
                let pair = if self.era.as_deref() == Some(MIXED) {
                    let old = of(&|nation| nation.era.is_none(), 0);
                    // An invasion has its own list: its armies would leave this one.
                    let meets = |nation: &Nation| {
                        let era = nation.era.as_ref().and_then(|era| game.data.eras.get(era));
                        era.is_some_and(|era| era.against.is_none())
                    };
                    (of(&meets, 0), old)
                } else {
                    let of_the_war = |nation: &Nation| nation.era == self.era;
                    let war = self.era.as_ref().and_then(|era| game.data.eras.get(era));
                    let enemy = war.and_then(|war| war.against.as_deref());
                    (of(&of_the_war, 0), of(&of_the_war, 1).or(enemy))
                };
                let (Some(first), Some(second)) = pair else {
                    return Err(texts::NO_SCENARIO.say().into());
                };
                fresh.unsaved = true;
                let sides = [(texts::ATTACKERS.say(), first), (texts::DEFENDERS.say(), second)];
                Scenario::blank(
                    &store.new_scenario_name(&game.data, texts::MY_SCENARIO.say()),
                    map,
                    sides,
                )
            }
            Source::Own(key) => {
                fresh.key = Some(key.clone());
                store.read_scenario(key)?
            }
            Source::Game(key) => {
                let scenario = game.data.scenarios.get(key).ok_or(texts::NO_SCENARIO.say())?;
                let mut scenario = scenario.clone();
                let name = store.new_scenario_name(&game.data, scenario.name.say());
                scenario.name = Words::new(name);
                fresh.unsaved = true;
                scenario
            }
        };
        store.bring_map(&mut game.data, &scenario.map)?;
        // Written by hand, it could be too odd to be shown.
        let known = |nation: &String| game.data.nations.contains_key(nation);
        if !SIDES.contains(&scenario.sides.len()) || !scenario.sides.iter().all(|side| known(&side.nation)) {
            return Err(lang::lines(&game.data.scenario_problems(&scenario)));
        }
        *self = fresh;
        self.enter(game, scenario);
        self.write(game, store);
        Ok(())
    }

    /// Shows a scenario in the place of the battle or of the map editor.
    fn enter(&mut self, game: &mut Game, mut scenario: Scenario) {
        // Its map may have changed since.
        let before = scenario.clone();
        let (moved, lost) = game.data.refit(&mut scenario);
        if moved + lost > 0 {
            self.remember(before);
            self.unsaved = true;
        }
        game.scenario = scenario;
        game.key.clear();
        game.stage = None;
        game.player = 0;
        game.editing = Some(Editing::Scenario);
        game.playing = true;
        game.number += 1;
        if self.unit.is_none() {
            self.unit = first_unit(game, self.side);
        }
        self.show(game);
        if moved + lost > 0 {
            tell(game, texts::refitted(moved, lost));
        }
    }

    /// Leaves the scenario for its map, without losing anything. Whether it is written.
    pub fn park(&mut self, game: &mut Game, store: &Store) -> bool {
        self.typed(game);
        self.stroke = None;
        self.unsaved = true;
        let written = self.write(game, store);
        if written {
            self.parked = Some(game.scenario.clone());
        }
        written
    }

    /// The scenario that waits while its map is edited.
    pub const fn parked(&self) -> Option<&Scenario> {
        self.parked.as_ref()
    }

    /// Forgets that a scenario waits: its file stays.
    pub fn part(&mut self) {
        self.parked = None;
    }

    /// Comes back from the map with this key.
    ///
    /// # Errors
    /// What to tell the player. The scenario still waits.
    pub fn unpark(&mut self, game: &mut Game, store: &Store, map: &str) -> Result<(), String> {
        store.bring_map(&mut game.data, map)?;
        if let Some(mut scenario) = self.parked.take() {
            self.unsaved |= scenario.map != map;
            scenario.map = map.into();
            self.enter(game, scenario);
        }
        Ok(())
    }

    /// Writes the scenario that waits, on the map with this key. Whether that is done.
    pub fn follow_map(&mut self, game: &mut Game, store: &Store, map: &str) -> bool {
        let Some(mut scenario) = self.parked.take() else {
            return true;
        };
        scenario.map = map.into();
        let written = self.write_down(&scenario, game, store);
        self.parked = Some(scenario);
        written
    }

    /// Keeps the scenario as it was before a change.
    fn remember(&mut self, before: Scenario) {
        if self.past.len() == UNDONE {
            self.past.remove(0);
        }
        self.past.push(before);
    }

    /// Whether this scenario is the one being edited.
    pub fn holds(&self, key: &str) -> bool {
        self.key.as_deref() == Some(key)
    }

    /// Puts the units of the chosen turn on the map, all in sight, and keeps the tools possible.
    fn show(&mut self, game: &mut Game) {
        self.side = self.side.min(game.scenario.sides.len() - 1);
        self.turn = self.turn.clamp(1, game.scenario.turns.max(1));
        let nation = &game.scenario.sides[self.side].nation;
        let unit = self.unit.as_ref().and_then(|unit| game.data.units.get(unit));
        if unit.is_some_and(|unit| unit.nation != *nation) {
            self.unit = first_unit(game, self.side);
        }
        let mut shown = game.scenario.clone();
        for side in &mut shown.sides {
            side.units.retain(|placement| placement.turn == self.turn);
            for placement in &mut side.units {
                placement.turn = 1;
            }
        }
        let mut battle = Battle::new(&game.data, &shown, 1);
        for unit in &mut battle.units {
            unit.spotted = true;
        }
        for work in &mut battle.works {
            work.spotted = true;
        }
        game.battle = battle;
        game.viewer = self.side;
        game.relaid += 1;
        game.news.clear();
    }

    /// Puts another version of the scenario in the place of this one.
    fn put(&mut self, game: &mut Game, next: Scenario) {
        if next == game.scenario {
            return;
        }
        let kept = self.stroke.is_some_and(|stroke| stroke.kept);
        let before = std::mem::replace(&mut game.scenario, next);
        // A whole stroke is taken back at once.
        if !kept {
            self.remember(before);
            if let Some(stroke) = &mut self.stroke {
                stroke.kept = true;
            }
        }
        self.unsaved = true;
        self.show(game);
    }

    /// Changes the scenario, even if something is then missing.
    fn edit(&mut self, game: &mut Game, change: impl FnOnce(&mut Scenario)) {
        let mut next = game.scenario.clone();
        change(&mut next);
        self.put(game, next);
    }

    /// Changes the scenario, or tells why that is impossible.
    fn attempt(&mut self, game: &mut Game, change: impl FnOnce(&mut Scenario)) {
        let mut next = game.scenario.clone();
        match game.data.change(&mut next, change) {
            Ok(()) => self.put(game, next),
            Err(why) => tell(game, why.say().into()),
        }
    }

    /// Makes a group of units arrive one turn later, or sooner, and shows its new turn.
    fn delay(&mut self, game: &mut Game, side: usize, rank: usize, later: bool) {
        self.attempt(game, |next| {
            let turns = next.turns.max(1);
            if let Some(placement) = next.sides[side].units.get_mut(rank) {
                placement.turn = stepped(placement.turn, later, turns);
            }
        });
        if let Some(placement) = game.scenario.sides[side].units.get(rank)
            && placement.turn != self.turn
        {
            self.turn = placement.turn;
            let news = std::mem::take(&mut game.news);
            self.show(game);
            game.news = news;
        }
    }

    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Takes the last change back.
    fn undo(&mut self, game: &mut Game) {
        if let Some(mut scenario) = self.past.pop() {
            // The map may have changed since: it is not taken back.
            scenario.map.clone_from(&game.scenario.map);
            game.data.refit(&mut scenario);
            game.scenario = scenario;
            self.typing = None;
            self.unsaved = true;
            self.show(game);
        }
    }

    /// Puts the text that has been typed in its place.
    fn typed(&mut self, game: &mut Game) {
        let Some((field, text)) = self.typing.take() else {
            return;
        };
        let text = text.trim().to_owned();
        if !text.is_empty() || field == Field::Briefing {
            self.edit(game, |next| {
                if let Some(place) = field.of(next) {
                    // What the player writes has one language: it is shown as it is in both.
                    *place = Words::new(text);
                }
            });
        }
    }

    /// Writes the scenario because the player asks, with the text being typed.
    pub fn keep(&mut self, game: &mut Game, store: &Store) {
        self.typed(game);
        self.unsaved = true;
        self.write(game, store);
    }

    /// Writes this scenario in the file of the present one. Whether that is done.
    fn write_down(&mut self, scenario: &Scenario, game: &mut Game, store: &Store) -> bool {
        if store.0.is_none() {
            tell(game, texts::SCENARIO_NOT_KEPT.say().into());
            return false;
        }
        let kept = scenario.to_file().and_then(|text| {
            let key = store.keep_scenario(self.key.as_deref(), &text);
            key.map_err(|error| error.to_string())
        });
        match kept {
            Ok(key) => self.key = Some(key),
            Err(why) => {
                tell(game, texts::failed(&why));
                return false;
            }
        }
        true
    }

    /// Writes the scenario if it has changed. Whether its file is up to date.
    fn write(&mut self, game: &mut Game, store: &Store) -> bool {
        if !std::mem::take(&mut self.unsaved) {
            return self.key.is_some();
        }
        let scenario = game.scenario.clone();
        self.write_down(&scenario, game, store)
    }

    /// Does what the mouse asks on the hexagons it has just crossed.
    fn touch(&mut self, game: &mut Game, from: Hex, to: Hex, begins: bool) {
        let Some(at) = position_name(to) else {
            return;
        };
        let (side, turn) = (self.side, self.turn);
        match self.tab {
            Tab::Units if begins => match self.unit.clone() {
                Some(unit) => self.attempt(game, |next| next.put_unit(side, &unit, turn, &at)),
                None => self.edit(game, |next| {
                    next.take_unit(turn, &at);
                }),
            },
            Tab::Goals if begins => {
                let number = game.scenario.objectives.len() + 1;
                let name = texts::numbered_goal(number);
                if game.scenario.objectives.iter().any(|goal| goal.at == at) {
                    self.edit(game, |next| next.toggle_objective(&name, &at));
                } else {
                    self.attempt(game, |next| next.toggle_objective(&name, &at));
                }
            }
            Tab::Works => {
                let work = self
                    .work
                    .filter(|_| !self.stroke.is_some_and(|stroke| stroke.erasing));
                let mut next = game.scenario.clone();
                let mut trouble = None;
                for at in line(from, to).filter_map(position_name) {
                    match work {
                        Some(kind) => {
                            let laid = game.data.change(&mut next, |next| next.lay(side, kind, &at));
                            trouble = laid.err().map(|why| why.say().to_owned()).or(trouble);
                        }
                        None => {
                            next.clear_works(&at);
                        }
                    }
                }
                self.put(game, next);
                if let Some(why) = trouble {
                    tell(game, why);
                }
            }
            _ => {}
        }
    }
}

fn tell(game: &mut Game, why: String) {
    game.news = vec![News {
        what: texts::DRAFTS.say().into(),
        effect: why,
        tone: Tone::Bad,
    }];
}

/// The first unit that a side can have.
fn first_unit(game: &Game, side: usize) -> Option<String> {
    let nation = &game.scenario.sides[side].nation;
    let mut units = game.data.units.iter();
    units
        .find(|(_, unit)| unit.nation == *nation)
        .map(|(key, _)| key.clone())
}

/// Whether the scenario editor is open.
pub fn drafting(game: Res<Game>) -> bool {
    game.editing == Some(Editing::Scenario)
}

/// Types a text of the scenario. Runs first: no other key works meanwhile.
pub fn type_text(
    mut typed: MessageReader<KeyboardInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut draft: ResMut<Draft>,
    mut game: ResMut<Game>,
) {
    if draft.typing.is_none() {
        typed.clear();
        return;
    }
    if game.editing != Some(Editing::Scenario) {
        draft.typing = None;
        return;
    }
    keys.reset_all();
    for key in typed.read().filter(|key| key.state == ButtonState::Pressed) {
        let Some((field, text)) = &mut draft.typing else {
            return;
        };
        match write(text, key, field.longest()) {
            Typed::Going => {}
            Typed::Dropped => draft.typing = None,
            Typed::Kept => draft.typed(&mut game),
        }
    }
}

/// Puts down, or takes away, with the mouse. Runs before the counters are laid out again.
pub fn draw(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    opened: Res<Opened>,
    (mut draft, mut game, mut pointed): (ResMut<Draft>, ResMut<Game>, ResMut<Pointed>),
) {
    let command = [
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
    ];
    // The letter moves with the layout of the keyboard: Z is where W is on others.
    if keys.any_pressed(command) && keys.any_just_pressed([KeyCode::KeyZ, KeyCode::KeyW]) {
        draft.undo(&mut game);
    }
    if pointed.chosen.is_some() {
        pointed.chosen = None;
    }
    if !buttons.pressed(MouseButton::Left) || opened.page.is_some() {
        if draft.stroke.is_some() {
            draft.stroke = None;
        }
        return;
    }
    let begins = buttons.just_pressed(MouseButton::Left);
    let Some(hex) = pointed.hovered else {
        return;
    };
    let from = match draft.stroke {
        _ if begins => {
            let laid = position_name(hex)
                .zip(draft.work)
                .is_some_and(|(at, work)| game.scenario.has_laid(draft.side, work, &at));
            draft.stroke = Some(Stroke {
                last: hex,
                erasing: laid,
                kept: false,
            });
            hex
        }
        Some(stroke) if stroke.last != hex => stroke.last,
        // Still there, or a stroke that began outside the map.
        _ => return,
    };
    if let Some(stroke) = &mut draft.stroke {
        stroke.last = hex;
    }
    draft.touch(&mut game, from, hex, begins);
}

/// Writes the changes, once the mouse is released.
pub fn save(mut draft: ResMut<Draft>, mut game: ResMut<Game>, store: Res<Store>) {
    if draft.unsaved && draft.stroke.is_none() {
        draft.write(&mut game, &store);
    }
}

/// A button that changes the tools or the scenario.
fn tool(change: impl Fn(&mut Draft, &mut Game) + Send + Sync + 'static) -> impl Bundle {
    observe(
        move |_: On<Activate>, mut draft: ResMut<Draft>, mut game: ResMut<Game>| {
            change(&mut draft, &mut game);
        },
    )
}

/// A button that begins to type a text, or gives up.
fn typing(field: Field) -> impl Bundle {
    tool(move |draft, game| {
        let now = field.of(&mut game.scenario).map(|text| text.say().to_owned());
        draft.typing = match &draft.typing {
            Some((other, _)) if *other == field => None,
            _ => now.map(|text| (field, text)),
        };
    })
}

/// A number with a button on each side.
fn knob(
    body: &mut ChildSpawnerCommands,
    pen: &Pen,
    (text, value): (&str, u32),
    step: impl Fn(&mut Draft, &mut Game, bool) + Copy + Send + Sync + 'static,
) {
    body.spawn(spread()).with_children(|line| {
        line.spawn(pen.plain(text, 13.0, INK));
        line.spawn(row(6.0)).with_children(|line| {
            line.spawn((
                pen.button("−", false),
                tool(move |draft, game| step(draft, game, false)),
            ));
            line.spawn((
                Node {
                    width: px(28),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![pen.bold(value.to_string(), 13.0, INK)],
            ));
            line.spawn((
                pen.button("+", false),
                tool(move |draft, game| step(draft, game, true)),
            ));
        });
    });
}

fn stepped(value: u32, more: bool, most: u32) -> u32 {
    if more { value + 1 } else { value.saturating_sub(1) }.clamp(1, most)
}

/// Fills the card of the editor.
pub fn tools(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    if let Some((_, text)) = &draft.typing {
        body.spawn(pen.bold(format!("{text}_"), 15.0, INK));
        body.spawn(pen.plain(texts::TYPING.say(), 12.0, FADED));
    }
    body.spawn(wrapped()).with_children(|line| {
        for tab in Tab::ALL {
            line.spawn((
                pen.button(texts::draft_tab(tab), draft.tab == tab),
                tool(move |draft, _| {
                    draft.tab = tab;
                    draft.typing = None;
                }),
            ));
        }
        if draft.can_undo() {
            line.spawn((pen.button(texts::UNDO.say(), false), tool(Draft::undo)));
        }
    });
    match draft.tab {
        Tab::Battle => battle(body, pen, game, draft),
        Tab::Sides => sides(body, pen, game, draft),
        Tab::Units => units(body, pen, game, draft),
        Tab::Works => {
            which_side(body, pen, game, draft);
            body.spawn(wrapped()).with_children(|line| {
                for work in OBSTACLES.map(Some).into_iter().chain([None]) {
                    let text = work.map_or(texts::REMOVE.say(), texts::obstacle_name);
                    line.spawn((
                        pen.button(text, draft.work == work),
                        tool(move |draft, _| draft.work = work),
                    ));
                }
            });
            let how = if draft.work.is_some() {
                texts::PUT_WORKS.say()
            } else {
                texts::TAKE_WORKS.say()
            };
            body.spawn(pen.plain(how, 12.0, FADED));
        }
        Tab::Air => aircraft(body, pen, game, draft),
        Tab::Goals => {
            body.spawn(pen.plain(texts::PUT_GOALS.say(), 12.0, FADED));
            if game.scenario.objectives.is_empty() {
                body.spawn(pen.plain(texts::NO_GOAL.say(), 13.0, INK));
            }
            for (number, goal) in game.scenario.objectives.iter().enumerate() {
                body.spawn(spread()).with_children(|line| {
                    line.spawn(pen.plain(texts::goal_at(&goal.at, goal.name.say()), 13.0, INK));
                    let field = Field::Goal(number);
                    line.spawn((
                        pen.button(texts::RENAME.say(), is_typed(draft, field)),
                        typing(field),
                    ));
                });
            }
        }
    }
}

fn is_typed(draft: &Draft, field: Field) -> bool {
    draft.typing.as_ref().is_some_and(|(other, _)| *other == field)
}

/// The texts, the length, and what is missing or the way to play.
fn battle(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    let problems = game.data.scenario_problems(&game.scenario);
    if !problems.is_empty() {
        body.spawn(pen.bold(texts::TO_FINISH.say(), 13.0, INK));
        for problem in problems.iter().take(LISTED) {
            body.spawn(pen.plain(format!("•  {}", problem.say()), 12.0, RED));
        }
    } else if let Some(key) = &draft.key {
        body.spawn(pen.bold(texts::TRY.say(), 13.0, INK));
        body.spawn(wrapped()).with_children(|line| {
            for (number, side) in game.scenario.sides.iter().enumerate() {
                line.spawn((
                    pen.button(side.name.say(), false),
                    ask(Request::Start(key.clone(), number, None)),
                ));
            }
        });
    }
    body.spawn(spread()).with_children(|line| {
        line.spawn(pen.plain(texts::NAME.say(), 13.0, INK));
        line.spawn((
            pen.button(texts::RENAME.say(), is_typed(draft, Field::Name)),
            typing(Field::Name),
        ));
    });
    knob(
        body,
        pen,
        (texts::TURNS.say(), game.scenario.turns),
        |draft, game, more| {
            draft.attempt(game, |next| next.turns = stepped(next.turns, more, TURNS));
        },
    );
    knob(
        body,
        pen,
        (texts::NIGHT_TURNS.say(), game.scenario.night),
        |draft, game, more| {
            draft.attempt(game, |next| next.night = counted(next.night, more, next.turns));
        },
    );
    body.spawn(spread()).with_children(|line| {
        line.spawn(pen.plain(texts::BRIEFING.say(), 13.0, INK));
        line.spawn((
            pen.button(texts::WRITE.say(), is_typed(draft, Field::Briefing)),
            typing(Field::Briefing),
        ));
    });
    let briefing = game.scenario.briefing.say();
    let briefing = if briefing.is_empty() {
        texts::NO_BRIEFING.say()
    } else {
        briefing
    };
    body.spawn(pen.plain(briefing, 12.0, FADED));
}

/// A button for each side, to choose the one to fill.
fn which_side(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    body.spawn(wrapped()).with_children(|line| {
        for (number, side) in game.scenario.sides.iter().enumerate() {
            line.spawn((
                pen.button(side.name.say(), draft.side == number),
                tool(move |draft, game| {
                    draft.side = number;
                    draft.typing = None;
                    draft.show(game);
                }),
            ));
        }
    });
}

fn sides(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    let (number, count) = (draft.side, game.scenario.sides.len());
    let side = &game.scenario.sides[number];
    which_side(body, pen, game, draft);
    body.spawn(pen.plain(texts::ORDER.say(), 12.0, FADED));
    body.spawn(row(5.0)).with_children(|line| {
        let field = Field::Side(number);
        line.spawn((
            pen.button(texts::RENAME.say(), is_typed(draft, field)),
            typing(field),
        ));
        if count > *SIDES.start() {
            line.spawn((
                pen.button(texts::REMOVE_SIDE.say(), false),
                tool(move |draft, game| draft.edit(game, |next| next.remove_side(number))),
            ));
        }
        if count < *SIDES.end() {
            let nation = side.nation.clone();
            line.spawn((
                pen.button(texts::ADD_SIDE.say(), false),
                tool(move |draft, game| {
                    draft.side = count;
                    draft.edit(game, |next| {
                        next.add_side(&texts::numbered_side(count + 1), &nation);
                    });
                }),
            ));
        }
    });
    body.spawn(pen.plain(texts::NATION.say(), 12.0, FADED));
    body.spawn(wrapped()).with_children(|line| {
        // Those of every war: nothing forbids to make them meet.
        let mut nations: Vec<_> = game.data.nations.iter().collect();
        nations.sort_by_key(|(_, nation)| &nation.era);
        for (key, nation) in nations {
            let key = key.clone();
            line.spawn((
                pen.button(nation.name.say(), side.nation == key),
                tool(move |draft, game| draft.edit(game, |next| next.set_nation(number, &key))),
            ));
        }
    });
    body.spawn(pen.plain(texts::TEAM.say(), 12.0, FADED));
    body.spawn(row(5.0)).with_children(|line| {
        for team in (1u8..).take(*SIDES.end()) {
            line.spawn((
                pen.button(&team.to_string(), side.team == team),
                tool(move |draft, game| draft.attempt(game, |next| next.set_team(number, team))),
            ));
        }
    });
    let (team, attacks) = (side.team, side.team == game.scenario.attacker);
    body.spawn(spread()).with_children(|line| {
        let text = if attacks {
            texts::ATTACKS.say()
        } else {
            texts::DEFENDS.say()
        };
        line.spawn(pen.plain(text, 13.0, INK));
        if !attacks {
            line.spawn((
                pen.button(texts::LET_ATTACK.say(), false),
                tool(move |draft, game| draft.edit(game, |next| next.attacker = team)),
            ));
        }
    });
}

fn units(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    let side = &game.scenario.sides[draft.side];
    which_side(body, pen, game, draft);
    body.spawn(grid(2)).with_children(|line| {
        for (listing, text) in [(false, texts::PUT.say()), (true, texts::ARRIVALS.say())] {
            line.spawn((
                pen.segment(text, draft.listing == listing),
                tool(move |draft, _| draft.listing = listing),
            ));
        }
    });
    if draft.listing {
        arrivals(body, pen, game, draft);
        return;
    }
    knob(
        body,
        pen,
        (texts::ARRIVAL.say(), draft.turn),
        |draft, game, more| {
            draft.turn = stepped(draft.turn, more, game.scenario.turns.max(1));
            draft.show(game);
        },
    );
    let mut waves: BTreeMap<u32, usize> = BTreeMap::new();
    for placement in &side.units {
        *waves.entry(placement.turn).or_default() += placement.at.len();
    }
    body.spawn(pen.plain(texts::waves(&waves), 12.0, FADED));
    let chosen = draft.unit.as_ref().and_then(|unit| game.data.units.get(unit));
    let how = if chosen.is_some() {
        texts::PUT_UNITS.say()
    } else {
        texts::TAKE_UNITS.say()
    };
    body.spawn(pen.plain(how, 12.0, FADED));
    if let Some(unit) = chosen {
        body.spawn(pen.plain(texts::figures(unit), 12.0, INK));
    }
    body.spawn(pen.plain(texts::SCROLLS.say(), 12.0, FADED));
    body.spawn(wrapped()).with_children(|line| {
        line.spawn((
            pen.button(texts::REMOVE.say(), draft.unit.is_none()),
            tool(|draft, _| draft.unit = None),
        ));
        let units = game.data.units.iter();
        for (key, unit) in units.filter(|(_, unit)| unit.nation == side.nation) {
            let on = draft.unit.as_ref() == Some(key);
            let key = key.clone();
            line.spawn((
                pen.button(unit.name.say(), on),
                tool(move |draft, _| draft.unit = Some(key.clone())),
            ));
        }
    });
}

/// Every group of units of the side, by turn, each with its own turn to set.
fn arrivals(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    let side = draft.side;
    let mut entries: Vec<_> = game.scenario.sides[side].units.iter().enumerate().collect();
    entries.sort_by_key(|(_, placement)| placement.turn);
    let help = if entries.is_empty() {
        texts::NOBODY_YET.say()
    } else {
        texts::ARRIVALS_HELP.say()
    };
    body.spawn(pen.plain(help, 12.0, FADED));
    for (rank, placement) in entries {
        let Some(unit) = game.data.units.get(&placement.unit) else {
            continue;
        };
        let (key, turn) = (placement.unit.clone(), placement.turn);
        body.spawn(column(1.0)).with_children(|entry| {
            entry.spawn(row(0.0)).with_children(|line| {
                line.spawn((
                    pen.button(&texts::entry(unit.name.say(), &placement.at), draft.turn == turn),
                    tool(move |draft, game| {
                        draft.turn = turn;
                        draft.unit = Some(key.clone());
                        draft.show(game);
                    }),
                ));
            });
            let places = placement.at.join(", ");
            knob(entry, pen, (&places, turn), move |draft, game, more| {
                draft.delay(game, side, rank, more);
            });
        });
    }
}

/// One more or one less, from none to `most`.
fn counted(now: u32, more: bool, most: u32) -> u32 {
    if more {
        (now + 1).min(most)
    } else {
        now.saturating_sub(1)
    }
}

/// The aircraft of the war that a side comes from.
fn planes(game: &Game, side: usize) -> impl Iterator<Item = (&String, &Aircraft)> {
    let side = game.scenario.sides.get(side);
    let nation = side.and_then(|side| game.data.nations.get(&side.nation));
    let era = nation.and_then(|nation| nation.era.as_deref());
    let all = game.data.aircraft.iter();
    all.filter(move |(_, aircraft)| aircraft.era.as_deref() == era)
}

fn aircraft(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, draft: &Draft) {
    which_side(body, pen, game, draft);
    let side = draft.side;
    if game.scenario.night > 0
        && let Some(camp) = game.scenario.sides.get(side)
    {
        knob(
            body,
            pen,
            (texts::FLARES.say(), camp.flares.into()),
            move |draft, game, more| {
                draft.attempt(game, |next| {
                    if let Some(camp) = next.sides.get_mut(side) {
                        camp.flares = counted(camp.flares.into(), more, AIRCRAFT.into()) as u8;
                    }
                });
            },
        );
    }
    // The list of aircraft does not change: their ranks name them.
    let key = move |game: &Game, rank: usize| {
        planes(game, side)
            .nth(rank)
            .map_or_else(String::new, |(key, _)| key.clone())
    };
    for (rank, (name, aircraft)) in planes(game, side).enumerate() {
        let (count, turn) = game.scenario.air(side, name);
        knob(
            body,
            pen,
            (aircraft.name.say(), count.into()),
            move |draft, game, more| {
                let key = key(game, rank);
                draft.attempt(game, |next| {
                    let (count, turn) = next.air(side, &key);
                    let count = if more {
                        (count + 1).min(AIRCRAFT)
                    } else {
                        count.saturating_sub(1)
                    };
                    next.set_air(side, &key, count, turn);
                });
            },
        );
        if count > 0 {
            knob(
                body,
                pen,
                (texts::FROM_TURN.say(), turn),
                move |draft, game, more| {
                    let key = key(game, rank);
                    draft.attempt(game, |next| {
                        let (count, turn) = next.air(side, &key);
                        next.set_air(side, &key, count, stepped(turn, more, next.turns.max(1)));
                    });
                },
            );
        }
    }
}

/// The page of the menu: the scenarios of the player, a new one on a map, and those of the game to
/// copy.
pub fn list(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, menu: &Menu) {
    said(body, pen, menu);
    wars(body, pen, game, menu);
    body.spawn(pen.bold(texts::MY_SCENARIOS.say(), 15.0, INK));
    if menu.scenarios.is_empty() {
        body.spawn(pen.plain(texts::NO_OWN_SCENARIO.say(), 14.0, FADED));
    }
    for (key, scenario) in &menu.scenarios {
        body.spawn(sheet()).with_children(|card| {
            card.spawn(spread()).with_children(|line| {
                let name = match scenario {
                    Ok(scenario) => scenario.name.say(),
                    Err(why) => why,
                };
                line.spawn(pen.plain(name, 14.0, INK));
                line.spawn(row(8.0)).with_children(|end| {
                    if scenario.is_ok() {
                        end.spawn((
                            pen.button(texts::OPEN.say(), false),
                            ask(Request::Draft(Source::Own(key.clone()))),
                        ));
                    }
                    let sure = menu.is_sure(key.as_ref());
                    let text = if sure {
                        texts::SURE.say()
                    } else {
                        texts::DELETE.say()
                    };
                    end.spawn((pen.button(text, sure), ask(Request::DeleteScenario(key.clone()))));
                });
            });
        });
    }
    body.spawn(pen.bold(texts::NEW_SCENARIO.say(), 15.0, INK));
    body.spawn(wrapped()).with_children(|line| {
        let own = menu.maps.iter();
        let own = own.filter_map(|(path, name)| Some((own_key(path), name.as_ref().ok()?.as_str())));
        let maps = of_the_game(game).map(|(key, map)| (key.clone(), map.name.say()));
        for (key, name) in own.chain(maps) {
            line.spawn((pen.button(name, false), ask(Request::Draft(Source::On(key)))));
        }
    });
    body.spawn(pen.bold(texts::GAME_SCENARIOS.say(), 15.0, INK));
    body.spawn(wrapped()).with_children(|line| {
        let scenarios = game.data.scenarios.iter();
        let shown = |key: &str, scenario: &Scenario| !key.starts_with(OWN) && menu.shows(game, scenario);
        for (key, scenario) in scenarios.filter(|(key, scenario)| shown(key, scenario)) {
            line.spawn((
                pen.button(scenario.name.say(), false),
                ask(Request::Draft(Source::Game(key.clone()))),
            ));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{self, Editor};
    use crate::play::{Counter, Selection, Tracer, next_decision};
    use crate::store::tests::empty;
    use crate::{Fonts, board, menu};
    use bevy::input::keyboard::Key;
    use lisiere_rules::battle::Order;
    use lisiere_rules::data::GameData;
    use lisiere_rules::map::parse_position;
    use std::path::Path;

    fn app(name: &str) -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .insert_resource(empty(name))
            .insert_resource(Fonts {
                title: Handle::default(),
                bold: Handle::default(),
                medium: Handle::default(),
            })
            .init_resource::<Opened>()
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .init_resource::<Draft>()
            .init_resource::<Selection>()
            .init_resource::<Pointed>()
            .init_resource::<Tracer>()
            .init_resource::<board::Cards>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<AppExit>()
            .add_message::<KeyboardInput>()
            .add_systems(
                Update,
                (
                    type_text,
                    (draw, save).chain().run_if(drafting),
                    menu::serve,
                    (board::draw_objectives, board::lift_counters).run_if(board::laid_again),
                    board::draw_counters,
                    board::count_men,
                    menu::keep,
                )
                    .chain(),
            );
        app
    }

    fn asks(app: &mut App, request: Request) {
        app.world_mut().resource_mut::<Menu>().asked = Some(request);
        app.update();
    }

    /// Presses the button on the first hexagon, goes through the others, then lets go.
    fn stroke(app: &mut App, positions: &[&str]) {
        for (rank, position) in positions.iter().enumerate() {
            app.world_mut().resource_mut::<Pointed>().hovered = parse_position(position);
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            buttons.clear();
            if rank == 0 {
                buttons.press(MouseButton::Left);
            }
            app.update();
        }
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.release_all();
        app.update();
    }

    fn change(app: &mut App, change: impl Fn(&mut Draft, &mut Game)) {
        app.world_mut().resource_scope(|world, mut draft: Mut<Draft>| {
            change(&mut draft, &mut world.resource_mut::<Game>());
        });
        app.update();
    }

    fn game(app: &App) -> &Game {
        app.world().resource::<Game>()
    }

    /// The scenarios written in the folder of the player.
    fn files(app: &App) -> Vec<(String, Scenario)> {
        let list = app.world().resource::<Store>().scenarios().into_iter();
        list.map(|(key, scenario)| (key, scenario.expect("readable")))
            .collect()
    }

    fn counters(app: &mut App) -> usize {
        app.world_mut().query::<&Counter>().iter(app.world()).count()
    }

    fn with(tab: Tab, side: usize, unit: Option<&str>) -> impl Fn(&mut Draft, &mut Game) {
        move |draft, game| {
            draft.tab = tab;
            draft.side = side;
            draft.unit = unit.map(Into::into);
            draft.show(game);
        }
    }

    #[test]
    fn the_button_saves_the_scenario_with_the_text_being_typed() {
        let mut app = app("button");
        let button = app.world_mut().spawn(observe(editor::save_now)).id();
        asks(&mut app, Request::Draft(Source::Game("farm".into())));
        change(&mut app, |draft, _| {
            draft.typing = Some((Field::Name, "Le gué".into()))
        });
        app.world_mut().trigger(Activate { entity: button });
        app.update();
        assert_eq!(files(&app).len(), 1);
        assert_eq!(game(&app).scenario.name.french(), "Le gué");
        assert!(game(&app).news[0].tone == Tone::Good);
    }

    #[test]
    fn a_scenario_is_made_from_nothing_then_played_and_found_again() {
        let mut app = app("made");
        // On a map of the player.
        asks(&mut app, Request::Edit(editor::Source::Game("village".into())));
        let store = app.world().resource::<Store>();
        let map = store.keep_map(None, &game(&app).map().to_file(&game(&app).data.terrains));
        let map = map.expect("written");
        asks(&mut app, Request::Draft(Source::On(own_key(&map))));
        assert_eq!(game(&app).editing, Some(Editing::Scenario));
        assert_eq!(files(&app).len(), 1, "written at once");

        change(&mut app, with(Tab::Units, 0, None));
        change(&mut app, |draft, game| draft.unit = first_unit(game, 0));
        for _ in 0..4 {
            stroke(&mut app, &["B2"]);
        }
        assert_eq!(counters(&mut app), 3, "no room for the fourth");
        assert_eq!(game(&app).news.len(), 1, "and it says so");
        change(&mut app, with(Tab::Units, 1, None));
        change(&mut app, |draft, game| draft.unit = first_unit(game, 1));
        stroke(&mut app, &["T12"]);
        change(&mut app, |draft, game| {
            draft.turn = 3;
            draft.show(game);
        });
        assert_eq!(counters(&mut app), 0, "nobody yet at that turn");
        stroke(&mut app, &["T13"]);
        assert_eq!(counters(&mut app), 1);
        change(&mut app, with(Tab::Goals, 0, None));
        stroke(&mut app, &["T12"]);
        let flags = |app: &mut App| {
            let mut flags = app.world_mut().query::<&board::Flag>();
            flags.iter(app.world()).count()
        };
        assert_eq!(flags(&mut app), 2, "a pole and a cloth");

        let (key, written) = files(&app).remove(0);
        assert_eq!(written, game(&app).scenario);
        assert_eq!(game(&app).data.scenario_problems(&written), []);
        asks(&mut app, Request::Start(key.clone(), 1, None));
        assert_eq!((game(&app).editing, game(&app).viewer), (None, 1));
        assert_eq!(
            (game(&app).battle.units.len(), game(&app).battle.arrivals.len()),
            (4, 1)
        );
        let mut now = app.world_mut().resource_mut::<Game>();
        let Game { data, battle, .. } = &mut *now;
        battle.apply(data, Order::EndPhase).expect("next phase");
        // Resuming leaves the phases where there is nothing to decide.
        next_decision(&mut now);
        let battle = now.battle.clone();
        app.update();
        // As after closing the window: nothing of the player is loaded.
        let mut now = app.world_mut().resource_mut::<Game>();
        now.data.scenarios.remove(&key);
        now.data.maps.retain(|key, _| !key.starts_with(OWN));
        now.scenario = now.data.scenarios["farm"].clone();
        asks(&mut app, Request::Resume);
        assert_eq!(game(&app).battle, battle);
        // The map cannot go while the scenario needs it.
        for _ in 0..2 {
            asks(&mut app, Request::DeleteMap(map.clone()));
        }
        assert!(map.exists());
        for _ in 0..2 {
            asks(&mut app, Request::DeleteScenario(key.clone()));
        }
        assert!(files(&app).is_empty());
    }

    #[test]
    fn a_scenario_with_mistakes_is_kept_but_not_played() {
        let mut app = app("unfinished");
        asks(&mut app, Request::Draft(Source::On("farm".into())));
        let key = files(&app)[0].0.clone();
        asks(&mut app, Request::Start(key.clone(), 0, None));
        assert_eq!(game(&app).editing, Some(Editing::Scenario), "still there");
        for _ in 0..2 {
            asks(&mut app, Request::DeleteScenario(key.clone()));
        }
        assert_eq!(files(&app).len(), 1, "the open one stays");
    }

    #[test]
    fn units_are_taken_away_and_changes_taken_back() {
        let mut app = app("undo");
        asks(&mut app, Request::Draft(Source::Game("farm".into())));
        let before = game(&app).scenario.clone();
        let all = counters(&mut app);
        let place = before.sides[1].units[0].at[0].clone();
        change(&mut app, with(Tab::Units, 0, None));
        stroke(&mut app, &[&place]);
        assert_eq!(counters(&mut app), all - 1);
        change(&mut app, |draft, game| {
            draft.edit(game, |next| next.set_nation(0, "italy"))
        });
        assert_eq!(game(&app).scenario.sides[0].units, []);
        change(&mut app, Draft::undo);
        change(&mut app, Draft::undo);
        assert_eq!(counters(&mut app), all);
        assert_eq!(game(&app).scenario, before);
        assert_eq!(files(&app)[0].1, before);
        assert!(!app.world().resource::<Draft>().can_undo());
    }

    #[test]
    fn a_stroke_of_wire_is_a_single_change() {
        let mut app = app("wire");
        asks(&mut app, Request::Draft(Source::Game("farm".into())));
        change(&mut app, with(Tab::Works, 1, None));
        let laid = |app: &App| -> usize {
            let works = game(app).scenario.sides[1].works.iter();
            works.map(|laid| laid.at.len()).sum()
        };
        // The mouse jumps over two hexagons.
        stroke(&mut app, &["E2", "E5"]);
        assert_eq!((laid(&app), game(&app).battle.works.len()), (4, 4));
        stroke(&mut app, &["E3", "E4"]);
        assert_eq!(laid(&app), 2, "beginning on wire takes it away");
        change(&mut app, Draft::undo);
        assert_eq!(laid(&app), 4);
        change(&mut app, Draft::undo);
        assert_eq!(laid(&app), 0);
    }

    #[test]
    fn a_group_arrives_later() {
        let mut app = app("later");
        asks(&mut app, Request::Draft(Source::Game("farm".into())));
        let group = game(&app).scenario.sides[1].units[1].clone();
        change(&mut app, |draft, game| draft.delay(game, 1, 1, false));
        assert_eq!(
            game(&app).scenario.sides[1].units[1],
            group,
            "never before turn 1"
        );
        change(&mut app, |draft, game| draft.delay(game, 1, 1, true));
        assert_eq!(files(&app)[0].1.sides[1].units[1].turn, 2);
        assert_eq!(app.world().resource::<Draft>().turn, 2);
        assert_eq!(counters(&mut app), group.at.len(), "only that group");
    }

    #[test]
    fn texts_are_typed() {
        let mut app = app("texts");
        asks(&mut app, Request::Draft(Source::Game("farm".into())));
        for (field, text) in [
            (Field::Name, "Été"),
            (Field::Briefing, "Tenir."),
            (Field::Side(1), "Garde"),
            (Field::Goal(0), "Le puits"),
        ] {
            change(&mut app, |draft, _| draft.typing = Some((field, String::new())));
            let letters = text.chars().map(|letter| {
                (
                    Key::Character(letter.to_string().into()),
                    Some(letter.to_string()),
                )
            });
            for (key, text) in letters.chain([(Key::Enter, None)]) {
                app.world_mut().write_message(KeyboardInput {
                    key_code: KeyCode::KeyT,
                    logical_key: key,
                    state: ButtonState::Pressed,
                    text: text.map(Into::into),
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
            let mut written = files(&app).remove(0).1;
            assert_eq!(field.of(&mut written).map(|text| text.french()), Some(text));
        }
    }

    #[test]
    fn the_tools_follow_the_sides() {
        let mut app = app("sides");
        asks(&mut app, Request::Draft(Source::Game("farm".into())));
        change(&mut app, |draft, game| {
            draft.side = 2;
            draft.edit(game, |next| next.add_side("C", "usa"));
        });
        let unit = app.world().resource::<Draft>().unit.clone().expect("a unit");
        assert_eq!(game(&app).data.units[&unit].nation, "usa");
        change(&mut app, |draft, game| {
            draft.edit(game, |next| next.remove_side(2))
        });
        assert_eq!(app.world().resource::<Draft>().side, 1);
        assert_eq!(game(&app).viewer, 1);
    }
}
