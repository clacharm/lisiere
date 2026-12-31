//! The kits of France, Britain and the United States in the Second World War.

mod arms;
mod boats;
mod cars;
mod dress;
mod guns;
mod hats;
mod loads;
mod tanks;
mod tools;

use lisiere_rules::data::{Figures, Model};

use super::Kit;
use crate::figures::men;
use crate::figures::statues::{Engine, Soldier};
use crate::solid::Solid;

pub const KIT: Kit = Kit {
    hat: hats::hat,
    dress: dress::dress,
    weapon: arms::weapon,
    machine,
};

/// The three armies of this kit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Army {
    France,
    Britain,
    Usa,
}

impl Army {
    fn of(nation: &str) -> Option<Self> {
        match nation {
            "france" => Some(Self::France),
            "britain" => Some(Self::Britain),
            "usa" => Some(Self::Usa),
            _ => None,
        }
    }
}

/// Who leads: the officer of a command post, the sergeant who runs ahead of his squad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grade {
    Plain,
    Sergeant,
    Officer,
}

impl Grade {
    fn of(soldier: &Soldier) -> Self {
        match soldier.look.figures {
            Figures::Leader if *soldier.pose == men::LEADING => Self::Officer,
            Figures::Squad if soldier.rank == 0 => Self::Sergeant,
            _ => Self::Plain,
        }
    }
}

/// Builds the machines of this kit: those made by the three armies, whoever uses them, and the
/// plain ones of the three armies.
fn machine(solid: &mut Solid, engine: &Engine) -> bool {
    let army = Army::of(engine.nation);
    match (engine.look.figures, engine.look.model, army) {
        (_, Some(Model::Sherman), _) | (Figures::Tank, None, Some(_)) => tanks::sherman(solid, engine, false),
        (_, Some(Model::Firefly), _) => tanks::sherman(solid, engine, true),
        (_, Some(Model::M10), _) => tanks::destroyer(solid, engine),
        (_, Some(Model::Somua), _) => tanks::somua(solid, engine),
        (_, Some(Model::Hotchkiss), _) => tanks::hotchkiss(solid, engine),
        (_, Some(Model::Stuart), _) | (Figures::LightTank, None, Some(_)) => tanks::stuart(solid, engine),
        (_, Some(Model::Cromwell), _) => tanks::cromwell(solid, engine),
        (_, Some(Model::Churchill), _) => tanks::churchill(solid, engine),
        (_, Some(Model::Carrier), _) => tanks::carrier(solid, engine),
        (_, Some(Model::Panhard), _) | (Figures::ArmouredCar, None, Some(_)) => cars::panhard(solid, engine),
        (_, Some(Model::M8), _) => cars::greyhound(solid, engine),
        (_, Some(Model::Daimler), _) => cars::daimler(solid, engine),
        (_, Some(Model::M16), _) => cars::half_track(solid, engine, true),
        (Figures::HalfTrack, None, Some(_)) => cars::half_track(solid, engine, false),
        (Figures::Truck, None, Some(army)) => cars::truck(solid, engine, army),
        (_, Some(Model::Bofors), _) => guns::bofors(solid, engine),
        (Figures::Flak, None, Some(_)) => guns::twin_flak(solid, engine),
        (Figures::Gun, None, Some(army)) => guns::antitank(solid, engine, army),
        (Figures::Gun, Some(Model::LongGun), Some(_)) => guns::long_gun(solid, engine),
        (Figures::Gun, Some(Model::FieldGun), Some(_)) => guns::field_gun(solid, engine),
        (Figures::Gun, Some(Model::InfantryGun), Some(_)) => guns::seventy_five(solid, engine),
        (Figures::Mortar, None, Some(_)) => guns::mortar(solid, engine),
        (Figures::Gunners, Some(Model::Tripod), Some(army)) => guns::machine_gun(solid, engine, army),
        (Figures::Barge, None, Some(army)) => boats::barge(solid, engine, army),
        (Figures::TankBarge, None, Some(_)) => boats::tank_barge(solid, engine),
        (_, Some(Model::Cruiser), _) => boats::cruiser(solid, engine),
        (Figures::Ship, None, Some(army)) => boats::destroyer(solid, engine, army),
        _ => return false,
    }
    true
}
