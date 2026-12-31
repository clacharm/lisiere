//! Assaults: entering a hexagon held by the enemy, close combat, and who holds the objectives.

use crate::battle::{Battle, Event, Order, Reach, STACK_LIMIT, State};
use crate::data::GameData;
use crate::hex::Hex;
use crate::turn::Phase;

/// Chance for a team in close combat to hurt the other one in a round, in percent.
const STRIKE: u8 = 60;
/// Firepower, in tenths, for each man that a round can cost.
const FIRE_PER_LOSS: u32 = 30;
/// How many times an assault is imagined to know its chance.
const REHEARSALS: u32 = 400;
/// More than any fight needs.
const ROUNDS: u32 = 200;

/// A close combat, fought until one team is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fight {
    /// Where.
    pub hex: Hex,
    /// The team that holds the hexagon.
    pub winner: u8,
}

impl Battle {
    /// In the advance phase, units may enter any hexagon next to theirs, even held by enemies.
    pub(crate) fn next_door(&self, data: &GameData, units: &[usize], from: Hex) -> Reach {
        let mut reach = Reach::starting(from);
        if units.iter().any(|unit| self.units[*unit].spent > 0) {
            return reach;
        }
        let own = self.teams[self.clock.acting];
        let load = self.with_passengers(units).len();
        let on_foot = units.iter().any(|unit| !self.with_vehicle(data, &[*unit]));
        // A civilian does not fight.
        let civilian = units
            .iter()
            .any(|unit| data.units[&self.units[*unit].kind].civilian);
        for next in from.neighbours() {
            let friends = self.alive_at(next).filter(|unit| self.team(*unit) == own);
            if self.fits(data, units, next)
                && !self.too_steep(data, units, next)
                && friends.count() + load <= STACK_LIMIT
                && !(on_foot && self.wired(next))
                && !(civilian && self.shows_enemy(next))
            {
                reach.add(next, 1, from, true);
            }
        }
        reach
    }

    /// Whether the acting side sees an enemy in a hexagon.
    fn shows_enemy(&self, hex: Hex) -> bool {
        let own = self.teams[self.clock.acting];
        self.alive_at(hex)
            .any(|unit| self.team(unit) != own && self.sees(self.clock.acting, &self.units[unit]))
    }

    /// The positions that these units can assault now: next door, held by enemies in sight.
    #[must_use]
    pub fn assaultable(&self, data: &GameData, units: &[usize]) -> Vec<Hex> {
        if self.clock.phase != Phase::Advance {
            return Vec::new();
        }
        let Ok(reach) = self.reach(data, units) else {
            return Vec::new();
        };
        let stops = reach.stops().iter().copied();
        stops.filter(|hex| self.shows_enemy(*hex)).collect()
    }

    /// The hexagons where the acting side has entered among enemies: they fight when the phase ends.
    #[must_use]
    pub fn assaulted(&self) -> Vec<Hex> {
        let own = self.teams[self.clock.acting];
        let ours = (0..self.units.len())
            .filter(|unit| self.units[*unit].state != State::Lost && self.team(*unit) == own)
            .map(|unit| self.units[unit].hex);
        let mut hexes: Vec<Hex> = ours.filter(|hex| self.shows_enemy(*hex)).collect();
        hexes.sort_unstable();
        hexes.dedup();
        hexes
    }

    /// The chance of these units to take a position by assault, in percent, from what their side
    /// knows: the fight is imagined many times, with other dice than the real ones.
    #[must_use]
    pub fn assault_chance(&self, data: &GameData, units: &[usize], to: Hex) -> Option<u8> {
        let own = self.teams[self.clock.acting];
        let mut dice = self.dice.aside();
        let mut known = self.imagined(&mut dice);
        let order = Order::Move {
            units: units.to_vec(),
            to,
        };
        let Ok(Event::Moved { .. }) = known.apply(data, order) else {
            return None;
        };
        // The other fights change nothing here.
        for unit in &mut known.units {
            if unit.hex != to {
                unit.state = State::Lost;
            }
        }
        let wins = (0..REHEARSALS).filter(|_| {
            let mut battle = known.clone();
            battle.dice = dice.split();
            let fights = battle.close_combat(data);
            fights.iter().any(|fight| fight.hex == to && fight.winner == own)
        });
        u8::try_from(wins.count() as u32 * 100 / REHEARSALS).ok()
    }

