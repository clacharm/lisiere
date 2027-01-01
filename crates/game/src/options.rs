//! The options of the command line, explained in French or in English.

use clap::CommandFactory;
use lisiere_rules::data::Lang;

use crate::Arguments;

/// The game in one line, for `--help` in English.
const ABOUT: &str = "Turn-based tactical board game, from 1940 to an invasion from elsewhere";

/// The options of the command line in English. Their French is beside each of them, in `main.rs`.
const OPTIONS: &[(&str, &str)] = &[
    (
        "scenario",
        "Scenario to open without the menu: name of its file, without .toml",
    ),
    (
        "niveau",
        "Level of the computer: facile (easy), normal or difficile (hard)",
    ),
    (
        "ia",
        "Has the enemy played by an outside AI, at this address: see docs/API.md",
    ),
    (
        "modele",
        "Ollama model that plays the enemy. Without --ia, on this computer",
    ),
    (
        "carte",
        "Shows a map alone, without a battle: name of its file, without .toml",
    ),
    (
        "relief",
        "Shows the battle in relief; the B key goes from one view to the other",
    ),
    ("muet", "Turns the sound off"),
    (
        "langue",
        "Language of the game: fr or en (by default, that of the settings, or of the system)",
    ),
    (
        "data",
        "Folder of the game files (by default, that of the installation, or 'data')",
    ),
    ("reprendre", "Resumes the game under way without the menu"),
    (
        "parties",
        "Folder of the saved games (by default, that of the system)",
    ),
    (
        "capture",
        "Saves a picture of the window in this PNG file, then quits",
    ),
    (
        "editer",
        "Opens the editor on a copy of this map, or on a new one with 'nouvelle'",
    ),
    ("composer", "Opens the scenario editor on a copy of this scenario"),
];

/// The options, explained in the language of the system: that of the player is not known yet.
pub fn command(lang: Lang) -> clap::Command {
    let options = Arguments::command();
    if lang == Lang::Fr {
        return options;
    }
    OPTIONS
        .iter()
        .fold(options.about(ABOUT), |options, (name, help)| {
            options.mut_arg(name, |option| option.help(*help))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_is_explained_in_both_languages() {
        let french = command(Lang::Fr);
        let english = command(Lang::En);
        for (option, own) in french.get_arguments().zip(english.get_arguments()) {
            let name = option.get_id().as_str();
            if !option.is_hide_set() && !["help", "version"].contains(&name) {
                assert_ne!(option.get_help(), own.get_help(), "{name}");
            }
        }
    }
}
