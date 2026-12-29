//! Maps: a grid of terrains, and the positions written `C4`.
//!
//! Columns are vertical and every second one (B, D, F…) sits half a hexagon lower.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, VecDeque};

use crate::building::Changes;
use crate::data::{Terrain, Text};
use crate::fire::clear_line;
use crate::hex::Hex;

/// Largest map whose lines of sight are all worked out in advance, in hexagons. On larger ones,
/// they would take too long to open the game.
const KNOWN: usize = 1500;

/// Longest side of a map, in hexagons.
const LARGEST: usize = 200;

/// What a hexagon costs to enter, and its cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ground {
    /// Movement points on foot. None: nobody can enter.
    pub foot: Option<u8>,
    /// Movement points for vehicles. None: they cannot enter.
    pub vehicles: Option<u8>,
    pub cover: u8,
}

impl Ground {
    pub(crate) fn of(terrain: &Terrain) -> Self {
        Self {
            foot: Some(terrain.movement).filter(|points| *points > 0),
            vehicles: terrain.vehicles(),
            cover: terrain.cover,
        }
    }

    /// Movement points for units that go together, with or without vehicles.
    pub(crate) fn cost(self, vehicles: bool) -> Option<u8> {
        if vehicles { self.vehicles } else { self.foot }
    }
}

/// The board of a battle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    /// Shown to the player.
    pub name: Text,
    /// Terrain keys, row by row. All the rows have the same length.
    rows: Vec<Vec<String>>,
    /// For each pair of hexagons, whether nothing stops the view. Empty when the map is too large.
    sight: Vec<bool>,
    /// What each hexagon costs and gives.
    ground: Vec<Ground>,
}

impl Map {
    /// Reads a grid: one line per row, one letter per hexagon.
    ///
    /// # Errors
    /// Every mistake found in the grid.
    pub fn parse(name: Text, grid: &str, symbols: &HashMap<char, String>) -> Result<Self, Vec<String>> {
        let lines: Vec<&str> = grid.trim().lines().map(str::trim).collect();
        let width = lines.first().map_or(0, |line| line.chars().count());
        if width == 0 {
            return Err(vec!["la grille est vide".into()]);
        }
        if width > LARGEST || lines.len() > LARGEST {
            return Err(vec![format!(
                "carte trop grande : au plus {LARGEST} hexagones de côté"
            )]);
        }
        let mut problems = Vec::new();
        let mut rows = Vec::new();
        for (row, line) in lines.into_iter().enumerate() {
            let length = line.chars().count();
            if length != width {
                problems.push(format!(
                    "ligne {} : {length} hexagones au lieu de {width}",
                    row + 1
                ));
                continue;
            }
            let mut terrains = Vec::new();
            for (column, symbol) in line.chars().enumerate() {
                match symbols.get(&symbol) {
                    Some(terrain) => terrains.push(terrain.clone()),
                    None => problems.push(format!(
                        "{}{} : aucun terrain n'a le symbole « {symbol} »",
                        column_name(column),
                        row + 1
                    )),
                }
            }
            rows.push(terrains);
        }
        if problems.is_empty() {
            Ok(Self {
                name,
                rows,
                sight: Vec::new(),
                ground: Vec::new(),
            })
        } else {
            Err(problems)
        }
    }

    /// A map made of terrain keys, row by row.
    pub(crate) fn from_rows(
        name: Text,
        rows: Vec<Vec<String>>,
        terrains: &BTreeMap<String, Terrain>,
    ) -> Self {
        let mut map = Self {
            name,
            rows,
            sight: Vec::new(),
            ground: Vec::new(),
        };
        map.survey(terrains);
        map
    }

    /// The same map with other terrains in some hexagons, only to draw it.
    pub(crate) fn altered(&self, changes: &Changes) -> Self {
        let mut rows = self.rows.clone();
        for (hex, key) in changes {
            let place = to_grid(*hex).and_then(|(column, row)| rows.get_mut(row)?.get_mut(column));
            if let Some(place) = place {
                place.clone_from(key);
            }
        }
        Self {
            name: self.name.clone(),
            rows,
            sight: Vec::new(),
            ground: Vec::new(),
        }
    }

    /// Columns and rows.
    #[must_use]
    pub fn size(&self) -> (usize, usize) {
        (self.rows.first().map_or(0, Vec::len), self.rows.len())
    }

