//! The panel on the right: scenario, clock, and what the player points at.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{parse_position, position_name};

use crate::play::{EndAsked, Selection};
use crate::view::Pointed;
use crate::{Fonts, Game, play, texts};

/// Width of the panel, in logical pixels.
pub const WIDTH: f32 = 310.0;

const PAPER: Color = Color::srgb_u8(0xee, 0xe5, 0xcc);
const INK: Color = Color::srgb_u8(0x33, 0x2e, 0x26);
const FADED: Color = Color::srgb_u8(0x75, 0x6b, 0x55);
const TAKEN: Color = Color::srgb_u8(0xff, 0xd8, 0x3d);

/// The text about the hexagon pointed at.
#[derive(Debug, Component)]
pub struct Details;

/// The text about the turn.
#[derive(Debug, Component)]
pub struct ClockText;

/// The introduction, hidden while a pile is chosen to leave room for its units.
#[derive(Debug, Component)]
pub struct Briefing;

/// The units of the chosen pile, to take or leave.
#[derive(Debug, Component)]
pub struct PileList;

/// The button that ends the phase.
#[derive(Debug, Component)]
pub struct EndButton;

/// Builds the panel once, when the window opens.
pub fn build(mut commands: Commands, game: Res<Game>, fonts: Res<Fonts>) {
    let scenario = &game.scenario;
    let write = |text: String, font: &Handle<Font>, size: f32, color: Color| {
        let font = TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        };
        (Text::new(text), font, TextColor(color))
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                width: px(WIDTH),
                height: percent(100),
                padding: UiRect::all(px(22)),
                border: UiRect::left(px(2)),
                flex_direction: FlexDirection::Column,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(FADED),
        ))
        .with_children(|panel| {
            panel.spawn(write(scenario.name.fr.clone(), &fonts.title, 25.0, INK));
            panel.spawn((
                write(scenario.briefing.fr.clone(), &fonts.medium, 14.0, INK),
                Briefing,
            ));
            panel.spawn((write(clock(&game), &fonts.bold, 16.0, INK), ClockText));
            panel.spawn((
                Button,
                EndButton,
                Node {
                    padding: UiRect::axes(px(14), px(9)),
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(INK),
                observe(|_: On<Activate>, mut asked: ResMut<EndAsked>| asked.0 = true),
                children![write(texts::END_PHASE.into(), &fonts.bold, 15.0, PAPER)],
            ));
            panel.spawn((
                PileList,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    display: Display::None,
                    ..default()
                },
            ));
            for (number, side) in scenario.sides.iter().enumerate() {
                let units = game
                    .battle
                    .units
                    .iter()
                    .filter(|unit| unit.side == number)
                    .count();
                let color = crate::board::color(game.data.nations[&side.nation].color).darker(0.35);
                panel.spawn(write(
                    texts::side(&side.name.fr, side.control, units),
                    &fonts.bold,
                    14.0,
                    color,
                ));
            }
            panel.spawn((
                Node {
                    height: px(1),
                    ..default()
                },
                BackgroundColor(FADED),
            ));
            panel.spawn((
                write(texts::NOTHING_CHOSEN.into(), &fonts.medium, 15.0, INK),
                Details,
            ));
            panel.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            panel.spawn(write(texts::COUNTER_LEGEND.into(), &fonts.medium, 13.0, FADED));
            panel.spawn(write(texts::HELP.into(), &fonts.medium, 13.0, FADED));
        });
}

