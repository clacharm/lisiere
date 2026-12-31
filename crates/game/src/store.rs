//! The folder of the player: saved games, the game under way and the campaigns.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{env, fs, io};

use bevy::prelude::Resource;
use lisiere_rules::data::{GameData, Lang, Scenario};
use lisiere_rules::map::Map;
use lisiere_rules::save::{Save, Stage, Unusable};
use lisiere_rules::veterans::Roster;

use crate::lang::{self, Say};
use crate::texts;

/// The game under way, written after each order.
const CURRENT: &str = "en-cours.json";
/// Those that other games have replaced.
const PREVIOUS: &str = "precedentes";
/// How many of them are kept.
const REPLACED: usize = 3;
const CAMPAIGNS: &str = "campagnes.json";
const VETERANS: &str = "veterans.json";
const SAVES: &str = "parties";
/// The language chosen in the settings: `fr` or `en`.
const LANGUAGE: &str = "langue.txt";
/// The maps that the player has drawn.
const MAPS: &str = "cartes";
/// The scenarios that the player has made.
const SCENARIOS: &str = "scenarios";
/// Begins the keys of the maps and of the scenarios of the player, before the names of their files.
/// No file of the game can have such a key.
pub const OWN: &str = "joueur/";

/// Where the files of the player are. Without a folder, nothing is kept.
#[derive(Debug, Default, Resource)]
pub struct Store(pub Option<PathBuf>);

/// A file of the list.
#[derive(Debug, Clone)]
pub struct Kept {
    pub path: PathBuf,
    pub save: Result<Save, Unusable>,
    /// Seconds since it was written.
    pub age: u64,
    /// Replaced by another game, and not saved by the player.
    pub previous: bool,
}

/// The usual folder of the system for the files of a program.
pub fn usual() -> Option<PathBuf> {
    let variable = |name: &str| {
        env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let folder = if cfg!(target_os = "macos") {
        variable("HOME")?.join("Library/Application Support")
    } else if cfg!(windows) {
        variable("APPDATA")?
    } else {
        variable("XDG_DATA_HOME").or_else(|| Some(variable("HOME")?.join(".local/share")))?
    };
    Some(folder.join("lisiere"))
}

/// The key of a map or of a scenario of the player.
pub fn own_key(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    format!("{OWN}{name}")
}

/// The files of the player that end in `.toml`, the latest first.
fn written(folder: io::Result<PathBuf>) -> Vec<PathBuf> {
    let files = folder.and_then(fs::read_dir);
    let paths = files.into_iter().flatten().flatten().map(|file| file.path());
    let mut paths: Vec<PathBuf> = paths
        .filter(|path| path.extension().is_some_and(|end| end == "toml"))
        .collect();
    paths.sort_by(|one, other| other.cmp(one));
    paths
}

/// A name that is not taken yet: with a number if need be.
fn unused(taken: &[String], wanted: &str) -> String {
    let numbered = (2..).map(|number| format!("{wanted} {number}"));
    let mut names = std::iter::once(wanted.to_owned()).chain(numbered);
    names.find(|name| !taken.contains(name)).unwrap_or_default()
}

/// Writes beside, then renames: a crash never leaves half a file.
fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("tmp");
    fs::write(&draft, text)?;
    fs::rename(draft, path)
}

/// A new file, named after the time.
fn free(folder: &Path, end: &str) -> PathBuf {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let mut number = now.map_or(0, |now| now.as_millis());
    loop {
        let path = folder.join(format!("{number}.{end}"));
        if !path.exists() {
            return path;
        }
        number += 1;
    }
}

fn kept(path: PathBuf, previous: bool) -> Option<Kept> {
    let written = fs::metadata(&path).and_then(|file| file.modified()).ok()?;
    let age = SystemTime::now()
        .duration_since(written)
        .map_or(0, |age| age.as_secs());
    let text = fs::read_to_string(&path).unwrap_or_default();
    Some(Kept {
        path,
        save: Save::read(&text),
        age,
        previous,
    })
}

impl Store {
    fn file(&self, name: &str) -> io::Result<PathBuf> {
        let folder = self.0.as_ref().ok_or(io::ErrorKind::NotFound)?;
        Ok(folder.join(name))
    }

    /// The language that the player chose last time.
    pub fn language(&self) -> Option<Lang> {
        let text = fs::read_to_string(self.file(LANGUAGE).ok()?).ok()?;
        Lang::ALL.into_iter().find(|lang| lang.code() == text.trim())
    }

    /// Keeps the language for the next time.
    pub fn keep_language(&self, lang: Lang) -> io::Result<()> {
        write(&self.file(LANGUAGE)?, lang.code())
    }

