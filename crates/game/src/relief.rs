//! The battle seen in relief: statues for the counters, trees, houses and hills.
//!
//! The flat board stays the only one that the rules of the window know: it is hidden, and everything
//! here follows it. The world has the same `x` and `y`, and `z` goes up. The flat camera keeps
//! moving as usual, and this one looks at the same place, from the same distance.

#![expect(
    clippy::type_complexity,
    reason = "the queries of Bevy say in their types what they read"
)]

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, GlobalAmbientLight};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use lisiere_rules::battle::Order;
use lisiere_rules::building::Changes;
use lisiere_rules::data::Drawing;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::parse_position;

use crate::board::{self, Patch, Sheet};
use crate::defences;
use crate::figures::statues::{self, BASE, THICK};
use crate::figures::{Look, badge};
use crate::ground::{self, SUN};
use crate::landscape::{self, height};
use crate::layout::{centre, hex_at};
use crate::night::{self, Light};
use crate::play::{Counter, Preview, Ready, Selection, Tracer, Within};
use crate::sky::{Flight, Puff};
use crate::tiles::Tile;
use crate::ui::{Opened, Pen};
use crate::view::{beside, over_map};
use crate::works::Barrier;
use crate::worlds;
use crate::{Fonts, Game, texts, troops};

/// Half of the angle that the camera sees from top to bottom.
const HALF_VIEW: f32 = 0.3;
/// The lowest and the highest places of the camera, in radians above the ground.
const LOW: f32 = 0.45;
const HIGH: f32 = 1.45;
/// Light of the sun and of the sky, by day then at night.
const SUNSHINE: (f32, f32) = (3000.0, 700.0);
const SKYLIGHT: (f32, f32) = (430.0, 260.0);
/// Units of the board per pixel beyond which nothing is written on the units: they are what the
/// player wants to see.
const NEAR: f32 = 0.7;
/// How high a unit stands on what is left of a building.
const FLOOR: f32 = 2.0;
/// And over the bushes of a wood, so that the player sees it between the trees.
const UNDERGROWTH: f32 = 7.0;
/// From the mast to the middle of the cloth of a flag, before it is put upright.
const FLY: Vec3 = Vec3::new(10.0, 0.0, 0.0);
/// How fast they turn, in radians per second.
const SPIN: f32 = 5.0;
/// How fast statues make room for each other, on the board per second.
const SPEED: f32 = 420.0;

/// How the player looks at the battle.
#[derive(Debug, Resource)]
pub struct Relief {
    /// Asked by the player. The editors stay flat.
    pub wanted: bool,
    /// Turned around the board, in radians. At 0, north is up.
    pub turn: f32,
    /// How high the camera is, in radians.
    pub rise: f32,
}

impl Relief {
    pub const fn new(wanted: bool) -> Self {
        Self {
            wanted,
            turn: 0.0,
            rise: 0.8,
        }
    }

    pub const fn on(&self, game: &Game) -> bool {
        self.wanted && game.editing.is_none()
    }

    /// From a length on the screen, `y` up, to the board, at the scale of the middle of the view.
    pub fn on_board(&self, screen: Vec2) -> Vec2 {
        Vec2::from_angle(self.turn).rotate(Vec2::new(screen.x, screen.y / self.rise.sin()))
    }
}

/// Whether the battle is shown in relief.
pub fn shown(relief: Res<Relief>, game: Res<Game>) -> bool {
    relief.on(&game)
}

/// The camera of this view.
#[derive(Debug, Component)]
pub struct Eye;

#[derive(Debug, Component)]
pub struct Sunlight;

pub fn open_eye(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera {
            is_active: false,
            clear_color: ClearColorConfig::Custom(worlds::sky(None)),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 2.0 * HALF_VIEW,
            near: 5.0,
            far: 60_000.0,
            ..default()
        }),
        // The colours of the map, as they were painted.
        Tonemapping::None,
        DebandDither::Disabled,
        Eye,
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: SUNSHINE.0,
            shadow_maps_enabled: true,
            ..default()
        },
        shades(1500.0),
        Transform::default().looking_to(-SUN, Vec3::Z),
        Sunlight,
    ));
}

/// Goes from one view to the other: the key, the settings, or an editor that opens.
pub fn switch(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Game>,
    mut relief: ResMut<Relief>,
    mut flat: Single<(Entity, &mut Camera), (With<Camera2d>, Without<Eye>)>,
    mut eye: Single<(Entity, &mut Camera), With<Eye>>,
    (mut sun, mut sky): (
        Single<&mut DirectionalLight, With<Sunlight>>,
        ResMut<GlobalAmbientLight>,
    ),
) {
    if keys.just_pressed(KeyCode::KeyB) && game.editing.is_none() {
        relief.wanted = !relief.wanted;
    }
    let on = relief.on(&game);
    if eye.1.is_active != on {
        (flat.1.is_active, eye.1.is_active) = (!on, on);
        let (seen, hidden) = if on { (eye.0, flat.0) } else { (flat.0, eye.0) };
        commands.entity(hidden).remove::<IsDefaultUiCamera>();
        commands.entity(seen).insert(IsDefaultUiCamera);
    }
    let back = ClearColorConfig::Custom(worlds::sky(game.map().world));
    let same = matches!((&eye.1.clear_color, &back), (ClearColorConfig::Custom(one), ClearColorConfig::Custom(other)) if one == other);
    if !same {
        eye.1.clear_color = back;
    }
    let night = game.battle.is_dark();
    let of = |pair: (f32, f32)| if night { pair.1 } else { pair.0 };
    if (sun.illuminance - of(SUNSHINE)).abs() > 1.0 || (sky.brightness - of(SKYLIGHT)).abs() > 1.0 {
        sun.illuminance = of(SUNSHINE);
        sun.color = if night {
            Color::srgb(0.62, 0.72, 1.0)
        } else {
            Color::srgb(1.0, 0.97, 0.9)
        };
        sky.brightness = of(SKYLIGHT);
        sky.color = Color::srgb(0.88, 0.94, 1.0);
    }
}

