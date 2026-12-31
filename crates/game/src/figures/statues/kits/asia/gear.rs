//! What the men of Indochina and Vietnam wear over their uniforms.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Headgear};

use super::forms::wire;
use super::{Army, BAMBOO, BRASS, BRIGHT, CANVAS, LEAF, LEATHER, RICE, RUBBER, Task};
use crate::figures::men::WOOD;
use crate::figures::statues::kits::parts::{belt, pouch};
use crate::figures::statues::{Body, Soldier};
use crate::solid::Solid;

/// The scarf of the Legion, the colour of sand.
const SAND: Vec3 = Vec3::new(0.8, 0.72, 0.52);
/// The scarf of the rangers of the South.
const MAROON: Vec3 = Vec3::new(0.55, 0.16, 0.18);
/// The pale squares of a scarf of the delta.
const CHECK: Vec3 = Vec3::new(0.74, 0.73, 0.7);
/// The brown and the green of a camouflage smock.
const BLOTCHES: [Vec3; 2] = [Vec3::new(0.42, 0.3, 0.18), Vec3::new(0.2, 0.3, 0.16)];
/// The grey green of a flak vest.
const VEST: Vec3 = Vec3::new(0.38, 0.41, 0.3);

pub fn dress(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    match army {
        Army::FrenchUnion => french(solid, soldier),
        Army::Usa => american(solid, soldier),
        Army::SouthVietnam => southern(solid, soldier),
        Army::VietMinh | Army::NorthVietnam => regular(solid, soldier, army),
        Army::VietCong => guerrilla(solid, soldier),
    }
    if Task::of(soldier.pose) == Task::Leading {
        leader(solid, soldier, army);
    }
    true
}

/// A point on the trunk: `around` it from the front towards the left, from the hip (0) to the chest
/// (1), and `out` of it.
fn on_trunk(body: &Body, (around, rise): (f32, f32), out: f32) -> Vec3 {
    let girth = if rise < 0.75 {
        Vec2::new(1.32, 1.88).lerp(Vec2::new(1.6, 2.15), rise / 0.75)
    } else {
        Vec2::new(1.6, 2.15).lerp(Vec2::new(1.45, 2.3), (rise - 0.75) / 0.43)
    };
    let away = body.front * around.cos() * (girth.x + out) + Vec3::Y * around.sin() * (girth.y + out);
    body.hip.lerp(body.chest, rise) + away
}

/// Two straps from the belt, over the shoulders and down the back.
fn braces(solid: &mut Solid, body: &Body, out: f32, color: Vec3) {
    for way in [-1.0, 1.0] {
        let path = [
            on_trunk(body, (way * 0.42, 0.12), out),
            on_trunk(body, (way * 0.5, 0.85), out),
            body.chest + body.up * (1.5 + out) + Vec3::Y * way * 1.2,
            on_trunk(body, (PI - way * 0.45, 0.85), out),
            on_trunk(body, (PI - way * 0.2, 0.12), out),
        ];
        wire(solid, &path, 0.2, 4, color);
    }
}

/// Something worn across the chest, from the left shoulder to the right hip.
fn sash(solid: &mut Solid, body: &Body, (thick, out): (f32, f32), color: Vec3) {
    let high = body.chest + body.up * 1.35 + Vec3::Y * 1.45;
    let low = body.hip + body.up * 0.5 - Vec3::Y * 2.0;
    let (middle, half, deep) = ((high + low) / 2.0, (high - low) / 2.0, body.front * (1.75 + out));
    let path: Vec<Vec3> = (0..=8u8)
        .map(|step| {
            let turn = Vec2::from_angle(TAU * f32::from(step) / 8.0);
            middle + half * turn.x + deep * turn.y
        })
        .collect();
    wire(solid, &path, thick, 5, color);
}

/// Bare feet in sandals cut from a tyre, under trousers that stop above the ankle.
fn sandals(solid: &mut Solid, soldier: &Soldier) {
    let (body, palette) = (&soldier.body, soldier.palette);
    for leg in 0..2 {
        let (knee, ankle, toe) = (body.knees[leg], body.ankles[leg], body.toes[leg]);
        let shin = |share: f32| knee.lerp(ankle, share);
        solid.bar((shin(0.55), 1.0), (shin(0.82), 0.97), 7, palette.cloth);
        solid.bar((shin(0.86), 0.9), (ankle, 0.9), 6, palette.skin);
        solid.bar((ankle - Vec3::X * 0.2, 0.9), (toe, 0.72), 6, palette.skin);
        solid.bar(
            (ankle.lerp(toe, 0.5), 0.88),
            (ankle.lerp(toe, 0.68), 0.84),
            6,
            RUBBER,
        );
    }
}

