//! The guns, the mortars and the heavy machine guns of the three armies, and the guns that look up.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::figures::men::{Palette, STEEL, WOOD};
use crate::figures::statues::Engine;
use crate::solid::Solid;

use super::super::parts;
use super::Army;
use super::tools::{BRASS, PLANKS, SIDES, cast, chest, deck, drum, prism, rod, slab, towards};

/// A barrel: from its breech to its muzzle, how thick, and what its muzzle ends with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Muzzle {
    Plain,
    Brake,
    Cone,
}

fn barrel(solid: &mut Solid, (from, to): (Vec3, Vec3), thick: f32, muzzle: Muzzle, color: Vec3) {
    let along = (to - from).normalize_or(Vec3::X);
    solid.bar((from, 1.3 * thick), (to, thick), 8, color);
    match muzzle {
        Muzzle::Plain => {}
        Muzzle::Brake => solid.bar((to - along * 1.5, 1.7 * thick), (to, 1.7 * thick), 8, color * 0.8),
        Muzzle::Cone => solid.bar(
            (to - along * 0.2, thick),
            (to + along * 1.3, 1.9 * thick),
            8,
            color * 0.8,
        ),
    }
}

/// A trail from the axle to the ground behind, with its spade.
fn trail(solid: &mut Solid, from: Vec3, to: Vec3, color: Vec3) {
    solid.bar((from, 0.5), (to, 0.4), 6, color);
    solid.block(
        to + Vec3::new(-0.3, 0.0, 0.2),
        Vec3::new(0.2, 0.9, 0.7),
        color * 0.85,
    );
}

/// A wooden wheel with its spokes and its iron tyre, on both sides.
fn spoked(solid: &mut Solid, (x, y): (f32, f32), radius: f32, paint: Vec3) {
    for side in SIDES {
        let centre = Vec3::new(x, side * y, radius);
        let rim = |spoke: u8| {
            let turn = Vec2::from_angle(TAU * f32::from(spoke) / 12.0) * (radius - 0.3);
            centre + Vec3::new(turn.x, 0.0, turn.y)
        };
        for spoke in 0..12u8 {
            solid.bar((rim(spoke), 0.34), (rim(spoke + 1), 0.34), 5, STEEL * 1.4);
            solid.bar((centre, 0.2), (rim(spoke), 0.16), 4, paint);
        }
        drum(
            solid,
            centre - Vec3::Y * 0.5,
            centre + Vec3::Y * 0.5,
            0.6,
            paint * 0.8,
        );
    }
}

/// A gun against tanks behind its shield, on a split trail: each army has its own.
pub fn antitank(solid: &mut Solid, engine: &Engine, army: Army) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let dark = hull * 0.66;
    // How thick the barrel, its muzzle, how large the wheels, then the shield.
    let (thick, muzzle, wheel, top, half) = match army {
        Army::France => (0.26, Muzzle::Cone, 2.3, 7.6, 4.6),
        Army::Britain => (0.42, Muzzle::Brake, 2.5, 8.6, 5.2),
        Army::Usa => (0.42, Muzzle::Plain, 2.5, 8.2, 5.0),
    };
    parts::tyres(solid, palette, (-0.8, 4.1), wheel, 0.7);
    rod(
        solid,
        Vec3::new(-0.8, -4.0, wheel),
        Vec3::new(-0.8, 4.0, wheel),
        0.35,
        dark,
    );
    for side in SIDES {
        trail(
            solid,
            Vec3::new(-1.0, side * 0.9, 3.2),
            Vec3::new(-10.6, side * 2.0, 0.6),
            dark,
        );
    }
    solid.block(Vec3::new(-0.4, 0.0, 4.6), Vec3::new(1.3, 1.0, 1.4), dark);
    solid.bar(
        (Vec3::new(-2.0, 0.0, 5.5), 0.5),
        (Vec3::new(4.6, 0.0, 5.8), 0.45),
        6,
        hull * 0.85,
    );
    solid.block(Vec3::new(-2.2, 0.0, 6.1), Vec3::new(1.2, 0.6, 0.65), dark);
    barrel(
        solid,
        (Vec3::new(-1.6, 0.0, 6.2), Vec3::new(12.5, 0.0, 6.7)),
        thick,
        muzzle,
        hull * 0.75,
    );
    let plate = [
        (0.6, 3.0),
        (1.1, 2.9),
        (1.1 + 0.11 * top, top),
        (0.6 + 0.11 * top, top + 0.1),
    ];
    prism(solid, &plate, |_, _| half, hull);
    match army {
        // The top of the French shield waves.
        Army::France => {
            for y in [-3.1, 0.0, 3.1] {
                solid.block(Vec3::new(1.65, y, top + 0.3), Vec3::new(0.25, 1.1, 0.35), hull);
            }
        }
        // The sides of the British one fold back.
        Army::Britain => {
            for side in SIDES {
                let wing = [(0.9, 3.4), (1.6, 7.8), (0.2, 7.2), (-0.2, 3.8)];
                slab(solid, &wing, (side * half, side * (half + 0.3)), hull * 0.92);
            }
        }
        Army::Usa => {}
    }
}

