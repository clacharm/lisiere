//! Guns on their carriages, the mortar, the machine gun on its tripod, the light anti-aircraft gun.

use bevy::prelude::*;

use super::build::{barrel, brake, slab, spoked, stack, tyres};
use super::{BEECH, BRASS, BRIGHT, GUNMETAL, arms};
use crate::figures::men::Palette;
use crate::solid::Solid;

/// The dark green of shells and of their boxes.
const SHELL: Vec3 = Vec3::new(0.26, 0.31, 0.24);

/// Two legs that open behind a gun, each with its spade: from the axle to where they end.
fn split_trail(solid: &mut Solid, color: Vec3, from: Vec3, to: Vec3) {
    for way in [-1.0, 1.0] {
        let side = Vec3::new(1.0, way, 1.0);
        solid.bar((from * side, 0.45), (to * side, 0.36), 6, color);
        solid.block(to * side - Vec3::X * 0.4, Vec3::new(0.14, 0.8, 0.7), color * 0.9);
        solid.bar(
            (to * side + Vec3::Z * 0.3, 0.14),
            (to * side + Vec3::new(0.5, 0.0, 1.1), 0.14),
            4,
            BRIGHT,
        );
    }
}

/// The cradle under a barrel and the breech behind it.
fn cradle(solid: &mut Solid, color: Vec3, (x, z): (f32, f32), long: f32, thick: f32) {
    solid.block(
        Vec3::new(x + 0.42 * long, 0.0, z - 1.5 * thick),
        Vec3::new(0.42 * long, 0.9 * thick, 0.7 * thick),
        color,
    );
    solid.block(
        Vec3::new(x - 0.9, 0.0, z),
        Vec3::new(0.9, 1.5 * thick, 1.5 * thick),
        color * 0.8,
    );
    solid.bar(
        (Vec3::new(x, 0.0, z - 2.2 * thick), 0.5),
        (Vec3::new(x, 0.0, 2.4), 0.6),
        6,
        color * 0.7,
    );
}

/// An axle between the two wheels of a gun.
fn axle(solid: &mut Solid, color: Vec3, (x, y): (f32, f32), z: f32) {
    solid.bar(
        (Vec3::new(x, -y, z), 0.32),
        (Vec3::new(x, y, z), 0.32),
        6,
        color * 0.6,
    );
}

/// A sheet of armour between four corners, `thick` towards the back.
fn sheet(solid: &mut Solid, corners: [Vec3; 4], thick: f32, color: Vec3) {
    let behind = corners.map(|corner| corner - Vec3::X * thick);
    solid.between(&corners, &behind, color);
}

/// A box of shells on the ground.
fn crate_of_shells(solid: &mut Solid, at: Vec3) {
    solid.block(at + Vec3::Z * 0.7, Vec3::new(1.5, 0.9, 0.7), SHELL);
    solid.block(at + Vec3::Z * 1.42, Vec3::new(1.5, 0.9, 0.06), SHELL * 0.8);
    for way in [-1.0, 1.0] {
        solid.block(
            at + Vec3::new(way * 0.9, 0.0, 0.7),
            Vec3::new(0.1, 0.94, 0.72),
            SHELL * 0.7,
        );
    }
}

/// The small German gun against tanks: a thin barrel, a low shield whose top folds back, tyres.
pub fn door_knocker(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    tyres(solid, paint, (-0.8, 4.0), 2.5, 0.5);
    axle(solid, paint, (-0.8, 3.6), 2.5);
    split_trail(
        solid,
        paint * 0.66,
        Vec3::new(-1.0, 0.7, 3.0),
        Vec3::new(-10.5, 1.9, 0.7),
    );
    cradle(solid, paint * 0.8, (0.4, 6.2), 5.0, 0.48);
    barrel(solid, Vec3::new(0.2, 0.0, 6.2), (12.3, 0.5), 0.42, paint * 0.7);
    let low = [(1.5, 3.3), (1.8, 3.3), (2.4, 7.5), (2.1, 7.5)];
    slab(solid, &low, (-4.4, 4.4), paint);
    let high = [(2.1, 7.5), (2.4, 7.5), (1.4, 9.2), (1.1, 9.2)];
    slab(solid, &high, (-4.0, 4.0), paint * 1.06);
    solid.block(Vec3::new(-0.6, 1.0, 7.3), Vec3::new(0.5, 0.25, 0.5), GUNMETAL);
}

