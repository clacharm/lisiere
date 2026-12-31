//! The tracked machines: the Abrams, the T-72, the Bradley and the Shilka.

use bevy::prelude::*;

use super::super::parts;
use super::fittings::{BAGS, aerial, barrel, bundle, cupola, hatch, heavy_gun, lamp, smoke};
use super::shape::{drum, prism, raised, stack, taper};
use super::{GUNMETAL, OLIVE, POLYMER};
use crate::figures::machines::Tone;
use crate::figures::men::{Palette, WOOD};
use crate::solid::Solid;

/// The bright sheet that the allied tanks carried in 1991 to be known from the air.
const SIGNAL: Vec3 = Vec3::new(0.9, 0.42, 0.16);
/// The dark glass of a lamp that lights without being seen.
const NIGHT_GLASS: Vec3 = Vec3::new(0.32, 0.2, 0.24);

/// Both tracks with their end wheels, and the belly between them.
pub fn chassis(
    solid: &mut Solid,
    palette: &Palette,
    (left, right, top): (f32, f32, f32),
    (inner, outer): (f32, f32),
    wheels: (u8, f32),
) {
    parts::tracks(solid, palette, (left, right, top), (inner, outer), wheels);
    for side in [-1.0, 1.0] {
        for x in [left + 1.7, right - 1.7] {
            let at = Vec3::new(x, side * outer, top - 1.45);
            solid.wheel(at, 1.15, 0.3, palette.hull * 0.7);
            solid.wheel(at, 0.45, 0.5, palette.hull * 0.5);
        }
    }
    let middle = Vec3::new(f32::midpoint(left, right), 0.0, f32::midpoint(1.4, top));
    let half = Vec3::new((right - left) / 2.0 - 1.2, inner, (top - 1.4) / 2.0);
    solid.block(middle, half, palette.hull * 0.6);
}

/// Plates that hang over the tracks, in a row with a small gap between them.
pub fn skirts(
    solid: &mut Solid,
    (from, to): (f32, f32),
    (low, high): (f32, f32),
    far: f32,
    plates: u8,
    color: Vec3,
) {
    let wide = (to - from) / f32::from(plates);
    for side in [-1.0, 1.0] {
        for plate in 0..plates {
            let middle = from + wide * (f32::from(plate) + 0.5);
            let shade = if plate % 2 == 0 { 1.0 } else { 0.95 };
            solid.block(
                Vec3::new(middle, side * far, f32::midpoint(low, high)),
                Vec3::new(wide / 2.0 - 0.07, 0.12, (high - low) / 2.0),
                color * shade,
            );
        }
    }
}

/// The ring that a turret turns on, seen on the roof when the turret looks aside.
pub fn turret_ring(solid: &mut Solid, pivot: Vec3, radius: f32, color: Vec3) {
    drum(solid, pivot, pivot + Vec3::Z * 0.12, radius, 14, color);
}

/// The M1 Abrams: low and wide, a long flat turret with slanted cheeks and a basket behind.
pub fn abrams(solid: &mut Solid, palette: &Palette, recent: bool) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    chassis(solid, palette, (-17.5, 16.5, 4.8), (4.7, 7.3), (7, 1.5));
    let deck = [
        (-17.5, 4.6),
        (14.0, 4.6),
        (17.9, 5.5),
        (17.7, 6.1),
        (10.5, 8.2),
        (-17.5, 8.2),
    ];
    prism(solid, &deck, |_| 7.4, hull);
    skirts(solid, (-16.6, 15.4), (3.0, 6.4), 7.5, 7, hull * 0.96);
    // The grilles of the turbine, behind.
    solid.block(Vec3::new(-17.6, 0.0, 6.5), Vec3::new(0.15, 5.2, 1.2), dark);
    for lift in [5.8, 6.5, 7.2] {
        solid.block(
            Vec3::new(-17.78, 0.0, lift),
            Vec3::new(0.06, 5.0, 0.12),
            hull * 0.8,
        );
    }
    for side in [-5.4, 5.4] {
        lamp(solid, Vec3::new(15.4, side, 7.25), 0.5, hull * 0.85);
    }
    hatch(solid, Vec3::new(11.6, 0.0, 7.85), 1.2, hull * 0.93);
    let pivot = Vec3::new(-0.6, 0.0, 8.2);
    turret_ring(solid, pivot, 5.0, dark);
    solid.turning(pivot, |solid| abrams_turret(solid, palette, recent));
}

