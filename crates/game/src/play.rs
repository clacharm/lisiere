//! Playing: choosing units, moving them, firing and ending the phase.

use std::collections::{BTreeMap, VecDeque};
use std::thread::{self, JoinHandle};

use bevy::prelude::*;
use lisiere_outside::ask::Silence;
use lisiere_rules::battle::{BattleUnit, Event, Order, Reach, Refusal, State};
use lisiere_rules::building::Task;
use lisiere_rules::data::Control;
use lisiere_rules::data::Obstacle;
use lisiere_rules::engineers::Work;
use lisiere_rules::fire::{Impact, Threat};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::position_name;
use lisiere_rules::night::FLARE_LIGHT;
use lisiere_rules::turn::Phase;

use crate::board::PILE_STEP;
use crate::figures::CARD;
use crate::landscape::height;
use crate::lang::Say;
use crate::layout::{RADIUS, centre};
use crate::relief::Relief;
use crate::sound::Sound;
use crate::ui::{Opened, Page};
use crate::view::{Goal, Pointed};
use crate::{Fonts, Game, board, night, sky, texts, view};

/// Speed of a counter on the map, in units of the board per second.
const SPEED: f32 = 420.0;
const CHOSEN: Color = Color::srgb_u8(0xff, 0xd8, 0x3d);
const SHADE: Color = Color::srgba(0.1, 0.1, 0.05, 0.75);
const POSSIBLE: Color = Color::srgb_u8(0x2f, 0x7d, 0x3b);
/// Those who can assault: neither ready like the others, nor in trouble.
const ASSAILANT: Color = Color::srgb_u8(0xd9, 0x6a, 0x00);
const FORBIDDEN: Color = Color::srgb_u8(0xc4, 0x2b, 0x22);
/// Darkens the counters that have finished.
const DONE: Color = Color::srgb(0.55, 0.55, 0.55);
/// Reddens the counters that must rally.
const BROKEN: Color = Color::srgb(1.0, 0.55, 0.5);
/// Seconds between two orders of the computer.
const COMPUTER_PACE: f32 = 1.1;
/// Threads that a far-sighted computer uses.
pub const THINKING: usize = 4;
/// Lines of news kept.
const NEWS_LINES: usize = 3;
/// How long a shot stays visible, in seconds.
const FLASH: f32 = 1.6;

/// The units about to receive an order, and where they can go.
#[derive(Debug, Default, Resource)]
pub struct Selection {
    /// Every unit of the hexagon that could move, from the bottom of the pile.
    pub pile: Vec<usize>,
    /// Those that will move: one of them at least.
    pub units: Vec<usize>,
    pub reach: Reach,
    /// In a fire phase: the hexagons they can fire at, with those in range among them.
    pub targets: BTreeMap<Hex, (Vec<usize>, Vec<Threat>)>,
    /// In the advance phase: the positions they can assault, each with their chance in percent.
    pub assaults: BTreeMap<Hex, u8>,
    /// The aircraft about to be sent somewhere, instead of units.
    pub support: Option<usize>,
    /// A flare about to be fired, instead of units.
    pub flare: bool,
    /// What the chosen units are about to build or to blow up.
    pub task: Option<Task>,
    /// Where the aircraft or this work can go.
    pub marks: Vec<Hex>,
}

/// The last shot, drawn for a short time.
#[derive(Debug, Default, Resource)]
pub struct Tracer(Option<Shot>);

/// Who fires at whom.
#[derive(Debug, Clone)]
pub struct Shot {
    from: Hex,
    to: Hex,
    /// Mortars and artillery fire over what stands in the way.
    lobbed: bool,
    /// The units that fire, unless they are hidden.
    shooters: Vec<usize>,
    targets: Vec<usize>,
    /// How long it still shows, in seconds.
    left: f32,
}

impl Tracer {
    /// Whether a shot is at its plainest.
    pub fn is_plain(&self) -> bool {
        let shot = self.0.as_ref();
        shot.is_some_and(|shot| (0.6..0.85).contains(&(shot.left / FLASH)))
    }

    /// The colour of the frame around a unit while it fires, or while it is fired at.
    pub fn frame(&self, unit: usize) -> Option<Color> {
        let shot = self.0.as_ref()?;
        // It stays plain to see, then goes at once with the shot.
        let strength = (3.0 * shot.left / FLASH).min(1.0);
        if shot.targets.contains(&unit) {
            Some(FORBIDDEN.with_alpha(strength))
        } else if shot.shooters.contains(&unit) {
            Some(CHOSEN.with_alpha(strength))
        } else {
            None
        }
    }
}

/// Set by the button of the panel.
#[derive(Debug, Default, Resource)]
pub struct EndAsked(pub bool);

/// A unit on the board, and the way it still has to go.
#[derive(Debug, Component)]
pub struct Counter {
    pub unit: usize,
    pub way: VecDeque<Hex>,
}

/// Shows where the units can go.
#[derive(Debug, Component)]
pub struct Within;

/// Counts the units of a pile that can still act, or that must rally.
#[derive(Debug, Component)]
pub struct Ready;

/// Shows the way to the hexagon under the cursor.
#[derive(Debug, Component)]
pub struct Preview;

impl Selection {
    /// Gets an aircraft ready to be sent, or gives up.
    pub fn call(&mut self, game: &Game) {
        let support = next_support(game).filter(|_| self.support.is_none());
        *self = Self {
            support,
            marks: support.map_or_else(Vec::new, |support| marks(game, support)),
            ..default()
        };
    }

    /// Gets a flare ready, or gives up.
    pub fn light(&mut self, game: &Game) {
        *self = Self {
            flare: can_light(game) && !self.flare,
            ..default()
        };
    }

    /// Gets some work ready: the next click says where. Asked again, gives up.
    pub fn plan(&mut self, game: &Game, task: Task) {
        let again = self.task == Some(task);
        self.choose(game, self.pile.clone(), self.units.clone());
        if !again {
            self.marks = workplaces(game, self, task);
            self.task = Some(task);
            self.reach = Reach::default();
            self.targets.clear();
            self.assaults.clear();
        }
    }

    /// Gets some units of a pile ready to move.
    pub fn choose(&mut self, game: &Game, pile: Vec<usize>, units: Vec<usize>) {
        self.support = None;
        self.flare = false;
        self.task = None;
        self.marks.clear();
        self.reach = game.battle.reach(&game.data, &units).unwrap_or_default();
        self.targets = game.battle.targets(&game.data, &units);
        let positions = game.battle.assaultable(&game.data, &units).into_iter();
        self.assaults = positions
            .filter_map(|at| Some((at, game.battle.assault_chance(&game.data, &units, at)?)))
            .collect();
        self.pile = pile;
        self.units = units;
    }

    /// Takes a unit of the pile, or leaves it behind. Without the last one, nothing is chosen.
    pub fn toggle(&mut self, game: &Game, rank: usize) {
        let Some(unit) = self.pile.get(rank).copied() else {
            return;
        };
        let group = game.battle.group(unit);
        let units: Vec<usize> = self
            .pile
            .iter()
            .copied()
            .filter(|other| self.units.contains(other) != group.contains(other))
            .collect();
        if units.is_empty() {
            *self = Self::default();
        } else {
            self.choose(game, self.pile.clone(), units);
        }
    }
}

/// Whether a unit of the acting side can still go somewhere or fire at someone.
pub fn can_act(game: &Game, unit: usize) -> bool {
    game.battle
        .reach(&game.data, &game.battle.group(unit))
        .is_ok_and(|reach| !reach.stops().is_empty())
        || !game.battle.targets(&game.data, &[unit]).is_empty()
        || game.battle.rally_chance(&game.data, unit).is_ok()
        || game.battle.can_alight(&game.data, unit).is_ok()
        || game.battle.can_sink(&game.data, unit).is_ok()
        || game.battle.can_raise(&game.data, unit).is_ok()
        || !clearable(game, unit).is_empty()
}

/// The hexagons that engineers can try to clear now, each with their chance.
pub fn clearable(game: &Game, unit: usize) -> Vec<(Hex, u8)> {
    let Some(from) = game.battle.units.get(unit).map(|unit| unit.hex) else {
        return Vec::new();
    };
    let hexes = [from].into_iter().chain(from.neighbours());
    hexes
        .filter_map(|at| Some((at, game.battle.can_clear(&game.data, unit, at).ok()?)))
        .collect()
}

/// The chosen unit that can carry out a task somewhere, and its chance.
pub fn worker(game: &Game, selection: &Selection, task: Task, at: Hex) -> Option<(usize, u8)> {
    let mut units = selection.units.iter();
    units.find_map(|unit| Some((*unit, game.battle.can_work(&game.data, *unit, task, at).ok()?)))
}

/// Where the chosen units can carry out a task.
pub fn workplaces(game: &Game, selection: &Selection, task: Task) -> Vec<Hex> {
    let Some(from) = selection.units.first().map(|unit| game.battle.units[*unit].hex) else {
        return Vec::new();
    };
    let hexes = [from].into_iter().chain(from.neighbours());
    hexes
        .filter(|at| worker(game, selection, task, *at).is_some())
        .collect()
}

/// The order that makes the chosen units get on a vehicle of their hexagon, or get off theirs.
pub fn loading(game: &Game, selection: &Selection) -> Option<Order> {
    let hex = game.battle.units[*selection.units.first()?].hex;
    let carries = |unit: usize| game.data.units[&game.battle.units[unit].kind].carries > 0;
    let (vehicles, units): (Vec<usize>, Vec<usize>) =
        selection.units.iter().copied().partition(|unit| carries(*unit));
    if units.is_empty() {
        let mut full = vehicles.into_iter();
        let carrier = full.find(|unit| game.battle.can_alight(&game.data, *unit).is_ok())?;
        return Some(Order::Alight { carrier });
    }
    let there = (0..game.battle.units.len()).filter(|unit| {
        let there = &game.battle.units[*unit];
        there.hex == hex && there.state != State::Lost && carries(*unit)
    });
    // The chosen vehicle first.
    let mut carriers = vehicles.iter().copied().chain(there);
    let carrier = carriers.find(|carrier| game.battle.can_board(&game.data, &units, *carrier).is_ok())?;
    Some(Order::Board { units, carrier })
}

