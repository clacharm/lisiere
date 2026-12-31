//! What each army gives to its men, and how its machines are built. An army without a kit has the
//! plain figures.

mod asia;
mod axis;
mod east;
mod modern;
mod parts;
mod west;

use super::{Engine, Soldier};
use crate::solid::Solid;

/// The kit of an army. Each part answers whether it has built something: the plain one is used
/// otherwise.
#[derive(Debug, Clone, Copy)]
pub struct Kit {
    pub hat: fn(&mut Solid, &Soldier) -> bool,
    /// What is worn over the uniform: webbing, pouches, packs, coats.
    pub dress: fn(&mut Solid, &Soldier) -> bool,
    /// What is in the hands.
    pub weapon: fn(&mut Solid, &Soldier) -> bool,
    machine: fn(&mut Solid, &Engine) -> bool,
}

const PLAIN: Kit = Kit {
    hat: |_, _| false,
    dress: |_, _| false,
    weapon: |_, _| false,
    machine: |_, _| false,
};

impl Kit {
    pub fn of(nation: &str) -> Self {
        match nation {
            "france" | "britain" | "usa" => west::KIT,
            "germany" | "italy" => axis::KIT,
            "soviet" | "soviet_afghan" | "mujahideen" | "insurgents" => east::KIT,
            "french_union" | "viet_minh" | "us_vietnam" | "south_vietnam" | "north_vietnam" | "viet_cong" => {
                asia::KIT
            }
            "us_1991" | "france_1991" | "iraq_1991" | "us_modern" | "france_modern" => modern::KIT,
            _ => PLAIN,
        }
    }

    /// Builds a machine: its own army knows it first, then the one that made it.
    pub fn machine(solid: &mut Solid, engine: &Engine) -> bool {
        (Self::of(engine.nation).machine)(solid, engine)
            || [west::KIT, axis::KIT, east::KIT, asia::KIT, modern::KIT]
                .iter()
                .any(|kit| (kit.machine)(solid, engine))
    }
}
