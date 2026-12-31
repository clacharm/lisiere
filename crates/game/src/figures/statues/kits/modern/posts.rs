//! The heavy weapons that men serve on the ground: missile posts, mortars and guns.

use bevy::prelude::*;

use super::super::parts;
use super::shape::{drum, frame, prism, slab, taper};
use super::{Army, BRASS, GUNMETAL, LENS, OLIVE, POLYMER, SHELL};
use crate::figures::machines::Tone;
use crate::figures::men::{Palette, WOOD};
use crate::solid::Solid;

/// Three legs under a head.
fn tripod(solid: &mut Solid, head: Vec3, feet: [Vec3; 3]) {
    for foot in feet {
        solid.bar((head, 0.32), (foot, 0.26), 6, GUNMETAL);
        drum(
            solid,
            foot - Vec3::Z * 0.15,
            foot + Vec3::Z * 0.1,
            0.5,
            6,
            GUNMETAL * 0.9,
        );
    }
    drum(
        solid,
        head - Vec3::Z * 0.3,
        head + Vec3::Z * 0.9,
        0.5,
        8,
        GUNMETAL * 1.15,
    );
}

/// A missile on its post: the Milan of the French, the Dragon of the Americans.
pub fn missile(solid: &mut Solid, army: Army) {
    let head = Vec3::new(0.6, 0.0, 6.0);
    let feet = [
        Vec3::new(5.0, 0.0, 0.25),
        Vec3::new(-3.4, 3.2, 0.25),
        Vec3::new(-3.4, -3.2, 0.25),
    ];
    tripod(solid, head, feet);
    let (rear, front) = (Vec3::new(-4.6, 0.0, 7.5), Vec3::new(7.6, 0.0, 8.1));
    let place = frame(rear, front - rear);
    solid.within(place, |solid| {
        if matches!(army, Army::France | Army::Marsouin) {
            milan(solid);
        } else {
            dragon(solid);
        }
    });
}

/// The Milan: a thick tube on the right, the sight and its eyepiece on the left.
fn milan(solid: &mut Solid) {
    let at = |x: f32| Vec3::new(x, -0.55, 0.35);
    drum(solid, at(0.8), at(10.2), 0.8, 10, OLIVE);
    drum(solid, at(0.0), at(0.9), 0.95, 10, OLIVE * 0.8);
    drum(solid, at(10.2), at(11.6), 1.0, 10, OLIVE * 0.8);
    drum(solid, at(11.6), at(11.7), 0.8, 10, POLYMER);
    solid.block(Vec3::new(5.2, 0.0, -0.75), Vec3::new(1.6, 0.9, 0.3), GUNMETAL);
    // The sight.
    let sight = Vec3::new(5.4, 1.15, 0.25);
    solid.block(sight, Vec3::new(1.5, 0.65, 0.95), OLIVE * 0.7);
    let lens = sight + Vec3::new(1.5, 0.0, 0.35);
    drum(solid, lens, lens + Vec3::X * 0.3, 0.5, 8, POLYMER);
    drum(solid, lens + Vec3::X * 0.3, lens + Vec3::X * 0.36, 0.4, 8, LENS);
    let eye = sight + Vec3::new(-1.5, 0.0, 0.5);
    solid.bar((eye, 0.3), (eye + Vec3::new(-0.9, 0.0, 0.35), 0.38), 6, POLYMER);
    for side in [0.6, 1.7] {
        let grip = Vec3::new(4.6, side, -0.7);
        solid.bar((grip, 0.25), (grip - Vec3::Z * 1.1, 0.25), 5, POLYMER);
    }
}

/// The Dragon: a tube between two thick rings, wider at the back, its sight on the left.
fn dragon(solid: &mut Solid) {
    let at = |x: f32| Vec3::new(x, 0.0, 0.3);
    drum(solid, at(1.0), at(10.6), 0.72, 10, OLIVE);
    taper(solid, (at(-0.6), 1.25), (at(1.6), 0.95), 10, POLYMER * 1.2);
    drum(solid, at(10.2), at(11.4), 1.0, 10, POLYMER * 1.2);
    drum(solid, at(3.6), at(4.2), 0.82, 10, OLIVE * 0.75);
    solid.block(Vec3::new(5.2, 0.0, -0.6), Vec3::new(1.2, 0.6, 0.25), GUNMETAL);
    // The sight.
    let sight = Vec3::new(8.0, 1.25, 0.55);
    solid.block(sight, Vec3::new(1.3, 0.55, 0.7), OLIVE * 0.7);
    let lens = sight + Vec3::X * 1.3;
    drum(solid, lens, lens + Vec3::X * 0.3, 0.48, 8, POLYMER);
    drum(solid, lens + Vec3::X * 0.3, lens + Vec3::X * 0.36, 0.38, 8, LENS);
    let eye = sight + Vec3::new(-1.3, 0.0, 0.1);
    solid.bar((eye, 0.3), (eye - Vec3::X * 0.8, 0.36), 6, POLYMER);
}

