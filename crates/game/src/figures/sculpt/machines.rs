//! The machines of the Earth to come: robots on four legs, a walker, a tank that floats and a
//! shuttle.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{Clay, Skin, across, along, at, ball, block, limb, mirrored, pipe, roll, tilt, turn, upright};

/// Cuts a groove in a shape, where `line` is close to zero.
fn grooved(shape: f32, line: f32, wide: f32) -> f32 {
    shape.max(-(line.abs() - wide).max(-(shape + wide)))
}

pub const ROBOTS: (Vec3, Vec3) = (at(-1.2, -0.08, -2.05), at(1.2, 1.8, 1.95));

/// Two robots that look for the enemy, one ahead of the other.
pub fn robots(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    for (place, way, step) in [
        (at(0.55, 0.0, -0.85), 4.0, 0.12),
        (at(-0.55, 0.0, 0.95), -6.0, -0.12),
    ] {
        let from = turn(point - place, way);
        // Only the closest one matters.
        let far = block(from - at(0.0, 0.85, 0.0), at(0.45, 0.95, 1.0), 0.0);
        if far > 0.35 {
            clay.add(far, Skin::Dark);
        } else {
            robot(&mut clay, from, step);
        }
    }
    clay
}

/// A robot as high as a dog is long: a flat body, a head with two eyes, and an eye on a mast.
fn robot(clay: &mut Clay, point: Vec3, step: f32) {
    let near = mirrored(point);
    let body = near - at(0.0, 0.92, 0.05);
    let shell = block(body, at(0.2, 0.13, 0.52), 0.07)
        .max(body.x * 0.7 + body.y * 0.71 - 0.2)
        .max(body.z * -0.5 + body.y * 0.86 - 0.3);
    clay.add(shell, Skin::Paint);
    clay.add(
        block(body - at(0.0, -0.12, 0.0), at(0.14, 0.06, 0.42), 0.03),
        Skin::Dark,
    );
    clay.add(
        block(body - at(0.0, 0.03, 0.5), at(0.13, 0.08, 0.09), 0.03),
        Skin::Dark,
    );
    let neck = (at(0.0, 0.98, -0.4), at(0.0, 1.08, -0.62));
    clay.add(limb(near, (neck.0, 0.08), (neck.1, 0.07)), Skin::Dark);
    let head = tilt(near - at(0.0, 1.1, -0.72), 8.0);
    clay.add(block(head, at(0.135, 0.095, 0.17), 0.05), Skin::Paint);
    clay.add(
        block(head - at(0.0, 0.0, -0.155), at(0.11, 0.06, 0.035), 0.02),
        Skin::Dark,
    );
    clay.add(
        ball(head, at(0.06, 0.005, -0.185), Vec3::splat(0.04)),
        Skin::Glass,
    );
    // The mast, and what looks around at its top.
    clay.add(
        limb(near, (at(0.0, 1.0, 0.22), 0.05), (at(0.0, 1.45, 0.26), 0.036)),
        Skin::Steel,
    );
    let eye = near - at(0.0, 1.55, 0.24);
    clay.add(block(eye, at(0.13, 0.08, 0.1), 0.04), Skin::Paint);
    clay.add(
        ball(eye, at(0.0, 0.0, -0.1), at(0.085, 0.045, 0.035)),
        Skin::Glass,
    );
    // A light gun on its right side.
    let gun = point - at(0.24, 1.08, -0.05);
    clay.add(block(gun, at(0.055, 0.065, 0.19), 0.02), Skin::Dark);
    clay.add(pipe(gun - at(0.0, 0.01, -0.33), 0.03, 0.19), Skin::Steel);
    for (place, way) in [(-0.3, 1.0), (0.4, -1.0)] {
        let step = if point.x > 0.0 { step } else { -step } * way;
        let hip = at(0.25, 0.92, place);
        let knee = at(0.32, 0.55, place + 0.2 + step);
        let foot = at(0.31, 0.07, place - 0.04 + step * 1.8);
        clay.add(pipe(across(near - hip), 0.105, 0.075), Skin::Steel);
        clay.add(limb(near, (hip, 0.075), (knee, 0.062)), Skin::Paint);
        clay.add(pipe(across(near - knee), 0.066, 0.055), Skin::Steel);
        clay.add(limb(near, (knee, 0.046), (foot, 0.038)), Skin::Dark);
        clay.add(ball(near, foot, at(0.07, 0.065, 0.08)), Skin::Dark);
    }
}