    #[must_use]
    pub fn team(&self, unit: usize) -> u8 {
        self.teams[self.units[unit].side]
    }

    /// The units of a hexagon, seen or not.
    pub(crate) fn alive_at(&self, hex: Hex) -> impl Iterator<Item = usize> {
        (0..self.units.len())
            .filter(move |unit| self.units[*unit].hex == hex && self.units[*unit].state != State::Lost)
    }

    /// Fights wherever enemies share a hexagon.
    ///
    /// Each round, those who were there strike first. Broken units do not strike back. Those who
    /// lose men may give up and flee: see [`Battle::break_off`].
    pub(crate) fn close_combat(&mut self, data: &GameData) -> Vec<Fight> {
        let attackers = self.teams[self.clock.active];
        let mut hexes: Vec<Hex> = self.units.iter().map(|unit| unit.hex).collect();
        hexes.sort_unstable();
        hexes.dedup();
        let mut fights = Vec::new();
        for hex in hexes {
            let both = |battle: &Self| {
                let ours = battle.alive_at(hex).any(|unit| battle.team(unit) == attackers);
                ours && battle.alive_at(hex).any(|unit| battle.team(unit) != attackers)
            };
            if !both(self) {
                continue;
            }
            // Nobody stays in a vehicle to fight.
            for unit in self.units.iter_mut().filter(|unit| unit.hex == hex) {
                unit.aboard = None;
            }
            for _ in 0..ROUNDS {
                if self.strike(data, hex, |team| team != attackers) {
                    self.break_off(data, hex, |team| team == attackers);
                }
                if both(self) && self.strike(data, hex, |team| team == attackers) {
                    self.break_off(data, hex, |team| team != attackers);
                }
                if !both(self) {
                    break;
                }
            }
            let winner = self.alive_at(hex).next().map(|unit| self.team(unit));
            fights.extend(winner.map(|winner| Fight { hex, winner }));
        }
        fights
    }

    /// The units of some teams strike the others in the same hexagon. Whether they hurt them.
    fn strike(&mut self, data: &GameData, hex: Hex, strikers: impl Fn(u8) -> bool) -> bool {
        let power: u32 = self
            .alive_at(hex)
            .filter(|unit| strikers(self.team(*unit)) && self.units[*unit].state == State::Good)
            .map(|unit| self.strength(data, unit))
            .sum();
        if power == 0 || !self.dice.succeeds(STRIKE) {
            return false;
        }
        let worst = u8::try_from(power.div_ceil(FIRE_PER_LOSS)).unwrap_or(u8::MAX);
        for _ in 0..self.dice.up_to(worst) {
            let victims: Vec<usize> = self
                .alive_at(hex)
                .filter(|unit| !strikers(self.team(*unit)))
                .collect();
            let Some(count) = u8::try_from(victims.len()).ok().filter(|count| *count > 0) else {
                return true;
            };
            let victim = victims[usize::from(self.dice.up_to(count)) - 1];
            // Grenades do not always stop a vehicle.
            let steel = self.steel(data, victim);
            if steel > 0 && self.dice.succeeds(steel) {
                continue;
            }
            let unit = &mut self.units[victim];
            unit.left -= 1;
            if unit.left == 0 {
                unit.state = State::Lost;
            }
        }
        true
    }

