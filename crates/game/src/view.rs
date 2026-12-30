//! The camera and the mouse: zoom, movement, hexagon under the cursor.

use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use lisiere_rules::battle::{BattleUnit, State};
use lisiere_rules::hex::Hex;

use crate::landscape::{self, height};
use crate::layout::{INNER_RADIUS, RADIUS, centre, hex_at, outline};
use crate::relief::{Around, Eye, Relief};
use crate::ui::Opened;
use crate::{Game, bar, ground, panel, play, troops};

/// Units of the board per pixel at which counters are easy to read.
const CLOSE: f32 = 1.1;
/// What to show around what the camera goes to see, on the board.
const AROUND: f32 = 3.0 * RADIUS;
/// How long the last attack stays on the screen before the player gets its view back, in seconds.
const LINGER: f32 = 1.6;
/// The farthest view, except on maps that need more, in units of the board per pixel.
const FAR: f32 = 4.0;

/// What the player points at.
#[derive(Debug, Default, Resource)]
pub struct Pointed {
    /// Under the cursor.
    pub hovered: Option<Hex>,
    /// Clicked.
    pub chosen: Option<Hex>,
    /// Where the camera is going.
    pub focus: Option<Goal>,
    /// The view that the player had before the camera went to see the enemy attack.
    pub followed: Option<Goal>,
    /// Set to ignore the real cursor, when capturing an image.
    pub frozen: bool,
}

/// What the camera goes to see.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Goal {
    /// Two hexagons and what is between them, large enough to read the counters.
    Between(Hex, Hex),
    /// A place in the middle of the window, at a scale.
    View(Vec2, f32),
}

impl Goal {
    /// One hexagon.
    pub const fn at(hex: Hex) -> Self {
        Self::Between(hex, hex)
    }

    /// The place in the middle of the free space, and the scale, when `room` is that space in pixels.
    /// The camera never goes farther than it must.
    fn view(self, room: Vec2, scale: f32) -> Option<(Vec2, f32)> {
        let Self::Between(one, other) = self else {
            return None;
        };
        let (one, other) = (centre(one), centre(other));
        let needed = ((one - other).abs() + 2.0 * AROUND) / room;
        Some((one.midpoint(other), needed.max_element().max(scale.min(CLOSE))))
    }
}

/// The rectangle that holds the centres of all the hexagons.
fn map_bounds(game: &Game) -> Rect {
    game.map()
        .hexes()
        .fold(Rect::EMPTY, |bounds, (hex, _)| bounds.union_point(centre(hex)))
}

/// The rectangle that holds the units of the player, with some country around.
fn troops_bounds(game: &Game) -> Option<Rect> {
    let own = |unit: &&BattleUnit| unit.side == game.viewer && unit.state != State::Lost;
    let units = game.battle.units.iter().filter(own).map(|unit| centre(unit.hex));
    let bounds = units.fold(Rect::EMPTY, |bounds, at| bounds.union_point(at));
    (game.editing.is_none() && bounds.min.x <= bounds.max.x).then(|| bounds.inflate(4.0 * RADIUS))
}

/// Room taken by the bar and the panels: left, right and top.
fn taken(opened: &Opened) -> (f32, f32, f32) {
    let left = if opened.troops { troops::WIDTH } else { 0.0 };
    (left, panel::WIDTH, bar::HEIGHT)
}

/// From the middle of the free space to the middle of the window, in pixels, `y` up.
pub fn beside(opened: &Opened) -> Vec2 {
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
    let asked = keys.just_pressed(KeyCode::Space);
    if (now == *last && !asked) || size.min_element() <= 0.0 {
        return;
    }
    *last = now;
    let all = map_bounds(&game);
    // Counters would be too small to read on the largest maps: the troops come first.
    let bounds = if asked || !ground::is_large(game.map()) {
        all
    } else {
        troops_bounds(&game).unwrap_or(all)
    };
    let scale = whole(bounds, size, &opened);
    let (mut place, mut projection) = camera.into_inner();
    if let Projection::Orthographic(projection) = &mut *projection {
        projection.scale = scale;
    }
    let middle = bounds.center() + beside(&opened) * scale;
    place.translation = middle.extend(place.translation.z);
}