    /// The text of a map file, that [`crate::data::GameData::load`] reads back.
    #[must_use]
    pub fn to_file(&self, terrains: &BTreeMap<String, Terrain>) -> String {
        let row = |keys: &Vec<String>| -> String {
            keys.iter()
                .map(|key| terrains[key].symbol)
                .chain(['\n'])
                .collect()
        };
        let grid: String = self.rows.iter().map(row).collect();
        // A debug string is escaped as TOML wants it.
        format!("name.fr = {:?}\ngrid = '''\n{grid}'''\n", self.name.fr)
    }

    /// Hexagons to cross from everywhere to the nearest goal, on foot or not, by a possible way.
    /// `None` when nothing bars the way: then the range says the same.
    /// `changes` replaces the ground of some hexagons.
    pub(crate) fn marches(
        &self,
        goals: &[Hex],
        vehicle: bool,
        changes: &[(Hex, Ground)],
    ) -> Option<Vec<u32>> {
        let mut grounds = Cow::Borrowed(&self.ground);
        for (hex, ground) in changes {
            if let Some(rank) = self.rank(*hex) {
                grounds.to_mut()[rank] = *ground;
            }
        }
        if grounds.iter().all(|ground| ground.cost(vehicle).is_some()) {
            return None;
        }
        let mut steps = vec![u32::MAX; self.ground.len()];
        let mut waiting: VecDeque<Hex> = VecDeque::new();
        for goal in goals {
            if let Some(rank) = self.rank(*goal) {
                steps[rank] = 0;
                waiting.push_back(*goal);
            }
        }
        while let Some(hex) = waiting.pop_front() {
            let next = self.rank(hex).map_or(0, |rank| steps[rank]) + 1;
            for hex in hex.neighbours() {
                if let Some(rank) = self.rank(hex)
                    && steps[rank] == u32::MAX
                    && grounds[rank].cost(vehicle).is_some()
                {
                    steps[rank] = next;
                    waiting.push_back(hex);
                }
            }
        }
        Some(steps)
    }

    /// Key of the terrain at `hex`, or `None` outside the map.
    #[must_use]
    pub fn terrain(&self, hex: Hex) -> Option<&str> {
        let (column, row) = to_grid(hex)?;
        self.rows.get(row)?.get(column).map(String::as_str)
    }

    /// What a hexagon costs and gives, or `None` outside the map.
    pub(crate) fn ground(&self, hex: Hex) -> Option<Ground> {
        self.ground.get(self.rank(hex)?).copied()
    }

    /// Stops vehicles on some terrains.
    #[cfg(test)]
    pub(crate) fn close_to_vehicles(&mut self, keys: &[&str]) {
        let closed: Vec<bool> = self.hexes().map(|(_, key)| keys.contains(&key)).collect();
        for (ground, closed) in self.ground.iter_mut().zip(closed) {
            if closed {
                ground.vehicles = None;
            }
        }
    }

    /// Works out the ground and every line of sight in advance: the computer asks for them all the
    /// time.
    pub(crate) fn survey(&mut self, terrains: &BTreeMap<String, Terrain>) {
        self.ground = self.hexes().map(|(_, key)| Ground::of(&terrains[key])).collect();
        let hexes: Vec<Hex> = self.hexes().map(|(hex, _)| hex).collect();
        if hexes.len() > KNOWN {
            return;
        }
        let blocking: Vec<bool> = self.hexes().map(|(_, key)| terrains[key].blocks_sight).collect();
        let clear = |hex| self.rank(hex).is_none_or(|rank| !blocking[rank]);
        let mut sight = Vec::with_capacity(hexes.len() * hexes.len());
        for from in &hexes {
            sight.extend(hexes.iter().map(|to| clear_line(*from, *to, clear)));
        }
        self.sight = sight;
    }

    /// Whether nothing stops the view between two hexagons, when it is known in advance.
    pub(crate) fn sight(&self, from: Hex, to: Hex) -> Option<bool> {
        let count = self.rows.len() * self.rows.first()?.len();
        self.sight.get(self.rank(from)? * count + self.rank(to)?).copied()
    }

    /// The place of a hexagon in the order of [`Map::hexes`].
    pub(crate) fn rank(&self, hex: Hex) -> Option<usize> {
        let (column, row) = to_grid(hex)?;
        let width = self.rows.first()?.len();
        (column < width && row < self.rows.len()).then_some(row * width + column)
    }

