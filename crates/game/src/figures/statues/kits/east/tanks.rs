//! The tanks and the tracked carriers of Soviet make.

use bevy::prelude::*;

use super::forge::{at, crate_at, drum, rod, shell, slab, stack, towards};
use super::{LOG, Paint};
use crate::solid::Solid;

const RUST: Vec3 = Vec3::new(0.33, 0.22, 0.16);

/// The running gear of a tracked machine.
struct Gear<'a> {
    /// The back, the front and the top of the tracks.
    span: (f32, f32, f32),
    /// From the middle of the machine to the sides of each track.
    wide: (f32, f32),
    /// Where the road wheels are, and how large.
    wheels: &'a [f32],
    radius: f32,
    /// How large the wheels at the back and at the front are.
    ends: (f32, f32),
}

impl Gear<'_> {
    fn build(&self, solid: &mut Solid, paint: &Paint) {
        let (left, right, top) = self.span;
        let (inner, outer) = self.wide;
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
        // The belly between the tracks, its nose rising to the front plate.
        let belly = [
            (left + 1.2, 1.3, inner),
            (right - 2.8, 1.3, inner),
            (right + 0.4, top + 0.4, inner),
            (left - 0.2, top + 0.4, inner),
        ];
        shell(solid, &belly, paint.hull * 0.8);
        for side in [-1.0, 1.0] {
            slab(solid, &run, (side * inner, side * outer), paint.track);
            let face = side * (outer - 0.25);
            for x in self.wheels {
                let hub = at(*x, face, self.radius + 0.45);
                solid.wheel(hub, self.radius, 0.5, paint.tyre);
                solid.wheel(hub, 0.76 * self.radius, 0.64, paint.hull * 0.82);
                solid.wheel(hub, 0.3 * self.radius, 0.82, paint.hull * 0.6);
            }
            let (rear, front) = self.ends;
            for (x, radius) in [(left + rear + 0.5, rear), (right - front - 0.5, front)] {
                let hub = at(x, face, top - radius - 0.3);
                solid.wheel(hub, radius, 0.45, paint.hull * 0.6);
                solid.wheel(hub, 0.4 * radius, 0.7, paint.hull * 0.45);
            }
        }
    }
}

/// A round hatch lying on a roof.
fn hatch(solid: &mut Solid, centre: Vec3, radius: f32, color: Vec3) {
    drum(
        solid,
        (centre, radius),
        (centre + Vec3::Z * 0.28, radius * 0.92),
        10,
        color,
    );
}

/// A headlight that looks forward.
fn lamp(solid: &mut Solid, paint: &Paint, centre: Vec3, radius: f32) {
    solid.ball(centre, Vec3::splat(radius), 0.0, 7, paint.dark);
    let glass = centre + Vec3::X * radius * 0.55;
    drum(
        solid,
        (glass, radius * 0.8),
        (glass + Vec3::X * radius * 0.5, radius * 0.7),
        8,
        paint.glass,
    );
}

/// A gun and the piece it comes out of: from where to where, and how thick.
fn gun(solid: &mut Solid, paint: &Paint, from: Vec3, to: Vec3, thick: f32) {
    solid.bar((from, 1.18 * thick), (to, thick), 8, paint.barrel);
}

/// The same piece on both sides.
fn both(mut build: impl FnMut(f32)) {
    for side in [-1.0, 1.0] {
        build(side);
    }
}