/// Something around the shins, between two shares of the way from the knee to the ankle.
fn leggings(solid: &mut Solid, body: &Body, (from, to): (f32, f32), color: Vec3) {
    for leg in 0..2 {
        let shin = |share: f32| body.knees[leg].lerp(body.ankles[leg], share);
        solid.bar((shin(from), 1.02), (shin(to), 0.95), 7, color);
    }
}

/// A pack on the back, and what is rolled on top of it.
fn pack(solid: &mut Solid, body: &Body, (half, rise): (Vec3, f32), (color, roll): (Vec3, Vec3)) {
    pouch(solid, body, (PI, rise), half, color);
    let top = body.hip.lerp(body.chest, rise) - body.front * (1.5 + half.x) + body.up * (half.z + 0.4);
    let across = Vec3::Y * (half.y + 0.15);
    solid.bar((top - across, 0.52), (top + across, 0.52), 6, roll);
}

/// A flask on a hip: on the right when `side` is negative.
fn flask(solid: &mut Solid, body: &Body, side: f32, color: Vec3) {
    pouch(solid, body, (side * 2.2, 0.0), Vec3::new(0.5, 0.55, 0.75), color);
    pouch(
        solid,
        body,
        (side * 2.2, 0.2),
        Vec3::new(0.3, 0.2, 0.2),
        color * 0.6,
    );
}

/// A scarf around the neck, one end on the chest; with squares when a second colour is given.
fn scarf(solid: &mut Solid, body: &Body, color: Vec3, squares: Option<Vec3>) {
    let neck = body.chest + body.up * 1.45;
    let rings = [
        (neck, body.front * 1.2, Vec3::Y * 1.4),
        (neck + body.up * 0.5, body.front * 0.98, Vec3::Y * 1.1),
    ];
    solid.tube(&rings, 10, color);
    pouch(solid, body, (0.4, 1.02), Vec3::new(0.1, 0.42, 0.7), color);
    let Some(dark) = squares else {
        return;
    };
    for square in 0..7u8 {
        let turn = Vec2::from_angle(TAU * f32::from(square) / 7.0 + 0.2);
        let at = neck + body.up * 0.25 + body.front * turn.x * 1.08 + Vec3::Y * turn.y * 1.24;
        solid.block(at, Vec3::splat(0.24), dark);
    }
    pouch(solid, body, (0.4, 0.98), Vec3::new(0.13, 0.2, 0.2), dark);
}

/// Leaves tied on the back, to hide from aircraft.
fn leaves(solid: &mut Solid, body: &Body) {
    let back = body.chest - body.front * 3.3 + body.up * 1.2;
    for leaf in 0..5u8 {
        let turn = Vec2::from_angle(TAU * f32::from(leaf) / 5.0) * 1.5;
        let at = back + Vec3::Y * turn.x + body.up * turn.y;
        solid.ball(
            at,
            Vec3::new(0.4, 1.1, 1.1),
            0.0,
            5,
            LEAF * (0.85 + 0.1 * f32::from(leaf % 3)),
        );
    }
}

/// A grenade with a wooden handle, in the belt.
fn stick_grenade(solid: &mut Solid, body: &Body, around: f32) {
    let low = on_trunk(body, (around, 0.05), 0.3);
    solid.bar((low, 0.2), (low + body.up * 1.3, 0.2), 5, WOOD);
    solid.bar(
        (low + body.up * 1.4, 0.4),
        (low + body.up * 2.0, 0.4),
        6,
        RUBBER * 1.6,
    );
}

