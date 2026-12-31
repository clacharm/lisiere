//! Shapes that the kits of Asia build their pieces with.

use bevy::prelude::*;

use crate::solid::Solid;

/// A piece drawn from the side, as `(x, z)` corners without hollows: `half` wide around `y`.
pub fn slab(solid: &mut Solid, corners: &[(f32, f32)], (y, half): (f32, f32), color: Vec3) {
    let side = |at: f32| -> Vec<Vec3> { corners.iter().map(|&(x, z)| Vec3::new(x, at, z)).collect() };
    solid.between(&side(y - half), &side(y + half), color);
}

/// The same around the middle, with a half width at its lowest corner and another at its highest.
pub fn taper(solid: &mut Solid, corners: &[(f32, f32)], (wide, narrow): (f32, f32), color: Vec3) {
    let low = corners.iter().map(|corner| corner.1).fold(f32::MAX, f32::min);
    let high = corners.iter().map(|corner| corner.1).fold(f32::MIN, f32::max);
    let half = |z: f32| wide + (narrow - wide) * (z - low) / (high - low).max(0.01);
    let side = |way: f32| -> Vec<Vec3> {
        corners
            .iter()
            .map(|&(x, z)| Vec3::new(x, way * half(z), z))
            .collect()
    };
    solid.between(&side(-1.0), &side(1.0), color);
}

/// A piece drawn from above, as `(x, y)` corners without hollows, from a height to another. Its top
/// is `shrink` times its bottom, around a point.
pub fn deck(
    solid: &mut Solid,
    outline: &[(f32, f32)],
    (low, high): (f32, f32),
    (centre, shrink): (Vec2, f32),
    color: Vec3,
) {
    let bottom: Vec<Vec3> = outline.iter().map(|&(x, y)| Vec3::new(x, y, low)).collect();
    let top: Vec<Vec3> = outline
        .iter()
        .map(|&(x, y)| (centre + (Vec2::new(x, y) - centre) * shrink).extend(high))
        .collect();
    solid.between(&bottom, &top, color);
}

/// A box, from its lowest corner to its highest.
pub fn brick(solid: &mut Solid, low: Vec3, high: Vec3, color: Vec3) {
    solid.block((low + high) / 2.0, (high - low) / 2.0, color);
}

/// A round piece with flat ends, wider or narrower at its other end.
pub fn drum(solid: &mut Solid, (from, wide): (Vec3, f32), (to, narrow): (Vec3, f32), sides: u8, color: Vec3) {
    let along = (to - from).normalize_or(Vec3::Z);
    let one = along.any_orthonormal_vector();
    let other = along.cross(one);
    let rings = [
        (from, one * wide, other * wide),
        (to, one * narrow, other * narrow),
    ];
    solid.tube(&rings, sides, color);
}

/// A thin bar along `x`, `side` away from the middle and `lift` high.
pub fn rod(solid: &mut Solid, (from, to): (f32, f32), (side, lift): (f32, f32), thick: f32, color: Vec3) {
    let ends = (Vec3::new(from, side, lift), Vec3::new(to, side, lift));
    solid.bar((ends.0, thick), (ends.1, thick), 6, color);
}

/// A line of bars through points.
pub fn wire(solid: &mut Solid, path: &[Vec3], thick: f32, sides: u8, color: Vec3) {
    for pair in path.windows(2) {
        solid.bar((pair[0], thick), (pair[1], thick), sides, color);
    }
}

/// A place whose `x` goes from a point towards another, and whose `y` stays level.
pub fn aim(from: Vec3, to: Vec3) -> Transform {
    let along = (to - from).normalize_or(Vec3::X);
    let side = Vec3::Z.cross(along).normalize_or(Vec3::Y);
    let turn = Mat3::from_cols(along, side, along.cross(side));
    Transform::from_translation(from).with_rotation(Quat::from_mat3(&turn))
}
