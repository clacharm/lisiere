//! Wire and mines, and the engineers who find them and clear them.

use crate::battle::{Battle, Refusal, State};
use crate::data::{Counted, GameData, Obstacle, pierced};
use crate::fire::{Impact, Threat, chance, worst};
use crate::hex::Hex;

/// Chance to clear a hexagon, in percent.
const CLEARING: u8 = 70;
/// More points to cross wire on foot, or mines that are known: slowly, one step after the other.
const SLOW: u8 = 3;
/// The same for vehicles in wire, which they crush.
const CRUSHED: u8 = 1;
/// Movement points to go from one entrance of a tunnel to another.
pub(crate) const TUNNEL: u8 = 3;
/// How far apart they can be.
const TUNNEL_LENGTH: u32 = 10;
/// The cover of a shelter, where the ground gives less.
pub(crate) const SHELTER: u8 = 2;
/// Firepower of the mines, in hundredths, on each unit that enters.
const MINES_FIRE: u32 = 800;
/// The armour that mines go through half of the time, from below.
const MINES_PIERCE: u8 = 4;

/// Firepower of a trap, in hundredths, on the only team that it hits.
const TRAP_FIRE: u32 = 1000;
/// The men that a trap can cost.
const TRAP_WORST: u8 = 3;

/// An obstacle on the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Work {
    /// What it is.
    pub kind: Obstacle,
    /// The side that has laid it. Its team knows the way through its mines.
    pub side: usize,
    /// Where it is.
    pub hex: Hex,
    /// Whether the enemies know about it.
    pub spotted: bool,
}

impl Battle {
    /// Whether a side knows about an obstacle. The window and the computer must both ask here.
    #[must_use]
    pub fn knows(&self, side: usize, work: &Work) -> bool {
        work.spotted || self.teams[work.side] == self.teams[side]
    }

    /// The obstacles of a hexagon that a side knows about.
    pub fn works_at(&self, side: usize, hex: Hex) -> impl Iterator<Item = &Work> {
        self.works
            .iter()
            .filter(move |work| work.hex == hex && self.knows(side, work))
    }

    /// Whether mines wait for the team of a side in a hexagon, known or not.
    fn mined(&self, side: usize, hex: Hex) -> bool {
        self.works.iter().any(|work| {
            work.hex == hex && work.kind == Obstacle::Mines && self.teams[work.side] != self.teams[side]
        })
    }

    /// Whether a trap that these units know nothing about waits for one of them.
    fn snared(&self, data: &GameData, units: &[usize], side: usize, hex: Hex) -> bool {
        self.works
            .iter()
            .any(|work| work.hex == hex && work.kind == Obstacle::Trap && !self.knows(side, work))
            && units.iter().any(|unit| self.walks(data, *unit))
    }

    /// Whether a unit goes on foot.
    fn walks(&self, data: &GameData, unit: usize) -> bool {
        let there = &self.units[unit];
        there.aboard.is_none() && !data.units[&there.kind].is_vehicle()
    }

    /// Whether the acting side knows that a hexagon is dangerous for it.
    pub(crate) fn known_mines(&self, hex: Hex) -> bool {
        let side = self.clock.acting;
        self.mined(side, hex) && self.works_at(side, hex).any(|work| work.kind == Obstacle::Mines)
    }

    /// Whether men cannot rush into a hexagon in the advance phase.
    pub(crate) fn wired(&self, hex: Hex) -> bool {
        self.works
            .iter()
            .any(|work| work.hex == hex && work.kind == Obstacle::Wire)
    }

    /// Whether the acting side has the entrance of a tunnel there.
    pub(crate) fn tunnels(&self, hex: Hex) -> bool {
        self.entrances().any(|entrance| entrance == hex)
    }

    /// The entrances of the tunnels of the team that acts.
    fn entrances(&self) -> impl Iterator<Item = Hex> {
        let own = self.teams[self.clock.acting];
        self.works
            .iter()
            .filter(move |work| work.kind == Obstacle::Tunnel && self.teams[work.side] == own)
            .map(|work| work.hex)
    }

    /// Where the tunnel of a hexagon leads.
    pub(crate) fn ways_out(&self, from: Hex) -> Vec<Hex> {
        self.entrances()
            .filter(|hex| *hex != from && hex.distance(from) <= TUNNEL_LENGTH)
            .collect()
    }

    /// Units that stop on the entrance of an enemy tunnel find it.
    pub(crate) fn find_tunnel(&mut self, hex: Hex) {
        let own = self.teams[self.clock.acting];
        for work in &mut self.works {
            let there = work.hex == hex && work.kind == Obstacle::Tunnel;
            work.spotted |= there && self.teams[work.side] != own;
        }
    }

