//! The truck and the half-track that the Americans gave to the French.

use bevy::prelude::*;

use super::forms::{aim, brick, slab, taper};
use super::tanks::heavy_gun;
use super::{BLUED, CANVAS, GLASS};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::figures::statues::Engine;
use crate::figures::statues::kits::parts::{tracks, tyres};
use crate::solid::Solid;

/// A lamp on each mudguard.
fn lamps(solid: &mut Solid, at: Vec3) {
    for side in [-1.0, 1.0] {
        solid.ball(
            Vec3::new(at.x, side * at.y, at.z),
            Vec3::splat(0.55),
            0.0,
            6,
            GLASS,
        );
    }
}

/// The slats in front of a radiator.
fn grille(solid: &mut Solid, x: f32, (low, high): (f32, f32), half: f32, color: Vec3) {
    for slat in 0..5u8 {
        let z = low + (high - low) * f32::from(slat) / 5.0;
        brick(
            solid,
            Vec3::new(x, -half, z),
            Vec3::new(x + 0.2, half, z + 0.3),
            color,
        );
    }
}

/// The GMC with six wheels: a long bonnet, a cab, a body of planks under its canvas.
pub fn truck(solid: &mut Solid, engine: &Engine) {
    let palette = engine.palette;
    let (hull, dark, canvas) = (
        palette.hull,
        Tone::Dark.color(palette),
        Tone::Canvas.color(palette),
    );
    tyres(solid, palette, (9.4, 4.2), 2.7, 0.8);
    for x in [-5.2, -11.0] {
        tyres(solid, palette, (x, 3.9), 2.7, 1.2);
    }
    brick(
        solid,
        Vec3::new(-15.0, -2.2, 3.3),
        Vec3::new(13.8, 2.2, 4.4),
        dark,
    );
    // The body: a floor, planks on stakes, a canvas on hoops, open at the back.
    brick(solid, Vec3::new(-15.0, -4.9, 4.4), Vec3::new(2.3, 4.9, 5.0), hull);
    for way in [-1.0, 1.0] {
        let far = |y: f32| way * y;
        brick(
            solid,
            Vec3::new(-15.0, far(4.6), 5.0),
            Vec3::new(2.3, far(4.9), 7.4),
            hull * 0.95,
        );
        for stake in 0..5u8 {
            let x = -14.6 + 4.0 * f32::from(stake);
            brick(
                solid,
                Vec3::new(x, far(4.85), 4.6),
                Vec3::new(x + 0.5, far(5.1), 7.5),
                hull * 0.75,
            );
        }
    }
    let hoop = |x: f32, grow: f32| {
        [
            (-4.8, 7.2),
            (4.8, 7.2),
            (4.8, 11.4),
            (3.4, 13.0),
            (0.0, 13.6),
            (-3.4, 13.0),
            (-4.8, 11.4),
        ]
        .map(|(y, z): (f32, f32)| Vec3::new(x, y * grow, 7.2 + (z - 7.2) * grow))
    };
    solid.between(&hoop(-14.6, 1.0), &hoop(1.9, 1.0), canvas);
    for x in [-14.8, -10.6, -6.4, -2.2, 1.8] {
        solid.between(&hoop(x, 1.025), &hoop(x + 0.35, 1.025), canvas * 0.82);
    }
    brick(
        solid,
        Vec3::new(-14.75, -4.0, 7.5),
        Vec3::new(-14.55, 4.0, 12.2),
        canvas * 0.4,
    );
    brick(
        solid,
        Vec3::new(-15.2, -4.9, 5.0),
        Vec3::new(-14.95, 4.9, 7.4),
        hull * 0.85,
    );
    truck_front(solid, palette);
}

