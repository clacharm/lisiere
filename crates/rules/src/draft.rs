//! Making scenarios: what an editor changes in them, and their files.
//!
//! An editor never has to know what is allowed: [`GameData::change`] refuses what the checks of the
//! data folder would complain about.

use crate::data::{
    AirSupport, Control, GameData, Laid, Objective, Obstacle, Placement, Scenario, ScenarioSide, Text,
};

use crate::hex::Hex;
use crate::map::{parse_position, position_name};

/// How many sides a battle can have.
pub const SIDES: std::ops::RangeInclusive<usize> = 2..=4;

fn french(text: impl Into<String>) -> Text {
    Text {
        fr: text.into(),
        en: None,
    }
}

impl ScenarioSide {
    /// A side with nobody yet. The first ones are for a player.
    fn empty(name: &str, nation: &str, team: u8) -> Self {
        Self {
            name: french(name),
            nation: nation.into(),
            team,
            control: if team == 1 {
                Control::Human
            } else {
                Control::Computer
            },
            flares: 0,
            units: Vec::new(),
            air: Vec::new(),
            works: Vec::new(),
        }
    }
}

impl Scenario {
    /// A battle to fill: two sides against each other, given by their names and their nations. The
    /// first one attacks.
    #[must_use]
    pub fn blank(name: &str, map: &str, sides: [(&str, &str); 2]) -> Self {
        let sides = (1..).zip(sides);
        Self {
            name: french(name),
            briefing: french(""),
            map: map.into(),
            turns: 10,
            night: 0,
            attacker: 1,
            sides: sides
                .map(|(team, (name, nation))| ScenarioSide::empty(name, nation, team))
                .collect(),
            objectives: Vec::new(),
        }
    }

    /// The text of its file, that [`GameData::read_scenario`] reads back.
    ///
    /// # Errors
    /// It cannot be written.
    pub fn to_file(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|error| error.to_string())
    }

    /// Adds a side, in a team of its own.
    pub fn add_side(&mut self, name: &str, nation: &str) {
        let free = (1..=u8::MAX).find(|team| self.sides.iter().all(|side| side.team != *team));
        self.sides
            .push(ScenarioSide::empty(name, nation, free.unwrap_or(u8::MAX)));
    }

    /// Takes a side out, with everything it has.
    pub fn remove_side(&mut self, side: usize) {
        if side < self.sides.len() {
            self.sides.remove(side);
            self.keep_attacker(None);
        }
    }

    /// Puts a side in another team. Alone in the attacking team, it goes on attacking.
    pub fn set_team(&mut self, side: usize, team: u8) {
        if let Some(camp) = self.sides.get_mut(side) {
            let before = std::mem::replace(&mut camp.team, team);
            self.keep_attacker((before == self.attacker).then_some(team));
        }
    }

    /// Finds another attacker when nobody is left in its team.
    fn keep_attacker(&mut self, heir: Option<u8>) {
        if self.sides.iter().all(|side| side.team != self.attacker) {
            let first = self.sides.first().map(|side| side.team);
            self.attacker = heir.or(first).unwrap_or(self.attacker);
        }
    }

    /// Gives another nation to a side. Its units belonged to the old one: they go.
    pub fn set_nation(&mut self, side: usize, nation: &str) {
        if let Some(camp) = self.sides.get_mut(side).filter(|camp| camp.nation != nation) {
            camp.nation = nation.into();
            camp.units.clear();
        }
    }

    /// Adds a unit, there from the start on turn 1.
    pub fn put_unit(&mut self, side: usize, unit: &str, turn: u32, at: &str) {
        let Some(camp) = self.sides.get_mut(side) else {
            return;
        };
        let same = |placement: &&mut Placement| {
            placement.unit == unit && placement.turn == turn && !placement.aboard
        };
        match camp.units.iter_mut().find(same) {
            Some(placement) => placement.at.push(at.into()),
            None => camp.units.push(Placement {
                unit: unit.into(),
                at: vec![at.into()],
                turn,
                aboard: false,
            }),
        }
    }

    /// Takes away one of the units that arrive on a hexagon at this turn. Whether there was one.
    pub fn take_unit(&mut self, turn: u32, at: &str) -> bool {
        for camp in self.sides.iter_mut().rev() {
            let mut placements = camp.units.iter_mut().enumerate().rev();
            let found = placements.find_map(|(rank, placement)| {
                let place = placement.at.iter().rposition(|place| place == at)?;
                (placement.turn == turn).then(|| {
                    placement.at.remove(place);
                    rank
                })
            });
            if let Some(rank) = found {
                if camp.units[rank].at.is_empty() {
                    camp.units.remove(rank);
                }
                return true;
            }
        }
        false
    }

    /// Whether a side has laid this obstacle there.
    #[must_use]
    pub fn has_laid(&self, side: usize, kind: Obstacle, at: &str) -> bool {
        self.sides.get(side).is_some_and(|camp| {
            let mut works = camp.works.iter();
            works.any(|laid| laid.kind == kind && laid.at.iter().any(|place| place == at))
        })
    }

    /// Lays an obstacle.
    pub fn lay(&mut self, side: usize, kind: Obstacle, at: &str) {
        if self.has_laid(side, kind, at) {
            return;
        }
        let Some(camp) = self.sides.get_mut(side) else {
            return;
        };
        match camp.works.iter_mut().find(|laid| laid.kind == kind) {
            Some(laid) => laid.at.push(at.into()),
            None => camp.works.push(Laid {
                kind,
                at: vec![at.into()],
            }),
        }
    }

    /// Takes away the obstacles of a hexagon, whoever laid them. Whether there were some.
    pub fn clear_works(&mut self, at: &str) -> bool {
        let mut found = false;
        for camp in &mut self.sides {
            for laid in &mut camp.works {
                let before = laid.at.len();
                laid.at.retain(|place| place != at);
                found |= laid.at.len() < before;
            }
            camp.works.retain(|laid| !laid.at.is_empty());
        }
        found
    }

    /// Adds an objective, or takes away the one already there.
    pub fn toggle_objective(&mut self, name: &str, at: &str) {
        let before = self.objectives.len();
        self.objectives.retain(|objective| objective.at != at);
        if self.objectives.len() == before {
            self.objectives.push(Objective {
                name: french(name),
                at: at.into(),
            });
        }
    }

    /// The aircraft of this type that a side can call, and from which turn.
    #[must_use]
    pub fn air(&self, side: usize, aircraft: &str) -> (u8, u32) {
        let camp = self.sides.get(side);
        let found = camp.and_then(|camp| camp.air.iter().find(|air| air.aircraft == aircraft));
        found.map_or((0, 1), |air| (air.count, air.turn))
    }

    /// Gives aircraft of a type to a side, or takes them away with 0.
    pub fn set_air(&mut self, side: usize, aircraft: &str, count: u8, turn: u32) {
        let Some(camp) = self.sides.get_mut(side) else {
            return;
        };
        let place = camp.air.iter().position(|air| air.aircraft == aircraft);
        match place {
            Some(place) if count == 0 => {
                camp.air.remove(place);
            }
            Some(place) => (camp.air[place].count, camp.air[place].turn) = (count, turn),
            None if count == 0 => {}
            None => camp.air.push(AirSupport {
                aircraft: aircraft.into(),
                count,
                turn,
            }),
        }
    }
}

