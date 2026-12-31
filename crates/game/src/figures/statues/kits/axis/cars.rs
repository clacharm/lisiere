//! Armoured cars, and the German half-track.

use bevy::prelude::*;

use super::build::{Gear, aerial, barrel, hatch, lamp, prism, race, slab, stack, strip, tyres};
use super::{BEECH, GUNMETAL, LEATHER, arms, hats};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::solid::Solid;

/// How much narrower a hull is towards a pointed end: 1 before `from`, `least` at `to`.
fn taper(x: f32, (from, to): (f32, f32), least: f32) -> f32 {
    let share = ((x - from) / (to - from)).clamp(0.0, 1.0);
    1.0 - (1.0 - least) * share
}

/// A mudguard over a wheel at `x`: a flat top between two slopes.
fn mudguard(solid: &mut Solid, (x, top): (f32, f32), reach: f32, sides: (f32, f32), color: Vec3) {
    let line = [
        (x - reach, top - 1.6),
        (x - 0.6 * reach, top - 0.3),
        (x - 0.25 * reach, top),
        (x + 0.25 * reach, top),
        (x + 0.6 * reach, top - 0.3),
        (x + reach, top - 1.6),
    ];
    strip(solid, &line, 0.22, sides, color);
}

/// The German half-track: an open body of leaning plates, a long nose, wheels that overlap.
pub fn sdkfz251(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let gear = Gear {
        ends: (-12.5, 2.5),
        top: 4.2,
        band: (3.3, 5.2),
        wheels: (6, 1.5),
        rollers: 0,
        lapped: true,
    };
    gear.build(solid, palette);
    tyres(solid, paint, (9.6, 4.5), 2.4, 0.65);
    solid.block(Vec3::new(-0.8, 0.0, 3.0), Vec3::new(11.0, 3.3, 1.3), paint * 0.6);
    let narrow = |x: f32| taper(x, (4.6, 14.0), 0.52);
    // Below the edge the plates lean out, above it they lean in.
    let low = [(-13.4, 6.6), (-12.2, 4.3), (10.6, 4.3), (13.8, 5.4), (13.4, 6.6)];
    prism(
        solid,
        &low,
        |x, z| narrow(x) * (3.7 + 0.52 * (z - 4.3)),
        paint * 0.94,
    );
    let wide = |x: f32, z: f32| narrow(x) * (4.9 - 0.31 * (z - 6.6));
    let nose = [(0.6, 6.6), (13.4, 6.6), (13.7, 6.9), (6.0, 8.7), (0.6, 8.7)];
    prism(solid, &nose, wide, paint);
    let cab = [(0.6, 8.6), (6.2, 8.6), (4.4, 9.8), (0.6, 9.8)];
    prism(solid, &cab, wide, paint);
    open_body(solid, paint);
    for way in [-1.0, 1.0] {
        mudguard(solid, (9.6, 5.6), 3.2, (way * 3.2, way * 5.3), paint * 0.9);
        lamp(solid, Vec3::new(11.2, way * 3.9, 6.1), 0.45, paint);
        solid.block(
            Vec3::new(5.05, way * 2.0, 9.25),
            Vec3::new(0.3, 1.0, 0.28),
            paint * 0.5,
        );
        // The lockers along the body, over the tracks.
        solid.block(
            Vec3::new(-5.6, way * 4.62, 5.5),
            Vec3::new(5.4, 0.12, 0.75),
            paint * 0.86,
        );
        for seat in [-9.6, -6.4, -3.2] {
            rider(solid, Vec3::new(seat, way * 2.3, 9.8), palette);
        }
    }
    let pick = Vec3::new(8.0, 3.0, 8.25);
    solid.bar(
        (pick - Vec3::new(1.8, 0.0, -0.42), 0.15),
        (pick + Vec3::new(1.8, 0.0, -0.42), 0.15),
        4,
        BEECH,
    );
    solid.turning(Vec3::new(2.6, 0.0, 9.8), |solid| {
        // The machine gun behind its small shield.
        let shield = [(2.5, 9.8), (2.8, 9.8), (3.3, 11.6), (3.0, 11.6)];
        slab(solid, &shield, (-1.5, 1.5), paint * 0.9);
        let place = Transform::from_xyz(0.6, 0.0, 10.7)
            .with_rotation(Quat::from_rotation_y(-0.14))
            .with_scale(Vec3::splat(0.62));
        solid.within(place, |solid| arms::drum_gun(solid, 10.6, false));
    });
    aerial(solid, Vec3::new(1.4, -3.9, 9.8), Vec3::new(0.2, -3.9, 16.4));
}

