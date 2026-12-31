//! Commandos in the water: they swim, dive to disappear, and hide their rubber boats at the bottom.

use crate::battle::{Battle, Refusal, State};
use crate::data::{GameData, Unit};
use crate::hex::Hex;
use crate::turn::Phase;

/// Movement points to swim through a hexagon of deep water.
pub(crate) const SWIM: u8 = 3;
/// Movement points to blow a boat up again with bottles of air.
const BOTTLES: u8 = 1;
/// The chance to spot swimmers who do nothing, in percent.
pub(crate) const DIVING: u8 = 15;

impl Battle {
    /// Whether a unit is in deep water without a boat.
    pub(crate) fn is_swimming(&self, data: &GameData, unit: usize) -> bool {
        let there = &self.units[unit];
        let kind = &data.units[&there.kind];
        kind.swims && there.aboard.is_none() && self.at_sea(data, there.hex)
    }

    /// The rubber boats of the acting side in a hexagon.
    fn rubber_boats(&self, data: &GameData, hex: Hex) -> impl Iterator<Item = usize> {
        let mine = move |unit: &usize| {
            let there = &self.units[*unit];
            there.hex == hex
                && there.state != State::Lost
                && there.side == self.clock.acting
                && data.units[&there.kind].inflatable
        };
        (0..self.units.len()).filter(mine)
    }

    /// The boat that these swimmers can hide under the water now: an empty one, where they are.
    ///
    /// # Errors
    /// Why they cannot.
    pub fn can_sink(&self, data: &GameData, unit: usize) -> Result<usize, Refusal> {
        self.can_dive(data, unit)?;
        let hex = self.units[unit].hex;
        let mut boats = self.rubber_boats(data, hex);
        let free = |boat: &usize| {
            !self.sunk.contains(boat)
                && self.passengers(*boat).next().is_none()
                && self.units[*boat].shots == 0
        };
        boats.find(free).ok_or(Refusal::NoBoat)
    }

    /// The boat that these swimmers can bring back to the surface now, where they are.
    ///
    /// # Errors
    /// Why they cannot.
    pub fn can_raise(&self, data: &GameData, unit: usize) -> Result<usize, Refusal> {
        self.can_dive(data, unit)?;
        let hex = self.units[unit].hex;
        let mut boats = self.rubber_boats(data, hex);
        let boat = boats
            .find(|boat| self.sunk.contains(boat))
            .ok_or(Refusal::NoBoat)?;
        if self.movement_left(data, unit) < BOTTLES {
            return Err(Refusal::Tired);
        }
        Ok(boat)
    }

    fn can_dive(&self, data: &GameData, unit: usize) -> Result<(), Refusal> {
        self.check(&[unit])?;
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::NotLoading);
        }
        if self.units[unit].shots > 0 {
            return Err(Refusal::HasFired);
        }
        if self.is_swimming(data, unit) {
            Ok(())
        } else {
            Err(Refusal::NoBoat)
        }
    }

    /// Hides a boat under the water: nobody sees it, and it does nothing until it comes back.
    pub(crate) fn sink(&mut self, boat: usize) {
        self.sunk.insert(boat);
        self.units[boat].spotted = false;
    }

    /// Brings a boat back. It can leave at once.
    pub(crate) fn raise(&mut self, data: &GameData, unit: usize, boat: usize) {
        for diver in self.group(unit) {
            self.units[diver].spent += BOTTLES;
            self.units[diver].moved = true;
        }
        self.sunk.remove(&boat);
        self.units[boat].spent = 0;
        self.units[boat].spotted = true;
        self.uncover(data);
    }
}

