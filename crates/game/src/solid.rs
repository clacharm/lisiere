//! Builds small models out of simple solids, each piece with its own colour.

use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// A model being built. `z` goes up.
#[derive(Debug, Clone, Default)]
pub struct Solid {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    corners: Vec<u32>,
    /// Where the next pieces go.
    place: Transform,
    /// What turns on the rest, and around which point.
    turret: Option<Box<(Self, Vec3)>>,
}

impl Solid {
    pub const fn is_empty(&self) -> bool {
        self.corners.is_empty()
    }

    /// Moves, turns and scales the pieces that come next.
    pub const fn stand(&mut self, place: Transform) {
        self.place = place;
    }

    fn point(&mut self, point: Vec3, normal: Vec3, color: [f32; 4]) -> u32 {
        let number = u32::try_from(self.points.len()).unwrap_or(u32::MAX);
        self.points.push(self.place.transform_point(point));
        self.normals
            .push((self.place.rotation * (normal / self.place.scale)).normalize_or(Vec3::Z));
        self.colors.push(color);
        number
    }

    /// A flat side without hollows, that turns its back on a point inside the model.
    fn side(&mut self, points: &[Vec3], inside: Vec3, color: Vec3) {
        let middle = points.iter().sum::<Vec3>() / points.len().max(1) as f32;
        // The sum over the edges stays right when some points are the same.
        let normal: Vec3 = (0..points.len())
            .map(|rank| (points[rank] - middle).cross(points[(rank + 1) % points.len()] - middle))
            .sum();
        let outwards = normal.dot(middle - inside) >= 0.0;
        let normal = if outwards { normal } else { -normal }.normalize_or(Vec3::Z);
        let color = linear(color);
        let numbers: Vec<u32> = points.iter().map(|at| self.point(*at, normal, color)).collect();
        for pair in numbers.windows(2).skip(1) {
            let (one, other) = if outwards {
                (pair[0], pair[1])
            } else {
                (pair[1], pair[0])
            };
            self.corners.extend([numbers[0], one, other]);
        }
    }

    /// What lies between two outlines with as many points.
    pub fn between(&mut self, one: &[Vec3], other: &[Vec3], color: Vec3) {
        let inside = one.iter().chain(other).sum::<Vec3>() / (one.len() + other.len()).max(1) as f32;
        self.side(one, inside, color);
        self.side(other, inside, color);
        for rank in 0..one.len().min(other.len()) {
            let next = (rank + 1) % one.len();
            self.side(&[one[rank], one[next], other[next], other[rank]], inside, color);
        }
    }

