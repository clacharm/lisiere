//! The panel on the left, on demand: every unit of the player and what it can still do.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::battle::State;
use lisiere_rules::map::position_name;
use lisiere_rules::turn::Phase;

use crate::play::{Selection, can_act};
use crate::ui::{
    FADED, GREEN, INK, LINE, Opened, PAPER, Pen, RED, SHEET, Slot, TAKEN, column, refill, row, spread,
};
use crate::view::Pointed;
use crate::{Fonts, Game, bar, texts};

/// Width of the panel, in logical pixels.
pub const WIDTH: f32 = 270.0;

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
    (game, opened, selection, fonts): (Res<Game>, Res<Opened>, Res<Selection>, Res<Fonts>),
    slots: Query<(Entity, &Slot)>,
    mut nodes: Query<(&Slot, &mut Node)>,
) {
    if !(game.is_changed() || opened.is_changed() || selection.is_changed()) {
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
                line(panel, &pen, &game, number, selection.units.contains(&number));
            }
        }
    });
}

fn line(panel: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, number: usize, chosen: bool) {
    let unit = &game.battle.units[number];
    let lost = unit.state == State::Lost;
    let ink = if lost { FADED } else { INK };
    panel
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(px(9), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                flex_shrink: 0.0,
                ..column(2.0)
            },
            BackgroundColor(if chosen { TAKEN } else { SHEET }),
            BorderColor::all(LINE),
            observe(
                move |_: On<Activate>,
                      game: Res<Game>,
                      mut selection: ResMut<Selection>,
                      mut pointed: ResMut<Pointed>| {
                    let unit = &game.battle.units[number];
                    if unit.state == State::Lost {
                        return;
                    }
                    pointed.chosen = Some(unit.hex);
                    if can_act(&game, number) {
                        let group = game.battle.group(number);
                        selection.choose(&game, group.clone(), group);
                    }
                },
            ),
        ))
        .with_children(|sheet| {
            sheet.spawn(spread()).with_children(|line| {
                line.spawn(pen.bold(texts::name(game, number), 13.0, ink));
                if !lost {
                    let mut place = position_name(unit.hex).unwrap_or_default();
                    if !unit.spotted {
                        place = format!("{}, {place}", texts::HIDDEN);
                    }
                    line.spawn(pen.bold(place, 13.0, FADED));
                }
            });
            sheet.spawn(spread()).with_children(|line| {
                let (left, full) = texts::men(game, number);
                let hurt = left < full && !lost;
                let strength = format!("{left}/{full}");
                line.spawn(pen.plain(strength, 13.0, if hurt { RED } else { ink }));
                line.spawn(row(4.0)).with_children(|chips| {
                    match unit.state {
                        State::Lost => {
                            chips.spawn(pen.chip(texts::GONE, FADED, false));
                            return;
                        }
                        State::Broken => {
                            chips.spawn(pen.chip(texts::BROKEN, RED, true));
                        }
                        State::Good => {}
                    }
                    let choices = choices(game, number);
                    if choices.is_empty() && unit.state == State::Good {
                        chips.spawn(pen.chip(texts::DONE, FADED, false));
                    }
                    for (choice, now) in choices {
                        let color = if now { GREEN } else { FADED };
                        chips.spawn(pen.chip(texts::choice(choice), color, now));
                    }
                });
            });
        });
}
