//! What the men wear over their uniform.

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Headgear};

use super::hats::BOTTLE;
use super::{BLOTCHES, BRIGHT, CANVAS, LEATHER, TAN_LEATHER, camouflaged};
use crate::figures::men;
use crate::figures::statues::kits::parts::{belt, pouch};
use crate::figures::statues::{Body, Soldier};
use crate::solid::Solid;

/// The fluted tin of the German gas mask.
const CANISTER: Vec3 = Vec3::new(0.3, 0.35, 0.3);
const BREAD_BAG: Vec3 = Vec3::new(0.5, 0.47, 0.34);
/// The felt cover of a flask.
const FELT: Vec3 = Vec3::new(0.38, 0.27, 0.18);
const TENT: Vec3 = Vec3::new(0.45, 0.42, 0.28);
const MESS_TIN: Vec3 = Vec3::new(0.25, 0.28, 0.25);
/// The grey-green leather of the Italian army.
const GREY_GREEN: Vec3 = Vec3::new(0.27, 0.31, 0.25);
const BLANKET: Vec3 = Vec3::new(0.5, 0.46, 0.38);

pub fn dress(solid: &mut Solid, soldier: &Soldier) -> bool {
    if soldier.nation == "italy" {
        italian(solid, soldier);
    } else {
        german(solid, soldier);
    }
    true
}

/// What a man does in his counter, for what he carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Officer,
    /// He leads a squad, with a submachine gun.
    Sergeant,
    Gunner,
    Rifleman,
}

impl Role {
    fn of(soldier: &Soldier) -> Self {
        if *soldier.pose == men::LEADING {
            Self::Officer
        } else if soldier.look.figures == Figures::Squad && *soldier.pose == men::RUNNING {
            Self::Sergeant
        } else if soldier.held == men::LIGHT_MACHINE_GUN || soldier.held.is_empty() {
            Self::Gunner
        } else {
            Self::Rifleman
        }
    }
}

/// A point on the trunk: `around` is 0 in front and grows towards his left, `rise` goes from the hip
/// (0) to the chest (1), `out` is how far from the cloth.
fn trunk(body: &Body, (around, rise): (f32, f32), out: f32) -> Vec3 {
    let (deep, wide) = (1.42 + 0.22 * rise + out, 1.95 + 0.3 * rise + out);
    body.hip.lerp(body.chest, rise) + body.front * around.cos() * deep + Vec3::Y * around.sin() * wide
}

/// A strap on the trunk, from one place to another.
fn strap(solid: &mut Solid, body: &Body, from: (f32, f32), to: (f32, f32), color: Vec3) {
    let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
    let places = [from, middle, to].map(|place| trunk(body, place, 0.02));
    solid.bar((places[0], 0.2), (places[1], 0.2), 5, color);
    solid.bar((places[1], 0.2), (places[2], 0.2), 5, color);
}

/// Leather from below the knee to the toes.
fn boots(solid: &mut Solid, body: &Body, from: f32, color: Vec3) {
    for rank in 0..2 {
        let (knee, ankle, toe) = (body.knees[rank], body.ankles[rank], body.toes[rank]);
        solid.bar((knee.lerp(ankle, from), 1.03), (ankle, 0.9), 8, color);
        solid.bar((ankle - Vec3::X * 0.2, 0.9), (toe, 0.72), 8, color);
    }
}

