//! Playing: choosing units, moving them and ending the phase.

use std::collections::VecDeque;

use bevy::prelude::*;
use lisiere_rules::battle::{Event, Order, Reach};
use lisiere_rules::data::Control;
use lisiere_rules::hex::Hex;
use lisiere_rules::turn::Phase;

use crate::board::PILE_STEP;
use crate::figures::CARD;
use crate::layout::{RADIUS, centre};
use crate::view::Pointed;
use crate::{Fonts, Game, board};

/// Speed of a counter on the map, in units of the board per second.
const SPEED: f32 = 420.0;
const CHOSEN: Color = Color::srgb_u8(0xff, 0xd8, 0x3d);
const SHADE: Color = Color::srgba(0.1, 0.1, 0.05, 0.75);
const POSSIBLE: Color = Color::srgb_u8(0x2f, 0x7d, 0x3b);
const FORBIDDEN: Color = Color::srgb_u8(0xc4, 0x2b, 0x22);

/// The units about to receive an order, and where they can go.
#[derive(Debug, Default, Resource)]
pub struct Selection {
    /// Every unit of the hexagon that could move, from the bottom of the pile.
    pub pile: Vec<usize>,
    /// Those that will move: one of them at least.
    pub units: Vec<usize>,
    pub reach: Reach,
}

/// Set by the button of the panel.
#[derive(Debug, Default, Resource)]
pub struct EndAsked(pub bool);

/// A unit on the board, and the way it still has to go.
#[derive(Debug, Component)]
pub struct Counter {
    pub unit: usize,
    pub way: VecDeque<Hex>,
}

/// Shows where the units can go.
#[derive(Debug, Component)]
pub struct Within;

/// Shows the way to the hexagon under the cursor.
#[derive(Debug, Component)]
pub struct Preview;

impl Selection {
    /// Gets some units of a pile ready to move.
    pub fn choose(&mut self, game: &Game, pile: Vec<usize>, units: Vec<usize>) {
        self.reach = game.battle.reach(&game.data, &units).unwrap_or_default();
        self.pile = pile;
        self.units = units;
    }

    /// Takes a unit of the pile, or leaves it behind. The last one cannot be left.
    pub fn toggle(&mut self, game: &Game, rank: usize) {
        let Some(unit) = self.pile.get(rank).copied() else {
            return;
        };
        let units: Vec<usize> = self
            .pile
            .iter()
            .copied()
            .filter(|other| self.units.contains(other) != (*other == unit))
            .collect();
        if !units.is_empty() {
            self.choose(game, self.pile.clone(), units);
        }
    }
}

/// Skips the phases without any order to give, up to the next decision of a player.
///
/// Only movement exists for now, and the computer does not play yet.
pub fn next_decision(game: &mut Game) {
    while !game.battle.is_over() {
        let clock = game.battle.clock;
        if clock.phase == Phase::Movement && game.scenario.sides[clock.acting].control == Control::Human {
            game.viewer = clock.acting;
            return;
        }
        if game.battle.apply(&game.data, Order::EndPhase).is_err() {
            return;
        }
    }
}

/// How many units to take after another click on the same pile: all, then one less each time.
fn next_count(pile: usize, taken: usize) -> usize {
    if taken > 1 { taken - 1 } else { pile }
}

