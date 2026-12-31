//! The panel on the left, on demand: every unit of the player and what it can still do.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::battle::State;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::position_name;
use lisiere_rules::turn::Phase;

use crate::board::Cards;
use crate::lang::Say;
use crate::play::{Selection, can_act};
use crate::ui::{
    FADED, GREEN, INK, LINE, ORANGE, Opened, PAPER, Pen, RED, SHEET, Slot, Sort, TAKEN, column, refill, row,
    spread,
};
use crate::view::{Goal, Pointed};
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
    if loaded && fires && kind.fire > 0 {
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

/// The part of the list where a unit goes, from 0: something to do now, later, nothing left, lost.
fn turn_left(game: &Game, unit: usize, choices: &[(Choice, bool)]) -> usize {
    let now = &game.battle.units[unit];
    if now.state == State::Lost {
        3
    } else if now.aboard.is_some() {
        if game.battle.can_alight(&game.data, unit).is_ok() {
            0
        } else {
            2
        }
    } else if choices.iter().any(|(_, now)| *now) {
        0
    } else if choices.is_empty() {
        2
    } else {
        1
    }
}

/// A line of the list that stands for a chosen unit, and its rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct Chosen(usize, usize);

/// Brings the chosen unit into sight in the list, once: the player may then scroll away.
pub fn reveal(
    lines: Query<(&Chosen, &ComputedNode, &UiGlobalTransform)>,
    mut lists: Query<(&Slot, &ComputedNode, &UiGlobalTransform, &mut ScrollPosition)>,
    mut last: Local<Option<Chosen>>,
) {
    let Some((chosen, line, at)) = lines.iter().min_by_key(|(chosen, ..)| chosen.1) else {
        *last = None;
        return;
    };
    // It has no size yet when it has just been made.
    if *last == Some(*chosen) || line.size().y <= 0.0 {
        return;
    }
    for (_, list, centre, mut place) in lists.iter_mut().filter(|(slot, ..)| **slot == Slot::Troops) {
        let scale = list.inverse_scale_factor();
        let away = (at.translation.y - centre.translation.y) * scale;
        let room = (list.size().y - line.size().y) * scale / 2.0 - MARGIN;
        let hidden = (list.content_size().y - list.size().y) * scale;
        place.y = shifted(place.y, away, room.max(0.0)).clamp(0.0, hidden.max(0.0));
    }
    *last = Some(*chosen);
}

/// Room left above and below the line of the chosen unit.
const MARGIN: f32 = 12.0;

/// Where to scroll for a line `away` from the middle to be within `room` of it.
fn shifted(place: f32, away: f32, room: f32) -> f32 {
    place + away - away.clamp(-room, room)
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
    (fonts, cards, pointed): (Res<Fonts>, Res<Cards>, Res<Pointed>),
    slots: Query<(Entity, &Slot)>,
    mut nodes: Query<(&Slot, &mut Node)>,
    mut clicked: Local<Option<Hex>>,
) {
    // The cursor moves all the time: only the clicks matter here.
    let click = *clicked != pointed.chosen;
    *clicked = pointed.chosen;
    let changed = game.is_changed() || opened.is_changed() || selection.is_changed();
    if !(changed || click || cards.is_changed()) {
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
            line.spawn(pen.title(texts::TROOPS.say(), 18.0));
            line.spawn((
                pen.button(texts::CLOSE.say(), false),
                observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.troops = false),
            ));
        });
        panel.spawn(pen.plain(texts::CHIPS.say(), 12.0, FADED));
        panel.spawn(row(6.0)).with_children(|line| {
            line.spawn(pen.plain(texts::SORT.say(), 12.0, FADED));
            for (text, sort) in [
                (texts::SORT_BUSY.say(), Sort::Busy),
                (texts::SORT_FIXED.say(), Sort::Fixed),
            ] {
                line.spawn((
                    pen.button(text, opened.sort == sort),
                    observe(move |_: On<Activate>, mut opened: ResMut<Opened>| opened.sort = sort),
                ));
            }
        });
        let mut part = None;
        for (rank, (number, left, choices)) in listed(&game, opened.sort).into_iter().enumerate() {
            if opened.sort == Sort::Busy && part != Some(left) {
                part = Some(left);
                panel.spawn(pen.bold(texts::PARTS[left].say(), 13.0, FADED));
            }
            let unit = &game.battle.units[number];
            let card = cards.0.get(&unit.kind).cloned().unwrap_or_default();
            let light = if selection.units.contains(&number) {
                Light::Chosen
            } else if pointed.chosen == Some(unit.hex) && unit.state != State::Lost {
                Light::Near
            } else {
                Light::None
            };
            // With nobody able to act, the hexagon clicked is what the player looks at.
            let shown = light == Light::Chosen || light == Light::Near && selection.units.is_empty();
            let mut line = line(panel, &pen, &game, (number, &choices), light, card);
            if shown {
                line.insert(Chosen(number, rank));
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
            panel.spawn(pen.title(texts::EXPECTED.say(), 15.0));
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
                sheet.spawn(pen.bold(kind.name.say(), 13.0, INK));
                sheet.spawn(pen.plain(when, 12.0, FADED));
            });
        }
    });
}

/// A unit, its part of the list and what it can still do.
type Listed = (usize, usize, Vec<(Choice, bool)>);

