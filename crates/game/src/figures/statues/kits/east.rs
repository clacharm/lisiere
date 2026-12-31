//! The kits of the Soviet Union, from 1941 to Afghanistan, and those it fought there.

mod air;
mod arms;
mod cars;
mod dress;
mod forge;
mod guns;
mod hats;
mod tanks;

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Model};

use super::Kit;
use crate::figures::machines::Tone;
use crate::figures::statues::Engine;
use crate::solid::Solid;

pub const KIT: Kit = Kit {
    hat: hats::hat,
    dress: dress::dress,
    weapon: arms::weapon,
    machine,
};

/// The four armies of this kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Army {
    /// The Red Army, from 1941 to 1945.
    Red,
    /// The Soviet army in Afghanistan.
    Afghanka,
    Mujahideen,
    Insurgents,
}

impl Army {
    fn of(nation: &str) -> Option<Self> {
        Some(match nation {
            "soviet" => Self::Red,
            "soviet_afghan" => Self::Afghanka,
            "mujahideen" => Self::Mujahideen,
            "insurgents" => Self::Insurgents,
            _ => return None,
        })
    }

    /// Those who fight in their own clothes.
    const fn afghan(self) -> bool {
        matches!(self, Self::Mujahideen | Self::Insurgents)
    }
}

/// The paints of a machine.
#[derive(Debug, Clone, Copy)]
struct Paint {
    hull: Vec3,
    /// A little paler, for turrets and what catches the light.
    pale: Vec3,
    dark: Vec3,
    /// The barrels of the guns.
    barrel: Vec3,
    track: Vec3,
    steel: Vec3,
    tyre: Vec3,
    glass: Vec3,
    canvas: Vec3,
    crew: Vec3,
    skin: Vec3,
}

impl Paint {
    fn of(engine: &Engine) -> Self {
        let tone = |tone: Tone| tone.color(engine.palette);
        Self {
            hull: tone(Tone::Hull),
            pale: tone(Tone::Turret),
            dark: tone(Tone::Dark),
            barrel: tone(Tone::Hull) * 0.72,
            track: Vec3::new(0.21, 0.19, 0.17),
            steel: Vec3::new(0.22, 0.23, 0.23),
            tyre: tone(Tone::Tyre),
            glass: tone(Tone::Glass),
            canvas: tone(Tone::Canvas),
            crew: tone(Tone::Crew),
            skin: engine.palette.skin,
        }
    }
}

const WOOD: Vec3 = Vec3::new(0.47, 0.31, 0.16);
const LOG: Vec3 = Vec3::new(0.4, 0.3, 0.2);

/// The machines of Soviet make, for every army that has them; the trucks, guns, mortars and
/// machine guns on a mount of the four armies only.
fn machine(solid: &mut Solid, engine: &Engine) -> bool {
    let paint = Paint::of(engine);
    let army = Army::of(engine.nation);
    match (engine.look.figures, engine.look.model, army) {
        (_, Some(Model::T34), _) => tanks::t34(solid, &paint),
        (_, Some(Model::Kv1), _) => tanks::kv1(solid, &paint),
        (_, Some(Model::T70), _) => tanks::t70(solid, &paint),
        (_, Some(Model::T54), _) => tanks::t54(solid, &paint, false),
        (_, Some(Model::T62), _) => tanks::t54(solid, &paint, true),
        // Iraq had the first one, with its short gun.
        (_, Some(Model::Bmp), _) => tanks::bmp(solid, &paint, army.is_some()),
        (_, Some(Model::Ba64), _) => cars::ba64(solid, &paint),
        (_, Some(Model::Mi8), _) => air::mi8(solid, &paint),
        (_, Some(Model::Mi24), _) => air::mi24(solid, &paint),
        (_, Some(Model::Dshk), _) => guns::dshk(solid, &paint),
        (Figures::Truck, None, Some(_)) => cars::truck(solid, &paint),
        (Figures::Gun, None, Some(_)) => guns::antitank(solid, &paint),
        (Figures::Gun, Some(Model::FieldGun), Some(_)) => guns::field(solid, &paint),
        (Figures::Mortar, None, Some(_)) => guns::mortar(solid, &paint),
        (Figures::Gunners, Some(Model::Tripod), Some(Army::Red)) => guns::maxim(solid, &paint),
        (Figures::Gunners, Some(Model::Tripod), Some(_)) => guns::grenades(solid, &paint),
        _ => return false,
    }
    true
}
