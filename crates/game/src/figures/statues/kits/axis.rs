//! The kits of Germany and Italy in the Second World War.

mod arms;
mod build;
mod carri;
mod cars;
mod dress;
mod guns;
mod hats;
mod panzers;
mod trucks;

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Model};

use super::Kit;
use crate::figures::Look;
use crate::figures::statues::Engine;
use crate::solid::Solid;

pub const KIT: Kit = Kit {
    hat: hats::hat,
    dress: dress::dress,
    weapon: arms::weapon,
    machine,
};

/// Blackened leather: belts, pouches, boots.
const LEATHER: Vec3 = Vec3::new(0.17, 0.14, 0.12);
const TAN_LEATHER: Vec3 = Vec3::new(0.44, 0.28, 0.15);
const CANVAS: Vec3 = Vec3::new(0.56, 0.52, 0.38);
const GUNMETAL: Vec3 = Vec3::new(0.2, 0.21, 0.22);
const BRIGHT: Vec3 = Vec3::new(0.62, 0.63, 0.61);
const BAKELITE: Vec3 = Vec3::new(0.28, 0.16, 0.1);
const WALNUT: Vec3 = Vec3::new(0.4, 0.25, 0.14);
const BEECH: Vec3 = Vec3::new(0.54, 0.37, 0.2);
const BRASS: Vec3 = Vec3::new(0.68, 0.55, 0.26);
/// The dark yellow of late German weapons.
const OCHRE: Vec3 = Vec3::new(0.62, 0.54, 0.33);
const RUST: Vec3 = Vec3::new(0.4, 0.27, 0.19);
/// The two colours of the blotches on a camouflaged smock.
const BLOTCHES: [Vec3; 2] = [Vec3::new(0.3, 0.2, 0.12), Vec3::new(0.27, 0.36, 0.2)];

/// Whether these Germans wear the camouflage of the end of the war: their cloth is brown, not green.
fn camouflaged(nation: &str, look: &Look) -> bool {
    nation == "germany" && look.uniform.x > look.uniform.y
}

/// The machines of these two armies. Those that have no model of their own are built for them only.
fn machine(solid: &mut Solid, engine: &Engine) -> bool {
    let italian = engine.nation == "italy";
    let own = italian || engine.nation == "germany";
    let palette = engine.palette;
    match (engine.look.figures, engine.look.model) {
        (_, Some(Model::Panzer2)) => panzers::panzer2(solid, palette),
        (_, Some(Model::Panzer3)) => panzers::panzer3(solid, palette),
        (_, Some(Model::Panzer4)) => panzers::panzer4(solid, palette, false),
        (_, Some(Model::Panzer4Long)) => panzers::panzer4(solid, palette, true),
        (_, Some(Model::Panther)) => panzers::panther(solid, palette),
        (_, Some(Model::Tiger)) => panzers::tiger(solid, palette),
        (_, Some(Model::M14)) => carri::m14(solid, palette),
        (_, Some(Model::Semovente)) => carri::semovente(solid, palette),
        (_, Some(Model::L3)) => carri::l3(solid, palette),
        (_, Some(Model::Ab41)) => cars::ab41(solid, palette),
        (_, Some(Model::Sdkfz222)) => cars::sdkfz222(solid, palette),
        (_, Some(Model::Sdkfz251)) => cars::sdkfz251(solid, palette),
        (Figures::Truck, None) if italian => trucks::cab_over(solid, palette),
        (Figures::Truck, None) if own => trucks::bonnet(solid, palette),
        (Figures::Gun, None) if italian => guns::light_gun(solid, palette),
        (Figures::Gun, None) if own => guns::door_knocker(solid, palette),
        (Figures::Gun, Some(Model::InfantryGun)) if own => guns::infantry_gun(solid, palette),
        (Figures::Gun, Some(Model::LongGun)) if own => guns::long_gun(solid, palette),
        (Figures::Mortar, None) if own => guns::mortar(solid, palette),
        (Figures::Flak, None) if own => guns::flak(solid, palette, italian),
        (Figures::Gunners, Some(Model::Tripod)) if own => {
            guns::tripod(solid, italian, camouflaged(engine.nation, engine.look));
        }
        _ => return false,
    }
    true
}
