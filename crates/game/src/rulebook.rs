//! The rules, read from the files that the documentation shows: `docs/RULES_fr.md` in French and
//! `docs/RULES.md` in English. Both have the same parts, for the same readers, in the same order.

use lisiere_rules::data::{Counted, Figures, Lang, Unit};

use crate::lang;

/// The file of the rules in a language.
const fn file(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => include_str!("../../../docs/RULES_fr.md"),
        Lang::En => include_str!("../../../docs/RULES.md"),
    }
}

/// A line of the rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Plain(String),
    /// An item of a list: its first words, then the rest.
    Item(String, String),
}

/// A part of the rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub title: &'static str,
    /// Who it is about, as in [`traits`]. `tous` for everyone, `général` for no one in particular.
    pub about: Vec<&'static str>,
    pub lines: Vec<Line>,
}

/// What the rules say about a unit, by the names used in the file.
pub fn traits(unit: &Unit) -> Vec<&'static str> {
    let vehicle = unit.is_vehicle();
    let creature = unit.figures == Figures::Creature;
    let team = !vehicle && !unit.heavy && !unit.precise && !unit.leader && unit.counted == Counted::Men;
    [
        ("lourde", unit.heavy),
        ("indirecte", unit.indirect),
        ("précise", unit.precise),
        (
            "discrète",
            unit.stealth.is_some() || unit.reconnaissance && !vehicle,
        ),
        ("chef", unit.leader),
        ("espion", unit.civilian),
        ("véhicule", vehicle),
        ("transport", unit.carries > 0 || !vehicle),
        ("barge", unit.boat && unit.carries > 0),
        ("navire", unit.boat && unit.carries == 0),
        ("nageur", unit.swims || unit.inflatable),
        ("hélicoptère", unit.flies && !creature),
        ("volante", unit.flies && creature),
        ("colosse", vehicle && creature && !unit.flies),
        ("nocturne", unit.night_vision),
        ("antiaérienne", unit.flak.is_some()),
        ("flammes", unit.flames),
        ("sapeur", unit.engineer),
        ("charges", unit.charges > 0),
        ("équipe", team),
        ("griffes", unit.has_claws()),
        ("pied", !vehicle),
        ("tous", true),
    ]
    .into_iter()
    .filter_map(|(name, has)| has.then_some(name))
    .collect()
}

/// Every part of the rules, or only those about a unit. The values to adjust stay in the file.
pub fn sections(unit: Option<&Unit>) -> Vec<Section> {
    let traits = unit.map(traits);
    let mut sections = read(file(lang::now()));
    sections.retain(|section| match &traits {
        Some(traits) => section.about.iter().any(|name| traits.contains(name)),
        None => !section.about.contains(&"réglage"),
    });
    sections
}

fn read(file: &'static str) -> Vec<Section> {
    let parts = file.split("\n## ").skip(1);
    parts
        .map(|part| {
            let (title, text) = part.split_once('\n').unwrap_or((part, ""));
            let mut about = Vec::new();
            let mut lines = Vec::new();
            for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                if let Some(names) = line.strip_prefix("<!-- pour : ") {
                    about = names.trim_end_matches(" -->").split(", ").collect();
                } else if let Some(item) = line.strip_prefix("- ") {
                    let (head, rest) = item
                        .strip_prefix("**")
                        .and_then(|item| item.split_once("**"))
                        .unwrap_or(("", item));
                    lines.push(Line::Item(plain(head), plain(rest)));
                } else {
                    lines.push(Line::Plain(plain(line)));
                }
            }
            Section { title, about, lines }
        })
        .collect()
}

