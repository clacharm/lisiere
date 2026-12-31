//! The armoured cars, the half-tracks and the trucks of the three armies.

use bevy::prelude::*;

use crate::figures::machines::Tone;
use crate::figures::men::{Palette, STEEL};
use crate::figures::statues::Engine;
use crate::solid::Solid;

use super::super::parts;
use super::Army;
use super::tanks::{collar, gear, gun, hatch};
use super::tools::{SIDES, aerial, bust, cast, deck, drum, lamp, prism, rod, slab};

/// A guard over a wheel at `x`, on both sides: between two distances from the middle, from the
/// height of its ends to that of its top.
fn guards(solid: &mut Solid, x: f32, (near, far): (f32, f32), (low, high): (f32, f32), color: Vec3) {
    let arch = [(x - 3.9, low), (x - 2.4, high), (x + 2.4, high), (x + 3.9, low)];
    for side in SIDES {
        slab(solid, &arch, (side * near, side * far), color);
    }
}

/// The French armoured car: four large wheels, a sloped back, a tall turret with a thin gun.
pub fn panhard(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    for x in [-7.4, 7.2] {
        parts::tyres(solid, palette, (x, 4.4), 2.9, 0.9);
        guards(solid, x, (3.2, 5.4), (4.8, 6.4), hull * 0.92);
    }
    let body = [
        (-12.2, 4.4),
        (-11.0, 3.6),
        (10.5, 3.6),
        (12.4, 5.8),
        (8.4, 9.4),
        (-6.5, 9.4),
        (-12.2, 7.6),
    ];
    prism(solid, &body, |_, _| 3.6, hull);
    solid.block(Vec3::new(10.2, 0.0, 8.3), Vec3::new(0.4, 1.5, 0.5), hull * 0.8);
    deck(solid, (-11.0, -7.4), 2.8, (8.3, 8.9), hull * 0.62);
    for side in SIDES {
        lamp(solid, Vec3::new(11.6, side * 2.4, 6.6), 0.5, hull);
        solid.block(
            Vec3::new(1.0, side * 3.6, 6.4),
            Vec3::new(1.6, 0.12, 1.6),
            hull * 0.88,
        );
        solid.block(
            Vec3::new(0.0, side * 4.3, 5.0),
            Vec3::new(3.0, 0.9, 0.15),
            hull * 0.92,
        );
    }
    let pivot = Vec3::new(1.7, 0.0, 9.4);
    collar(solid, pivot, 2.9, hull);
    solid.turning(pivot, |solid| {
        let walls = [
            (-1.5, 9.5),
            (5.0, 9.5),
            (5.6, 11.0),
            (5.0, 12.8),
            (-1.5, 12.8),
            (-2.6, 11.2),
        ];
        prism(
            solid,
            &walls,
            |x, z| if x > 5.2 { 2.0 } else { 3.1 - 0.15 * (z - 9.5) },
            hull * 1.1,
        );
        gun(solid, Vec3::new(5.4, 0.3, 11.2), 5.4, 0.22, false, hull);
        solid.bar(
            (Vec3::new(10.4, 0.3, 11.3), 0.2),
            (Vec3::new(11.2, 0.3, 11.32), 0.4),
            6,
            hull * 0.6,
        );
        rod(
            solid,
            Vec3::new(5.4, -1.2, 11.0),
            Vec3::new(7.4, -1.2, 11.0),
            0.15,
            STEEL,
        );
        hatch(solid, Vec3::new(1.2, 0.0, 12.8), 1.5, hull);
        solid.block(Vec3::new(-2.5, 0.0, 11.2), Vec3::new(0.2, 1.3, 0.9), hull * 0.9);
    });
}

