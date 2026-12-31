//! Shapes that the machines of this kit share.

use bevy::prelude::*;

use crate::figures::men::{Palette, STEEL};
use crate::solid::Solid;

/// The steel of the tracks.
pub const TRACK: Vec3 = Vec3::new(0.21, 0.2, 0.18);
pub const TYRE: Vec3 = Vec3::new(0.15, 0.15, 0.14);
const LIGHT: Vec3 = Vec3::new(0.85, 0.83, 0.7);

/// A piece drawn from the side, between two distances from the middle of the machine.
pub fn slab(solid: &mut Solid, outline: &[(f32, f32)], (near, far): (f32, f32), color: Vec3) {
    let side = |y: f32| -> Vec<Vec3> { outline.iter().map(|&(x, z)| Vec3::new(x, y, z)).collect() };
    solid.between(&side(near), &side(far), color);
}

/// The same piece on both sides of the machine.
pub fn pair(solid: &mut Solid, outline: &[(f32, f32)], (near, far): (f32, f32), color: Vec3) {
    slab(solid, outline, (near, far), color);
    slab(solid, outline, (-far, -near), color);
}

/// A piece drawn from the side, across the machine: its half width is asked at each corner.
pub fn prism(solid: &mut Solid, outline: &[(f32, f32)], half: impl Fn(f32, f32) -> f32, color: Vec3) {
    let side = |way: f32| -> Vec<Vec3> {
        outline
            .iter()
            .map(|&(x, z)| Vec3::new(x, way * half(x, z), z))
            .collect()
    };
    solid.between(&side(-1.0), &side(1.0), color);
}

/// A piece drawn from above, between two heights. Its top is `lean` times as large, and `shift`
/// further forward.
pub fn stack(
    solid: &mut Solid,
    plan: &[(f32, f32)],
    (low, high): (f32, f32),
    (lean, shift): (f32, f32),
    color: Vec3,
) {
    let count = plan.len().max(1) as f32;
    let middle = plan
        .iter()
        .fold(Vec2::ZERO, |sum, corner| sum + Vec2::from(*corner))
        / count;
    let foot: Vec<Vec3> = plan.iter().map(|&(x, y)| Vec3::new(x, y, low)).collect();
    let head: Vec<Vec3> = plan
        .iter()
        .map(|&(x, y)| ((Vec2::new(x, y) - middle) * lean + middle + Vec2::X * shift).extend(high))
        .collect();
    solid.between(&foot, &head, color);
}

/// A thin sheet that follows a line drawn from the side: mudguards, covers.
pub fn strip(solid: &mut Solid, line: &[(f32, f32)], thick: f32, sides: (f32, f32), color: Vec3) {
    for ends in line.windows(2) {
        let (from, to) = (ends[0], ends[1]);
        let sheet = [from, to, (to.0, to.1 - thick), (from.0, from.1 - thick)];
        slab(solid, &sheet, sides, color);
    }
}

/// A row of rivets.
pub fn rivets(solid: &mut Solid, (from, to): (Vec3, Vec3), count: u8, color: Vec3) {
    for rank in 0..count {
        let at = from.lerp(to, (f32::from(rank) + 0.5) / f32::from(count.max(1)));
        solid.ball(at, Vec3::splat(0.17), 0.0, 4, color);
    }
}

/// The tracks of a vehicle and all that turns in them.
#[derive(Debug, Clone, Copy)]
pub struct Gear {
    /// Its back and its front.
    pub ends: (f32, f32),
    pub top: f32,
    /// From the middle of the vehicle to both sides of a track.
    pub band: (f32, f32),
    /// The road wheels of one side, and how large.
    pub wheels: (u8, f32),
    /// The small wheels that carry the track back.
    pub rollers: u8,
    /// Large road wheels that overlap.
    pub lapped: bool,
}

impl Gear {
    /// How large the sprocket and the idler are.
    fn drive(&self) -> f32 {
        0.3 * self.top
    }

    /// How far from each end the road wheels start.
    fn reach(&self) -> f32 {
        0.5 + 2.0 * self.drive() + 0.7 * self.wheels.1
    }

    pub fn build(&self, solid: &mut Solid, palette: &Palette) {
        let ((left, right), top, (inner, outer)) = (self.ends, self.top, self.band);
        let run = [
            (left + 1.8, 0.0),
            (right - 1.8, 0.0),
            (right - 0.4, 0.3 * top),
            (right, 0.62 * top),
            (right - 1.2, top),
            (left + 1.2, top),
            (left, 0.62 * top),
            (left + 0.4, 0.3 * top),
        ];
        pair(solid, &run, (inner, outer), TRACK);
        for side in [-1.0, 1.0] {
            self.turning(solid, palette.hull, side * outer);
        }
    }