/// Loads or unloads, then chooses the vehicle: it is the one that goes on.
pub fn load(game: &mut Game, selection: &mut Selection) {
    let Some(order) = loading(game, selection) else {
        return;
    };
    let (Order::Board { carrier, .. } | Order::Alight { carrier }) = order else {
        return;
    };
    game.news.clear();
    carry_out(game, order);
    let hex = game.battle.units[carrier].hex;
    let pile = ready(game).remove(&hex).unwrap_or_default();
    if pile.contains(&carrier) {
        selection.choose(game, pile, vec![carrier]);
    } else {
        *selection = Selection::default();
    }
}

/// The chosen units that can hide now, and their chance.
pub fn hiding(game: &Game, selection: &Selection) -> Option<(Vec<usize>, u8)> {
    let able = |unit: &usize| game.battle.can_lie_low(&game.data, &[*unit]).is_ok();
    let units: Vec<usize> = selection.units.iter().copied().filter(able).collect();
    let chance = game.battle.can_lie_low(&game.data, &units).ok()?;
    Some((units, chance))
}

/// What the chosen swimmers can do with a rubber boat now: hide it under the water, or blow it up.
pub fn diving(game: &Game, selection: &Selection) -> Option<Order> {
    let mut units = selection.units.iter().copied();
    units.find_map(|unit| {
        let sink = game.battle.can_sink(&game.data, unit);
        let raise = game.battle.can_raise(&game.data, unit);
        raise
            .map(|boat| Order::Raise { unit, boat })
            .or(sink.map(|boat| Order::Sink { unit, boat }))
            .ok()
    })
}

/// Hides a rubber boat, or brings it back. The swimmers stay chosen: they can get on it.
pub fn dive(game: &mut Game, selection: &mut Selection) {
    let Some(order) = diving(game, selection) else {
        return;
    };
    let units = selection.units.clone();
    game.news.clear();
    carry_out(game, order);
    selection.choose(game, units.clone(), units);
}

/// Hides the chosen units that can.
pub fn hide(game: &mut Game, selection: &mut Selection) {
    if let Some((units, _)) = hiding(game, selection) {
        game.news.clear();
        carry_out(game, Order::Hide { units });
        *selection = Selection::default();
    }
}

/// The units that can enter a position held by enemies now, pile after pile.
pub fn assailants(game: &Game) -> BTreeMap<Hex, usize> {
    let mut piles = BTreeMap::new();
    if game.battle.clock.phase == Phase::Advance {
        for (hex, pile) in ready(game) {
            let able = |unit: &&usize| {
                let group = game.battle.group(**unit);
                !game.battle.assaultable(&game.data, &group).is_empty()
            };
            let count = pile.iter().filter(able).count();
            if count > 0 {
                piles.insert(hex, count);
            }
        }
    }
    piles
}

/// Sends the chosen units into a position held by enemies. They fight when the phase ends.
pub fn assault(game: &mut Game, selection: &mut Selection, to: Hex) {
    let units = selection.units.clone();
    game.news.clear();
    carry_out(game, Order::Move { units, to });
    *selection = Selection::default();
}

/// Engineers try to clear a hexagon.
pub fn clear(game: &mut Game, selection: &mut Selection, unit: usize, at: Hex) {
    game.news.clear();
    carry_out(game, Order::Clear { unit, at });
    *selection = Selection::default();
}

/// The units that can still act in this phase, pile after pile.
pub fn ready(game: &Game) -> BTreeMap<Hex, Vec<usize>> {
    let mut piles: BTreeMap<Hex, Vec<usize>> = BTreeMap::new();
    for unit in (0..game.battle.units.len()).filter(|unit| can_act(game, *unit)) {
        piles.entry(game.battle.units[unit].hex).or_default().push(unit);
    }
    piles
}

/// The unit of a pile that a click rallies: the chosen one, or the one on top.
pub fn rallying(selection: &Selection, pile: &[usize]) -> Option<usize> {
    let chosen = pile.iter().find(|unit| selection.units.contains(unit));
    chosen.or(pile.last()).copied()
}

/// The pile after the chosen one, among those that can still act.
fn next_pile(game: &Game, selection: &Selection) -> Vec<usize> {
    let piles = ready(game);
    let current = selection.units.first().map(|unit| game.battle.units[*unit].hex);
    piles
        .iter()
        .find(|(hex, _)| current.is_none_or(|current| **hex > current))
        .or_else(|| piles.iter().next())
        .map(|(_, pile)| pile.clone())
        .unwrap_or_default()
}

/// Whether a player gives the orders now, and not the computer.
pub fn player_acts(game: &Game) -> bool {
    game.scenario.sides[game.battle.clock.acting].control == Control::Human
}

/// The next aircraft that the player can call now.
pub fn next_support(game: &Game) -> Option<usize> {
    let calling = player_acts(game) && game.battle.clock.phase == Phase::PrepFire && !game.battle.is_over();
    let acting = game.battle.clock.acting;
    calling
        .then(|| game.battle.ready_support(acting).next())
        .flatten()
}

/// Whether the player can fire a flare now.
pub fn can_light(game: &Game) -> bool {
    let acting = game.battle.clock.acting;
    let units = game.battle.units.iter().filter(|unit| unit.side == acting);
    player_acts(game)
        && units
            .into_iter()
            .any(|unit| game.battle.can_light(&game.data, unit.hex).is_ok())
}

/// The hexagons with known enemies where an aircraft can be sent.
fn marks(game: &Game, support: usize) -> Vec<Hex> {
    let own = game.battle.teams[game.battle.clock.acting];
    let units = game.battle.units.iter().filter(|unit| {
        unit.state != State::Lost
            && game.battle.teams[unit.side] != own
            && game.battle.sees(game.battle.clock.acting, unit)
    });
    let mut hexes: Vec<Hex> = units.map(|unit| unit.hex).collect();
    hexes.sort_unstable();
    hexes.dedup();
    hexes.retain(|hex| game.battle.can_call(&game.data, support, *hex).is_ok());
    hexes
}

/// Skips the phases without any order to give, up to the next decision of a player or of the
/// computer.
pub fn next_decision(game: &mut Game) {
    while !game.battle.is_over() {
        if player_acts(game) {
            let aircraft = next_support(game).is_some_and(|support| !marks(game, support).is_empty());
            if game.battle.clock.phase == Phase::Movement
                || aircraft
                || can_light(game)
                || !ready(game).is_empty()
            {
                game.viewer = game.battle.clock.acting;
                return;
            }
        } else if game.battle.has_choice(&game.data) {
            return;
        }
        end_phase(game);
    }
}

/// Whether the player has won early, with time left to take the other objectives.
pub fn can_pursue(game: &Game) -> bool {
    game.won() == Some(true) && game.battle.can_pursue()
}

/// The battle is won, and goes on to take the other objectives.
pub fn pursue(game: &mut Game) {
    if can_pursue(game) && game.battle.apply(&game.data, Order::Pursue).is_ok() {
        game.news.clear();
        next_decision(game);
    }
}

/// Leaves the phase, and tells which units have rallied and who has won the close combats.
fn end_phase(game: &mut Game) {
    let dark = game.battle.is_dark();
    let Ok(Event::PhaseBegan {
        rallied,
        fights,
        arrived,
        raids,
        ..
    }) = game.battle.apply(&game.data, Order::EndPhase)
    else {
        return;
    };
    if dark && !game.battle.is_dark() {
        tell(game, texts::dawn());
    }
    for raid in raids {
        let news = texts::raid(game, &raid);
        tell(game, news);
        game.raids.push(raid);
    }
    for unit in rallied {
        let unit = &game.battle.units[unit];
        if game.battle.sees(game.viewer, unit) {
            tell(
                game,
                texts::rallied(&game.data.units[&unit.kind], unit.side == game.viewer),
            );
        }
    }
    for fight in fights {
        let sides = &game.scenario.sides;
        let winner = sides.iter().find(|side| side.team == fight.winner);
        let place = position_name(fight.hex).unwrap_or_default();
        let name = winner.map_or("", |side| side.name.say());
        let won = game.battle.teams[game.viewer] == fight.winner;
        tell(game, texts::fight(&place, name, won));
    }
    // Enemies that arrive hidden are not announced.
    let seen: Vec<_> = arrived
        .iter()
        .map(|unit| &game.battle.units[*unit])
        .filter(|unit| game.battle.sees(game.viewer, unit))
        .collect();
    if let Some(first) = seen.first() {
        let friends = game.battle.teams[first.side] == game.battle.teams[game.viewer];
        let place = position_name(first.hex).unwrap_or_default();
        tell(game, texts::reinforcements(seen.len(), &place, friends));
    }
}

/// Something that has just happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct News {
    pub what: String,
    pub effect: String,
    pub tone: Tone,
}

/// Whether some news is good for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Bad,
    Neutral,
}

/// Adds some news, and forgets the oldest.
fn tell(game: &mut Game, news: News) {
    game.news.push(news);
    if game.news.len() > NEWS_LINES {
        game.news.remove(0);
    }
}

/// What an order changes on the board.
#[derive(Debug, Default)]
pub struct Carried {
    /// The shot to draw.
    pub shot: Option<Shot>,
    /// The units that walk, and their way.
    pub walk: Option<(Vec<usize>, Vec<Hex>)>,
}