/// Turns clicks and keys into orders.
pub fn act(
    mut game: ResMut<Game>,
    pointed: Res<Pointed>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut end_asked: ResMut<EndAsked>,
    mut selection: ResMut<Selection>,
    mut counters: Query<&mut Counter>,
) {
    let button = end_asked.0;
    if button {
        end_asked.0 = false;
    }
    if (button || keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])) && !game.battle.is_over() {
        let game = &mut *game;
        if game.battle.apply(&game.data, Order::EndPhase).is_ok() {
            next_decision(game);
        }
        *selection = Selection::default();
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        *selection = Selection::default();
        return;
    }
    for (rank, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .enumerate()
    {
        if keys.just_pressed(key) {
            selection.toggle(&game, rank);
        }
    }
    let Some(hex) = pointed
        .hovered
        .filter(|_| buttons.just_pressed(MouseButton::Left))
    else {
        return;
    };
    if selection.reach.cost(hex).is_some() {
        let order = Order::Move {
            units: selection.units.clone(),
            to: hex,
        };
        let game = &mut *game;
        if let Ok(Event::Moved { units, path }) = game.battle.apply(&game.data, order) {
            for mut counter in &mut counters {
                if units.contains(&counter.unit) {
                    counter.way.extend(path.iter().skip(1));
                }
            }
            // Still chosen: the units can go on if they have points left.
            selection.choose(game, units.clone(), units);
            if selection.reach.stops().is_empty() {
                *selection = Selection::default();
            }
        }
        return;
    }
    let pile: Vec<usize> = (0..game.battle.units.len())
        .filter(|unit| {
            let there = &game.battle.units[*unit];
            there.hex == hex
                && there.side == game.battle.clock.acting
                && game.battle.movement_left(&game.data, *unit) > 0
        })
        .collect();
    let count = if pile == selection.pile {
        next_count(pile.len(), selection.units.len())
    } else {
        pile.len()
    };
    // From the top of the pile.
    let units = pile[pile.len() - count..].to_vec();
    selection.choose(&game, pile, units);
}

/// Lights up the hexagons within reach and draws the outline of the whole area.
pub fn show_reach(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    selection: Res<Selection>,
    shown: Query<Entity, With<Within>>,
) {
    for entity in &shown {
        commands.entity(entity).despawn();
    }
    if selection.reach.stops().is_empty() {
        return;
    }
    let shape = meshes.add(RegularPolygon::new(RADIUS - 0.5, 6));
    let light = materials.add(Color::srgba(1.0, 0.95, 0.6, 0.05));
    for hex in selection.reach.stops() {
        commands.spawn((
            Mesh2d(shape.clone()),
            MeshMaterial2d(light.clone()),
            Transform::from_translation(centre(*hex).extend(4.0))
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_6)),
            Within,
        ));
    }
    for (width, color, z) in [(6.0, SHADE, 6.0), (3.2, CHOSEN, 6.1)] {
        let line = meshes.add(Rectangle::new(RADIUS + width / 2.0, width));
        let material = materials.add(color);
        for (middle, along) in border(&selection.reach) {
            commands.spawn((
                Mesh2d(line.clone()),
                MeshMaterial2d(material.clone()),
                Transform::from_translation(middle.extend(z)).with_rotation(Quat::from_rotation_z(along)),
                Within,
            ));
        }
    }
}

/// The sides between the hexagons that can be crossed and the others: middle and direction.
fn border(reach: &Reach) -> Vec<(Vec2, f32)> {
    reach
        .crossed()
        .flat_map(|hex| {
            hex.neighbours()
                .filter(|other| !reach.crosses(*other))
                .map(move |other| {
                    let across = centre(other) - centre(hex);
                    (centre(hex) + across / 2.0, across.perp().to_angle())
                })
        })
        .collect()
}

