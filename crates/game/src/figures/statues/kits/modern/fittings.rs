//! What is bolted on the machines: hatches, lamps, aerials, machine guns, bags.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::shape::{drum, taper};
use super::{GUNMETAL, OLIVE, POLYMER};
use crate::figures::men::Palette;
use crate::solid::Solid;

const LAMP: Vec3 = Vec3::new(0.9, 0.88, 0.72);
/// Bags and rolled canvas tied on the outside.
pub const BAGS: Vec3 = Vec3::new(0.42, 0.42, 0.28);
const BLADE: Vec3 = Vec3::new(0.2, 0.21, 0.2);

/// A round hatch lying on a roof.
pub fn hatch(solid: &mut Solid, at: Vec3, radius: f32, color: Vec3) {
    drum(solid, at, at + Vec3::Z * 0.22, radius, 10, color);
    drum(
        solid,
        at + Vec3::Z * 0.22,
        at + Vec3::Z * 0.34,
        radius * 0.5,
        8,
        color * 0.85,
    );
}

/// A raised ring with its hatch, for the chief of a vehicle.
pub fn cupola(solid: &mut Solid, at: Vec3, radius: f32, color: Vec3) {
    drum(solid, at, at + Vec3::Z * 0.6, radius, 10, color);
    for step in 0..6u8 {
        let turn = Vec2::from_angle(TAU * f32::from(step) / 6.0) * radius;
        let glass = at + turn.extend(0.35);
        solid.block(glass, Vec3::splat(0.2), POLYMER);
    }
    hatch(solid, at + Vec3::Z * 0.6, radius * 0.8, color * 0.92);
}

/// A lamp that looks forward.
pub fn lamp(solid: &mut Solid, at: Vec3, radius: f32, color: Vec3) {
    drum(solid, at - Vec3::X * 0.45, at, radius, 8, color);
    drum(solid, at, at + Vec3::X * 0.06, radius * 0.75, 8, LAMP);
}

/// A whip aerial on its foot.
pub fn aerial(solid: &mut Solid, foot: Vec3, tall: f32) {
    drum(solid, foot, foot + Vec3::Z * 0.7, 0.22, 6, POLYMER);
    let top = foot + Vec3::new(-0.08 * tall, 0.0, tall);
    solid.bar((foot + Vec3::Z * 0.7, 0.09), (top, 0.06), 4, POLYMER * 1.4);
}

/// A heavy machine gun on its pin, looking forward: its box of cartridges is on its left.
pub fn heavy_gun(solid: &mut Solid, pin: Vec3) {
    drum(solid, pin - Vec3::Z * 0.7, pin, 0.2, 6, GUNMETAL);
    solid.block(
        pin + Vec3::new(-0.1, 0.0, 0.3),
        Vec3::new(1.1, 0.26, 0.3),
        GUNMETAL,
    );
    let muzzle = pin + Vec3::new(1.0, 0.0, 0.35);
    drum(solid, muzzle, muzzle + Vec3::X * 1.6, 0.22, 6, GUNMETAL * 1.15);
    drum(
        solid,
        muzzle + Vec3::X * 1.6,
        muzzle + Vec3::X * 3.6,
        0.13,
        6,
        GUNMETAL,
    );
    solid.block(
        pin + Vec3::new(0.1, 0.62, 0.15),
        Vec3::new(0.5, 0.34, 0.38),
        OLIVE,
    );
    for side in [-0.25, 0.25] {
        let grip = pin + Vec3::new(-1.2, side, 0.3);
        solid.bar((grip, 0.1), (grip - Vec3::X * 0.5, 0.1), 4, POLYMER);
    }
}

/// A man standing in a hatch: his shoulders and his helmet.
pub fn crewman(solid: &mut Solid, at: Vec3, palette: &Palette) {
    solid.ball(at, Vec3::new(0.85, 1.35, 1.0), 0.0, 8, palette.cloth);
    let head = at + Vec3::new(0.1, 0.0, 1.35);
    solid.ball(head, Vec3::new(0.7, 0.65, 0.75), 0.0, 8, palette.skin);
    solid.ball(
        head + Vec3::new(-0.08, 0.0, 0.1),
        Vec3::new(0.82, 0.84, 0.8),
        0.85,
        8,
        palette.cloth * 0.8,
    );
}