/// The German long gun against tanks: a muzzle brake, a low shield of leaning plates swept back on
/// both sides.
pub fn long_gun(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    tyres(solid, paint, (-0.8, 4.3), 2.4, 0.6);
    axle(solid, paint, (-0.8, 3.8), 2.4);
    split_trail(
        solid,
        paint * 0.66,
        Vec3::new(-1.0, 0.8, 2.9),
        Vec3::new(-11.2, 2.1, 0.7),
    );
    cradle(solid, paint * 0.8, (0.6, 5.8), 6.4, 0.55);
    solid.bar(
        (Vec3::new(0.4, 0.0, 5.8), 0.85),
        (Vec3::new(3.0, 0.0, 5.9), 0.7),
        8,
        paint * 0.8,
    );
    let muzzle = barrel(solid, Vec3::new(2.8, 0.0, 5.9), (12.8, 0.5), 0.5, paint * 0.7);
    brake(solid, muzzle, 0.5, paint * 0.6);
    let corner = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let middle = [
        corner(2.6, -2.8, 2.6),
        corner(2.6, 2.8, 2.6),
        corner(1.5, 2.8, 8.4),
        corner(1.5, -2.8, 8.4),
    ];
    sheet(solid, middle, 0.3, paint);
    for way in [-1.0, 1.0] {
        let wing = [
            corner(2.6, way * 2.8, 2.6),
            corner(1.2, way * 5.0, 3.6),
            corner(0.2, way * 5.0, 7.9),
            corner(1.5, way * 2.8, 8.4),
        ];
        sheet(solid, wing, 0.3, paint * 1.06);
    }
    solid.block(Vec3::new(-0.4, 1.3, 7.0), Vec3::new(0.5, 0.25, 0.6), GUNMETAL);
}

/// The German infantry gun: a short fat barrel in a box, a tall flat shield, wheels with spokes.
pub fn infantry_gun(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    spoked(solid, paint, (-0.8, 4.2), 3.2);
    axle(solid, paint, (-0.8, 3.9), 3.2);
    let trail = [(-0.6, 4.2), (-0.6, 3.0), (-9.4, 0.3), (-9.7, 1.1)];
    slab(solid, &trail, (-0.75, 0.75), paint * 0.66);
    solid.block(Vec3::new(-9.8, 0.0, 0.8), Vec3::new(0.14, 1.3, 0.75), paint * 0.6);
    let shield = [(2.6, 3.4), (2.9, 3.4), (3.3, 10.2), (3.0, 10.2)];
    for way in [-1.0, 1.0] {
        slab(solid, &shield, (way * 1.2, way * 4.9), paint);
    }
    let top = [(2.94, 9.0), (3.24, 9.0), (3.3, 10.2), (3.0, 10.2)];
    slab(solid, &top, (-1.2, 1.2), paint);
    // The barrel lies in a long box that slides back.
    let place = Transform::from_xyz(0.4, 0.0, 6.6).with_rotation(Quat::from_rotation_y(-0.17));
    solid.within(place, |solid| {
        solid.block(Vec3::new(2.4, 0.0, -0.9), Vec3::new(3.4, 1.0, 0.75), paint * 0.8);
        solid.bar(
            (Vec3::new(-0.6, 0.0, 0.3), 1.0),
            (Vec3::new(7.4, 0.0, 0.3), 0.85),
            8,
            paint * 0.7,
        );
        solid.bar(
            (Vec3::new(7.0, 0.0, 0.3), 0.98),
            (Vec3::new(7.5, 0.0, 0.3), 0.98),
            8,
            paint * 0.6,
        );
        solid.block(Vec3::new(-1.2, 0.0, 0.2), Vec3::new(0.7, 1.1, 1.1), paint * 0.62);
    });
    solid.bar(
        (Vec3::new(1.0, 0.0, 5.2), 0.6),
        (Vec3::new(-0.6, 0.0, 3.4), 0.7),
        6,
        paint * 0.6,
    );
}

