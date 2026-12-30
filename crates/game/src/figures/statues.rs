//! The figures of the counters in three dimensions, made from the same drawings: machines get a
//! width, men get two sides. They look towards `x`, and `z` goes up.

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Headgear, Model};

use super::Look;
use super::machines::{Item, Machine, Tone};
use super::men::{Joint, Palette, Pose, STEEL};
use super::shapes::INK;
use crate::solid::Solid;

/// Half of the side of the base.
pub const BASE: f32 = 21.0;
/// How thick the base is.
pub const THICK: f32 = 2.6;
/// How high helicopters fly over their base.
const FLIGHT: f32 = 13.0;

/// The base: the colour of the nation, with a dark edge.
pub fn base(look: &Look) -> Mesh {
    let mut solid = Solid::default();
    let half = |side: f32, tall: f32| Vec3::new(side, side, tall / 2.0);
    solid.block(Vec3::Z * 0.8, half(BASE + 0.8, 1.6), look.color * 0.45);
    solid.block(Vec3::Z * THICK / 2.0, half(BASE, THICK), look.color);
    solid.mesh()
}

/// What stands on the base.
pub fn statue(look: &Look) -> Mesh {
    // Real light leaves small figures darker than a drawing.
    let bright = look.uniform.lerp(Vec3::ONE, 0.1) * 1.3;
    let palette = Palette::new(bright, look.headgear, look.beret);
    let mut solid = Solid::default();
    let machine = Machine::of(look.figures, look.model)
        .filter(|_| !matches!(look.model, Some(Model::HeavyRifle | Model::Grenadiers)));
    let men = super::crew(look);
    for (rank, (x, scale, pose, held)) in men.iter().enumerate() {
        // In a line on the counter, spread out on the base. Those who serve a weapon stand beside it.
        let sides: &[f32] = match (machine.is_some(), rank) {
            (true, _) => &[-6.5, 6.5],
            (false, 0) => &[8.0],
            (false, 1) => &[-7.5],
            (false, _) => &[7.0],
        };
        for y in sides {
            let at = Vec3::new(0.95 * x, *y, THICK);
            solid.stand(Transform::from_translation(at).with_scale(Vec3::splat(0.95 * scale)));
            man(&mut solid, pose, &palette, held);
        }
    }
    if look.figures == Figures::Leader {
        solid.stand(Transform::from_xyz(-6.0, -9.0, THICK + 15.0));
        solid.bar((Vec3::ZERO, 0.25), (Vec3::new(-2.0, 0.0, 14.0), 0.15), 5, STEEL);
    }
    if look.figures == Figures::Sniper {
        solid.stand(Transform::from_xyz(0.0, 0.0, THICK));
        let leaves = Vec3::new(0.36, 0.45, 0.26);
        for (at, size) in [
            (Vec3::new(-13.0, 3.0, 2.0), 5.5),
            (Vec3::new(-5.0, -4.0, 1.5), 4.5),
            (Vec3::new(4.0, 15.0, 1.5), 4.0),
        ] {
            solid.ball(at, Vec3::splat(size), 0.0, 7, leaves);
        }
    }
    if let Some(machine) = machine {
        let lift = if look.figures == Figures::Helicopter {
            solid.stand(Transform::from_xyz(0.0, 0.0, THICK));
            solid.bar((Vec3::ZERO, 0.5), (Vec3::Z * (FLIGHT + 6.0), 0.5), 6, INK);
            FLIGHT
        } else {
            0.0
        };
        let place = Transform::from_xyz(0.0, 0.0, THICK + lift);
        solid.stand(place.with_scale(Vec3::splat(machine.scale)));
        assemble(&mut solid, machine, look, &palette);
    }
    solid.mesh()
}

