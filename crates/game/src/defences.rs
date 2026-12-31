//! The defences of the view in relief: sandbags, wire, mines, tunnels and traps, where the flat map
//! draws them.

use std::f32::consts::TAU;

use bevy::prelude::*;
use lisiere_rules::data::Obstacle;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::Map;

use crate::landscape::height;
use crate::layout::centre;
use crate::noise::hash;
use crate::solid::Solid;

const CLOTH: Vec3 = Vec3::new(0.76, 0.68, 0.5);
const EARTH: Vec3 = Vec3::new(0.4, 0.32, 0.21);
const LOG: Vec3 = Vec3::new(0.5, 0.37, 0.22);
const IRON: Vec3 = Vec3::new(0.62, 0.61, 0.57);
const DARK: Vec3 = Vec3::new(0.07, 0.055, 0.04);
const STAKE: Vec3 = Vec3::new(0.86, 0.74, 0.5);

/// Where a hexagon is on the hills: its pieces go around its middle, each on its own ground.
struct Site<'a> {
    map: &'a Map,
    hex: Hex,
    middle: Vec3,
}

impl Site<'_> {
    /// The ground at a point, from the middle of the hexagon.
    fn foot(&self, at: Vec2) -> Vec3 {
        at.extend(height(self.map, self.middle.truncate() + at) - self.middle.z)
    }

    /// A number from 0 to 1, always the same for a piece.
    fn chance(&self, seed: u32) -> f32 {
        hash(self.hex.q.into(), self.hex.r.into(), seed)
    }
}

/// The model of a defence, around the middle of its hexagon. Units fit inside.
pub fn model(kind: Obstacle, map: &Map, hex: Hex) -> Solid {
    let at = centre(hex);
    let site = Site {
        map,
        hex,
        middle: at.extend(height(map, at)),
    };
    let mut solid = Solid::default();
    match kind {
        Obstacle::Wire => wire(&mut solid, &site),
        Obstacle::Mines => mines(&mut solid, &site),
        Obstacle::Shelter => shelter(&mut solid, &site),
        Obstacle::Tunnel => tunnel(&mut solid, &site),
        Obstacle::Trap => trap(&mut solid, &site),
    }
    solid
}

/// Something round and flat on the ground.
fn disc(solid: &mut Solid, foot: Vec3, radius: f32, tall: f32, color: Vec3) {
    solid.ball(foot, Vec3::new(radius, radius, tall), 1.0, 10, color);
}

/// Three rows of sandbags against a bank of earth, open at the back.
fn shelter(solid: &mut Solid, site: &Site) {
    let bags = 20u8;
    for row in 0..3u8 {
        for rank in 0..bags {
            // Each row between the bags of the one below.
            let turn = (f32::from(rank) + 0.5 * f32::from(row % 2)) / f32::from(bags);
            // The gap is below, and wider at the top.
            if (turn - 0.75).abs() < 0.06 + 0.025 * f32::from(row) {
                continue;
            }
            let own = site.chance(300 + 40 * u32::from(row) + u32::from(rank));
            let way = Vec2::from_angle(turn * TAU);
            let place = site.foot(way * (35.5 - 0.7 * f32::from(row)));
            solid.stand(
                Transform::from_translation(place + Vec3::Z * (1.6 + 2.7 * f32::from(row)))
                    .with_rotation(Quat::from_rotation_z(turn * TAU + 0.25 * (own - 0.5))),
            );
            let size = Vec3::new(3.2, 6.1, 1.8);
            solid.ball(Vec3::ZERO, size, 0.0, 8, CLOTH * (0.86 + 0.24 * own));
            if row == 0 {
                let bank = Vec3::new(5.5, 7.5, 3.4 + 1.5 * own);
                solid.ball(Vec3::new(4.0, 0.0, -1.8), bank, 0.0, 7, EARTH * (0.9 + 0.3 * own));
            }
        }
    }
}

/// Two rows of crossed stakes, with a coil of wire along each one.
fn wire(solid: &mut Solid, site: &Site) {
    let half = 27.0;
    for y in [-31.0, 31.0] {
        for rank in 0..5u8 {
            let x = half * (f32::from(rank) / 2.0 - 1.0);
            let foot = site.foot(Vec2::new(x, y));
            for lean in [-3.6, 3.6] {
                solid.bar(
                    (foot + Vec3::new(0.0, -lean, -0.5), 0.75),
                    (foot + Vec3::new(0.0, lean, 9.5), 0.6),
                    5,
                    LOG * 0.85,
                );
            }
        }
        let steps = 63u8;
        let coil = |step: u8| {
            let along = f32::from(step) / f32::from(steps);
            let turn = Vec2::from_angle(along * 9.0 * TAU) * 4.0;
            let at = Vec2::new(half * (2.0 * along - 1.0), y + turn.x);
            site.foot(at) + Vec3::Z * (4.8 + turn.y)
        };
        for step in 0..steps {
            solid.bar((coil(step), 0.32), (coil(step + 1), 0.32), 3, IRON);
        }
    }
}

