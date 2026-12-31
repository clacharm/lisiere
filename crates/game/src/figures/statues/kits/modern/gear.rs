//! What the men of the modern armies wear: helmets, vests, webbing and packs.

use std::f32::consts::PI;

use bevy::prelude::*;
use lisiere_rules::data::Headgear;

use super::super::parts;
use super::{Army, BRASS, LENS, OLIVE, POLYMER, Task, prone};
use crate::figures::statues::{Body, Soldier};
use crate::solid::Solid;

/// The green vests and covers that the Americans still wore over their desert uniforms.
const WOODLAND: Vec3 = Vec3::new(0.27, 0.33, 0.2);
const COYOTE: Vec3 = Vec3::new(0.56, 0.48, 0.34);
/// The canvas of the Iraqi pouches.
const CANVAS: Vec3 = Vec3::new(0.55, 0.52, 0.34);
/// The sand scarf of the French in the desert.
const SCARF: Vec3 = Vec3::new(0.84, 0.76, 0.58);
const LEATHER: Vec3 = Vec3::new(0.4, 0.25, 0.14);
const BLANKET: Vec3 = Vec3::new(0.5, 0.46, 0.4);
/// A rolled sleeping mat.
const MAT: Vec3 = Vec3::new(0.4, 0.46, 0.36);

/// A ring of a helmet: its height over the middle of the head, how far forward it is, its half
/// length, how much its front rises, and its half width.
type Rim = [f32; 5];

const PASGT: &[Rim] = &[
    [-0.35, -0.15, 2.0, 0.95, 2.05],
    [-0.05, -0.1, 1.9, 0.75, 1.92],
    [0.9, 0.0, 1.92, 0.25, 1.85],
    [1.75, 0.0, 1.55, 0.0, 1.5],
    [2.3, 0.0, 0.8, 0.0, 0.75],
];
/// Cut higher over the ears.
const MICH: &[Rim] = &[
    [0.15, -0.1, 1.95, 0.5, 1.9],
    [0.45, -0.05, 1.9, 0.4, 1.85],
    [1.1, 0.0, 1.88, 0.15, 1.8],
    [1.85, 0.0, 1.5, 0.0, 1.45],
    [2.3, 0.0, 0.75, 0.0, 0.7],
];
/// The French steel helmet of 1978, with a small rolled edge.
const F1: &[Rim] = &[
    [-0.1, -0.15, 2.04, 0.6, 2.02],
    [0.12, -0.12, 1.9, 0.55, 1.86],
    [1.0, 0.0, 1.88, 0.15, 1.8],
    [1.8, 0.0, 1.45, 0.0, 1.4],
    [2.25, 0.0, 0.7, 0.0, 0.65],
];
/// The round Iraqi helmet.
const M80: &[Rim] = &[
    [0.1, -0.1, 2.0, 0.45, 1.95],
    [0.5, 0.0, 1.95, 0.2, 1.9],
    [1.5, 0.0, 1.6, 0.0, 1.55],
    [2.15, 0.0, 0.8, 0.0, 0.75],
];

pub fn hat(solid: &mut Solid, soldier: &Soldier) -> bool {
    let (head, palette) = (soldier.body.head, soldier.palette);
    let cover = palette.cloth * 1.08;
    if let Some(color) = palette.beret {
        beret(solid, head, color);
        return true;
    }
    match (palette.headgear, Army::of(soldier.nation)) {
        (Headgear::Bush, _) => boonie(solid, head, cover),
        (Headgear::Cap, _) => patrol_cap(solid, head, cover),
        (Headgear::Modern | Headgear::Helmet, Army::Desert) => {
            shell(solid, head, PASGT, cover);
            band(solid, head, (0.5, 0.85), WOODLAND);
        }
        (Headgear::Modern | Headgear::Helmet, Army::Recent) => {
            shell(solid, head, MICH, cover);
            mount(solid, head, soldier.rank.is_multiple_of(2));
            if soldier.rank % 2 == 1 {
                goggles(solid, head, 1.1, COYOTE);
            }
        }
        (Headgear::Modern | Headgear::Helmet, Army::Marsouin) => {
            shell(solid, head, PASGT, cover);
            band(solid, head, (0.5, 0.8), cover * 0.75);
            mount(solid, head, soldier.rank % 2 == 1);
            chin_strap(solid, head, OLIVE);
        }
        (Headgear::Modern | Headgear::Helmet, Army::France) => {
            shell(solid, head, F1, cover);
            goggles(solid, head, 0.95, SCARF * 0.8);
            chin_strap(solid, head, OLIVE);
        }
        (Headgear::Modern | Headgear::Helmet, Army::Iraq) => {
            shell(solid, head, M80, palette.hat());
            chin_strap(solid, head, LEATHER);
        }
        _ => return false,
    }
    true
}

