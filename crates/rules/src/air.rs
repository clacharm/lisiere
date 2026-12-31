//! Air support: aircraft called before the movement, that strike before the assault.

use crate::battle::{Battle, Refusal, State};
use crate::data::{Aircraft, Counted, Craft, GameData, pierced};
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
    /// The way it flies then: a side of the hexagon. See [`Hex::neighbours`].
    pub toward: u8,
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
    /// The way it flew.
    pub toward: u8,
    /// The units that fired at it.
    pub flak: Vec<usize>,
    /// Whether they have shot it down, before it could strike.
    pub downed: bool,
    /// Where its bombs fell: from there, or from next door, and straight on. Nowhere if it was
    /// shot down.
    pub fell: Vec<Hex>,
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

    /// The way an aircraft would fly over a hexagon: straight on from the nearest friend, so that
    /// the next bombs fall farther.
    pub(crate) fn heading(&self, support: usize, at: Hex) -> u8 {
        let team = self.teams[self.air[support].side];
        let friends = (0..self.units.len()).filter(|unit| {
            let there = &self.units[*unit];
            self.team(*unit) == team && there.state != State::Lost && there.hex != at
        });
        let nearest = friends
            .map(|unit| self.units[unit].hex)
            .min_by_key(|hex| (hex.distance(at), hex.q, hex.r));
        nearest.map_or(0, |from| from.direction(at))
    }

    /// The hexagons that an aircraft hits when it aims at one: as many as it has bombs.
    #[must_use]
    pub fn run(&self, data: &GameData, support: usize, at: Hex) -> Vec<Hex> {
        let Some(sent) = self.air.get(support) else {
            return Vec::new();
        };
        let toward = sent
            .sent
            .map_or_else(|| self.heading(support, at), |_| sent.toward);
        let bombs = data
            .aircraft
            .get(&sent.aircraft)
            .map_or(1, |aircraft| aircraft.hexes);
        let line = std::iter::successors(Some(at), |hex| hex.neighbours().nth(toward.into()));
        line.take(bombs.into())
            .filter(|hex| data.maps[&self.map].terrain(*hex).is_some())
            .collect()
    }

    /// The units that can fire at the aircraft that a side sends over a hexagon: enemies steady
    /// enough, near enough, and off their vehicle. None of them reaches a ship in orbit.
    fn flak(&self, data: &GameData, support: usize, at: Hex) -> impl Iterator<Item = (usize, u8)> {
        let support = &self.air[support];
        let team = self.teams[support.side];
        let craft = data
            .aircraft
            .get(&support.aircraft)
            .map(|aircraft| aircraft.craft);
        let guns = if craft == Some(Craft::Orbit) {
            0
        } else {
            self.units.len()
        };
        (0..guns).filter_map(move |unit| {
            let there = &self.units[unit];
            let flak = data.units[&there.kind].flak?;
            let ready = self.team(unit) != team && there.state == State::Good && there.aboard.is_none();
            (ready && there.hex.distance(at) <= flak.range.into()).then_some((unit, flak.chance))
        })
    }

    /// The chance that an aircraft is shot down over a hexagon, in percent, as far as its side
    /// knows.
    #[must_use]
    pub fn flak_risk(&self, data: &GameData, support: usize, at: Hex) -> u8 {
        let Some(side) = self.air.get(support).map(|support| support.side) else {
            return 0;
        };
        let known = self
            .flak(data, support, at)
            .filter(|(unit, _)| self.sees(side, &self.units[*unit]));
        let through = known.fold(100, |left: u32, (_, chance)| {
            left * u32::from(100 - chance.min(100)) / 100
        });
        u8::try_from(100 - through).unwrap_or(100)
    }

    /// What an aircraft threatens when it aims at a hexagon, among the units that `side` sees there. Friends too.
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
        let run = self.run(data, support, at).into_iter();
        let mut threats: Vec<Threat> = run.flat_map(|hex| self.bombed(data, aircraft, hex)).collect();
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
            let sheltered = !aircraft.napalm && !kind.flies;
            let cover = if sheltered {
                u32::from(self.cover(data, at))
            } else {
                0
            };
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
        // Each gun fires at one aircraft: the others go through.
        let mut busy = Vec::new();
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
            let side = self.clock.active;
            let guns: Vec<_> = self
                .flak(data, number, aimed)
                .filter(|(unit, _)| !busy.contains(unit))
                .collect();
            let mut flak = Vec::new();
            let mut downed = false;
            for (unit, chance) in guns {
                flak.push(unit);
                self.units[unit].spotted = true;
                downed = self.dice.succeeds(chance);
                if downed {
                    break;
                }
            }
            busy.extend(&flak);
            if downed {
                raids.push(Raid {
                    support: number,
                    aimed,
                    toward: self.air[number].toward,
                    flak,
                    downed,
                    fell: Vec::new(),
                    impacts: Vec::new(),
                });
                continue;
            }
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
            let mut impacts = Vec::new();
            let toward = self.air[number].toward;
            let fell = self.run(data, number, fell);
            let threats: Vec<Threat> = fell
                .iter()
                .flat_map(|hex| self.bombed(data, aircraft, *hex))
                .collect();
            for threat in threats {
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
                toward,
                flak,
                downed,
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
            name: crate::data::Text::new("Avion"),
            fire: 60,
            pierce: 6,
            drift,
            hexes: 1,
            napalm: false,
            craft: Craft::Plane,
            era: None,
        };
        data.aircraft.insert("bomber".into(), bomber);
        let mut battle = Battle::new(&data, &data.scenarios["farm"], seed);
        battle.air.push(Support {
            aircraft: "bomber".into(),
            side: 0,
            turn: 1,
            sent: None,
            toward: 0,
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
        assert_eq!((raids.len(), raids[0].fell.clone()), (1, vec![hex]));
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
            assert_eq!(raids[0].fell[0].distance(hex), 1);
            hurt |= raids[0]
                .impacts
                .iter()
                .any(|impact| battle.units[impact.unit].side == 0 && impact.losses > 0);
        }
        assert!(hurt, "friends are next door");
    }

    #[test]
    fn nothing_shoots_down_a_strike_from_orbit() {
        let (mut data, mut battle) = calling(0, 1);
        for unit in data.units.values_mut() {
            unit.flak = Some(crate::data::Flak {
                range: 99,
                chance: 100,
            });
        }
        let at = battle.units[0].hex;
        assert!(
            battle.flak(&data, 0, at).count() > 0,
            "the enemy fires at aircraft"
        );
        data.aircraft.get_mut("bomber").expect("bomber").craft = Craft::Orbit;
        assert_eq!(battle.flak(&data, 0, at).count(), 0);
        for unit in &mut battle.units {
            unit.spotted = true;
        }
        assert_eq!(battle.flak_risk(&data, 0, at), 0);
    }

    #[test]
    fn no_cover_protects_from_napalm() {
        let (mut data, mut battle) = calling(0, 3);
        let (enemy, _) = target(&mut battle);
        let woods = data.maps[&battle.map].hexes().map(|(hex, _)| hex);
        let woods = woods.filter(|hex| battle.cover(&data, *hex) > 1);
        let wood = woods.max_by_key(|hex| battle.cover(&data, *hex)).expect("cover");
        battle.units[enemy].hex = wood;
        let chance = |data: &GameData| {
            let threats = battle.under_bombs(data, 0, wood, 0);
            let threat = threats.iter().find(|threat| threat.unit == enemy);
            threat.expect("an enemy in sight").chance
        };
        let plain = chance(&data);
        data.aircraft.get_mut("bomber").expect("bomber").napalm = true;
        assert!(chance(&data) > plain);
    }

    #[test]
    fn bombers_hit_several_hexagons_in_a_row() {
        let (mut data, mut battle) = calling(0, 3);
        data.aircraft.get_mut("bomber").expect("bomber").hexes = 3;
        let (enemy, _) = target(&mut battle);
        // Next to a friend, and far enough from the edge of the map.
        let hex = battle.units[0]
            .hex
            .neighbours()
            .find(|hex| battle.run(&data, 0, *hex).len() == 3);
        let hex = hex.expect("room for three bombs");
        battle.units[enemy].hex = hex;
        let line = battle.run(&data, 0, hex);
        assert_eq!(line[0], hex);
        for pair in line.windows(2) {
            assert_eq!(pair[0].distance(pair[1]), 1);
        }
        // Another enemy, behind the first one.
        let other = (0..battle.units.len())
            .find(|unit| *unit != enemy && battle.units[*unit].side == 1)
            .expect("another enemy");
        battle.units[other].hex = line[1];
        battle.units[other].spotted = true;
        let threatened = battle.under_bombs(&data, 0, hex, 0);
        assert!(
            [enemy, other]
                .iter()
                .all(|unit| threatened.iter().any(|threat| threat.unit == *unit))
        );
        let call = Order::Strike { support: 0, at: hex };
        battle.apply(&data, call).expect("called");
        let raids = strike(&data, &mut battle);
        assert_eq!(raids[0].fell, line, "as announced");
        assert!(raids[0].impacts.iter().any(|impact| impact.unit == other));
    }

    #[test]
    fn flak_stops_one_aircraft_and_lets_the_next_one_through() {
        let (mut data, mut battle) = calling(0, 3);
        let (enemy, hex) = target(&mut battle);
        // Every enemy of this type could fire: only this one stays.
        let kind = battle.units[enemy].kind.clone();
        for unit in 0..battle.units.len() {
            if unit != enemy && battle.units[unit].kind == kind {
                battle.units[unit].state = State::Lost;
            }
        }
        assert_eq!(battle.flak_risk(&data, 0, hex), 0);
        let gun = data.units.get_mut(&kind).expect("its type");
        gun.flak = Some(crate::data::Flak {
            range: 5,
            chance: 100,
        });
        assert_eq!(battle.flak_risk(&data, 0, hex), 100);
        let second = battle.air[0].clone();
        battle.air.push(second);
        for support in 0..2 {
            let call = Order::Strike { support, at: hex };
            battle.apply(&data, call).expect("called");
        }
        let mut shaken = battle.clone();
        shaken.units[enemy].state = State::Broken;
        let raids = strike(&data, &mut battle);
        assert_eq!((raids[0].downed, raids[0].flak.clone()), (true, vec![enemy]));
        assert!(raids[0].fell.is_empty() && raids[0].impacts.is_empty());
        assert!(!raids[1].downed && !raids[1].fell.is_empty(), "the gun had fired");
        assert!(
            strike(&data, &mut shaken).iter().all(|raid| raid.flak.is_empty()),
            "nobody at the gun"
        );
    }

    #[test]
    fn flak_only_covers_its_range() {
        let (mut data, mut battle) = calling(0, 3);
        let (enemy, hex) = target(&mut battle);
        let kind = battle.units[enemy].kind.clone();
        data.units.get_mut(&kind).expect("its type").flak = Some(crate::data::Flak { range: 0, chance: 50 });
        for unit in 0..battle.units.len() {
            if unit != enemy && battle.units[unit].kind == kind {
                battle.units[unit].state = State::Lost;
            }
        }
        assert_eq!(battle.flak_risk(&data, 0, hex), 50);
        let away = hex.neighbours().next().expect("a neighbour");
        assert_eq!(battle.flak_risk(&data, 0, away), 0);
        battle.units[enemy].spotted = false;
        if !battle.sees(0, &battle.units[enemy]) {
            assert_eq!(battle.flak_risk(&data, 0, hex), 0, "not known");
        }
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