/// Gives an order to fire or to move, and tells what the player can know of it.
pub fn carry_out(game: &mut Game, order: Order) -> Option<Carried> {
    let own = player_acts(game);
    let hidden: Vec<usize> = (0..game.battle.units.len())
        .filter(|unit| !game.battle.units[*unit].spotted)
        .collect();
    let from = match &order {
        Order::Fire { units, .. }
        | Order::Move { units, .. }
        | Order::Join { units }
        | Order::Hide { units }
        | Order::Board { units, .. } => game.battle.units.get(*units.first()?)?.hex,
        Order::Rally { unit }
        | Order::Split { unit }
        | Order::Sink { unit, .. }
        | Order::Raise { unit, .. }
        | Order::Turn { unit, .. }
        | Order::Clear { unit, .. }
        | Order::Work { unit, .. }
        | Order::Alight { carrier: unit } => game.battle.units.get(*unit)?.hex,
        Order::Strike { at, .. } | Order::Flare { at } => *at,
        Order::EndPhase | Order::Pursue => return None,
    };
    let mut carried = Carried::default();
    match game.battle.apply(&game.data, order).ok()? {
        Event::Fired { units, at, impacts } => {
            let shooter = &game.battle.units[units[0]];
            let seen = game.battle.sees(game.viewer, shooter);
            let name = seen.then(|| game.data.units[&shooter.kind].name.say().to_owned());
            // A hidden enemy does not show where it fires from.
            let lobbed = |unit: &usize| game.data.units[&game.battle.units[*unit].kind].indirect;
            carried.shot = Some(Shot {
                from: if seen { from } else { at },
                to: at,
                lobbed: seen && units.iter().all(lobbed),
                shooters: if seen { units.clone() } else { Vec::new() },
                targets: impacts.iter().map(|impact| impact.unit).collect(),
                left: FLASH,
            });
            // Without seeing who fires, the ear must not tell either.
            let mut heard: Vec<Sound> = if seen {
                units
                    .iter()
                    .map(|unit| Sound::of(&game.data.units[&game.battle.units[*unit].kind]))
                    .collect()
            } else {
                vec![Sound::Rifles]
            };
            heard.dedup();
            for sound in heard {
                game.sounds.play(sound);
                if sound.lands() {
                    game.sounds
                        .play_after(if sound == Sound::Mortar { 0.9 } else { 0.35 }, Sound::Blast);
                }
            }
            let gone = |impact: &Impact| impact.state == State::Lost;
            if !own && impacts.iter().any(gone) {
                game.sounds.play_after(0.6, Sound::Lost);
            }
            for impact in impacts {
                let kind = &game.data.units[&game.battle.units[impact.unit].kind];
                tell(game, texts::impact(kind, impact, own, name.as_deref()));
            }
            if own {
                for unit in units {
                    if hidden.contains(&unit) && game.battle.units[unit].spotted {
                        let kind = &game.data.units[&game.battle.units[unit].kind];
                        tell(game, texts::spotted(kind));
                    }
                }
            }
        }
        Event::Moved {
            units,
            path,
            ambushed,
            mined,
        } => {
            if units
                .iter()
                .any(|unit| game.battle.sees(game.viewer, &game.battle.units[*unit]))
            {
                let drives = |unit: &usize| game.data.units[&game.battle.units[*unit].kind].is_vehicle();
                let sound = if units.iter().any(drives) {
                    Sound::Engine
                } else {
                    Sound::Steps
                };
                game.sounds.play(sound);
            }
            if ambushed {
                tell(game, texts::ambush(own));
            }
            let place = path.last().copied().unwrap_or(from);
            let mines = |work: &Work| work.hex == place && work.kind == Obstacle::Mines && work.spotted;
            let trap = !game.battle.works.iter().any(mines);
            carried.walk = Some((units, path));
            if !mined.is_empty() {
                game.sounds.play_after(0.6, Sound::Blast);
            }
            for impact in mined {
                if game.battle.sees(game.viewer, &game.battle.units[impact.unit]) {
                    let kind = &game.data.units[&game.battle.units[impact.unit].kind];
                    tell(game, texts::mined(kind, impact, (place, trap), own));
                }
            }
        }
        Event::Loaded { units, .. } => {
            if units
                .iter()
                .any(|unit| game.battle.sees(game.viewer, &game.battle.units[*unit]))
            {
                game.sounds.play(Sound::Steps);
            }
        }
        Event::Worked { unit, task, at, done } => {
            let blast = matches!(task, Task::Demolish | Task::Sabotage);
            let seen = game.battle.sees(game.viewer, &game.battle.units[unit]);
            if blast {
                game.sounds.play(Sound::Blast);
            } else if seen {
                game.sounds.play(Sound::Steps);
            }
            // Mines laid in secret stay a secret.
            if own || blast || seen && task != Task::Mines {
                tell(game, texts::worked(task, at, &done, own));
            }
            for impact in done.impacts {
                let hurt = &game.battle.units[impact.unit];
                if impact.losses > 0 && game.battle.sees(game.viewer, hurt) {
                    let kind = &game.data.units[&hurt.kind];
                    tell(game, texts::blasted(kind, impact, own));
                }
            }
        }
        Event::Cleared {
            unit,
            at,
            kind,
            success,
        } => {
            if own && success {
                game.sounds.play(Sound::Rally);
            }
            if game.battle.sees(game.viewer, &game.battle.units[unit]) {
                tell(game, texts::cleared(kind, at, success, own));
            }
        }
        Event::Rallied { unit, success } => {
            let kind = &game.data.units[&game.battle.units[unit].kind];
            if success && own {
                game.sounds.play(Sound::Rally);
            }
            let news = if success {
                texts::rallied(kind, own)
            } else {
                texts::still_broken(kind)
            };
            tell(game, news);
        }
        // The enemy keeps its calls to itself.
        Event::Called { support, at } => {
            if own {
                let aircraft = &game.battle.air[support].aircraft;
                let news = texts::called(&game.data.aircraft[aircraft], at);
                tell(game, news);
            }
        }
        Event::Lit { at } => tell(game, texts::lit(at, own)),
        Event::Hidden { units, unseen } => {
            for unit in units.into_iter().filter(|_| own) {
                let kind = &game.data.units[&game.battle.units[unit].kind];
                let news = texts::hidden(kind, unseen.contains(&unit));
                tell(game, news);
            }
        }
        // Nobody sees where a boat disappears.
        Event::Sunk { boat } if own => {
            let kind = &game.data.units[&game.battle.units[boat].kind];
            let news = texts::under_water(kind, true);
            tell(game, news);
        }
        Event::Raised { boat } if own => {
            let kind = &game.data.units[&game.battle.units[boat].kind];
            let news = texts::under_water(kind, false);
            tell(game, news);
        }
        Event::Turned { .. }
        | Event::Sunk { .. }
        | Event::Raised { .. }
        | Event::Regrouped { .. }
        | Event::PhaseBegan { .. }
        | Event::Over
        | Event::Pursued => {}
    }
    Some(carried)
}

/// Shows on the board what an order has changed.
fn show(carried: Carried, tracer: &mut Tracer, counters: &mut Query<&mut Counter>) {
    if carried.shot.is_some() {
        tracer.0 = carried.shot;
    }
    if let Some((units, path)) = carried.walk {
        for mut counter in counters {
            if units.contains(&counter.unit) {
                counter.way.extend(path.iter().skip(1));
            }
        }
    }
}

/// Carries out one order of the computer.
fn computer_step(game: &mut Game, order: Order) -> Carried {
    // Without an order that works, the phase ends: the battle always goes on.
    let carried = carry_out(game, order).unwrap_or_else(|| {
        end_phase(game);
        Carried::default()
    });
    next_decision(game);
    carried
}

/// Where to look before an order of the enemy: its attacks on the units of the player. Someone who
/// fires without being seen is not given away.
fn attack(game: &Game, order: &Order) -> Option<Goal> {
    let battle = &game.battle;
    let (units, at) = match order {
        Order::Fire { units, at } => (units, *at),
        Order::Move { units, to } if battle.clock.phase == Phase::Advance => (units, *to),
        _ => return None,
    };
    let own = battle.teams[game.viewer];
    let hurt =
        |unit: &BattleUnit| unit.hex == at && unit.state != State::Lost && battle.teams[unit.side] == own;
    let first = &battle.units[*units.first()?];
    if battle.teams[first.side] == own || !battle.units.iter().any(hurt) {
        return None;
    }
    let from = if battle.sees(game.viewer, first) {
        first.hex
    } else {
        at
    };
    Some(Goal::Between(from, at))
}

/// What the computer, or a player from outside, has decided.
#[derive(Debug)]
pub struct Thought {
    /// The orders, the first one to carry out first.
    orders: VecDeque<Order>,
    /// Why the player from outside did not decide.
    silence: Option<Silence>,
}

/// Decides apart from the window. A player from outside who fails is replaced for this once.
fn think(game: &Game) -> JoinHandle<Thought> {
    let (battle, data, level) = (game.battle.clone(), game.data.clone(), game.level);
    let outside = game.outside.clone().map(|player| (player, game.scenario.clone()));
    thread::spawn(move || {
        let asked = outside.map(|(player, scenario)| player.orders(&data, &scenario, &battle));
        let (orders, silence) = match asked {
            Some(Ok(orders)) => (orders, None),
            other => {
                let order = battle.decide_with(&data, level, THINKING);
                (vec![order], other.and_then(Result::err))
            }
        };
        Thought {
            orders: orders.into(),
            silence,
        }
    })
}

/// The next order still promised in the same phase, if the rules still allow it.
fn promised(game: &mut Game) -> Option<Order> {
    let (clock, mut orders) = game.promised.take()?;
    if clock != game.battle.clock {
        return None;
    }
    while let Some(order) = orders.pop_front() {
        if game.battle.clone().apply(&game.data, order.clone()).is_ok() {
            game.promised = Some((clock, orders));
            return Some(order);
        }
    }
    None
}

/// Takes in what has been decided. Someone who does not answer at all is not asked again.
fn hear(game: &mut Game, thought: thread::Result<Thought>) -> Order {
    // Should the thought fail, the phase ends.
    let Ok(mut thought) = thought else {
        return Order::EndPhase;
    };
    if let Some(silence) = thought.silence {
        let gone = matches!(silence, Silence::Unreachable(_) | Silence::Absent(_));
        tell(game, texts::silence(&silence, gone));
        if gone {
            game.outside = None;
        }
    }
    let first = thought.orders.pop_front();
    game.promised = Some((game.battle.clock, thought.orders));
    first.unwrap_or(Order::EndPhase)
}