/// A machine: its pieces are drawn from the side, their width depends on what they are.
fn assemble(solid: &mut Solid, machine: &Machine, look: &Look, palette: &Palette) {
    let build = Build::of(look.figures, look.model);
    let hull = palette.hull;
    let rolls = machine.items.iter().any(|item| matches!(item, Item::Tracks(..)));
    for item in machine.items {
        match *item {
            Item::Tracks(left, right, top, wheels, radius) => {
                let run = [
                    (left + 1.8, 0.0),
                    (right - 1.8, 0.0),
                    (right, 0.55 * top),
                    (right - 1.2, top),
                    (left + 1.2, top),
                    (left, 0.55 * top),
                ];
                let belly = [
                    (left + 2.5, 1.2),
                    (right - 2.5, 1.2),
                    (right - 2.5, top),
                    (left + 2.5, top),
                ];
                plate(solid, &belly, |_| build.track - 2.6, hull * 0.6);
                for side in [-1.0, 1.0] {
                    let slab = |y: f32| run.map(|(x, z)| Vec3::new(x, side * y, z));
                    solid.between(
                        &slab(build.track - 2.8),
                        &slab(build.track),
                        Tone::Tyre.color(palette),
                    );
                    let (first, last) = (left + radius + 1.3, right - radius - 1.3);
                    let step = (last - first) / f32::from(wheels.max(2) - 1);
                    for wheel in 0..wheels {
                        let at = Vec3::new(first + step * f32::from(wheel), side * build.track, radius + 0.5);
                        solid.wheel(at, radius, 0.35, hull * 0.75);
                    }
                }
            }
            Item::Wheel(x, radius) => {
                for side in [-1.0, 1.0] {
                    let at = Vec3::new(x, side * (build.track - 0.9), radius);
                    solid.wheel(at, radius, 0.9, Tone::Tyre.color(palette));
                    solid.wheel(at, 0.45 * radius, 1.05, hull * 0.8);
                }
            }
            Item::Body(tone, _, corners) => {
                let low = corners.iter().map(|corner| corner.1).fold(f32::MAX, f32::min);
                let high = corners.iter().map(|corner| corner.1).fold(f32::MIN, f32::max);
                let front = corners.iter().map(|corner| corner.0).fold(f32::MIN, f32::max);
                let half = match tone {
                    Tone::Turret => build.turret,
                    Tone::Dark => 0.8 * build.hull,
                    Tone::Steel => 0.5 * build.hull,
                    Tone::Glass => build.hull + 0.1,
                    // The bridge of a ship is narrower than its hull.
                    Tone::Grey if low > 3.0 => 0.6 * build.hull,
                    // Above its tracks, a vehicle is as wide as they are.
                    Tone::Hull if rolls && low > 3.0 => build.track + 0.2,
                    _ => build.hull,
                };
                let bow = look.figures == Figures::Ship && low < 3.0;
                let wide = |(x, z): (f32, f32)| {
                    let up = (z - low) / (high - low).max(0.1);
                    let leaning = if tone == Tone::Turret { 0.22 } else { 0.06 };
                    let sharp = if bow {
                        ((front - x) / 14.0).clamp(0.06, 1.0).sqrt()
                    } else {
                        1.0
                    };
                    half * (1.0 - leaning * up) * sharp
                };
                plate(solid, corners, wide, tone.color(palette));
            }
            Item::Bars(tone, limbs) => {
                let skids = look.figures == Figures::Helicopter && tone == Tone::Steel;
                let sides: &[f32] = if skids { &[-3.0, 3.0] } else { &[0.0] };
                for y in sides {
                    for (ax, az, thick, bx, bz, thin) in limbs {
                        let ends = (
                            (Vec3::new(*ax, *y, *az), *thick),
                            (Vec3::new(*bx, *y, *bz), *thin),
                        );
                        solid.bar(ends.0, ends.1, 8, tone.color(palette));
                    }
                }
            }
            Item::Flat(Tone::Water, _) => {}
            Item::Flat(tone, limbs) => {
                let far = if look.figures == Figures::Helicopter {
                    1.9
                } else {
                    build.hull
                };
                for y in [-far, far] {
                    for (ax, az, thick, bx, bz, thin) in limbs {
                        let ends = ((Vec3::new(*ax, y, *az), *thick), (Vec3::new(*bx, y, *bz), *thin));
                        solid.bar(ends.0, ends.1, 7, tone.color(palette));
                    }
                }
            }
            Item::Gun(x, z, long, rise, thick, fat) => {
                let (from, to) = (Vec3::new(x, 0.0, z), Vec3::new(x + long, 0.0, z + rise));
                solid.bar((from, 1.3 * thick), (to, thick), 8, hull * 0.72);
                if fat {
                    let back = (to - from).normalize_or_zero() * 1.5;
                    solid.bar((to - back, 1.8 * thick), (to, 1.8 * thick), 8, hull * 0.6);
                }
            }
            Item::Dome(tone, x, z, radius, cut) => {
                // The heads of a crew, on both sides.
                let sides: &[f32] = if tone == Tone::Crew {
                    &[-0.45, 0.45]
                } else {
                    &[0.0]
                };
                for side in sides {
                    let at = Vec3::new(x, side * build.hull, z + cut);
                    let size = Vec3::new(radius, radius, (radius - cut).max(0.4));
                    solid.ball(at, size, 1.0, 10, tone.color(palette));
                    if tone == Tone::Crew {
                        solid.ball(
                            at - Vec3::Z * 0.6,
                            Vec3::splat(0.8 * radius),
                            0.0,
                            8,
                            palette.skin,
                        );
                    }
                }
            }
            Item::Rotor(left, right, z) => {
                let (middle, half) = (f32::midpoint(left, right), (right - left) / 2.0);
                let at = Vec3::new(middle, 0.0, z);
                solid.block(at, Vec3::new(half, 0.55, 0.12), INK * 2.0);
                solid.block(at, Vec3::new(0.55, half, 0.12), INK * 2.0);
                solid.ball(at, Vec3::new(1.0, 1.0, 0.5), 0.0, 8, STEEL);
            }
            Item::Spin(x, z, radius) => {
                let at = Vec3::new(x, 0.8, z);
                solid.block(at, Vec3::new(radius, 0.1, 0.22), INK * 2.0);
                solid.block(at, Vec3::new(0.22, 0.1, radius), INK * 2.0);
            }
        }
    }
}

