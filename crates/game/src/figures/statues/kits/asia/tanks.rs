//! The tracked machines of the Americans, and of those they armed.

use bevy::prelude::*;

use super::forms::{brick, deck, drum, slab, taper, wire};
use super::{BLUED, CANVAS, GLASS};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::figures::statues::Engine;
use crate::figures::statues::kits::parts::tracks;
use crate::solid::Solid;

/// The wheels that carry the top of a track, the one that drives it and the one that stretches it:
/// each is where along the vehicle, how high and how large.
fn running_gear(
    solid: &mut Solid,
    palette: &Palette,
    outer: f32,
    rollers: &[f32],
    ends: [(f32, f32, f32); 2],
) {
    let (steel, lift) = (palette.hull * 0.6, ends[0].1.max(ends[1].1) + 0.9);
    for side in [-1.0, 1.0] {
        for &x in rollers {
            solid.wheel(Vec3::new(x, side * outer, lift), 0.5, 0.3, steel);
        }
        for (x, z, radius) in ends {
            let at = Vec3::new(x, side * outer, z);
            solid.wheel(at, radius, 0.3, steel);
            solid.wheel(at, 0.45 * radius, 0.5, palette.hull * 0.8);
        }
    }
}

/// A pair of lamps at the front, each under its guard.
fn lamps(solid: &mut Solid, at: Vec3, paint: Vec3) {
    for side in [-1.0, 1.0] {
        let lamp = Vec3::new(at.x, side * at.y, at.z);
        solid.ball(lamp, Vec3::splat(0.45), 0.0, 6, GLASS);
        let guard = [
            lamp + Vec3::new(-0.5, -0.6, -0.3),
            lamp + Vec3::new(0.2, -0.6, 0.7),
            lamp + Vec3::new(0.2, 0.6, 0.7),
            lamp + Vec3::new(-0.5, 0.6, -0.3),
        ];
        wire(solid, &guard, 0.09, 4, paint * 0.7);
    }
}

/// A heavy machine gun on a mount, from its grips to its muzzle.
pub fn heavy_gun(solid: &mut Solid, grips: Vec3, muzzle: Vec3) {
    let along = (muzzle - grips).normalize_or(Vec3::X);
    let body = grips + along * 2.2;
    solid.bar((grips, 0.42), (body, 0.42), 4, BLUED);
    solid.bar((body, 0.2), (muzzle, 0.17), 6, BLUED * 1.1);
    solid.bar((body, 0.3), (body + along * 1.4, 0.3), 6, BLUED * 1.2);
}

/// An aerial.
fn aerial(solid: &mut Solid, foot: Vec3, tall: f32) {
    solid.bar((foot, 0.22), (foot + Vec3::Z * 0.8, 0.18), 5, BLUED);
    solid.bar((foot, 0.07), (foot + Vec3::new(-0.6, 0.0, tall), 0.05), 4, BLUED);
}

