//! What the French army of the years 2000 drives and flies: the Leclerc, the VBL, the Tigre and the
//! Cougar.

use bevy::prelude::*;

use super::super::parts;
use super::armour::{chassis, skirts, turret_ring};
use super::fittings::{
    aerial, barrel, crewman, hatch, heavy_gun, lamp, landing_wheel, rotor, smoke, tail_rotor,
};
use super::shape::{across, drum, pane, prism, slab, stack, taper};
use super::wheeled::{side_panes, windscreen};
use super::{GUNMETAL, LENS, OLIVE, POLYMER};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::solid::Solid;

/// The Leclerc: short and compact, a turret like a wedge with a square back full of shells, heavy
/// plates over its front wheels.
pub fn leclerc(solid: &mut Solid, palette: &Palette) {
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    chassis(solid, palette, (-16.5, 15.8, 4.8), (4.6, 7.1), (6, 1.65));
    let deck = [
        (-16.5, 4.6),
        (13.4, 4.6),
        (17.0, 5.6),
        (16.8, 6.2),
        (9.0, 8.1),
        (-6.0, 8.1),
        (-7.4, 8.8),
        (-16.5, 8.8),
    ];
    prism(solid, &deck[..6], |_| 7.2, hull);
    let engine = [(-16.5, 8.0), (-6.0, 8.0), (-7.4, 8.8), (-16.5, 8.8)];
    prism(solid, &engine, |_| 7.0, hull * 0.97);
    // Thick armour in front, thin plates behind.
    for side in [-1.0, 1.0] {
        for (x, half) in [(12.0, 2.2), (7.4, 2.2)] {
            let at = Vec3::new(x, side * 7.55, 5.0);
            solid.block(at, Vec3::new(half, 0.42, 1.75), hull * 0.98);
        }
        lamp(solid, Vec3::new(14.6, side * 5.2, 7.1), 0.5, hull * 0.85);
        // The spare drums of fuel, behind.
        let tank = |y: f32| Vec3::new(-17.4, side * y, 7.0);
        drum(solid, tank(1.4), tank(5.8), 1.0, 9, hull * 0.86);
    }
    skirts(solid, (-15.8, 5.0), (3.4, 6.6), 7.3, 5, hull * 0.95);
    for x in [-14.8, -12.6, -10.4] {
        solid.block(Vec3::new(x, 0.0, 8.85), Vec3::new(0.8, 4.6, 0.08), dark);
    }
    hatch(solid, Vec3::new(10.4, 2.4, 7.75), 1.2, hull * 0.93);
    let pivot = Vec3::new(-1.0, 0.0, 8.1);
    turret_ring(solid, pivot, 4.9, dark);
    solid.turning(pivot, |solid| leclerc_turret(solid, palette));
}

fn leclerc_turret(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    let paint = Tone::Turret.color(palette);
    let layers: [(f32, &[(f32, f32)]); 4] = [
        (8.3, &[(-11.2, 4.4), (0.0, 5.4), (6.4, 3.4), (7.4, 2.2)]),
        (9.4, &[(-11.6, 4.9), (0.0, 6.0), (7.0, 3.8), (8.6, 2.2)]),
        (11.2, &[(-11.6, 4.9), (-0.4, 5.9), (4.6, 4.0), (6.4, 2.2)]),
        (11.9, &[(-11.4, 4.6), (-0.8, 5.4), (2.4, 4.0), (3.4, 2.2)]),
    ];
    stack(solid, &layers, paint);
    solid.block(Vec3::new(8.0, 0.0, 10.1), Vec3::new(1.0, 1.3, 0.9), paint * 0.88);
    let sleeves = [(1.0, 5.6, 0.78), (7.0, 7.4, 0.7), (11.8, 12.3, 0.68)];
    let breech = Vec3::new(8.6, 0.0, 10.2);
    barrel(solid, breech, 13.0, 0.55, &sleeves, hull * 0.74);
    // The gunner's sight on the right cheek, the tall one of the chief on the left.
    solid.block(
        Vec3::new(3.6, -2.9, 11.9),
        Vec3::new(1.2, 0.85, 0.7),
        paint * 0.92,
    );
    solid.block(Vec3::new(4.82, -2.9, 12.0), Vec3::new(0.04, 0.6, 0.42), LENS);
    let sight = Vec3::new(0.6, 2.6, 11.8);
    drum(solid, sight, sight + Vec3::Z * 0.8, 1.0, 10, paint * 0.9);
    solid.block(sight + Vec3::Z * 1.7, Vec3::new(0.85, 0.75, 0.95), paint * 0.95);
    let glass = sight + Vec3::new(0.87, 0.0, 1.8);
    solid.block(glass, Vec3::new(0.04, 0.5, 0.5), LENS);
    hatch(solid, Vec3::new(-2.4, 2.6, 11.9), 1.25, paint * 0.92);
    hatch(solid, Vec3::new(-2.4, -2.6, 11.9), 1.25, paint * 0.92);
    heavy_gun(solid, Vec3::new(-0.8, -2.6, 13.1));
    for side in [-1.0, 1.0] {
        // The boxes along the back of the turret.
        let boxes = Vec3::new(-7.0, side * 5.6, 10.2);
        solid.block(boxes, Vec3::new(3.6, 0.6, 1.1), paint * 0.86);
        smoke(
            solid,
            Vec3::new(-3.0, side * 6.1, 10.6),
            Vec3::Y * side,
            paint * 0.82,
        );
        aerial(solid, Vec3::new(-10.6, side * 3.8, 11.9), 6.0);
    }
    solid.block(
        Vec3::new(-12.4, 0.0, 10.2),
        Vec3::new(0.8, 3.8, 0.9),
        OLIVE * 0.95,
    );
}

