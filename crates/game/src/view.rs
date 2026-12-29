//! The camera and the mouse: zoom, movement, hexagon under the cursor.

use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use lisiere_rules::hex::Hex;

use crate::Game;
use crate::layout::{INNER_RADIUS, RADIUS, centre, hex_at, outline};
use crate::panel;

/// What the player points at.
#[derive(Debug, Default, Resource)]
pub struct Pointed {
    /// Under the cursor.
    pub hovered: Option<Hex>,
    /// Clicked.
    pub chosen: Option<Hex>,
    /// Set to ignore the real cursor, when capturing an image.
    pub frozen: bool,
}

/// The rectangle that holds the centres of all the hexagons.
fn map_bounds(game: &Game) -> Rect {
    game.map()
        .hexes()
        .fold(Rect::EMPTY, |bounds, (hex, _)| bounds.union_point(centre(hex)))
}

/// Shows the whole map beside the panel, when the window changes size or on request.
pub fn fit(
    game: Res<Game>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
    mut last: Local<Vec2>,
) {
    let size = window.size();
    if (size == *last && !keys.just_pressed(KeyCode::Space)) || size.min_element() <= 0.0 {
        return;
    }
    *last = size;
    let bounds = map_bounds(&game);
    let map = bounds.size() + 2.0 * Vec2::new(RADIUS + 16.0, INNER_RADIUS + 16.0);
    let room = Vec2::new((size.x - panel::WIDTH).max(100.0), size.y);
    let scale = (map / room).max_element();
    let (mut place, mut projection) = camera.into_inner();
    if let Projection::Orthographic(projection) = &mut *projection {
        projection.scale = scale;
    }
    let middle = bounds.center() + Vec2::X * panel::WIDTH / 2.0 * scale;
    place.translation = middle.extend(place.translation.z);
}

/// The camera after zooming `times` closer to a point, given from the middle of the window.
/// That point of the map stays under the cursor.
fn zoomed(place: Vec2, scale: f32, from_middle: Vec2, times: f32) -> (Vec2, f32) {
    let closer = (scale / times).clamp(0.3, 4.0);
    (place + from_middle * (scale - closer), closer)
}

/// Two fingers, right button or arrows to move; pinch or wheel to zoom towards the cursor.
///
/// Touchpads scroll by pixels and mouse wheels by lines: this tells them apart.
/// Pinching only reaches the program on macOS, so Ctrl makes two fingers zoom elsewhere.
pub fn navigate(
    game: Res<Game>,
    window: Single<&Window>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    (motion, scroll, time): (
        Res<AccumulatedMouseMotion>,
        Res<AccumulatedMouseScroll>,
        Res<Time>,
    ),
    mut pinches: MessageReader<PinchGesture>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (mut place, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else {
        return;
    };
    let cursor = window
        .cursor_position()
        .filter(|cursor| over_map(&window, *cursor));
    let mut times: f32 = pinches
        .read()
        .map(|pinch| 1.0 + pinch.0.clamp(-0.5, 1.0))
        .product();
    // How far the map slides under the window, in pixels, `y` down.
    let mut slide = Vec2::ZERO;
    if cursor.is_some() {
        // Scrolling comes in physical pixels.
        let fingers = scroll.delta / window.scale_factor();
        match scroll.unit {
            MouseScrollUnit::Line => times *= 1.1_f32.powf(scroll.delta.y),
            MouseScrollUnit::Pixel if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) => {
                times *= 1.005_f32.powf(fingers.y);
            }
            MouseScrollUnit::Pixel => slide += fingers,
        }
    }
    if buttons.pressed(MouseButton::Right) {
        slide += motion.delta;
    }
    for (key, direction) in [
        (KeyCode::ArrowLeft, Vec2::X),
        (KeyCode::ArrowRight, Vec2::NEG_X),
        (KeyCode::ArrowUp, Vec2::Y),
        (KeyCode::ArrowDown, Vec2::NEG_Y),
    ] {
        if keys.pressed(key) {
            slide += direction * 600.0 * time.delta_secs();
        }
    }
    if slide == Vec2::ZERO && (times - 1.0).abs() < f32::EPSILON {
        return;
    }
    let from_middle = cursor.map_or(Vec2::ZERO, |cursor| {
        (cursor - window.size() / 2.0) * Vec2::new(1.0, -1.0)
    });
    let (at, scale) = zoomed(place.translation.truncate(), projection.scale, from_middle, times);
    let at = at + slide * Vec2::new(-1.0, 1.0) * scale;
    // The middle of the space beside the panel never leaves the map.
    let beside = Vec2::X * panel::WIDTH / 2.0 * scale;
    let bounds = map_bounds(&game);
    let at = (at - beside).clamp(bounds.min, bounds.max) + beside;
    place.translation = at.extend(place.translation.z);
    projection.scale = scale;
}

fn over_map(window: &Window, cursor: Vec2) -> bool {
    cursor.x < window.width() - panel::WIDTH
}

/// Follows the cursor and the clicks.
pub fn point(
    game: Res<Game>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut pointed: ResMut<Pointed>,
) {
    if pointed.frozen {
        return;
    }
    let (camera, place) = *camera;
    let hovered = window
        .cursor_position()
        .filter(|cursor| over_map(&window, *cursor))
        .and_then(|cursor| camera.viewport_to_world_2d(place, cursor).ok())
        .map(hex_at)
        .filter(|hex| game.map().terrain(*hex).is_some());
    if pointed.hovered != hovered {
        pointed.hovered = hovered;
    }
    if let Some(cursor) = window.cursor_position()
        && buttons.just_pressed(MouseButton::Left)
        && over_map(&window, cursor)
    {
        pointed.chosen = hovered;
    }
}

/// Outlines the hexagons pointed at.
pub fn highlight(pointed: Res<Pointed>, mut gizmos: Gizmos) {
    if let Some(hex) = pointed.hovered {
        gizmos.linestrip_2d(outline(hex), Color::WHITE);
    }
    if let Some(hex) = pointed.chosen {
        gizmos.linestrip_2d(outline(hex), Color::srgb_u8(0xa8, 0x32, 0x2a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_the_point_under_the_cursor() {
        let (place, scale, cursor) = (Vec2::new(30.0, -20.0), 1.0, Vec2::new(200.0, 100.0));
        for times in [0.5, 1.0, 1.7] {
            let (after, closer) = zoomed(place, scale, cursor, times);
            assert!((closer - scale / times).abs() < 1e-5);
            assert!((after + cursor * closer).distance(place + cursor * scale) < 1e-3);
        }
        assert!((zoomed(place, scale, cursor, 1000.0).1 - 0.3).abs() < 1e-5);
    }
}