fn abrams_turret(solid: &mut Solid, palette: &Palette, recent: bool) {
    let hull = palette.hull;
    let paint = Tone::Turret.color(palette);
    let layers: [(f32, &[(f32, f32)]); 4] = [
        (8.4, &[(-10.5, 4.6), (1.5, 6.0), (8.8, 2.6)]),
        (9.4, &[(-10.8, 4.9), (1.5, 6.4), (9.6, 2.9)]),
        (11.4, &[(-10.8, 4.8), (1.2, 6.2), (8.9, 3.0)]),
        (12.1, &[(-10.8, 4.6), (0.5, 5.9), (4.0, 3.6)]),
    ];
    stack(solid, &layers, paint);
    // The gun, with the fat sleeve that clears its smoke.
    solid.block(Vec3::new(9.8, 0.0, 10.3), Vec3::new(0.7, 1.7, 0.95), paint * 0.9);
    let sleeves = [(4.6, 6.8, 0.92), (11.0, 11.4, 0.68)];
    barrel(
        solid,
        Vec3::new(10.4, 0.0, 10.3),
        11.4,
        0.56,
        &sleeves,
        hull * 0.74,
    );
    // The roof: the sight, the chief on the right with his heavy gun, the loader on the left.
    solid.block(
        Vec3::new(4.8, -3.0, 12.2),
        Vec3::new(1.0, 0.8, 0.55),
        paint * 0.92,
    );
    solid.block(Vec3::new(5.82, -3.0, 12.3), Vec3::new(0.03, 0.6, 0.3), POLYMER);
    cupola(solid, Vec3::new(-0.6, -2.9, 12.1), 1.5, paint * 0.95);
    heavy_gun(solid, Vec3::new(0.9, -2.9, 13.4));
    hatch(solid, Vec3::new(-1.2, 2.7, 12.1), 1.3, paint * 0.92);
    let light = Vec3::new(0.2, 2.7, 12.9);
    solid.bar(
        (light - Vec3::X * 0.9, 0.2),
        (light + Vec3::X * 1.8, 0.12),
        5,
        GUNMETAL,
    );
    if recent {
        // The second sight of the later tanks.
        let sight = Vec3::new(2.4, 2.9, 12.1);
        drum(solid, sight, sight + Vec3::Z * 1.3, 0.75, 8, paint * 0.9);
    }
    for side in [-1.0, 1.0] {
        smoke(
            solid,
            Vec3::new(3.4, side * 6.45, 10.5),
            Vec3::Y * side,
            paint * 0.85,
        );
        aerial(solid, Vec3::new(-9.8, side * 3.9, 12.1), 6.5);
    }
    drum(
        solid,
        Vec3::new(-9.9, 0.0, 12.1),
        Vec3::new(-9.9, 0.0, 13.7),
        0.14,
        5,
        GUNMETAL,
    );
    // The basket behind, with what the crew ties in it.
    for lift in [9.7, 11.2] {
        let rail = |side: f32| Vec3::new(-13.2, side * 4.6, lift);
        solid.bar((rail(-1.0), 0.13), (rail(1.0), 0.13), 4, hull * 0.75);
        for side in [-1.0, 1.0] {
            solid.bar(
                (rail(side), 0.13),
                (rail(side) + Vec3::X * 2.4, 0.13),
                4,
                hull * 0.75,
            );
        }
    }
    solid.block(Vec3::new(-12.0, -2.2, 10.3), Vec3::new(1.0, 2.0, 0.6), OLIVE);
    bundle(solid, Vec3::new(-12.0, 2.3, 10.4), 1.6, 0.75, BAGS);
    if !recent {
        solid.block(Vec3::new(-12.0, -2.2, 10.96), Vec3::new(0.9, 1.7, 0.06), SIGNAL);
    }
}

