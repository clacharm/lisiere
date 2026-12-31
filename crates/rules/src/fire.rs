//! Fire: who sees what, the chances to hit and what happens to the targets.

use std::collections::{BTreeMap, BTreeSet};

use crate::battle::{Battle, Ranging, Refusal, State};
use crate::data::{Counted, GameData, Unit};
use crate::hex::Hex;
use crate::night::NIGHT_SIGHT;
use crate::turn::Phase;
use crate::veterans::VETERAN_FIRE;

/// How much each point of cover protects, compared with a point of morale.
const COVER_WEIGHT: u32 = 2;

/// Firepower received, in hundredths, for each man that a hit can cost.
const FIRE_PER_LOSS: u32 = 200;

/// What a shot can do to one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Threat {
    /// The unit aimed at.
    pub unit: usize,
    /// Its chance to be hit, in percent.
    pub chance: u8,
    /// The most men, or weapons, that it can lose. A hit costs at least one.
    pub worst: u8,
}

/// What a shot did to one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Impact {
    /// The unit aimed at.
    pub unit: usize,
    /// The men, or weapons, it has lost. None if it was missed.
    pub losses: u8,
    /// Its state afterwards.
    pub state: State,
}

/// The dice of a battle. The same seed always gives the same throws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dice(u64);

impl Dice {
    /// Dice whose throws all depend on `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Throws for something that has `chance` percent to happen.
    pub const fn succeeds(&mut self, chance: u8) -> bool {
        self.throw() % 100 < chance as u64
    }

    /// A number from 1 to `most`, each as likely.
    pub fn up_to(&mut self, most: u8) -> u8 {
        let number = self.throw() % u64::from(most.max(1)) + 1;
        u8::try_from(number).unwrap_or(most)
    }

    /// A number below `count`, each as likely. 0 when there is no choice.
    pub(crate) fn below(&mut self, count: usize) -> usize {
        let count = u64::try_from(count.max(1)).unwrap_or(1);
        usize::try_from(self.throw() % count).unwrap_or(0)
    }

    /// Other dice, which tell nothing about the next throws of these.
    pub(crate) const fn aside(&self) -> Self {
        let mut copy = Self(self.0 ^ 0x5851_f42d_4c95_7f2d);
        copy.split()
    }

    /// New dice, taken from a throw of these.
    pub(crate) const fn split(&mut self) -> Self {
        Self(self.throw())
    }

    const fn throw(&mut self) -> u64 {
        // SplitMix64: short, and good enough for a game.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }
}

/// The hexagons strictly between two others, along the line that joins their centres.
///
/// A line between two hexagons touches both: `side` (1 or -1) says which one to take.
fn between(from: Hex, to: Hex, side: i64) -> impl Iterator<Item = Hex> {
    const FINE: i64 = 1000;
    let steps = i64::from(from.distance(to));
    let whole = steps * FINE;
    (1..steps).filter_map(move |step| {
        let along = |start: i16, end: i16| (i64::from(start) * (steps - step) + i64::from(end) * step) * FINE;
        let q = along(from.q, to.q) + side;
        let r = along(from.r, to.r) + 2 * side;
        let s = -q - r;
        // Round the three cube coordinates, then correct the one that moved the most.
        let round = |part: i64| (2 * part + whole).div_euclid(2 * whole);
        let (mut near_q, mut near_r, near_s) = (round(q), round(r), round(s));
        let off = |near: i64, part: i64| (near * whole - part).abs();
        let (off_q, off_r, off_s) = (off(near_q, q), off(near_r, r), off(near_s, s));
        if off_q > off_r && off_q > off_s {
            near_q = -near_r - near_s;
        } else if off_r > off_s {
            near_r = -near_q - near_s;
        }
        Some(Hex::new(i16::try_from(near_q).ok()?, i16::try_from(near_r).ok()?))
    })
}

/// Whether nothing rises above the view between two hexagons, given with their levels. `top` says
/// how high the view is stopped over each hexagon.
///
/// The view goes straight from one level to the other. It is stopped by what stands more than half
/// a level above it: heights are only known to the nearest level. Along the edge between two
/// hexagons, a wood or a house on one side only leaves the view clear, but a hill, given by
/// `ground`, stops it from either side.
pub(crate) fn clear_line(
    (from, start): (Hex, u8),
    (to, end): (Hex, u8),
    ground: impl Fn(Hex) -> u8,
    top: impl Fn(Hex) -> u8,
) -> bool {
    let steps = i64::from(from.distance(to));
    let (start, end) = (i64::from(start), i64::from(end));
    let under = |step: i64, high: u8| {
        // Everything is multiplied by the number of steps, to stay with whole numbers.
        let view = start * (steps - step) + end * step;
        2 * (i64::from(high) * steps - view) <= steps
    };
    let clear = |side: i64| {
        (1..)
            .zip(between(from, to, side))
            .all(|(step, hex)| under(step, top(hex)))
    };
    let open = |side: i64| {
        (1..)
            .zip(between(from, to, side))
            .all(|(step, hex)| under(step, ground(hex)))
    };
    // What is clear on one side is open on that side too.
    if clear(1) { open(-1) } else { clear(-1) && open(1) }
}

/// What a steady comrade in the same hexagon adds to the chance to rally.
const COMRADE: u8 = 20;

/// What each shot adds to the firepower of the next one, in percent, for a mortar or a gun that
/// stays where it is, and the most that it adds up to.
const CORRECTION: u32 = 25;
const RANGED: u32 = 75;

/// What a leader adds, in the same hexagon or next door.
const LEADER: u8 = 30;

/// What a leader adds to the firepower of those of its hexagon, in percent.
const LED_FIRE: u32 = 15;

/// What firing at a lower hexagon adds to the firepower, in percent.
const HIGH_FIRE: u32 = 10;

/// What each team that has joined another one adds to the firepower of their group, in percent.
const JOINED_FIRE: u32 = 10;

/// What firing at the next hexagon adds to the firepower, in percent.
const POINT_BLANK: u32 = 50;

/// What hidden units add to their firepower when they open fire, in percent.
const AMBUSH: u32 = 100;

/// How far an ambush reaches, in hexagons.
const AMBUSH_RANGE: u32 = 3;

/// What a hidden marksman adds to the firepower of the first shot, in percent. Distance takes
/// nothing from it.
const FIRST_SHOT: u32 = 200;

/// What makes a shot better or worse, for the player to understand the chance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Factor {
    /// The first shot of a hidden marksman.
    FirstShot,
    /// Hidden units open fire from close by.
    Ambush,
    /// The target is next door.
    PointBlank,
    /// The part of the fire that distance takes, in percent.
    Distance(u32),
    /// The shooters have moved: half of the fire.
    Moved,
    /// The bullets are shared: what divides the fire for each target, in hundredths.
    Pile(u32),
    /// The cover of the target, when it counts.
    Cover(u8),
    /// What ranging in adds, in percent.
    Ranged(u32),
    /// Firing downwards.
    High,
    /// A leader is there.
    Led,
    /// What the shell of the target stops, in percent.
    Carapace(u8),
    /// Fire goes round what covers the target.
    Flames,
}

/// The chance that at least one of several units is hit, in percent.
#[must_use]
pub fn at_least_one(threats: &[Threat]) -> u8 {
    let missed: f64 = threats
        .iter()
        .map(|threat| 1.0 - f64::from(threat.chance) / 100.0)
        .product();
    (100.0 * (1.0 - missed)).round() as u8
}

/// The chance to be hit, in percent, by some firepower, in hundredths, for those who resist so
/// much. Rounded to the nearest percent; never above 100.
pub(crate) fn chance(received: u32, resistance: u32) -> u8 {
    let all = received + 100 * resistance;
    u8::try_from((200 * received + all) / (2 * all).max(1)).unwrap_or(100)
}

/// The most men that some firepower, in hundredths, can cost.
pub(crate) fn worst(received: u32) -> u8 {
    u8::try_from(received.div_ceil(FIRE_PER_LOSS)).unwrap_or(u8::MAX)
}

impl Battle {
    /// Whether nothing stops the view between two hexagons. Their own terrain does not count.
    ///
    /// From above, one sees over what is lower ; a crest hides what is behind. Along the edge
    /// between two hexagons, a wood or a house on one side only hides nothing, a hill does.
    #[must_use]
    pub fn in_sight(&self, data: &GameData, from: Hex, to: Hex) -> bool {
        if self.is_dark()
            && from.distance(to) > NIGHT_SIGHT
            && !self.is_lit(to)
            && from.distance(to) > self.night_range(data, from)
        {
            return false;
        }
        self.clear_view(data, from, to)
    }

