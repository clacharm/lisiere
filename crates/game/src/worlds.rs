//! What other worlds and ships look like: their ground, and what stands on it, seen from above and in
//! relief.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use bevy::color::Color;
use bevy::math::{Vec2, Vec3};
use lisiere_rules::data::{Drawing, Terrain, World};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::Map;

use crate::ground::SUN;
use crate::layout::centre;
use crate::noise::{cloudy, fade, hash, smooth};
use crate::solid::Solid;

const STEEL: Vec3 = Vec3::new(0.62, 0.64, 0.65);
const DARK: Vec3 = Vec3::new(0.16, 0.17, 0.19);
const SCREEN: Vec3 = Vec3::new(0.3, 0.78, 0.88);
const LAMP: Vec3 = Vec3::new(0.45, 0.95, 0.72);
const WHITE: Vec3 = Vec3::new(0.92, 0.92, 0.9);
const CRATE: Vec3 = Vec3::new(0.7, 0.6, 0.36);
const STALK: Vec3 = Vec3::new(0.62, 0.5, 0.6);
const FLESH: Vec3 = Vec3::new(0.42, 0.14, 0.11);
const GLOW: Vec3 = Vec3::new(1.0, 0.72, 0.2);
/// How high the walls of a ship are, in relief.
const WALL: f32 = 13.0;

/// Behind the map, in relief.
pub fn sky(world: Option<World>) -> Color {
    let [red, green, blue] = match world {
        None => [0x6f, 0x80, 0x8a],
        Some(World::Moon | World::Asteroid | World::Ship | World::Nest) => [0x0a, 0x0b, 0x13],
        Some(World::Mars) => [0xa8, 0x82, 0x66],
        Some(World::Ice) => [0x22, 0x2e, 0x42],
        Some(World::Fire) => [0x36, 0x1c, 0x16],
        Some(World::Mauve) => [0x6b, 0x5c, 0x80],
        Some(World::Hive) => [0x7c, 0x62, 0x3e],
    };
    Color::srgb_u8(red, green, blue)
}

/// The two colours of the ground of a world.
const fn soils(world: World) -> (Vec3, Vec3) {
    match world {
        World::Moon => (Vec3::new(0.5, 0.5, 0.49), Vec3::new(0.67, 0.66, 0.64)),
        World::Mars => (Vec3::new(0.58, 0.36, 0.23), Vec3::new(0.72, 0.49, 0.33)),
        World::Asteroid => (Vec3::new(0.33, 0.31, 0.29), Vec3::new(0.51, 0.48, 0.44)),
        World::Ice => (Vec3::new(0.66, 0.76, 0.85), Vec3::new(0.88, 0.92, 0.95)),
        World::Fire => (Vec3::new(0.2, 0.18, 0.18), Vec3::new(0.36, 0.31, 0.29)),
        World::Mauve => (Vec3::new(0.44, 0.3, 0.52), Vec3::new(0.65, 0.48, 0.65)),
        World::Hive => (Vec3::new(0.46, 0.33, 0.18), Vec3::new(0.64, 0.49, 0.28)),
        World::Ship => (Vec3::new(0.47, 0.5, 0.52), Vec3::new(0.54, 0.57, 0.59)),
        World::Nest => (Vec3::new(0.4, 0.22, 0.18), Vec3::new(0.54, 0.32, 0.26)),
    }
}

/// The colour that a drawing takes on a world, when it is not that of its terrain.
pub fn tint(world: World, drawing: Drawing) -> Option<Vec3> {
    let (dark, pale) = soils(world);
    match (drawing, world) {
        (Drawing::Rocks, World::Ice) => Some(pale * Vec3::new(0.86, 0.95, 1.0)),
        (Drawing::Rocks, _) => Some(dark.lerp(pale, 0.4)),
        (Drawing::Sand, _) => Some(pale * 1.05),
        (Drawing::Road, _) => Some(dark.lerp(pale, 0.5) * 0.8),
        (Drawing::Water, World::Mauve) => Some(Vec3::new(0.16, 0.56, 0.52)),
        (Drawing::Ford, World::Mauve) => Some(Vec3::new(0.34, 0.66, 0.6)),
        (Drawing::Crystal, World::Asteroid | World::Moon) => Some(Vec3::new(0.88, 0.76, 0.42)),
        (Drawing::Crystal, World::Fire) => Some(Vec3::new(0.46, 0.4, 0.5)),
        (Drawing::Crystal, World::Hive | World::Nest) => Some(Vec3::new(0.78, 0.7, 0.52)),
        (Drawing::Bulkhead, World::Nest) => Some(Vec3::new(0.5, 0.15, 0.11)),
        (Drawing::Door, World::Nest) => Some(Vec3::new(0.8, 0.85, 0.3)),
        _ => None,
    }
}

/// The colour of a terrain on a map.
pub fn color(map: &Map, terrain: &Terrain) -> Vec3 {
    let own = map.world.zip(terrain.drawing);
    own.and_then(|(world, drawing)| tint(world, drawing))
        .unwrap_or_else(|| {
            let [red, green, blue] = terrain.color.rgb.map(f32::from);
            Vec3::new(red, green, blue) / 255.0
        })
}

/// The light on a surface whose height is known, from the upper left.
fn lit(point: Vec2, height: impl Fn(Vec2) -> f32) -> f32 {
    let step = 1.3;
    let here = height(point);
    let slope = Vec2::new(
        here - height(point + Vec2::X * step),
        here - height(point + Vec2::Y * step),
    ) / step;
    0.32 + 1.02 * slope.extend(1.0).normalize().dot(SUN).max(0.0)
}

