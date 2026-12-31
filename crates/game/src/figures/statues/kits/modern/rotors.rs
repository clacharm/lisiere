//! The helicopters: the Apache, the Black Hawk and the Gazelle.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::fittings::{landing_wheel, rotor, tail_rotor};
use super::shape::{across, drum, pane, prism, slab, stack, taper};
use super::{GUNMETAL, LENS, OLIVE, POLYMER};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::solid::Solid;

/// The Apache: two seats one behind the other under flat glass, an engine on each side, short
/// wings loaded with missiles and rockets, a gun under the nose.
pub fn apache(solid: &mut Solid, palette: &Palette, recent: bool) {
    let (hull, glass) = (palette.hull, Tone::Glass.color(palette));
    let body = [
        (-6.0, 5.0),
        (6.0, 4.8),
        (9.6, 5.4),
        (9.8, 6.2),
        (8.4, 7.0),
        (4.0, 9.5),
        (-5.0, 9.5),
    ];
    prism(solid, &body, |z| 1.75 - (z - 5.0) * 0.08, hull);
    // The glass over both seats, and its frames.
    let canopy = [(-0.8, 8.5), (8.3, 7.0), (4.0, 9.75), (-0.8, 10.25)];
    prism(solid, &canopy, |_| 1.62, glass);
    let frames: [[(f32, f32); 4]; 3] = [
        [(3.2, 7.85), (3.6, 7.78), (3.85, 9.85), (3.45, 9.9)],
        [(-1.0, 8.5), (-0.6, 8.45), (-0.6, 10.3), (-1.0, 10.3)],
        [(-0.8, 10.12), (4.0, 9.62), (4.05, 9.82), (-0.8, 10.32)],
    ];
    for (outline, half) in frames.iter().zip([1.7, 1.7, 0.3]) {
        prism(solid, outline, |_| half, hull * 0.9);
    }
    for side in [-1.0, 1.0] {
        solid.block(
            Vec3::new(2.0, side * 1.95, 5.7),
            Vec3::new(5.0, 0.5, 0.75),
            hull * 0.94,
        );
    }
    apache_nose(solid);
    apache_engines(solid, palette);
    apache_wings(solid, palette);
    apache_tail(solid, palette);
    // The mast and the rotor, under a radar on the later ones.
    let mast = Vec3::new(-0.8, 0.0, 10.4);
    drum(solid, mast, mast + Vec3::Z * 2.6, 0.36, 8, GUNMETAL);
    rotor(solid, mast + Vec3::Z * 2.6, 4, 14.8, 0.55);
    if recent {
        let dome = mast + Vec3::Z * 3.9;
        drum(solid, mast + Vec3::Z * 2.6, dome, 0.3, 6, GUNMETAL);
        solid.ball(dome, Vec3::new(1.9, 1.9, 0.75), 0.0, 10, hull * 0.9);
    }
}

/// The sights in the nose, and the gun under it.
fn apache_nose(solid: &mut Solid) {
    let turret = |y: f32| Vec3::new(10.0, y, 5.6);
    drum(solid, turret(-1.05), turret(1.05), 0.85, 10, GUNMETAL * 1.25);
    for side in [-0.5, 0.5] {
        let eye = Vec3::new(10.8, side, 5.6);
        drum(solid, eye, eye + Vec3::X * 0.1, 0.36, 8, LENS);
    }
    solid.ball(
        Vec3::new(9.5, 0.0, 6.9),
        Vec3::splat(0.6),
        0.0,
        8,
        GUNMETAL * 1.25,
    );
    solid.block(Vec3::new(5.0, 0.0, 4.3), Vec3::new(1.0, 0.5, 0.45), GUNMETAL);
    let (breech, mouth) = (Vec3::new(5.6, 0.0, 4.05), Vec3::new(9.3, 0.0, 3.4));
    drum(solid, breech, mouth, 0.2, 6, GUNMETAL * 0.9);
}

fn apache_engines(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    solid.block(Vec3::new(-2.2, 0.0, 9.9), Vec3::new(2.5, 1.2, 0.55), hull * 0.9);
    for side in [-1.0, 1.0] {
        let at = |x: f32| Vec3::new(x, side * 2.55, 8.7);
        drum(solid, at(-5.0), at(-0.8), 1.15, 10, hull * 0.95);
        taper(solid, (at(-0.8), 1.15), (at(-0.2), 0.8), 10, hull * 0.95);
        drum(solid, at(-0.2), at(-0.14), 0.62, 8, POLYMER);
        // The boxes that cool the exhaust.
        solid.block(at(-5.6) + Vec3::Z * 0.2, Vec3::new(0.8, 0.85, 0.75), hull * 0.7);
    }
}

