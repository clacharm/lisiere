//! What engineers build, and what they and commandos destroy.
//!
//! Everything takes the whole movement of a unit and one of its charges.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, LED_MOVEMENT, Refusal, State};
use crate::data::{Counted, Drawing, GameData, Obstacle};
use crate::engineers::Work;
use crate::fire::{Impact, Threat};
use crate::hex::Hex;
use crate::map::{Ground, Map};
use crate::turn::Phase;

/// Chance to blow up a bridge or to hit a vehicle or a gun with a charge, in percent.
const CHARGE: u8 = 70;
/// The most vehicles or guns that a charge destroys.
const SABOTAGE: u8 = 2;
/// Turns of work for a bridge, and to repair one that has been blown up.
const BRIDGE: u8 = 3;
const REPAIR: u8 = 2;

/// Something to build or to destroy, in the hexagon of the unit or next door.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Task {
    /// Lays wire.
    Wire,
    /// Lays mines.
    Mines,
    /// Digs in: cover for whoever is there.
    Shelter,
    /// Builds a bridge, or repairs one, in several turns.
    Bridge,
    /// Blows up a bridge.
    Demolish,
    /// Destroys vehicles or guns of the enemy.
    Sabotage,
}

impl Task {
    /// Every task.
    pub const ALL: [Self; 6] = [
        Self::Shelter,
        Self::Wire,
        Self::Mines,
        Self::Bridge,
        Self::Demolish,
        Self::Sabotage,
    ];

    /// What it leaves on the map.
    const fn obstacle(self) -> Option<Obstacle> {
        match self {
            Self::Wire => Some(Obstacle::Wire),
            Self::Mines => Some(Obstacle::Mines),
            Self::Shelter => Some(Obstacle::Shelter),
            Self::Bridge | Self::Demolish | Self::Sabotage => None,
        }
    }

    /// Whether it needs engineers. Anyone with a charge can do the others.
    const fn builds(self) -> bool {
        !matches!(self, Self::Demolish | Self::Sabotage)
    }
}

/// What a task did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    /// Whether it worked.
    pub success: bool,
    /// Turns of work still needed, for a bridge.
    pub left: u8,
    /// Who has suffered from it.
    pub impacts: Vec<Impact>,
}

/// The key of a terrain drawn in some way.
fn drawn(data: &GameData, drawing: Drawing) -> Option<&String> {
    let mut terrains = data.terrains.iter();
    terrains
        .find(|(_, terrain)| terrain.drawing == Some(drawing))
        .map(|(key, _)| key)
}

impl Battle {
    /// Key of the terrain of a hexagon now, after the bridges built and destroyed.
    #[must_use]
    pub fn terrain<'all>(&'all self, data: &'all GameData, hex: Hex) -> Option<&'all str> {
        let changed = self.changed.get(&hex).map(String::as_str);
        changed.or_else(|| data.maps[&self.map].terrain(hex))
    }

    /// What a hexagon costs now.
    pub(crate) fn ground(&self, data: &GameData, hex: Hex) -> Option<Ground> {
        match self.changed.get(&hex) {
            Some(key) => Some(Ground::of(&data.terrains[key])),
            None => data.maps[&self.map].ground(hex),
        }
    }

    /// The hexagons whose ground has changed.
    pub(crate) fn new_grounds(&self, data: &GameData) -> Vec<(Hex, Ground)> {
        let changed = self.changed.iter();
        changed
            .map(|(hex, key)| (*hex, Ground::of(&data.terrains[key])))
            .collect()
    }

    /// The map as it is now, to draw it.
    #[must_use]
    pub fn map_now(&self, data: &GameData) -> Map {
        data.maps[&self.map].altered(&self.changed)
    }

