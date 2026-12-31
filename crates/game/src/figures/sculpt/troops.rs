//! The infantry of the Earth to come: closed suits, plates of armour over dark cloth, and a frame of
//! steel along the legs that carries the weight.

use bevy::prelude::*;

use super::creatures::chain;
use super::{
    Clay, Skin, across, along, at, ball, block, cloudy, limb, melt, pipe, roll, tilt, turn, upright,
};

/// How a man stands. Pairs are his right side, then his left side. His body leans around his hips,
/// in degrees, and his head does what it wants.
struct Pose {
    hip: Vec3,
    lean: f32,
    look: f32,
    /// Knees and ankles.
    legs: [(Vec3, Vec3); 2],
    /// Elbows and hands.
    arms: [(Vec3, Vec3); 2],
}

/// Where his hips are when he stands straight.
const HIP: Vec3 = at(0.0, 0.95, 0.0);

const WALKING: Pose = Pose {
    hip: HIP,
    lean: 7.0,
    look: 0.0,
    legs: [
        (at(0.19, 0.53, -0.31), at(0.21, 0.1, -0.2)),
        (at(-0.19, 0.52, 0.09), at(-0.22, 0.12, 0.38)),
    ],
    arms: [
        (at(0.42, 1.17, 0.08), at(0.17, 1.08, -0.2)),
        (at(-0.33, 1.17, -0.24), at(0.07, 1.12, -0.52)),
    ],
};

const AIMING: Pose = Pose {
    hip: HIP,
    lean: 5.0,
    look: 0.0,
    legs: [
        (at(0.21, 0.53, 0.08), at(0.27, 0.1, 0.24)),
        (at(-0.19, 0.53, -0.2), at(-0.22, 0.1, -0.22)),
    ],
    arms: [
        (at(0.45, 1.24, -0.1), at(0.17, 1.35, -0.26)),
        (at(-0.26, 1.16, -0.33), at(0.07, 1.32, -0.62)),
    ],
};

const KNEELING: Pose = Pose {
    hip: at(0.0, 0.6, 0.0),
    lean: 5.0,
    look: 0.0,
    legs: [
        (at(0.22, 0.14, -0.06), at(0.24, 0.12, 0.36)),
        (at(-0.21, 0.56, -0.42), at(-0.22, 0.1, -0.38)),
    ],
    arms: [
        (at(0.45, 0.89, -0.1), at(0.17, 1.0, -0.26)),
        (at(-0.26, 0.81, -0.33), at(0.07, 0.97, -0.62)),
    ],
};

/// On his knees behind a weapon, both hands on its grips.
const SERVING: Pose = Pose {
    arms: [
        (at(0.42, 0.88, -0.14), at(0.17, 0.98, -0.44)),
        (at(-0.42, 0.88, -0.14), at(-0.17, 0.98, -0.44)),
    ],
    ..KNEELING
};

/// An arm that shows the way, his weapon low in the other hand.
const LEADING: Pose = Pose {
    hip: HIP,
    lean: 2.0,
    look: 0.0,
    legs: [
        (at(0.19, 0.53, -0.04), at(0.23, 0.1, 0.1)),
        (at(-0.2, 0.55, -0.2), at(-0.24, 0.1, -0.16)),
    ],
    arms: [
        (at(0.44, 1.17, 0.1), at(0.33, 1.0, -0.18)),
        (at(-0.42, 1.5, -0.26), at(-0.4, 1.64, -0.66)),
    ],
};

const LYING: Pose = Pose {
    hip: at(0.0, 0.21, 0.45),
    lean: 80.0,
    look: 0.0,
    legs: [
        (at(0.24, 0.14, 0.88), at(0.36, 0.13, 1.28)),
        (at(-0.24, 0.14, 0.88), at(-0.4, 0.13, 1.26)),
    ],
    arms: [
        (at(0.46, 0.12, -0.2), at(0.16, 0.3, -0.4)),
        (at(-0.4, 0.1, -0.36), at(-0.02, 0.27, -0.6)),
    ],
};

/// What a man carries on his back.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Back {
    Pack,
    /// A radio and its aerial.
    Radio,
    /// The fuel of a flamethrower.
    Bottles,
    Nothing,
}

