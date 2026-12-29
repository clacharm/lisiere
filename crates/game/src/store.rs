//! The folder of the player: saved games, the game under way and the campaigns.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{env, fs, io};

use bevy::prelude::Resource;
use lisiere_rules::data::GameData;
use lisiere_rules::map::Map;
use lisiere_rules::save::{Save, Stage, Unusable};

/// The game under way, written after each order.
const CURRENT: &str = "en-cours.json";
/// Those that other games have replaced.
const PREVIOUS: &str = "precedentes";
/// How many of them are kept.
const REPLACED: usize = 3;
const CAMPAIGNS: &str = "campagnes.json";
const SAVES: &str = "parties";
/// The maps that the player has drawn.
const MAPS: &str = "cartes";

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
        let files = self.file(MAPS).and_then(fs::read_dir);
        let paths = files.into_iter().flatten().flatten().map(|file| file.path());
        let mut paths: Vec<PathBuf> = paths
            .filter(|path| path.extension().is_some_and(|end| end == "toml"))
            .collect();
        paths.sort_by(|one, other| other.cmp(one));
        let named = |path: PathBuf| {
            let name = self.read_map(data, &path).map(|map| map.name.fr);
            (path, name)
        };
        paths.into_iter().map(named).collect()
    }

    /// Reads a map of the player.
    pub fn read_map(&self, data: &GameData, path: &Path) -> Result<Map, String> {
        let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
        data.read_map(&text).map_err(|problems| problems.join("\n"))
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
        let numbered = (2..).map(|number| format!("{wanted} {number}"));
        let mut names = std::iter::once(wanted.to_owned()).chain(numbered);
        names.find(|name| !taken.contains(name)).unwrap_or_default()
    }

    /// How many battles of each campaign have been won.
    pub fn campaigns(&self) -> BTreeMap<String, usize> {
        let text = self.file(CAMPAIGNS).and_then(fs::read_to_string);
        text.ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Remembers a victory in a campaign.
    pub fn win(&self, stage: &Stage) -> io::Result<()> {
        let mut campaigns = self.campaigns();
        let won = campaigns.entry(stage.campaign.clone()).or_insert(0);
        if *won > stage.battle {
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
    fn victories_are_remembered() {
        let store = empty("campaign");
        let stage = |battle| Stage {
            campaign: "may".into(),
            battle,
        };
        for battle in [0, 1, 0] {
            store.win(&stage(battle)).expect("written");
        }
        assert_eq!(store.campaigns()["may"], 2, "an old battle takes nothing back");
        assert!(Store(None).win(&stage(0)).is_err());
    }
}