/// A mortar on its plate and its two legs, with its bombs beside it.
pub fn mortar(solid: &mut Solid, palette: &Palette, army: Army) {
    let heavy = army == Army::Iraq;
    let thick = if heavy { 0.85 } else { 0.64 };
    let paint = palette.hull;
    let (foot, mouth) = (Vec3::new(-2.8, 0.0, 1.1), Vec3::new(3.8, 0.0, 10.8));
    let along = (mouth - foot).normalize();
    // The plate, with its ribs.
    let plate = Vec3::new(-3.0, 0.0, 0.0);
    drum(solid, plate, plate + Vec3::Z * 0.45, 2.9, 12, paint * 0.7);
    drum(solid, plate, plate + Vec3::Z * 0.75, 1.3, 10, paint * 0.62);
    solid.ball(foot, Vec3::splat(thick + 0.25), 0.0, 8, paint * 0.8);
    drum(solid, foot, mouth, thick, 10, paint);
    drum(solid, mouth, mouth + along * 0.04, thick - 0.18, 10, POLYMER);
    if matches!(army, Army::Desert | Army::Recent | Army::Marsouin) {
        // The cone that tames the blast.
        taper(
            solid,
            (mouth - along * 0.9, thick),
            (mouth + along * 0.03, thick + 0.4),
            10,
            paint * 0.85,
        );
    }
    // The collar and the legs.
    let collar = foot.lerp(mouth, 0.76);
    drum(
        solid,
        collar - along * 0.4,
        collar + along * 0.4,
        thick + 0.18,
        10,
        GUNMETAL,
    );
    let yoke = collar + Vec3::new(0.5, 0.0, -0.9);
    solid.bar((collar, 0.28), (yoke, 0.28), 6, GUNMETAL);
    let feet = [-1.0, 1.0].map(|side| Vec3::new(4.4, side * 3.0, 0.2));
    for leg in feet {
        solid.bar((yoke, 0.26), (leg, 0.22), 6, GUNMETAL);
        drum(
            solid,
            leg - Vec3::Z * 0.1,
            leg + Vec3::Z * 0.1,
            0.45,
            6,
            GUNMETAL * 0.9,
        );
    }
    let (left, right) = (yoke.lerp(feet[0], 0.45), yoke.lerp(feet[1], 0.45));
    solid.bar((left, 0.16), (right, 0.16), 5, GUNMETAL * 1.2);
    // The sight, on the left of the collar.
    let sight = collar + Vec3::new(-0.2, thick + 0.75, 0.3);
    solid.block(sight, Vec3::new(0.35, 0.4, 0.55), POLYMER);
    solid.bar(
        (sight, 0.16),
        (sight + Vec3::new(-0.6, 0.0, 0.7), 0.2),
        5,
        POLYMER,
    );
    bombs(solid, army, thick);
}

/// A case of bombs in front of a mortar, and two that stand ready.
fn bombs(solid: &mut Solid, army: Army, thick: f32) {
    let case = if army == Army::Iraq { WOOD * 1.25 } else { OLIVE };
    let at = Vec3::new(8.4, -2.4, 0.8);
    solid.block(at, Vec3::new(1.9, 1.2, 0.8), case);
    solid.block(at + Vec3::Z * 0.85, Vec3::new(1.95, 1.25, 0.08), case * 0.8);
    for side in [1.6, 3.4] {
        let foot = Vec3::new(8.6, side, 0.0);
        let lift = |tall: f32| foot + Vec3::Z * tall;
        drum(solid, lift(0.0), lift(0.5), thick * 0.7, 6, GUNMETAL * 1.2);
        drum(solid, lift(0.5), lift(1.3), 0.15, 6, GUNMETAL);
        taper(solid, (lift(1.3), 0.3), (lift(2.1), thick * 0.82), 8, SHELL);
        taper(solid, (lift(2.1), thick * 0.82), (lift(3.5), 0.2), 8, SHELL);
        drum(solid, lift(3.5), lift(3.75), 0.15, 6, BRASS);
    }
}

