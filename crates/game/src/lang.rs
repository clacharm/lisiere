//! The language of the window: French or English, chosen in the settings and kept for the next time.
//!
//! The texts are read in the language of the moment, wherever they are written: nothing shown has
//! to carry it along. Changing it fills the whole window again.

use std::sync::atomic::{AtomicU8, Ordering};

use bevy::prelude::*;
use lisiere_rules::data::{Lang, Text as Words};

use crate::draft::Draft;
use crate::editor::Editor;
use crate::menu::Menu;
use crate::store::Store;
use crate::ui::Opened;
use crate::{Game, texts};

/// The language of the window, for the whole program.
static NOW: AtomicU8 = AtomicU8::new(0);

#[cfg(test)]
thread_local! {
    /// The language of one test, whatever the others are doing.
    static TRIED: std::cell::Cell<Option<Lang>> = const { std::cell::Cell::new(None) };
}

const fn number(lang: Lang) -> u8 {
    match lang {
        Lang::Fr => 0,
        Lang::En => 1,
    }
}

/// The language of the texts shown now.
pub fn now() -> Lang {
    #[cfg(test)]
    if let Some(lang) = TRIED.get() {
        return lang;
    }
    let chosen = NOW.load(Ordering::Relaxed);
    let known = Lang::ALL.into_iter().find(|lang| number(*lang) == chosen);
    known.unwrap_or_default()
}

/// Changes the language of every text shown from now on.
pub fn set(lang: Lang) {
    // The tests run together: none may change the language of the others.
    let kept = if cfg!(test) { &ASKED_IN_A_TEST } else { &NOW };
    kept.store(number(lang), Ordering::Relaxed);
}

/// What a test has asked for, which [`now`] never reads.
static ASKED_IN_A_TEST: AtomicU8 = AtomicU8::new(0);

/// What some code says in a language, without changing it for the other tests.
#[cfg(test)]
pub fn with<T>(lang: Lang, say: impl FnOnce() -> T) -> T {
    let before = TRIED.replace(Some(lang));
    let said = say();
    TRIED.set(before);
    said
}

/// A text of the data files, in the language of the window.
pub trait Say {
    /// French when the text has no English: a scenario of the player, an extension.
    fn say(&self) -> &str;
}

impl Say for Words {
    fn say(&self) -> &str {
        self.get(now())
    }
}

/// What is wrong in a file, a line each.
pub fn lines(problems: &[Words]) -> String {
    let lines: Vec<_> = problems.iter().map(Say::say).collect();
    lines.join("\n")
}

/// The language that the player has chosen. Changing it changes the window at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Resource)]
pub struct Language(pub Lang);

/// The language of the system when it is English, otherwise French.
pub fn of_the_system() -> Lang {
    among(sys_locale::get_locales())
}

/// The first language that the game speaks, in the order the player prefers them.
fn among(locales: impl IntoIterator<Item = String>) -> Lang {
    let mut spoken = locales.into_iter().filter_map(|locale| Lang::named(&locale));
    spoken.next().unwrap_or_default()
}

/// The language to begin with: the one asked for, the one chosen last time, or the one of the system.
pub fn first(asked: Option<Lang>, store: &Store) -> Lang {
    asked.or_else(|| store.language()).unwrap_or_else(of_the_system)
}

/// The subtitle on the picture of the menu.
#[derive(Debug, Component)]
pub struct Subtitle;