/// Lists the units of the chosen pile: a click takes one or leaves it behind.
pub fn list_pile(
    mut commands: Commands,
    game: Res<Game>,
    selection: Res<Selection>,
    fonts: Res<Fonts>,
    list: Single<(Entity, &mut Node), With<PileList>>,
    mut briefing: Single<&mut Node, (With<Briefing>, Without<PileList>)>,
) {
    let (list, mut node) = list.into_inner();
    commands.entity(list).despawn_children();
    if selection.pile.len() < 2 {
        node.display = Display::None;
        briefing.display = Display::Flex;
        return;
    }
    node.display = Display::Flex;
    briefing.display = Display::None;
    let write = |text: String, color: Color| {
        let font = TextFont {
            font: fonts.bold.clone().into(),
            font_size: FontSize::Px(14.0),
            ..default()
        };
        (Text::new(text), font, TextColor(color))
    };
    commands.entity(list).with_children(|rows| {
        rows.spawn(write(texts::WHO_MOVES.into(), INK));
        for (rank, unit) in selection.pile.iter().enumerate() {
            let taken = selection.units.contains(unit);
            let kind = &game.data.units[&game.battle.units[*unit].kind];
            let left = game.battle.movement_left(&game.data, *unit);
            let (back, ink) = if taken { (TAKEN, INK) } else { (PAPER, FADED) };
            rows.spawn((
                Button,
                Node {
                    padding: UiRect::axes(px(10), px(5)),
                    border: UiRect::all(px(1.5)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(back),
                BorderColor::all(FADED),
                observe(
                    move |_: On<Activate>, game: Res<Game>, mut selection: ResMut<Selection>| {
                        selection.toggle(&game, rank);
                    },
                ),
                children![write(texts::pile_row(rank + 1, kind, left, taken), ink)],
            ));
        }
    });
}

/// Describes the hexagon under the cursor, or else the one clicked.
pub fn describe(
    game: Res<Game>,
    pointed: Res<Pointed>,
    selection: Res<Selection>,
    mut details: Single<&mut Text, With<Details>>,
) {
    if pointed.is_changed() || game.is_changed() || selection.is_changed() {
        let hex = pointed.hovered.or(pointed.chosen);
        details.0 = hex.map_or_else(
            || texts::NOTHING_CHOSEN.into(),
            |hex| description(&game, &selection, hex),
        );
    }
}

/// Keeps the turn up to date, and removes the button at the end of the battle.
pub fn follow_clock(
    game: Res<Game>,
    mut text: Single<&mut Text, With<ClockText>>,
    mut button: Single<&mut Node, With<EndButton>>,
) {
    text.0 = clock(&game);
    if game.battle.is_over() {
        button.display = Display::None;
    }
}

fn clock(game: &Game) -> String {
    let clock = game.battle.clock;
    if game.battle.is_over() {
        texts::over(game.battle.turns)
    } else {
        let ready = play::ready(game).values().map(Vec::len).sum();
        let side = &game.scenario.sides[clock.acting].name.fr;
        texts::clock(clock, game.battle.turns, side) + "\n" + &texts::ready(ready)
    }
}

fn description(game: &Game, selection: &Selection, hex: Hex) -> String {
    let mut parts = Vec::new();
    if let (Some(name), Some(key)) = (position_name(hex), game.map().terrain(hex)) {
        parts.push(texts::terrain(&name, &game.data.terrains[key]));
    }
    for objective in &game.scenario.objectives {
        if parse_position(&objective.at) == Some(hex) {
            parts.push(texts::objective(&objective.name.fr));
        }
    }
    if let Some(cost) = selection.reach.cost(hex) {
        parts.push(texts::arrival(cost));
    } else if !selection.units.is_empty() {
        let own = game.battle.units[selection.units[0]].hex;
        if hex != own {
            parts.push(texts::forbidden(game.battle.obstacle(&selection.units, hex)));
        }
    }
    let mut side = None;
    let mut units = Vec::new();
    for unit in game.battle.seen_at(game.viewer, hex) {
        if side.replace(unit.side) != Some(unit.side) {
            units.push(game.scenario.sides[unit.side].name.fr.clone());
        }
        let kind = &game.data.units[&unit.kind];
        let left = kind.movement.saturating_sub(unit.spent);
        units.push(texts::unit(kind, left));
    }
    if !units.is_empty() {
        parts.push(units.join("\n"));
    }
    parts.join("\n\n")
}
