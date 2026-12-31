//! Creatures and machines sculpted like clay: rounded shapes that melt into each other, given by how far any
//! point is from them. The same sculpture makes the statue and the drawing of the counter.
//!
//! A creature looks towards `-z`, `y` goes up, and one unit is a metre.

mod brood;
mod cast;
mod creatures;
mod machines;
mod picture;
mod troops;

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
    Acid,
    Wing,
    /// The inside of a mouth.
    Throat,
    Earth,
    /// The armour of the Earth, in green and brown spots.
    Paint,
    /// Dark metal, rubber and cloth.
    Dark,
    Steel,
    /// The pale skin of what comes from space.
    Hull,
    /// The orange marks of the Earth.
    Mark,
    /// Amber glass.
    Glass,
    /// A white light, then the blue one of the engines and of the railguns.
    Lamp,
    Plasma,
    Fire,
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

const fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Both sides of a creature are the same.
fn mirrored(point: Vec3) -> Vec3 {
    at(point.x.abs(), point.y, point.z)
}

/// Distance to a box around the origin, its edges rounded by `corner`.
fn block(point: Vec3, half: Vec3, corner: f32) -> f32 {
    let far = point.abs() - half + corner;
    far.max(Vec3::ZERO).length() + far.max_element().min(0.0) - corner
}

/// Distance to a cylinder that lies along `z`, `half` as long, around the origin.
fn pipe(point: Vec3, thick: f32, half: f32) -> f32 {
    let far = Vec2::new(point.x.hypot(point.y) - thick, point.z.abs() - half);
    far.max(Vec2::ZERO).length() + far.max_element().min(0.0)
}

/// The same point for a cylinder that goes across, then for one that stands.
const fn across(point: Vec3) -> Vec3 {
    at(point.z, point.y, point.x)
}
const fn upright(point: Vec3) -> Vec3 {
    at(point.x, point.z, point.y)
}

/// Leans a point to its side, in degrees: around the axis along the creature.
fn roll(point: Vec3, degrees: f32) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    at(
        cos * point.x + sin * point.y,
        cos * point.y - sin * point.x,
        point.z,
    )
}

/// Turns a point around the axis that goes up, in degrees.
fn turn(point: Vec3, degrees: f32) -> Vec3 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    at(
        cos * point.x - sin * point.z,
        point.y,
        cos * point.z + sin * point.x,
    )
}

/// The point as seen from the middle of a bar: `y` goes along it, towards `from`.
fn along(point: Vec3, from: Vec3, to: Vec3) -> Vec3 {
    let up = (from - to).normalize_or(Vec3::Y);
    let side = (Vec3::X - up * up.x).normalize_or(Vec3::Z);
    let away = point - from.midpoint(to);
    at(away.dot(side), away.dot(up), away.dot(side.cross(up)))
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
    /// Whether it shines by itself: no hollow makes it darker.
    const fn glows(self) -> bool {
        matches!(self, Self::Glass | Self::Lamp | Self::Plasma | Self::Fire)
    }

    /// Its colour at a point of the creature, as on a screen. `size` is that of its mould.
    fn color(self, at: Vec3, size: f32) -> Vec3 {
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
            Self::Acid => Vec3::new(0.46, 0.58, 0.1).lerp(Vec3::new(0.82, 0.8, 0.26), grain),
            Self::Wing => {
                // Dark veins.
                let long = ((at.z * 13.0 + (at.x * 3.0).sin()).sin().abs() * 5.0).min(1.0);
                Vec3::new(0.4, 0.26, 0.16).lerp(Vec3::new(0.78, 0.64, 0.42), long * (0.6 + 0.4 * grain))
            }
            Self::Paint => {
                // The spots keep their size on the counter, whatever they cover.
                let spots = cloudy(at * size * 2.0 + Vec3::new(7.0, 3.0, 1.0));
                let green = Vec3::new(0.56, 0.62, 0.41);
                let shade = green.lerp(Vec3::new(0.42, 0.5, 0.3), share((spots - 0.5) * 14.0));
                let brown = Vec3::new(0.43, 0.34, 0.23);
                shade.lerp(brown, share((0.38 - spots) * 14.0)) * (0.92 + 0.16 * grain)
            }
            Self::Dark => Vec3::new(0.2, 0.21, 0.22).lerp(Vec3::new(0.31, 0.3, 0.28), grain),
            Self::Steel => Vec3::new(0.52, 0.54, 0.56).lerp(Vec3::new(0.72, 0.73, 0.73), grain),
            Self::Hull => Vec3::new(0.66, 0.68, 0.69).lerp(Vec3::new(0.84, 0.85, 0.84), grain),
            Self::Mark => Vec3::new(0.88, 0.37, 0.14),
            Self::Glass => Vec3::new(1.0, 0.76, 0.22),
            Self::Lamp => Vec3::new(1.0, 0.98, 0.86),
            Self::Plasma => Vec3::new(0.45, 0.82, 1.0),
            Self::Fire => {
                let hot = share((cloudy(at * 6.0) - 0.35) * 3.0);
                Vec3::new(1.0, 0.66, 0.16).lerp(Vec3::new(1.0, 0.97, 0.68), hot)
            }
            Self::Throat => Vec3::new(0.13, 0.06, 0.06),
            Self::Earth => Vec3::new(0.3, 0.24, 0.17).lerp(Vec3::new(0.46, 0.38, 0.27), grain),
        }
    }
}