/// The French: leather for the Legion, canvas and a camouflage smock for the paratroopers.
fn french(solid: &mut Solid, soldier: &Soldier) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    let para = soldier.look.beret.is_some_and(|beret| beret.x > beret.y);
    let web = if para { CANVAS } else { LEATHER };
    belt(solid, body, web);
    braces(solid, body, 0.06, web);
    if para {
        let places = [
            (0.5, 0.35),
            (-0.7, 0.72),
            (0.2, 1.0),
            (1.5, 0.6),
            (-1.6, 0.4),
            (2.6, 0.95),
            (-2.6, 0.55),
            (3.3, 0.2),
        ];
        for (rank, place) in places.into_iter().enumerate() {
            pouch(solid, body, place, Vec3::new(0.05, 0.6, 0.42), BLOTCHES[rank % 2]);
        }
    } else {
        leggings(solid, body, (0.5, 0.9), CANVAS);
        if soldier.look.beret.is_some() {
            scarf(solid, body, SAND, None);
        }
    }
    // Leather pouches for a rifle, a long canvas one for the magazines of a submachine gun.
    if Task::of(soldier.pose) == Task::Firing || para {
        pouch(solid, body, (0.75, 0.0), Vec3::new(0.42, 0.75, 1.0), CANVAS);
    } else {
        for side in [-0.6, 0.6] {
            pouch(solid, body, (side, 0.1), Vec3::new(0.42, 0.62, 0.5), LEATHER);
        }
    }
    pouch(solid, body, (2.1, 0.02), Vec3::new(0.5, 0.95, 0.85), CANVAS);
    flask(solid, body, -1.0, LEATHER.lerp(CANVAS, 0.4));
    if soldier.pose.pack {
        let sack = (Vec3::new(0.8, 1.4, 1.4), 0.62);
        pack(solid, body, sack, (cloth.lerp(CANVAS, 0.35) * 0.8, CANVAS * 0.85));
    }
}

/// The Americans: a flak vest, a belt heavy with pouches and flasks, a pack with a rolled poncho.
fn american(solid: &mut Solid, soldier: &Soldier) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    let (web, armoured) = (cloth * 0.68, soldier.palette.headgear == Headgear::Helmet);
    belt(solid, body, web);
    leggings(solid, body, (0.62, 0.88), cloth * 0.8);
    if armoured {
        let ring = |rise: f32, deep: f32, wide: f32| {
            (body.hip.lerp(body.chest, rise), body.front * deep, Vec3::Y * wide)
        };
        let rings = [
            ring(0.32, 1.62, 2.14),
            ring(0.75, 1.86, 2.4),
            ring(1.18, 1.72, 2.52),
            ring(1.34, 1.2, 1.75),
        ];
        solid.tube(&rings, 12, cloth.lerp(VEST, 0.6) * 0.92);
        let neck = body.chest + body.up * 1.5;
        let collar = [
            (neck, body.front * 1.05, Vec3::Y * 1.2),
            (neck + body.up * 0.5, body.front * 0.9, Vec3::Y * 1.0),
        ];
        solid.tube(&collar, 10, cloth.lerp(VEST, 0.6) * 0.8);
        // The flaps of its two pockets.
        for side in [-0.55, 0.55] {
            pouch(
                solid,
                body,
                (side, 0.45),
                Vec3::new(0.34, 0.62, 0.5),
                cloth.lerp(VEST, 0.6) * 0.8,
            );
        }
    }
    let out = if armoured { 0.32 } else { 0.06 };
    braces(solid, body, out, web);
    for side in [-0.7, 0.7] {
        pouch(solid, body, (side, 0.02), Vec3::new(0.5, 0.62, 0.7), web);
        // A grenade on the side of each pouch.
        let grenade = on_trunk(body, (side * 1.6, 0.0), 0.45);
        solid.ball(grenade, Vec3::new(0.36, 0.36, 0.46), 0.0, 5, cloth * 0.55);
    }
    flask(solid, body, -1.0, web);
    flask(solid, body, 1.0, web);
    match soldier.rank % 3 {
        // A towel around the neck, a belt of cartridges for the machine gun.
        1 => {
            let neck = body.chest + body.up * 1.6;
            let towel = [
                (neck, body.front * 1.25, Vec3::Y * 1.4),
                (neck + body.up * 0.45, body.front * 1.05, Vec3::Y * 1.15),
            ];
            solid.tube(&towel, 10, cloth.lerp(Vec3::splat(0.6), 0.25));
        }
        2 => sash(solid, body, (0.26, out + 0.2), BRASS),
        _ => {}
    }
    if soldier.pose.pack {
        let sack = (Vec3::new(0.85, 1.5, 1.3), 0.72);
        pack(solid, body, sack, (web, cloth.lerp(Vec3::splat(0.25), 0.5)));
    }
    pouch(solid, body, (PI, 0.0), Vec3::new(0.6, 1.2, 0.6), web);
}

/// The army of the South: American webbing, lighter, and no vest.
fn southern(solid: &mut Solid, soldier: &Soldier) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    let web = cloth.lerp(CANVAS, 0.25) * 0.72;
    belt(solid, body, web);
    braces(solid, body, 0.06, web);
    for side in [-0.7, 0.7] {
        pouch(solid, body, (side, 0.02), Vec3::new(0.45, 0.6, 0.65), web);
    }
    flask(solid, body, -1.0, web);
    if soldier.look.figures == Figures::Scouts {
        scarf(solid, body, MAROON, None);
    }
    if soldier.rank % 2 == 1 {
        sash(solid, body, (0.3, 0.12), cloth.lerp(CANVAS, 0.5));
    }
    if soldier.pose.pack {
        let sack = (Vec3::new(0.75, 1.3, 1.2), 0.66);
        pack(solid, body, sack, (web, cloth * 0.75));
    }
}