/// The cab, the bonnet and the mudguards of the truck.
fn truck_front(solid: &mut Solid, palette: &Palette) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    let cab = [(3.0, 4.4), (8.0, 4.4), (8.0, 9.4), (7.0, 12.4), (3.0, 12.4)];
    slab(solid, &cab, (0.0, 4.3), hull);
    let pane = [(8.0, 9.7), (8.14, 9.74), (7.34, 12.1), (7.2, 12.06)];
    for way in [-1.0, 1.0] {
        slab(solid, &pane, (way * 2.05, 1.75), GLASS);
        brick(
            solid,
            Vec3::new(4.0, way * 4.25, 9.8),
            Vec3::new(6.6, way * 4.38, 11.8),
            GLASS,
        );
        // A step under the door, a mudguard over the wheel.
        brick(
            solid,
            Vec3::new(3.2, way * 4.3, 3.6),
            Vec3::new(6.4, way * 5.1, 3.9),
            dark,
        );
        let guard = [
            (6.5, 4.4),
            (12.9, 4.6),
            (12.9, 5.0),
            (11.4, 6.0),
            (7.7, 6.0),
            (6.5, 5.0),
        ];
        slab(solid, &guard, (way * 4.1, 1.05), hull * 0.92);
    }
    let bonnet = [(8.0, 4.6), (13.8, 4.6), (14.0, 7.6), (8.0, 8.8)];
    taper(solid, &bonnet, (3.1, 2.7), hull);
    brick(
        solid,
        Vec3::new(14.0, -2.6, 4.9),
        Vec3::new(14.1, 2.6, 7.5),
        dark * 0.7,
    );
    grille(solid, 14.1, (5.0, 7.4), 2.7, hull * 0.9);
    lamps(solid, Vec3::new(12.6, 4.0, 6.5));
    brick(solid, Vec3::new(14.4, -4.9, 3.5), Vec3::new(15.0, 4.9, 4.5), dark);
    // A can of petrol on the step, a spare wheel under the body.
    brick(
        solid,
        Vec3::new(3.6, -5.0, 3.9),
        Vec3::new(4.8, -4.4, 5.6),
        hull * 0.75,
    );
    solid.wheel(Vec3::new(-0.6, 4.3, 3.2), 2.2, 0.5, Tone::Tyre.color(palette));
}

/// The American half-track: an armoured bonnet with a roller in front, an open body, tracks under
/// it, a machine gun on a post.
pub fn half_track(solid: &mut Solid, engine: &Engine) {
    let palette = engine.palette;
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    tracks(solid, palette, (-13.5, 0.5, 4.0), (3.4, 5.2), (4, 1.25));
    for (x, z, radius) in [(-11.9, 2.5, 1.3), (-1.0, 2.7, 1.45)] {
        for side in [-5.2, 5.2] {
            solid.wheel(Vec3::new(x, side, z), radius, 0.3, hull * 0.6);
        }
    }
    tyres(solid, palette, (9.0, 4.4), 2.5, 0.8);
    brick(
        solid,
        Vec3::new(-13.5, -3.4, 2.4),
        Vec3::new(13.4, 3.4, 4.3),
        dark,
    );
    // The body: a floor and three walls, with racks for mines along the sides.
    brick(
        solid,
        Vec3::new(-14.0, -4.9, 4.2),
        Vec3::new(7.0, 4.9, 4.7),
        hull * 0.7,
    );
    brick(
        solid,
        Vec3::new(-14.0, -4.9, 4.2),
        Vec3::new(-13.7, 4.9, 9.8),
        hull,
    );
    for way in [-1.0, 1.0] {
        let far = |y: f32| way * y;
        brick(
            solid,
            Vec3::new(-14.0, far(4.6), 4.2),
            Vec3::new(3.4, far(4.9), 9.8),
            hull,
        );
        brick(
            solid,
            Vec3::new(3.4, far(4.6), 4.2),
            Vec3::new(7.0, far(4.9), 8.6),
            hull * 0.96,
        );
        brick(
            solid,
            Vec3::new(-12.5, far(4.9), 6.0),
            Vec3::new(2.0, far(5.5), 7.2),
            hull * 0.82,
        );
        brick(
            solid,
            Vec3::new(-13.0, far(2.6), 4.7),
            Vec3::new(2.6, far(4.6), 6.4),
            dark,
        );
        // A mudguard over each front wheel.
        let guard = [
            (6.4, 5.3),
            (11.6, 5.3),
            (12.9, 4.3),
            (13.1, 4.5),
            (11.7, 5.6),
            (6.4, 5.6),
        ];
        slab(solid, &guard, (way * 4.4, 1.0), hull * 0.92);
    }
    // The plate before the driver, the bonnet and its shutters, the roller.
    let plate = [(6.9, 8.4), (7.2, 8.4), (5.9, 10.6), (5.6, 10.6)];
    slab(solid, &plate, (0.0, 4.9), hull);
    for side in [-2.4, 2.4] {
        brick(
            solid,
            Vec3::new(6.3, side - 1.3, 9.3),
            Vec3::new(6.9, side + 1.3, 9.8),
            dark * 0.6,
        );
    }
    let bonnet = [(7.0, 4.6), (13.6, 4.6), (13.8, 7.4), (7.0, 8.3)];
    taper(solid, &bonnet, (3.4, 3.0), hull);
    grille(solid, 13.8, (4.9, 7.2), 3.0, hull * 0.72);
    lamps(solid, Vec3::new(12.2, 4.3, 6.2));
    solid.bar(
        (Vec3::new(14.9, -3.4, 3.7), 0.85),
        (Vec3::new(14.9, 3.4, 3.7), 0.85),
        8,
        dark,
    );
    for side in [-3.6, 3.6] {
        brick(
            solid,
            Vec3::new(13.4, side - 0.2, 3.3),
            Vec3::new(15.0, side + 0.2, 4.1),
            dark,
        );
    }
    half_track_crew(solid, palette);
}

