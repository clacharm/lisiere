//! The rest of the Swarm: those who run, spit, dig and fly, the largest one, and the mother.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::creatures::{chain, plate};
use super::{Clay, Skin, ball, cloudy, limb, melt, tilt};

const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Both sides of a creature are the same.
fn mirrored(point: Vec3) -> Vec3 {
    at(point.x.abs(), point.y, point.z)
}

/// The left legs and the right ones take turns: how far this one is ahead.
const fn pace(point: Vec3, rank: u8, step: f32) -> f32 {
    if (point.x > 0.0) == rank.is_multiple_of(2) {
        step
    } else {
        -step
    }
}

/// A leg, from the hip to the foot: flesh above, shell on the knee, a claw to stand on.
fn leg(clay: &mut Clay, near: Vec3, [hip, knee, ankle, foot]: [Vec3; 4], thick: f32) {
    let joint = ball(near, hip, Vec3::splat(thick * 1.9));
    clay.add(
        joint.min(limb(near, (hip, thick * 0.9), (knee, thick * 0.75))),
        Skin::Flesh,
    );
    let thigh = limb(
        near,
        (hip.lerp(knee, 0.25) + Vec3::Y * thick * 0.4, thick * 1.3),
        (knee, thick),
    );
    let shin = limb(near, (knee, thick * 1.1), (ankle, thick * 0.65));
    clay.add(thigh.min(shin), Skin::Shell);
    clay.add(
        limb(near, (ankle, thick * 0.65), (foot, (thick * 0.55).max(0.042))),
        Skin::Claw,
    );
}

/// A plate tilted backwards, in degrees, with a thorn as long as `thorn`.
fn shield(clay: &mut Clay, near: Vec3, middle: Vec3, back: f32, half: Vec3, thorn: f32) {
    let from = tilt(near - middle, -back);
    clay.add(plate(from, half, -from.y - half.y * 0.3), Skin::Shell);
    if thorn > 0.0 {
        let root = Vec3::Y * half.y * 0.9;
        let end = root + at(0.0, thorn, thorn * 0.8);
        clay.add(limb(from, (root, 0.07 + thorn * 0.12), (end, 0.045)), Skin::Claw);
    }
}

/// Two hooks and a chin, for a head `size` times as large as the one of a warrior.
fn jaws(clay: &mut Clay, from: Vec3, size: f32, open: f32) {
    let hook = [
        (at(0.14, -0.08, -0.25) * size, 0.08 * size),
        (at(0.2 + open, -0.16, -0.52) * size, 0.06 * size),
        (at(0.05 + open * 0.4, -0.2, -0.8) * size, 0.045),
    ];
    clay.add(chain(from, &hook), Skin::Claw);
    let chin = limb(
        from,
        (at(0.0, -0.12, 0.0) * size, 0.12 * size),
        (at(0.0, -0.2, -0.32) * size, 0.07 * size),
    );
    clay.add(chin, Skin::Flesh);
}

/// Two pairs of eyes: the first at `place`, the others behind.
fn eyes(clay: &mut Clay, from: Vec3, size: f32, place: Vec3) {
    let first = ball(from, place, at(0.07, 0.055, 0.08) * size);
    let behind = place + at(0.04, 0.0, 0.16) * size;
    clay.add(
        first.min(ball(from, behind, at(0.055, 0.045, 0.065) * size)),
        Skin::Eye,
    );
}

/// The skull, and the crest behind it.
fn skull(clay: &mut Clay, from: Vec3, half: Vec3, crest: (Vec3, Vec3)) {
    clay.add(
        melt(ball(from, Vec3::ZERO, half), ball(from, crest.0, crest.1), 0.1),
        Skin::Shell,
    );
}

pub const RUNNER: (Vec3, Vec3) = (at(-1.05, -0.08, -1.7), at(1.05, 1.95, 2.75));

