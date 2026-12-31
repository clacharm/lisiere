//! What the men of the east wear over their uniform, or in place of one.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::Army;
use super::arms::{self, Arm};
use super::forge::rod;
use crate::figures::statues::kits::parts::{belt, pouch};
use crate::figures::statues::{Body, Soldier};
use crate::solid::Solid;

const LEATHER: Vec3 = Vec3::new(0.38, 0.24, 0.13);
const JACKBOOT: Vec3 = Vec3::new(0.15, 0.13, 0.12);
/// The grey-brown wool of the rolled greatcoat.
const COAT: Vec3 = Vec3::new(0.5, 0.44, 0.34);
const CANVAS: Vec3 = Vec3::new(0.6, 0.56, 0.4);
const FLASK: Vec3 = Vec3::new(0.38, 0.42, 0.3);
const BRASS: Vec3 = Vec3::new(0.78, 0.62, 0.26);
const BREECHES: Vec3 = Vec3::new(0.22, 0.27, 0.4);
const RADIO: Vec3 = Vec3::new(0.3, 0.34, 0.27);
const RIG: Vec3 = Vec3::new(0.45, 0.47, 0.31);
const OLIVE: Vec3 = Vec3::new(0.33, 0.36, 0.23);
const SAND: Vec3 = Vec3::new(0.6, 0.54, 0.38);
const VESTS: [Vec3; 3] = [
    Vec3::new(0.37, 0.28, 0.2),
    Vec3::new(0.3, 0.33, 0.26),
    Vec3::new(0.34, 0.34, 0.37),
];
const CHIEF_VEST: Vec3 = Vec3::new(0.46, 0.2, 0.17);
const BLANKETS: [Vec3; 2] = [Vec3::new(0.66, 0.55, 0.4), Vec3::new(0.46, 0.4, 0.34)];
const SCARF: Vec3 = Vec3::new(0.74, 0.7, 0.6);
const PALE_SHOES: Vec3 = Vec3::new(0.8, 0.79, 0.74);

pub fn dress(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    let arm = Arm::of(soldier);
    match army {
        Army::Red => red(solid, soldier, arm),
        Army::Afghanka => afghanka(solid, soldier, arm),
        Army::Mujahideen | Army::Insurgents => afghan(solid, soldier, army, arm),
    }
    let busy = matches!(arm, Arm::Crew | Arm::Bomber | Arm::Glasses);
    if busy || (army.afghan() && arm == Arm::Sweep) {
        arms::slung(solid, soldier, army);
    }
    true
}

/// The Red Army: a long tunic under a belt, tall boots, the greatcoat rolled over the left shoulder.
fn red(solid: &mut Solid, soldier: &Soldier, arm: Arm) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    skirt(solid, body, cloth * 0.95, (0.9, -1.4), 0.3);
    belt(solid, body, LEATHER);
    boots(solid, body, 0.2, JACKBOOT);
    if arm == Arm::Lead {
        thighs(solid, body, BREECHES);
        for shoulder in body.shoulders {
            solid.block(shoulder + Vec3::Z * 1.05, Vec3::new(0.6, 0.95, 0.12), BRASS);
        }
        return officer(solid, body);
    }
    if soldier.rank % 3 != 2 {
        sash(solid, body, true, 0.62, COAT);
    }
    match arm {
        // The round magazines in their bag.
        Arm::Burp => pouch(solid, body, (0.9, 0.05), Vec3::new(0.4, 0.8, 0.8), CANVAS),
        Arm::Light => pouch(solid, body, (1.4, 0.0), Vec3::new(0.45, 1.1, 1.1), CANVAS),
        _ => {
            for around in [-0.6, 0.6] {
                pouch(solid, body, (around, 0.12), Vec3::new(0.32, 0.5, 0.45), LEATHER);
            }
        }
    }
    pouch(solid, body, (-2.4, 0.05), Vec3::new(0.4, 0.5, 0.7), FLASK);
    if arm == Arm::Sweep {
        // The battery of the detector.
        pouch(solid, body, (PI, 0.7), Vec3::new(0.7, 1.3, 1.3), RADIO);
    } else if soldier.pose.pack && arm != Arm::Glasses {
        let back = body.chest - body.front * 2.4 - body.up * 1.3;
        solid.ball(back, Vec3::new(1.15, 1.6, 1.7), 0.0, 8, CANVAS);
    }
}

