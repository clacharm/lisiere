//! The country of the view in relief: the ground with its hills, the trees, the houses and the
//! bridges, exactly where the flat map shows them.

use std::collections::BTreeMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use lisiere_rules::data::{Drawing, Terrain};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{HIGHEST, Map};

use crate::ground::{self, House, Hut, MUD, Rooms, Tree};
use crate::layout::{INNER_RADIUS, RADIUS, centre, hex_at};
use crate::noise::hash;
use crate::solid::Solid;
use crate::worlds;

/// How much higher each level is, on the board.
pub const LEVEL: f32 = 28.0;
/// Side of the squares of the ground, where there are hills.
const STEP: f32 = 16.0;
/// Side of the squares of the ground, where everything is flat.
const WIDE: f32 = 400.0;
/// Side of the squares whose trees are drawn together.
const GROVE: f32 = 640.0;
/// No tall tree so close to the middle of a hexagon: units stand there.
const CLEARING: f32 = 31.0;
/// Hexagons beyond which fewer trees are drawn.
const MANY: usize = 4000;

/// How high the ground is at a point, with soft slopes from one hexagon to the next.
pub fn height(map: &Map, point: Vec2) -> f32 {
    if !map.is_hilly() {
        return 0.0;
    }
    let hex = hex_at(point);
    let (mut sum, mut weight) = (0.0, 0.0);
    for near in std::iter::once(hex).chain(hex.neighbours()) {
        if map.terrain(near).is_none() {
            continue;
        }
        let far = point.distance_squared(centre(near)) / (4.0 * RADIUS * RADIUS);
        let share = (1.0 - far).max(0.0).powi(3);
        sum += share * f32::from(map.level(near));
        weight += share;
    }
    if weight > 0.0 { LEVEL * sum / weight } else { 0.0 }
}

/// Where a line that comes down meets the ground.
pub fn hit(map: &Map, from: Vec3, way: Vec3) -> Option<Vec2> {
    if way.z >= -1e-3 {
        return None;
    }
    let at = |z: f32| from + way * ((z - from.z) / way.z);
    let highest = if map.is_hilly() {
        LEVEL * f32::from(HIGHEST) + 1.0
    } else {
        0.0
    };
    let mut z = highest;
    while z > 0.0 {
        let point = at(z);
        if height(map, point.truncate()) >= z {
            return Some(point.truncate());
        }
        z -= 1.0;
    }
    Some(at(0.0).truncate())
}

/// The lines that cut a length into squares, always at the same places on the board.
fn cuts(from: f32, to: f32, step: f32) -> Vec<f32> {
    let first = (from / step).floor() as i32 + 1;
    let last = (to / step).ceil() as i32;
    std::iter::once(from)
        .chain((first..last).map(|cut| cut as f32 * step))
        .chain([to])
        .collect()
}

