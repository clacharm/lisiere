//! The computer player. It gives the same orders as a player, and only knows what its side sees.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use std::thread;

use crate::battle::{Battle, BattleUnit, Order, Reach, STACK_LIMIT, State};
use crate::building::Task;
use crate::data::{GameData, Obstacle};
use crate::fire::{Dice, Threat};
use crate::hex::Hex;
use crate::night::FLARE_LIGHT;
use crate::turn::Phase;

/// What the computer cares about.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Style {
    /// Least value of a shot that is worth giving up a move.
    staying: f32,
    /// Least gain of a move.
    moving: f32,
    /// How many times the strength of the defenders an assault needs.
    assaulting: f32,
    /// Value of a point of cover.
    cover: f32,
    /// Cost of each hexagon away from an objective to take, or to keep.
    approach: f32,
    hold: f32,
    /// Fear of the enemy's fire.
    danger: f32,
    /// Value of having someone to fire at.
    target: f32,
    /// Value of standing on an objective.
    on_goal: f32,
    /// How many times more a shot at an objective is worth.
    goal_shot: f32,
    /// Units with at most this movement fire before moving.
    slow: f32,
}

const USUAL: Style = Style {
    staying: 0.35,
    moving: 0.5,
    assaulting: 1.1,
    cover: 0.8,
    approach: 1.4,
    hold: 0.5,
    danger: 0.12,
    target: 1.0,
    on_goal: 2.0,
    goal_shot: 1.5,
    slow: 5.0,
};
/// What broken units look for: cover, and nobody to fire at them.
const SHAKEN: Style = Style {
    hold: 0.1,
    danger: 0.4,
    target: 0.0,
    on_goal: 0.0,
    ..USUAL
};

/// Better habits for a defender, found by playing thousands of battles against the usual ones.
const STUBBORN: Style = Style {
    staying: 0.0,
    moving: 0.35,
    assaulting: 1.54,
    cover: 0.8,
    approach: 1.4,
    hold: 1.0,
    danger: 0.12,
    target: 2.0,
    on_goal: 0.0,
    goal_shot: 1.5,
    slow: 7.0,
};
/// How many times bolder the assaults on a missing objective are in the last two turns.
const LAST_CHANCE: f32 = 4.0;
/// How many times the strength of the defenders a careless assault needs.
const CARELESS_ASSAULT: f32 = 0.6;
/// Chance for a careless computer to stop firing, in percent.
const CARELESS_FIRE: u8 = 35;
/// Least value of a target for an aircraft, in firepower lost by the enemy.
const WORTH_A_CALL: f32 = 5.0;
/// How many times worse bombs are on friends.
const FRIENDS: f32 = 2.0;
/// Value of an unarmed vehicle, in firepower.
const EMPTY_TRUCK: f32 = 2.0;
/// How much more than others vehicles that carry men avoid the enemy's fire.
const FRAGILE: f32 = 3.0;
/// How much of the enemy's fire counts for those who only have claws: waiting is worse.
const RUSH: f32 = 0.35;
/// How many times bolder their assaults are.
const LEAP: f32 = 3.0;
/// Units on foot further than this from their goal, beyond their range, look for a ride.
const LONG_WALK: u32 = 6;
/// They get off when they are this near, or under fire.
const DROP: u32 = 5;
/// The enemies in sight within this range count as fire.
const CLOSE: u32 = 8;
/// How far engineers go to clear an obstacle.
const DETOUR: u32 = 8;
/// Helicopters land so far from the known enemies, if they can.
const SAFE: u32 = 5;
/// The value of a flare: before any shot.
const LIGHT: f32 = 50.0;
/// How far from an objective the enemy is looked for at night.
const WATCH: u32 = 4;
/// Empty, they wait so far from them. Armed ones fire from half of it.
const AWAY: u32 = 12;
/// Value of getting on, of getting off and of clearing the way: before most of the moves.
const RIDE: f32 = 20.0;
const CLEAR: f32 = 10.0;
/// Value of blowing something up, and of building defences.
const SABOTAGE: f32 = 12.0;
const DIG: f32 = 6.0;
/// Value, for a leader, of each unit that it commands.
const COMPANY: f32 = 1.0;
/// Value of lying low, for those who have nothing better to do than wait for the enemy.
const LURK: f32 = 1.0;
/// A bridge is blown up when the enemy is this near.
const COMING: u32 = 6;
/// Orders that a far-sighted computer compares, besides ending the phase.
const IDEAS: usize = 6;
/// Battles that it imagines for each of them.
const FUTURES: usize = 12;
/// Then it compares the most promising ones with its usual order, in this many times more battles.
const SECOND_LOOK: usize = 4;
/// Orders that get a second look.
const PROMISING: usize = 2;
/// How sure it must be to change its usual order, in standard errors: a few imagined battles can
/// be lucky.
const SURE: f32 = 1.0;

/// How well the computer plays. It never cheats, whatever the level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Level {
    /// Misses chances, walks in the open and assaults without counting.
    Easy,
    /// Looks for cover and for the best target.
    #[default]
    Normal,
    /// Imagines how the battle may go on before each order.
    Hard,
}

impl Level {
    /// Every level, from the weakest.
    pub const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];
}

impl fmt::Display for Level {
    fn fmt(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
        text.write_str(match self {
            Self::Easy => "facile",
            Self::Normal => "normal",
            Self::Hard => "difficile",
        })
    }
}

impl FromStr for Level {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let level = Self::ALL.into_iter().find(|level| level.to_string() == text);
        level.ok_or_else(|| "niveaux possibles : facile, normal, difficile".into())
    }
}

/// Where units want to go, and how far it is from everywhere.
struct Goals<'goals> {
    hexes: &'goals [Hex],
    /// Only when something bars the way.
    marches: Option<Vec<u32>>,
}

impl<'goals> Goals<'goals> {
    fn new(battle: &Battle, data: &GameData, hexes: &'goals [Hex], vehicle: bool) -> Self {
        let marches = data.maps[&battle.map].marches(hexes, vehicle, &battle.new_grounds(data));
        Self { hexes, marches }
    }

    /// Hexagons to the nearest goal.
    fn away(&self, battle: &Battle, data: &GameData, hex: Hex) -> u32 {
        let straight = self
            .hexes
            .iter()
            .map(|goal| goal.distance(hex))
            .min()
            .unwrap_or(0);
        let rank = || data.maps[&battle.map].rank(hex);
        let march = self
            .marches
            .as_ref()
            .and_then(|marches| marches.get(rank()?).copied());
        // No way at all: as close as possible.
        march.map_or(
            straight,
            |march| if march == u32::MAX { straight + 100 } else { march },
        )
    }
}

/// Orders with their value, the best first.
type Ideas = Vec<(f32, Order)>;

impl Battle {
    /// What the computer does next for the side that acts. Ending the phase is always possible.
    #[must_use]
    pub fn decide(&self, data: &GameData, level: Level) -> Order {
        self.decide_with(data, level, 1)
    }

    /// The same decision, sooner: imagined battles are shared between several threads.
    #[must_use]
    pub fn decide_with(&self, data: &GameData, level: Level, threads: usize) -> Order {
        match level {
            Level::Easy => self.careless(data),
            Level::Normal => self.sensible(data, &USUAL),
            Level::Hard => self.far_sighted(data, FUTURES, threads),
        }
    }