/// A sculpture, and how to cast it.
struct Mould {
    clay: fn(Vec3) -> Clay,
    bounds: (Vec3, Vec3),
    /// How large it stands on a counter, next to the warrior. All of them have to fit.
    size: f32,
    /// How coarse its triangles are: more for those with a large body.
    coarse: f32,
    /// How far it is turned away on its counter, in radians: 0 when it faces the player.
    aside: f32,
}

/// Almost from the side: what most of them do.
const ASIDE: f32 = 1.12;

const MOULDS: [(Model, Mould); 16] = {
    use {brood as b, creatures as c, machines as m, troops as t};
    const fn mould(clay: fn(Vec3) -> Clay, bounds: (Vec3, Vec3), size: f32, coarse: f32) -> Mould {
        Mould {
            clay,
            bounds,
            size,
            coarse,
            aside: ASIDE,
        }
    }
    [
        (Model::Warrior, mould(c::warrior, c::WARRIOR, 1.0, 1.0)),
        (Model::Runner, mould(b::runner, b::RUNNER, 1.4, 0.95)),
        (Model::Spitter, mould(b::spitter, b::SPITTER, 1.1, 1.08)),
        (Model::Burrower, mould(b::burrower, b::BURROWER, 1.0, 1.2)),
        (Model::Flyer, mould(b::flyer, b::FLYER, 1.3, 0.95)),
        (Model::Colossus, mould(b::colossus, b::COLOSSUS, 0.9, 1.35)),
        (Model::Matriarch, mould(b::matriarch, b::MATRIARCH, 0.68, 1.2)),
        (Model::Exo, mould(t::squad, t::SQUAD, 1.45, 1.0)),
        (Model::ExoLeader, mould(t::leader, t::LEADER, 1.55, 1.0)),
        (Model::Railgun, mould(t::railgun, t::RAILGUN, 1.4, 1.0)),
        (Model::ExoFlamer, mould(t::flamer, t::FLAMER, 1.5, 1.0)),
        (Model::ExoSniper, mould(t::sniper, t::SNIPER, 1.6, 0.9)),
        (Model::ScoutRobot, mould(m::robots, m::ROBOTS, 1.5, 1.0)),
        (
            Model::Mecha,
            Mould {
                aside: 0.7,
                ..mould(m::mecha, m::MECHA, 1.1, 1.05)
            },
        ),
        (Model::HoverTank, mould(m::tank, m::TANK, 0.85, 1.2)),
        (Model::Shuttle, mould(m::shuttle, m::SHUTTLE, 0.55, 1.1)),
    ]
};

/// The creature of a counter, cast the first time it is asked for.
pub fn creature(model: Option<Model>) -> Option<&'static Cast> {
    static CASTS: [OnceLock<Cast>; MOULDS.len()] = [const { OnceLock::new() }; MOULDS.len()];
    let model = model?;
    let place = MOULDS.iter().position(|(own, _)| *own == model)?;
    let mould = &MOULDS[place].1;
    Some(CASTS[place].get_or_init(|| Cast::of(mould)))
}