/// The long Iraqi anti-tank gun of 100 mm: a low wide shield, two trails, a brake full of holes.
pub fn long_gun(solid: &mut Solid, palette: &Palette) {
    let (paint, dark) = (palette.hull, Tone::Dark.color(palette));
    parts::tyres(solid, palette, (-0.8, 4.7), 2.4, 0.75);
    drum(
        solid,
        Vec3::new(-0.8, -4.7, 2.4),
        Vec3::new(-0.8, 4.7, 2.4),
        0.45,
        8,
        dark,
    );
    // The shield leans back; its wings are folded behind.
    let shield = [(2.35, 2.5), (2.7, 2.5), (1.5, 8.5), (1.15, 8.5)];
    prism(solid, &shield, |_| 4.3, paint);
    let wing = [(1.95, 3.3), (2.3, 3.3), (1.3, 7.9), (0.95, 7.9)];
    for (near, far) in [(4.3, 5.9), (-5.9, -4.3)] {
        slab(solid, &wing, (near, far), paint * 0.93);
    }
    solid.block(Vec3::new(2.1, 0.0, 5.9), Vec3::new(0.5, 1.1, 0.9), paint * 0.9);
    // The cradle and the breech.
    solid.block(Vec3::new(-0.6, 0.0, 4.6), Vec3::new(2.4, 0.8, 0.7), paint * 0.85);
    solid.block(Vec3::new(-0.8, 0.0, 3.3), Vec3::new(0.9, 1.4, 0.8), dark);
    let (breech, mouth) = (Vec3::new(-4.2, 0.0, 5.6), Vec3::new(15.6, 0.0, 6.4));
    let place = frame(breech, mouth - breech);
    solid.within(place, |solid| barrel(solid, paint * 0.8));
    solid.within(place, |solid| {
        solid.block(Vec3::new(0.9, 0.0, 0.0), Vec3::new(0.9, 0.85, 0.85), dark);
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        drum(solid, at(1.8, 0.0), at(13.0, 0.0), 0.52, 10, paint * 0.8);
        drum(solid, at(1.8, 0.95), at(7.2, 0.95), 0.36, 8, paint * 0.9);
        // The sight, on the left, over the shield.
        solid.block(Vec3::new(4.6, 1.5, 2.3), Vec3::new(0.4, 0.35, 0.6), POLYMER);
        solid.bar(
            (Vec3::new(4.6, 1.5, 0.6), 0.16),
            (Vec3::new(4.6, 1.5, 2.0), 0.16),
            5,
            GUNMETAL,
        );
    });
    trails(solid, paint * 0.85);
    // A case of shells, one of them ready on it.
    let case = Vec3::new(8.0, -7.2, 0.8);
    solid.block(case, Vec3::new(2.8, 1.1, 0.8), WOOD * 1.25);
    let shell = |x: f32| case + Vec3::new(x, 0.0, 1.25);
    drum(solid, shell(-2.4), shell(0.6), 0.48, 8, BRASS);
    taper(solid, (shell(0.6), 0.46), (shell(2.4), 0.1), 8, SHELL);
}

/// The long barrel of the gun, from its breech, with its brake.
fn barrel(solid: &mut Solid, color: Vec3) {
    let at = |x: f32| Vec3::X * x;
    taper(solid, (at(13.0), 0.52), (at(18.0), 0.42), 10, color);
    drum(solid, at(18.0), at(19.9), 0.72, 10, color * 0.85);
    for ring in [18.35, 18.85, 19.35] {
        drum(solid, at(ring), at(ring + 0.2), 0.75, 10, POLYMER);
    }
}

/// Two trails that open behind the gun, each with its spade.
fn trails(solid: &mut Solid, color: Vec3) {
    for side in [-1.0, 1.0] {
        let (hinge, end) = (
            Vec3::new(-1.2, side * 1.2, 3.0),
            Vec3::new(-11.0, side * 2.7, 0.7),
        );
        solid.bar((hinge, 0.6), (end, 0.5), 6, color);
        let spade = [(-11.6, 0.0), (-10.8, 0.0), (-10.4, 1.7), (-11.2, 1.7)];
        slab(solid, &spade, (side * 2.7 - 0.9, side * 2.7 + 0.9), color * 0.8);
        let handle = end.lerp(hinge, 0.25) + Vec3::Z * 0.5;
        solid.bar(
            (handle, 0.14),
            (handle + Vec3::new(0.0, side * 0.9, 0.3), 0.14),
            4,
            GUNMETAL,
        );
    }
}