fn german(solid: &mut Solid, soldier: &Soldier) {
    let (body, role) = (&soldier.body, Role::of(soldier));
    boots(solid, body, 0.3, LEATHER);
    if camouflaged(soldier.nation, soldier.look) {
        blotches(solid, body);
    } else {
        collar(solid, body, BOTTLE);
    }
    belt(solid, body, LEATHER);
    pouch(solid, body, (0.0, 0.15), Vec3::new(0.1, 0.36, 0.3), BRIGHT);
    if role == Role::Officer {
        // A pistol on the left, a map case on the right, and a strap across the chest.
        pouch(solid, body, (0.85, 0.1), Vec3::new(0.3, 0.55, 0.7), LEATHER);
        pouch(solid, body, (-1.7, -0.05), Vec3::new(0.2, 0.9, 0.8), TAN_LEATHER);
        strap(solid, body, (0.6, 0.2), (-0.75, 1.2), LEATHER);
        return strap(solid, body, (-2.4, 1.2), (2.6, 0.2), LEATHER);
    }
    braces(solid, body, LEATHER);
    for way in [-1.0, 1.0] {
        match role {
            Role::Sergeant => pouch(solid, body, (way * 0.62, 0.2), Vec3::new(0.3, 0.7, 0.95), CANVAS),
            Role::Gunner if way > 0.0 => pouch(solid, body, (0.8, 0.1), Vec3::new(0.3, 0.55, 0.7), LEATHER),
            _ => pouch(
                solid,
                body,
                (way * 0.6, 0.14),
                Vec3::new(0.38, 0.75, 0.5),
                LEATHER,
            ),
        }
    }
    german_back(solid, soldier);
}

/// What hangs behind a German: the tin of his mask, his bread bag and flask, his spade.
fn german_back(solid: &mut Solid, soldier: &Soldier) {
    let body = &soldier.body;
    let tin = trunk(body, (std::f32::consts::PI, 0.16), 0.7);
    let lean = Vec3::Y * 1.2 + body.up * 0.3;
    solid.bar((tin - lean, 0.7), (tin + lean, 0.7), 8, CANISTER);
    pouch(
        solid,
        body,
        (-2.25, -0.02),
        Vec3::new(0.42, 0.95, 0.85),
        BREAD_BAG,
    );
    solid.ball(
        trunk(body, (-2.0, -0.05), 1.1),
        Vec3::new(0.62, 0.62, 0.8),
        0.0,
        6,
        FELT,
    );
    if soldier.rank.is_multiple_of(2) {
        pouch(solid, body, (1.95, -0.2), Vec3::new(0.18, 0.7, 1.25), LEATHER);
    }
    if soldier.pose.pack {
        // The rolled tent quarter, and the mess tin under it.
        let roll = trunk(body, (std::f32::consts::PI, 0.98), 0.6);
        solid.bar(
            (roll - Vec3::Y * 1.7, 0.62),
            (roll + Vec3::Y * 1.7, 0.62),
            7,
            TENT,
        );
        pouch(
            solid,
            body,
            (std::f32::consts::PI, 0.62),
            Vec3::new(0.4, 0.75, 0.6),
            MESS_TIN,
        );
    }
}

/// Two straps that hold the belt, from the pouches over the shoulders to the middle of the back.
fn braces(solid: &mut Solid, body: &Body, color: Vec3) {
    let back = std::f32::consts::PI;
    for way in [-1.0, 1.0] {
        strap(solid, body, (way * 0.5, 0.2), (way * 0.8, 1.22), color);
        strap(solid, body, (way * 2.35, 1.22), (way * (back - 0.1), 0.55), color);
    }
    strap(solid, body, (back, 0.55), (back, 0.2), color);
}

/// The collar of a tunic.
fn collar(solid: &mut Solid, body: &Body, color: Vec3) {
    let ring =
        |lift: f32, deep: f32, wide: f32| (body.chest + body.up * lift, body.front * deep, Vec3::Y * wide);
    solid.tube(&[ring(1.5, 1.05, 1.5), ring(1.95, 0.9, 1.0)], 10, color);
}

