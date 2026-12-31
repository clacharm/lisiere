//! The guns, the mortar and the machine guns on a mount.

use bevy::prelude::*;

use super::forge::{at, crate_at, drum, rod, towards};
use super::{Paint, WOOD};
use crate::solid::Solid;

const OLIVE: Vec3 = Vec3::new(0.33, 0.36, 0.23);
const BELT: Vec3 = Vec3::new(0.66, 0.6, 0.42);

/// The two wheels of a carriage and their axle. Wheels of steel have no tyre.
fn carriage(solid: &mut Solid, paint: &Paint, (x, y): (f32, f32), radius: f32, tyre: bool) {
    rod(solid, at(x, -y, radius), at(x, y, radius), 0.32, paint.dark);
    for side in [-1.0, 1.0] {
        let hub = at(x, side * y, radius);
        let (rim, half) = if tyre {
            (paint.tyre, 0.6)
        } else {
            (paint.dark, 0.28)
        };
        solid.wheel(hub, radius, half, rim);
        solid.wheel(hub, 0.72 * radius, half + 0.08, paint.hull * 0.9);
        solid.wheel(hub, 0.24 * radius, half + 0.3, paint.dark);
    }
}

/// The two legs of a split trail, from the axle back to their spades.
fn trail(solid: &mut Solid, paint: &Paint, from: Vec3, to: Vec3) {
    for side in [-1.0, 1.0] {
        let way = Vec3::new(1.0, side, 1.0);
        solid.bar((from * way, 0.5), (to * way, 0.42), 7, paint.dark);
        solid.block(
            to * way + Vec3::new(-0.3, 0.0, 0.3),
            Vec3::new(0.14, 0.85, 0.8),
            paint.dark,
        );
    }
}

/// A shield that leans back: from its foot to its top, and how wide.
fn shield(solid: &mut Solid, foot: Vec3, top: Vec3, half: f32, color: Vec3) {
    let tall = (top - foot).length() / 2.0;
    let place = towards(foot, top).mul_transform(Transform::from_xyz(tall, 0.0, 0.0));
    crate_at(solid, place, Vec3::new(tall, half, 0.14), color);
}

/// The antitank gun of 45 mm: small, a thin barrel, wheels with spokes and tyres.
pub fn antitank(solid: &mut Solid, paint: &Paint) {
    carriage(solid, paint, (-0.8, 4.1), 2.5, true);
    trail(solid, paint, at(-1.0, 0.8, 2.8), at(-10.8, 2.0, 0.5));
    shield(solid, at(1.9, 0.0, 2.6), at(1.1, 0.0, 8.4), 4.3, paint.hull);
    shield(solid, at(1.1, 0.0, 8.4), at(0.3, 0.0, 9.3), 3.3, paint.hull);
    solid.block(at(0.6, 0.0, 5.75), Vec3::new(2.4, 0.5, 0.4), paint.hull * 0.9);
    solid.block(at(-2.2, 0.0, 6.15), Vec3::new(0.9, 0.65, 0.65), paint.steel);
    solid.bar(
        (at(-1.4, 0.0, 6.2), 0.62),
        (at(4.0, 0.0, 6.43), 0.55),
        8,
        paint.barrel,
    );
    solid.bar(
        (at(4.0, 0.0, 6.43), 0.46),
        (at(12.4, 0.0, 6.8), 0.4),
        8,
        paint.barrel,
    );
    // The sight, on the left.
    solid.block(at(-0.6, 1.1, 7.1), Vec3::new(0.35, 0.3, 0.6), paint.steel);
}

