//! The panel on the right: one card for each question a player asks.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::battle::{BattleUnit, Refusal, State};
use lisiere_rules::computer::Level;
use lisiere_rules::data::Control;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{parse_position, position_name};

use crate::play::{EndAsked, Selection};
use crate::view::Pointed;
use crate::{Fonts, Game, play, texts};

/// Width of the panel, in logical pixels.
pub const WIDTH: f32 = 310.0;

const PAPER: Color = Color::srgb_u8(0xdf, 0xd4, 0xb6);
const SHEET: Color = Color::srgb_u8(0xf8, 0xf2, 0xe1);
const INK: Color = Color::srgb_u8(0x33, 0x2e, 0x26);
const FADED: Color = Color::srgb_u8(0x75, 0x6b, 0x55);
const LINE: Color = Color::srgb_u8(0xc9, 0xbc, 0x9a);
const RED: Color = Color::srgb_u8(0xa8, 0x32, 0x2a);
const GREEN: Color = Color::srgb_u8(0x2a, 0x6b, 0x34);
const TAKEN: Color = Color::srgb_u8(0xff, 0xd8, 0x3d);

/// The cards, from top to bottom. Each one hides when it has nothing to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum Card {
    /// Whose turn it is, what to do now, and the button to go on.
    Turn,
    /// The sides, the objectives and the level of the computer.
    Sides,
    /// How to play.
    Help,
    /// The story, before the first shot.
    Briefing,
    /// What has just happened.
    News,
    /// The units of the chosen pile, to take or leave.
    Pile,
    /// The hexagon pointed at, with its units.
    Place,
}

/// The part of a card that changes.
#[derive(Debug, Component)]
pub struct Body(Card);

/// Whether the player is reading the help.
#[derive(Debug, Default, Resource)]
pub struct HelpOpen(pub bool);

/// Writes with the fonts of the game.
struct Pen<'a>(&'a Fonts);

impl Pen<'_> {
    fn write(
        &self,
        text: impl Into<String>,
        font: &Handle<Font>,
        size: f32,
        color: Color,
    ) -> (Text, TextFont, TextColor) {
        let font = TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        };
        (Text::new(text), font, TextColor(color))
    }

    fn bold(&self, text: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
        self.write(text, &self.0.bold, size, color)
    }

    fn plain(&self, text: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
        self.write(text, &self.0.medium, size, color)
    }
}

/// A line with its first item on the left and its last one on the right.
fn spread() -> Node {
    Node {
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        column_gap: px(6),
        ..default()
    }
}

fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        ..default()
    }
}

/// Builds the panel once, when the window opens. The cards are filled afterwards.
pub fn build(mut commands: Commands, game: Res<Game>, fonts: Res<Fonts>) {
    let pen = Pen(&fonts);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                width: px(WIDTH),
                height: percent(100),
                padding: UiRect::all(px(12)),
                border: UiRect::left(px(2)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PAPER),
            BorderColor::all(FADED),
        ))
        .with_children(|panel| {
            panel.spawn(spread()).with_children(|row| {
                row.spawn(pen.write(game.scenario.name.fr.clone(), &fonts.title, 18.0, INK));
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(px(9), px(3)),
                        border: UiRect::all(px(1.5)),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BorderColor::all(FADED),
                    observe(|_: On<Activate>, mut open: ResMut<HelpOpen>| open.0 = !open.0),
                    children![pen.bold("?", 14.0, INK)],
                ));
            });
            for card in [
                Card::Turn,
                Card::Sides,
                Card::Help,
                Card::Briefing,
                Card::News,
                Card::Pile,
                Card::Place,
            ] {
                panel
                    .spawn((
                        card,
                        Node {
                            padding: UiRect::axes(px(11), px(9)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(6)),
                            flex_shrink: 0.0,
                            ..column(5.0)
                        },
                        BackgroundColor(SHEET),
                        BorderColor::all(LINE),
                    ))
                    .with_children(|sheet| {
                        // Long lists are tighter: everything must fit in the window.
                        let gap = match card {
                            Card::News => 1.0,
                            Card::Place => 3.0,
                            _ => 5.0,
                        };
                        if let Some(title) = texts::card(card) {
                            sheet.spawn(pen.bold(title, 11.0, FADED));
                        }
                        let mut body = sheet.spawn((Body(card), column(gap)));
                        body.with_children(|body| match card {
                            Card::Help => {
                                for (what, how) in texts::HELP {
                                    body.spawn(column(0.0)).with_children(|line| {
                                        line.spawn(pen.bold(*what, 13.0, INK));
                                        line.spawn(pen.plain(*how, 13.0, FADED));
                                    });
                                }
                            }
                            Card::Briefing => {
                                body.spawn(pen.plain(game.scenario.briefing.fr.clone(), 14.0, INK));
                                body.spawn(pen.plain(texts::NOTHING_CHOSEN, 13.0, FADED));
                            }
                            _ => {}
                        });
                    });
            }
        });
}

