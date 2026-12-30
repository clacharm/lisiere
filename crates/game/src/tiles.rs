//! The fine picture of very large maps, square by square: a single one would not fit in the memory of
//! the graphics card. Only what is on the screen is painted, over the coarse picture of the whole map.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

use bevy::prelude::*;

use crate::board::{self, Printed};
use crate::{Fonts, Game, ground};

/// Side of a square, on the board.
const SIDE: f32 = 800.0;
/// Units of the board per pixel beyond which the picture of the whole map is good enough.
const FAR: f32 = 1.7;
/// Squares kept, to come back to them at once.
const KEPT: usize = 24;

/// A square of the fine picture, by its column and its row.
#[derive(Debug, Component)]
pub struct Tile(IVec2);

/// The square being painted, and for which map.
#[derive(Debug)]
pub struct Work {
    map: (u32, u32),
    tile: IVec2,
    done: Mutex<Receiver<ground::Picture>>,
}

/// The squares that a rectangle of the board touches.
fn touched(place: Rect) -> impl Iterator<Item = IVec2> {
    let (from, to) = (
        (place.min / SIDE).floor().as_ivec2(),
        (place.max / SIDE).ceil().as_ivec2(),
    );
    (from.y..to.y).flat_map(move |row| (from.x..to.x).map(move |column| IVec2::new(column, row)))
}

fn place(tile: IVec2) -> Rect {
    let corner = tile.as_vec2() * SIDE;
    Rect::from_corners(corner, corner + SIDE)
}

/// Paints the squares under the eyes of the player, the closest to the middle first, one at a time.
pub fn lay(
    mut commands: Commands,
    (game, fonts): (Res<Game>, Res<Fonts>),
    mut images: ResMut<Assets<Image>>,
    window: Single<&Window>,
    camera: Single<(&Transform, &Projection), With<Camera2d>>,
    tiles: Query<(Entity, &Tile)>,
    mut work: Local<Option<Work>>,
) {
    let now = (game.number, game.redrawn);
    if work.as_ref().is_some_and(|work| work.map != now) {
        *work = None;
    }
    let picture = work.as_ref().and_then(|work| {
        work.done
            .lock()
            .ok()?
            .try_recv()
            .ok()
            .map(|picture| (work.tile, picture))
    });
    if let Some((tile, picture)) = picture {
        *work = None;
        commands
            .spawn((
                Sprite {
                    image: images.add(board::image(picture.width, picture.height, picture.pixels)),
                    custom_size: Some(picture.place.size()),
                    ..default()
                },
                Transform::from_translation(picture.place.center().extend(0.05)),
                Printed,
                Tile(tile),
            ))
            .with_children(|square| {
                let here = |at: &Vec2| (*at / SIDE).floor().as_ivec2() == tile;
                board::write_names(square, &game, &fonts, picture.place.center(), here);
            });
        return;
    }
    let (at, Projection::Orthographic(projection)) = *camera else {
        return;
    };
    if work.is_some() || projection.scale > FAR || !ground::is_large(game.map()) {
        return;
    }
    let middle = at.translation.truncate();
    let seen = Rect::from_center_size(middle, window.size() * projection.scale);
    let seen = seen.intersect(ground::whole(game.map()));
    if seen.is_empty() {
        return;
    }
    let far = |tile: IVec2| place(tile).center().distance(middle);
    let there: BTreeSet<[i32; 2]> = tiles.iter().map(|(_, tile)| tile.0.to_array()).collect();
    let missing = touched(seen).filter(|tile| !there.contains(&tile.to_array()));
    let Some(tile) = missing.min_by(|one, other| far(*one).total_cmp(&far(*other))) else {
        return;
    };
    if there.len() >= KEPT {
        let farthest = tiles
            .iter()
            .max_by(|(_, one), (_, other)| far(one.0).total_cmp(&far(other.0)));
        if let Some((entity, _)) = farthest {
            commands.entity(entity).despawn();
        }
    }
    let (send, done) = channel();
    let (map, terrains) = (game.map().clone(), game.data.terrains.clone());
    std::thread::spawn(move || {
        // Nobody waits for it any more when the map has gone.
        let _ = send.send(ground::paint_square(&map, &terrains, place(tile)));
    });
    *work = Some(Work {
        map: now,
        tile,
        done: Mutex::new(done),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::RADIUS;

    #[test]
    fn squares_cover_the_screen_once() {
        let screen = Rect::new(-100.0, 50.0, 1700.0, 900.0);
        let squares: Vec<IVec2> = touched(screen).collect();
        assert_eq!(squares.len(), 4 * 2, "{squares:?}");
        let covered = squares
            .iter()
            .fold(Rect::EMPTY, |all, tile| all.union(place(*tile)));
        assert!(covered.contains(screen.min) && covered.contains(screen.max));
        assert!(
            place(IVec2::ZERO).size().min_element() > 8.0 * RADIUS,
            "several hexagons each"
        );
        let screens = Vec2::new(2560.0, 1440.0) * FAR / SIDE + 1.0;
        assert!((screens.x.ceil() * screens.y.ceil()) as usize <= 2 * KEPT);
    }
}