/// The field gun of 76 mm: a long barrel raised, a muzzle brake like a box, a wide shield.
pub fn field(solid: &mut Solid, paint: &Paint) {
    carriage(solid, paint, (-0.8, 4.3), 3.0, true);
    trail(solid, paint, at(-1.0, 0.9, 3.2), at(-11.0, 2.0, 0.5));
    shield(solid, at(2.1, 0.0, 2.9), at(1.2, 0.0, 9.6), 4.9, paint.hull);
    shield(solid, at(1.2, 0.0, 9.6), at(0.3, 0.0, 10.5), 3.6, paint.hull);
    let barrel = towards(at(-2.6, 0.0, 5.8), at(8.9, 0.0, 10.2));
    solid.within(barrel, |solid| {
        solid.block(Vec3::new(0.2, 0.0, 0.0), Vec3::new(1.0, 0.8, 0.8), paint.steel);
        // The cradle under the barrel, and the two cylinders that take the recoil.
        solid.block(
            Vec3::new(3.6, 0.0, -0.75),
            Vec3::new(2.8, 0.6, 0.35),
            paint.hull * 0.9,
        );
        solid.bar(
            (Vec3::new(1.2, 0.0, 0.85), 0.5),
            (Vec3::new(5.4, 0.0, 0.85), 0.5),
            7,
            paint.hull,
        );
        solid.bar(
            (Vec3::new(1.0, 0.0, 0.0), 0.8),
            (Vec3::new(6.0, 0.0, 0.0), 0.7),
            8,
            paint.barrel,
        );
        solid.bar(
            (Vec3::new(6.0, 0.0, 0.0), 0.6),
            (Vec3::new(13.4, 0.0, 0.0), 0.5),
            8,
            paint.barrel,
        );
        solid.block(Vec3::new(14.2, 0.0, 0.0), Vec3::new(0.9, 0.95, 0.7), paint.barrel);
        for x in [13.9, 14.6] {
            solid.block(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(0.16, 1.0, 0.45),
                paint.dark * 0.6,
            );
        }
    });
    solid.block(at(-0.4, 1.3, 7.6), Vec3::new(0.35, 0.3, 0.7), paint.steel);
}

/// The mortar of 82 mm: a round plate on the ground, a tube on two legs.
pub fn mortar(solid: &mut Solid, paint: &Paint) {
    drum(
        solid,
        (at(-2.9, 0.0, 0.1), 2.7),
        (at(-2.7, 0.0, 0.75), 2.3),
        12,
        paint.dark,
    );
    solid.ball(at(-2.8, 0.0, 1.1), Vec3::splat(0.9), 0.0, 7, paint.steel);
    let (foot, mouth) = (at(-2.8, 0.0, 1.2), at(3.8, 0.0, 10.8));
    drum(solid, (foot, 0.85), (mouth, 0.85), 10, paint.hull);
    let lip = (mouth - foot).normalize() * 0.5;
    drum(solid, (mouth - lip, 1.0), (mouth, 1.0), 10, paint.hull * 0.85);
    drum(
        solid,
        (mouth, 0.62),
        (mouth + lip * 0.1, 0.62),
        8,
        paint.dark * 0.4,
    );
    // The collar, the two legs and the screw that turns the tube.
    let collar = foot.lerp(mouth, 0.72);
    solid.block(collar, Vec3::new(0.7, 1.05, 0.5), paint.steel);
    for side in [-1.0, 1.0] {
        let (top, toe) = (collar + Vec3::Y * side * 0.9, at(5.2, side * 2.9, 0.2));
        rod(solid, top, toe, 0.26, paint.steel);
        drum(solid, (toe, 0.6), (toe + Vec3::Z * 0.15, 0.6), 6, paint.steel);
    }
    let brace = collar.lerp(at(5.2, 0.0, 0.2), 0.45);
    rod(
        solid,
        brace - Vec3::Y * 1.7,
        brace + Vec3::Y * 1.7,
        0.18,
        paint.steel,
    );
    rod(solid, brace, foot.lerp(mouth, 0.42), 0.18, paint.steel);
    solid.block(
        collar + Vec3::new(-0.2, 1.4, 0.7),
        Vec3::new(0.3, 0.3, 0.55),
        paint.dark,
    );
    // Bombs ready on their box.
    solid.block(at(1.2, -3.6, 0.6), Vec3::new(1.7, 1.0, 0.6), WOOD);
    for x in [0.4, 2.0] {
        solid.bar((at(x, -3.6, 1.5), 0.55), (at(x, -3.6, 2.6), 0.2), 6, OLIVE);
    }
}

