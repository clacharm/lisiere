//! The rules, read from the file that the documentation shows: `docs/REGLES.md`.

use lisiere_rules::data::{Counted, Unit};

const FILE: &str = include_str!("../../../docs/REGLES.md");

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
    let team = !vehicle && !unit.heavy && !unit.precise && !unit.leader && unit.counted == Counted::Men;
    [
        ("lourde", unit.heavy),
        ("indirecte", unit.indirect),
        ("précise", unit.precise),
        ("discrète", unit.stealth.is_some()),
        ("chef", unit.leader),
        ("véhicule", vehicle),
        ("transport", unit.carries > 0 || !vehicle),
        ("barge", unit.boat && unit.carries > 0),
        ("navire", unit.boat && unit.carries == 0),
        ("hélicoptère", unit.flies),
        ("nocturne", unit.night_vision),
        ("antiaérienne", unit.flak.is_some()),
        ("sapeur", unit.engineer),
        ("charges", unit.charges > 0),
        ("équipe", team),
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
    let mut sections = read(FILE);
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
        let all = read(FILE);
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