    /// The bridges that have been blown up.
    pub(crate) fn ruins(&self, data: &GameData) -> Vec<Hex> {
        let bridge = |hex: &Hex| self.drawing_before(data, *hex) == Some(Drawing::Bridge);
        let gone = |hex: &Hex| {
            self.ground(data, *hex)
                .is_some_and(|ground| ground.foot.is_none())
        };
        let changed = self.changed.keys().copied();
        changed.filter(|hex| bridge(hex) && gone(hex)).collect()
    }

    /// What the map had there at the beginning.
    fn drawing_before(&self, data: &GameData, hex: Hex) -> Option<Drawing> {
        let key = data.maps[&self.map].terrain(hex)?;
        data.terrains[key].drawing
    }

    /// Checks that a unit can spend its movement on some work in a hexagon.
    pub(crate) fn can_labour(&self, unit: usize, at: Hex) -> Result<(), Refusal> {
        let from = self.check(&[unit])?;
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::NotWorking);
        }
        self.whole(&[unit])?;
        if self.units[unit].shots > 0 {
            return Err(Refusal::HasFired);
        }
        if self.units[unit].moved {
            return Err(Refusal::Tired);
        }
        if from.distance(at) > 1 {
            return Err(Refusal::TooFar);
        }
        Ok(())
    }

    /// Whether the acting side sees enemies in a hexagon.
    pub(crate) fn enemy_seen(&self, at: Hex) -> bool {
        let own = self.teams[self.clock.acting];
        self.seen_at(self.clock.acting, at)
            .any(|unit| self.teams[unit.side] != own)
    }

    /// The vehicles and guns of the enemy that a charge could destroy in a hexagon.
    fn prey(&self, data: &GameData, at: Hex) -> Option<usize> {
        let own = self.teams[self.clock.acting];
        self.alive_at(at).find(|number| {
            let unit = &self.units[*number];
            self.team(*number) != own
                && unit.aboard.is_none()
                && self.sees(self.clock.acting, unit)
                && data.units[&unit.kind].counted == Counted::Weapons
        })
    }

    /// The chance of a unit to carry out a task, in percent.
    ///
    /// # Errors
    /// Why it cannot try.
    pub fn can_work(&self, data: &GameData, unit: usize, task: Task, at: Hex) -> Result<u8, Refusal> {
        self.can_labour(unit, at)?;
        let kind = &data.units[&self.units[unit].kind];
        if task.builds() && !kind.engineer {
            return Err(Refusal::NotEngineer);
        }
        if self.units[unit].charges == 0 {
            return Err(Refusal::NoCharge);
        }
        let ground = self.ground(data, at).ok_or(Refusal::NotHere)?;
        let drawing = self.terrain(data, at).and_then(|key| data.terrains[key].drawing);
        match task {
            Task::Wire | Task::Mines | Task::Shelter => {
                if self.enemy_seen(at) {
                    return Err(Refusal::Enemy);
                }
                // Nothing holds on water, nor on the deck of a bridge.
                let wet = matches!(drawing, Some(Drawing::Water | Drawing::Bridge | Drawing::Ford));
                let there = self
                    .works_at(self.clock.acting, at)
                    .any(|work| Some(work.kind) == task.obstacle());
                let covered = task == Task::Shelter && ground.cover >= crate::engineers::SHELTER;
                if wet || there || covered {
                    return Err(Refusal::NotHere);
                }
                Ok(100)
            }
            Task::Bridge => {
                let water = drawing == Some(Drawing::Water);
                if !water || drawn(data, Drawing::Bridge).is_none() {
                    return Err(Refusal::NotHere);
                }
                Ok(100)
            }
            Task::Demolish => {
                if drawing != Some(Drawing::Bridge) || drawn(data, Drawing::Water).is_none() {
                    return Err(Refusal::NotHere);
                }
                if self.objectives.iter().any(|(hex, _)| *hex == at) {
                    return Err(Refusal::Ordered);
                }
                let own = self.teams[self.clock.acting];
                if self.alive_at(at).any(|unit| self.team(unit) == own) {
                    return Err(Refusal::FriendsThere);
                }
                Ok(CHARGE)
            }
            Task::Sabotage => self.prey(data, at).map(|_| CHARGE).ok_or(Refusal::NoPrey),
        }
    }

    /// Carries out a task that [`Battle::can_work`] has allowed.
    pub(crate) fn work(&mut self, data: &GameData, unit: usize, task: Task, at: Hex, chance: u8) -> Done {
        let side = self.clock.acting;
        self.labour(data, unit);
        self.units[unit].charges -= 1;
        let mut done = Done {
            success: true,
            left: 0,
            impacts: Vec::new(),
        };
        match task {
            Task::Wire | Task::Mines | Task::Shelter => {
                let kind = task.obstacle().unwrap_or(Obstacle::Shelter);
                // Mines laid under the eyes of the enemy are no secret.
                let spotted = kind != Obstacle::Mines || self.overlooked(data, side, at);
                self.works.push(Work {
                    kind,
                    side,
                    hex: at,
                    spotted,
                });
            }
            Task::Bridge => {
                let repair = self.drawing_before(data, at) == Some(Drawing::Bridge);
                let work = self.sites.entry(at).or_default();
                *work += 1;
                done.left = if repair { REPAIR } else { BRIDGE }.saturating_sub(*work);
                if done.left == 0 {
                    self.sites.remove(&at);
                    self.change(data, at, Drawing::Bridge);
                }
            }
            Task::Demolish => {
                self.reveal(unit);
                done.success = self.dice.succeeds(chance);
                if done.success {
                    done.impacts = self.collapse(at);
                    self.works.retain(|work| work.hex != at);
                    self.change(data, at, Drawing::Water);
                }
            }
            Task::Sabotage => {
                self.reveal(unit);
                if let Some(prey) = self.prey(data, at) {
                    let threat = Threat {
                        unit: prey,
                        chance,
                        worst: SABOTAGE.min(self.units[prey].left),
                    };
                    done.impacts = self.suffer(data, threat);
                }
                done.success = done.impacts.iter().any(|impact| impact.losses > 0);
            }
        }
        done
    }

    /// Takes the whole movement of a unit.
    pub(crate) fn labour(&mut self, data: &GameData, unit: usize) {
        let unit = &mut self.units[unit];
        unit.moved = true;
        unit.spent = data.units[&unit.kind].movement + LED_MOVEMENT;
    }

    /// A blast tells everyone where a unit is.
    fn reveal(&mut self, unit: usize) {
        self.units[unit].spotted = true;
        self.units[unit].exposed = true;
    }

    /// Whether enemies of a side see a hexagon.
    fn overlooked(&self, data: &GameData, side: usize, at: Hex) -> bool {
        self.units.iter().any(|unit| {
            unit.state != State::Lost
                && self.teams[unit.side] != self.teams[side]
                && self.in_sight(data, unit.hex, at)
        })
    }

    /// Those who were on a bridge fall with it.
    fn collapse(&mut self, at: Hex) -> Vec<Impact> {
        let there: Vec<usize> = self.alive_at(at).collect();
        let mut impacts = Vec::new();
        for number in there {
            let unit = &mut self.units[number];
            impacts.push(Impact {
                unit: number,
                losses: unit.left,
                state: State::Lost,
            });
            unit.left = 0;
            unit.state = State::Lost;
            unit.aboard = None;
            unit.spotted = true;
        }
        impacts
    }

    /// Changes the terrain of a hexagon, back to what the map says when it is the same.
    fn change(&mut self, data: &GameData, at: Hex, drawing: Drawing) {
        if self.drawing_before(data, at) == Some(drawing) {
            self.changed.remove(&at);
        } else if let Some(key) = drawn(data, drawing) {
            self.changed.insert(at, key.clone());
        }
    }
}

