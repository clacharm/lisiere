//! The window over the map: menu, settings and help. The computer waits while it is open.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use lisiere_rules::computer::Level;
use lisiere_rules::data::Lang;
use lisiere_rules::map::parse_position;

use crate::lang::{Language, Say, Subtitle};
use crate::menu::{self, Menu};
use crate::relief::Relief;
use crate::rival::{self, Rivals};
use crate::rulebook::{self, Line};
use crate::sound::{Sound, Volume};
use crate::ui::{FADED, GREEN, INK, Opened, Page, Pen, Slot, column, refill, row, sheet, spread};
use crate::view::{Goal, Pointed};
use crate::{Fonts, Game, board, draft, editor, scenery, texts, tips};

pub fn build(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.1, 0.1, 0.05, 0.6)),
        GlobalZIndex(10),
        Slot::Page,
    ));
}

/// The picture behind the menu, until a battle begins.
#[derive(Debug, Component)]
pub struct Backdrop;

/// Paints the picture and writes the name of the game on it.
pub fn hang(mut commands: Commands, mut images: ResMut<Assets<Image>>, fonts: Res<Fonts>) {
    let pen = Pen(&fonts);
    let picture = board::image(scenery::WIDTH, scenery::HEIGHT, scenery::paint());
    let front = |z| {
        let node = Node {
            position_type: PositionType::Absolute,
            ..default()
        };
        (node, GlobalZIndex(z), Backdrop)
    };
    commands.spawn((front(8), ImageNode::new(images.add(picture))));
    let pale = Color::srgb_u8(0xfb, 0xee, 0xd6);
    let (mut title, mut place) = (pen.title(texts::GAME.say(), 92.0), front(9));
    title.2.0 = pale;
    place.0 = Node {
        position_type: PositionType::Absolute,
        right: px(56),
        top: px(36),
        align_items: AlignItems::FlexEnd,
        ..column(2.0)
    };
    commands.spawn(place).with_children(|lines| {
        lines.spawn(title);
        lines.spawn((pen.bold(texts::SUBTITLE.say(), 18.0, pale), Subtitle));
    });
}

/// Keeps the picture over the whole window without distorting it, then takes it down.
pub fn cover(
    mut commands: Commands,
    game: Res<Game>,
    window: Single<&Window>,
    mut pictures: Query<(Entity, &mut Node, Has<ImageNode>), With<Backdrop>>,
) {
    let real = Vec2::new(scenery::WIDTH as f32, scenery::HEIGHT as f32);
    let size = real * (window.size() / real).max_element();
    for (entity, mut node, picture) in &mut pictures {
        if game.playing {
            commands.entity(entity).despawn();
        } else if picture && node.width != px(size.x) {
            // The wood stays on the left, under the menu, and the ground at the bottom.
            (node.left, node.bottom) = (px(0), px(0));
            (node.width, node.height) = (px(size.x), px(size.y));
        }
    }
}