fn rim(head: Vec3, [lift, shift, long, rise, wide]: Rim) -> (Vec3, Vec3, Vec3) {
    (
        head + Vec3::new(shift, 0.0, lift),
        Vec3::new(long, 0.0, rise),
        Vec3::Y * wide,
    )
}

fn shell(solid: &mut Solid, head: Vec3, rims: &[Rim], color: Vec3) {
    let rings: Vec<_> = rims.iter().map(|ring| rim(head, *ring)).collect();
    solid.tube(&rings, 12, color);
}

/// A band around a helmet, between two heights.
fn band(solid: &mut Solid, head: Vec3, (low, high): (f32, f32), color: Vec3) {
    let rings = [
        rim(head, [low, -0.03, 2.0, 0.45, 1.96]),
        rim(head, [high, 0.0, 1.99, 0.3, 1.93]),
    ];
    solid.tube(&rings, 12, color);
}

/// Dust goggles pushed up on the front of a helmet.
fn goggles(solid: &mut Solid, head: Vec3, lift: f32, strap: Vec3) {
    band(solid, head, (lift - 0.15, lift + 0.15), strap);
    for side in [-0.55, 0.55] {
        let at = head + Vec3::new(1.78, side, lift + 0.12);
        solid.ball(at, Vec3::new(0.36, 0.5, 0.36), 0.0, 6, LENS);
    }
}

/// The plate for night glasses on the front of a helmet, with them turned up or not.
fn mount(solid: &mut Solid, head: Vec3, glasses: bool) {
    solid.block(
        head + Vec3::new(1.92, 0.0, 1.0),
        Vec3::new(0.16, 0.42, 0.36),
        POLYMER,
    );
    if glasses {
        let (hinge, back, eye) = (
            head + Vec3::new(2.15, 0.0, 1.25),
            head + Vec3::new(2.3, 0.0, 1.95),
            head + Vec3::new(2.85, 0.0, 2.75),
        );
        solid.bar((hinge, 0.2), (back, 0.2), 5, POLYMER);
        solid.bar((back, 0.36), (eye, 0.32), 6, POLYMER * 1.3);
    }
}

fn chin_strap(solid: &mut Solid, head: Vec3, color: Vec3) {
    for side in [-1.0, 1.0] {
        let (ear, chin) = (
            head + Vec3::new(0.1, side * 1.8, 0.2),
            head + Vec3::new(0.85, side * 0.8, -1.45),
        );
        solid.bar((ear, 0.13), (chin, 0.13), 4, color);
    }
}

/// A beret pulled down over the right ear.
fn beret(solid: &mut Solid, head: Vec3, color: Vec3) {
    let rings = [
        rim(head, [0.5, -0.05, 1.5, 0.3, 1.42]),
        rim(head, [1.0, -0.05, 1.56, 0.25, 1.48]),
    ];
    solid.tube(&rings, 12, color * 0.75);
    let crown = head + Vec3::new(-0.3, -0.55, 1.2);
    solid.ball(crown, Vec3::new(1.95, 2.1, 0.62), 0.0, 10, color);
    solid.ball(head + Vec3::new(1.2, 0.7, 1.15), Vec3::splat(0.3), 0.0, 5, BRASS);
}

/// A soft hat with a brim all around.
fn boonie(solid: &mut Solid, head: Vec3, color: Vec3) {
    solid.cone(head + Vec3::Z * 0.5, 3.0, 0.3, 14, color * 0.9);
    let rings = [
        rim(head, [0.5, 0.0, 1.6, 0.0, 1.55]),
        rim(head, [1.9, 0.0, 1.62, 0.0, 1.57]),
    ];
    solid.tube(&rings, 12, color);
    band(solid, head, (0.75, 1.05), color * 0.7);
}

