//! Hiding on order: discreet units and scouts give up their movement to disappear.

use crate::battle::{Battle, Refusal, State};
use crate::data::GameData;
use crate::divers::DIVING;
use crate::turn::Phase;

/// The chance of scouts to be spotted while they hide, in percent. Discreet units have their own.
const SCOUTS: u8 = 50;

impl Battle {
    /// Whether a unit hides on order, with something to hide behind.
    pub(crate) fn lies_low(&self, data: &GameData, unit: usize) -> bool {
        let hidden = self.cover(data, self.units[unit].hex) > 0 || self.is_swimming(data, unit);
        self.hiding.contains(&unit) && hidden
    }

    /// The chance of a unit to be spotted while it does nothing, in percent.
    pub(crate) fn quiet(&self, data: &GameData, unit: usize) -> u8 {
        if self.is_swimming(data, unit) {
            return DIVING;
        }
        let there = &self.units[unit];
        let bare = self.cover(data, there.hex) == 0;
        let stealth = data.units[&there.kind].stealth;
        stealth.map_or(SCOUTS, |stealth| {
            stealth.open.filter(|_| bare).unwrap_or(stealth.quiet)
        })
    }

    /// The chance of each unit to disappear now, in percent, from what its side knows.
    ///
    /// # Errors
    /// Why they cannot hide.
    pub fn can_lie_low(&self, data: &GameData, units: &[usize]) -> Result<u8, Refusal> {
        self.check(units)?;
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::NotHiding);
        }
        let mut chance = 100;
        for number in units {
            let unit = &self.units[*number];
            let kind = &data.units[&unit.kind];
            if unit.shots > 0 {
                return Err(Refusal::HasFired);
            }
            if unit.moved || unit.spent > 0 {
                return Err(Refusal::Tired);
            }
            let covered = self.cover(data, unit.hex) > 0;
            let able = match kind.stealth {
                Some(stealth) => covered || stealth.open.is_some(),
                None => covered && kind.reconnaissance,
            };
            if kind.is_vehicle() || !able || self.hiding.contains(number) {
                return Err(Refusal::NotHiding);
            }
            if unit.spotted {
                chance = chance.min(self.vanishing(data, *number, true));
            }
        }
        Ok(chance)
    }

    /// The chance of a spotted unit to disappear. Enemies next door see everything. `known`: only
    /// from the enemies that its side sees.
    fn vanishing(&self, data: &GameData, unit: usize, known: bool) -> u8 {
        let there = &self.units[unit];
        let enemies = self.units.iter().filter(|other| {
            other.state != State::Lost
                && self.teams[other.side] != self.teams[there.side]
                && (!known || self.sees(there.side, other))
                && self.in_sight(data, other.hex, there.hex)
        });
        match enemies.map(|enemy| enemy.hex.distance(there.hex)).min() {
            None => 100,
            Some(0 | 1) => 0,
            Some(_) => 100_u8.saturating_sub(self.quiet(data, unit)),
        }
    }

    /// Hides units that [`Battle::can_lie_low`] has allowed. They no longer move in this turn.
    /// Returns those that the enemy does not see.
    pub(crate) fn lie_low(&mut self, data: &GameData, units: &[usize]) -> Vec<usize> {
        for unit in units {
            self.hiding.insert(*unit);
            let left = self.movement_left(data, *unit);
            self.units[*unit].spent += left;
            if self.units[*unit].spotted {
                let chance = self.vanishing(data, *unit, false);
                self.units[*unit].spotted = !self.dice.succeeds(chance);
            }
        }
        let hidden = units.iter().copied();
        hidden.filter(|unit| !self.units[*unit].spotted).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use crate::map::parse_position;
    use std::path::Path;

    /// Slow to load: once for all the battles of a test.
    fn load() -> GameData {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        GameData::load(&folder).expect("data folder")
    }

    /// The farm in the first movement phase: unit 4 is a team of scouts, in a wood.
    fn moving(data: &GameData, seed: u64) -> Battle {
        let mut battle = Battle::new(data, &data.scenarios["farm"], seed);
        while battle.clock.phase != Phase::Movement {
            battle.apply(data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.units[4].kind, "french_flankers");
        assert!(battle.cover(data, battle.units[4].hex) > 0 && battle.units[4].spotted);
        battle
    }

    fn hide(unit: usize) -> Order {
        Order::Hide { units: vec![unit] }
    }

    /// Leaves a single enemy, there.
    fn watched_from(battle: &mut Battle, at: &str) {
        let mut enemies = battle.units.iter_mut().filter(|unit| unit.side == 1);
        enemies.next().expect("an enemy").hex = parse_position(at).expect("a hexagon");
        enemies.for_each(|unit| unit.state = State::Lost);
    }

    #[test]
    fn scouts_out_of_sight_disappear_for_sure_and_stay_there() {
        let data = load();
        let mut battle = moving(&data, 1);
        watched_from(&mut battle, "L2");
        battle.units[4].hex = parse_position("A9").expect("a hexagon");
        assert_eq!(battle.can_lie_low(&data, &[4]), Ok(100));
        assert_eq!(
            battle.apply(&data, hide(4)),
            Ok(Event::Hidden {
                units: vec![4],
                unseen: vec![4]
            })
        );
        assert!(!battle.units[4].spotted);
        assert_eq!(battle.movement_left(&data, 4), 0, "it does not move any more");
        assert_eq!(battle.apply(&data, hide(4)), Err(Refusal::Tired), "only once");
        // Nobody looks: it is still hidden in its next turn, where it can move again.
        for _ in 0..16 {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!((battle.clock.phase, battle.clock.active), (Phase::Movement, 0));
        assert!(!battle.units[4].spotted && battle.movement_left(&data, 4) > 0);
        let to = parse_position("B9").expect("a hexagon");
        battle
            .apply(&data, Order::Move { units: vec![4], to })
            .expect("a move");
        assert!(!battle.hiding.contains(&4), "moving ends it");
    }

    #[test]
    fn under_the_eyes_of_the_enemy_it_may_fail() {
        let data = load();
        let (mut hidden, mut spotted) = (0, 0);
        for seed in 0..100 {
            let mut battle = moving(&data, seed);
            battle.units[4].hex = parse_position("C3").expect("a hexagon");
            watched_from(&mut battle, "F4");
            assert_eq!(battle.can_lie_low(&data, &[4]), Ok(100 - SCOUTS));
            battle.apply(&data, hide(4)).expect("hides");
            if battle.units[4].spotted {
                spotted += 1;
            } else {
                hidden += 1;
            }
        }
        assert!(hidden > 30 && spotted > 30, "{hidden} and {spotted}");
        let mut battle = moving(&data, 1);
        battle.units[4].hex = parse_position("C3").expect("a hexagon");
        watched_from(&mut battle, "D3");
        assert_eq!(battle.can_lie_low(&data, &[4]), Ok(0), "next door");
    }

    #[test]
    fn only_discreet_units_that_have_done_nothing_hide_and_firing_ends_it() {
        let data = load();
        let mut battle = moving(&data, 1);
        let other = (0..9).find(|unit| battle.units[*unit].kind == "french_machine_gun");
        let other = other.expect("a machine gun");
        assert_eq!(battle.can_lie_low(&data, &[other]), Err(Refusal::NotHiding));
        battle.units[4].shots = 1;
        assert_eq!(battle.can_lie_low(&data, &[4]), Err(Refusal::HasFired));
        battle.units[4].shots = 0;
        let hex = battle.units[4].hex;
        battle.units[4].hex = parse_position("E5").expect("a hexagon");
        assert_eq!(
            battle.can_lie_low(&data, &[4]),
            Err(Refusal::NotHiding),
            "in the open"
        );
        battle.units[4].hex = hex;
        battle.apply(&data, hide(4)).expect("hides");
        battle.fire(&data, &[4], &[]);
        assert!(battle.units[4].spotted && !battle.hiding.contains(&4));
    }

    #[test]
    fn those_who_lie_low_are_harder_to_find() {
        let data = load();
        let mut found = [0, 0];
        for seed in 0..200 {
            for (rank, low) in [false, true].into_iter().enumerate() {
                let mut battle = moving(&data, seed);
                let sniper = (0..9).find(|unit| battle.units[*unit].kind == "french_raider_support");
                let sniper = sniper.expect("a raider");
                watched_from(&mut battle, "F4");
                battle.units[sniper].hex = parse_position("C3").expect("a hexagon");
                battle.units[sniper].spotted = false;
                if low {
                    battle.hiding.insert(sniper);
                }
                battle.search(&data);
                found[rank] += u32::from(battle.units[sniper].spotted);
            }
        }
        assert!(found[1] * 3 < found[0] * 2 && found[1] > 0, "{found:?}");
    }
}