/// The units of the player in the order of the list, each with its part and what it can still do.
fn listed(game: &Game, sort: Sort) -> Vec<Listed> {
    let units = game.battle.units.iter().enumerate();
    let own = units.filter(|(number, unit)| unit.side == game.viewer && game.battle.leads(*number));
    let mut all: Vec<_> = own
        .map(|(number, _)| {
            let choices = choices(game, number);
            (number, turn_left(game, number, &choices), choices)
        })
        .collect();
    if sort == Sort::Busy {
        all.sort_by_key(|(_, left, _)| *left);
    }
    all
}

/// How a line of the list stands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Light {
    None,
    /// In the hexagon clicked, but not about to act.
    Near,
    Chosen,
}

/// Chooses a unit with its group and brings the map to it, even when it has nothing to do now.
fn pick(game: &Game, selection: &mut Selection, pointed: &mut Pointed, number: usize) {
    let unit = &game.battle.units[number];
    if unit.state == State::Lost {
        return;
    }
    pointed.chosen = Some(unit.hex);
    pointed.focus = Some(Goal::at(unit.hex));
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

fn line<'a>(
    panel: &'a mut ChildSpawnerCommands,
    pen: &Pen,
    game: &Game,
    (number, choices): (usize, &[(Choice, bool)]),
    light: Light,
    card: Handle<Image>,
) -> EntityCommands<'a> {
    let unit = &game.battle.units[number];
    let lost = unit.state == State::Lost;
    let ink = if lost { FADED } else { INK };
    let (left, full) = texts::men(game, number);
    let tint = match unit.state {
        State::Good => Color::WHITE,
        State::Broken => Color::srgb(1.0, 0.55, 0.5),
        State::Lost => Color::srgba(1.0, 1.0, 1.0, 0.35),
    };
    let (paper, edge) = match light {
        Light::None => (SHEET, LINE),
        Light::Near => (SHEET, ORANGE),
        Light::Chosen => (TAKEN, INK),
    };
    let mut sheet = panel.spawn((
        Button,
        Node {
            padding: UiRect::axes(px(5), px(3)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(5)),
            flex_shrink: 0.0,
            ..row(5.0)
        },
        BackgroundColor(paper),
        BorderColor::all(edge),
        observe(
            move |_: On<Activate>,
                  game: Res<Game>,
                  mut selection: ResMut<Selection>,
                  mut pointed: ResMut<Pointed>| {
                pick(&game, &mut selection, &mut pointed, number);
            },
        ),
    ));
    sheet.with_children(|sheet| {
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
                        place = format!("{}, {place}", texts::HIDDEN.say());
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
                    .with_children(|chips| state(chips, pen, game, (number, choices)));
            });
        });
    });
    sheet
}

/// What a unit can still do, or what stops it.
fn state(
    chips: &mut ChildSpawnerCommands,
    pen: &Pen,
    game: &Game,
    (number, choices): (usize, &[(Choice, bool)]),
) {
    let state = game.battle.units[number].state;
    if state == State::Lost {
        chips.spawn(pen.chip(texts::GONE.say(), FADED, false));
        return;
    }
    if game.battle.units[number].aboard.is_some() {
        chips.spawn(pen.chip(texts::ABOARD.say(), FADED, true));
        return;
    }
    let rallies = choices.contains(&(Choice::Rally, true));
    if state == State::Broken && !rallies {
        chips.spawn(pen.chip(texts::BROKEN.say(), RED, true));
    }
    if choices.is_empty() && state == State::Good {
        chips.spawn(pen.chip(texts::DONE.say(), FADED, false));
    }
    for (choice, now) in choices.iter().copied() {
        let color = if now { GREEN } else { FADED };
        chips.spawn(pen.chip(texts::choice(choice), color, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    #[test]
    fn those_that_can_still_act_come_first() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let mut battle = Battle::new(&data, &scenario, 1);
        while battle.clock.phase != Phase::Movement {
            battle
                .apply(&data, lisiere_rules::battle::Order::EndPhase)
                .expect("next phase");
        }
        let mut game = Game::new(data, scenario, battle);
        game.viewer = game.battle.clock.active;
        let own = listed(&game, Sort::Fixed);
        let (first, second) = (own[0].0, own[1].0);
        assert_eq!(own[0].1, 0, "it can move");
        game.battle.units[first].state = State::Lost;
        let busy = listed(&game, Sort::Busy);
        assert_eq!((busy[0].0, busy[busy.len() - 1].0), (second, first));
        assert!(busy.is_sorted_by_key(|(_, left, _)| *left));
        assert_eq!(listed(&game, Sort::Fixed)[0].0, first, "nobody changes place");
    }

    #[test]
    fn the_list_only_scrolls_as_much_as_needed() {
        assert_eq!(shifted(100.0, 30.0, 200.0), 100.0, "already in sight");
        assert_eq!(shifted(100.0, 260.0, 200.0), 160.0);
        assert_eq!(shifted(100.0, -230.0, 200.0), 70.0);
    }

    #[test]
    fn picking_a_unit_chooses_it_and_brings_the_map_to_it() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let mut game = Game::new(data, scenario, battle);
        let (mut selection, mut pointed) = (Selection::default(), Pointed::default());
        // Even in the rally phase, when it has nothing to do.
        pick(&game, &mut selection, &mut pointed, 1);
        assert_eq!(selection.units, [1]);
        assert_eq!(pointed.focus, Some(Goal::at(game.battle.units[1].hex)));
        game.battle.units[2].state = State::Lost;
        pick(&game, &mut selection, &mut pointed, 2);
        assert_eq!(selection.units, [1], "the dead stay where they are");
    }
}