/// The Maxim: a fat jacket full of water, a small shield, two wheels of steel and a trail to pull it.
pub fn maxim(solid: &mut Solid, paint: &Paint) {
    carriage(solid, paint, (0.2, 3.3), 2.3, false);
    solid.block(at(0.2, 0.0, 3.0), Vec3::new(1.5, 1.2, 0.75), paint.hull * 0.9);
    for side in [-1.0, 1.0] {
        rod(
            solid,
            at(-0.6, side * 1.3, 2.6),
            at(-7.4, side * 1.3, 0.5),
            0.3,
            paint.dark,
        );
        rod(
            solid,
            at(-3.0, side * 0.45, 4.1),
            at(-3.0, side * 0.45, 5.1),
            0.26,
            WOOD,
        );
    }
    rod(solid, at(-7.4, -1.3, 0.5), at(-7.4, 1.3, 0.5), 0.34, paint.dark);
    solid.block(at(1.7, 0.0, 5.2), Vec3::new(0.14, 2.9, 2.5), paint.hull);
    // The gun: its box, its jacket, its muzzle.
    solid.block(at(-0.8, 0.0, 4.75), Vec3::new(2.0, 0.6, 0.9), paint.steel);
    drum(
        solid,
        (at(1.2, 0.0, 4.8), 1.05),
        (at(7.4, 0.0, 4.8), 1.05),
        10,
        paint.pale,
    );
    for x in [2.2, 7.0] {
        drum(
            solid,
            (at(x, 0.0, 4.8), 1.14),
            (at(x + 0.3, 0.0, 4.8), 1.14),
            10,
            paint.hull * 0.85,
        );
    }
    solid.ball(at(6.2, 0.0, 5.8), Vec3::splat(0.35), 0.0, 6, paint.steel);
    solid.bar(
        (at(7.4, 0.0, 4.8), 0.42),
        (at(8.4, 0.0, 4.8), 0.5),
        7,
        paint.steel,
    );
    // The belt and its box, on the right.
    solid.block(at(-0.6, -2.0, 0.8), Vec3::new(1.2, 0.5, 0.8), OLIVE);
    rod(solid, at(-0.6, -2.0, 1.6), at(-0.2, -0.7, 4.8), 0.26, BELT);
}

/// The automatic grenade launcher: a short barrel with fins, a round drum on its right, a low
/// tripod.
pub fn grenades(solid: &mut Solid, paint: &Paint) {
    let top = at(0.4, 0.0, 3.9);
    for foot in [at(5.4, 0.0, 0.2), at(-4.2, 2.4, 0.2), at(-4.2, -2.4, 0.2)] {
        rod(solid, top, foot, 0.3, paint.steel);
        drum(solid, (foot, 0.55), (foot + Vec3::Z * 0.15, 0.55), 6, paint.steel);
    }
    solid.block(top + Vec3::Z * 0.3, Vec3::new(1.2, 0.7, 0.4), paint.hull * 0.9);
    let gun = towards(at(-2.2, 0.0, 5.1), at(6.0, 0.0, 6.6));
    solid.within(gun, |solid| {
        solid.block(Vec3::new(2.0, 0.0, 0.0), Vec3::new(2.1, 0.75, 0.8), paint.steel);
        solid.bar(
            (Vec3::new(4.0, 0.0, 0.1), 0.6),
            (Vec3::new(7.4, 0.0, 0.1), 0.55),
            8,
            paint.steel,
        );
        for x in [4.6, 5.2, 5.8, 6.4] {
            let fin = Vec3::new(x, 0.0, 0.1);
            drum(
                solid,
                (fin, 0.85),
                (fin + Vec3::X * 0.2, 0.85),
                8,
                paint.steel * 1.25,
            );
        }
        // The drum of grenades, the handles and the sight.
        drum(
            solid,
            (Vec3::new(2.2, -0.7, -0.3), 1.8),
            (Vec3::new(2.2, -1.9, -0.3), 1.8),
            12,
            paint.hull,
        );
        drum(
            solid,
            (Vec3::new(2.2, -1.9, -0.3), 0.7),
            (Vec3::new(2.2, -2.05, -0.3), 0.7),
            8,
            paint.dark,
        );
        for side in [-0.5, 0.5] {
            rod(
                solid,
                Vec3::new(-0.1, side, 0.2),
                Vec3::new(-0.9, side, 0.2),
                0.2,
                paint.steel,
            );
            rod(
                solid,
                Vec3::new(-0.9, side, -0.4),
                Vec3::new(-0.9, side, 0.7),
                0.26,
                paint.dark,
            );
        }
        solid.block(Vec3::new(1.2, 0.95, 1.3), Vec3::new(0.5, 0.3, 0.6), paint.dark);
    });
}