/// The British heavy gun against tanks: a very long barrel with its brake, a wide sloped shield.
pub fn long_gun(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let dark = hull * 0.66;
    parts::tyres(solid, palette, (-0.8, 4.4), 2.4, 0.8);
    rod(
        solid,
        Vec3::new(-0.8, -4.2, 2.4),
        Vec3::new(-0.8, 4.2, 2.4),
        0.4,
        dark,
    );
    for side in SIDES {
        trail(
            solid,
            Vec3::new(-1.0, side * 1.0, 3.0),
            Vec3::new(-11.2, side * 2.1, 0.6),
            dark,
        );
    }
    solid.block(Vec3::new(-0.4, 0.0, 4.4), Vec3::new(1.5, 1.2, 1.4), dark);
    solid.bar(
        (Vec3::new(-2.6, 0.0, 5.0), 0.6),
        (Vec3::new(6.0, 0.0, 5.4), 0.55),
        6,
        hull * 0.85,
    );
    solid.block(Vec3::new(-2.8, 0.0, 5.8), Vec3::new(1.4, 0.75, 0.8), dark);
    barrel(
        solid,
        (Vec3::new(-1.8, 0.0, 5.8), Vec3::new(15.6, 0.0, 6.4)),
        0.46,
        Muzzle::Brake,
        hull * 0.75,
    );
    prism(
        solid,
        &[(1.9, 2.6), (2.6, 2.5), (1.6, 8.4), (0.9, 8.5)],
        |_, z| 5.6 - 0.12 * z,
        hull,
    );
    prism(
        solid,
        &[(0.6, 3.4), (1.0, 3.4), (0.2, 8.0), (-0.2, 8.0)],
        |_, _| 4.2,
        hull * 0.9,
    );
}