/// Low and quick: four legs, and a tail like a whip.
pub fn runner(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    let chest = ball(near, at(0.0, 0.92, 0.05), at(0.27, 0.27, 0.55));
    let hips = ball(near, at(0.0, 0.9, 0.75), at(0.2, 0.19, 0.42));
    let neck = limb(near, (at(0.0, 0.98, -0.35), 0.19), (at(0.0, 1.12, -0.72), 0.14));
    clay.add(melt(melt(chest, hips, 0.18), neck, 0.15), Skin::Flesh);
    for rank in 0..5u8 {
        let way = f32::from(rank) / 4.0;
        let half = at(0.33 - way * 0.12, 0.25 - way * 0.07, 0.24);
        let middle = at(0.0, 1.0 - way * 0.08, -0.3 + way * 1.2);
        shield(&mut clay, near, middle, 24.0, half, 0.16);
    }
    // The tail bends to one side, then to the other.
    let bends: [(Vec3, f32); 9] = std::array::from_fn(|step| {
        let way = step as f32 / 8.0;
        let bend = at(
            (way * 5.0).sin() * 0.18,
            0.9 + (way * 2.4).sin() * 0.42,
            1.05 + way * 1.35,
        );
        (bend, 0.12 - way * 0.075)
    });
    clay.add(chain(point, &bends), Skin::Shell);
    let from = near - at(0.0, 1.16, -0.92);
    skull(
        &mut clay,
        from,
        at(0.17, 0.15, 0.34),
        (at(0.0, 0.09, 0.22), at(0.2, 0.09, 0.32)),
    );
    let horn = limb(from, (at(0.12, 0.1, 0.35), 0.06), (at(0.2, 0.22, 0.7), 0.04));
    clay.add(horn, Skin::Claw);
    jaws(&mut clay, from, 0.75, 0.08);
    eyes(&mut clay, from, 0.85, at(0.12, 0.055, -0.2));
    let step = pace(point, 0, 0.16);
    let front = [
        at(0.2, 0.92, -0.25),
        at(0.55, 1.12, -0.42 - step),
        at(0.7, 0.55, -0.85 - step),
        at(0.72, 0.03, -1.0 - step * 1.5),
    ];
    let rear = [
        at(0.19, 0.9, 0.4),
        at(0.55, 1.2, 0.3 + step),
        at(0.68, 0.6, 0.95 + step),
        at(0.74, 0.03, 0.8 + step * 1.5),
    ];
    leg(&mut clay, near, front, 0.085);
    leg(&mut clay, near, rear, 0.095);
    clay
}

pub const SPITTER: (Vec3, Vec3) = (at(-1.6, -0.08, -2.2), at(1.6, 2.95, 2.1));

