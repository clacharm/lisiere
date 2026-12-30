//! Draws the wire and the mines that the player knows about.

use bevy::prelude::*;
use lisiere_rules::data::Obstacle;
use lisiere_rules::hex::Hex;

use crate::layout::centre;
use crate::noise::{fade, to_segment};
use crate::{Game, board};

/// Pixels per unit of the board.
const DETAIL: f32 = 3.0;
/// Side of the picture, in units of the board.
const SIDE: f32 = 80.0;
/// Between two posts, and half the height of a cross.
const STEP: f32 = 13.0;
const TALL: f32 = 4.5;

const IRON: Vec3 = Vec3::new(0.86, 0.85, 0.8);
/// Around the iron: it must show on wheat as well as on trees.
const EDGE: Vec3 = Vec3::new(0.12, 0.11, 0.1);
const RED: Vec3 = Vec3::new(0.72, 0.13, 0.1);

/// An obstacle on the board.
#[derive(Debug, Component)]
pub struct Barrier {
    pub kind: Obstacle,
    pub hex: Hex,
}

/// The picture of each obstacle, painted once.
#[derive(Debug, Default)]
pub struct Pictures(Option<[Handle<Image>; 5]>);

/// Puts the known obstacles on the board, and takes away those that are gone.
pub fn show(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    game: Res<Game>,
    mut pictures: Local<Pictures>,
    shown: Query<Entity, With<Barrier>>,
) {
    for entity in &shown {
        commands.entity(entity).despawn();
    }
    let [wire, mines, shelter, tunnel, snare] = pictures.0.get_or_insert_with(|| {
        [
            Obstacle::Wire,
            Obstacle::Mines,
            Obstacle::Shelter,
            Obstacle::Tunnel,
            Obstacle::Trap,
        ]
        .map(|kind| {
            let (side, pixels) = picture(kind);
            images.add(board::image(side, side, pixels))
        })
    });
    for work in &game.battle.works {
        if !game.battle.knows(game.viewer, work) {
            continue;
        }
        let (image, z) = match work.kind {
            Obstacle::Wire => (wire.clone(), 3.0),
            Obstacle::Mines => (mines.clone(), 3.1),
            Obstacle::Shelter => (shelter.clone(), 2.9),
            Obstacle::Tunnel => (tunnel.clone(), 3.2),
            Obstacle::Trap => (snare.clone(), 3.15),
        };
        commands.spawn((
            Sprite {
                image,
                custom_size: Some(Vec2::splat(SIDE)),
                ..default()
            },
            Transform::from_translation(centre(work.hex).extend(z)),
            Barrier {
                kind: work.kind,
                hex: work.hex,
            },
        ));
    }
}

/// Its side in pixels, then red, green, blue and opacity.
fn picture(kind: Obstacle) -> (u32, Vec<u8>) {
    let side = (SIDE * DETAIL) as u32;
    let mut pixels = Vec::new();
    for row in 0..side {
        for column in 0..side {
            let point = Vec2::new(column as f32 + 0.5, side as f32 - row as f32 - 0.5) / DETAIL - SIDE / 2.0;
            let (shade, opacity) = match kind {
                Obstacle::Wire => wire(point),
                Obstacle::Mines => mines(point),
                Obstacle::Shelter => shelter(point),
                Obstacle::Tunnel => tunnel(point),
                Obstacle::Trap => snare(point),
            };
            pixels.extend((shade * 255.0).to_array().map(|part| part as u8));
            pixels.push((opacity * 255.0) as u8);
        }
    }
    (side, pixels)
}

/// Rows of crossed posts joined by wire, above and below the counters.
fn wire(point: Vec2) -> (Vec3, f32) {
    let far =
        |point: Vec2| {
            let row =
                |y: f32| {
                    let half = 26.0;
                    let local = Vec2::new(point.x, point.y - y);
                    // The nearest post.
                    let post = ((local.x / STEP).round() * STEP).clamp(-half, half);
                    let post = Vec2::new(local.x - post, local.y);
                    let cross = to_segment(post, Vec2::new(-3.0, -TALL), Vec2::new(3.0, TALL))
                        .min(to_segment(post, Vec2::new(3.0, -TALL), Vec2::new(-3.0, TALL)));
                    let sag = 1.2 * (local.x * std::f32::consts::TAU / STEP).cos();
                    let line = (local.y - sag).abs().max(local.x.abs() - half);
                    (cross - 0.8).min(line - 0.35)
                };
            // Below the name of the hexagon.
            row(20.0).min(row(-31.0))
        };
    let far = far(point);
    (EDGE.lerp(IRON, fade(0.2, -0.2, far)), fade(1.25, 0.75, far))
}