/// The straps and cases of an officer, and the radio that follows him.
fn officer(solid: &mut Solid, body: &Body) {
    sash(solid, body, false, 0.2, LEATHER);
    pouch(solid, body, (-1.7, 0.02), Vec3::new(0.35, 0.5, 0.75), LEATHER);
    pouch(solid, body, (1.7, -0.2), Vec3::new(0.2, 0.8, 0.9), LEATHER * 1.2);
    pouch(solid, body, (PI, 0.55), Vec3::new(0.7, 1.4, 1.5), RADIO);
}

/// The Soviet army of the 1980s: magazines in pouches across the chest, tall boots, a small pack.
fn afghanka(solid: &mut Solid, soldier: &Soldier, arm: Arm) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    skirt(solid, body, cloth * 0.96, (0.9, -0.7), 0.2);
    belt(solid, body, LEATHER);
    pouch(solid, body, (0.0, 0.15), Vec3::new(0.1, 0.35, 0.3), BRASS);
    boots(solid, body, 0.25, JACKBOOT);
    pouch(solid, body, (-2.4, 0.05), Vec3::new(0.4, 0.5, 0.7), FLASK);
    match arm {
        Arm::Lead => return officer(solid, body),
        Arm::Light => pouch(solid, body, (1.4, 0.05), Vec3::new(0.45, 0.9, 0.7), OLIVE),
        _ => chest_rig(solid, body, 0.62, CANVAS),
    }
    let pack = cloth.lerp(CANVAS, 0.3) * 0.82;
    if arm == Arm::Loader {
        rockets(solid, body, pack);
    } else if soldier.pose.pack && arm != Arm::Glasses {
        pouch(solid, body, (PI, 0.8), Vec3::new(0.85, 1.5, 1.25), pack);
        let roll = body.chest - body.front * 2.4 - body.up * 3.0;
        solid.bar((roll - Vec3::Y * 1.5, 0.6), (roll + Vec3::Y * 1.5, 0.6), 7, COAT);
    }
}

/// The fighters of Afghanistan: a long tunic and wide trousers, a waistcoat, a blanket on the
/// shoulder, cartridges across the chest.
fn afghan(solid: &mut Solid, soldier: &Soldier, army: Army, arm: Arm) {
    let (body, cloth, rank) = (&soldier.body, soldier.palette.cloth, soldier.rank);
    skirt(solid, body, cloth * 1.06, (0.9, -2.7), 0.5);
    thighs(solid, body, cloth);
    shins(solid, body, cloth * 1.03);
    let insurgent = army == Army::Insurgents;
    boots(solid, body, 2.0, if insurgent { PALE_SHOES } else { LEATHER });
    let vest = if arm == Arm::Lead {
        CHIEF_VEST
    } else {
        VESTS[rank % VESTS.len()]
    };
    waistcoat(solid, body, vest);
    if insurgent {
        let neck = body.chest + body.up * 1.75;
        solid.ball(neck, Vec3::new(1.5, 1.7, 0.65), 0.0, 8, SCARF);
    } else if arm != Arm::Loader {
        sash(solid, body, true, 0.55, BLANKETS[rank % BLANKETS.len()]);
    }
    match arm {
        Arm::Light => {
            sash(solid, body, true, 0.27, BRASS);
            sash(solid, body, false, 0.27, BRASS);
        }
        Arm::Scoped => sash(solid, body, false, 0.25, LEATHER),
        Arm::Lead => {
            sash(solid, body, false, 0.25, LEATHER);
            pouch(solid, body, (PI, 0.55), Vec3::new(0.6, 1.2, 1.3), RADIO);
        }
        Arm::Loader => rockets(solid, body, VESTS[1] * 1.2),
        _ if insurgent || rank % 2 == 1 => chest_rig(solid, body, 0.45, RIG),
        _ => sash(solid, body, false, 0.25, LEATHER),
    }
}

/// A ring around the trunk.
fn hoop(body: &Body, rise: f32, deep: f32, wide: f32) -> (Vec3, Vec3, Vec3) {
    (body.hip + body.up * rise, body.front * deep, Vec3::Y * wide)
}

/// The bottom of a tunic, below the belt: from where to where above the hip, and how much it widens.
fn skirt(solid: &mut Solid, body: &Body, color: Vec3, (top, low): (f32, f32), grow: f32) {
    let rings = [
        hoop(body, top, 1.45, 2.02),
        hoop(body, low, 1.5 + grow, 2.1 + grow),
    ];
    solid.tube(&rings, 12, color);
}

