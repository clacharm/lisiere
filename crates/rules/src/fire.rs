//! Fire: who sees what, the chances to hit and what happens to the targets.

use crate::battle::{Battle, Refusal, State};
use crate::data::GameData;
use crate::hex::Hex;
use crate::turn::Phase;

/// How much each point of cover protects, compared with a point of morale.
const COVER_WEIGHT: u32 = 2;

/// A shot that can be fired: the chance to hit each unit of the target hexagon, in percent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    /// The units aimed at, with their chance to be hit.
    pub chances: Vec<(usize, u8)>,
}

/// What a shot did to one unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Impact {
    /// The unit aimed at.
    pub unit: usize,
    /// Whether it was hit.
    pub hit: bool,
    /// Its state afterwards.
    pub state: State,
}

/// The dice of a battle. The same seed always gives the same throws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dice(u64);

impl Dice {
    /// Dice whose throws all depend on `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Throws for something that has `chance` percent to happen.
    pub const fn succeeds(&mut self, chance: u8) -> bool {
        // SplitMix64: short, and good enough for a game.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (mixed ^ (mixed >> 31)) % 100 < chance as u64
    }
}

/// The hexagons strictly between two others, along the line that joins their centres.
///
/// A line between two hexagons touches both: `side` (1 or -1) says which one to take.
fn between(from: Hex, to: Hex, side: i64) -> impl Iterator<Item = Hex> {
    const FINE: i64 = 1000;
    let steps = i64::from(from.distance(to));
    let whole = steps * FINE;
    (1..steps).filter_map(move |step| {
        let along = |start: i16, end: i16| (i64::from(start) * (steps - step) + i64::from(end) * step) * FINE;
        let q = along(from.q, to.q) + side;
        let r = along(from.r, to.r) + 2 * side;
        let s = -q - r;
        // Round the three cube coordinates, then correct the one that moved the most.
        let round = |part: i64| (2 * part + whole).div_euclid(2 * whole);
        let (mut near_q, mut near_r, near_s) = (round(q), round(r), round(s));
        let off = |near: i64, part: i64| (near * whole - part).abs();
        let (off_q, off_r, off_s) = (off(near_q, q), off(near_r, r), off(near_s, s));
        if off_q > off_r && off_q > off_s {
            near_q = -near_r - near_s;
        } else if off_r > off_s {
            near_r = -near_q - near_s;
        }
        Some(Hex::new(i16::try_from(near_q).ok()?, i16::try_from(near_r).ok()?))
    })
}

impl Battle {
    /// Whether nothing stops the view between two hexagons. Their own terrain does not count.
    ///
    /// Along the edge between two hexagons, one of them being clear is enough.
    #[must_use]
    pub fn in_sight(&self, data: &GameData, from: Hex, to: Hex) -> bool {
        let map = &data.maps[&self.map];
        let clear = |hex| {
            map.terrain(hex)
                .is_none_or(|terrain| !data.terrains[terrain].blocks_sight)
        };
        [1, -1].into_iter().any(|side| between(from, to, side).all(clear))
    }

    /// Prepares the fire of units of the same hexagon, together, at the enemies in `at`.
    ///
    /// The firepower of the units adds up. What each target receives depends on the weapon and
    /// on the number of targets, as written in `fire.toml`, and weakens with the distance.
    ///
    /// # Errors
    /// Why these units cannot fire there now.
    pub fn aim(&self, data: &GameData, units: &[usize], at: Hex) -> Result<Shot, Refusal> {
        let from = self.check(units)?;
        if !matches!(
            self.clock.phase,
            Phase::PrepFire | Phase::DefensiveFire | Phase::AdvancingFire
        ) {
            return Err(Refusal::NotFiring);
        }
        let targets: Vec<usize> = (0..self.units.len())
            .filter(|unit| {
                let there = &self.units[*unit];
                there.hex == at
                    && there.state != State::Lost
                    && self.teams[there.side] != self.teams[self.clock.acting]
                    && self.sees(self.clock.acting, there)
            })
            .collect();
        if targets.is_empty() {
            return Err(Refusal::NoTarget);
        }
        let mut received = 0;
        for number in units {
            let unit = &self.units[*number];
            let kind = &data.units[&unit.kind];
            if unit.fired {
                return Err(Refusal::HasFired);
            }
            if from.distance(at) > u32::from(kind.range) {
                return Err(Refusal::OutOfRange);
            }
            let share = u32::from(kind.fire) * 10_000 / data.fire[&kind.weapon].hundredths(targets.len());
            // The whole fire next door, down to half of it at the longest range.
            let slope = 2 * u32::from(kind.range).saturating_sub(1).max(1);
            let share = share * (slope - from.distance(at).saturating_sub(1)) / slope;
            // Units that have moved fire half as well.
            received += if unit.moved && self.clock.phase == Phase::AdvancingFire {
                share / 2
            } else {
                share
            };
        }
        if !self.in_sight(data, from, at) {
            return Err(Refusal::Hidden);
        }
        let cover = data.maps[&self.map]
            .terrain(at)
            .map_or(0, |terrain| u32::from(data.terrains[terrain].cover));
        let chances = targets.into_iter().map(|target| {
            let morale = u32::from(data.units[&self.units[target].kind].morale);
            let all = received + 100 * (morale + COVER_WEIGHT * cover);
            // Rounded to the nearest percent; never above 100.
            let chance = (200 * received + all) / (2 * all);
            (target, u8::try_from(chance).unwrap_or(100))
        });
        Ok(Shot {
            chances: chances.collect(),
        })
    }