/// The ground that a picture of the map covers, a little above the real one if asked.
pub fn ground(map: &Map, place: Rect, lift: f32) -> Mesh {
    let step = if map.is_hilly() { STEP } else { WIDE };
    let (columns, rows) = (
        cuts(place.min.x, place.max.x, step),
        cuts(place.min.y, place.max.y, step),
    );
    let (mut points, mut normals, mut across, mut corners) = (vec![], vec![], vec![], vec![]);
    for y in &rows {
        for x in &columns {
            let at = Vec2::new(*x, *y);
            let here = height(map, at);
            let slope = if map.is_hilly() {
                Vec2::new(
                    height(map, at + Vec2::X * 6.0) - height(map, at - Vec2::X * 6.0),
                    height(map, at + Vec2::Y * 6.0) - height(map, at - Vec2::Y * 6.0),
                ) / 12.0
            } else {
                Vec2::ZERO
            };
            points.push(at.extend(here + lift));
            // The slopes are already painted lighter or darker: the light only adds a little.
            normals.push((-0.25 * slope).extend(1.0).normalize());
            let share = (at - place.min) / place.size();
            across.push(Vec2::new(share.x, 1.0 - share.y));
        }
    }
    let wide = u32::try_from(columns.len()).unwrap_or(0);
    for row in 1..u32::try_from(rows.len()).unwrap_or(0) {
        for column in 1..wide {
            let (high, low) = (row * wide + column, (row - 1) * wide + column);
            corners.extend([low - 1, low, high, low - 1, high, high - 1]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, across)
        .with_inserted_indices(Indices::U32(corners))
}

/// Hexagons in one piece, laid over the ground.
pub fn cover(map: &Map, hexes: impl Iterator<Item = Hex>, lift: f32) -> Mesh {
    let (mut points, mut corners) = (Vec::new(), Vec::new());
    for hex in hexes {
        let middle = u32::try_from(points.len()).unwrap_or(0);
        let mut lay = |at: Vec2| points.push(at.extend(height(map, at) + lift));
        lay(centre(hex));
        // Rings close to each other: the ground is round on the hills.
        let shares = [0.28, 0.54, 0.78, 1.004];
        for share in shares {
            for corner in 0..12u8 {
                let away = Vec2::from_angle(f32::from(corner) * std::f32::consts::FRAC_PI_6);
                // Every other point is in the middle of a side.
                let radius = if corner % 2 == 0 { RADIUS } else { INNER_RADIUS };
                lay(centre(hex) + away * radius * share);
            }
        }
        for corner in 0..12u32 {
            let next = (corner + 1) % 12;
            corners.extend([middle, middle + 1 + corner, middle + 1 + next]);
            for ring in 0..shares.len() as u32 - 1 {
                let (near, beside) = (middle + 1 + 12 * ring + corner, middle + 1 + 12 * ring + next);
                corners.extend([near, near + 12, beside + 12, near, beside + 12, beside]);
            }
        }
    }
    let normals = vec![Vec3::Z; points.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(corners))
}

/// The trees of a map, grove by grove.
pub fn groves(map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<Mesh> {
    let (columns, rows) = map.size();
    // The flat map shows every crown; here a few of them, larger, look the same.
    let share = if columns * rows > MANY { 0.13 } else { 0.3 };
    let mut groves: BTreeMap<(i32, i32), Solid> = BTreeMap::new();
    for tree in ground::trees(map, terrains) {
        let square = (tree.at / GROVE).floor().as_ivec2();
        let own = hash(tree.at.x as i32, tree.at.y as i32, 201);
        let hex = hex_at(tree.at);
        let close = tree.at.distance(centre(hex)) < CLEARING;
        if own > if close { 0.6 * share } else { share } {
            continue;
        }
        let solid = groves.entry((square.x, square.y)).or_default();
        solid.stand(Transform::from_translation(
            tree.at.extend(height(map, tree.at) - 0.5),
        ));
        if close {
            let size = 0.55 * tree.radius;
            solid.ball(
                Vec3::Z * 0.8,
                Vec3::new(size, size, 0.6 * size),
                0.0,
                6,
                leaves(&tree),
            );
        } else {
            grow(solid, &tree, own / share);
        }
    }
    for (hex, key) in map.hexes() {
        let crop = match terrains[key].drawing {
            Some(drawing @ (Drawing::Wheat | Drawing::Paddy)) => drawing,
            _ => continue,
        };
        let [red, green, blue] = terrains[key].color.rgb.map(f32::from);
        let color = Vec3::new(red, green, blue) / 255.0;
        let square = (centre(hex) / GROVE).floor().as_ivec2();
        let solid = groves.entry((square.x, square.y)).or_default();
        sow(solid, map, hex, (crop, color), columns * rows > MANY);
    }
    groves.into_values().map(Solid::mesh).collect()
}

/// The ears of a field of wheat, or the young rice of a paddy.
fn sow(solid: &mut Solid, map: &Map, hex: Hex, (crop, color): (Drawing, Vec3), sparse: bool) {
    let middle = centre(hex);
    let same = |at: Vec2| map.terrain(hex_at(at)) == map.terrain(hex);
    // Along the rows that the map shows.
    let lie = Vec2::from_angle(0.35 + std::f32::consts::FRAC_PI_2);
    let step = if sparse { 13.0 } else { 9.0 };
    // The rows of wheat are close to each other.
    let apart = if crop == Drawing::Wheat { 0.6 } else { 1.0 } * step;
    let reach = (RADIUS / apart) as i32;
    for row in -reach..=reach {
        for rank in -reach..=reach {
            let seed = 600 + (31 * (row + reach) + rank + reach).unsigned_abs();
            let own = hash(hex.q.into(), hex.r.into(), seed);
            let across = row as f32 * apart;
            let along = if crop == Drawing::Wheat {
                rank as f32 * step
            } else {
                (rank as f32 + own - 0.5) * step
            };
            let away = lie.perp() * across + lie * along;
            let at = middle + away;
            // Up to the edge of the field, but not over it.
            if hex_at(at) != hex || !same(at + away.normalize_or_zero() * 10.0) {
                continue;
            }
            solid.stand(Transform::from_translation(at.extend(height(map, at))));
            if crop == Drawing::Wheat {
                // Trampled where the units stand.
                // Thin ears in rows, lower than the base of a unit. The picture of the ground shows
                // the rest of the field.
                for ear in 0..4u8 {
                    let own = (own * 7.0 + 0.37 * f32::from(ear)).fract();
                    let aside = lie * (f32::from(ear) / 4.0 - 0.375 + 0.12 * own) * step;
                    let foot = (aside + lie.perp() * 1.6 * (own - 0.5)).extend(0.0);
                    solid.cone(foot, 0.62, 2.7 + 0.7 * own, 4, color * (1.2 + 0.25 * own));
                }
            } else if away.length() >= CLEARING || own < 0.4 {
                let tall = if away.length() < CLEARING {
                    2.0
                } else {
                    4.5 + 2.0 * own
                };
                let green = color * Vec3::new(0.85, 1.2, 0.6);
                solid.cone(Vec3::ZERO, 1.7, tall, 4, green * (0.9 + 0.3 * own));
            }
        }
    }
}

fn leaves(tree: &Tree) -> Vec3 {
    tree.color * Vec3::new(0.86, 0.92, 0.9).lerp(Vec3::new(1.2, 1.12, 0.95), tree.tint) * 1.12
}

/// One tree. `own` goes from 0 to 1.
fn grow(solid: &mut Solid, tree: &Tree, own: f32) {
    let bark = Vec3::new(0.33, 0.25, 0.17);
    let size = tree.radius * 1.25;
    let leaves = leaves(tree);
    if tree.palm {
        let top = Vec3::new(4.0 * (own - 0.5), 3.0, 27.0 + 6.0 * own);
        solid.bar((Vec3::ZERO, 1.2), (top, 0.8), 5, bark * 1.3);
        for frond in 0..7u8 {
            let turn = Vec2::from_angle(f32::from(frond) * 0.898 + 6.0 * own);
            let (middle, end) = (top + (turn * 5.0).extend(1.6), top + (turn * 10.5).extend(-3.0));
            solid.bar((top, 0.5), (middle, 1.3), 4, leaves * 1.15);
            solid.bar((middle, 1.3), (end, 0.3), 4, leaves * 1.05);
        }
    } else if !tree.jungle && tree.tint < 0.3 {
        // A fir: three cones, one over the other.
        solid.bar((Vec3::ZERO, 1.1), (Vec3::Z * 7.0, 0.9), 5, bark);
        for (low, wide, tall) in [(5.0, 1.0, 13.0), (12.0, 0.78, 11.0), (18.0, 0.55, 10.0)] {
            solid.cone(
                Vec3::Z * low,
                size * wide,
                tall * (0.85 + 0.3 * own),
                7,
                leaves * 0.82,
            );
        }
    } else {
        let tall = if tree.jungle { 17.0 } else { 12.0 } + 6.0 * own;
        solid.bar((Vec3::ZERO, 1.4), (Vec3::Z * tall, 0.9), 5, bark);
        let crown = Vec3::new(size, size, 0.85 * size);
        solid.ball(Vec3::Z * (tall + 0.3 * size), crown, 0.0, 7, leaves);
        let aside = Vec2::from_angle(6.0 * own) * 0.55 * size;
        solid.ball(
            aside.extend(tall - 0.1 * size),
            crown * 0.68,
            0.0,
            6,
            leaves * 0.92,
        );
    }
}

/// What people have built on a hexagon: what stays when units are there, and what is then taken
/// away to show them.
#[derive(Debug)]
pub struct Building {
    pub walls: Solid,
    pub roof: Solid,
}

/// The building of a hexagon, around its middle.
pub fn building(map: &Map, terrain: &Terrain, hex: Hex) -> Option<Building> {
    let [red, green, blue] = terrain.color.rgb.map(f32::from);
    let tiles = Vec3::new(red, green, blue) / 255.0;
    match terrain.drawing? {
        Drawing::House if map.arid => Some(rooms(&Rooms::of(hex))),
        Drawing::House => Some(house(&House::of(hex), tiles)),
        Drawing::Hut => Some(village(hex, tiles)),
        _ => None,
    }
}

const PLASTER: Vec3 = Vec3::new(0.86, 0.8, 0.68);
const STONE: Vec3 = Vec3::new(0.58, 0.55, 0.49);
const TIMBER: Vec3 = Vec3::new(0.3, 0.22, 0.15);
const PANE: Vec3 = Vec3::new(0.24, 0.3, 0.34);

fn turned(turn: Vec2, at: Vec2) -> Transform {
    Transform::from_translation(at.extend(0.0)).with_rotation(Quat::from_rotation_z(turn.to_angle()))
}

/// Walls with their windows, all around a rectangle.
fn walls(solid: &mut Solid, at: Vec2, half: Vec2, tall: f32, color: Vec3) {
    let box_at = |z: f32| at.extend(z);
    solid.block(box_at(tall / 2.0), half.extend(tall / 2.0), color);
    solid.block(box_at(1.0), (half + 0.5).extend(1.0), STONE);
    for side in [-1.0, 1.0] {
        for along in [-0.55, 0.0, 0.55] {
            let place = at + Vec2::new(along * half.x, side * half.y);
            // The door is in the middle of the front.
            let (z, size) = if along == 0.0 && side < 0.0 {
                (4.2, Vec3::new(2.2, 0.35, 4.2))
            } else {
                (8.2, Vec3::new(1.9, 0.35, 2.4))
            };
            let color = if z < 5.0 { TIMBER } else { PANE };
            solid.block(place.extend(z), size, color);
        }
        let place = at + Vec2::new(side * half.x, 0.0);
        solid.block(place.extend(8.2), Vec3::new(0.35, 1.9, 2.4), PANE);
    }
}

fn house(house: &House, tiles: Vec3) -> Building {
    let (mut low, mut high) = (Solid::default(), Solid::default());
    let tall = 14.0;
    // The roof goes a little over the walls.
    let eaves = Vec2::splat(1.8);
    for solid in [&mut low, &mut high] {
        solid.stand(turned(house.turn, Vec2::ZERO));
    }
    walls(&mut low, Vec2::ZERO, house.main - eaves, tall, PLASTER);
    high.gable(Vec3::Z * tall, house.main, 11.0, tiles);
    // The gables are in plaster, just outside the tiles.
    let gable = Vec2::new(house.main.x - 1.0, house.main.y - 2.6);
    high.gable(Vec3::Z * tall, gable + Vec2::X * 1.2, 8.6, PLASTER);
    let stack = Vec3::new(-house.wing_at.x * 0.6, 2.5, tall + 9.0);
    high.block(stack, Vec3::new(2.0, 2.0, 5.5), Vec3::new(0.5, 0.36, 0.3));
    if house.winged {
        walls(
            &mut low,
            house.wing_at,
            house.wing - eaves,
            tall - 1.5,
            PLASTER * 0.96,
        );
        let quarter = house.turn.perp();
        high.stand(turned(quarter, house.turn.rotate(house.wing_at)));
        let half = Vec2::new(house.wing.y, house.wing.x);
        high.gable(Vec3::Z * (tall - 1.5), half, 9.0, tiles * 0.95);
        high.gable(
            Vec3::Z * (tall - 1.5),
            half + Vec2::new(0.2, -2.0),
            6.8,
            PLASTER * 0.96,
        );
    }
    Building {
        walls: low,
        roof: high,
    }
}

fn village(hex: Hex, straw: Vec3) -> Building {
    let (mut low, mut high) = (Solid::default(), Solid::default());
    for Hut { at, lie, half } in ground::huts(hex) {
        for solid in [&mut low, &mut high] {
            solid.stand(turned(lie, at - centre(hex)));
        }
        let wall = (half - Vec2::splat(2.0)).extend(3.5);
        low.block(Vec3::Z * 3.5, wall, Vec3::new(0.62, 0.5, 0.32));
        low.block(
            Vec3::new(0.0, -wall.y, 3.0),
            Vec3::new(1.8, 0.3, 3.0),
            TIMBER * 0.7,
        );
        high.gable(Vec3::Z * 6.0, half + 0.6, 9.5, straw);
        high.bar(
            (Vec3::new(-half.x, 0.0, 15.2), 0.8),
            (Vec3::new(half.x, 0.0, 15.2), 0.8),
            5,
            straw * 0.7,
        );
    }
    Building {
        walls: low,
        roof: high,
    }
}

fn rooms(rooms: &Rooms) -> Building {
    let (mut low, mut high) = (Solid::default(), Solid::default());
    let mirror = if rooms.flipped { -1.0 } else { 1.0 };
    for solid in [&mut low, &mut high] {
        solid.stand(turned(rooms.turn, Vec2::ZERO));
    }
    // A block between two corners, seen as the map shows it.
    let block = |solid: &mut Solid, from: Vec2, to: Vec2, (bottom, top): (f32, f32), color: Vec3| {
        let middle = from.midpoint(to);
        let half = (to - from) / 2.0;
        let at = Vec3::new(mirror * middle.x, middle.y, f32::midpoint(bottom, top));
        solid.block(at, half.extend((top - bottom) / 2.0), color);
    };
    let (half, inner) = (rooms.half, rooms.inner);
    for (from, to) in [
        (Vec2::new(-half.x, inner.y), half),
        (Vec2::new(inner.x, -half.y), Vec2::new(half.x, inner.y)),
    ] {
        block(&mut low, from, to, (0.0, 11.0), MUD);
        // A parapet around the flat roof.
        block(
            &mut high,
            from - Vec2::splat(0.4),
            to + Vec2::splat(0.4),
            (11.0, 13.4),
            MUD * 0.94,
        );
        block(
            &mut high,
            from + Vec2::splat(1.8),
            to - Vec2::splat(1.8),
            (13.0, 13.6),
            MUD * 1.1,
        );
    }
    for (from, to) in [
        (-half, Vec2::new(inner.x, -half.y + 2.0)),
        (-half, Vec2::new(-half.x + 2.0, inner.y)),
    ] {
        block(&mut low, from, to, (0.0, 6.0), MUD * 0.95);
    }
    for along in [-0.6, -0.1] {
        let at = Vec3::new(mirror * along * half.x, inner.y, 5.0);
        low.block(at, Vec3::new(1.8, 0.4, 3.6), TIMBER);
    }
    Building {
        walls: low,
        roof: high,
    }
}

/// The parapets of the bridges, the rocks of the heights and the stones of the gates.
pub fn stones(map: &Map, terrains: &BTreeMap<String, Terrain>) -> Solid {
    let mut solid = Solid::default();
    let stone = map
        .world
        .and_then(|world| worlds::tint(world, Drawing::Rocks))
        .unwrap_or(STONE);
    for (hex, key) in map.hexes() {
        let at = centre(hex);
        let color = worlds::color(map, &terrains[key]);
        for thing in worlds::things(hex, map, terrains) {
            solid.stand(
                Transform::from_translation(thing.at.extend(height(map, thing.at)))
                    .with_rotation(Quat::from_rotation_z(thing.turn.to_angle())),
            );
            thing.build(&mut solid, map.world, color);
        }
        let chance = |seed| hash(hex.q.into(), hex.r.into(), seed);
        match terrains[key].drawing {
            Some(Drawing::Bridge) => {
                solid.stand(Transform::default());
                for [from, to] in ground::road(hex, map, terrains) {
                    let Some(across) = (to - from).perp().try_normalize() else {
                        continue;
                    };
                    let along = -across.perp();
                    let base = height(map, from.midpoint(to));
                    for side in [-9.6, 9.6] {
                        let end = |at: Vec2| {
                            [(-1.1, 0.0), (1.1, 0.0), (1.1, 5.0), (-1.1, 5.0)]
                                .map(|(y, z)| (at + across * (side + y)).extend(base + z))
                        };
                        let half = (to - from).length() / 2.0 + 0.6;
                        let middle = from.midpoint(to);
                        solid.between(
                            &end(middle - along * half),
                            &end(middle + along * half),
                            STONE * 1.15,
                        );
                    }
                }
            }
            Some(Drawing::Rocks) => {
                for rank in 0..6u8 {
                    let own = chance(210 + u32::from(rank));
                    let turn = Vec2::from_angle(f32::from(rank) + 5.0 * chance(220));
                    let place = at + turn * (33.0 + 8.0 * own);
                    let spin = Quat::from_rotation_z(7.0 * own) * Quat::from_rotation_x(0.5 * own);
                    solid.stand(
                        Transform::from_translation(place.extend(height(map, place))).with_rotation(spin),
                    );
                    let size = 3.0 + 5.0 * own;
                    solid.block(
                        Vec3::Z * size * 0.4,
                        Vec3::new(size, 0.7 * size, 0.8 * size),
                        stone * (0.85 + 0.25 * own),
                    );
                }
            }
            Some(Drawing::Gate) => {
                for rank in 0..14u8 {
                    let turn = Vec2::from_angle(std::f32::consts::TAU * f32::from(rank) / 14.0);
                    let tall = 11.0 + 6.0 * chance(230 + u32::from(rank));
                    let place = at + turn * 35.0;
                    solid.stand(
                        Transform::from_translation(place.extend(height(map, place)))
                            .with_rotation(Quat::from_rotation_z(turn.to_angle())),
                    );
                    solid.block(Vec3::Z * tall / 2.0, Vec3::new(3.0, 5.0, tall / 2.0), STONE);
                }
            }
            _ => {}
        }
    }
    solid
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    fn data() -> GameData {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data folder")
    }

    #[test]
    fn a_line_finds_the_hexagon_it_points_at() {
        let data = data();
        let hilly = data.maps.values().find(|map| map.is_hilly()).expect("hills");
        let way = Vec3::new(0.0, 0.64, -0.77).normalize();
        for (hex, _) in hilly.hexes().step_by(7) {
            let at = centre(hex);
            let foot = at.extend(height(hilly, at));
            let found = hit(hilly, foot - way * 900.0, way).map(hex_at);
            // A higher hexagon in front may hide it: it is then the one found.
            let found = found.expect("the ground");
            assert!(found.distance(hex) <= 2, "{found:?} instead of {hex:?}");
        }
        assert_eq!(hit(hilly, Vec3::Z * 10.0, Vec3::Z), None);
    }

    #[test]
    fn every_building_has_walls_and_a_roof() {
        let data = data();
        let map = &data.maps["village"];
        let mut built = 0;
        for (hex, key) in map.hexes() {
            if let Some(building) = building(map, &data.terrains[key], hex) {
                assert!(!building.walls.is_empty() && !building.roof.is_empty());
                built += 1;
            }
        }
        assert!(built > 3);
        assert!(!groves(map, &data.terrains).is_empty());
    }

    #[test]
    fn the_ground_joins_the_squares_laid_over_it() {
        assert_eq!(cuts(-5.0, 40.0, 16.0), [-5.0, 0.0, 16.0, 32.0, 40.0]);
        assert_eq!(cuts(0.0, 32.0, 16.0), [0.0, 16.0, 32.0]);
    }
}
