//! Boats: they carry units over deep water and run aground where they can put them down.

use crate::battle::{Arrival, Battle, BattleUnit, State};
use crate::data::{Closed, GameData, Unit};
use crate::divers::SWIM;
use crate::hex::Hex;
use crate::map::Ground;

impl Ground {
    /// Movement points for a boat: deep water and, for those that land units, the shores where
    /// they run aground.
    pub(crate) fn sail(self, boat: &Unit) -> Option<u8> {
        let bank = self.landing || boat.beaches_anywhere();
        (self.is_deep() || boat.carries > 0 && bank).then_some(1)
    }

    /// Movement points for one type of unit.
    pub(crate) fn enter(self, unit: &Unit) -> Option<u8> {
        if unit.flies {
            (self.closed != Some(Closed::All)).then_some(1)
        } else if unit.boat {
            self.sail(unit)
        } else {
            let swim = (unit.swims && self.is_deep()).then_some(SWIM);
            self.cost(unit.is_vehicle()).or(swim)
        }
    }
}

/// The room left in the boats of a hexagon.
#[derive(Debug, Default)]
pub(crate) struct Berths(Vec<(usize, u8, bool)>);

impl Berths {
    /// Adds a boat, known by its number.
    pub(crate) fn add(&mut self, number: usize, boat: &Unit) {
        self.0.push((number, boat.carries, boat.ferry));
        // Men leave the ferries to the vehicles.
        self.0.sort_by_key(|(_, _, ferry)| *ferry);
    }

    /// The boat that takes a unit, if there is room.
    pub(crate) fn take(&mut self, unit: &Unit) -> Option<usize> {
        let vehicle = unit.is_vehicle();
        let mut boats = self.0.iter_mut();
        let (number, room, _) = boats.find(|(_, room, ferry)| *room > 0 && (*ferry || !vehicle))?;
        *room -= 1;
        Some(*number)
    }
}

impl Battle {
    pub(crate) fn is_boat(&self, data: &GameData, unit: usize) -> bool {
        data.units[&self.units[unit].kind].boat
    }

    /// Whether a hexagon is deep water, where only boats go.
    pub(crate) fn at_sea(&self, data: &GameData, hex: Hex) -> bool {
        self.ground(data, hex).is_some_and(|ground| ground.is_deep())
    }

    /// Puts the units that start at sea aboard the boats of their hexagon, and `riders` aboard
    /// their vehicles.
    pub(crate) fn embark(&mut self, data: &GameData, riders: &[usize]) {
        for number in 0..self.units.len() {
            let BattleUnit { hex, side, .. } = self.units[number];
            let there = |unit: &BattleUnit| unit.hex == hex && unit.side == side;
            if data.units[&self.units[number].kind].carries == 0 {
                continue;
            }
            let sea = self.at_sea(data, hex);
            let mut berths = Berths::default();
            berths.add(number, &data.units[&self.units[number].kind]);
            for (rank, unit) in self.units.iter_mut().enumerate() {
                let kind = &data.units[&unit.kind];
                let waits = sea && !kind.boat && !kind.flies || riders.contains(&rank);
                if there(unit) && waits && unit.aboard.is_none() {
                    unit.aboard = berths.take(kind);
                }
            }
        }
    }

    /// The reinforcements that come aboard this boat: their places in the list.
    pub(crate) fn crew(&self, data: &GameData, boat: &Arrival, expected: &[Option<Arrival>]) -> Vec<usize> {
        let kind = &data.units[&boat.unit.kind];
        if kind.carries == 0 {
            return Vec::new();
        }
        let mut berths = Berths::default();
        berths.add(0, kind);
        let mut crew = Vec::new();
        let expected = expected.iter().enumerate();
        for (rank, other) in expected.filter_map(|(rank, other)| Some((rank, other.as_ref()?))) {
            let same = other.turn == boat.turn
                && other.unit.side == boat.unit.side
                && other.unit.hex == boat.unit.hex;
            let kind = &data.units[&other.unit.kind];
            if same && self.waits(data, other) && !kind.boat && berths.take(kind).is_some() {
                crew.push(rank);
            }
        }
        crew
    }

    /// Whether a reinforcement only comes aboard a vehicle.
    pub(crate) fn waits(&self, data: &GameData, arrival: &Arrival) -> bool {
        let kind = &data.units[&arrival.unit.kind];
        arrival.aboard || !kind.boat && !kind.flies && self.at_sea(data, arrival.unit.hex)
    }

