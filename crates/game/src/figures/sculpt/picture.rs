//! The drawing of a creature on its counter: its cast, seen from the side.

use bevy::prelude::*;

use super::Cast;
use crate::figures::shapes::INK;
use crate::noise::fade;

/// Points of the picture along one unit of the board.
const FINE: f32 = 8.0;
/// How wide the outline is, in units of the board.
const OUTLINE: f32 = 0.42;
/// How far around the creature the distance is known.
const AROUND: f32 = 2.0;

/// A creature drawn from the side, looking to the right.
#[derive(Debug, Clone)]
pub struct Picture {
    low: Vec2,
    size: UVec2,
    /// For each point: its colour, and how far it is from the creature, negative inside.
    points: Vec<(Vec3, f32)>,
}

impl Picture {
    /// The creature with its feet at `ground`, `zoom` units of the board for a metre.
    pub fn of(cast: &Cast, ground: Vec2, zoom: f32) -> Self {
        // A little from the front and from above: both sides of the creature show.
        let (turn, rise) = (-cast.aside, 0.2f32);
        let toward = Vec3::new(turn.cos() * rise.cos(), turn.sin() * rise.cos(), rise.sin());
        let right = Vec3::Z.cross(toward).normalize();
        let up = toward.cross(right);
        let seen: Vec<Vec3> = cast
            .points
            .iter()
            .map(|at| Vec3::new(at.dot(right), at.dot(up), at.dot(toward)) * zoom)
            .collect();
        let bounds = |pick: fn(Vec3, Vec3) -> Vec3, from: Vec3| seen.iter().copied().fold(from, pick);
        let (least, most) = (bounds(Vec3::min, Vec3::MAX), bounds(Vec3::max, Vec3::MIN));
        let shift = ground - Vec2::new(f32::midpoint(least.x, most.x), least.y);
        let low = least.truncate() + shift - AROUND;
        let size = ((most - least).truncate() + 2.0 * AROUND) * FINE;
        let mut picture = Self {
            low,
            size: size.ceil().as_uvec2() + 1,
            points: Vec::new(),
        };
        picture.points = vec![(INK, f32::MAX); (picture.size.x * picture.size.y) as usize];
        picture.fill(cast, &seen, shift - low);
        picture.measure();
        picture
    }