/// The VBL: a small sharp armoured car on four wheels, with a gunner on its roof.
pub fn vbl(solid: &mut Solid, palette: &Palette) {
    let (hull, dark, glass) = (
        palette.hull,
        Tone::Dark.color(palette),
        Tone::Glass.color(palette),
    );
    for x in [-6.8, 7.0] {
        parts::tyres(solid, palette, (x, 4.5), 2.8, 1.0);
    }
    let low = [(-10.8, 3.6), (9.8, 3.6), (12.6, 5.8), (12.4, 6.6), (-10.8, 6.6)];
    prism(solid, &low, |z| 3.4 + (z - 3.6) * 0.25, hull * 0.93);
    // The wings over the wheels.
    for side in [-1.0, 1.0] {
        for x in [-6.8, 7.0] {
            solid.block(Vec3::new(x, side * 4.5, 6.3), Vec3::new(3.3, 1.15, 0.3), hull);
        }
        lamp(solid, Vec3::new(12.3, side * 3.2, 6.0), 0.55, hull * 0.8);
        aerial(solid, Vec3::new(-9.8, side * 3.4, 10.0), 7.5);
    }
    let bonnet = [(4.6, 6.5), (12.4, 6.5), (11.6, 7.2), (4.6, 8.0)];
    prism(solid, &bonnet, |_| 4.1, hull);
    let cabin = [(-10.8, 6.5), (6.4, 6.5), (6.0, 7.8), (3.0, 10.4), (-9.8, 10.4)];
    let half = |z: f32| 5.0 - (z - 6.5) * 0.32;
    prism(solid, &cabin, half, hull);
    let (foot, top) = (Vec3::new(6.0, 0.0, 7.8), Vec3::new(3.0, 0.0, 10.4));
    windscreen(solid, (foot, top), (0.16, 0.86), 3.2, glass);
    side_panes(solid, half, (-0.4, 2.6), (8.4, 9.8), glass);
    side_panes(solid, half, (-5.4, -2.4), (8.6, 9.7), glass);
    for seam in [-1.4, 3.2] {
        side_panes(solid, half, (seam, seam + 0.16), (6.7, 8.2), hull * 0.7);
    }
    solid.block(Vec3::new(-11.0, 0.0, 7.6), Vec3::new(0.3, 1.7, 1.6), dark);
    let ring = Vec3::new(-2.6, 0.0, 10.4);
    drum(solid, ring, ring + Vec3::Z * 0.4, 1.8, 12, hull * 0.75);
    solid.turning(ring, |solid| {
        drum(
            solid,
            ring + Vec3::Z * 0.4,
            ring + Vec3::Z * 0.55,
            1.6,
            12,
            hull * 0.85,
        );
        crewman(solid, ring + Vec3::new(-0.5, 0.0, 0.7), palette);
        heavy_gun(solid, ring + Vec3::new(1.6, 0.0, 1.5));
    });
}