/// Sandbags all around, with a gap below.
fn shelter(point: Vec2) -> (Vec3, f32) {
    let far = point.length();
    let bags = 22.0;
    let turn = point.x.atan2(point.y) / std::f32::consts::TAU;
    let mut best = (Vec3::ZERO, 0.0);
    // Two rows, the second one between the bags of the first.
    for (ring, shift) in [(36.5, 0.0), (32.5, 0.5)] {
        let bag = ((turn * bags + shift).round() - shift) / bags;
        if bag.abs() > 0.43 {
            continue;
        }
        let middle = Vec2::from_angle(std::f32::consts::FRAC_PI_2 - bag * std::f32::consts::TAU) * ring;
        let across = middle.perp().normalize_or_zero() * 2.6;
        let edge = to_segment(point, middle - across, middle + across) - 2.4;
        let light = 0.8 + 0.3 * fade(-2.0, 2.0, (point - middle).dot(Vec2::new(-0.6, 0.8)));
        let shade = Vec3::new(0.76, 0.68, 0.5) * light;
        let solid = fade(0.4, -0.2, edge);
        if solid > best.1 {
            best = (EDGE.lerp(shade, fade(0.1, -0.7, edge)), solid);
        }
    }
    // The earth dug out, under the bags.
    let earth = 0.4 * fade(41.0, 38.0, far) * fade(27.0, 31.0, far);
    if best.1 > earth {
        best
    } else {
        (Vec3::new(0.36, 0.29, 0.2), earth)
    }
}

/// A dark hole in the ground framed with logs, below on the left, with its lid of branches.
fn tunnel(point: Vec2) -> (Vec3, f32) {
    let local = point - Vec2::new(-24.0, -27.0);
    let far = local.abs() - Vec2::new(8.0, 5.5);
    let hole = far.max_element();
    let solid = fade(0.4, -0.2, hole - 2.6);
    let bark = 0.8 + 0.35 * fade(1.6, 0.4, hole.max(0.0)) * (local.x * 1.7).sin().abs();
    let logs = Vec3::new(0.5, 0.37, 0.22) * bark;
    let ladder = to_segment(local, Vec2::new(-2.4, -5.0), Vec2::new(-1.2, 5.0))
        .min(to_segment(local, Vec2::new(2.4, -5.0), Vec2::new(1.2, 5.0)))
        .min(
            ((local.y + 0.6).rem_euclid(3.0) - 1.5)
                .abs()
                .max(local.x.abs() - 2.0),
        );
    let inside = Vec3::splat(0.05).lerp(logs, 0.75 * fade(0.8, 0.3, ladder));
    (logs.lerp(inside, fade(0.2, -0.2, hole)), solid)
}

/// Pits full of stakes, on both sides of the counters.
fn snare(point: Vec2) -> (Vec3, f32) {
    let pits = [Vec2::new(-30.0, 14.0), Vec2::new(29.0, -15.0)];
    let near = pits.into_iter().map(|pit| point - pit);
    let local = near
        .min_by(|a, b| a.length().total_cmp(&b.length()))
        .unwrap_or(point);
    let pit = (local * Vec2::new(1.0, 1.25)).length() - 8.0;
    let stake = (-1..=1)
        .map(|rank| {
            let foot = Vec2::new(4.2 * rank as f32, -4.0);
            to_segment(local, foot, foot + Vec2::new(0.0, 8.0)) - 0.9
        })
        .fold(f32::MAX, f32::min);
    let hole = Vec3::new(0.16, 0.12, 0.08).lerp(Vec3::new(0.45, 0.35, 0.2), fade(-1.6, -0.6, pit));
    let shade = hole.lerp(Vec3::new(0.86, 0.74, 0.5), fade(0.25, -0.25, stake));
    (shade, fade(0.25, -0.25, pit))
}

/// Discs in the ground, and a red sign.
fn mines(point: Vec2) -> (Vec3, f32) {
    let discs = [
        (-24.0, 25.0),
        (0.0, 33.0),
        (22.0, 24.0),
        (-34.0, 0.0),
        (-22.0, -28.0),
        (2.0, -34.0),
    ];
    let disc = discs
        .into_iter()
        .map(|(x, y)| point.distance(Vec2::new(x, y)))
        .fold(f32::MAX, f32::min);
    let solid = fade(0.25, -0.25, disc - 3.6);
    // Lit from above, like the counters.
    let ground = Vec3::new(0.27, 0.25, 0.2) * (1.0 + 0.9 * fade(1.6, 1.0, disc));
    // The sign: a triangle that points down.
    let local = point - Vec2::new(33.0, -10.0);
    let triangle = (0.866 * local.x.abs() - 0.5 * local.y).max(local.y) - 3.6;
    let sign = fade(0.25, -0.25, triangle);
    let inside = fade(-1.2, -1.7, triangle);
    let shade = ground.lerp(RED.lerp(Vec3::splat(0.95), inside), sign);
    (shade.min(Vec3::ONE), solid.max(sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obstacles_leave_the_counters_readable() {
        for paint in [wire, mines, shelter, tunnel] {
            assert!(paint(Vec2::ZERO).1 < 0.01, "clear in the middle");
            let row = |y: f32| (-300..300).map(move |x: i16| Vec2::new(f32::from(x) / 10.0, y));
            let drawn = (-39..39).flat_map(|y: i16| row(f32::from(y)));
            assert!(drawn.map(|point| paint(point).1).any(|opacity| opacity > 0.9));
        }
        let (side, pixels) = picture(Obstacle::Wire);
        assert_eq!(pixels.len(), (side * side * 4) as usize);
    }
}