/// The Italian gun against tanks: no shield, a short barrel on a low carriage with spoked wheels.
pub fn light_gun(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    spoked(solid, paint, (-0.8, 3.8), 2.4);
    axle(solid, paint, (-0.8, 3.5), 2.4);
    split_trail(
        solid,
        paint * 0.66,
        Vec3::new(-1.0, 0.7, 2.8),
        Vec3::new(-10.2, 2.0, 0.7),
    );
    cradle(solid, paint * 0.8, (0.2, 5.6), 5.6, 0.5);
    solid.bar(
        (Vec3::new(-0.2, 0.0, 5.6), 0.8),
        (Vec3::new(2.4, 0.0, 5.7), 0.62),
        8,
        paint * 0.8,
    );
    let muzzle = barrel(solid, Vec3::new(2.2, 0.0, 5.7), (8.2, 0.4), 0.45, paint * 0.7);
    solid.bar((muzzle - Vec3::X * 0.5, 0.56), (muzzle, 0.56), 8, paint * 0.6);
    // The sight on the left, a hand wheel on the right.
    solid.bar(
        (Vec3::new(-0.6, 0.9, 6.0), 0.2),
        (Vec3::new(-0.4, 0.9, 7.6), 0.26),
        5,
        GUNMETAL,
    );
    solid.wheel(Vec3::new(-1.0, -1.2, 4.9), 0.8, 0.12, GUNMETAL);
    crate_of_shells(solid, Vec3::new(4.5, -3.4, 0.0));
}

/// A mortar: a tube on its base plate and its two legs, and bombs at hand.
pub fn mortar(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let (foot, muzzle) = (Vec3::new(-2.8, 0.0, 0.9), Vec3::new(3.8, 0.0, 10.8));
    solid.block(
        Vec3::new(-2.9, 0.0, 0.45),
        Vec3::new(2.0, 1.7, 0.28),
        paint * 0.62,
    );
    solid.block(Vec3::new(-2.9, 0.0, 0.8), Vec3::new(0.3, 1.7, 0.2), paint * 0.5);
    solid.ball(foot, Vec3::splat(0.75), 0.0, 6, paint * 0.7);
    solid.bar((foot, 0.72), (muzzle, 0.72), 8, paint);
    solid.bar(
        (muzzle - (muzzle - foot) * 0.04, 0.86),
        (muzzle, 0.86),
        8,
        paint * 0.8,
    );
    // The collar on the tube, the screw across, and the two legs with their chain.
    let collar = foot.lerp(muzzle, 0.66);
    solid.bar(
        (collar - Vec3::Y * 1.2, 0.3),
        (collar + Vec3::Y * 1.2, 0.3),
        5,
        GUNMETAL,
    );
    let head = collar + Vec3::new(0.9, 0.0, -1.3);
    solid.bar((collar, 0.34), (head, 0.3), 5, GUNMETAL);
    for way in [-1.0, 1.0] {
        solid.bar((head, 0.28), (Vec3::new(4.9, way * 2.5, 0.25), 0.22), 5, GUNMETAL);
        solid.ball(
            Vec3::new(4.9, way * 2.5, 0.2),
            Vec3::new(0.5, 0.5, 0.2),
            0.0,
            6,
            GUNMETAL,
        );
    }
    let chain = Vec3::new(4.2, 0.0, 2.6);
    solid.bar(
        (chain - Vec3::Y * 1.6, 0.1),
        (chain + Vec3::Y * 1.6, 0.1),
        4,
        BRIGHT,
    );
    solid.block(
        collar + Vec3::new(-0.2, 1.4, 0.5),
        Vec3::new(0.25, 0.25, 0.5),
        GUNMETAL * 1.4,
    );
    crate_of_shells(solid, Vec3::new(-7.4, 0.0, 0.0));
    for (rank, side) in [-0.45, 0.45].into_iter().enumerate() {
        let bomb = Vec3::new(-7.6 + 0.6 * rank as f32, side, 1.9);
        solid.bar(
            (bomb - Vec3::X * 0.7, 0.42),
            (bomb + Vec3::X * 0.5, 0.36),
            6,
            SHELL * 1.25,
        );
        solid.bar(
            (bomb - Vec3::X * 1.6, 0.16),
            (bomb - Vec3::X * 0.7, 0.16),
            4,
            SHELL,
        );
    }
}