/// The bare ground of a world.
pub fn soil(world: World, point: Vec2) -> Vec3 {
    let (dark, pale) = soils(world);
    let patches = fade(0.3, 0.7, cloudy(point / 55.0, 301));
    let grain = smooth(point * 1.2, 302) - 0.5;
    let base = dark.lerp(pale, patches);
    match world {
        World::Moon => {
            let light = lit(point, |at| 5.0 * cloudy(at / 17.0, 303) - pits(at));
            base * (light + 0.09 * grain)
        }
        World::Mars => {
            let light = lit(point, |at| {
                let bend = 16.0 * cloudy(at / 52.0, 304);
                1.1 * ((at.dot(Vec2::from_angle(1.05)) + bend) * 0.42).sin() + 4.0 * cloudy(at / 20.0, 305)
            });
            base * (light + 0.1 * grain)
        }
        World::Asteroid => {
            let light = lit(point, |at| {
                let broken = (cloudy(at / 21.0, 306) - 0.5).abs() * 2.0;
                13.0 * (1.0 - broken) + 2.5 * smooth(at / 4.5, 307)
            });
            base * (light + 0.1 * grain)
        }
        World::Ice => {
            let light = lit(point, |at| 3.5 * cloudy(at / 26.0, 308));
            // Fine cracks under the snow.
            let crack = (cloudy(point / 38.0, 309) - 0.5).abs();
            base * (0.12 + 0.88 * light + 0.05 * grain) * (1.0 - 0.16 * fade(0.012, 0.0, crack))
        }
        World::Fire => {
            let light = lit(point, |at| {
                11.0 * (cloudy(at / 16.0, 310) - 0.5).abs() + 2.0 * smooth(at / 3.5, 311)
            });
            let vein = (cloudy(point / 46.0, 312) - 0.5).abs();
            let hot = fade(0.014, 0.0, vein) * fade(0.42, 0.62, cloudy(point / 70.0, 313));
            (base * (light + 0.12 * grain)).lerp(Vec3::new(0.95, 0.36, 0.08), 0.8 * hot)
        }
        World::Mauve => {
            let light = lit(point, |at| 5.0 * cloudy(at / 15.0, 314));
            // Tiny shining plants.
            let shine = fade(0.86, 0.95, smooth(point / 2.6, 315)) * patches;
            (base * (light + 0.12 * grain)).lerp(Vec3::new(0.7, 0.92, 0.9), 0.55 * shine)
        }
        World::Hive => {
            let light = lit(point, |at| {
                9.0 * (cloudy(at / 14.0, 316) - 0.5).abs() + 1.2 * smooth(at / 3.0, 317)
            });
            base * (light + 0.1 * grain)
        }
        World::Ship => {
            // Plates with their joints and their rivets.
            let plate = Vec2::new(36.0, 24.0);
            let cell = (point / plate).floor();
            let own = hash(cell.x as i32, cell.y as i32, 318);
            let local = point - cell * plate;
            let edge = local.min(plate - local);
            let rivet = (edge - Vec2::splat(2.8)).length();
            let brushed = smooth(Vec2::new(point.x * 0.3, point.y * 2.2), 319) - 0.5;
            let light = 0.94 + 0.08 * own + 0.05 * brushed - 0.2 * fade(0.9, 0.3, edge.min_element())
                + 0.16 * fade(0.9, 0.4, rivet);
            base * light
        }
        World::Nest => {
            let light = lit(point, |at| {
                6.0 * (cloudy(at / 11.0, 320) - 0.5).abs() + 1.5 * smooth(at / 3.0, 321)
            });
            let wet = fade(0.78, 0.92, smooth(point / 3.2, 322));
            base * (light + 0.1 * grain) + Vec3::splat(0.12 * wet)
        }
    }
}

/// How deep the small craters of the Moon are.
fn pits(point: Vec2) -> f32 {
    let step = 27.0;
    let cell = (point / step).floor();
    let mut deep = 0.0;
    for (x, y) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
        let (x, y) = (cell.x as i32 + x, cell.y as i32 + y);
        let own = hash(x, y, 330);
        if own < 0.45 {
            let middle = (Vec2::new(x as f32, y as f32) + Vec2::new(hash(x, y, 331), hash(x, y, 332))) * step;
            deep += hollow(point.distance(middle) / (2.5 + 14.0 * own)) * (0.8 + 7.0 * own);
        }
    }
    deep
}

/// The shape of a crater: how deep at a distance from its middle, 1 on its rim.
fn hollow(far: f32) -> f32 {
    if far > 1.5 {
        0.0
    } else {
        (1.0 - far * far).max(0.0) - 0.4 * (-14.0 * (far - 1.05).powi(2)).exp()
    }
}

/// The light in and around a large crater, at a distance from its middle.
pub fn crater(from: Vec2) -> f32 {
    if from.length() > 52.0 {
        return 1.0;
    }
    let light = lit(from, |at| {
        -13.0 * hollow(at.length() / (27.0 + 5.0 * cloudy(at / 21.0, 335)))
    });
    let flat = lit(Vec2::ZERO, |_| 0.0);
    (light / flat).clamp(0.45, 1.35)
}

/// Molten stone under a broken crust, in an area whose edge is known.
pub fn lava(point: Vec2, edge: f32, color: Vec3, under: Vec3) -> Vec3 {
    if edge > 14.0 {
        return under;
    }
    // It lights the ground around.
    let around = under.lerp(color * 0.8, 0.5 * fade(14.0, 0.0, edge));
    let crust = cloudy(point / 11.0, 340);
    let vein = (crust - 0.5).abs();
    let hot = color.lerp(Vec3::new(1.0, 0.86, 0.3), fade(0.07, 0.0, vein));
    let cold = Vec3::new(0.3, 0.09, 0.05);
    let surface = hot.lerp(cold, 0.8 * fade(0.1, 0.2, vein) * fade(-2.0, -9.0, edge));
    around.lerp(surface, fade(1.0, -1.5, edge))
}

