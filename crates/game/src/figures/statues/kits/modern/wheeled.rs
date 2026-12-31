//! The machines on wheels: the VAB, the AMX-10 RC and the Humvee.

use bevy::prelude::*;

use super::super::parts;
use super::fittings::{BAGS, aerial, barrel, bundle, crewman, cupola, hatch, heavy_gun, lamp, smoke};
use super::shape::{across, drum, frame, pane, prism, slab, stack};
use super::{GUNMETAL, OLIVE, POLYMER};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::solid::Solid;

/// A window or a shutter on both sides of a hull whose half width depends on the height.
pub fn side_panes(
    solid: &mut Solid,
    half: impl Fn(f32) -> f32,
    (from, to): (f32, f32),
    (low, high): (f32, f32),
    color: Vec3,
) {
    let left = [(from, low), (to, low), (to, high), (from, high)].map(|(x, z)| Vec3::new(x, half(z), z));
    let inside = Vec3::new(f32::midpoint(from, to), 0.0, low);
    pane(solid, left, inside, 1.0, color);
    pane(solid, left.map(across), inside, 1.0, color);
}

/// Two windows side by side on a sloping front, from its foot to its top.
pub fn windscreen(
    solid: &mut Solid,
    (foot, top): (Vec3, Vec3),
    (from, to): (f32, f32),
    wide: f32,
    color: Vec3,
) {
    let long = (top - foot).length();
    solid.within(frame(foot, top - foot), |solid| {
        for side in [-1.0, 1.0] {
            let middle = Vec3::new(long * f32::midpoint(from, to), side * (wide / 2.0 + 0.2), 0.03);
            let half = Vec3::new(long * (to - from) / 2.0, wide / 2.0, 0.07);
            solid.block(middle, half, color);
        }
    });
}

/// The VAB: a tall box on four wheels, its sides folded like a boat, two windows in its nose.
pub fn vab(solid: &mut Solid, palette: &Palette) {
    let (hull, glass) = (palette.hull, Tone::Glass.color(palette));
    for x in [-8.6, 6.6] {
        parts::tyres(solid, palette, (x, 5.3), 2.7, 1.0);
    }
    let low = [(-14.0, 3.6), (10.8, 3.6), (14.6, 6.2), (14.3, 7.2), (-14.0, 7.2)];
    prism(solid, &low, |z| 4.3 + (z - 3.6) * 0.45, hull * 0.95);
    let high = [(-14.0, 7.2), (14.3, 7.2), (9.6, 11.2), (-14.0, 11.2)];
    let upper = |z: f32| 5.92 - (z - 7.2) * 0.25;
    prism(solid, &high, upper, hull);
    let (foot, top) = (Vec3::new(14.3, 0.0, 7.2), Vec3::new(9.6, 0.0, 11.2));
    windscreen(solid, (foot, top), (0.3, 0.74), 3.7, glass);
    // The armoured shutters, open over the windows.
    solid.within(frame(foot, top - foot), |solid| {
        for side in [-1.0, 1.0] {
            solid.block(
                Vec3::new(5.05, side * 2.05, 0.4),
                Vec3::new(0.5, 1.85, 0.07),
                hull * 0.88,
            );
        }
    });
    side_panes(solid, upper, (6.4, 9.2), (8.6, 10.3), glass);
    for from in [-11.2, -6.6, -2.0] {
        side_panes(solid, upper, (from, from + 2.4), (8.9, 10.3), hull * 0.86);
    }
    for side in [-1.0, 1.0] {
        lamp(solid, Vec3::new(14.6, side * 4.2, 6.75), 0.55, hull * 0.8);
        // The two doors behind, each with its window.
        solid.block(
            Vec3::new(-14.06, side * 2.25, 7.7),
            Vec3::new(0.1, 2.0, 2.8),
            hull * 0.92,
        );
        solid.block(
            Vec3::new(-14.2, side * 2.25, 9.5),
            Vec3::new(0.06, 0.9, 0.55),
            glass,
        );
        solid.block(
            Vec3::new(-7.4, side * 2.3, 11.24),
            Vec3::new(2.4, 1.6, 0.06),
            hull * 0.92,
        );
        aerial(solid, Vec3::new(-12.6, side * 4.0, 11.2), 6.0);
    }
    solid.block(Vec3::new(14.75, 0.0, 5.3), Vec3::new(0.2, 4.4, 0.35), hull * 0.75);
    // The exhaust, along the right of the roof.
    let pipe = |x: f32| Vec3::new(x, -4.4, 11.5);
    drum(solid, pipe(-10.0), pipe(1.0), 0.42, 8, GUNMETAL * 1.3);
    // The driver's hatch, and the gunner standing in his ring.
    hatch(solid, Vec3::new(7.2, 2.4, 11.2), 1.1, hull * 0.92);
    let ring = Vec3::new(3.2, -2.0, 11.2);
    drum(solid, ring, ring + Vec3::Z * 0.4, 1.6, 10, hull * 0.88);
    solid.turning(ring, |solid| {
        drum(
            solid,
            ring + Vec3::Z * 0.4,
            ring + Vec3::Z * 0.6,
            1.45,
            10,
            hull * 0.8,
        );
        crewman(solid, ring + Vec3::new(-0.4, 0.0, 0.6), palette);
        heavy_gun(solid, ring + Vec3::new(1.5, 0.0, 1.4));
        solid.block(
            ring + Vec3::new(1.9, 0.0, 1.75),
            Vec3::new(0.08, 1.1, 0.6),
            hull * 0.9,
        );
    });
}

