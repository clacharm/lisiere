//! The panel on the right: scenario, clock, and what the player points at.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::battle::{Refusal, State};
use lisiere_rules::computer::Level;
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
const NEWS: Color = Color::srgb_u8(0xa8, 0x32, 0x2a);
const TAKEN: Color = Color::srgb_u8(0xff, 0xd8, 0x3d);

/// The text about the hexagon pointed at.
#[derive(Debug, Component)]
pub struct Details;

/// The texts that follow the battle.
#[derive(Debug, Component)]
pub enum Live {
    /// Turn, side and phase.
    Clock,
    /// On the button that ends the phase.
    End,
    /// The name of a side and how many units it has left.
    Side(usize),
    /// What has just happened.
    News,
}

/// The introduction, hidden to leave room for a pile or for the news.
#[derive(Debug, Component)]
pub struct Briefing;

/// The units of the chosen pile, to take or leave.
#[derive(Debug, Component)]
pub struct PileList;

/// The button that ends the phase.
#[derive(Debug, Component)]
pub struct EndButton;

/// A button that sets the level of the computer.
#[derive(Debug, Component)]
pub struct LevelButton(Level);

/// How to play, hidden to leave room for the news.
#[derive(Debug, Component)]
pub struct Help;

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
                row_gap: px(11),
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
            panel.spawn((write(clock(&game), &fonts.bold, 16.0, INK), Live::Clock));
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
                children![(
                    write(
                        texts::end_phase(game.battle.clock.phase),
                        &fonts.bold,
                        15.0,
                        PAPER
                    ),
                    Live::End,
                )],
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
                let color = crate::board::color(game.data.nations[&side.nation].color).darker(0.35);
                panel.spawn((
                    write(side_text(&game, number), &fonts.bold, 14.0, color),
                    Live::Side(number),
                ));
            }
            panel
                .spawn(Node {
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(write(texts::LEVEL.into(), &fonts.medium, 14.0, INK));
                    for level in Level::ALL {
                        row.spawn((
                            Button,
                            LevelButton(level),
                            Node {
                                padding: UiRect::axes(px(8), px(3)),
                                border: UiRect::all(px(1.5)),
                                border_radius: BorderRadius::all(px(4)),
                                ..default()
                            },
                            BackgroundColor(level_color(&game, level)),
                            BorderColor::all(FADED),
                            observe(move |_: On<Activate>, mut game: ResMut<Game>| game.level = level),
                            children![write(level.to_string(), &fonts.bold, 13.0, INK)],
                        ));
                    }
                });
            panel.spawn((
                Node {
                    height: px(1),
                    ..default()
                },
                BackgroundColor(FADED),
            ));
            panel.spawn((
                write(String::new(), &fonts.bold, 15.0, NEWS),
                Node {
                    display: Display::None,
                    ..default()
                },
                Live::News,
            ));
            panel.spawn((
                write(texts::NOTHING_CHOSEN.into(), &fonts.medium, 15.0, INK),
                Details,
            ));
            panel.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });
            for text in [texts::COUNTER_LEGEND, texts::HELP] {
                panel.spawn((write(text.into(), &fonts.medium, 13.0, FADED), Help));
            }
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
        briefing.display = if game.news.is_empty() {
            Display::Flex
        } else {
            Display::None
        };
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
    let phase = game.battle.clock.phase;
    commands.entity(list).with_children(|rows| {
        rows.spawn(write(texts::who(phase), INK));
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
                children![write(texts::pile_row(rank + 1, kind, phase, left, taken), ink)],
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

/// Hides the help when there is news.
pub fn make_room(game: Res<Game>, mut help: Query<&mut Node, With<Help>>) {
    for mut node in &mut help {
        node.display = if game.news.is_empty() {
            Display::Flex
        } else {
            Display::None
        };
    }
}

/// Keeps the turn, the sides and the news up to date, and removes the button at the end.
pub fn follow_clock(
    game: Res<Game>,
    mut lines: Query<(&Live, &mut Text, &mut Node)>,
    mut button: Single<&mut Node, (With<EndButton>, Without<Live>)>,
    mut levels: Query<(&LevelButton, &mut BackgroundColor)>,
) {
    for (button, mut color) in &mut levels {
        color.0 = level_color(&game, button.0);
    }
    for (live, mut text, mut node) in &mut lines {
        text.0 = match live {
            Live::Clock => clock(&game),
            Live::End => texts::end_phase(game.battle.clock.phase),
            Live::Side(number) => side_text(&game, *number),
            Live::News => game.news.join("\n"),
        };
        node.display = if text.0.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
    }
    button.display = if game.battle.is_over() || !play::player_acts(&game) {
        Display::None
    } else {
        Display::Flex
    };
}

fn level_color(game: &Game, level: Level) -> Color {
    if game.level == level { TAKEN } else { PAPER }
}

fn side_text(game: &Game, number: usize) -> String {
    let side = &game.scenario.sides[number];
    let units = game.battle.units.iter();
    let left = units.filter(|unit| {
        unit.side == number && unit.state != State::Lost && game.battle.sees(game.viewer, unit)
    });
    texts::side(&side.name.fr, side.control, left.count())
}

fn clock(game: &Game) -> String {
    let clock = game.battle.clock;
    if game.battle.is_over() {
        let own = game.battle.teams[game.viewer];
        let won = game.battle.attackers_won() == Some(own == game.battle.attacker);
        let objectives = &game.battle.objectives;
        let held = objectives.iter().filter(|(_, holder)| *holder == Some(own));
        texts::over(won, held.count(), objectives.len())
    } else if !play::player_acts(game) {
        let side = &game.scenario.sides[clock.acting].name.fr;
        texts::clock(clock, game.battle.turns, side) + "\n" + texts::COMPUTER_PLAYS
    } else {
        let ready = play::ready(game).values().map(Vec::len).sum();
        let side = &game.scenario.sides[clock.acting].name.fr;
        texts::clock(clock, game.battle.turns, side) + "\n" + &texts::ready(ready, clock.phase)
    }
}

fn description(game: &Game, selection: &Selection, hex: Hex) -> String {
    let mut parts = Vec::new();
    if let (Some(name), Some(key)) = (position_name(hex), game.map().terrain(hex)) {
        parts.push(texts::terrain(&name, &game.data.terrains[key]));
    }
    for objective in &game.scenario.objectives {
        if parse_position(&objective.at) == Some(hex) {
            let own = Some(game.battle.teams[game.viewer]);
            let held = game.battle.objectives.contains(&(hex, own));
            parts.push(texts::objective(&objective.name.fr, held));
        }
    }
    if let Some((units, shot)) = selection.targets.get(&hex) {
        let mut lines = vec![texts::shot(units.len())];
        for threat in shot {
            let kind = &game.data.units[&game.battle.units[threat.unit].kind];
            lines.push(texts::threat(kind, *threat));
        }
        parts.push(lines.join("\n"));
    } else if let Some(cost) = selection.reach.cost(hex) {
        let mut there = game.battle.seen_at(game.viewer, hex);
        parts.push(if there.any(|unit| unit.side != game.viewer) {
            texts::ASSAULT.into()
        } else {
            texts::arrival(cost)
        });
    } else if !selection.units.is_empty() {
        let own = game.battle.units[selection.units[0]].hex;
        let why = if texts::on_foot(game.battle.clock.phase) {
            Some(game.battle.obstacle(&selection.units, hex))
        } else {
            let refusal = game.battle.aim(&game.data, &selection.units, hex).err();
            refusal.filter(|why| *why != Refusal::NoTarget)
        };
        if let Some(why) = why.filter(|_| hex != own) {
            parts.push(texts::forbidden(why));
        }
    }
    // The targets have just been listed with their chances.
    if selection.targets.contains_key(&hex) {
        return parts.join("\n\n");
    }
    let mut side = None;
    let mut units = Vec::new();
    for unit in game.battle.seen_at(game.viewer, hex) {
        if side.replace(unit.side) != Some(unit.side) {
            units.push(game.scenario.sides[unit.side].name.fr.clone());
        }
        let kind = &game.data.units[&unit.kind];
        let left = kind.movement.saturating_sub(unit.spent);
        units.push(texts::unit(kind, unit, left));
    }
    if !units.is_empty() {
        parts.push(units.join("\n"));
    }
    parts.join("\n\n")
}