pub const MECHA: (Vec3, Vec3) = (at(-1.6, -0.08, -1.85), at(1.6, 4.3, 1.1));

/// Twice as tall as a man, on two legs: three barrels on the right arm, grenades on the left one,
/// rockets above the shoulder.
pub fn mecha(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    let right = point.x > 0.0;
    stride(&mut clay, near, if right { 0.32 } else { -0.32 });
    // The hips, the belly in rings, and the chest that leans forward.
    clay.add(
        block(near - at(0.0, 1.98, 0.0), at(0.32, 0.17, 0.24), 0.07),
        Skin::Paint,
    );
    clay.add(
        block(near - at(0.0, 1.82, -0.19), at(0.13, 0.2, 0.09), 0.04),
        Skin::Paint,
    );
    clay.add(
        limb(near, (at(0.0, 2.0, 0.0), 0.23), (at(0.0, 2.5, 0.0), 0.26)),
        Skin::Dark,
    );
    for height in [2.24, 2.38] {
        clay.add(
            pipe(upright(near - at(0.0, height, 0.0)), 0.31, 0.036),
            Skin::Steel,
        );
    }
    let chest = tilt(near - at(0.0, 2.88, -0.04), -8.0);
    let wide = 0.66 - (0.35 - chest.y).max(0.0) * 0.28;
    let hull = block(chest, at(wide, 0.42, 0.42), 0.12)
        .max((chest.z * -0.75 + chest.y * 0.66) - 0.47)
        .max((chest.z * -0.8 - chest.y * 0.6) - 0.43);
    clay.add(grooved(hull, chest.y + 0.08, 0.026), Skin::Paint);
    // The air of its engine goes in there.
    clay.add(
        block(chest - at(0.5, -0.14, -0.33), at(0.1, 0.15, 0.11), 0.03),
        Skin::Dark,
    );
    clay.add(
        block(chest - at(0.2, 0.06, -0.43), at(0.09, 0.045, 0.05), 0.02),
        Skin::Mark,
    );
    clay.add(
        block(near - at(0.0, 2.95, 0.5), at(0.43, 0.38, 0.2), 0.06),
        Skin::Dark,
    );
    clay.add(
        limb(near, (at(0.24, 3.3, 0.56), 0.095), (at(0.24, 3.52, 0.62), 0.095)),
        Skin::Steel,
    );
    // The head, sunk between the shoulders.
    clay.add(
        limb(near, (at(0.0, 3.15, -0.15), 0.17), (at(0.0, 3.4, -0.2), 0.15)),
        Skin::Dark,
    );
    let head = near - at(0.0, 3.47, -0.26);
    clay.add(block(head, at(0.25, 0.2, 0.27), 0.1), Skin::Paint);
    clay.add(
        block(head - at(0.0, 0.02, -0.245), at(0.215, 0.08, 0.075), 0.025),
        Skin::Glass,
    );
    clay.add(
        block(head - at(0.0, 0.2, 0.05), at(0.06, 0.055, 0.2), 0.025),
        Skin::Dark,
    );
    clay.add(
        limb(point, (at(0.34, 3.3, 0.2), 0.06), (at(0.38, 4.1, 0.34), 0.05)),
        Skin::Steel,
    );
    let shoulder = roll(near - at(0.95, 3.05, -0.02), -12.0);
    let shell = block(shoulder, at(0.29, 0.31, 0.34), 0.12);
    clay.add(grooved(shell, shoulder.y + 0.08, 0.026), Skin::Paint);
    clay.add(ball(near, at(0.84, 2.88, 0.0), Vec3::splat(0.2)), Skin::Steel);
    let (top, elbow) = (at(0.98, 2.8, 0.0), at(1.06, 2.2, 0.12));
    clay.add(limb(near, (top, 0.14), (elbow, 0.13)), Skin::Dark);
    clay.add(pipe(across(near - elbow), 0.18, 0.17), Skin::Steel);
    let arm = near - at(1.07, 2.16, -0.32);
    clay.add(block(arm, at(0.2, 0.21, 0.42), 0.06), Skin::Paint);
    clay.add(
        block(arm - at(0.2, 0.0, 0.05), at(0.045, 0.12, 0.25), 0.02),
        Skin::Dark,
    );
    if right {
        barrels(&mut clay, arm - at(0.0, 0.0, -0.78));
        let belt = (at(1.0, 2.36, -0.1), at(0.85, 2.75, 0.35));
        clay.add(limb(near, (belt.0, 0.065), (belt.1, 0.065)), Skin::Steel);
        // A lamp on the shoulder.
        let lamp = near - at(0.86, 3.47, -0.15);
        clay.add(pipe(lamp, 0.115, 0.13), Skin::Dark);
        clay.add(
            ball(lamp, at(0.0, 0.0, -0.13), at(0.085, 0.085, 0.04)),
            Skin::Lamp,
        );
    } else {
        // A wide short barrel, and the drum of its grenades.
        let barrel = pipe(arm - at(0.0, 0.0, -0.6), 0.14, 0.25);
        clay.add(
            barrel.max(-pipe(arm - at(0.0, 0.0, -0.86), 0.085, 0.2)),
            Skin::Dark,
        );
        clay.add(pipe(arm - at(0.0, 0.0, -0.46), 0.185, 0.055), Skin::Steel);
        clay.add(pipe(arm - at(0.0, -0.28, -0.05), 0.18, 0.14), Skin::Dark);
        rockets(&mut clay, near);
    }
    clay
}

