//! What the men of the three armies wear over their uniform.

use std::f32::consts::PI;

use bevy::prelude::*;

use crate::figures::men::WOOD;
use crate::figures::statues::{Body, Soldier};
use crate::solid::Solid;

use super::super::parts;
use super::arms::{self, Kind};
use super::tools::{BRIGHT, CANVAS, LEATHER, SIDES, WEBBING, pouch, spot, strap};
use super::{Army, Grade};

/// The felt around a water bottle.
const FELT: Vec3 = Vec3::new(0.45, 0.37, 0.24);
/// The pale canvas of a French haversack.
const LINEN: Vec3 = Vec3::new(0.74, 0.68, 0.52);
/// The paint of a wireless set.
const WIRELESS: Vec3 = Vec3::new(0.3, 0.33, 0.25);
/// The light poplin of the American field jacket, to mix with the uniform.
const POPLIN: Vec3 = Vec3::new(0.8, 0.74, 0.54);
/// What makes the cloth of American trousers out of that of the uniform.
const TROUSERS: Vec3 = Vec3::new(0.84, 0.78, 0.74);
/// Russet shoes.
const RUSSET: Vec3 = Vec3::new(0.38, 0.22, 0.13);

pub fn dress(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    match army {
        Army::France => french(solid, soldier),
        Army::Britain => british(solid, soldier),
        Army::Usa => american(solid, soldier),
    }
    true
}

/// Khaki greatcoat with its skirts, puttees, fawn leather, a pale haversack and a pack with its roll.
fn french(solid: &mut Solid, soldier: &Soldier) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    if Grade::of(soldier) == Grade::Officer {
        shins(solid, body, (0.1, 0.95), (1.1, 0.96), LEATHER * 0.8);
        parts::belt(solid, body, LEATHER);
        // The strap of his belt crosses his chest.
        let across = [
            (-0.9, 0.2, 1.05),
            (0.0, 0.7, 1.12),
            (0.9, 1.22, 0.9),
            (PI / 2.0, 1.37, 0.62),
        ];
        strap(solid, body, &across, LEATHER);
        strap(
            solid,
            body,
            &[(PI / 2.0, 1.37, 0.62), (2.4, 0.8, 1.1), (-2.6, 0.2, 1.05)],
            LEATHER,
        );
        pouch(
            solid,
            body,
            (-1.75, -0.08, 1.0),
            Vec3::new(0.35, 0.6, 0.8),
            LEATHER * 0.85,
        );
        pouch(
            solid,
            body,
            (1.9, -0.2, 1.0),
            Vec3::new(0.25, 0.95, 0.85),
            LEATHER,
        );
        return wireless(solid, body);
    }
    shins(solid, body, (0.1, 0.9), (1.08, 0.95), cloth * 0.8);
    coat(solid, body, cloth * 0.93);
    parts::belt(solid, body, LEATHER);
    for around in [-0.62, 0.62, PI] {
        pouch(
            solid,
            body,
            (around, 0.14, 1.0),
            Vec3::new(0.42, 0.6, 0.5),
            LEATHER,
        );
    }
    braces(solid, body, LEATHER);
    // The haversack hangs on the left hip from the right shoulder, the water bottle on the right hip.
    pouch(
        solid,
        body,
        (1.95, -0.1, 1.05),
        Vec3::new(0.45, 0.95, 0.85),
        LINEN,
    );
    strap(
        solid,
        body,
        &[(1.6, 0.1, 1.1), (0.7, 0.75, 1.14), (-0.75, 1.22, 0.92)],
        LINEN,
    );
    flask(solid, body, -2.0, FELT);
    if soldier.rank % 2 == 1 {
        // The round tin of his mask.
        pouch(
            solid,
            body,
            (1.1, 0.0, 1.05),
            Vec3::new(0.5, 0.55, 0.8),
            cloth * 0.7,
        );
    }
    if soldier.pose.pack {
        pouch(
            solid,
            body,
            (PI, 0.7, 1.0),
            Vec3::new(0.85, 1.45, 1.25),
            cloth * 0.72,
        );
        // A rolled blanket around the pack, and the mess tin on it.
        let top = spot(body, PI, 1.05, 1.6);
        let ends = SIDES.map(|side| spot(body, PI, 0.5, 1.6) + Vec3::Y * side * 1.75);
        let roll = cloth.lerp(LINEN, 0.5);
        solid.bar((ends[0], 0.5), (top - Vec3::Y * 1.5, 0.5), 6, roll);
        solid.bar((top - Vec3::Y * 1.5, 0.5), (top + Vec3::Y * 1.5, 0.5), 6, roll);
        solid.bar((top + Vec3::Y * 1.5, 0.5), (ends[1], 0.5), 6, roll);
        solid.ball(
            spot(body, PI, 0.8, 2.15),
            Vec3::new(0.4, 0.75, 0.55),
            0.0,
            6,
            BRIGHT,
        );
    }
}