/// A machine gun on its tripod, with its belt and its box: the German one of the first years or of
/// the last ones, or the heavy Italian one with its finned barrel.
pub fn tripod(solid: &mut Solid, italian: bool, late: bool) {
    let head = Vec3::new(1.0, 0.0, 7.4);
    for foot in [
        Vec3::new(5.6, 0.0, 0.3),
        Vec3::new(-3.4, 2.1, 0.3),
        Vec3::new(-3.4, -2.1, 0.3),
    ] {
        solid.bar((head, 0.34), (foot, 0.26), 5, GUNMETAL);
        solid.ball(foot, Vec3::new(0.5, 0.5, 0.22), 0.0, 6, GUNMETAL);
    }
    solid.block(
        head + Vec3::new(0.2, 0.0, 0.4),
        Vec3::new(2.6, 0.5, 0.3),
        GUNMETAL * 1.25,
    );
    let place = Transform::from_xyz(-3.0, 0.0, 8.5).with_rotation(Quat::from_rotation_y(-0.055));
    solid.within(place, |solid| match (italian, late) {
        (true, _) => heavy_breda(solid),
        (false, true) => arms::saw(solid, 12.6, false),
        (false, false) => arms::drum_gun(solid, 12.6, false),
    });
    if italian {
        // Rounds on a rigid strip, fed from the left.
        solid.block(Vec3::new(0.4, 1.6, 8.75), Vec3::new(0.8, 1.2, 0.08), BRASS);
    } else {
        solid.block(Vec3::new(0.6, 2.4, 0.9), Vec3::new(1.5, 0.6, 0.9), GUNMETAL * 1.5);
        solid.bar(
            (Vec3::new(0.9, 0.5, 8.7), 0.26),
            (Vec3::new(0.7, 2.2, 1.8), 0.26),
            4,
            BRASS,
        );
        // The sight of the tripod.
        solid.bar(
            (Vec3::new(-0.6, -0.9, 9.5), 0.3),
            (Vec3::new(1.0, -0.9, 9.6), 0.3),
            5,
            GUNMETAL,
        );
        solid.block(Vec3::new(0.2, -0.9, 9.0), Vec3::new(0.2, 0.2, 0.4), GUNMETAL);
    }
}

/// The heavy Italian machine gun: two grips behind a square body, a thick barrel with fins.
fn heavy_breda(solid: &mut Solid) {
    let on = |along: f32, lift: f32| Vec3::new(along, 0.0, lift);
    solid.block(on(2.6, 0.05), Vec3::new(2.4, 0.55, 0.6), GUNMETAL);
    for side in [-0.4, 0.4] {
        solid.bar(
            (Vec3::new(0.2, side, 0.0), 0.22),
            (Vec3::new(-0.9, side, -0.2), 0.26),
            5,
            BEECH,
        );
    }
    solid.bar((on(5.0, 0.05), 0.55), (on(9.6, 0.05), 0.5), 8, GUNMETAL * 1.25);
    for fin in 0..7u8 {
        let along = 5.4 + 0.6 * f32::from(fin);
        solid.bar(
            (on(along, 0.05), 0.68),
            (on(along + 0.1, 0.05), 0.68),
            8,
            GUNMETAL,
        );
    }
    solid.bar((on(9.6, 0.05), 0.3), (on(11.6, 0.05), 0.28), 6, GUNMETAL);
    solid.bar((on(11.6, 0.05), 0.26), (on(12.4, 0.05), 0.46), 6, GUNMETAL);
}