/// Where the computer is with its next order.
#[derive(Debug, Default)]
pub enum Plan {
    #[default]
    Nothing,
    /// It thinks apart, so that the window never freezes.
    Thinking(JoinHandle<Thought>),
    Ready(Order),
    /// The camera is on its way to an attack.
    Shown(Order),
}

/// Lets the computer play, slowly enough to be followed.
pub fn play_computer(
    mut game: ResMut<Game>,
    time: Res<Time>,
    (mut waited, mut plan, mut number): (Local<f32>, Local<Plan>, Local<u32>),
    mut tracer: ResMut<Tracer>,
    (mut counters, flying): (Query<&mut Counter>, Query<(), sky::Busy>),
    (mut pointed, opened): (ResMut<Pointed>, Res<Opened>),
    camera: Single<(&Transform, &Projection), With<Camera2d>>,
) {
    if *number != game.number {
        // What was thought for another battle is worth nothing here.
        *number = game.number;
        *plan = Plan::Nothing;
        game.promised = None;
    }
    // The player reads what the battle is about: nothing must happen behind the page.
    let reading = opened.page == Some(Page::Mission);
    if player_acts(&game) || game.battle.is_over() || reading {
        *waited = 0.0;
        return;
    }
    // The aircraft are worth a look: the computer waits for them.
    if !flying.is_empty() || !game.raids.is_empty() {
        return;
    }
    if counters.iter().all(|counter| counter.way.is_empty()) {
        *waited += time.delta_secs();
    }
    *plan = match std::mem::take(&mut *plan) {
        Plan::Nothing => match promised(&mut game) {
            Some(order) => Plan::Ready(order),
            None => Plan::Thinking(think(&game)),
        },
        Plan::Thinking(thought) if thought.is_finished() => Plan::Ready(hear(&mut game, thought.join())),
        Plan::Ready(order) if *waited >= COMPUTER_PACE && attack(&game, &order).is_some() => {
            if let Some(goal) = attack(&game, &order) {
                view::follow(&mut pointed, goal, &opened, *camera);
            }
            Plan::Shown(order)
        }
        Plan::Shown(order) if pointed.focus.is_some() => Plan::Shown(order),
        // Nothing to look at: no need to wait.
        Plan::Ready(order) | Plan::Shown(order) if order == Order::EndPhase || *waited >= COMPUTER_PACE => {
            if order != Order::EndPhase {
                *waited = 0.0;
            }
            let carried = computer_step(&mut game, order);
            show(carried, &mut tracer, &mut counters);
            Plan::Nothing
        }
        unchanged => unchanged,
    };
}

/// The order that the button under the chosen units gives: join them, or part them.
pub fn regroup(game: &Game, selection: &Selection) -> Option<Order> {
    let units = selection.units.clone();
    let first = *units.first()?;
    if game.battle.clock.phase != Phase::Movement {
        None
    } else if units.len() > 1 && game.battle.group(first).len() == units.len() {
        Some(Order::Split { unit: first })
    } else {
        let joins = game.battle.can_join(&game.data, &units).is_ok();
        joins.then_some(Order::Join { units })
    }
}

/// The order that turns the chosen vehicle by a sixth, to the right or to the left.
pub fn pivot(game: &Game, selection: &Selection, right: bool) -> Option<Order> {
    let [unit] = selection.units[..] else {
        return None;
    };
    // Sides are numbered clockwise.
    let facing = (game.battle.units[unit].facing + if right { 1 } else { 5 }) % 6;
    let allowed = game.battle.can_turn(&game.data, unit, facing).is_ok();
    allowed.then_some(Order::Turn { unit, facing })
}

/// Turns the chosen vehicle, which stays chosen.
pub fn turn(game: &mut Game, selection: &mut Selection, right: bool) {
    if let Some(order) = pivot(game, selection, right) {
        carry_out(game, order);
        let (pile, units) = (selection.pile.clone(), selection.units.clone());
        selection.choose(game, pile, units);
    }
}

/// Turns clicks and keys into orders.
pub fn act(
    mut game: ResMut<Game>,
    pointed: Res<Pointed>,
    (buttons, keys): (Res<ButtonInput<MouseButton>>, Res<ButtonInput<KeyCode>>),
    mut end_asked: ResMut<EndAsked>,
    mut selection: ResMut<Selection>,
    mut tracer: ResMut<Tracer>,
    mut counters: Query<&mut Counter>,
) {
    let button = end_asked.0;
    if button {
        end_asked.0 = false;
    }
    if !player_acts(&game) {
        *selection = Selection::default();
        return;
    }
    if (button || keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])) && !game.battle.is_over() {
        let game = &mut *game;
        game.news.clear();
        end_phase(game);
        next_decision(game);
        *selection = Selection::default();
        return;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        selection.call(&game);
        return;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        selection.light(&game);
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        *selection = Selection::default();
        return;
    }
    if keys.just_pressed(KeyCode::Tab) {
        let pile = next_pile(&game, &selection);
        selection.choose(&game, pile.clone(), pile);
        return;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        hide(&mut game, &mut selection);
        return;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        dive(&mut game, &mut selection);
        return;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        load(&mut game, &mut selection);
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        turn(&mut game, &mut selection, true);
        return;
    }
    for (rank, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .enumerate()
    {
        if keys.just_pressed(key) {
            selection.toggle(&game, rank);
        }
    }
    let Some(hex) = pointed
        .hovered
        .filter(|_| buttons.just_pressed(MouseButton::Left))
    else {
        return;
    };
    if selection.flare {
        if game.battle.can_light(&game.data, hex).is_ok() {
            game.news.clear();
            carry_out(&mut game, Order::Flare { at: hex });
            // What it shows may give something to do; otherwise the phase goes on.
            next_decision(&mut game);
            *selection = Selection::default();
        }
        return;
    }
    if let Some(support) = selection.support {
        if game.battle.can_call(&game.data, support, hex).is_ok() {
            game.news.clear();
            carry_out(&mut game, Order::Strike { support, at: hex });
            *selection = Selection::default();
        }
        return;
    }
    if let Some(task) = selection.task {
        if let Some((unit, _)) = worker(&game, &selection, task, hex) {
            game.news.clear();
            carry_out(&mut game, Order::Work { unit, task, at: hex });
            *selection = Selection::default();
        }
        return;
    }
    if selection.targets.contains_key(&hex) {
        let units = selection.targets[&hex].0.clone();
        game.news.clear();
        if let Some(carried) = carry_out(&mut game, Order::Fire { units, at: hex }) {
            show(carried, &mut tracer, &mut counters);
        }
        // Those with shots left stay chosen.
        let pile = selection.units.iter().copied();
        let pile: Vec<usize> = pile.filter(|unit| can_act(&game, *unit)).collect();
        if pile.is_empty() {
            *selection = Selection::default();
        } else {
            selection.choose(&game, pile.clone(), pile);
        }
        return;
    }
    if selection.reach.cost(hex).is_some() {
        let order = Order::Move {
            units: selection.units.clone(),
            to: hex,
        };
        let game = &mut *game;
        game.news.clear();
        let units = selection.units.clone();
        if let Some(carried) = carry_out(game, order) {
            show(carried, &mut tracer, &mut counters);
            // Still chosen: the units can go on if they have points left.
            selection.choose(game, units.clone(), units.clone());
            if !units.iter().any(|unit| can_act(game, *unit)) {
                *selection = Selection::default();
            }
        }
        return;
    }
    let pile = ready(&game).remove(&hex).unwrap_or_default();
    if game.battle.clock.phase == Phase::Rally {
        if let Some(unit) = rallying(&selection, &pile) {
            let game = &mut *game;
            game.news.clear();
            carry_out(game, Order::Rally { unit });
            next_decision(game);
            *selection = Selection::default();
        }
        return;
    }
    // Another click on the same pile takes one unit less, down to none.
    let units: Vec<usize> = if pile == selection.pile {
        let first = selection
            .units
            .first()
            .map_or_else(Vec::new, |unit| game.battle.group(*unit));
        let kept = selection.units.iter().copied();
        kept.filter(|unit| !first.contains(unit)).collect()
    } else {
        pile.clone()
    };
    if units.is_empty() {
        *selection = Selection::default();
        return;
    }
    selection.choose(&game, pile, units);
}

/// Outlines the area within reach and lights it up, or outlines each target.
pub fn show_reach(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    selection: Res<Selection>,
    shown: Query<Entity, With<Within>>,
) {
    for entity in &shown {
        commands.entity(entity).despawn();
    }
    let mut sides = border(selection.reach.crossed(), |hex| selection.reach.crosses(hex));
    if selection.reach.stops().is_empty() {
        sides.clear();
    }
    let targets = selection.targets.keys().chain(&selection.marks);
    sides.extend(border(targets.copied(), |_| false));
    let shape = meshes.add(RegularPolygon::new(RADIUS - 0.5, 6));
    let light = materials.add(Color::srgba(1.0, 0.95, 0.6, 0.05));
    let danger = materials.add(FORBIDDEN.with_alpha(0.28));
    let assaults = border(selection.assaults.keys().copied(), |_| false);
    for hex in selection.reach.stops() {
        commands.spawn((
            Mesh2d(shape.clone()),
            MeshMaterial2d(if selection.assaults.contains_key(hex) {
                danger.clone()
            } else {
                light.clone()
            }),
            Transform::from_translation(centre(*hex).extend(4.0))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_6)),
            Within,
        ));
    }
    for (sides, width, color, z) in [
        (&sides, 6.0, SHADE, 6.0),
        (&sides, 3.2, CHOSEN, 6.1),
        (&assaults, 5.0, FORBIDDEN, 6.2),
    ] {
        let line = meshes.add(Rectangle::new(RADIUS + width / 2.0, width));
        let material = materials.add(color);
        for (middle, along) in sides {
            commands.spawn((
                Mesh2d(line.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_translation(middle.extend(z)).with_rotation(Quat::from_rotation_z(*along)),
                Within,
            ));
        }
    }
}