/// The Tigre: very narrow, the seat behind much higher than the one in front, a gun under the nose
/// and a round sight over the pilot.
pub fn tigre(solid: &mut Solid, palette: &Palette) {
    let (hull, glass) = (palette.hull, Tone::Glass.color(palette));
    let body = [
        (-6.0, 5.6),
        (4.6, 4.6),
        (9.4, 5.2),
        (10.6, 6.0),
        (5.0, 8.2),
        (-1.0, 9.8),
        (-6.0, 9.4),
    ];
    prism(solid, &body, |z| 1.6 - (z - 5.0).abs() * 0.05, hull);
    // Two canopies like stairs, with their frames.
    for outline in [
        [(4.2, 7.9), (9.4, 6.4), (6.0, 8.9), (4.4, 9.1)],
        [(-0.4, 9.2), (4.3, 8.4), (2.4, 10.6), (-0.2, 10.8)],
    ] {
        prism(solid, &outline, |_| 1.42, glass);
        let [low, front, top, back] = outline;
        for (one, other) in [(low, back), (front, top)] {
            let bar = [
                one,
                (one.0 + 0.35, one.1),
                (other.0 + 0.35, other.1 + 0.05),
                other,
            ];
            prism(solid, &bar, |_| 1.5, hull * 0.9);
        }
    }
    let ball = Vec3::new(3.0, 0.0, 11.0);
    solid.ball(ball, Vec3::splat(0.85), 0.0, 9, GUNMETAL * 1.2);
    drum(solid, ball + Vec3::X * 0.75, ball + Vec3::X * 0.9, 0.42, 8, LENS);
    // The gun of 30, in its small turret.
    solid.ball(
        Vec3::new(7.6, 0.0, 4.5),
        Vec3::new(1.0, 0.8, 0.7),
        0.0,
        8,
        GUNMETAL,
    );
    let (breech, mouth) = (Vec3::new(8.0, 0.0, 4.3), Vec3::new(12.4, 0.0, 3.8));
    drum(solid, breech, mouth, 0.2, 6, GUNMETAL * 0.9);
    for side in [-1.0, 1.0] {
        let at = |x: f32| Vec3::new(x, side * 1.75, 9.2);
        taper(solid, (at(-5.6), 0.8), (at(-0.6), 1.0), 9, hull * 0.94);
        drum(solid, at(-0.6), at(-0.52), 0.68, 8, POLYMER);
        drum(solid, at(-6.4), at(-5.6), 0.55, 8, POLYMER * 1.3);
        // The short wing: missiles near the body, a pod of rockets outside.
        solid.block(Vec3::new(-1.0, side * 3.4, 6.7), Vec3::new(1.2, 2.0, 0.16), hull);
        for (y, z) in [(2.9, 6.1), (3.6, 6.1), (2.9, 5.4), (3.6, 5.4)] {
            let tube = |x: f32| Vec3::new(x, side * y, z);
            drum(solid, tube(-2.6), tube(1.2), 0.3, 6, OLIVE * 0.9);
            solid.ball(tube(1.2), Vec3::splat(0.3), 0.0, 6, POLYMER * 1.5);
        }
        let pod = |x: f32| Vec3::new(x, side * 4.9, 5.9);
        drum(solid, pod(-2.4), pod(1.4), 0.7, 10, hull * 0.82);
        drum(solid, pod(1.4), pod(1.46), 0.55, 8, POLYMER);
        landing_wheel(
            solid,
            Vec3::new(0.8, side * 1.6, 5.2),
            Vec3::new(1.8, side * 2.7, 1.1),
            1.1,
        );
        // The planes at the end of the tail, with a small fin at each tip.
        solid.block(
            Vec3::new(-14.4, side * 2.0, 7.4),
            Vec3::new(0.8, 2.0, 0.14),
            hull * 0.95,
        );
        let fin = [(-15.4, 6.4), (-13.8, 6.4), (-14.6, 9.0), (-15.8, 9.0)];
        slab(solid, &fin, (side * 3.9, side * 4.15), hull * 0.95);
    }
    let (root, end) = (Vec3::new(-5.6, 0.0, 7.8), Vec3::new(-15.4, 0.0, 7.6));
    taper(solid, (root, 1.45), (end, 0.6), 10, hull);
    let fin = [(-13.8, 7.2), (-15.8, 6.6), (-18.6, 12.6), (-17.0, 12.6)];
    slab(solid, &fin, (-0.26, 0.26), hull);
    tail_rotor(solid, Vec3::new(-17.4, -0.7, 11.6), 1.9, [0.5, 1.45]);
    landing_wheel(
        solid,
        Vec3::new(-14.4, 0.0, 7.0),
        Vec3::new(-15.4, 0.0, 2.3),
        0.75,
    );
    let mast = Vec3::new(-1.4, 0.0, 9.8);
    drum(solid, mast, mast + Vec3::Z * 3.0, 0.42, 8, GUNMETAL);
    rotor(solid, mast + Vec3::Z * 3.0, 4, 14.4, 0.6);
}