/// The M24 Chaffee: a low hull with a long sloped front, a turret with flat sides, a thin gun.
pub fn chaffee(solid: &mut Solid, engine: &Engine) {
    let palette = engine.palette;
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    tracks(solid, palette, (-13.5, 12.5, 4.6), (4.4, 6.4), (5, 1.6));
    running_gear(
        solid,
        palette,
        6.4,
        &[-7.0, -0.5, 6.0],
        [(-11.9, 2.7, 1.3), (10.9, 3.1, 1.4)],
    );
    brick(
        solid,
        Vec3::new(-13.0, -4.4, 1.2),
        Vec3::new(11.5, 4.4, 4.4),
        hull * 0.6,
    );
    let side = [
        (-13.5, 4.3),
        (10.5, 4.3),
        (13.8, 5.6),
        (8.0, 8.8),
        (-11.0, 8.8),
        (-13.5, 7.6),
    ];
    taper(solid, &side, (6.5, 5.6), hull);
    for way in [-1.0, 1.0] {
        // A guard along each track, and the boxes of the crew over it.
        let far = |y: f32| way * y;
        brick(
            solid,
            Vec3::new(-13.6, far(6.0), 4.9),
            Vec3::new(11.4, far(6.9), 5.2),
            hull * 0.85,
        );
        brick(
            solid,
            Vec3::new(-10.5, far(6.0), 5.2),
            Vec3::new(-5.5, far(6.8), 6.3),
            hull * 0.9,
        );
    }
    // The grilles of the engine, the hatches of the two men in front, the gun in the bow.
    for y in [-4.6, 0.4] {
        brick(
            solid,
            Vec3::new(-11.4, y, 8.8),
            Vec3::new(-7.4, y + 4.2, 8.95),
            dark,
        );
    }
    for y in [-2.9, 2.9] {
        let hatch = Vec3::new(5.6, y, 8.8);
        drum(
            solid,
            (hatch, 1.4),
            (hatch + Vec3::Z * 0.18, 1.3),
            10,
            hull * 0.92,
        );
    }
    solid.ball(Vec3::new(11.0, -3.2, 7.1), Vec3::splat(0.6), 0.0, 6, hull * 0.9);
    let bow_gun = (Vec3::new(11.0, -3.2, 7.1), Vec3::new(13.2, -3.2, 6.9));
    solid.bar((bow_gun.0, 0.17), (bow_gun.1, 0.15), 5, BLUED);
    lamps(solid, Vec3::new(11.4, 5.0, 7.5), hull);
    solid.bar(
        (Vec3::new(-13.9, -3.6, 6.6), 0.55),
        (Vec3::new(-13.9, 3.6, 6.6), 0.55),
        6,
        dark,
    );
    // Tools along the left side.
    solid.bar(
        (Vec3::new(-6.0, 6.5, 7.4), 0.16),
        (Vec3::new(1.5, 6.5, 7.4), 0.16),
        4,
        CANVAS * 0.7,
    );
    brick(solid, Vec3::new(1.2, 6.3, 7.0), Vec3::new(2.4, 6.6, 7.8), BLUED);
    let ring = Vec3::new(-0.5, 0.0, 8.7);
    drum(solid, (ring, 4.0), (ring + Vec3::Z * 0.3, 4.0), 12, dark);
    solid.turning(ring, |solid| chaffee_turret(solid, palette));
}

fn chaffee_turret(solid: &mut Solid, palette: &Palette) {
    let (hull, turret) = (palette.hull, Tone::Turret.color(palette));
    let plan = [
        (-7.6, -3.7),
        (2.4, -4.3),
        (4.4, -2.5),
        (4.4, 2.5),
        (2.4, 4.3),
        (-7.6, 3.7),
    ];
    deck(solid, &plan, (8.95, 12.2), (Vec2::new(-1.5, 0.0), 0.84), turret);
    solid.ball(
        Vec3::new(4.5, 0.0, 10.6),
        Vec3::new(1.1, 2.3, 1.25),
        0.0,
        8,
        turret * 0.9,
    );
    solid.bar(
        (Vec3::new(5.0, 0.0, 10.6), 0.5),
        (Vec3::new(13.7, 0.0, 10.7), 0.42),
        8,
        hull * 0.72,
    );
    drum(
        solid,
        (Vec3::new(13.5, 0.0, 10.7), 0.52),
        (Vec3::new(14.0, 0.0, 10.7), 0.52),
        8,
        hull * 0.6,
    );
    // The cupola of the commander on the right, a flat hatch on the left.
    let cupola = Vec3::new(-2.4, -1.8, 12.2);
    drum(
        solid,
        (cupola, 1.3),
        (cupola + Vec3::Z * 0.65, 1.2),
        10,
        turret * 0.95,
    );
    solid.ball(cupola + Vec3::Z * 0.65, Vec3::new(1.2, 1.2, 0.35), 1.0, 8, turret);
    let hatch = Vec3::new(-1.6, 1.9, 12.2);
    drum(
        solid,
        (hatch, 1.1),
        (hatch + Vec3::Z * 0.14, 1.05),
        10,
        turret * 0.9,
    );
    // The machine gun against aircraft, behind them, and the rolled cover at the back.
    solid.bar(
        (Vec3::new(-6.2, 0.0, 12.2), 0.16),
        (Vec3::new(-6.2, 0.0, 13.7), 0.16),
        5,
        BLUED,
    );
    heavy_gun(solid, Vec3::new(-7.6, 0.0, 13.8), Vec3::new(-2.6, 0.0, 14.1));
    brick(
        solid,
        Vec3::new(-6.6, 0.3, 13.2),
        Vec3::new(-5.4, 1.0, 14.0),
        hull * 0.75,
    );
    solid.bar(
        (Vec3::new(-8.1, -2.6, 10.6), 0.6),
        (Vec3::new(-8.1, 2.6, 10.6), 0.6),
        6,
        CANVAS * 0.8,
    );
    aerial(solid, Vec3::new(-6.6, 2.8, 12.1), 7.0);
}