pub fn follow(
    mut commands: Commands,
    (game, opened, fonts): (Res<Game>, Res<Opened>, Res<Fonts>),
    (volume, menu, language, rivals): (Res<Volume>, Res<Menu>, Res<Language>, Res<Rivals>),
    relief: Res<Relief>,
    slots: Query<(Entity, &Slot)>,
    mut nodes: Query<(&Slot, &mut Node, &mut BackgroundColor)>,
) {
    let changed = game.is_changed()
        || volume.is_changed()
        || menu.is_changed()
        || rivals.is_changed()
        || relief.is_changed();
    if !opened.is_changed() && !(opened.page.is_some() && changed) {
        return;
    }
    for (slot, mut node, mut shade) in &mut nodes {
        if *slot == Slot::Page {
            // The first page leaves the picture free.
            let first = opened.page == Some(Page::Home) && !game.playing;
            let dark = Color::srgba(0.1, 0.1, 0.05, if first { 0.0 } else { 0.6 });
            shade.set_if_neq(BackgroundColor(dark));
            (node.justify_content, node.padding) = if first {
                (JustifyContent::FlexStart, UiRect::left(px(48)))
            } else {
                (JustifyContent::Center, UiRect::ZERO)
            };
            node.display = if opened.page.is_some() {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
    let pen = Pen(&fonts);
    refill(&mut commands, &slots, Slot::Page, |back| {
        let Some(page) = opened.page else {
            return;
        };
        back.spawn(sheet()).with_children(|sheet| {
            sheet
                .spawn(Node {
                    width: px(match page {
                        Page::Home => 300,
                        Page::Settings | Page::Help => 460,
                        _ => 640,
                    }),
                    ..column(12.0)
                })
                .with_children(|body| {
                    // The name of the game is already on the picture.
                    let first = page == Page::Home && !game.playing;
                    if !first {
                        body.spawn(spread()).with_children(|line| {
                            let title = match page {
                                Page::Home => texts::MENU.say(),
                                Page::Scenarios => texts::NEW_GAME.say(),
                                Page::Campaigns => texts::CAMPAIGNS.say(),
                                Page::Battles => menu::war(&game, menu.era.as_deref()),
                                Page::Saves => texts::SAVES.say(),
                                Page::Maps => texts::EDITOR.say(),
                                Page::Drafts => texts::DRAFTS.say(),
                                Page::Settings => texts::SETTINGS.say(),
                                Page::Help => texts::HELP_TITLE.say(),
                                Page::Mission => texts::MISSION.say(),
                                Page::Between => menu::campaign_name(&game),
                                Page::Tips => texts::TIPS.say(),
                                Page::Rules => texts::RULES.say(),
                            };
                            line.spawn(pen.title(title, 24.0));
                            let inner = matches!(
                                page,
                                Page::Scenarios
                                    | Page::Campaigns
                                    | Page::Battles
                                    | Page::Saves
                                    | Page::Maps
                                    | Page::Drafts
                            );
                            line.spawn((
                                pen.button(
                                    if inner {
                                        texts::BACK.say()
                                    } else {
                                        texts::CLOSE.say()
                                    },
                                    false,
                                ),
                                observe(|_: On<Activate>, game: Res<Game>, mut opened: ResMut<Opened>| {
                                    opened.leave(game.playing);
                                }),
                            ));
                        });
                    }
                    let long = Node {
                        max_height: vh(75),
                        overflow: Overflow::scroll_y(),
                        ..column(10.0)
                    };
                    body.spawn((long, Long)).with_children(|body| match page {
                        Page::Home => menu::home(body, &pen, &game, &menu),
                        Page::Scenarios => menu::scenarios(body, &pen, &game, &menu),
                        Page::Campaigns => menu::conflicts(body, &pen, &game, &menu),
                        Page::Battles => menu::campaigns(body, &pen, &game, &menu),
                        Page::Saves => menu::saves(body, &pen, &game, &menu),
                        Page::Maps => editor::maps(body, &pen, &game, &menu),
                        Page::Drafts => draft::list(body, &pen, &game, &menu),
                        Page::Settings => {
                            settings(body, &pen, &game, (&volume, language.0, &relief), &rivals)
                        }
                        Page::Help => help(body, &pen),
                        Page::Mission => mission(body, &pen, &game),
                        Page::Between => menu::between(body, &pen, &game),
                        Page::Tips => tips::page(body, &pen, &game),
                        Page::Rules => rules(body, &pen, &game, opened.rules.as_deref()),
                    });
                });
        });
    });
}

/// What scrolls when it is higher than the window.
#[derive(Debug, Component)]
pub struct Long;

/// Scrolls the page.
pub fn scroll(
    wheel: Res<AccumulatedMouseScroll>,
    window: Single<&Window>,
    mut pages: Query<(&ComputedNode, &mut ScrollPosition), With<Long>>,
) {
    if wheel.delta.y == 0.0 {
        return;
    }
    let step = match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y * 30.0,
        MouseScrollUnit::Pixel => wheel.delta.y / window.scale_factor(),
    };
    for (node, mut place) in &mut pages {
        let hidden = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        place.y = (place.y - step).clamp(0.0, hidden.max(0.0));
    }
}

fn settings(
    body: &mut ChildSpawnerCommands,
    pen: &Pen,
    game: &Game,
    (volume, language, relief): (&Volume, Lang, &Relief),
    rivals: &Rivals,
) {
    body.spawn(pen.bold(texts::LANGUAGE.say(), 15.0, INK));
    body.spawn(row(8.0)).with_children(|line| {
        for lang in Lang::ALL {
            line.spawn((
                pen.button(texts::language(lang).say(), language == lang),
                observe(move |_: On<Activate>, mut language: ResMut<Language>| {
                    language.set_if_neq(Language(lang));
                }),
            ));
        }
    });
    body.spawn(pen.bold(texts::LEVEL.say(), 15.0, INK));
    body.spawn(row(8.0)).with_children(|line| {
        for level in Level::ALL {
            line.spawn((
                pen.button(&texts::level_name(level), game.level == level),
                observe(move |_: On<Activate>, mut game: ResMut<Game>| game.level = level),
            ));
        }
    });
    body.spawn(pen.plain(texts::level(game.level), 14.0, FADED));
    rival::settings(body, pen, game, rivals);
    body.spawn(pen.bold(texts::VIEW.say(), 15.0, INK));
    body.spawn(row(8.0)).with_children(|line| {
        for (text, wanted) in [(texts::FLAT.say(), false), (texts::RELIEF.say(), true)] {
            line.spawn((
                pen.button(text, relief.wanted == wanted),
                observe(move |_: On<Activate>, mut relief: ResMut<Relief>| relief.wanted = wanted),
            ));
        }
    });
    body.spawn(pen.bold(texts::SOUND.say(), 15.0, INK));
    body.spawn(row(8.0)).with_children(|line| {
        for (text, louder) in [(texts::QUIETER.say(), false), (texts::LOUDER.say(), true)] {
            line.spawn((
                pen.button(text, false),
                observe(
                    move |_: On<Activate>, mut volume: ResMut<Volume>, mut game: ResMut<Game>| {
                        volume.step(louder);
                        // To judge by ear.
                        game.sounds.play(Sound::Rifles);
                    },
                ),
            ));
        }
        line.spawn((
            pen.button(texts::MUTE.say(), volume.muted),
            observe(|_: On<Activate>, mut volume: ResMut<Volume>| volume.muted = !volume.muted),
        ));
        line.spawn(pen.plain(volume.text(), 14.0, INK));
    });
}

/// A button that opens the rules, all of them or those of a kind of unit.
pub fn read(kind: Option<String>) -> impl Bundle {
    observe(move |_: On<Activate>, mut opened: ResMut<Opened>| opened.read(kind.clone()))
}

/// The rules, all of them or those of a kind of unit.
fn rules(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, kind: Option<&str>) {
    let unit = kind.and_then(|kind| game.data.units.get(kind));
    if let Some(unit) = unit {
        body.spawn(spread()).with_children(|line| {
            line.spawn(pen.bold(unit.name.say(), 18.0, INK));
            line.spawn((pen.button(texts::ALL_RULES.say(), false), read(None)));
        });
        body.spawn(pen.plain(texts::figures(unit), 14.0, INK));
    }
    for section in rulebook::sections(unit) {
        body.spawn(pen.bold(section.title, 16.0, INK));
        for line in section.lines {
            match line {
                Line::Plain(text) => {
                    body.spawn(pen.plain(text, 14.0, FADED));
                }
                Line::Item(head, rest) => {
                    body.spawn(pen.plain(format!("•  {head}{rest}"), 14.0, FADED));
                }
            }
        }
    }
}

/// What the battle is about. A click on an objective shows it.
fn mission(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game) {
    let own = game.battle.teams[game.viewer];
    let attacks = own == game.battle.attacker;
    menu::place(body, pen, game);
    body.spawn(pen.bold(game.scenario.name.say(), 17.0, INK));
    body.spawn(pen.plain(game.scenario.briefing.say(), 14.0, INK));
    body.spawn(pen.bold(texts::duty(attacks, game.battle.turns), 14.0, INK));
    body.spawn(pen.plain(
        texts::turns_left(game.battle.clock.turn, game.battle.turns),
        13.0,
        FADED,
    ));
    for objective in &game.scenario.objectives {
        let Some(hex) = parse_position(&objective.at) else {
            continue;
        };
        let held = game.battle.objectives.contains(&(hex, Some(own)));
        body.spawn(spread()).with_children(|line| {
            line.spawn(pen.bold(
                texts::objective(objective.name.say(), held),
                14.0,
                if held { GREEN } else { INK },
            ));
            line.spawn((
                pen.button(&texts::show(&objective.at), false),
                observe(
                    move |_: On<Activate>, mut opened: ResMut<Opened>, mut pointed: ResMut<Pointed>| {
                        opened.page = None;
                        pointed.chosen = Some(hex);
                        pointed.focus = Some(Goal::at(hex));
                    },
                ),
            ));
        });
    }
    if menu::is_new(game) {
        body.spawn((
            pen.choice(texts::BEGIN.say()),
            observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.page = None),
        ));
    }
}

fn help(body: &mut ChildSpawnerCommands, pen: &Pen) {
    body.spawn((pen.choice(texts::ALL_RULES.say()), read(None)));
    for (what, how) in texts::HELP {
        body.spawn(row(10.0)).with_children(|line| {
            line.spawn((
                Node {
                    width: px(130),
                    flex_shrink: 0.0,
                    ..default()
                },
                children![pen.bold(what.say(), 14.0, INK)],
            ));
            line.spawn(pen.plain(how.say(), 14.0, FADED));
        });
    }
}