/// The legs of the walker, one ahead of the other.
fn stride(clay: &mut Clay, near: Vec3, step: f32) {
    let hip = at(0.42, 1.95, 0.0);
    let knee = at(0.58, 1.18, -0.28 - step);
    let ankle = at(0.6, 0.32, 0.1 - step);
    clay.add(
        limb(near, (hip, 0.16), (knee, 0.14)).min(limb(near, (knee, 0.13), (ankle, 0.11))),
        Skin::Dark,
    );
    let jack = (knee + at(0.0, 0.0, 0.22), ankle + at(0.0, 0.1, 0.2));
    clay.add(limb(near, (jack.0, 0.052), (jack.1, 0.052)), Skin::Steel);
    let thigh = along(near, hip, knee) - at(0.04, 0.0, -0.05);
    clay.add(block(thigh, at(0.2, 0.33, 0.2), 0.07), Skin::Paint);
    let shin = along(near, knee, ankle) - at(0.0, -0.05, -0.07);
    clay.add(
        block(shin, at(0.2 + shin.y * 0.12, 0.39, 0.17), 0.06),
        Skin::Paint,
    );
    clay.add(
        block(shin - at(0.0, 0.0, -0.17), at(0.075, 0.28, 0.04), 0.02),
        Skin::Dark,
    );
    clay.add(pipe(across(near - knee), 0.2, 0.19), Skin::Steel);
    clay.add(
        ball(near, knee + at(0.0, 0.02, -0.15), at(0.18, 0.2, 0.14)),
        Skin::Paint,
    );
    clay.add(pipe(across(near - hip), 0.23, 0.17), Skin::Steel);
    let foot = near - at(0.6, 0.14, 0.04 - step);
    clay.add(
        block(foot - at(0.0, 0.03, 0.0), at(0.21, 0.13, 0.21), 0.05),
        Skin::Paint,
    );
    for side in [-1.0, 1.0] {
        let toe = turn(foot - at(side * 0.125, -0.04, -0.31), side * -11.0);
        clay.add(block(toe, at(0.095, 0.095, 0.21), 0.04), Skin::Dark);
    }
    clay.add(
        block(foot - at(0.0, -0.04, 0.28), at(0.11, 0.09, 0.13), 0.04),
        Skin::Dark,
    );
}

/// Three barrels that turn.
fn barrels(clay: &mut Clay, from: Vec3) {
    for rank in 0..3u8 {
        let (sin, cos) = (f32::from(rank) * TAU / 3.0 + 0.5).sin_cos();
        clay.add(
            pipe(from - at(sin * 0.09, cos * 0.09, 0.0), 0.052, 0.42),
            Skin::Steel,
        );
    }
    for place in [-0.3, 0.28] {
        clay.add(pipe(from - at(0.0, 0.0, place), 0.165, 0.045), Skin::Dark);
    }
}

