//! The panel on the left, on demand: every unit of the player and what it can still do.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::battle::State;
use lisiere_rules::map::position_name;
use lisiere_rules::turn::Phase;

use crate::board::Cards;
use crate::play::{Selection, can_act};
use crate::ui::{
    FADED, GREEN, INK, LINE, ORANGE, Opened, PAPER, Pen, RED, SHEET, Slot, TAKEN, column, refill, row, spread,
};
use crate::view::Pointed;
use crate::{Fonts, Game, bar, texts};

/// Width of the panel, in logical pixels.
pub const WIDTH: f32 = 310.0;

/// Something a unit can do before the end of the turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Fire,
    Move,
    Advance,
    /// Only for broken units.
    Rally,
    /// Only for broken units.
    Retreat,
}

/// What a unit can still do in this turn, each with whether it can do it right now.
pub fn choices(game: &Game, unit: usize) -> Vec<(Choice, bool)> {
    let battle = &game.battle;
    let now = &battle.units[unit];
    if battle.is_over() || now.state == State::Lost {
        return Vec::new();
    }
    if now.state == State::Broken {
        let here = battle.clock.active == now.side;
        let later = here && !matches!(battle.clock.phase, Phase::Advance | Phase::CloseCombat);
        let rallies = battle.rally_chance(&game.data, unit).is_ok();
        let goes = can_act(game, unit) && !rallies;
        let left = later && (battle.clock.phase != Phase::Rout || goes);
        let rally = rallies.then_some((Choice::Rally, true));
        return rally
            .into_iter()
            .chain(left.then_some((Choice::Retreat, goes)))
            .collect();
    }
    let kind = &game.data.units[&now.kind];
    let phase = battle.clock.phase;
    let mine = battle.clock.active == now.side;
    let mut choices = Vec::new();
    let loaded = now.shots < kind.shots(now.left);
    let fires = if mine {
        matches!(
            phase,
            Phase::Rally | Phase::PrepFire | Phase::Movement | Phase::DefensiveFire | Phase::AdvancingFire
        )
    } else {
        phase == Phase::DefensiveFire || matches!(phase, Phase::Rally | Phase::PrepFire | Phase::Movement)
    };
    if loaded && fires {
        choices.push((Choice::Fire, !battle.targets(&game.data, &[unit]).is_empty()));
    }
    let walks = matches!(phase, Phase::Rally | Phase::PrepFire | Phase::Movement);
    let reach = battle.reach(&game.data, &battle.group(unit));
    let goes = reach.is_ok_and(|reach| !reach.stops().is_empty());
    if mine && now.shots == 0 && walks && (phase != Phase::Movement || goes) {
        choices.push((Choice::Move, phase == Phase::Movement));
    }
    if mine && phase != Phase::CloseCombat && (phase != Phase::Advance || goes) {
        choices.push((Choice::Advance, phase == Phase::Advance));
    }
    choices
}

pub fn build(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(bar::HEIGHT),
            bottom: px(0),
            width: px(WIDTH),
            padding: UiRect::all(px(10)),
            border: UiRect::right(px(2)),
            overflow: Overflow::scroll_y(),
            display: Display::None,
            ..column(5.0)
        },
        BackgroundColor(PAPER),
        BorderColor::all(FADED),
        Slot::Troops,
    ));
}

/// Scrolls the list when it is longer than the window.
pub fn scroll(
    opened: Res<Opened>,
    window: Single<&Window>,
    wheel: Res<AccumulatedMouseScroll>,
    mut lists: Query<(&Slot, &ComputedNode, &mut ScrollPosition)>,
) {
    let over = window
        .cursor_position()
        .is_some_and(|cursor| opened.troops && cursor.x < WIDTH && cursor.y >= bar::HEIGHT);
    if !over || wheel.delta.y == 0.0 {
        return;
    }
    let step = match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y * 30.0,
        MouseScrollUnit::Pixel => wheel.delta.y / window.scale_factor(),
    };
    for (_, node, mut place) in lists.iter_mut().filter(|(slot, ..)| **slot == Slot::Troops) {
        let hidden = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        place.y = (place.y - step).clamp(0.0, hidden.max(0.0));
    }
}