/// A swollen bag of acid on short legs, and a spout above the head.
pub fn spitter(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    let body = ball(near, at(0.0, 1.15, 0.0), at(0.5, 0.42, 0.7));
    let neck = limb(near, (at(0.0, 1.3, -0.4), 0.32), (at(0.0, 1.75, -0.95), 0.22));
    clay.add(melt(body, neck, 0.25), Skin::Flesh);
    let bag = ball(near, at(0.0, 1.62, 0.95), at(0.72, 0.68, 0.95));
    let swell = 0.03 * (point.z * 9.0).sin() * (point.y * 7.0).cos();
    clay.add(bag - swell, Skin::Acid);
    // Bands of shell hold the bag.
    for rank in 0..5u8 {
        let place = 0.25 + f32::from(rank) * 0.35;
        let from = near - at(0.0, 1.62, place);
        let wide = (1.0 - ((place - 0.95) / 0.98).powi(2)).max(0.05).sqrt();
        let round = from.x.hypot(from.y * 1.06) - wide * 0.72;
        clay.add(round.hypot(from.z) - 0.075, Skin::Shell);
        let top = Vec3::Y * wide * 0.68;
        clay.add(
            limb(from, (top, 0.09), (top + at(0.0, 0.26, 0.12), 0.042)),
            Skin::Claw,
        );
    }
    for rank in 0..3u8 {
        let way = f32::from(rank) / 2.0;
        let middle = at(0.0, 1.5 + way * 0.35, -0.2 - way * 0.55);
        shield(
            &mut clay,
            near,
            middle,
            -34.0,
            at(0.46 - way * 0.1, 0.24, 0.34),
            0.0,
        );
    }
    let from = near - at(0.0, 1.9, -1.15);
    skull(
        &mut clay,
        from,
        at(0.27, 0.21, 0.4),
        (at(0.0, 0.13, 0.22), at(0.34, 0.12, 0.34)),
    );
    jaws(&mut clay, from, 0.95, 0.05);
    eyes(&mut clay, from, 1.1, at(0.19, 0.06, -0.22));
    spout(&mut clay, near);
    for rank in 0..3u8 {
        let place = f32::from(rank);
        let step = pace(point, rank, 0.1);
        let joints = [
            at(0.4, 1.05, -0.4 + place * 0.45),
            at(1.0, 1.4, -0.65 + place * 0.65 + step),
            at(1.25, 0.6, -0.85 + place * 0.85 + step),
            at(1.38, 0.03, -0.95 + place * 0.95 + step),
        ];
        leg(&mut clay, near, joints, 0.115);
    }
    clay
}

/// The spout of the spitter, open, with acid at its mouth.
fn spout(clay: &mut Clay, near: Vec3) {
    let (root, mouth) = (at(0.0, 2.0, 0.15), at(0.0, 2.52, -0.62));
    let along = (mouth - root).normalize();
    let tube = limb(near, (root, 0.24), (mouth, 0.15));
    let end = mouth + along * 0.13;
    let hollow = limb(near, (end - along * 0.2, 0.09), (end + along * 0.2, 0.13));
    clay.add(tube.max(-hollow), Skin::Flesh);
    clay.add(ball(near, end - along * 0.12, Vec3::splat(0.12)), Skin::Acid);
    for rank in 0..4u8 {
        let place = f32::from(rank);
        let from = near - at(0.0, 2.1 + place * 0.12, -place * 0.178);
        let far = from.dot(along);
        let round = (from - along * far).length() - 0.22 + place * 0.022;
        clay.add(round.hypot(far) - 0.05, Skin::Shell);
    }
}

pub const BURROWER: (Vec3, Vec3) = (at(-2.05, -0.12, -2.35), at(2.05, 3.35, 2.4));

/// The line that the body of the burrower follows, out of its hole.
fn burrow(way: f32) -> Vec3 {
    at(0.0, -0.4 + (way * 1.9).sin() * 2.75, 0.9 - way * way * 1.75)
}