/// When the language has changed: keeps it, then has everything written again.
pub fn follow(
    language: Res<Language>,
    store: Res<Store>,
    (mut game, mut opened, mut menu): (ResMut<Game>, ResMut<Opened>, ResMut<Menu>),
    (mut editor, mut draft): (ResMut<Editor>, ResMut<Draft>),
    mut subtitles: Query<&mut Text, With<Subtitle>>,
    mut shown: Local<Option<Lang>>,
) {
    // The first time, the window is about to be written in this language anyway.
    let before = shown.replace(language.0);
    if before.is_none() || before == Some(language.0) {
        return;
    }
    set(language.0);
    // Nothing to keep is no reason to stay in the other language.
    let _ = store.keep_language(language.0);
    // The bands under the counters are written with them.
    game.relaid += 1;
    opened.set_changed();
    menu.set_changed();
    editor.set_changed();
    draft.set_changed();
    for mut subtitle in &mut subtitles {
        subtitle.0 = texts::SUBTITLE.say().into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_of_the_data_follows_the_language() {
        let ford = Words::new("Le gué").with_english("The ford");
        let own = Words::new("Chez moi");
        assert_eq!(with(Lang::Fr, || ford.say().to_owned()), "Le gué");
        assert_eq!(with(Lang::En, || ford.say().to_owned()), "The ford");
        // A scenario of the player has no English.
        assert_eq!(with(Lang::En, || own.say().to_owned()), "Chez moi");
        assert_eq!(with(Lang::En, || with(Lang::Fr, now)), Lang::Fr);
    }

    /// How many times the pages had to be written.
    #[derive(Debug, Default, Resource)]
    struct Written(u32);

    fn count(opened: Res<Opened>, mut written: ResMut<Written>) {
        if opened.is_changed() {
            written.0 += 1;
        }
    }

    #[test]
    fn choosing_a_language_keeps_it_and_writes_the_window_again() {
        use lisiere_rules::battle::Battle;
        use lisiere_rules::data::GameData;
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        let kept = std::env::temp_dir().join(format!("lisiere-follow-{}", std::process::id()));
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .insert_resource(Store(Some(kept.clone())))
            .insert_resource(Language(Lang::Fr))
            .init_resource::<Opened>()
            .init_resource::<Menu>()
            .init_resource::<Editor>()
            .init_resource::<Draft>()
            .init_resource::<Written>()
            .add_systems(Update, (follow, count).chain());
        app.update();
        app.update();
        // Once, when the window opens.
        assert_eq!(app.world().resource::<Written>().0, 1);
        let store = Store(Some(kept.clone()));
        // Nothing is written as long as the player has not chosen.
        assert_eq!(store.language(), None);
        assert_eq!(app.world().resource::<Game>().relaid, 0);
        app.world_mut().resource_mut::<Language>().0 = Lang::En;
        app.update();
        assert_eq!(store.language(), Some(Lang::En));
        assert_eq!(app.world().resource::<Game>().relaid, 1);
        assert_eq!(ASKED_IN_A_TEST.load(Ordering::Relaxed), number(Lang::En));
        assert_eq!(app.world().resource::<Written>().0, 2);
        // The same language again changes nothing.
        app.world_mut().resource_mut::<Language>().0 = Lang::En;
        app.update();
        assert_eq!(app.world().resource::<Game>().relaid, 1);
        assert_eq!(app.world().resource::<Written>().0, 2);
        std::fs::remove_dir_all(kept).expect("cleaned");
    }

    #[test]
    fn the_game_begins_in_english_only_on_an_english_system() {
        let locales = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>();
        assert_eq!(among(locales(&["en-GB", "fr-FR"])), Lang::En);
        assert_eq!(among(locales(&["fr-FR", "en-US"])), Lang::Fr);
        assert_eq!(among(locales(&["de-DE"])), Lang::Fr);
        assert_eq!(among(locales(&["de-DE", "en-US"])), Lang::En);
        assert_eq!(among(locales(&[])), Lang::Fr);
    }

    #[test]
    fn the_language_asked_for_comes_before_the_one_kept() {
        let folder = std::env::temp_dir().join(format!("lisiere-lang-{}", std::process::id()));
        let store = Store(Some(folder.clone()));
        assert_eq!(store.language(), None);
        store.keep_language(Lang::En).expect("kept");
        assert_eq!(store.language(), Some(Lang::En));
        assert_eq!(first(None, &store), Lang::En);
        assert_eq!(first(Some(Lang::Fr), &store), Lang::Fr);
        store.keep_language(Lang::Fr).expect("kept");
        assert_eq!(first(None, &store), Lang::Fr);
        // Without a folder, nothing is kept and the system decides.
        assert_eq!(Store(None).language(), None);
        std::fs::remove_dir_all(folder).expect("cleaned");
    }
}