/// Half widths: of the hull, of the turret, and to the outside of the tracks or wheels.
struct Build {
    hull: f32,
    turret: f32,
    track: f32,
}

impl Build {
    const fn of(figures: Figures, model: Option<Model>) -> Self {
        let (hull, turret, track) = match (figures, model) {
            (Figures::Tank, _) | (_, Some(Model::Shilka)) => (6.2, 4.2, 7.2),
            (Figures::LightTank, _) => (5.4, 3.6, 6.4),
            (Figures::ArmouredCar | Figures::HalfTrack, _) => (4.8, 3.0, 5.2),
            (Figures::Truck, _) => (4.9, 4.4, 4.8),
            (Figures::Helicopter, _) => (2.8, 2.4, 3.0),
            (Figures::Ship, _) => (4.4, 2.2, 4.4),
            (Figures::Barge | Figures::TankBarge, _) => (5.8, 3.6, 5.8),
            (Figures::Gun, _) => (5.2, 2.6, 5.0),
            (Figures::Flak, _) => (3.4, 2.2, 4.2),
            _ => (1.4, 1.2, 1.6),
        };
        Self { hull, turret, track }
    }
}

/// A piece seen from the side, as wide as asked at each of its corners.
fn plate(solid: &mut Solid, corners: &[(f32, f32)], half: impl Fn((f32, f32)) -> f32, color: Vec3) {
    let side = |way: f32| -> Vec<Vec3> {
        corners
            .iter()
            .map(|corner| Vec3::new(corner.0, way * half(*corner), corner.1))
            .collect()
    };
    solid.between(&side(-1.0), &side(1.0), color);
}