/// Under the cursor: the way and its cost if the units can go there, a red cross if not.
pub fn preview(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    (selection, pointed, fonts): (Res<Selection>, Res<Pointed>, Res<Fonts>),
    shown: Query<Entity, With<Preview>>,
) {
    if !selection.is_changed() && !pointed.is_changed() {
        return;
    }
    for entity in &shown {
        commands.entity(entity).despawn();
    }
    let Some(hex) = pointed.hovered else {
        return;
    };
    let reach = &selection.reach;
    // The hexagon of the pile itself is neither possible nor forbidden.
    if selection.units.is_empty() || reach.path(hex).len() < 2 && reach.crosses(hex) {
        return;
    }
    let mut draw = |mesh: Mesh, color: Color, place: Transform| {
        commands.spawn((
            Mesh2d(meshes.add(mesh)),
            MeshMaterial2d(materials.add(color)),
            place,
            Preview,
        ));
    };
    let end = centre(hex);
    let Some(cost) = reach.cost(hex) else {
        let flat = Quat::from_rotation_z(std::f32::consts::FRAC_PI_6);
        draw(
            RegularPolygon::new(RADIUS - 0.5, 6).into(),
            FORBIDDEN.with_alpha(0.3),
            Transform::from_translation(end.extend(6.2)).with_rotation(flat),
        );
        for turn in [1.0, -1.0] {
            let turn = Quat::from_rotation_z(turn * std::f32::consts::FRAC_PI_4);
            draw(
                Rectangle::new(38.0, 6.0).into(),
                FORBIDDEN,
                Transform::from_translation(end.extend(24.0)).with_rotation(turn),
            );
        }
        return;
    };
    for pair in reach.path(hex).windows(2) {
        let (from, to) = (centre(pair[0]), centre(pair[1]));
        for (width, color, z) in [(8.0, SHADE, 6.3), (4.5, Color::WHITE, 6.4)] {
            draw(
                Capsule2d::new(width / 2.0, from.distance(to)).into(),
                color,
                Transform::from_translation(from.midpoint(to).extend(z)).with_rotation(
                    Quat::from_rotation_z((to - from).to_angle() + std::f32::consts::FRAC_PI_2),
                ),
            );
        }
    }
    draw(
        Circle::new(14.0).into(),
        Color::WHITE,
        Transform::from_translation(end.extend(24.0)),
    );
    draw(
        Circle::new(12.0).into(),
        POSSIBLE,
        Transform::from_translation(end.extend(24.1)),
    );
    commands.spawn((
        board::text(
            cost.to_string(),
            &fonts.bold,
            15.0,
            Color::WHITE,
            end.extend(24.2),
        ),
        Preview,
    ));
}

/// Brings the counters to their place, one hexagon after the other.
pub fn march(
    game: Res<Game>,
    selection: Res<Selection>,
    time: Res<Time>,
    mut counters: Query<(&mut Counter, &mut Transform)>,
) {
    for (mut counter, mut place) in &mut counters {
        let units = &game.battle.units;
        let hex = units[counter.unit].hex;
        let level = units[..counter.unit]
            .iter()
            .filter(|unit| unit.hex == hex)
            .count() as f32;
        let rest = centre(hex) + PILE_STEP * level;
        let Some(next) = counter.way.front().copied() else {
            let lift = if selection.units.contains(&counter.unit) {
                5.0
            } else {
                0.0
            };
            let to = rest.extend(10.0 + level + lift);
            if place.translation != to {
                place.translation = to;
            }
            continue;
        };
        let to = if counter.way.len() == 1 {
            rest
        } else {
            centre(next)
        };
        let at = place
            .translation
            .truncate()
            .move_towards(to, SPEED * time.delta_secs());
        place.translation = at.extend(22.0 + level);
        if at.distance(to) < 0.5 {
            counter.way.pop_front();
        }
    }
}