/// A man, at the origin. `chief`: the orange marks of those who give the orders.
fn man(clay: &mut Clay, point: Vec3, pose: &Pose, back: Back, chief: bool) {
    for (rank, side) in [(0, 1.0), (1, -1.0)] {
        leg(clay, point, pose, rank, side);
        arm(clay, point, pose, rank, side);
    }
    // From here on, as if he stood straight.
    let from = tilt(point - pose.hip, -pose.lean) + HIP;
    let near = at(from.x.abs(), from.y, from.z);
    let pelvis = ball(near, at(0.0, 0.98, 0.0), at(0.18, 0.14, 0.14));
    let trunk = block(near - at(0.0, 1.27, 0.0), at(0.18, 0.22, 0.11), 0.08);
    clay.add(melt(pelvis, trunk, 0.08), Skin::Dark);
    // The breastplate has a ridge, and narrows towards the belt.
    let chest = near - at(0.0, 1.34, -0.01);
    let wide = 0.25 - (0.12 - chest.y).max(0.0) * 0.3;
    let plate = block(chest, at(wide, 0.17, 0.17), 0.06)
        .max((chest.z * -0.86 + chest.y * 0.5) - 0.17)
        .max((chest.z * -0.86 + chest.x * 0.5) - 0.205);
    clay.add(plate, Skin::Paint);
    clay.add(ball(chest, at(0.12, 0.06, -0.15), Vec3::splat(0.036)), Skin::Lamp);
    for rank in 0..2u8 {
        let low = f32::from(rank) * 0.095;
        let belt = block(
            near - at(0.0, 1.12 - low, -0.02),
            at(0.155 - low * 0.1, 0.036, 0.135),
            0.025,
        );
        clay.add(belt, Skin::Paint);
    }
    clay.add(
        block(near - at(0.0, 0.89, -0.1), at(0.08, 0.1, 0.055), 0.03),
        Skin::Paint,
    );
    clay.add(
        limb(near, (at(0.0, 1.46, 0.02), 0.11), (at(0.0, 1.55, 0.02), 0.1)),
        Skin::Dark,
    );
    let shoulder = roll(near - at(0.325, 1.46, 0.0), -16.0);
    let shell = block(shoulder, at(0.11, 0.11, 0.135), 0.06);
    // A band of orange around the shoulder of a chief.
    let band = chief && (shoulder.y + 0.03).abs() < 0.035;
    clay.add(shell, if band { Skin::Mark } else { Skin::Paint });
    pack(clay, from, near, back);
    let neck = pose.hip + tilt(at(0.0, 0.73, -0.01), pose.lean);
    helmet(clay, tilt(point - neck, -pose.look), chief);
}

/// A closed helmet: a wide visor, ears of steel, and the tubes he breathes through.
fn helmet(clay: &mut Clay, from: Vec3, chief: bool) {
    let near = at(from.x.abs(), from.y, from.z);
    let dome = ball(near, at(0.0, 0.01, 0.0), at(0.14, 0.15, 0.16));
    let chin = block(near - at(0.0, -0.075, -0.08), at(0.08, 0.055, 0.08), 0.035);
    clay.add(melt(dome, chin, 0.03), Skin::Paint);
    clay.add(
        ball(near, at(0.0, 0.02, -0.04), at(0.132, 0.058, 0.147)),
        Skin::Glass,
    );
    clay.add(
        pipe(across(near - at(0.14, -0.005, 0.015)), 0.052, 0.03),
        Skin::Steel,
    );
    clay.add(
        limb(
            near,
            (at(0.055, -0.1, -0.14), 0.03),
            (at(0.15, -0.17, 0.05), 0.03),
        ),
        Skin::Dark,
    );
    let crest = limb(
        near,
        (at(0.0, 0.135, -0.07), 0.034),
        (at(0.0, 0.135, 0.09), 0.034),
    );
    clay.add(crest, if chief { Skin::Mark } else { Skin::Paint });
}