/// The American armoured car: six wheels under long guards, an open round turret.
pub fn greyhound(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    for x in [-9.4, -3.8, 8.2] {
        parts::tyres(solid, palette, (x, 4.5), 2.3, 0.8);
    }
    guards(solid, 8.2, (3.4, 5.4), (4.2, 5.3), hull * 0.92);
    for side in SIDES {
        let skirt = [(-13.2, 3.6), (-0.4, 3.6), (0.6, 5.3), (-13.2, 5.3)];
        slab(solid, &skirt, (side * 5.3, side * 5.5), hull * 0.92);
        lamp(solid, Vec3::new(11.4, side * 3.9, 6.2), 0.45, hull);
        solid.block(Vec3::new(8.0, side * 2.2, 8.2), Vec3::new(1.0, 1.2, 0.5), hull);
        solid.block(
            Vec3::new(2.6, side * 5.3, 4.6),
            Vec3::new(1.6, 0.35, 0.8),
            hull * 0.85,
        );
    }
    prism(
        solid,
        &[(-13.0, 3.6), (10.0, 3.6), (13.6, 5.0), (12.6, 5.6), (-13.0, 5.6)],
        |_, _| 4.0,
        hull,
    );
    prism(
        solid,
        &[(-13.0, 5.2), (12.8, 5.2), (7.0, 8.4), (-13.0, 8.4)],
        |_, _| 5.3,
        hull,
    );
    deck(solid, (-12.4, -6.4), 3.6, (8.4, 8.62), hull * 0.62);
    let pivot = Vec3::new(1.0, 0.0, 8.4);
    collar(solid, pivot, 3.4, hull);
    let army = Army::of(engine.nation).unwrap_or(Army::Usa);
    solid.turning(pivot, |solid| {
        cast(solid, &[[1.0, 8.5, 3.7, 3.4], [1.0, 11.4, 3.4, 3.1]], hull * 1.1);
        cast(solid, &[[1.0, 11.3, 2.9, 2.6], [1.0, 11.5, 2.9, 2.6]], hull * 0.4);
        for side in SIDES {
            bust(solid, Vec3::new(0.2, side * 1.35, 12.4), palette, army);
        }
        deck(solid, (4.0, 5.0), 1.3, (9.2, 10.9), hull);
        gun(solid, Vec3::new(4.8, 0.0, 10.0), 5.8, 0.26, false, hull);
        rod(
            solid,
            Vec3::new(-2.4, 0.0, 11.4),
            Vec3::new(-2.4, 0.0, 13.4),
            0.2,
            STEEL,
        );
        solid.bar(
            (Vec3::new(-3.4, 0.0, 13.5), 0.38),
            (Vec3::new(-1.6, 0.0, 13.7), 0.32),
            6,
            STEEL,
        );
        rod(
            solid,
            Vec3::new(-1.6, 0.0, 13.7),
            Vec3::new(1.6, 0.0, 14.1),
            0.16,
            STEEL,
        );
    });
}

/// The British armoured car: short, with facets, bins between its wheels and a small turret.
pub fn daimler(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    for x in [-6.6, 6.6] {
        parts::tyres(solid, palette, (x, 4.6), 2.8, 0.9);
        guards(solid, x, (3.4, 5.6), (4.9, 6.1), hull * 0.92);
    }
    let body = [
        (-11.0, 5.4),
        (-9.6, 3.6),
        (9.4, 3.6),
        (11.4, 5.4),
        (7.0, 8.2),
        (-10.0, 8.2),
    ];
    prism(
        solid,
        &body,
        |_, z| 3.8 - 0.7 * ((z - 5.4) / 2.8).clamp(0.0, 1.0),
        hull,
    );
    solid.block(Vec3::new(8.6, 0.0, 7.4), Vec3::new(0.4, 1.3, 0.45), hull * 0.8);
    deck(solid, (-9.6, -5.0), 2.6, (8.2, 8.42), hull * 0.62);
    for side in SIDES {
        solid.block(
            Vec3::new(0.0, side * 4.5, 5.2),
            Vec3::new(2.5, 0.9, 0.95),
            hull * 0.92,
        );
        lamp(solid, Vec3::new(10.6, side * 3.0, 6.3), 0.45, hull);
    }
    let pivot = Vec3::new(-0.3, 0.0, 8.2);
    collar(solid, pivot, 2.8, hull);
    solid.turning(pivot, |solid| {
        let walls = [
            (-3.4, 8.3),
            (3.0, 8.3),
            (3.8, 9.6),
            (3.0, 11.6),
            (-3.4, 11.6),
            (-4.4, 9.8),
        ];
        let wide = |x: f32, z: f32| if x.abs() > 3.5 { 1.7 } else { 3.0 - 0.2 * (z - 8.3) };
        prism(solid, &walls, wide, hull * 1.1);
        deck(solid, (3.2, 4.2), 1.1, (9.0, 10.7), hull);
        gun(solid, Vec3::new(3.8, 0.0, 9.9), 5.4, 0.24, false, hull);
        rod(
            solid,
            Vec3::new(3.6, -1.0, 9.7),
            Vec3::new(5.4, -1.0, 9.7),
            0.14,
            STEEL,
        );
        hatch(solid, Vec3::new(-0.6, 0.0, 11.6), 1.5, hull);
        for z in [9.6, 10.4] {
            drum(
                solid,
                Vec3::new(0.6, -3.0, z),
                Vec3::new(2.0, -3.3, z + 0.5),
                0.3,
                hull * 0.7,
            );
        }
        aerial(solid, Vec3::new(-3.2, 1.8, 11.4), 6.5);
    });
}

