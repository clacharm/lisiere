//! The computer player. It gives the same orders as a player, and only knows what its side sees.

use std::collections::BTreeMap;

use crate::battle::{Battle, Order, STACK_LIMIT, State};
use crate::data::GameData;
use crate::hex::Hex;
use crate::turn::Phase;

/// Below this value, a shot is not worth giving up a move.
const WORTH_STAYING: f32 = 0.35;
/// A move must improve the position by at least this much.
const WORTH_MOVING: f32 = 0.5;

impl Battle {
    /// What the computer does next for the side that acts. Ending the phase is always possible.
    #[must_use]
    pub fn decide(&self, data: &GameData) -> Order {
        let order = match self.clock.phase {
            Phase::PrepFire | Phase::DefensiveFire | Phase::AdvancingFire => self.best_shot(data),
            Phase::Movement => self.best_move(data),
            Phase::Advance => self.best_assault(data),
            Phase::Rally | Phase::Rout | Phase::CloseCombat => None,
        };
        order.unwrap_or(Order::EndPhase)
    }

    /// The units ready to obey, pile after pile.
    fn piles(&self) -> BTreeMap<Hex, Vec<usize>> {
        let mut piles: BTreeMap<Hex, Vec<usize>> = BTreeMap::new();
        for (number, unit) in self.units.iter().enumerate() {
            if unit.side == self.clock.acting && unit.state == State::Good {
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

    fn best_shot(&self, data: &GameData) -> Option<Order> {
        let (goals, attacking) = self.goals();
        let mut best: Option<(f32, Order)> = None;
        for (from, pile) in self.piles() {
            let precise = |unit: &usize| data.units[&self.units[*unit].kind].precise;
            let (alone, together): (Vec<usize>, Vec<usize>) = pile.into_iter().partition(precise);
            // Before moving, fast units keep their legs when there is an objective to take.
            let near = goals.iter().map(|goal| goal.distance(from)).min().unwrap_or(0);
            let staying = |unit: &usize| {
                let kind = &data.units[&self.units[*unit].kind];
                self.clock.phase != Phase::PrepFire || !attacking || kind.movement <= 5 || near <= 1
            };
            let together: Vec<usize> = together.into_iter().filter(staying).collect();
            let groups = alone.into_iter().map(|unit| vec![unit]).chain([together]);
            for group in groups {
                for (at, (units, threats)) in self.targets(data, &group) {
                    let value: f32 = threats
                        .iter()
                        .map(|threat| {
                            let target = &self.units[threat.unit];
                            let kind = &data.units[&target.kind];
                            let losses = f32::from(threat.chance) / 100.0 * f32::from(threat.worst + 1) / 2.0;
                            // Men who carry more fire are worth more.
                            losses * f32::from(kind.fire) / f32::from(kind.strength)
                        })
                        .sum();
                    let value = if goals.contains(&at) { value * 1.5 } else { value };
                    if self.clock.phase == Phase::PrepFire && value < WORTH_STAYING {
                        continue;
                    }
                    if best.as_ref().is_none_or(|(known, _)| value > *known) {
                        best = Some((value, Order::Fire { units, at }));
                    }
                }
            }
        }
        best.map(|(_, order)| order)
    }

    fn best_move(&self, data: &GameData) -> Option<Order> {
        let (goals, attacking) = self.goals();
        let mut best: Option<(f32, Order)> = None;
        for (from, pile) in self.piles() {
            for unit in &pile {
                // The last one on an objective stays.
                if self.units[*unit].moved || pile.len() == 1 && self.is_objective(from) {
                    continue;
                }
                let Ok(reach) = self.reach(data, &[*unit]) else {
                    continue;
                };
                let stay = self.position(data, *unit, from, &goals, attacking);
                for to in reach.stops() {
                    let gain = self.position(data, *unit, *to, &goals, attacking) - stay;
                    if gain > WORTH_MOVING && best.as_ref().is_none_or(|(known, _)| gain > *known) {
                        let units = vec![*unit];
                        best = Some((gain, Order::Move { units, to: *to }));
                    }
                }
            }
        }
        best.map(|(_, order)| order)
    }

    fn is_objective(&self, hex: Hex) -> bool {
        self.objectives.iter().any(|(objective, _)| *objective == hex)
    }

    /// How good a hexagon is for a unit: near the objectives, covered, and with someone to fire at.
    fn position(&self, data: &GameData, unit: usize, hex: Hex, goals: &[Hex], attacking: bool) -> f32 {
        let kind = &data.units[&self.units[unit].kind];
        let cover = data.maps[&self.map]
            .terrain(hex)
            .map_or(0, |terrain| data.terrains[terrain].cover);
        let near = goals.iter().map(|goal| goal.distance(hex)).min().unwrap_or(0);
        // Those with a long range support from behind.
        let place = if kind.range > 5 { 3 } else { 0 };
        let far = near.saturating_sub(place) as f32;
        let mut score = f32::from(cover) * 0.8 - far * if attacking { 1.4 } else { 0.5 };
        if near == 0 {
            score += 2.0;
        }
        let mut danger = 0.0;
        let mut target = false;
        for enemy in self.known_enemies() {
            let there = &self.units[enemy];
            let range = there.hex.distance(hex);
            let theirs = u32::from(data.units[&there.kind].range);
            if range > theirs.max(u32::from(kind.range)) || !self.in_sight(data, there.hex, hex) {
                continue;
            }
            target |= range <= u32::from(kind.range);
            if there.state == State::Good && range <= theirs {
                danger += self.strength(data, enemy) as f32 / 10.0;
            }
        }
        score - danger * 0.12 / (1.0 + f32::from(cover) * 0.5) + if target { 1.0 } else { 0.0 }
    }

    /// Enters a hexagon next door: a free objective, or enemies weaker than the assailants.
    fn best_assault(&self, data: &GameData) -> Option<Order> {
        let (goals, attacking) = self.goals();
        for (from, pile) in self.piles() {
            if self.is_objective(from) {
                continue;
            }
            let assailants: Vec<usize> = pile
                .into_iter()
                .filter(|unit| {
                    // Marksmen and machine guns are not made for this.
                    self.units[*unit].spent == 0 && data.units[&self.units[*unit].kind].range <= 6
                })
                .collect();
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
                    .map(|unit| self.strength(data, *unit))
                    .sum();
                let free = enemies.is_empty() && attacking && goals.contains(to);
                if free || !enemies.is_empty() && power * 10 > resistance * 11 {
                    debug_assert!(assailants.len() <= STACK_LIMIT);
                    return Some(Order::Move {
                        units: assailants,
                        to: *to,
                    });
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::parse_position;
    use std::path::Path;

    fn load(folder: &str) -> GameData {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).expect("data folder")
    }

    #[test]
    fn the_computer_plays_whole_battles_by_the_rules() {
        for folder in ["tests/data", "../../data"] {
            let data = load(folder);
            for (key, scenario) in &data.scenarios {
                for seed in 0..5 {
                    let mut battle = Battle::new(&data, scenario, seed);
                    for _ in 0..5_000 {
                        if battle.is_over() {
                            break;
                        }
                        let order = battle.decide(&data);
                        assert!(battle.apply(&data, order.clone()).is_ok(), "{key}: {order:?}");
                    }
                    assert!(battle.attackers_won().is_some(), "{key} never ends");
                    assert!(
                        battle
                            .orders
                            .iter()
                            .any(|order| matches!(order, Order::Fire { .. }))
                    );
                    assert!(
                        battle
                            .orders
                            .iter()
                            .any(|order| matches!(order, Order::Move { .. }))
                    );
                }
            }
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
        let before = battle.decide(&data);
        battle.units[hidden].hex = parse_position("H9").expect("H9");
        assert_eq!(battle.decide(&data), before);
        assert!(battle.known_enemies().all(|unit| unit != hidden));
    }
}