/// What the buttons over the map do while they are held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum Around {
    Left,
    Right,
    Higher,
    Lower,
}

impl Around {
    const fn step(self) -> Vec2 {
        match self {
            Self::Left => Vec2::NEG_X,
            Self::Right => Vec2::X,
            Self::Higher => Vec2::Y,
            Self::Lower => Vec2::NEG_Y,
        }
    }
}

/// The buttons that turn the view, in a corner of the map.
#[derive(Debug, Component)]
pub struct Handles;

pub fn hang(mut commands: Commands, fonts: Res<Fonts>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(14),
                column_gap: px(6),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(-5),
            Handles,
        ))
        .with_children(|line| {
            for (text, way) in [
                (texts::AROUND_LEFT.say(), Around::Left),
                (texts::AROUND_RIGHT.say(), Around::Right),
                (texts::HIGHER.say(), Around::Higher),
                (texts::LOWER.say(), Around::Lower),
            ] {
                line.spawn((Pen(&fonts).choice(text), Hovered::default(), way));
            }
        });
}

/// Shows the buttons in relief only, beside the list of the troops.
pub fn place_handles(
    (game, relief, opened): (Res<Game>, Res<Relief>, Res<Opened>),
    mut handles: Single<&mut Node, With<Handles>>,
) {
    let display = if relief.on(&game) && opened.page.is_none() {
        Display::Flex
    } else {
        Display::None
    };
    let left = px(if opened.troops { troops::WIDTH } else { 0.0 } + 14.0);
    if handles.display != display || handles.left != left {
        (handles.display, handles.left) = (display, left);
    }
}

/// Alt and two fingers, the middle button or Alt and the arrows: turns around, higher or lower.
pub fn turn(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    (motion, scroll, time): (
        Res<AccumulatedMouseMotion>,
        Res<AccumulatedMouseScroll>,
        Res<Time>,
    ),
    window: Single<&Window>,
    held: Query<&Around, With<Pressed>>,
    mut relief: ResMut<Relief>,
) {
    let mut by = Vec2::ZERO;
    if buttons.pressed(MouseButton::Middle) {
        by += motion.delta * 0.006;
    }
    if keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        by += match scroll.unit {
            MouseScrollUnit::Line => scroll.delta * 0.1,
            MouseScrollUnit::Pixel => scroll.delta / window.scale_factor() * 0.005,
        };
        let step = 1.4 * time.delta_secs();
        for (key, way) in [
            (KeyCode::ArrowLeft, Vec2::NEG_X),
            (KeyCode::ArrowRight, Vec2::X),
            (KeyCode::ArrowUp, Vec2::Y),
            (KeyCode::ArrowDown, Vec2::NEG_Y),
        ] {
            if keys.pressed(key) {
                by += way * step;
            }
        }
    }
    // Without any other key: W and X on a French keyboard. And the buttons over the map.
    let step = 1.4 * time.delta_secs();
    for (key, way) in [(KeyCode::KeyZ, Around::Left), (KeyCode::KeyX, Around::Right)] {
        if keys.pressed(key) {
            by += way.step() * step;
        }
    }
    for way in &held {
        by += way.step() * step;
    }
    if by != Vec2::ZERO {
        relief.turn = (relief.turn - by.x) % std::f32::consts::TAU;
        relief.rise = (relief.rise + by.y).clamp(LOW, HIGH);
    }
}

/// Puts the camera where the flat one looks.
pub fn look(
    (game, relief, opened): (Res<Game>, Res<Relief>, Res<Opened>),
    window: Single<&Window>,
    flat: Single<(&Transform, &Projection), (With<Camera2d>, Without<Eye>)>,
    mut eye: Single<&mut Transform, With<Eye>>,
    mut shadows: Single<&mut CascadeShadowConfig, With<Sunlight>>,
    mut measured: Local<f32>,
) {
    let (place, Projection::Orthographic(projection)) = *flat else {
        return;
    };
    let scale = projection.scale;
    let aside = beside(&opened);
    // The middle of the free space, then that of the window, which the panels partly cover.
    let free = place.translation.truncate() - aside * scale;
    let middle = free + relief.on_board(aside) * scale;
    let far = window.height() * scale / 2.0 / HALF_VIEW.tan();
    let level = Vec2::from_angle(relief.turn).rotate(Vec2::NEG_Y);
    let back = (level * relief.rise.cos()).extend(relief.rise.sin());
    let at = middle.extend(height(game.map(), free));
    let next = Transform::from_translation(at + back * far).looking_at(at, Vec3::Z);
    eye.set_if_neq(next);
    // Sharp shadows need to know how far the board is.
    if (far / *measured - 1.0).abs() > 0.1 {
        *measured = far;
        **shadows = shades(far);
    }
}

/// Shadows for a board seen from such a distance, sharper in front than at the back.
fn shades(far: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 2,
        minimum_distance: 0.4 * far,
        first_cascade_far_bound: 1.15 * far,
        maximum_distance: 2.2 * far,
        ..default()
    }
    .build()
}