/// The M48 Patton: a hull like a boat, a round turret that overhangs, a long gun.
pub fn patton(solid: &mut Solid, engine: &Engine) {
    let palette = engine.palette;
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    tracks(solid, palette, (-16.5, 15.5, 5.4), (4.9, 7.6), (6, 1.7));
    running_gear(
        solid,
        palette,
        7.6,
        &[-11.0, -6.0, -1.0, 4.0, 9.0],
        [(-14.8, 3.3, 1.5), (13.8, 3.0, 1.4)],
    );
    brick(
        solid,
        Vec3::new(-15.5, -4.9, 1.4),
        Vec3::new(11.5, 4.9, 5.6),
        hull * 0.6,
    );
    let side = [(-15.6, 5.4), (12.0, 5.4), (12.0, 8.9), (-15.0, 8.9)];
    taper(solid, &side, (5.9, 5.5), hull);
    solid.ball(
        Vec3::new(11.6, 0.0, 6.4),
        Vec3::new(4.4, 5.75, 2.5),
        0.0,
        12,
        hull,
    );
    for way in [-1.0, 1.0] {
        // A mudguard over each track, with its boxes.
        let far = |y: f32| way * y;
        brick(
            solid,
            Vec3::new(-16.2, far(4.9), 5.4),
            Vec3::new(14.6, far(7.8), 5.65),
            hull * 0.9,
        );
        brick(
            solid,
            Vec3::new(-9.5, far(5.9), 5.65),
            Vec3::new(-2.5, far(7.6), 6.9),
            hull * 0.88,
        );
        brick(
            solid,
            Vec3::new(1.5, far(5.9), 5.65),
            Vec3::new(8.0, far(7.6), 6.7),
            hull * 0.94,
        );
        // The grilles of the engine.
        brick(
            solid,
            Vec3::new(-14.4, far(0.6), 9.5),
            Vec3::new(-6.8, far(4.6), 9.64),
            dark,
        );
    }
    brick(
        solid,
        Vec3::new(-15.2, -5.0, 8.9),
        Vec3::new(-6.0, 5.0, 9.5),
        hull * 0.95,
    );
    brick(
        solid,
        Vec3::new(-15.85, -4.2, 6.2),
        Vec3::new(-15.5, 4.2, 8.6),
        dark,
    );
    lamps(solid, Vec3::new(13.2, 4.0, 8.0), hull);
    let ring = Vec3::new(0.0, 0.0, 8.9);
    drum(solid, (ring, 4.8), (ring + Vec3::Z * 0.6, 4.8), 12, hull * 0.66);
    solid.turning(ring, |solid| patton_turret(solid, palette));
}