/// Terrains that are no longer those of the map.
pub type Changes = BTreeMap<Hex, String>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use crate::data::Stealth;
    use crate::fire::Dice;
    use crate::map::parse_position;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The real bridge, at the first movement. Unit 0 are American engineers beside the bridge
    /// in V12, unit 1 a commando with them, and everybody else stays far away. The bridge is no
    /// objective any more.
    fn river() -> (GameData, Battle, Hex) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["bridge"], 1);
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let bridge = data.maps["bridge"]
            .hexes()
            .find(|(_, key)| *key == "bridge")
            .map(|(hex, _)| hex)
            .expect("a bridge");
        battle.objectives.retain(|(hex, _)| *hex != bridge);
        for unit in &mut battle.units {
            unit.hex = if unit.side == 0 { at("A1") } else { at("AD20") };
        }
        let bank = bridge
            .neighbours()
            .find(|hex| {
                battle
                    .ground(&data, *hex)
                    .is_some_and(|ground| ground.foot.is_some())
            })
            .expect("a bank");
        for (unit, kind) in [(0, "us_engineers"), (1, "us_commando")] {
            battle.units[unit].kind = kind.into();
            battle.units[unit].left = data.units[kind].strength;
            battle.units[unit].charges = data.units[kind].charges;
            battle.units[unit].hex = bank;
        }
        (data, battle, bridge)
    }

    fn order(unit: usize, task: Task, at: Hex) -> Order {
        Order::Work { unit, task, at }
    }

    fn rest(battle: &mut Battle, unit: usize) {
        battle.units[unit].moved = false;
        battle.units[unit].spent = 0;
    }

    #[test]
    fn a_bridge_is_blown_up_then_repaired() {
        let (data, mut battle, bridge) = river();
        battle.units[20].hex = bridge;
        battle.units[20].side = 1;
        assert_eq!(battle.can_work(&data, 1, Task::Demolish, bridge), Ok(CHARGE));
        let mut seed = 0;
        let blown = loop {
            let mut battle = battle.clone();
            battle.dice = Dice::new(seed);
            let event = battle
                .apply(&data, order(1, Task::Demolish, bridge))
                .expect("try");
            let Event::Worked { done, .. } = event else {
                panic!("{event:?}")
            };
            assert_eq!(
                done.success,
                battle.ground(&data, bridge).expect("there").foot.is_none()
            );
            if done.success {
                assert_eq!(done.impacts.len(), 1, "who was on it");
                break battle;
            }
            seed += 1;
        };
        let mut battle = blown;
        assert_eq!(battle.units[20].state, State::Lost);
        assert_eq!(battle.ruins(&data), [bridge]);
        assert_eq!(battle.map_now(&data).terrain(bridge), Some("water"));
        assert_eq!(battle.obstacle(&data, &[0], bridge), Refusal::Impassable);
        for left in [1, 0] {
            rest(&mut battle, 0);
            let event = battle.apply(&data, order(0, Task::Bridge, bridge)).expect("work");
            assert!(matches!(event, Event::Worked { done, .. } if done.left == left));
        }
        assert!(battle.changed.is_empty() && battle.sites.is_empty());
    }

    #[test]
    fn a_new_bridge_takes_three_turns_of_work() {
        let (data, mut battle, bridge) = river();
        let water = bridge
            .neighbours()
            .find(|hex| battle.terrain(&data, *hex) == Some("water"))
            .expect("the river");
        let bank = water.neighbours().find(|hex| {
            *hex != bridge
                && battle
                    .ground(&data, *hex)
                    .is_some_and(|ground| ground.foot.is_some())
        });
        battle.units[0].hex = bank.expect("a bank");
        for _ in 0..3 {
            assert_eq!(battle.ground(&data, water).and_then(|ground| ground.foot), None);
            rest(&mut battle, 0);
            battle.apply(&data, order(0, Task::Bridge, water)).expect("work");
        }
        rest(&mut battle, 0);
        assert!(battle.reach(&data, &[0]).expect("reach").cost(water).is_some());
        assert_eq!(
            battle.can_work(&data, 0, Task::Bridge, water),
            Err(if battle.units[0].charges == 0 {
                Refusal::NoCharge
            } else {
                Refusal::NotHere
            })
        );
    }

    #[test]
    fn impossible_works_are_refused() {
        let (data, mut battle, bridge) = river();
        let bank = battle.units[0].hex;
        for (unit, task, hex, refusal) in [
            (1, Task::Wire, bank, Refusal::NotEngineer),
            (0, Task::Wire, bridge, Refusal::NotHere),
            (0, Task::Bridge, bank, Refusal::NotHere),
            (0, Task::Demolish, bank, Refusal::NotHere),
            (0, Task::Sabotage, bank, Refusal::NoPrey),
            (0, Task::Wire, at("A1"), Refusal::TooFar),
            (2, Task::Sabotage, at("A1"), Refusal::NoCharge),
        ] {
            assert_eq!(battle.can_work(&data, unit, task, hex), Err(refusal), "{task:?}");
        }
        battle.units[1].hex = bridge;
        assert_eq!(
            battle.can_work(&data, 0, Task::Demolish, bridge),
            Err(Refusal::FriendsThere)
        );
        battle.units[1].hex = bank;
        battle.objectives.push((bridge, None));
        assert_eq!(
            battle.can_work(&data, 0, Task::Demolish, bridge),
            Err(Refusal::Ordered)
        );
        battle.apply(&data, order(0, Task::Wire, bank)).expect("wire");
        assert_eq!(battle.can_work(&data, 0, Task::Wire, bank), Err(Refusal::Tired));
    }

    #[test]
    fn engineers_dig_in_and_lay_mines() {
        let (data, mut battle, _) = river();
        let bank = battle.units[0].hex;
        let before = battle.cover(&data, bank);
        battle.apply(&data, order(0, Task::Shelter, bank)).expect("dig");
        assert!(battle.cover(&data, bank) > before);
        assert_eq!(battle.units[0].charges, data.units["us_engineers"].charges - 1);
        rest(&mut battle, 0);
        battle.units.retain(|unit| unit.side == 0);
        battle.units[2].side = 1;
        battle.apply(&data, order(0, Task::Mines, bank)).expect("mines");
        let mines = battle.works.last().expect("mines");
        assert_eq!(mines.spotted, battle.overlooked(&data, 0, bank));
    }

    #[test]
    fn only_mines_are_secret_at_the_beginning() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        for key in ["crossing", "line"] {
            let battle = Battle::new(&data, &data.scenarios[key], 1);
            assert!(!battle.works.is_empty());
            for work in &battle.works {
                assert_eq!(
                    battle.knows(0, work),
                    work.kind != Obstacle::Mines,
                    "{key}: {work:?}"
                );
            }
        }
    }

    #[test]
    fn a_commando_sabotages_a_tank_and_hides_in_the_open() {
        let (data, mut battle, _) = river();
        let field = at("F2");
        assert_eq!(battle.cover(&data, field), 0);
        battle.units[1].hex = field;
        assert!(battle.can_hide(&data, 1));
        let tank = battle
            .units
            .iter()
            .position(|unit| unit.kind == "us_stuart")
            .expect("a tank");
        battle.units[tank].side = 1;
        battle.units[tank].hex = at("F3");
        let mut hits = 0;
        for seed in 0..40 {
            let mut battle = battle.clone();
            battle.dice = Dice::new(seed);
            battle.units[1].spotted = false;
            battle
                .apply(&data, order(1, Task::Sabotage, at("F3")))
                .expect("try");
            assert!(battle.units[1].spotted, "the blast tells where it is");
            hits += u32::from(battle.units[tank].left < battle.units[tank].left.max(3));
        }
        assert!((18..40).contains(&hits), "{hits}");
        let Stealth { open, .. } = data.units["us_commando"].stealth.expect("stealth");
        assert!(open.is_some());
    }
}