/// The sides between some hexagons and those that are not `inside`: middle and direction.
fn border(hexes: impl Iterator<Item = Hex>, inside: impl Fn(Hex) -> bool) -> Vec<(Vec2, f32)> {
    let inside = &inside;
    hexes
        .flat_map(|hex| {
            hex.neighbours()
                .filter(move |other| !inside(*other))
                .map(move |other| {
                    let across = centre(other) - centre(hex);
                    (centre(hex) + across / 2.0, across.perp().to_angle())
                })
        })
        .collect()
}

/// Under the cursor: the way and its cost, or the shot and its best chance, or a red cross.
pub fn preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    (game, selection, pointed, fonts): (Res<Game>, Res<Selection>, Res<Pointed>, Res<Fonts>),
    shown: Query<Entity, With<Preview>>,
) {
    if !selection.is_changed() && !pointed.is_changed() {
        return;
    }
    for entity in &shown {
        commands.entity(entity).despawn();
    }
    let Some(hex) = pointed.hovered else {
        return;
    };
    let reach = &selection.reach;
    // The hexagon of the pile itself is neither possible nor forbidden.
    let own = selection.units.first().map(|unit| game.battle.units[*unit].hex);
    // An aircraft comes from outside the map, and a flare from anywhere.
    let away = selection.support.is_some() || selection.flare;
    let Some(own) = own.or(away.then_some(hex)) else {
        return;
    };
    let firing = !texts::on_foot(game.battle.clock.phase);
    // When firing, only the hexagons with enemies matter.
    if !away
        && (hex == own
            || firing && game.battle.aim(&game.data, &selection.units, hex) == Err(Refusal::NoTarget))
    {
        return;
    }
    let target = selection.targets.get(&hex);
    let mut draw = |mesh: Mesh, color: Color, place: Transform| {
        commands.spawn((
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(materials.add(color)),
            place,
            Preview,
        ));
    };
    let end = centre(hex);
    let bombs = selection.support.map(|support| {
        let allowed = game.battle.can_call(&game.data, support, hex).is_ok();
        let threats = game.battle.under_bombs(&game.data, support, hex, game.viewer);
        let best = threats.iter().map(|threat| threat.chance).max();
        allowed.then(|| best.map_or_else(|| "?".into(), |best| format!("{best}%")))
    });
    let flare = selection.flare.then(|| {
        let allowed = game.battle.can_light(&game.data, hex).is_ok();
        allowed.then(|| "*".to_owned())
    });
    let work = selection
        .task
        .map(|task| worker(&game, &selection, task, hex).map(|(_, chance)| format!("{chance}%")));
    let label = bombs.or(flare).or(work).unwrap_or_else(|| {
        target.map_or_else(
            || {
                let enemies = game.battle.seen_at(game.viewer, hex);
                let assault = enemies.into_iter().any(|unit| unit.side != game.viewer);
                reach
                    .cost(hex)
                    .map(|cost| if assault { "!".into() } else { cost.to_string() })
            },
            |(_, shot)| {
                shot.iter()
                    .map(|threat| threat.chance)
                    .max()
                    .map(|best| format!("{best}%"))
            },
        )
    });
    if let (Some(support), Some(_)) = (selection.support, &label) {
        // Every hexagon that the bombs would hit.
        for hex in game.battle.run(&game.data, support, hex) {
            draw(
                RegularPolygon::new(RADIUS - 0.5, 6).into(),
                FORBIDDEN.with_alpha(0.35),
                Transform::from_translation(centre(hex).extend(6.2))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_6)),
            );
        }
    }
    if selection.flare && label.is_some() {
        // All that it would light up.
        for (hex, _) in game
            .map()
            .hexes()
            .filter(|(other, _)| other.distance(hex) <= FLARE_LIGHT)
        {
            draw(
                RegularPolygon::new(RADIUS - 0.5, 6).into(),
                night::FLAME.with_alpha(0.35),
                Transform::from_translation(centre(hex).extend(6.2))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_6)),
            );
        }
    }
    let Some(label) = label else {
        let flat = Quat::from_rotation_z(std::f32::consts::FRAC_PI_6);
        draw(
            RegularPolygon::new(RADIUS - 0.5, 6).into(),
            FORBIDDEN.with_alpha(0.3),
            Transform::from_translation(end.extend(6.2)).with_rotation(flat),
        );
        for turn in [1.0, -1.0] {
            let turn = Quat::from_rotation_z(turn * std::f32::consts::FRAC_PI_4);
            draw(
                Rectangle::new(38.0, 6.0).into(),
                FORBIDDEN,
                Transform::from_translation(end.extend(24.0)).with_rotation(turn),
            );
        }
        return;
    };
    let way = if target.is_some() || away {
        vec![own, hex]
    } else {
        reach.path(hex)
    };
    let line = if target.is_some() { CHOSEN } else { Color::WHITE };
    for pair in way.windows(2) {
        let (from, to) = (centre(pair[0]), centre(pair[1]));
        for (width, color, z) in [(8.0, SHADE, 6.3), (4.5, line, 6.4)] {
            draw(
                Capsule2d::new(width / 2.0, from.distance(to)).into(),
                color,
                Transform::from_translation(from.midpoint(to).extend(z)).with_rotation(
                    Quat::from_rotation_z((to - from).to_angle() + std::f32::consts::FRAC_PI_2),
                ),
            );
        }
    }
    // Chances need more room than costs.
    let size = if target.is_some() || away || selection.task.is_some() {
        1.35
    } else {
        1.0
    };
    draw(
        Circle::new(14.0 * size).into(),
        Color::WHITE,
        Transform::from_translation(end.extend(24.0)),
    );
    draw(
        Circle::new(12.0 * size).into(),
        POSSIBLE,
        Transform::from_translation(end.extend(24.1)),
    );
    commands.spawn((
        board::text(label, &fonts.bold, 15.0, Color::WHITE, end.extend(24.2)),
        Preview,
    ));
}

/// Brings the counters to their place, one hexagon after the other.
pub fn march(
    game: Res<Game>,
    selection: Res<Selection>,
    time: Res<Time>,
    mut counters: Query<(&mut Counter, &mut Transform)>,
) {
    for (mut counter, mut place) in &mut counters {
        let units = &game.battle.units;
        let hex = units[counter.unit].hex;
        let level = units[..counter.unit]
            .iter()
            .enumerate()
            .filter(|(number, unit)| {
                unit.hex == hex
                    && unit.state != State::Lost
                    && unit.aboard.is_none()
                    && game.battle.leads(*number)
            })
            .count() as f32;
        let rest = centre(hex) + PILE_STEP * level;
        let Some(next) = counter.way.front().copied() else {
            let lift = if selection.units.contains(&counter.unit) {
                5.0
            } else {
                0.0
            };
            let to = rest.extend(10.0 + level + lift);
            if place.translation != to {
                place.translation = to;
            }
            continue;
        };
        let to = if counter.way.len() == 1 {
            rest
        } else {
            centre(next)
        };
        let at = place
            .translation
            .truncate()
            .move_towards(to, SPEED * time.delta_secs());
        place.translation = at.extend(22.0 + level);
        if at.distance(to) < 0.5 {
            counter.way.pop_front();
        }
    }
}

