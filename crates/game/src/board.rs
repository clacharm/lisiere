//! Lays out the painted map, the names of the hexagons, the objectives and the counters.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use lisiere_rules::building::Changes;
use lisiere_rules::data::{self, Drawing, Terrain};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{Map, parse_position, position_name};

use crate::layout::{INNER_RADIUS, centre};
use crate::play::{Counter, Preview, Ready, Within};
use crate::relief::Aims;
use crate::works::Barrier;
use crate::{Fonts, Game, figures, ground};

const INK: Color = Color::srgb_u8(0x1e, 0x1d, 0x18);
const PALE: Color = Color::srgb_u8(0xf4, 0xf1, 0xe4);
const ARROW: Color = Color::srgb_u8(0xf2, 0xc9, 0x3a);
const FLAG: Color = Color::srgb_u8(0xb5, 0x2a, 0x22);

/// How far each counter of a pile sits from the one below.
pub const PILE_STEP: Vec2 = Vec2::new(4.5, 5.0);

pub fn image(width: u32, height: u32, pixels: Vec<u8>) -> Image {
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// A text laid on the board.
pub fn text(text: String, font: &Handle<Font>, size: f32, color: Color, at: Vec3) -> impl Bundle {
    // Drawn three times larger, then reduced: stays sharp when zooming in.
    let font = TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size * 3.0),
        ..default()
    };
    let place = Transform::from_translation(at).with_scale(Vec3::splat(1.0 / 3.0));
    (Text2d::new(text), font, TextColor(color), place)
}

/// A part of the board that goes away with its battle.
#[derive(Debug, Component)]
pub struct Printed;

/// Whether another battle has begun since the last time, or the whole map has changed.
pub fn another(game: Res<Game>, mut last: Local<Option<(u32, u32)>>) -> bool {
    let now = (game.number, game.redrawn);
    last.replace(now) != Some(now)
}

type Old = Or<(
    With<Printed>,
    With<Counter>,
    With<Within>,
    With<Preview>,
    With<Ready>,
    With<Barrier>,
    With<Patch>,
)>;

/// Whether the flags and the counters are no longer the right ones: as [`another`], or in the
/// scenario editor.
pub fn laid_again(game: Res<Game>, mut last: Local<Option<(u32, u32, u32)>>) -> bool {
    let now = (game.number, game.redrawn, game.relaid);
    last.replace(now) != Some(now)
}

/// Clears the board for another battle.
pub fn clear(mut commands: Commands, old: Query<Entity, Old>) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
}

/// The picture of the whole map.
#[derive(Debug, Component)]
pub struct Sheet;

/// The fine picture of the map, painted while the coarse one is shown. Without it, the painting
/// stops: another map has taken its place.
#[derive(Debug, Component)]
pub struct Painting {
    done: Mutex<Receiver<ground::Picture>>,
    stop: Arc<AtomicBool>,
}

impl Painting {
    fn begin(map: Map, terrains: BTreeMap<String, Terrain>) -> Self {
        let (send, done) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        std::thread::spawn(move || {
            // Nobody waits for it any more when the map has gone.
            let _ = send.send(ground::paint(&map, &terrains, &stopped));
        });
        Self {
            done: Mutex::new(done),
            stop,
        }
    }
}