/// The American half-track, with men in its open body or four machine guns that look up.
pub fn half_track(solid: &mut Solid, engine: &Engine, quad: bool) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let (dark, top) = (hull * 0.62, if quad { 9.0 } else { 9.8 });
    gear(
        solid,
        palette,
        (-13.5, 0.5, 4.0),
        (3.4, 5.2),
        (4, 1.25),
        [(-0.7, 2.6, 1.2), (-12.3, 2.5, 1.2)],
    );
    parts::tyres(solid, palette, (9.0, 4.3), 2.5, 0.9);
    guards(solid, 9.0, (3.2, 5.3), (4.7, 5.7), hull * 0.92);
    deck(solid, (-13.5, 14.0), 2.6, (2.4, 4.4), dark);
    // The open body: a floor and four walls.
    deck(solid, (-14.0, 3.4), 4.4, (4.2, 5.2), hull * 0.5);
    deck(solid, (-14.3, -13.8), 4.8, (4.2, top), hull);
    for side in SIDES {
        slab(
            solid,
            &[(-14.0, 4.2), (3.4, 4.2), (3.4, top), (-14.0, top)],
            (side * 4.35, side * 4.8),
            hull,
        );
        solid.block(
            Vec3::new(-5.4, side * 5.0, 6.3),
            Vec3::new(5.2, 0.25, 0.5),
            hull * 0.88,
        );
        lamp(solid, Vec3::new(12.2, side * 4.3, 6.5), 0.45, hull);
    }
    prism(
        solid,
        &[(3.4, 4.2), (7.0, 4.2), (7.0, 8.6), (5.8, 10.6), (3.4, 10.6)],
        |_, _| 4.8,
        hull,
    );
    prism(
        solid,
        &[(6.95, 8.9), (7.1, 8.9), (6.1, 10.4), (5.95, 10.4)],
        |_, _| 3.9,
        dark,
    );
    prism(
        solid,
        &[(7.0, 4.6), (13.6, 4.6), (13.8, 7.4), (7.0, 8.2)],
        |x, _| 3.7 - 0.06 * (x - 7.0),
        hull,
    );
    deck(solid, (13.7, 13.95), 2.7, (4.9, 7.2), dark);
    drum(
        solid,
        Vec3::new(14.9, -2.8, 3.5),
        Vec3::new(14.9, 2.8, 3.5),
        0.8,
        hull * 0.8,
    );
    if quad {
        return quad_mount(solid, engine);
    }
    let army = Army::of(engine.nation).unwrap_or(Army::Usa);
    for (x, y) in [-11.0, -7.8, -4.6, -1.4]
        .iter()
        .flat_map(|x| SIDES.map(|side| (*x, side * 2.9)))
    {
        bust(solid, Vec3::new(x, y, 10.7), palette, army);
    }
    rod(
        solid,
        Vec3::new(0.6, 0.0, 5.2),
        Vec3::new(0.6, 0.0, 11.8),
        0.25,
        STEEL,
    );
    solid.bar(
        (Vec3::new(-0.8, 0.0, 11.8), 0.4),
        (Vec3::new(1.6, 0.0, 12.0), 0.34),
        6,
        STEEL,
    );
    rod(
        solid,
        Vec3::new(1.6, 0.0, 12.0),
        Vec3::new(5.0, 0.0, 12.4),
        0.17,
        STEEL,
    );
}