/// A part of the country, laid again with each map.
#[derive(Debug, Component)]
pub struct Land;

/// The ground under the whole map.
#[derive(Debug, Component)]
pub struct Soil;

/// A building: its roof goes away when a unit is there.
#[derive(Debug, Component)]
pub struct Built {
    hex: Hex,
    roof: bool,
}

/// The trees being placed. Large maps take a while.
type Growing = Option<Mutex<Receiver<Vec<Mesh>>>>;

/// What the country was made for.
type Known = Option<((u32, u32), Changes)>;

/// The material of the models: each piece already has its colour.
fn matt(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        perceptual_roughness: 0.95,
        reflectance: 0.15,
        cull_mode: None,
        ..default()
    }
}

/// Lays the country of a new map, or of the same one with other bridges.
pub fn lay(
    mut commands: Commands,
    game: Res<Game>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    sheet: Query<&Sprite, With<Sheet>>,
    old: Query<Entity, With<Land>>,
    (mut known, mut growing): (Local<Known>, Local<Growing>),
) {
    let grown = growing
        .as_ref()
        .and_then(|growing| growing.lock().ok()?.try_recv().ok());
    if let Some(groves) = grown {
        *growing = None;
        let wood = materials.add(matt(Color::WHITE));
        for grove in groves {
            commands.spawn((Mesh3d(meshes.add(grove)), MeshMaterial3d(wood.clone()), Land));
        }
    }
    let number = (game.number, game.redrawn);
    if known
        .as_ref()
        .is_some_and(|known| known.0 == number && known.1 == game.battle.changed)
    {
        return;
    }
    let Ok(sheet) = sheet.single() else {
        return;
    };
    *known = Some((number, game.battle.changed.clone()));
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let map = game.battle.map_now(&game.data);
    let place = ground::whole(&map);
    commands.spawn((
        Mesh3d(meshes.add(landscape::ground(&map, place, 0.0))),
        MeshMaterial3d(materials.add(paper(sheet.image.clone(), AlphaMode::Mask(0.5)))),
        Land,
        Soil,
    ));
    // The table under the map.
    let size = place.size() + Vec2::splat(9000.0);
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::from_size(size))),
        MeshMaterial3d(materials.add(matt(Color::srgb(0.2, 0.16, 0.12)))),
        Transform::from_translation(place.center().extend(-6.0)),
        Land,
    ));
    let model = materials.add(matt(Color::WHITE));
    for (hex, key) in map.hexes() {
        let Some(building) = landscape::building(&map, &game.data.terrains[key], hex) else {
            continue;
        };
        let foot = centre(hex).extend(height(&map, centre(hex)));
        for (solid, roof) in [(building.walls, false), (building.roof, true)] {
            commands.spawn((
                Mesh3d(meshes.add(solid.mesh())),
                MeshMaterial3d(model.clone()),
                Transform::from_translation(foot),
                Built { hex, roof },
                Land,
            ));
        }
    }
    let stones = landscape::stones(&map, &game.data.terrains);
    if !stones.is_empty() {
        commands.spawn((
            Mesh3d(meshes.add(stones.mesh())),
            MeshMaterial3d(model.clone()),
            Land,
        ));
    }
    let red = materials.add(light(Color::srgb(0.78, 0.15, 0.12)));
    let (pole, cloth) = (
        meshes.add(Cylinder::new(0.9, 44.0)),
        meshes.add(Rectangle::new(19.0, 12.0)),
    );
    let goals = game.scenario.objectives.iter();
    for hex in goals.filter_map(|objective| parse_position(&objective.at)) {
        let at = centre(hex) + Vec2::new(29.0, 25.0);
        let foot = at.extend(height(&map, at));
        let upright = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        commands.spawn((
            Mesh3d(pole.clone()),
            MeshMaterial3d(model.clone()),
            Transform::from_translation(foot + Vec3::Z * 22.0).with_rotation(upright),
            Land,
        ));
        commands.spawn((
            Mesh3d(cloth.clone()),
            MeshMaterial3d(red.clone()),
            Transform::from_translation(foot + Vec3::Z * 37.0 + FLY),
            Flag,
            Land,
        ));
    }
    let terrains = game.data.terrains.clone();
    let (send, wait) = channel();
    std::thread::spawn(move || {
        // Nobody waits for them any more when the map has gone.
        let _ = send.send(landscape::groves(&map, &terrains));
    });
    *growing = Some(Mutex::new(wait));
}

/// The cloth of a flag. The mast is where it starts.
#[derive(Debug, Component)]
pub struct Flag;

/// Turns the flags with the view: they are never seen from the edge.
pub fn wave(relief: Res<Relief>, mut flags: Query<&mut Transform, With<Flag>>) {
    let way = Quat::from_rotation_z(relief.turn);
    for mut flag in &mut flags {
        // The place of the mast, whatever the way before.
        let mast = flag.translation - flag.rotation * FLY;
        let upright = way * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        flag.set_if_neq(Transform::from_translation(mast + upright * FLY).with_rotation(upright));
    }
}

/// Something printed, laid on the ground.
fn paper(picture: Handle<Image>, alpha_mode: AlphaMode) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(picture),
        alpha_mode,
        ..matt(Color::WHITE)
    }
}