/// The men aboard, from the chest up, and their machine gun.
fn half_track_crew(solid: &mut Solid, palette: &Palette) {
    for (x, y, lift) in [(-8.5, -2.8, 0.0), (-4.5, 2.8, 0.0), (4.9, 2.4, -1.0)] {
        let seat = Vec3::new(x, y, 6.4 + lift);
        solid.bar((seat, 1.2), (seat + Vec3::Z * 2.6, 1.1), 8, palette.cloth);
        let head = seat + Vec3::new(0.2, 0.0, 4.1);
        solid.ball(head, Vec3::new(0.95, 0.9, 1.1), 0.0, 8, palette.skin);
        solid.ball(
            head + Vec3::Z * 0.45,
            Vec3::new(1.25, 1.2, 1.0),
            1.0,
            8,
            palette.hat(),
        );
        solid.cone(head + Vec3::Z * 0.35, 2.1, 0.3, 10, palette.hat());
    }
    solid.bar(
        (Vec3::new(-0.6, 0.0, 4.7), 0.3),
        (Vec3::new(-0.6, 0.0, 11.7), 0.24),
        6,
        BLUED,
    );
    heavy_gun(solid, Vec3::new(-2.6, 0.0, 11.8), Vec3::new(3.8, 0.0, 12.4));
    brick(
        solid,
        Vec3::new(-1.6, 0.3, 11.2),
        Vec3::new(-0.4, 1.0, 12.1),
        palette.hull * 0.75,
    );
    // What they carry: packs on a rack, a rolled canvas at the back.
    solid.within(
        aim(Vec3::new(-14.4, -4.0, 8.6), Vec3::new(-14.4, 4.0, 8.6)),
        |solid| {
            solid.bar((Vec3::ZERO, 0.7), (Vec3::X * 8.0, 0.7), 6, CANVAS * 0.8);
        },
    );
    for x in [-10.5, -6.0] {
        brick(
            solid,
            Vec3::new(x, 5.5, 6.2),
            Vec3::new(x + 2.2, 6.3, 8.0),
            CANVAS * 0.75,
        );
    }
}