impl GameData {
    /// Reads a scenario file from another folder. What it says is not checked: see
    /// [`GameData::scenario_problems`].
    ///
    /// # Errors
    /// It is not a scenario.
    pub fn read_scenario(text: &str) -> Result<Scenario, String> {
        toml::from_str(text).map_err(|error| error.to_string())
    }

    /// Changes a scenario, unless that would add a mistake to those it already has.
    ///
    /// # Errors
    /// The new mistake. The scenario is then left as it was.
    pub fn change(&self, scenario: &mut Scenario, change: impl FnOnce(&mut Scenario)) -> Result<(), String> {
        let known = self.scenario_problems(scenario);
        let mut next = scenario.clone();
        change(&mut next);
        let mut problems = self.scenario_problems(&next).into_iter();
        match problems.find(|problem| !known.contains(problem)) {
            Some(problem) => Err(problem),
            None => {
                *scenario = next;
                Ok(())
            }
        }
    }

    /// Makes a scenario fit its map again once the map has changed: what can no longer stay where
    /// it is goes to the nearest hexagon that takes it. How many have moved, and how many found no
    /// room at all.
    pub fn refit(&self, scenario: &mut Scenario) -> (usize, usize) {
        if !self.maps.contains_key(&scenario.map) {
            return (0, 0);
        }
        let old = scenario.clone();
        for side in &mut scenario.sides {
            side.units.iter_mut().for_each(|placement| placement.at.clear());
            side.works.iter_mut().for_each(|laid| laid.at.clear());
        }
        scenario.objectives.clear();
        let mut count = (0, 0);
        // Boats first: their passengers come aboard.
        let boat = |placement: &Placement| {
            self.units
                .get(&placement.unit)
                .is_some_and(|unit| unit.carries > 0)
        };
        for (number, side) in old.sides.iter().enumerate() {
            for (rank, placement) in side.units.iter().enumerate().filter(|(_, unit)| boat(unit)) {
                for at in &placement.at {
                    self.settle(scenario, at, &mut count, |next, at| {
                        next.sides[number].units[rank].at.push(at);
                    });
                }
            }
        }
        for (number, side) in old.sides.iter().enumerate() {
            for (rank, laid) in side.works.iter().enumerate() {
                for at in &laid.at {
                    self.settle(scenario, at, &mut count, |next, at| {
                        next.sides[number].works[rank].at.push(at);
                    });
                }
            }
            for (rank, placement) in side.units.iter().enumerate().filter(|(_, unit)| !boat(unit)) {
                for at in &placement.at {
                    self.settle(scenario, at, &mut count, |next, at| {
                        next.sides[number].units[rank].at.push(at);
                    });
                }
            }
        }
        for objective in &old.objectives {
            self.settle(scenario, &objective.at, &mut count, |next, at| {
                next.objectives.push(Objective {
                    name: objective.name.clone(),
                    at,
                });
            });
        }
        if count.1 > 0 {
            for side in &mut scenario.sides {
                side.units.retain(|placement| !placement.at.is_empty());
                side.works.retain(|laid| !laid.at.is_empty());
            }
        }
        count
    }

