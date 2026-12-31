//! The panel on the right: what to do, who is chosen, and the hexagon pointed at.

use std::collections::BTreeMap;

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, observe};
use lisiere_rules::battle::{BattleUnit, Order, Refusal, State};
use lisiere_rules::building::Task;
use lisiere_rules::data::Obstacle;
use lisiere_rules::fire::at_least_one;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{parse_position, position_name};
use lisiere_rules::turn::Phase;

use crate::advice::{self, Adviser};
use crate::draft::{self, Draft};
use crate::editor::{self, Editor, Samples, Tab};
use crate::lang::Say;
use crate::play::{EndAsked, Selection, Tone};
use crate::ui::{
    FADED, GREEN, INK, LINE, ORANGE, Opened, PAPER, Page, Pen, RED, SHEET, Slot, TAKEN, column, refill, row,
    sheet, side_color, spread,
};
use crate::view::Pointed;
use crate::{Editing, Fonts, Game, pages, play, texts};

/// Width of the panel, in logical pixels.
pub const WIDTH: f32 = 310.0;

/// The name of the scenario.
#[derive(Debug, Component)]
pub struct Title;

/// What is only useful in a battle.
#[derive(Debug, Component)]
pub struct Fighting;

/// The sheet around a slot. It hides when it has nothing to say.
#[derive(Debug, Component)]
pub struct Card(Slot);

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
                overflow: Overflow::clip(),
                ..column(9.0)
            },
            BackgroundColor(PAPER),
            BorderColor::all(FADED),
        ))
        .with_children(|panel| {
            panel.spawn((pen.title(game.scenario.name.say().to_owned(), 20.0), Title));
            panel.spawn(row(6.0)).with_children(|line| {
                line.spawn((
                    pen.button(texts::MENU.say(), false),
                    observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.turn(Page::Home)),
                ));
                line.spawn((
                    pen.button(texts::TROOPS_BUTTON.say(), false),
                    Fighting,
                    observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.troops = !opened.troops),
                ));
                line.spawn((
                    pen.button(texts::SETTINGS.say(), false),
                    observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.turn(Page::Settings)),
                ));
                line.spawn((
                    pen.button(texts::HELP_TITLE.say(), false),
                    observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.turn(Page::Help)),
                ));
            });
            for slot in [Slot::Tools, Slot::Todo, Slot::Chosen, Slot::Place, Slot::News] {
                panel.spawn((Card(slot), sheet())).with_children(|sheet| {
                    sheet.spawn(pen.bold(texts::card(slot), 11.0, FADED));
                    // Only the tools can be longer than the window.
                    let mut node = column(4.0);
                    if slot == Slot::Tools {
                        node.overflow = Overflow::scroll_y();
                    }
                    sheet.spawn((slot, node));
                });
            }
        });
}

/// The hexagon to describe. Not the one of the chosen units: they already have their card.
fn place(pointed: &Pointed, game: &Game, selection: &Selection) -> Option<Hex> {
    let own = selection.units.first().map(|unit| game.battle.units[*unit].hex);
    pointed.hovered.or(pointed.chosen).filter(|hex| Some(*hex) != own)
}