/// The British field gun: a raised barrel, a tall shield, and the round platform under its wheels.
pub fn field_gun(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let dark = hull * 0.66;
    cast(
        solid,
        &[[-0.8, 0.05, 5.6, 5.6], [-0.8, 0.45, 5.4, 5.4]],
        hull * 0.72,
    );
    for side in SIDES {
        let at = Vec3::new(-0.8, side * 4.3, 3.4);
        solid.wheel(at, 3.0, 0.8, crate::figures::machines::Tone::Tyre.color(palette));
        solid.wheel(at, 1.6, 0.95, hull * 0.8);
        solid.wheel(at, 0.6, 1.2, hull * 0.55);
    }
    rod(
        solid,
        Vec3::new(-0.8, -4.2, 3.4),
        Vec3::new(-0.8, 4.2, 3.4),
        0.4,
        dark,
    );
    // Its trail is one box, humped.
    let beam = [
        (-0.6, 2.8),
        (-0.6, 4.6),
        (-6.0, 3.8),
        (-11.0, 1.4),
        (-11.0, 0.5),
        (-6.0, 2.4),
    ];
    prism(solid, &beam, |_, _| 1.0, dark);
    solid.block(Vec3::new(-11.2, 0.0, 0.9), Vec3::new(0.2, 1.5, 0.8), dark * 0.85);
    solid.block(Vec3::new(-0.6, 0.0, 5.2), Vec3::new(1.4, 1.3, 1.5), dark);
    let (from, to) = (Vec3::new(-2.4, 0.0, 5.9), Vec3::new(10.5, 0.0, 10.8));
    barrel(solid, (from, to), 0.56, Muzzle::Brake, hull * 0.75);
    solid.bar(
        (from - Vec3::Z * 0.9, 0.6),
        (from.lerp(to, 0.55) - Vec3::Z * 0.9, 0.55),
        6,
        hull * 0.85,
    );
    solid.block(from, Vec3::new(1.1, 0.9, 0.9), dark);
    prism(
        solid,
        &[(0.9, 3.4), (1.5, 3.3), (2.0, 8.6), (1.4, 8.7)],
        |_, _| 5.2,
        hull,
    );
    prism(
        solid,
        &[(1.4, 8.6), (2.0, 8.5), (1.2, 10.4), (0.7, 10.4)],
        |_, _| 5.2,
        hull * 0.94,
    );
}

/// The French gun of 75: wooden wheels, a tall shield, its long cradle under a short barrel.
pub fn seventy_five(solid: &mut Solid, engine: &Engine) {
    let hull = engine.palette.hull;
    let dark = hull * 0.66;
    spoked(solid, (-0.8, 4.0), 3.2, hull * 0.9);
    rod(
        solid,
        Vec3::new(-0.8, -4.0, 3.2),
        Vec3::new(-0.8, 4.0, 3.2),
        0.4,
        dark,
    );
    trail(solid, Vec3::new(-1.0, 0.0, 3.4), Vec3::new(-9.6, 0.0, 0.7), dark);
    solid.block(Vec3::new(-0.6, 0.0, 4.6), Vec3::new(1.2, 1.2, 1.3), dark);
    let (from, to) = (Vec3::new(-2.6, 0.0, 6.2), Vec3::new(8.2, 0.0, 8.0));
    barrel(solid, (from, to), 0.44, Muzzle::Plain, hull * 0.75);
    solid.bar(
        (from - Vec3::Z * 0.85, 0.55),
        (from.lerp(to, 0.72) - Vec3::Z * 0.85, 0.5),
        6,
        hull * 0.85,
    );
    solid.block(from, Vec3::new(1.0, 0.8, 0.8), dark);
    for side in SIDES {
        // The shield is in two halves, on each side of the barrel, and folds forward at its top.
        let plate = [(1.5, 3.2), (2.0, 3.2), (2.3, 9.4), (1.8, 9.4)];
        slab(solid, &plate, (side * 0.9, side * 4.9), hull);
        slab(
            solid,
            &[(1.8, 9.3), (2.3, 9.3), (3.3, 10.8), (2.9, 10.9)],
            (side * 0.9, side * 4.9),
            hull * 0.94,
        );
        chest(
            solid,
            Vec3::new(-3.4, side * 2.0 - 0.6, 4.6),
            Vec3::new(-2.2, side * 2.0 + 0.6, 4.9),
            WOOD,
        );
    }
    deck(solid, (1.8, 2.3), 0.9, (8.6, 9.4), hull);
}

