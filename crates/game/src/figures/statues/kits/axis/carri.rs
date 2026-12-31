//! The Italian tanks: riveted plates, small wheels in pairs under leaf springs.

use bevy::prelude::*;

use super::build::{Gear, aerial, barrel, hatch, lamp, prism, race, rivets, slab, stack, strip};
use super::{GUNMETAL, RUST};
use crate::figures::men::Palette;
use crate::solid::Solid;

const MEDIUM: Gear = Gear {
    ends: (-12.5, 12.0),
    top: 4.8,
    band: (4.0, 6.4),
    wheels: (8, 0.8),
    rollers: 3,
    lapped: false,
};

/// The hull that the medium tank and the assault gun share, up to the mudguards, with the engine
/// behind.
fn medium_hull(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    MEDIUM.build(solid, palette);
    let tub = [
        (-12.3, 1.3),
        (10.2, 1.3),
        (12.4, 4.2),
        (11.8, 6.2),
        (9.4, 6.6),
        (-12.5, 6.6),
    ];
    prism(solid, &tub, |_, _| 4.0, paint * 0.92);
    let engine = [(-12.5, 6.6), (-4.0, 6.6), (-4.0, 9.2), (-10.6, 8.4), (-12.7, 7.0)];
    prism(solid, &engine, |_, _| 5.4, paint * 0.96);
    let guard = [(-13.2, 4.4), (-12.4, 5.3), (10.8, 5.3), (12.0, 4.2)];
    for way in [-1.0, 1.0] {
        strip(solid, &guard, 0.22, (way * 4.0, way * 6.6), paint * 0.9);
        // The beam of the springs, and a silencer on the mudguard.
        solid.block(
            Vec3::new(-0.2, way * 6.6, 2.5),
            Vec3::new(7.6, 0.2, 0.3),
            paint * 0.6,
        );
        let silencer = Vec3::new(-10.4, way * 6.0, 6.0);
        solid.bar(
            (silencer - Vec3::X * 1.3, 0.6),
            (silencer + Vec3::X * 1.3, 0.6),
            7,
            RUST,
        );
        let grille = [(-4.8, 9.14), (-10.0, 8.5), (-10.0, 8.36), (-4.8, 9.0)];
        slab(solid, &grille, (way * 0.6, way * 4.6), paint * 0.55);
        lamp(solid, Vec3::new(10.0, way * 4.8, 6.0), 0.5, paint);
    }
    // Two round lids over the gears, in the nose.
    for way in [-1.0, 1.0] {
        solid.cone(Vec3::new(10.6, way * 2.0, 6.42), 1.1, 0.12, 10, paint * 0.84);
    }
}

/// Rivets along the edges of a box that stands on the mudguards.
fn riveted(solid: &mut Solid, (back, front): (f32, f32), (low, high): (f32, f32), half: f32, color: Vec3) {
    for way in [-1.0, 1.0] {
        let y = way * (half + 0.02);
        let corner = |x: f32, z: f32| Vec3::new(x, y, z);
        rivets(
            solid,
            (corner(back, high - 0.35), corner(front, high - 0.35)),
            7,
            color,
        );
        rivets(
            solid,
            (corner(back, low + 0.35), corner(front, low + 0.35)),
            7,
            color,
        );
        rivets(
            solid,
            (corner(back + 0.35, low), corner(back + 0.35, high)),
            4,
            color,
        );
    }
}

pub fn m14(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    medium_hull(solid, palette);
    // A tall box for the crew, its front plate upright over a short glacis.
    let cabin = [(8.2, 6.6), (6.6, 10.5), (-4.0, 10.5), (-4.2, 6.6)];
    prism(solid, &cabin, |_, _| 5.9, paint);
    riveted(solid, (-3.8, 6.2), (6.6, 10.5), 5.9, paint * 0.7);
    solid.block(Vec3::new(7.5, 2.6, 9.2), Vec3::new(0.14, 1.1, 0.35), paint * 0.5);
    // Two machine guns in one mount, on the right of the driver.
    let mount = Vec3::new(7.6, -2.6, 8.6);
    solid.ball(mount, Vec3::new(0.7, 1.1, 0.8), 0.0, 6, paint * 0.8);
    for side in [-0.4, 0.4] {
        solid.bar(
            (mount + Vec3::Y * side, 0.16),
            (mount + Vec3::new(2.0, side, 0.0), 0.14),
            4,
            GUNMETAL,
        );
    }
    let pivot = Vec3::new(0.2, 0.0, 10.5);
    race(solid, pivot, 2.6, paint);
    solid.turning(pivot, |solid| {
        let plan = [
            (4.2, 1.9),
            (1.8, 3.2),
            (-2.2, 3.2),
            (-3.8, 1.7),
            (-3.8, -1.7),
            (-2.2, -3.2),
            (1.8, -3.2),
            (4.2, -1.9),
        ];
        stack(solid, &plan, (10.5, 13.6), (0.9, 0.0), paint * 1.06);
        solid.block(Vec3::new(4.3, 0.0, 12.0), Vec3::new(0.4, 1.5, 0.9), paint * 0.88);
        barrel(solid, Vec3::new(4.6, 0.0, 12.0), (4.8, 0.1), 0.36, paint * 0.72);
        barrel(solid, Vec3::new(4.6, -1.0, 12.1), (1.4, 0.0), 0.15, GUNMETAL);
        hatch(solid, Vec3::new(-0.4, 0.0, 13.6), (1.7, 1.9), paint * 0.86);
        solid.block(
            Vec3::new(-0.4, 0.0, 13.75),
            Vec3::new(1.7, 0.06, 0.04),
            paint * 0.6,
        );
        for way in [-1.0, 1.0] {
            rivets(
                solid,
                (Vec3::new(-3.2, way * 2.6, 13.0), Vec3::new(3.4, way * 2.6, 13.0)),
                5,
                paint * 0.7,
            );
        }
    });
    aerial(solid, Vec3::new(-3.0, 5.2, 10.5), Vec3::new(-4.6, 5.2, 17.0));
}

