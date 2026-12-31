//! The warrior of the Swarm, and what every creature is made of.

use bevy::prelude::*;

use super::{Clay, Skin, ball, limb, melt, tilt};

/// The corners of a box around the warrior.
pub const WARRIOR: (Vec3, Vec3) = (Vec3::new(-2.0, -0.05, -2.5), Vec3::new(2.0, 3.35, 2.4));

/// Bars from one point to the next, thinner and thinner.
pub fn chain(point: Vec3, bends: &[(Vec3, f32)]) -> f32 {
    let bars = bends.windows(2).map(|pair| limb(point, pair[0], pair[1]));
    bars.fold(f32::MAX, f32::min)
}

/// A plate of shell, of which only the part above `low` is kept.
pub fn plate(point: Vec3, half: Vec3, low: f32) -> f32 {
    ball(point, Vec3::ZERO, half).max(low)
}

/// The warrior: six legs, a back of plates with thorns, and two scythes held high.
pub fn warrior(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    // Both sides are the same, but for the pace of the legs.
    let near = Vec3::new(point.x.abs(), point.y, point.z);
    let at = Vec3::new;
    let belly = melt(
        ball(near, at(0.0, 1.35, 1.25), at(0.5, 0.44, 0.95)),
        ball(near, at(0.0, 1.5, 0.1), at(0.48, 0.42, 0.62)),
        0.25,
    );
    let neck = limb(near, (at(0.0, 1.65, -0.25), 0.34), (at(0.0, 2.35, -0.75), 0.24));
    clay.add(melt(belly, neck, 0.25), Skin::Flesh);
    back(&mut clay, near);
    head(&mut clay, tilt(near - at(0.0, 2.55, -0.98), -14.0));
    for rank in 0..3u8 {
        leg(&mut clay, near, rank, point.x > 0.0);
    }
    scythe(&mut clay, near);
    clay
}

fn back(clay: &mut Clay, near: Vec3) {
    for rank in 0..7u8 {
        let way = f32::from(rank) / 6.0;
        let middle = Vec3::new(
            0.0,
            1.62 - way * 0.28 + (way * 3.1).sin() * 0.12,
            0.35 + way * 1.6,
        );
        let wide = 0.56 - (way - 0.35).powi(2) * 0.55;
        let from = tilt(near - middle, -24.0 - way * 18.0);
        let half = Vec3::new(wide, wide * 0.72, 0.3);
        clay.add(plate(from, half, -from.y - 0.12), Skin::Shell);
        let root = Vec3::Y * wide * 0.66;
        let thorn = limb(from, (root, 0.08), (root + Vec3::new(0.0, 0.3, 0.26), 0.035));
        clay.add(thorn, Skin::Claw);
    }
    // The plates of the neck.
    for rank in 0..4u8 {
        let way = f32::from(rank) / 3.0;
        let from = tilt(near - Vec3::new(0.0, 1.78 + way * 0.62, -0.15 - way * 0.56), 42.0);
        let wide = 0.47 - way * 0.14;
        let half = Vec3::new(wide, 0.26, wide * 0.85);
        clay.add(plate(from - Vec3::Z * 0.05, half, -from.z - 0.06), Skin::Shell);
    }
}

/// The head, from its middle.
fn head(clay: &mut Clay, from: Vec3) {
    let at = Vec3::new;
    let skull = melt(
        ball(from, Vec3::ZERO, at(0.25, 0.2, 0.42)),
        ball(from, at(0.0, 0.17, 0.36), at(0.33, 0.12, 0.5)),
        0.14,
    );
    let brow = limb(from, (at(0.13, 0.13, -0.1), 0.07), (at(0.17, 0.09, -0.34), 0.03));
    clay.add(melt(skull, brow, 0.05), Skin::Shell);
    let horn = limb(from, (at(0.24, 0.2, 0.6), 0.09), (at(0.4, 0.34, 1.05), 0.04));
    let jaw = [
        (at(0.14, -0.1, -0.28), 0.07),
        (at(0.24, -0.2, -0.56), 0.05),
        (at(0.05, -0.24, -0.82), 0.035),
    ];
    clay.add(horn.min(chain(from, &jaw)), Skin::Claw);
    let chin = limb(from, (at(0.0, -0.14, 0.0), 0.13), (at(0.0, -0.22, -0.36), 0.06));
    clay.add(chin, Skin::Flesh);
    let eyes = ball(from, at(0.185, 0.06, -0.26), at(0.06, 0.05, 0.075)).min(ball(
        from,
        at(0.225, 0.06, -0.1),
        at(0.05, 0.042, 0.06),
    ));
    clay.add(eyes, Skin::Eye);
}

/// A walking leg, the first one in front. The left ones and the right ones take turns.
fn leg(clay: &mut Clay, near: Vec3, rank: u8, right: bool) {
    let at = Vec3::new;
    let place = f32::from(rank);
    let pace = if right == rank.is_multiple_of(2) {
        0.1
    } else {
        -0.12
    };
    let hip = at(0.36, 1.35, -0.15 + place * 0.42);
    let knee = at(1.12, 1.92 - place * 0.08, -0.55 + place * 0.72 + pace);
    let ankle = at(1.5, 0.85, -0.8 + place * 1.02 + pace * 2.0);
    let foot = at(1.72, 0.02, -0.95 + place * 1.2 + pace * 2.4);
    let joint = ball(near, hip, Vec3::splat(0.2)).min(limb(near, (hip, 0.1), (knee, 0.08)));
    clay.add(joint, Skin::Flesh);
    let thigh = limb(near, (hip.lerp(knee, 0.25) + Vec3::Y * 0.05, 0.14), (knee, 0.1));
    let shin = limb(near, (knee, 0.12), (ankle, 0.065));
    clay.add(thigh.min(shin), Skin::Shell);
    let thorn = knee.lerp(ankle, 0.3);
    let thorn = limb(near, (thorn, 0.07), (thorn + at(0.27, 0.16, 0.0), 0.04));
    clay.add(thorn.min(limb(near, (ankle, 0.07), (foot, 0.046))), Skin::Claw);
}

/// An arm, and the blade at its end: wide in its middle, and flat.
fn scythe(clay: &mut Clay, near: Vec3) {
    const FLAT: f32 = 0.38;
    let at = Vec3::new;
    let (shoulder, elbow, wrist) = (at(0.36, 2.0, -0.4), at(1.1, 2.6, -0.5), at(1.3, 2.95, -1.05));
    clay.add(ball(near, shoulder, Vec3::splat(0.19)), Skin::Flesh);
    let arm = [(shoulder, 0.13), (elbow, 0.13), (wrist, 0.09)];
    clay.add(chain(near, &arm), Skin::Shell);
    let squash = |point: Vec3| Vec3::new(point.x / FLAT, point.y, point.z);
    let bends: [(Vec3, f32); 8] = std::array::from_fn(|step| {
        let way = step as f32 / 7.0;
        let bend = at(
            -0.25 * way,
            0.12 * (way * 3.1).sin() - way * way * 1.75,
            -0.72 * (way * 1.75).sin(),
        );
        let wide = 0.06 + 0.16 * (way * 3.1).sin().max(0.0) * (1.0 - way * 0.6);
        (squash(wrist + bend), wide)
    });
    clay.add(chain(squash(near), &bends) * FLAT, Skin::Claw);
}