/// Changes the picture of the ground once the fine one is painted.
pub fn repaint(
    sheet: Query<&Sprite, With<Sheet>>,
    soil: Query<&MeshMaterial3d<StandardMaterial>, With<Soil>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (sheet, soil) in sheet.iter().zip(&soil) {
        let shown = materials
            .get(&soil.0)
            .and_then(|material| material.base_color_texture.as_ref());
        if shown != Some(&sheet.image)
            && let Some(mut material) = materials.get_mut(&soil.0)
        {
            material.base_color_texture = Some(sheet.image.clone());
        }
    }
}

/// Something of the flat board that has its double here, as a child: they go away together.
#[derive(Debug, Component)]
pub struct Doubled;

type Laid = Or<(With<Tile>, With<Patch>)>;

/// Lays on the ground the pictures that cover a part of the map: details and bridges.
pub fn lay_pictures(
    mut commands: Commands,
    game: Res<Game>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    pictures: Query<(Entity, &Sprite, &Transform, Has<Tile>), (Laid, Without<Doubled>)>,
) {
    for (entity, sprite, place, tile) in &pictures {
        let Some(size) = sprite.custom_size else {
            continue;
        };
        let at = place.translation;
        let lift = if tile { 0.25 } else { 0.5 + at.z };
        let whole = Rect::from_center_size(at.truncate(), size);
        let mesh = landscape::ground(game.map(), whole, lift);
        commands.entity(entity).insert(Doubled).with_child((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(paper(sprite.image.clone(), AlphaMode::Mask(0.5)))),
            // Already where it goes on the board.
            Transform::from_translation(-at),
        ));
    }
}

/// Builds the defences that the player knows about.
pub fn fortify(
    mut commands: Commands,
    game: Res<Game>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    barriers: Query<(Entity, &Barrier, &Transform), Without<Doubled>>,
    mut plain: Local<Option<Handle<StandardMaterial>>>,
) {
    for (entity, barrier, place) in &barriers {
        let plain = plain.get_or_insert_with(|| materials.add(matt(Color::WHITE)));
        let foot = height(game.map(), centre(barrier.hex));
        let solid = defences::model(barrier.kind, game.map(), barrier.hex);
        commands.entity(entity).insert(Doubled).with_child((
            Mesh3d(meshes.add(solid.mesh())),
            MeshMaterial3d(plain.clone()),
            Transform::from_xyz(0.0, 0.0, foot - place.translation.z),
        ));
    }
}

type Mark = Or<(With<Within>, With<Preview>, With<Ready>)>;

/// The doubles of the marks: where the units can go, their targets, what they can still do.
pub fn lay_marks(
    mut commands: Commands,
    game: Res<Game>,
    colors: Res<Assets<ColorMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    marks: Query<
        (
            Entity,
            &Mesh2d,
            &MeshMaterial2d<ColorMaterial>,
            &Transform,
            Has<Ready>,
        ),
        (Mark, Without<Doubled>),
    >,
    mut inks: Local<HashMap<[u8; 4], Handle<StandardMaterial>>>,
) {
    for (entity, mesh, material, place, ready) in &marks {
        let color = colors
            .get(&material.0)
            .map_or(Color::WHITE, |material| material.color);
        let ink = inks
            .entry(color.to_srgba().to_u8_array())
            .or_insert_with(|| materials.add(light(color)));
        let at = place.translation;
        if ready && (at.z - 20.0).abs() < 0.01 {
            // The band under a word, which has its own here.
            commands.entity(entity).insert(Doubled);
            continue;
        }
        let above = height(game.map(), at.truncate()) + 2.0 + 0.12 * at.z;
        commands.entity(entity).insert(Doubled).with_child((
            Mesh3d(mesh.0.clone()),
            MeshMaterial3d(ink.clone()),
            Transform::from_xyz(0.0, 0.0, above - at.z),
        ));
    }
}

/// A colour that no light changes.
fn light(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    }
}

/// The aircraft and the clouds of the bombs.
pub fn fly(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    colors: Res<Assets<ColorMaterial>>,
    flights: Query<(Entity, &Flight), Without<Doubled>>,
    clouds: Query<(Entity, &Mesh2d, &MeshMaterial2d<ColorMaterial>), (With<Puff>, Without<Doubled>)>,
    fading: Query<(&MeshMaterial2d<ColorMaterial>, &Children), (With<Puff>, With<Doubled>)>,
    doubles: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    for (entity, flight) in &flights {
        commands.entity(entity).insert(Doubled).with_child((
            Mesh3d(meshes.add(if flight.spaceship {
                statues::spaceship()
            } else {
                statues::aircraft(flight.bomber)
            })),
            MeshMaterial3d(materials.add(matt(Color::WHITE))),
            Transform::from_xyz(0.0, 0.0, 95.0),
        ));
    }
    for (entity, mesh, material) in &clouds {
        let color = colors
            .get(&material.0)
            .map_or(Color::WHITE, |material| material.color);
        commands.entity(entity).insert(Doubled).with_child((
            Mesh3d(mesh.0.clone()),
            MeshMaterial3d(materials.add(light(color))),
            Transform::default(),
        ));
    }
    for (material, children) in &fading {
        let Some(color) = colors.get(&material.0).map(|material| material.color) else {
            continue;
        };
        for double in doubles.iter_many(children).flatten() {
            if let Some(mut material) = materials.get_mut(&double.0) {
                material.base_color = color;
            }
        }
    }
}

/// The night, laid over the ground.
#[derive(Debug, Component)]
pub struct Dusk;