/// The T-72: very low, a round turret, a very long gun, drums of fuel and a log behind.
pub fn t72(solid: &mut Solid, palette: &Palette) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    chassis(solid, palette, (-17.0, 16.0, 4.8), (4.6, 7.1), (6, 1.7));
    let deck = [
        (-17.0, 4.6),
        (13.5, 4.6),
        (17.5, 5.6),
        (17.3, 6.2),
        (12.2, 8.2),
        (-17.0, 8.2),
    ];
    prism(solid, &deck, |_| 7.2, hull);
    for side in [-1.0, 1.0] {
        // Rubber skirts, then the boxes and the tanks on the mudguards.
        solid.block(
            Vec3::new(-0.5, side * 7.28, 5.1),
            Vec3::new(15.6, 0.12, 1.4),
            dark,
        );
        for (x, long) in [(-10.0, 2.7), (-4.0, 2.6), (2.4, 2.9)] {
            let shade = if side < 0.0 { 0.9 } else { 0.84 };
            solid.block(
                Vec3::new(x, side * 6.15, 8.65),
                Vec3::new(long, 0.95, 0.45),
                hull * shade,
            );
        }
        // The board that keeps the water off the driver, like a V.
        let (nose, end) = (Vec3::new(15.9, 0.0, 6.9), Vec3::new(13.6, side * 5.6, 7.8));
        solid.bar((nose, 0.22), (end, 0.22), 5, hull * 0.82);
        lamp(solid, Vec3::new(14.2, side * 5.9, 8.0), 0.5, hull * 0.8);
        // The drums of fuel, behind.
        let drum_at = |y: f32| Vec3::new(-18.5, side * y, 7.4);
        drum(solid, drum_at(0.4), drum_at(6.2), 1.35, 10, hull * 0.9);
        for band in [1.9, 4.5] {
            drum(solid, drum_at(band), drum_at(band + 0.25), 1.42, 10, hull * 0.72);
        }
    }
    let log = |y: f32| Vec3::new(-17.6, y, 5.2);
    solid.bar((log(-5.6), 0.6), (log(5.6), 0.6), 7, WOOD);
    hatch(solid, Vec3::new(10.4, 0.0, 8.2), 1.1, hull * 0.92);
    let pivot = Vec3::new(-0.5, 0.0, 8.2);
    turret_ring(solid, pivot, 4.6, dark);
    solid.turning(pivot, |solid| t72_turret(solid, palette));
}

fn t72_turret(solid: &mut Solid, palette: &Palette) {
    let (hull, paint) = (palette.hull, Tone::Turret.color(palette));
    let middle = Vec3::new(-0.5, 0.0, 8.2);
    solid.ball(middle, Vec3::new(5.6, 5.2, 3.9), 1.0, 14, paint);
    drum(
        solid,
        middle - Vec3::Z * 0.1,
        middle + Vec3::Z * 0.2,
        5.3,
        14,
        paint * 0.85,
    );
    // The gun.
    drum(
        solid,
        Vec3::new(3.4, 0.0, 10.3),
        Vec3::new(5.4, 0.0, 10.3),
        0.95,
        10,
        paint * 0.9,
    );
    let sleeves = [
        (7.4, 9.6, 0.86),
        (3.2, 3.5, 0.6),
        (12.6, 12.9, 0.6),
        (16.3, 16.7, 0.58),
    ];
    barrel(
        solid,
        Vec3::new(5.4, 0.0, 10.3),
        16.7,
        0.48,
        &sleeves,
        hull * 0.74,
    );
    // The lamp for the night, on the right of the gun.
    let night = Vec3::new(4.9, -2.6, 10.9);
    drum(solid, night - Vec3::X * 0.9, night, 0.8, 8, paint * 0.8);
    drum(solid, night, night + Vec3::X * 0.06, 0.66, 8, NIGHT_GLASS);
    // The chief on the right with the gun against aircraft, the gunner on the left.
    cupola(solid, Vec3::new(-1.0, -2.4, 11.2), 1.35, paint * 0.95);
    solid.within(raised(Vec3::new(-0.2, -2.4, 12.9), 0.25), |solid| {
        heavy_gun(solid, Vec3::ZERO)
    });
    hatch(solid, Vec3::new(-0.4, 2.5, 11.35), 1.1, paint * 0.9);
    // The tubes that throw smoke, on both sides of the front.
    for side in [-1.0, 1.0] {
        for turn in [0.62, 0.84, 1.06, 1.28_f32] {
            let out = Vec3::new(turn.cos(), side * turn.sin(), 0.0);
            let foot = middle + out * Vec3::new(4.75, 4.4, 0.0) + Vec3::Z * 2.1;
            let aim = (out + Vec3::Z * 0.9).normalize();
            drum(solid, foot, foot + aim * 1.1, 0.2, 6, POLYMER * 1.2);
        }
    }
    // A box and the breathing tube, behind.
    solid.block(Vec3::new(-6.0, 0.0, 9.5), Vec3::new(0.75, 2.3, 0.7), paint * 0.88);
    let tube = |y: f32| Vec3::new(-6.2, y, 10.75);
    drum(solid, tube(-2.7), tube(2.7), 0.55, 8, hull * 0.7);
    aerial(solid, Vec3::new(-3.4, 3.3, 10.4), 6.0);
}

