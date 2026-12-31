//! The tanks and the tracked carriers of the three armies.

use bevy::prelude::*;

use crate::figures::men::{Palette, STEEL};
use crate::figures::statues::Engine;
use crate::solid::Solid;

use super::super::parts;
use super::Army;
use super::tools::{CANVAS, RUST, SIDES, aerial, bust, cast, deck, drum, lamp, prism, rod, slab};

/// A sprocket or an idler at one end of the tracks: where it is, how high, and how large.
type End = (f32, f32, f32);

/// Both tracks with their road wheels, then the wheels at both ends.
pub fn gear(
    solid: &mut Solid,
    palette: &Palette,
    run: (f32, f32, f32),
    (inner, outer): (f32, f32),
    wheels: (u8, f32),
    ends: [End; 2],
) {
    parts::tracks(solid, palette, run, (inner, outer), wheels);
    for (x, z, radius) in ends {
        for side in SIDES {
            let at = Vec3::new(x, side * outer, z);
            solid.wheel(at, radius, 0.4, palette.hull * 0.7);
            solid.wheel(at, 0.45 * radius, 0.6, palette.hull * 0.5);
        }
    }
}

/// The arms that hold road wheels by pairs, each with a small roller above it.
fn bogies(solid: &mut Solid, hull: Vec3, middles: &[f32], outer: f32, (low, high): (f32, f32)) {
    for (middle, side) in middles
        .iter()
        .flat_map(|middle| SIDES.map(|side| (*middle, side)))
    {
        let half = Vec3::new(1.0, 0.2, (high - low) / 2.0);
        solid.block(
            Vec3::new(middle, side * (outer + 0.2), f32::midpoint(low, high)),
            half,
            hull * 0.8,
        );
        solid.wheel(
            Vec3::new(middle + 1.3, side * outer, high + 0.75),
            0.45,
            0.4,
            hull * 0.6,
        );
    }
}

/// The ring under a turret, which shows when it turns.
pub fn collar(solid: &mut Solid, pivot: Vec3, radius: f32, hull: Vec3) {
    drum(
        solid,
        pivot - Vec3::Z * 0.1,
        pivot + Vec3::Z * 0.25,
        radius,
        hull * 0.7,
    );
}

/// A gun out of its mantlet: where it starts, how long and how thick, and its brake when it has one.
pub fn gun(solid: &mut Solid, from: Vec3, long: f32, thick: f32, brake: bool, hull: Vec3) {
    let to = from + Vec3::new(long, 0.0, 0.02 * long);
    solid.bar((from, 1.25 * thick), (to, thick), 8, hull * 0.72);
    solid.bar(
        (from, 1.7 * thick),
        (from + Vec3::X * 1.2, 1.5 * thick),
        8,
        hull * 0.85,
    );
    if brake {
        let back = to - Vec3::X * 1.4;
        solid.bar((back, 1.7 * thick), (to, 1.7 * thick), 8, hull * 0.6);
    }
}

/// A round hatch, closed.
pub fn hatch(solid: &mut Solid, at: Vec3, radius: f32, hull: Vec3) {
    drum(solid, at, at + Vec3::Z * 0.35, radius, hull * 0.9);
    solid.ball(
        at + Vec3::Z * 0.35,
        Vec3::new(0.8 * radius, 0.8 * radius, 0.3),
        1.0,
        8,
        hull * 1.05,
    );
}

/// The lower hull of an American medium tank: tracks on three bogies, a round nose.
fn medium_chassis(solid: &mut Solid, palette: &Palette) {
    let (hull, inner, outer) = (palette.hull, 4.6, 7.2);
    gear(
        solid,
        palette,
        (-15.5, 14.5, 4.8),
        (inner, outer),
        (6, 1.3),
        [(13.1, 3.1, 1.5), (-14.1, 2.9, 1.3)],
    );
    bogies(solid, hull, &[-10.4, -0.5, 9.4], outer, (1.9, 3.5));
    deck(solid, (-14.6, 12.6), inner, (1.3, 4.6), hull * 0.7);
    drum(
        solid,
        Vec3::new(12.6, -inner, 3.5),
        Vec3::new(12.6, inner, 3.5),
        2.2,
        hull,
    );
}