/// Six rockets in their box, above the left shoulder.
fn rockets(clay: &mut Clay, near: Vec3) {
    let from = tilt(near - at(0.84, 3.64, 0.02), 6.0);
    let place = at(
        ((from.x / 0.21).round() * 0.21).clamp(-0.21, 0.21),
        if from.y > 0.0 { 0.115 } else { -0.115 },
        -0.42,
    );
    let tube = from - place;
    let case = block(from, at(0.35, 0.26, 0.42), 0.05);
    clay.add(case.max(-pipe(tube, 0.08, 0.14)), Skin::Paint);
    clay.add(
        limb(tube, (at(0.0, 0.0, 0.04), 0.04), (at(0.0, 0.0, 0.16), 0.07)),
        Skin::Mark,
    );
    clay.add(
        limb(near, (at(0.82, 3.1, 0.05), 0.1), (at(0.84, 3.45, 0.05), 0.1)),
        Skin::Steel,
    );
}

pub const TANK: (Vec3, Vec3) = (at(-1.95, 0.1, -4.2), at(1.95, 3.05, 3.3));

/// A tank that floats: wide skirts, blue light under its belly, a long gun on two rails.
pub fn tank(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point - Vec3::Y * 0.5);
    let hull = near - at(0.0, 0.42, 0.0);
    let shape = block(hull, at(1.5, 0.36, 2.6), 0.08)
        .max((hull.z * -0.42 + hull.y * 0.91) - 1.12)
        .max((hull.z * -0.5 - hull.y * 0.87) - 1.25)
        .max((hull.x * 0.62 + hull.y * 0.78) - 1.05)
        .max((hull.x * 0.6 + hull.z * -0.8) - 2.55);
    clay.add(grooved(shape, hull.z - 1.25, 0.03), Skin::Paint);
    for rank in 0..4u8 {
        let skirt = near - at(1.5, 0.3, -1.6 + f32::from(rank) * 1.1);
        clay.add(block(skirt, at(0.15, 0.31, 0.47), 0.06), Skin::Paint);
        clay.add(
            block(skirt - at(0.15, 0.05, 0.0), at(0.04, 0.075, 0.28), 0.02),
            Skin::Dark,
        );
    }
    for place in [-1.45, 0.0, 1.45] {
        let lifter = upright(near - at(0.9, 0.02, place));
        clay.add(pipe(lifter, 0.46, 0.13), Skin::Steel);
        clay.add(pipe(lifter + at(0.0, 0.0, 0.1), 0.35, 0.07), Skin::Plasma);
    }
    clay.add(
        block(near - at(0.62, 0.55, 2.6), at(0.42, 0.24, 0.27), 0.07),
        Skin::Dark,
    );
    clay.add(pipe(near - at(0.62, 0.55, 2.86), 0.18, 0.06), Skin::Plasma);
    turret(&mut clay, point - at(0.0, 1.58, 0.35));
    clay
}

fn turret(clay: &mut Clay, from: Vec3) {
    let near = mirrored(from);
    let shape = block(near, at(0.95, 0.35, 1.15), 0.08)
        .max((near.z * -0.55 + near.y * 0.83) - 0.72)
        .max((near.x * 0.75 + near.y * 0.66) - 0.74)
        .max((near.x * 0.78 - near.z * 0.62) - 1.02);
    clay.add(grooved(shape, near.z - 0.4, 0.03), Skin::Paint);
    // A band of orange on its sides.
    clay.add(
        block(roll(near - at(0.8, 0.08, 0.75), -41.0), at(0.13, 0.05, 0.2), 0.02),
        Skin::Mark,
    );
    clay.add(
        block(near - at(0.0, 0.0, -1.15), at(0.29, 0.22, 0.34), 0.07),
        Skin::Dark,
    );
    let gun = near - at(0.0, 0.0, -2.5);
    clay.add(
        block(gun - at(0.09, 0.0, 0.0), at(0.062, 0.1, 1.3), 0.025),
        Skin::Steel,
    );
    clay.add(block(gun, at(0.05, 0.06, 1.24), 0.01), Skin::Plasma);
    for rank in 0..4u8 {
        let place = -1.0 + f32::from(rank) * 0.6;
        clay.add(
            block(gun - at(0.0, 0.0, place), at(0.19, 0.145, 0.1), 0.035),
            Skin::Dark,
        );
    }
    // The hatch, and the small gun next to it.
    clay.add(pipe(upright(from - at(0.4, 0.37, 0.3)), 0.27, 0.07), Skin::Dark);
    let small = from - at(-0.4, 0.52, 0.1);
    clay.add(block(small, at(0.16, 0.16, 0.22), 0.04), Skin::Paint);
    clay.add(pipe(small - at(0.0, 0.0, -0.45), 0.058, 0.27), Skin::Steel);
    clay.add(
        ball(small, at(0.0, 0.06, -0.21), at(0.09, 0.06, 0.05)),
        Skin::Glass,
    );
    clay.add(
        limb(from, (at(0.62, 0.2, 0.92), 0.055), (at(0.7, 1.32, 1.15), 0.05)),
        Skin::Steel,
    );
}