/// The Bradley: a tall hull with a sloping nose, a small turret, a box of missiles on its left.
pub fn bradley(solid: &mut Solid, palette: &Palette) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    chassis(solid, palette, (-15.0, 14.0, 4.4), (4.3, 6.5), (6, 1.4));
    let low = [(-15.5, 4.2), (12.0, 4.2), (16.0, 6.3), (15.8, 6.9), (-15.5, 6.9)];
    prism(solid, &low, |_| 6.6, hull);
    let high = [(-15.5, 6.9), (15.8, 6.9), (9.4, 10.6), (-15.5, 10.6)];
    let narrower = |z: f32| 6.6 - (z - 6.9) * 0.19;
    prism(solid, &high, narrower, hull);
    skirts(solid, (-14.4, 13.2), (3.2, 6.5), 6.72, 5, hull * 0.94);
    // The board on the nose, that helps it to swim.
    let board = [(15.1, 7.5), (15.3, 7.6), (10.5, 10.4), (10.3, 10.3)];
    prism(solid, &board, |_| 4.7, hull * 1.07);
    for side in [-5.2, 5.2] {
        lamp(solid, Vec3::new(15.7, side, 7.5), 0.5, hull * 0.85);
    }
    // The driver on the left, the grille of the engine on the right.
    hatch(solid, Vec3::new(7.6, 3.3, 10.6), 1.3, hull * 0.92);
    solid.block(Vec3::new(7.4, -2.6, 10.66), Vec3::new(1.6, 2.0, 0.07), dark);
    solid.block(
        Vec3::new(-9.6, 0.0, 10.66),
        Vec3::new(3.3, 3.2, 0.07),
        hull * 0.93,
    );
    // The ramp behind, between two boxes.
    solid.block(Vec3::new(-15.6, 0.0, 7.4), Vec3::new(0.15, 4.4, 2.9), hull * 0.92);
    solid.block(
        Vec3::new(-15.72, 1.4, 7.2),
        Vec3::new(0.08, 1.2, 2.1),
        hull * 0.84,
    );
    for side in [-5.7, 5.7] {
        solid.block(
            Vec3::new(-16.0, side, 8.4),
            Vec3::new(0.55, 0.85, 1.5),
            hull * 0.9,
        );
    }
    solid.within(Transform::from_xyz(-0.4, -0.6, 0.0), |solid| {
        let pivot = Vec3::new(-0.5, 0.0, 10.6);
        turret_ring(solid, pivot, 3.6, dark);
        solid.turning(pivot, |solid| bradley_turret(solid, palette));
    });
}

fn bradley_turret(solid: &mut Solid, palette: &Palette) {
    let (hull, paint, dark) = (
        palette.hull,
        Tone::Turret.color(palette),
        Tone::Dark.color(palette),
    );
    let layers: [(f32, &[(f32, f32)]); 2] = [
        (10.6, &[(-4.6, 3.4), (-3.0, 4.2), (1.6, 4.2), (3.7, 2.6)]),
        (14.0, &[(-4.4, 3.1), (-2.8, 3.8), (1.2, 3.8), (2.9, 2.4)]),
    ];
    stack(solid, &layers, paint);
    // The thin gun, in its sleeve.
    solid.block(Vec3::new(3.5, 0.0, 12.4), Vec3::new(0.6, 1.2, 0.8), paint * 0.9);
    let sleeves = [(0.0, 3.2, 0.44), (7.7, 8.5, 0.36)];
    barrel(solid, Vec3::new(4.0, 0.0, 12.4), 8.5, 0.24, &sleeves, hull * 0.72);
    // The box of the missiles, on the left.
    solid.block(Vec3::new(-1.0, 4.95, 12.7), Vec3::new(2.4, 0.75, 1.15), dark);
    for lift in [12.15, 13.25] {
        let mouth = Vec3::new(1.4, 4.95, lift);
        drum(solid, mouth, mouth + Vec3::X * 0.06, 0.42, 8, POLYMER);
    }
    cupola(solid, Vec3::new(-1.8, -1.7, 14.0), 1.2, paint * 0.95);
    hatch(solid, Vec3::new(-1.8, 1.7, 14.0), 1.1, paint * 0.92);
    solid.block(Vec3::new(1.2, 1.7, 14.3), Vec3::new(0.8, 0.7, 0.35), paint * 0.9);
    for side in [-1.0, 1.0] {
        smoke(
            solid,
            Vec3::new(2.6, side * 3.3, 11.4),
            Vec3::Y * side,
            paint * 0.85,
        );
        aerial(solid, Vec3::new(-3.9, side * 2.6, 14.0), 5.5);
    }
    // The packs of the section, tied behind the turret.
    bundle(solid, Vec3::new(-5.3, 0.0, 11.5), 2.4, 0.8, BAGS);
    bundle(solid, Vec3::new(-5.2, 0.4, 12.9), 1.8, 0.65, OLIVE);
}