/// The walls, the floor and the benches of the open body of the half-track.
fn open_body(solid: &mut Solid, paint: Vec3) {
    let corner = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for way in [-1.0, 1.0] {
        let wall = |thick: f32| {
            [
                corner(-13.4, way * (4.9 - thick), 6.6),
                corner(1.0, way * (4.9 - thick), 6.6),
                corner(1.0, way * (3.9 - thick), 9.8),
                corner(-12.6, way * (3.9 - thick), 9.8),
            ]
        };
        solid.between(&wall(0.0), &wall(0.4), paint);
        solid.block(
            corner(-6.2, way * 3.0, 7.5),
            Vec3::new(5.8, 0.7, 0.35),
            LEATHER * 1.6,
        );
    }
    let rear = |thick: f32| {
        [
            corner(-13.4 + thick, -4.9, 6.6),
            corner(-13.4 + thick, 4.9, 6.6),
            corner(-12.6 + thick, 3.9, 9.8),
            corner(-12.6 + thick, -3.9, 9.8),
        ]
    };
    solid.between(&rear(0.0), &rear(0.4), paint * 0.97);
    solid.block(corner(-13.2, 0.0, 8.1), Vec3::new(0.12, 0.06, 1.5), paint * 0.6);
    solid.block(corner(-6.2, 0.0, 6.9), Vec3::new(7.0, 4.5, 0.2), paint * 0.5);
}

/// A man seated in an open vehicle: his shoulders, his head and his helmet.
fn rider(solid: &mut Solid, at: Vec3, palette: &Palette) {
    let place = Transform::from_translation(at).with_scale(Vec3::splat(0.52));
    solid.within(place, |solid| {
        solid.ball(Vec3::Z * -3.2, Vec3::new(1.7, 2.5, 1.8), 0.0, 8, palette.cloth);
        solid.ball(Vec3::ZERO, Vec3::new(1.4, 1.25, 1.6), 0.0, 8, palette.skin);
        hats::stahlhelm(solid, Vec3::ZERO, Tone::Crew.color(palette));
    });
}

/// The German light armoured car: a hull of leaning plates, widest at its waist, and a low open
/// turret under a wire screen.
pub fn sdkfz222(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    for x in [-6.8, 6.8] {
        tyres(solid, paint, (x, 4.7), 2.7, 0.75);
    }
    let narrow = |x: f32| taper(x, (6.0, 12.2), 0.5) * taper(x, (-7.0, -11.8), 0.72);
    let low = [
        (-11.7, 6.4),
        (-10.8, 4.4),
        (-8.6, 3.4),
        (9.0, 3.4),
        (12.1, 5.6),
        (11.6, 6.4),
    ];
    prism(
        solid,
        &low,
        |x, z| narrow(x) * (2.9 + 0.36 * (z - 3.4)),
        paint * 0.94,
    );
    let high = [(-11.7, 6.4), (11.6, 6.4), (7.0, 9.4), (-7.6, 9.4)];
    prism(solid, &high, |x, z| narrow(x) * (4.0 - 0.33 * (z - 6.4)), paint);
    for way in [-1.0, 1.0] {
        for x in [-6.8, 6.8] {
            mudguard(solid, (x, 6.2), 3.4, (way * 3.4, way * 5.6), paint * 0.9);
        }
        lamp(solid, Vec3::new(9.4, way * 4.4, 6.9), 0.5, paint);
        solid.block(
            Vec3::new(8.1, way * 1.3, 8.75),
            Vec3::new(0.25, 0.75, 0.25),
            paint * 0.5,
        );
        let grille = [(-8.2, 9.2), (-11.0, 7.0), (-10.9, 6.86), (-8.1, 9.06)];
        slab(solid, &grille, (way * 0.3, way * 2.0), paint * 0.55);
    }
    let shovel = Vec3::new(0.5, 3.75, 7.6);
    solid.bar(
        (shovel - Vec3::X * 2.4, 0.15),
        (shovel + Vec3::X * 1.4, 0.15),
        4,
        BEECH,
    );
    solid.block(shovel + Vec3::X * 1.9, Vec3::new(0.5, 0.1, 0.4), GUNMETAL);
    let pivot = Vec3::new(-0.2, 0.0, 9.4);
    race(solid, pivot, 3.0, paint);
    solid.turning(pivot, |solid| {
        // Ten plates around the turret, and the two leaves of its screen.
        let ring = |z: f32, radius: f32| (Vec3::new(-0.2, 0.0, z), Vec3::X * radius, Vec3::Y * radius);
        solid.tube(&[ring(9.4, 3.3), ring(11.5, 2.7)], 10, paint * 1.06);
        solid.gable(Vec3::new(-0.2, 0.0, 11.5), Vec2::new(2.2, 2.3), 1.0, paint * 0.5);
        let muzzle = barrel(solid, Vec3::new(1.6, 0.4, 10.7), (6.4, 0.8), 0.28, GUNMETAL * 1.2);
        solid.bar(
            (muzzle, 0.42),
            (muzzle + Vec3::new(0.5, 0.0, 0.06), 0.36),
            6,
            GUNMETAL,
        );
        barrel(solid, Vec3::new(1.6, -0.8, 10.6), (4.0, 0.5), 0.17, GUNMETAL);
    });
    aerial(solid, Vec3::new(-6.0, 2.6, 9.4), Vec3::new(-7.4, 2.6, 15.6));
}

