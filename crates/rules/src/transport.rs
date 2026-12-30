//! Transport: vehicles that carry units on foot, or tow a gun.
//!
//! Passengers keep their place in the pile. They see and suffer with their vehicle: they neither
//! move, fire nor are aimed at on their own until they get off.

use crate::battle::{Battle, LED_MOVEMENT, Refusal, State};
use crate::data::{Counted, GameData};
use crate::fire::Impact;
use crate::hex::Hex;
use crate::turn::Phase;

/// Chance to lose a gun with the vehicle that tows it, in percent.
const GUN_LOST: u8 = 50;

impl Battle {
    /// The units aboard a vehicle.
    pub fn passengers(&self, carrier: usize) -> impl Iterator<Item = usize> {
        (0..self.units.len()).filter(move |unit| {
            self.units[*unit].aboard == Some(carrier) && self.units[*unit].state != State::Lost
        })
    }

    /// These units, and those that they carry.
    pub(crate) fn with_passengers(&self, units: &[usize]) -> Vec<usize> {
        let aboard = units.iter().flat_map(|unit| self.passengers(*unit));
        units.iter().copied().chain(aboard).collect()
    }

    /// Whether units can get on a vehicle of their hexagon.
    ///
    /// # Errors
    /// Why they cannot.
    pub fn can_board(&self, data: &GameData, units: &[usize], carrier: usize) -> Result<(), Refusal> {
        if units.is_empty() {
            return Err(Refusal::BadUnits);
        }
        let all: Vec<usize> = units.iter().copied().chain([carrier]).collect();
        self.check(&all)?;
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::NotLoading);
        }
        let vehicle = &data.units[&self.units[carrier].kind];
        let room = usize::from(vehicle.carries);
        if room == 0 {
            return Err(Refusal::NotCarrier);
        }
        // Ferries take vehicles too, but nothing that is already loaded.
        let loaded = |unit: &usize| {
            self.is_boat(data, *unit) || self.fly(data, &[*unit]) || self.passengers(*unit).next().is_some()
        };
        if self.with_vehicle(data, units) && !vehicle.ferry || units.iter().any(loaded) {
            return Err(Refusal::NotPassengers);
        }
        if !self.has_landed(data, carrier) {
            return Err(Refusal::NoClearing);
        }
        self.whole(units)?;
        if units.iter().any(|unit| self.units[*unit].shots > 0) {
            return Err(Refusal::HasFired);
        }
        // This also stops those who have just got off: one ride per turn.
        if units.iter().any(|unit| self.movement_left(data, *unit) == 0) {
            return Err(Refusal::Tired);
        }
        if self.passengers(carrier).count() + units.len() > room {
            return Err(Refusal::NoRoom);
        }
        Ok(())
    }

    /// Whether the passengers of a vehicle can get off. They can even when it is broken.
    ///
    /// # Errors
    /// Why they cannot.
    pub fn can_alight(&self, data: &GameData, carrier: usize) -> Result<(), Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        let vehicle = self.units.get(carrier).ok_or(Refusal::BadUnits)?;
        if vehicle.side != self.clock.acting {
            return Err(Refusal::NotYours);
        }
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::NotLoading);
        }
        if self.passengers(carrier).next().is_none() {
            return Err(Refusal::Empty);
        }
        if !self.has_landed(data, carrier) {
            return Err(Refusal::NoClearing);
        }
        if !self.can_stand(data, carrier) {
            return Err(Refusal::AtSea);
        }
        Ok(())
    }

    /// Whether a carrier is on the ground, or could be: helicopters need a place without trees.
    pub(crate) fn has_landed(&self, data: &GameData, carrier: usize) -> bool {
        !self.fly(data, &[carrier]) || self.is_clearing(data, self.units[carrier].hex)
    }

    /// Whether a helicopter can land in a hexagon.
    pub(crate) fn is_clearing(&self, data: &GameData, hex: Hex) -> bool {
        let ground = self.ground(data, hex);
        ground.is_some_and(|ground| ground.foot.is_some() && ground.vehicles.is_some())
    }

    /// Units get on, or off. Either takes them the rest of their movement.
    pub(crate) fn ride(&mut self, data: &GameData, units: &[usize], carrier: Option<usize>) {
        for number in units {
            let unit = &mut self.units[*number];
            unit.aboard = carrier;
            unit.moved = true;
            unit.spent = unit.spent.max(data.units[&unit.kind].movement + LED_MOVEMENT);
        }
    }

    /// The passengers of a vehicle that has just been destroyed jump out: some are lost with it,
    /// and the others may break. At sea, only those who reach a shore next door are saved.
    pub(crate) fn spill(&mut self, data: &GameData, carrier: usize) -> Vec<Impact> {
        let passengers: Vec<usize> = self.passengers(carrier).collect();
        let mut impacts = Vec::new();
        for number in passengers {
            let kind = &data.units[&self.units[number].kind];
            let left = self.units[number].left;
            let losses = match kind.counted {
                Counted::Men => self.dice.up_to(left.div_ceil(2)),
                Counted::Weapons => u8::from(self.dice.succeeds(GUN_LOST)),
            };
            // Nobody commands in a burning truck.
            let holds = self.dice.succeeds((kind.morale * 10).min(100));
            let shore = if self.fits(data, &[number], self.units[number].hex) {
                Some(self.units[number].hex)
            } else {
                self.ashore(data, number)
            };
            let losses = if shore.is_some() { losses } else { left };
            let unit = &mut self.units[number];
            unit.hex = shore.unwrap_or(unit.hex);
            unit.aboard = None;
            unit.group = None;
            unit.moved = true;
            unit.spotted = true;
            unit.left = left.saturating_sub(losses);
            unit.state = match unit.left {
                0 => State::Lost,
                _ if holds => State::Good,
                _ => State::Broken,
            };
            impacts.push(Impact {
                unit: number,
                losses,
                state: unit.state,
            });
        }
        impacts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use crate::data::{Armour, Figures};
    use crate::fire::{Dice, Threat};
    use crate::map::parse_position;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The farm at the first movement, where unit 1 is a truck in D3, with units 0, 2 and 3.
    fn loading() -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        let mut truck = data.units[&battle.units[1].kind].clone();
        truck.armour = Some(Armour { front: 0, side: 0 });
        truck.carries = 2;
        truck.counted = Counted::Weapons;
        truck.strength = 1;
        truck.movement = 12;
        truck.figures = Figures::Truck;
        data.units.insert("truck".into(), truck);
        battle.units[1].kind = "truck".into();
        battle.units[1].left = 1;
        for unit in battle.units.iter_mut().take(4) {
            unit.hex = at("D3");
        }
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        (data, battle)
    }

    /// The valley at the first movement, with a helicopter, its two passengers, and nobody else
    /// but an enemy far away.
    fn flying() -> (GameData, Battle, usize, Vec<usize>) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["valley"], 1);
        let huey = battle.units.iter().position(|unit| unit.kind == "vn_us_huey");
        let huey = huey.expect("a helicopter");
        let riders: Vec<usize> = battle.passengers(huey).collect();
        assert_eq!(riders.len(), 2, "aboard from the start");
        let last = battle.units.len() - 1;
        for (number, unit) in battle.units.iter_mut().enumerate() {
            if number != huey && number != last && !riders.contains(&number) {
                unit.state = State::Lost;
            }
        }
        battle.units[last].hex = at("G4");
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        (data, battle, huey, riders)
    }

    #[test]
    fn a_helicopter_flies_over_everything_and_lands_in_clearings() {
        let (data, mut battle, huey, riders) = flying();
        let last = battle.units.len() - 1;
        let from = battle.units[huey].hex;
        battle.units[last].spotted = true;
        // Jungle on the way: one point for each hexagon, whatever the ground.
        battle.apply(&data, go(huey, "J13")).expect("over the jungle");
        let far = u32::from(battle.units[huey].spent);
        assert_eq!(far, from.distance(at("J13")));
        let off = Order::Alight { carrier: huey };
        assert_eq!(battle.apply(&data, off.clone()), Err(Refusal::NoClearing));
        assert!(battle.apply(&data, go(huey, "G4")).is_err(), "not on enemies");
        battle.apply(&data, go(huey, "G9")).expect("a clearing");
        battle.apply(&data, off).expect("landed");
        assert!(battle.passengers(huey).next().is_none());
        assert_eq!(battle.units[riders[0]].hex, at("G9"));
    }

    #[test]
    fn nobody_holds_the_ground_from_a_helicopter() {
        let (data, mut battle, huey, _) = flying();
        let last = battle.units.len() - 1;
        battle.units[last].hex = at("A1");
        let goal = at("G4");
        let holder = battle
            .objectives
            .iter()
            .find(|(hex, _)| *hex == goal)
            .expect("goal")
            .1;
        battle.apply(&data, go(huey, "G4")).expect("above the hill");
        let now = battle
            .objectives
            .iter()
            .find(|(hex, _)| *hex == goal)
            .expect("goal")
            .1;
        assert_eq!(now, holder);
    }

    fn board(units: &[usize]) -> Order {
        Order::Board {
            units: units.to_vec(),
            carrier: 1,
        }
    }

    fn go(unit: usize, to: &str) -> Order {
        Order::Move {
            units: vec![unit],
            to: at(to),
        }
    }

    #[test]
    fn a_truck_takes_units_and_puts_them_down_further() {
        let (data, mut battle) = loading();
        battle.apply(&data, board(&[0, 2])).expect("on board");
        assert_eq!(battle.apply(&data, board(&[3])), Err(Refusal::NoRoom));
        assert_eq!(battle.apply(&data, go(0, "E3")), Err(Refusal::Aboard));
        let event = battle.apply(&data, go(1, "I3")).expect("drive");
        assert!(matches!(event, Event::Moved { units, .. } if units == [1, 0, 2]));
        assert!([0, 1, 2].iter().all(|unit| battle.units[*unit].hex == at("I3")));
        assert_eq!(battle.units[3].hex, at("D3"));
        battle.apply(&data, Order::Alight { carrier: 1 }).expect("off");
        assert_eq!(battle.passengers(1).count(), 0);
        // One ride per turn, and no walk after it.
        assert_eq!(battle.apply(&data, board(&[0])), Err(Refusal::Tired));
        assert_eq!(battle.apply(&data, go(0, "J3")), Err(Refusal::TooFar));
        assert_eq!(
            battle.apply(&data, Order::Alight { carrier: 1 }),
            Err(Refusal::Empty)
        );
    }

    #[test]
    fn a_loaded_truck_needs_room_for_everybody() {
        let (data, mut battle) = loading();
        battle.units[3].hex = at("F3");
        assert!(battle.reach(&data, &[1]).expect("empty").cost(at("F3")).is_some());
        battle.apply(&data, board(&[0, 2])).expect("on board");
        assert!(
            battle
                .reach(&data, &[1])
                .expect("loaded")
                .cost(at("F3"))
                .is_none()
        );
        assert_eq!(battle.apply(&data, go(1, "F3")), Err(Refusal::Full));
    }

    #[test]
    fn wrong_loads_are_refused() {
        let (data, mut battle) = loading();
        let carried_by = |units: &[usize], carrier| Order::Board {
            units: units.to_vec(),
            carrier,
        };
        assert_eq!(battle.apply(&data, board(&[])), Err(Refusal::BadUnits));
        assert_eq!(battle.apply(&data, board(&[1])), Err(Refusal::BadUnits));
        assert_eq!(battle.apply(&data, board(&[4])), Err(Refusal::Apart));
        assert_eq!(battle.apply(&data, carried_by(&[0], 2)), Err(Refusal::NotCarrier));
        battle.units[2].shots = 1;
        assert_eq!(battle.apply(&data, board(&[2])), Err(Refusal::HasFired));
        battle.units[2].shots = 0;
        battle.units[2].kind = "truck".into();
        assert_eq!(battle.apply(&data, board(&[2])), Err(Refusal::NotPassengers));
        assert_eq!(battle.can_alight(&data, 99), Err(Refusal::BadUnits));
        assert_eq!(battle.can_alight(&data, 6), Err(Refusal::NotYours));
        battle.apply(&data, Order::EndPhase).expect("next phase");
        assert_eq!(battle.can_board(&data, &[0], 1), Err(Refusal::NotYours));
        while battle.clock.phase != Phase::Advance {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.can_board(&data, &[0], 1), Err(Refusal::NotLoading));
        assert_eq!(battle.can_alight(&data, 1), Err(Refusal::NotLoading));
    }

    #[test]
    fn passengers_are_hit_only_with_their_truck() {
        let (data, mut battle) = loading();
        battle.apply(&data, board(&[0, 2])).expect("on board");
        battle.units[3].hex = at("B4");
        battle.units[6].hex = at("E3");
        battle.apply(&data, Order::EndPhase).expect("defensive fire");
        let shot = battle.aim(&data, &[6], at("D3")).expect("rifles hurt a truck");
        assert_eq!(shot.iter().map(|threat| threat.unit).collect::<Vec<_>>(), [1]);
        let sure = Threat {
            chance: 100,
            ..shot[0]
        };
        for seed in 0..20 {
            let mut battle = battle.clone();
            battle.dice = Dice::new(seed);
            let impacts = battle.fire(&data, &[6], &[sure]);
            assert_eq!(
                impacts.iter().map(|impact| impact.unit).collect::<Vec<_>>(),
                [1, 0, 2]
            );
            assert_eq!(battle.units[1].state, State::Lost);
            assert!((1..=5).contains(&impacts[1].losses));
            assert!(battle.units[0].aboard.is_none() && battle.units[0].state != State::Lost);
        }
    }

    #[test]
    fn passengers_jump_out_to_fight() {
        let (data, mut battle) = loading();
        battle.apply(&data, board(&[0, 2])).expect("on board");
        battle.units[6].hex = at("D3");
        battle.close_combat(&data);
        assert!(battle.units.iter().all(|unit| unit.aboard.is_none()));
    }
}
