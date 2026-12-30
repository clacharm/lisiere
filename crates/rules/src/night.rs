//! Night: nobody sees far, except what is lit by a flare or by its own fire.

use crate::battle::{Battle, Refusal, State};
use crate::data::GameData;
use crate::hex::Hex;
use crate::turn::Phase;

/// How far one sees at night, in hexagons.
pub const NIGHT_SIGHT: u32 = 3;
/// The same with goggles.
pub const NIGHT_VISION: u32 = 14;
/// How far a flare lights up, around the hexagon where it burns.
pub const FLARE_LIGHT: u32 = 2;
/// How far from a steady unit it can burst.
const FLARE_RANGE: u32 = 12;
/// Player turns during which it burns: the present one, and the next.
const FLARE_BURNS: u8 = 2;

impl Battle {
    /// Whether it is night.
    #[must_use]
    pub const fn is_dark(&self) -> bool {
        self.clock.turn <= self.night
    }

    /// Whether a hexagon shows from afar at night: under a flare, or because someone has just fired
    /// there.
    #[must_use]
    pub fn is_lit(&self, hex: Hex) -> bool {
        self.burning
            .iter()
            .any(|(flare, _)| flare.distance(hex) <= FLARE_LIGHT)
            || self
                .units
                .iter()
                .any(|unit| unit.exposed && unit.hex == hex && unit.state != State::Lost)
    }

    /// How far one sees from a hexagon at night: farther if someone there has goggles.
    pub(crate) fn night_range(&self, data: &GameData, from: Hex) -> u32 {
        let goggles = self
            .units
            .iter()
            .any(|unit| unit.hex == from && unit.state != State::Lost && data.units[&unit.kind].night_vision);
        if goggles { NIGHT_VISION } else { NIGHT_SIGHT }
    }

    /// Whether a unit may be out of sight of the enemy: it hides, or walks in the dark. Engines are
    /// always heard.
    pub(crate) fn fades(&self, data: &GameData, unit: usize) -> bool {
        let there = &self.units[unit];
        self.can_hide(data, unit)
            || self.is_dark() && there.aboard.is_none() && !data.units[&there.kind].is_vehicle()
    }

    /// Whether the acting side can fire a flare over a hexagon.
    ///
    /// # Errors
    /// Why it cannot.
    pub fn can_light(&self, data: &GameData, at: Hex) -> Result<(), Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        let side = self.clock.acting;
        let firing = matches!(self.clock.phase, Phase::PrepFire | Phase::DefensiveFire);
        if !firing || !self.is_dark() || self.flares[side] == 0 {
            return Err(Refusal::NoFlare);
        }
        let near = self.units.iter().any(|unit| {
            unit.side == side
                && unit.state == State::Good
                && unit.aboard.is_none()
                && unit.hex.distance(at) <= FLARE_RANGE
        });
        if !near || data.maps[&self.map].terrain(at).is_none() {
            return Err(Refusal::OutOfRange);
        }
        Ok(())
    }

    /// Fires a flare that [`Battle::can_light`] has allowed.
    pub(crate) fn light(&mut self, data: &GameData, at: Hex) {
        self.flares[self.clock.acting] -= 1;
        self.burning.push((at, FLARE_BURNS));
        self.uncover(data);
    }

    /// Flares go out, one player turn after the other.
    pub(crate) fn burn_down(&mut self) {
        for (_, left) in &mut self.burning {
            *left = left.saturating_sub(1);
        }
        self.burning.retain(|(_, left)| *left > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::Order;
    use std::path::Path;

    /// The farm at night: unit 0 in the open, and six hexagons away an enemy that cannot hide.
    fn dark() -> (GameData, Battle, usize) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut scenario = data.scenarios["farm"].clone();
        (scenario.night, scenario.sides[0].flares) = (2, 1);
        let mut battle = Battle::new(&data, &scenario, 1);
        let plain = |unit: &crate::battle::BattleUnit| data.units[&unit.kind].stealth.is_none();
        let units = battle.units.iter();
        let enemy = units.clone().position(|unit| unit.side == 1 && plain(unit));
        let enemy = enemy.expect("an enemy");
        let open: Vec<Hex> = data.maps["farm"]
            .hexes()
            .filter(|(_, key)| data.terrains[*key].cover == 0 && !data.terrains[*key].blocks_sight)
            .map(|(hex, _)| hex)
            .collect();
        let day = Battle {
            night: 0,
            ..battle.clone()
        };
        let pairs = open
            .iter()
            .flat_map(|from| open.iter().map(move |to| (*from, *to)));
        let mut far = pairs.filter(|(from, to)| from.distance(*to) == 6 && day.in_sight(&data, *from, *to));
        let (from, to) = far.next().expect("a clear view");
        for number in 0..battle.units.len() {
            if number != 0 && number != enemy {
                battle.units[number].state = State::Lost;
            }
        }
        battle.units[0].hex = from;
        battle.units[enemy].hex = to;
        battle.units[enemy].spotted = false;
        while battle.clock.phase != Phase::PrepFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        battle.units[enemy].spotted = false;
        (data, battle, enemy)
    }

    #[test]
    fn the_night_hides_until_a_flare_burns() {
        let (data, mut battle, enemy) = dark();
        let (own, there) = (battle.units[0].hex, battle.units[enemy].hex);
        assert!(battle.is_dark() && !battle.in_sight(&data, own, there));
        assert!(!battle.sees(0, &battle.units[enemy]));
        battle.apply(&data, Order::Flare { at: there }).expect("fired");
        assert!(battle.in_sight(&data, own, there) && battle.sees(0, &battle.units[enemy]));
        assert!(!battle.in_sight(&data, there, own), "still in the dark");
        assert_eq!(battle.can_light(&data, there), Err(Refusal::NoFlare), "only one");
        // It burns during the turn of the enemy, then goes out.
        for left in [Some(1), None] {
            let active = battle.clock.active;
            while battle.clock.active == active {
                battle.apply(&data, Order::EndPhase).expect("next phase");
            }
            assert_eq!(battle.burning.first().map(|(_, left)| *left), left);
        }
        assert!(!battle.sees(0, &battle.units[enemy]), "lost again");
    }

    #[test]
    fn goggles_see_far_in_the_dark() {
        let (mut data, mut battle, enemy) = dark();
        let (own, there) = (battle.units[0].hex, battle.units[enemy].hex);
        let mut modern = data.units[&battle.units[0].kind].clone();
        modern.night_vision = true;
        data.units.insert("modern".into(), modern);
        battle.units[0].kind = "modern".into();
        assert!(battle.in_sight(&data, own, there));
        assert!(!battle.in_sight(&data, there, own), "the others see nothing");
    }

    #[test]
    fn firing_at_night_gives_away() {
        let (data, mut battle, enemy) = dark();
        let (own, there) = (battle.units[0].hex, battle.units[enemy].hex);
        battle.units[enemy].exposed = true;
        assert!(battle.in_sight(&data, own, there));
        assert!(!battle.in_sight(&data, there, own));
    }

    #[test]
    fn dawn_ends_the_night() {
        let (data, mut battle, enemy) = dark();
        let there = battle.units[enemy].hex;
        battle.clock.turn = 3;
        assert!(!battle.is_dark() && battle.in_sight(&data, battle.units[0].hex, there));
        assert_eq!(battle.can_light(&data, there), Err(Refusal::NoFlare));
    }
}
