//! The bar above the map: who plays, the turn, and the phases with the current one lit.

use bevy::prelude::*;
use bevy::ui_widgets::observe;
use lisiere_rules::turn::Phase;

use crate::lang::Say;
use crate::menu::{Request, ask};
use crate::play::Tone;
use crate::ui::{
    FADED, GREEN, INK, PAPER, Pen, SHEET, Slot, TAKEN, column, grid, refill, row, side_color, spread,
};
use crate::{Editing, Fonts, Game, editor, panel, play, texts};

/// Height of the bar, in logical pixels.
pub const HEIGHT: f32 = 62.0;

pub fn build(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(panel::WIDTH),
            height: px(HEIGHT),
            column_gap: px(14),
            overflow: Overflow::clip(),
            border: UiRect::bottom(px(2)),
            ..default()
        },
        BackgroundColor(PAPER),
        BorderColor::all(FADED),
        Slot::Bar,
    ));
}

pub fn follow(mut commands: Commands, game: Res<Game>, fonts: Res<Fonts>, slots: Query<(Entity, &Slot)>) {
    let pen = Pen(&fonts);
    let clock = game.battle.clock;
    refill(&mut commands, &slots, Slot::Bar, |bar| {
        if let Some(editing) = game.editing {
            bar.spawn(Node {
                padding: UiRect::horizontal(px(16)),
                flex_grow: 1.0,
                ..spread()
            })
            .with_children(|bar| {
                bar.spawn(column(2.0)).with_children(|bar| {
                    bar.spawn(pen.bold(texts::editing(editing), 19.0, INK));
                    match game.news.iter().find(|news| news.tone == Tone::Good) {
                        Some(news) => bar.spawn(pen.bold(news.effect.clone(), 13.0, GREEN)),
                        None => bar.spawn(pen.plain(texts::ALWAYS_SAVED.say(), 13.0, FADED)),
                    };
                });
                bar.spawn(row(14.0)).with_children(|bar| {
                    bar.spawn(Node {
                        width: px(210),
                        ..grid(2)
                    })
                    .with_children(|bar| {
                        for (other, text) in [
                            (Editing::Map, texts::MAP.say()),
                            (Editing::Scenario, texts::SCENARIO.say()),
                        ] {
                            let mut tab = bar.spawn(pen.segment(text, editing == other));
                            if editing != other {
                                tab.insert(ask(Request::Swap));
                            }
                        }
                    });
                    bar.spawn((pen.choice(texts::KEEP.say()), observe(editor::save_now)));
                });
            });
            return;
        }
        if game.battle.is_over() {
            bar.spawn(Node {
                padding: UiRect::left(px(16)),
                ..row(0.0)
            })
            .with_children(|bar| {
                bar.spawn(pen.bold(texts::OVER.say(), 20.0, INK));
            });
            return;
        }
        let own = play::player_acts(&game);
        bar.spawn((
            Node {
                width: px(215),
                padding: UiRect::left(px(16)),
                justify_content: JustifyContent::Center,
                ..column(0.0)
            },
            BackgroundColor(side_color(&game, clock.acting)),
        ))
        .with_children(|who| {
            who.spawn(pen.bold(
                if own {
                    texts::YOU_PLAY.say()
                } else {
                    texts::COMPUTER_PLAYS.say()
                },
                19.0,
                SHEET,
            ));
            who.spawn(pen.plain(
                game.scenario.sides[clock.acting].name.say().to_owned(),
                13.0,
                SHEET,
            ));
        });
        bar.spawn(Node {
            justify_content: JustifyContent::Center,
            ..column(6.0)
        })
        .with_children(|lines| {
            lines.spawn(spread()).with_children(|line| {
                let side = game.scenario.sides[clock.active].name.say();
                line.spawn(pen.bold(texts::turn(clock.turn, game.battle.turns, side), 14.0, INK));
            });
            lines.spawn(row(4.0)).with_children(|line| {
                for phase in Phase::ALL {
                    let now = phase == clock.phase;
                    // Nobody decides anything in these phases.
                    let automatic = phase == Phase::CloseCombat;
                    let ink = if now || !automatic { INK } else { FADED };
                    line.spawn((
                        Node {
                            padding: UiRect::axes(px(7), px(3)),
                            border_radius: BorderRadius::all(px(4)),
                            ..default()
                        },
                        BackgroundColor(if now { TAKEN } else { Color::NONE }),
                        children![if now {
                            pen.bold(texts::phase(phase), 14.0, ink)
                        } else {
                            pen.plain(texts::phase(phase), 12.0, ink)
                        }],
                    ));
                }
            });
        });
    });
}