/// Outlines the chosen counters.
pub fn outline_chosen(
    selection: Res<Selection>,
    counters: Query<(&Counter, &Transform)>,
    mut gizmos: Gizmos,
) {
    for (_, place) in counters
        .iter()
        .filter(|(counter, _)| selection.units.contains(&counter.unit))
    {
        for margin in [1.0, 2.0, 3.0] {
            gizmos.rect_2d(place.translation.truncate(), Vec2::splat(CARD + margin), CHOSEN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::data::GameData;
    use lisiere_rules::map::parse_position;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The game without any window, at the first decision.
    fn app() -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&scenario);
        let mut game = Game {
            data,
            scenario,
            battle,
            viewer: 0,
        };
        next_decision(&mut game);
        let mut app = App::new();
        for unit in 0..game.battle.units.len() {
            app.world_mut().spawn(Counter {
                unit,
                way: VecDeque::new(),
            });
        }
        app.insert_resource(game)
            .init_resource::<Pointed>()
            .init_resource::<Selection>()
            .init_resource::<EndAsked>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, act);
        app
    }

    fn click(app: &mut App, position: &str) -> Vec<usize> {
        app.world_mut().resource_mut::<Pointed>().hovered = Some(at(position));
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.reset_all();
        buttons.press(MouseButton::Left);
        app.update();
        app.world().resource::<Selection>().units.clone()
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    }

    #[test]
    fn clicking_a_pile_goes_through_its_units() {
        let mut app = app();
        assert_eq!(click(&mut app, "B4"), [2, 3]);
        assert_eq!(click(&mut app, "B4"), [3], "the one on top");
        assert_eq!(click(&mut app, "B4"), [2, 3]);
        assert!(click(&mut app, "G5").is_empty(), "not our units");
        assert_eq!(click(&mut app, "C3"), [1]);
        press(&mut app, KeyCode::Escape);
        assert!(app.world().resource::<Selection>().units.is_empty());
    }

    #[test]
    fn any_part_of_a_pile_can_move() {
        let mut app = app();
        // A third unit joins the two others.
        app.world_mut().resource_mut::<Game>().battle.units[0].hex = at("B4");
        assert_eq!(click(&mut app, "B4"), [0, 2, 3]);
        assert_eq!(click(&mut app, "B4"), [2, 3]);
        assert_eq!(click(&mut app, "B4"), [3]);
        let mut toggled = |key| {
            press(&mut app, key);
            app.world().resource::<Selection>().units.clone()
        };
        assert_eq!(toggled(KeyCode::Digit3), [3], "the last one stays");
        assert_eq!(toggled(KeyCode::Digit1), [0, 3]);
        assert_eq!(toggled(KeyCode::Digit3), [0]);
        click(&mut app, "C5");
        let game = app.world().resource::<Game>();
        let hexes: Vec<_> = game.battle.units.iter().map(|unit| unit.hex).collect();
        assert_eq!((hexes[0], hexes[2], hexes[3]), (at("C5"), at("B4"), at("B4")));
    }

    #[test]
    fn the_outline_goes_around_the_area() {
        let app = app();
        let game = app.world().resource::<Game>();
        let reach = game.battle.reach(&game.data, &[1]).expect("reach");
        let border = border(&reach);
        // Each corner of a closed outline joins two sides, or four where areas touch.
        let mut corners: std::collections::HashMap<(i32, i32), u8> = std::collections::HashMap::new();
        for (middle, along) in &border {
            for end in [0.5, -0.5] {
                let corner = middle + Vec2::from_angle(*along) * RADIUS * end;
                *corners
                    .entry(((corner.x / 4.0).round() as i32, (corner.y / 4.0).round() as i32))
                    .or_default() += 1;
            }
        }
        assert!(border.len() > 6);
        assert!(corners.values().all(|sides| sides % 2 == 0), "{corners:?}");
    }

    #[test]
    fn a_second_click_moves_the_pile() {
        let mut app = app();
        click(&mut app, "B4");
        assert_eq!(click(&mut app, "C5"), [2, 3], "still chosen, to go on");
        let hexes: Vec<_> = app
            .world()
            .resource::<Game>()
            .battle
            .units
            .iter()
            .map(|unit| unit.hex)
            .collect();
        assert_eq!((hexes[2], hexes[3]), (at("C5"), at("C5")));
        let mut counters = app.world_mut().query::<&Counter>();
        let walking = counters
            .iter(app.world())
            .filter(|counter| !counter.way.is_empty())
            .count();
        assert_eq!(walking, 2);
    }

    #[test]
    fn ending_the_phase_leads_to_the_next_decision() {
        let mut app = app();
        for turn in 1..=6 {
            let battle = &app.world().resource::<Game>().battle;
            assert_eq!((battle.clock.turn, battle.clock.acting), (turn, 0));
            press(&mut app, KeyCode::Enter);
        }
        assert!(app.world().resource::<Game>().battle.is_over());
        press(&mut app, KeyCode::Enter);
    }
}
