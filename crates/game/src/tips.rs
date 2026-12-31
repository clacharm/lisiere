//! Tips: what each type of troops is good at, and what to use against each enemy in sight.

use bevy::prelude::*;
use lisiere_rules::battle::{Order, State};
use lisiere_rules::data::{Counted, Unit};

use crate::lang::Say;
use crate::play::Selection;
use crate::ui::{FADED, GREEN, INK, Pen, column};
use crate::{Game, texts};

/// What a unit is used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Leader,
    Spy,
    Sniper,
    Mortar,
    MachineGun,
    /// Rockets carried by men.
    Rocket,
    /// Guns that go through armour.
    AntiTank,
    /// Other guns.
    Gun,
    Flak,
    Engineer,
    Scout,
    Squad,
    Tank,
    Carrier,
    Helicopter,
    Boat,
}

pub fn role(unit: &Unit) -> Role {
    let gun = unit.counted == Counted::Weapons;
    if unit.boat {
        Role::Boat
    } else if unit.flies {
        Role::Helicopter
    } else if unit.is_vehicle() {
        // A troop carrier has little to fight with.
        if unit.carries > 0 {
            Role::Carrier
        } else {
            Role::Tank
        }
    } else if unit.civilian {
        Role::Spy
    } else if unit.leader {
        Role::Leader
    } else if unit.precise {
        Role::Sniper
    } else if unit.flak.is_some() {
        Role::Flak
    } else if unit.indirect {
        Role::Mortar
    } else if unit.engineer {
        Role::Engineer
    } else if gun && unit.pierce >= 5 {
        if unit.heavy { Role::AntiTank } else { Role::Rocket }
    } else if gun && unit.weapon == "machinegun" {
        Role::MachineGun
    } else if gun {
        Role::Gun
    } else if unit.reconnaissance {
        Role::Scout
    } else {
        Role::Squad
    }
}

/// How well a unit goes through the armour of another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hold {
    Never,
    Side,
    Front,
}

/// From where a shot has at least one chance out of two to go through.
pub fn hold(shooter: &Unit, target: &Unit) -> Hold {
    match target.armour {
        // Shells that fall from above never hit what flies.
        _ if target.flies && shooter.indirect => Hold::Never,
        Some(armour) if shooter.pierce >= armour.front && shooter.pierce > 0 => Hold::Front,
        Some(armour) if shooter.pierce >= armour.side && shooter.pierce > 0 => Hold::Side,
        Some(_) => Hold::Never,
        None => Hold::Front,
    }
}

/// How good it is to use a unit against another one, from 0: no use.
fn merit(shooter: &Unit, target: &Unit) -> u32 {
    let own = role(shooter);
    if target.is_vehicle() {
        return match hold(shooter, target) {
            Hold::Never => 0,
            Hold::Side => 10 + u32::from(shooter.pierce),
            Hold::Front => 100 + u32::from(shooter.pierce),
        };
    }
    match (role(target), own) {
        (_, Role::Leader | Role::Spy | Role::Carrier | Role::Boat | Role::Rocket | Role::Flak) => 0,
        // Few men, worth a lot: a shot at them alone.
        (Role::Leader | Role::Sniper | Role::MachineGun | Role::Rocket, Role::Sniper) => 100,
        // They do not move: shells have time to find them.
        (Role::Mortar | Role::Gun | Role::AntiTank | Role::Flak, Role::Mortar | Role::Helicopter) => 100,
        (Role::Mortar | Role::Gun | Role::AntiTank | Role::Flak, Role::Sniper) => 80,
        (Role::Squad | Role::Scout | Role::Engineer, Role::MachineGun) => 100,
        (_, Role::Mortar) => 70,
        (_, Role::Tank | Role::Helicopter) => 60,
        (_, Role::MachineGun) => 50,
        (_, Role::Squad | Role::Scout) => 30,
        _ => 10,
    }
}

/// The kinds of units of the player that can still fight, on the map or expected.
fn own(game: &Game) -> Vec<&Unit> {
    let there = game.battle.units.iter().filter(|unit| unit.state != State::Lost);
    let expected = game.battle.arrivals.iter().map(|arrival| &arrival.unit);
    let mut keys: Vec<&str> = there
        .chain(expected)
        .filter(|unit| unit.side == game.viewer)
        .map(|unit| unit.kind.as_str())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter().map(|key| &game.data.units[key]).collect()
}