    /// Movement points to add for the obstacles that the acting side knows about.
    pub(crate) fn delay(&self, hex: Hex, on_foot: bool) -> u8 {
        let side = self.clock.acting;
        self.works_at(side, hex)
            .map(|work| match work.kind {
                Obstacle::Wire if on_foot => SLOW,
                Obstacle::Wire => CRUSHED,
                Obstacle::Shelter | Obstacle::Tunnel => 0,
                Obstacle::Mines if self.teams[work.side] == self.teams[side] => 0,
                Obstacle::Trap if !on_foot || self.teams[work.side] == self.teams[side] => 0,
                Obstacle::Mines | Obstacle::Trap => SLOW,
            })
            .sum()
    }

    /// Engineers find the mines next to them, and scouts the traps.
    pub(crate) fn probe(&mut self, data: &GameData) {
        for number in 0..self.works.len() {
            let work = &self.works[number];
            if work.spotted {
                continue;
            }
            let found = self.units.iter().any(|unit| {
                unit.state == State::Good
                    && unit.aboard.is_none()
                    && unit.hex.distance(work.hex) <= 1
                    && self.teams[unit.side] != self.teams[work.side]
                    && (data.units[&unit.kind].engineer
                        || work.kind == Obstacle::Trap && data.units[&unit.kind].reconnaissance)
            });
            self.works[number].spotted = found;
        }
    }

    /// Where units that follow a path step on mines or on a trap: its rank in the path.
    pub(crate) fn trap(&self, data: &GameData, units: &[usize], path: &[Hex]) -> Option<usize> {
        let side = self.units[*units.first()?].side;
        let danger = |hex: Hex| self.mined(side, hex) || self.snared(data, units, side, hex);
        (1..path.len()).find(|rank| danger(path[*rank]) && self.has_room(units.len(), path[*rank]))
    }

    /// Mines go off under units that have just entered their hexagon. They stay dangerous. A trap
    /// only hits one team on foot, once.
    pub(crate) fn blow(&mut self, data: &GameData, units: &[usize], hex: Hex) -> Vec<Impact> {
        let Some(side) = units.first().map(|unit| self.units[*unit].side) else {
            return Vec::new();
        };
        let mut impacts = Vec::new();
        if self.snared(data, units, side, hex) {
            self.works
                .retain(|work| work.hex != hex || work.kind != Obstacle::Trap);
            let mut walkers = units.iter().copied();
            if let Some(unit) = walkers.find(|unit| self.walks(data, *unit) && self.leads(*unit)) {
                let threat = Threat {
                    unit,
                    chance: chance(TRAP_FIRE, u32::from(self.morale(data, unit))),
                    worst: match data.units[&self.units[unit].kind].counted {
                        Counted::Men => TRAP_WORST.min(self.men(unit)),
                        Counted::Weapons => 1,
                    },
                };
                impacts.extend(self.suffer(data, threat));
            }
        }
        if !self.mined(side, hex) {
            return impacts;
        }
        for work in &mut self.works {
            work.spotted |= work.hex == hex && work.kind == Obstacle::Mines;
        }
        for unit in units {
            if self.units[*unit].aboard.is_some() || !self.leads(*unit) {
                continue;
            }
            let kind = &data.units[&self.units[*unit].kind];
            let effect = kind
                .armour
                .map_or(100, |armour| pierced(MINES_PIERCE, armour.side));
            let received = MINES_FIRE * effect / 100;
            if received == 0 {
                continue;
            }
            let threat = Threat {
                unit: *unit,
                chance: chance(received, u32::from(self.morale(data, *unit))),
                worst: match kind.counted {
                    Counted::Men => worst(received).clamp(1, self.men(*unit)),
                    Counted::Weapons => 1,
                },
            };
            impacts.extend(self.suffer(data, threat));
        }
        impacts
    }

    /// The chance of engineers to clear a hexagon, their own or next door, in percent. It takes
    /// them their whole movement.
    ///
    /// # Errors
    /// Why they cannot try.
    pub fn can_clear(&self, data: &GameData, unit: usize, at: Hex) -> Result<u8, Refusal> {
        self.can_labour(unit, at)?;
        // Commandos need a charge, engineers have their tools.
        if !data.units[&self.units[unit].kind].engineer && self.units[unit].charges == 0 {
            return Err(Refusal::NotEngineer);
        }
        if self.enemy_seen(at) {
            return Err(Refusal::Enemy);
        }
        if self.works_at(self.clock.acting, at).next().is_none() {
            return Err(Refusal::NothingToClear);
        }
        Ok(CLEARING)
    }