/// The scale that shows the whole map.
fn whole(bounds: Rect, window: Vec2, opened: &Opened) -> f32 {
    let map = bounds.size() + 2.0 * Vec2::new(RADIUS + 16.0, INNER_RADIUS + 16.0);
    (map / room(window, opened)).max_element()
}

/// The free space beside the panels, in pixels.
fn room(window: Vec2, opened: &Opened) -> Vec2 {
    let (left, right, top) = taken(opened);
    (window - Vec2::new(left + right, top)).max(Vec2::splat(100.0))
}

/// The camera after zooming `times` closer to a point, given from the middle of the window.
/// That point of the map stays under the cursor.
fn zoomed(place: Vec2, scale: f32, from_middle: Vec2, times: f32, far: f32) -> (Vec2, f32) {
    let closer = (scale / times).clamp(0.3, far);
    (place + from_middle * (scale - closer), closer)
}

/// Two fingers, right button or arrows to move; pinch or wheel to zoom towards the cursor.
///
/// Touchpads scroll by pixels and mouse wheels by lines: this tells them apart.
/// Pinching only reaches the program on macOS, so Ctrl makes two fingers zoom elsewhere.
pub fn navigate(
    (game, opened, relief): (Res<Game>, Res<Opened>, Res<Relief>),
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
    let deep = relief.on(&game);
    // Alt turns the view around instead.
    if deep && keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        return;
    }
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
    if pointed.focus.is_some() || pointed.followed.is_some() {
        (pointed.focus, pointed.followed) = (None, None);
    }
    let from_middle = cursor.map_or(Vec2::ZERO, |cursor| {
        (cursor - window.size() / 2.0) * Vec2::new(1.0, -1.0)
    });
    // Seen from the side, what is on the screen lies elsewhere on the board.
    let from_middle = if deep {
        relief.on_board(from_middle + beside(&opened)) - beside(&opened)
    } else {
        from_middle
    };
    let slide = slide * Vec2::new(-1.0, 1.0);
    let slide = if deep { relief.on_board(slide) } else { slide };
    let bounds = map_bounds(&game);
    let far = whole(bounds, window.size(), &opened).max(FAR);
    let (at, scale) = zoomed(
        place.translation.truncate(),
        projection.scale,
        from_middle,
        times,
        far,
    );
    let at = at + slide * scale;
    // The middle of the space beside the panel never leaves the map.
    let beside = beside(&opened) * scale;
    let at = (at - beside).clamp(bounds.min, bounds.max) + beside;
    place.translation = at.extend(place.translation.z);
    projection.scale = scale;
}

/// Whether the cursor is on the map, and not on what covers it.
pub fn over_map(window: &Window, opened: &Opened, cursor: Vec2) -> bool {
    let (left, right, top) = taken(opened);
    opened.page.is_none() && cursor.x >= left && cursor.x < window.width() - right && cursor.y >= top
}