fn leg(clay: &mut Clay, point: Vec3, pose: &Pose, rank: usize, side: f32) {
    let hip = pose.hip + at(side * 0.12, 0.0, 0.0);
    let (knee, ankle) = pose.legs[rank];
    let cloth = limb(point, (hip, 0.108), (knee, 0.082)).min(limb(point, (knee, 0.082), (ankle, 0.064)));
    clay.add(cloth, Skin::Dark);
    let thigh = along(point, hip, knee) - at(side * 0.02, 0.0, -0.02);
    clay.add(block(thigh, at(0.112, 0.15, 0.112), 0.05), Skin::Paint);
    let shin = along(point, knee, ankle) - at(0.0, -0.02, -0.015);
    clay.add(
        block(shin, at(0.095 + shin.y * 0.08, 0.155, 0.1), 0.045),
        Skin::Paint,
    );
    // In front of the knee, whatever way the leg is bent.
    let front = (knee - hip.midpoint(ankle)).normalize_or(Vec3::NEG_Z);
    clay.add(ball(point, knee + front * 0.05, Vec3::splat(0.095)), Skin::Paint);
    let boot = point - ankle;
    let upper = block(boot - at(0.0, 0.0, -0.055), at(0.086, 0.062, 0.15), 0.045);
    let sole = block(boot - at(0.0, -0.06, -0.055), at(0.08, 0.04, 0.165), 0.03);
    clay.add(upper, Skin::Paint);
    clay.add(sole, Skin::Dark);
    // The frame of steel, outside of the leg.
    let out = |joint: Vec3, far: f32| joint + at(side * far, 0.0, 0.02);
    let frame = [
        (out(hip, 0.15), 0.032),
        (out(knee, 0.125), 0.032),
        (out(ankle, 0.1), 0.03),
    ];
    let joint = pipe(across(point - out(knee, 0.115)), 0.058, 0.035);
    clay.add(chain(point, &frame).min(joint), Skin::Steel);
}

fn arm(clay: &mut Clay, point: Vec3, pose: &Pose, rank: usize, side: f32) {
    let shoulder = pose.hip + tilt(at(side * 0.28, 0.49, 0.0), pose.lean);
    let (elbow, hand) = pose.arms[rank];
    let sleeve =
        limb(point, (shoulder, 0.085), (elbow, 0.072)).min(limb(point, (elbow, 0.072), (hand, 0.055)));
    let fist = ball(
        point,
        hand + (hand - elbow).normalize_or_zero() * 0.03,
        Vec3::splat(0.06),
    );
    clay.add(sleeve.min(fist), Skin::Dark);
    clay.add(ball(point, elbow, Vec3::splat(0.086)), Skin::Paint);
    let cuff = along(point, elbow, elbow.lerp(hand, 0.85));
    clay.add(block(cuff, at(0.085, 0.1, 0.085), 0.045), Skin::Paint);
}

fn pack(clay: &mut Clay, from: Vec3, near: Vec3, back: Back) {
    match back {
        Back::Nothing => {}
        Back::Pack | Back::Radio => {
            let pack = near - at(0.0, 1.36, 0.25);
            clay.add(block(pack, at(0.18, 0.2, 0.1), 0.045), Skin::Paint);
            clay.add(pipe(upright(pack - at(0.09, 0.2, 0.0)), 0.045, 0.05), Skin::Steel);
            if back == Back::Radio {
                clay.add(
                    limb(from, (at(-0.12, 1.5, 0.28), 0.045), (at(-0.16, 2.3, 0.42), 0.04)),
                    Skin::Steel,
                );
                clay.add(ball(from, at(-0.16, 2.3, 0.42), Vec3::splat(0.06)), Skin::Mark);
            }
        }
        Back::Bottles => {
            let bottle = near - at(0.13, 1.3, 0.3);
            clay.add(
                limb(bottle, (at(0.0, -0.16, 0.0), 0.12), (at(0.0, 0.17, 0.0), 0.12)),
                Skin::Steel,
            );
            for height in [-0.12, 0.13] {
                clay.add(
                    pipe(upright(bottle - at(0.0, height, 0.0)), 0.135, 0.028),
                    Skin::Dark,
                );
            }
            clay.add(
                limb(near, (at(0.0, 1.12, 0.42), 0.055), (at(0.0, 1.5, 0.42), 0.055)),
                Skin::Mark,
            );
        }
    }
}