/// A crack without a bottom.
pub fn chasm(point: Vec2, edge: impl Fn(Vec2) -> f32, color: Vec3, under: Vec3) -> Vec3 {
    let here = edge(point);
    if here > 4.0 {
        return under;
    }
    // Its far side catches the light, on the lower right.
    let towards_sun = Vec2::new(SUN.x, SUN.y).normalize();
    let wall = fade(-13.0, -1.0, here) * fade(-3.0, 5.0, here - edge(point + towards_sun * 7.0));
    let ledges = 0.75 + 0.5 * cloudy(point / 5.0, 345);
    let deep = color * (0.45 + 0.75 * fade(-24.0, 0.0, here));
    let side = under.lerp(color, 0.35) * 0.85 * ledges;
    under
        .lerp(under * 1.12, fade(4.0, 1.0, here))
        .lerp(deep.lerp(side, 0.85 * wall), fade(0.8, -0.8, here))
}

/// The sky around a ship.
pub fn stars(point: Vec2, color: Vec3) -> Vec3 {
    let cell = (point / 9.0).floor();
    let (x, y) = (cell.x as i32, cell.y as i32);
    let own = hash(x, y, 350);
    let place = (cell + 0.2 + 0.6 * Vec2::new(hash(x, y, 351), hash(x, y, 352))) * 9.0;
    let star = if own > 0.8 {
        fade(1.3 * own, 0.2, point.distance(place)) * (own - 0.72) * 3.4
    } else {
        0.0
    };
    let cloud = fade(0.5, 0.9, cloudy(point / 160.0, 353));
    color + Vec3::new(0.05, 0.04, 0.09) * cloud + Vec3::splat(star)
}

/// What a thing is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Shard,
    Mushroom,
    Spire,
    Egg,
    Dome,
    Panel,
    Wall,
    Post,
    Leaf,
    Console,
    Crate,
    Tank,
}

/// Something that stands on a hexagon: where, which way, how large, and what makes it different.
#[derive(Debug, Clone, Copy)]
pub struct Thing {
    kind: Kind,
    pub at: Vec2,
    /// The way of its length.
    pub turn: Vec2,
    /// Half of its length and half of its width.
    half: Vec2,
    /// From 0 to 1.
    own: f32,
}

