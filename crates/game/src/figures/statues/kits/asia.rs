//! The kits of the wars of Indochina and Vietnam.

mod arms;
mod forms;
mod gear;
mod guns;
mod hats;
mod lorries;
mod rotors;
mod tanks;

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Model};

use super::Kit;
use crate::figures::men::{self, Pose};
use crate::figures::statues::Engine;
use crate::solid::Solid;

pub const KIT: Kit = Kit {
    hat: hats::hat,
    dress: gear::dress,
    weapon: arms::weapon,
    machine,
};

const LEATHER: Vec3 = Vec3::new(0.4, 0.25, 0.14);
/// Khaki webbing, haversacks and leggings.
const CANVAS: Vec3 = Vec3::new(0.6, 0.55, 0.37);
/// The steel of the weapons, blued.
const BLUED: Vec3 = Vec3::new(0.2, 0.21, 0.24);
/// A bayonet, a mess tin.
const BRIGHT: Vec3 = Vec3::new(0.66, 0.67, 0.66);
const BRASS: Vec3 = Vec3::new(0.74, 0.58, 0.24);
const BAMBOO: Vec3 = Vec3::new(0.72, 0.62, 0.36);
/// The cloth of a roll of rice.
const RICE: Vec3 = Vec3::new(0.84, 0.8, 0.66);
/// Black plastic and rubber, never quite black.
const RUBBER: Vec3 = Vec3::new(0.14, 0.14, 0.15);
const LEAF: Vec3 = Vec3::new(0.3, 0.46, 0.2);
/// Lamps and panes.
const GLASS: Vec3 = Vec3::new(0.78, 0.86, 0.86);

/// The armies of this kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Army {
    FrenchUnion,
    VietMinh,
    Usa,
    SouthVietnam,
    NorthVietnam,
    VietCong,
}

impl Army {
    fn of(nation: &str) -> Option<Self> {
        Some(match nation {
            "french_union" => Self::FrenchUnion,
            "viet_minh" => Self::VietMinh,
            "us_vietnam" => Self::Usa,
            "south_vietnam" => Self::SouthVietnam,
            "north_vietnam" => Self::NorthVietnam,
            "viet_cong" => Self::VietCong,
            _ => return None,
        })
    }

    /// The armies that walk in sandals and carry their rice in a roll.
    const fn peoples(self) -> bool {
        matches!(self, Self::VietMinh | Self::NorthVietnam | Self::VietCong)
    }
}

/// What a man is doing, from his pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Task {
    Running,
    Firing,
    Kneeling,
    Watching,
    Leading,
    Sweeping,
    Lying,
    Shouldering,
    Tending,
    Loading,
    Other,
}

impl Task {
    fn of(pose: &Pose) -> Self {
        let tasks = [
            (men::RUNNING, Self::Running),
            (men::FIRING, Self::Firing),
            (men::AIMING, Self::Kneeling),
            (men::WATCHING, Self::Watching),
            (men::LEADING, Self::Leading),
            (men::SWEEPING, Self::Sweeping),
            (men::LYING, Self::Lying),
            (men::SHOULDERING, Self::Shouldering),
            (men::TENDING, Self::Tending),
            (men::LOADING, Self::Loading),
        ];
        tasks
            .iter()
            .find(|(known, _)| known == pose)
            .map_or(Self::Other, |(_, task)| *task)
    }
}

/// The machines of these wars for every army, and the plain ones for the armies of this kit.
fn machine(solid: &mut Solid, engine: &Engine) -> bool {
    let army = Army::of(engine.nation);
    match (engine.look.figures, engine.look.model, army) {
        (_, Some(Model::Chaffee), _) => tanks::chaffee(solid, engine),
        (_, Some(Model::M48), _) => tanks::patton(solid, engine),
        (_, Some(Model::M113), _) => tanks::carrier(solid, engine),
        (_, Some(Model::Huey), _) => rotors::huey(solid, engine, false),
        (_, Some(Model::Gunship), _) => rotors::huey(solid, engine, true),
        (_, Some(Model::Howitzer), _) => guns::howitzer(solid, engine),
        (_, Some(Model::Recoilless), _) => guns::recoilless(solid, engine, army == Some(Army::Usa)),
        (_, Some(Model::Tripod), Some(army)) => guns::tripod(solid, engine, army),
        (Figures::Mortar, None, Some(army)) => guns::mortar(solid, engine, army),
        (Figures::Truck, None, Some(_)) => lorries::truck(solid, engine),
        (Figures::HalfTrack, None, Some(_)) => lorries::half_track(solid, engine),
        _ => return false,
    }
    true
}