impl Unit {
    /// Whether it runs aground on any bank that men can walk on, not only on a beach.
    pub(crate) const fn beaches_anywhere(&self) -> bool {
        self.inflatable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Order;
    use crate::data::Scenario;
    use crate::map::{Map, parse_position};
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// A river three hexagons wide between two meadows. Units 0 and 1 are commandos, 2 is their
    /// boat, 3 a team that does not swim.
    fn river() -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut data = GameData::load(&folder).expect("data folder");
        let rows = [
            "open", "open", "water", "water", "water", "open", "open", "open", "open",
        ];
        let rows = rows.map(|key| vec![key.to_string(); 10]).to_vec();
        let name = data.maps["farm"].name.clone();
        let mut map = Map::from_rows(name, rows, vec![0; 90], &data.terrains);
        map.survey(&data.terrains);
        data.maps.insert("river".into(), map);
        let mut scenario = Scenario::blank("Essai", "river", [("A", "france_modern"), ("B", "insurgents")]);
        for unit in ["frm_commando", "frm_commando", "frm_zodiac"] {
            scenario.put_unit(0, unit, 1, "C4");
        }
        scenario.put_unit(0, "frm_rifles", 1, "C2");
        scenario.put_unit(1, "ins_leader", 1, "J9");
        scenario.toggle_objective("La rive", "I8");
        assert_eq!(data.scenario_problems(&scenario), []);
        let mut battle = Battle::new(&data, &scenario, 1);
        moving(&data, &mut battle, 1);
        (data, battle)
    }

    fn moving(data: &GameData, battle: &mut Battle, turn: u32) {
        while battle.clock.turn != turn || battle.clock.phase != Phase::Movement || battle.clock.acting != 0 {
            battle.apply(data, Order::EndPhase).expect("next phase");
        }
    }

    fn go(unit: usize, to: &str) -> Order {
        Order::Move {
            units: vec![unit],
            to: at(to),
        }
    }

    #[test]
    fn commandos_swim_and_the_others_do_not() {
        let (data, mut battle) = river();
        battle.apply(&data, go(2, "C3")).expect("sail");
        battle
            .apply(&data, Order::Alight { carrier: 2 })
            .expect("overboard");
        assert!(battle.is_swimming(&data, 0));
        moving(&data, &mut battle, 2);
        let reach = battle.reach(&data, &[0]).expect("reach");
        assert_eq!(reach.cost(at("C4")), Some(SWIM));
        assert_eq!(reach.cost(at("C2")), Some(1), "the bank");
        assert_eq!(battle.reach(&data, &[3]).expect("reach").cost(at("C3")), None);
        assert_eq!(battle.reach(&data, &[0, 3]).err(), Some(Refusal::Apart));
    }

    #[test]
    fn a_rubber_boat_runs_aground_on_any_bank() {
        let (data, battle) = river();
        let reach = battle.reach(&data, &[2]).expect("reach");
        assert!(reach.cost(at("C6")).is_some());
        assert_eq!(reach.cost(at("C7")), None, "not across the meadow");
    }

    #[test]
    fn nobody_fires_while_swimming() {
        let (data, mut battle) = river();
        battle
            .apply(&data, Order::Alight { carrier: 2 })
            .expect("overboard");
        battle.units[4].hex = at("C6");
        battle.units[4].spotted = true;
        while battle.clock.phase != Phase::AdvancingFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.aim(&data, &[0], at("C6")).err(), Some(Refusal::Swimming));
    }

    #[test]
    fn a_boat_waits_under_water_and_leaves_in_the_same_turn() {
        let (data, mut battle) = river();
        let sink = Order::Sink { unit: 0, boat: 2 };
        assert!(battle.apply(&data, sink.clone()).is_err(), "still aboard");
        battle
            .apply(&data, Order::Alight { carrier: 2 })
            .expect("overboard");
        assert!(battle.apply(&data, Order::Raise { unit: 0, boat: 2 }).is_err());
        battle.apply(&data, sink).expect("sunk");
        battle.units[4].hex = at("C7");
        moving(&data, &mut battle, 2);
        assert!(!battle.sees(1, &battle.units[2]), "nobody finds it");
        assert_eq!(battle.reach(&data, &[2]).err(), Some(Refusal::Underwater));
        assert_eq!(battle.can_board(&data, &[0], 2), Err(Refusal::Underwater));
        battle
            .apply(&data, Order::Raise { unit: 0, boat: 2 })
            .expect("raised");
        battle
            .apply(
                &data,
                Order::Board {
                    units: vec![0, 1],
                    carrier: 2,
                },
            )
            .expect("aboard");
        battle.apply(&data, go(2, "H4")).expect("gone at once");
        assert_eq!(battle.units[0].hex, at("H4"));
        let mut again = Battle::new(&data, &data.scenarios["farm"], 1);
        again.sunk.insert(0);
        assert_ne!(again, Battle::new(&data, &data.scenarios["farm"], 1));
    }
}
