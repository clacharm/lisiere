//! The machines on wheels of the Red Army.

use bevy::prelude::*;

use super::Paint;
use super::forge::{at, crate_at, drum, rod, shell, towards};
use crate::solid::Solid;

/// A pair of tyres with their rims.
fn tyres(solid: &mut Solid, paint: &Paint, (x, y): (f32, f32), radius: f32, half: f32) {
    for side in [-1.0, 1.0] {
        let hub = at(x, side * y, radius);
        solid.wheel(hub, radius, half, paint.tyre);
        solid.wheel(hub, 0.56 * radius, half + 0.14, paint.hull * 0.85);
        solid.wheel(hub, 0.2 * radius, half + 0.36, paint.dark);
    }
}

/// A mudguard over a wheel: a flat top and two slopes.
fn mudguard(solid: &mut Solid, (x, y, z): (f32, f32, f32), (long, wide): (f32, f32), color: Vec3) {
    solid.block(at(x, y, z), Vec3::new(long, wide, 0.12), color);
    for way in [-1.0, 1.0] {
        let slope = towards(at(x + way * long, y, z), at(x + way * (long + 1.2), y, z - 1.5));
        let place = slope.mul_transform(Transform::from_xyz(0.9, 0.0, 0.0));
        crate_at(solid, place, Vec3::new(0.95, wide, 0.12), color);
    }
}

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

/// The small BA-64: a hull like two pyramids joined at the waist, and an open turret for one man.
pub fn ba64(solid: &mut Solid, paint: &Paint) {
    tyres(solid, paint, (-5.4, 4.2), 2.5, 0.85);
    tyres(solid, paint, (5.4, 4.2), 2.5, 0.85);
    rod(solid, at(-5.4, -4.0, 2.5), at(-5.4, 4.0, 2.5), 0.35, paint.dark);
    rod(solid, at(5.4, -4.0, 2.5), at(5.4, 4.0, 2.5), 0.35, paint.dark);
    let low = [
        (-8.6, 4.6, 3.0),
        (-7.0, 3.4, 2.5),
        (7.0, 3.4, 2.3),
        (9.6, 5.2, 2.3),
        (9.2, 6.2, 2.7),
        (-9.0, 6.4, 3.9),
    ];
    shell(solid, &low, paint.hull * 0.94);
    let high = [
        (-9.0, 6.4, 3.9),
        (9.2, 6.2, 2.7),
        (4.6, 8.8, 2.3),
        (-5.6, 8.8, 2.5),
    ];
    shell(solid, &high, paint.hull);
    for side in [-1.0, 1.0] {
        mudguard(solid, (5.4, side * 4.2, 5.7), (2.0, 1.0), paint.hull);
        mudguard(solid, (-5.4, side * 4.2, 5.7), (2.0, 1.0), paint.hull);
        solid.block(at(0.0, side * 4.0, 4.3), Vec3::new(2.4, 0.7, 0.1), paint.hull);
    }
    // The flap of the driver, the headlight, the spare wheel.
    let front = towards(at(9.2, 0.0, 6.2), at(4.6, 0.0, 8.8));
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(3.0, 0.0, 0.1)),
        Vec3::new(1.2, 1.5, 0.14),
        paint.pale,
    );
    crate_at(
        solid,
        front.mul_transform(Transform::from_xyz(3.0, 0.0, 0.2)),
        Vec3::new(0.2, 1.0, 0.1),
        paint.dark,
    );
    lamp(solid, paint, at(7.6, 3.3, 6.7), 0.6);
    drum(
        solid,
        (at(-8.6, 0.0, 7.2), 2.0),
        (at(-9.5, 0.0, 6.7), 2.0),
        12,
        paint.tyre,
    );
    drum(
        solid,
        (at(-9.5, 0.0, 6.7), 1.0),
        (at(-9.7, 0.0, 6.6), 1.0),
        8,
        paint.hull * 0.85,
    );
    // The ring that the turret turns on.
    drum(
        solid,
        (at(-0.2, 0.0, 8.8), 2.4),
        (at(-0.2, 0.0, 8.8) + Vec3::Z * 0.15, 2.4),
        12,
        paint.dark,
    );
    solid.turning(at(-0.2, 0.0, 8.8), |solid| {
        // The turret, open on top, its machine gun and the head of the gunner.
        let turret = Transform::from_xyz(-0.2, 0.0, 8.8);
        super::forge::stack(solid, turret, &[(0.0, 2.8, 2.6), (2.1, 2.0, 1.9)], 8, paint.pale);
        drum(
            solid,
            (at(-0.2, 0.0, 10.9), 1.6),
            (at(-0.2, 0.0, 10.98), 1.6),
            8,
            paint.dark * 0.6,
        );
        solid.ball(at(-0.5, 0.0, 11.5), Vec3::splat(0.95), 0.0, 8, paint.skin);
        solid.ball(
            at(-0.6, 0.0, 11.7),
            Vec3::new(1.1, 1.1, 1.0),
            1.0,
            8,
            paint.crew * 0.7,
        );
        solid.bar(
            (at(0.6, 0.0, 10.7), 0.4),
            (at(2.6, 0.0, 11.1), 0.34),
            6,
            paint.steel,
        );
        solid.bar(
            (at(2.6, 0.0, 11.1), 0.26),
            (at(5.4, 0.0, 11.7), 0.22),
            6,
            paint.steel,
        );
        solid.bar(
            (at(5.4, 0.0, 11.7), 0.22),
            (at(6.0, 0.0, 11.83), 0.42),
            6,
            paint.steel,
        );
        drum(
            solid,
            (at(1.6, 0.0, 11.25), 0.9),
            (at(1.5, 0.0, 11.55), 0.9),
            8,
            paint.steel,
        );
    });
}