/// Darkens the ground where nobody sees.
pub fn darken(
    mut commands: Commands,
    game: Res<Game>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    old: Query<Entity, With<Dusk>>,
    mut last: Local<Vec<(Hex, Light)>>,
) {
    let now = night::lights(&game);
    if *last == now {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    for light_here in [Light::None, Light::Dim, Light::Flare] {
        let mut hexes = now
            .iter()
            .filter(|(_, own)| *own == light_here)
            .map(|(hex, _)| *hex)
            .peekable();
        if hexes.peek().is_some() {
            commands.spawn((
                Mesh3d(meshes.add(landscape::cover(game.map(), hexes, 2.0))),
                MeshMaterial3d(materials.add(light(light_here.color()))),
                Dusk,
            ));
        }
    }
    *last = now;
}

/// The statue of a counter.
#[derive(Debug, Component)]
pub struct Statue {
    counter: Entity,
    unit: usize,
}

/// The parts of a statue: its base, the mark of its nation and its figures.
#[derive(Debug, Component)]
pub enum Part {
    Base,
    Badge,
    Figures,
    /// Of a vehicle: where it turns on the hull.
    Turret(Vec3),
}

/// What is said above a statue.
#[derive(Debug, Component)]
pub struct Tag(Entity);

/// The models of a kind of unit: base, mark and figures.
#[derive(Debug, Clone)]
pub struct Models {
    base: Handle<Mesh>,
    figures: Handle<Mesh>,
    turret: Option<(Handle<Mesh>, Vec3)>,
    badge: Handle<StandardMaterial>,
}

/// Where the statues of a hexagon stand when there are several, and how large they are.
fn slot(rank: usize, count: usize) -> (Vec2, f32) {
    let place = |x: f32, y: f32| Vec2::new(x, y);
    match (count, rank) {
        (0 | 1, _) => (Vec2::ZERO, 1.0),
        (2, _) => (place([-19.0, 19.0][rank % 2], 0.0), 0.8),
        (3 | 4, _) => {
            let (x, y) = [(-17.0, 16.0), (17.0, 16.0), (-17.0, -16.0), (17.0, -16.0)][rank % 4];
            let x = if count == 3 && rank == 2 { 0.0 } else { x };
            (place(x, y), 0.7)
        }
        _ => {
            let (column, row) = ((rank % 3) as f32 - 1.0, 1.0 - (rank / 3) as f32);
            (place(23.0 * column, 23.0 * row), 0.5)
        }
    }
}

/// Makes the statues of the counters that have none, and takes away those whose counter has gone.
pub fn carve(
    mut commands: Commands,
    (game, fonts): (Res<Game>, Res<Fonts>),
    (mut meshes, mut materials, mut images): (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<Image>>,
    ),
    counters: Query<(Entity, &Counter, &Transform), Without<Doubled>>,
    every: Query<(), With<Counter>>,
    (statues, tags): (Query<(Entity, &Statue)>, Query<(Entity, &Tag)>),
    mut models: Local<(HashMap<String, Models>, Option<Handle<StandardMaterial>>)>,
) {
    for (entity, statue) in &statues {
        if !every.contains(statue.counter) {
            commands.entity(entity).despawn();
        }
    }
    for (entity, tag) in &tags {
        if !statues.contains(tag.0) {
            commands.entity(entity).despawn();
        }
    }
    let (known, plain) = &mut *models;
    let plain = plain
        .get_or_insert_with(|| materials.add(matt(Color::WHITE)))
        .clone();
    for (entity, counter, place) in &counters {
        let Some(unit) = game.battle.units.get(counter.unit) else {
            continue;
        };
        let kind = &game.data.units[&unit.kind];
        let look = Look::of(kind, &game.data.nations[&kind.nation]);
        let own = known.entry(unit.kind.clone()).or_insert_with(|| {
            let (side, pixels) = badge(&look);
            let picture = images.add(board::image(side, side, pixels));
            let (figures, turret) = statues::statue(&look, &kind.nation);
            Models {
                base: meshes.add(statues::base(&look)),
                figures: meshes.add(figures),
                turret: turret.map(|(turret, pivot)| (meshes.add(turret), pivot)),
                badge: materials.add(paper(picture, AlphaMode::Opaque)),
            }
        });
        let at = place.translation.truncate();
        let statue = commands
            .spawn((
                Transform::from_translation(at.extend(height(game.map(), at))),
                Visibility::Hidden,
                Statue {
                    counter: entity,
                    unit: counter.unit,
                },
                children![
                    (
                        Mesh3d(own.base.clone()),
                        MeshMaterial3d(plain.clone()),
                        Part::Base,
                    ),
                    (
                        Mesh3d(meshes.add(Rectangle::new(12.0, 12.0))),
                        MeshMaterial3d(own.badge.clone()),
                        Transform::from_xyz(7.0 - BASE, 7.0 - BASE, THICK + 0.15),
                        Part::Badge,
                    ),
                    (
                        Mesh3d(own.figures.clone()),
                        MeshMaterial3d(plain.clone()),
                        Part::Figures,
                    ),
                ],
            ))
            .id();
        if let Some((turret, pivot)) = own.turret.clone() {
            commands.entity(statue).with_child((
                Mesh3d(turret),
                MeshMaterial3d(plain.clone()),
                Transform::from_translation(pivot),
                Part::Turret(pivot),
            ));
        }
        let [red, green, blue] = (look.color * 0.42).to_array();
        commands.spawn((
            label(&fonts, 13.0, Color::srgba(red, green, blue, 0.9)),
            Tag(statue),
        ));
        commands.entity(entity).insert(Doubled);
    }
}

/// A text over the view, under the panels. Its middle is where it is put.
fn label(fonts: &Fonts, size: f32, back: Color) -> impl Bundle + use<> {
    (
        Text::default(),
        TextFont {
            font: fonts.bold.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(Color::WHITE),
        TextLayout::no_wrap(),
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(5), px(1)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        UiTransform::from_translation(Val2::percent(-50.0, -50.0)),
        BackgroundColor(back),
        GlobalZIndex(-10),
        Visibility::Hidden,
    )
}

/// Keeps the statues where their counters are, and shows what has become of them.
pub fn follow(
    (game, selection, time): (Res<Game>, Res<Selection>, Res<Time>),
    counters: Query<
        (&Counter, &Transform, &Sprite, &Visibility),
        (Without<Statue>, Without<Part>, Without<Built>),
    >,
    mut statues: Query<(&Statue, &mut Transform, &mut Visibility, &Children), Without<Part>>,
    mut parts: Query<(&Part, &mut Transform, &mut MeshMaterial3d<StandardMaterial>), Without<Statue>>,
    mut buildings: Query<(&Built, &mut Transform, &mut Visibility), (Without<Statue>, Without<Part>)>,
    (mut materials, mut paints): (
        ResMut<Assets<StandardMaterial>>,
        Local<HashMap<[u8; 3], Handle<StandardMaterial>>>,
    ),
    mut aims: Local<Aims>,
) {
    aims.learn(&game);
    let mut piles: BTreeMap<Hex, Vec<usize>> = BTreeMap::new();
    let seen = |visibility: &Visibility| *visibility != Visibility::Hidden;
    let standing = counters
        .iter()
        .filter(|(counter, _, _, visibility)| counter.way.is_empty() && seen(visibility));
    for (counter, ..) in standing {
        if let Some(unit) = game.battle.units.get(counter.unit) {
            piles.entry(unit.hex).or_default().push(counter.unit);
        }
    }
    // Only those that the player sees: nobody must give away the others by looking at them.
    let known: Vec<(u8, Hex)> = piles
        .iter()
        .flat_map(|(hex, pile)| {
            pile.iter()
                .map(|unit| (game.battle.teams[game.battle.units[*unit].side], *hex))
        })
        .collect();
    for pile in piles.values_mut() {
        pile.sort_unstable();
    }
    let map = game.map();
    let floor = |hex: Hex| {
        let drawing = map.terrain(hex).and_then(|key| game.data.terrains[key].drawing);
        match drawing {
            Some(Drawing::House | Drawing::Hut) => FLOOR,
            Some(Drawing::Trees | Drawing::Jungle) => UNDERGROWTH,
            Some(Drawing::Wheat) => 1.0,
            _ => 0.0,
        }
    };
    for (building, mut place, mut visibility) in &mut buildings {
        let taken = piles.contains_key(&building.hex);
        if building.roof {
            visibility.set_if_neq(if taken {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        } else {
            let scale = if taken { FLOOR / 14.0 } else { 1.0 };
            if (place.scale.z - scale).abs() > 1e-3 {
                place.scale.z = scale;
            }
        }
    }
    for (statue, mut place, mut visibility, children) in &mut statues {
        let Ok((counter, flat, sprite, shown)) = counters.get(statue.counter) else {
            continue;
        };
        let Some(unit) = game.battle.units.get(statue.unit) else {
            continue;
        };
        let before = *visibility;
        visibility.set_if_neq(*shown);
        let (to, size) = if counter.way.is_empty() {
            let pile = piles.get(&unit.hex).map_or(&[][..], Vec::as_slice);
            let rank = pile.iter().position(|unit| *unit == statue.unit).unwrap_or(0);
            let (aside, size) = slot(rank, pile.len());
            (centre(unit.hex) + aside, size)
        } else {
            (flat.translation.truncate(), 0.8)
        };
        let at = place.translation.truncate();
        // Marching, it stays on its counter. A statue that was hidden has not walked.
        let next = if counter.way.is_empty() && before != Visibility::Hidden && at.distance(to) < 200.0 {
            at.move_towards(to, SPEED * time.delta_secs())
        } else {
            to
        };
        let floor = floor(hex_at(next));
        let raised = if selection.units.contains(&statue.unit) {
            7.0
        } else {
            0.0
        };
        // On a slope, the base rests on the highest ground under it.
        let ground = [
            Vec2::ZERO,
            Vec2::ONE,
            Vec2::NEG_ONE,
            Vec2::new(1.0, -1.0),
            Vec2::new(-1.0, 1.0),
        ]
        .map(|corner| height(map, next + corner * BASE * size))
        .into_iter()
        .fold(0.0, f32::max);
        let team = game.battle.teams[unit.side];
        let toward = |target: Hex| (centre(target) - next).to_angle();
        let vehicle = game.data.units[&unit.kind].is_vehicle();
        let march = counter
            .way
            .front()
            .copied()
            .filter(|step| centre(*step).distance(next) > 1.0);
        let ahead = unit.hex.neighbours().nth(usize::from(unit.facing));
        let enemy = aims.target(statue.unit, unit.hex, team, &known);
        let hull = match (march, ahead.filter(|_| vehicle), enemy) {
            (Some(step), ..) => toward(step),
            // The armour of a vehicle is not the same on all sides: it is shown as it is.
            (_, Some(ahead), _) => (centre(ahead) - centre(unit.hex)).to_angle(),
            (.., Some(enemy)) => toward(enemy),
            // Towards the other side of the board, a little to the front.
            _ if team == game.battle.attacker => -0.35,
            _ => std::f32::consts::PI + 0.35,
        };
        let aim = enemy.filter(|_| march.is_none()).map_or(hull, toward);
        let moved =
            Transform::from_translation(next.extend(ground + floor + raised)).with_scale(Vec3::splat(size));
        place.set_if_neq(moved);
        // Greyed or reddened as the counter is.
        let [red, green, blue, _] = sprite.color.to_srgba().to_u8_array();
        let paint = paints
            .entry([red, green, blue])
            .or_insert_with(|| materials.add(matt(Color::srgb_u8(red, green, blue))));
        let mut body = Quat::IDENTITY;
        let mut rows = parts.iter_many_mut(children);
        while let Some(Ok((part, mut own, mut material))) = rows.fetch_next() {
            if matches!(part, Part::Badge) {
                continue;
            }
            if material.0 != *paint {
                material.0 = paint.clone();
            }
            let turned = |now: Quat, way: f32| {
                let way = Quat::from_rotation_z(way);
                if before == Visibility::Hidden {
                    way
                } else {
                    now.rotate_towards(way, SPIN * time.delta_secs())
                }
            };
            match part {
                Part::Figures => {
                    body = turned(own.rotation, hull);
                    own.set_if_neq(Transform::from_rotation(body));
                }
                Part::Turret(pivot) => {
                    let place = Transform::from_translation(body * *pivot);
                    own.set_if_neq(place.with_rotation(turned(own.rotation, aim)));
                }
                Part::Base | Part::Badge => {}
            }
        }
    }
}

/// What the units have last fired at, from where they still are.
#[derive(Debug, Default)]
pub struct Aims {
    /// The battle, and how many of its orders are known.
    known: (u32, usize),
    at: HashMap<usize, Hex>,
}

impl Aims {
    pub fn learn(&mut self, game: &Game) {
        let orders = &game.battle.orders;
        if self.known.0 != game.number || self.known.1 > orders.len() {
            *self = Self::default();
        }
        for order in &orders[self.known.1..] {
            match order {
                Order::Fire { units, at } => self.at.extend(units.iter().map(|unit| (*unit, *at))),
                Order::Move { units, .. } => self.at.retain(|unit, _| !units.contains(unit)),
                _ => {}
            }
        }
        self.known = (game.number, orders.len());
    }

    /// Where a unit looks: at its last target while an enemy is there, else at the nearest enemy.
    pub fn target(&self, unit: usize, from: Hex, team: u8, shown: &[(u8, Hex)]) -> Option<Hex> {
        let mut enemies = shown.iter().filter(|(own, hex)| *own != team && *hex != from);
        let last = self.at.get(&unit);
        if last.is_some_and(|last| enemies.clone().any(|(_, hex)| hex == last)) {
            return last.copied();
        }
        let first = enemies.next()?.1;
        Some(enemies.map(|enemy| enemy.1).fold(first, |best, hex| {
            if from.distance(hex) < from.distance(best) {
                hex
            } else {
                best
            }
        }))
    }
}

/// A frame around the chosen statues, around those that fire and around their targets.
pub fn ring(
    (selection, tracer): (Res<Selection>, Res<Tracer>),
    statues: Query<(&Statue, &Transform)>,
    mut gizmos: Gizmos,
) {
    for (statue, place) in &statues {
        let Some(color) = tracer.frame(statue.unit) else {
            continue;
        };
        // On the ground and above it: it must be seen among trees and houses.
        for more in [2.0, 3.0, 4.0, 5.0, 6.0] {
            let size = Vec2::splat(2.0 * (BASE + more) * place.scale.x);
            for up in [1.0, 2.5] {
                let at = Isometry3d::from_translation(place.translation + Vec3::Z * up);
                gizmos.rect(at, size, color);
            }
        }
    }
    for (_, place) in statues
        .iter()
        .filter(|(statue, _)| selection.units.contains(&statue.unit))
    {
        for more in [2.0, 3.0, 4.0] {
            let size = Vec2::splat(2.0 * (BASE + more) * place.scale.x);
            let at = Isometry3d::from_translation(place.translation + Vec3::Z);
            gizmos.rect(at, size, Color::srgb_u8(0xff, 0xd8, 0x3d));
        }
    }
}

/// Where a text over the view goes.
fn pin(node: &mut Mut<Node>, visibility: &mut Mut<Visibility>, at: Option<Vec2>) {
    let Some(at) = at else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    let (left, top) = (px(at.x.round()), px(at.y.round()));
    if node.left != left || node.top != top {
        (node.left, node.top) = (left, top);
    }
}

type Eyes<'w, 's> = Single<'w, 's, (&'static Camera, &'static Transform), With<Eye>>;

/// Whether the player looks at the units from very close.
const fn is_near(flat: &Projection) -> bool {
    matches!(flat, Projection::Orthographic(projection) if projection.scale < NEAR)
}

/// Writes the number of men over each statue, and its values when they can be read.
pub fn tell(
    (game, opened): (Res<Game>, Res<Opened>),
    window: Single<&Window>,
    eye: Eyes,
    flat: Single<&Projection, (With<Camera2d>, Without<Eye>)>,
    statues: Query<(&Statue, &Transform, &Visibility), Without<Tag>>,
    mut tags: Query<(&Tag, &mut Text, &mut TextColor, &mut Node, &mut Visibility), Without<Statue>>,
) {
    let near = is_near(*flat);
    let (camera, from) = *eye;
    let from = GlobalTransform::from(*from);
    for (tag, mut text, mut color, mut node, mut visibility) in &mut tags {
        let Ok((statue, place, shown)) = statues.get(tag.0) else {
            continue;
        };
        let top = place.translation + Vec3::Z * (12.0 + 38.0 * place.scale.z);
        let at = (near && *shown != Visibility::Hidden && game.battle.units.len() > statue.unit)
            .then(|| camera.world_to_viewport(&from, top).ok())
            .flatten()
            .filter(|at| over_map(&window, &opened, *at));
        pin(&mut node, &mut visibility, at);
        if at.is_none() {
            continue;
        }
        let (men, full) = board::strength(&game, statue.unit);
        let words = format!("{men} | {}", board::printed(&game, statue.unit));
        text.set_if_neq(Text(words));
        color.set_if_neq(TextColor(if men < full {
            Color::srgb_u8(0xff, 0xb3, 0x8a)
        } else {
            Color::WHITE
        }));
    }
}

/// The double of a text of the board, over the view.
#[derive(Debug, Component)]
pub struct Caption(Entity);

type Written = Or<(With<Preview>, With<Ready>, With<Puff>)>;

/// Writes over the view the texts that the flat board shows: costs, chances, losses.
pub fn caption(
    mut commands: Commands,
    (game, fonts, opened): (Res<Game>, Res<Fonts>, Res<Opened>),
    window: Single<&Window>,
    eye: Eyes,
    flat: Single<&Projection, (With<Camera2d>, Without<Eye>)>,
    texts: Query<
        (
            Entity,
            &Text2d,
            &Transform,
            &Visibility,
            Has<Doubled>,
            Has<Puff>,
            Has<Ready>,
        ),
        Written,
    >,
    mut captions: Query<(Entity, &Caption, &mut Node, &mut Visibility), Without<Text2d>>,
) {
    let near = is_near(*flat);
    let (camera, from) = *eye;
    let from = GlobalTransform::from(*from);
    for (entity, caption, mut node, mut visibility) in &mut captions {
        let Ok((_, _, place, shown, _, news, label)) = texts.get(caption.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let at = place.translation.truncate();
        let up = if news { 60.0 } else { 6.0 };
        let point = at.extend(height(game.map(), at) + up);
        let at = (*shown != Visibility::Hidden && (near || !label))
            .then(|| camera.world_to_viewport(&from, point).ok())
            .flatten()
            .filter(|at| over_map(&window, &opened, *at));
        pin(&mut node, &mut visibility, at);
    }
    for (entity, text, _, _, doubled, news, _) in &texts {
        if doubled {
            continue;
        }
        let size = if news { 19.0 } else { 14.0 };
        commands
            .spawn((
                label(&fonts, size, Color::srgba(0.1, 0.14, 0.09, 0.88)),
                Caption(entity),
            ))
            .insert(Text(text.0.clone()));
        commands.entity(entity).insert(Doubled);
    }
}

/// Hides what is written over the view when the board is flat again.
pub fn hush(mut words: Query<&mut Visibility, Or<(With<Tag>, With<Caption>)>>) {
    for mut visibility in &mut words {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::INNER_RADIUS;

    #[test]
    fn statues_of_a_hexagon_stay_inside_and_apart() {
        for count in 1..=9 {
            let slots: Vec<_> = (0..count).map(|rank| slot(rank, count)).collect();
            for (rank, (at, size)) in slots.iter().enumerate() {
                assert!(
                    at.abs().max_element() + BASE * size < INNER_RADIUS + 2.0,
                    "{count}"
                );
                for (other, _) in &slots[..rank] {
                    let apart = (*at - *other).abs().max_element();
                    assert!(apart > 2.0 * BASE * size, "{count}: {apart}");
                }
            }
        }
    }

    /// Two queries of a system that may reach the same thing stop the whole program when it starts.
    #[test]
    fn no_system_contradicts_itself() {
        fn check<M>(world: &mut World, system: impl IntoSystem<(), (), M>) {
            IntoSystem::into_system(system).initialize(world);
        }
        let world = &mut World::new();
        check(world, open_eye);
        check(world, switch);
        check(world, turn);
        check(world, hang);
        check(world, place_handles);
        check(world, look);
        check(world, lay);
        check(world, repaint);
        check(world, lay_pictures);
        check(world, fortify);
        check(world, wave);
        check(world, lay_marks);
        check(world, fly);
        check(world, darken);
        check(world, carve);
        check(world, follow);
        check(world, ring);
        check(world, tell);
        check(world, caption);
        check(world, hush);
        check(world, crate::view::navigate);
        check(world, crate::view::point);
    }

    #[test]
    fn units_look_at_their_target_then_at_the_nearest_enemy() {
        let at = |name| parse_position(name).expect("on the map");
        let shown = [(0, at("C3")), (1, at("C9")), (1, at("E5"))];
        let mut aims = Aims::default();
        assert_eq!(aims.target(4, at("C3"), 0, &shown), Some(at("E5")));
        aims.at.insert(4, at("C9"));
        assert_eq!(aims.target(4, at("C3"), 0, &shown), Some(at("C9")));
        // Its target has gone.
        assert_eq!(aims.target(4, at("C3"), 0, &shown[..1]), None);
    }

    #[test]
    fn the_board_follows_the_turn_of_the_view() {
        let mut relief = Relief::new(true);
        relief.rise = std::f32::consts::FRAC_PI_2;
        assert!(relief.on_board(Vec2::X).distance(Vec2::X) < 1e-5);
        relief.turn = std::f32::consts::FRAC_PI_2;
        assert!(relief.on_board(Vec2::X).distance(Vec2::Y) < 1e-5);
    }
}