/// Opens and closes the help with a key.
pub fn ask_help(keys: Res<ButtonInput<KeyCode>>, mut open: ResMut<HelpOpen>) {
    if keys.just_pressed(KeyCode::F1) {
        open.0 = !open.0;
    }
}

/// Shows only the cards that have something to say.
pub fn arrange(
    game: Res<Game>,
    pointed: Res<Pointed>,
    selection: Res<Selection>,
    help: Res<HelpOpen>,
    mut cards: Query<(&Card, &mut Node)>,
) {
    let place = pointed.hovered.or(pointed.chosen).is_some();
    let pile = selection.pile.len() > 1;
    for (card, mut node) in &mut cards {
        let shown = match card {
            Card::Turn | Card::Sides => true,
            Card::Help => help.0,
            Card::Briefing => !help.0 && !place && !pile && game.news.is_empty(),
            // Someone who chooses units has read them.
            Card::News => !help.0 && !pile && !game.news.is_empty(),
            Card::Pile => !help.0 && pile,
            Card::Place => !help.0 && place,
        };
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// Fills a card again.
fn refill(
    commands: &mut Commands,
    bodies: &Query<(Entity, &Body)>,
    card: Card,
    write: impl FnOnce(&mut ChildSpawnerCommands),
) {
    if let Some((body, _)) = bodies.iter().find(|(_, body)| body.0 == card) {
        commands.entity(body).despawn_children().with_children(write);
    }
}

/// Keeps the turn, the sides and the news up to date.
pub fn follow_battle(
    mut commands: Commands,
    game: Res<Game>,
    fonts: Res<Fonts>,
    bodies: Query<(Entity, &Body)>,
) {
    let pen = Pen(&fonts);
    refill(&mut commands, &bodies, Card::Turn, |body| turn(body, &pen, &game));
    refill(&mut commands, &bodies, Card::Sides, |body| {
        sides(body, &pen, &game)
    });
    refill(&mut commands, &bodies, Card::News, |body| {
        for line in &game.news {
            // Titles end with a colon, and what follows is set back.
            if line.ends_with(':') {
                body.spawn(pen.bold(line.clone(), 13.0, RED));
            } else {
                body.spawn(pen.plain(line.clone(), 13.0, INK));
            }
        }
    });
}

fn side_color(game: &Game, side: usize) -> Color {
    let nation = &game.scenario.sides[side].nation;
    crate::board::color(game.data.nations[nation].color).darker(0.35)
}

/// How many objectives the player's team holds.
fn held(game: &Game) -> usize {
    let own = Some(game.battle.teams[game.viewer]);
    let objectives = game.battle.objectives.iter();
    objectives.filter(|(_, holder)| *holder == own).count()
}

fn turn(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game) {
    let clock = game.battle.clock;
    let turns = game.battle.turns;
    if game.battle.is_over() {
        let attacks = game.battle.teams[game.viewer] == game.battle.attacker;
        let won = game.battle.attackers_won() == Some(attacks);
        let (text, color) = if won {
            (texts::WON, GREEN)
        } else {
            (texts::LOST, RED)
        };
        body.spawn(pen.bold(text, 24.0, color));
        body.spawn(pen.plain(texts::held(held(game), game.battle.objectives.len()), 14.0, INK));
        return;
    }
    body.spawn(spread()).with_children(|row| {
        row.spawn(pen.bold(texts::turn(clock.turn, turns), 13.0, INK));
        let side = &game.scenario.sides[clock.acting].name.fr;
        row.spawn(pen.bold(side.clone(), 13.0, side_color(game, clock.acting)));
    });
    // One mark for each turn, filled up to this one.
    body.spawn(Node {
        column_gap: px(3),
        ..default()
    })
    .with_children(|row| {
        for turn in 1..=turns {
            row.spawn((
                Node {
                    height: px(4),
                    flex_grow: 1.0,
                    ..default()
                },
                BackgroundColor(if turn <= clock.turn { INK } else { LINE }),
            ));
        }
    });
    body.spawn(pen.bold(clock.phase.to_string(), 19.0, INK));
    if !play::player_acts(game) {
        body.spawn(pen.plain(texts::COMPUTER_PLAYS, 14.0, FADED));
        return;
    }
    let ready = play::ready(game).values().map(Vec::len).sum();
    body.spawn(pen.plain(texts::ready(ready, clock.phase), 14.0, GREEN));
    body.spawn((
        Button,
        Node {
            padding: UiRect::axes(px(14), px(8)),
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(4)),
            ..default()
        },
        BackgroundColor(INK),
        observe(|_: On<Activate>, mut asked: ResMut<EndAsked>| asked.0 = true),
        children![pen.bold(texts::end_phase(clock.phase), 14.0, SHEET)],
    ));
}

fn sides(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game) {
    for (number, side) in game.scenario.sides.iter().enumerate() {
        let units = game.battle.units.iter();
        let left = units.filter(|unit| {
            unit.side == number && unit.state != State::Lost && game.battle.sees(game.viewer, unit)
        });
        let count = texts::units(left.count(), side.control == Control::Human);
        let color = side_color(game, number);
        body.spawn(spread()).with_children(|row| {
            row.spawn(pen.bold(side.name.fr.clone(), 14.0, color));
            row.spawn(pen.plain(count, 13.0, INK));
        });
    }
    body.spawn(spread()).with_children(|row| {
        row.spawn(pen.plain(texts::OBJECTIVES, 13.0, INK));
        let count = format!("{} / {}", held(game), game.battle.objectives.len());
        row.spawn(pen.bold(count, 14.0, INK));
    });
    body.spawn(spread()).with_children(|row| {
        row.spawn(pen.plain(texts::LEVEL, 13.0, INK));
        for level in Level::ALL {
            let back = if game.level == level { TAKEN } else { SHEET };
            row.spawn((
                Button,
                Node {
                    padding: UiRect::axes(px(7), px(2)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(4)),
                    ..default()
                },
                BackgroundColor(back),
                BorderColor::all(FADED),
                observe(move |_: On<Activate>, mut game: ResMut<Game>| game.level = level),
                children![pen.bold(level.to_string(), 12.0, INK)],
            ));
        }
    });
}

/// Lists the units of the chosen pile: a click takes one or leaves it behind.
pub fn list_pile(
    mut commands: Commands,
    game: Res<Game>,
    selection: Res<Selection>,
    fonts: Res<Fonts>,
    bodies: Query<(Entity, &Body)>,
) {
    let pen = Pen(&fonts);
    let phase = game.battle.clock.phase;
    refill(&mut commands, &bodies, Card::Pile, |body| {
        body.spawn(pen.plain(texts::who(phase), 13.0, FADED));
        for (rank, unit) in selection.pile.iter().enumerate() {
            let taken = selection.units.contains(unit);
            let kind = &game.data.units[&game.battle.units[*unit].kind];
            let left = game.battle.movement_left(&game.data, *unit);
            let (back, ink) = if taken { (TAKEN, INK) } else { (SHEET, FADED) };
            body.spawn((
                Button,
                Node {
                    padding: UiRect::axes(px(9), px(4)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(4)),
                    ..spread()
                },
                BackgroundColor(back),
                BorderColor::all(FADED),
                observe(
                    move |_: On<Activate>, game: Res<Game>, mut selection: ResMut<Selection>| {
                        selection.toggle(&game, rank);
                    },
                ),
                children![
                    pen.bold(format!("{}. {}", rank + 1, kind.name.fr), 13.0, ink),
                    pen.plain(texts::choice(kind, phase, left, taken), 12.0, ink),
                ],
            ));
        }
    });
}

/// Describes the hexagon under the cursor, or else the one clicked.
pub fn describe(
    mut commands: Commands,
    game: Res<Game>,
    pointed: Res<Pointed>,
    selection: Res<Selection>,
    fonts: Res<Fonts>,
    bodies: Query<(Entity, &Body)>,
) {
    if !(pointed.is_changed() || game.is_changed() || selection.is_changed()) {
        return;
    }
    let pen = Pen(&fonts);
    refill(&mut commands, &bodies, Card::Place, |body| {
        if let Some(hex) = pointed.hovered.or(pointed.chosen) {
            place(body, &pen, &game, &selection, hex);
        }
    });
}

fn place(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, selection: &Selection, hex: Hex) {
    if let (Some(name), Some(key)) = (position_name(hex), game.map().terrain(hex)) {
        let terrain = &game.data.terrains[key];
        body.spawn(spread()).with_children(|row| {
            row.spawn(pen.bold(terrain.name.fr.clone(), 16.0, INK));
            row.spawn(pen.bold(name, 16.0, FADED));
        });
        body.spawn(spread()).with_children(|row| {
            for (label, value) in texts::terrain(terrain) {
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(2), px(3)),
                        border_radius: BorderRadius::all(px(4)),
                        ..column(0.0)
                    },
                    BackgroundColor(PAPER),
                    children![pen.bold(value, 15.0, INK), pen.plain(label, 11.0, FADED)],
                ));
            }
        });
    }
    for objective in &game.scenario.objectives {
        if parse_position(&objective.at) == Some(hex) {
            let own = Some(game.battle.teams[game.viewer]);
            let held = game.battle.objectives.contains(&(hex, own));
            let color = if held { GREEN } else { RED };
            body.spawn(pen.bold(texts::objective(&objective.name.fr, held), 13.0, color));
        }
    }
    let targets = selection.targets.get(&hex);
    if let Some((text, possible)) = possible(game, selection, hex) {
        body.spawn(pen.bold(text, 13.0, if possible { GREEN } else { RED }));
    }
    if let Some((_, threats)) = targets {
        for threat in threats {
            let kind = &game.data.units[&game.battle.units[threat.unit].kind];
            body.spawn(spread()).with_children(|row| {
                row.spawn(pen.plain(kind.name.fr.clone(), 13.0, INK));
                row.spawn(pen.bold(format!("{} %", threat.chance), 18.0, INK));
                row.spawn(pen.plain(texts::losses(threat.worst), 12.0, FADED));
            });
        }
        // The targets have just been listed with their chances.
        return;
    }
    units(body, pen, game, hex);
}

