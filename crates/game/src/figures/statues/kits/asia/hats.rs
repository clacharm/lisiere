//! What the men of Indochina and Vietnam wear on their heads.

use std::f32::consts::TAU;

use bevy::prelude::*;
use lisiere_rules::data::Headgear;

use super::forms::{brick, drum};
use super::{Army, BRASS, CANVAS, LEAF, LEATHER};
use crate::figures::statues::Soldier;
use crate::solid::Solid;

/// The pale cloth of a helmet cover.
const COVER: Vec3 = Vec3::new(0.56, 0.56, 0.38);
/// A small bottle under the band of a helmet.
const BOTTLE: Vec3 = Vec3::new(0.8, 0.8, 0.7);
/// The cloth of a soft hat in the bush.
const FADED: Vec3 = Vec3::new(0.42, 0.44, 0.3);

pub fn hat(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    let (head, palette) = (soldier.body.head, soldier.palette);
    if let Some(color) = palette.beret {
        beret(solid, head, color);
        return true;
    }
    let color = palette.hat();
    match (palette.headgear, army) {
        (Headgear::Helmet, Army::Usa) => covered_helmet(solid, soldier),
        (Headgear::Helmet, _) => {
            shell(solid, head, color);
            chin_strap(solid, head, 1.9, CANVAS * 0.8);
        }
        (Headgear::Bush, Army::FrenchUnion) => slouch_hat(solid, head, color.lerp(CANVAS, 0.3)),
        (Headgear::Bush, Army::Usa) => boonie(solid, head, 3.0, color),
        (Headgear::Bush, _) => boonie(solid, head, 2.5, color.lerp(FADED, 0.5)),
        (Headgear::Pith, _) => palm_helmet(solid, soldier),
        (Headgear::Conical, _) => {
            solid.cone(head + Vec3::Z * 0.5, 3.6, 2.5, 14, color);
            chin_strap(solid, head, 1.5, palette.cloth * 0.6);
        }
        (Headgear::Cap, _) => cap(solid, head, color),
        _ => return false,
    }
    true
}

/// A brim around the head: from its edge, `outer` away, up to the crown, `inner` away and `rise`
/// higher. Its left side is lifted by `lean`.
fn brim(solid: &mut Solid, edge: Vec3, (inner, outer): (f32, f32), (rise, lean): (f32, f32), color: Vec3) {
    let tilted = Vec3::new(0.0, lean.cos(), lean.sin());
    let rings = [
        (edge, Vec3::X * outer, tilted * outer),
        (edge + Vec3::Z * rise, Vec3::X * inner, Vec3::Y * inner),
    ];
    solid.tube(&rings, 14, color);
}

/// A strap from both sides of a hat to the chin.
fn chin_strap(solid: &mut Solid, head: Vec3, wide: f32, color: Vec3) {
    for side in [-1.0, 1.0] {
        let top = head + Vec3::new(0.1, side * wide, 0.45);
        let chin = head + Vec3::new(0.55, side * 0.78, -1.2);
        solid.bar((top, 0.13), (chin, 0.13), 4, color);
    }
}

/// The steel helmet of the Americans and of those they equip.
fn shell(solid: &mut Solid, head: Vec3, color: Vec3) {
    solid.ball(head + Vec3::Z * 0.2, Vec3::new(2.12, 1.98, 2.1), 1.0, 12, color);
    brim(solid, head + Vec3::Z * 0.02, (2.0, 2.35), (0.3, 0.0), color);
}

/// The same under its cloth cover, with a band that holds small things.
fn covered_helmet(solid: &mut Solid, soldier: &Soldier) {
    let (head, palette) = (soldier.body.head, soldier.palette);
    shell(solid, head, palette.cloth.lerp(COVER, 0.4));
    let band = head + Vec3::Z * 0.85;
    drum(
        solid,
        (band, 2.07),
        (band + Vec3::Z * 0.3, 2.0),
        12,
        palette.cloth * 0.5,
    );
    if soldier.rank.is_multiple_of(2) {
        let bottle = head + Vec3::new(-0.2, -2.15, 1.0);
        brick(
            solid,
            bottle - Vec3::new(0.35, 0.2, 0.4),
            bottle + Vec3::new(0.35, 0.2, 0.4),
            BOTTLE,
        );
    }
    chin_strap(solid, head, 1.9, palette.cloth * 0.6);
}