/// Half out of its hole: a thick body in rings, arms to dig, and a round mouth.
pub fn burrower(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    for rank in 0..9u8 {
        let way = f32::from(rank) / 8.0;
        let middle = burrow(way);
        let along = (burrow(way + 0.02) - middle).normalize();
        let from = near - middle;
        let far = from.dot(along);
        let round = (from - along * far).length();
        let wide = 0.66 - (way - 0.45).powi(2) * 0.5;
        let ring = ((round / wide).hypot(far / 0.26) - 1.0) * 0.24;
        clay.add(ring, Skin::Shell);
        if (2..8).contains(&rank) {
            let up = at(0.0, -along.z, along.y);
            let root = middle + up * wide * 0.9;
            let end = middle + up * (wide + 0.28) - along * 0.12;
            clay.add(limb(near, (root, 0.11), (end, 0.045)), Skin::Claw);
        }
        if rank < 8 {
            let next = burrow(way + 0.125);
            clay.add(
                limb(near, (middle, wide * 0.84), (next, wide * 0.84)),
                Skin::Flesh,
            );
        }
    }
    maw(&mut clay, near);
    // Its arms end with spades.
    let (shoulder, elbow, wrist) = (
        burrow(0.62) + at(0.5, 0.0, -0.1),
        at(1.35, 1.95, -0.75),
        at(1.3, 1.05, -1.35),
    );
    clay.add(ball(near, shoulder, Vec3::splat(0.26)), Skin::Flesh);
    clay.add(ball(near, elbow, Vec3::splat(0.21)), Skin::Shell);
    clay.add(
        chain(near, &[(shoulder, 0.19), (elbow, 0.19), (wrist, 0.16)]),
        Skin::Shell,
    );
    for rank in 0..4u8 {
        let side = f32::from(rank) - 1.5;
        let end = wrist + at(side * 0.22, -0.75 + side.abs() * 0.12, -0.42);
        let root = wrist + at(side * 0.09, 0.05, 0.0);
        clay.add(limb(near, (root, 0.095), (end, 0.045)), Skin::Claw);
    }
    // The earth thrown around the hole.
    let round = point.x.hypot(point.z - 0.88) - 0.82;
    let heap = round.hypot(point.y * 1.3 + 0.05) - 0.3 - cloudy(point * 3.0) * 0.28;
    clay.add(heap * 0.7, Skin::Earth);
    // Nothing shows under the ground.
    clay.far = clay.far.max(-point.y);
    clay
}

/// The mouth of the burrower: hooks around a throat.
fn maw(clay: &mut Clay, near: Vec3) {
    let end = burrow(1.0);
    let along = (end - burrow(0.96)).normalize();
    let up = Vec3::X.cross(along);
    let from = near - end;
    let from = at(from.x, from.dot(up), from.dot(along));
    clay.add(ball(from, Vec3::Z * 0.2, at(0.4, 0.4, 0.2)), Skin::Flesh);
    clay.add(ball(from, Vec3::Z * 0.38, at(0.26, 0.26, 0.08)), Skin::Throat);
    let (round, angle) = (from.x.hypot(from.y), from.y.atan2(from.x));
    // The same hook six times.
    let part = TAU / 6.0;
    let turn = angle - (angle / part).round() * part;
    let hook = at(round * turn.cos(), round * turn.sin(), from.z);
    let bends = [
        (at(0.42, 0.0, 0.05), 0.16),
        (at(0.62, 0.0, 0.42), 0.11),
        (at(0.3, 0.0, 0.8), 0.045),
    ];
    clay.add(chain(hook, &bends), Skin::Claw);
}

pub const FLYER: (Vec3, Vec3) = (at(-2.15, -0.08, -1.6), at(2.15, 2.95, 1.75));