    /// Fires a shot that [`Battle::aim`] has allowed.
    pub(crate) fn fire(&mut self, units: &[usize], shot: &Shot) -> Vec<Impact> {
        for unit in units {
            self.units[*unit].fired = true;
        }
        let mut impacts = Vec::new();
        for (unit, chance) in &shot.chances {
            let hit = self.dice.succeeds(*chance);
            let state = &mut self.units[*unit].state;
            if hit {
                *state = match state {
                    State::Good => State::Broken,
                    State::Broken | State::Lost => State::Lost,
                };
            }
            impacts.push(Impact {
                unit: *unit,
                hit,
                state: *state,
            });
        }
        impacts
    }

    /// The broken units of the acting side try to recover: ten percent per point of morale.
    pub(crate) fn rally(&mut self, data: &GameData) -> Vec<usize> {
        let mut rallied = Vec::new();
        for (number, unit) in self.units.iter_mut().enumerate() {
            if unit.side == self.clock.acting
                && unit.state == State::Broken
                && self.dice.succeeds(data.units[&unit.kind].morale * 10)
            {
                unit.state = State::Good;
                rallied.push(number);
            }
        }
        rallied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use crate::map::parse_position;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The first scenario at the first preparation fire. Units 0 to 3 are French squads,
    /// 5 a French machine gun, 6 to 8 German squads.
    fn firing() -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data.scenarios["farm"], 7);
        battle.apply(&data, Order::EndPhase).expect("rally is over");
        assert_eq!(battle.clock.phase, Phase::PrepFire);
        (data, battle)
    }

    fn put(battle: &mut Battle, units: &[usize], position: &str) {
        for unit in units {
            battle.units[*unit].hex = at(position);
        }
    }

    fn chances(shot: &Shot) -> Vec<u8> {
        shot.chances.iter().map(|(_, chance)| *chance).collect()
    }

    #[test]
    fn woods_and_houses_stop_the_view() {
        let (data, battle) = firing();
        let sees = |from: &str, to: &str| {
            let there = battle.in_sight(&data, at(from), at(to));
            assert_eq!(there, battle.in_sight(&data, at(to), at(from)), "{from} {to}");
            there
        };
        assert!(sees("E1", "E10"), "open ground and wheat");
        assert!(
            sees("A1", "A2") && sees("A1", "A1"),
            "neighbours always see each other"
        );
        assert!(!sees("A1", "A3"), "through the wood");
        assert!(sees("C4", "G5"), "into a house");
        assert!(!sees("G3", "G7"), "through the houses");
        assert!(!sees("F3", "H4"), "through the house in G4");
    }

    #[test]
    fn one_clear_side_of_an_edge_is_enough() {
        let (data, battle) = firing();
        // F4 to H4 runs along the edge between G4 and G5: two houses.
        assert!(!battle.in_sight(&data, at("F4"), at("H4")));
        // F3 to H3 runs between G3, open, and G4.
        assert!(battle.in_sight(&data, at("F3"), at("H3")));
        assert!(battle.in_sight(&data, at("H3"), at("F3")));
    }

    #[test]
    fn chances_depend_on_cover_and_on_the_pile() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        for (position, chance) in [("E4", 50), ("D2", 34), ("G4", 24)] {
            put(&mut battle, &[6], position);
            let shot = battle.aim(&data, &[0], at(position)).expect(position);
            assert_eq!(chances(&shot), [chance], "{position}");
        }
        // Rifles are divided by three against three units, a machine gun by two.
        put(&mut battle, &[6, 7, 8], "F4");
        assert_eq!(
            chances(&battle.aim(&data, &[0], at("F4")).expect("rifles")),
            [23; 3]
        );
        put(&mut battle, &[1, 2, 5], "D4");
        let gun = &data.units[&battle.units[5].kind];
        // At range 2 out of 8.
        let (fire, morale) = (f64::from(gun.fire) / 2.0 * 13.0 / 14.0, 6.0);
        let expected = (100.0 * fire / (fire + morale)).round() as u8;
        assert_eq!(
            chances(&battle.aim(&data, &[5], at("F4")).expect("gun")),
            [expected; 3]
        );
        // The firepower of a pile adds up.
        assert_eq!(
            chances(&battle.aim(&data, &[0, 1, 2], at("F4")).expect("pile")),
            [47; 3]
        );
    }

    #[test]
    fn fire_weakens_with_the_distance() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0, 5], "E1");
        let mut last = (100, 100);
        for (position, squad) in [("E2", 50), ("E3", 47), ("E4", 43), ("E5", 38), ("E6", 33)] {
            put(&mut battle, &[6], position);
            let gun = chances(&battle.aim(&data, &[5], at(position)).expect("gun"))[0];
            assert_eq!(
                chances(&battle.aim(&data, &[0], at(position)).expect("squad")),
                [squad]
            );
            assert!(squad < last.0 && gun < last.1);
            last = (squad, gun);
        }
    }

    #[test]
    fn impossible_shots_are_refused() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0, 1], "D4");
        put(&mut battle, &[6], "E4");
        put(&mut battle, &[7], "N4");
        put(&mut battle, &[8], "A3");
        for (units, target, refusal) in [
            (vec![], "E4", Refusal::BadUnits),
            (vec![6], "D4", Refusal::NotYours),
            (vec![0, 2], "E4", Refusal::Apart),
            (vec![0], "D5", Refusal::NoTarget),
            (vec![0], "N4", Refusal::OutOfRange),
            (vec![0], "A3", Refusal::Hidden),
        ] {
            assert_eq!(battle.aim(&data, &units, at(target)), Err(refusal), "{target}");
        }
        let fire = |units: &[usize]| Order::Fire {
            units: units.to_vec(),
            at: at("E4"),
        };
        battle.apply(&data, fire(&[0])).expect("fire");
        assert_eq!(battle.apply(&data, fire(&[0])), Err(Refusal::HasFired));
        battle.units[1].state = State::Broken;
        assert_eq!(battle.apply(&data, fire(&[1])), Err(Refusal::Broken));
        battle.units[1].state = State::Lost;
        assert_eq!(battle.apply(&data, fire(&[1])), Err(Refusal::BadUnits));
        // What has fired does not move.
        battle.apply(&data, Order::EndPhase).expect("movement");
        assert_eq!(battle.reach(&data, &[0]), Err(Refusal::HasFired));
        assert_eq!(battle.aim(&data, &[2], at("E4")), Err(Refusal::NotFiring));
    }

    #[test]
    fn a_unit_breaks_then_is_lost() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0], "D4");
        put(&mut battle, &[6], "E4");
        let certain = Shot {
            chances: vec![(6, 100)],
        };
        assert_eq!(battle.fire(&[0], &certain)[0].state, State::Broken);
        assert_eq!(battle.fire(&[0], &certain)[0].state, State::Lost);
        let never = Shot {
            chances: vec![(7, 0)],
        };
        let missed = battle.fire(&[1], &never)[0];
        assert!(!missed.hit && missed.state == State::Good);
        assert_eq!(battle.aim(&data, &[2], at("E4")), Err(Refusal::NoTarget));
        assert_eq!(battle.seen_at(0, at("E4")).count(), 0);
    }

    #[test]
    fn units_that_moved_fire_half_as_well() {
        let (data, mut battle) = firing();
        put(&mut battle, &[0, 1], "D4");
        put(&mut battle, &[6], "F4");
        battle.apply(&data, Order::EndPhase).expect("movement");
        let there = Order::Move {
            units: vec![0],
            to: at("D5"),
        };
        battle.apply(&data, there).expect("move");
        while battle.clock.phase != Phase::AdvancingFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(chances(&battle.aim(&data, &[1], at("F4")).expect("still")), [47]);
        assert_eq!(chances(&battle.aim(&data, &[0], at("F4")).expect("moved")), [30]);
    }

    #[test]
    fn broken_units_rally_according_to_their_morale() {
        let (mut data, mut battle) = firing();
        for unit in data.units.values_mut() {
            unit.morale = 10;
        }
        battle.units[0].state = State::Broken;
        battle.units[6].state = State::Broken;
        let mut news = Vec::new();
        while !(battle.clock.active == 1 && battle.clock.phase == Phase::PrepFire) {
            if let Ok(Event::PhaseBegan { rallied, .. }) = battle.apply(&data, Order::EndPhase) {
                news.extend(rallied);
            }
        }
        assert_eq!(news, [6], "only the side whose turn begins");
        assert_eq!(battle.units[0].state, State::Broken);
    }

    #[test]
    fn dice_follow_their_chances() {
        let mut dice = Dice::new(1);
        let hits = (0..10_000).filter(|_| dice.succeeds(30)).count();
        assert!((2_800..3_200).contains(&hits), "{hits}");
        assert!((0..100).all(|_| dice.succeeds(100) && !dice.succeeds(0)));
    }
}