/// The Shilka: a wide box of a turret, four thin guns that look up, a dish behind.
pub fn shilka(solid: &mut Solid, palette: &Palette) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    chassis(solid, palette, (-14.5, 13.5, 4.2), (4.4, 6.7), (6, 1.4));
    let deck = [
        (-14.5, 4.0),
        (12.2, 4.0),
        (15.0, 5.6),
        (14.8, 6.2),
        (11.2, 8.2),
        (-14.5, 8.2),
    ];
    prism(solid, &deck, |_| 6.9, hull);
    for side in [-1.0, 1.0] {
        solid.block(Vec3::new(-9.6, side * 6.95, 6.6), Vec3::new(2.6, 0.1, 0.9), dark);
        lamp(solid, Vec3::new(13.4, side * 5.4, 7.45), 0.5, hull * 0.85);
    }
    hatch(solid, Vec3::new(10.2, 3.0, 8.2), 1.1, hull * 0.92);
    let pivot = Vec3::new(-1.5, 0.0, 8.2);
    turret_ring(solid, pivot, 5.2, dark);
    solid.turning(pivot, |solid| shilka_turret(solid, palette));
}

fn shilka_turret(solid: &mut Solid, palette: &Palette) {
    let (paint, dark) = (Tone::Turret.color(palette), Tone::Dark.color(palette));
    let layers: [(f32, &[(f32, f32)]); 2] = [
        (8.3, &[(-9.0, 5.7), (4.6, 5.7), (7.0, 3.4)]),
        (12.4, &[(-9.0, 5.4), (4.2, 5.4), (5.4, 3.2)]),
    ];
    stack(solid, &layers, paint);
    solid.block(Vec3::new(6.0, 0.0, 10.5), Vec3::new(0.5, 2.1, 1.5), dark);
    // The four guns, each one in the sleeve that cools it.
    solid.within(raised(Vec3::new(4.4, 0.0, 10.6), 0.58), |solid| {
        solid.block(
            Vec3::new(0.4, 0.0, 0.0),
            Vec3::new(1.6, 1.5, 0.95),
            GUNMETAL * 1.1,
        );
        for (y, z) in [(-0.7, 0.42), (0.7, 0.42), (-0.7, -0.42), (0.7, -0.42)] {
            let at = |far: f32| Vec3::new(far, y, z);
            drum(solid, at(1.6), at(5.4), 0.33, 8, GUNMETAL * 1.3);
            drum(solid, at(5.4), at(9.4), 0.17, 6, GUNMETAL);
            taper(solid, (at(9.4), 0.17), (at(10.1), 0.32), 6, GUNMETAL);
        }
    });
    // The dish of the radar, on its mast.
    let mast = Vec3::new(-6.4, 0.0, 12.4);
    drum(solid, mast, mast + Vec3::Z * 2.4, 0.36, 8, GUNMETAL * 1.2);
    solid.within(raised(mast + Vec3::Z * 3.0, 0.3), |solid| {
        solid.ball(Vec3::ZERO, Vec3::new(0.6, 2.3, 1.9), 0.0, 10, paint * 0.95);
        solid.bar((Vec3::ZERO, 0.14), (Vec3::X * 1.5, 0.14), 4, GUNMETAL);
        solid.block(Vec3::X * 1.5, Vec3::splat(0.25), GUNMETAL);
    });
    cupola(solid, Vec3::new(-1.6, 2.7, 12.4), 1.25, paint * 0.95);
    hatch(solid, Vec3::new(-1.6, -2.7, 12.4), 1.1, paint * 0.92);
    for side in [-1.0, 1.0] {
        solid.block(
            Vec3::new(-4.0, side * 5.75, 10.0),
            Vec3::new(3.4, 0.2, 1.2),
            paint * 0.9,
        );
    }
    aerial(solid, Vec3::new(-8.2, -4.6, 12.4), 5.5);
}