/// The American medium tank, and the British one with its long gun and the box behind its turret.
pub fn sherman(solid: &mut Solid, engine: &Engine, firefly: bool) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    medium_chassis(solid, palette);
    let body = [
        (-15.0, 4.5),
        (12.6, 4.5),
        (15.3, 6.3),
        (10.4, 10.2),
        (-13.4, 10.2),
        (-15.0, 8.4),
    ];
    prism(solid, &body, |_, _| 7.0, hull);
    for side in SIDES {
        // The hoods of the driver and of his mate, and the lamps.
        solid.block(Vec3::new(10.3, side * 2.9, 10.25), Vec3::new(1.3, 1.5, 0.7), hull);
        lamp(solid, Vec3::new(13.6, side * 5.6, 8.1), 0.5, hull);
        drum(
            solid,
            Vec3::new(-15.3, side * 3.2, 6.0),
            Vec3::new(-15.3, side * 3.2, 7.6),
            0.9,
            hull * 0.8,
        );
        rod(
            solid,
            Vec3::new(-6.0, side * 6.4, 10.4),
            Vec3::new(-1.0, side * 6.4, 10.4),
            0.2,
            STEEL * 1.5,
        );
    }
    if !firefly {
        solid.ball(Vec3::new(13.1, -2.9, 8.2), Vec3::splat(0.75), 0.0, 8, hull * 0.9);
        rod(
            solid,
            Vec3::new(13.3, -2.9, 8.2),
            Vec3::new(15.2, -2.9, 8.3),
            0.16,
            STEEL,
        );
    }
    deck(solid, (-12.8, -7.4), 4.6, (10.2, 10.45), hull * 0.6);
    deck(solid, (11.6, 13.2), 2.6, (7.0, 7.6), STEEL * 1.4);
    let pivot = Vec3::new(-0.8, 0.0, 10.2);
    collar(solid, pivot, 4.4, hull);
    solid.turning(pivot, |solid| {
        let rings = [
            [-0.6, 10.3, 5.0, 4.5],
            [-0.8, 11.6, 5.6, 4.9],
            [-1.0, 13.2, 5.1, 4.4],
            [-1.0, 14.2, 3.9, 3.4],
        ];
        cast(solid, &rings, hull * 1.1);
        deck(solid, (4.0, 5.4), 2.2, (11.1, 13.5), hull);
        hatch(solid, Vec3::new(-1.6, -1.7, 14.2), 1.4, hull);
        hatch(solid, Vec3::new(-1.2, 1.9, 14.2), 1.0, hull);
        aerial(solid, Vec3::new(-4.6, 2.4, 13.6), 7.0);
        if firefly {
            deck(solid, (-9.8, -6.0), 2.6, (11.0, 13.6), hull * 1.05);
            gun(solid, Vec3::new(5.2, 0.0, 12.3), 13.6, 0.5, true, hull);
        } else {
            gun(solid, Vec3::new(5.2, 0.0, 12.3), 8.0, 0.52, false, hull);
            // The heavy machine gun on the roof.
            rod(
                solid,
                Vec3::new(-3.6, 0.0, 14.2),
                Vec3::new(-3.6, 0.0, 15.7),
                0.2,
                STEEL,
            );
            solid.bar(
                (Vec3::new(-4.8, 0.0, 15.8), 0.4),
                (Vec3::new(-2.6, 0.0, 15.9), 0.34),
                6,
                STEEL,
            );
            rod(
                solid,
                Vec3::new(-2.6, 0.0, 15.9),
                Vec3::new(0.8, 0.0, 16.0),
                0.17,
                STEEL,
            );
        }
    });
}