/// Fills the cards, and shows only those that have something to say.
pub fn follow(
    mut commands: Commands,
    (game, pointed, selection, fonts): (Res<Game>, Res<Pointed>, Res<Selection>, Res<Fonts>),
    (editor, draft, samples): (Res<Editor>, Res<Draft>, Res<Samples>),
    slots: Query<(Entity, &Slot)>,
    mut cards: Query<(&Card, &mut Node), Without<Fighting>>,
    mut fighting: Query<&mut Node, With<Fighting>>,
    mut titles: Query<&mut Text, With<Title>>,
) {
    for mut title in &mut titles {
        if title.0 != game.scenario.name.say() {
            title.0 = game.scenario.name.say().to_owned();
        }
    }
    let place = place(&pointed, &game, &selection);
    let battle = game.is_changed() || selection.is_changed();
    if !battle && !pointed.is_changed() && !editor.is_changed() && !draft.is_changed() {
        return;
    }
    let playing = play::player_acts(&game) && !game.battle.is_over();
    let roomy = !is_tall(&game, &editor, &draft);
    let described = place.is_some() && roomy;
    for (card, mut node) in &mut cards {
        let shown = match card.0 {
            Slot::Tools => game.editing.is_some(),
            Slot::Todo => game.editing.is_none(),
            Slot::Chosen => playing && game.editing.is_none(),
            Slot::Place => described,
            // The bar tells what has been saved, and the tools that need all the room say the rest.
            Slot::News if game.editing.is_some() => {
                game.news.iter().any(|news| news.tone == Tone::Bad)
                    && (game.editing != Some(Editing::Map) || roomy)
            }
            Slot::News => !game.news.is_empty(),
            _ => true,
        };
        node.display = if shown { Display::Flex } else { Display::None };
    }
    for mut node in &mut fighting {
        node.display = if game.editing.is_some() {
            Display::None
        } else {
            Display::Flex
        };
    }
    let pen = Pen(&fonts);
    match game.editing {
        Some(Editing::Map) if editor.is_changed() || game.is_changed() => {
            refill(&mut commands, &slots, Slot::Tools, |body| {
                editor::tools(body, &pen, &game, (&editor, &samples));
            });
        }
        Some(Editing::Scenario) if draft.is_changed() || game.is_changed() => {
            refill(&mut commands, &slots, Slot::Tools, |body| {
                draft::tools(body, &pen, &game, &draft);
            });
        }
        _ => {}
    }
    // Buttons are only built again when they change: a click must find the same one.
    if battle {
        refill(&mut commands, &slots, Slot::Todo, |body| {
            todo(body, &pen, &game, &selection)
        });
        refill(&mut commands, &slots, Slot::Chosen, |body| {
            chosen(body, &pen, &game, &selection);
        });
        refill(&mut commands, &slots, Slot::News, |body| {
            for news in &game.news {
                let color = match news.tone {
                    Tone::Bad => RED,
                    Tone::Good => GREEN,
                    Tone::Neutral => INK,
                };
                body.spawn(column(0.0)).with_children(|body| {
                    body.spawn(pen.plain(news.what.clone(), 13.0, FADED));
                    body.spawn(pen.bold(news.effect.clone(), 13.0, color));
                });
            }
        });
    }
    refill(&mut commands, &slots, Slot::Place, |body| {
        if let Some(hex) = place {
            describe(body, &pen, &game, &selection, hex);
        }
    });
}

/// Whether the tools need all the room, instead of leaving some to the hexagon pointed at.
fn is_tall(game: &Game, editor: &Editor, draft: &Draft) -> bool {
    match game.editing {
        Some(Editing::Map) => editor.tab != Tab::Draw,
        Some(Editing::Scenario) => !draft.tab.is_on_the_map(),
        None => false,
    }
}

/// Keeps the tools inside the window: what is longer scrolls.
pub fn fit(
    (game, editor, draft): (Res<Game>, Res<Editor>, Res<Draft>),
    mut tools: Query<(&Slot, &mut Node)>,
) {
    let most = vh(if is_tall(&game, &editor, &draft) { 83 } else { 67 });
    for (slot, mut node) in &mut tools {
        if *slot == Slot::Tools && node.max_height != most {
            node.max_height = most;
        }
    }
}

/// Scrolls the tools when they are longer than the window.
pub fn scroll(
    window: Single<&Window>,
    wheel: Res<AccumulatedMouseScroll>,
    (opened, draft): (Res<Opened>, Res<Draft>),
    mut last: Local<draft::Tab>,
    mut tools: Query<(&Slot, &ComputedNode, &mut ScrollPosition)>,
) {
    // Another tab begins at the top.
    let another = std::mem::replace(&mut *last, draft.tab) != draft.tab;
    let cursor = window.cursor_position();
    let over = cursor.is_some_and(|cursor| cursor.x >= window.width() - WIDTH) && opened.page.is_none();
    if !another && (!over || wheel.delta.y == 0.0) {
        return;
    }
    let step = match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y * 30.0,
        MouseScrollUnit::Pixel => wheel.delta.y / window.scale_factor(),
    };
    for (_, node, mut place) in tools.iter_mut().filter(|(slot, ..)| **slot == Slot::Tools) {
        let hidden = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        place.y = if another {
            0.0
        } else {
            (place.y - step).clamp(0.0, hidden.max(0.0))
        };
    }
}

/// Whether it is night, until when, and the flares left.
fn night(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, selection: &Selection) {
    if !game.battle.is_dark() {
        return;
    }
    body.spawn(pen.bold(texts::night_until(game.battle.night), 13.0, INK));
    let left = game.battle.flares[game.viewer];
    if play::can_light(game) {
        let text = if selection.flare {
            texts::CANCEL.say().into()
        } else {
            texts::flare(left)
        };
        if selection.flare {
            body.spawn(pen.bold(texts::LIGHTING.say(), 14.0, INK));
        }
        body.spawn((
            pen.button(&text, selection.flare),
            observe(
                |_: On<Activate>, game: Res<Game>, mut selection: ResMut<Selection>| selection.light(&game),
            ),
        ));
    } else if left > 0 {
        body.spawn(pen.plain(texts::flares_left(left), 12.0, FADED));
    }
}