    /// A box.
    pub fn block(&mut self, centre: Vec3, half: Vec3, color: Vec3) {
        let face = |x: f32| {
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(y, z)| centre + half * Vec3::new(x, y, z))
        };
        self.between(&face(-1.0), &face(1.0), color);
    }

    /// A roof with two slopes over a rectangle, its ridge along `x`.
    pub fn gable(&mut self, centre: Vec3, half: Vec2, tall: f32, color: Vec3) {
        let end = |x: f32| {
            [(-half.y, 0.0), (half.y, 0.0), (0.0, tall)].map(|(y, z)| centre + Vec3::new(x * half.x, y, z))
        };
        self.between(&end(-1.0), &end(1.0), color);
    }

    /// A round bar, thicker or thinner at its other end, with rounded ends.
    pub fn bar(&mut self, (from, thick): (Vec3, f32), (to, thin): (Vec3, f32), sides: u8, color: Vec3) {
        let Some(along) = (to - from).try_normalize() else {
            return self.ball(from, Vec3::splat(thick), 0.0, sides, color);
        };
        let across = along.any_orthonormal_vector();
        let other = along.cross(across);
        // From one tip to the other: how far along, and how wide.
        let rings = [
            (from - along * 0.8 * thick, 0.35 * thick, -0.9),
            (from, thick, 0.0),
            (to, thin, 0.0),
            (to + along * 0.8 * thin, 0.35 * thin, 0.9),
        ];
        let color = linear(color);
        let mut before: Option<Vec<u32>> = None;
        for (middle, radius, lean) in rings {
            let ring: Vec<u32> = (0..=sides)
                .map(|side| {
                    let turn = Vec2::from_angle(TAU * f32::from(side) / f32::from(sides));
                    let away = across * turn.x + other * turn.y;
                    self.point(middle + away * radius, away + along * lean, color)
                })
                .collect();
            self.join(before.as_deref(), &ring);
            before = Some(ring);
        }
    }

    /// An ellipsoid, cut below a share of its height: 0 for all of it, 1 for its upper half.
    pub fn ball(&mut self, centre: Vec3, size: Vec3, cut: f32, sides: u8, color: Vec3) {
        let color = linear(color);
        let rows = (sides / 2).max(3);
        let lowest = -PI / 2.0 * (1.0 - cut);
        let mut before: Option<Vec<u32>> = None;
        for row in 0..=rows {
            let rise = lowest + (PI / 2.0 - lowest) * f32::from(row) / f32::from(rows);
            let ring: Vec<u32> = (0..=sides)
                .map(|side| {
                    let turn = Vec2::from_angle(TAU * f32::from(side) / f32::from(sides)) * rise.cos();
                    let away = turn.extend(rise.sin());
                    self.point(centre + away * size, away / size, color)
                })
                .collect();
            self.join(before.as_deref(), &ring);
            before = Some(ring);
        }
    }

    /// Something round that changes along the way: a trunk, a coat, a helmet, a barrel. Each ring is
    /// its middle and its two half widths, across each other. Both ends are closed.
    pub fn tube(&mut self, rings: &[(Vec3, Vec3, Vec3)], sides: u8, color: Vec3) {
        let Some(((first, ..), (last, ..))) = rings.first().zip(rings.last()) else {
            return;
        };
        let around = |(middle, one, other): (Vec3, Vec3, Vec3), side: u8| {
            let turn = Vec2::from_angle(TAU * f32::from(side) / f32::from(sides));
            middle + one * turn.x + other * turn.y
        };
        let shade = linear(color);
        // Seen from the first ring, the sides must turn the right way.
        let (_, one, other) = rings[0];
        let forward = one.cross(other).dot(*last - *first) >= 0.0;
        let mut before: Option<Vec<u32>> = None;
        for (rank, ring) in rings.iter().enumerate() {
            let (low, high) = (
                rings[rank.saturating_sub(1)],
                rings[(rank + 1).min(rings.len() - 1)],
            );
            let numbers: Vec<u32> = (0..=sides)
                .map(|side| {
                    let turn = TAU * f32::from(side) / f32::from(sides);
                    let along = around(high, side) - around(low, side);
                    let across = ring.2 * turn.cos() - ring.1 * turn.sin();
                    let away = around(*ring, side) - ring.0;
                    let normal = across.cross(along);
                    let normal = if normal.dot(away) < 0.0 { -normal } else { normal };
                    self.point(
                        around(*ring, side),
                        normal
                            .try_normalize()
                            .unwrap_or_else(|| away.normalize_or(Vec3::Z)),
                        shade,
                    )
                })
                .collect();
            if forward {
                self.join(before.as_deref(), &numbers);
            } else if let Some(low) = &before {
                self.join(Some(&numbers), low);
            }
            before = Some(numbers);
        }
        let inside = rings.iter().map(|ring| ring.0).sum::<Vec3>() / rings.len() as f32;
        for end in [rings[0], rings[rings.len() - 1]] {
            let face: Vec<Vec3> = (0..sides).map(|side| around(end, side)).collect();
            self.side(&face, inside, color);
        }
    }

    /// Something already in triangles, each point with its own normal and colour.
    pub fn cast(&mut self, points: &[Vec3], normals: &[Vec3], colors: &[Vec3], corners: &[u32]) {
        let first = u32::try_from(self.points.len()).unwrap_or(u32::MAX);
        for ((point, normal), color) in points.iter().zip(normals).zip(colors) {
            self.point(*point, *normal, linear(*color));
        }
        self.corners.extend(corners.iter().map(|corner| first + corner));
    }

    /// Builds the turret of a vehicle, in the same place as the rest: it turns around the vertical line
    /// that goes through `pivot`, to look at the enemy. One turret at most: other pieces join it.
    pub fn turning(&mut self, pivot: Vec3, build: impl FnOnce(&mut Self)) {
        let pivot = self.place.transform_point(pivot);
        let mut turret = self
            .turret
            .take()
            .unwrap_or_else(|| Box::new((Self::default(), pivot)));
        turret.0.place = self.place;
        build(&mut turret.0);
        self.turret = Some(turret);
    }

    /// The mesh of the whole but its turret, then that of the turret around its pivot.
    pub fn parts(mut self) -> (Mesh, Option<(Mesh, Vec3)>) {
        let turret = self.turret.take().map(|turret| {
            let (mut solid, pivot) = *turret;
            for point in &mut solid.points {
                *point -= pivot;
            }
            (solid.mesh(), pivot)
        });
        (self.mesh(), turret)
    }

    /// Builds pieces in a place of their own, inside the current one.
    pub fn within(&mut self, place: Transform, build: impl FnOnce(&mut Self)) {
        let before = self.place;
        self.place = before.mul_transform(place);
        build(self);
        self.place = before;
    }

    /// A pointed hat, or a disc when it is not tall.
    pub fn cone(&mut self, base: Vec3, radius: f32, tall: f32, sides: u8, color: Vec3) {
        let around = |side: u8| {
            let turn = Vec2::from_angle(TAU * f32::from(side) / f32::from(sides));
            base + (turn * radius).extend(0.0)
        };
        let inside = base + Vec3::Z * tall * 0.3;
        let ring: Vec<Vec3> = (0..sides).map(around).collect();
        self.side(&ring, inside, color);
        for side in 0..sides {
            let top = base + Vec3::Z * tall;
            self.side(&[around(side), around(side + 1), top], inside, color);
        }
    }

    /// A wheel or a disc standing across `y`.
    pub fn wheel(&mut self, centre: Vec3, radius: f32, half: f32, color: Vec3) {
        let face = |y: f32| -> Vec<Vec3> {
            (0..12u8)
                .map(|side| {
                    let turn = Vec2::from_angle(TAU * f32::from(side) / 12.0) * radius;
                    centre + Vec3::new(turn.x, y * half, turn.y)
                })
                .collect()
        };
        self.between(&face(-1.0), &face(1.0), color);
    }

    fn join(&mut self, before: Option<&[u32]>, ring: &[u32]) {
        for (low, high) in before
            .into_iter()
            .flat_map(|low| low.windows(2).zip(ring.windows(2)))
        {
            self.corners
                .extend([low[0], low[1], high[1], low[0], high[1], high[0]]);
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.corners))
    }
}