/// A row of small tubes that throw smoke, on the side of a turret.
pub fn smoke(solid: &mut Solid, at: Vec3, out: Vec3, color: Vec3) {
    solid.block(at, Vec3::new(0.7, 0.3, 0.45), color);
    for step in [-0.42, 0.0, 0.42] {
        let foot = at + Vec3::new(step, 0.0, 0.1);
        let aim = (out + Vec3::new(0.6, 0.0, 0.5)).normalize_or(Vec3::Z);
        drum(solid, foot, foot + aim * 0.75, 0.2, 6, POLYMER * 1.2);
    }
}

/// A bag or a rolled sheet tied on a vehicle, along `y`.
pub fn bundle(solid: &mut Solid, at: Vec3, half: f32, thick: f32, color: Vec3) {
    solid.bar(
        (at - Vec3::Y * half, thick),
        (at + Vec3::Y * half, thick),
        7,
        color,
    );
    for side in [-0.5, 0.5] {
        let strap = at + Vec3::Y * half * side;
        drum(
            solid,
            strap - Vec3::Y * 0.1,
            strap + Vec3::Y * 0.1,
            thick + 0.05,
            7,
            POLYMER * 1.3,
        );
    }
}

/// The blades of a rotor around its hub, lying flat.
pub fn rotor(solid: &mut Solid, hub: Vec3, blades: u8, radius: f32, chord: f32) {
    drum(
        solid,
        hub - Vec3::Z * 0.5,
        hub + Vec3::Z * 0.25,
        0.75,
        8,
        GUNMETAL,
    );
    solid.ball(
        hub + Vec3::Z * 0.25,
        Vec3::new(0.6, 0.6, 0.35),
        0.0,
        6,
        GUNMETAL * 1.2,
    );
    for blade in 0..blades {
        let turn = TAU * (f32::from(blade) + 0.3) / f32::from(blades);
        let place = Transform::from_translation(hub).with_rotation(Quat::from_rotation_z(turn));
        solid.within(place, |solid| {
            solid.block(
                Vec3::X * (0.5 * radius + 0.3),
                Vec3::new(0.5 * radius - 0.3, chord, 0.07),
                BLADE,
            );
            solid.bar((Vec3::ZERO, 0.16), (Vec3::X * 1.4, 0.16), 4, GUNMETAL);
        });
    }
}

/// The small rotor of a tail, standing against one side of the fin: two pairs of blades.
pub fn tail_rotor(solid: &mut Solid, hub: Vec3, radius: f32, angles: [f32; 2]) {
    drum(
        solid,
        hub - Vec3::Y * 0.35,
        hub + Vec3::Y * 0.35,
        0.3,
        6,
        GUNMETAL,
    );
    for angle in angles {
        let place = Transform::from_translation(hub).with_rotation(Quat::from_rotation_y(angle));
        solid.within(place, |solid| {
            solid.block(Vec3::ZERO, Vec3::new(radius, 0.06, 0.22), BLADE);
        });
    }
}

/// A wheel of an aircraft on the ground side of its leg.
pub fn landing_wheel(solid: &mut Solid, top: Vec3, at: Vec3, radius: f32) {
    solid.bar((top, 0.3), (at, 0.24), 6, GUNMETAL * 1.2);
    solid.wheel(at, radius, 0.45, POLYMER * 0.9);
    solid.wheel(at, 0.45 * radius, 0.52, GUNMETAL * 1.4);
}

/// A barrel of a tank gun along `x`, with thicker parts: each one from where to where, and how thick.
pub fn barrel(
    solid: &mut Solid,
    from: Vec3,
    long: f32,
    thick: f32,
    sleeves: &[(f32, f32, f32)],
    color: Vec3,
) {
    let at = |far: f32| from + Vec3::new(far, 0.0, 0.008 * far);
    taper(solid, (at(0.0), thick * 1.12), (at(long), thick), 10, color);
    for &(start, end, wide) in sleeves {
        drum(solid, at(start), at(end), wide, 10, color * 0.92);
    }
    drum(solid, at(long), at(long + 0.04), thick * 0.6, 8, POLYMER * 0.8);
}