/// A rifle that looks towards `-z`, from its trigger.
fn rifle(clay: &mut Clay, from: Vec3) {
    clay.add(
        block(from - at(0.0, 0.035, 0.05), at(0.045, 0.07, 0.27), 0.02),
        Skin::Dark,
    );
    clay.add(
        block(from - at(0.0, 0.035, -0.3), at(0.042, 0.052, 0.13), 0.015),
        Skin::Steel,
    );
    let barrel = pipe(from - at(0.0, 0.045, -0.52), 0.038, 0.16);
    clay.add(
        barrel.min(pipe(from - at(0.0, 0.045, -0.67), 0.05, 0.06)),
        Skin::Steel,
    );
    clay.add(
        block(
            tilt(from - at(0.0, -0.1, 0.0), 10.0),
            at(0.032, 0.11, 0.045),
            0.012,
        ),
        Skin::Steel,
    );
    clay.add(
        block(from - at(0.0, 0.14, 0.02), at(0.034, 0.04, 0.09), 0.015),
        Skin::Dark,
    );
    clay.add(
        ball(from, at(0.0, 0.145, -0.075), at(0.034, 0.034, 0.03)),
        Skin::Glass,
    );
}

/// The place of a man in a group: where he is, and how far he is turned.
type Place = (Vec3, f32);

/// The point as he sees it, or nothing when he is too far to matter. `reach`: the box he fits in.
fn nearby(clay: &mut Clay, point: Vec3, (place, way): Place, reach: (Vec3, Vec3)) -> Option<Vec3> {
    const CLOSE: f32 = 0.35;
    let from = turn(point - place, way);
    let far = block(from - reach.0.midpoint(reach.1), (reach.1 - reach.0) / 2.0, 0.0);
    if far > CLOSE {
        clay.add(far, Skin::Dark);
        return None;
    }
    Some(from)
}

/// The box of a man with a rifle.
const ALONE: (Vec3, Vec3) = (at(-0.62, 0.0, -1.3), at(0.62, 1.95, 0.6));

pub const SQUAD: (Vec3, Vec3) = (at(-1.6, -0.08, -2.1), at(1.6, 2.05, 1.85));

/// Three men in a line: one walks, one aims, one is on his knee.
pub fn squad(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let men = [
        (at(0.72, 0.0, 0.85), &WALKING, at(0.15, 1.08, -0.42), 4.0),
        (at(-0.72, 0.0, 0.3), &AIMING, at(0.15, 1.34, -0.5), 0.0),
        (at(0.45, 0.0, -0.75), &KNEELING, at(0.15, 0.99, -0.5), -3.0),
    ];
    for (place, pose, weapon, way) in men {
        if let Some(from) = nearby(&mut clay, point, (place, way), ALONE) {
            man(&mut clay, from, pose, Back::Pack, false);
            rifle(&mut clay, from - weapon);
        }
    }
    clay
}

pub const LEADER: (Vec3, Vec3) = (at(-1.4, -0.08, -1.9), at(1.4, 2.6, 1.8));

/// The leader shows the way. The man with the radio is on his knee, behind him.
pub fn leader(point: Vec3) -> Clay {
    const TALL: (Vec3, Vec3) = (at(-0.62, 0.0, -1.3), at(0.62, 2.45, 0.6));
    let mut clay = Clay::NOTHING;
    if let Some(from) = nearby(&mut clay, point, (at(0.4, 0.0, -0.5), 0.0), TALL) {
        man(&mut clay, from, &LEADING, Back::Radio, true);
        rifle(&mut clay, tilt(from - at(0.33, 0.98, -0.3), -24.0));
    }
    if let Some(from) = nearby(&mut clay, point, (at(-0.45, 0.0, 0.95), 6.0), ALONE) {
        man(&mut clay, from, &KNEELING, Back::Pack, false);
        rifle(&mut clay, from - at(0.15, 0.99, -0.5));
    }
    clay
}

pub const FLAMER: (Vec3, Vec3) = (at(-1.4, -0.08, -2.7), at(1.4, 2.05, 2.1));