/// Follows the cursor and the clicks.
pub fn point(
    (game, opened, relief): (Res<Game>, Res<Opened>, Res<Relief>),
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    eye: Single<(&Camera, &GlobalTransform), With<Eye>>,
    buttons: Res<ButtonInput<MouseButton>>,
    held: Query<&Hovered, With<Around>>,
    mut pointed: ResMut<Pointed>,
) {
    // A click on a button of the view is not for the map.
    if pointed.frozen || held.iter().any(Hovered::get) {
        return;
    }
    let (camera, place) = *camera;
    let hovered = window
        .cursor_position()
        .filter(|cursor| over_map(&window, &opened, *cursor))
        .and_then(|cursor| {
            if relief.on(&game) {
                let line = eye.0.viewport_to_world(eye.1, cursor).ok()?;
                landscape::hit(game.map(), line.origin, *line.direction)
            } else {
                camera.viewport_to_world_2d(place, cursor).ok()
            }
        })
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

/// Brings the camera where it must go.
pub fn focus(
    mut pointed: ResMut<Pointed>,
    opened: Res<Opened>,
    window: Single<&Window>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let Some(goal) = pointed.focus else {
        return;
    };
    let (mut place, mut projection) = camera.into_inner();
    let Projection::Orthographic(projection) = &mut *projection else {
        return;
    };
    let share = 1.0 - (-8.0 * time.delta_secs()).exp();
    let scale = projection.scale;
    let (middle, close) = match goal {
        Goal::View(middle, scale) => (middle, scale),
        Goal::Between(..) => {
            let room = room(window.size(), &opened);
            // Settled once and for all: the scale changes on the way.
            let Some((middle, scale)) = goal.view(room, scale) else {
                return;
            };
            pointed.focus = Some(Goal::View(middle, scale));
            (middle, scale)
        }
    };
    projection.scale += (close - scale) * share;
    let to = middle + beside(&opened) * projection.scale;
    let at = place.translation.truncate();
    let next = at + (to - at) * share;
    place.translation = next.extend(place.translation.z);
    if next.distance(to) < 2.0 * close && (projection.scale - close).abs() < 0.01 * close {
        pointed.focus = None;
    }
}

/// Sends the camera to an attack of the enemy, and remembers the view of the player.
pub fn follow(pointed: &mut Pointed, goal: Goal, opened: &Opened, camera: (&Transform, &Projection)) {
    let (place, Projection::Orthographic(projection)) = camera else {
        return;
    };
    let middle = place.translation.truncate() - beside(opened) * projection.scale;
    let before = Goal::View(middle, projection.scale);
    pointed.followed.get_or_insert(before);
    pointed.focus = Some(goal);
}

/// Gives the player its view back, when its turn to act comes.
pub fn come_back(game: Res<Game>, mut pointed: ResMut<Pointed>, time: Res<Time>, mut waited: Local<f32>) {
    if pointed.followed.is_none() || !play::player_acts(&game) || pointed.focus.is_some() {
        *waited = 0.0;
        return;
    }
    *waited += time.delta_secs();
    if *waited >= LINGER {
        pointed.focus = pointed.followed.take();
    }
}

/// Outlines the hexagons pointed at.
pub fn highlight(game: Res<Game>, pointed: Res<Pointed>, mut gizmos: Gizmos) {
    // A little above the ground, for the view in relief.
    let around = |hex| outline(hex).map(|at| at.extend(height(game.map(), at) + 3.0));
    if let Some(hex) = pointed.hovered {
        gizmos.linestrip(around(hex), Color::WHITE);
    }
    if let Some(hex) = pointed.chosen {
        gizmos.linestrip(around(hex), Color::srgb_u8(0xff, 0xd8, 0x3d));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zooming_keeps_the_point_under_the_cursor() {
        let (place, scale, cursor) = (Vec2::new(30.0, -20.0), 1.0, Vec2::new(200.0, 100.0));
        for times in [0.5, 1.0, 1.7] {
            let (after, closer) = zoomed(place, scale, cursor, times, FAR);
            assert!((closer - scale / times).abs() < 1e-5);
            assert!((after + cursor * closer).distance(place + cursor * scale) < 1e-3);
        }
        assert!((zoomed(place, scale, cursor, 1000.0, FAR).1 - 0.3).abs() < 1e-5);
    }

    #[test]
    fn the_troops_come_first() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = lisiere_rules::data::GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = lisiere_rules::battle::Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data, scenario, battle);
        let bounds = troops_bounds(&game).expect("some troops");
        let own = |unit: &&BattleUnit| unit.side == game.viewer;
        let mut units = game.battle.units.iter().filter(own);
        assert!(units.all(|unit| bounds.contains(centre(unit.hex))));
        for unit in &mut game.battle.units {
            unit.state = State::Lost;
        }
        assert!(troops_bounds(&game).is_none());
    }

    #[test]
    fn an_attack_fills_the_middle_of_the_screen() {
        let room = Vec2::new(1000.0, 700.0);
        let (one, other) = (Hex::new(2, 3), Hex::new(4, 3));
        let (middle, scale) = Goal::Between(one, other).view(room, 6.0).expect("a view");
        assert_eq!(middle, centre(one).midpoint(centre(other)));
        assert!((scale - CLOSE).abs() < 1e-5, "close enough to read");
        let (_, near) = Goal::at(one).view(room, 0.6).expect("a view");
        assert!((near - 0.6).abs() < 1e-5, "never farther than it must");
        let (middle, scale) = Goal::Between(one, Hex::new(30, 3))
            .view(room, 1.0)
            .expect("a view");
        let far = (centre(one) - middle).abs() / scale;
        assert!(
            far.x < room.x / 2.0 && far.y < room.y / 2.0,
            "a long shot stays whole"
        );
    }
}
