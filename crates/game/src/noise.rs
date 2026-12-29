//! Repeatable randomness for the drawings: the same place always gives the same value.

use bevy::math::Vec2;

/// A number from 0 to 1 for a pair of integers.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut value = x.cast_unsigned().wrapping_mul(0x8da6_b343)
        ^ y.cast_unsigned().wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    for _ in 0..2 {
        value = (value ^ (value >> 16)).wrapping_mul(0x45d9_f3b5);
    }
    ((value ^ (value >> 16)) & 0xffff) as f32 / 65_535.0
}

/// Smooth randomness from 0 to 1, with details one unit wide.
pub fn smooth(point: Vec2, seed: u32) -> f32 {
    let cell = point.floor();
    let part = point - cell;
    let blend = part * part * (3.0 - 2.0 * part);
    let (x, y) = (cell.x as i32, cell.y as i32);
    let row = |y| {
        let (left, right) = (hash(x, y, seed), hash(x + 1, y, seed));
        left + (right - left) * blend.x
    };
    row(y) + (row(y + 1) - row(y)) * blend.y
}

/// Several sizes of [`smooth`] details added up, from 0 to 1.
pub fn cloudy(point: Vec2, seed: u32) -> f32 {
    let mut sum = 0.0;
    let (mut scale, mut weight) = (1.0, 0.5);
    for octave in 0..4 {
        sum += weight * smooth(point * scale, seed + octave);
        scale *= 2.03;
        weight *= 0.5;
    }
    sum / 0.9375
}

/// 0 below `from`, 1 above `to`, and a soft passage between them.
pub fn fade(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Distance from a point to a segment.
pub fn to_segment(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let along = to - from;
    let t = ((point - from).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    point.distance(from + along * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn randomness_is_repeatable_and_bounded() {
        for step in -200..200i16 {
            let point = Vec2::new(f32::from(step) * 0.37, f32::from(step) * -0.21);
            let value = cloudy(point, 3);
            assert!((0.0..=1.0).contains(&value));
            assert!((value - cloudy(point, 3)).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn distance_stops_at_the_ends_of_a_segment() {
        let (from, to) = (Vec2::ZERO, Vec2::X * 10.0);
        assert!((to_segment(Vec2::new(5.0, 3.0), from, to) - 3.0).abs() < 1e-5);
        assert!((to_segment(Vec2::new(14.0, 3.0), from, to) - 5.0).abs() < 1e-5);
    }
}