    /// Sprocket, idler, rollers and road wheels of one side.
    fn turning(&self, solid: &mut Solid, hull: Vec3, y: f32) {
        let ((left, right), top, drive) = (self.ends, self.top, self.drive());
        for (x, shade) in [(right - drive - 0.5, 0.58), (left + drive + 0.5, 0.66)] {
            let at = Vec3::new(x, y, 0.62 * top);
            solid.wheel(at, drive, 0.28, hull * shade);
            solid.wheel(at, 0.6 * drive, 0.4, hull * 0.82);
            solid.wheel(at, 0.22 * drive, 0.52, hull * 0.5);
        }
        let (first, last) = (left + self.reach(), right - self.reach());
        for roller in 0..self.rollers {
            let share = (f32::from(roller) + 0.5) / f32::from(self.rollers);
            let at = Vec3::new(first + (last - first) * share, y, top - 0.85);
            solid.wheel(at, 0.48, 0.36, hull * 0.7);
        }
        let (count, radius) = self.wheels;
        let step = (last - first) / f32::from(count.max(2) - 1);
        for wheel in 0..count {
            // One wheel in two stands further out when they overlap.
            let out = if self.lapped && wheel.is_multiple_of(2) {
                0.3
            } else {
                0.0
            };
            let at = Vec3::new(first + step * f32::from(wheel), y, radius + 0.5);
            solid.wheel(at, radius, 0.3 + out, TYRE);
            solid.wheel(at, 0.78 * radius, 0.42 + out, hull * (0.8 - 0.25 * out));
            solid.wheel(at, 0.26 * radius, 0.56 + out, hull * 0.52);
        }
    }
}

/// A barrel from a point, `long` forward and rising: gives back its muzzle.
pub fn barrel(solid: &mut Solid, from: Vec3, (long, rise): (f32, f32), thick: f32, color: Vec3) -> Vec3 {
    let to = from + Vec3::new(long, 0.0, rise);
    solid.bar((from, 1.25 * thick), (to, thick), 8, color);
    to
}

/// A muzzle brake with two baffles, behind a muzzle that looks forward.
pub fn brake(solid: &mut Solid, muzzle: Vec3, thick: f32, color: Vec3) {
    for back in [0.1, 1.5] {
        let at = muzzle - Vec3::X * back;
        solid.bar((at - Vec3::X * 0.6, 1.9 * thick), (at, 1.9 * thick), 8, color);
    }
}

/// A round cupola with its lid, on a roof.
pub fn cupola(solid: &mut Solid, at: Vec3, radius: f32, color: Vec3) {
    let ring = |lift: f32, size: f32| {
        (
            at + Vec3::Z * lift,
            Vec3::X * radius * size,
            Vec3::Y * radius * size,
        )
    };
    solid.tube(&[ring(0.0, 1.0), ring(0.85, 1.0), ring(1.15, 0.8)], 10, color);
    solid.cone(at + Vec3::Z * 1.15, 0.62 * radius, 0.14, 10, color * 0.78);
}

/// The ring a turret turns on, seen on the roof when the turret looks aside.
pub fn race(solid: &mut Solid, pivot: Vec3, radius: f32, paint: Vec3) {
    solid.cone(pivot, radius, 0.1, 12, paint * 0.6);
}

/// A flat lid on a roof.
pub fn hatch(solid: &mut Solid, at: Vec3, (long, wide): (f32, f32), color: Vec3) {
    solid.block(at + Vec3::Z * 0.06, Vec3::new(long, wide, 0.09), color);
}

/// A headlight that looks forward.
pub fn lamp(solid: &mut Solid, at: Vec3, radius: f32, color: Vec3) {
    solid.ball(at, Vec3::splat(radius), 0.0, 6, color * 0.72);
    solid.ball(
        at + Vec3::X * 0.55 * radius,
        Vec3::new(0.55, 0.8, 0.8) * radius,
        0.0,
        6,
        LIGHT,
    );
}

/// The rod of a radio.
pub fn aerial(solid: &mut Solid, from: Vec3, to: Vec3) {
    solid.ball(from, Vec3::splat(0.3), 0.0, 5, STEEL);
    solid.bar((from, 0.12), (to, 0.07), 4, STEEL);
}

/// A tyre with its rim, on both sides of a vehicle.
pub fn tyres(solid: &mut Solid, hull: Vec3, (x, y): (f32, f32), radius: f32, half: f32) {
    for side in [-1.0, 1.0] {
        let at = Vec3::new(x, side * y, radius);
        solid.wheel(at, radius, half, TYRE);
        solid.wheel(at, 0.56 * radius, half + 0.14, hull * 0.82);
        solid.wheel(at, 0.2 * radius, half + 0.36, hull * 0.55);
    }
}

/// A wheel with spokes, on both sides of a gun.
pub fn spoked(solid: &mut Solid, hull: Vec3, (x, y): (f32, f32), radius: f32) {
    for side in [-1.0, 1.0] {
        let at = Vec3::new(x, side * y, radius);
        solid.wheel(at, radius, 0.32, TYRE);
        solid.wheel(at, 0.84 * radius, 0.36, hull * 0.42);
        solid.wheel(at, 0.24 * radius, 0.62, hull * 0.7);
        for spoke in 0..8u8 {
            let turn = Vec2::from_angle(std::f32::consts::TAU * f32::from(spoke) / 8.0) * 0.84 * radius;
            for face in [-0.34, 0.34] {
                let hub = at + Vec3::Y * face;
                solid.bar(
                    (hub, 0.2),
                    (hub + Vec3::new(turn.x, 0.0, turn.y), 0.16),
                    4,
                    hull * 0.9,
                );
            }
        }
    }
}