/// A flat cap with a peak.
fn patrol_cap(solid: &mut Solid, head: Vec3, color: Vec3) {
    let rings = [
        rim(head, [0.5, 0.0, 1.55, 0.2, 1.5]),
        rim(head, [1.2, 0.0, 1.64, 0.1, 1.58]),
        rim(head, [1.95, 0.0, 1.6, 0.0, 1.55]),
    ];
    solid.tube(&rings, 12, color);
    let peak = head + Vec3::new(1.6, 0.0, 0.72);
    solid.ball(peak, Vec3::new(1.4, 1.35, 0.13), 0.0, 8, color * 0.9);
}

pub fn dress(solid: &mut Solid, soldier: &Soldier) -> bool {
    let (body, task) = (&soldier.body, Task::of(soldier));
    // A pack only where no rifle hangs.
    let pack = soldier.pose.pack && !task.slings();
    let flat = prone(soldier);
    match Army::of(soldier.nation) {
        Army::Desert => desert(solid, soldier, pack, flat),
        Army::Recent => recent(solid, soldier, COYOTE, (pack, flat)),
        Army::Marsouin => recent(solid, soldier, WOODLAND, (pack, flat)),
        Army::France => french(solid, soldier, pack, flat),
        Army::Iraq => iraqi(solid, soldier, pack, flat),
    }
    if task == Task::Chief {
        radio(solid, body);
    }
    true
}

/// The United States in 1991: a green vest and green webbing over the desert uniform.
fn desert(solid: &mut Solid, soldier: &Soldier, pack: bool, flat: bool) {
    let body = &soldier.body;
    vest(solid, body, WOODLAND);
    collar(solid, body, WOODLAND);
    parts::belt(solid, body, OLIVE);
    if !flat {
        for side in [-0.75, 0.75] {
            parts::pouch(solid, body, (side, 0.1), Vec3::new(0.5, 0.5, 0.65), OLIVE);
        }
    }
    for side in [-2.3, 2.3] {
        canteen(solid, body, side, OLIVE * 0.85);
    }
    // The mask, on the left thigh.
    parts::pouch(
        solid,
        body,
        (1.6, -0.22),
        Vec3::new(0.4, 0.75, 0.85),
        OLIVE * 1.15,
    );
    if Task::of(soldier) == Task::Chief {
        holster(solid, body, POLYMER);
    } else if pack {
        rucksack(solid, body, OLIVE, MAT);
    } else {
        parts::pouch(solid, body, (PI, 0.06), Vec3::new(0.55, 1.1, 0.6), OLIVE);
    }
}

/// The years 2000: armour with pouches all over it, pads and gloves. `web`: the colour of what is
/// worn over the uniform.
fn recent(solid: &mut Solid, soldier: &Soldier, web: Vec3, (pack, flat): (bool, bool)) {
    let body = &soldier.body;
    let armour = soldier.palette.cloth.lerp(web, 0.45);
    let pouches = armour * 0.8;
    vest(solid, body, armour);
    collar(solid, body, armour);
    for shoulder in body.shoulders {
        let at = shoulder + Vec3::new(0.0, shoulder.y.signum() * 0.35, 0.1);
        solid.ball(at, Vec3::new(1.2, 1.0, 1.25), 0.0, 7, armour);
    }
    if !flat {
        for side in [-0.55, 0.0, 0.55] {
            parts::pouch(solid, body, (side, 0.3), Vec3::new(0.5, 0.4, 0.68), pouches);
        }
        parts::pouch(solid, body, (0.45, 0.82), Vec3::new(0.4, 0.5, 0.4), pouches);
    }
    parts::pouch(solid, body, (-2.2, 0.15), Vec3::new(0.5, 0.5, 0.6), pouches);
    parts::pouch(solid, body, (2.2, 0.1), Vec3::new(0.45, 0.6, 0.7), pouches);
    if Task::of(soldier) == Task::Chief {
        // A pistol on the thigh.
        parts::pouch(solid, body, (-1.6, -0.3), Vec3::new(0.4, 0.45, 0.85), POLYMER);
    } else if pack {
        parts::pouch(solid, body, (PI, 0.6), Vec3::new(0.95, 1.4, 1.5), pouches);
        parts::pouch(solid, body, (PI, 0.4), Vec3::new(1.2, 0.9, 0.7), pouches * 0.9);
    } else {
        // Water on the back, and a small radio on the shoulder.
        parts::pouch(solid, body, (PI, 0.62), Vec3::new(0.45, 0.85, 1.4), pouches);
        let set = body.chest + body.up * 0.9 - body.front * 1.5 + Vec3::Y * 1.5;
        solid.bar((set, 0.3), (set + body.up * 0.9, 0.3), 5, POLYMER);
        solid.bar((set + body.up, 0.1), (set + body.up * 3.2, 0.07), 4, POLYMER);
    }
    for (rank, knee) in body.knees.into_iter().enumerate() {
        knee_pad(solid, body, rank, knee);
    }
    for hand in body.hands {
        solid.ball(hand, Vec3::splat(0.8), 0.0, 7, web * 0.75);
    }
}