    /// Every hexagon with its terrain key, row by row.
    pub fn hexes(&self) -> impl Iterator<Item = (Hex, &str)> {
        self.rows.iter().enumerate().flat_map(|(row, terrains)| {
            terrains
                .iter()
                .enumerate()
                .filter_map(move |(column, terrain)| Some((from_grid(column, row)?, terrain.as_str())))
        })
    }
}

/// Reads a position such as `C4`: column C, row 4.
#[must_use]
pub fn parse_position(text: &str) -> Option<Hex> {
    let split = text.find(|letter: char| !letter.is_ascii_uppercase())?;
    let (letters, digits) = text.split_at(split);
    if letters.is_empty() || letters.len() > 2 || digits.starts_with(['0', '+']) {
        return None;
    }
    let column = letters
        .bytes()
        .fold(0, |sum, letter| sum * 26 + usize::from(letter - b'A') + 1)
        - 1;
    let row = usize::from(digits.parse::<u16>().ok()?) - 1;
    from_grid(column, row)
}

/// Writes a position such as `C4`, or `None` left of or above every map.
#[must_use]
pub fn position_name(hex: Hex) -> Option<String> {
    let (column, row) = to_grid(hex)?;
    Some(format!("{}{}", column_name(column), row + 1))
}

/// A, B… Z, then AA, AB…
fn column_name(column: usize) -> String {
    let letter = char::from(b'A' + u8::try_from(column % 26).unwrap_or(0));
    if column < 26 {
        letter.into()
    } else {
        column_name(column / 26 - 1) + &letter.to_string()
    }
}

pub(crate) fn from_grid(column: usize, row: usize) -> Option<Hex> {
    let q = i16::try_from(column).ok()?;
    Some(Hex::new(q, i16::try_from(row).ok()?.checked_sub(q / 2)?))
}

pub(crate) fn to_grid(hex: Hex) -> Option<(usize, usize)> {
    let column = usize::try_from(hex.q).ok()?;
    let row = usize::try_from(i32::from(hex.r) + i32::from(hex.q) / 2).ok()?;
    Some((column, row))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(grid: &str) -> Result<Map, Vec<String>> {
        let name = Text {
            fr: "Essai".into(),
            en: None,
        };
        let symbols = HashMap::from([('.', "open".into()), ('b', "wood".into())]);
        Map::parse(name, grid, &symbols)
    }

    #[test]
    fn positions_are_read_and_written() {
        for text in ["A1", "C4", "Z12", "AA1", "AZ3", "BA200"] {
            let hex = parse_position(text).expect(text);
            assert_eq!(position_name(hex).as_deref(), Some(text));
        }
        assert_eq!(parse_position("AA1").map(|hex| hex.q), Some(26));
        for text in [
            "", "C", "4", "c4", "C0", "C04", "C+4", "C-4", "C4 ", "AAA1", "C99999", "É4",
        ] {
            assert_eq!(parse_position(text), None, "{text}");
        }
        assert_eq!(position_name(Hex::new(-1, 0)), None);
    }

    #[test]
    fn every_second_column_sits_lower() {
        let neighbours = |text| {
            let mut names: Vec<_> = parse_position(text)
                .expect(text)
                .neighbours()
                .filter_map(position_name)
                .collect();
            names.sort();
            names
        };
        assert_eq!(neighbours("C4"), ["B3", "B4", "C3", "C5", "D3", "D4"]);
        assert_eq!(neighbours("B4"), ["A4", "A5", "B3", "B5", "C4", "C5"]);
    }

    #[test]
    fn a_grid_becomes_terrains() {
        let map = read("..b\nb..\n").expect("grid");
        assert_eq!(map.hexes().count(), 6);
        assert!(
            map.hexes()
                .all(|(hex, terrain)| map.terrain(hex) == Some(terrain))
        );
        assert_eq!(
            parse_position("C1").and_then(|hex| map.terrain(hex)),
            Some("wood")
        );
        assert_eq!(parse_position("D1").and_then(|hex| map.terrain(hex)), None);
        assert_eq!(parse_position("A3").and_then(|hex| map.terrain(hex)), None);
    }

    #[test]
    fn empty_or_huge_grids_are_refused() {
        assert!(read(" \n").expect_err("empty")[0].contains("vide"));
        assert!(read(&".".repeat(201)).expect_err("wide")[0].contains("trop grande"));
        assert!(read(&".\n".repeat(201)).expect_err("high")[0].contains("trop grande"));
    }
}