    fn fill(&mut self, cast: &Cast, seen: &[Vec3], shift: Vec2) {
        let sun = Vec3::new(-0.45, -0.5, 0.8).normalize();
        let mut depth = vec![f32::MIN; self.points.len()];
        for corners in cast.corners.as_chunks::<3>().0 {
            let numbers = corners.map(|number| number as usize);
            let [a, b, c] = numbers.map(|number| ((seen[number].truncate() + shift) * FINE, seen[number].z));
            let area = (b.0 - a.0).perp_dot(c.0 - a.0);
            // Seen from behind.
            if area <= 1e-6 {
                continue;
            }
            let (low, high) = (a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0));
            for y in low.y as u32..=(high.y as u32).min(self.size.y - 1) {
                for x in low.x as u32..=(high.x as u32).min(self.size.x - 1) {
                    let at = Vec2::new(x as f32, y as f32) + 0.5;
                    let one = (b.0 - at).perp_dot(c.0 - at) / area;
                    let two = (c.0 - at).perp_dot(a.0 - at) / area;
                    let three = 1.0 - one - two;
                    let place = (y * self.size.x + x) as usize;
                    let deep = one * a.1 + two * b.1 + three * c.1;
                    if one.min(two).min(three) < 0.0 || deep <= depth[place] {
                        continue;
                    }
                    depth[place] = deep;
                    let mix = |values: &[Vec3]| {
                        values[numbers[0]] * one + values[numbers[1]] * two + values[numbers[2]] * three
                    };
                    let normal = mix(&cast.normals).normalize_or(Vec3::Z);
                    let light = 0.6 + 0.16 * normal.z + 0.75 * normal.dot(sun).max(0.0);
                    let shine = 0.3 * normal.dot(sun).max(0.0).powi(18);
                    self.points[place] = (mix(&cast.colors) * light + shine, -1.0);
                }
            }
        }
        self.edges(&depth);
    }

    /// Darkens where one part of the creature passes in front of another.
    fn edges(&mut self, depth: &[f32]) {
        let wide = self.size.x as usize;
        for place in wide..depth.len().saturating_sub(wide) {
            let nearest = [place - 1, place + 1, place - wide, place + wide]
                .map(|next| depth[next])
                .into_iter()
                .fold(f32::MIN, f32::max);
            if depth[place] > f32::MIN && nearest - depth[place] > 1.6 {
                self.points[place].0 *= 0.45;
            }
        }
    }

    /// Finds how far each point is from the outline, in two passes over the picture.
    fn measure(&mut self) {
        let (wide, tall) = (self.size.x as i32, self.size.y as i32);
        let filled: Vec<bool> = self.points.iter().map(|point| point.1 < 0.0).collect();
        let measured = |of: bool| {
            let mut far: Vec<f32> = filled
                .iter()
                .map(|filled| if *filled == of { 0.0 } else { 1e6 })
                .collect();
            let places = || (0..tall).flat_map(|y| (0..wide).map(move |x| (x, y)));
            let mut pass = |order: &mut dyn Iterator<Item = (i32, i32)>, way: i32| {
                for (x, y) in order {
                    let place = (y * wide + x) as usize;
                    for (dx, dy, step) in [
                        (-1, 0, 1.0),
                        (0, -1, 1.0),
                        (-1, -1, std::f32::consts::SQRT_2),
                        (1, -1, std::f32::consts::SQRT_2),
                    ] {
                        let (from, over) = (x + dx * way, y + dy * way);
                        if (0..wide).contains(&from) && (0..tall).contains(&over) {
                            far[place] = far[place].min(far[(over * wide + from) as usize] + step);
                        }
                    }
                }
            };
            pass(&mut places(), 1);
            pass(&mut places().collect::<Vec<_>>().into_iter().rev(), -1);
            far
        };
        let (outside, inside) = (measured(true), measured(false));
        for (point, (out, within)) in self.points.iter_mut().zip(outside.iter().zip(&inside)) {
            // The outline passes halfway between two points.
            point.1 = (out - within - 0.5 * (out - within).signum()) / FINE;
        }
        self.soften();
    }

    /// Rounds the steps of the outline: each distance becomes the mean of those around it.
    fn soften(&mut self) {
        let (wide, count) = (self.size.x as usize, self.points.len());
        let far: Vec<f32> = self.points.iter().map(|point| point.1).collect();
        let inner = self
            .points
            .iter_mut()
            .enumerate()
            .take(count - wide - 1)
            .skip(wide + 1);
        for (place, point) in inner {
            let rows = [place - wide, place, place + wide];
            let sum: f32 = rows.iter().flat_map(|row| &far[row - 1..=row + 1]).sum();
            point.1 = sum / 9.0;
        }
    }

    /// The corners of the picture.
    pub fn bounds(&self) -> (Vec2, Vec2) {
        (self.low, self.low + (self.size.as_vec2() - 1.0) / FINE)
    }

    /// The colour at a point of the board and the distance to the creature, blended between points.
    fn at(&self, point: Vec2) -> (Vec3, f32) {
        let place = ((point - self.low) * FINE - 0.5).clamp(Vec2::ZERO, self.size.as_vec2() - 1.001);
        let (cell, part) = (place.floor().as_uvec2(), place.fract());
        let read = |x: u32, y: u32| {
            let last = self.size - 1;
            self.points[((cell.y + y).min(last.y) * self.size.x + (cell.x + x).min(last.x)) as usize]
        };
        let mix = |one: (Vec3, f32), other: (Vec3, f32), share: f32| {
            (one.0.lerp(other.0, share), one.1 + (other.1 - one.1) * share)
        };
        let row = |y| mix(read(0, y), read(1, y), part.x);
        mix(row(0), row(1), part.y)
    }

    /// Distance to the outline of the creature, negative inside.
    pub fn far(&self, point: Vec2) -> f32 {
        let (low, high) = self.bounds();
        let outside = (low - point).max(point - high).max_element();
        if outside > 0.0 {
            return outside + AROUND;
        }
        self.at(point).1 - OUTLINE
    }

    /// The creature painted over what is already there.
    pub fn over(&self, point: Vec2, under: Vec3) -> Vec3 {
        let far = self.far(point);
        if far > 0.12 {
            return under;
        }
        let shade = self
            .at(point)
            .0
            .lerp(INK, 0.9 * fade(-OUTLINE - 0.1, -OUTLINE + 0.12, far));
        under.lerp(shade, fade(0.12, -0.12, far))
    }
}