/// The American tank destroyer: sloped on every side, an open turret with its weights behind.
pub fn destroyer(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    medium_chassis(solid, palette);
    let body = [
        (-15.0, 4.5),
        (12.6, 4.5),
        (15.3, 6.3),
        (9.0, 9.8),
        (-12.0, 9.8),
        (-15.4, 7.0),
    ];
    prism(
        solid,
        &body,
        |_, z| 7.2 - 2.0 * ((z - 5.5) / 4.3).clamp(0.0, 1.0),
        hull,
    );
    for side in SIDES {
        for x in [-9.0, -3.0, 3.0, 9.0] {
            solid.ball(
                Vec3::new(x, side * 6.75, 6.4),
                Vec3::splat(0.42),
                0.0,
                6,
                hull * 0.85,
            );
        }
        lamp(solid, Vec3::new(13.0, side * 4.8, 8.0), 0.5, hull);
    }
    deck(solid, (-11.6, -7.0), 3.8, (9.8, 10.05), hull * 0.6);
    let pivot = Vec3::new(-1.5, 0.0, 9.8);
    collar(solid, pivot, 3.6, hull);
    let army = Army::of(engine.nation).unwrap_or(Army::Usa);
    solid.turning(pivot, |solid| {
        let walls = [
            (-7.0, 9.9),
            (3.6, 9.9),
            (6.0, 11.6),
            (3.6, 13.6),
            (-8.0, 13.6),
            (-10.6, 12.0),
        ];
        let wide = |x: f32, z: f32| if x > 5.0 { 1.9 } else { 3.3 + 0.25 * (z - 9.9) };
        prism(solid, &walls, wide, hull * 1.1);
        deck(solid, (-7.4, 3.2), 3.7, (13.5, 13.7), hull * 0.4);
        for side in SIDES {
            solid.block(Vec3::new(-9.9, side * 1.9, 11.9), Vec3::new(1.1, 1.5, 0.9), hull);
            bust(solid, Vec3::new(-2.6, side * 1.9, 14.6), palette, army);
        }
        deck(solid, (5.4, 6.6), 1.6, (10.8, 12.8), hull);
        gun(solid, Vec3::new(6.2, 0.0, 11.8), 11.4, 0.48, false, hull);
    });
}

/// The French cavalry tank: a cast hull, plates over its small wheels, a small cast turret.
pub fn somua(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (inner, outer) = (3.7, 5.7);
    gear(
        solid,
        palette,
        (-13.0, 12.5, 5.0),
        (inner, outer),
        (7, 0.9),
        [(11.1, 3.3, 1.3), (-11.6, 3.2, 1.4)],
    );
    for side in SIDES {
        let plates = [(-10.6, 2.2), (9.6, 2.2), (10.4, 5.0), (-11.2, 5.0)];
        slab(
            solid,
            &plates,
            (side * (outer - 0.1), side * (outer + 0.3)),
            hull * 0.85,
        );
        for x in [-7.0, -3.5, 0.0, 3.5, 7.0] {
            rod(
                solid,
                Vec3::new(x, side * (outer + 0.3), 2.4),
                Vec3::new(x, side * (outer + 0.3), 4.9),
                0.12,
                hull * 0.6,
            );
        }
    }
    deck(solid, (-12.2, 11.4), inner, (1.4, 5.2), hull * 0.7);
    let body = [
        (-12.5, 5.0),
        (11.2, 5.0),
        (12.4, 6.4),
        (10.4, 8.2),
        (7.0, 9.6),
        (-8.5, 9.6),
        (-12.6, 7.4),
    ];
    prism(
        solid,
        &body,
        |_, z| 5.7 - 1.9 * ((z - 6.0) / 3.6).clamp(0.0, 1.0),
        hull,
    );
    deck(solid, (-8.0, -3.6), 2.8, (9.6, 9.85), hull * 0.62);
    solid.block(Vec3::new(10.9, 1.6, 7.9), Vec3::new(0.4, 1.1, 0.45), hull * 0.8);
    lamp(solid, Vec3::new(12.2, -2.6, 6.6), 0.6, hull);
    solid.bar(
        (Vec3::new(-3.0, -5.2, 7.2), 0.4),
        (Vec3::new(-11.4, -5.2, 6.6), 0.4),
        6,
        RUST,
    );
    let pivot = Vec3::new(3.8, 0.0, 9.6);
    collar(solid, pivot, 3.0, hull);
    solid.turning(pivot, |solid| {
        let rings = [
            [3.8, 9.7, 3.6, 3.4],
            [3.8, 11.3, 3.8, 3.5],
            [3.6, 12.7, 3.1, 2.9],
            [3.5, 13.2, 2.3, 2.1],
        ];
        cast(solid, &rings, hull * 1.1);
        solid.ball(
            Vec3::new(2.8, 0.7, 12.9),
            Vec3::new(1.3, 1.3, 1.0),
            1.0,
            10,
            hull * 1.15,
        );
        deck(solid, (6.6, 7.6), 1.2, (10.8, 12.4), hull);
        gun(solid, Vec3::new(7.2, 0.0, 11.7), 4.8, 0.36, false, hull);
        rod(
            solid,
            Vec3::new(6.4, -1.7, 11.5),
            Vec3::new(8.6, -1.7, 11.5),
            0.16,
            STEEL,
        );
    });
}