/// Greys the counters that have finished, marks the piles that can still act or must rally,
/// and removes the lost units.
pub fn show_ready(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    (game, fonts): (Res<Game>, Res<Fonts>),
    shown: Query<Entity, With<Ready>>,
    mut counters: Query<(Entity, &Counter, &mut Sprite, &mut Visibility)>,
) {
    for entity in &shown {
        commands.entity(entity).despawn();
    }
    // The computer's own choices stay secret.
    let playing = player_acts(&game) && !game.battle.is_over() && game.editing.is_none();
    let piles = if playing { ready(&game) } else { BTreeMap::new() };
    let assailants = if playing {
        assailants(&game)
    } else {
        BTreeMap::new()
    };
    let mut broken: BTreeMap<Hex, usize> = BTreeMap::new();
    let mut hidden: BTreeMap<Hex, (usize, usize, usize, usize)> = BTreeMap::new();
    for (entity, counter, mut sprite, mut visibility) in &mut counters {
        let unit = &game.battle.units[counter.unit];
        // A single counter stands for a group.
        let shown = unit.aboard.is_none() && game.battle.leads(counter.unit);
        *visibility = if shown && game.battle.sees(game.viewer, unit) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if unit.side == game.viewer && unit.state != State::Lost {
            let (count, all, joined, aboard) = hidden.entry(unit.hex).or_default();
            *aboard += usize::from(unit.aboard.is_some());
            *count += usize::from(!unit.spotted);
            *all += 1;
            *joined += usize::from(unit.group.is_some());
        }
        match unit.state {
            State::Good => {}
            State::Broken if !game.battle.sees(game.viewer, unit) => continue,
            State::Broken => {
                *broken.entry(unit.hex).or_default() += 1;
                sprite.color = BROKEN;
                continue;
            }
            State::Lost => {
                commands.entity(entity).despawn();
                continue;
            }
        }
        let done = playing
            && unit.side == game.battle.clock.acting
            && !piles
                .get(&unit.hex)
                .is_some_and(|pile| pile.contains(&counter.unit));
        // Units that the enemy has not found are pale.
        let alpha = if unit.spotted { 1.0 } else { 0.62 };
        sprite.color = if done { DONE } else { Color::WHITE }.with_alpha(alpha);
    }
    let narrow = meshes.add(Rectangle::new(44.0, 12.0));
    let wide = meshes.add(Rectangle::new(66.0, 12.0));
    let dark = materials.add(Color::srgb_u8(0x26, 0x33, 0x22));
    for (hex, (count, all, joined, aboard)) in hidden {
        let Some(label) = texts::label(count, all, joined, aboard) else {
            continue;
        };
        let band = if joined > 0 || aboard > 0 && count > 0 {
            &wide
        } else {
            &narrow
        };
        let at = centre(hex) + Vec2::new(0.0, -31.0);
        commands.spawn((
            Mesh2d(band.clone()),
            MeshMaterial2d(dark.clone()),
            Transform::from_translation(at.extend(20.0)),
            Ready,
        ));
        commands.spawn((
            board::text(label, &fonts.bold, 9.5, Color::WHITE, at.extend(20.1)),
            Ready,
        ));
    }
    // Where the player has sent an aircraft: a red ring and a cross.
    let sent = game
        .battle
        .air
        .iter()
        .enumerate()
        .filter(|(_, support)| support.side == game.viewer && !support.gone);
    let ring = meshes.add(Annulus::new(25.0, 29.0));
    let bar = meshes.add(Rectangle::new(14.0, 4.0));
    let red = materials.add(FORBIDDEN);
    let runs = sent.filter_map(|(number, support)| Some(game.battle.run(&game.data, number, support.sent?)));
    for at in runs.flatten().map(centre) {
        commands.spawn((
            Mesh2d(ring.clone()),
            MeshMaterial2d(red.clone()),
            Transform::from_translation(at.extend(23.0)),
            Ready,
        ));
        for quarter in 0..4u8 {
            let turn = std::f32::consts::FRAC_PI_2 * f32::from(quarter);
            commands.spawn((
                Mesh2d(bar.clone()),
                MeshMaterial2d(red.clone()),
                Transform::from_translation((at + Vec2::from_angle(turn) * 27.0).extend(23.0))
                    .with_rotation(Quat::from_rotation_z(turn)),
                Ready,
            ));
        }
    }
    let edge = meshes.add(Circle::new(8.5));
    let disc = meshes.add(Circle::new(7.0));
    let white = materials.add(Color::WHITE);
    let mut mark = |at: Vec2, color: Color, text: String| {
        let color = materials.add(color);
        for (mesh, material, z) in [(&edge, &white, 21.0), (&disc, &color, 21.1)] {
            commands.spawn((
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_translation(at.extend(z)),
                Ready,
            ));
        }
        commands.spawn((
            board::text(text, &fonts.bold, 10.0, Color::WHITE, at.extend(21.2)),
            Ready,
        ));
    };
    // Below the counters: the flag of an objective is above.
    for (hex, pile) in piles {
        let able = assailants.get(&hex);
        mark(
            centre(hex) + Vec2::new(29.0, -27.0),
            if able.is_some() { ASSAILANT } else { POSSIBLE },
            able.unwrap_or(&pile.len()).to_string(),
        );
    }
    for (hex, units) in broken {
        mark(
            centre(hex) + Vec2::new(-27.0, -27.0),
            FORBIDDEN,
            units.to_string(),
        );
    }
}

/// Outlines the chosen counters.
pub fn outline_chosen(
    game: Res<Game>,
    selection: Res<Selection>,
    counters: Query<(&Counter, &Transform)>,
    mut gizmos: Gizmos,
) {
    for (_, place) in counters
        .iter()
        .filter(|(counter, _)| selection.units.contains(&counter.unit) && game.battle.leads(counter.unit))
    {
        for margin in [1.0, 2.0, 3.0] {
            gizmos.rect_2d(place.translation.truncate(), Vec2::splat(CARD + margin), CHOSEN);
        }
    }
}

/// Frames who fires in yellow, and who is fired at in red.
pub fn frame_shot(tracer: Res<Tracer>, counters: Query<(&Counter, &Transform)>, mut gizmos: Gizmos) {
    for (counter, place) in &counters {
        let Some(color) = tracer.frame(counter.unit) else {
            continue;
        };
        for margin in [1.0, 2.0, 3.0, 4.0, 5.0] {
            gizmos.rect_2d(place.translation.truncate(), Vec2::splat(CARD + margin), color);
        }
    }
}

/// How high a shell goes, for a length of its way on the board.
const LOB: f32 = 0.35;