/// Four thin wings, and a sting that hangs.
pub fn flyer(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point) - Vec3::Y * 1.75;
    let chest = ball(near, Vec3::ZERO, at(0.32, 0.34, 0.47));
    let waist = ball(near, at(0.0, -0.08, 0.5), at(0.16, 0.16, 0.22));
    clay.add(melt(chest, waist, 0.12), Skin::Flesh);
    for rank in 0..3u8 {
        let middle = at(0.0, 0.08, -0.25 + f32::from(rank) * 0.24);
        shield(&mut clay, near, middle, 22.0, at(0.36, 0.32, 0.24), 0.0);
    }
    let (mut from, mut thick) = (at(0.0, -0.1, 0.6), 0.22);
    for rank in 1..7u8 {
        let way = f32::from(rank) / 6.0;
        let next = at(0.0, -0.1 - way * way * 0.95, 0.6 + (way * 2.2).sin() * 0.85);
        clay.add(limb(near, (from, thick * 0.85), (next, thick * 0.8)), Skin::Flesh);
        let ring = at(1.1, 1.05, 0.8) * thick;
        clay.add(ball(near, from.lerp(next, 0.5), ring), Skin::Shell);
        (from, thick) = (next, thick * 0.87);
    }
    clay.add(
        limb(near, (from, 0.1), (from + at(0.0, -0.5, -0.25), 0.042)),
        Skin::Claw,
    );
    let from = near - at(0.0, 0.08, -0.62);
    skull(
        &mut clay,
        from,
        at(0.21, 0.2, 0.26),
        (at(0.0, 0.1, 0.15), at(0.23, 0.11, 0.25)),
    );
    clay.add(ball(from, at(0.15, 0.03, -0.1), at(0.1, 0.13, 0.14)), Skin::Eye);
    jaws(&mut clay, from, 0.7, 0.05);
    wing(&mut clay, near - at(0.18, 0.24, -0.15), 24.0, 14.0, (1.85, 0.4));
    wing(&mut clay, near - at(0.18, 0.24, 0.12), 10.0, -22.0, (1.45, 0.34));
    for rank in 0..3u8 {
        let place = f32::from(rank);
        let hip = at(0.16, -0.22, -0.25 + place * 0.24);
        let knee = at(0.42, -0.5, -0.45 + place * 0.36);
        clay.add(limb(near, (hip, 0.06), (knee, 0.05)), Skin::Shell);
        clay.add(
            limb(near, (knee, 0.05), (knee + at(-0.06, -0.42, 0.08), 0.042)),
            Skin::Claw,
        );
    }
    clay
}

/// A wing from its root, raised by `lift` and turned back by `turn`, in degrees.
fn wing(clay: &mut Clay, from: Vec3, lift: f32, turn: f32, (long, wide): (f32, f32)) {
    let from = Quat::from_rotation_y(turn.to_radians()) * (Quat::from_rotation_z(-lift.to_radians()) * from);
    let spread = wide * (0.55 + 0.45 * (from.x / long).clamp(0.0, 1.0));
    let half = long * 0.52;
    let flat = ((from.x - half) / half).hypot((from.z - 0.04) / spread) - 1.0;
    clay.add((flat * wide * 0.6).max(from.y.abs() - 0.045) * 0.8, Skin::Wing);
    let edge = at(long * 0.92, 0.0, -wide * 0.55);
    clay.add(limb(from, (Vec3::ZERO, 0.065), (edge, 0.045)), Skin::Shell);
}

pub const COLOSSUS: (Vec3, Vec3) = (at(-2.15, -0.12, -3.5), at(2.15, 3.95, 2.75));

/// As big as a tank: a wall of plates, a ram, and four pillars.
pub fn colossus(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    let body = ball(near, at(0.0, 1.95, 0.35), at(1.0, 0.85, 1.6));
    let chest = ball(near, at(0.0, 1.95, -1.0), at(0.75, 0.65, 0.75));
    clay.add(melt(body, chest, 0.4), Skin::Flesh);
    for rank in 0..6u8 {
        let way = f32::from(rank) / 5.0;
        let bend = (way - 0.35).powi(2);
        let half = at(1.22 - bend * 0.9, 0.88 - way * 0.2, 0.56);
        let middle = at(0.0, 2.2 - way * way * 0.2, -0.75 + way * 2.4);
        shield(&mut clay, near, middle, 18.0 + way * 22.0, half, 0.42);
        let root = at(0.95 - bend * 0.7, 2.45 - way * way * 0.4, -0.7 + way * 2.35);
        clay.add(
            limb(near, (root, 0.15), (root + at(0.34, 0.24, 0.16), 0.05)),
            Skin::Claw,
        );
    }
    ram(&mut clay, tilt(near - at(0.0, 1.8, -1.95), 12.0));
    let step = pace(point, 0, 0.15);
    pillar(&mut clay, near, -0.95, step);
    pillar(&mut clay, near, 1.25, -step);
    clay
}