/// The walls that meet in the middle of a hexagon: the sides that they cross.
fn sides(hex: Hex, map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<Vec2> {
    let wall = |hex: &Hex| {
        let drawing = map.terrain(*hex).and_then(|key| terrains[key].drawing);
        matches!(drawing, Some(Drawing::Bulkhead | Drawing::Door))
    };
    // Three walls touching each other would draw a triangle: two of its sides are enough.
    let rank = |hex: Hex| (hex.r, hex.q);
    let around: Vec<Hex> = hex.neighbours().filter(wall).collect();
    around
        .iter()
        .filter(|other| {
            !around.iter().any(|third| {
                third.distance(**other) == 1 && rank(*third) > rank(hex) && rank(*third) > rank(**other)
            })
        })
        .map(|other| (centre(*other) - centre(hex)) / 2.0)
        .collect()
}

/// All that stands on a hexagon. The middle stays free for the units.
pub fn things(hex: Hex, map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<Thing> {
    let Some(drawing) = map.terrain(hex).and_then(|key| terrains[key].drawing) else {
        return Vec::new();
    };
    let middle = centre(hex);
    let chance = |seed: u32| hash(hex.q.into(), hex.r.into(), seed);
    let start = TAU * chance(360);
    // Around the middle, one after the other.
    let ring = |kind: Kind, count: u8, far: (f32, f32), size: (f32, f32), long: f32| -> Vec<Thing> {
        (0..count)
            .map(|rank| {
                let seed = 361 + 5 * u32::from(rank);
                let way = start + TAU * (f32::from(rank) + 0.5 * chance(seed)) / f32::from(count);
                let half = size.0 + size.1 * chance(seed + 2);
                Thing {
                    kind,
                    at: middle + Vec2::from_angle(way) * (far.0 + far.1 * chance(seed + 1)),
                    turn: Vec2::from_angle(way),
                    half: Vec2::new(half * long, half),
                    own: chance(seed + 3),
                }
            })
            .collect()
    };
    match drawing {
        Drawing::Crystal => ring(Kind::Shard, 7, (24.0, 9.0), (3.8, 2.0), 2.7),
        Drawing::Mushroom => ring(Kind::Mushroom, 6, (23.0, 11.0), (7.5, 6.0), 1.0),
        Drawing::Spire => ring(Kind::Spire, 4, (25.0, 6.0), (6.5, 5.0), 1.0),
        Drawing::Eggs => ring(Kind::Egg, 8, (17.0, 17.0), (3.6, 1.8), 1.25),
        Drawing::Dome => {
            let turn = Vec2::from_angle(start);
            let dome = |kind, away: Vec2, half: Vec2| Thing {
                kind,
                at: middle + turn.rotate(away),
                turn,
                half,
                own: chance(361),
            };
            vec![
                dome(Kind::Dome, Vec2::new(-6.0, 2.0), Vec2::splat(22.0)),
                dome(Kind::Dome, Vec2::new(22.0, -7.0), Vec2::splat(11.0)),
                dome(Kind::Panel, Vec2::new(18.0, 17.0), Vec2::new(8.0, 5.0)),
                dome(Kind::Panel, Vec2::new(0.0, -28.0), Vec2::new(8.0, 5.0)),
            ]
        }
        Drawing::Gear => {
            // A room keeps one sort of things: what its hexagons say together.
            let kinds = [Kind::Console, Kind::Crate, Kind::Tank];
            let room = hash(
                i32::from(hex.q).div_euclid(5),
                i32::from(hex.r).div_euclid(5),
                370,
            );
            let kind = kinds[((room * 3.0) as usize).min(2)];
            (0..3u8)
                .map(|rank| {
                    let way = Vec2::from_angle((f32::from(rank) * 2.0 + 0.5) * TAU / 6.0);
                    let own = chance(371 + u32::from(rank));
                    let (turn, half) = match kind {
                        Kind::Crate => (Vec2::from_angle(0.6 * own), Vec2::splat(6.0 + 3.0 * own)),
                        Kind::Tank => (way.perp(), Vec2::new(13.0, 5.0)),
                        _ => (way.perp(), Vec2::new(11.0, 5.0)),
                    };
                    Thing {
                        kind,
                        at: middle + way * 27.0,
                        turn,
                        half,
                        own,
                    }
                })
                .collect()
        }
        Drawing::Bulkhead => {
            let mut things: Vec<Thing> = sides(hex, map, terrains)
                .into_iter()
                .map(|side| Thing {
                    kind: Kind::Wall,
                    at: middle + side / 2.0,
                    turn: side.normalize(),
                    half: Vec2::new(side.length() / 2.0, 5.0),
                    own: chance(375),
                })
                .collect();
            things.push(Thing {
                kind: Kind::Post,
                at: middle,
                turn: Vec2::X,
                half: Vec2::splat(7.0),
                own: chance(376),
            });
            things
        }
        Drawing::Door => {
            let sides = sides(hex, map, terrains);
            // From one post to the other, even where the wall turns.
            let post = |side: Vec2| side.normalize() * 26.0;
            let (from, to) = match sides[..] {
                [one, other, ..] => (post(one), post(other)),
                [one] => (post(one), -post(one)),
                [] => (Vec2::X * -26.0, Vec2::X * 26.0),
            };
            let mut things = vec![Thing {
                kind: Kind::Leaf,
                at: middle + from.midpoint(to),
                turn: (to - from).normalize_or(Vec2::X),
                half: Vec2::new(from.distance(to) / 2.0, 4.5),
                own: 0.0,
            }];
            for side in sides {
                let way = side.normalize();
                things.push(Thing {
                    kind: Kind::Wall,
                    at: middle + way * 34.0,
                    turn: way,
                    half: Vec2::new(8.0, 5.0),
                    own: chance(375),
                });
                things.push(Thing {
                    kind: Kind::Post,
                    at: middle + post(side),
                    turn: way,
                    half: Vec2::splat(6.5),
                    own: 1.0,
                });
            }
            things
        }
        _ => Vec::new(),
    }
}

impl Thing {
    /// Its colour under a point and how high it is there, or `None` beside it.
    pub fn seen_from_above(&self, point: Vec2, world: Option<World>, color: Vec3) -> Option<(f32, Vec3)> {
        let away = point - self.at;
        if away.length_squared() > self.half.length_squared() * 1.7 {
            return None;
        }
        let local = Vec2::new(self.turn.x, -self.turn.y).rotate(away);
        let alive = world == Some(World::Nest);
        let share = local / self.half;
        let sun = Vec2::new(self.turn.x, -self.turn.y).rotate(Vec2::new(SUN.x, SUN.y));
        let round = |share: Vec2| {
            let up = (1.0 - share.length_squared()).max(0.0).sqrt();
            (share.extend(up).dot(sun.extend(SUN.z)).max(0.0), up)
        };
        let boxed = |rim: f32| {
            let edge = (self.half - local.abs()).min_element();
            (edge > 0.0).then_some(if edge < rim { 1.18 } else { 1.0 })
        };
        match self.kind {
            Kind::Shard => {
                // A long pyramid lying outwards, with a light side and a dark one.
                let along = (share.x + 1.0) / 2.0;
                let wide = if along < 0.3 {
                    0.7 + along
                } else {
                    (1.0 - along) / 0.7
                };
                if !(0.0..=1.0).contains(&along) || share.y.abs() > wide {
                    return None;
                }
                let facing = if share.y * sun.y > 0.0 { 1.15 } else { 0.72 };
                let ridge = 0.25 * fade(0.16, 0.0, share.y.abs());
                Some((12.0 * wide, color * (facing + ridge) * (0.9 + 0.2 * self.own)))
            }
            Kind::Mushroom => {
                if share.length() > 1.0 {
                    return None;
                }
                let (facing, up) = round(share * 0.92);
                let spots = fade(0.6, 0.72, smooth(local / 2.8 + self.own * 50.0, 381));
                let skin = color.lerp(color * 0.5 + 0.5, 0.6 * spots) * (0.85 + 0.3 * self.own);
                let rim = 1.0 - 0.3 * fade(0.86, 1.0, share.length());
                Some((20.0 + 9.0 * self.own + up, skin * (0.42 + 0.72 * facing) * rim))
            }
            Kind::Spire => {
                let ragged = 1.0 + 0.3 * (cloudy(point / 5.0, 382) - 0.5);
                let far = share.length() * ragged;
                if far > 1.0 {
                    return None;
                }
                let (facing, _) = round(share * 0.85);
                let rings = 0.86 + 0.18 * (far * 17.0).sin();
                let hole = (0..4u8).any(|rank| {
                    let way = Vec2::from_angle(TAU * (f32::from(rank) + self.own) / 4.0);
                    share.distance(way * 0.55) < 0.17
                });
                let body = color * (0.55 + 0.75 * facing) * rings;
                Some((30.0 * (1.0 - far), if hole { GLOW } else { body }))
            }
            Kind::Egg => {
                let far = share.length();
                if far > 1.3 {
                    return None;
                }
                if far > 1.0 {
                    return Some((0.1, FLESH * (0.8 + 0.5 * smooth(point / 1.6, 383))));
                }
                let (facing, up) = round(share);
                let shine = 0.35 * fade(0.93, 1.0, facing);
                Some((5.0 * up, color * (0.5 + 0.62 * facing) + Vec3::splat(shine)))
            }
            Kind::Dome => {
                let far = share.length();
                if far > 1.08 {
                    return None;
                }
                if far > 1.0 {
                    return Some((1.0, STEEL * 0.8));
                }
                let (facing, up) = round(share * 0.9);
                let ribs = (share.to_angle() * 8.0 / TAU).fract().abs();
                let joint = ribs.min(1.0 - ribs) * far * 6.0;
                let lines = fade(0.0, 0.14, joint) * fade(0.0, 0.03, (far - 0.55).abs());
                let skin = color * (0.5 + 0.56 * facing) * (0.86 + 0.14 * lines);
                Some((self.half.x * up, if far < 0.16 { SCREEN } else { skin }))
            }
            Kind::Panel => {
                let edge = boxed(1.0)?;
                let bars = (local / 3.2 - (local / 3.2).round()).abs().min_element();
                let glass =
                    Vec3::new(0.12, 0.24, 0.45).lerp(Vec3::new(0.4, 0.56, 0.72), fade(0.12, 0.04, bars));
                Some((6.0, if edge > 1.0 { STEEL } else { glass }))
            }
            Kind::Wall if alive => {
                let bulge = 0.8 + 0.25 * (local.x * 0.62 + 3.0).cos();
                let across = share.y / bulge;
                if across.abs() > 1.0 || share.x.abs() > 1.05 {
                    return None;
                }
                let (facing, up) = round(Vec2::new(0.35 * (local.x * 0.62 + 3.0).sin(), across));
                Some((WALL * up, flesh(point, color, facing)))
            }
            Kind::Post if alive => {
                if share.length() > 1.0 {
                    return None;
                }
                let (facing, up) = round(share);
                let color = if self.own == 1.0 {
                    Vec3::new(0.66, 0.46, 0.26)
                } else {
                    color
                };
                Some((WALL + 4.0 * up, flesh(point, color, facing)))
            }
            Kind::Wall => {
                let edge = share.y.abs();
                if edge > 1.0 || share.x.abs() > 1.02 {
                    return None;
                }
                let light = if edge > 0.72 {
                    if share.y * sun.y > 0.0 { 1.18 } else { 0.72 }
                } else {
                    1.0
                };
                let joint =
                    1.0 - 0.22 * fade(0.8, 0.3, (local.x / 9.0 - (local.x / 9.0).round()).abs() * 9.0);
                Some((WALL, color * light * joint))
            }
            Kind::Post => {
                let far = share.length();
                if far > 1.0 {
                    return None;
                }
                let lamp = self.own == 1.0 && far < 0.45;
                let light = if far > 0.75 { 0.8 } else { 1.12 };
                Some((
                    WALL + 1.0,
                    if lamp {
                        LAMP
                    } else {
                        color.min(STEEL * 1.2) * light
                    },
                ))
            }
            Kind::Leaf => {
                boxed(0.0)?;
                if alive {
                    let (facing, _) = round(Vec2::new(0.0, share.y));
                    return Some((
                        3.0,
                        color * (0.55 + 0.5 * facing) * (0.85 + 0.3 * smooth(point / 2.5, 385)),
                    ));
                }
                let stripe = ((local.x + local.y) / 6.5).rem_euclid(1.0) < 0.5;
                let split = fade(0.3, 0.9, local.x.abs());
                Some((3.0, if stripe { color } else { DARK } * (0.4 + 0.6 * split)))
            }
            Kind::Console => {
                let edge = boxed(1.2)?;
                let screen = local.y < 1.5 && edge <= 1.0 && (local.x / 5.5).rem_euclid(1.0) > 0.12;
                let glow = 0.75 + 0.4 * smooth(point / 1.7, 386);
                Some((7.0, if screen { SCREEN * glow } else { STEEL * edge }))
            }
            Kind::Crate => {
                let edge = boxed(1.1)?;
                let band = local.x.abs() < 1.0;
                let own = 0.85 + 0.3 * self.own;
                Some((8.0, CRATE * own * edge * if band { 0.62 } else { 1.0 }))
            }
            Kind::Tank => {
                let end = (local.x.abs() - (self.half.x - self.half.y)).max(0.0) / self.half.y;
                let share = Vec2::new(end * local.x.signum(), share.y);
                if share.length() > 1.0 {
                    return None;
                }
                let (facing, up) = round(share);
                let band = (local.x.abs() - 4.0).abs() < 1.2;
                let skin = if band { Vec3::new(0.86, 0.42, 0.16) } else { WHITE };
                Some((8.0 * up, skin * (0.5 + 0.56 * facing)))
            }
        }
    }

    /// The same in relief, around its own place, its length along `x`.
    pub fn build(&self, solid: &mut Solid, world: Option<World>, color: Vec3) {
        let Vec2 { x: long, y: wide } = self.half;
        let own = self.own;
        let alive = world == Some(World::Nest);
        match self.kind {
            Kind::Shard => {
                let lean = Vec3::new(0.45 * long, 0.0, 14.0 + 16.0 * own);
                solid.bar((Vec3::ZERO, wide), (lean * 0.72, 0.85 * wide), 6, color);
                solid.bar((lean * 0.72, 0.85 * wide), (lean, 0.3), 6, color * 1.12);
                let small = Vec3::new(-0.3 * long, 0.5 * long, 9.0 + 6.0 * own);
                solid.bar((Vec3::Y * wide, 0.7 * wide), (small, 0.3), 6, color * 0.92);
            }
            Kind::Mushroom => {
                let tall = 19.0 + 14.0 * own;
                let top = Vec3::new(3.0 * (own - 0.5), 2.0, tall);
                solid.bar((Vec3::ZERO, 0.22 * long), (top, 0.14 * long), 6, STALK);
                let cap = color * (0.85 + 0.3 * own);
                solid.ball(top, Vec3::new(long, long, 0.55 * long), 0.8, 12, cap);
                for rank in 0..5u8 {
                    let way = Vec2::from_angle(TAU * (f32::from(rank) + own) / 5.0) * 0.55 * long;
                    let spot = top + way.extend(0.45 * long);
                    solid.ball(spot, Vec3::splat(0.15 * long), 0.0, 5, cap * 0.5 + 0.5);
                }
            }
            Kind::Spire => {
                let tall = 30.0 + 22.0 * own;
                for rank in 0..6u8 {
                    let up = f32::from(rank) / 6.0;
                    let size = long * (1.0 - 0.68 * up);
                    let twist = Vec2::from_angle(2.0 * f32::from(rank) + 5.0 * own) * 0.1 * long;
                    let at = twist.extend(tall * up + 1.0);
                    solid.ball(
                        at,
                        Vec3::new(size, size, tall / 8.5),
                        0.0,
                        9,
                        color * (0.85 + 0.35 * up),
                    );
                    if rank > 0 && rank < 5 {
                        let way = Vec2::from_angle(2.4 * f32::from(rank) + 9.0 * own) * 0.86 * size;
                        solid.ball(at + way.extend(0.0), Vec3::splat(0.24 * size), 0.0, 6, GLOW);
                    }
                }
            }
            Kind::Egg => {
                solid.ball(
                    Vec3::ZERO,
                    Vec3::new(1.5 * wide, 1.5 * wide, 0.5 * wide),
                    0.0,
                    8,
                    FLESH,
                );
                let size = Vec3::new(wide, wide, 1.5 * wide);
                solid.ball(Vec3::Z * 1.4 * wide, size, 0.0, 9, color * (0.92 + 0.2 * own));
            }
            Kind::Dome => {
                solid.ball(Vec3::ZERO, Vec3::new(long, long, 0.8 * long), 0.95, 18, color);
                solid.tube(&round(0.0, 2.6, 1.06 * long), 18, STEEL);
                solid.ball(
                    Vec3::Z * 0.76 * long,
                    Vec3::new(0.2 * long, 0.2 * long, 0.12 * long),
                    0.0,
                    8,
                    SCREEN,
                );
                let front = Vec3::new(0.0, -0.94 * long, 0.2 * long);
                solid.block(front, Vec3::new(0.18 * long, 0.12 * long, 0.2 * long), DARK);
            }
            Kind::Panel => {
                solid.bar((Vec3::ZERO, 0.6), (Vec3::Z * 5.0, 0.6), 5, STEEL);
                solid.between(
                    &panel(long, -wide, 3.4),
                    &panel(long, wide, 7.6),
                    Vec3::new(0.16, 0.3, 0.52),
                );
            }
            Kind::Wall if alive => {
                solid.block(
                    Vec3::Z * 0.4 * WALL,
                    Vec3::new(long, 0.6 * wide, 0.4 * WALL),
                    color * 0.7,
                );
                let count = (long / 4.5).ceil().max(1.0) as u8;
                for rank in 0..count {
                    let x = long * ((2.0 * f32::from(rank) + 1.0) / f32::from(count) - 1.0);
                    let dark = f32::from(rank % 3) / 2.0;
                    let size = Vec3::new(5.0, wide, 0.55 * WALL);
                    solid.ball(
                        Vec3::new(x, 0.0, 0.55 * WALL),
                        size,
                        0.0,
                        8,
                        color * (1.1 - 0.4 * dark),
                    );
                }
            }
            Kind::Wall => {
                let half = Vec3::new(long + 0.2, 0.8 * wide, WALL / 2.0);
                solid.block(Vec3::Z * WALL / 2.0, half, color);
                solid.block(
                    Vec3::Z * (WALL + 0.4),
                    Vec3::new(long + 0.2, wide, 0.7),
                    color * 1.15,
                );
                solid.block(Vec3::Z * 1.2, Vec3::new(long + 0.1, 0.9 * wide, 1.2), STEEL * 0.7);
            }
            Kind::Post if alive => {
                let color = if own == 1.0 {
                    Vec3::new(0.66, 0.46, 0.26)
                } else {
                    color
                };
                solid.bar(
                    (Vec3::ZERO, wide),
                    (Vec3::Z * (WALL + 1.0), 0.65 * wide),
                    9,
                    color,
                );
            }
            Kind::Post => {
                solid.tube(&round(0.0, WALL + 2.0, 0.9 * wide), 10, color);
                if own == 1.0 {
                    solid.ball(Vec3::Z * (WALL + 2.0), Vec3::splat(2.6), 0.0, 7, LAMP);
                }
            }
            // Slid down into the floor: only its top shows, and the units stand over it.
            Kind::Leaf => {
                let color = if alive { color * 0.85 } else { color };
                solid.block(Vec3::Z * 0.2, Vec3::new(long, wide, 0.25), color);
                if !alive {
                    for rank in 0..6u8 {
                        let x = long * (f32::from(rank) / 3.0 - 0.86);
                        solid.block(Vec3::new(x, 0.0, 0.3), Vec3::new(1.7, wide, 0.3), DARK);
                    }
                }
            }
            Kind::Console => {
                solid.block(Vec3::Z * 3.5, Vec3::new(long, wide, 3.5), STEEL);
                for side in [-0.5, 0.5] {
                    let x = side * long;
                    let low = [(-0.42, 7.0), (0.42, 7.0)].map(|(at, z)| Vec3::new(x + at * long, -wide, z));
                    let high =
                        [(0.42, 13.0), (-0.42, 13.0)].map(|(at, z)| Vec3::new(x + at * long, 0.5 * wide, z));
                    let face = [low[0], low[1], high[0], high[1]];
                    solid.between(
                        &face,
                        &face.map(|point| point + Vec3::new(0.0, 1.0, -0.6)),
                        SCREEN,
                    );
                }
            }
            Kind::Crate => {
                let tall = 4.0 + 3.0 * own;
                let color = CRATE * (0.85 + 0.3 * own);
                solid.block(Vec3::Z * tall, Vec3::new(long, wide, tall), color);
                solid.block(
                    Vec3::Z * tall,
                    Vec3::new(1.2, wide + 0.3, tall + 0.3),
                    color * 0.6,
                );
            }
            Kind::Tank => {
                let end = Vec3::new(long - wide, 0.0, wide);
                solid.bar((end * Vec3::new(-1.0, 1.0, 1.0), wide), (end, wide), 12, WHITE);
                for x in [-4.0, 4.0] {
                    let ring = |at: f32| {
                        (
                            Vec3::new(x + at, 0.0, wide),
                            Vec3::Y * (wide + 0.4),
                            Vec3::Z * (wide + 0.4),
                        )
                    };
                    solid.tube(&[ring(-1.1), ring(1.1)], 12, Vec3::new(0.86, 0.42, 0.16));
                }
            }
        }
    }
}

/// A round wall between two heights.
fn round(low: f32, high: f32, radius: f32) -> [(Vec3, Vec3, Vec3); 2] {
    [low, high].map(|z| (Vec3::Z * z, Vec3::X * radius, Vec3::Y * radius))
}

/// One edge of a solar panel.
fn panel(long: f32, y: f32, z: f32) -> [Vec3; 4] {
    [(-long, 0.0), (long, 0.0), (long, 0.7), (-long, 0.7)].map(|(x, up)| Vec3::new(x, y, z + up))
}

/// The living walls: red, with black and wet places.
fn flesh(point: Vec2, color: Vec3, facing: f32) -> Vec3 {
    let dark = fade(0.55, 0.7, cloudy(point / 9.0, 387));
    let shine = 0.3 * fade(0.9, 1.0, facing);
    color.lerp(Vec3::new(0.1, 0.06, 0.06), 0.7 * dark) * (0.45 + 0.85 * facing) + Vec3::splat(shine)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use bevy::asset::RenderAssetUsages;
    use bevy::color::ColorToPacked;
    use bevy::image::Image;
    use bevy::mesh::{Mesh, VertexAttributeValues};
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    use lisiere_rules::data::GameData;
    use lisiere_rules::map::parse_position;

    use super::*;
    use crate::layout::{RADIUS, hex_at};
    use crate::{ground, landscape};

    fn data() -> GameData {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data folder")
    }

    #[test]
    fn nothing_stands_where_the_units_do() {
        let data = data();
        for map in data.maps.values().filter(|map| map.world.is_some()) {
            for (hex, key) in map.hexes() {
                let terrain = &data.terrains[key];
                let things = things(hex, map, &data.terrains);
                for thing in things.iter().filter(|_| terrain.closed.is_none()) {
                    assert!(hex_at(thing.at).distance(hex) <= 1, "{key}");
                    assert!(
                        matches!(thing.kind, Kind::Leaf | Kind::Dome)
                            || thing.at.distance(centre(hex)) > 14.0,
                        "{key}: {thing:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_wall_joins_its_neighbours() {
        let data = data();
        let file = "name.fr = \"\"\nworld = \"ship\"\ngrid = '''\n.X.\n.P.\n.X.\n'''\n";
        let map = data.read_map(file).expect("a map");
        let middle = parse_position("B2").expect("B2");
        let door = things(middle, &map, &data.terrains);
        let count = |kind| door.iter().filter(|thing| thing.kind == kind).count();
        assert_eq!(
            (count(Kind::Leaf), count(Kind::Wall), count(Kind::Post)),
            (1, 2, 2)
        );
        // Across the way, seen from above: the wall, then the door between its posts.
        let above = |away: f32| {
            let point = centre(middle) + Vec2::Y * away;
            let seen = door
                .iter()
                .filter_map(|thing| thing.seen_from_above(point, map.world, Vec3::ONE));
            seen.map(|(tall, _)| tall).fold(0.0, f32::max)
        };
        assert!(above(38.0) > 10.0 && above(0.0) < 5.0);
    }

    struct Scene {
        size: (usize, usize),
        colors: Vec<Vec3>,
        depth: Vec<f32>,
    }

    impl Scene {
        /// Draws a mesh seen from the south and from above.
        fn draw(&mut self, mesh: &Mesh, from: Vec3, zoom: f32, painted: impl Fn(Vec2) -> Option<Vec3>) {
            let of = |attribute| {
                let values = mesh.attribute(attribute).and_then(|own| own.as_float3());
                values.expect("points and normals")
            };
            let (points, normals) = (of(Mesh::ATTRIBUTE_POSITION), of(Mesh::ATTRIBUTE_NORMAL));
            let colors = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(VertexAttributeValues::Float32x4(colors)) => Some(colors),
                _ => None,
            };
            let toward = Vec3::new(0.0, -0.62, 0.78).normalize();
            let up = toward.cross(Vec3::X);
            let place = |point: Vec3| {
                let point = point - from;
                Vec3::new(zoom * point.x, -zoom * point.dot(up), point.dot(toward))
            };
            let corners: Vec<usize> = mesh.indices().expect("corners").iter().collect();
            for corners in corners.as_chunks::<3>().0 {
                let world = corners.map(|corner| Vec3::from(points[corner]));
                let [a, b, c] = world.map(place);
                let area = (b - a).truncate().perp_dot((c - a).truncate());
                let (low, high) = (a.min(b).min(c), a.max(b).max(c));
                if area.abs() < 1e-6 || high.x < 0.0 || high.y < 0.0 {
                    continue;
                }
                for y in low.y.max(0.0) as usize..=(high.y as usize).min(self.size.1 - 1) {
                    for x in low.x.max(0.0) as usize..=(high.x as usize).min(self.size.0 - 1) {
                        let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                        let one = (b.truncate() - at).perp_dot(c.truncate() - at) / area;
                        let two = (c.truncate() - at).perp_dot(a.truncate() - at) / area;
                        let share = Vec3::new(one, two, 1.0 - one - two);
                        let mix = |of: [Vec3; 3]| of[0] * share.x + of[1] * share.y + of[2] * share.z;
                        let depth = share.dot(Vec3::new(a.z, b.z, c.z));
                        let rank = y * self.size.0 + x;
                        if share.min_element() < 0.0 || depth <= self.depth[rank] {
                            continue;
                        }
                        let normal =
                            mix(corners.map(|corner| Vec3::from(normals[corner]))).normalize_or(Vec3::Z);
                        let color = if let Some(colors) = colors {
                            let own = mix(corners.map(|corner| Vec3::from_slice(&colors[corner][..3])));
                            own * (0.3 + 0.95 * normal.dot(SUN).max(0.0))
                        } else {
                            let Some(color) = painted(mix(world).truncate()) else {
                                continue;
                            };
                            color.powf(2.2) * (0.3 + 1.06 * normal.dot(SUN).max(0.0))
                        };
                        (self.depth[rank], self.colors[rank]) = (depth, color);
                    }
                }
            }
        }
    }

    fn save(file: &Path, (wide, tall): (usize, usize), bytes: Vec<u8>) {
        let size = Extent3d {
            width: wide as u32,
            height: tall as u32,
            depth_or_array_layers: 1,
        };
        let (kind, format) = (TextureDimension::D2, TextureFormat::Rgba8UnormSrgb);
        let picture = Image::new(size, kind, bytes, format, RenderAssetUsages::default());
        let picture = picture.try_into_dynamic().expect("a picture");
        picture.save(file).expect("a folder to write in");
    }

    /// Pictures of the maps without opening the game, flat and in relief, for those of other worlds:
    /// `LISIERE_MAPS=<folder> cargo test -p lisiere -- --ignored every_world`. With `LISIERE_MAP=<key>`,
    /// one map only.
    #[test]
    #[ignore = "writes pictures, to work on the worlds"]
    fn every_world_can_be_seen() {
        let folder = PathBuf::from(std::env::var_os("LISIERE_MAPS").expect("LISIERE_MAPS"));
        let only = std::env::var("LISIERE_MAP").ok();
        let data = data();
        let wanted = data.maps.iter().filter(|(key, map)| match &only {
            Some(only) => only == *key,
            None => map.world.is_some(),
        });
        for (key, map) in wanted {
            let flat = ground::sketch(map, &data.terrains);
            let (wide, tall) = (flat.width as usize, flat.height as usize);
            save(
                &folder.join(format!("{key}.png")),
                (wide, tall),
                flat.pixels.clone(),
            );
            let painted = |point: Vec2| {
                let share = (point - flat.place.min) / flat.place.size();
                let (x, y) = (share.x * wide as f32, (1.0 - share.y) * tall as f32);
                if x < 0.0 || y < 0.0 || x >= wide as f32 || y >= tall as f32 {
                    return None;
                }
                let first = 4 * (y as usize * wide + x as usize);
                let pixel = &flat.pixels[first..first + 4];
                (pixel[3] > 0).then(|| Vec3::new(pixel[0].into(), pixel[1].into(), pixel[2].into()) / 255.0)
            };
            let sky = sky(map.world).to_linear();
            let zoom = 1500.0 / flat.place.width();
            let size = (1500, (zoom * (0.8 * flat.place.height() + 2.0 * RADIUS)) as usize);
            let mut scene = Scene {
                size,
                colors: vec![Vec3::new(sky.red, sky.green, sky.blue); size.0 * size.1],
                depth: vec![f32::MIN; size.0 * size.1],
            };
            let from = Vec3::new(flat.place.min.x, flat.place.max.y + 0.8 * RADIUS, 0.0);
            scene.draw(&landscape::ground(map, flat.place, 0.0), from, zoom, painted);
            let stones = landscape::stones(map, &data.terrains);
            if !stones.is_empty() {
                scene.draw(&stones.mesh(), from, zoom, |_| None);
            }
            let bytes = scene.colors.iter().flat_map(|color| {
                let color = Color::linear_rgb(color.x, color.y, color.z);
                color.to_srgba().to_u8_array()
            });
            save(&folder.join(format!("{key}-relief.png")), size, bytes.collect());
            println!("{key}");
        }
    }
}