    /// The same by day, or if it were lit.
    pub(crate) fn clear_view(&self, data: &GameData, from: Hex, to: Hex) -> bool {
        let map = &data.maps[&self.map];
        map.sight(from, to).unwrap_or_else(|| {
            let ends = [from, to].map(|hex| (hex, map.level(hex)));
            clear_line(
                ends[0],
                ends[1],
                |hex| map.level(hex),
                |hex| map.top(hex, &data.terrains),
            )
        })
    }

    /// Prepares the fire of units of the same hexagon, together, at the enemies in `at`.
    ///
    /// The firepower of the units adds up, each in proportion to the men it has left. What each target receives depends on the weapon and
    /// on the number of targets, as written in `fire.toml`, and weakens with the distance.
    ///
    /// # Errors
    /// Why these units cannot fire there now.
    pub fn aim(&self, data: &GameData, units: &[usize], at: Hex) -> Result<Vec<Threat>, Refusal> {
        let from = self.check(units)?;
        if !matches!(
            self.clock.phase,
            Phase::PrepFire | Phase::DefensiveFire | Phase::AdvancingFire
        ) {
            return Err(Refusal::NotFiring);
        }
        if units.iter().any(|unit| self.is_swimming(data, *unit)) {
            return Err(Refusal::Swimming);
        }
        let targets = self.exposed_at(at);
        if targets.is_empty() {
            return Err(Refusal::NoTarget);
        }
        let precise = |unit: &usize| data.units[&self.units[*unit].kind].precise;
        let alone = precise(&units[0]);
        if units.len() > 1 && units.iter().any(precise) {
            return Err(Refusal::Alone);
        }
        let targets = if alone {
            // A marksman takes the unit that has just fired, or else the one on top.
            let best = targets.iter().rev().find(|unit| self.exposed(**unit));
            vec![*best.unwrap_or(&targets[targets.len() - 1])]
        } else {
            targets
        };
        let map = &data.maps[&self.map];
        let high = if map.level(from) > map.level(at) {
            HIGH_FIRE
        } else {
            0
        };
        // The fire of each unit, before any armour.
        let mut shares = Vec::new();
        for number in units {
            let unit = &self.units[*number];
            let kind = &data.units[&unit.kind];
            if unit.shots >= kind.shots(unit.left) {
                return Err(Refusal::HasFired);
            }
            if from.distance(at) > u32::from(kind.range) {
                return Err(Refusal::OutOfRange);
            }
            if from.distance(at) < u32::from(kind.nearest) {
                return Err(Refusal::TooNear);
            }
            if kind.heavy && unit.moved {
                return Err(Refusal::NotSetUp);
            }
            let fire = u32::from(kind.fire) * 10_000 * u32::from(unit.left) / u32::from(kind.strength);
            let share = fire / data.fire[&kind.weapon].hundredths(targets.len());
            let (surprise, bonus) = self.surprise(data, *number, at);
            let lost = if surprise == Some(Factor::FirstShot) {
                0
            } else {
                from.distance(at).saturating_sub(1)
            };
            // The whole fire next door, down to half of it at the longest range.
            let slope = 2 * u32::from(kind.range).saturating_sub(1).max(1);
            let share = share * (slope - lost) / slope;
            let share = share * (100 + bonus) / 100;
            let share = share * (100 + self.ranged(*number, at)) / 100;
            let led = if self.is_led(data, *number) { LED_FIRE } else { 0 };
            let share = share * (100 + led) / 100;
            let share = share * (100 + VETERAN_FIRE * u32::from(unit.rank)) / 100;
            let joined = u32::try_from(self.group(*number).len().saturating_sub(1)).unwrap_or(0);
            let share = share * (100 + JOINED_FIRE * joined) / 100;
            let share = share * (100 + high) / 100;
            // Units that have moved fire half as well.
            let halved = unit.moved && self.clock.phase == Phase::AdvancingFire;
            shares.push((kind, if halved { share / 2 } else { share }));
        }
        let all = |quality: fn(&Unit) -> bool| {
            units
                .iter()
                .all(|unit| quality(&data.units[&self.units[*unit].kind]))
        };
        if !self.in_sight(data, from, at) {
            if !all(|kind| kind.indirect) {
                return Err(Refusal::Hidden);
            }
            if !self.observed(data, at) {
                return Err(Refusal::NoObserver);
            }
        }
        let cover_weight = if all(|kind| kind.flames) {
            0
        } else if all(|kind| kind.piercing) {
            COVER_WEIGHT / 2
        } else {
            COVER_WEIGHT
        };
        let cover = u32::from(self.cover(data, at));
        let threats = targets.into_iter().filter_map(|target| {
            let kind = &data.units[&self.units[target].kind];
            let front = self.shows_front(target, from);
            let received: u32 = shares
                .iter()
                // Shells that fall from the sky miss what flies.
                .filter(|(shooter, _)| !kind.flies || !shooter.indirect)
                .map(|(shooter, share)| share * shooter.effect(kind, front) / 100)
                .sum();
            if received == 0 {
                return None;
            }
            let morale = u32::from(self.morale(data, target));
            let bare = kind.flies || alone && self.exposed(target);
            let cover = if bare { 0 } else { cover };
            let worst = match kind.counted {
                Counted::Men => data.units[&self.units[units[0]].kind]
                    .worst
                    .unwrap_or_else(|| worst(received)),
                // Weapons are lost one at a time.
                Counted::Weapons => 1,
            };
            Some(Threat {
                unit: target,
                chance: chance(received, morale + cover_weight * cover),
                worst: worst.clamp(1, self.men(target)),
            })
        });
        let threats: Vec<Threat> = threats.collect();
        if threats.is_empty() {
            return Err(Refusal::Armoured);
        }
        Ok(threats)
    }

    /// The units of a hexagon that the acting side can fire at.
    fn exposed_at(&self, at: Hex) -> Vec<usize> {
        (0..self.units.len())
            .filter(|unit| {
                let there = &self.units[*unit];
                there.hex == at
                    && there.state != State::Lost
                    && self.teams[there.side] != self.teams[self.clock.acting]
                    && self.sees(self.clock.acting, there)
                    // A group is a single target: it does not share what it receives.
                    && self.leads(*unit)
                    // Passengers are behind their vehicle.
                    && there.aboard.is_none()
            })
            .collect()
    }

    /// What a unit gains by firing unseen or from next door, in percent of its firepower. Only
    /// the best of these counts, and never for what falls from the sky.
    fn surprise(&self, data: &GameData, number: usize, at: Hex) -> (Option<Factor>, u32) {
        let unit = &self.units[number];
        let kind = &data.units[&unit.kind];
        let away = unit.hex.distance(at);
        // Once it has fired from somewhere, the enemy is on his guard until it moves.
        let unseen = !unit.spotted && self.fired_from.get(&number) != Some(&unit.hex);
        if kind.indirect {
            (None, 0)
        } else if unseen && kind.precise {
            (Some(Factor::FirstShot), FIRST_SHOT)
        } else if unseen && away <= AMBUSH_RANGE {
            (Some(Factor::Ambush), AMBUSH)
        } else if away <= 1 {
            (Some(Factor::PointBlank), POINT_BLANK)
        } else {
            (None, 0)
        }
    }