/// The Italian armoured car: a long riveted hull, round mudguards, a spare wheel in each side, the
/// turret of a light tank.
pub fn ab41(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    for x in [-7.4, 7.4] {
        tyres(solid, paint, (x, 4.8), 2.8, 0.8);
    }
    solid.block(Vec3::new(0.0, 0.0, 5.0), Vec3::new(11.6, 3.5, 1.3), paint * 0.7);
    let narrow = |x: f32| taper(x, (7.5, 12.4), 0.62) * taper(x, (-8.0, -12.4), 0.7);
    let body = [(-12.4, 6.2), (12.3, 6.2), (9.0, 9.8), (-8.0, 9.8), (-12.4, 7.8)];
    prism(solid, &body, |x, z| narrow(x) * (4.4 - 0.28 * (z - 6.2)), paint);
    for way in [-1.0, 1.0] {
        for x in [-7.4, 7.4] {
            mudguard(solid, (x, 6.4), 3.6, (way * 3.4, way * 5.8), paint * 0.9);
        }
        // The spare wheels turn freely, to help over a bank.
        let spare = Vec3::new(-0.2, way * 4.3, 5.6);
        solid.wheel(spare, 2.0, 0.6, Tone::Tyre.color(palette));
        solid.wheel(spare, 1.1, 0.72, paint * 0.82);
        lamp(solid, Vec3::new(10.4, way * 3.6, 7.6), 0.5, paint);
        let louvres = [(-8.6, 9.7), (-12.0, 8.1), (-11.9, 7.95), (-8.5, 9.55)];
        slab(solid, &louvres, (way * 0.3, way * 2.2), paint * 0.55);
    }
    solid.block(Vec3::new(10.6, 1.6, 8.6), Vec3::new(0.25, 0.9, 0.3), paint * 0.5);
    let pivot = Vec3::new(2.1, 0.0, 9.8);
    race(solid, pivot, 2.4, paint);
    solid.turning(pivot, |solid| {
        let plan = [
            (5.4, 1.5),
            (3.6, 2.8),
            (0.4, 2.8),
            (-1.2, 1.6),
            (-1.2, -1.6),
            (0.4, -2.8),
            (3.6, -2.8),
            (5.4, -1.5),
        ];
        stack(solid, &plan, (9.8, 12.7), (0.86, 0.0), paint * 1.06);
        solid.block(Vec3::new(5.3, 0.0, 11.2), Vec3::new(0.35, 1.2, 0.8), paint * 0.88);
        let muzzle = barrel(solid, Vec3::new(5.5, 0.4, 11.3), (5.4, 0.1), 0.28, GUNMETAL * 1.2);
        solid.bar((muzzle, 0.4), (muzzle + Vec3::X * 0.5, 0.34), 6, GUNMETAL);
        barrel(solid, Vec3::new(5.5, -0.7, 11.2), (1.6, 0.0), 0.15, GUNMETAL);
        hatch(solid, Vec3::new(1.8, 0.0, 12.7), (1.5, 1.6), paint * 0.86);
    });
    // A machine gun looks behind.
    let rear = Vec3::new(-10.4, -1.6, 8.9);
    solid.bar((rear, 0.3), (rear - Vec3::new(1.9, 0.0, 0.1), 0.15), 5, GUNMETAL);
    aerial(solid, Vec3::new(-5.0, 3.2, 9.8), Vec3::new(-6.4, 3.2, 16.0));
}