/// Mines half out of the ground, and the sign that warns of them.
fn mines(solid: &mut Solid, site: &Site) {
    for at in [
        (-24.0, 25.0),
        (0.0, 33.0),
        (22.0, 24.0),
        (-34.0, 0.0),
        (-22.0, -28.0),
        (2.0, -34.0),
    ] {
        let foot = site.foot(Vec2::from(at));
        disc(solid, foot, 5.6, 0.7, EARTH);
        disc(solid, foot + Vec3::Z * 0.3, 3.8, 1.9, Vec3::new(0.3, 0.32, 0.22));
        disc(solid, foot + Vec3::Z * 1.9, 1.2, 1.0, Vec3::new(0.16, 0.16, 0.13));
    }
    let foot = site.foot(Vec2::new(34.0, -11.0));
    solid.bar((foot, 0.7), (foot + Vec3::Z * 12.0, 0.6), 5, LOG);
    let panel = |size: f32, y: f32| {
        [(-1.0, 0.58), (1.0, 0.58), (0.0, -1.16)].map(|(x, z)| foot + Vec3::new(x * size, y, 13.0 + z * size))
    };
    solid.between(&panel(6.0, -0.9), &panel(6.0, 0.9), Vec3::new(0.78, 0.15, 0.12));
    solid.between(&panel(3.4, -1.2), &panel(3.4, 1.2), Vec3::splat(0.95));
}

/// A dark shaft framed with logs, its ladder, and its lid of branches beside it.
fn tunnel(solid: &mut Solid, site: &Site) {
    let foot = site.foot(Vec2::new(-24.0, -27.0));
    let half = Vec2::new(8.0, 5.5);
    solid.block(foot + Vec3::Z * 0.4, half.extend(0.9), DARK);
    for side in [-1.0, 1.0] {
        for rise in [1.2, 3.4] {
            let along = foot + Vec3::new(0.0, side * (half.y + 1.0), rise);
            let end = Vec3::X * (half.x + 2.5);
            solid.bar((along - end, 1.25), (along + end, 1.25), 7, LOG);
            let across = foot + Vec3::new(side * (half.x + 1.0), 0.0, rise + 0.6);
            let end = Vec3::Y * (half.y + 2.0);
            solid.bar((across - end, 1.15), (across + end, 1.15), 7, LOG * 0.86);
        }
        let rail = foot + Vec3::new(2.2 * side, 0.0, 0.0);
        solid.bar(
            (rail - Vec3::Y * 2.0, 0.6),
            (rail + Vec3::new(0.0, 5.0, 11.0), 0.6),
            5,
            STAKE * 0.8,
        );
    }
    for rung in 1..5u8 {
        let share = f32::from(rung) / 4.6;
        let middle = foot + Vec3::new(0.0, 7.0 * share - 2.0, 11.0 * share);
        let end = Vec3::X * 2.4;
        solid.bar((middle - end, 0.45), (middle + end, 0.45), 4, STAKE * 0.8);
    }
    for branch in 0..5u8 {
        let x = 13.5 + 1.9 * f32::from(branch);
        let low = foot + Vec3::new(x, -6.5, 0.8);
        let high = foot + Vec3::new(x + 1.5, 6.0, 1.8);
        let green = Vec3::new(0.3, 0.38, 0.17) * (0.85 + 0.08 * f32::from(branch));
        solid.bar((low, 1.1), (high, 0.8), 5, green);
    }
}

/// Two pits full of pointed stakes, with the earth thrown around them.
fn trap(solid: &mut Solid, site: &Site) {
    for (pit, at) in [Vec2::new(-30.0, 14.0), Vec2::new(29.0, -15.0)]
        .into_iter()
        .enumerate()
    {
        let foot = site.foot(at);
        disc(solid, foot, 8.2, 0.8, DARK);
        for rank in 0..9u8 {
            let way = Vec2::from_angle(TAU * f32::from(rank) / 9.0);
            let own = site.chance(500 + 20 * pit as u32 + u32::from(rank));
            let clod = Vec3::new(3.4, 3.4, 1.6 + 1.4 * own);
            solid.ball(site.foot(at + way * 9.0), clod, 1.0, 6, EARTH * (0.9 + 0.3 * own));
        }
        for (x, y) in [(-4.0, 1.5), (0.0, 4.0), (4.0, 1.0), (-1.8, -3.0), (2.4, -3.4)] {
            solid.cone(foot + Vec3::new(x, y, 0.4), 0.9, 7.0, 5, STAKE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    #[test]
    fn every_defence_has_its_model() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&root).expect("data folder");
        let map = &data.maps["ridge"];
        let (hex, _) = map.hexes().nth(40).expect("a hexagon");
        for kind in [
            Obstacle::Wire,
            Obstacle::Mines,
            Obstacle::Shelter,
            Obstacle::Tunnel,
            Obstacle::Trap,
        ] {
            assert!(!model(kind, map, hex).is_empty(), "{kind:?}");
        }
    }
}