impl Drop for Painting {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Shows the fine picture of the map once it is painted.
pub fn finish_map(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut maps: Query<(Entity, &Painting, &mut Sprite)>,
) {
    for (map, painting, mut sprite) in &mut maps {
        let picture = painting.done.lock().ok().and_then(|done| done.try_recv().ok());
        if let Some(picture) = picture {
            sprite.image = images.add(image(picture.width, picture.height, picture.pixels));
            commands.entity(map).remove::<Painting>();
        }
    }
}

/// Draws the map when a battle begins: coarsely at once, then finely.
pub fn draw_map(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    game: Res<Game>,
    fonts: Res<Fonts>,
) {
    let picture = ground::sketch(game.map(), &game.data.terrains);
    commands.spawn((
        Painting::begin(game.map().clone(), game.data.terrains.clone()),
        Sprite {
            image: images.add(image(picture.width, picture.height, picture.pixels)),
            custom_size: Some(picture.place.size()),
            ..default()
        },
        Transform::from_translation(picture.place.center().extend(0.0)),
        Printed,
        Sheet,
    ));
    // On the largest maps, they come with the details.
    if !ground::is_large(game.map()) {
        commands
            .spawn((Transform::default(), Visibility::default(), Printed))
            .with_children(|names| write_names(names, &game, &fonts, Vec2::ZERO, |_| true));
    }
}

/// Writes the names of the hexagons whose centres are `here`, on something that stands at `origin`.
pub fn write_names(
    on: &mut ChildSpawnerCommands,
    game: &Game,
    fonts: &Fonts,
    origin: Vec2,
    here: impl Fn(&Vec2) -> bool,
) {
    for (hex, key) in game.map().hexes().filter(|(hex, _)| here(&centre(*hex))) {
        let drawing = game.data.terrains[key].drawing;
        let wooded = matches!(drawing, Some(Drawing::Trees | Drawing::Jungle));
        let color = if wooded { PALE } else { INK };
        if let Some(name) = position_name(hex) {
            let at = (centre(hex) - origin).extend(5.0) + Vec3::Y * (INNER_RADIUS - 8.0);
            on.spawn(text(name, &fonts.medium, 8.5, color.with_alpha(0.85), at));
        }
    }
}

/// A hexagon painted again, after a bridge has been built or destroyed.
#[derive(Debug, Component)]
pub struct Patch;

/// Paints again what has changed since the last time, over the map.
pub fn draw_changes(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    game: Res<Game>,
    mut last: Local<(u32, Changes)>,
    patches: Query<Entity, With<Patch>>,
) {
    let changed = &game.battle.changed;
    if last.0 == game.number && last.1 == *changed {
        return;
    }
    *last = (game.number, changed.clone());
    for patch in &patches {
        commands.entity(patch).despawn();
    }
    let map = game.battle.map_now(&game.data);
    for (rank, hex) in (0u8..).zip(changed.keys()) {
        let picture = ground::paint_around(&map, &game.data.terrains, Some(*hex));
        commands.spawn((
            Sprite {
                image: images.add(image(picture.width, picture.height, picture.pixels)),
                custom_size: Some(picture.place.size()),
                ..default()
            },
            Transform::from_translation(picture.place.center().extend(0.1 + 0.01 * f32::from(rank))),
            Patch,
        ));
    }
}

/// The flag of an objective.
#[derive(Debug, Component)]
pub struct Flag;

/// Takes the counters away: their units may be gone, or have other numbers.
pub fn lift_counters(mut commands: Commands, counters: Query<Entity, With<Counter>>) {
    for counter in &counters {
        commands.entity(counter).despawn();
    }
}

/// Marks the objectives.
pub fn draw_objectives(
    mut commands: Commands,
    flags: Query<Entity, With<Flag>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    game: Res<Game>,
) {
    for flag in &flags {
        commands.entity(flag).despawn();
    }
    let pole = meshes.add(Rectangle::new(1.8, 26.0));
    let cloth = meshes.add(Rectangle::new(15.0, 10.0));
    let (ink, red) = (materials.add(INK), materials.add(FLAG));
    let positions = game.scenario.objectives.iter();
    for hex in positions.filter_map(|objective| parse_position(&objective.at)) {
        // Beside the counters: an objective stays visible when it is held.
        let foot = centre(hex).extend(30.0) + Vec3::new(34.0, 25.0, 0.0);
        commands.spawn((
            Mesh2d(pole.clone()),
            MeshMaterial2d(ink.clone()),
            Transform::from_translation(foot),
            Flag,
        ));
        commands.spawn((
            Mesh2d(cloth.clone()),
            MeshMaterial2d(red.clone()),
            Transform::from_translation(foot + Vec3::new(8.0, 8.0, 0.1)),
            Flag,
        ));
    }
}

/// The number of men left in a unit, on its counter.
#[derive(Debug, Component)]
pub struct Men(usize);

/// The firepower, range and morale of a unit, on its counter.
#[derive(Debug, Component)]
pub struct Values(usize);

/// The arrow that shows where a vehicle looks, beside its counter.
#[derive(Debug, Component)]
pub struct Facing(usize);

/// Turns the arrows with their vehicles.
pub fn show_facing(game: Res<Game>, mut arrows: Query<(&Facing, &mut Transform)>) {
    for (facing, mut place) in &mut arrows {
        let unit = &game.battle.units[facing.0];
        let Some(next) = unit.hex.neighbours().nth(usize::from(unit.facing)) else {
            continue;
        };
        let way = (centre(next) - centre(unit.hex)).normalize_or_zero();
        // Around the card, whatever the direction.
        let far = (figures::CARD / 2.0 + 5.0) / way.abs().max_element().max(0.5);
        place.translation = (way * far.min(37.0)).extend(0.6);
        place.rotation = Quat::from_rotation_z(way.to_angle() - std::f32::consts::FRAC_PI_2);
    }
}

/// Turns the figures of the counters to the left or to the right: where they march, where a vehicle
/// points, else towards the enemy. With no enemy in sight, the attacker looks to the right and the
/// defender to the left. The numbers and the mark stay as they are.
pub fn face(
    game: Res<Game>,
    cards: Res<Cards>,
    mut images: ResMut<Assets<Image>>,
    moved: Query<(), Changed<Counter>>,
    mut counters: Query<(&Counter, &Visibility, &mut Sprite)>,
    (mut mirrored, mut aims): (Local<HashMap<String, Handle<Image>>>, Local<Aims>),
) {
    if !game.is_changed() && moved.is_empty() {
        return;
    }
    aims.learn(&game);
    let units = &game.battle.units;
    // Only those that the player sees: nobody must give away the others by looking at them.
    let known: Vec<(u8, Hex)> = counters
        .iter()
        .filter(|(_, visibility, _)| **visibility != Visibility::Hidden)
        .filter_map(|(counter, ..)| units.get(counter.unit))
        .map(|unit| (game.battle.teams[unit.side], unit.hex))
        .collect();
    for (counter, _, mut sprite) in &mut counters {
        let Some(unit) = units.get(counter.unit) else {
            continue;
        };
        let kind = &game.data.units[&unit.kind];
        let team = game.battle.teams[unit.side];
        let ahead = || unit.hex.neighbours().nth(usize::from(unit.facing));
        // The last step of a march, so that a winding path does not make it turn again and again.
        let toward = counter
            .way
            .back()
            .copied()
            .map(|last| (counter.way.front().copied().unwrap_or(last), last))
            .filter(|(first, last)| first != last)
            .or_else(|| {
                let target = if kind.is_vehicle() {
                    ahead()
                } else {
                    aims.target(counter.unit, unit.hex, team, &known)
                };
                target.map(|target| (unit.hex, target))
            });
        let across = toward.map_or(
            if team == game.battle.attacker { 1.0 } else { -1.0 },
            |(from, to)| centre(to).x - centre(from).x,
        );
        // Straight up or down: it stays as it is.
        if across.abs() < 1.0 {
            continue;
        }
        let Some(card) = cards.0.get(&unit.kind) else {
            continue;
        };
        let card = if across > 0.0 {
            card
        } else {
            mirrored.entry(unit.kind.clone()).or_insert_with(|| {
                let look = figures::Look::of(kind, &game.data.nations[&kind.nation]);
                let (side, pixels) = figures::counter(&look, true);
                images.add(image(side, side, pixels))
            })
        };
        if sprite.image != *card {
            sprite.image = card.clone();
        }
    }
}

/// Keeps the numbers of men up to date, in red after losses. A group shows them all together.
pub fn count_men(
    game: Res<Game>,
    mut numbers: Query<(&Men, &mut Text2d, &mut TextColor), Without<Values>>,
    mut values: Query<(&Values, &mut Text2d), Without<Men>>,
) {
    for (men, mut text, mut color) in &mut numbers {
        let (left, full) = strength(&game, men.0);
        text.0 = left.to_string();
        color.0 = if left < full { FLAG } else { INK };
    }
    for (values, mut text) in &mut values {
        text.0 = printed(&game, values.0);
    }
}

/// How many men a counter has left, and how many it began with.
pub fn strength(game: &Game, unit: usize) -> (u8, u8) {
    let group = game.battle.group(unit).into_iter();
    let full = group.map(|unit| game.data.units[&game.battle.units[unit].kind].strength);
    (game.battle.men(unit), full.sum())
}

/// What a counter says of its fire, its range and its morale.
pub fn printed(game: &Game, unit: usize) -> String {
    let group = game.battle.group(unit);
    let kinds = || {
        group
            .iter()
            .map(|unit| &game.data.units[&game.battle.units[*unit].kind])
    };
    let fire: u32 = kinds().map(|kind| u32::from(kind.fire)).sum();
    let range = kinds().map(|kind| kind.range).max().unwrap_or(0);
    format!("{fire}-{range}-{}", game.battle.morale(&game.data, unit))
}

/// The picture of the counter of each unit type, by key.
#[derive(Debug, Default, Resource)]
pub struct Cards(pub HashMap<String, Handle<Image>>);

/// For which battle counters have been made, and up to which unit.
type Known = ((u32, u32), usize);

/// Makes the counters of the units that have none: all at the start, then the reinforcements.
/// [`crate::play::march`] puts them in their place.
pub fn draw_counters(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    (game, fonts): (Res<Game>, Res<Fonts>),
    mut cards: ResMut<Cards>,
    (drawn, mut known): (Query<&Counter>, Local<Known>),
) {
    // The counters of the lost units are gone, but their numbers are not used again.
    let now = (game.number, game.relaid);
    if known.0 != now {
        *known = (now, 0);
    }
    known.1 = drawn
        .iter()
        .map(|counter| counter.unit + 1)
        .fold(known.1, usize::max);
    let known = known.1;
    if known >= game.battle.units.len() {
        return;
    }
    // Longer than wide: which way it points must be obvious.
    let arrow = |size: f32| {
        let (half, back) = (0.62 * size, -0.6 * size);
        Triangle2d::new(Vec2::new(-half, back), Vec2::new(half, back), Vec2::Y * size)
    };
    let (edge, point) = (meshes.add(arrow(12.0)), meshes.add(arrow(8.0)));
    let (dark, yellow) = (materials.add(INK), materials.add(ARROW));
    // The hidden ones too: `show_ready` keeps them out of sight.
    for (number, unit) in game.battle.units.iter().enumerate().skip(known) {
        let kind = &game.data.units[&unit.kind];
        let nation = &game.data.nations[&kind.nation];
        let card = cards.0.entry(unit.kind.clone()).or_insert_with(|| {
            let (side, pixels) = figures::counter(&figures::Look::of(kind, nation), false);
            images.add(image(side, side, pixels))
        });
        let values = printed(&game, number);
        let mut counter = commands.spawn((
            Sprite {
                image: card.clone(),
                custom_size: Some(Vec2::splat(figures::SIDE)),
                ..default()
            },
            Transform::from_translation(centre(unit.hex).extend(10.0)),
            Counter {
                unit: number,
                way: VecDeque::new(),
            },
            children![
                (
                    text(values, &fonts.bold, 14.0, INK, Vec3::new(0.0, -17.5, 0.5)),
                    Values(number),
                ),
                (
                    text(
                        unit.left.to_string(),
                        &fonts.bold,
                        11.0,
                        INK,
                        Vec3::new(19.0, 19.5, 0.5)
                    ),
                    Men(number),
                ),
            ],
        ));
        // One bar for veterans, two for the best.
        for bar in 0..unit.rank {
            let at = Vec3::new(-25.5, 6.0 - 5.0 * f32::from(bar), 0.5);
            counter.with_children(|counter| {
                counter.spawn((
                    Sprite::from_color(ARROW, Vec2::new(8.0, 3.0)),
                    Transform::from_translation(at),
                ));
            });
        }
        if kind.is_vehicle() {
            counter.with_children(|counter| {
                counter
                    .spawn((Facing(number), Transform::default(), Visibility::default()))
                    .with_children(|sign| {
                        sign.spawn((Mesh2d(edge.clone()), MeshMaterial2d(dark.clone())));
                        sign.spawn((
                            Mesh2d(point.clone()),
                            MeshMaterial2d(yellow.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.1),
                        ));
                    });
            });
        }
    }
}

/// A colour of the data files, for the window.
pub fn color(color: data::Color) -> Color {
    let [red, green, blue] = color.rgb;
    Color::srgb_u8(red, green, blue)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::{Battle, Event, Order};
    use lisiere_rules::data::GameData;
    use std::path::Path;

    #[test]
    fn reinforcements_get_a_counter_when_they_arrive() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut scenario = data.scenarios["farm"].clone();
        scenario.sides[1].units[1].turn = 2;
        let battle = Battle::new(&data, &scenario, 1);
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .insert_resource(Fonts {
                title: Handle::default(),
                bold: Handle::default(),
                medium: Handle::default(),
            })
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<Cards>()
            .add_systems(Update, draw_counters);
        let count = |app: &mut App| {
            app.update();
            app.update();
            app.world_mut().query::<&Counter>().iter(app.world()).count()
        };
        assert_eq!(count(&mut app), 10);
        loop {
            let mut game = app.world_mut().resource_mut::<Game>();
            let Game { data, battle, .. } = &mut *game;
            match battle.apply(data, Order::EndPhase).expect("next phase") {
                Event::PhaseBegan { arrived, .. } if !arrived.is_empty() => break,
                _ => {}
            }
        }
        assert_eq!(count(&mut app), 11);
    }