/// A waistcoat without sleeves, over the tunic.
fn waistcoat(solid: &mut Solid, body: &Body, color: Vec3) {
    let tall = (body.chest - body.hip).length();
    let rings = [
        hoop(body, 0.7, 1.55, 2.1),
        hoop(body, 0.75 * tall, 1.8, 2.34),
        hoop(body, tall + 0.85, 1.64, 2.44),
        hoop(body, tall + 1.5, 1.1, 1.7),
    ];
    solid.tube(&rings, 12, color);
}

/// Wide breeches or trousers, over the thighs.
fn thighs(solid: &mut Solid, body: &Body, color: Vec3) {
    for (knee, way) in body.knees.into_iter().zip([-1.0, 1.0]) {
        let hip = body.hip + Vec3::Y * 0.95 * way;
        solid.bar((hip, 1.55), (knee, 1.15), 8, color);
    }
}

/// The wide bottoms of trousers that fall on the shoes.
fn shins(solid: &mut Solid, body: &Body, color: Vec3) {
    for (knee, ankle) in body.knees.into_iter().zip(body.ankles) {
        solid.bar((knee, 1.15), (ankle, 1.0), 8, color);
    }
}

/// Boots or shoes: how far below the knee they start, 0 at the knee and 1 at the ankle; above 1,
/// only the foot.
fn boots(solid: &mut Solid, body: &Body, top: f32, color: Vec3) {
    for rank in 0..2 {
        let (knee, ankle, toe) = (body.knees[rank], body.ankles[rank], body.toes[rank]);
        if top < 1.0 {
            solid.bar((knee.lerp(ankle, top), 1.06), (ankle, 0.92), 8, color);
        }
        solid.bar((ankle - Vec3::X * 0.2, 0.92), (toe, 0.74), 8, color);
    }
}

/// A loop around the trunk, from a hip up to the other shoulder: a rolled coat, a blanket, a strap,
/// a belt of cartridges.
fn sash(solid: &mut Solid, body: &Body, over_left: bool, thick: f32, color: Vec3) {
    let way = if over_left { 1.0 } else { -1.0 };
    let low = body.hip + body.up * 1.0 - Vec3::Y * way * 2.0;
    let high = body.chest + body.up * 1.5 + Vec3::Y * way * 1.3;
    let (middle, half) = ((low + high) / 2.0, (high - low) / 2.0);
    let reach = half + half.normalize_or_zero() * thick * 0.5;
    let deep = body.front * (1.2 + thick * 0.6);
    let at = |step: u8| {
        let turn = TAU * f32::from(step) / 14.0;
        middle + reach * turn.cos() + deep * turn.sin()
    };
    for step in 0..14 {
        solid.bar((at(step), thick), (at(step + 1), thick), 6, color);
    }
}

/// Three pouches of magazines across the chest, and their straps over the shoulders.
fn chest_rig(solid: &mut Solid, body: &Body, rise: f32, color: Vec3) {
    for around in [-0.75, 0.0, 0.75] {
        pouch(solid, body, (around, rise), Vec3::new(0.4, 0.5, 0.9), color);
    }
    for way in [-1.0, 1.0] {
        let side = Vec3::Y * 1.25 * way;
        let front = body.chest + body.front * 1.6 + side;
        let top = body.chest + body.up * 1.75 + side;
        let back = body.chest - body.front * 1.6 + side - body.up * 1.5;
        rod(solid, front, top, 0.22, color * 0.9);
        rod(solid, top, back, 0.22, color * 0.9);
    }
}

/// The pack of the man who brings the rockets, two of them showing.
fn rockets(solid: &mut Solid, body: &Body, color: Vec3) {
    pouch(solid, body, (PI, 0.7), Vec3::new(0.8, 1.4, 1.6), color);
    for y in [-0.75, 0.75] {
        let foot = body.chest - body.front * 2.4 + Vec3::Y * y + body.up * 0.6;
        let (neck, tip) = (foot + body.up * 1.2, foot + body.up * 3.4);
        solid.bar((foot, 0.3), (neck, 0.45), 6, SAND);
        solid.bar((neck, 0.8), (tip, 0.22), 7, OLIVE);
    }
}