/// The blotches of a camouflaged smock, on the trunk and on the arms.
fn blotches(solid: &mut Solid, body: &Body) {
    let places = [
        (0.5, 0.75),
        (-0.7, 0.45),
        (1.6, 0.6),
        (-1.7, 0.85),
        (2.6, 0.75),
        (-2.7, 0.4),
        (0.1, 1.05),
        (3.1, 1.1),
        (-0.2, -0.1),
        (2.1, 0.0),
    ];
    for (rank, place) in places.into_iter().enumerate() {
        let at = trunk(body, place, -0.5);
        solid.ball(at, Vec3::splat(0.9), 0.0, 6, BLOTCHES[rank % 2]);
    }
    for (rank, way) in [(0, -1.0), (1, 1.0)] {
        let (shoulder, elbow, hand) = (body.shoulders[rank], body.elbows[rank], body.hands[rank]);
        let out = Vec3::Y * way * 0.3;
        solid.ball(
            shoulder.lerp(elbow, 0.5) + out,
            Vec3::splat(0.75),
            0.0,
            5,
            BLOTCHES[rank],
        );
        solid.ball(
            elbow.lerp(hand, 0.4) + out * 0.8,
            Vec3::splat(0.6),
            0.0,
            5,
            BLOTCHES[1 - rank],
        );
    }
}

fn italian(solid: &mut Solid, soldier: &Soldier) {
    let (body, cloth) = (&soldier.body, soldier.palette.cloth);
    if Role::of(soldier) == Role::Officer {
        // High boots, a brown belt with its strap over the right shoulder, a pistol.
        boots(solid, body, 0.25, TAN_LEATHER * 0.8);
        belt(solid, body, TAN_LEATHER);
        strap(solid, body, (0.7, 0.2), (-0.75, 1.22), TAN_LEATHER);
        strap(solid, body, (-2.4, 1.22), (2.5, 0.2), TAN_LEATHER);
        pouch(solid, body, (-1.2, 0.08), Vec3::new(0.3, 0.55, 0.7), TAN_LEATHER);
        return pouch(
            solid,
            body,
            (1.8, -0.05),
            Vec3::new(0.2, 0.9, 0.8),
            TAN_LEATHER * 0.8,
        );
    }
    puttees(solid, body, cloth.lerp(Vec3::splat(0.55), 0.35));
    belt(solid, body, GREY_GREEN);
    // Two pouches in the middle of the belt, held by a strap around the neck.
    for way in [-1.0, 1.0] {
        pouch(
            solid,
            body,
            (way * 0.36, 0.15),
            Vec3::new(0.42, 0.6, 0.55),
            GREY_GREEN,
        );
        strap(solid, body, (way * 0.36, 0.3), (way * 0.85, 1.22), GREY_GREEN);
    }
    // The haversack on the left hip, its strap over the right shoulder, and the flask.
    pouch(solid, body, (1.75, -0.05), Vec3::new(0.45, 1.0, 0.9), CANVAS);
    strap(solid, body, (-0.8, 1.22), (1.3, 0.25), CANVAS);
    strap(solid, body, (-2.3, 1.22), (2.3, 0.25), CANVAS);
    solid.ball(
        trunk(body, (-2.1, 0.0), 0.5),
        Vec3::new(0.62, 0.62, 0.85),
        0.0,
        6,
        cloth * 0.8,
    );
    let back = std::f32::consts::PI;
    if soldier.pose.pack && !matches!(soldier.palette.headgear, Headgear::Cap) {
        pouch(
            solid,
            body,
            (back, 0.72),
            Vec3::new(0.7, 1.45, 1.25),
            cloth * 0.72,
        );
        let roll = trunk(body, (back, 1.1), 0.75);
        solid.bar(
            (roll - Vec3::Y * 1.6, 0.55),
            (roll + Vec3::Y * 1.6, 0.55),
            7,
            BLANKET,
        );
    }
}

/// Cloth bands wound from the ankle to below the knee.
fn puttees(solid: &mut Solid, body: &Body, color: Vec3) {
    for rank in 0..2 {
        let (knee, ankle) = (body.knees[rank], body.ankles[rank]);
        solid.bar(
            (knee.lerp(ankle, 0.14), 1.06),
            (knee.lerp(ankle, 0.72), 0.92),
            8,
            color,
        );
        for turn in [0.3, 0.5] {
            let at = knee.lerp(ankle, turn);
            solid.bar(
                (at, 1.07 - 0.2 * turn),
                (at.lerp(ankle, 0.06), 1.07 - 0.2 * turn),
                8,
                color * 0.82,
            );
        }
    }
}