    /// Engineers try to clear an obstacle, the mines first. What it was, and whether it is gone.
    pub(crate) fn clear(&mut self, data: &GameData, unit: usize, at: Hex, chance: u8) -> (Obstacle, bool) {
        let side = self.clock.acting;
        let there: Vec<Obstacle> = self.works_at(side, at).map(|work| work.kind).collect();
        let kind = [Obstacle::Trap, Obstacle::Mines, Obstacle::Wire]
            .into_iter()
            .chain([Obstacle::Tunnel])
            .find(|kind| there.contains(kind))
            .unwrap_or(Obstacle::Shelter);
        let success = self.dice.succeeds(chance);
        if success {
            self.works.retain(|work| work.hex != at || work.kind != kind);
        }
        self.labour(data, unit);
        if !data.units[&self.units[unit].kind].engineer {
            self.units[unit].charges -= 1;
        }
        (kind, success)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Event, Order};
    use crate::data::Armour;
    use crate::fire::Dice;
    use crate::map::parse_position;
    use crate::turn::Phase;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The farm at the first movement: unit 0, in D3, are engineers, unit 1 an ordinary squad in
    /// D4. The enemy has laid an obstacle in E3.
    fn facing(kind: Obstacle) -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let mut data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 1);
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let mut engineers = data.units[&battle.units[0].kind].clone();
        engineers.engineer = true;
        data.units.insert("engineers".into(), engineers);
        battle.units[0].kind = "engineers".into();
        battle.units[0].hex = at("D3");
        battle.units[1].hex = at("D4");
        battle.works.push(Work {
            kind,
            side: 1,
            hex: at("E3"),
            spotted: kind == Obstacle::Wire,
        });
        (data, battle)
    }

    fn go(unit: usize, to: &str) -> Order {
        Order::Move {
            units: vec![unit],
            to: at(to),
        }
    }

    #[test]
    fn a_tunnel_leads_from_one_entrance_to_another() {
        let (data, mut battle) = facing(Obstacle::Tunnel);
        // Those of the enemy are of no use, and only seen from close.
        assert!(battle.ways_out(at("E3")).is_empty());
        assert!(battle.works_at(0, at("E3")).next().is_none());
        battle.works[0].side = 0;
        battle.works[0].hex = at("D4");
        let mut other = battle.works[0].clone();
        other.hex = at("D8");
        let alone = battle.reach(&data, &[1]).expect("reach").cost(at("D8"));
        battle.works.push(other);
        let reach = battle.reach(&data, &[1]).expect("reach");
        assert_eq!(reach.cost(at("D8")), Some(TUNNEL));
        assert!(alone.is_none_or(|cost| cost > TUNNEL), "{alone:?}");
        assert_eq!(reach.path(at("D8")), [at("D4"), at("D8")]);
    }

    #[test]
    fn stopping_on_the_entrance_of_a_tunnel_reveals_it() {
        let (data, mut battle) = facing(Obstacle::Tunnel);
        battle.units[0].kind = battle.units[1].kind.clone();
        battle.apply(&data, go(1, "E3")).expect("there");
        assert!(battle.works[0].spotted);
    }

    #[test]
    fn wire_slows_down_and_stops_a_rush() {
        let (data, mut battle) = facing(Obstacle::Wire);
        let cost = |battle: &Battle| battle.reach(&data, &[0]).expect("reach").cost(at("E3"));
        assert_eq!(cost(&battle), Some(4));
        let works = std::mem::take(&mut battle.works);
        assert_eq!(cost(&battle), Some(1));
        battle.works = works;
        while battle.clock.phase != Phase::Advance {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(cost(&battle), None);
        assert_eq!(battle.apply(&data, go(0, "E3")), Err(Refusal::Wired));
    }

    #[test]
    fn hidden_mines_go_off_and_are_known_afterwards() {
        for seed in 0..20 {
            let (data, mut battle) = facing(Obstacle::Mines);
            battle.dice = Dice::new(seed);
            assert_eq!(battle.works_at(0, at("E3")).count(), 0);
            assert_eq!(battle.works_at(1, at("E3")).count(), 1);
            battle.units[1].hex = at("D3");
            let event = battle.apply(&data, go(1, "G3")).expect("into the trap");
            let Event::Moved { path, mined, .. } = event else {
                panic!("{event:?}")
            };
            assert_eq!((path.last(), mined.len()), (Some(&at("E3")), 1));
            assert_eq!(battle.movement_left(&data, 1), 0);
            assert!(battle.known_mines(at("E3")));
            // Now the others go round.
            let reach = battle.reach(&data, &[0]).expect("reach");
            assert_eq!(reach.cost(at("E3")), Some(4));
            assert!(!reach.path(at("G3")).contains(&at("E3")));
        }
    }

    #[test]
    fn a_trap_only_works_once_and_only_on_foot() {
        let (mut data, battle) = facing(Obstacle::Trap);
        let mut hit = 0;
        for seed in 0..20 {
            let mut battle = battle.clone();
            battle.units[0].kind = battle.units[1].kind.clone();
            battle.dice = Dice::new(seed);
            battle
                .apply(&data, go(1, "E3"))
                .map(|event| {
                    let Event::Moved { mined, .. } = event else {
                        panic!("{event:?}")
                    };
                    hit += mined.iter().filter(|impact| impact.losses > 0).count();
                })
                .expect("move");
            assert!(battle.works.is_empty(), "it has gone off");
        }
        assert!((4..=16).contains(&hit), "{hit} teams out of 20");
        let mut truck = data.units[&battle.units[1].kind].clone();
        truck.armour = Some(Armour { front: 0, side: 0 });
        data.units.insert("truck".into(), truck);
        let mut battle = battle;
        battle.units[1].kind = "truck".into();
        assert!(battle.blow(&data, &[1], at("E3")).is_empty());
        assert_eq!(battle.works.len(), 1, "it waits for somebody on foot");
    }

    #[test]
    fn scouts_find_traps_and_go_around() {
        let (mut data, mut battle) = facing(Obstacle::Trap);
        let mut scouts = data.units[&battle.units[1].kind].clone();
        scouts.reconnaissance = true;
        data.units.insert("scouts".into(), scouts);
        battle.units[0].hex = at("A1");
        battle.uncover(&data);
        assert!(!battle.works[0].spotted);
        battle.units[1].kind = "scouts".into();
        battle.units[1].hex = at("D3");
        battle.uncover(&data);
        assert!(battle.works[0].spotted);
        assert_eq!(battle.reach(&data, &[1]).expect("reach").cost(at("E3")), Some(4));
        let event = battle.apply(&data, go(1, "E3")).expect("move");
        assert!(matches!(event, Event::Moved { mined, .. } if mined.is_empty()));
    }

    #[test]
    fn the_team_that_laid_mines_knows_its_way() {
        let (data, mut battle) = facing(Obstacle::Mines);
        battle.works[0].side = 0;
        battle.units[1].hex = at("D3");
        assert_eq!(battle.reach(&data, &[1]).expect("reach").cost(at("E3")), Some(1));
        let event = battle.apply(&data, go(1, "E3")).expect("move");
        assert!(matches!(event, Event::Moved { mined, .. } if mined.is_empty()));
    }

    #[test]
    fn thick_armour_does_not_fear_mines() {
        let (mut data, mut battle) = facing(Obstacle::Mines);
        let mut tank = data.units[&battle.units[1].kind].clone();
        tank.armour = Some(Armour { front: 9, side: 9 });
        data.units.insert("tank".into(), tank);
        battle.units[1].kind = "tank".into();
        assert!(battle.blow(&data, &[1], at("E3")).is_empty());
    }

    #[test]
    fn engineers_find_mines_and_clear_them() {
        let (data, mut battle) = facing(Obstacle::Mines);
        battle.uncover(&data);
        assert!(battle.known_mines(at("E3")));
        let clear = |unit| Order::Clear { unit, at: at("E3") };
        battle.units[1].hex = at("D3");
        assert_eq!(battle.apply(&data, clear(1)), Err(Refusal::NotEngineer));
        assert_eq!(battle.can_clear(&data, 0, at("D2")), Err(Refusal::NothingToClear));
        assert_eq!(battle.can_clear(&data, 0, at("G3")), Err(Refusal::TooFar));
        let mut done = 0;
        for seed in 0..40 {
            let mut battle = battle.clone();
            battle.dice = Dice::new(seed);
            let event = battle.apply(&data, clear(0)).expect("try");
            let Event::Cleared { success, kind, .. } = event else {
                panic!("{event:?}")
            };
            assert_eq!((kind, battle.works.is_empty()), (Obstacle::Mines, success));
            if !success {
                assert_eq!(battle.apply(&data, clear(0)), Err(Refusal::Tired));
            }
            done += u32::from(success);
        }
        assert!((18..40).contains(&done), "{done}");
        battle.units[6].hex = at("E3");
        assert_eq!(battle.can_clear(&data, 0, at("E3")), Err(Refusal::Enemy));
        battle.units[0].shots = 1;
        assert_eq!(battle.can_clear(&data, 0, at("E3")), Err(Refusal::HasFired));
        battle.apply(&data, Order::EndPhase).expect("next phase");
        battle.clock.acting = 0;
        assert_eq!(battle.can_clear(&data, 0, at("E3")), Err(Refusal::NotWorking));
    }
}
