//! Who plays against the player: the computer, or an artificial intelligence from outside.

use std::thread::{self, JoinHandle};

use bevy::prelude::*;
use bevy::ui_widgets::{Activate, observe};
use lisiere_outside::ask::{self, OLLAMA, Player};

use crate::ui::{FADED, INK, Pen, row};
use crate::{Game, texts};

/// The models found on this computer.
#[derive(Debug, Default, Resource)]
pub struct Rivals {
    /// None until someone has looked for them.
    found: Option<Vec<String>>,
    search: Option<JoinHandle<Vec<String>>>,
}

/// Waits for the list of the models, apart from the window.
pub fn look(mut rivals: ResMut<Rivals>) {
    let done = rivals.search.as_ref().is_some_and(JoinHandle::is_finished);
    if done && let Some(search) = rivals.search.take() {
        rivals.found = Some(search.join().unwrap_or_default());
    }
}

/// Chooses the opponent.
pub fn settings(body: &mut ChildSpawnerCommands, pen: &Pen, game: &Game, rivals: &Rivals) {
    body.spawn(pen.bold(texts::RIVAL.say(), 15.0, INK));
    let wrapped = Node {
        flex_wrap: FlexWrap::Wrap,
        ..row(8.0)
    };
    body.spawn(wrapped).with_children(|line| {
        line.spawn((
            pen.button(texts::COMPUTER.say(), game.outside.is_none()),
            observe(|_: On<Activate>, mut game: ResMut<Game>| choose(&mut game, None)),
        ));
        let mut known: Vec<Player> = rivals.found.iter().flatten().map(|model| local(model)).collect();
        // The one given when the game was started, too.
        if let Some(player) = game.outside.as_ref().filter(|player| !known.contains(player)) {
            known.insert(0, player.clone());
        }
        for player in known {
            line.spawn((
                pen.button(player.name(), game.outside.as_ref() == Some(&player)),
                observe(move |_: On<Activate>, mut game: ResMut<Game>| {
                    choose(&mut game, Some(player.clone()));
                }),
            ));
        }
        if rivals.search.is_none() {
            line.spawn((
                pen.button(texts::LOOK_FOR_MODELS.say(), false),
                observe(|_: On<Activate>, mut rivals: ResMut<Rivals>| {
                    rivals.search = Some(thread::spawn(|| ask::models(OLLAMA)));
                }),
            ));
        }
    });
    let note = match &rivals.found {
        _ if rivals.search.is_some() => texts::LOOKING.say(),
        Some(models) if models.is_empty() => texts::NO_MODEL.say(),
        _ => texts::RIVAL_NOTE.say(),
    };
    body.spawn(pen.plain(note, 14.0, FADED));
}

fn local(model: &str) -> Player {
    Player::at(None, Some(model.into()))
}

/// Changes the opponent, at any time: from its next order.
fn choose(game: &mut Game, player: Option<Player>) {
    game.outside = player;
    game.promised = None;
}