/// The kinds of enemies that the player sees, each with the best units against it.
fn against(game: &Game) -> Vec<(&Unit, Vec<&Unit>)> {
    let mine = game.battle.teams[game.viewer];
    let seen = game.battle.units.iter().filter(|unit| {
        let enemy = game.battle.teams[unit.side] != mine && unit.state != State::Lost;
        enemy && game.battle.sees(game.viewer, unit)
    });
    let mut kinds: Vec<&str> = seen.map(|unit| unit.kind.as_str()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    let own = own(game);
    let mut all: Vec<_> = kinds
        .into_iter()
        .map(|kind| {
            let target = &game.data.units[kind];
            let mut best: Vec<_> = own.iter().map(|unit| (merit(unit, target), *unit)).collect();
            best.retain(|(merit, _)| *merit > 0);
            best.sort_by_key(|(merit, _)| std::cmp::Reverse(*merit));
            (target, best.into_iter().take(2).map(|(_, unit)| unit).collect())
        })
        .collect();
    // The most dangerous first.
    all.sort_by_key(|(target, _)| (!target.is_vehicle(), role(target)));
    all
}

/// Why an order is good: what the unit does best, or what it does to its target.
pub fn why(game: &Game, selection: &Selection, order: &Order) -> Option<&'static str> {
    let first = *selection.units.first()?;
    let unit = &game.data.units[&game.battle.units[first].kind];
    if let Order::Fire { at, .. } = order {
        let targets = selection.targets.get(at).map(|(_, threats)| threats)?;
        let kinds = targets
            .iter()
            .map(|threat| &game.data.units[&game.battle.units[threat.unit].kind]);
        let kinds: Vec<&Unit> = kinds.collect();
        let target = kinds.iter().max_by_key(|target| merit(unit, target))?;
        return Some(texts::why_fire(
            role(unit),
            role(target),
            hold(unit, target),
            kinds.len(),
        ));
    }
    matches!(order, Order::Move { .. }).then(|| texts::why_move(role(unit)))
}

/// The page of tips.
pub fn page(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game) {
    let mut tip = |title: String, text: String, color: Color| {
        body.spawn(column(1.0)).with_children(|line| {
            line.spawn(pen.bold(title, 14.0, color));
            line.spawn(pen.plain(text, 13.0, FADED));
        });
    };
    let enemies = against(game);
    if !enemies.is_empty() {
        tip(
            texts::AGAINST.say().into(),
            texts::AGAINST_HOW.say().into(),
            GREEN,
        );
    }
    for (target, best) in enemies {
        let best: Vec<_> = best
            .into_iter()
            .map(|unit| texts::with(unit, target.is_vehicle().then(|| hold(unit, target))))
            .collect();
        tip(target.name.say().to_owned(), texts::use_against(&best), INK);
    }
    let mut roles: Vec<(Role, Vec<&str>)> = Vec::new();
    for unit in own(game) {
        let role = role(unit);
        match roles.iter_mut().find(|(other, _)| *other == role) {
            Some((_, names)) => names.push(unit.name.say()),
            None => roles.push((role, vec![unit.name.say()])),
        }
    }
    roles.sort_by_key(|(role, _)| *role);
    tip(
        texts::OWN_TROOPS.say().into(),
        texts::OWN_TROOPS_HOW.say().into(),
        GREEN,
    );
    for (role, names) in roles {
        tip(names.join(", "), texts::tip(role).into(), INK);
    }
    tip(texts::ALWAYS.say().into(), String::new(), GREEN);
    for (title, text) in texts::TACTICS {
        tip(title.say().into(), text.say().into(), INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    fn data() -> GameData {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        GameData::load(&folder).expect("data folder")
    }

    #[test]
    fn units_are_known_for_what_they_do() {
        let data = data();
        for (key, expected) in [
            ("us_leader", Role::Leader),
            ("us_spy", Role::Spy),
            ("german_sniper", Role::Sniper),
            ("french_mortar", Role::Mortar),
            ("german_machine_gun", Role::MachineGun),
            ("us_bazooka", Role::Rocket),
            ("french_antitank_gun", Role::AntiTank),
            ("soviet_engineers", Role::Engineer),
            ("german_flak", Role::Flak),
            ("german_tiger", Role::Tank),
            ("us_truck", Role::Carrier),
            ("sov80_mi24", Role::Helicopter),
            ("us_assault", Role::Squad),
        ] {
            assert_eq!(role(&data.units[key]), expected, "{key}");
        }
    }

    #[test]
    fn the_right_weapon_for_each_enemy() {
        let data = data();
        let unit = |key: &str| &data.units[key];
        let better = |one: &str, other: &str, target: &str| {
            merit(unit(one), unit(target)) > merit(unit(other), unit(target))
        };
        assert!(better("us_bazooka", "us_machine_gun", "german_panzer4"));
        assert!(better("us_machine_gun", "us_sniper", "german_assault"));
        assert!(better("us_sniper", "us_machine_gun", "german_leader"));
        assert!(better("us_mortar", "us_assault", "german_antitank_gun"));
        assert_eq!(merit(unit("us_assault"), unit("german_tiger")), 0);
    }

    #[test]
    fn every_enemy_in_sight_has_its_line() {
        let data = data();
        let scenario = data.scenarios["village"].clone();
        let mut battle = Battle::new(&data, &scenario, 1);
        for unit in &mut battle.units {
            unit.spotted = true;
        }
        let game = Game::new(data, scenario, battle);
        let enemies = against(&game);
        assert!(!enemies.is_empty());
        assert!(enemies.iter().all(|(_, best)| best.len() <= 2));
        assert!(enemies.iter().any(|(_, best)| !best.is_empty()));
    }
}
