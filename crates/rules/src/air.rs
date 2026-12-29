//! Air support: aircraft called before the movement, that strike before the assault.

use crate::battle::{Battle, Refusal, State};
use crate::data::{Aircraft, Counted, GameData, pierced};
use crate::fire::{Impact, Threat, chance, worst};
use crate::hex::Hex;
use crate::turn::Phase;

/// An aircraft that a side can call once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Support {
    /// Key of its type.
    pub aircraft: String,
    /// The side that can call it.
    pub side: usize,
    /// The first turn when it can come.
    pub turn: u32,
    /// Where it has been sent. It cannot be called again.
    pub sent: Option<Hex>,
    /// Whether it has struck.
    pub gone: bool,
}

/// What an aircraft did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raid {
    /// Its number in [`Battle::air`].
    pub support: usize,
    /// Where it was sent.
    pub aimed: Hex,
    /// Where its bombs fell: there, or next door.
    pub fell: Hex,
    /// What happened to those who were there, friends included. Nothing is told of the hidden
    /// enemies it has missed.
    pub impacts: Vec<Impact>,
}

impl Battle {
    /// The aircraft that a side can call this turn.
    pub fn ready_support(&self, side: usize) -> impl Iterator<Item = usize> {
        self.air
            .iter()
            .enumerate()
            .filter(move |(_, support)| {
                support.side == side
                    && support.sent.is_none()
                    && !support.gone
                    && support.turn <= self.clock.turn
            })
            .map(|(number, _)| number)
    }