/// A man: his near side is on his right.
fn man(solid: &mut Solid, pose: &Pose, palette: &Palette, held: &super::Held) {
    let at = |(x, z): Joint, y: f32| Vec3::new(x, y, z);
    let (cloth, boots) = (palette.cloth, palette.cloth * 0.45);
    for (side, leg, arm) in [
        (-1.0, pose.near_leg, pose.near_arm),
        (1.0, pose.far_leg, pose.far_arm),
    ] {
        let [knee, ankle, toe] = leg.map(|joint| at(joint, 1.1 * side));
        let hip = at(pose.hip, 0.8 * side);
        solid.bar((hip, 1.25), (knee, 0.98), 6, cloth);
        solid.bar((knee, 0.95), (ankle, 0.75), 6, cloth);
        solid.bar((ankle, 0.8), (toe, 0.62), 6, boots);
        // The hands come together on what they hold.
        let [shoulder, elbow, hand] = arm;
        let (shoulder, elbow, hand) = (
            at(shoulder, 1.9 * side),
            at(elbow, 1.9 * side),
            at(hand, 0.5 * side),
        );
        solid.bar((shoulder, 0.9), (elbow, 0.76), 6, cloth);
        solid.bar((elbow, 0.74), (hand, 0.6), 6, cloth);
        solid.ball(hand, Vec3::splat(0.75), 0.0, 6, palette.skin);
    }
    let (hip, chest, head) = (at(pose.hip, 0.0), at(pose.chest, 0.0), at(pose.head, 0.0));
    for side in [-0.7, 0.7] {
        let aside = Vec3::Y * side;
        solid.bar((hip + aside, 1.3), (chest + aside, 1.6), 7, cloth);
    }
    if pose.pack {
        let up = (chest - hip).normalize_or(Vec3::Z);
        let back = Vec3::new(-up.z, 0.0, up.x);
        let (top, bottom) = (chest - up * 0.3 + back * 1.8, chest - up * 2.7 + back * 1.6);
        solid.bar((top, 1.2), (bottom, 1.3), 6, cloth * 0.6);
    }
    solid.bar((chest, 0.7), (head, 0.7), 6, palette.skin);
    solid.ball(head, Vec3::splat(1.45), 0.0, 9, palette.skin);
    hat(solid, head, palette);
    for (made, (ax, az, thick, bx, bz, thin)) in held {
        let ends = (Vec3::new(*ax, 0.0, *az), Vec3::new(*bx, 0.0, *bz));
        solid.bar((ends.0, *thick), (ends.1, *thin), 6, palette.made(*made));
    }
}