/// France in 1991: a scarf, a steel helmet and green webbing, without armour.
fn french(solid: &mut Solid, soldier: &Soldier, pack: bool, flat: bool) {
    let body = &soldier.body;
    scarf(solid, body);
    parts::belt(solid, body, OLIVE);
    braces(solid, body, OLIVE);
    if !flat {
        for side in [-0.8, 0.8] {
            parts::pouch(solid, body, (side, 0.1), Vec3::new(0.45, 0.6, 0.7), OLIVE);
        }
    }
    canteen(solid, body, -2.3, OLIVE * 0.85);
    // The mask, in its pale bag on the left hip.
    parts::pouch(solid, body, (1.7, -0.1), Vec3::new(0.45, 0.8, 0.9), CANVAS);
    if Task::of(soldier) == Task::Chief {
        holster(solid, body, LEATHER);
    } else if pack {
        parts::pouch(solid, body, (PI, 0.6), Vec3::new(0.85, 1.4, 1.25), OLIVE);
        parts::pouch(solid, body, (PI, 0.4), Vec3::new(1.1, 0.8, 0.55), OLIVE * 0.9);
        roll(solid, body, 0.3, SCARF * 0.85);
    } else {
        parts::pouch(solid, body, (PI, 0.08), Vec3::new(0.5, 1.0, 0.55), OLIVE);
    }
}

/// Iraq: canvas pouches across the chest, and little else.
fn iraqi(solid: &mut Solid, soldier: &Soldier, pack: bool, flat: bool) {
    let body = &soldier.body;
    let chief = Task::of(soldier) == Task::Chief;
    parts::belt(solid, body, if chief { LEATHER } else { CANVAS });
    if chief {
        holster(solid, body, LEATHER);
        // A strap across the chest.
        let (hip, shoulder) = (
            body.hip + body.up * 0.9 + body.front * 1.5 - Vec3::Y * 1.3,
            body.chest + body.up * 1.35 + body.front * 0.95 + Vec3::Y * 1.5,
        );
        let middle = body.chest + body.front * 1.75;
        solid.bar((hip, 0.2), (middle, 0.2), 5, LEATHER);
        solid.bar((middle, 0.2), (shoulder, 0.2), 5, LEATHER);
        return;
    }
    if !flat {
        for side in [-0.6, 0.0, 0.6] {
            parts::pouch(solid, body, (side, 0.5), Vec3::new(0.45, 0.4, 0.85), CANVAS);
        }
        braces(solid, body, CANVAS * 0.9);
    }
    canteen(solid, body, 2.3, OLIVE * 0.8);
    if pack {
        parts::pouch(solid, body, (PI, 0.5), Vec3::new(0.75, 1.25, 1.1), CANVAS * 0.85);
        roll(solid, body, -0.05, BLANKET);
    }
}

fn ring(body: &Body, at: Vec3, deep: f32, wide: f32) -> (Vec3, Vec3, Vec3) {
    (at, body.front * deep, Vec3::Y * wide)
}

/// Armour over the trunk.
fn vest(solid: &mut Solid, body: &Body, color: Vec3) {
    let (hip, chest, up) = (body.hip, body.chest, body.up);
    let rings = [
        ring(body, hip + up * 0.9, 1.5, 2.05),
        ring(body, hip + up * 1.25, 1.72, 2.28),
        ring(body, hip.lerp(chest, 0.75), 1.9, 2.42),
        ring(body, chest + up * 0.8, 1.75, 2.5),
        ring(body, chest + up * 1.55, 1.15, 1.75),
    ];
    solid.tube(&rings, 12, color);
}

/// The collar of a vest, around the neck.
fn collar(solid: &mut Solid, body: &Body, color: Vec3) {
    let low = body.chest + body.up * 1.5 - body.front * 0.1;
    let rings = [
        ring(body, low, 1.25, 1.4),
        ring(body, low + body.up * 0.45, 1.1, 1.2),
    ];
    solid.tube(&rings, 10, color * 0.92);
}