    /// Whether an aircraft can be sent to a hexagon: before moving, where someone steady sees.
    ///
    /// # Errors
    /// Why it cannot.
    pub fn can_call(&self, data: &GameData, support: usize, at: Hex) -> Result<(), Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        if self.clock.phase != Phase::PrepFire {
            return Err(Refusal::NotCalling);
        }
        if !self
            .ready_support(self.clock.acting)
            .any(|ready| ready == support)
        {
            return Err(Refusal::NoAircraft);
        }
        if data.maps[&self.map].terrain(at).is_none() || !self.observed(data, at) {
            return Err(Refusal::NoObserver);
        }
        Ok(())
    }

    /// What an aircraft threatens in a hexagon, among the units that `side` sees there. Friends too.
    #[must_use]
    pub fn under_bombs(&self, data: &GameData, support: usize, at: Hex, side: usize) -> Vec<Threat> {
        let Some(aircraft) = self
            .air
            .get(support)
            .and_then(|support| data.aircraft.get(&support.aircraft))
        else {
            return Vec::new();
        };
        let seen = |unit: &usize| self.sees(side, &self.units[*unit]);
        let mut threats = self.bombed(data, aircraft, at);
        threats.retain(|threat| seen(&threat.unit));
        threats
    }

    /// The same, for everyone there.
    fn bombed(&self, data: &GameData, aircraft: &Aircraft, at: Hex) -> Vec<Threat> {
        let there = (0..self.units.len()).filter(|unit| {
            self.units[*unit].hex == at
                && self.units[*unit].state != State::Lost
                && self.leads(*unit)
                && self.units[*unit].aboard.is_none()
        });
        let threats = there.filter_map(|unit| {
            let kind = &data.units[&self.units[unit].kind];
            // From above, the front does not help.
            let effect = kind
                .armour
                .map_or(100, |armour| pierced(aircraft.pierce, armour.side));
            let received = u32::from(aircraft.fire) * effect;
            let cover = u32::from(self.cover(data, at));
            (received > 0).then(|| Threat {
                unit,
                chance: chance(received, u32::from(self.morale(data, unit)) + cover),
                worst: match kind.counted {
                    Counted::Men => worst(received).clamp(1, self.men(unit)),
                    Counted::Weapons => 1,
                },
            })
        });
        threats.collect()
    }

    /// The aircraft of the active side strike where they were sent.
    pub(crate) fn raids(&mut self, data: &GameData) -> Vec<Raid> {
        let mut raids = Vec::new();
        for number in 0..self.air.len() {
            let support = &self.air[number];
            let Some(aimed) = support
                .sent
                .filter(|_| !support.gone && support.side == self.clock.active)
            else {
                continue;
            };
            let aircraft = &data.aircraft[&support.aircraft];
            self.air[number].gone = true;
            let mut fell = aimed;
            if self.dice.succeeds(aircraft.drift) {
                let map = &data.maps[&self.map];
                let around: Vec<Hex> = aimed
                    .neighbours()
                    .filter(|hex| map.terrain(*hex).is_some())
                    .collect();
                fell = around
                    .get(self.dice.below(around.len()))
                    .copied()
                    .unwrap_or(aimed);
            }
            let side = self.clock.active;
            let mut impacts = Vec::new();
            for threat in self.bombed(data, aircraft, fell) {
                for impact in self.suffer(data, threat) {
                    self.units[impact.unit].spotted |= impact.losses > 0;
                    if self.sees(side, &self.units[impact.unit]) {
                        impacts.push(impact);
                    }
                }
            }
            raids.push(Raid {
                support: number,
                aimed,
                fell,
                impacts,
            });
        }
        raids
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use std::path::Path;

    /// The farm at the first preparation fire, with an aircraft for the French.
    fn calling(drift: u8, seed: u64) -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut data = GameData::load(&folder).expect("data folder");
        let bomber = Aircraft {
            name: crate::data::Text {
                fr: "Avion".into(),
                en: None,
            },
            fire: 60,
            pierce: 6,
            drift,
        };
        data.aircraft.insert("bomber".into(), bomber);
        let mut battle = Battle::new(&data, &data.scenarios["farm"], seed);
        battle.air.push(Support {
            aircraft: "bomber".into(),
            side: 0,
            turn: 1,
            sent: None,
            gone: false,
        });
        battle.apply(&data, Order::EndPhase).expect("rally is over");
        (data, battle)
    }

    /// An enemy that the French see, and nobody around.
    fn target(battle: &mut Battle) -> (usize, Hex) {
        let enemy = (0..battle.units.len())
            .find(|unit| battle.units[*unit].side == 1)
            .expect("an enemy");
        let hex = battle.units[0].hex;
        let next = hex
            .neighbours()
            .find(|next| battle.units.iter().all(|unit| unit.hex != *next))
            .expect("a free hexagon");
        battle.units[enemy].hex = next;
        battle.units[enemy].spotted = true;
        (enemy, next)
    }

    fn strike(data: &GameData, battle: &mut Battle) -> Vec<Raid> {
        loop {
            match battle.apply(data, Order::EndPhase).expect("next phase") {
                Event::PhaseBegan { raids, clock, .. } if clock.phase == Phase::AdvancingFire => {
                    return raids;
                }
                Event::PhaseBegan { raids, .. } => assert!(raids.is_empty()),
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn an_aircraft_comes_once_before_the_assault() {
        let (data, mut battle) = calling(0, 3);
        let (enemy, hex) = target(&mut battle);
        let call = Order::Strike { support: 0, at: hex };
        battle.apply(&data, call.clone()).expect("called");
        assert_eq!(battle.apply(&data, call), Err(Refusal::NoAircraft), "only once");
        let raids = strike(&data, &mut battle);
        assert_eq!((raids.len(), raids[0].fell), (1, hex));
        assert!(raids[0].impacts.iter().any(|impact| impact.unit == enemy));
        assert!(battle.air[0].gone);
        assert!(battle.raids(&data).is_empty(), "it does not come back");
    }

    #[test]
    fn calls_have_their_phase_their_turn_and_their_side() {
        let (data, mut battle) = calling(0, 3);
        let (_, hex) = target(&mut battle);
        battle.air[0].turn = 2;
        assert_eq!(battle.can_call(&data, 0, hex), Err(Refusal::NoAircraft));
        battle.air[0].turn = 1;
        battle.air[0].side = 1;
        assert_eq!(battle.can_call(&data, 0, hex), Err(Refusal::NoAircraft));
        battle.air[0].side = 0;
        assert_eq!(
            battle.can_call(&data, 0, Hex::new(-9, 0)),
            Err(Refusal::NoObserver)
        );
        assert_eq!(battle.can_call(&data, 0, hex), Ok(()));
        battle.apply(&data, Order::EndPhase).expect("movement");
        assert_eq!(battle.can_call(&data, 0, hex), Err(Refusal::NotCalling));
    }

    #[test]
    fn bombs_can_fall_next_door_on_friends() {
        let mut hurt = false;
        for seed in 0..30 {
            let (data, mut battle) = calling(100, seed);
            let (_, hex) = target(&mut battle);
            battle
                .apply(&data, Order::Strike { support: 0, at: hex })
                .expect("called");
            let raids = strike(&data, &mut battle);
            assert_eq!(raids[0].fell.distance(hex), 1);
            hurt |= raids[0]
                .impacts
                .iter()
                .any(|impact| battle.units[impact.unit].side == 0 && impact.losses > 0);
        }
        assert!(hurt, "friends are next door");
    }

    #[test]
    fn the_computer_calls_its_aircraft() {
        let (data, mut battle) = calling(20, 3);
        target(&mut battle);
        let mut called = Vec::new();
        while battle.clock.phase == Phase::PrepFire {
            let order = battle.decide(&data, crate::computer::Level::Normal);
            called.extend(match &order {
                Order::Strike { at, .. } => Some(*at),
                _ => None,
            });
            battle.apply(&data, order).expect("allowed");
        }
        assert_eq!(called.len(), 1);
        let foes = battle.seen_at(0, called[0]).filter(|unit| unit.side == 1);
        assert!(foes.count() > 0);
    }
}