    /// The nearest land for a unit whose boat has just sunk, next to it.
    pub(crate) fn ashore(&self, data: &GameData, unit: usize) -> Option<Hex> {
        let kind = &data.units[&self.units[unit].kind];
        let team = self.team(unit);
        let mut near = self.units[unit].hex.neighbours();
        near.find(|hex| {
            let ground = self.ground(data, *hex);
            // Nobody swims with a tank.
            !kind.is_vehicle()
                && ground.is_some_and(|ground| ground.enter(kind).is_some())
                && self.has_room(1, *hex)
                && self.alive_at(*hex).all(|other| self.team(other) == team)
        })
    }

    /// Whether the passengers of a vehicle can stand where it is.
    pub(crate) fn can_stand(&self, data: &GameData, carrier: usize) -> bool {
        let hex = self.units[carrier].hex;
        self.passengers(carrier)
            .all(|unit| self.units[unit].state == State::Lost || self.fits(data, &[unit], hex))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Order, Refusal};
    use crate::data::Scenario;
    use crate::fire::Threat;
    use crate::map::{Map, parse_position};
    use crate::turn::Phase;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// Eight rows: four of water, one of sand, then grass.
    fn landing() -> (GameData, Scenario) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut data = GameData::load(&folder).expect("data folder");
        let rows = ["water", "water", "water", "water", "sand", "open", "open", "open"];
        let rows = rows.map(|key| vec![key.to_string(); 10]).to_vec();
        let name = data.maps["farm"].name.clone();
        let mut map = Map::from_rows(name, rows, vec![0; 80], &data.terrains);
        map.survey(&data.terrains);
        data.maps.insert("shore".into(), map);
        let mut scenario = Scenario::blank("Essai", "shore", [("A", "usa"), ("B", "germany")]);
        for (unit, turn) in [("us_barge", 1), ("us_assault", 1), ("us_assault", 1)] {
            scenario.put_unit(0, unit, turn, "C2");
        }
        scenario.put_unit(1, "german_leader", 1, "H8");
        scenario.toggle_objective("La crête", "H7");
        (data, scenario)
    }

    #[test]
    fn warships_stay_at_sea_and_fire_from_far_away() {
        let (data, mut scenario) = landing();
        scenario.put_unit(0, "us_destroyer", 1, "G1");
        scenario.put_unit(1, "german_late_assault", 1, "G8");
        assert!(data.scenario_problems(&scenario).is_empty());
        let mut battle = Battle::new(&data, &scenario, 3);
        let ship = (0..battle.units.len()).find(|unit| battle.units[*unit].kind == "us_destroyer");
        let ship = ship.expect("a ship");
        let foe = at("G8");
        for unit in &mut battle.units {
            unit.spotted = true;
        }
        assert!(!battle.fits(&data, &[ship], at("G5")), "it would run aground");
        go_on(&data, &mut battle, |battle| battle.clock.phase == Phase::PrepFire);
        assert_eq!(
            battle.aim(&data, &[ship], foe).map(|shot| shot.is_empty()),
            Ok(false)
        );

        let mut aground = scenario.clone();
        aground.put_unit(0, "us_destroyer", 1, "A5");
        assert!(!data.scenario_problems(&aground).is_empty());
    }

    fn go_on(data: &GameData, battle: &mut Battle, done: impl Fn(&Battle) -> bool) {
        while !done(battle) {
            battle.apply(data, Order::EndPhase).expect("next phase");
        }
    }

    fn sail(to: &str) -> Order {
        Order::Move {
            units: vec![0],
            to: at(to),
        }
    }

    #[test]
    fn a_barge_lands_its_men_on_the_beach_and_leaves() {
        let (data, scenario) = landing();
        assert_eq!(data.scenario_problems(&scenario), []);
        let mut battle = Battle::new(&data, &scenario, 1);
        assert_eq!(battle.passengers(0).count(), 2, "aboard from the start");
        go_on(&data, &mut battle, |battle| battle.clock.phase == Phase::Movement);
        let off = Order::Alight { carrier: 0 };
        assert_eq!(battle.apply(&data, off.clone()), Err(Refusal::AtSea));
        let reach = battle.reach(&data, &[0]).expect("reach");
        assert!(reach.cost(at("C5")).is_some(), "the beach");
        assert_eq!(reach.cost(at("C6")), None, "not the grass");
        battle.apply(&data, sail("C5")).expect("to the beach");
        battle.apply(&data, off).expect("off");
        assert_eq!(battle.passengers(0).count(), 0);
        assert!([1, 2].iter().all(|unit| battle.units[*unit].hex == at("C5")));
        go_on(&data, &mut battle, |battle| {
            battle.clock.turn == 2 && battle.clock.phase == Phase::Movement
        });
        let reach = battle.reach(&data, &[0]).expect("reach");
        assert!(reach.cost(at("C3")).is_some(), "back to sea");
        assert_eq!(
            reach.cost(at("D5")),
            Some(2),
            "not along the beach: round by the sea"
        );
        assert_eq!(battle.reach(&data, &[1]).expect("reach").cost(at("C4")), None);
    }

    #[test]
    fn nobody_starts_in_the_water_without_a_boat() {
        let (data, mut scenario) = landing();
        let mut refused = |unit: &str, at: &str, why: &str| {
            let change = data.change(&mut scenario, |next| next.put_unit(0, unit, 1, at));
            assert!(change.expect_err(why).french().contains(why));
        };
        refused("us_assault", "D2", "dans l'eau");
        refused("us_barge", "D7", "barge");
        let mut put = |unit: &str| data.change(&mut scenario, |next| next.put_unit(0, unit, 1, "E2"));
        put("us_barge").expect("at sea");
        assert!(put("us_sherman").is_err(), "too heavy for this one");
        put("us_assault").expect("aboard");
        let mut put = |unit: &str| data.change(&mut scenario, |next| next.put_unit(0, unit, 1, "G2"));
        put("us_tank_barge").expect("at sea");
        put("us_sherman").expect("aboard");
    }

    #[test]
    fn waves_arrive_aboard_their_boats() {
        let (data, mut scenario) = landing();
        for unit in ["us_sherman", "us_engineers", "us_tank_barge"] {
            scenario.put_unit(0, unit, 2, "C2");
        }
        assert_eq!(data.scenario_problems(&scenario), []);
        let mut battle = Battle::new(&data, &scenario, 1);
        // The first barge is still there: the second one arrives beside.
        go_on(&data, &mut battle, |battle| battle.arrivals.is_empty());
        let boat = (0..battle.units.len())
            .find(|unit| battle.units[*unit].kind == "us_tank_barge")
            .expect("arrived");
        assert_ne!(battle.units[boat].hex, at("C2"));
        let aboard: Vec<usize> = battle.passengers(boat).collect();
        assert_eq!(aboard.len(), 2);
        assert!(
            aboard
                .iter()
                .all(|unit| battle.units[*unit].hex == battle.units[boat].hex)
        );
    }

    #[test]
    fn those_who_sink_reach_the_shore_or_are_lost() {
        let (data, scenario) = landing();
        for (from, saved) in [("C1", false), ("C4", true)] {
            let mut survivors = 0;
            for seed in 0..20 {
                let mut battle = Battle::new(&data, &scenario, seed);
                for unit in battle.units.iter_mut().take(3) {
                    unit.hex = at(from);
                }
                battle.units[0].left = 1;
                let threat = Threat {
                    unit: 0,
                    chance: 100,
                    worst: 1,
                };
                while battle.units[0].state != State::Lost {
                    battle.suffer(&data, threat);
                }
                for unit in &battle.units[1..3] {
                    assert!(unit.aboard.is_none());
                    if unit.state != State::Lost {
                        survivors += 1;
                        assert!(!battle.at_sea(&data, unit.hex));
                    }
                }
            }
            assert_eq!(survivors > 0, saved, "{from}");
        }
    }

    #[test]
    fn the_computer_lands_too() {
        let (data, mut scenario) = landing();
        // Somebody still to come: the battle goes on.
        scenario.put_unit(1, "german_leader", 9, "J8");
        let mut battle = Battle::new(&data, &scenario, 3);
        while battle.clock.turn < 4 && !battle.is_over() {
            let order = battle.decide(&data, crate::computer::Level::Normal);
            battle.apply(&data, order).expect("allowed");
        }
        assert!(battle.units[1].aboard.is_none() && !battle.at_sea(&data, battle.units[1].hex));
        assert!(battle.at_sea(&data, battle.units[0].hex), "empty, it makes room");
    }
}