/// The Cougar: a long round cabin with a row of windows, its wheels in pods on the sides.
pub fn cougar(solid: &mut Solid, palette: &Palette) {
    let (hull, glass) = (palette.hull, Tone::Glass.color(palette));
    let layers: [(f32, &[(f32, f32)]); 5] = [
        (3.4, &[(-8.0, 1.4), (-6.0, 2.2), (5.6, 2.2), (8.6, 1.0)]),
        (4.6, &[(-9.0, 2.0), (-6.5, 3.0), (6.4, 3.0), (10.6, 1.5)]),
        (6.8, &[(-9.6, 2.0), (-6.5, 3.2), (6.0, 3.2), (10.2, 1.7)]),
        (8.4, &[(-9.4, 1.6), (-6.0, 2.8), (4.8, 2.8), (7.4, 1.6)]),
        (9.0, &[(-9.0, 1.2), (-5.8, 2.1), (4.0, 2.1), (6.0, 1.2)]),
    ];
    stack(solid, &layers, hull);
    let inside = Vec3::new(5.0, 0.0, 7.0);
    let front = [
        Vec3::new(10.2, -1.7, 6.8),
        Vec3::new(10.2, 1.7, 6.8),
        Vec3::new(7.4, 1.6, 8.4),
        Vec3::new(7.4, -1.6, 8.4),
    ];
    pane(solid, front, inside, 0.88, glass);
    let corner = [
        Vec3::new(6.0, 3.2, 6.8),
        Vec3::new(10.2, 1.7, 6.8),
        Vec3::new(7.4, 1.6, 8.4),
        Vec3::new(4.8, 2.8, 8.4),
    ];
    pane(solid, corner, inside, 0.84, glass);
    pane(solid, corner.map(across), inside, 0.84, glass);
    for side in [-1.0, 1.0] {
        for x in [2.6, 0.2, -2.2, -4.6] {
            solid.block(Vec3::new(x, side * 3.16, 6.5), Vec3::new(0.7, 0.08, 0.6), glass);
        }
        // The pod that takes the wheel in.
        let pod = |x: f32| Vec3::new(x, side * 3.3, 4.0);
        taper(solid, (pod(-6.4), 0.7), (pod(-2.6), 1.15), 9, hull * 0.92);
        solid.ball(pod(-2.6), Vec3::splat(1.15), 0.0, 9, hull * 0.92);
        landing_wheel(solid, pod(-4.0), Vec3::new(-4.0, side * 3.6, 1.2), 1.2);
        let engine = |x: f32| Vec3::new(x, side * 1.3, 9.9);
        drum(solid, engine(-3.4), engine(2.8), 1.0, 9, hull * 0.9);
        solid.ball(engine(2.8), Vec3::splat(0.95), 0.0, 8, POLYMER * 1.4);
    }
    landing_wheel(solid, Vec3::new(7.4, 0.0, 4.0), Vec3::new(7.8, 0.0, 0.9), 0.9);
    let (root, end) = (Vec3::new(-8.6, 0.0, 7.2), Vec3::new(-17.0, 0.0, 8.0));
    taper(solid, (root, 1.7), (end, 0.7), 10, hull);
    let fin = [(-15.6, 7.6), (-17.6, 7.4), (-20.0, 13.0), (-18.3, 13.0)];
    slab(solid, &fin, (-0.3, 0.3), hull);
    solid.block(
        Vec3::new(-18.4, 1.9, 11.4),
        Vec3::new(0.9, 1.8, 0.14),
        hull * 0.95,
    );
    tail_rotor(solid, Vec3::new(-19.0, -0.75, 12.4), 2.0, [0.4, 1.97]);
    let mast = Vec3::new(-0.8, 0.0, 10.2);
    drum(solid, mast, mast + Vec3::Z * 2.8, 0.45, 8, GUNMETAL);
    rotor(solid, mast + Vec3::Z * 2.8, 4, 15.4, 0.65);
}