/// The colours of the drawings are those of a screen; light needs the real ones.
fn linear(color: Vec3) -> [f32; 4] {
    let [red, green, blue] = color.clamp(Vec3::ZERO, Vec3::ONE).to_array();
    Color::srgb(red, green, blue).to_linear().to_f32_array()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turret_is_apart_and_turns_around_its_pivot() {
        let mut solid = Solid::default();
        solid.stand(Transform::from_xyz(0.0, 0.0, 5.0));
        solid.block(Vec3::ZERO, Vec3::ONE, Vec3::ONE);
        solid.turning(Vec3::X, |solid| solid.block(Vec3::X, Vec3::ONE, Vec3::ONE));
        let (hull, turret) = solid.parts();
        let (turret, pivot) = turret.expect("a turret");
        assert_eq!(pivot, Vec3::new(1.0, 0.0, 5.0));
        assert_eq!(hull.count_vertices(), turret.count_vertices());
        let points = turret
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|own| own.as_float3());
        assert!(
            points
                .expect("points")
                .iter()
                .flatten()
                .all(|part| part.abs() <= 1.0)
        );
    }

    #[test]
    fn solids_are_closed_and_look_outwards() {
        let mut solid = Solid::default();
        solid.block(Vec3::Z, Vec3::ONE, Vec3::ONE);
        solid.gable(Vec3::new(0.0, 0.0, 2.0), Vec2::ONE, 1.0, Vec3::ONE);
        solid.bar((Vec3::ZERO, 1.0), (Vec3::Z * 4.0, 0.5), 8, Vec3::ONE);
        solid.ball(Vec3::ZERO, Vec3::ONE, 1.0, 8, Vec3::ONE);
        solid.cone(Vec3::ZERO, 2.0, 3.0, 6, Vec3::ONE);
        let ring = |z: f32, wide: f32| (Vec3::Z * z, Vec3::X * wide, Vec3::Y * wide);
        solid.tube(&[ring(0.0, 1.0), ring(2.0, 2.0), ring(3.0, 0.5)], 8, Vec3::ONE);
        assert!(!solid.is_empty());
        assert_eq!(solid.points.len(), solid.normals.len());
        assert!(
            solid
                .normals
                .iter()
                .all(|normal| (normal.length() - 1.0).abs() < 1e-3)
        );
        assert!(
            solid
                .corners
                .iter()
                .all(|corner| (*corner as usize) < solid.points.len())
        );

        // A tube is seen from outside, whichever way it goes.
        for way in [-1.0, 1.0] {
            let ring = |z: f32| (Vec3::Z * z * way, Vec3::X, Vec3::Y);
            let mut tube = Solid::default();
            tube.tube(&[ring(-1.0), ring(1.0)], 8, Vec3::ONE);
            for corner in tube.corners.as_chunks::<3>().0 {
                let [a, b, c] = corner.map(|corner| tube.points[corner as usize]);
                assert!((b - a).cross(c - a).dot(a + b + c) > 0.0, "seen from outside");
            }
        }

        let mut block = Solid::default();
        block.block(Vec3::ZERO, Vec3::ONE, Vec3::ONE);
        assert!(
            block
                .points
                .iter()
                .zip(&block.normals)
                .all(|(point, normal)| point.dot(*normal) > 0.0)
        );
        for corner in block.corners.as_chunks::<3>().0 {
            let [a, b, c] = corner.map(|corner| block.points[corner as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0, "seen from outside");
        }
    }
}