/// The regulars of the Viêt-Minh and of the North: sandals, a roll of rice, a small pack.
fn regular(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    let task = Task::of(soldier.pose);
    let web = if army == Army::VietMinh {
        LEATHER * 0.9
    } else {
        CANVAS * 0.82
    };
    sandals(solid, soldier);
    belt(solid, body, web);
    solid.block(
        on_trunk(body, (0.0, 0.15), 0.12),
        Vec3::new(0.12, 0.3, 0.26),
        BRASS,
    );
    if soldier.palette.headgear == Headgear::Conical {
        // A partisan: a bag of cloth on the hip, and his rice.
        sash(solid, body, (0.5, 0.0), RICE);
        pouch(solid, body, (1.9, 0.05), Vec3::new(0.5, 0.9, 0.8), CANVAS * 0.8);
        return;
    }
    if soldier.palette.headgear == Headgear::Cap {
        // A sapper travels light: charges in two bags.
        for side in [-1.9, 1.9] {
            pouch(solid, body, (side, 0.1), Vec3::new(0.55, 0.85, 0.8), CANVAS * 0.8);
        }
        sash(solid, body, (0.22, 0.05), CANVAS * 0.8);
        return;
    }
    if army == Army::NorthVietnam && matches!(task, Task::Running | Task::Firing) {
        // Three magazines across the chest.
        for side in [-0.62, 0.0, 0.62] {
            pouch(solid, body, (side, 0.62), Vec3::new(0.4, 0.48, 0.95), CANVAS);
        }
        braces(solid, body, 0.06, CANVAS * 0.82);
    } else {
        sash(solid, body, (0.5, 0.0), RICE);
        for side in [-0.6, 0.6] {
            pouch(solid, body, (side, 0.08), Vec3::new(0.4, 0.6, 0.5), web);
        }
    }
    flask(solid, body, 1.0, cloth.lerp(BRIGHT, 0.3));
    if soldier.rank.is_multiple_of(2) {
        stick_grenade(solid, body, -1.3);
    }
    if soldier.pose.pack {
        let sack = (Vec3::new(0.75, 1.35, 1.25), 0.64);
        pack(solid, body, sack, (cloth.lerp(CANVAS, 0.45) * 0.85, BAMBOO * 0.9));
        if soldier.rank.is_multiple_of(2) {
            leaves(solid, body);
        }
    }
}

/// The Viêt-Cong: a checked scarf, sandals, and what a peasant can carry.
fn guerrilla(solid: &mut Solid, soldier: &Soldier) {
    let body = &soldier.body;
    sandals(solid, soldier);
    scarf(solid, body, CHECK, Some(RUBBER * 1.5));
    belt(solid, body, CANVAS * 0.75);
    if soldier.rank.is_multiple_of(2) {
        sash(solid, body, (0.48, 0.0), RICE);
        stick_grenade(solid, body, 1.3);
    } else {
        sash(solid, body, (0.28, 0.05), CANVAS);
    }
    for side in [-0.6, 0.6] {
        pouch(
            solid,
            body,
            (side, 0.08),
            Vec3::new(0.38, 0.55, 0.45),
            CANVAS * 0.8,
        );
    }
    if soldier.pose.pack {
        pouch(solid, body, (2.2, 0.1), Vec3::new(0.55, 0.95, 0.9), CANVAS * 0.9);
    }
}

/// What tells the leader: a radio on his back, a pistol and a map case.
fn leader(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    let set = if army.peoples() {
        cloth.lerp(CANVAS, 0.4) * 0.8
    } else {
        cloth * 0.62
    };
    pouch(solid, body, (PI, 0.62), Vec3::new(0.8, 1.35, 1.9), set);
    pouch(solid, body, (PI, 0.98), Vec3::new(0.85, 1.1, 0.25), set * 0.7);
    pouch(solid, body, (-1.7, 0.0), Vec3::new(0.4, 0.5, 0.8), LEATHER);
    pouch(
        solid,
        body,
        (1.75, -0.08),
        Vec3::new(0.2, 0.85, 0.75),
        LEATHER.lerp(CANVAS, 0.3),
    );
}