/// The T-34 with its 76 mm gun: sloped all around, large wheels, a small turret far forward.
pub fn t34(solid: &mut Solid, paint: &Paint) {
    Gear {
        span: (-16.5, 15.5, 5.2),
        wide: (4.3, 7.2),
        wheels: &[-10.9, -5.5, -0.1, 5.3, 10.7],
        radius: 2.3,
        ends: (1.6, 1.5),
    }
    .build(solid, paint);
    let hull = [
        (-16.6, 5.2, 7.1),
        (14.0, 5.2, 7.1),
        (17.0, 6.6, 6.8),
        (8.5, 10.6, 5.0),
        (-12.5, 10.6, 5.0),
        (-17.0, 8.0, 6.4),
    ];
    shell(solid, &hull, paint.hull);
    // On the front plate: the hatch of the driver, the machine gun, spare links and a headlight.
    let front = towards(at(17.0, 0.0, 6.6), at(8.5, 0.0, 10.6));
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(5.2, -2.3, 0.12)),
        Vec3::new(1.6, 1.4, 0.2),
        paint.pale,
    );
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(1.5, 0.0, 0.1)),
        Vec3::new(0.7, 3.2, 0.18),
        paint.track,
    );
    solid.ball(at(12.6, -2.7, 8.7), Vec3::splat(0.85), 0.0, 8, paint.pale);
    rod(
        solid,
        at(12.9, -2.7, 8.8),
        at(14.8, -2.7, 8.9),
        0.22,
        paint.barrel,
    );
    lamp(solid, paint, at(12.6, 5.0, 9.0), 0.65);
    both(|side| {
        // Mudguards, a fuel tank, a rail for the riders, an exhaust.
        drum(
            solid,
            (at(-14.2, side * 6.75, 8.1), 0.9),
            (at(-9.6, side * 6.6, 8.3), 0.9),
            8,
            paint.pale,
        );
        rod(
            solid,
            at(-7.5, side * 6.15, 8.5),
            at(4.0, side * 6.15, 8.5),
            0.14,
            paint.barrel,
        );
        let pipe = at(-16.9, side * 2.7, 7.4);
        solid.bar((pipe, 0.55), (pipe + Vec3::new(-1.3, 0.0, -0.7), 0.5), 7, RUST);
    });
    solid.block(at(5.0, 6.35, 5.95), Vec3::new(2.2, 0.7, 0.5), paint.pale);
    // The engine deck and the round plate at the back.
    solid.block(at(-8.6, 0.0, 10.7), Vec3::new(2.8, 3.4, 0.14), paint.dark);
    solid.block(at(-13.6, 0.0, 9.95), Vec3::new(1.2, 2.6, 0.5), paint.dark);
    drum(
        solid,
        (at(-16.85, 0.0, 6.6), 1.4),
        (at(-17.25, 0.0, 6.6), 1.3),
        10,
        paint.pale,
    );
    // The ring that the turret turns on.
    drum(
        solid,
        (at(3.2, 0.0, 10.6), 3.9),
        (at(3.2, 0.0, 10.6) + Vec3::Z * 0.15, 3.9),
        12,
        paint.dark,
    );
    solid.turning(at(3.2, 0.0, 10.6), |solid| {
        // The turret: cast, with two round hatches.
        let turret = Transform::from_xyz(3.2, 0.0, 10.6);
        let rings = [
            (0.0, 5.0, 4.3),
            (1.0, 5.15, 4.5),
            (2.6, 4.5, 3.8),
            (3.2, 4.0, 3.3),
        ];
        stack(solid, turret, &rings, 10, paint.pale);
        both(|side| {
            hatch(solid, at(2.4, side * 1.6, 13.8), 1.35, paint.hull);
            rod(
                solid,
                at(0.4, side * 4.25, 12.7),
                at(5.0, side * 4.25, 12.7),
                0.14,
                paint.barrel,
            );
        });
        solid.ball(at(-0.4, 0.0, 13.8), Vec3::new(0.9, 0.9, 0.45), 1.0, 8, paint.hull);
        solid.block(at(5.4, 0.0, 14.0), Vec3::new(0.45, 0.55, 0.25), paint.dark);
        solid.bar(
            (at(7.9, -1.9, 12.1), 1.2),
            (at(7.9, 1.9, 12.1), 1.2),
            8,
            paint.hull,
        );
        solid.block(at(9.3, 0.0, 12.1), Vec3::new(1.4, 0.9, 0.8), paint.hull);
        gun(solid, paint, at(10.4, 0.0, 12.15), at(18.5, 0.0, 12.3), 0.5);
    });
    rod(solid, at(9.6, -5.3, 9.4), at(9.2, -5.3, 15.6), 0.1, paint.steel);
}