/// Battledress, pale webbing with two large pouches on the chest, anklets, a small pack.
fn british(solid: &mut Solid, soldier: &Soldier) {
    let body = &soldier.body;
    shins(solid, body, (0.6, 0.93), (1.0, 0.96), WEBBING);
    parts::belt(solid, body, WEBBING);
    braces(solid, body, WEBBING);
    if Grade::of(soldier) == Grade::Officer {
        pouch(
            solid,
            body,
            (-1.75, -0.08, 1.0),
            Vec3::new(0.35, 0.6, 0.8),
            WEBBING,
        );
        pouch(
            solid,
            body,
            (1.9, -0.2, 1.0),
            Vec3::new(0.25, 0.95, 0.85),
            WEBBING * 0.9,
        );
        pouch(solid, body, (0.6, 0.2, 1.0), Vec3::new(0.3, 0.4, 0.4), WEBBING);
        return wireless(solid, body);
    }
    for around in [-0.64, 0.64] {
        pouch(
            solid,
            body,
            (around, 0.42, 1.0),
            Vec3::new(0.5, 0.62, 0.95),
            WEBBING,
        );
    }
    flask(solid, body, -2.0, FELT);
    // The bayonet in its scabbard, on the left hip.
    let hilt = spot(body, 1.9, 0.1, 1.12);
    solid.bar(
        (hilt, 0.22),
        (hilt - body.up * 2.6 - body.front * 0.5, 0.16),
        5,
        LEATHER * 0.45,
    );
    if soldier.pose.pack {
        pouch(
            solid,
            body,
            (PI, 0.76, 1.0),
            Vec3::new(0.7, 1.4, 1.15),
            WEBBING * 0.9,
        );
        // His cape rolled on the pack, and his tool under it.
        let top = spot(body, PI, 1.07, 1.5);
        solid.bar(
            (top - Vec3::Y * 1.3, 0.45),
            (top + Vec3::Y * 1.3, 0.45),
            6,
            soldier.palette.cloth * 0.75,
        );
        pouch(
            solid,
            body,
            (PI, 0.08, 1.0),
            Vec3::new(0.4, 0.8, 0.6),
            WEBBING * 0.82,
        );
        let helve = spot(body, PI, 0.0, 1.7) + Vec3::Y * 0.9;
        solid.bar((helve, 0.16), (helve + body.up * 2.6, 0.16), 5, WOOD);
    }
}

/// A light field jacket over darker trousers, canvas leggings, a belt of small pockets, a tall pack
/// with its shovel.
fn american(solid: &mut Solid, soldier: &Soldier) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    let grade = Grade::of(soldier);
    jacket(solid, body, cloth.lerp(POPLIN, 0.3));
    // The wool of the trousers is browner and darker.
    for rank in 0..2 {
        let hip = body.hip + Vec3::Y * if rank == 0 { -0.95 } else { 0.95 };
        solid.bar((hip, 1.44), (body.knees[rank], 1.09), 8, cloth * TROUSERS);
    }
    shins(solid, body, (0.18, 0.92), (1.07, 0.95), CANVAS * 0.86);
    for rank in 0..2 {
        let (ankle, toe) = (body.ankles[rank], body.toes[rank]);
        solid.bar((ankle - Vec3::X * 0.2, 0.9), (toe, 0.72), 8, RUSSET);
    }
    parts::belt(solid, body, CANVAS);
    braces(solid, body, CANVAS);
    flask(solid, body, -2.25, CANVAS * 0.9);
    if grade == Grade::Officer {
        pouch(solid, body, (-1.6, -0.3, 1.0), Vec3::new(0.35, 0.6, 0.9), RUSSET);
        pouch(
            solid,
            body,
            (1.9, -0.2, 1.0),
            Vec3::new(0.25, 0.95, 0.85),
            CANVAS * 0.9,
        );
        pouch(solid, body, (0.75, 0.14, 1.0), Vec3::new(0.28, 0.36, 0.4), CANVAS);
        return wireless(solid, body);
    }
    match arms::carried(Army::Usa, soldier).map(|arm| arm.kind) {
        // Long pockets for the magazines of a submachine gun, or of an automatic rifle.
        Some(Kind::Submachine) => {
            pouch(solid, body, (0.7, 0.16, 1.0), Vec3::new(0.3, 0.85, 0.62), CANVAS);
            pouch(solid, body, (-1.6, -0.3, 1.0), Vec3::new(0.35, 0.6, 0.9), RUSSET);
        }
        Some(Kind::Automatic) => {
            for around in [-1.2, -0.62, 0.62, 1.2] {
                pouch(
                    solid,
                    body,
                    (around, 0.16, 1.0),
                    Vec3::new(0.36, 0.5, 0.62),
                    CANVAS,
                );
            }
        }
        _ => {
            for around in [-1.3, -0.82, -0.36, 0.36, 0.82, 1.3] {
                pouch(
                    solid,
                    body,
                    (around, 0.15, 1.0),
                    Vec3::new(0.26, 0.34, 0.44),
                    CANVAS,
                );
            }
        }
    }
    pouch(
        solid,
        body,
        (-1.75, 0.1, 1.0),
        Vec3::new(0.25, 0.4, 0.35),
        CANVAS * 0.95,
    );
    if soldier.pose.pack {
        pouch(
            solid,
            body,
            (PI, 0.84, 1.0),
            Vec3::new(0.7, 1.2, 1.45),
            CANVAS * 0.88,
        );
        pouch(
            solid,
            body,
            (PI, 0.3, 1.0),
            Vec3::new(0.5, 0.9, 0.5),
            CANVAS * 0.8,
        );
        // The shovel, its handle up.
        let blade = spot(body, PI, 0.7, 2.0);
        pouch(
            solid,
            body,
            (PI, 0.62, 1.94),
            Vec3::new(0.12, 0.6, 0.75),
            soldier.palette.hull * 0.75,
        );
        solid.bar((blade + body.up, 0.18), (blade + body.up * 3.0, 0.18), 5, WOOD);
        let grip = blade + body.up * 3.0;
        solid.bar(
            (grip - Vec3::Y * 0.6, 0.18),
            (grip + Vec3::Y * 0.6, 0.18),
            5,
            WOOD,
        );
    }
}