/// The short wings: four missiles near the body, a pod of rockets at the tip.
fn apache_wings(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    for side in [-1.0, 1.0] {
        solid.block(Vec3::new(0.8, side * 3.7, 6.2), Vec3::new(1.3, 2.1, 0.18), hull);
        for (y, z) in [(2.75, 5.5), (3.5, 5.5), (2.75, 4.8), (3.5, 4.8)] {
            let at = |x: f32| Vec3::new(x, side * y, z);
            drum(solid, at(-1.0), at(2.2), 0.28, 6, OLIVE * 0.9);
            solid.ball(at(2.2), Vec3::splat(0.28), 0.0, 6, POLYMER * 1.5);
        }
        solid.block(
            Vec3::new(0.6, side * 3.1, 5.6),
            Vec3::new(0.9, 0.12, 0.55),
            GUNMETAL,
        );
        let pod = |x: f32| Vec3::new(x, side * 5.1, 5.3);
        drum(solid, pod(-0.9), pod(2.6), 0.75, 10, hull * 0.82);
        drum(solid, pod(2.6), pod(2.66), 0.6, 8, POLYMER);
        solid.block(pod(0.8) + Vec3::Z * 0.75, Vec3::new(0.5, 0.12, 0.2), GUNMETAL);
        // The wheels, on their trailing legs.
        let wheel = Vec3::new(2.6, side * 2.8, 1.2);
        landing_wheel(solid, Vec3::new(0.8, side * 1.9, 5.2), wheel, 1.2);
    }
}

fn apache_tail(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    let (root, end) = (Vec3::new(-5.2, 0.0, 7.6), Vec3::new(-15.6, 0.0, 7.9));
    taper(solid, (root, 1.5), (end, 0.6), 10, hull);
    let fin = [(-14.2, 7.6), (-15.8, 7.3), (-18.3, 13.2), (-16.7, 13.2)];
    slab(solid, &fin, (-0.28, 0.28), hull);
    solid.block(Vec3::new(-16.2, 0.0, 7.0), Vec3::new(1.2, 3.5, 0.14), hull * 0.95);
    tail_rotor(solid, Vec3::new(-17.2, 0.7, 12.3), 2.0, [0.5, 1.45]);
    landing_wheel(solid, Vec3::new(-14.6, 0.0, 7.2), Vec3::new(-15.6, 0.0, 2.3), 0.8);
}

