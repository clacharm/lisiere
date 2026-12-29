//! A battle being played: the units on the map and the clock.

use crate::data::{GameData, Scenario};
use crate::hex::Hex;
use crate::map::parse_position;
use crate::turn::Clock;

/// How many units can share a hexagon.
pub const STACK_LIMIT: usize = 3;

/// A unit on the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleUnit {
    /// Key of its type.
    pub kind: String,
    /// Its side, numbered in playing order from 0.
    pub side: usize,
    /// Where it stands.
    pub hex: Hex,
}

/// The state of a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battle {
    /// Team of each side, in playing order.
    pub teams: Vec<u8>,
    /// Every unit on the map.
    pub units: Vec<BattleUnit>,
    /// Turn, side and phase.
    pub clock: Clock,
}

impl Battle {
    /// Sets up a scenario. Its positions are right once [`GameData`] is loaded.
    #[must_use]
    pub fn new(scenario: &Scenario) -> Self {
        let mut units = Vec::new();
        for (side, camp) in scenario.sides.iter().enumerate() {
            for placement in &camp.units {
                units.extend(placement.at.iter().filter_map(|position| {
                    Some(BattleUnit {
                        kind: placement.unit.clone(),
                        side,
                        hex: parse_position(position)?,
                    })
                }));
            }
        }
        Self {
            teams: scenario.sides.iter().map(|side| side.team).collect(),
            units,
            clock: Clock::start(),
        }
    }

    /// Whether a side sees a unit. The window and the computer player must both ask here.
    ///
    /// Always true for now; hidden enemies will come later.
    #[must_use]
    pub const fn sees(&self, _side: usize, _unit: &BattleUnit) -> bool {
        true
    }

    /// The units of a hexagon that a side sees.
    pub fn seen_at(&self, side: usize, hex: Hex) -> impl Iterator<Item = &BattleUnit> {
        self.units
            .iter()
            .filter(move |unit| unit.hex == hex && self.sees(side, unit))
    }

    /// Moves the clock to the next step.
    pub fn advance(&mut self) {
        self.clock = self.clock.advance(&self.teams);
    }
}

/// The scenario called `key`, or the first one, with its key.
#[must_use]
pub fn choose<'data>(data: &'data GameData, key: Option<&str>) -> Option<(&'data String, &'data Scenario)> {
    match key {
        Some(key) => data.scenarios.get_key_value(key),
        None => data.scenarios.first_key_value(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn a_scenario_is_set_up() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        assert_eq!(choose(&data, Some("unknown")), None);
        let (key, scenario) = choose(&data, None).expect("a scenario");
        assert_eq!(choose(&data, Some(key)), Some((key, scenario)));

        let mut battle = Battle::new(scenario);
        assert_eq!(
            (battle.units.len(), battle.teams.as_slice()),
            (9, [1, 2].as_slice())
        );
        let hex = parse_position("G5").expect("position");
        let seen: Vec<_> = battle
            .seen_at(0, hex)
            .map(|unit| (unit.side, unit.kind.as_str()))
            .collect();
        assert_eq!(seen, [(1, "german_rifle_squad"); 2]);
        battle.advance();
        assert_ne!(battle.clock, Clock::start());
    }
}