/// Something wound or laced around both shins, between two shares of the way from knee to ankle.
fn shins(solid: &mut Solid, body: &Body, (from, to): (f32, f32), (thick, thin): (f32, f32), color: Vec3) {
    for rank in 0..2 {
        let (knee, ankle) = (body.knees[rank], body.ankles[rank]);
        solid.bar(
            (knee.lerp(ankle, from), thick),
            (knee.lerp(ankle, to), thin),
            8,
            color,
        );
    }
}

/// The skirts of a greatcoat, which follow the legs.
fn coat(solid: &mut Solid, body: &Body, color: Vec3) {
    let knees = (body.knees[0] + body.knees[1]) / 2.0;
    let stride = (body.knees[0] - body.knees[1]).dot(body.front).abs();
    let (waist, hem) = (body.hip + body.up * 0.8, body.hip.lerp(knees, 0.62));
    let fold = |at: Vec3, deep: f32, wide: f32| (at, body.front * deep, Vec3::Y * wide);
    let skirts = [
        fold(waist, 1.42, 1.98),
        fold(waist.lerp(hem, 0.5), 1.75 + 0.12 * stride, 2.3),
        fold(hem, 1.95 + 0.25 * stride, 2.5),
    ];
    solid.tube(&skirts, 12, color);
}

/// A short jacket of another cloth, over the trunk and the arms.
fn jacket(solid: &mut Solid, body: &Body, color: Vec3) {
    let (up, front) = (body.up, body.front);
    let fold = |at: Vec3, deep: f32, wide: f32| (at, front * deep, Vec3::Y * wide);
    let trunk = [
        fold(body.hip - up * 0.3, 1.5, 2.1),
        fold(body.hip + up * 0.8, 1.38, 1.93),
        fold(body.hip.lerp(body.chest, 0.75), 1.68, 2.23),
        fold(body.chest + up * 0.8, 1.53, 2.38),
        fold(body.chest + up * 1.63, 0.95, 1.45),
    ];
    solid.tube(&trunk, 12, color);
    for rank in 0..2 {
        let (shoulder, elbow, hand) = (body.shoulders[rank], body.elbows[rank], body.hands[rank]);
        solid.bar((shoulder, 1.1), (elbow, 0.87), 8, color);
        solid.bar((elbow, 0.85), (hand.lerp(elbow, 0.22), 0.68), 8, color);
    }
}

/// Straps from the belt over both shoulders and down the back.
fn braces(solid: &mut Solid, body: &Body, color: Vec3) {
    for side in SIDES {
        let path = [
            (side * 0.5, 0.25, 1.06),
            (side * 0.48, 0.95, 1.13),
            (side * 1.0, 1.27, 0.88),
            (side * PI / 2.0, 1.38, 0.63),
            (side * (PI - 1.0), 1.27, 0.88),
            (side * (PI - 0.48), 0.95, 1.13),
            (side * (PI - 0.3), 0.25, 1.06),
        ];
        strap(solid, body, &path, color);
    }
}

/// A water bottle behind a hip.
fn flask(solid: &mut Solid, body: &Body, around: f32, color: Vec3) {
    solid.ball(
        spot(body, around, -0.08, 1.22),
        Vec3::new(0.62, 0.62, 0.85),
        0.0,
        7,
        color,
    );
}

/// The wireless set on the back of a leader: its aerial stands behind him.
fn wireless(solid: &mut Solid, body: &Body) {
    pouch(solid, body, (PI, 0.55, 0.9), Vec3::new(0.8, 1.4, 1.6), WIRELESS);
    pouch(
        solid,
        body,
        (PI, 1.0, 1.0),
        Vec3::new(0.5, 0.9, 0.2),
        WIRELESS * 0.7,
    );
    for side in SIDES {
        let path = [
            (side * 0.7, 0.5, 1.1),
            (side * 0.6, 1.0, 1.13),
            (side * PI / 2.0, 1.38, 0.63),
        ];
        strap(solid, body, &path, WIRELESS * 1.5);
    }
}