/// The AMX-10 RC: six wheels, a low hull and a big turret with a long gun and its brake.
pub fn amx10(solid: &mut Solid, palette: &Palette) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    for x in [-9.6, -0.8, 8.0] {
        parts::tyres(solid, palette, (x, 5.9), 2.6, 1.0);
    }
    let low = [(-14.0, 3.4), (10.6, 3.4), (14.4, 5.4), (14.2, 6.0), (-14.0, 6.0)];
    prism(solid, &low, |_| 4.85, hull * 0.9);
    let high = [(-14.0, 5.6), (14.3, 5.6), (14.1, 6.2), (9.2, 8.2), (-14.0, 8.2)];
    prism(solid, &high, |_| 6.7, hull);
    hatch(solid, Vec3::new(7.6, 2.8, 8.2), 1.1, hull * 0.92);
    solid.block(Vec3::new(-10.4, 0.0, 8.24), Vec3::new(2.8, 4.2, 0.06), dark);
    for side in [-1.0, 1.0] {
        lamp(solid, Vec3::new(13.7, side * 5.2, 6.95), 0.5, hull * 0.8);
        // The plates to get out of the sand, and the cans of water.
        solid.block(
            Vec3::new(-2.6, side * 6.82, 6.95),
            Vec3::new(4.4, 0.1, 0.85),
            GUNMETAL * 1.5,
        );
        for x in [-13.2, -11.7] {
            solid.block(Vec3::new(x, side * 5.7, 8.85), Vec3::new(0.6, 0.45, 0.65), OLIVE);
        }
    }
    let pivot = Vec3::new(-0.8, 0.0, 8.2);
    drum(solid, pivot, pivot + Vec3::Z * 0.12, 4.2, 14, dark);
    solid.turning(pivot, |solid| amx10_turret(solid, palette));
}

fn amx10_turret(solid: &mut Solid, palette: &Palette) {
    let (hull, paint) = (palette.hull, Tone::Turret.color(palette));
    let layers: [(f32, &[(f32, f32)]); 3] = [
        (8.2, &[(-7.0, 4.0), (-5.0, 4.9), (2.0, 4.9), (5.6, 2.2)]),
        (10.2, &[(-7.2, 4.1), (-5.0, 5.0), (2.2, 5.0), (6.0, 2.2)]),
        (12.0, &[(-7.0, 3.7), (-5.0, 4.5), (0.5, 4.5), (3.2, 2.4)]),
    ];
    stack(solid, &layers, paint);
    solid.block(Vec3::new(6.0, 0.0, 10.0), Vec3::new(0.8, 1.3, 0.9), paint * 0.9);
    let sleeves = [(2.0, 2.3, 0.6), (5.6, 5.9, 0.6), (10.4, 12.0, 0.8)];
    barrel(
        solid,
        Vec3::new(6.6, 0.0, 10.0),
        12.0,
        0.47,
        &sleeves,
        hull * 0.74,
    );
    for slot in [17.4, 18.0] {
        let at = Vec3::new(slot, 0.0, 10.12);
        solid.block(at, Vec3::new(0.12, 0.84, 0.3), POLYMER);
    }
    // The chief and his sight on the right, the loader on the left, a lamp beside the gun.
    cupola(solid, Vec3::new(-2.2, -2.3, 12.0), 1.3, paint * 0.95);
    let sight = Vec3::new(0.6, -2.6, 12.0);
    drum(solid, sight, sight + Vec3::Z * 1.0, 0.55, 8, paint * 0.9);
    solid.block(
        sight + Vec3::new(0.5, 0.0, 0.7),
        Vec3::new(0.08, 0.35, 0.22),
        POLYMER,
    );
    hatch(solid, Vec3::new(-2.4, 2.2, 12.0), 1.1, paint * 0.92);
    let light = Vec3::new(5.4, 3.3, 10.7);
    solid.block(light, Vec3::new(0.55, 0.7, 0.6), paint * 0.8);
    solid.block(light + Vec3::X * 0.56, Vec3::new(0.03, 0.55, 0.45), POLYMER);
    for side in [-1.0, 1.0] {
        smoke(
            solid,
            Vec3::new(-5.4, side * 5.0, 10.6),
            Vec3::Y * side,
            paint * 0.85,
        );
        aerial(solid, Vec3::new(-6.2, side * 3.0, 12.0), 5.5);
    }
    bundle(solid, Vec3::new(-7.9, 0.0, 9.6), 2.6, 0.8, BAGS);
    bundle(solid, Vec3::new(-7.8, -0.5, 10.95), 1.8, 0.6, OLIVE);
}