pub fn semovente(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    medium_hull(solid, palette);
    // A low box without a turret, its front leaning, the short gun in a ball.
    let cabin = [(9.6, 6.6), (8.0, 10.2), (-4.0, 10.2), (-4.2, 6.6)];
    prism(solid, &cabin, |_, _| 5.9, paint);
    riveted(solid, (-3.8, 7.4), (6.6, 10.2), 5.9, paint * 0.7);
    let mount = Vec3::new(8.9, 0.0, 8.4);
    solid.ball(mount, Vec3::new(1.3, 1.7, 1.6), 0.0, 9, paint * 1.06);
    let muzzle = barrel(solid, mount + Vec3::X * 0.8, (6.2, 0.0), 0.8, paint * 0.72);
    solid.bar((muzzle - Vec3::X * 1.2, 0.95), (muzzle, 0.95), 8, paint * 0.62);
    solid.block(Vec3::new(8.7, 3.6, 9.2), Vec3::new(0.14, 0.9, 0.3), paint * 0.5);
    for way in [-1.0, 1.0] {
        hatch(solid, Vec3::new(1.0, way * 2.5, 10.2), (3.0, 2.2), paint * 0.86);
    }
    solid.block(Vec3::new(5.6, 2.6, 10.5), Vec3::new(0.4, 0.5, 0.3), paint * 0.7);
    aerial(solid, Vec3::new(-3.2, -5.0, 10.2), Vec3::new(-4.8, -5.0, 16.6));
}

/// The tankette: two men, two machine guns, no turret.
pub fn l3(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let gear = Gear {
        ends: (-8.0, 7.5),
        top: 3.6,
        band: (2.6, 4.4),
        wheels: (4, 1.1),
        rollers: 0,
        lapped: false,
    };
    gear.build(solid, palette);
    let tub = [(-7.8, 1.2), (6.2, 1.2), (8.2, 3.2), (7.9, 4.6), (-8.2, 4.6)];
    prism(solid, &tub, |_, _| 2.6, paint * 0.92);
    // The box leans in on every side; the engine is lower, behind.
    let body = [
        (8.0, 4.2),
        (5.6, 8.2),
        (-1.2, 8.2),
        (-2.4, 6.8),
        (-7.6, 6.2),
        (-8.4, 4.2),
    ];
    prism(solid, &body, |_, z| 4.5 - 0.3 * (z - 4.2), paint);
    for way in [-1.0, 1.0] {
        hatch(solid, Vec3::new(2.2, way * 1.6, 8.2), (2.4, 1.3), paint * 0.86);
        let y = way * 3.5;
        rivets(
            solid,
            (Vec3::new(-0.6, y, 7.6), Vec3::new(5.4, y, 7.6)),
            6,
            paint * 0.7,
        );
        let grille = [(-3.2, 6.82), (-7.0, 6.38), (-7.0, 6.26), (-3.2, 6.7)];
        slab(solid, &grille, (way * 0.4, way * 2.8), paint * 0.55);
    }
    solid.block(Vec3::new(6.8, -1.4, 6.6), Vec3::new(0.14, 0.8, 0.3), paint * 0.5);
    let mount = Vec3::new(6.6, 1.5, 6.3);
    solid.ball(mount, Vec3::new(0.7, 1.0, 0.75), 0.0, 6, paint * 0.8);
    for side in [-0.38, 0.38] {
        solid.bar(
            (mount + Vec3::Y * side, 0.2),
            (mount + Vec3::new(3.4, side, 0.0), 0.16),
            5,
            GUNMETAL,
        );
    }
    lamp(solid, Vec3::new(7.2, -2.6, 5.2), 0.45, paint);
    let pipe = Vec3::new(-8.2, 0.0, 5.4);
    solid.bar(
        (pipe - Vec3::Y * 1.6, 0.45),
        (pipe + Vec3::Y * 1.6, 0.45),
        6,
        RUST,
    );
}