    /// Those who have just lost men in close combat hold if their steadiest unit does, twice as
    /// hard to do against a stronger enemy. Otherwise
    /// they flee next door, broken. Those with nowhere to go are captured.
    fn break_off(&mut self, data: &GameData, hex: Hex, losers: impl Fn(u8) -> bool) {
        let units: Vec<usize> = self
            .alive_at(hex)
            .filter(|unit| losers(self.team(*unit)))
            .collect();
        let steady = units
            .iter()
            .filter(|unit| self.units[**unit].state == State::Good);
        let morale = steady.map(|unit| self.morale(data, *unit)).max();
        let power = |own: bool| -> u32 {
            self.alive_at(hex)
                .filter(|unit| losers(self.team(*unit)) == own && self.units[*unit].state == State::Good)
                .map(|unit| self.strength(data, unit))
                .sum()
        };
        // A camp with a leader fights on until it has lost half of its men.
        if units.iter().any(|unit| self.is_firm(data, *unit)) {
            return;
        }
        let odds = if power(true) < power(false) { 5 } else { 10 };
        if self.dice.succeeds((morale.unwrap_or(0) * odds).min(100)) {
            return;
        }
        for unit in units {
            let own = self.team(unit);
            let refuge = hex
                .neighbours()
                .filter(|next| self.fits(data, &[unit], *next) && !self.too_steep(data, &[unit], *next))
                .filter(|next| {
                    self.alive_at(*next).all(|other| self.team(other) == own)
                        && self.alive_at(*next).count() < STACK_LIMIT
                })
                .max_by_key(|next| (self.cover(data, *next), *next));
            let unit = &mut self.units[unit];
            unit.state = State::Broken;
            if let Some(refuge) = refuge {
                unit.hex = refuge;
            } else {
                unit.state = State::Lost;
                unit.left = 0;
            }
        }
    }

    /// The chance of a vehicle to resist a blow in close combat, in percent. None on foot.
    pub(crate) fn steel(&self, data: &GameData, unit: usize) -> u8 {
        data.units[&self.units[unit].kind]
            .armour
            .map_or(0, |armour| (30 + 10 * armour.side.min(5)).min(80))
    }

    /// The firepower of a unit with the men it has left, in tenths.
    pub(crate) fn strength(&self, data: &GameData, unit: usize) -> u32 {
        let unit = &self.units[unit];
        let kind = &data.units[&unit.kind];
        u32::from(kind.fire) * 10 * u32::from(unit.left) / u32::from(kind.strength)
    }

    /// An objective belongs to the last team that was alone on it.
    pub(crate) fn occupy(&mut self, data: &GameData) {
        for number in 0..self.objectives.len() {
            let hex = self.objectives[number].0;
            // Nobody holds the ground from a helicopter.
            let flies = |unit: usize| data.units[&self.units[unit].kind].flies;
            let above = |unit: usize| flies(unit) || self.units[unit].aboard.is_some_and(flies);
            let civilian = |unit: usize| data.units[&self.units[unit].kind].civilian;
            let there = self
                .alive_at(hex)
                .filter(|unit| !above(*unit) && !civilian(*unit));
            let teams: Vec<u8> = there.map(|unit| self.team(unit)).collect();
            if let Some(first) = teams.first()
                && teams.iter().all(|team| team == first)
            {
                self.objectives[number].1 = Some(*first);
            }
        }
    }

    /// Once the battle is over: whether the attackers have won. They must hold every objective,
    /// or be the only ones left.
    #[must_use]
    pub fn attackers_won(&self) -> Option<bool> {
        self.is_over().then(|| {
            self.last_team()
                .map_or_else(|| self.holds_all(self.attacker), |team| team == self.attacker)
        })
    }

    /// Whether a team holds every objective.
    pub(crate) fn holds_all(&self, team: u8) -> bool {
        self.objectives.iter().all(|(_, holder)| *holder == Some(team))
    }