    /// What someone else could choose from: the orders worth a thought, the most promising first,
    /// and always the end of the phase, last. At most `most` of them, and no more than three
    /// moves for the same units.
    #[must_use]
    pub fn options(&self, data: &GameData, most: usize) -> Vec<Order> {
        let mut orders = Vec::new();
        let mut moves = BTreeMap::new();
        for (_, order) in self.ideas(data, &USUAL, true) {
            if let Order::Move { units, .. } = &order {
                let count = moves.entry(units.clone()).or_insert(0);
                *count += 1;
                if *count > 3 {
                    continue;
                }
            }
            if orders.len() + 1 < most && order != Order::EndPhase && !orders.contains(&order) {
                orders.push(order);
            }
        }
        orders.push(Order::EndPhase);
        orders
    }

    /// Whether the side that acts can do anything but end the phase.
    #[must_use]
    pub fn has_choice(&self, data: &GameData) -> bool {
        !self.ideas(data, &USUAL, true).is_empty()
    }

    /// Everything worth a thought in this phase. Bold ideas also use units that had better move.
    fn ideas(&self, data: &GameData, style: &Style, bold: bool) -> Ideas {
        match self.clock.phase {
            Phase::PrepFire | Phase::DefensiveFire | Phase::AdvancingFire => self.shots(data, style, bold),
            Phase::Movement => self.moves(data, style),
            Phase::Advance => self.assaults(data),
            Phase::Rout => self.retreats(data),
            Phase::Rally | Phase::CloseCombat => Vec::new(),
        }
    }

    /// The least value that makes an idea worth an order.
    const fn threshold(&self, style: &Style) -> f32 {
        match self.clock.phase {
            Phase::PrepFire => style.staying,
            Phase::Movement => style.moving,
            Phase::Rout => USUAL.moving,
            Phase::Advance => style.assaulting,
            _ => 0.0,
        }
    }

    fn sensible(&self, data: &GameData, style: &Style) -> Order {
        let best = self.ideas(data, style, false).into_iter().next();
        best.filter(|(value, _)| *value > self.threshold(style))
            .map_or(Order::EndPhase, |(_, order)| order)
    }

    fn careless(&self, data: &GameData) -> Order {
        let mut dice = self.dice.aside();
        let threshold = match self.clock.phase {
            Phase::Movement | Phase::Rout => USUAL.moving,
            Phase::Advance => CARELESS_ASSAULT,
            _ if dice.succeeds(CARELESS_FIRE) => return Order::EndPhase,
            _ => 0.0,
        };
        let mut ideas = self.ideas(data, &USUAL, false);
        ideas.retain(|(value, _)| *value > threshold);
        if ideas.is_empty() {
            return Order::EndPhase;
        }
        // Any of them will do.
        let pick = usize::from(dice.up_to(u8::try_from(ideas.len()).unwrap_or(u8::MAX)));
        ideas.swap_remove(pick - 1).1
    }