/// The heavy KV-1: a long flat hull, and a tall turret with straight sides.
pub fn kv1(solid: &mut Solid, paint: &Paint) {
    Gear {
        span: (-17.5, 16.5, 5.2),
        wide: (4.4, 7.2),
        wheels: &[-12.6, -7.7, -2.8, 2.1, 7.0, 11.9],
        radius: 1.75,
        ends: (1.6, 1.5),
    }
    .build(solid, paint);
    let hull = [
        (-17.5, 4.8, 5.7),
        (16.0, 4.8, 5.7),
        (17.5, 7.0, 5.7),
        (14.0, 10.2, 5.7),
        (-15.6, 10.2, 5.7),
        (-17.9, 8.2, 5.7),
    ];
    shell(solid, &hull, paint.hull);
    both(|side| {
        // Flat fenders over the tracks, with their boxes.
        solid.block(at(-0.5, side * 6.4, 5.3), Vec3::new(17.4, 1.0, 0.14), paint.hull);
        solid.block(at(-7.0, side * 6.45, 6.0), Vec3::new(2.4, 0.8, 0.55), paint.pale);
        solid.block(at(5.5, side * 6.45, 5.9), Vec3::new(1.8, 0.8, 0.45), paint.pale);
        let pipe = at(-7.6, side * 3.6, 10.2);
        solid.bar((pipe, 0.5), (pipe + Vec3::new(-1.4, 0.0, 0.7), 0.45), 7, RUST);
        lamp(solid, paint, at(15.0, side * 3.6, 9.9), 0.6);
    });
    // The visor of the driver and the machine gun, on the front plate.
    solid.block(at(15.6, 0.3, 8.9), Vec3::new(0.35, 1.3, 0.55), paint.pale);
    solid.ball(at(15.9, -2.6, 8.5), Vec3::splat(0.8), 0.0, 8, paint.pale);
    rod(
        solid,
        at(16.2, -2.6, 8.5),
        at(17.9, -2.6, 8.6),
        0.22,
        paint.barrel,
    );
    solid.block(at(-11.6, 0.0, 10.3), Vec3::new(3.4, 3.8, 0.14), paint.dark);
    solid.bar(
        (at(-17.3, -5.0, 9.0), 0.9),
        (at(-17.3, 5.0, 9.0), 0.9),
        8,
        paint.hull,
    );
    // The ring that the turret turns on.
    drum(
        solid,
        (at(0.0, 0.0, 10.2), 3.7),
        (at(0.0, 0.0, 10.2) + Vec3::Z * 0.15, 3.7),
        12,
        paint.dark,
    );
    solid.turning(at(0.0, 0.0, 10.2), |solid| {
        let turret = [
            (-6.6, 10.25, 3.9),
            (6.0, 10.25, 3.9),
            (7.0, 11.8, 3.7),
            (6.2, 15.0, 3.4),
            (-5.8, 15.0, 3.4),
            (-7.0, 12.0, 3.7),
        ];
        shell(solid, &turret, paint.pale);
        solid.bar(
            (at(7.0, -2.5, 12.8), 1.5),
            (at(7.0, 2.5, 12.8), 1.5),
            8,
            paint.hull,
        );
        solid.bar(
            (at(7.6, 0.0, 12.8), 1.0),
            (at(10.0, 0.0, 12.85), 0.9),
            8,
            paint.hull,
        );
        gun(solid, paint, at(10.0, 0.0, 12.85), at(14.4, 0.0, 12.9), 0.62);
        solid.ball(at(-7.0, 0.0, 12.9), Vec3::splat(0.85), 0.0, 8, paint.hull);
        rod(
            solid,
            at(-7.4, 0.0, 12.9),
            at(-8.8, 0.0, 12.9),
            0.22,
            paint.barrel,
        );
        hatch(solid, at(-1.6, 0.0, 15.0), 1.6, paint.hull);
        both(|side| {
            solid.block(at(3.6, side * 2.2, 15.2), Vec3::new(0.45, 0.5, 0.25), paint.dark);
            rod(
                solid,
                at(-4.0, side * 3.75, 13.4),
                at(2.0, side * 3.75, 13.4),
                0.14,
                paint.barrel,
            );
        });
    });
    rod(
        solid,
        at(12.0, -5.4, 10.0),
        at(11.6, -5.4, 16.0),
        0.1,
        paint.steel,
    );
}