    /// Puts something down there, or as near as possible.
    fn settle(
        &self,
        scenario: &mut Scenario,
        at: &str,
        (moved, lost): &mut (usize, usize),
        put: impl Fn(&mut Scenario, String),
    ) {
        if self.change(scenario, |next| put(next, at.into())).is_ok() {
            return;
        }
        let map = &self.maps[&scenario.map];
        let from = parse_position(at).unwrap_or(Hex::new(0, 0));
        let mut near: Vec<Hex> = map.hexes().map(|(hex, _)| hex).collect();
        near.sort_by_key(|hex| from.distance(*hex));
        let found = near.into_iter().filter_map(position_name).any(|place| {
            // Two objectives never share a hexagon.
            let taken = scenario.objectives.iter().any(|objective| objective.at == place);
            !taken && self.change(scenario, |next| put(next, place)).is_ok()
        });
        *(if found { moved } else { lost }) += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn data() -> GameData {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        GameData::load(&folder).expect("data folder")
    }

    fn blank() -> Scenario {
        Scenario::blank("Essai", "crossing", [("A", "usa"), ("B", "germany")])
    }

    #[test]
    fn every_scenario_of_the_game_is_written_and_read_back() {
        let data = data();
        assert!(!data.scenarios.is_empty());
        for (key, scenario) in &data.scenarios {
            let file = scenario.to_file().expect(key);
            assert_eq!(GameData::read_scenario(&file).as_ref(), Ok(scenario), "{file}");
        }
        let mut odd = blank();
        odd.name.fr = "« L'été » \"\\ \u{301}\n'''".into();
        let file = odd.to_file().expect("written");
        assert_eq!(GameData::read_scenario(&file), Ok(odd));
        assert!(GameData::read_scenario("turns = 3").is_err());
    }

    #[test]
    fn a_blank_scenario_is_filled_until_it_is_sound() {
        let (data, mut scenario) = (data(), blank());
        assert_eq!(data.scenario_problems(&scenario).len(), 3, "nobody, no objective");
        for (side, unit, at) in [(0, "us_assault", "A1"), (1, "german_leader", "AD20")] {
            data.change(&mut scenario, |new| new.put_unit(side, unit, 1, at))
                .expect(at);
        }
        data.change(&mut scenario, |new| new.toggle_objective("Le coin", "AD1"))
            .expect("an objective");
        assert_eq!(data.scenario_problems(&scenario), Vec::<String>::new());
        scenario.toggle_objective("", "AD1");
        assert!(scenario.objectives.is_empty(), "the second time takes it away");
    }

    #[test]
    fn what_would_be_a_mistake_is_refused() {
        let (data, mut scenario) = (data(), blank());
        let water = data.maps["crossing"]
            .hexes()
            .find(|(_, key)| *key == "water")
            .and_then(|(hex, _)| crate::map::position_name(hex))
            .expect("a river");
        for _ in 0..3 {
            data.change(&mut scenario, |new| new.put_unit(0, "us_assault", 1, "A1"))
                .expect("room for three");
        }
        let before = scenario.clone();
        let mut refused = |change: &dyn Fn(&mut Scenario), expected: &str| {
            let why = data.change(&mut scenario, |new| change(new)).expect_err(expected);
            assert!(why.contains(expected), "{why}");
            assert_eq!(scenario, before);
        };
        refused(&|new| new.put_unit(0, "us_leader", 1, "A1"), "plus de 3");
        refused(&|new| new.put_unit(1, "german_leader", 1, "A1"), "ennemi");
        refused(&|new| new.put_unit(0, "us_leader", 1, &water), "dans l'eau");
        refused(&|new| new.put_unit(0, "us_leader", 11, "B1"), "tour 11");
        refused(&|new| new.lay(0, Obstacle::Wire, &water), "dans l'eau");
        refused(&|new| new.toggle_objective("Le gué", &water), "dans l'eau");
        refused(&|new| new.set_team(1, 1), "la même équipe");
        refused(&|new| new.set_air(0, "stuka", 1, 11), "jamais");
        // Another turn is another pile.
        data.change(&mut scenario, |new| new.put_unit(1, "german_leader", 2, "A1"))
            .expect("they will have moved");
    }

    #[test]
    fn a_scenario_fits_its_map_again_after_it_has_changed() {
        let mut data = data();
        for scenario in data.scenarios.clone().values() {
            let mut same = scenario.clone();
            assert_eq!(data.refit(&mut same), (0, 0));
            assert_eq!(same, *scenario, "nothing moves without a reason");
        }
        let mut scenario = blank();
        for _ in 0..3 {
            scenario.put_unit(0, "us_assault", 1, "AD20");
        }
        scenario.put_unit(1, "german_leader", 1, "B2");
        scenario.lay(1, Obstacle::Wire, "AD19");
        scenario.toggle_objective("Le coin", "AC20");
        // A smaller map, with water where the leader was.
        let mut terrains: Vec<String> = vec!["open".into(); 100];
        terrains[11] = "water".into();
        let rows = terrains.chunks(10).map(<[String]>::to_vec).collect();
        let map = crate::map::Map::from_rows(french("Petite"), rows, vec![0; 100], &data.terrains);
        data.maps.insert("crossing".into(), map);
        assert_eq!(data.refit(&mut scenario), (6, 0));
        assert_eq!(data.scenario_problems(&scenario), Vec::<String>::new());
        assert_eq!(scenario.sides[0].units[0].at.len(), 3);
        assert_eq!(scenario.objectives.len(), 1);
    }

    #[test]
    fn units_are_grouped_and_taken_one_by_one() {
        let mut scenario = blank();
        for (unit, turn, at) in [
            ("us_assault", 1, "A1"),
            ("us_assault", 1, "A1"),
            ("us_leader", 1, "A1"),
            ("us_assault", 2, "A1"),
        ] {
            scenario.put_unit(0, unit, turn, at);
        }
        scenario.put_unit(9, "us_leader", 1, "A1");
        assert_eq!(scenario.sides[0].units.len(), 3);
        assert!(scenario.take_unit(1, "A1"));
        assert_eq!(scenario.sides[0].units.len(), 2, "the leader, put last");
        assert!(scenario.take_unit(1, "A1") && scenario.take_unit(1, "A1"));
        assert!(!scenario.take_unit(1, "A1") && !scenario.take_unit(2, "A2"));
        assert_eq!(scenario.sides[0].units[0].turn, 2);
    }

    #[test]
    fn obstacles_and_aircraft_come_and_go() {
        let mut scenario = blank();
        scenario.lay(1, Obstacle::Wire, "C3");
        scenario.lay(1, Obstacle::Wire, "C3");
        scenario.lay(1, Obstacle::Wire, "C4");
        scenario.lay(1, Obstacle::Mines, "C3");
        assert_eq!(scenario.sides[1].works[0].at, ["C3", "C4"]);
        assert!(!scenario.has_laid(0, Obstacle::Wire, "C3"));
        assert!(scenario.clear_works("C3") && !scenario.clear_works("C3"));
        assert_eq!(scenario.sides[1].works.len(), 1, "no empty list stays");
        scenario.set_air(0, "stuka", 0, 1);
        scenario.set_air(0, "stuka", 2, 1);
        scenario.set_air(0, "stuka", 2, 4);
        assert_eq!(
            (scenario.air(0, "stuka"), scenario.air(1, "stuka")),
            ((2, 4), (0, 1))
        );
        scenario.set_air(0, "stuka", 0, 4);
        assert!(scenario.sides[0].air.is_empty());
    }

    #[test]
    fn somebody_always_attacks() {
        let mut scenario = blank();
        scenario.add_side("C", "italy");
        assert_eq!(scenario.sides[2].team, 3);
        scenario.set_team(0, 4);
        assert_eq!(scenario.attacker, 4, "it goes on attacking");
        scenario.set_team(1, 3);
        assert_eq!(scenario.attacker, 4);
        scenario.remove_side(0);
        scenario.remove_side(9);
        assert_eq!((scenario.sides.len(), scenario.attacker), (2, 3));
        scenario.put_unit(0, "german_leader", 1, "A1");
        scenario.set_nation(0, "germany");
        assert_eq!(scenario.sides[0].units.len(), 1, "nothing has changed");
        scenario.set_nation(0, "usa");
        assert!(scenario.sides[0].units.is_empty());
    }
}
