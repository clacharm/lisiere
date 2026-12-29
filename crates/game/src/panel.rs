//! The panel on the right: scenario, clock, and what the player points at.

use bevy::prelude::*;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{parse_position, position_name};

use crate::view::Pointed;
use crate::{Fonts, Game, texts};

/// Width of the panel, in logical pixels.
pub const WIDTH: f32 = 310.0;

const PAPER: Color = Color::srgb_u8(0xee, 0xe5, 0xcc);
const INK: Color = Color::srgb_u8(0x33, 0x2e, 0x26);
const FADED: Color = Color::srgb_u8(0x75, 0x6b, 0x55);

/// The text about the hexagon pointed at.
#[derive(Debug, Component)]
pub struct Details;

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
    let clock = game.battle.clock;
    let acting = &scenario.sides[clock.acting].name.fr;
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
            panel.spawn(write(scenario.briefing.fr.clone(), &fonts.medium, 14.0, INK));
            panel.spawn(write(
                texts::clock(clock, scenario.turns, acting),
                &fonts.bold,
                16.0,
                INK,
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

/// Describes the hexagon under the cursor, or else the one clicked.
pub fn describe(game: Res<Game>, pointed: Res<Pointed>, mut details: Single<&mut Text, With<Details>>) {
    if pointed.is_changed() {
        let hex = pointed.hovered.or(pointed.chosen);
        details.0 = hex.map_or_else(|| texts::NOTHING_CHOSEN.into(), |hex| description(&game, hex));
    }
}

fn description(game: &Game, hex: Hex) -> String {
    let mut parts = Vec::new();
    if let (Some(name), Some(key)) = (position_name(hex), game.map().terrain(hex)) {
        parts.push(texts::terrain(&name, &game.data.terrains[key]));
    }
    for objective in &game.scenario.objectives {
        if parse_position(&objective.at) == Some(hex) {
            parts.push(texts::objective(&objective.name.fr));
        }
    }
    for unit in game.battle.seen_at(game.viewer, hex) {
        parts.push(texts::unit(
            &game.data.units[&unit.kind],
            &game.scenario.sides[unit.side].name.fr,
        ));
    }
    parts.join("\n\n")
}