/// The French beret: pulled to the left, its badge on the right.
fn beret(solid: &mut Solid, head: Vec3, color: Vec3) {
    let band = head + Vec3::Z * 0.8;
    drum(
        solid,
        (band, 1.5),
        (band + Vec3::Z * 0.35, 1.56),
        10,
        color * 0.55,
    );
    let place = Transform::from_translation(head + Vec3::new(-0.15, 0.5, 1.2))
        .with_rotation(Quat::from_rotation_x(-0.25));
    solid.within(place, |solid| {
        solid.ball(Vec3::ZERO, Vec3::new(1.95, 2.2, 0.8), 0.0, 10, color);
    });
    solid.ball(
        head + Vec3::new(1.05, -0.95, 1.25),
        Vec3::splat(0.34),
        0.0,
        5,
        BRASS,
    );
}

/// The bush hat of the French: a soft crown, a wide brim lifted on the left.
fn slouch_hat(solid: &mut Solid, head: Vec3, color: Vec3) {
    solid.ball(head + Vec3::Z * 0.7, Vec3::new(1.8, 1.7, 1.45), 1.0, 10, color);
    brim(solid, head + Vec3::Z * 0.45, (1.7, 3.1), (0.25, 0.2), color);
    let band = head + Vec3::Z * 0.85;
    drum(solid, (band, 1.83), (band + Vec3::Z * 0.3, 1.76), 10, LEATHER);
    chin_strap(solid, head, 1.6, LEATHER);
}

/// A soft hat with a flat crown and a brim that falls.
fn boonie(solid: &mut Solid, head: Vec3, wide: f32, color: Vec3) {
    let crown = head + Vec3::Z * 0.55;
    drum(solid, (crown, 1.72), (crown + Vec3::Z * 1.4, 1.55), 10, color);
    brim(solid, head + Vec3::Z * 0.3, (1.7, wide), (0.4, 0.0), color);
    let band = head + Vec3::Z * 0.78;
    drum(solid, (band, 1.79), (band + Vec3::Z * 0.3, 1.75), 10, color * 0.7);
}

/// The helmet of woven palm under its cloth, sometimes with leaves.
fn palm_helmet(solid: &mut Solid, soldier: &Soldier) {
    let (head, color) = (soldier.body.head, soldier.palette.hat());
    solid.ball(head + Vec3::Z * 0.85, Vec3::new(1.8, 1.8, 1.5), 1.0, 10, color);
    brim(solid, head + Vec3::Z * 0.4, (1.7, 3.0), (0.6, 0.0), color);
    let band = head + Vec3::Z * 0.98;
    drum(
        solid,
        (band, 1.85),
        (band + Vec3::Z * 0.25, 1.8),
        10,
        color * 0.72,
    );
    solid.ball(head + Vec3::Z * 2.35, Vec3::splat(0.24), 0.0, 5, color * 0.72);
    if soldier.rank % 2 == 1 {
        // A few leaves under its net.
        for leaf in 0..4u8 {
            let turn = Vec2::from_angle(TAU * f32::from(leaf) / 4.0 + 0.6) * 1.5;
            let tint = LEAF * (0.75 + 0.08 * f32::from(leaf));
            solid.ball(head + turn.extend(1.7), Vec3::new(0.62, 0.5, 0.2), 0.0, 5, tint);
        }
    }
    chin_strap(solid, head, 1.7, color * 0.6);
}

/// A soft cap with a short peak.
fn cap(solid: &mut Solid, head: Vec3, color: Vec3) {
    solid.ball(head + Vec3::Z * 0.6, Vec3::new(1.72, 1.66, 1.3), 1.0, 10, color);
    brim(
        solid,
        head + Vec3::new(1.0, 0.0, 0.55),
        (1.2, 1.85),
        (0.12, 0.0),
        color * 0.8,
    );
}
