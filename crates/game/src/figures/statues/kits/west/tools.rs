//! Small pieces and colours that the men and the machines of the three armies share.

use bevy::prelude::*;

use crate::figures::men::Palette;
use crate::figures::statues::Body;
use crate::solid::Solid;

use super::{Army, Grade, hats};

/// Fawn leather: French belts and pouches, holsters.
pub const LEATHER: Vec3 = Vec3::new(0.42, 0.25, 0.13);
/// British webbing, scrubbed pale.
pub const WEBBING: Vec3 = Vec3::new(0.76, 0.77, 0.56);
/// The khaki canvas of American belts, packs and leggings.
pub const CANVAS: Vec3 = Vec3::new(0.8, 0.76, 0.58);
pub const BRASS: Vec3 = Vec3::new(0.74, 0.57, 0.24);
/// Bare steel: bayonets, tracks that shine, mess tins.
pub const BRIGHT: Vec3 = Vec3::new(0.56, 0.58, 0.6);
/// An exhaust pipe that has burnt.
pub const RUST: Vec3 = Vec3::new(0.4, 0.26, 0.19);
/// The glass of a lamp.
pub const LENS: Vec3 = Vec3::new(0.9, 0.88, 0.72);
/// The planks of a crate or of a deck.
pub const PLANKS: Vec3 = Vec3::new(0.62, 0.5, 0.33);
/// The two sides of a vehicle or of a man.
pub const SIDES: [f32; 2] = [-1.0, 1.0];

/// A ring that lies flat, for a tube that stands.
pub fn ring(at: Vec3, long: f32, wide: f32) -> (Vec3, Vec3, Vec3) {
    (at, Vec3::X * long, Vec3::Y * wide)
}

/// A place of its own: `x` goes from one point towards another, `z` stays as upright as it can.
pub fn towards(from: Vec3, to: Vec3) -> Transform {
    let along = (to - from).normalize_or(Vec3::X);
    let side = Vec3::Z.cross(along).normalize_or(Vec3::Y);
    let turn = Mat3::from_cols(along, side, along.cross(side));
    Transform::from_translation(from).with_rotation(Quat::from_mat3(&turn))
}

/// A thin rod, as thick all along.
pub fn rod(solid: &mut Solid, from: Vec3, to: Vec3, thick: f32, color: Vec3) {
    solid.bar((from, thick), (to, thick), 6, color);
}

/// A round piece with flat ends: a drum, a roller, a cupola.
pub fn drum(solid: &mut Solid, from: Vec3, to: Vec3, radius: f32, color: Vec3) {
    let across = (to - from).normalize_or(Vec3::Z).any_orthonormal_vector() * radius;
    let other = (to - from).normalize_or(Vec3::Z).cross(across);
    solid.tube(&[(from, across, other), (to, across, other)], 12, color);
}

/// A box between two corners.
pub fn chest(solid: &mut Solid, low: Vec3, high: Vec3, color: Vec3) {
    solid.block((low + high) / 2.0, (high - low) / 2.0, color);
}

/// A box that lies on both sides of the middle: from `back` to `front`, as wide as asked, between two
/// heights.
pub fn deck(solid: &mut Solid, (back, front): (f32, f32), half: f32, (low, high): (f32, f32), color: Vec3) {
    chest(
        solid,
        Vec3::new(back, -half, low),
        Vec3::new(front, half, high),
        color,
    );
}

/// A piece drawn from the side, as wide as asked at each of its corners, across the middle.
pub fn prism(solid: &mut Solid, outline: &[(f32, f32)], half: impl Fn(f32, f32) -> f32, color: Vec3) {
    let side = |way: f32| -> Vec<Vec3> {
        outline
            .iter()
            .map(|&(x, z)| Vec3::new(x, way * half(x, z), z))
            .collect()
    };
    solid.between(&side(-1.0), &side(1.0), color);
}

/// A piece drawn from the side, between two distances from the middle.
pub fn slab(solid: &mut Solid, outline: &[(f32, f32)], (near, far): (f32, f32), color: Vec3) {
    let side = |y: f32| -> Vec<Vec3> { outline.iter().map(|&(x, z)| Vec3::new(x, y, z)).collect() };
    solid.between(&side(near), &side(far), color);
}