/// A mortar: its tube on a plate, two legs, and bombs ready beside it.
pub fn mortar(solid: &mut Solid, engine: &Engine) {
    let hull = engine.palette.hull;
    let (foot, mouth) = (Vec3::new(-2.8, 0.0, 1.0), Vec3::new(3.8, 0.0, 10.8));
    deck(solid, (-5.0, -0.8), 2.2, (0.15, 0.7), hull * 0.6);
    solid.ball(foot, Vec3::splat(0.8), 0.0, 8, STEEL * 1.4);
    solid.bar((foot, 0.62), (mouth, 0.58), 10, hull * 0.85);
    solid.bar(
        (mouth - (mouth - foot) * 0.04, 0.72),
        (mouth, 0.72),
        10,
        hull * 0.7,
    );
    let collar = foot.lerp(mouth, 0.76);
    solid.bar(
        (collar - Vec3::Y * 1.1, 0.25),
        (collar + Vec3::Y * 1.1, 0.25),
        6,
        STEEL * 1.4,
    );
    for side in SIDES {
        let leg = Vec3::new(5.0, side * 3.0, 0.3);
        rod(solid, collar + Vec3::Y * side * 0.9, leg, 0.2, STEEL * 1.4);
        solid.cone(leg - Vec3::Z * 0.2, 0.6, 0.3, 6, STEEL);
    }
    rod(
        solid,
        Vec3::new(4.4, -2.2, 3.0),
        Vec3::new(4.4, 2.2, 3.0),
        0.12,
        STEEL,
    );
    solid.block(
        collar + Vec3::new(-0.4, 1.3, 0.6),
        Vec3::new(0.3, 0.3, 0.5),
        STEEL,
    );
    for (x, y) in [(7.2, -2.4), (8.2, -1.6), (8.4, -2.9)] {
        let at = Vec3::new(x, y, 1.6);
        solid.ball(at, Vec3::new(0.5, 0.5, 1.0), 0.0, 7, hull * 0.7);
        drum(solid, at - Vec3::Z * 1.5, at - Vec3::Z * 0.8, 0.45, STEEL * 1.5);
    }
}

/// A heavy machine gun on its tripod: each army has its own.
pub fn machine_gun(solid: &mut Solid, engine: &Engine, army: Army) {
    let hull = engine.palette.hull;
    let (top, steel) = (Vec3::new(1.0, 0.0, 7.5), STEEL * 1.3);
    for foot in [
        Vec3::new(5.2, -2.8, 0.3),
        Vec3::new(5.2, 2.8, 0.3),
        Vec3::new(-4.0, 0.0, 0.3),
    ] {
        rod(solid, top, foot, 0.24, steel);
    }
    solid.block(top + Vec3::Z * 0.3, Vec3::new(0.7, 0.5, 0.5), steel);
    let at = |x: f32, z: f32| Vec3::new(x, 0.0, 8.5 + z + 0.045 * x);
    rod(solid, at(-3.0, -0.6), at(-3.0, 0.7), 0.2, WOOD);
    match army {
        // Five wide rings cool the French barrel, and a stiff strip feeds it from the left.
        Army::France => {
            chest(
                solid,
                at(-2.6, -0.5) - Vec3::Y * 0.45,
                at(1.6, 0.6) + Vec3::Y * 0.45,
                steel,
            );
            solid.bar((at(1.6, 0.1), 0.42), (at(10.2, 0.1), 0.3), 8, STEEL);
            for ring in 0..5u8 {
                let x = 2.2 + 0.62 * f32::from(ring);
                drum(solid, at(x, 0.1), at(x + 0.24, 0.1), 0.82, BRASS * 0.8);
            }
            chest(
                solid,
                at(-0.4, 0.0) + Vec3::Y * 0.3,
                at(0.8, 0.2) + Vec3::Y * 3.0,
                BRASS,
            );
        }
        // A fat jacket of water around the British one, and its can on the ground.
        Army::Britain => {
            chest(
                solid,
                at(-2.6, -0.6) - Vec3::Y * 0.4,
                at(1.4, 0.6) + Vec3::Y * 0.4,
                steel,
            );
            drum(solid, at(1.4, 0.1), at(7.8, 0.1), 0.85, hull * 0.9);
            solid.bar((at(7.8, 0.1), 0.34), (at(8.6, 0.1), 0.5), 8, STEEL);
            drum(
                solid,
                Vec3::new(7.6, -4.2, 0.1),
                Vec3::new(7.6, -4.2, 2.3),
                0.9,
                hull * 0.8,
            );
            rod(solid, at(7.2, -0.7), Vec3::new(7.6, -4.2, 2.3), 0.12, STEEL * 1.6);
            belt(solid, at(0.2, 0.0), -1.0, hull);
        }
        // A thin pierced jacket on the American one, and a tall square body.
        Army::Usa => {
            chest(
                solid,
                at(-2.6, -0.7) - Vec3::Y * 0.35,
                at(1.6, 0.7) + Vec3::Y * 0.35,
                steel,
            );
            solid.bar((at(1.6, 0.2), 0.45), (at(7.6, 0.2), 0.42), 8, STEEL * 1.6);
            rod(solid, at(7.6, 0.2), at(8.8, 0.2), 0.22, STEEL);
            rod(solid, at(-2.6, -0.5), at(-3.0, -1.6), 0.25, steel);
            belt(solid, at(0.2, 0.0), 1.0, hull);
        }
    }
}

