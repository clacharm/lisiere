//! The shapes that the modern kits are built with.

use bevy::prelude::*;

use crate::solid::Solid;

/// A flat piece drawn from the side (`x` and `z`), from one distance to the middle to another.
pub fn slab(solid: &mut Solid, outline: &[(f32, f32)], (near, far): (f32, f32), color: Vec3) {
    let face = |y: f32| -> Vec<Vec3> { outline.iter().map(|&(x, z)| Vec3::new(x, y, z)).collect() };
    solid.between(&face(near), &face(far), color);
}

/// A piece drawn from the side, as wide on both sides of the middle as asked at each height. Its
/// sides stay flat when the width changes evenly with the height.
pub fn prism(solid: &mut Solid, outline: &[(f32, f32)], half: impl Fn(f32) -> f32, color: Vec3) {
    let face = |way: f32| -> Vec<Vec3> {
        outline
            .iter()
            .map(|&(x, z)| Vec3::new(x, way * half(z), z))
            .collect()
    };
    solid.between(&face(-1.0), &face(1.0), color);
}

/// Layers seen from above, one over the other. Each one is its height and the left half of its
/// outline, from the back to the front: the right half mirrors it.
pub fn stack(solid: &mut Solid, layers: &[(f32, &[(f32, f32)])], color: Vec3) {
    let outline = |&(z, half): &(f32, &[(f32, f32)])| -> Vec<Vec3> {
        let left = half.iter().map(|&(x, y)| Vec3::new(x, y, z));
        let right = half.iter().rev().map(|&(x, y)| Vec3::new(x, -y, z));
        left.chain(right).collect()
    };
    for pair in layers.windows(2) {
        solid.between(&outline(&pair[0]), &outline(&pair[1]), color);
    }
}

/// A round piece with flat ends, wider or thinner at its other end.
pub fn taper(solid: &mut Solid, (from, thick): (Vec3, f32), (to, thin): (Vec3, f32), sides: u8, color: Vec3) {
    let Some(along) = (to - from).try_normalize() else {
        return;
    };
    let across = along.any_orthonormal_vector();
    let other = along.cross(across);
    let ring = |at: Vec3, radius: f32| (at, across * radius, other * radius);
    solid.tube(&[ring(from, thick), ring(to, thin)], sides, color);
}

/// A cylinder with flat ends.
pub fn drum(solid: &mut Solid, from: Vec3, to: Vec3, radius: f32, sides: u8, color: Vec3) {
    taper(solid, (from, radius), (to, radius), sides, color);
}

/// A cylinder along `x`, at a height, in the middle.
pub fn pipe(solid: &mut Solid, (from, to): (f32, f32), lift: f32, radius: f32, color: Vec3) {
    drum(
        solid,
        Vec3::new(from, 0.0, lift),
        Vec3::new(to, 0.0, lift),
        radius,
        8,
        color,
    );
}

/// A place whose `x` goes along a direction, its `y` staying level.
pub fn frame(at: Vec3, along: Vec3) -> Transform {
    let along = along.normalize_or(Vec3::X);
    let level = Vec3::Z.cross(along).normalize_or(Vec3::Y);
    let turn = Mat3::from_cols(along, level, along.cross(level));
    Transform::from_translation(at).with_rotation(Quat::from_mat3(&turn))
}

/// A place leaning up by an angle, in radians.
pub fn raised(at: Vec3, angle: f32) -> Transform {
    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(-angle))
}

/// A window on a flat face with four corners, a little smaller than it. `inside` is any point
/// behind the face.
pub fn pane(solid: &mut Solid, corners: [Vec3; 4], inside: Vec3, share: f32, color: Vec3) {
    let middle = corners.iter().sum::<Vec3>() / 4.0;
    let normal = (corners[1] - corners[0])
        .cross(corners[3] - corners[0])
        .normalize_or(Vec3::Z);
    let out = if normal.dot(middle - inside) < 0.0 {
        -normal
    } else {
        normal
    };
    let ring = |lift: f32| corners.map(|corner| middle + (corner - middle) * share + out * lift);
    solid.between(&ring(-0.1), &ring(0.07), color);
}

/// The same point on the other side of a machine.
pub const fn across(point: Vec3) -> Vec3 {
    Vec3::new(point.x, -point.y, point.z)
}