/// Four heavy machine guns around a gunner, on a mount that turns.
fn quad_mount(solid: &mut Solid, engine: &Engine) {
    let (palette, dark) = (engine.palette, engine.palette.hull * 0.66);
    let pivot = Vec3::new(-6.5, 0.0, 5.2);
    let army = Army::of(engine.nation).unwrap_or(Army::Usa);
    solid.turning(pivot, |solid| {
        drum(solid, pivot, pivot + Vec3::Z * 3.6, 2.3, dark);
        let shield = [(-9.2, 8.8), (-4.6, 8.8), (-3.8, 11.2), (-5.4, 12.6), (-9.2, 12.0)];
        prism(solid, &shield, |_, _| 1.5, dark * 1.2);
        bust(solid, Vec3::new(-7.4, 0.0, 13.6), palette, army);
        let rise = Vec3::new(5.4, 0.0, 4.2);
        for side in SIDES {
            solid.block(Vec3::new(-6.2, side * 2.1, 11.6), Vec3::new(1.3, 0.6, 1.1), dark);
            drum(
                solid,
                Vec3::new(-6.6, side * 3.0, 10.6),
                Vec3::new(-6.6, side * 4.0, 10.6),
                1.1,
                dark * 0.9,
            );
            for from in [
                Vec3::new(-5.0, side * 2.9, 11.4),
                Vec3::new(-6.2, side * 2.9, 12.4),
            ] {
                solid.bar((from - rise * 0.2, 0.36), (from + rise * 0.35, 0.32), 6, STEEL);
                rod(solid, from + rise * 0.35, from + rise, 0.16, STEEL);
            }
        }
    });
}

/// The frame of a truck, its body of planks and the cover over its hoops, from the back to `front`.
fn load(solid: &mut Solid, palette: &Palette, front: f32) {
    let (hull, canvas) = (palette.hull, Tone::Canvas.color(palette));
    deck(solid, (-15.0, 13.6), 2.4, (3.0, 4.4), hull * 0.55);
    deck(solid, (-15.0, front), 4.8, (4.4, 6.8), hull);
    let cover = [
        (-14.6, 6.8),
        (front - 0.4, 6.8),
        (front - 0.4, 12.4),
        (front - 1.8, 13.6),
        (-13.2, 13.6),
        (-14.6, 12.4),
    ];
    let wide = |_: f32, z: f32| 4.7 - 1.0 * ((z - 11.0) / 2.6).clamp(0.0, 1.0);
    prism(solid, &cover, wide, canvas);
    for hoop in 0..5u8 {
        let x = -14.4 + (front + 13.7) * f32::from(hoop) / 4.0;
        let rib = [(x, 6.8), (x + 0.3, 6.8), (x + 0.3, 12.5), (x, 12.5)];
        prism(solid, &rib, |_, z| wide(0.0, z) + 0.08, canvas * 0.85);
    }
    deck(solid, (-14.75, -14.55), 3.6, (7.0, 12.0), canvas * 0.6);
}

/// A bonnet in front of a cab, between its lamps.
fn bonnet(solid: &mut Solid, hull: Vec3, outline: &[(f32, f32)], half: f32, nose: f32) {
    prism(solid, outline, |_, _| half, hull);
    deck(solid, (nose, nose + 0.25), half - 0.4, (4.9, 7.4), hull * 0.5);
    deck(solid, (nose + 0.5, nose + 1.0), 4.6, (3.4, 4.2), hull * 0.55);
    for side in SIDES {
        lamp(solid, Vec3::new(nose - 0.8, side * (half + 0.9), 6.9), 0.5, hull);
    }
}