/// The light T-70: a small pointed turret, set on the left.
pub fn t70(solid: &mut Solid, paint: &Paint) {
    Gear {
        span: (-11.0, 10.5, 4.4),
        wide: (4.0, 6.4),
        wheels: &[-7.4, -3.8, -0.2, 3.4, 7.0],
        radius: 1.5,
        ends: (1.3, 1.2),
    }
    .build(solid, paint);
    let hull = [
        (-11.0, 4.2, 6.3),
        (9.0, 4.2, 6.3),
        (12.0, 5.6, 6.0),
        (6.0, 8.6, 4.9),
        (-10.0, 8.6, 4.9),
        (-11.5, 6.4, 5.7),
    ];
    shell(solid, &hull, paint.hull);
    let front = towards(at(12.0, 0.0, 5.6), at(6.0, 0.0, 8.6));
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(4.0, -1.6, 0.1)),
        Vec3::new(1.3, 1.3, 0.18),
        paint.pale,
    );
    lamp(solid, paint, at(8.6, -3.4, 7.9), 0.55);
    // The engine breathes on the right.
    solid.block(at(-0.6, -3.3, 8.7), Vec3::new(2.4, 1.3, 0.14), paint.dark);
    solid.block(at(-7.4, 0.0, 8.7), Vec3::new(2.0, 3.4, 0.14), paint.dark);
    solid.bar((at(-10.9, -4.0, 7.6), 0.6), (at(-10.9, -0.5, 7.6), 0.6), 7, RUST);
    both(|side| {
        solid.block(at(-0.3, side * 5.6, 4.5), Vec3::new(11.0, 0.9, 0.12), paint.hull);
        solid.block(at(-5.0, side * 5.7, 5.1), Vec3::new(1.8, 0.6, 0.45), paint.pale);
    });
    // The ring that the turret turns on.
    drum(
        solid,
        (at(-0.2, 1.1, 8.6), 2.7),
        (at(-0.2, 1.1, 8.6) + Vec3::Z * 0.15, 2.7),
        12,
        paint.dark,
    );
    solid.turning(at(-0.2, 1.1, 8.6), |solid| {
        let turret = Transform::from_xyz(-0.2, 1.1, 8.6);
        stack(solid, turret, &[(0.0, 3.5, 3.0), (3.2, 2.6, 2.1)], 8, paint.pale);
        hatch(solid, at(-0.8, 1.1, 11.8), 1.3, paint.hull);
        solid.block(at(3.0, 1.1, 10.2), Vec3::new(0.8, 1.0, 0.9), paint.hull);
        gun(solid, paint, at(3.6, 1.1, 10.25), at(9.2, 1.1, 10.4), 0.36);
    });
    rod(solid, at(-6.0, 4.4, 8.6), at(-6.3, 4.4, 13.0), 0.09, paint.steel);
}