    /// Keeps the game under way.
    pub fn follow(&self, save: &Save) -> io::Result<()> {
        write(&self.file(CURRENT)?, &save.write())
    }

    /// The game under way.
    pub fn current(&self) -> Option<Kept> {
        kept(self.file(CURRENT).ok()?, false)
    }

    /// Puts the game under way aside: another one begins.
    pub fn set_aside(&self) -> io::Result<()> {
        let current = self.file(CURRENT)?;
        if !current.exists() {
            return Ok(());
        }
        let folder = self.file(PREVIOUS)?;
        fs::create_dir_all(&folder)?;
        fs::rename(current, free(&folder, "json"))?;
        let mut replaced = self.within(PREVIOUS);
        replaced.sort_by(|one, other| other.path.cmp(&one.path));
        for old in replaced.iter().skip(REPLACED) {
            fs::remove_file(&old.path)?;
        }
        Ok(())
    }

    /// Forgets the game under way, once it is over.
    pub fn finish(&self) -> io::Result<()> {
        let current = self.file(CURRENT)?;
        if current.exists() {
            fs::remove_file(current)?;
        }
        Ok(())
    }

    /// Adds a saved game to the list.
    pub fn add(&self, save: &Save) -> io::Result<()> {
        write(&free(&self.file(SAVES)?, "json"), &save.write())
    }