/// Draws the last shot, fading away: straight, or in a curve over what stands in the way.
pub fn flash(
    (game, relief): (Res<Game>, Res<Relief>),
    mut tracer: ResMut<Tracer>,
    time: Res<Time>,
    mut gizmos: Gizmos,
) {
    let Some(shot) = tracer.0.as_mut() else {
        return;
    };
    let left = shot.left;
    let (from, to) = (centre(shot.from), centre(shot.to));
    // At the height of the barrels, for the view in relief.
    let above = |at: Vec2| at.extend(height(game.map(), at) + 16.0);
    let across = (to - from).perp().normalize_or_zero();
    for shift in [-5.0, 0.0, 5.0] {
        let shift = (across * shift).extend(0.0);
        let (from, to) = (above(from) + shift, above(to) + shift);
        let color = CHOSEN.with_alpha(left / FLASH);
        if shot.lobbed {
            // Seen from above, the curve leans towards the top of the map.
            let up = if relief.on(&game) { Vec3::Z } else { Vec3::Y };
            let top = up * (LOB * from.distance(to));
            let along = |step: u8| {
                let part = f32::from(step) / 24.0;
                from.lerp(to, part) + top * (4.0 * part * (1.0 - part))
            };
            gizmos.linestrip((0..=24).map(along), color);
        } else {
            gizmos.line(from, to, color);
        }
    }
    gizmos.circle(
        Isometry3d::from_translation(above(to)),
        RADIUS * (1.0 - left / FLASH),
        FORBIDDEN.with_alpha(left / FLASH),
    );
    // Who has just been destroyed is gone with its frame: the place is still shown.
    let gone = |unit: &usize| {
        let unit = game.battle.units.get(*unit);
        unit.is_none_or(|unit| unit.state == State::Lost)
    };
    if shot.targets.iter().any(gone) {
        for margin in [1.0, 2.0, 3.0, 4.0, 5.0] {
            let color = FORBIDDEN.with_alpha((3.0 * left / FLASH).min(1.0));
            gizmos.rect(
                Isometry3d::from_translation(above(to)),
                Vec2::splat(CARD + margin),
                color,
            );
        }
    }
    shot.left -= time.delta_secs();
    if shot.left <= 0.0 {
        tracer.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::computer::Level;
    use lisiere_rules::data::GameData;
    use lisiere_rules::fire::Dice;
    use lisiere_rules::map::parse_position;
    use std::collections::BTreeSet;
    use std::path::Path;
    use std::time::Duration;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The game without any window, at the first movement.
    fn app() -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data, scenario, battle);
        while game.battle.clock.phase != Phase::Movement {
            end_phase(&mut game);
        }
        let mut app = App::new();
        for unit in 0..game.battle.units.len() {
            app.world_mut().spawn(Counter {
                unit,
                way: VecDeque::new(),
            });
        }
        app.insert_resource(game)
            .init_resource::<Pointed>()
            .init_resource::<Selection>()
            .init_resource::<EndAsked>()
            .init_resource::<Tracer>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, act);
        app
    }

    fn click(app: &mut App, position: &str) -> Vec<usize> {
        app.world_mut().resource_mut::<Pointed>().hovered = Some(at(position));
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.reset_all();
        buttons.press(MouseButton::Left);
        app.update();
        app.world().resource::<Selection>().units.clone()
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    }

    #[test]
    fn clicking_a_pile_goes_through_its_units() {
        let mut app = app();
        assert_eq!(click(&mut app, "B4"), [2, 3]);
        assert_eq!(click(&mut app, "B4"), [3], "the one on top");
        assert!(click(&mut app, "B4").is_empty(), "nothing is chosen any more");
        assert_eq!(click(&mut app, "B4"), [2, 3]);
        assert!(click(&mut app, "G5").is_empty(), "not our units");
        assert_eq!(click(&mut app, "C3"), [1]);
        press(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<Selection>().units.is_empty());
    }

    #[test]
    fn a_key_turns_the_chosen_vehicle() {
        let mut app = app();
        {
            let mut game = app.world_mut().resource_mut::<Game>();
            let mut tank = game.data.units[&game.battle.units[1].kind].clone();
            tank.armour = Some(lisiere_rules::data::Armour { front: 3, side: 1 });
            game.data.units.insert("tank".into(), tank);
            game.battle.units[1].kind = "tank".into();
            game.battle.units[1].facing = 5;
        }
        click(&mut app, "C3");
        press(&mut app, KeyCode::KeyR);
        assert_eq!(app.world().resource::<Game>().battle.units[1].facing, 0);
        assert_eq!(app.world().resource::<Selection>().units, [1], "still chosen");
        // Men do not turn.
        let game = app.world().resource::<Game>();
        let mut men = Selection::default();
        men.choose(game, vec![4], vec![4]);
        assert_eq!(pivot(game, &men, true), None);
    }

    #[test]
    fn a_truck_is_loaded_then_unloaded_with_a_key() {
        let mut app = app();
        {
            let mut game = app.world_mut().resource_mut::<Game>();
            let mut truck = game.data.units[&game.battle.units[1].kind].clone();
            truck.armour = Some(lisiere_rules::data::Armour { front: 0, side: 0 });
            truck.carries = 2;
            truck.movement = 12;
            game.data.units.insert("truck".into(), truck);
            game.battle.units[1].kind = "truck".into();
            game.battle.units[0].hex = at("C3");
        }
        assert_eq!(click(&mut app, "C3"), [0, 1]);
        press(&mut app, KeyCode::KeyE);
        assert_eq!(
            app.world().resource::<Selection>().units,
            [1],
            "the truck goes on"
        );
        assert_eq!(app.world().resource::<Game>().battle.units[0].aboard, Some(1));
        assert_eq!(click(&mut app, "F3"), [1]);
        press(&mut app, KeyCode::KeyE);
        let game = app.world().resource::<Game>();
        assert_eq!(
            (game.battle.units[0].aboard, game.battle.units[0].hex),
            (None, at("F3"))
        );
        assert!(!can_act(game, 0), "one ride, then nothing more");
        let men = Selection {
            units: vec![2],
            ..default()
        };
        assert_eq!(loading(game, &men), None);
    }

    #[test]
    fn engineers_clear_what_is_next_to_them() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        let mut engineers = game.data.units[&game.battle.units[1].kind].clone();
        engineers.engineer = true;
        game.data.units.insert("engineers".into(), engineers);
        game.battle.units[1].kind = "engineers".into();
        assert!(clearable(&game, 1).is_empty() && clearable(&game, 99).is_empty());
        game.battle.works.push(lisiere_rules::engineers::Work {
            kind: lisiere_rules::data::Obstacle::Wire,
            side: 1,
            hex: at("D3"),
            spotted: true,
        });
        assert_eq!(
            clearable(&game, 1)
                .iter()
                .map(|(hex, _)| *hex)
                .collect::<Vec<_>>(),
            [at("D3")]
        );
        let mut selection = Selection::default();
        clear(&mut game, &mut selection, 1, at("D3"));
        assert_eq!(game.news.len(), 1);
        assert!(clearable(&game, 1).is_empty(), "one attempt per turn");
    }

    #[test]
    fn a_task_is_chosen_then_placed_with_a_click() {
        let mut app = app();
        {
            let mut game = app.world_mut().resource_mut::<Game>();
            let mut engineers = game.data.units[&game.battle.units[1].kind].clone();
            engineers.engineer = true;
            game.data.units.insert("engineers".into(), engineers);
            game.battle.units[1].kind = "engineers".into();
            game.battle.units[1].charges = 1;
        }
        click(&mut app, "C3");
        app.world_mut()
            .resource_scope(|world, mut selection: Mut<Selection>| {
                let game = world.resource::<Game>();
                selection.plan(game, Task::Wire);
                assert_eq!(selection.marks.len(), 7);
                selection.plan(game, Task::Wire);
                assert_eq!((selection.task, selection.marks.len()), (None, 0), "given up");
                selection.plan(game, Task::Wire);
            });
        assert_eq!(click(&mut app, "J3"), [1], "too far: nothing happens");
        assert!(click(&mut app, "D3").is_empty());
        let game = app.world().resource::<Game>();
        assert_eq!(
            (game.battle.works[0].hex, game.battle.units[1].charges),
            (at("D3"), 0)
        );
        assert_eq!(game.news.len(), 1);
    }

    #[test]
    fn any_part_of_a_pile_can_move() {
        let mut app = app();
        // A third unit joins the two others.
        app.world_mut().resource_mut::<Game>().battle.units[0].hex = at("B4");
        assert_eq!(click(&mut app, "B4"), [0, 2, 3]);
        assert_eq!(click(&mut app, "B4"), [2, 3]);
        assert_eq!(click(&mut app, "B4"), [3]);
        let mut toggled = |key| {
            press(&mut app, key);
            app.world().resource::<Selection>().units.clone()
        };
        assert_eq!(toggled(KeyCode::Digit1), [0, 3]);
        assert_eq!(toggled(KeyCode::Digit3), [0]);
        click(&mut app, "C5");
        let game = app.world().resource::<Game>();
        let hexes: Vec<_> = game.battle.units.iter().map(|unit| unit.hex).collect();
        assert_eq!((hexes[0], hexes[2], hexes[3]), (at("C5"), at("B4"), at("B4")));
    }

    #[test]
    fn leaving_the_last_unit_chooses_nothing() {
        let mut app = app();
        click(&mut app, "B4");
        press(&mut app, KeyCode::Digit1);
        press(&mut app, KeyCode::Digit2);
        let selection = app.world().resource::<Selection>();
        assert!(selection.units.is_empty() && selection.pile.is_empty());
    }

    #[test]
    fn units_without_points_left_are_no_longer_ready() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        assert_eq!(ready(&game).values().map(Vec::len).sum::<usize>(), 6);
        assert!(!can_act(&game, 6), "not the side that acts");
        let spent = game.data.units[&game.battle.units[3].kind].movement;
        game.battle.units[3].spent = spent;
        assert_eq!(ready(&game)[&at("B4")], [2]);
        assert_eq!(click(&mut app, "B4"), [2]);
        app.world_mut().resource_mut::<Game>().battle.units[2].spent = spent;
        assert!(click(&mut app, "B4").is_empty());
    }

    #[test]
    fn tab_goes_round_the_units_that_can_move() {
        let mut app = app();
        let mut seen = Vec::new();
        for _ in 0..5 {
            press(&mut app, KeyCode::Tab);
            seen.extend(app.world().resource::<Selection>().units.clone());
        }
        seen.sort_unstable();
        assert_eq!(seen, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn the_outline_goes_around_the_area() {
        let app = app();
        let game = app.world().resource::<Game>();
        let reach = game.battle.reach(&game.data, &[1]).expect("reach");
        let border = border(reach.crossed(), |hex| reach.crosses(hex));
        // Each corner of a closed outline joins two sides, or four where areas touch.
        let mut corners: std::collections::HashMap<(i32, i32), u8> = std::collections::HashMap::new();
        for (middle, along) in &border {
            for end in [0.5, -0.5] {
                let corner = middle + Vec2::from_angle(*along) * RADIUS * end;
                *corners
                    .entry(((corner.x / 4.0).round() as i32, (corner.y / 4.0).round() as i32))
                    .or_default() += 1;
            }
        }
        assert!(border.len() > 6);
        assert!(corners.values().all(|sides| sides % 2 == 0), "{corners:?}");
    }

    #[test]
    fn a_second_click_moves_the_pile() {
        let mut app = app();
        click(&mut app, "B4");
        assert_eq!(click(&mut app, "C5"), [2, 3], "still chosen, to go on");
        let hexes: Vec<_> = app
            .world()
            .resource::<Game>()
            .battle
            .units
            .iter()
            .map(|unit| unit.hex)
            .collect();
        assert_eq!((hexes[2], hexes[3]), (at("C5"), at("C5")));
        let mut counters = app.world_mut().query::<&Counter>();
        let walking = counters
            .iter(app.world())
            .filter(|counter| !counter.way.is_empty())
            .count();
        assert_eq!(walking, 2);
    }

    #[test]
    fn a_pile_fires_with_the_units_in_range() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        // A squad and the machine gun, too far from G5 for the squad only.
        game.battle.units[0].hex = at("A6");
        game.battle.units[5].hex = at("A6");
        // Close enough for both.
        game.battle.units[9].hex = at("C6");
        while game.battle.clock.phase != Phase::AdvancingFire {
            end_phase(&mut game);
        }
        assert_eq!(click(&mut app, "A6"), [0, 5]);
        let selection = app.world().resource::<Selection>();
        assert_eq!(selection.targets[&at("G5")].0, [5]);
        assert_eq!(click(&mut app, "G5"), [0], "the squad can still fire");
        let game = app.world().resource::<Game>();
        assert_eq!((game.battle.units[5].shots, game.battle.units[0].shots), (1, 0));
        assert_eq!(game.news.len(), 2, "one line for each target");
        let tracer = app.world().resource::<Tracer>();
        assert_eq!(tracer.frame(5), Some(CHOSEN), "who fires");
        let shot = tracer.0.as_ref().expect("a shot");
        assert_eq!(shot.targets.len(), 2);
        assert!(
            shot.targets
                .iter()
                .all(|unit| tracer.frame(*unit) == Some(FORBIDDEN))
        );
        assert_eq!(tracer.frame(0), None, "the others are not concerned");
        assert!(!shot.lobbed);
    }

    #[test]
    fn the_player_learns_what_the_computer_does() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        game.battle.dice = Dice::new(4);
        // In the open, in front of the house.
        game.battle.units[1].hex = at("F5");
        end_phase(&mut game);
        next_decision(&mut game);
        assert!(!player_acts(&game), "defensive fire");
        let order = game.battle.decide(&game.data, game.level);
        let carried = computer_step(&mut game, order);
        assert!(carried.shot.is_some());
        assert!(game.news[0].what.contains("ennemi"), "{:?}", game.news);
    }

    #[test]
    fn reinforcements_are_announced() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        let mut scenario = game.scenario.clone();
        scenario.sides[0].units[1].turn = 2;
        scenario.sides[1].units[1].turn = 2;
        game.battle = Battle::new(&game.data, &scenario, 1);
        let mut told = Vec::new();
        while !game.battle.arrivals.is_empty() {
            end_phase(&mut game);
            let news = std::mem::take(&mut game.news);
            told.extend(news.into_iter().map(|news| (news.what, news.tone)));
        }
        assert!(told.contains(&("Renforts".into(), Tone::Good)), "{told:?}");
        // The German scouts of the test data do not hide.
        assert!(told.contains(&("Renforts ennemis".into(), Tone::Bad)), "{told:?}");
    }

    #[test]
    fn the_computer_thinks_apart_then_plays() {
        let mut app = app();
        app.init_resource::<Time>()
            .init_resource::<Pointed>()
            .init_resource::<Opened>()
            .add_systems(Update, (play_computer, view::focus).chain());
        app.world_mut().spawn(Window::default());
        app.world_mut().spawn(Camera2d);
        let mut game = app.world_mut().resource_mut::<Game>();
        game.level = Level::Easy;
        while player_acts(&game) {
            end_phase(&mut game);
        }
        let before = game.battle.orders.len();
        for _ in 0..500 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(100));
            app.update();
            let game = app.world().resource::<Game>();
            if player_acts(game) {
                assert!(game.battle.orders.len() > before);
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("the computer never gives the turn back");
    }

    #[test]
    fn a_player_from_outside_gives_several_orders_at_once() {
        let mut app = app();
        let game = &mut *app.world_mut().resource_mut::<Game>();
        let clock = game.battle.clock;
        let impossible = Order::Rally { unit: usize::MAX };
        let thought = Thought {
            orders: [Order::EndPhase, impossible, Order::EndPhase].into(),
            silence: None,
        };
        assert_eq!(hear(game, Ok(thought)), Order::EndPhase);
        assert_eq!(
            promised(game),
            Some(Order::EndPhase),
            "the impossible one is skipped"
        );
        assert_eq!(promised(game), None);
        game.promised = Some((clock, [Order::EndPhase].into()));
        end_phase(game);
        assert_eq!(promised(game), None, "too late: another phase has begun");
    }

    #[test]
    fn the_computer_replaces_a_silent_player() {
        let mut app = app();
        let game = &mut *app.world_mut().resource_mut::<Game>();
        let player = lisiere_outside::ask::Player::at(None, Some("small".into()));
        game.outside = Some(player);
        let silent = |silence| Thought {
            orders: [Order::EndPhase].into(),
            silence: Some(silence),
        };
        hear(game, Ok(silent(Silence::Unclear("what?".into()))));
        assert!(game.outside.is_some(), "it may do better next time");
        hear(game, Ok(silent(Silence::Unreachable("nobody".into()))));
        assert!(game.outside.is_none());
        assert_eq!(game.news.len(), 2);
    }

    #[test]
    fn only_attacks_on_the_player_are_shown() {
        let mut app = app();
        let game = &mut *app.world_mut().resource_mut::<Game>();
        while player_acts(game) || game.battle.clock.phase != Phase::PrepFire {
            end_phase(game);
        }
        let of = |game: &Game, side| {
            let mut units = (0..).zip(&game.battle.units);
            units.find(|(_, unit)| unit.side == side).expect("a unit").0
        };
        let (own, enemy) = (of(game, game.viewer), of(game, 1 - game.viewer));
        let (at, from) = (game.battle.units[own].hex, game.battle.units[enemy].hex);
        let fire = |units: Vec<usize>, at| Order::Fire { units, at };
        game.battle.units[enemy].spotted = true;
        let shown = attack(game, &fire(vec![enemy], at));
        let both = Goal::Between(from, at);
        assert!(shown == Some(both) || shown == Some(Goal::at(at)), "{shown:?}");
        assert_eq!(
            attack(game, &fire(vec![enemy], from)),
            None,
            "nobody of ours there"
        );
        assert_eq!(attack(game, &fire(vec![own], at)), None, "not an enemy");
        game.battle.units[enemy].spotted = false;
        if !game.battle.sees(game.viewer, &game.battle.units[enemy]) {
            assert_eq!(
                attack(game, &fire(vec![enemy], at)),
                Some(Goal::at(at)),
                "a secret"
            );
        }
        assert_eq!(attack(game, &Order::EndPhase), None);
    }

    #[test]
    fn those_who_can_assault_are_shown_with_their_chance() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        let game = &mut *game;
        while game.battle.clock.phase != Phase::Movement {
            end_phase(game);
        }
        assert!(assailants(game).is_empty(), "nobody assaults while moving");
        let own = game.battle.teams[game.player];
        game.battle.clock.phase = Phase::Advance;
        let units = &game.battle.units;
        let enemy = (0..units.len()).find(|unit| game.battle.teams[units[*unit].side] != own);
        let enemy = enemy.expect("an enemy");
        let friend = (0..units.len()).find(|unit| units[*unit].side == game.player && can_act(game, *unit));
        let friend = friend.expect("a friend");
        let to = units[enemy].hex;
        let from = to
            .neighbours()
            .find(|hex| units.iter().all(|unit| unit.hex != *hex));
        let from = from.expect("room next door");
        game.battle.units[friend].hex = from;
        game.battle.units[enemy].spotted = true;
        assert_eq!(assailants(game).get(&from), Some(&1));

        let mut selection = Selection::default();
        selection.choose(game, vec![friend], vec![friend]);
        assert!(selection.assaults.get(&to).is_some_and(|chance| *chance <= 100));
        assault(game, &mut selection, to);
        assert_eq!(game.battle.units[friend].hex, to);
        assert_eq!(game.battle.assaulted(), [to]);
        assert!(selection.units.is_empty() && assailants(game).is_empty());
    }

    #[test]
    fn a_key_hides_the_chosen_scouts() {
        let mut app = app();
        let mut scout = 0;
        app.world_mut().resource_scope(|world, mut game: Mut<Game>| {
            while game.battle.clock.phase != Phase::Movement {
                end_phase(&mut game);
            }
            let mut units = 0..game.battle.units.len();
            let able = |unit: &usize| game.battle.can_lie_low(&game.data, &[*unit]).is_ok();
            scout = units.find(able).expect("someone who can hide");
            let mut selection = world.resource_mut::<Selection>();
            selection.choose(&game, vec![scout], vec![scout]);
            assert_eq!(hiding(&game, &selection).expect("can hide").0, [scout]);
        });
        press(&mut app, KeyCode::KeyH);
        let game = app.world().resource::<Game>();
        let order = Order::Hide { units: vec![scout] };
        assert_eq!(game.battle.orders.last(), Some(&order));
        assert_eq!(game.news.len(), 1);
        assert!(app.world().resource::<Selection>().units.is_empty());
    }

    #[test]
    fn a_key_hides_a_rubber_boat_then_brings_it_back() {
        let mut app = app();
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["harbour"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data, scenario, battle);
        while game.battle.clock.phase != Phase::Movement {
            end_phase(&mut game);
        }
        let kind = |unit: &usize| game.battle.units[*unit].kind.as_str();
        let units = 0..game.battle.units.len();
        let boat = units
            .clone()
            .find(|unit| kind(unit) == "frm_zodiac")
            .expect("a boat");
        let crew: Vec<usize> = game.battle.passengers(boat).collect();
        assert_eq!(crew.len(), 2);
        carry_out(&mut game, Order::Alight { carrier: boat }).expect("overboard");
        let mut selection = Selection::default();
        selection.choose(&game, crew.clone(), crew.clone());
        app.insert_resource(game).insert_resource(selection);
        press(&mut app, KeyCode::KeyG);
        let game = app.world().resource::<Game>();
        assert!(game.battle.sunk.contains(&boat) && game.news.len() == 1);
        assert_eq!(app.world().resource::<Selection>().units, crew, "still chosen");
        assert_eq!(diving(game, app.world().resource::<Selection>()), None, "tired");
        let mut game = app.world_mut().resource_mut::<Game>();
        for unit in &crew {
            game.battle.units[*unit].spent = 0;
        }
        press(&mut app, KeyCode::KeyG);
        let game = app.world().resource::<Game>();
        assert!(game.battle.sunk.is_empty());
        let order = loading(game, app.world().resource::<Selection>());
        assert!(matches!(order, Some(Order::Board { carrier, .. }) if carrier == boat));
    }

    #[test]
    fn once_alone_the_player_can_take_the_last_flags() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        let own = game.battle.teams[game.player];
        assert!(!can_pursue(&game), "the enemy is there");
        game.battle.attacker = own;
        let teams = game.battle.teams.clone();
        game.battle.arrivals.clear();
        for unit in &mut game.battle.units {
            if teams[unit.side] != own {
                unit.state = State::Lost;
            }
        }
        for objective in &mut game.battle.objectives {
            objective.1 = None;
        }
        assert!(game.battle.is_over() && can_pursue(&game));
        pursue(&mut game);
        assert!(!game.battle.is_over() && player_acts(&game));
        assert_eq!(game.battle.clock.phase, Phase::Movement, "nobody to fire at");
        // The player moves in every turn until the end, and has still won.
        let turns = game.battle.turns;
        let mut moved = BTreeSet::new();
        while !app.world().resource::<Game>().battle.is_over() {
            let clock = app.world().resource::<Game>().battle.clock;
            if clock.phase == Phase::Movement {
                moved.insert(clock.turn);
            }
            press(&mut app, KeyCode::Enter);
        }
        assert_eq!(moved, (1..=turns).collect());
        let game = app.world().resource::<Game>();
        assert_eq!(game.won(), Some(true));
        assert!(!can_pursue(game), "no time left");
    }

    #[test]
    fn ending_the_phase_leads_to_the_next_decision() {
        let mut app = app();
        let mut turns = BTreeSet::new();
        for _ in 0..200 {
            let mut game = app.world_mut().resource_mut::<Game>();
            while !player_acts(&game) && !game.battle.is_over() {
                let order = game.battle.decide(&game.data, game.level);
                computer_step(&mut game, order);
            }
            let battle = &app.world().resource::<Game>().battle;
            if battle.is_over() {
                break;
            }
            assert_eq!(battle.clock.acting, 0);
            if battle.clock.phase == Phase::Movement {
                turns.insert(battle.clock.turn);
            }
            press(&mut app, KeyCode::Enter);
        }
        assert!(!turns.is_empty());
        assert!(app.world().resource::<Game>().battle.is_over());
        press(&mut app, KeyCode::Enter);
    }

    #[test]
    fn an_aircraft_is_called_then_strikes() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data.clone(), scenario, battle);
        game.battle.air = vec![lisiere_rules::air::Support {
            aircraft: "stuka".into(),
            side: game.viewer,
            turn: 1,
            sent: None,
            toward: 0,
            gone: false,
        }];
        while game.battle.clock.phase != Phase::PrepFire {
            game.battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let mut selection = Selection::default();
        selection.call(&game);
        let at = *selection.marks.first().expect("an enemy in sight");
        selection.call(&game);
        assert_eq!(selection.support, None, "called again: given up");
        carry_out(&mut game, Order::Strike { support: 0, at }).expect("allowed");
        assert_eq!(game.news.len(), 1);
        assert_eq!(next_support(&game), None);
        while game.raids.is_empty() {
            end_phase(&mut game);
        }
        assert_eq!(game.battle.clock.phase, Phase::AdvancingFire);
        assert!(game.news.iter().any(|news| news.what.contains("Stuka")));
    }
}