/// The truck with three tons: a square cab of wood, a long bonnet, a cover on hoops.
pub fn truck(solid: &mut Solid, paint: &Paint) {
    let wood = paint.hull.lerp(super::WOOD, 0.25);
    tyres(solid, paint, (9.2, 3.8), 2.8, 0.75);
    tyres(solid, paint, (-8.4, 3.4), 2.8, 1.0);
    solid.block(at(-0.5, 0.0, 3.9), Vec3::new(14.3, 1.7, 0.45), paint.dark);
    // The bed, its boards and its cover.
    solid.block(at(-6.3, 0.0, 4.7), Vec3::new(8.7, 4.9, 0.3), wood);
    for side in [-1.0, 1.0] {
        solid.block(at(-6.3, side * 4.8, 6.0), Vec3::new(8.7, 0.14, 1.05), wood);
        for x in [-13.0, -8.6, -4.0, 0.4] {
            solid.block(at(x, side * 4.98, 6.0), Vec3::new(0.22, 0.1, 1.15), paint.dark);
        }
    }
    solid.block(at(2.3, 0.0, 6.0), Vec3::new(0.14, 4.9, 1.05), wood);
    solid.block(at(-14.9, 0.0, 6.0), Vec3::new(0.14, 4.9, 1.05), wood);
    let cover = |grow: f32| {
        [
            (-14.2, 6.9, 4.55 + grow),
            (1.6, 6.9, 4.55 + grow),
            (1.6, 12.4 + grow, 4.4 + grow),
            (0.4, 13.5 + grow, 3.3 + grow),
            (-13.0, 13.5 + grow, 3.3 + grow),
            (-14.2, 12.4 + grow, 4.4 + grow),
        ]
    };
    shell(solid, &cover(0.0), paint.canvas);
    for x in [-10.6, -6.3, -2.0] {
        let hoop = cover(0.1).map(|(along, z, half)| (x + (along + 6.3).signum() * 0.25, z, half));
        shell(solid, &hoop, paint.canvas * 0.86);
    }
    solid.block(
        at(-14.22, 0.0, 9.9),
        Vec3::new(0.06, 3.3, 2.6),
        paint.canvas * 0.55,
    );
    // The cab and its windows.
    let cab = [
        (3.0, 4.6, 4.2),
        (8.0, 4.6, 4.2),
        (8.0, 9.4, 4.2),
        (7.3, 12.3, 3.9),
        (3.0, 12.3, 3.9),
    ];
    shell(solid, &cab, paint.hull);
    solid.block(at(5.3, 0.0, 12.4), Vec3::new(2.6, 4.1, 0.15), paint.dark);
    let screen = towards(at(8.0, 0.0, 9.6), at(7.3, 0.0, 12.2));
    crate_at(
        solid,
        screen.mul_transform(Transform::from_xyz(1.3, 0.0, 0.05)),
        Vec3::new(1.0, 3.3, 0.08),
        paint.glass,
    );
    for side in [-1.0, 1.0] {
        solid.block(at(5.4, side * 4.1, 10.7), Vec3::new(1.5, 0.1, 0.95), paint.glass);
        mudguard(solid, (9.4, side * 3.8, 6.0), (2.2, 1.0), paint.hull);
        solid.block(at(5.0, side * 4.3, 4.2), Vec3::new(2.0, 0.55, 0.1), paint.dark);
        rod(
            solid,
            at(13.2, side * 2.2, 6.6),
            at(13.2, side * 3.2, 7.3),
            0.15,
            paint.dark,
        );
        lamp(solid, paint, at(13.3, side * 3.2, 7.4), 0.7);
    }
    // The bonnet, narrower, and its radiator.
    let bonnet = [
        (8.0, 5.0, 2.7),
        (14.2, 5.0, 2.3),
        (14.3, 8.5, 2.0),
        (8.0, 9.2, 2.6),
    ];
    shell(solid, &bonnet, paint.hull);
    solid.block(at(14.4, 0.0, 6.8), Vec3::new(0.14, 1.9, 1.6), paint.dark);
    rod(solid, at(8.2, 0.0, 9.2), at(14.2, 0.0, 8.55), 0.14, paint.dark);
    solid.block(at(15.0, 0.0, 4.3), Vec3::new(0.2, 4.3, 0.32), paint.dark);
    solid.block(at(14.0, 0.0, 4.1), Vec3::new(1.0, 1.6, 0.2), paint.dark);
}
