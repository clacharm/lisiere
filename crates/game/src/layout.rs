//! Where hexagons are drawn. The first one is at the origin, `y` goes up.

use bevy::math::Vec2;
use lisiere_rules::hex::Hex;

/// From the centre of a hexagon to its corners.
pub const RADIUS: f32 = 48.0;
/// From the centre of a hexagon to the middle of its sides.
pub const INNER_RADIUS: f32 = RADIUS * 0.866_025_4;

/// The centre of a hexagon.
pub fn centre(hex: Hex) -> Vec2 {
    let (q, r) = (f32::from(hex.q), f32::from(hex.r));
    Vec2::new(1.5 * RADIUS * q, -2.0 * INNER_RADIUS * (r + q / 2.0))
}

/// The hexagon under a point.
pub fn hex_at(point: Vec2) -> Hex {
    let q = point.x / (1.5 * RADIUS);
    let r = -point.y / (2.0 * INNER_RADIUS) - q / 2.0;
    // Round the three cube coordinates, then correct the one that moved the most.
    let s = -q - r;
    let (mut near_q, mut near_r, near_s) = (q.round(), r.round(), s.round());
    let (off_q, off_r, off_s) = ((near_q - q).abs(), (near_r - r).abs(), (near_s - s).abs());
    if off_q > off_r && off_q > off_s {
        near_q = -near_r - near_s;
    } else if off_r > off_s {
        near_r = -near_q - near_s;
    }
    Hex::new(near_q as i16, near_r as i16)
}

/// The corners of a hexagon, back to the first one.
pub fn outline(hex: Hex) -> impl Iterator<Item = Vec2> {
    (0..=6u8).map(move |corner| {
        centre(hex) + Vec2::from_angle(f32::from(corner) * std::f32::consts::FRAC_PI_3) * (RADIUS - 1.5)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_finds_its_hexagon() {
        for q in -3..12 {
            for r in -8..9 {
                let hex = Hex::new(q, r);
                assert_eq!(hex_at(centre(hex)), hex);
                for corner in outline(hex) {
                    assert_eq!(hex_at(centre(hex).lerp(corner, 0.95)), hex);
                }
            }
        }
    }

    #[test]
    fn neighbours_touch() {
        let hex = Hex::new(2, 1);
        for other in hex.neighbours() {
            assert!((centre(hex).distance(centre(other)) - 2.0 * INNER_RADIUS).abs() < 0.01);
        }
    }
}