/// The glass of a cab: its screen, drawn from the side, and its side windows.
fn panes(solid: &mut Solid, palette: &Palette, screen: &[(f32, f32)], window: &[(f32, f32)], half: f32) {
    let glass = Tone::Glass.color(palette);
    prism(solid, screen, |_, _| half - 0.5, glass);
    for side in SIDES {
        slab(solid, window, (side * (half - 0.1), side * (half + 0.06)), glass);
    }
}

/// A truck: each army has its own.
pub fn truck(solid: &mut Solid, engine: &Engine, army: Army) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    match army {
        // Three axles, a long bonnet with flat guards.
        Army::Usa => {
            for (x, half) in [(9.2, 0.9), (-5.6, 1.3), (-11.2, 1.3)] {
                parts::tyres(solid, palette, (x, 3.9), 2.5, half);
            }
            load(solid, palette, 2.4);
            prism(
                solid,
                &[(3.0, 4.4), (8.0, 4.4), (8.0, 9.4), (7.0, 12.4), (3.0, 12.4)],
                |_, _| 4.4,
                hull,
            );
            let screen = [(8.06, 9.7), (7.18, 12.1), (7.08, 12.1), (7.96, 9.7)];
            panes(
                solid,
                palette,
                &screen,
                &[(4.0, 9.8), (7.0, 9.8), (6.5, 11.8), (4.0, 11.8)],
                4.4,
            );
            bonnet(
                solid,
                hull,
                &[(8.0, 4.6), (14.0, 4.6), (14.2, 7.6), (8.0, 8.8)],
                2.8,
                14.1,
            );
            guards(solid, 9.2, (2.8, 5.0), (4.9, 5.9), hull * 0.92);
        }
        // The cab is over the front wheels, with a short flat nose.
        Army::Britain => {
            for (x, half) in [(9.6, 0.9), (-8.4, 1.3)] {
                parts::tyres(solid, palette, (x, 3.9), 2.8, half);
            }
            load(solid, palette, 5.8);
            let cab = [(6.4, 4.4), (14.2, 4.4), (14.5, 8.8), (12.9, 12.6), (6.4, 12.6)];
            prism(solid, &cab, |_, _| 4.5, hull);
            let screen = [(14.4, 9.3), (13.1, 12.3), (13.0, 12.3), (14.3, 9.3)];
            panes(
                solid,
                palette,
                &screen,
                &[(8.0, 9.6), (12.4, 9.6), (11.6, 12.0), (8.0, 12.0)],
                4.5,
            );
            deck(solid, (14.4, 14.7), 2.2, (5.2, 8.2), hull * 0.5);
            deck(solid, (14.7, 15.2), 4.6, (3.4, 4.2), hull * 0.55);
            for side in SIDES {
                lamp(solid, Vec3::new(14.6, side * 3.4, 7.0), 0.5, hull);
            }
        }
        // A tall narrow bonnet, round guards, an upright screen.
        Army::France => {
            for (x, half) in [(9.2, 0.9), (-8.4, 1.3)] {
                parts::tyres(solid, palette, (x, 3.9), 2.8, half);
            }
            load(solid, palette, 2.4);
            prism(
                solid,
                &[(3.0, 4.4), (7.6, 4.4), (7.6, 12.6), (3.0, 12.6)],
                |_, _| 4.3,
                hull,
            );
            deck(solid, (2.8, 8.6), 4.4, (12.6, 12.9), hull * 0.85);
            let screen = [(7.66, 9.6), (7.66, 12.1), (7.56, 12.1), (7.56, 9.6)];
            panes(
                solid,
                palette,
                &screen,
                &[(4.0, 9.6), (6.8, 9.6), (6.8, 12.0), (4.0, 12.0)],
                4.3,
            );
            bonnet(
                solid,
                hull,
                &[(7.6, 4.6), (13.6, 4.6), (13.6, 9.0), (7.6, 9.4)],
                2.2,
                13.5,
            );
            guards(solid, 9.2, (2.2, 5.0), (4.6, 6.4), hull * 0.92);
            solid.wheel(Vec3::new(5.2, -4.7, 7.0), 2.3, 0.5, Tone::Tyre.color(palette));
        }
    }
}
