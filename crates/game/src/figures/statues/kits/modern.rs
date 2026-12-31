//! The kits of the Gulf War and of the wars of the years 2000.

mod armour;
mod arms;
mod boats;
mod fittings;
mod french;
mod gear;
mod posts;
mod rotors;
mod shape;
mod wheeled;

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Model};

use super::Kit;
use crate::figures::men;
use crate::figures::statues::{Engine, Soldier};
use crate::solid::Solid;

pub const KIT: Kit = Kit {
    hat: gear::hat,
    dress: gear::dress,
    weapon: arms::weapon,
    machine,
};

/// The dark metal of the weapons.
const GUNMETAL: Vec3 = Vec3::new(0.25, 0.26, 0.27);
/// Their plastic parts, and rubber.
const POLYMER: Vec3 = Vec3::new(0.17, 0.18, 0.17);
/// The green of webbing, of ammunition boxes and of launch tubes.
const OLIVE: Vec3 = Vec3::new(0.31, 0.34, 0.21);
/// The paint of rockets, bombs and shells.
const SHELL: Vec3 = Vec3::new(0.36, 0.41, 0.24);
const BRASS: Vec3 = Vec3::new(0.74, 0.58, 0.24);
/// The lenses of sights and goggles.
const LENS: Vec3 = Vec3::new(0.3, 0.42, 0.5);

/// Which army a man or a machine belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Army {
    /// The United States in 1991.
    Desert,
    France,
    Iraq,
    /// The United States in the years 2000.
    Recent,
    /// France in the years 2000.
    Marsouin,
}

impl Army {
    fn own(nation: &str) -> Option<Self> {
        Some(match nation {
            "us_1991" => Self::Desert,
            "france_1991" => Self::France,
            "iraq_1991" => Self::Iraq,
            "us_modern" => Self::Recent,
            "france_modern" => Self::Marsouin,
            _ => return None,
        })
    }

    /// An army that borrows a machine gets the one of the Gulf War.
    fn of(nation: &str) -> Self {
        Self::own(nation).unwrap_or(Self::Desert)
    }
}

/// What a man does in his counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Task {
    Rifle,
    /// Kneeling with binoculars.
    Watch,
    Chief,
    /// Lying behind a machine gun.
    Gunner,
    Marksman,
    /// Lying behind a very long rifle.
    Heavy,
    Grenadier,
    Sweeper,
    /// A tube on the shoulder.
    Tube,
    /// Dropping a bomb into a mortar.
    Loader,
    /// Serving a heavy weapon, or helping the man with the tube.
    Crew,
    Other,
}

impl Task {
    fn of(soldier: &Soldier) -> Self {
        let held = soldier.held;
        let is = |things: &[&men::Held]| things.contains(&held);
        if held.is_empty() {
            if *soldier.pose == men::LOADING {
                Self::Loader
            } else {
                Self::Crew
            }
        } else if is(&[men::RIFLE_RUNNING, men::RIFLE_FIRING, men::RIFLE_AIMING]) {
            Self::Rifle
        } else if is(&[men::BINOCULARS]) {
            Self::Watch
        } else if is(&[men::FIELD_GLASSES]) {
            Self::Chief
        } else if is(&[men::LIGHT_MACHINE_GUN]) {
            Self::Gunner
        } else if is(&[men::SCOPED_RIFLE]) {
            Self::Marksman
        } else if is(&[men::HEAVY_RIFLE]) {
            Self::Heavy
        } else if is(&[men::LAUNCHER_FIRING, men::LAUNCHER_AIMING]) {
            Self::Grenadier
        } else if is(&[men::DETECTOR]) {
            Self::Sweeper
        } else if is(&[men::JAVELIN, men::RPG]) {
            Self::Tube
        } else {
            Self::Other
        }
    }

    /// Whether his rifle hangs on his back.
    const fn slings(self) -> bool {
        matches!(self, Self::Watch | Self::Sweeper | Self::Loader | Self::Crew)
    }
}

/// Whether a man lies on the ground.
fn prone(soldier: &Soldier) -> bool {
    *soldier.pose == men::LYING
}

/// Whether a man carries rounds for the tube of his team.
fn bearer(soldier: &Soldier) -> bool {
    let look = soldier.look;
    look.figures == Figures::Rocket && look.model != Some(Model::Missile) && soldier.held.is_empty()
}

fn machine(solid: &mut Solid, engine: &Engine) -> bool {
    let (look, palette) = (engine.look, engine.palette);
    let army = Army::own(engine.nation);
    let recent = army == Some(Army::Recent);
    match (look.figures, look.model, army) {
        (_, Some(Model::Abrams), _) => armour::abrams(solid, palette, recent),
        (_, Some(Model::Leclerc), _) => french::leclerc(solid, palette),
        (_, Some(Model::T72), _) => armour::t72(solid, palette),
        (_, Some(Model::Bradley), _) => armour::bradley(solid, palette),
        (_, Some(Model::Shilka), _) => armour::shilka(solid, palette),
        (_, Some(Model::Vab), _) => wheeled::vab(solid, palette),
        (_, Some(Model::Amx10), _) => wheeled::amx10(solid, palette),
        (_, Some(Model::Humvee), _) => wheeled::humvee(solid, palette, recent),
        (_, Some(Model::Vbl), _) => french::vbl(solid, palette),
        (_, Some(Model::Apache), _) => rotors::apache(solid, palette, recent),
        (_, Some(Model::BlackHawk), _) => rotors::black_hawk(solid, palette),
        (_, Some(Model::Tigre), _) => french::tigre(solid, palette),
        (_, Some(Model::Cougar), _) => french::cougar(solid, palette),
        (_, Some(Model::Zodiac), _) => boats::zodiac(solid, palette),
        (_, Some(Model::Etraco), _) => boats::etraco(solid, palette),
        (_, Some(Model::Gazelle), _) => rotors::gazelle(solid, palette),
        (_, Some(Model::Missile), _) => posts::missile(solid, Army::of(engine.nation)),
        (Figures::Mortar, _, Some(army)) => posts::mortar(solid, palette, army),
        (Figures::Gun, Some(Model::LongGun), Some(_)) => posts::long_gun(solid, palette),
        _ => return false,
    }
    true
}