/// The Black Hawk: a long low cabin with sliding doors, two engines on the roof, a low wide tail.
pub fn black_hawk(solid: &mut Solid, palette: &Palette) {
    let (hull, glass) = (palette.hull, Tone::Glass.color(palette));
    let layers: [(f32, &[(f32, f32)]); 4] = [
        (3.9, &[(-7.0, 1.6), (-5.0, 2.4), (5.0, 2.4), (8.4, 1.2)]),
        (5.0, &[(-7.6, 2.0), (-5.5, 3.0), (5.5, 3.0), (9.6, 1.5)]),
        (7.0, &[(-8.2, 1.8), (-5.5, 3.0), (4.8, 3.0), (8.4, 1.5)]),
        (8.6, &[(-7.6, 1.4), (-5.0, 2.6), (3.4, 2.6), (5.6, 1.4)]),
    ];
    stack(solid, &layers, hull);
    // The glass of the pilots: in front, then on each slanted side.
    let inside = Vec3::new(4.0, 0.0, 7.0);
    let front = [
        Vec3::new(8.4, -1.5, 7.0),
        Vec3::new(8.4, 1.5, 7.0),
        Vec3::new(5.6, 1.4, 8.6),
        Vec3::new(5.6, -1.4, 8.6),
    ];
    pane(solid, front, inside, 0.86, glass);
    let nose = [(8.42, 7.0), (5.62, 8.6), (5.7, 8.7), (8.5, 7.1)];
    slab(solid, &nose, (-0.12, 0.12), hull);
    let corner = [
        Vec3::new(4.8, 3.0, 7.0),
        Vec3::new(8.4, 1.5, 7.0),
        Vec3::new(5.6, 1.4, 8.6),
        Vec3::new(3.4, 2.6, 8.6),
    ];
    pane(solid, corner, inside, 0.82, glass);
    pane(solid, corner.map(across), inside, 0.82, glass);
    for side in [-1.0, 1.0] {
        // The door of the pilot, then the two windows of the cabin door.
        for (x, long) in [(3.4, 1.0), (0.2, 0.9), (-2.4, 0.9)] {
            solid.block(Vec3::new(x, side * 3.0, 6.25), Vec3::new(long, 0.07, 0.6), glass);
        }
        solid.block(
            Vec3::new(-1.1, side * 3.03, 5.9),
            Vec3::new(2.7, 0.04, 1.5),
            hull * 0.93,
        );
        let wheel = Vec3::new(4.4, side * 3.6, 1.2);
        landing_wheel(solid, Vec3::new(3.4, side * 2.8, 5.0), wheel, 1.2);
        let drag = Vec3::new(-0.6, side * 2.7, 4.5);
        solid.bar((drag, 0.18), (wheel + Vec3::Z * 0.3, 0.18), 5, GUNMETAL * 1.2);
    }
    black_hawk_roof(solid, palette);
    // The tail: its fin leans back, the small rotor is on its right, the wide plane at its foot.
    let (root, end) = (Vec3::new(-7.4, 0.0, 7.0), Vec3::new(-16.8, 0.0, 7.6));
    taper(solid, (root, 1.55), (end, 0.65), 10, hull);
    let fin = [(-15.6, 7.4), (-17.4, 7.1), (-19.9, 12.8), (-18.3, 12.8)];
    slab(solid, &fin, (-0.3, 0.3), hull);
    solid.block(Vec3::new(-18.2, 0.0, 7.9), Vec3::new(1.5, 3.7, 0.15), hull * 0.95);
    tail_rotor(solid, Vec3::new(-19.0, -0.75, 12.3), 1.9, [0.4, 1.97]);
    landing_wheel(
        solid,
        Vec3::new(-12.6, 0.0, 6.4),
        Vec3::new(-13.4, 0.0, 0.9),
        0.85,
    );
}

/// The two engines and the gearbox of a Black Hawk, under its rotor.
fn black_hawk_roof(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    let hump: [(f32, &[(f32, f32)]); 2] = [
        (8.5, &[(-6.8, 1.9), (-4.0, 2.4), (1.6, 2.4), (3.4, 1.0)]),
        (9.9, &[(-6.2, 1.5), (-4.0, 2.0), (1.0, 2.0), (2.4, 0.8)]),
    ];
    stack(solid, &hump, hull * 0.9);
    for side in [-1.5, 1.5] {
        let mouth = Vec3::new(1.5, side, 9.3);
        drum(solid, mouth - Vec3::X * 0.6, mouth, 0.62, 8, hull * 0.8);
        drum(solid, mouth, mouth + Vec3::X * 0.05, 0.48, 8, POLYMER);
        let pipe = Vec3::new(-6.2, side, 9.2);
        drum(solid, pipe - Vec3::X * 1.0, pipe, 0.55, 8, POLYMER * 1.3);
    }
    let mast = Vec3::new(-0.6, 0.0, 9.9);
    drum(solid, mast, mast + Vec3::Z * 2.9, 0.4, 8, GUNMETAL);
    rotor(solid, mast + Vec3::Z * 2.9, 4, 15.6, 0.6);
}