/// The heavy machine gun of 12.7 mm, on its tall tripod to fire at aircraft: a barrel with fins, a
/// flat muzzle brake, a box of cartridges on the left.
pub fn dshk(solid: &mut Solid, paint: &Paint) {
    let top = at(0.0, 0.0, 9.0);
    for foot in [at(5.0, 0.0, 0.3), at(-3.8, 2.4, 0.3), at(-3.8, -2.4, 0.3)] {
        rod(solid, top, foot, 0.32, paint.steel);
        drum(
            solid,
            (foot - Vec3::Z * 0.1, 0.6),
            (foot + Vec3::Z * 0.1, 0.6),
            6,
            paint.steel,
        );
    }
    rod(solid, top, at(0.2, 0.0, 4.6), 0.3, paint.steel);
    solid.block(at(-0.2, 0.0, 9.3), Vec3::new(1.3, 0.55, 0.45), paint.hull);
    let gun = towards(at(-2.6, 0.0, 9.6), at(9.0, 0.0, 13.7));
    solid.within(gun, |solid| {
        solid.block(Vec3::new(2.3, 0.0, 0.0), Vec3::new(2.4, 0.6, 0.75), paint.steel);
        solid.bar(
            (Vec3::new(4.6, 0.0, 0.1), 0.42),
            (Vec3::new(11.6, 0.0, 0.1), 0.36),
            7,
            paint.steel,
        );
        for step in 0..6u8 {
            let fin = Vec3::new(5.2 + 0.65 * f32::from(step), 0.0, 0.1);
            drum(
                solid,
                (fin, 0.68),
                (fin + Vec3::X * 0.25, 0.68),
                8,
                paint.steel * 1.25,
            );
        }
        solid.block(Vec3::new(12.0, 0.0, 0.1), Vec3::new(0.5, 1.0, 0.5), paint.steel);
        solid.block(Vec3::new(2.0, 1.3, -0.1), Vec3::new(1.1, 0.55, 0.9), paint.hull);
        rod(
            solid,
            Vec3::new(2.0, 0.7, 0.7),
            Vec3::new(2.4, 0.1, 0.8),
            0.22,
            BELT,
        );
        for side in [-0.5, 0.5] {
            rod(
                solid,
                Vec3::new(-0.1, side, 0.0),
                Vec3::new(-1.0, side, 0.0),
                0.2,
                paint.steel,
            );
            rod(
                solid,
                Vec3::new(-1.0, side, -0.5),
                Vec3::new(-1.0, side, 0.5),
                0.26,
                WOOD,
            );
        }
        // The ring to aim at aircraft.
        rod(
            solid,
            Vec3::new(3.4, 0.0, 0.7),
            Vec3::new(3.4, 0.0, 1.4),
            0.14,
            paint.steel,
        );
        drum(
            solid,
            (Vec3::new(3.4, 0.0, 2.2), 0.85),
            (Vec3::new(3.5, 0.0, 2.2), 0.85),
            10,
            paint.steel * 1.25,
        );
    });
}
