//! The window over the map: settings and help. The computer waits while it is open.

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use lisiere_rules::computer::Level;

use crate::sound::{Sound, Volume};
use crate::ui::{FADED, INK, Opened, Page, Pen, Slot, column, refill, row, sheet, spread};
use crate::{Fonts, Game, texts};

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

pub fn follow(
    mut commands: Commands,
    (game, opened, fonts, volume): (Res<Game>, Res<Opened>, Res<Fonts>, Res<Volume>),
    slots: Query<(Entity, &Slot)>,
    mut nodes: Query<(&Slot, &mut Node)>,
) {
    if !opened.is_changed() && !(opened.page.is_some() && (game.is_changed() || volume.is_changed())) {
        return;
    }
    for (slot, mut node) in &mut nodes {
        if *slot == Slot::Page {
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
                    width: px(400),
                    ..column(12.0)
                })
                .with_children(|body| {
                    body.spawn(spread()).with_children(|line| {
                        let title = match page {
                            Page::Settings => texts::SETTINGS,
                            Page::Help => texts::HELP_TITLE,
                        };
                        line.spawn(pen.title(title, 24.0));
                        line.spawn((
                            pen.button(texts::CLOSE, false),
                            observe(|_: On<Activate>, mut opened: ResMut<Opened>| opened.page = None),
                        ));
                    });
                    match page {
                        Page::Settings => settings(body, &pen, &game, &volume),
                        Page::Help => help(body, &pen),
                    }
                });
        });
    });
}

fn settings(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, volume: &Volume) {
    body.spawn(pen.bold(texts::LEVEL, 15.0, INK));
    body.spawn(row(8.0)).with_children(|line| {
        for level in Level::ALL {
            line.spawn((
                pen.button(&level.to_string(), game.level == level),
                observe(move |_: On<Activate>, mut game: ResMut<Game>| game.level = level),
            ));
        }
    });
    body.spawn(pen.plain(texts::level(game.level), 14.0, FADED));
    body.spawn(pen.bold(texts::SOUND, 15.0, INK));
    body.spawn(row(8.0)).with_children(|line| {
        for (text, louder) in [(texts::QUIETER, false), (texts::LOUDER, true)] {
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
            pen.button(texts::MUTE, volume.muted),
            observe(|_: On<Activate>, mut volume: ResMut<Volume>| volume.muted = !volume.muted),
        ));
        line.spawn(pen.plain(volume.text(), 14.0, INK));
    });
}

fn help(body: &mut ChildSpawnerCommands, pen: &Pen) {
    for (what, how) in texts::HELP {
        body.spawn(row(10.0)).with_children(|line| {
            line.spawn((
                Node {
                    width: px(130),
                    flex_shrink: 0.0,
                    ..default()
                },
                children![pen.bold(*what, 14.0, INK)],
            ));
            line.spawn(pen.plain(*how, 14.0, FADED));
        });
    }
}
