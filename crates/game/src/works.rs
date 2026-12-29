//! Draws the wire and the mines that the player knows about.

use bevy::prelude::*;
use lisiere_rules::data::Obstacle;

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
pub struct Barrier;

/// The picture of each obstacle, painted once.
#[derive(Debug, Default)]
pub struct Pictures(Option<[Handle<Image>; 2]>);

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
    let [wire, mines] = pictures.0.get_or_insert_with(|| {
        [Obstacle::Wire, Obstacle::Mines].map(|kind| {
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
        };
        commands.spawn((
            Sprite {
                image,
                custom_size: Some(Vec2::splat(SIDE)),
                ..default()
            },
            Transform::from_translation(centre(work.hex).extend(z)),
            Barrier,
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
        for paint in [wire, mines] {
            assert!(paint(Vec2::ZERO).1 < 0.01, "clear in the middle");
            let row = |y: f32| (-300..300).map(move |x: i16| Vec2::new(f32::from(x) / 10.0, y));
            let drawn = (-39..39).flat_map(|y: i16| row(f32::from(y)));
            assert!(drawn.map(|point| paint(point).1).any(|opacity| opacity > 0.9));
        }
        let (side, pixels) = picture(Obstacle::Wire);
        assert_eq!(pixels.len(), (side * side * 4) as usize);
    }
}