    /// The best habits known for a side.
    fn best_style(&self, side: usize) -> &'static Style {
        if self.teams[side] == self.attacker {
            &USUAL
        } else {
            &STUBBORN
        }
    }

    /// Tries the best ideas in several imagined battles, and keeps the one that ends best.
    fn far_sighted(&self, data: &GameData, futures: usize, threads: usize) -> Order {
        let style = self.best_style(self.clock.acting);
        let usual = self.sensible(data, style);
        let mut orders = vec![usual.clone()];
        let mut mover = BTreeMap::new();
        for (_, order) in self.ideas(data, style, true) {
            // Two destinations at most for each unit, to think of the others too.
            if let Order::Move { units, .. } = &order {
                let count = mover.entry(units.clone()).or_insert(0);
                *count += 1;
                if *count > 2 {
                    continue;
                }
            }
            if orders.len() <= IDEAS && !orders.contains(&order) {
                orders.push(order);
            }
        }
        if orders.len() == 1 && usual == Order::EndPhase {
            return usual;
        }
        if !orders.contains(&Order::EndPhase) {
            orders.push(Order::EndPhase);
        }
        let mut dice = self.dice.aside();
        let mut imagine = |count| -> Vec<Self> { (0..count).map(|_| self.imagined(&mut dice)).collect() };
        let first = imagine(futures);
        // Without any known enemy, there is nothing to imagine.
        if first.iter().any(Self::is_over) {
            return usual;
        }
        let hopes = |futures: &[Self], order: &Order| -> Vec<f32> {
            let share = futures.len().div_ceil(threads.max(1)).max(1);
            thread::scope(|scope| {
                let hopes = |battles: &[Self]| -> Vec<f32> {
                    battles
                        .iter()
                        .map(|battle| self.hope(data, battle, order))
                        .collect()
                };
                let parts: Vec<_> = futures
                    .chunks(share)
                    .map(|part| scope.spawn(move || hopes(part)))
                    .collect();
                let done = parts.into_iter().map(|part| part.join().unwrap_or_default());
                done.flatten().collect()
            })
        };
        let mut others: Ideas = orders
            .split_off(1)
            .into_iter()
            .map(|order| (mean(&hopes(&first, &order)), order))
            .collect();
        others = sorted(others);
        others.truncate(PROMISING);
        let second = imagine(futures * SECOND_LOOK);
        let known = hopes(&second, &usual);
        let mut best = (0.0, usual);
        for (_, order) in others {
            // The same dice for both orders: only their consequences differ.
            let gains: Vec<f32> = hopes(&second, &order)
                .iter()
                .zip(&known)
                .map(|(other, usual)| other - usual)
                .collect();
            let gain = mean(&gains);
            let spread = mean(&gains.iter().map(|one| (one - gain).powi(2)).collect::<Vec<_>>());
            if gain > SURE * (spread / gains.len() as f32).sqrt() && gain > best.0 {
                best = (gain, order);
            }
        }
        best.1
    }

    /// The battle as the acting side knows it: without the enemies it does not see or that
    /// have not arrived, and with other dice than the real ones.
    pub(crate) fn imagined(&self, dice: &mut Dice) -> Self {
        let mut battle = self.clone();
        battle.orders.clear();
        battle.dice = dice.split();
        let own = self.teams[self.clock.acting];
        battle
            .arrivals
            .retain(|arrival| self.teams[arrival.unit.side] == own);
        battle.works.retain(|work| self.knows(self.clock.acting, work));
        for support in &mut battle.air {
            if self.teams[support.side] != own {
                // Kept, so that the numbers of the others do not change.
                support.gone = true;
            }
        }
        for (number, unit) in battle.units.iter_mut().enumerate() {
            if self.team(number) != own && !self.sees(self.clock.acting, unit) {
                unit.state = State::Lost;
                unit.left = 0;
            }
        }
        battle
    }

    /// How an imagined battle ends for the acting side after an order: around 1 when it wins,
    /// around 0 when it loses, a little more with the men it keeps.
    fn hope(&self, data: &GameData, battle: &Self, order: &Order) -> f32 {
        let own = self.teams[self.clock.acting];
        let mut battle = battle.clone();
        if battle.apply(data, order.clone()).is_err() {
            return f32::MIN;
        }
        while !battle.is_over() {
            // The enemy is expected to play as usual.
            let style = if battle.teams[battle.clock.acting] == own {
                self.best_style(self.clock.acting)
            } else {
                &USUAL
            };
            if !battle.hurry(data, style) {
                break;
            }
        }
        let strength = |battle: &Self, ours: bool| -> f32 {
            let units = (0..battle.units.len()).filter(|unit| (battle.team(*unit) == own) == ours);
            units.map(|unit| battle.strength(data, unit) as f32).sum()
        };
        let kept = |ours: bool| strength(&battle, ours) / strength(self, ours).max(1.0);
        let held = battle
            .objectives
            .iter()
            .filter(|(_, holder)| *holder == Some(own));
        let held = held.count() as f32 / battle.objectives.len().max(1) as f32;
        let won = battle.attackers_won() == Some(own == self.attacker);
        f32::from(u8::from(won)) + 0.3 * held + 0.15 * (kept(true) - kept(false))
    }

    /// Plays on in an imagined battle: a single order, or all the moves of a phase, thought out
    /// at once. Whether the battle goes on.
    fn hurry(&mut self, data: &GameData, style: &Style) -> bool {
        if !matches!(self.clock.phase, Phase::Movement | Phase::Rout) {
            let next = self.sensible(data, style);
            return self.apply(data, next).is_ok();
        }
        let threshold = self.threshold(style);
        let mut gone = Vec::new();
        for (value, order) in self.ideas(data, style, false) {
            if value <= threshold {
                break;
            }
            let first = match &order {
                Order::Move { units, .. } | Order::Board { units, .. } | Order::Hide { units } => units[0],
                Order::Alight { carrier: unit } | Order::Clear { unit, .. } | Order::Work { unit, .. } => {
                    *unit
                }
                _ => continue,
            };
            // Someone else may have filled the hexagon: then the next idea will do.
            if !gone.contains(&first) && self.apply(data, order).is_ok() {
                gone.push(first);
            }
        }
        self.apply(data, Order::EndPhase).is_ok()
    }

    /// The units ready to obey, pile after pile. In the rout phase, the broken ones.
    fn piles(&self) -> BTreeMap<Hex, Vec<usize>> {
        let mut piles: BTreeMap<Hex, Vec<usize>> = BTreeMap::new();
        let state = if self.clock.phase == Phase::Rout {
            State::Broken
        } else {
            State::Good
        };
        for (number, unit) in self.units.iter().enumerate() {
            if unit.side == self.clock.acting && unit.state == state && unit.aboard.is_none() {
                piles.entry(unit.hex).or_default().push(number);
            }
        }
        piles
    }

    /// The enemies that the acting side sees.
    fn known_enemies(&self) -> impl Iterator<Item = usize> {
        let own = self.teams[self.clock.acting];
        (0..self.units.len()).filter(move |unit| {
            let there = &self.units[*unit];
            there.state != State::Lost && self.team(*unit) != own && self.sees(self.clock.acting, there)
        })
    }

    /// The objectives to take, or else those to keep.
    fn goals(&self) -> (Vec<Hex>, bool) {
        let own = self.teams[self.clock.acting];
        let wanted: Vec<Hex> = self
            .objectives
            .iter()
            .filter(|(_, holder)| *holder != Some(own))
            .map(|(hex, _)| *hex)
            .collect();
        let attacking = !wanted.is_empty();
        if attacking {
            (wanted, true)
        } else {
            (self.objectives.iter().map(|(hex, _)| *hex).collect(), false)
        }
    }

    /// Where to send the first aircraft ready, and what it is worth.
    fn calls(&self, data: &GameData, bold: bool) -> Ideas {
        let side = self.clock.acting;
        let own = self.teams[side];
        let Some(support) = self.ready_support(side).next() else {
            return Vec::new();
        };
        let drift = f32::from(data.aircraft[&self.air[support].aircraft].drift) / 100.0;
        let worth = |hex: Hex| -> f32 {
            let threats = self.under_bombs(data, support, hex, side);
            let value = |threat: &Threat| {
                let value = self.damage(data, threat);
                if self.team(threat.unit) == own {
                    -FRIENDS * value
                } else {
                    value
                }
            };
            threats.iter().map(value).sum()
        };
        let mut hexes: Vec<Hex> = self.known_enemies().map(|unit| self.units[unit].hex).collect();
        hexes.sort_unstable();
        hexes.dedup();
        let late = self.clock.turn + 2 >= self.turns;
        let calls = hexes.into_iter().filter_map(|at| {
            self.can_call(data, support, at).ok()?;
            let around: f32 = at.neighbours().map(worth).sum();
            let through = 1.0 - f32::from(self.flak_risk(data, support, at)) / 100.0;
            let value = through * (worth(at) * (1.0 - drift) + around * drift / 6.0);
            // An aircraft only comes once: better wait for a good target.
            (bold || late || value > WORTH_A_CALL).then_some((value, Order::Strike { support, at }))
        });
        calls.collect()
    }

    /// Where a flare would help: over enemies that nobody sees well, or else in front of an
    /// objective to keep, where they may be coming.
    fn lights(&self, data: &GameData, attacking: bool) -> Ideas {
        if !self.is_dark() || self.flares[self.clock.acting] == 0 || !self.burning.is_empty() {
            return Vec::new();
        }
        let side = self.clock.acting;
        let eyes: Vec<Hex> = self
            .units
            .iter()
            .filter(|unit| unit.side == side && unit.state == State::Good)
            .map(|unit| unit.hex)
            .collect();
        // Light is wasted where trees or hills hide everything.
        let dim = |hex: &Hex| {
            !self.observed(data, *hex)
                && self.can_light(data, *hex).is_ok()
                && eyes.iter().any(|eye| self.clear_view(data, *eye, *hex))
        };
        let hexes = self.known_enemies().map(|enemy| self.units[enemy].hex);
        let known: Vec<Hex> = hexes.filter(dim).collect();
        let near = |hex: &Hex| {
            known
                .iter()
                .filter(|other| other.distance(*hex) <= FLARE_LIGHT)
                .count()
        };
        let best = known.iter().copied().max_by_key(|hex| (near(hex), *hex));
        let best = best.or_else(|| {
            let watching = !attacking && self.clock.phase == Phase::DefensiveFire;
            let ring = |goal: Hex| {
                data.maps[&self.map]
                    .hexes()
                    .filter(move |(hex, _)| hex.distance(goal) == WATCH)
            };
            let own = self.objectives.iter().filter(|_| watching);
            let around: Vec<Hex> = own
                .flat_map(|(goal, _)| ring(*goal))
                .map(|(hex, _)| hex)
                .filter(dim)
                .collect();
            // Another place each turn.
            let rank = self.clock.turn as usize * around.len() * 3 / 8;
            around.get(rank % around.len().max(1)).copied()
        });
        best.map(|at| (LIGHT, Order::Flare { at })).into_iter().collect()
    }

    /// The firepower that a shot should cost to a unit.
    fn damage(&self, data: &GameData, threat: &Threat) -> f32 {
        let kind = &data.units[&self.units[threat.unit].kind];
        let losses = f32::from(threat.chance) / 100.0 * f32::from(threat.worst + 1) / 2.0;
        // Men who carry more fire are worth more, and a full truck more than an empty one.
        let aboard: u32 = self
            .passengers(threat.unit)
            .map(|unit| self.strength(data, unit))
            .sum();
        let fire = f32::from(kind.fire).max(EMPTY_TRUCK) + aboard as f32 / 20.0;
        losses * fire / f32::from(kind.strength)
    }

    fn shots(&self, data: &GameData, style: &Style, bold: bool) -> Ideas {
        let (goals, attacking) = self.goals();
        let mut ideas = if self.clock.phase == Phase::PrepFire {
            self.calls(data, bold)
        } else {
            Vec::new()
        };
        ideas.extend(self.lights(data, attacking));
        let busy = self.busy(data, &goals, attacking);
        for (from, mut pile) in self.piles() {
            pile.retain(|unit| !busy.contains(unit));
            let precise = |unit: &usize| data.units[&self.units[*unit].kind].precise;
            let (alone, together): (Vec<usize>, Vec<usize>) = pile.into_iter().partition(precise);
            // Before moving, fast units keep their legs when there is an objective to take.
            let near = goals.iter().map(|goal| goal.distance(from)).min().unwrap_or(0);
            let staying = |unit: &usize| {
                let kind = &data.units[&self.units[*unit].kind];
                // Boats go to the beach first, or leave it.
                let awaited = |unit: usize| {
                    self.passengers(unit).next().is_some() || !self.at_sea(data, self.units[unit].hex)
                };
                let ferries = self.is_boat(data, *unit) && awaited(*unit)
                    || self.fly(data, &[*unit]) && self.passengers(*unit).next().is_some();
                if self.clock.phase == Phase::PrepFire && ferries {
                    return bold;
                }
                bold || self.clock.phase != Phase::PrepFire
                    || !attacking
                    || f32::from(kind.movement) <= style.slow
                    || near <= 1
            };
            let together: Vec<usize> = together.into_iter().filter(staying).collect();
            let groups = alone.into_iter().map(|unit| vec![unit]).chain([together]);
            for group in groups {
                for (at, (units, threats)) in self.targets(data, &group) {
                    let value: f32 = threats.iter().map(|threat| self.damage(data, threat)).sum();
                    let value = if goals.contains(&at) {
                        value * style.goal_shot
                    } else {
                        value
                    };
                    ideas.push((value, Order::Fire { units, at }));
                }
            }
        }
        sorted(ideas)
    }

    fn moves(&self, data: &GameData, style: &Style) -> Ideas {
        let (goals, attacking) = self.goals();
        let mut ideas = self.rides(data, &goals, attacking);
        ideas.extend(self.clearings(data, &goals, attacking));
        ideas.extend(self.tasks(data, &goals, attacking));
        ideas.extend(self.hideouts(data, style));
        let late = self.late(data, &goals, attacking);
        for (from, pile) in self.piles() {
            for unit in &pile {
                // The last one on an objective stays.
                let group = self.group(*unit);
                ideas.extend(self.better_facing(data, *unit));
                // A helicopter goes on after each stop, with the points it has left.
                let leaves = self.fly(data, &[*unit]) && data.units[&self.units[*unit].kind].carries > 0;
                if !self.leads(*unit)
                    || self.units[*unit].moved && !leaves
                    || pile.len() == group.len() && self.is_objective(from)
                {
                    continue;
                }
                let Ok(reach) = self.reach(data, &group) else {
                    continue;
                };
                if self.is_boat(data, *unit) {
                    ideas.extend(self.sailings(data, &goals, *unit, &reach));
                    continue;
                }
                if self.fly(data, &[*unit]) && data.units[&self.units[*unit].kind].carries > 0 {
                    ideas.extend(self.flights(data, &goals, &late, *unit, &reach));
                    continue;
                }
                // Leaders go where units must rally.
                let shaken = self.shaken(data, *unit);
                let goals = if shaken.is_empty() { &goals } else { &shaken };
                // Engineers open the way.
                let barred = if attacking && data.units[&self.units[*unit].kind].engineer {
                    self.barred(data, from, goals)
                } else {
                    Vec::new()
                };
                let goals = if barred.is_empty() { goals } else { &barred };
                // Empty trucks go and fetch those who are far behind.
                let empty = data.units[&self.units[*unit].kind].carries > 0
                    && self.passengers(*unit).next().is_none();
                if empty && late.is_empty() {
                    continue;
                }
                let goals = if empty { &late } else { goals };
                let vehicle = self.with_vehicle(data, &group) && !self.fly(data, &group);
                let goals = &Goals::new(self, data, goals, vehicle);
                let mut stay = self.position(data, style, *unit, from, goals, attacking);
                if self.lurks(data, *unit) {
                    stay += LURK;
                }
                for to in reach.stops() {
                    if reach.path(*to).iter().skip(1).any(|hex| self.known_mines(*hex)) {
                        continue;
                    }
                    let gain = self.position(data, style, *unit, *to, goals, attacking) - stay;
                    let units = group.clone();
                    ideas.push((gain, Order::Move { units, to: *to }));
                }
            }
        }
        sorted(ideas)
    }

    /// Whether a unit lies low, and the enemy has not found it.
    fn lurks(&self, data: &GameData, unit: usize) -> bool {
        !self.units[unit].spotted && self.lies_low(data, unit)
    }

    /// Units that had better disappear than move: they escape the enemy's fire, and wait for him.
    fn hideouts(&self, data: &GameData, style: &Style) -> Ideas {
        let mut ideas = Vec::new();
        for (from, pile) in self.piles() {
            for unit in pile {
                let Ok(chance) = self.can_lie_low(data, &[unit]) else {
                    continue;
                };
                // Those whom the enemy has not found yet only become harder to find.
                let escape = if self.units[unit].spotted {
                    f32::from(chance)
                } else {
                    f32::from(self.quiet(data, unit)) / 2.0
                };
                let (danger, _) = self.exposure(data, style, unit, from);
                // Once it has fired from there, the enemy is on his guard.
                let surprise = if self.fired_from.get(&unit) == Some(&from) {
                    0.0
                } else {
                    LURK
                };
                let value = (surprise + danger) * escape / 100.0;
                ideas.push((value, Order::Hide { units: vec![unit] }));
            }
        }
        ideas
    }

    /// Loaded boats go to the beach from which the way to the goals is the shortest. Empty ones go
    /// back to sea, to make room.
    fn sailings(&self, data: &GameData, goals: &[Hex], unit: usize, reach: &Reach) -> Ideas {
        let from = self.units[unit].hex;
        let order = |to: Hex| Order::Move {
            units: self.group(unit),
            to,
        };
        let load = self.passengers(unit).count();
        if load == 0 {
            if self.at_sea(data, from) {
                return Vec::new();
            }
            let shore = |hex: &Hex| hex.distance(from);
            let away = reach.stops().iter().copied().max_by_key(shore);
            return away.map(|to| (RIDE / 2.0, order(to))).into_iter().collect();
        }
        let vehicles = self.passengers(unit).any(|unit| self.with_vehicle(data, &[unit]));
        let walk = Goals::new(self, data, goals, vehicles);
        let boat = &data.units[&self.units[unit].kind];
        let beaches: Vec<(Hex, u32)> = data.maps[&self.map]
            .hexes()
            .map(|(hex, _)| hex)
            .filter(|hex| {
                let ground = self.ground(data, *hex);
                ground.is_some_and(|ground| ground.foot.is_some() && ground.sail(boat).is_some())
            })
            .filter(|hex| hex.neighbours().any(|next| self.at_sea(data, next)))
            .filter(|hex| *hex == from || self.has_room(1 + load, *hex))
            .map(|hex| (hex, walk.away(self, data, hex)))
            .collect();
        // Sailing along the coast costs less than walking under fire.
        let far = |from: Hex| {
            let ways = beaches.iter().map(|(hex, walk)| 2 * walk + hex.distance(from));
            ways.min()
        };
        let Some(now) = far(from) else {
            return Vec::new();
        };
        let mut ideas = Vec::new();
        for to in reach.stops() {
            let gain = now as f32 - far(*to).unwrap_or(now) as f32;
            ideas.push((gain, order(*to)));
        }
        ideas
    }

    /// Loaded helicopters land near the goals, away from the known enemies. Empty ones fetch those
    /// who are far behind, or keep away.
    fn flights(&self, data: &GameData, goals: &[Hex], late: &[Hex], unit: usize, reach: &Reach) -> Ideas {
        let from = self.units[unit].hex;
        let order = |to: Hex| Order::Move {
            units: self.group(unit),
            to,
        };
        let enemies: Vec<Hex> = self.known_enemies().map(|enemy| self.units[enemy].hex).collect();
        let gap = |hex: Hex| {
            enemies
                .iter()
                .map(|enemy| enemy.distance(hex))
                .min()
                .unwrap_or(LONG_WALK)
        };
        let load = self.passengers(unit).count();
        if load == 0 {
            let fetch = reach
                .stops()
                .iter()
                .copied()
                .filter(|to| late.contains(to) && self.is_clearing(data, *to) && self.has_room(1, *to));
            // Once, before anything else.
            if let Some(to) = fetch.min().filter(|_| !self.units[unit].moved) {
                return vec![(RIDE, order(to))];
            }
            // Only as far as needed, or it would never stop.
            if gap(from) >= AWAY {
                return Vec::new();
            }
            let away = reach.stops().iter().copied().filter(|to| gap(*to) > gap(from));
            let away = away.max_by_key(|to| (gap(*to).min(AWAY), Reverse(to.distance(from)), *to));
            return away.map(|to| (RIDE / 2.0, order(to))).into_iter().collect();
        }
        let walk = Goals::new(self, data, goals, false);
        let cost = |hex: Hex| {
            let danger = SAFE.saturating_sub(gap(hex));
            2 * walk.away(self, data, hex) + 4 * danger
        };
        let zones = reach.stops().iter().copied().filter(|hex| {
            self.is_clearing(data, *hex)
                && !self.known_mines(*hex)
                && self.passengers(unit).all(|rider| self.fits(data, &[rider], *hex))
        });
        let now = cost(from)
            + if self.is_clearing(data, from) {
                0
            } else {
                RIDE as u32
            };
        zones
            .map(|to| (now as f32 - cost(to) as f32, order(to)))
            .collect()
    }

    /// Where units on foot have a long way to go, for the trucks.
    fn late(&self, data: &GameData, goals: &[Hex], attacking: bool) -> Vec<Hex> {
        if !attacking {
            return Vec::new();
        }
        let own = (0..self.units.len()).filter(|unit| {
            let there = &self.units[*unit];
            there.side == self.clock.acting && there.state == State::Good && there.aboard.is_none()
        });
        let mut hexes: Vec<Hex> = own
            .filter(|unit| self.walks_far(data, *unit, goals))
            .map(|unit| self.units[unit].hex)
            .collect();
        hexes.dedup();
        hexes
    }

    /// Whether a unit on foot is far from every goal, even for its weapon.
    fn walks_far(&self, data: &GameData, unit: usize, goals: &[Hex]) -> bool {
        let there = &self.units[unit];
        let kind = &data.units[&there.kind];
        let near = goals.iter().map(|goal| goal.distance(there.hex)).min();
        !kind.is_vehicle() && near.is_some_and(|near| near > LONG_WALK + u32::from(kind.range))
    }

    /// Units that had better get on a vehicle, or off.
    fn rides(&self, data: &GameData, goals: &[Hex], attacking: bool) -> Ideas {
        let mut ideas = Vec::new();
        for (from, pile) in self.piles() {
            let carries = |unit: &&usize| data.units[&self.units[**unit].kind].carries > 0;
            for carrier in pile.iter().copied().filter(|unit| carries(&unit)) {
                let near = goals.iter().any(|goal| goal.distance(from) <= DROP);
                let watched = self.known_enemies().any(|enemy| {
                    let there = &self.units[enemy];
                    // Those who fire from far away do not stop a truck.
                    let range = u32::from(data.units[&there.kind].range).min(CLOSE);
                    there.hex.distance(from) <= range && self.in_sight(data, there.hex, from)
                });
                // The same reasons to get off and not to get on: nobody wastes a turn doing both.
                let flies = self.fly(data, &[carrier]);
                let there = |unit: usize| !self.walks_far(data, unit, goals);
                let landed = flies && self.units[carrier].moved && self.passengers(carrier).any(there);
                if near || watched || !attacking || landed || self.is_boat(data, carrier) {
                    if self.can_alight(data, carrier).is_ok() {
                        ideas.push((RIDE, Order::Alight { carrier }));
                    }
                    continue;
                }
                // Once it has moved, it is too late to get on. Helicopters have points left.
                if self.units[carrier].moved && !flies {
                    continue;
                }
                for unit in pile.iter().filter(|unit| self.leads(**unit)) {
                    let units = self.group(*unit);
                    let boards = self.walks_far(data, *unit, goals)
                        && !self.units[*unit].moved
                        && self.can_board(data, &units, carrier).is_ok();
                    if boards {
                        ideas.push((RIDE, Order::Board { units, carrier }));
                    }
                }
            }
        }
        ideas
    }

    /// The known obstacles of the enemy around a hexagon, nearer to the goals than it is.
    fn barred(&self, data: &GameData, from: Hex, goals: &[Hex]) -> Vec<Hex> {
        let near = |hex: Hex| goals.iter().map(|goal| goal.distance(hex)).min();
        let (side, own) = (self.clock.acting, self.teams[self.clock.acting]);
        self.works
            .iter()
            .filter(|work| self.teams[work.side] != own && work.kind != Obstacle::Shelter)
            .filter(|work| self.knows(side, work))
            .map(|work| work.hex)
            .chain(self.ruins(data))
            .filter(|hex| hex.distance(from) <= DETOUR && near(*hex) < near(from))
            .collect()
    }

    /// Units that keep their hands free before moving: whoever fires can no longer work.
    fn busy(&self, data: &GameData, goals: &[Hex], attacking: bool) -> Vec<usize> {
        let ready = |unit: &BattleUnit| unit.side == self.clock.acting && unit.charges > 0;
        if self.clock.phase != Phase::PrepFire || !self.units.iter().any(ready) {
            return Vec::new();
        }
        let mut soon = self.clone();
        soon.clock.phase = Phase::Movement;
        let ideas = soon.tasks(data, goals, attacking).into_iter();
        ideas
            .filter_map(|(value, order)| match order {
                Order::Work { unit, .. } if value >= CLEAR => Some(unit),
                _ => None,
            })
            .collect()
    }

    /// What engineers and commandos had better build or blow up.
    fn tasks(&self, data: &GameData, goals: &[Hex], attacking: bool) -> Ideas {
        let near = |hex: Hex| goals.iter().map(|goal| goal.distance(hex)).min().unwrap_or(0);
        let ruins = self.ruins(data);
        let enemies: Vec<Hex> = self.known_enemies().map(|unit| self.units[unit].hex).collect();
        let gap = |hex: Hex| enemies.iter().map(|enemy| enemy.distance(hex)).min();
        let mut ideas = Vec::new();
        for (from, pile) in self.piles() {
            for unit in pile {
                if self.units[unit].charges == 0 || self.units[unit].moved {
                    continue;
                }
                for at in [from].into_iter().chain(from.neighbours()) {
                    let mut add = |task, value| {
                        if self.can_work(data, unit, task, at).is_ok() {
                            ideas.push((value, Order::Work { unit, task, at }));
                        }
                    };
                    add(Task::Sabotage, SABOTAGE);
                    if attacking {
                        if ruins.contains(&at) {
                            add(Task::Bridge, CLEAR);
                        }
                        continue;
                    }
                    // The enemy is coming over this bridge.
                    let coming = enemies
                        .iter()
                        .any(|enemy| enemy.distance(at) <= COMING && near(*enemy) > near(at));
                    if coming && near(from) <= near(at) {
                        add(Task::Demolish, SABOTAGE);
                    }
                    let guards = self
                        .alive_at(at)
                        .any(|unit| self.units[unit].side == self.clock.acting);
                    if guards && near(at) <= 2 {
                        add(Task::Shelter, DIG);
                    }
                    // Between the enemy and what must be kept, with enough time to finish.
                    let ahead = gap(at) < gap(from) && gap(at).is_some_and(|gap| gap > 2);
                    if ahead && near(at) <= 4 && self.works_at(self.clock.acting, at).next().is_none() {
                        // Wire stops the last rush, mines wait further away.
                        let last = near(at) <= 1;
                        add(Task::Mines, if last { DIG - 1.0 } else { DIG - 0.5 });
                        add(Task::Wire, if last { DIG - 0.5 } else { DIG - 1.0 });
                    }
                }
            }
        }
        ideas
    }

    /// Obstacles of the enemy that engineers had better clear: those on the way to a goal.
    fn clearings(&self, data: &GameData, goals: &[Hex], attacking: bool) -> Ideas {
        if !attacking || self.works.is_empty() {
            return Vec::new();
        }
        let near = |hex: Hex| goals.iter().map(|goal| goal.distance(hex)).min();
        let own = self.teams[self.clock.acting];
        let mut ideas = Vec::new();
        for (from, pile) in self.piles() {
            for unit in pile {
                let hexes = [from].into_iter().chain(from.neighbours());
                let way = hexes.filter(|at| {
                    let laid = self.works_at(self.clock.acting, *at);
                    near(*at) <= near(from)
                        && laid
                            .into_iter()
                            .any(|work| self.teams[work.side] != own && work.kind != Obstacle::Shelter)
                        && self.can_clear(data, unit, *at).is_ok()
                });
                ideas.extend(
                    way.min_by_key(|at| near(*at))
                        .map(|at| (CLEAR, Order::Clear { unit, at })),
                );
            }
        }
        ideas
    }

    /// Turns a vehicle so that it shows its front to those who can pierce it.
    fn better_facing(&self, data: &GameData, unit: usize) -> Option<(f32, Order)> {
        let own = &self.units[unit];
        let kind = &data.units[&own.kind];
        if !kind.is_vehicle() || self.clock.phase != Phase::Movement {
            return None;
        }
        let threats: Vec<(Hex, f32, f32)> = self
            .known_enemies()
            .filter_map(|enemy| {
                let there = &self.units[enemy];
                let theirs = &data.units[&there.kind];
                let near = there.hex.distance(own.hex) <= u32::from(theirs.range);
                let strength = self.strength(data, enemy) as f32 / 1000.0;
                let [front, side] = [true, false].map(|front| theirs.effect(kind, front) as f32 * strength);
                (near && side > front && self.in_sight(data, there.hex, own.hex))
                    .then_some((there.hex, front, side))
            })
            .collect();
        let exposed = |facing: u8| -> f32 {
            let suffered = |(from, front, side): &(Hex, f32, f32)| {
                if own.hex.in_front(facing, *from) {
                    *front
                } else {
                    *side
                }
            };
            threats.iter().map(suffered).sum()
        };
        let now = exposed(own.facing);
        let best = (0..6)
            .filter(|facing| self.can_turn(data, unit, *facing).is_ok())
            .min_by(|one, other| exposed(*one).total_cmp(&exposed(*other)))?;
        let gain = now - exposed(best);
        // Worth an order, but after most of the moves: a vehicle that has turned stays there.
        let order = Order::Turn { unit, facing: best };
        (gain > 0.1).then(|| (USUAL.moving + 0.1 + (gain / 10.0).min(0.2), order))
    }

    /// Where the broken units of the side are, for a leader. Nowhere for the others.
    fn shaken(&self, data: &GameData, unit: usize) -> Vec<Hex> {
        let own = &self.units[unit];
        if !data.units[&own.kind].leader {
            return Vec::new();
        }
        let broken = self
            .units
            .iter()
            .filter(|unit| unit.side == own.side && unit.state == State::Broken);
        broken.map(|unit| unit.hex).collect()
    }

    /// Where broken units had better recover, one by one.
    fn retreats(&self, data: &GameData) -> Ideas {
        let goals: Vec<Hex> = self.objectives.iter().map(|(hex, _)| *hex).collect();
        let mut ideas = Vec::new();
        for (from, pile) in self.piles() {
            for unit in pile.into_iter().filter(|unit| self.leads(*unit)) {
                let group = self.group(unit);
                let Ok(reach) = self.reach(data, &group) else {
                    continue;
                };
                let goals = Goals::new(self, data, &goals, self.with_vehicle(data, &group));
                let stay = self.position(data, &SHAKEN, unit, from, &goals, false);
                for to in reach.stops() {
                    let gain = self.position(data, &SHAKEN, unit, *to, &goals, false) - stay;
                    let units = group.clone();
                    ideas.push((gain, Order::Move { units, to: *to }));
                }
            }
        }
        sorted(ideas)
    }

    fn is_objective(&self, hex: Hex) -> bool {
        self.objectives.iter().any(|(objective, _)| *objective == hex)
    }

    /// How good a hexagon is for a unit: near the objectives, covered, and with someone to fire at.
    fn position(
        &self,
        data: &GameData,
        style: &Style,
        unit: usize,
        hex: Hex,
        goals: &Goals,
        attacking: bool,
    ) -> f32 {
        let kind = &data.units[&self.units[unit].kind];
        let cover = if kind.flies { 0 } else { self.cover(data, hex) };
        let near = goals.away(self, data, hex);
        // Those with a long range support from behind.
        let place = if kind.leader && attacking {
            1
        } else if kind.flies && !kind.has_claws() {
            AWAY / 2
        } else if kind.range > 5 {
            3
        } else if self.passengers(unit).next().is_some() {
            DROP
        } else {
            0
        };
        let far = near.saturating_sub(place) as f32;
        let mut score =
            f32::from(cover) * style.cover - far * if attacking { style.approach } else { style.hold };
        if near == 0 {
            score += style.on_goal;
        }
        if kind.leader {
            let men = self.alive_at(hex).filter(|other| {
                let other_kind = &data.units[&self.units[*other].kind];
                self.units[*other].side == self.units[unit].side
                    && !other_kind.leader
                    && !other_kind.is_vehicle()
            });
            score += COMPANY * men.count() as f32;
        }
        let (danger, target) = self.exposure(data, style, unit, hex);
        score - danger + if target { style.target } else { 0.0 }
    }

    /// What a unit fears from the known enemies on a hexagon, and whether it has someone to fire at.
    fn exposure(&self, data: &GameData, style: &Style, unit: usize, hex: Hex) -> (f32, bool) {
        let kind = &data.units[&self.units[unit].kind];
        let cover = if kind.flies { 0 } else { self.cover(data, hex) };
        let mut danger = 0.0;
        let mut target = false;
        for enemy in self.known_enemies() {
            let there = &self.units[enemy];
            let range = there.hex.distance(hex);
            let enemy_kind = &data.units[&there.kind];
            let theirs = u32::from(enemy_kind.range);
            if range > theirs.max(u32::from(kind.range)) || !self.in_sight(data, there.hex, hex) {
                continue;
            }
            // Going round a tank is worth it for those who only pierce its sides.
            let front = self.shows_front(enemy, hex);
            // Claws want to be next door, ready to jump.
            target |= kind.has_claws() && range == 1;
            target |= range <= u32::from(kind.range) && kind.effect(enemy_kind, front) > 0;
            if there.state == State::Good && range <= theirs {
                let effect = enemy_kind.effect(kind, true) as f32 / 100.0;
                danger += self.strength(data, enemy) as f32 / 10.0 * effect;
            }
        }
        if kind.has_claws() {
            danger *= RUSH;
        } else if kind.carries > 0 || kind.flies {
            danger *= FRAGILE;
        }
        (danger * style.danger / (1.0 + f32::from(cover) * 0.5), target)
    }

    /// Enters a hexagon next door: a free objective, or enemies. The value is how many times
    /// stronger the assailants are.
    fn assaults(&self, data: &GameData) -> Ideas {
        let (goals, attacking) = self.goals();
        let last_chance = self.clock.turn + 1 >= self.turns;
        let mut ideas = Vec::new();
        for (from, pile) in self.piles() {
            if self.is_objective(from) {
                continue;
            }
            let ready = pile.into_iter().filter(|unit| {
                // Marksmen and machine guns are not made for this.
                let kind = &data.units[&self.units[*unit].kind];
                self.units[*unit].spent == 0
                    && kind.carries == 0
                    && (kind.range <= 6 && !kind.leader || kind.is_vehicle())
            });
            // Vehicles do not follow men into houses.
            let (vehicles, men): (Vec<usize>, Vec<usize>) =
                ready.partition(|unit| self.with_vehicle(data, &[*unit]));
            // Those who fly go on their own.
            let (flying, vehicles): (Vec<usize>, Vec<usize>) =
                vehicles.into_iter().partition(|unit| self.fly(data, &[*unit]));
            for assailants in [men, vehicles, flying] {
                let Ok(reach) = self.reach(data, &assailants) else {
                    continue;
                };
                let power: u32 = assailants.iter().map(|unit| self.strength(data, *unit)).sum();
                for to in reach.stops() {
                    let enemies: Vec<usize> = self
                        .known_enemies()
                        .filter(|unit| self.units[*unit].hex == *to)
                        .collect();
                    let resistance: u32 = enemies
                        .iter()
                        .filter(|unit| self.units[**unit].state == State::Good)
                        .map(|unit| {
                            self.strength(data, *unit) * 100 / u32::from(100 - self.steel(data, *unit))
                        })
                        .sum();
                    let value = if !enemies.is_empty() {
                        let odds = power as f32 / resistance.max(1) as f32;
                        // Claws lose more by waiting under fire next door.
                        let claws = |unit: &usize| data.units[&self.units[*unit].kind].has_claws();
                        let odds = if assailants.iter().all(claws) {
                            odds * LEAP
                        } else {
                            odds
                        };
                        // Too late to be careful.
                        if last_chance && attacking && goals.contains(to) {
                            odds * LAST_CHANCE
                        } else {
                            odds
                        }
                    } else if attacking && goals.contains(to) {
                        f32::INFINITY
                    } else {
                        continue;
                    };
                    debug_assert!(assailants.len() <= STACK_LIMIT);
                    let units = assailants.clone();
                    ideas.push((value, Order::Move { units, to: *to }));
                }
            }
        }
        sorted(ideas)
    }
}