/// The French light tank: small, cast, a short gun, a skid behind.
pub fn hotchkiss(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (inner, outer) = (2.9, 4.4);
    gear(
        solid,
        palette,
        (-9.5, 9.5, 4.2),
        (inner, outer),
        (6, 0.85),
        [(8.3, 2.8, 1.2), (-8.4, 2.6, 1.1)],
    );
    bogies(solid, hull, &[-5.9, 0.0, 5.9], outer, (1.6, 2.8));
    deck(solid, (-8.8, 8.4), inner, (1.2, 4.4), hull * 0.7);
    let body = [
        (-9.0, 4.2),
        (8.0, 4.2),
        (9.4, 5.8),
        (6.0, 8.2),
        (-6.5, 8.2),
        (-9.2, 6.8),
    ];
    prism(
        solid,
        &body,
        |_, z| 4.4 - 1.0 * ((z - 4.2) / 4.0).clamp(0.0, 1.0),
        hull,
    );
    deck(solid, (-6.2, -2.6), 2.4, (8.2, 8.4), hull * 0.62);
    drum(
        solid,
        Vec3::new(-6.6, 3.9, 6.6),
        Vec3::new(-3.2, 3.9, 6.9),
        0.55,
        RUST,
    );
    lamp(solid, Vec3::new(8.9, 2.2, 6.4), 0.5, hull);
    solid.block(Vec3::new(7.0, -1.3, 7.4), Vec3::new(0.4, 1.0, 0.45), hull * 0.85);
    for side in SIDES {
        rod(
            solid,
            Vec3::new(-8.8, side * 2.0, 5.4),
            Vec3::new(-11.4, 0.0, 3.0),
            0.22,
            hull * 0.8,
        );
    }
    let pivot = Vec3::new(0.7, 0.0, 8.2);
    collar(solid, pivot, 2.4, hull);
    solid.turning(pivot, |solid| {
        let rings = [
            [0.7, 8.3, 2.6, 2.5],
            [0.7, 9.6, 2.8, 2.6],
            [0.5, 10.7, 2.3, 2.1],
            [0.5, 11.2, 1.6, 1.5],
        ];
        cast(solid, &rings, hull * 1.1);
        solid.ball(
            Vec3::new(0.2, 0.0, 11.1),
            Vec3::new(1.05, 1.05, 0.85),
            1.0,
            10,
            hull * 1.15,
        );
        deck(solid, (2.9, 3.8), 0.9, (9.3, 10.7), hull);
        gun(solid, Vec3::new(3.5, 0.0, 10.0), 3.6, 0.3, false, hull);
        solid.block(Vec3::new(-2.2, 0.0, 9.8), Vec3::new(0.2, 0.9, 0.8), hull * 0.9);
    });
}