/// Without the marks of the file.
fn plain(text: &str) -> String {
    text.replace("**", "").replace('`', "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::data::GameData;
    use std::collections::BTreeSet;
    use std::path::Path;

    #[test]
    fn every_part_of_the_rules_finds_its_readers() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let known: BTreeSet<_> = data.units.values().flat_map(traits).collect();
        let all = read(file(Lang::Fr));
        for section in &all {
            assert!(
                !section.lines.is_empty() && !section.about.is_empty(),
                "{section:?}"
            );
            for name in &section.about {
                assert!(
                    known.contains(name) || ["général", "réglage"].contains(name),
                    "{name}"
                );
            }
        }
        let used: BTreeSet<_> = all.iter().flat_map(|section| section.about.clone()).collect();
        assert!(known.is_subset(&used), "{known:?} {used:?}");
        assert_eq!(sections(None).len(), all.len() - 1);
    }

    #[test]
    fn the_rules_have_the_same_parts_in_each_language() {
        let (french, english) = (read(file(Lang::Fr)), read(file(Lang::En)));
        assert_eq!(french.len(), english.len());
        for (ours, theirs) in french.iter().zip(&english) {
            assert_eq!(ours.about, theirs.about, "{} / {}", ours.title, theirs.title);
            // The same paragraphs and the same lists, one for one.
            let shape = |section: &Section| -> Vec<bool> {
                let lines = section.lines.iter();
                lines.map(|line| matches!(line, Line::Item(..))).collect()
            };
            assert_eq!(shape(ours), shape(theirs), "{} / {}", ours.title, theirs.title);
            // The same numbers: a rule says the same thing in both.
            let numbers = |section: &Section| -> Vec<String> {
                let text: String = section
                    .lines
                    .iter()
                    .map(|line| match line {
                        Line::Plain(text) => format!("{text} "),
                        Line::Item(head, rest) => format!("{head} {rest} "),
                    })
                    .collect();
                let digits = text.split(|letter: char| !letter.is_ascii_digit());
                let mut numbers: Vec<String> =
                    digits.filter(|part| !part.is_empty()).map(Into::into).collect();
                numbers.sort_unstable();
                numbers
            };
            assert_eq!(
                numbers(ours),
                numbers(theirs),
                "{} / {}",
                ours.title,
                theirs.title
            );
        }
        // The marks of each language stay in its own file.
        assert!(!file(Lang::En).contains(" %") && !file(Lang::En).contains('«'));
        assert!(!file(Lang::Fr).contains('“'));
    }

    #[test]
    fn a_unit_shows_its_own_rules_in_english_too() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let titles = |key: &str| -> Vec<_> {
            let sections = lang::with(Lang::En, || sections(Some(&data.units[key])));
            sections.into_iter().map(|section| section.title).collect()
        };
        let mortar = titles("french_mortar");
        assert_eq!(mortar[..2], ["Mortars and guns", "Firing over obstacles"]);
        assert!(!mortar.contains(&"Vehicles") && !mortar.contains(&"The turn"));
        assert!(titles("us_engineers").contains(&"Engineers"));
        assert!(titles("us_commando").contains(&"Explosive charges"));
        assert!(titles("french_leader").contains(&"Leader"));
        assert!(!titles("us_stuart").contains(&"Joining"));
        let all = lang::with(Lang::En, || sections(None));
        assert_eq!(all.len(), read(file(Lang::En)).len() - 1);
    }

    #[test]
    fn the_machines_of_the_earth_are_not_creatures() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let has = |key: &str, name: &str| traits(&data.units[key]).contains(&name);
        assert!(has("earth_shuttle", "hélicoptère") && !has("earth_shuttle", "volante"));
        assert!(has("earth_mecha", "véhicule") && !has("earth_mecha", "colosse"));
        assert!(has("swarm_flyer", "volante") && has("swarm_colossus", "colosse"));
    }

    #[test]
    fn a_unit_only_shows_its_own_rules() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let titles = |key: &str| -> Vec<_> {
            let sections = sections(Some(&data.units[key]));
            sections.into_iter().map(|section| section.title).collect()
        };
        let mortar = titles("french_mortar");
        assert_eq!(
            mortar[..2],
            ["Mortiers et canons", "Tir par-dessus les obstacles"]
        );
        assert!(!mortar.contains(&"Véhicules") && !mortar.contains(&"Le tour"));
        assert!(titles("us_engineers").contains(&"Sapeurs"));
        assert!(titles("us_commando").contains(&"Charges d'explosif"));
        assert!(titles("french_leader").contains(&"Chef"));
        assert!(!titles("us_stuart").contains(&"Jonction"));
    }
}