fn mean(values: &[f32]) -> f32 {
    values.iter().sum::<f32>() / values.len().max(1) as f32
}

/// The best first. Equal ones stay in order.
fn sorted(mut ideas: Ideas) -> Ideas {
    ideas.sort_by(|one, other| other.0.total_cmp(&one.0));
    ideas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Event;
    use crate::map::parse_position;
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn load(folder: &str) -> GameData {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).expect("data folder")
    }

    #[test]
    fn the_computer_uses_its_trucks_and_its_engineers() {
        let data = load("../../data");
        let (mut boarded, mut alighted, mut cleared, mut mined) = (0, 0, 0, 0);
        for seed in 0..4 {
            let mut battle = Battle::new(&data, &data.scenarios["line"], seed);
            while !battle.is_over() {
                let order = battle.decide(&data, Level::Normal);
                if let Order::Alight { carrier } = &order {
                    let last = battle.orders.last();
                    let wasted =
                        matches!(last, Some(Order::Board { carrier: other, .. }) if other == carrier);
                    assert!(!wasted, "on and off at once");
                }
                match battle.apply(&data, order).expect("allowed") {
                    Event::Loaded { units, .. } if battle.units[units[0]].aboard.is_some() => boarded += 1,
                    Event::Loaded { .. } => alighted += 1,
                    Event::Cleared { .. } => cleared += 1,
                    Event::Moved { mined: hurt, .. } if !hurt.is_empty() => mined += 1,
                    _ => {}
                }
                // Passengers never leave their vehicle.
                for unit in &battle.units {
                    let vehicle = unit.aboard.map(|carrier| &battle.units[carrier]);
                    assert!(vehicle.is_none_or(|vehicle| vehicle.hex == unit.hex));
                }
            }
        }
        assert!(boarded > 0 && alighted > 0 && cleared > 0 && mined > 0);
    }

    #[test]
    fn the_computer_builds_and_blows_up() {
        let data = load("../../data");
        let mut done = HashMap::new();
        for (key, seed) in ["crossing", "line"]
            .into_iter()
            .flat_map(|key| (0..6).map(move |seed| (key, seed)))
        {
            let mut battle = Battle::new(&data, &data.scenarios[key], seed);
            while !battle.is_over() {
                let order = battle.decide(&data, Level::Normal);
                if let Event::Worked { task, .. } = battle.apply(&data, order).expect("allowed") {
                    *done.entry(task).or_insert(0) += 1;
                }
            }
        }
        for task in Task::ALL {
            assert!(done.contains_key(&task), "never {task:?}: {done:?}");
        }
    }

    /// Plays a whole battle between computers, and checks that every order is allowed.
    fn play_by_the_rules(data: &GameData, key: &str, seed: u64) {
        let mut battle = Battle::new(data, &data.scenarios[key], seed);
        for _ in 0..50_000 {
            if battle.is_over() {
                break;
            }
            let order = battle.decide(data, Level::ALL[seed as usize % 2]);
            assert!(battle.apply(data, order.clone()).is_ok(), "{key}: {order:?}");
        }
        assert!(battle.attackers_won().is_some(), "{key} never ends");
        let gave = |wanted: fn(&Order) -> bool| battle.orders.iter().any(wanted);
        assert!(gave(|order| matches!(order, Order::Fire { .. })), "{key}");
        assert!(gave(|order| matches!(order, Order::Move { .. })), "{key}");
    }

    #[test]
    fn the_computer_plays_whole_battles_by_the_rules() {
        for folder in ["tests/data", "../../data"] {
            let data = load(folder);
            // A very large battle has thousands of orders: once for each level is enough. Measuring
            // the coverage would take them more than an hour: the usual tests play them.
            let large = if std::env::var_os("CARGO_LLVM_COV").is_some() {
                0
            } else {
                2
            };
            let games: Vec<(&String, u64)> = data
                .scenarios
                .iter()
                .flat_map(|(key, scenario)| {
                    let (width, height) = data.maps[&scenario.map].size();
                    (0..if width * height > 4_000 { large } else { 5 }).map(move |seed| (key, seed))
                })
                .collect();
            let next = AtomicUsize::new(0);
            std::thread::scope(|scope| {
                for _ in 0..3 {
                    scope.spawn(|| {
                        while let Some((key, seed)) = games.get(next.fetch_add(1, Ordering::Relaxed)) {
                            play_by_the_rules(&data, key, *seed);
                        }
                    });
                }
            });
        }
    }

    #[test]
    fn the_computer_ignores_what_it_does_not_see() {
        let data = load("../../data");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        while !(battle.clock.active == 1 && battle.clock.phase == Phase::PrepFire) {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let hidden = battle
            .units
            .iter()
            .position(|unit| unit.side == 0 && data.units[&unit.kind].precise)
            .expect("a marksman");
        battle.units[hidden].spotted = false;
        let before = Level::ALL.map(|level| battle.decide(&data, level));
        battle.units[hidden].hex = parse_position("H9").expect("H9");
        assert_eq!(Level::ALL.map(|level| battle.decide(&data, level)), before);
        assert!(battle.known_enemies().all(|unit| unit != hidden));
    }

    #[test]
    fn the_computer_only_expects_its_own_reinforcements() {
        let data = load("tests/data");
        let mut scenario = data.scenarios["farm"].clone();
        for side in &mut scenario.sides {
            side.units[1].turn = 3;
        }
        let battle = Battle::new(&data, &scenario, 1);
        let imagined = battle.imagined(&mut battle.dice.aside());
        let sides: Vec<_> = imagined
            .arrivals
            .iter()
            .map(|arrival| arrival.unit.side)
            .collect();
        assert_eq!((battle.arrivals.len(), sides), (2, vec![battle.clock.acting]));
    }

    #[test]
    fn the_computer_goes_round_what_it_only_pierces_from_the_side() {
        let data = load("../../data");
        let mut battle = Battle::new(&data, &data.scenarios["bridge"], 1);
        let find = |battle: &Battle, kind: &str| {
            let unit = battle.units.iter().position(|unit| unit.kind == kind);
            unit.expect("in this scenario")
        };
        let launcher = find(&battle, "us_bazooka");
        let tank = find(&battle, "german_leader");
        for unit in &mut battle.units {
            unit.state = State::Lost;
        }
        let [here, before, behind] = ["J2", "J1", "J3"].map(|name| parse_position(name).expect("on the map"));
        battle.units[tank].state = State::Good;
        battle.units[tank].kind = "german_panther".into();
        battle.units[tank].hex = here;
        battle.units[tank].facing = here.direction(before);
        let goals = Goals::new(&battle, &data, &[], false);
        let value = |hex| battle.position(&data, &USUAL, launcher, hex, &goals, true);
        assert!((value(behind) - value(before) - USUAL.target).abs() < 0.001);
    }

    #[test]
    fn assaults_on_a_missing_objective_get_bolder_at_the_end() {
        let data = load("tests/data");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        battle.units[0].hex = parse_position("F5").expect("F5");
        battle.clock.phase = Phase::Advance;
        let odds = |battle: &Battle| battle.assaults(&data)[0].0;
        let careful = odds(&battle);
        battle.clock.turn = battle.turns;
        assert!((odds(&battle) - LAST_CHANCE * careful).abs() < 0.001);
    }

    #[test]
    fn a_far_sighted_computer_plays_by_the_rules() {
        let data = load("tests/data");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 3);
        let mut own_ideas = 0;
        while !battle.is_over() {
            let order = battle.far_sighted(&data, 2, 1);
            assert_eq!(order, battle.far_sighted(&data, 2, 3), "threads change nothing");
            own_ideas += usize::from(order != battle.sensible(&data, battle.best_style(battle.clock.acting)));
            assert!(battle.apply(&data, order.clone()).is_ok(), "{order:?}");
        }
        assert!(own_ideas > 0, "it only does the usual");
    }

    #[test]
    fn imagination_uses_other_dice_and_leaves_the_battle_alone() {
        let data = load("../../data");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        assert!(!battle.has_choice(&data), "nothing to decide while rallying");
        battle.apply(&data, Order::EndPhase).expect("next phase");
        let before = battle.clone();
        assert!(battle.has_choice(&data));
        let order = battle.decide(&data, Level::Hard);
        assert_eq!(battle, before);
        assert!(battle.clone().apply(&data, order).is_ok());
        let mut dice = battle.dice.aside();
        let futures = [battle.imagined(&mut dice), battle.imagined(&mut dice)];
        assert_ne!(futures[0].dice, battle.dice);
        assert_ne!(futures[0].dice, futures[1].dice);
    }

    /// The farm in the first movement phase: unit 4 is a team of scouts, in a wood.
    fn scouts(data: &GameData) -> Battle {
        let mut battle = Battle::new(data, &data.scenarios["farm"], 1);
        while battle.clock.phase != Phase::Movement {
            battle.apply(data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.units[4].kind, "french_flankers");
        battle
    }

    #[test]
    fn hiding_is_worth_more_under_fire_and_nothing_next_door() {
        let data = load("../../data");
        let mut battle = scouts(&data);
        let value = |battle: &Battle| {
            let ideas = battle.hideouts(&data, &USUAL).into_iter();
            let mut own = ideas.filter(|(_, order)| *order == Order::Hide { units: vec![4] });
            own.next().expect("they can hide").0
        };
        let enemy = battle
            .units
            .iter()
            .position(|unit| unit.side == 1)
            .expect("an enemy");
        for unit in battle.units.iter_mut().filter(|unit| unit.side == 1) {
            unit.state = State::Lost;
        }
        // Without any enemy, the battle would be over.
        battle.units[enemy].state = State::Good;
        battle.units[enemy].hex = parse_position("L2").expect("L2");
        battle.units[4].hex = parse_position("A9").expect("A9");
        assert!((value(&battle) - LURK).abs() < 0.001, "nobody looks");
        battle.fired_from.insert(4, battle.units[4].hex);
        assert!(value(&battle) < 0.001, "no ambush from where it has fired");
        battle.fired_from.clear();
        battle.units[enemy].spotted = true;
        battle.units[4].hex = parse_position("C3").expect("C3");
        battle.units[enemy].hex = parse_position("D3").expect("D3");
        assert!(value(&battle) < 0.001, "next door");
        battle.units[enemy].hex = parse_position("F4").expect("F4");
        let (danger, _) = battle.exposure(&data, &USUAL, 4, battle.units[4].hex);
        assert!(danger > 0.0);
        assert!(
            (value(&battle) - 0.5 * (LURK + danger)).abs() < 0.001,
            "one chance in two"
        );
    }

    #[test]
    fn those_who_lie_low_only_move_for_a_good_reason() {
        let data = load("../../data");
        let mut battle = scouts(&data);
        let best = |battle: &Battle| {
            let ideas = battle.moves(&data, &USUAL).into_iter();
            let mut own =
                ideas.filter(|(_, order)| matches!(order, Order::Move { units, .. } if units.contains(&4)));
            own.next().expect("they can move").0
        };
        let before = best(&battle);
        battle.units[4].spotted = false;
        battle.hiding.insert(4);
        assert!((before - best(&battle) - LURK).abs() < 0.001);
    }

    #[test]
    fn the_computer_hides_its_units() {
        let data = load("../../data");
        let (mut hidden, mut orders) = (0, 0);
        for seed in 0..6 {
            let mut battle = Battle::new(&data, &data.scenarios["desert"], seed);
            while !battle.is_over() {
                let order = battle.decide(&data, Level::Normal);
                if let Event::Hidden { unseen, .. } = battle.apply(&data, order).expect("allowed") {
                    orders += 1;
                    hidden += unseen.len();
                }
            }
        }
        assert!(hidden > 0, "{orders} orders");
    }

    #[test]
    fn levels_have_names() {
        for level in Level::ALL {
            assert_eq!(level.to_string().parse(), Ok(level));
        }
        assert!("impossible".parse::<Level>().is_err());
    }
}