/// A cast turret, or anything round that stands: each ring is where its middle is along the vehicle,
/// its height, then half its length and half its width.
pub fn cast(solid: &mut Solid, rings: &[[f32; 4]], color: Vec3) {
    let rings: Vec<_> = rings
        .iter()
        .map(|&[x, z, long, wide]| ring(Vec3::new(x, 0.0, z), long, wide))
        .collect();
    solid.tube(&rings, 16, color);
}

/// A lamp that looks forward.
pub fn lamp(solid: &mut Solid, at: Vec3, radius: f32, color: Vec3) {
    solid.ball(at, Vec3::new(0.7 * radius, radius, radius), 0.0, 8, color * 0.7);
    solid.ball(
        at + Vec3::X * 0.4 * radius,
        Vec3::new(0.45 * radius, 0.8 * radius, 0.8 * radius),
        0.0,
        8,
        LENS,
    );
}

/// A whip aerial.
pub fn aerial(solid: &mut Solid, foot: Vec3, tall: f32) {
    let steel = crate::figures::men::STEEL;
    rod(solid, foot, foot + Vec3::Z * 0.8, 0.22, steel);
    solid.bar(
        (foot + Vec3::Z * 0.8, 0.1),
        (foot + Vec3::new(-0.6, 0.0, tall), 0.05),
        5,
        steel,
    );
}

/// A man of a crew seen from the chest up, his head at `head`, who looks forward. Vehicles are
/// smaller than their men would ask: he is as small as they are.
pub fn bust(solid: &mut Solid, head: Vec3, palette: &Palette, army: Army) {
    let place = Transform::from_translation(head).with_scale(Vec3::splat(0.62));
    solid.within(place, |solid| {
        let chest = Vec3::Z * -2.6;
        let trunk = [
            ring(chest - Vec3::Z * 2.4, 1.3, 2.0),
            ring(chest, 1.45, 2.2),
            ring(chest + Vec3::Z * 0.9, 0.9, 1.4),
        ];
        solid.tube(&trunk, 10, palette.cloth);
        solid.bar((chest + Vec3::Z * 0.8, 0.7), (Vec3::ZERO, 0.7), 6, palette.skin);
        solid.ball(Vec3::ZERO, Vec3::new(1.4, 1.25, 1.6), 0.0, 8, palette.skin);
        if !hats::wear(solid, Vec3::ZERO, palette, army, Grade::Plain) {
            solid.ball(Vec3::Z * 0.1, Vec3::splat(2.0), 1.0, 10, palette.hat());
        }
    });
}

/// A point on the trunk of a man: `around` turns around him, 0 in front and positive towards his
/// left; `rise` goes from his hip (0) to his chest (1); `out` is 1 on his uniform.
pub fn spot(body: &Body, around: f32, rise: f32, out: f32) -> Vec3 {
    let away = body.front * around.cos() * 1.5 + Vec3::Y * around.sin() * 2.1;
    body.hip.lerp(body.chest, rise) + away * out
}

/// A strap that follows points on the trunk of a man.
pub fn strap(solid: &mut Solid, body: &Body, path: &[(f32, f32, f32)], color: Vec3) {
    for pair in path.windows(2) {
        let [from, to] = [pair[0], pair[1]].map(|(around, rise, out)| spot(body, around, rise, out));
        solid.bar((from, 0.24), (to, 0.24), 5, color);
    }
}

/// Something square against the trunk of a man, at a [`spot`]: a pouch, a pack, a case.
pub fn pouch(solid: &mut Solid, body: &Body, (around, rise, out): (f32, f32, f32), half: Vec3, color: Vec3) {
    let facing = (body.front * around.cos() + Vec3::Y * around.sin()).normalize_or(Vec3::X);
    let turn = Mat3::from_cols(facing, body.up.cross(facing), body.up);
    let place = Transform::from_translation(spot(body, around, rise, out) + facing * half.x)
        .with_rotation(Quat::from_mat3(&turn));
    solid.within(place, |solid| solid.block(Vec3::ZERO, half, color));
}