/// The aircraft that the player can call, or will be able to.
fn aircraft(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, selection: &Selection) {
    let kind = |support: usize| &game.data.aircraft[&game.battle.air[support].aircraft];
    if let Some(support) = play::next_support(game) {
        let same = |other: &usize| game.battle.air[*other].aircraft == game.battle.air[support].aircraft;
        let count = game.battle.ready_support(game.viewer).filter(same).count();
        let aiming = selection.support.is_some();
        let text = if aiming {
            texts::CANCEL.say().into()
        } else {
            texts::call(kind(support), count)
        };
        if aiming {
            body.spawn(pen.bold(texts::AIMING.say(), 14.0, INK));
            body.spawn(pen.plain(texts::drift(kind(support)), 12.0, FADED));
        }
        body.spawn((
            pen.button(&text, aiming),
            observe(
                |_: On<Activate>, game: Res<Game>, mut selection: ResMut<Selection>| selection.call(&game),
            ),
        ));
    }
    let turn = game.battle.clock.turn;
    // One line for the aircraft of a type that come together.
    let mut expected: BTreeMap<(u32, &str), (usize, usize)> = BTreeMap::new();
    for (number, support) in game.battle.air.iter().enumerate() {
        if support.side == game.viewer && support.turn > turn {
            let line = expected
                .entry((support.turn, &support.aircraft))
                .or_insert((number, 0));
            line.1 += 1;
        }
    }
    for ((turn, _), (number, count)) in expected {
        body.spawn(pen.plain(texts::expected_aircraft(kind(number), count, turn), 12.0, FADED));
    }
}

/// The button that shows the objectives again.
fn mission(pen: &Pen) -> impl Bundle + use<> {
    (
        pen.button(texts::MISSION.say(), false),
        observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.turn(Page::Mission)),
    )
}

fn todo(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, selection: &Selection) {
    if game.battle.units.is_empty() {
        body.spawn(pen.plain(texts::MAP_ALONE.say(), 15.0, INK));
        return;
    }
    let own = Some(game.battle.teams[game.viewer]);
    let objectives = game.battle.objectives.iter();
    let held = objectives.filter(|(_, holder)| *holder == own).count();
    let held = texts::held(held, game.battle.objectives.len());
    if game.battle.is_over() {
        let (text, color) = if game.won() == Some(true) {
            (texts::WON.say(), GREEN)
        } else {
            (texts::LOST.say(), RED)
        };
        body.spawn(pen.bold(text, 24.0, color));
        body.spawn(pen.plain(held, 14.0, INK));
        if play::can_pursue(game) {
            body.spawn(pen.plain(texts::PURSUIT.say(), 13.0, GREEN));
            body.spawn((
                pen.choice(texts::PURSUE.say()),
                observe(|_: On<Activate>, mut game: ResMut<Game>| play::pursue(&mut game)),
            ));
        }
        if game.stage.is_some() {
            body.spawn((
                pen.choice(texts::GO_ON_CAMPAIGN.say()),
                observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.page = Some(Page::Between)),
            ));
        }
        body.spawn((
            pen.choice(texts::MENU.say()),
            observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.page = Some(Page::Home)),
        ));
        return;
    }
    let phase = game.battle.clock.phase;
    if !play::player_acts(game) {
        body.spawn(pen.plain(texts::WAIT.say(), 15.0, INK));
        body.spawn(pen.plain(held, 13.0, FADED));
        body.spawn(mission(pen));
        return;
    }
    body.spawn(pen.bold(texts::todo(phase), 15.0, INK));
    if game.battle.pursuit {
        body.spawn(pen.plain(texts::PURSUIT.say(), 13.0, GREEN));
    }
    let ready = play::ready(game).values().map(Vec::len).sum();
    body.spawn(pen.plain(texts::ready(ready, phase), 13.0, GREEN));
    let assailants = play::assailants(game).values().sum();
    if assailants > 0 {
        body.spawn(pen.bold(texts::assailants(assailants), 13.0, ORANGE));
    }
    let assaulted = game.battle.assaulted();
    if phase == Phase::Advance && !assaulted.is_empty() {
        body.spawn(pen.bold(texts::assaulted(&assaulted), 13.0, RED));
    }
    night(body, pen, game, selection);
    aircraft(body, pen, game, selection);
    body.spawn(pen.plain(held, 13.0, FADED));
    body.spawn(row(6.0)).with_children(|line| {
        line.spawn(mission(pen));
        line.spawn((
            pen.button(texts::ADVICE.say(), false),
            observe(|_: On<Activate>, mut adviser: ResMut<Adviser>| adviser.asked = true),
        ));
        line.spawn((
            pen.button(texts::TIPS.say(), false),
            observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.turn(Page::Tips)),
        ));
    });
    if let Some(advice) = advice::current(game) {
        body.spawn(pen.bold(advice.text.clone(), 13.0, GREEN));
        if let Some(why) = advice.why {
            body.spawn(pen.plain(why, 12.0, INK));
        }
    }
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
        children![pen.bold(texts::end_phase(phase), 14.0, SHEET)],
    ));
}