/// The American light tank: tall, on two bogies a side, a small gun.
pub fn stuart(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (inner, outer) = (3.3, 5.2);
    gear(
        solid,
        palette,
        (-11.0, 11.0, 4.6),
        (inner, outer),
        (4, 1.55),
        [(9.6, 3.3, 1.4), (-10.0, 3.0, 1.2)],
    );
    bogies(solid, hull, &[-5.4, 5.4], outer, (2.2, 3.5));
    deck(solid, (-10.4, 9.6), inner, (1.3, 4.6), hull * 0.7);
    let body = [
        (-11.0, 4.2),
        (9.5, 4.2),
        (12.0, 6.2),
        (8.0, 10.2),
        (-9.5, 10.2),
        (-11.0, 8.6),
    ];
    prism(solid, &body, |_, _| 5.1, hull);
    for side in SIDES {
        solid.block(Vec3::new(7.6, side * 2.4, 10.2), Vec3::new(1.2, 1.3, 0.55), hull);
        lamp(solid, Vec3::new(10.4, side * 4.2, 8.0), 0.45, hull);
    }
    solid.ball(Vec3::new(10.3, -2.4, 7.9), Vec3::splat(0.6), 0.0, 8, hull * 0.9);
    rod(
        solid,
        Vec3::new(10.4, -2.4, 7.9),
        Vec3::new(12.2, -2.4, 8.0),
        0.14,
        STEEL,
    );
    deck(solid, (-9.2, -5.4), 3.6, (10.2, 10.42), hull * 0.6);
    deck(solid, (-12.2, -11.0), 3.4, (6.4, 8.4), hull * 0.9);
    let pivot = Vec3::new(-1.0, 0.0, 10.2);
    collar(solid, pivot, 3.3, hull);
    solid.turning(pivot, |solid| {
        cast(
            solid,
            &[
                [-1.0, 10.3, 4.0, 3.5],
                [-1.1, 11.8, 4.3, 3.7],
                [-1.2, 13.4, 3.6, 3.1],
            ],
            hull * 1.1,
        );
        deck(solid, (2.9, 3.9), 1.3, (10.9, 12.7), hull);
        gun(solid, Vec3::new(3.6, 0.0, 11.85), 5.2, 0.28, false, hull);
        hatch(solid, Vec3::new(-1.6, -1.4, 13.4), 1.1, hull);
        hatch(solid, Vec3::new(-1.6, 1.4, 13.4), 1.1, hull);
        rod(
            solid,
            Vec3::new(-0.6, -3.6, 12.6),
            Vec3::new(-0.6, -3.6, 14.4),
            0.16,
            STEEL,
        );
        rod(
            solid,
            Vec3::new(-2.0, -3.6, 14.5),
            Vec3::new(2.4, -3.6, 14.6),
            0.17,
            STEEL,
        );
        aerial(solid, Vec3::new(-4.2, 1.6, 12.8), 6.0);
    });
}