/// The head of the colossus: a shield with three horns.
fn ram(clay: &mut Clay, from: Vec3) {
    let outside = ball(from, at(0.0, 0.25, 0.25), at(0.98, 0.72, 0.34));
    let hollow = ball(from, at(0.0, 0.2, 0.66), at(0.88, 0.6, 0.35));
    clay.add(outside.max(-hollow), Skin::Shell);
    clay.add(ball(from, at(0.0, -0.1, -0.1), at(0.42, 0.34, 0.5)), Skin::Shell);
    let middle = [
        (at(0.0, 0.25, -0.15), 0.22),
        (at(0.0, 0.5, -0.75), 0.15),
        (at(0.0, 1.05, -1.2), 0.05),
    ];
    let side = [
        (at(0.6, 0.3, 0.0), 0.17),
        (at(0.85, 0.42, -0.5), 0.12),
        (at(0.72, 0.85, -0.98), 0.05),
    ];
    clay.add(chain(from, &middle).min(chain(from, &side)), Skin::Claw);
    jaws(clay, from - at(0.0, -0.12, -0.15), 1.45, 0.1);
    eyes(clay, from, 1.45, at(0.34, 0.03, -0.38));
}

/// A leg of the colossus.
fn pillar(clay: &mut Clay, near: Vec3, place: f32, step: f32) {
    let hip = at(0.8, 1.75, place);
    let knee = at(1.35, 1.5, place - 0.18 + step);
    let foot = at(1.38, 0.3, place + step * 1.6);
    clay.add(ball(near, hip, at(0.42, 0.5, 0.45)), Skin::Flesh);
    clay.add(limb(near, (hip, 0.36), (knee, 0.32)), Skin::Shell);
    clay.add(limb(near, (knee, 0.3), (foot, 0.24)), Skin::Flesh);
    let guard = ball(near, knee + at(0.06, 0.02, -0.06), at(0.36, 0.42, 0.4));
    let shin = limb(near, (knee, 0.33), (knee.lerp(foot, 0.5), 0.24));
    clay.add(melt(guard, shin, 0.2), Skin::Shell);
    let cuff = knee.lerp(foot, 0.58) + at(0.04, 0.0, -0.04);
    let cuff = limb(near, (cuff, 0.29), (foot + Vec3::Y * 0.05, 0.3));
    let sole = ball(near, foot + at(0.0, -0.05, -0.08), at(0.36, 0.25, 0.42));
    clay.add(melt(cuff, sole, 0.15), Skin::Shell);
    let root = knee + at(0.3, 0.15, 0.0);
    clay.add(
        limb(near, (root, 0.14), (root + at(0.32, 0.3, 0.1), 0.05)),
        Skin::Claw,
    );
    for rank in 0..3u8 {
        let side = f32::from(rank) - 1.0;
        let (root, end) = (at(side * 0.2, -0.08, -0.22), at(side * 0.3, -0.25, -0.6));
        clay.add(limb(near, (foot + root, 0.13), (foot + end, 0.05)), Skin::Claw);
    }
}

pub const MATRIARCH: (Vec3, Vec3) = (at(-3.0, -0.12, -3.0), at(3.0, 5.6, 4.7));