/// The chosen units. In a pile, a click takes one or leaves it behind.
fn chosen(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, selection: &Selection) {
    let Some(first) = selection.units.first() else {
        body.spawn(pen.plain(texts::NOBODY.say(), 14.0, INK));
        return;
    };
    let phase = game.battle.clock.phase;
    let hex = game.battle.units[*first].hex;
    let title = texts::acting(
        selection.units.len(),
        phase,
        &position_name(hex).unwrap_or_default(),
    );
    if selection.units.iter().any(|unit| play::can_act(game, *unit)) {
        body.spawn(pen.bold(title, 14.0, GREEN));
    } else {
        body.spawn(pen.plain(texts::NOTHING_NOW.say(), 13.0, FADED));
    }
    for (rank, unit) in selection.pile.iter().enumerate() {
        if !game.battle.leads(*unit) {
            continue;
        }
        let taken = selection.units.contains(unit);
        let now = &game.battle.units[*unit];
        let kind = &game.data.units[&now.kind];
        let ink = if taken { INK } else { FADED };
        let group = game.battle.group(*unit);
        let points = group
            .iter()
            .map(|unit| game.battle.movement_left(&game.data, *unit));
        let points = points.min().unwrap_or(0);
        let means = if group.len() > 1 {
            texts::group_means(game, *unit, points)
        } else {
            texts::means(kind, now, game.battle.is_led(&game.data, *unit), phase, points)
        };
        body.spawn((
            Button,
            Node {
                padding: UiRect::axes(px(9), px(4)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                ..column(0.0)
            },
            BackgroundColor(if taken { TAKEN } else { SHEET }),
            BorderColor::all(FADED),
            observe(
                move |_: On<Activate>, game: Res<Game>, mut selection: ResMut<Selection>| {
                    selection.toggle(&game, rank);
                },
            ),
            children![
                pen.bold(texts::name(game, *unit), 14.0, ink),
                pen.plain(means, 12.0, ink),
            ],
        ));
        if taken {
            body.spawn((
                pen.button(&texts::rules_of(kind), false),
                pages::read(Some(now.kind.clone())),
            ));
        }
        for passenger in game.battle.passengers(*unit) {
            body.spawn(pen.plain(texts::aboard(game, passenger), 12.0, ink));
        }
    }
    if selection
        .pile
        .iter()
        .filter(|unit| game.battle.leads(**unit))
        .count()
        > 1
    {
        body.spawn(pen.plain(texts::PILE.say(), 12.0, FADED));
    }
    let ways = [(texts::TURN_LEFT.say(), false), (texts::TURN_RIGHT.say(), true)];
    let ways = ways.map(|(text, right)| (text, right, play::pivot(game, selection, right).is_some()));
    if ways.iter().any(|(.., allowed)| *allowed) {
        body.spawn(row(6.0)).with_children(|line| {
            for (text, right, _) in ways {
                line.spawn((
                    pen.button(text, false),
                    observe(
                        move |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                            play::turn(&mut game, &mut selection, right);
                        },
                    ),
                ));
            }
        });
    }
    if let Some(order) = play::loading(game, selection) {
        let off = matches!(order, Order::Alight { .. });
        body.spawn((
            pen.button(
                if off {
                    texts::ALIGHT.say()
                } else {
                    texts::BOARD.say()
                },
                false,
            ),
            observe(
                |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                    play::load(&mut game, &mut selection);
                },
            ),
        ));
    }
    for (at, chance) in selection.assaults.clone() {
        body.spawn((
            pen.choice(&texts::assault(at, chance)),
            observe(
                move |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                    play::assault(&mut game, &mut selection, at);
                },
            ),
        ));
    }
    if let Some(order) = play::diving(game, selection) {
        let down = matches!(order, Order::Sink { .. });
        let text = if down { texts::SINK } else { texts::RAISE };
        body.spawn((
            pen.button(text.say(), false),
            observe(
                |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                    play::dive(&mut game, &mut selection);
                },
            ),
        ));
    }
    if let Some((_, chance)) = play::hiding(game, selection) {
        body.spawn((
            pen.button(&texts::hide(chance), false),
            observe(
                |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                    play::hide(&mut game, &mut selection);
                },
            ),
        ));
    }
    for unit in selection.units.iter().copied() {
        for (at, chance) in play::clearable(game, unit) {
            let kinds = game.battle.works_at(game.viewer, at).map(|work| work.kind);
            body.spawn((
                pen.button(&texts::clear(kinds, at, chance), false),
                observe(
                    move |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                        play::clear(&mut game, &mut selection, unit, at);
                    },
                ),
            ));
        }
    }
    for task in Task::ALL {
        let chosen = selection.task == Some(task);
        if !chosen && play::workplaces(game, selection, task).is_empty() {
            continue;
        }
        body.spawn((
            pen.button(
                if chosen {
                    texts::CANCEL.say()
                } else {
                    texts::task(task)
                },
                chosen,
            ),
            observe(
                move |_: On<Activate>, game: Res<Game>, mut selection: ResMut<Selection>| {
                    selection.plan(&game, task);
                },
            ),
        ));
        if chosen {
            body.spawn(pen.bold(texts::PLACE_IT.say(), 13.0, INK));
        }
    }
    if let Some(order) = play::regroup(game, selection) {
        let parts = matches!(order, Order::Split { .. });
        body.spawn((
            pen.button(
                if parts {
                    texts::SPLIT.say()
                } else {
                    texts::JOIN.say()
                },
                false,
            ),
            observe(
                |_: On<Activate>, mut game: ResMut<Game>, mut selection: ResMut<Selection>| {
                    if let Some(order) = play::regroup(&game, &selection) {
                        play::carry_out(&mut game, order);
                        let (pile, units) = (selection.pile.clone(), selection.units.clone());
                        selection.choose(&game, pile, units);
                    }
                },
            ),
        ));
    }
}