/// The British cruiser tank: low and square, five large wheels, a boxed turret with its bolts.
pub fn cromwell(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (inner, outer) = (4.7, 7.1);
    gear(
        solid,
        palette,
        (-16.0, 15.0, 5.2),
        (inner, outer),
        (5, 2.1),
        [(13.7, 3.4, 1.4), (-14.7, 3.3, 1.5)],
    );
    deck(solid, (-15.4, 14.2), inner, (1.6, 5.2), hull * 0.7);
    prism(
        solid,
        &[(13.0, 2.0), (15.6, 4.6), (15.6, 7.0), (13.0, 7.0)],
        |_, _| 4.7,
        hull,
    );
    deck(solid, (-15.6, 13.2), 4.8, (5.2, 9.4), hull);
    for side in SIDES {
        // The long guards over the tracks, and their bins.
        solid.block(
            Vec3::new(-0.3, side * 5.95, 5.45),
            Vec3::new(16.1, 1.25, 0.18),
            hull,
        );
        solid.block(
            Vec3::new(-4.0, side * 6.0, 6.3),
            Vec3::new(3.4, 1.0, 0.65),
            hull * 0.92,
        );
        solid.block(
            Vec3::new(6.5, side * 6.0, 6.1),
            Vec3::new(1.8, 1.0, 0.45),
            hull * 0.92,
        );
        lamp(solid, Vec3::new(14.6, side * 3.6, 7.5), 0.45, hull);
    }
    solid.block(Vec3::new(13.3, -2.4, 8.5), Vec3::new(0.25, 1.1, 0.55), hull * 0.6);
    solid.ball(Vec3::new(13.3, 2.6, 8.3), Vec3::splat(0.7), 0.0, 8, hull * 0.9);
    rod(
        solid,
        Vec3::new(13.4, 2.6, 8.3),
        Vec3::new(15.0, 2.6, 8.3),
        0.15,
        STEEL,
    );
    deck(solid, (-14.6, -8.0), 3.8, (9.4, 9.62), hull * 0.6);
    deck(solid, (-16.6, -15.4), 3.4, (7.6, 9.0), hull * 0.85);
    let pivot = Vec3::new(-0.5, 0.0, 9.4);
    collar(solid, pivot, 3.9, hull);
    solid.turning(pivot, |solid| {
        deck(solid, (-5.5, 4.5), 4.2, (9.5, 13.6), hull * 1.1);
        for (x, z, side) in [-4.0, -0.5, 3.0]
            .iter()
            .flat_map(|x| [10.6, 12.5].map(|z| (*x, z)))
            .flat_map(|(x, z)| SIDES.map(|side| (x, z, side)))
        {
            solid.ball(Vec3::new(x, side * 4.2, z), Vec3::splat(0.5), 0.0, 6, hull * 0.82);
        }
        for (y, z) in [(-3.0, 10.4), (3.0, 10.4), (-3.0, 12.8), (3.0, 12.8)] {
            solid.ball(Vec3::new(4.5, y, z), Vec3::splat(0.5), 0.0, 6, hull * 0.82);
        }
        deck(solid, (4.5, 4.9), 1.7, (10.6, 12.7), hull * 0.75);
        gun(solid, Vec3::new(4.7, 0.0, 11.7), 8.6, 0.46, true, hull);
        rod(
            solid,
            Vec3::new(4.6, -1.2, 11.6),
            Vec3::new(6.2, -1.2, 11.6),
            0.15,
            STEEL,
        );
        deck(solid, (-7.2, -5.5), 2.8, (11.0, 13.0), hull * 0.92);
        hatch(solid, Vec3::new(-2.2, -1.9, 13.6), 1.3, hull);
        hatch(solid, Vec3::new(-1.6, 1.9, 13.6), 1.0, hull);
        aerial(solid, Vec3::new(-4.6, 3.0, 13.6), 7.0);
    });
}

/// The British infantry tank: long, its tracks all around tall side frames, many small wheels.
pub fn churchill(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (inner, outer) = (4.6, 7.6);
    parts::tracks(solid, palette, (-18.5, 17.5, 8.4), (inner, outer), (11, 0.75));
    for side in SIDES {
        let frame = [(-17.0, 1.9), (16.0, 1.9), (16.5, 7.0), (-17.5, 7.0)];
        slab(solid, &frame, (side * (outer - 0.4), side * (outer + 0.12)), hull);
        solid.block(
            Vec3::new(-0.5, side * 6.1, 8.55),
            Vec3::new(16.6, 1.6, 0.16),
            hull,
        );
        // The air intake and the round door of the side.
        solid.block(
            Vec3::new(-4.6, side * (outer + 0.5), 5.4),
            Vec3::new(2.2, 0.5, 1.1),
            hull * 0.85,
        );
        solid.wheel(Vec3::new(4.6, side * (outer + 0.1), 4.8), 1.2, 0.2, hull * 0.85);
    }
    deck(solid, (-14.5, 13.0), inner, (2.0, 8.4), hull * 0.9);
    deck(solid, (-13.6, 11.8), 5.4, (8.4, 9.6), hull);
    solid.block(Vec3::new(11.9, -2.4, 9.0), Vec3::new(0.25, 1.1, 0.4), hull * 0.6);
    solid.ball(Vec3::new(11.9, 2.4, 9.0), Vec3::splat(0.55), 0.0, 8, hull * 0.9);
    rod(
        solid,
        Vec3::new(12.0, 2.4, 9.0),
        Vec3::new(13.6, 2.4, 9.0),
        0.15,
        STEEL,
    );
    deck(solid, (-12.6, -7.0), 3.8, (9.6, 9.82), hull * 0.6);
    for side in SIDES {
        solid.bar(
            (Vec3::new(-13.0, side * 2.0, 10.0), 0.35),
            (Vec3::new(-13.0, side * 5.8, 10.0), 0.35),
            6,
            RUST,
        );
        lamp(solid, Vec3::new(13.0, side * 3.8, 7.4), 0.45, hull);
    }
    let pivot = Vec3::new(0.0, 0.0, 9.6);
    collar(solid, pivot, 3.9, hull);
    solid.turning(pivot, |solid| {
        let walls = [
            (-4.5, 9.7),
            (5.0, 9.7),
            (5.6, 11.2),
            (5.0, 13.8),
            (-4.5, 13.8),
            (-5.4, 11.4),
        ];
        prism(
            solid,
            &walls,
            |x, _| if x.abs() > 4.8 { 3.3 } else { 4.0 },
            hull * 1.1,
        );
        deck(solid, (5.2, 6.0), 1.3, (10.8, 12.8), hull);
        gun(solid, Vec3::new(5.6, 0.0, 11.8), 7.8, 0.46, false, hull);
        rod(
            solid,
            Vec3::new(5.4, -1.6, 11.7),
            Vec3::new(7.0, -1.6, 11.7),
            0.15,
            STEEL,
        );
        deck(solid, (-7.0, -5.3), 2.6, (10.9, 12.8), hull * 0.92);
        hatch(solid, Vec3::new(-1.6, -1.8, 13.8), 1.3, hull);
        hatch(solid, Vec3::new(-1.2, 1.9, 13.8), 1.0, hull);
        aerial(solid, Vec3::new(-3.8, 3.0, 13.8), 7.0);
    });
}