/// The Gazelle: a glass bubble, a thin tail that ends in a ring around its rotor, two skids,
/// and four missile tubes on its sides.
pub fn gazelle(solid: &mut Solid, palette: &Palette) {
    let (hull, glass) = (palette.hull, Tone::Glass.color(palette));
    let bubble = Vec3::new(2.4, 0.0, 6.3);
    let size = Vec3::new(2.9, 2.4, 2.3);
    solid.ball(bubble, size, 0.0, 12, glass);
    // The floor under the glass, then the cabin behind it.
    let bowl = |z: f32, long: f32, wide: f32| (Vec3::new(2.4, 0.0, z), Vec3::X * long, Vec3::Y * wide);
    solid.tube(
        &[bowl(4.0, 1.3, 1.1), bowl(4.6, 2.5, 2.05), bowl(5.5, 3.0, 2.5)],
        12,
        hull,
    );
    let ring = |x: f32, z: f32, wide: f32, tall: f32| (Vec3::new(x, 0.0, z), Vec3::Y * wide, Vec3::Z * tall);
    let cabin = [
        ring(-3.8, 6.4, 1.1, 1.2),
        ring(-2.2, 6.15, 2.3, 2.2),
        ring(1.2, 6.1, 2.5, 2.38),
    ];
    solid.tube(&cabin, 12, hull);
    gazelle_frames(solid, bubble, size, hull * 0.9);
    // The engine in the open on the roof, the mast and three blades.
    let engine = |x: f32| Vec3::new(x, 0.0, 8.75);
    drum(solid, engine(-3.6), engine(0.4), 0.8, 8, hull * 0.7);
    drum(solid, engine(-4.6), engine(-3.6), 0.5, 8, POLYMER * 1.3);
    let mast = Vec3::new(-0.4, 0.0, 8.4);
    drum(solid, mast, mast + Vec3::Z * 3.3, 0.32, 8, GUNMETAL);
    rotor(solid, mast + Vec3::Z * 3.3, 3, 11.8, 0.45);
    solid.block(Vec3::new(2.6, 0.9, 8.75), Vec3::new(0.4, 0.35, 0.3), POLYMER);
    gazelle_tail(solid, hull);
    for side in [-1.0, 1.0] {
        let skid = |x: f32, z: f32| Vec3::new(x, side * 2.6, z);
        solid.bar((skid(-4.6, 1.2), 0.3), (skid(6.0, 1.2), 0.3), 6, GUNMETAL * 1.2);
        solid.bar((skid(6.0, 1.2), 0.3), (skid(7.1, 1.9), 0.26), 6, GUNMETAL * 1.2);
        for (x, top) in [(-1.8, 4.1), (3.2, 4.3)] {
            let high = Vec3::new(x - 0.2, side * 1.4, top);
            solid.bar((skid(x, 1.3), 0.22), (high, 0.22), 5, GUNMETAL * 1.2);
        }
        // Two missile tubes on an arm.
        let arm = Vec3::new(1.0, side * 2.2, 4.7);
        solid.bar((arm, 0.22), (arm + Vec3::Y * side * 2.3, 0.22), 5, GUNMETAL);
        for y in [3.3, 4.3] {
            let tube = |x: f32| Vec3::new(x, side * y, 4.55);
            drum(solid, tube(-1.2), tube(3.2), 0.42, 8, OLIVE * 0.9);
            drum(solid, tube(3.2), tube(3.26), 0.32, 8, POLYMER);
        }
    }
}

/// The thin frames that hold the glass of a Gazelle: one over the middle, one hoop for the doors.
fn gazelle_frames(solid: &mut Solid, bubble: Vec3, size: Vec3, color: Vec3) {
    let over = |turn: f32| bubble + size * 1.02 * Vec3::new(turn.cos(), 0.0, turn.sin());
    let hoop = |turn: f32| bubble + size * 1.02 * Vec3::new(-0.1, 0.995 * turn.cos(), 0.995 * turn.sin());
    for step in 0..5u8 {
        let turn = |step: u8| FRAC_PI_2 * f32::from(step) / 5.0;
        solid.bar((over(turn(step)), 0.13), (over(turn(step + 1)), 0.13), 4, color);
        for way in [1.0, -1.0] {
            let (from, to) = (hoop(turn(step)), hoop(turn(step + 1)));
            let flip = |point: Vec3| Vec3::new(point.x, way * point.y, point.z);
            solid.bar((flip(from), 0.13), (flip(to), 0.13), 4, color);
        }
    }
}

/// The tail of a Gazelle: its rotor turns inside the fin.
fn gazelle_tail(solid: &mut Solid, hull: Vec3) {
    let (root, end) = (Vec3::new(-3.0, 0.0, 7.1), Vec3::new(-11.6, 0.0, 7.4));
    taper(solid, (root, 1.0), (end, 0.5), 10, hull);
    let ring = Vec3::new(-13.0, 0.0, 8.4);
    solid.wheel(ring, 2.0, 0.45, hull);
    solid.wheel(ring, 1.45, 0.5, POLYMER * 1.2);
    solid.wheel(ring, 0.35, 0.56, hull * 0.9);
    let fin = [(-12.4, 10.0), (-14.0, 10.0), (-15.0, 12.6), (-13.8, 12.6)];
    slab(solid, &fin, (-0.22, 0.22), hull);
    solid.block(Vec3::new(-10.2, 0.0, 7.45), Vec3::new(0.8, 2.6, 0.1), hull * 0.95);
    let plate = [(-11.0, 6.6), (-9.4, 6.6), (-9.7, 8.3), (-10.7, 8.3)];
    for side in [-2.6, 2.6] {
        slab(solid, &plate, (side - 0.08, side + 0.08), hull * 0.95);
    }
}