/// The T-54 and, with a longer gun and a rounder turret, the T-62: a low hull, a turret like a bowl
/// turned over, drums of fuel and a log at the back.
pub fn t54(solid: &mut Solid, paint: &Paint, later: bool) {
    let wheels: &[f32] = if later {
        &[10.6, 6.0, 1.4, -3.5, -8.7]
    } else {
        &[10.6, 4.7, 0.3, -4.1, -8.5]
    };
    Gear {
        span: (-16.5, 15.5, 5.0),
        wide: (4.4, 7.2),
        wheels,
        radius: 2.05,
        ends: (1.7, 1.4),
    }
    .build(solid, paint);
    let hull = [
        (-16.5, 4.6, 5.2),
        (13.5, 4.6, 5.2),
        (17.0, 6.0, 5.2),
        (13.0, 8.6, 5.2),
        (-16.0, 8.6, 5.2),
    ];
    shell(solid, &hull, paint.hull);
    both(|side| {
        solid.block(at(-0.4, side * 6.2, 5.3), Vec3::new(16.4, 1.25, 0.14), paint.hull);
    });
    // Flat fuel tanks on the right fender, boxes and the exhaust on the left one.
    for x in [7.0, 1.6, -3.8] {
        solid.block(at(x, -6.25, 5.95), Vec3::new(2.3, 1.05, 0.5), paint.pale);
    }
    solid.block(at(6.0, 6.25, 6.05), Vec3::new(2.6, 1.0, 0.6), paint.pale);
    solid.block(at(-1.0, 6.25, 5.95), Vec3::new(2.0, 1.0, 0.5), paint.pale);
    solid.block(at(-8.4, 6.3, 5.95), Vec3::new(1.8, 0.9, 0.5), RUST);
    solid.block(at(-11.0, 0.0, 8.7), Vec3::new(3.6, 3.8, 0.14), paint.dark);
    // On the front plate: a board against the waves, and the headlights.
    let front = towards(at(17.0, 0.0, 6.0), at(13.0, 0.0, 8.6));
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(2.6, 0.0, 0.3)),
        Vec3::new(0.12, 4.4, 0.35),
        paint.pale,
    );
    lamp(solid, paint, at(14.6, -3.4, 8.3), 0.6);
    lamp(solid, paint, at(14.6, -2.0, 8.3), 0.5);
    both(|side| {
        let (near, far) = (at(-17.7, side * 0.5, 7.6), at(-17.7, side * 5.4, 7.6));
        drum(solid, (near, 1.4), (far, 1.4), 10, paint.pale);
        for share in [0.3, 0.7] {
            let band = near.lerp(far, share);
            drum(
                solid,
                (band - Vec3::Y * 0.12, 1.5),
                (band + Vec3::Y * 0.12, 1.5),
                10,
                paint.hull,
            );
        }
    });
    solid.bar((at(-17.2, -5.2, 5.3), 0.75), (at(-17.2, 5.2, 5.3), 0.75), 7, LOG);
    let (middle, size) = if later {
        (at(0.5, 0.0, 8.6), Vec3::new(5.9, 5.5, 4.6))
    } else {
        (at(0.0, 0.0, 8.6), Vec3::new(5.5, 5.0, 4.9))
    };
    // The ring that the turret turns on.
    drum(
        solid,
        (middle, 4.4),
        (middle + Vec3::Z * 0.15, 4.4),
        12,
        paint.dark,
    );
    solid.turning(middle, |solid| {
        solid.ball(middle, size, 1.0, 14, paint.pale);
        // The gun, the cloth around its root and the sleeve that draws its smoke out.
        let (root, reach) = (middle + Vec3::new(4.4, 0.0, 2.4), if later { 16.0 } else { 14.2 });
        let muzzle = root + Vec3::new(reach, 0.0, 0.25);
        solid.ball(
            root + Vec3::X * 0.3,
            Vec3::new(1.5, 1.5, 1.3),
            0.0,
            8,
            paint.canvas,
        );
        gun(solid, paint, root, muzzle, 0.5);
        let sleeve = root.lerp(muzzle, if later { 0.62 } else { 0.94 });
        drum(
            solid,
            (sleeve - Vec3::X * 1.1, 0.95),
            (sleeve + Vec3::X * 1.1, 0.95),
            10,
            paint.pale,
        );
        // The searchlight beside the gun, the cupola, and the heavy machine gun of the loader.
        let light = middle + Vec3::new(4.2, -2.3, 2.8);
        drum(
            solid,
            (light, 0.85),
            (light + Vec3::X * 0.9, 0.85),
            10,
            paint.dark,
        );
        drum(
            solid,
            (light + Vec3::X * 0.9, 0.7),
            (light + Vec3::X * 1.05, 0.7),
            10,
            paint.glass,
        );
        let cupola = middle + Vec3::new(-0.8, 2.3, 3.8);
        drum(
            solid,
            (cupola, 1.45),
            (cupola + Vec3::Z * 1.1, 1.3),
            10,
            paint.hull,
        );
        let ring = middle + Vec3::new(-0.8, -2.4, 4.1);
        hatch(solid, ring, 1.3, paint.hull);
        rod(solid, ring, ring + Vec3::Z * 1.5, 0.22, paint.steel);
        solid.bar(
            (ring + Vec3::new(-1.6, 0.0, 1.3), 0.45),
            (ring + Vec3::new(0.6, 0.0, 1.8), 0.4),
            6,
            paint.steel,
        );
        solid.bar(
            (ring + Vec3::new(0.6, 0.0, 1.8), 0.24),
            (ring + Vec3::new(3.6, 0.0, 2.5), 0.2),
            6,
            paint.steel,
        );
        solid.block(
            ring + Vec3::new(-0.4, 0.9, 1.3),
            Vec3::new(0.6, 0.35, 0.45),
            paint.dark,
        );
        rod(
            solid,
            middle + Vec3::new(-3.4, 2.6, 3.0),
            middle + Vec3::new(-4.0, 2.6, 9.0),
            0.1,
            paint.steel,
        );
    });
}