/// What a click on the hexagon would do with the chosen units, or why it is impossible.
fn possible(game: &Game, selection: &Selection, hex: Hex) -> Option<(String, bool)> {
    if let Some((units, _)) = selection.targets.get(&hex) {
        return Some((texts::shot(units.len()), true));
    }
    if let Some(cost) = selection.reach.cost(hex) {
        let mut there = game.battle.seen_at(game.viewer, hex);
        let assault = there.any(|unit| unit.side != game.viewer);
        let text = if assault {
            texts::ASSAULT.into()
        } else {
            texts::arrival(cost)
        };
        return Some((text, true));
    }
    let first = *selection.units.first()?;
    if game.battle.units[first].hex == hex {
        return None;
    }
    let why = if texts::on_foot(game.battle.clock.phase) {
        game.battle.obstacle(&selection.units, hex)
    } else {
        let refusal = game.battle.aim(&game.data, &selection.units, hex).err();
        refusal.filter(|why| *why != Refusal::NoTarget)?
    };
    Some((texts::forbidden(why), false))
}

/// The units of a hexagon, as a table: the names of the columns only once.
fn units(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, hex: Hex) {
    let there: Vec<&BattleUnit> = game.battle.seen_at(game.viewer, hex).collect();
    let Some(first) = there.first() else {
        return;
    };
    body.spawn((
        Node {
            height: px(1),
            ..default()
        },
        BackgroundColor(LINE),
    ));
    let cells = |body: &mut ChildSpawnerCommands, texts: Vec<(Text, TextFont, TextColor)>| {
        body.spawn(Node::default()).with_children(|row| {
            for text in texts {
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        ..default()
                    },
                    children![text],
                ));
            }
        });
    };
    let side = &game.scenario.sides[first.side].name.fr;
    body.spawn(pen.bold(side.clone(), 13.0, side_color(game, first.side)));
    let titles = texts::COLUMNS.map(|title| pen.plain(title, 11.0, FADED));
    cells(body, titles.to_vec());
    for unit in there {
        let kind = &game.data.units[&unit.kind];
        body.spawn(column(0.0)).with_children(|body| {
            body.spawn(spread()).with_children(|row| {
                row.spawn(pen.bold(kind.name.fr.clone(), 13.0, INK));
                if unit.state == State::Broken {
                    row.spawn(pen.bold(texts::BROKEN, 12.0, RED));
                } else if !unit.spotted {
                    row.spawn(pen.bold(texts::HIDDEN, 12.0, GREEN));
                }
            });
            let points = kind.movement.saturating_sub(unit.spent);
            let values = texts::values(kind, unit, points).into_iter().enumerate();
            let hurt = unit.left < kind.strength;
            let values = values.map(|(rank, value)| {
                let color = if hurt && rank < 2 { RED } else { INK };
                pen.plain(value, 14.0, color)
            });
            cells(body, values.collect());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    /// The panel with the cursor on G5, where the enemy holds a house.
    fn app() -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut app = App::new();
        app.insert_resource(Game {
            data,
            scenario,
            battle,
            viewer: 0,
            level: Level::Normal,
            news: Vec::new(),
        })
        .insert_resource(Fonts {
            title: Handle::default(),
            bold: Handle::default(),
            medium: Handle::default(),
        })
        .insert_resource(Pointed {
            hovered: parse_position("G5"),
            chosen: None,
            frozen: true,
        })
        .init_resource::<Selection>()
        .init_resource::<HelpOpen>()
        .init_resource::<EndAsked>()
        .add_systems(Startup, build)
        .add_systems(Update, (describe, list_pile, follow_battle, arrange).chain());
        app
    }

    fn shown(app: &mut App) -> Vec<Card> {
        let mut cards = app.world_mut().query::<(&Card, &Node)>();
        cards
            .iter(app.world())
            .filter(|(_, node)| node.display != Display::None)
            .map(|(card, _)| *card)
            .collect()
    }

    #[test]
    fn cards_without_content_hide() {
        let mut app = app();
        app.update();
        assert_eq!(shown(&mut app), [Card::Turn, Card::Sides, Card::Place]);
        app.world_mut().resource_mut::<Pointed>().hovered = None;
        app.update();
        assert_eq!(shown(&mut app), [Card::Turn, Card::Sides, Card::Briefing]);
        app.world_mut().resource_mut::<Game>().news.push("Tir".into());
        app.update();
        assert_eq!(shown(&mut app), [Card::Turn, Card::Sides, Card::News]);
        app.world_mut().resource_mut::<HelpOpen>().0 = true;
        app.update();
        assert_eq!(shown(&mut app), [Card::Turn, Card::Sides, Card::Help]);
    }

    #[test]
    fn a_card_is_filled_again_without_repeating() {
        let mut app = app();
        app.update();
        let count = |app: &mut App| {
            let mut texts = app.world_mut().query::<&Text>();
            let texts = texts.iter(app.world());
            texts.filter(|text| text.0 == "Maison de pierre").count()
        };
        assert_eq!(count(&mut app), 1);
        app.world_mut().resource_mut::<Game>().level = Level::Hard;
        app.update();
        assert_eq!(count(&mut app), 1);
    }
}