/// The Humvee: wide and low, a long flat bonnet, a slanted back and a gunner on the roof.
pub fn humvee(solid: &mut Solid, palette: &Palette, recent: bool) {
    let (hull, dark, glass) = (
        palette.hull,
        Tone::Dark.color(palette),
        Tone::Glass.color(palette),
    );
    for x in [-7.6, 8.0] {
        parts::tyres(solid, palette, (x, 5.2), 2.8, 1.15);
    }
    // The body, cut out around the wheels.
    solid.block(Vec3::new(0.0, 0.0, 5.3), Vec3::new(12.6, 4.0, 1.7), hull * 0.88);
    let front = [(4.4, 6.0), (12.6, 6.0), (12.8, 6.7), (12.6, 7.0), (4.4, 7.0)];
    let rear = [(-12.6, 6.0), (-4.0, 6.0), (-4.0, 7.0), (-12.6, 7.0)];
    for (near, far) in [(4.0, 5.95), (-5.95, -4.0)] {
        slab(solid, &front, (near, far), hull);
        slab(solid, &rear, (near, far), hull);
        solid.block(
            Vec3::new(0.2, f32::midpoint(near, far), 5.6),
            Vec3::new(4.2, 0.97, 1.4),
            hull * 0.96,
        );
    }
    let bonnet = [(4.4, 7.0), (12.6, 7.0), (12.7, 7.25), (4.6, 7.65)];
    prism(solid, &bonnet, |_| 5.3, hull);
    solid.block(Vec3::new(12.72, 0.0, 6.3), Vec3::new(0.12, 3.0, 0.8), dark);
    for bar in [-2.0, -1.0, 0.0, 1.0, 2.0] {
        solid.block(
            Vec3::new(12.86, bar, 6.3),
            Vec3::new(0.05, 0.14, 0.75),
            hull * 0.9,
        );
    }
    solid.block(Vec3::new(13.3, 0.0, 4.7), Vec3::new(0.35, 5.3, 0.4), dark);
    for side in [-1.0, 1.0] {
        lamp(solid, Vec3::new(13.0, side * 4.5, 6.45), 0.62, hull * 0.8);
        solid.block(Vec3::new(3.3, side * 5.95, 8.7), Vec3::new(0.2, 0.3, 0.45), dark);
        aerial(solid, Vec3::new(-11.6, side * 5.3, 7.0), 8.0);
    }
    humvee_cabin(solid, palette, recent, glass);
    solid.block(Vec3::new(-12.95, 2.6, 5.9), Vec3::new(0.38, 0.7, 0.95), OLIVE);
}

fn humvee_cabin(solid: &mut Solid, palette: &Palette, recent: bool, glass: Vec3) {
    let hull = palette.hull;
    let cabin = [(-12.4, 7.0), (4.6, 7.0), (2.2, 10.2), (-9.8, 10.2)];
    let half = |z: f32| 5.7 - (z - 7.0) * 0.12;
    prism(solid, &cabin, half, hull);
    let (foot, top) = (Vec3::new(4.6, 0.0, 7.0), Vec3::new(2.2, 0.0, 10.2));
    windscreen(solid, (foot, top), (0.22, 0.88), 4.4, glass);
    // Armoured doors have small windows.
    let (low, high) = if recent { (8.5, 9.7) } else { (8.1, 9.8) };
    side_panes(
        solid,
        half,
        (-2.2, if recent { 0.8 } else { 1.6 }),
        (low, high),
        glass,
    );
    side_panes(solid, half, (-7.2, -3.4), (low, high), glass);
    for seam in [-8.0, -2.8, 2.6] {
        side_panes(solid, half, (seam, seam + 0.16), (7.1, 9.9), hull * 0.7);
    }
    // The gunner in his ring, behind a shield.
    let ring = Vec3::new(-4.6, 0.0, 10.2);
    drum(solid, ring, ring + Vec3::Z * 0.3, 2.2, 12, hull * 0.75);
    solid.turning(ring, |solid| {
        drum(
            solid,
            ring + Vec3::Z * 0.3,
            ring + Vec3::Z * 0.5,
            2.0,
            12,
            hull * 0.85,
        );
        crewman(solid, ring + Vec3::new(-0.5, 0.0, 0.7), palette);
        heavy_gun(solid, ring + Vec3::new(1.7, 0.0, 1.5));
        solid.block(
            ring + Vec3::new(2.0, 0.0, 1.8),
            Vec3::new(0.1, 1.5, 0.85),
            hull * 0.86,
        );
        if recent {
            for side in [-1.0, 1.0] {
                let plate = ring + Vec3::new(0.2, side * 1.9, 1.4);
                solid.block(plate, Vec3::new(1.7, 0.1, 0.95), hull * 0.86);
            }
        }
    });
}
