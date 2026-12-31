//! Pieces that several armies share.

#![expect(dead_code, reason = "each army takes what it needs")]

use bevy::prelude::*;

use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::figures::statues::Body;
use crate::solid::Solid;

/// A belt around the waist.
pub fn belt(solid: &mut Solid, body: &Body, color: Vec3) {
    let ring = |up: f32| (body.hip + body.up * up, body.front * 1.48, Vec3::Y * 2.05);
    solid.tube(&[ring(0.35), ring(1.0)], 12, color);
}

/// Something square against the trunk: a pouch, a flask, a pack. `around` turns around the man, 0 in
/// front, positive towards his left; `rise` goes from his hip (0) to his chest (1).
pub fn pouch(solid: &mut Solid, body: &Body, (around, rise): (f32, f32), half: Vec3, color: Vec3) {
    let away = body.front * around.cos() * 1.5 + Vec3::Y * around.sin() * 2.1;
    let out = (body.front * around.cos() + Vec3::Y * around.sin()).normalize();
    let turn = Mat3::from_cols(out, body.up.cross(out), body.up);
    let place = Transform::from_translation(body.hip.lerp(body.chest, rise) + away + out * half.x)
        .with_rotation(Quat::from_mat3(&turn));
    solid.within(place, |solid| solid.block(Vec3::ZERO, half, color));
}

/// Both tracks of a vehicle with their road wheels: `left` and `right` are its back and its front,
/// `inner` and `outer` the distances from its middle to the sides of each track.
pub fn tracks(
    solid: &mut Solid,
    palette: &Palette,
    (left, right, top): (f32, f32, f32),
    (inner, outer): (f32, f32),
    (wheels, radius): (u8, f32),
) {
    let run = [
        (left + 1.8, 0.0),
        (right - 1.8, 0.0),
        (right - 0.4, 0.3 * top),
        (right, 0.62 * top),
        (right - 1.2, top),
        (left + 1.2, top),
        (left, 0.62 * top),
        (left + 0.4, 0.3 * top),
    ];
    let (first, last) = (left + radius + 1.3, right - radius - 1.3);
    let step = (last - first) / f32::from(wheels.max(2) - 1);
    for side in [-1.0, 1.0] {
        let slab = |y: f32| run.map(|(x, z)| Vec3::new(x, side * y, z));
        solid.between(&slab(inner), &slab(outer), Tone::Tyre.color(palette));
        for wheel in 0..wheels {
            let at = Vec3::new(first + step * f32::from(wheel), side * outer, radius + 0.5);
            solid.wheel(at, radius, 0.35, palette.hull * 0.75);
            solid.wheel(at, 0.4 * radius, 0.55, palette.hull * 0.55);
        }
    }
}

/// A pair of tyres with their hubs, `y` away from the middle of the vehicle.
pub fn tyres(solid: &mut Solid, palette: &Palette, (x, y): (f32, f32), radius: f32, half: f32) {
    for side in [-1.0, 1.0] {
        let at = Vec3::new(x, side * y, radius);
        solid.wheel(at, radius, half, Tone::Tyre.color(palette));
        solid.wheel(at, 0.52 * radius, half + 0.15, palette.hull * 0.8);
        solid.wheel(at, 0.2 * radius, half + 0.4, palette.hull * 0.55);
    }
}