fn describe(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, selection: &Selection, hex: Hex) {
    if let (Some(name), Some(key)) = (position_name(hex), game.battle.terrain(&game.data, hex)) {
        let terrain = &game.data.terrains[key];
        body.spawn(spread()).with_children(|line| {
            line.spawn(pen.bold(terrain.name.say().to_owned(), 16.0, INK));
            line.spawn(pen.bold(name, 16.0, FADED));
        });
        body.spawn(pen.plain(texts::terrain(terrain), 13.0, INK));
        let level = game.map().level(hex);
        if level > 0 {
            body.spawn(pen.plain(texts::height(level), 13.0, INK));
        }
        if game.battle.sites.contains_key(&hex) {
            body.spawn(pen.plain(texts::BUILDING.say(), 13.0, INK));
        }
    }
    for objective in &game.scenario.objectives {
        if parse_position(&objective.at) == Some(hex) {
            let own = Some(game.battle.teams[game.viewer]);
            let held = game.battle.objectives.contains(&(hex, own));
            body.spawn(pen.bold(texts::objective(objective.name.say(), held), 13.0, INK));
        }
    }
    for work in game.battle.works_at(game.viewer, hex) {
        let friends = game.battle.teams[work.side] == game.battle.teams[game.viewer];
        let harmless = friends || work.kind == Obstacle::Shelter;
        let color = if harmless { INK } else { RED };
        body.spawn(pen.bold(texts::obstacle(work.kind, friends), 13.0, color));
    }
    if let Some((text, possible)) = possible(game, selection, hex) {
        body.spawn(pen.bold(text, 14.0, if possible { GREEN } else { RED }));
    }
    if let Some(support) = selection.support {
        let risk = game.battle.flak_risk(&game.data, support, hex);
        if risk > 0 {
            body.spawn(pen.bold(texts::flak_risk(risk), 13.0, RED));
        }
        for threat in game.battle.under_bombs(&game.data, support, hex, game.viewer) {
            let friend = game.battle.team(threat.unit) == game.battle.teams[game.viewer];
            if friend {
                body.spawn(pen.bold(texts::FRIENDS_THERE.say(), 13.0, RED));
            }
            body.spawn(spread()).with_children(|line| {
                line.spawn(pen.plain(texts::name(game, threat.unit), 13.0, INK));
                line.spawn(pen.bold(
                    texts::percent(threat.chance),
                    18.0,
                    if friend { RED } else { INK },
                ));
                line.spawn(pen.plain(texts::losses(threat.worst), 12.0, FADED));
            });
        }
        return;
    }
    if let Some((units, threats)) = selection.targets.get(&hex) {
        for threat in threats {
            body.spawn(spread()).with_children(|line| {
                line.spawn(pen.plain(texts::name(game, threat.unit), 13.0, INK));
                line.spawn(pen.bold(texts::percent(threat.chance), 18.0, INK));
                line.spawn(pen.plain(texts::losses(threat.worst), 12.0, FADED));
            });
            let vehicle = game.data.units[&game.battle.units[threat.unit].kind].is_vehicle();
            if let Some(shooter) = selection.units.first().filter(|_| vehicle) {
                let front = game
                    .battle
                    .shows_front(threat.unit, game.battle.units[*shooter].hex);
                body.spawn(pen.plain(texts::hit_side(front), 12.0, if front { RED } else { GREEN }));
            }
        }
        if threats.len() > 1 {
            body.spawn(pen.bold(texts::at_least_one(at_least_one(threats)), 13.0, INK));
        }
        for factor in game.battle.factors(&game.data, units, hex) {
            let (text, good) = texts::factor(factor);
            body.spawn(pen.plain(text, 12.0, if good { GREEN } else { RED }));
        }
        // The targets have just been listed with their chances.
        return;
    }
    let there: Vec<&BattleUnit> = game.battle.seen_at(game.viewer, hex).collect();
    let covered = game
        .battle
        .terrain(&game.data, hex)
        .is_some_and(|key| game.data.terrains[key].cover > 0);
    let plain_sight =
        |unit: &&BattleUnit| unit.side == game.viewer && game.data.units[&unit.kind].stealth.is_none();
    if let Some(first) = there.first() {
        let side = game.scenario.sides[first.side].name.say();
        body.spawn((
            Node {
                height: px(1),
                ..default()
            },
            BackgroundColor(LINE),
        ));
        body.spawn(pen.bold(side, 13.0, side_color(game, first.side)));
        if covered && there.iter().any(plain_sight) {
            body.spawn(pen.plain(texts::COVERED.say(), 12.0, FADED));
        }
    }
    if there.iter().any(|unit| unit.group.is_some()) {
        body.spawn(pen.plain(texts::GROUPED.say(), 12.0, FADED));
    }
    for unit in there {
        let kind = &game.data.units[&unit.kind];
        body.spawn(column(0.0)).with_children(|body| {
            body.spawn(spread()).with_children(|line| {
                line.spawn(pen.bold(kind.name.say().to_owned(), 13.0, INK));
                if unit.aboard.is_some() {
                    line.spawn(pen.chip(texts::ABOARD.say(), FADED, true));
                } else if unit.state == State::Broken {
                    line.spawn(pen.chip(texts::BROKEN.say(), FADED, true));
                } else if !unit.spotted {
                    line.spawn(pen.chip(texts::HIDDEN.say(), GREEN, true));
                } else if unit.side == game.viewer && kind.stealth.is_some() {
                    line.spawn(pen.chip(texts::SPOTTED.say(), RED, false));
                }
            });
            body.spawn(pen.plain(texts::values(kind, unit), 12.0, FADED));
            if let Some(armour) = kind.armour {
                body.spawn(pen.plain(texts::armour(armour), 12.0, FADED));
            }
            if kind.pierce > 0 {
                body.spawn(pen.plain(texts::pierce(kind.pierce), 12.0, FADED));
            }
            if kind.night_vision && game.battle.is_dark() {
                body.spawn(pen.plain(texts::NIGHT_VISION.say(), 12.0, FADED));
            }
            if let Some(flak) = kind.flak {
                body.spawn(pen.plain(texts::flak(flak), 12.0, FADED));
            }
        });
    }
}

