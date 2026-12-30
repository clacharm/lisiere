//! The camera and the mouse: zoom, movement, hexagon under the cursor.

use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use lisiere_rules::hex::Hex;

use crate::layout::{INNER_RADIUS, RADIUS, centre, hex_at, outline};
use crate::ui::Opened;
use crate::{Game, bar, panel, troops};

/// Units of the board per pixel at which counters are easy to read.
const CLOSE: f32 = 1.1;

/// What the player points at.
#[derive(Debug, Default, Resource)]
pub struct Pointed {
    /// Under the cursor.
    pub hovered: Option<Hex>,
    /// Clicked.
    pub chosen: Option<Hex>,
    /// Where the camera is going.
    pub focus: Option<Hex>,
    /// Whether it goes there without coming closer.
    pub wide: bool,
    /// Set to ignore the real cursor, when capturing an image.
    pub frozen: bool,
}

/// The rectangle that holds the centres of all the hexagons.
fn map_bounds(game: &Game) -> Rect {
    game.map()
        .hexes()
        .fold(Rect::EMPTY, |bounds, (hex, _)| bounds.union_point(centre(hex)))
}

/// Room taken by the bar and the panels: left, right and top.
fn taken(opened: &Opened) -> (f32, f32, f32) {
    let left = if opened.troops { troops::WIDTH } else { 0.0 };
    (left, panel::WIDTH, bar::HEIGHT)
}

/// From the middle of the free space to the middle of the window, in pixels, `y` up.
fn beside(opened: &Opened) -> Vec2 {
    let (left, right, top) = taken(opened);
    Vec2::new(right - left, top) / 2.0
}

/// Shows the whole map in the free space, when the window changes size or on request.
pub fn fit(
    game: Res<Game>,
    opened: Res<Opened>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
    mut last: Local<(Vec2, bool, u32)>,
) {
    let size = window.size();
    let now = (size, opened.troops, game.number);
    if (now == *last && !keys.just_pressed(KeyCode::Space)) || size.min_element() <= 0.0 {
        return;
    }
    *last = now;
    let bounds = map_bounds(&game);
    let map = bounds.size() + 2.0 * Vec2::new(RADIUS + 16.0, INNER_RADIUS + 16.0);
    let (left, right, top) = taken(&opened);
    let room = (size - Vec2::new(left + right, top)).max(Vec2::splat(100.0));
    let scale = (map / room).max_element();
    let (mut place, mut projection) = camera.into_inner();
    if let Projection::Orthographic(projection) = &mut *projection {
        projection.scale = scale;
    }
    let middle = bounds.center() + beside(&opened) * scale;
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
    (game, opened): (Res<Game>, Res<Opened>),
    window: Single<&Window>,
    (buttons, keys): (Res<ButtonInput<MouseButton>>, Res<ButtonInput<KeyCode>>),
    (motion, scroll, time): (
        Res<AccumulatedMouseMotion>,
        Res<AccumulatedMouseScroll>,
        Res<Time>,
    ),
    mut pinches: MessageReader<PinchGesture>,
    mut pointed: ResMut<Pointed>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (mut place, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else {
        return;
    };
    let cursor = window
        .cursor_position()
        .filter(|cursor| over_map(&window, &opened, *cursor));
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
    // The hand of the player comes first.
    if pointed.focus.is_some() {
        pointed.focus = None;
    }
    let from_middle = cursor.map_or(Vec2::ZERO, |cursor| {
        (cursor - window.size() / 2.0) * Vec2::new(1.0, -1.0)
    });
    let (at, scale) = zoomed(place.translation.truncate(), projection.scale, from_middle, times);
    let at = at + slide * Vec2::new(-1.0, 1.0) * scale;
    // The middle of the space beside the panel never leaves the map.
    let beside = beside(&opened) * scale;
    let bounds = map_bounds(&game);
    let at = (at - beside).clamp(bounds.min, bounds.max) + beside;
    place.translation = at.extend(place.translation.z);
    projection.scale = scale;
}

/// Whether the cursor is on the map, and not on what covers it.
fn over_map(window: &Window, opened: &Opened, cursor: Vec2) -> bool {
    let (left, right, top) = taken(opened);
    opened.page.is_none() && cursor.x >= left && cursor.x < window.width() - right && cursor.y >= top
}

/// Follows the cursor and the clicks.
pub fn point(
    (game, opened): (Res<Game>, Res<Opened>),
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
        .filter(|cursor| over_map(&window, &opened, *cursor))
        .and_then(|cursor| camera.viewport_to_world_2d(place, cursor).ok())
        .map(hex_at)
        .filter(|hex| game.map().terrain(*hex).is_some());
    if pointed.hovered != hovered {
        pointed.hovered = hovered;
    }
    if let Some(cursor) = window.cursor_position()
        && buttons.just_pressed(MouseButton::Left)
        && over_map(&window, &opened, cursor)
    {
        pointed.chosen = hovered;
    }
}

/// Brings the camera to a hexagon, and close enough to read the counters.
pub fn focus(
    mut pointed: ResMut<Pointed>,
    opened: Res<Opened>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let Some(hex) = pointed.focus else {
        return;
    };
    let (mut place, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else {
        return;
    };
    let share = 1.0 - (-8.0 * time.delta_secs()).exp();
    let scale = projection.scale;
    let close = if pointed.wide { scale } else { scale.min(CLOSE) };
    projection.scale += (close - scale) * share;
    let to = centre(hex) + beside(&opened) * projection.scale;
    let at = place.translation.truncate();
    let next = at + (to - at) * share;
    place.translation = next.extend(place.translation.z);
    if next.distance(to) < 0.5 && projection.scale - close < 0.005 {
        pointed.focus = None;
        pointed.wide = false;
    }
}

/// Outlines the hexagons pointed at.
pub fn highlight(pointed: Res<Pointed>, mut gizmos: Gizmos) {
    if let Some(hex) = pointed.hovered {
        gizmos.linestrip_2d(outline(hex), Color::WHITE);
    }
    if let Some(hex) = pointed.chosen {
        gizmos.linestrip_2d(outline(hex), Color::srgb_u8(0xff, 0xd8, 0x3d));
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