    /// What makes a shot that [`Battle::aim`] allows better or worse.
    #[must_use]
    pub fn factors(&self, data: &GameData, units: &[usize], at: Hex) -> Vec<Factor> {
        let targets = self.exposed_at(at);
        let (Some(first), false) = (units.first(), targets.is_empty()) else {
            return Vec::new();
        };
        let from = self.units[*first].hex;
        let kind = |unit: usize| &data.units[&self.units[unit].kind];
        let mut factors = Vec::new();
        for surprise in units.iter().filter_map(|unit| self.surprise(data, *unit, at).0) {
            if !factors.contains(&surprise) {
                factors.push(surprise);
            }
        }
        if !factors.contains(&Factor::FirstShot) {
            let lost = units.iter().map(|unit| {
                let slope = 2 * u32::from(kind(*unit).range).saturating_sub(1).max(1);
                100 * from.distance(at).saturating_sub(1) / slope
            });
            factors.extend(lost.max().filter(|lost| *lost > 0).map(Factor::Distance));
        }
        let moved = |unit: &usize| self.units[*unit].moved && self.clock.phase == Phase::AdvancingFire;
        if units.iter().any(moved) {
            factors.push(Factor::Moved);
        }
        let precise = kind(*first).precise;
        if !precise {
            let shared = units
                .iter()
                .map(|unit| data.fire[&kind(*unit).weapon].hundredths(targets.len()));
            factors.extend(shared.max().filter(|shared| *shared > 100).map(Factor::Pile));
        }
        let cover = self.cover(data, at);
        let bare = precise && targets.iter().any(|unit| self.exposed(*unit));
        if cover > 0 && !bare && !targets.iter().all(|unit| kind(*unit).flies) {
            let burnt = units.iter().all(|unit| kind(*unit).flames);
            factors.push(if burnt {
                Factor::Flames
            } else {
                Factor::Cover(cover)
            });
        }
        let ranged = units.iter().map(|unit| self.ranged(*unit, at)).max();
        factors.extend(ranged.filter(|ranged| *ranged > 0).map(Factor::Ranged));
        let map = &data.maps[&self.map];
        if map.level(from) > map.level(at) {
            factors.push(Factor::High);
        }
        if units.iter().any(|unit| self.is_led(data, *unit)) {
            factors.push(Factor::Led);
        }
        if units.iter().any(|unit| kind(*unit).pierce == 0) {
            let shells = targets.iter().map(|unit| kind(*unit).carapace);
            factors.extend(shells.max().filter(|stopped| *stopped > 0).map(Factor::Carapace));
        }
        factors
    }

    /// Whether what comes from a hexagon hits a unit in front.
    #[must_use]
    pub fn shows_front(&self, unit: usize, from: Hex) -> bool {
        let unit = &self.units[unit];
        unit.hex.in_front(unit.facing, from)
    }

    /// Whether a steady unit of the acting team sees a hexagon.
    pub(crate) fn observed(&self, data: &GameData, at: Hex) -> bool {
        let own = self.teams[self.clock.acting];
        self.units.iter().any(|unit| {
            unit.state == State::Good && self.teams[unit.side] == own && self.in_sight(data, unit.hex, at)
        })
    }

    /// Whether a unit, or someone of its group, has just fired.
    fn exposed(&self, unit: usize) -> bool {
        self.group(unit).into_iter().any(|unit| self.units[unit].exposed)
    }

    /// The men left in a unit and those who have joined it.
    #[must_use]
    pub fn men(&self, unit: usize) -> u8 {
        self.group(unit)
            .into_iter()
            .map(|unit| self.units[unit].left)
            .sum()
    }

    /// What units of the same hexagon can fire at: the units able to, and what they threaten.
    ///
    /// Marksmen only take part when nobody else is chosen, one at a time.
    #[must_use]
    pub fn targets(&self, data: &GameData, units: &[usize]) -> BTreeMap<Hex, (Vec<usize>, Vec<Threat>)> {
        let hexes: BTreeSet<Hex> = self.units.iter().map(|unit| unit.hex).collect();
        let shots = hexes.into_iter().filter_map(|hex| {
            let able = |unit: &usize| self.aim(data, &[*unit], hex).is_ok();
            let precise = |unit: &usize| data.units[&self.units[*unit].kind].precise;
            let mut units: Vec<usize> = units.iter().copied().filter(able).collect();
            if units.iter().all(precise) {
                units.truncate(1);
            } else {
                units.retain(|unit| !precise(unit));
            }
            let threats = self.aim(data, &units, hex).ok()?;
            Some((hex, (units, threats)))
        });
        shots.collect()
    }

    /// What a mortar or a gun gains by having already fired at a hexagon or next door, without
    /// moving since, in percent of its firepower.
    #[must_use]
    pub fn ranged(&self, unit: usize, at: Hex) -> u32 {
        let unit = &self.units[unit];
        unit.ranging
            .filter(|ranging| ranging.from == unit.hex && ranging.at.distance(at) <= 1)
            .map_or(0, |ranging| (CORRECTION * u32::from(ranging.shots)).min(RANGED))
    }

    /// Mortars and guns correct their aim after a shot.
    pub(crate) fn correct(&mut self, data: &GameData, units: &[usize], at: Hex) {
        for number in units {
            if !data.units[&self.units[*number].kind].heavy {
                continue;
            }
            let known = self.ranged(*number, at) > 0;
            let unit = &mut self.units[*number];
            let before = unit.ranging.filter(|_| known).map_or(0, |ranging| ranging.shots);
            unit.ranging = Some(Ranging {
                from: unit.hex,
                at,
                shots: before.saturating_add(1),
            });
        }
    }

    /// Fires a shot that [`Battle::aim`] has allowed.
    ///
    /// A unit that is hit loses men, and may break: it holds with ten percent per point of morale.
    pub(crate) fn fire(&mut self, data: &GameData, units: &[usize], threats: &[Threat]) -> Vec<Impact> {
        for unit in units {
            self.units[*unit].shots += 1;
            self.units[*unit].exposed = true;
            self.hiding.remove(unit);
            self.fired_from.insert(*unit, self.units[*unit].hex);
            if let Some(stealth) = data.units[&self.units[*unit].kind].stealth
                && !self.units[*unit].spotted
            {
                self.units[*unit].spotted = self.dice.succeeds(stealth.firing);
            } else {
                // The flash gives it away, even at night.
                self.units[*unit].spotted = true;
            }
        }
        threats
            .iter()
            .flat_map(|threat| self.suffer(data, *threat))
            .collect()
    }

    /// Throws the dice for a unit under fire, and for its passengers if it is destroyed.
    pub(crate) fn suffer(&mut self, data: &GameData, threat: Threat) -> Vec<Impact> {
        let mut group = self.group(threat.unit);
        let mut losses = 0;
        let mut state = self.units[threat.unit].state;
        if self.dice.succeeds(threat.chance) {
            losses = self.dice.up_to(threat.worst).min(self.men(threat.unit));
            let morale = self.morale(data, threat.unit);
            for _ in 0..losses {
                // In a group, anyone can be hit.
                let rank = if group.len() > 1 {
                    self.dice.up_to(u8::try_from(group.len()).unwrap_or(1)) - 1
                } else {
                    0
                };
                let hit = group[usize::from(rank)];
                self.units[hit].left -= 1;
                if self.units[hit].left == 0 {
                    self.units[hit].state = State::Lost;
                    group.retain(|unit| *unit != hit);
                }
            }
            if group.is_empty() {
                state = State::Lost;
            } else if !self.is_firm(data, group[0]) && !self.dice.succeeds((morale * 10).min(100)) {
                state = State::Broken;
                for unit in group {
                    self.units[unit].state = State::Broken;
                }
            }
        }
        let mut impacts = vec![Impact {
            unit: threat.unit,
            losses,
            state,
        }];
        if state == State::Lost {
            impacts.extend(self.spill(data, threat.unit));
        }
        impacts
    }

    /// Whether a unit knows how to hide, and has something to hide behind.
    pub(crate) fn can_hide(&self, data: &GameData, unit: usize) -> bool {
        let low = self.lies_low(data, unit);
        let unit = &self.units[unit];
        unit.aboard.is_none()
            && (low
                || data.units[&unit.kind]
                    .stealth
                    .is_some_and(|stealth| stealth.open.is_some() || self.cover(data, unit.hex) > 0))
    }

    /// The range of the nearest enemy with a clear view on a unit.
    fn watched(&self, data: &GameData, unit: usize) -> Option<u32> {
        let unit = &self.units[unit];
        let enemies = self
            .units
            .iter()
            .enumerate()
            // Nobody keeps watch in a boat under the water.
            .filter(|(number, _)| !self.sunk.contains(number))
            .map(|(_, other)| other)
            .filter(|other| other.state != State::Lost && self.teams[other.side] != self.teams[unit.side]);
        enemies
            .filter(|enemy| self.in_sight(data, enemy.hex, unit.hex))
            .map(|enemy| enemy.hex.distance(unit.hex))
            .min()
    }