/// A scarf rolled around the neck, one end on the chest.
fn scarf(solid: &mut Solid, body: &Body) {
    let low = body.chest + body.up * 1.15;
    let rings = [
        ring(body, low, 1.3, 1.6),
        ring(body, low + body.up * 0.45, 1.42, 1.55),
        ring(body, low + body.up * 0.95, 1.0, 1.1),
    ];
    solid.tube(&rings, 10, SCARF);
    let end = body.chest + body.up * 0.5 + body.front * 1.5 + Vec3::Y * 0.5;
    solid.bar(
        (end + body.up * 0.6, 0.5),
        (end - body.up * 0.5, 0.35),
        5,
        SCARF * 0.93,
    );
}

/// Straps from the belt over both shoulders.
fn braces(solid: &mut Solid, body: &Body, color: Vec3) {
    let (hip, chest, up, front) = (body.hip, body.chest, body.up, body.front);
    for side in [-1.0, 1.0] {
        let across = |wide: f32| Vec3::Y * side * wide;
        let line = [
            hip + up * 0.9 + front * 1.42 + across(0.95),
            hip.lerp(chest, 0.75) + front * 1.68 + across(1.2),
            chest + up * 0.9 + front * 1.4 + across(1.3),
            chest + up * 1.62 + across(1.3),
            chest + up * 0.9 - front * 1.4 + across(1.3),
            hip + up * 0.9 - front * 1.4 + across(0.8),
        ];
        for pair in line.windows(2) {
            solid.bar((pair[0], 0.2), (pair[1], 0.2), 5, color);
        }
    }
}

/// A flask on the belt, `around` the man.
fn canteen(solid: &mut Solid, body: &Body, around: f32, color: Vec3) {
    parts::pouch(solid, body, (around, 0.06), Vec3::new(0.5, 0.52, 0.7), color);
    parts::pouch(
        solid,
        body,
        (around, 0.22),
        Vec3::new(0.3, 0.25, 0.2),
        color * 0.7,
    );
}

/// A pistol on the right hip.
fn holster(solid: &mut Solid, body: &Body, color: Vec3) {
    parts::pouch(solid, body, (-1.7, -0.12), Vec3::new(0.35, 0.45, 0.85), color);
}

/// A large pack with its pockets, and a mat rolled over it.
fn rucksack(solid: &mut Solid, body: &Body, color: Vec3, mat: Vec3) {
    parts::pouch(solid, body, (PI, 0.62), Vec3::new(1.0, 1.55, 1.55), color);
    parts::pouch(solid, body, (PI, 0.4), Vec3::new(1.3, 0.65, 0.6), color * 0.88);
    for side in [-1.0, 1.0] {
        let at = body.hip.lerp(body.chest, 0.4) - body.front * 2.5 + Vec3::Y * side * 1.75;
        solid.bar((at, 0.5), (at + body.up * 0.9, 0.5), 5, color * 0.88);
    }
    roll(solid, body, 0.55, mat);
}

/// Something rolled across the top of a pack, at a height over the chest.
fn roll(solid: &mut Solid, body: &Body, lift: f32, color: Vec3) {
    let at = body.chest + body.up * lift - body.front * 2.45;
    solid.bar((at - Vec3::Y * 1.3, 0.62), (at + Vec3::Y * 1.3, 0.62), 7, color);
}

/// The radio of a chief on his back: its aerial stands behind him.
fn radio(solid: &mut Solid, body: &Body) {
    parts::pouch(solid, body, (PI, 0.6), Vec3::new(0.8, 1.3, 1.5), OLIVE * 0.9);
    parts::pouch(solid, body, (PI, 0.95), Vec3::new(0.7, 1.1, 0.15), POLYMER * 1.3);
}

/// A pad on a knee, where the leg bends.
fn knee_pad(solid: &mut Solid, body: &Body, rank: usize, knee: Vec3) {
    let thigh = knee - (body.hip + Vec3::Y * knee.y.signum() * 0.95);
    let shin = knee - body.ankles[rank];
    let out = (thigh.normalize_or_zero() + shin.normalize_or_zero()).normalize_or(Vec3::X);
    solid.ball(knee + out * 0.4, Vec3::splat(0.95), 0.0, 7, POLYMER * 1.25);
}