pub const SHUTTLE: (Vec3, Vec3) = (at(-4.5, 1.0, -5.6), at(4.5, 6.6, 5.1));

/// A shuttle in flight, its legs folded: a pointed hull, short wings, two engines and two fins.
pub fn shuttle(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    let from = near - at(0.0, 3.1, 0.0);
    let taper = ((-from.z - 2.0) / 3.4).clamp(0.0, 1.0);
    let (wide, tall) = (1.35 - taper * taper * 0.95, 1.05 - taper * 0.62);
    let nose = at(from.x, from.y + taper * 0.22, from.z);
    let round = at(nose.x * 1.35 / wide, nose.y * 1.05 / tall, nose.z + 0.4);
    let edge = 1.3 * wide / 1.35;
    // Thinner towards the nose: distances shrink with it.
    let shrink = (wide / 1.35).min(tall / 1.05);
    let hull = (block(round, at(1.35, 1.05, 4.6), 0.45) * shrink)
        .max((nose.x * 0.7 + nose.y * 0.71) - edge)
        .max((nose.x * 0.7 - nose.y * 0.71) - edge);
    let hull = grooved(grooved(hull, from.z + 1.7, 0.045), from.z - 0.6, 0.045);
    // Darker under the belly, where it enters the air.
    let belly = from.y < -0.42 - taper * 0.1;
    clay.add(hull, if belly { Skin::Dark } else { Skin::Hull });
    let window = tilt(from - at(0.0, 0.73, -2.85), -13.0);
    clay.add(block(window, at(0.55, 0.27, 0.5), 0.09), Skin::Glass);
    // The door of those it lands.
    clay.add(
        block(from - at(1.32, 0.0, -0.7), at(0.08, 0.55, 0.42), 0.05),
        Skin::Dark,
    );
    clay.add(
        block(from - at(1.32, 0.67, -0.7), at(0.1, 0.09, 0.42), 0.03),
        Skin::Mark,
    );
    let wing = roll(from - at(1.2, -0.35, 1.6), -7.0);
    let flat = block(wing - at(1.3, 0.0, 0.25), at(1.5, 0.19, 1.35), 0.12)
        .max((wing.x * 0.62 - wing.z * 0.78) - 1.35)
        .max((wing.x * 0.5 + wing.z * 0.86) - 1.9);
    clay.add(flat, Skin::Hull);
    clay.add(
        block(wing - at(2.05, 0.1, 0.3), at(0.17, 0.09, 0.85), 0.03),
        Skin::Mark,
    );
    let engine = from - at(1.7, 0.45, 2.1);
    let body = limb(engine, (at(0.0, 0.0, -1.0), 0.42), (at(0.0, 0.0, 0.9), 0.48));
    clay.add(
        body.max(-pipe(engine - at(0.0, 0.0, -1.5), 0.29, 0.3)),
        Skin::Hull,
    );
    for place in [-0.6, 0.35] {
        clay.add(pipe(engine - at(0.0, 0.0, place), 0.53, 0.09), Skin::Dark);
    }
    clay.add(pipe(engine - at(0.0, 0.0, -1.18), 0.3, 0.08), Skin::Dark);
    clay.add(pipe(engine - at(0.0, 0.0, 1.32), 0.4, 0.22), Skin::Steel);
    clay.add(pipe(engine - at(0.0, 0.0, 1.52), 0.3, 0.1), Skin::Plasma);
    let fin = roll(from - at(0.75, 1.2, 3.1), 14.0);
    let blade =
        block(fin - at(0.0, 0.5, 0.1), at(0.11, 0.95, 0.85), 0.08).max((fin.y * 0.6 - fin.z * 0.8) - 0.72);
    clay.add(blade, Skin::Hull);
    clay.add(
        block(fin - at(0.0, 1.12, 0.45), at(0.14, 0.15, 0.42), 0.04),
        Skin::Mark,
    );
    clay.add(pipe(from - at(0.42, -0.62, -3.9), 0.1, 0.65), Skin::Steel);
    clay
}