fn patton_turret(solid: &mut Solid, palette: &Palette) {
    let (hull, turret) = (palette.hull, Tone::Turret.color(palette));
    solid.ball(
        Vec3::new(0.0, 0.0, 10.4),
        Vec3::new(7.0, 5.8, 3.4),
        0.75,
        14,
        turret,
    );
    solid.ball(
        Vec3::new(-5.2, 0.0, 10.6),
        Vec3::new(4.2, 4.2, 2.6),
        0.75,
        12,
        turret,
    );
    for side in [-5.5, 5.5] {
        solid.ball(
            Vec3::new(1.5, side, 11.7),
            Vec3::new(0.9, 0.6, 0.75),
            0.0,
            6,
            turret,
        );
    }
    // The gun under its canvas, with its fat sleeve and the bar across its mouth.
    let canvas = hull.lerp(CANVAS, 0.35) * 0.85;
    solid.ball(
        Vec3::new(6.0, 0.0, 11.5),
        Vec3::new(1.7, 2.6, 1.7),
        0.0,
        8,
        canvas,
    );
    solid.bar(
        (Vec3::new(6.5, 0.0, 11.6), 0.6),
        (Vec3::new(18.8, 0.0, 11.8), 0.5),
        10,
        hull * 0.72,
    );
    drum(
        solid,
        (Vec3::new(16.0, 0.0, 11.76), 0.86),
        (Vec3::new(17.7, 0.0, 11.78), 0.86),
        10,
        hull * 0.72,
    );
    solid.bar(
        (Vec3::new(18.8, -1.0, 11.8), 0.55),
        (Vec3::new(18.8, 1.0, 11.8), 0.55),
        8,
        hull * 0.6,
    );
    // The searchlight over the gun.
    brick(
        solid,
        Vec3::new(4.9, -1.4, 12.6),
        Vec3::new(6.5, 1.4, 14.5),
        hull * 0.6,
    );
    brick(
        solid,
        Vec3::new(6.5, -1.2, 12.8),
        Vec3::new(6.62, 1.2, 14.3),
        GLASS,
    );
    // The cupola of the commander with its machine gun, the hatch of the loader.
    let cupola = Vec3::new(-1.5, -2.3, 13.0);
    drum(
        solid,
        (cupola, 1.6),
        (cupola + Vec3::Z * 1.7, 1.45),
        10,
        turret * 0.95,
    );
    solid.ball(
        cupola + Vec3::Z * 1.7,
        Vec3::new(1.45, 1.45, 0.55),
        1.0,
        8,
        turret,
    );
    let gun = (
        cupola + Vec3::new(1.2, 0.0, 1.1),
        cupola + Vec3::new(4.6, 0.0, 1.3),
    );
    solid.bar((gun.0, 0.2), (gun.1, 0.16), 5, BLUED);
    let hatch = Vec3::new(-1.0, 2.5, 13.1);
    drum(
        solid,
        (hatch, 1.25),
        (hatch + Vec3::Z * 0.3, 1.15),
        10,
        turret * 0.9,
    );
    // A rail around the back, and what the crew ties to it.
    let rail = [
        Vec3::new(-7.4, -4.0, 10.3),
        Vec3::new(-10.3, -3.0, 10.3),
        Vec3::new(-10.3, 3.0, 10.3),
        Vec3::new(-7.4, 4.0, 10.3),
    ];
    wire(solid, &rail, 0.15, 4, hull * 0.6);
    solid.bar(
        (Vec3::new(-9.6, -2.5, 10.9), 0.62),
        (Vec3::new(-9.6, 2.5, 10.9), 0.62),
        6,
        CANVAS * 0.8,
    );
    brick(
        solid,
        Vec3::new(-9.9, -3.4, 9.6),
        Vec3::new(-9.0, -2.0, 10.2),
        hull * 0.75,
    );
    aerial(solid, Vec3::new(-6.4, -3.0, 11.9), 7.5);
}

/// The M113: an aluminium box on tracks, with the shields that its crews added in Vietnam.
pub fn carrier(solid: &mut Solid, engine: &Engine) {
    let palette = engine.palette;
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    tracks(solid, palette, (-13.0, 12.5, 4.0), (4.5, 6.4), (5, 1.45));
    running_gear(solid, palette, 6.4, &[], [(-11.5, 2.3, 1.1), (10.9, 2.9, 1.2)]);
    brick(
        solid,
        Vec3::new(-13.0, -4.5, 1.3),
        Vec3::new(11.5, 4.5, 4.0),
        hull * 0.6,
    );
    let side = [
        (-13.5, 3.9),
        (10.6, 3.9),
        (13.9, 5.9),
        (10.4, 10.2),
        (-13.5, 10.2),
    ];
    slab(solid, &side, (0.0, 6.5), hull);
    // The board that keeps the water off when it swims, folded on the bow.
    let board = [(10.75, 10.0), (13.75, 6.35), (14.0, 6.55), (11.0, 10.2)];
    slab(solid, &board, (0.0, 5.2), hull * 0.88);
    lamps(solid, Vec3::new(11.6, 5.7, 9.6), hull);
    // On the roof: the hatch of the driver, the grille of the engine, the large hatch at the back.
    let hatch = Vec3::new(8.0, 3.4, 10.2);
    drum(solid, (hatch, 1.5), (hatch + Vec3::Z * 0.2, 1.4), 10, hull * 0.92);
    brick(
        solid,
        Vec3::new(5.6, -5.6, 10.2),
        Vec3::new(9.8, -1.6, 10.34),
        dark,
    );
    brick(
        solid,
        Vec3::new(-12.2, -3.8, 10.2),
        Vec3::new(-3.4, 3.8, 10.38),
        hull * 0.92,
    );
    solid.bar(
        (Vec3::new(4.6, -5.9, 10.2), 0.3),
        (Vec3::new(4.6, -5.9, 11.2), 0.3),
        5,
        dark,
    );
    // The ramp at the back, with its door.
    brick(
        solid,
        Vec3::new(-13.8, -5.4, 4.4),
        Vec3::new(-13.5, 5.4, 9.8),
        hull * 0.9,
    );
    brick(
        solid,
        Vec3::new(-13.95, -3.4, 5.0),
        Vec3::new(-13.8, -0.6, 9.2),
        hull * 0.8,
    );
    carrier_guns(solid, palette);
    // Packs and a rolled cover along the sides of the roof.
    solid.bar(
        (Vec3::new(-11.0, -5.6, 10.7), 0.55),
        (Vec3::new(-7.0, -5.6, 10.7), 0.55),
        6,
        CANVAS * 0.8,
    );
    brick(
        solid,
        Vec3::new(-2.6, 4.6, 10.2),
        Vec3::new(0.2, 6.2, 11.3),
        hull * 0.72,
    );
    aerial(solid, Vec3::new(-12.4, 5.6, 10.2), 8.0);
}