/// The small British carrier: an open box on short tracks, its crew and a machine gun in front.
pub fn carrier(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (inner, outer) = (3.3, 5.0);
    gear(
        solid,
        palette,
        (-9.0, 8.5, 3.6),
        (inner, outer),
        (3, 1.4),
        [(7.3, 2.5, 1.0), (-7.8, 2.4, 1.2)],
    );
    deck(solid, (-9.0, 7.6), inner, (1.0, 3.6), hull * 0.7);
    deck(solid, (-9.4, 7.6), 4.5, (3.4, 4.6), hull * 0.5);
    for side in SIDES {
        let wall = [(-9.4, 3.4), (7.6, 3.4), (8.8, 5.0), (8.4, 7.6), (-9.4, 7.6)];
        slab(solid, &wall, (side * 4.4, side * 4.9), hull);
        lamp(solid, Vec3::new(9.4, side * 3.6, 5.4), 0.45, hull);
    }
    prism(
        solid,
        &[(7.6, 3.4), (9.4, 5.0), (8.6, 7.8), (8.0, 7.8), (7.4, 5.0)],
        |_, _| 4.9,
        hull,
    );
    deck(solid, (-9.7, -9.1), 4.9, (3.4, 7.6), hull);
    deck(solid, (1.4, 1.8), 4.4, (4.6, 7.6), hull);
    deck(solid, (-6.6, 1.4), 1.3, (4.6, 7.2), hull * 0.9);
    // The gunner sits behind a box that stands out of the front plate.
    solid.block(Vec3::new(9.0, 2.2, 6.6), Vec3::new(0.7, 1.5, 1.0), hull);
    solid.bar(
        (Vec3::new(9.2, 2.2, 6.9), 0.3),
        (Vec3::new(12.2, 2.2, 7.1), 0.2),
        6,
        STEEL,
    );
    solid.bar(
        (Vec3::new(-10.2, -3.6, 6.6), 0.7),
        (Vec3::new(-10.2, 3.6, 6.6), 0.7),
        7,
        CANVAS * 0.85,
    );
    let army = Army::of(engine.nation).unwrap_or(Army::Britain);
    for (x, y) in [(4.2, -2.2), (4.2, 2.2), (-3.4, -3.0), (-3.4, 3.0)] {
        bust(solid, Vec3::new(x, y, 8.6), palette, army);
    }
}