/// What a man wears on his head.
fn hat(solid: &mut Solid, head: Vec3, palette: &Palette) {
    let color = palette.hat();
    let up = |lift: f32| head + Vec3::Z * lift;
    let mut dome = |lift: f32, radius: f32, tall: f32| {
        solid.ball(up(lift), Vec3::new(radius, radius, tall), 1.0, 10, color);
    };
    if let Some(beret) = palette.beret {
        let at = head + Vec3::new(-0.4, 0.5, 1.1);
        return solid.ball(at, Vec3::new(2.0, 2.0, 0.85), 0.0, 9, beret);
    }
    // A brim is a cone, almost flat.
    match palette.headgear {
        Headgear::Helmet => {
            dome(0.1, 2.0, 2.0);
            solid.cone(up(-0.1), 2.3, 0.5, 12, color);
        }
        Headgear::Stahlhelm => {
            dome(-0.3, 2.1, 2.5);
            solid.cone(up(-0.9), 2.6, 0.9, 12, color);
        }
        Headgear::Adrian => {
            dome(0.2, 1.8, 1.9);
            solid.cone(up(-0.1), 2.6, 0.5, 12, color);
            solid.block(up(2.1), Vec3::new(1.1, 0.25, 0.45), color);
        }
        Headgear::Brodie => {
            dome(0.6, 1.8, 1.4);
            solid.cone(up(0.5), 3.2, 0.5, 14, color);
        }
        Headgear::Flared => {
            dome(0.0, 2.05, 2.1);
            solid.cone(up(-0.7), 2.5, 1.2, 12, color);
        }
        Headgear::Modern => {
            dome(-0.4, 2.1, 2.6);
            solid.block(head + Vec3::new(1.9, 0.0, 1.5), Vec3::new(0.5, 0.4, 0.4), STEEL);
        }
        Headgear::Pith => {
            dome(0.6, 1.75, 1.8);
            solid.cone(up(0.1), 3.1, 1.2, 14, color);
        }
        Headgear::Conical => solid.cone(up(0.4), 3.7, 2.7, 14, color),
        Headgear::Bush => {
            dome(0.6, 1.8, 1.8);
            solid.cone(up(0.5), 3.2, 0.4, 14, color);
        }
        Headgear::Pakol => {
            solid.ball(up(1.5), Vec3::new(2.1, 2.1, 0.8), 0.0, 10, color);
            solid.ball(up(0.75), Vec3::new(1.9, 1.9, 0.6), 0.0, 10, color * 0.85);
        }
        Headgear::Turban => solid.ball(up(1.1), Vec3::new(2.3, 2.1, 1.4), 0.0, 10, color),
        Headgear::Cap => dome(0.4, 1.75, 1.5),
        Headgear::Kepi => {
            solid.bar((up(0.9), 1.6), (up(2.4), 1.7), 10, color);
            solid.cone(head + Vec3::new(1.2, 0.0, 0.6), 1.6, 0.25, 10, INK);
        }
        Headgear::Peaked => {
            solid.ball(up(1.9), Vec3::new(2.4, 2.3, 0.7), 0.0, 10, color);
            solid.ball(up(1.0), Vec3::new(1.7, 1.7, 0.8), 0.0, 10, color);
            solid.cone(head + Vec3::new(1.2, 0.0, 0.5), 1.6, 0.25, 10, INK);
        }
        Headgear::Plumed => {
            dome(0.1, 2.0, 2.0);
            solid.cone(up(-0.1), 2.3, 0.5, 12, color);
            let feathers = Vec3::new(0.1, 0.17, 0.14);
            let (top, back) = (
                head + Vec3::new(0.4, -1.2, 1.7),
                head + Vec3::new(-2.4, -1.6, 1.9),
            );
            solid.bar((top, 0.5), (back, 1.0), 6, feathers);
            solid.bar((back, 1.0), (head + Vec3::new(-3.6, -1.6, 0.0), 0.4), 6, feathers);
        }
    }
}

/// An aircraft in the sky, that looks towards `x`.
pub fn aircraft(bomber: bool) -> Mesh {
    let (body, wing, glass) = (
        Vec3::new(0.33, 0.36, 0.29),
        Vec3::new(0.42, 0.45, 0.36),
        Vec3::new(0.7, 0.82, 0.86),
    );
    let mut solid = Solid::default();
    let size = if bomber { 1.5 } else { 1.0 };
    solid.stand(Transform::from_scale(Vec3::splat(size)));
    solid.bar((Vec3::X * 20.0, 3.2), (Vec3::new(-24.0, 0.0, 1.0), 1.2), 10, body);
    solid.ball(Vec3::new(5.0, 0.0, 2.8), Vec3::new(5.0, 2.0, 2.2), 0.0, 9, glass);
    solid.block(Vec3::X * 5.0, Vec3::new(5.0, 34.0, 0.6), wing);
    solid.block(Vec3::new(-22.0, 0.0, 1.0), Vec3::new(3.0, 11.0, 0.4), wing);
    solid.block(Vec3::new(-23.0, 0.0, 5.0), Vec3::new(2.6, 0.4, 5.0), wing);
    if bomber {
        for y in [-13.0, 13.0] {
            solid.bar(
                (Vec3::new(14.0, y, 0.0), 2.4),
                (Vec3::new(-3.0, y, 0.0), 1.2),
                9,
                body,
            );
        }
    }
    solid.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    #[test]
    fn every_unit_has_a_statue_that_fits_its_hexagon() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        for (key, kind) in &data.units {
            let look = Look::of(kind, &data.nations[&kind.nation]);
            let mesh = statue(&look);
            let points = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|points| points.as_float3())
                .expect(key);
            assert!(points.len() > 100, "{key} is almost empty");
            for [x, y, z] in points {
                assert!(x.abs() < 40.0 && y.abs() < 40.0, "{key} is too large: {x} {y}");
                assert!((-1.0..60.0).contains(z), "{key}: {z}");
            }
        }
    }
}