    /// Spots the hidden units that enemies see in the open, or meet.
    pub(crate) fn uncover(&mut self, data: &GameData) {
        for unit in 0..self.units.len() {
            if self.units[unit].spotted || self.units[unit].state == State::Lost || self.sunk.contains(&unit)
            {
                continue;
            }
            let near = self.watched(data, unit);
            if near == Some(1) || near.is_some() && !self.can_hide(data, unit) {
                self.units[unit].spotted = true;
            }
        }
        self.probe(data);
    }

    /// At the beginning of a player turn, units that can hide are looked for again: those that
    /// were spotted may disappear.
    pub(crate) fn search(&mut self, data: &GameData) {
        for unit in 0..self.units.len() {
            if self.units[unit].state == State::Lost || !self.fades(data, unit) {
                continue;
            }
            if !self.can_hide(data, unit) {
                // Only the night hides it.
                self.units[unit].spotted = self.watched(data, unit).is_some();
                continue;
            }
            // Lying low, it is twice as hard to find.
            let quiet = self.quiet(data, unit) / if self.lies_low(data, unit) { 2 } else { 1 };
            self.units[unit].spotted = self.watched(data, unit).is_some() && self.dice.succeeds(quiet);
        }
        self.uncover(data);
    }

    /// The chance of a broken unit to recover, out of 100: ten per point of morale, half of it
    /// in the open under the eyes of the enemy, more with a steady comrade beside it, and more
    /// still with a leader, even next door.
    ///
    /// # Errors
    ///
    /// Tells why the unit cannot try now.
    pub fn rally_chance(&self, data: &GameData, unit: usize) -> Result<u8, Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        if self.clock.phase != Phase::Rally {
            return Err(Refusal::NotRallying);
        }
        let own = self.units.get(unit).ok_or(Refusal::BadUnits)?;
        match own.state {
            State::Lost => return Err(Refusal::BadUnits),
            _ if own.side != self.clock.acting => return Err(Refusal::NotYours),
            State::Good => return Err(Refusal::Steady),
            State::Broken if own.tried => return Err(Refusal::Tried),
            State::Broken => {}
        }
        let morale = self.morale(data, unit) * 10;
        let bare = self.cover(data, own.hex) == 0 && self.watched(data, unit).is_some();
        let helped = self.units.iter().any(|other| {
            other.hex == own.hex
                && other.state == State::Good
                && self.teams[other.side] == self.teams[own.side]
        });
        let led = self.units.iter().any(|other| {
            other.hex.distance(own.hex) <= 1
                && other.state == State::Good
                && self.teams[other.side] == self.teams[own.side]
                && data.units[&other.kind].leader
        });
        let chance = if led { LEADER } else { 0 }
            + if bare { morale / 2 } else { morale }
            + if helped { COMRADE } else { 0 };
        Ok(chance.min(95))
    }

    /// Rolls the dice for a broken unit. Whether it recovers.
    pub(crate) fn try_rally(&mut self, unit: usize, chance: u8) -> bool {
        let success = self.dice.succeeds(chance);
        for unit in self.group(unit) {
            let unit = &mut self.units[unit];
            unit.tried = true;
            if success {
                unit.state = State::Good;
            }
        }
        success
    }

    /// Those of the acting side who have not tried to recover do.
    pub(crate) fn rally(&mut self, data: &GameData) -> Vec<usize> {
        (0..self.units.len())
            .filter(|unit| {
                self.rally_chance(data, *unit)
                    .is_ok_and(|chance| self.try_rally(*unit, chance))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use crate::data::Stealth;
    use crate::map::parse_position;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The first scenario at the first preparation fire. Units 0 to 3 are French squads,
    /// 5 a French machine gun, 6 to 8 German squads.
    fn firing() -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 7);
        battle.apply(&data, Order::EndPhase).expect("rally is over");
        assert_eq!(battle.clock.phase, Phase::PrepFire);
        (data, battle)
    }

    fn put(battle: &mut Battle, units: &[usize], position: &str) {
        for unit in units {
            battle.units[*unit].hex = at(position);
        }
    }

    fn chances(threats: &[Threat]) -> Vec<u8> {
        threats.iter().map(|threat| threat.chance).collect()
    }

    #[test]
    fn woods_and_houses_stop_the_view() {
        let (data, battle) = firing();
        let sees = |from: &str, to: &str| {
            let there = battle.in_sight(&data, at(from), at(to));
            assert_eq!(there, battle.in_sight(&data, at(to), at(from)), "{from} {to}");
            there
        };
        assert!(sees("E1", "E10"), "open ground and wheat");
        assert!(
            sees("A1", "A2") && sees("A1", "A1"),
            "neighbours always see each other"
        );
        assert!(!sees("A1", "A3"), "through the wood");
        assert!(sees("C4", "G5"), "into a house");
        assert!(!sees("G3", "G7"), "through the houses");
        assert!(!sees("F3", "H4"), "through the house in G4");
    }

    #[test]
    fn one_clear_side_of_an_edge_is_enough() {
        let (data, battle) = firing();
        // F4 to H4 runs along the edge between G4 and G5: two houses.
        assert!(!battle.in_sight(&data, at("F4"), at("H4")));
        // F3 to H3 runs between G3, open, and G4.
        assert!(battle.in_sight(&data, at("F3"), at("H3")));
        assert!(battle.in_sight(&data, at("H3"), at("F3")));
    }

    #[test]
    fn claws_never_fire_and_a_shell_stops_what_does_not_pierce() {
        let (mut data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "E4");
        let aimed = |data: &GameData, battle: &Battle| battle.aim(data, &[0], at("E4")).map(|shot| shot[0]);
        let plain = aimed(&data, &battle).expect("a shot");
        let (own, target) = (battle.units[0].kind.clone(), battle.units[6].kind.clone());
        data.units.get_mut(&target).expect("target").carapace = 60;
        let stopped = aimed(&data, &battle).expect("a shot");
        assert!(stopped.chance < plain.chance && stopped.worst < plain.worst);
        let shown = |battle: &Battle, data: &GameData| battle.factors(data, &[0], at("E4"));
        assert!(shown(&battle, &data).contains(&Factor::Carapace(60)));
        data.units.get_mut(&own).expect("shooter").pierce = 4;
        assert_eq!(aimed(&data, &battle), Ok(plain), "it pierces");
        assert!(!shown(&battle, &data).contains(&Factor::Carapace(60)));
        data.units.get_mut(&own).expect("shooter").range = 0;
        assert!(data.units[&own].has_claws());
        assert_eq!(aimed(&data, &battle), Err(Refusal::OutOfRange));
    }

    #[test]
    fn chances_depend_on_cover_and_on_the_pile() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        for (position, chance) in [("E4", 60), ("D2", 34), ("G4", 24)] {
            put(&mut battle, &[6], position);
            let shot = battle.aim(&data, &[0], at(position)).expect(position);
            assert_eq!(chances(&shot), [chance], "{position}");
        }
        // Rifles are divided by three against three units, a machine gun by two.
        put(&mut battle, &[6, 7, 8], "F4");
        assert_eq!(
            chances(&battle.aim(&data, &[0], at("F4")).expect("rifles")),
            [23; 3]
        );
        put(&mut battle, &[1, 2, 5], "D4");
        let gun = &data.units[&battle.units[5].kind];
        // At range 2 out of 8.
        let (fire, morale) = (f64::from(gun.fire) / 2.0 * 13.0 / 14.0, 6.0);
        let expected = (100.0 * fire / (fire + morale)).round() as u8;
        assert_eq!(
            chances(&battle.aim(&data, &[5], at("F4")).expect("gun")),
            [expected; 3]
        );
        // The firepower of a pile adds up.
        assert_eq!(
            chances(&battle.aim(&data, &[0, 1, 2], at("F4")).expect("pile")),
            [47; 3]
        );
    }

    #[test]
    fn fire_weakens_with_the_distance() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0, 5], "E1");
        let mut last = (100, 100);
        for (position, squad) in [("E2", 60), ("E3", 47), ("E4", 43), ("E5", 38), ("E6", 33)] {
            put(&mut battle, &[6], position);
            let gun = chances(&battle.aim(&data, &[5], at(position)).expect("gun"))[0];
            assert_eq!(
                chances(&battle.aim(&data, &[0], at(position)).expect("squad")),
                [squad]
            );
            assert!(squad < last.0 && gun < last.1);
            last = (squad, gun);
        }
    }

    #[test]
    fn impossible_shots_are_refused() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0, 1], "D4");
        put(&mut battle, &[6], "E4");
        put(&mut battle, &[7], "N4");
        put(&mut battle, &[8], "A3");
        for (units, target, refusal) in [
            (vec![], "E4", Refusal::BadUnits),
            (vec![6], "D4", Refusal::NotYours),
            (vec![0, 2], "E4", Refusal::Apart),
            (vec![0], "D5", Refusal::NoTarget),
            (vec![0], "N4", Refusal::OutOfRange),
            (vec![0], "A3", Refusal::Hidden),
        ] {
            assert_eq!(battle.aim(&data, &units, at(target)), Err(refusal), "{target}");
        }
        let fire = |units: &[usize]| Order::Fire {
            units: units.to_vec(),
            at: at("E4"),
        };
        battle.apply(&data, fire(&[0])).expect("fire");
        assert_eq!(battle.apply(&data, fire(&[0])), Err(Refusal::HasFired));
        battle.units[1].state = State::Broken;
        assert_eq!(battle.apply(&data, fire(&[1])), Err(Refusal::Broken));
        battle.units[1].state = State::Lost;
        assert_eq!(battle.apply(&data, fire(&[1])), Err(Refusal::BadUnits));
        // What has fired does not move.
        battle.apply(&data, Order::EndPhase).expect("movement");
        assert_eq!(battle.reach(&data, &[0]), Err(Refusal::HasFired));
        assert_eq!(battle.aim(&data, &[2], at("E4")), Err(Refusal::NotFiring));
    }

    #[test]
    fn a_hit_costs_men_until_none_is_left() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "E4");
        let threat = |unit, chance| Threat {
            unit,
            chance,
            worst: 3,
        };
        let missed = battle.fire(&data, &[1], &[threat(7, 0)])[0];
        assert_eq!((missed.losses, missed.state), (0, State::Good));
        let mut left = battle.units[6].left;
        while left > 0 {
            let impact = battle.fire(&data, &[0], &[threat(6, 100)])[0];
            assert!((1..=3).contains(&impact.losses));
            left -= impact.losses;
            assert_eq!(battle.units[6].left, left);
            assert_eq!(impact.state == State::Lost, left == 0);
        }
        assert_eq!(battle.aim(&data, &[2], at("E4")), Err(Refusal::NoTarget));
        assert_eq!(battle.seen_at(0, at("E4")).count(), 0);
    }

    #[test]
    fn fire_follows_the_men_left() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "E4");
        let whole = battle.aim(&data, &[0], at("E4")).expect("whole");
        assert_eq!((whole[0].chance, whole[0].worst), (60, 5));
        battle.units[0].left = data.units[&battle.units[0].kind].strength / 2;
        let half = battle.aim(&data, &[0], at("E4")).expect("half");
        assert_eq!((half[0].chance, half[0].worst), (43, 3));
        // No more losses than men.
        battle.units[6].left = 1;
        assert_eq!(battle.aim(&data, &[0], at("E4")).expect("one man")[0].worst, 1);
        // Weapons are lost one at a time.
        put(&mut battle, &[6], "N1");
        put(&mut battle, &[10], "E4");
        assert_eq!(battle.units[10].left, 2);
        assert_eq!(battle.aim(&data, &[0], at("E4")).expect("guns")[0].worst, 1);
    }

    #[test]
    fn losses_vary() {
        let mut dice = Dice::new(3);
        let mut seen = [0; 4];
        for _ in 0..300 {
            seen[usize::from(dice.up_to(3))] += 1;
        }
        assert_eq!(seen[0], 0);
        assert!(seen[1..].iter().all(|times| *times > 60), "{seen:?}");
        assert_eq!(dice.up_to(0), 1);
    }

    #[test]
    fn units_that_moved_fire_half_as_well() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0, 1], "D4");
        put(&mut battle, &[6], "F4");
        battle.apply(&data, Order::EndPhase).expect("movement");
        let there = Order::Move {
            units: vec![0],
            to: at("D5"),
        };
        battle.apply(&data, there).expect("move");
        while battle.clock.phase != Phase::AdvancingFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(chances(&battle.aim(&data, &[1], at("F4")).expect("still")), [47]);
        assert_eq!(chances(&battle.aim(&data, &[0], at("F4")).expect("moved")), [30]);
    }

    #[test]
    fn broken_units_rally_according_to_their_morale() {
        let (mut data, mut battle) = firing();
        for unit in data.units.values_mut() {
            unit.morale = 10;
        }
        battle.units[0].state = State::Broken;
        battle.units[6].state = State::Broken;
        let mut news = Vec::new();
        while !(battle.clock.active == 1 && battle.clock.phase == Phase::PrepFire) {
            if let Ok(Event::PhaseBegan { rallied, .. }) = battle.apply(&data, Order::EndPhase) {
                news.extend(rallied);
            }
        }
        assert_eq!(news, [6], "only the side whose turn begins");
        assert_eq!(battle.units[0].state, State::Broken);
    }

    /// Turns the French scouts, unit 4, into two hidden marksmen.
    fn marksmen(data: &mut GameData, battle: &mut Battle) {
        let kind = data.units.get_mut("french_scout_squad").expect("scouts");
        (kind.strength, kind.fire, kind.range) = (2, 12, 10);
        (kind.precise, kind.worst, kind.shots) = (true, Some(3), vec![1, 3]);
        kind.stealth = Some(Stealth {
            quiet: 0,
            firing: 0,
            open: None,
        });
        battle.units[4].left = 2;
        battle.units[4].spotted = false;
    }

    #[test]
    fn marksmen_fire_three_times_at_one_unit() {
        let (mut data, mut battle) = firing();
        marksmen(&mut data, &mut battle);
        put(&mut battle, &[4], "D2");
        put(&mut battle, &[0], "D2");
        put(&mut battle, &[6, 7], "G4");
        let quiet = battle.aim(&data, &[4], at("G4")).expect("aim");
        assert_eq!((quiet.len(), quiet[0].unit, quiet[0].worst), (1, 7, 3));
        battle.units[6].exposed = true;
        let exposed = battle.aim(&data, &[4], at("G4")).expect("aim");
        assert_eq!(exposed[0].unit, 6, "the one that has just fired");
        assert!(exposed[0].chance > quiet[0].chance + 5, "no cover any more");
        assert_eq!(battle.aim(&data, &[0, 4], at("G4")), Err(Refusal::Alone));
        for unit in [6, 7] {
            battle.units[unit].left = 100;
        }
        let shot = Order::Fire {
            units: vec![4],
            at: at("G4"),
        };
        for _ in 0..3 {
            battle.apply(&data, shot.clone()).expect("three shots");
        }
        assert_eq!(battle.apply(&data, shot.clone()), Err(Refusal::HasFired));
        // A man alone fires once.
        battle.units[4].left = 1;
        battle.units[4].shots = 0;
        battle.apply(&data, shot.clone()).expect("one shot");
        assert_eq!(battle.apply(&data, shot), Err(Refusal::HasFired));
    }

    #[test]
    fn those_who_open_fire_unseen_surprise_the_enemy_once() {
        let (mut data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "E4");
        let chance = |data: &GameData, battle: &Battle, unit: usize, to: &str| {
            battle.aim(data, &[unit], at(to)).expect(to)[0].chance
        };
        assert_eq!(battle.factors(&data, &[0], at("E4")), [Factor::PointBlank]);
        let seen = chance(&data, &battle, 0, "E4");
        battle.units[0].spotted = false;
        assert_eq!(battle.factors(&data, &[0], at("E4")), [Factor::Ambush]);
        assert!(chance(&data, &battle, 0, "E4") > seen + 5);
        put(&mut battle, &[6], "D8");
        assert_eq!(
            battle.factors(&data, &[0], at("D8")),
            [Factor::Distance(37)],
            "too far"
        );

        // A marksman does not miss the first shot, however far.
        put(&mut battle, &[0], "A1");
        marksmen(&mut data, &mut battle);
        put(&mut battle, &[4], "D2");
        assert_eq!(battle.factors(&data, &[4], at("D8")), [Factor::FirstShot]);
        let first = chance(&data, &battle, 4, "D8");
        battle.units[6].left = 100;
        let shot = Order::Fire {
            units: vec![4],
            at: at("D8"),
        };
        battle.apply(&data, shot).expect("first shot");
        assert!(!battle.units[4].spotted, "still hidden");
        let second = chance(&data, &battle, 4, "D8");
        assert!(first >= 80 && second + 20 < first, "{first} then {second}");
        // From elsewhere, it is a surprise again.
        put(&mut battle, &[4], "E1");
        assert_eq!(battle.factors(&data, &[4], at("D8")), [Factor::FirstShot]);
    }

    #[test]
    fn a_stack_is_hit_more_often_than_each_of_its_units() {
        let threat = |chance| Threat {
            unit: 0,
            chance,
            worst: 1,
        };
        assert_eq!(at_least_one(&[threat(7), threat(7), threat(7)]), 20);
        assert_eq!(
            (at_least_one(&[threat(100), threat(5)]), at_least_one(&[])),
            (100, 0)
        );
    }

    #[test]
    fn hidden_units_are_found_by_chance_or_up_close() {
        let (mut data, mut battle) = firing();
        marksmen(&mut data, &mut battle);
        put(&mut battle, &[4], "D2");
        put(&mut battle, &[6], "G2");
        battle.search(&data);
        assert!(!battle.sees(1, &battle.units[4]) && battle.sees(0, &battle.units[4]));
        assert_eq!(battle.seen_at(1, at("D2")).count(), 0);
        // Certain to be found when looked for.
        let kind = data.units.get_mut("french_scout_squad").expect("scouts");
        kind.stealth = Some(Stealth {
            quiet: 100,
            firing: 0,
            open: None,
        });
        battle.search(&data);
        assert!(battle.units[4].spotted);
        // It disappears again, unless an enemy comes close or it leaves its cover.
        let kind = data.units.get_mut("french_scout_squad").expect("scouts");
        kind.stealth = Some(Stealth {
            quiet: 0,
            firing: 100,
            open: None,
        });
        battle.search(&data);
        assert!(!battle.units[4].spotted);
        for (unit, position) in [(6, "E2"), (4, "E4")] {
            let mut other = battle.clone();
            put(&mut other, &[unit], position);
            other.uncover(&data);
            assert!(other.units[4].spotted, "{position}");
        }
        // Firing gives it away.
        let threats = battle.aim(&data, &[4], at("G2")).expect("aim");
        battle.fire(&data, &[4], &threats);
        assert!(battle.units[4].spotted);
    }

    #[test]
    fn a_hidden_enemy_stops_those_who_walk_into_it() {
        let (mut data, mut battle) = firing();
        marksmen(&mut data, &mut battle);
        // The same soldiers, on the other side.
        battle.units[4].side = 1;
        put(&mut battle, &[4], "E2");
        put(&mut battle, &[1], "E5");
        battle.apply(&data, Order::EndPhase).expect("movement");
        let reach = battle.reach(&data, &[1]).expect("reach");
        assert!(reach.cost(at("E2")).is_some(), "nothing shows that it is there");
        assert_eq!(battle.obstacle(&data, &[1], at("E2")), Refusal::TooFar);
        let order = Order::Move {
            units: vec![1],
            to: at("E1"),
        };
        let Ok(Event::Moved { path, ambushed, .. }) = battle.apply(&data, order) else {
            panic!("the move was refused");
        };
        assert!(ambushed && battle.units[4].spotted);
        assert_eq!((path.last(), battle.units[1].hex), (Some(&at("E3")), at("E3")));
        assert_eq!(battle.movement_left(&data, 1), 0);
    }

    #[test]
    fn dice_follow_their_chances() {
        let mut dice = Dice::new(1);
        let hits = (0..10_000).filter(|_| dice.succeeds(30)).count();
        assert!((2_800..3_200).contains(&hits), "{hits}");
        assert!((0..100).all(|_| dice.succeeds(100) && !dice.succeeds(0)));
    }

    #[test]
    fn broken_units_retreat_to_shelter() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        battle.units[0].hex = at("E4");
        battle.units[0].state = State::Broken;
        while battle.clock.phase != Phase::Rout {
            battle.units[0].state = State::Broken;
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.reach(&data, &[1]), Err(Refusal::Steady));
        let reach = battle.reach(&data, &[0]).expect("retreat");
        assert!(!reach.stops().is_empty());
        for hex in reach.stops() {
            let near = battle
                .units
                .iter()
                .any(|unit| unit.side == 1 && unit.hex.distance(*hex) <= 1);
            assert!(!near, "next to an enemy");
        }
        assert!(
            reach.cost(at("E5")).is_none(),
            "in the open, in front of the house"
        );
        assert_eq!(battle.obstacle(&data, &[0], at("E5")), Refusal::Unsafe);
        let to = reach.stops()[0];
        battle
            .apply(&data, Order::Move { units: vec![0], to })
            .expect("retreat");
        assert_eq!(battle.units[0].hex, to);
    }

    #[test]
    fn rallying_is_harder_in_front_of_the_enemy() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let rallied = |place: &str| -> usize {
            (0..400)
                .filter(|seed| {
                    let mut battle = Battle::new(&data, &data.scenarios["farm"], *seed);
                    battle.units[0].hex = at(place);
                    battle.units[0].state = State::Broken;
                    battle.rally(&data) == [0]
                })
                .count()
        };
        let (open, wood) = (rallied("F5"), rallied("B2"));
        assert!(open * 3 < wood * 2, "{open} in the open, {wood} in the wood");
    }

    #[test]
    fn teams_fire_better_together() {
        let (data, mut battle) = firing();
        battle.units[6].hex = at("G5");
        for unit in battle.units.iter_mut().take(3) {
            unit.hex = at("F4");
        }
        let chance = |battle: &Battle| battle.aim(&data, &[0, 1, 2], at("G5")).expect("shot")[0].chance;
        let mut chances = vec![chance(&battle)];
        for joined in [2, 3] {
            for unit in battle.units.iter_mut().take(joined) {
                unit.group = Some(0);
            }
            chances.push(chance(&battle));
        }
        assert!(chances[0] < chances[1] && chances[1] < chances[2], "{chances:?}");
    }

    #[test]
    fn a_leader_makes_its_men_better() {
        let (mut data, battle) = firing();
        let mut leader = data.units[&battle.units[1].kind].clone();
        leader.leader = true;
        data.units.insert("leader".into(), leader);
        let mut alone = battle;
        for unit in alone.units.iter_mut().take(9).skip(6) {
            unit.hex = at("G5");
        }
        alone.units[0].hex = at("F4");
        alone.units[1].kind = "leader".into();
        alone.units[1].hex = at("F3");
        let mut led = alone.clone();
        led.units[1].hex = at("F4");
        let chance = |battle: &Battle| battle.aim(&data, &[0], at("G5")).expect("shot")[0].chance;
        let movement = |battle: &Battle| {
            let mut battle = battle.clone();
            while battle.clock.phase != Phase::Movement {
                battle.apply(&data, Order::EndPhase).expect("next phase");
            }
            // The leader may go first.
            battle.units[1].hex = at("F3");
            battle.movement_left(&data, 0)
        };
        assert!(chance(&led) > chance(&alone));
        assert_eq!(led.morale(&data, 0), alone.morale(&data, 0) + 1);
        assert_eq!(movement(&led), movement(&alone) + 1);
        // Not for itself, and not when it is shaken.
        assert!(!led.is_led(&data, 1));
        led.units[1].state = State::Broken;
        assert_eq!((chance(&led), movement(&led)), (chance(&alone), movement(&alone)));
    }

    #[test]
    fn men_with_a_leader_hold_until_half_of_them_are_lost() {
        let (mut data, mut battle) = firing();
        let mut leader = data.units[&battle.units[1].kind].clone();
        leader.leader = true;
        data.units.insert("leader".into(), leader);
        battle.units[1].kind = "leader".into();
        for number in [0, 1] {
            battle.units[number].hex = at("F4");
        }
        let strength = data.units[&battle.units[0].kind].strength;
        let broken = |battle: &Battle, left: u8| {
            let tries = (0..300).filter(|seed| {
                let mut battle = battle.clone();
                battle.units[0].left = left;
                battle.dice = Dice::new(*seed);
                let threat = Threat {
                    unit: 0,
                    chance: 100,
                    worst: 1,
                };
                battle.suffer(&data, threat);
                battle.units[0].state == State::Broken
            });
            tries.count()
        };
        assert_eq!(broken(&battle, strength), 0);
        assert!(broken(&battle, strength / 2 + 1) > 0, "half of them are lost");
        battle.units[1].hex = at("F3");
        assert!(broken(&battle, strength) > 0, "the leader is next door");
    }

    #[test]
    fn heavy_weapons_correct_their_aim() {
        let (mut data, mut battle) = firing();
        let mut gun = data.units[&battle.units[0].kind].clone();
        (gun.heavy, gun.range) = (true, 12);
        data.units.insert("gun".into(), gun);
        battle.units[0].kind = "gun".into();
        battle.units[0].hex = at("F4");
        for unit in battle.units.iter_mut().take(9).skip(6) {
            unit.hex = at("G5");
        }
        let target = at("G5");
        let chance = |battle: &Battle| battle.aim(&data, &[0], target).expect("shot")[0].chance;
        let mut chances = Vec::new();
        for gain in [0, 25, 50, 75, 75] {
            assert_eq!(battle.ranged(0, target), gain);
            chances.push(chance(&battle));
            battle.correct(&data, &[0], target);
        }
        assert!(chances.is_sorted() && chances[0] < chances[3], "{chances:?}");
        assert_eq!(chances[3], chances[4]);
        // Next door it still helps, further away it does not.
        assert_eq!(battle.ranged(0, at("G6")), 75);
        assert_eq!(battle.ranged(0, at("G8")), 0);
        let mut elsewhere = battle.clone();
        elsewhere.correct(&data, &[0], at("G8"));
        assert_eq!(
            (elsewhere.ranged(0, at("G8")), elsewhere.ranged(0, target)),
            (25, 0)
        );
        // Moving loses everything, even to come back.
        let mut gone = battle.clone();
        gone.units[0].hex = at("F5");
        assert_eq!(gone.ranged(0, target), 0);
        battle.units[0].moved = true;
        let turn = battle.clock.active;
        while battle.clock.active == turn {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.ranged(0, target), 0);
        // The others never correct anything.
        battle.correct(&data, &[1], target);
        assert_eq!(battle.units[1].ranging, None);
    }

    #[test]
    fn a_unit_tries_to_rally_once_a_turn() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        assert_eq!(battle.rally_chance(&data, 0), Err(Refusal::Steady));
        battle.units[0].state = State::Broken;
        battle.units[0].hex = at("B2");
        let alone = battle.rally_chance(&data, 0).expect("chance");
        battle.units[1].hex = at("B2");
        assert_eq!(battle.rally_chance(&data, 0), Ok((alone + COMRADE).min(95)));
        let event = battle.apply(&data, Order::Rally { unit: 0 }).expect("attempt");
        let Event::Rallied { success, .. } = event else {
            panic!("not an attempt");
        };
        assert_eq!(success, battle.units[0].state == State::Good);
        battle.units[0].state = State::Broken;
        assert_eq!(battle.apply(&data, Order::Rally { unit: 0 }), Err(Refusal::Tried));
        battle.apply(&data, Order::EndPhase).expect("next phase");
        assert_eq!(battle.units[0].state, State::Broken, "a second attempt");
        assert_eq!(battle.rally_chance(&data, 0), Err(Refusal::NotRallying));
    }

    #[test]
    fn joined_teams_act_as_one() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        let places: Vec<Hex> = battle.units.iter().map(|unit| unit.hex).collect();
        for unit in [0, 1] {
            battle.units[unit].hex = places[0];
        }
        let join = Order::Join { units: vec![0, 1] };
        assert_eq!(battle.apply(&data, join.clone()), Err(Refusal::NotRegrouping));
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let steady = battle.morale(&data, 0).max(battle.morale(&data, 1));
        battle.apply(&data, join).expect("join");
        assert_eq!(battle.group(1), [0, 1]);
        assert!(battle.leads(0) && !battle.leads(1));
        assert_eq!(battle.morale(&data, 1), steady + 1);
        assert_eq!(battle.reach(&data, &[1]), Err(Refusal::Joined));
        assert!(battle.reach(&data, &[0, 1]).is_ok());
        let men = battle.men(0);
        // A hit costs men anywhere in the group, and breaks it as a whole.
        for _ in 0..40 {
            let before = battle.men(0);
            let threat = Threat {
                unit: 0,
                chance: 100,
                worst: 1,
            };
            let impact = battle.fire(&data, &[], &[threat])[0];
            assert_eq!(battle.men(0) + impact.losses, before);
            assert_eq!(battle.units[0].state, battle.units[1].state);
            if impact.state == State::Broken {
                break;
            }
        }
        assert!(battle.men(0) < men);
        for unit in [0, 1] {
            battle.units[unit].state = State::Good;
        }
        battle.apply(&data, Order::Split { unit: 1 }).expect("split");
        assert_eq!((battle.group(0), battle.group(1)), (vec![0], vec![1]));
    }

    #[test]
    fn a_group_is_a_single_target_and_ends_with_its_last_team() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        for unit in [0, 1] {
            battle.units[unit].hex = at("F4");
        }
        let gunner = (0..battle.units.len())
            .find(|unit| battle.units[*unit].side == 1)
            .expect("enemy");
        battle.units[gunner].hex = at("F5");
        while battle.clock.phase != Phase::DefensiveFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let apart = battle.aim(&data, &[gunner], at("F4")).expect("shot");
        for unit in [0, 1] {
            battle.units[unit].group = Some(0);
        }
        let joined = battle.aim(&data, &[gunner], at("F4")).expect("shot");
        assert_eq!((apart.len(), joined.len()), (2, 1));
        assert!(joined[0].worst >= apart[0].worst);
        battle.units[0].left = 0;
        battle.units[0].state = State::Lost;
        battle.apply(&data, Order::EndPhase).expect("next phase");
        assert_eq!(battle.units[1].group, None);
    }

    /// The farm, with changed units, at its first fire phase.
    fn armed(change: impl Fn(&mut Unit)) -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        // The first unit becomes one of a kind, far from the others.
        let mut kind = data.units[&battle.units[0].kind].clone();
        kind.range = 20;
        change(&mut kind);
        data.units.insert("tried".into(), kind);
        battle.units[0].kind = "tried".into();
        while battle.clock.phase != Phase::PrepFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        (data, battle)
    }

    #[test]
    fn lines_of_sight_known_in_advance_are_right_among_hills() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut map = data.maps["farm"].clone();
        let hexes: Vec<Hex> = map.hexes().map(|(hex, _)| hex).collect();
        for (rank, hex) in hexes.iter().enumerate() {
            map.set_level(*hex, [0, 0, 1, 0, 2, 0, 0][rank % 7]);
        }
        map.survey(&data.terrains);
        let end = |hex| (hex, map.level(hex));
        let top = |hex| map.top(hex, &data.terrains);
        let mut hidden = 0;
        for from in &hexes {
            for to in &hexes {
                let clear = clear_line(end(*from), end(*to), |hex| map.level(hex), top);
                assert_eq!(map.sight(*from, *to), Some(clear));
                hidden += usize::from(!clear);
            }
        }
        assert!(hidden > 0, "the hills hide something");
    }

    #[test]
    fn lines_of_sight_known_in_advance_are_right() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let map = &data.maps["farm"];
        let top = |hex| map.top(hex, &data.terrains);
        for (from, _) in map.hexes() {
            for (to, _) in map.hexes() {
                assert_eq!(
                    map.sight(from, to),
                    Some(clear_line((from, 0), (to, 0), |_| 0, top))
                );
            }
        }
    }

    /// Whether the view is clear along a line of hexagons, given by their levels and their tops.
    fn profile(levels: &[u8], tops: &[u8]) -> bool {
        let hex = |rank: usize| Hex::new(0, i16::try_from(rank).expect("short"));
        let last = levels.len() - 1;
        let top = |hex: Hex| tops[usize::try_from(hex.r).expect("on the line")];
        let ground = |hex: Hex| levels[usize::try_from(hex.r).expect("on the line")];
        let there = clear_line((hex(0), levels[0]), (hex(last), levels[last]), ground, top);
        let back = clear_line((hex(last), levels[last]), (hex(0), levels[0]), ground, top);
        assert_eq!(there, back, "the same both ways");
        there
    }

    #[test]
    fn heights_change_the_view() {
        let bare = |levels: &[u8]| profile(levels, levels);
        assert!(bare(&[0, 0, 0]) && bare(&[2, 1, 0]), "even slopes");
        assert!(!bare(&[0, 1, 0]), "behind a crest");
        assert!(bare(&[1, 1, 0, 0]), "near the edge of a plateau");
        assert!(
            !bare(&[1, 1, 1, 0]),
            "at the foot of a plateau, far from its edge"
        );
        // A wood at the bottom, in the second hexagon or in the fourth one.
        assert!(profile(&[1, 0, 0, 0, 0], &[1, 1, 0, 0, 0]), "over a wood below");
        assert!(
            !profile(&[1, 0, 0, 0, 0], &[1, 0, 0, 1, 0]),
            "just behind the wood"
        );
        assert!(profile(&[2, 0, 0, 0, 0], &[2, 0, 0, 1, 0]), "from higher up");
        assert!(profile(&[1, 0, 1], &[1, 1, 1]), "from hill to hill");
        assert!(!profile(&[1, 1, 1], &[1, 2, 1]), "a wood on the hill");
    }

    #[test]
    fn a_hill_stops_the_view_that_runs_along_its_edge() {
        // From one hexagon to the other, the line follows the edge between two others.
        let (from, to) = (Hex::new(0, 0), Hex::new(1, 1));
        let sides: Vec<Hex> = [1, -1].iter().flat_map(|side| between(from, to, *side)).collect();
        assert_ne!(sides[0], sides[1], "the line touches both");
        for high in &sides {
            let one = |hex: Hex| u8::from(hex == *high);
            let flat = |_: Hex| 0;
            assert!(clear_line((from, 0), (to, 0), flat, one), "a wood on one side");
            assert!(!clear_line((from, 0), (to, 0), one, one), "a hill on one side");
            assert!(clear_line((from, 1), (to, 1), one, one), "as high as the hill");
        }
        assert!(
            !clear_line((from, 0), (to, 0), |_| 0, |_| 1),
            "woods on both sides"
        );
    }

    #[test]
    fn firing_downwards_is_better() {
        let (mut data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "E4");
        let chance =
            |data: &GameData, battle: &Battle| chances(&battle.aim(data, &[0], at("E4")).expect("shot"))[0];
        let flat = chance(&data, &battle);
        let (width, height) = data.maps["farm"].size();
        let raised = |high: &str| -> String {
            let hexes = data.maps["farm"].hexes().map(|(hex, _)| hex);
            let digits: Vec<char> = hexes.map(|hex| if hex == at(high) { '1' } else { '0' }).collect();
            assert_eq!(digits.len(), width * height);
            digits
                .chunks(width)
                .map(|row| row.iter().collect::<String>() + "\n")
                .collect()
        };
        let (above, below) = (raised("D4"), raised("E4"));
        let map = data.maps.get_mut("farm").expect("farm");
        map.raise(&above).expect("heights");
        assert!(chance(&data, &battle) > flat);
        data.maps
            .get_mut("farm")
            .expect("farm")
            .raise(&below)
            .expect("heights");
        assert_eq!(chance(&data, &battle), flat, "nothing is lost upwards");
    }

    #[test]
    fn mortars_fire_over_obstacles_at_what_a_comrade_sees() {
        let (data, mut battle) = armed(|kind| {
            kind.indirect = true;
            kind.nearest = 3;
        });
        let enemy = (0..battle.units.len())
            .find(|unit| battle.units[*unit].side == 1)
            .expect("enemy");
        let comrade = (1..enemy).next().expect("comrade");
        let map = &data.maps[&battle.map];
        let hexes: Vec<Hex> = map.hexes().map(|(hex, _)| hex).collect();
        for unit in 1..battle.units.len() {
            if unit != enemy && unit != comrade {
                battle.units[unit].state = State::Lost;
            }
        }
        let target = battle.units[enemy].hex;
        let blind =
            |battle: &Battle, hex: &&Hex| hex.distance(target) >= 3 && !battle.in_sight(&data, **hex, target);
        let far = *hexes
            .iter()
            .find(|hex| blind(&battle, hex))
            .expect("behind something");
        battle.units[0].hex = far;
        battle.units[comrade].hex = far;
        assert_eq!(battle.aim(&data, &[0], target), Err(Refusal::NoObserver));
        let clear = |hex: &&Hex| hex.distance(target) == 2 && battle.in_sight(&data, **hex, target);
        let post = *hexes.iter().find(clear).expect("post");
        battle.units[comrade].hex = post;
        assert!(battle.aim(&data, &[0], target).is_ok());
        battle.units[0].hex = post;
        assert_eq!(battle.aim(&data, &[0], target), Err(Refusal::TooNear));
    }

    #[test]
    fn heavy_weapons_need_time_and_some_pierce_cover() {
        let chance = |piercing: bool| {
            let (data, mut battle) = armed(|kind| {
                kind.heavy = true;
                kind.piercing = piercing;
            });
            battle.units[0].hex = at("F4");
            let threat = battle.aim(&data, &[0], at("G5")).expect("shot")[0];
            battle.units[0].moved = true;
            assert_eq!(battle.aim(&data, &[0], at("G5")), Err(Refusal::NotSetUp));
            threat.chance
        };
        assert!(chance(true) > chance(false));
    }

    #[test]
    fn no_cover_stops_the_flames() {
        let shot = |flames: bool| {
            let (data, mut battle) = armed(|kind| kind.flames = flames);
            battle.units[0].hex = at("F4");
            let chance = battle.aim(&data, &[0], at("G5")).expect("shot")[0].chance;
            (chance, battle.factors(&data, &[0], at("G5")))
        };
        let (plain, burnt) = (shot(false), shot(true));
        assert!(burnt.0 > plain.0, "{} then {}", plain.0, burnt.0);
        let covered = |factors: &[Factor]| factors.iter().any(|factor| matches!(factor, Factor::Cover(_)));
        assert!(covered(&plain.1) && !plain.1.contains(&Factor::Flames));
        assert!(!covered(&burnt.1) && burnt.1.contains(&Factor::Flames));
    }

    #[test]
    fn a_leader_helps_from_next_door() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        let mut kind = data.units[&battle.units[0].kind].clone();
        kind.leader = true;
        data.units.insert("leader".into(), kind);
        battle.units[0].kind = "leader".into();
        battle.units[1].state = State::Broken;
        battle.units[1].hex = at("B2");
        battle.units[0].hex = at("H9");
        let alone = battle.rally_chance(&data, 1).expect("chance");
        battle.units[0].hex = at("B2").neighbours().next().expect("next door");
        assert_eq!(battle.rally_chance(&data, 1), Ok((alone + LEADER).min(95)));
    }

    /// Gives a unit of the test scenario a turret: front 4, sides 2.
    fn armoured(data: &mut GameData, battle: &mut Battle, unit: usize) {
        let kind = battle.units[unit].kind.clone();
        let mut tank = data.units[&kind].clone();
        tank.armour = Some(crate::data::Armour { front: 4, side: 2 });
        tank.counted = Counted::Weapons;
        tank.strength = 3;
        data.units.insert("tank".into(), tank);
        battle.units[unit].kind = "tank".into();
        battle.units[unit].left = 3;
    }

    #[test]
    fn armour_stops_what_cannot_pierce_it() {
        let (mut data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "F4");
        armoured(&mut data, &mut battle, 6);
        assert_eq!(battle.aim(&data, &[0], at("F4")), Err(Refusal::Armoured));
        assert!(!battle.targets(&data, &[0]).contains_key(&at("F4")));
        let kind = battle.units[0].kind.clone();
        data.units.get_mut(&kind).expect("squad").pierce = 3;
        let mut chance = |facing| {
            battle.units[6].facing = facing;
            let shot = battle.aim(&data, &[0], at("F4")).expect("shot");
            (shot[0].chance, shot[0].worst)
        };
        let side = at("F4").direction(at("D4"));
        let (front, back) = (chance(side), chance((side + 3) % 6));
        assert!(front.0 + 10 < back.0, "{front:?} {back:?}");
        assert_eq!((front.1, back.1), (1, 1), "vehicles are lost one by one");
        // Men in the same hexagon do not enjoy the armour.
        put(&mut battle, &[7], "F4");
        data.units.get_mut(&kind).expect("squad").pierce = 0;
        let shot = battle.aim(&data, &[0], at("F4")).expect("at the men");
        assert_eq!(shot.iter().map(|threat| threat.unit).collect::<Vec<_>>(), [7]);
    }
}
