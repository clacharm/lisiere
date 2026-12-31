//! Creatures sculpted like clay: rounded shapes that melt into each other, given by how far any
//! point is from them. The same sculpture makes the statue and the drawing of the counter.
//!
//! A creature looks towards `-z`, `y` goes up, and one unit is a metre.

mod cast;
mod creatures;
mod picture;

use std::sync::OnceLock;

use bevy::prelude::*;
use lisiere_rules::data::Model;

pub use self::cast::Cast;
pub use self::picture::Picture;

/// What a creature is covered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    Shell,
    Flesh,
    Claw,
    Eye,
}

/// How far a point is from the clay, negative inside, and the skin it would touch.
#[derive(Debug, Clone, Copy)]
pub struct Clay {
    pub far: f32,
    pub skin: Skin,
}

impl Clay {
    const NOTHING: Self = Self {
        far: f32::MAX,
        skin: Skin::Shell,
    };

    fn add(&mut self, far: f32, skin: Skin) {
        if far < self.far {
            *self = Self { far, skin };
        }
    }
}

/// Distance to an ellipsoid.
fn ball(point: Vec3, centre: Vec3, half: Vec3) -> f32 {
    let from = point - centre;
    let (near, slope) = ((from / half).length(), (from / (half * half)).length());
    if slope < 1e-6 {
        -half.min_element()
    } else {
        near * (near - 1.0) / slope
    }
}

/// Distance to a round bar: both ends, each with its thickness.
fn limb(point: Vec3, (from, thick): (Vec3, f32), (to, thin): (Vec3, f32)) -> f32 {
    let (away, along) = (point - from, to - from);
    let share = (away.dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (away - along * share).length() - (thick + (thin - thick) * share)
}

/// Two distances joined, with a rounded passage `soft` wide.
fn melt(one: f32, other: f32, soft: f32) -> f32 {
    let near = (soft - (one - other).abs()).max(0.0) / soft;
    one.min(other) - near * near * soft * 0.25
}

/// Tilts a point around the axis that goes across the creature, in degrees.
fn tilt(point: Vec3, degrees: f32) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec3::new(
        point.x,
        cos * point.y + sin * point.z,
        cos * point.z - sin * point.y,
    )
}

/// Smooth randomness in space, from 0 to 1.
fn smooth(point: Vec3) -> f32 {
    let cell = point.floor();
    let part = point - cell;
    let blend = part * part * (3.0 - 2.0 * part);
    let corner = |x: i32, y: i32, z: i32| {
        // Layers of the flat randomness, one for each height.
        let layer = (cell.z as i32 + z).cast_unsigned();
        crate::noise::hash(cell.x as i32 + x, cell.y as i32 + y, layer)
    };
    let mix = |from: f32, to: f32, share: f32| from + (to - from) * share;
    let row = |y, z| mix(corner(0, y, z), corner(1, y, z), blend.x);
    let face = |z| mix(row(0, z), row(1, z), blend.y);
    mix(face(0), face(1), blend.z)
}

/// Several sizes of [`smooth`] details added up, from 0 to 1.
fn cloudy(point: Vec3) -> f32 {
    0.55 * smooth(point) + 0.3 * smooth(point * 2.1) + 0.15 * smooth(point * 4.3)
}

impl Skin {
    /// Its colour at a point of the creature, as on a screen.
    fn color(self, at: Vec3) -> Vec3 {
        let share = |value: f32| value.clamp(0.0, 1.0);
        let grain = cloudy(at * 5.0);
        match self {
            Self::Shell => {
                let red =
                    Vec3::new(0.42, 0.17, 0.13).lerp(Vec3::new(0.62, 0.27, 0.18), share(grain * 1.7 - 0.4));
                // A little black, in blots.
                let blot = share((cloudy(at * Vec3::new(2.2, 2.2, 3.6) + 5.0) - 0.52) * 8.0);
                red.lerp(Vec3::new(0.15, 0.12, 0.13), 0.9 * blot)
            }
            Self::Flesh => Vec3::new(0.5, 0.35, 0.28).lerp(Vec3::new(0.68, 0.52, 0.41), grain),
            Self::Claw => {
                Vec3::new(0.5, 0.45, 0.38).lerp(Vec3::new(0.88, 0.83, 0.71), share(grain * 1.5 - 0.1))
            }
            Self::Eye => Vec3::new(0.86, 1.0, 0.3),
        }
    }
}

/// The creature of a counter, cast the first time it is asked for.
pub fn creature(model: Option<Model>) -> Option<&'static Cast> {
    static WARRIOR: OnceLock<Cast> = OnceLock::new();
    match model? {
        Model::Warrior => Some(WARRIOR.get_or_init(|| Cast::of(creatures::warrior, creatures::WARRIOR))),
        _ => None,
    }
}