/// A light gun that looks up, on its base with three feet: the German one behind its shield with
/// its magazine, the Italian one without a shield, fed by a long tray.
pub fn flak(solid: &mut Solid, palette: &Palette, italian: bool) {
    let paint = palette.hull;
    let base = [(5.6, 0.0), (-3.6, 3.3), (-3.6, -3.3)];
    stack(solid, &base, (0.7, 1.4), (0.8, 0.0), paint * 0.66);
    for (x, y) in base {
        solid.cone(Vec3::new(x * 0.95, y * 0.95, 0.05), 0.9, 0.7, 8, paint * 0.5);
    }
    solid.bar((Vec3::Z * 1.4, 1.5), (Vec3::Z * 2.4, 1.3), 10, paint * 0.7);
    solid.bar((Vec3::Z * 2.4, 0.9), (Vec3::Z * 6.0, 0.8), 8, paint * 0.8);
    let cheek = [(-2.2, 5.2), (1.6, 5.2), (2.0, 8.4), (-1.2, 7.8)];
    for way in [-1.0, 1.0] {
        slab(solid, &cheek, (way * 0.9, way * 1.2), paint);
    }
    // The seat of the gunner, behind.
    solid.block(
        Vec3::new(-3.6, 0.0, 4.4),
        Vec3::new(0.9, 0.9, 0.15),
        GUNMETAL * 1.3,
    );
    solid.block(
        Vec3::new(-4.5, 0.0, 5.3),
        Vec3::new(0.12, 0.9, 0.8),
        GUNMETAL * 1.3,
    );
    solid.bar(
        (Vec3::new(-3.4, 0.0, 4.3), 0.2),
        (Vec3::new(-1.0, 0.0, 5.4), 0.2),
        4,
        GUNMETAL,
    );
    let place = Transform::from_xyz(0.0, 0.0, 7.4).with_rotation(Quat::from_rotation_y(-0.7));
    solid.within(place, |solid| {
        solid.block(Vec3::new(-0.4, 0.0, 0.0), Vec3::new(2.4, 0.55, 0.6), paint * 0.8);
        solid.bar((Vec3::X * 2.0, 0.42), (Vec3::X * 4.0, 0.36), 7, GUNMETAL * 1.2);
        solid.bar((Vec3::X * 4.0, 0.3), (Vec3::X * 10.8, 0.27), 6, GUNMETAL * 1.2);
        solid.bar((Vec3::X * 10.8, 0.3), (Vec3::X * 11.8, 0.55), 7, GUNMETAL);
        if italian {
            solid.block(Vec3::new(0.2, 1.5, 0.1), Vec3::new(0.7, 1.4, 0.1), BRASS);
        } else {
            solid.block(Vec3::new(0.4, 1.0, 0.0), Vec3::new(0.8, 0.5, 0.4), GUNMETAL * 1.4);
        }
        // The ring of the sight.
        solid.block(Vec3::new(-1.6, 0.0, 1.1), Vec3::new(0.08, 0.45, 0.45), GUNMETAL);
    });
    if italian {
        solid.wheel(Vec3::new(-1.2, -1.5, 6.2), 0.8, 0.1, GUNMETAL);
    } else {
        let plate = [(2.5, 4.4), (2.8, 4.4), (3.5, 9.6), (3.2, 9.6)];
        for way in [-1.0, 1.0] {
            slab(solid, &plate, (way * 0.8, way * 3.7), paint);
        }
    }
    crate_of_shells(solid, Vec3::new(1.6, if italian { 3.0 } else { -3.4 }, 0.0));
}