/// A box of cartridges on the ground beside a gun, and the belt that goes up to it.
fn belt(solid: &mut Solid, feed: Vec3, side: f32, hull: Vec3) {
    let low = Vec3::new(feed.x - 0.9, side * 2.4 - 0.5, 0.1);
    chest(solid, low, low + Vec3::new(1.8, 1.0, 1.6), hull * 0.8);
    let lid = Vec3::new(feed.x, side * 2.4, 1.7);
    solid.bar(
        (feed + Vec3::Y * side * 0.4, 0.26),
        (lid.lerp(feed, 0.5) + Vec3::Y * side * 0.9, 0.26),
        5,
        BRASS,
    );
    solid.bar(
        (lid.lerp(feed, 0.5) + Vec3::Y * side * 0.9, 0.26),
        (lid, 0.26),
        5,
        BRASS,
    );
}

/// The French light guns that look up: two thin barrels on a post with three legs.
pub fn twin_flak(solid: &mut Solid, engine: &Engine) {
    let hull = engine.palette.hull;
    let dark = hull * 0.66;
    for foot in [
        Vec3::new(5.6, 0.0, 0.4),
        Vec3::new(-3.6, -4.4, 0.4),
        Vec3::new(-3.6, 4.4, 0.4),
    ] {
        solid.bar((Vec3::new(0.0, 0.0, 1.6), 0.6), (foot, 0.45), 6, dark);
        solid.cone(foot - Vec3::Z * 0.3, 0.9, 0.3, 8, dark * 0.8);
    }
    drum(
        solid,
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 0.0, 6.4),
        1.0,
        dark,
    );
    solid.block(Vec3::new(0.0, 0.0, 6.6), Vec3::new(1.2, 1.9, 0.5), hull);
    let (pivot, tip) = (Vec3::new(-0.2, 0.0, 7.6), Vec3::new(8.6, 0.0, 15.0));
    solid.within(towards(pivot, tip), |solid| {
        for side in SIDES {
            let at = |x: f32, z: f32| Vec3::new(x, side * 0.8, z);
            chest(
                solid,
                at(-2.6, -0.5) - Vec3::Y * 0.45,
                at(1.6, 0.5) + Vec3::Y * 0.45,
                hull * 0.85,
            );
            barrel(
                solid,
                (at(1.6, 0.0), at(10.4, 0.0)),
                0.26,
                Muzzle::Cone,
                STEEL * 1.3,
            );
            chest(
                solid,
                at(-0.8, 0.5) - Vec3::Y * 0.3,
                at(0.4, 2.2) + Vec3::Y * 0.3,
                STEEL * 1.5,
            );
        }
        rod(
            solid,
            Vec3::new(-2.4, -2.0, 0.0),
            Vec3::new(-2.4, 2.0, 0.0),
            0.3,
            dark,
        );
    });
    for side in SIDES {
        let plate = [(1.6, 4.8), (2.2, 4.6), (4.6, 9.8), (4.0, 10.1)];
        slab(solid, &plate, (side * 1.5, side * 3.6), hull);
        solid.block(
            Vec3::new(-2.6, side * 2.2, 5.2),
            Vec3::new(0.7, 0.7, 0.15),
            PLANKS,
        );
        rod(
            solid,
            Vec3::new(-2.6, side * 2.2, 5.2),
            Vec3::new(-0.6, side * 1.4, 6.4),
            0.18,
            dark,
        );
    }
}