/// The one who burns, and the one who covers him.
pub fn flamer(point: Vec3) -> Clay {
    const LONG: (Vec3, Vec3) = (at(-0.62, 0.0, -2.35), at(0.62, 1.95, 0.6));
    let mut clay = Clay::NOTHING;
    if let Some(from) = nearby(&mut clay, point, (at(0.45, 0.0, -0.15), 0.0), LONG) {
        man(&mut clay, from, &WALKING, Back::Bottles, false);
        let hose = [
            (at(0.12, 1.05, 0.34), 0.034),
            (at(0.42, 0.86, 0.26), 0.034),
            (at(0.42, 0.88, -0.05), 0.034),
            (at(0.17, 1.05, -0.25), 0.034),
        ];
        clay.add(chain(from, &hose), Skin::Dark);
        lance(&mut clay, from - at(0.15, 1.1, -0.42));
    }
    if let Some(from) = nearby(&mut clay, point, (at(-0.6, 0.0, 1.2), 0.0), ALONE) {
        man(&mut clay, from, &AIMING, Back::Pack, false);
        rifle(&mut clay, from - at(0.15, 1.34, -0.5));
    }
    clay
}

/// The lance of the flamethrower, and its fire.
fn lance(clay: &mut Clay, from: Vec3) {
    clay.add(
        block(from - at(0.0, 0.0, -0.02), at(0.055, 0.068, 0.22), 0.03),
        Skin::Paint,
    );
    clay.add(pipe(from - at(0.0, 0.0, -0.32), 0.034, 0.16), Skin::Steel);
    clay.add(pipe(from - at(0.0, 0.0, -0.46), 0.055, 0.07), Skin::Dark);
    let share = (-from.z - 0.5) / 1.2;
    let wide = 0.03 + 0.24 * share.clamp(0.0, 1.0).powf(0.8);
    let round = from.x.hypot(from.y + share.max(0.0).powi(2) * 0.12) - wide;
    let ragged = 0.2 * (cloudy(from * at(4.5, 4.5, 2.5)) - 0.5) * share.clamp(0.0, 1.2);
    let cone = round.max(share * -1.2).max((share - 1.0) * 1.2) - ragged;
    clay.add(cone * 0.6, Skin::Fire);
}

pub const RAILGUN: (Vec3, Vec3) = (at(-1.45, -0.08, -2.35), at(1.45, 1.95, 1.75));

