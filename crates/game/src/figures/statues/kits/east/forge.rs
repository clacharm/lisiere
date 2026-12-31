//! The shapes that the machines and the weapons of the east are made of.

use bevy::prelude::*;

use crate::solid::Solid;

/// A piece drawn from the side, with its own half width at each corner: `(x, z, half)`.
pub fn shell(solid: &mut Solid, corners: &[(f32, f32, f32)], color: Vec3) {
    let side = |way: f32| -> Vec<Vec3> {
        corners
            .iter()
            .map(|&(x, z, half)| Vec3::new(x, way * half, z))
            .collect()
    };
    solid.between(&side(-1.0), &side(1.0), color);
}

/// A piece drawn from the side, between two distances from the middle.
pub fn slab(solid: &mut Solid, corners: &[(f32, f32)], (near, far): (f32, f32), color: Vec3) {
    let side = |y: f32| -> Vec<Vec3> { corners.iter().map(|&(x, z)| Vec3::new(x, y, z)).collect() };
    solid.between(&side(near), &side(far), color);
}

/// A round piece with flat ends, thicker or thinner at its other end.
pub fn drum(solid: &mut Solid, (from, thick): (Vec3, f32), (to, thin): (Vec3, f32), sides: u8, color: Vec3) {
    let along = (to - from).normalize_or(Vec3::Z);
    let (one, other) = along.any_orthonormal_pair();
    let rings = [(from, one * thick, other * thick), (to, one * thin, other * thin)];
    solid.tube(&rings, sides, color);
}

/// Rings one above the other, in a place of their own: `(height, half length, half width)`.
pub fn stack(solid: &mut Solid, place: Transform, rings: &[(f32, f32, f32)], sides: u8, color: Vec3) {
    let rings: Vec<(Vec3, Vec3, Vec3)> = rings
        .iter()
        .map(|&(z, long, wide)| (Vec3::Z * z, Vec3::X * long, Vec3::Y * wide))
        .collect();
    solid.within(place, |solid| solid.tube(&rings, sides, color));
}

/// Rings one after the other along `x`: `(x, z, half width, half height)`.
pub fn spindle(solid: &mut Solid, rings: &[(f32, f32, f32, f32)], sides: u8, color: Vec3) {
    let rings: Vec<(Vec3, Vec3, Vec3)> = rings
        .iter()
        .map(|&(x, z, wide, tall)| (Vec3::new(x, 0.0, z), Vec3::Y * wide, Vec3::Z * tall))
        .collect();
    solid.tube(&rings, sides, color);
}

/// A box in a place of its own.
pub fn crate_at(solid: &mut Solid, place: Transform, half: Vec3, color: Vec3) {
    solid.within(place, |solid| solid.block(Vec3::ZERO, half, color));
}

/// A place whose `x` goes from a point towards another one, and whose `y` stays level.
pub fn towards(from: Vec3, to: Vec3) -> Transform {
    let x = (to - from).normalize_or(Vec3::X);
    let y = Vec3::Z.cross(x).normalize_or(Vec3::Y);
    let turn = Mat3::from_cols(x, y, x.cross(y));
    Transform::from_translation(from).with_rotation(Quat::from_mat3(&turn))
}

/// A point at the side of a machine.
pub const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A thin rod between two points.
pub fn rod(solid: &mut Solid, from: Vec3, to: Vec3, thick: f32, color: Vec3) {
    solid.bar((from, thick), (to, thick), 6, color);
}