/// The Swedish gun of 40 that many armies have: four wheels, wide legs, one long barrel with its cone.
pub fn bofors(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    let dark = hull * 0.66;
    for x in [-6.4, 6.4] {
        parts::tyres(solid, palette, (x, 3.4), 1.8, 0.6);
        rod(solid, Vec3::new(x, -3.2, 1.8), Vec3::new(x, 3.2, 1.8), 0.3, dark);
    }
    deck(solid, (-9.0, 9.0), 1.0, (2.2, 3.6), dark);
    rod(
        solid,
        Vec3::new(9.0, 0.0, 2.8),
        Vec3::new(11.4, 0.0, 2.2),
        0.25,
        dark,
    );
    for side in SIDES {
        let pad = Vec3::new(0.0, side * 6.2, 0.5);
        solid.bar(
            (Vec3::new(0.0, side * 0.8, 2.9), 0.5),
            (pad + Vec3::Z * 0.5, 0.4),
            6,
            dark,
        );
        solid.cone(pad - Vec3::Z * 0.4, 1.0, 0.4, 8, dark * 0.8);
    }
    drum(
        solid,
        Vec3::new(0.0, 0.0, 3.6),
        Vec3::new(0.0, 0.0, 4.3),
        3.3,
        hull * 0.8,
    );
    mount(solid, palette);
}

/// What turns on the carriage of the gun of 40: the cheeks, the seats, the shield and the gun.
fn mount(solid: &mut Solid, palette: &Palette) {
    let hull = palette.hull;
    let (pivot, tip) = (Vec3::new(0.2, 0.0, 7.4), Vec3::new(10.6, 0.0, 15.4));
    for side in SIDES {
        let cheek = [(-2.4, 4.3), (2.2, 4.3), (1.2, 8.2), (-1.4, 8.2)];
        slab(solid, &cheek, (side * 1.1, side * 1.5), hull);
        let plate = [(1.8, 4.4), (2.4, 4.2), (4.9, 9.2), (4.3, 9.5)];
        slab(solid, &plate, (side * 1.3, side * 3.7), hull * 0.94);
        solid.block(
            Vec3::new(-1.6, side * 2.5, 5.6),
            Vec3::new(0.7, 0.7, 0.15),
            PLANKS,
        );
        solid.block(
            Vec3::new(-2.3, side * 2.5, 6.4),
            Vec3::new(0.12, 0.7, 0.8),
            PLANKS,
        );
        rod(
            solid,
            Vec3::new(-1.6, side * 2.5, 4.3),
            Vec3::new(-1.6, side * 2.5, 5.5),
            0.2,
            hull * 0.66,
        );
        solid.wheel(Vec3::new(0.4, side * 2.0, 6.4), 0.7, 0.12, STEEL * 1.5);
    }
    solid.within(towards(pivot, tip), |solid| {
        chest(
            solid,
            Vec3::new(-3.4, -0.9, -0.8),
            Vec3::new(1.2, 0.9, 0.9),
            hull * 0.85,
        );
        // The loader stands on the breech: clips of four shells drop into it.
        chest(
            solid,
            Vec3::new(-2.6, -0.55, 0.9),
            Vec3::new(-0.8, 0.55, 2.8),
            hull * 0.75,
        );
        chest(
            solid,
            Vec3::new(-2.4, -0.35, 2.8),
            Vec3::new(-1.0, 0.35, 3.2),
            BRASS,
        );
        solid.bar((Vec3::X * 1.2, 0.8), (Vec3::X * 4.6, 0.7), 8, hull * 0.8);
        barrel(
            solid,
            (Vec3::X * 4.6, Vec3::X * 12.0),
            0.36,
            Muzzle::Cone,
            STEEL * 1.4,
        );
    });
}