/// A gun without powder, on three legs: two rails, a blue light between them, and its battery.
pub fn railgun(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let from = point - at(0.0, 1.02, -0.65);
    let near = at(from.x.abs(), from.y, from.z);
    clay.add(
        block(near - at(0.075, 0.0, -0.62), at(0.042, 0.085, 0.82), 0.02),
        Skin::Steel,
    );
    clay.add(
        block(near - at(0.0, 0.0, -0.6), at(0.05, 0.045, 0.78), 0.01),
        Skin::Plasma,
    );
    for rank in 0..4u8 {
        let place = -0.25 - f32::from(rank) * 0.35;
        clay.add(
            block(near - at(0.0, 0.0, place), at(0.145, 0.12, 0.055), 0.03),
            Skin::Dark,
        );
    }
    clay.add(
        block(near - at(0.0, 0.0, 0.2), at(0.15, 0.15, 0.27), 0.05),
        Skin::Paint,
    );
    clay.add(
        block(near - at(0.0, 0.2, 0.12), at(0.05, 0.06, 0.13), 0.02),
        Skin::Dark,
    );
    clay.add(ball(near, at(0.0, 0.2, -0.02), at(0.05, 0.05, 0.03)), Skin::Glass);
    // A shield on each side.
    let shield = tilt(near - at(0.4, 0.06, 0.0), 14.0);
    clay.add(
        block(shield, at(0.22, 0.32, 0.04), 0.035).max(shield.x * 0.6 + shield.y * 0.8 - 0.3),
        Skin::Paint,
    );
    clay.add(
        limb(near, (at(0.1, 0.0, 0.08), 0.04), (at(0.35, 0.0, 0.03), 0.04)),
        Skin::Steel,
    );
    clay.add(
        limb(near, (at(0.1, -0.02, 0.45), 0.034), (at(0.2, -0.02, 0.6), 0.034)),
        Skin::Dark,
    );
    // Its stand.
    clay.add(
        limb(near, (at(0.0, -0.1, 0.0), 0.09), (at(0.0, -0.45, 0.0), 0.08)),
        Skin::Dark,
    );
    let knot = at(0.0, -0.4, 0.0);
    for (joint, foot) in [
        (at(0.35, -0.55, -0.35), at(0.62, -0.97, -0.55)),
        (at(0.32, -0.55, 0.22), at(0.62, -0.97, 0.38)),
    ] {
        clay.add(
            chain(near, &[(knot, 0.05), (joint, 0.05), (foot, 0.045)]),
            Skin::Steel,
        );
        clay.add(
            block(near - foot + at(0.0, 0.0, 0.0), at(0.1, 0.04, 0.1), 0.03),
            Skin::Dark,
        );
    }
    // Behind it, the one who aims; beside it, the one who watches the battery.
    if let Some(from) = nearby(&mut clay, point, (at(0.0, 0.0, 0.4), 0.0), ALONE) {
        man(&mut clay, from, &SERVING, Back::Pack, false);
    }
    if let Some(from) = nearby(&mut clay, point, (at(-0.82, 0.0, 0.95), -8.0), ALONE) {
        man(&mut clay, from, &KNEELING, Back::Pack, false);
        rifle(&mut clay, from - at(0.15, 0.99, -0.5));
    }
    let battery = point - at(0.85, 0.25, 0.55);
    clay.add(block(battery, at(0.24, 0.24, 0.34), 0.05), Skin::Paint);
    clay.add(
        block(battery - at(0.0, 0.06, 0.0), at(0.255, 0.045, 0.24), 0.02),
        Skin::Plasma,
    );
    clay.add(
        block(battery - at(0.0, 0.25, 0.0), at(0.14, 0.04, 0.2), 0.02),
        Skin::Dark,
    );
    let cable = [
        (at(0.78, 0.45, 0.3), 0.04),
        (at(0.62, 0.3, 0.02), 0.04),
        (at(0.3, 0.62, -0.25), 0.04),
        (at(0.12, 0.92, -0.4), 0.04),
    ];
    clay.add(chain(point, &cable), Skin::Dark);
    clay
}

pub const SNIPER: (Vec3, Vec3) = (at(-0.85, -0.08, -2.25), at(0.85, 0.95, 1.75));

/// A man lying behind a rifle as long as he is.
pub fn sniper(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let point = point - at(0.0, 0.0, 0.15);
    man(&mut clay, point, &LYING, Back::Nothing, false);
    let from = point - at(0.16, 0.36, -0.55);
    clay.add(
        block(from - at(0.0, 0.0, 0.05), at(0.05, 0.075, 0.36), 0.025),
        Skin::Paint,
    );
    clay.add(
        block(from - at(0.0, -0.01, -0.45), at(0.045, 0.05, 0.2), 0.015),
        Skin::Dark,
    );
    clay.add(pipe(from - at(0.0, 0.01, -0.95), 0.031, 0.42), Skin::Steel);
    clay.add(
        block(from - at(0.0, 0.01, -1.36), at(0.06, 0.05, 0.09), 0.02),
        Skin::Dark,
    );
    // Its sight, almost as long as a forearm.
    clay.add(
        pipe(from - at(0.0, 0.15, -0.05), 0.045, 0.19).min(pipe(from - at(0.0, 0.15, -0.24), 0.062, 0.05)),
        Skin::Dark,
    );
    clay.add(
        ball(from, at(0.0, 0.15, -0.29), at(0.05, 0.05, 0.03)),
        Skin::Glass,
    );
    clay.add(
        block(from - at(0.0, -0.13, 0.02), at(0.035, 0.09, 0.06), 0.015),
        Skin::Steel,
    );
    let near = at(from.x.abs(), from.y, from.z);
    clay.add(
        limb(
            near,
            (at(0.02, -0.02, -0.6), 0.032),
            (at(0.2, -0.33, -0.68), 0.032),
        ),
        Skin::Steel,
    );
    clay
}