/// The mother: a crowned head held high, and a huge belly where the eggs shine.
pub fn matriarch(point: Vec3) -> Clay {
    let mut clay = Clay::NOTHING;
    let near = mirrored(point);
    let belly = ball(near, at(0.0, 1.5, 2.3), at(1.35, 1.25, 1.95));
    let chest = ball(near, at(0.0, 1.9, 0.1), at(0.62, 0.62, 0.95));
    let neck = limb(near, (at(0.0, 2.1, -0.4), 0.5), (at(0.0, 3.55, -0.95), 0.27));
    clay.add(melt(melt(belly, chest, 0.4), neck, 0.4), Skin::Flesh);
    eggs(&mut clay, near);
    for rank in 0..6u8 {
        let way = f32::from(rank) / 5.0;
        let middle = at(
            0.0,
            2.05 + (way * 2.6).sin() * 0.55 - way * 0.35,
            0.35 + way * 3.0,
        );
        let half = at(0.62 + (way * 3.1).sin() * 0.4, 0.55, 0.5);
        shield(&mut clay, near, middle, 12.0 + way * 26.0, half, 0.4);
    }
    for rank in 0..5u8 {
        let way = f32::from(rank) / 4.0;
        let middle = at(0.0, 2.3 + way * 1.1, -0.3 - way * 0.5);
        shield(
            &mut clay,
            near,
            middle,
            -58.0,
            at(0.6 - way * 0.2, 0.3, 0.42),
            0.0,
        );
    }
    let from = tilt(near - at(0.0, 3.85, -1.2), -8.0);
    skull(
        &mut clay,
        from,
        at(0.31, 0.26, 0.52),
        (at(0.0, 0.2, 0.42), at(0.42, 0.18, 0.6)),
    );
    jaws(&mut clay, from, 1.3, 0.12);
    eyes(&mut clay, from, 1.6, at(0.22, 0.09, -0.3));
    // Her crown.
    for rank in 0..4u8 {
        let place = f32::from(rank);
        let root = at(0.08 + place * 0.11, 0.3 - place * 0.05, 0.55);
        let end = at(0.15 + place * 0.32, 1.15 - place * 0.24, 1.15);
        let middle = root.lerp(end, 0.5) + at(0.05, 0.02, 0.12);
        clay.add(
            chain(from, &[(root, 0.13), (middle, 0.11), (end, 0.085)]),
            Skin::Claw,
        );
    }
    for (height, size) in [(2.95f32, 1.0f32), (2.4, 0.75)] {
        arm(&mut clay, near, height, size);
    }
    for rank in 0..4u8 {
        let place = f32::from(rank);
        let step = pace(point, rank, 0.12);
        let joints = [
            at(0.5, 1.7, -0.45 + place * 0.4),
            at(1.75, 2.45 - place * 0.1, -1.0 + place * 0.95 + step),
            at(2.25, 1.1, -1.35 + place * 1.3 + step),
            at(2.5, 0.06, -1.5 + place * 1.45 + step),
        ];
        leg(&mut clay, near, joints, 0.16);
    }
    clay
}

/// The eggs, under the skin of the belly.
fn eggs(clay: &mut Clay, near: Vec3) {
    for column in 0..4u8 {
        for row in 0..3u8 {
            let height = -0.35 + f32::from(row) * 0.52;
            let place = 0.95 + f32::from(column) * 0.85 + f32::from(row % 2) * 0.35;
            let left = 1.0 - ((place - 2.3) / 1.95).powi(2) - (height / 1.25).powi(2);
            if left > 0.05 {
                let middle = at(1.35 * left.sqrt() * 0.97, 1.5 + height, place);
                clay.add(ball(near, middle, at(0.2, 0.23, 0.27)), Skin::Acid);
            }
        }
    }
}

/// An arm of the matriarch, that ends with three claws.
fn arm(clay: &mut Clay, near: Vec3, height: f32, size: f32) {
    let shoulder = at(0.42, height, -0.65);
    let elbow = at(1.2 * size + 0.2, height + 0.45, -1.0);
    let wrist = at(1.25 * size + 0.15, height - 0.15, -1.75);
    clay.add(ball(near, shoulder, Vec3::splat(0.2)), Skin::Flesh);
    clay.add(ball(near, elbow, Vec3::splat(0.15)), Skin::Shell);
    clay.add(
        chain(near, &[(shoulder, 0.14), (elbow, 0.13), (wrist, 0.1)]),
        Skin::Shell,
    );
    for rank in 0..3u8 {
        let side = f32::from(rank) - 1.0;
        let end = wrist + at(side * 0.16, -0.42, -0.3 + side.abs() * 0.08);
        clay.add(limb(near, (wrist, 0.1), (end, 0.085)), Skin::Claw);
    }
}