    #[test]
    fn counters_look_towards_the_enemy() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let foot = |battle: &Battle, side: usize| {
            let mut units = battle.units.iter().enumerate();
            let found = units.find(|(_, unit)| unit.side == side && !data.units[&unit.kind].is_vehicle());
            found.expect("someone on foot").0
        };
        let (own, enemy) = (foot(&battle, 0), foot(&battle, 1));
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .init_resource::<Assets<Image>>()
            .init_resource::<Cards>()
            .add_systems(Update, face);
        let kinds = |app: &App| {
            let units = &app.world().resource::<Game>().battle.units;
            [units[own].kind.clone(), units[enemy].kind.clone()]
        };
        for kind in kinds(&app) {
            let card = app
                .world_mut()
                .resource_mut::<Assets<Image>>()
                .add(Image::default());
            app.world_mut().resource_mut::<Cards>().0.insert(kind, card);
        }
        for unit in [own, enemy] {
            let way = VecDeque::new();
            app.world_mut()
                .spawn((Counter { unit, way }, Sprite::default(), Visibility::Inherited));
        }
        let right = |app: &mut App, places: [&str; 2]| {
            let mut game = app.world_mut().resource_mut::<Game>();
            for (unit, place) in [own, enemy].into_iter().zip(places) {
                game.battle.units[unit].hex = parse_position(place).expect("on the map");
            }
            app.update();
            let mut counters = app.world_mut().query::<(&Counter, &Sprite)>();
            let world = app.world();
            let (cards, units) = (
                &world.resource::<Cards>().0,
                &world.resource::<Game>().battle.units,
            );
            [own, enemy].map(|unit| {
                let (_, sprite) = counters
                    .iter(world)
                    .find(|(counter, _)| counter.unit == unit)
                    .expect("there");
                sprite.image == cards[&units[unit].kind]
            })
        };
        assert_eq!(right(&mut app, ["B4", "F4"]), [true, false]);
        assert_eq!(
            right(&mut app, ["F4", "B4"]),
            [false, true],
            "they have passed each other"
        );
        // Nobody sees anybody any more: the attacker to the right, the defender to the left.
        let mut counters = app.world_mut().query::<&mut Visibility>();
        for mut visibility in counters.iter_mut(app.world_mut()) {
            *visibility = Visibility::Hidden;
        }
        let game = app.world().resource::<Game>();
        let attacks = |unit: usize| game.battle.teams[game.battle.units[unit].side] == game.battle.attacker;
        let expected = [own, enemy].map(attacks);
        assert_ne!(expected[0], expected[1]);
        assert_eq!(right(&mut app, ["F4", "B4"]), expected);
    }

    #[test]
    fn the_fine_picture_takes_the_place_of_the_coarse_one() {
        use std::time::{Duration, Instant};
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = data::GameData::load(&folder).expect("data folder");
        let begin = |key: &str| Painting::begin(data.maps[key].clone(), data.terrains.clone());
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .add_systems(Update, finish_map);
        let map = app.world_mut().spawn((Sprite::default(), begin("farm"))).id();
        let start = Instant::now();
        while app.world().get::<Painting>(map).is_some() {
            assert!(start.elapsed() < Duration::from_secs(60), "never painted");
            std::thread::sleep(Duration::from_millis(20));
            app.update();
        }
        let sprite = app.world().get::<Sprite>(map).expect("still there");
        let picture = app.world().resource::<Assets<Image>>().get(&sprite.image);
        let sketch = ground::sketch(&data.maps["farm"], &data.terrains);
        assert!(picture.expect("a picture").width() > 2 * sketch.width);
        // Another map in its place: the painting stops.
        let painting = begin("plateau");
        let stop = Arc::clone(&painting.stop);
        drop(painting);
        assert!(stop.load(Ordering::Relaxed));
    }
}