/// The carrier of the infantry: a long nose like the bow of a boat, a small turret, doors behind.
/// The first one has a short gun and a missile over it, the second one a long thin gun.
pub fn bmp(solid: &mut Solid, paint: &Paint, second: bool) {
    Gear {
        span: (-15.0, 14.0, 4.0),
        wide: (3.8, 6.2),
        wheels: &[-11.2, -6.9, -2.6, 1.7, 6.0, 10.3],
        radius: 1.4,
        ends: (1.2, 1.3),
    }
    .build(solid, paint);
    let hull = [
        (-15.0, 3.6, 6.4),
        (12.5, 3.6, 6.4),
        (17.0, 6.0, 5.8),
        (4.0, 8.8, 5.4),
        (-15.0, 8.8, 5.4),
    ];
    shell(solid, &hull, paint.hull);
    // On the long front plate: the ribs over the engine, the board against the waves.
    let front = towards(at(17.0, 0.0, 6.0), at(4.0, 0.0, 8.8));
    for step in 0..5u8 {
        let place = Transform::from_xyz(4.4 + 1.5 * f32::from(step), 2.3, 0.1);
        crate_at(
            solid,
            front.mul_transform(place),
            Vec3::new(0.14, 2.3, 0.14),
            paint.dark,
        );
    }
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(1.8, 0.0, 0.1)),
        Vec3::new(1.4, 4.6, 0.1),
        paint.pale,
    );
    hatch(solid, at(1.8, 3.0, 8.8), 1.25, paint.pale);
    both(|side| {
        lamp(solid, paint, at(12.6, side * 4.6, 7.6), 0.55);
        // The doors at the back, the hatches of the roof, the holes to fire through.
        solid.block(at(-15.2, side * 2.1, 6.5), Vec3::new(0.35, 1.8, 1.9), paint.pale);
        for x in [-6.6, -11.0] {
            solid.block(at(x, side * 2.3, 8.85), Vec3::new(1.7, 1.6, 0.12), paint.pale);
        }
        for x in [-3.5, -7.5, -11.5] {
            solid.ball(
                at(x, side * 5.75, 7.2),
                Vec3::new(0.5, 0.3, 0.5),
                0.0,
                6,
                paint.dark,
            );
        }
    });
    // The ring that the turret turns on.
    drum(
        solid,
        (at(-0.7, 0.0, 8.8), 2.7),
        (at(-0.7, 0.0, 8.8) + Vec3::Z * 0.15, 2.7),
        12,
        paint.dark,
    );
    solid.turning(at(-0.7, 0.0, 8.8), |solid| {
        let wide = if second { 3.5 } else { 3.0 };
        let turret = Transform::from_xyz(-0.7, 0.0, 8.8);
        stack(
            solid,
            turret,
            &[(0.0, wide, wide), (2.3, wide - 1.1, wide - 1.1)],
            12,
            paint.pale,
        );
        hatch(solid, at(-1.4, 0.9, 11.1), 1.0, paint.hull);
        if second {
            gun(solid, paint, at(1.6, 0.0, 10.2), at(11.2, 0.0, 10.5), 0.28);
            drum(
                solid,
                (at(10.6, 0.0, 10.48), 0.42),
                (at(11.4, 0.0, 10.5), 0.42),
                7,
                paint.barrel,
            );
            rod(
                solid,
                at(-1.6, -1.2, 11.1),
                at(-1.6, -1.2, 12.3),
                0.2,
                paint.steel,
            );
            solid.bar(
                (at(-3.2, -1.2, 12.3), 0.5),
                (at(0.6, -1.2, 12.5), 0.5),
                7,
                paint.dark,
            );
            both(|side| {
                for x in [0.2, -0.6, -1.4] {
                    let foot = at(x, side * 2.9, 10.0);
                    rod(
                        solid,
                        foot,
                        foot + Vec3::new(0.7, side * 0.3, 0.6),
                        0.2,
                        paint.dark,
                    );
                }
            });
        } else {
            gun(solid, paint, at(1.4, 0.0, 10.1), at(6.4, 0.0, 10.25), 0.5);
            rod(solid, at(1.8, 0.0, 10.9), at(5.4, 0.0, 11.1), 0.15, paint.steel);
            solid.bar(
                (at(2.2, 0.0, 11.4), 0.42),
                (at(5.0, 0.0, 11.55), 0.3),
                7,
                paint.dark,
            );
            solid.block(at(2.2, 0.0, 11.4), Vec3::new(0.12, 0.9, 0.9), paint.dark);
        }
    });
    rod(solid, at(-12.5, 4.6, 8.8), at(-13.1, 4.6, 14.4), 0.1, paint.steel);
}