/// What a click on the hexagon would do with the chosen units, or why it is impossible.
fn possible(game: &Game, selection: &Selection, hex: Hex) -> Option<(String, bool)> {
    if game.battle.clock.phase == Phase::Rally {
        let pile = play::ready(game).remove(&hex)?;
        let unit = play::rallying(selection, &pile)?;
        let chance = game.battle.rally_chance(&game.data, unit).ok()?;
        return Some((texts::rally(chance), true));
    }
    if selection.flare {
        let refusal = game.battle.can_light(&game.data, hex).err()?;
        return Some((texts::forbidden(refusal), false));
    }
    if let Some(support) = selection.support {
        let refusal = game.battle.can_call(&game.data, support, hex).err()?;
        return Some((texts::forbidden(refusal), false));
    }
    if let Some(task) = selection.task {
        if let Some((_, chance)) = play::worker(game, selection, task, hex) {
            return Some((texts::work_here(chance), true));
        }
        let unit = *selection.units.first()?;
        let refusal = game.battle.can_work(&game.data, unit, task, hex).err()?;
        return Some((texts::forbidden(refusal), false));
    }
    if let Some((units, _)) = selection.targets.get(&hex) {
        return Some((texts::shot(units.len()), true));
    }
    if let Some(cost) = selection.reach.cost(hex) {
        let chance = selection.assaults.get(&hex);
        let text = chance.map_or_else(|| texts::arrival(cost), |chance| texts::assault_here(*chance));
        return Some((text, true));
    }
    if selection.units.is_empty() {
        return None;
    }
    let why = if texts::on_foot(game.battle.clock.phase) {
        let why = game.battle.obstacle(&game.data, &selection.units, hex);
        if why == Refusal::Enemy && game.battle.clock.phase == Phase::Movement {
            return Some((texts::ASSAULT_LATER.say().into(), false));
        }
        why
    } else {
        let refusal = game.battle.aim(&game.data, &selection.units, hex).err();
        refusal.filter(|why| *why != Refusal::NoTarget)?
    };
    Some((texts::forbidden(why), false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Menu;
    use crate::{bar, pages, troops, ui};
    use lisiere_rules::battle::{Battle, Order};
    use lisiere_rules::computer::Level;
    use lisiere_rules::data::GameData;
    use std::path::Path;

    /// The whole display with the cursor on G5, where the enemy holds a house.
    fn app() -> App {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let mut battle = Battle::new(&data, &scenario, 1);
        battle.apply(&data, Order::EndPhase).expect("fire phase");
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .insert_resource(Fonts {
                title: Handle::default(),
                bold: Handle::default(),
                medium: Handle::default(),
            })
            .insert_resource(Pointed {
                hovered: parse_position("G5"),
                chosen: None,
                focus: None,
                followed: None,
                frozen: true,
            })
            .init_resource::<Selection>()
            .init_resource::<crate::board::Cards>()
            .init_resource::<crate::sound::Volume>()
            .insert_resource(crate::relief::Relief::new(false))
            .init_resource::<Opened>()
            .insert_resource(crate::lang::Language(lisiere_rules::data::Lang::Fr))
            .init_resource::<Menu>()
            .init_resource::<crate::rival::Rivals>()
            .init_resource::<Editor>()
            .init_resource::<Samples>()
            .init_resource::<Draft>()
            .init_resource::<EndAsked>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Startup, (build, bar::build, troops::build, pages::build))
            .add_systems(
                Update,
                (ui::keys, follow, bar::follow, troops::follow, pages::follow).chain(),
            );
        app.update();
        app
    }

    fn count(app: &mut App, text: &str) -> usize {
        let mut texts = app.world_mut().query::<&Text>();
        texts.iter(app.world()).filter(|other| other.0 == text).count()
    }

    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    }

    #[test]
    fn it_says_who_plays_and_what_to_do() {
        let mut app = app();
        assert_eq!(count(&mut app, texts::YOU_PLAY.say()), 1);
        assert_eq!(
            count(&mut app, texts::todo(lisiere_rules::turn::Phase::PrepFire)),
            1
        );
        assert_eq!(count(&mut app, "Maison de pierre"), 1);
        assert_eq!(count(&mut app, texts::NOBODY.say()), 1);
        // Filled again without repeating.
        app.world_mut().resource_mut::<Game>().level = Level::Hard;
        app.update();
        assert_eq!(count(&mut app, "Maison de pierre"), 1);
    }

    #[test]
    fn the_troops_tell_the_reinforcements_to_come() {
        let mut app = app();
        let mut game = app.world_mut().resource_mut::<Game>();
        let mut scenario = game.scenario.clone();
        scenario.sides[0].units[1].turn = 3;
        game.battle = Battle::new(&game.data, &scenario, 1);
        press(&mut app, KeyCode::KeyT);
        assert_eq!(count(&mut app, texts::EXPECTED.say()), 1);
        assert_eq!(count(&mut app, "tour 3, en B8"), 1);
    }

    #[test]
    fn the_menu_opens_during_a_battle_and_cannot_be_left_before_one() {
        let mut app = app();
        press(&mut app, KeyCode::F10);
        for text in [
            texts::GO_ON.say(),
            texts::SAVE.say(),
            texts::NEW_GAME.say(),
            texts::LOAD.say(),
        ] {
            assert_eq!(count(&mut app, text), 1, "{text}");
        }
        press(&mut app, KeyCode::Escape);
        assert_eq!(count(&mut app, texts::NEW_GAME.say()), 0);
        app.world_mut().resource_mut::<Game>().playing = false;
        press(&mut app, KeyCode::F10);
        press(&mut app, KeyCode::Escape);
        assert_eq!(
            (
                count(&mut app, texts::NEW_GAME.say()),
                count(&mut app, texts::SAVE.say())
            ),
            (1, 0)
        );
        app.world_mut().resource_mut::<Opened>().page = Some(Page::Scenarios);
        press(&mut app, KeyCode::ShiftLeft);
        assert_eq!(
            count(&mut app, "La ferme à la lisière"),
            2,
            "the panel and the list"
        );
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let campaign = GameData::load(&folder).expect("data").campaigns["may1940"].clone();
        let campaign = lisiere_rules::data::Campaign {
            battles: vec!["farm".into(), "farm".into()],
            ..campaign
        };
        let mut game = app.world_mut().resource_mut::<Game>();
        game.data.campaigns.insert("test".into(), campaign);
        app.world_mut().resource_mut::<Opened>().page = Some(Page::Battles);
        press(&mut app, KeyCode::ShiftLeft);
        assert_eq!(count(&mut app, texts::CHOOSE_WAR.say()), 0);
        assert_eq!(
            count(&mut app, &texts::locked(1)),
            1,
            "only the first battle is open"
        );
        press(&mut app, KeyCode::Escape);
        assert_eq!(count(&mut app, texts::CHOOSE_WAR.say()), 1, "back to the wars");
        app.world_mut().resource_mut::<Opened>().page = Some(Page::Saves);
        press(&mut app, KeyCode::ShiftLeft);
        assert_eq!(count(&mut app, texts::NO_SAVE.say()), 1);
    }

    #[test]
    fn the_editor_takes_the_place_of_the_battle() {
        let mut app = app();
        app.world_mut().resource_mut::<Game>().editing = Some(Editing::Map);
        app.update();
        assert_eq!(count(&mut app, texts::NOBODY.say()), 1, "hidden, not removed");
        assert_eq!(count(&mut app, texts::HEIGHT.say()), 1);
        assert_eq!(count(&mut app, texts::YOU_PLAY.say()), 0);
        for (tab, text) in [
            (Tab::Make, texts::MAKE_ANOTHER.say()),
            (Tab::Again, texts::EMPTY_AREA.say()),
        ] {
            app.world_mut().resource_mut::<Editor>().tab = tab;
            app.update();
            assert_eq!(
                (count(&mut app, text), count(&mut app, texts::HEIGHT.say())),
                (1, 0)
            );
        }
        press(&mut app, KeyCode::KeyT);
        assert_eq!(count(&mut app, texts::TROOPS.say()), 0);
        app.world_mut().resource_mut::<Opened>().page = Some(Page::Maps);
        app.update();
        assert_eq!(count(&mut app, texts::NO_OWN_MAP.say()), 1);
    }

    #[test]
    fn the_scenario_editor_shows_every_tab() {
        let mut app = app();
        app.world_mut().resource_mut::<Game>().editing = Some(Editing::Scenario);
        for (tab, text) in [
            (draft::Tab::Battle, texts::BRIEFING.say()),
            (draft::Tab::Sides, texts::ADD_SIDE.say()),
            (draft::Tab::Units, texts::REMOVE.say()),
            (draft::Tab::Works, texts::obstacle_name(Obstacle::Wire)),
            (draft::Tab::Goals, texts::PUT_GOALS.say()),
        ] {
            app.world_mut().resource_mut::<Draft>().tab = tab;
            app.update();
            assert_eq!(count(&mut app, text), 1, "{text}");
        }
        assert_eq!(count(&mut app, texts::DRAFTS.say()), 1, "in the bar");
        app.world_mut().resource_mut::<Opened>().page = Some(Page::Drafts);
        app.update();
        assert_eq!(count(&mut app, texts::NO_OWN_SCENARIO.say()), 1);
    }

    #[test]
    fn the_mission_can_be_read_again() {
        let mut app = app();
        press(&mut app, KeyCode::KeyO);
        assert_eq!(count(&mut app, &texts::duty(true, 6)), 1);
        press(&mut app, KeyCode::KeyO);
        assert_eq!(count(&mut app, &texts::duty(true, 6)), 0);
    }

    #[test]
    fn the_troops_and_the_windows_open_on_demand() {
        let mut app = app();
        assert_eq!(count(&mut app, texts::TROOPS.say()), 0);
        press(&mut app, KeyCode::KeyT);
        assert_eq!(count(&mut app, texts::TROOPS.say()), 1);
        assert!(count(&mut app, "Tir") > 0, "some can fire");
        press(&mut app, KeyCode::F2);
        assert_eq!(count(&mut app, texts::LEVEL.say()), 1);
        press(&mut app, KeyCode::Escape);
        assert_eq!(count(&mut app, texts::LEVEL.say()), 0);
        press(&mut app, KeyCode::KeyT);
        assert_eq!(count(&mut app, texts::TROOPS.say()), 0);
    }
}