pub fn follow(
    mut commands: Commands,
    (game, opened, selection): (Res<Game>, Res<Opened>, Res<Selection>),
    (fonts, cards): (Res<Fonts>, Res<Cards>),
    slots: Query<(Entity, &Slot)>,
    mut nodes: Query<(&Slot, &mut Node)>,
) {
    if !(game.is_changed() || opened.is_changed() || selection.is_changed() || cards.is_changed()) {
        return;
    }
    for (slot, mut node) in &mut nodes {
        if *slot == Slot::Troops {
            node.display = if opened.troops {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
    let pen = Pen(&fonts);
    refill(&mut commands, &slots, Slot::Troops, |panel| {
        if !opened.troops {
            return;
        }
        panel.spawn(spread()).with_children(|line| {
            line.spawn(pen.title(texts::TROOPS, 18.0));
            line.spawn((
                pen.button(texts::CLOSE, false),
                observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.troops = false),
            ));
        });
        panel.spawn(pen.plain(texts::CHIPS, 12.0, FADED));
        for (number, unit) in game.battle.units.iter().enumerate() {
            if unit.side == game.viewer && game.battle.leads(number) {
                let chosen = selection.units.contains(&number);
                let card = cards.0.get(&unit.kind).cloned().unwrap_or_default();
                line(panel, &pen, &game, number, chosen, card);
            }
        }
        let mut expected: Vec<_> = game
            .battle
            .arrivals
            .iter()
            .filter(|arrival| arrival.unit.side == game.viewer)
            .collect();
        expected.sort_by_key(|arrival| arrival.turn);
        if !expected.is_empty() {
            panel.spawn(pen.title(texts::EXPECTED, 15.0));
        }
        for arrival in expected {
            let kind = &game.data.units[&arrival.unit.kind];
            let place = position_name(arrival.unit.hex).unwrap_or_default();
            let when = texts::expected(arrival.turn, game.battle.clock.turn, &place);
            let sheet = Node {
                flex_shrink: 0.0,
                ..column(1.0)
            };
            panel.spawn(sheet).with_children(|sheet| {
                sheet.spawn(pen.bold(kind.name.fr.clone(), 13.0, INK));
                sheet.spawn(pen.plain(when, 12.0, FADED));
            });
        }
    });
}

/// Chooses a unit with its group and brings the map to it, even when it has nothing to do now.
fn pick(game: &Game, selection: &mut Selection, pointed: &mut Pointed, number: usize) {
    let unit = &game.battle.units[number];
    if unit.state == State::Lost {
        return;
    }
    pointed.chosen = Some(unit.hex);
    pointed.focus = Some(unit.hex);
    let group = game.battle.group(number);
    selection.choose(game, group.clone(), group);
}

/// How many men are left, as a bar: green, then orange, then red.
fn gauge(left: u8, full: u8) -> impl Bundle {
    let share = 100.0 * f32::from(left) / f32::from(full.max(1));
    let color = match left {
        _ if share > 66.0 => GREEN,
        _ if share > 33.0 => ORANGE,
        _ => RED,
    };
    (
        Node {
            height: px(6),
            border_radius: BorderRadius::all(px(3)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(LINE),
        children![(
            Node {
                width: percent(share),
                height: percent(100),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(color),
        )],
    )
}

fn line(
    panel: &mut ChildSpawnerCommands,
    pen: &Pen,
    game: &Game,
    number: usize,
    chosen: bool,
    card: Handle<Image>,
) {
    let unit = &game.battle.units[number];
    let lost = unit.state == State::Lost;
    let ink = if lost { FADED } else { INK };
    let (left, full) = texts::men(game, number);
    let tint = match unit.state {
        State::Good => Color::WHITE,
        State::Broken => Color::srgb(1.0, 0.55, 0.5),
        State::Lost => Color::srgba(1.0, 1.0, 1.0, 0.35),
    };
    panel
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(px(5), px(3)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                flex_shrink: 0.0,
                ..row(5.0)
            },
            BackgroundColor(if chosen { TAKEN } else { SHEET }),
            BorderColor::all(LINE),
            observe(
                move |_: On<Activate>,
                      game: Res<Game>,
                      mut selection: ResMut<Selection>,
                      mut pointed: ResMut<Pointed>| {
                    pick(&game, &mut selection, &mut pointed, number);
                },
            ),
        ))
        .with_children(|sheet| {
            sheet.spawn((
                ImageNode::new(card).with_color(tint),
                Node {
                    width: px(50),
                    height: px(50),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            let body = Node {
                flex_grow: 1.0,
                ..column(3.0)
            };
            sheet.spawn(body).with_children(|body| {
                body.spawn(spread()).with_children(|line| {
                    line.spawn(pen.bold(texts::name(game, number), 13.0, ink));
                    if !lost {
                        let mut place = position_name(unit.hex).unwrap_or_default();
                        if !unit.spotted {
                            place = format!("{}, {place}", texts::HIDDEN);
                        }
                        line.spawn(pen.bold(place, 12.0, FADED));
                    }
                });
                body.spawn(gauge(left, full));
                body.spawn(spread()).with_children(|line| {
                    let hurt = left < full && !lost;
                    let strength = format!("{left}/{full}");
                    line.spawn(pen.plain(strength, 12.0, if hurt { RED } else { ink }));
                    line.spawn(row(3.0))
                        .with_children(|chips| state(chips, pen, game, number));
                });
            });
        });
}

/// What a unit can still do, or what stops it.
fn state(chips: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, number: usize) {
    let state = game.battle.units[number].state;
    if state == State::Lost {
        chips.spawn(pen.chip(texts::GONE, FADED, false));
        return;
    }
    let choices = choices(game, number);
    let rallies = choices.contains(&(Choice::Rally, true));
    if state == State::Broken && !rallies {
        chips.spawn(pen.chip(texts::BROKEN, RED, true));
    }
    if choices.is_empty() && state == State::Good {
        chips.spawn(pen.chip(texts::DONE, FADED, false));
    }
    for (choice, now) in choices {
        let color = if now { GREEN } else { FADED };
        chips.spawn(pen.chip(texts::choice(choice), color, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::computer::Level;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    #[test]
    fn picking_a_unit_chooses_it_and_brings_the_map_to_it() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game {
            data,
            scenario,
            battle,
            viewer: 0,
            level: Level::Normal,
            news: Vec::new(),
            sounds: crate::sound::Queue::default(),
        };
        let (mut selection, mut pointed) = (Selection::default(), Pointed::default());
        // Even in the rally phase, when it has nothing to do.
        pick(&game, &mut selection, &mut pointed, 1);
        assert_eq!(selection.units, [1]);
        assert_eq!(pointed.focus, Some(game.battle.units[1].hex));
        game.battle.units[2].state = State::Lost;
        pick(&game, &mut selection, &mut pointed, 2);
        assert_eq!(selection.units, [1], "the dead stay where they are");
    }
}