    /// The only team with units left or expected, if there is only one.
    pub(crate) fn last_team(&self) -> Option<u8> {
        let mut teams = (0..self.units.len())
            .filter(|unit| self.units[*unit].state != State::Lost)
            .map(|unit| self.team(unit))
            .chain(self.arrivals.iter().map(|arrival| self.teams[arrival.unit.side]));
        let first = teams.next()?;
        teams.all(|team| team == first).then_some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Refusal;
    use crate::map::parse_position;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The test scenario at the first advance phase, with French squads 0 and 1 in F4.
    fn advancing(seed: u64) -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], seed);
        while battle.clock.phase != Phase::Advance {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        battle.units[0].hex = at("F4");
        battle.units[1].hex = at("F4");
        (data, battle)
    }

    fn go(units: &[usize], to: &str) -> Order {
        Order::Move {
            units: units.to_vec(),
            to: at(to),
        }
    }

    #[test]
    fn units_advance_by_one_hexagon_only() {
        let (data, mut battle) = advancing(1);
        let reach = battle.reach(&data, &[0]).expect("reach");
        assert_eq!(reach.stops().len(), 6);
        assert!(reach.cost(at("G5")).is_some(), "even held by enemies");
        battle.apply(&data, go(&[0], "F3")).expect("advance");
        assert_eq!(battle.apply(&data, go(&[0], "F2")), Err(Refusal::TooFar));
    }

    #[test]
    fn the_chance_of_an_assault_is_known_before_it() {
        let (mut data, mut battle) = advancing(1);
        // Squads 6 and 7 hold G5; one of them is broken.
        battle.units[7].state = State::Broken;
        assert_eq!(battle.assaultable(&data, &[0, 1]), [at("G5")]);
        let before = battle.clone();
        let both = battle.assault_chance(&data, &[0, 1], at("G5")).expect("possible");
        let alone = battle.assault_chance(&data, &[0], at("G5")).expect("possible");
        assert_eq!(battle, before, "only imagined");
        assert!(
            // 26 and 58 in 600 real fights.
            (18..35).contains(&alone) && (50..67).contains(&both),
            "{alone} then {both}"
        );
        assert_eq!(battle.assault_chance(&data, &[0], at("G7")), None, "too far");

        battle.apply(&data, go(&[0], "G5")).expect("assault");
        assert_eq!(battle.assaulted(), [at("G5")]);
        assert_eq!(
            battle.assaultable(&data, &[1]),
            [at("G5")],
            "the other one can follow"
        );

        let kind = battle.units[1].kind.clone();
        data.units.get_mut(&kind).expect("its kind").civilian = true;
        assert!(
            battle.assaultable(&data, &[1]).is_empty(),
            "a civilian does not fight"
        );
        battle.clock.phase = Phase::Movement;
        assert!(before.assaulted().is_empty() && battle.assaultable(&data, &[0]).is_empty());
    }

    #[test]
    fn a_civilian_takes_no_objective() {
        let (mut data, mut battle) = advancing(1);
        let kind = battle.units[0].kind.clone();
        for unit in &mut battle.units {
            if unit.side == 1 {
                unit.state = State::Lost;
            }
        }
        for (civilian, holder) in [(true, Some(2)), (false, Some(1))] {
            data.units.get_mut(&kind).expect("its kind").civilian = civilian;
            battle.units[0].hex = at("G5");
            battle.occupy(&data);
            assert_eq!(battle.objectives[0].1, holder);
        }
    }

    #[test]
    fn close_combat_leaves_one_team() {
        let mut wins = 0;
        for seed in 0..100 {
            let (data, mut battle) = advancing(seed);
            // Squads 6 and 7 hold G5; one of them is broken.
            battle.units[7].state = State::Broken;
            battle.apply(&data, go(&[0, 1], "G5")).expect("assault");
            assert_eq!(battle.objectives[0], (at("G5"), Some(2)), "still disputed");
            let Ok(Event::PhaseBegan { fights, .. }) = battle.apply(&data, Order::EndPhase) else {
                panic!("no close combat");
            };
            assert_eq!((fights.len(), fights[0].hex), (1, at("G5")));
            let left: Vec<u8> = battle.alive_at(at("G5")).map(|unit| battle.team(unit)).collect();
            assert!(!left.is_empty() && left.iter().all(|team| *team == fights[0].winner));
            assert_eq!(battle.objectives[0].1, Some(fights[0].winner));
            wins += u32::from(fights[0].winner == 1);
        }
        assert!((60..100).contains(&wins), "two against one: {wins}");
    }

    #[test]
    fn attackers_win_with_every_objective() {
        let (data, mut battle) = advancing(1);
        assert_eq!(battle.attackers_won(), None, "not over yet");
        while !battle.is_over() {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.attackers_won(), Some(false));
        battle.objectives[0].1 = Some(1);
        assert_eq!(battle.attackers_won(), Some(false), "one is not enough");
        battle.objectives[1].1 = Some(1);
        assert_eq!(battle.attackers_won(), Some(true));
    }

    #[test]
    fn a_team_without_units_loses_at_once() {
        for (lost, attackers_won) in [(1, true), (0, false)] {
            let (_, mut battle) = advancing(1);
            for unit in &mut battle.units {
                if unit.side == lost {
                    unit.state = State::Lost;
                }
            }
            assert!(battle.is_over());
            assert_eq!(battle.attackers_won(), Some(attackers_won));
        }
    }

    /// The attackers, alone, one objective short.
    fn alone() -> (GameData, Battle) {
        let (data, mut battle) = advancing(1);
        assert_eq!(battle.apply(&data, Order::Pursue), Err(Refusal::Over), "not won");
        for unit in &mut battle.units {
            if unit.side == 1 {
                unit.state = State::Lost;
            }
        }
        battle.objectives[1].1 = Some(1);
        assert!(battle.is_over() && battle.can_pursue());
        assert_eq!(battle.apply(&data, Order::EndPhase), Err(Refusal::Over));
        (data, battle)
    }

    #[test]
    fn the_only_ones_left_can_take_the_last_objectives() {
        let (data, mut battle) = alone();
        assert_eq!(battle.apply(&data, Order::Pursue), Ok(Event::Pursued));
        assert_eq!((battle.is_over(), battle.attackers_won()), (false, None));
        assert_eq!(
            battle.apply(&data, Order::Pursue),
            Err(Refusal::Over),
            "only once"
        );
        battle.apply(&data, go(&[0], "G5")).expect("the flag");
        assert!(battle.is_over(), "every objective is held");
        assert_eq!(battle.attackers_won(), Some(true));
        assert!(!battle.can_pursue());
    }

    #[test]
    fn a_victory_is_kept_even_without_the_last_objectives() {
        let (data, mut battle) = alone();
        battle.apply(&data, Order::Pursue).expect("goes on");
        let turn = battle.clock.turn;
        while !battle.is_over() {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert!(turn < battle.turns && battle.clock.turn > battle.turns);
        assert!(!battle.holds_all(1));
        assert_eq!(battle.attackers_won(), Some(true));
        assert!(!battle.can_pursue(), "no time left");
    }

    #[test]
    fn the_beaten_flee_or_are_captured() {
        let (mut fled, mut captured) = (0, 0);
        for seed in 0..200 {
            let (data, mut battle) = advancing(seed);
            battle.apply(&data, go(&[0, 1], "G5")).expect("assault");
            battle.apply(&data, Order::EndPhase).expect("close combat");
            for unit in battle.units.iter().filter(|unit| unit.hex != at("G5")) {
                fled += u32::from(unit.state == State::Broken && unit.hex.distance(at("G5")) == 1);
            }
            // The same with every way out closed.
            let (data, mut battle) = advancing(seed);
            for (unit, next) in (2..6).zip(at("G5").neighbours().filter(|next| *next != at("F4"))) {
                battle.units[unit].hex = next;
            }
            let defenders: Vec<usize> = battle.alive_at(at("G5")).collect();
            battle.break_off(&data, at("G5"), |team| team == 2);
            captured += defenders
                .iter()
                .filter(|unit| battle.units[**unit].state == State::Lost)
                .count();
        }
        assert!(fled > 50, "{fled} units fled");
        assert!(captured <= 400, "{captured} captured");
    }
}