/// The guns of an M113: the heavy one turns with its cupola, a lighter one looks out of each side.
fn carrier_guns(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    let ring = Vec3::new(1.6, 0.0, 10.2);
    drum(
        solid,
        (ring, 2.15),
        (ring + Vec3::Z * 0.25, 2.15),
        12,
        hull * 0.66,
    );
    solid.turning(ring, |solid| carrier_cupola(solid, palette));
    for way in [-1.0, 1.0] {
        let far = |y: f32| way * y;
        brick(
            solid,
            Vec3::new(-6.2, far(4.9), 11.0),
            Vec3::new(-3.8, far(5.1), 12.8),
            hull,
        );
        let post = (Vec3::new(-5.0, far(4.6), 10.3), Vec3::new(-5.0, far(4.6), 11.9));
        solid.bar((post.0, 0.18), (post.1, 0.18), 5, BLUED);
        let (grips, muzzle) = (Vec3::new(-5.0, far(3.8), 12.0), Vec3::new(-5.0, far(7.6), 12.2));
        solid.bar((grips, 0.3), (grips.lerp(muzzle, 0.45), 0.3), 4, BLUED);
        solid.bar((grips, 0.14), (muzzle, 0.12), 5, BLUED * 1.1);
    }
}

/// The cupola of an M113, its open hatch, its gunner from the chest up, his gun and his shield.
fn carrier_cupola(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    let cupola = Vec3::new(1.6, 0.0, 10.2);
    drum(
        solid,
        (cupola, 2.0),
        (cupola + Vec3::Z * 0.8, 1.85),
        12,
        hull * 0.95,
    );
    brick(
        solid,
        Vec3::new(-0.7, -1.4, 11.0),
        Vec3::new(-0.4, 1.4, 12.9),
        hull * 0.9,
    );
    let chest = (Vec3::new(1.4, 0.0, 10.8), Vec3::new(1.5, 0.0, 12.2));
    solid.bar((chest.0, 1.15), (chest.1, 1.05), 8, palette.cloth);
    let head = Vec3::new(1.7, 0.0, 13.5);
    solid.ball(head, Vec3::new(0.95, 0.9, 1.05), 0.0, 8, palette.skin);
    let helmet = Tone::Crew.color(palette);
    solid.ball(head + Vec3::Z * 0.1, Vec3::new(1.3, 1.25, 1.25), 1.0, 10, helmet);
    let post = (Vec3::new(3.3, 0.0, 11.0), Vec3::new(3.3, 0.0, 12.4));
    solid.bar((post.0, 0.2), (post.1, 0.2), 5, BLUED);
    heavy_gun(solid, Vec3::new(2.4, 0.0, 12.6), Vec3::new(8.8, 0.0, 12.9));
    for way in [-1.0, 1.0] {
        // A plate on each side of the gun, and a wing that comes back.
        let far = |y: f32| way * y;
        brick(
            solid,
            Vec3::new(4.0, far(0.4), 11.5),
            Vec3::new(4.2, far(1.9), 13.8),
            hull,
        );
        let wing = [(4.0, far(1.8)), (4.2, far(1.9)), (2.9, far(3.0)), (2.7, far(2.9))];
        deck(solid, &wing, (11.5, 13.8), (Vec2::ZERO, 1.0), hull);
    }
    brick(solid, Vec3::new(4.0, -1.9, 11.2), Vec3::new(4.2, 1.9, 11.9), hull);
}