    /// Deletes a game of the list, and nothing else.
    pub fn delete(&self, path: &Path) -> io::Result<()> {
        if self.list().iter().any(|kept| kept.path == path) {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    /// The saved games, the latest first.
    pub fn list(&self) -> Vec<Kept> {
        let mut list = self.within(SAVES);
        list.extend(self.within(PREVIOUS));
        list.sort_by_key(|kept| kept.age);
        list
    }

    fn within(&self, folder: &str) -> Vec<Kept> {
        let files = self.file(folder).and_then(fs::read_dir);
        let paths = files.into_iter().flatten().flatten().map(|file| file.path());
        let saves = paths.filter(|path| path.extension().is_some_and(|end| end == "json"));
        saves.filter_map(|path| kept(path, folder == PREVIOUS)).collect()
    }

    /// Writes a map in its file, or in a new one, and tells which.
    pub fn keep_map(&self, file: Option<&Path>, text: &str) -> io::Result<PathBuf> {
        let path = match file {
            Some(path) => path.to_owned(),
            None => free(&self.file(MAPS)?, "toml"),
        };
        write(&path, text)?;
        Ok(path)
    }

    /// The maps of the player with their names, or why they cannot be read, the latest first.
    pub fn maps(&self, data: &GameData) -> Vec<(PathBuf, Result<String, String>)> {
        let named = |path: PathBuf| {
            let name = self.read_map(data, &path).map(|map| map.name.say().to_owned());
            (path, name)
        };
        written(self.file(MAPS)).into_iter().map(named).collect()
    }

    /// Reads a map of the player.
    pub fn read_map(&self, data: &GameData, path: &Path) -> Result<Map, String> {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        data.read_map(&text).map_err(|problems| lang::lines(&problems))
    }

    /// Deletes a map of the player, and nothing else.
    pub fn delete_map(&self, path: &Path) -> io::Result<()> {
        if path.parent() == Some(&self.file(MAPS)?) {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    /// A name that no map of the player has yet: with a number if need be.
    pub fn new_map_name(&self, data: &GameData, wanted: &str) -> String {
        let taken: Vec<String> = self
            .maps(data)
            .into_iter()
            .filter_map(|(_, name)| name.ok())
            .collect();
        unused(&taken, wanted)
    }

    /// The file of a map or of a scenario of the player. The key may come from a file that somebody
    /// else has written: it never leads out of the folder.
    fn own(&self, folder: &str, key: &str) -> Option<PathBuf> {
        let name = key.strip_prefix(OWN)?;
        let simple = |letter: char| letter.is_alphanumeric() || "-_".contains(letter);
        let sound = !name.is_empty() && name.chars().all(simple);
        let folder = self.file(folder).ok().filter(|_| sound)?;
        Some(folder.join(format!("{name}.toml")))
    }

    /// The file of a map of the player.
    pub fn map_file(&self, key: &str) -> Option<PathBuf> {
        self.own(MAPS, key)
    }

    /// Puts a map of the player among those of the game. Those of the game are already there.
    pub fn bring_map(&self, data: &mut GameData, key: &str) -> Result<(), String> {
        if let Some(path) = self.own(MAPS, key) {
            let map = self.read_map(data, &path)?;
            data.maps.insert(key.into(), map);
        }
        if data.maps.contains_key(key) {
            Ok(())
        } else {
            Err(texts::NO_MAP.say().into())
        }
    }

    /// Puts a scenario of the player among those of the game, with its map, if it can be played.
    /// Those of the game are already there.
    pub fn bring(&self, data: &mut GameData, key: &str) -> Result<(), String> {
        if !key.starts_with(OWN) {
            return Ok(());
        }
        let scenario = self.read_scenario(key)?;
        let before = data.maps.get(&scenario.map).cloned();
        self.bring_map(data, &scenario.map)?;
        let problems = data.scenario_problems(&scenario);
        if problems.is_empty() {
            data.scenarios.insert(key.into(), scenario);
            return Ok(());
        }
        // A battle may be under way on the old one.
        if let Some(map) = before {
            data.maps.insert(scenario.map, map);
        }
        Err(lang::lines(&problems))
    }

    /// Writes a scenario in its file, or in a new one, and tells its key.
    pub fn keep_scenario(&self, key: Option<&str>, text: &str) -> io::Result<String> {
        let path = match key {
            Some(key) => self.own(SCENARIOS, key).ok_or(io::ErrorKind::NotFound)?,
            None => free(&self.file(SCENARIOS)?, "toml"),
        };
        write(&path, text)?;
        Ok(own_key(&path))
    }

    /// Reads a scenario of the player, sound or not.
    pub fn read_scenario(&self, key: &str) -> Result<Scenario, String> {
        let path = self.own(SCENARIOS, key).ok_or(texts::NO_SCENARIO.say())?;
        let text = fs::read_to_string(path).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => texts::NO_SCENARIO.say().into(),
            _ => error.to_string(),
        })?;
        GameData::read_scenario(&text)
    }

    /// The keys of the scenarios of the player, with what they hold or why they cannot be read, the
    /// latest first.
    pub fn scenarios(&self) -> Vec<(String, Result<Scenario, String>)> {
        let keys = written(self.file(SCENARIOS)).into_iter();
        keys.map(|path| own_key(&path))
            .map(|key| {
                let scenario = self.read_scenario(&key);
                (key, scenario)
            })
            .collect()
    }

    /// Deletes a scenario of the player, and nothing else.
    pub fn delete_scenario(&self, key: &str) -> io::Result<()> {
        self.own(SCENARIOS, key).map_or(Ok(()), fs::remove_file)
    }

    /// The name of a scenario of the player that needs this map.
    pub fn user_of(&self, map: &Path) -> Option<String> {
        let key = own_key(map);
        let mut scenarios = self
            .scenarios()
            .into_iter()
            .filter_map(|(_, scenario)| scenario.ok());
        scenarios
            .find(|scenario| scenario.map == key)
            .map(|scenario| scenario.name.say().to_owned())
    }

    /// A name that no scenario has yet, of the player or of the game: with a number if need be.
    pub fn new_scenario_name(&self, data: &GameData, wanted: &str) -> String {
        let scenarios = self.scenarios().into_iter();
        // Those of the player come from their files: the ones in memory may be old.
        let of_the_game = data.scenarios.iter().filter(|(key, _)| !key.starts_with(OWN));
        let taken: Vec<String> = scenarios
            .filter_map(|(_, scenario)| Some(scenario.ok()?.name.say().to_owned()))
            .chain(of_the_game.map(|(_, scenario)| scenario.name.say().to_owned()))
            .collect();
        unused(&taken, wanted)
    }

    /// How many battles of each campaign have been won.
    pub fn campaigns(&self) -> BTreeMap<String, usize> {
        let text = self.file(CAMPAIGNS).and_then(fs::read_to_string);
        text.ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// The veterans after each battle won, for each campaign.
    pub fn veterans(&self) -> BTreeMap<String, BTreeMap<usize, Roster>> {
        let text = self.file(VETERANS).and_then(fs::read_to_string);
        text.ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Remembers a victory in a campaign, whatever the order, and those who came through it.
    pub fn win(&self, stage: &Stage, roster: Roster) -> io::Result<()> {
        let mut veterans = self.veterans();
        let own = veterans.entry(stage.campaign.clone()).or_default();
        own.insert(stage.battle, roster);
        let text = serde_json::to_string(&veterans).map_err(io::Error::other)?;
        write(&self.file(VETERANS)?, &text)?;
        let mut campaigns = self.campaigns();
        let won = campaigns.entry(stage.campaign.clone()).or_insert(0);
        // Only the battles won from the first one, without a gap: the others are known by their veterans.
        if *won != stage.battle {
            return Ok(());
        }
        *won = stage.battle + 1;
        let text = serde_json::to_string(&campaigns).map_err(io::Error::other)?;
        write(&self.file(CAMPAIGNS)?, &text)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use lisiere_rules::battle::Battle;
    use lisiere_rules::data::GameData;

    /// An empty folder for one test.
    pub fn empty(name: &str) -> Store {
        let folder = env::temp_dir().join(format!("lisiere-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        Store(Some(folder))
    }

    fn save() -> Save {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let battle = Battle::new(&data, &data.scenarios["farm"], 1);
        Save::new(&battle, "farm", 1, 0, "normal", None)
    }

    #[test]
    fn games_are_kept_listed_and_deleted() {
        let store = empty("list");
        assert!(store.list().is_empty() && store.current().is_none());
        store.follow(&save()).expect("written");
        assert_eq!(store.current().expect("kept").save, Ok(save()));
        store.set_aside().expect("renamed");
        store.set_aside().expect("nothing left to rename");
        assert!(store.current().is_none());
        store.add(&save()).expect("written");
        store.add(&save()).expect("written beside the first");
        let list = store.list();
        assert_eq!(list.len(), 3);
        assert_eq!(list.iter().filter(|kept| kept.previous).count(), 1);
        store.delete(&list[0].path).expect("deleted");
        store
            .delete(Path::new("/etc/hosts"))
            .expect("not of the list: ignored");
        assert_eq!(store.list().len(), 2);
        assert!(Path::new("/etc/hosts").exists() || cfg!(windows));
    }

    #[test]
    fn the_last_replaced_games_are_kept() {
        let store = empty("replaced");
        for _ in 0..5 {
            store.follow(&save()).expect("written");
            store.set_aside().expect("put aside");
        }
        store.add(&save()).expect("written");
        assert_eq!(store.list().len(), REPLACED + 1, "the player's own saves stay");
    }

    #[test]
    fn a_scenario_of_the_player_comes_with_its_map() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/data");
        let mut data = GameData::load(&folder).expect("data folder");
        let store = empty("own");
        let text = data.maps["farm"].to_file(&data.terrains);
        let map = store.keep_map(None, &text).expect("written");
        let mut scenario = data.scenarios["farm"].clone();
        scenario.map = own_key(&map);
        assert_eq!(store.user_of(&map), None);
        let file = scenario.to_file().expect("a file");
        let key = store.keep_scenario(None, &file).expect("written");
        assert_eq!(store.keep_scenario(Some(&key), &file).expect("again"), key);
        assert_eq!(store.scenarios().len(), 1);
        store.bring(&mut data, &key).expect("sound");
        assert_eq!(data.scenarios[&key], scenario);
        assert_eq!(data.maps[&scenario.map], data.maps["farm"]);
        assert_eq!(store.user_of(&map), Some(scenario.name.say().to_owned()));
        assert_eq!(
            store.new_scenario_name(&data, scenario.name.say()),
            scenario.name.say().to_owned() + " 2"
        );
        // One that is not finished stays out.
        scenario.objectives.clear();
        let file = scenario.to_file().expect("a file");
        let other = store.keep_scenario(None, &file).expect("written");
        assert!(store.bring(&mut data, &other).is_err() && !data.scenarios.contains_key(&other));
        store.delete_scenario(&key).expect("deleted");
        assert!(store.bring(&mut data, &key).is_err());
    }

    #[test]
    fn a_key_never_leads_out_of_the_folder() {
        let store = empty("keys");
        for key in [
            "farm",
            "joueur/",
            "joueur/../cartes/1",
            "joueur//etc/hosts",
            "joueur/a.b",
        ] {
            assert_eq!(store.own(SCENARIOS, key), None, "{key}");
        }
        assert!(store.own(SCENARIOS, "joueur/12").is_some());
    }

    #[test]
    fn victories_are_remembered() {
        let store = empty("campaign");
        let stage = |battle| Stage {
            campaign: "may".into(),
            battle,
            veterans: Roster::new(),
        };
        for battle in [0, 1, 0, 4] {
            store
                .win(&stage(battle), Roster::from([("men".into(), vec![1])]))
                .expect("written");
        }
        assert_eq!(
            store.campaigns()["may"],
            2,
            "neither an old battle nor a far one counts"
        );
        assert!(store.veterans()["may"].contains_key(&4));
        assert_eq!(store.veterans()["may"][&0]["men"], [1]);
        assert!(Store(None).win(&stage(0), Roster::new()).is_err());
    }
}
