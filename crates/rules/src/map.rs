//! Maps: a grid of terrains, and the positions written `C4`.
//!
//! Columns are vertical and every second one (B, D, F…) sits half a hexagon lower.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::OnceLock;

use crate::building::Changes;
use crate::data::{Closed, Lang, Terrain, Text, World, said};
use crate::fire::clear_line;
use crate::hex::Hex;

/// Largest map whose lines of sight are all worked out once and kept, in hexagons. On larger ones,
/// they would take too long to open the game.
const KNOWN: usize = 1500;

/// The highest level of a hexagon. Each one is about ten metres.
pub const HIGHEST: u8 = 3;

/// What climbing one level costs on foot and in a vehicle, in movement points.
const CLIMB: [u8; 2] = [1, 2];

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
    /// Whether boats can run aground there.
    pub landing: bool,
    /// Whom it stops, when it is not water.
    pub closed: Option<Closed>,
}

impl Ground {
    pub(crate) fn of(terrain: &Terrain) -> Self {
        Self {
            foot: Some(terrain.movement).filter(|points| *points > 0),
            vehicles: terrain.vehicles(),
            cover: terrain.cover,
            landing: terrain.landing,
            closed: terrain.closed,
        }
    }

    /// Whether it is deep water.
    pub(crate) fn is_deep(&self) -> bool {
        self.foot.is_none() && self.closed.is_none()
    }

    /// Movement points for units that go together, with or without vehicles.
    pub(crate) fn cost(self, vehicles: bool) -> Option<u8> {
        if vehicles { self.vehicles } else { self.foot }
    }
}

/// Every line of sight of a map, worked out the first time one is asked for: most maps of the game
/// are read without being played.
#[derive(Debug, Clone, Default)]
struct Sight {
    /// How high the view is stopped over each hexagon. Empty when the map is too large, or drawn on.
    tops: Vec<u8>,
    /// For each pair of hexagons, whether nothing stops the view.
    lines: OnceLock<Vec<bool>>,
}

/// Two maps are the same whether or not someone has already looked across them.
impl PartialEq for Sight {
    fn eq(&self, other: &Self) -> bool {
        self.tops == other.tops
    }
}

impl Eq for Sight {}

/// The board of a battle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    /// Shown to the player.
    pub name: Text,
    /// A dry country: only its look changes.
    pub arid: bool,
    /// Another world than the Earth: only its look changes.
    pub world: Option<World>,
    /// Terrain keys, row by row. All the rows have the same length.
    rows: Vec<Vec<String>>,
    /// How high each hexagon is, in the order of [`Map::hexes`].
    levels: Vec<u8>,
    sight: Sight,
    /// What each hexagon costs and gives.
    ground: Vec<Ground>,
}

impl Map {
    /// Reads a grid: one line per row, one letter per hexagon.
    ///
    /// # Errors
    /// Every mistake found in the grid.
    pub fn parse(name: Text, grid: &str, symbols: &HashMap<char, String>) -> Result<Self, Vec<Text>> {
        let lines: Vec<&str> = grid.trim().lines().map(str::trim).collect();
        let width = lines.first().map_or(0, |line| line.chars().count());
        if width == 0 {
            return Err(vec![said!("la grille est vide", "the grid is empty")]);
        }
        if width > LARGEST || lines.len() > LARGEST {
            return Err(vec![said!(
                "carte trop grande : au plus {LARGEST} hexagones de côté",
                "map too large: at most {LARGEST} hexes a side"
            )]);
        }
        let mut problems = Vec::new();
        let mut rows = Vec::new();
        for (row, line) in lines.into_iter().enumerate() {
            let length = line.chars().count();
            if length != width {
                problems.push(said!(
                    "ligne {} : {length} hexagones au lieu de {width}",
                    "row {}: {length} hexes instead of {width}",
                    row + 1
                ));
                continue;
            }
            let mut terrains = Vec::new();
            for (column, symbol) in line.chars().enumerate() {
                match symbols.get(&symbol) {
                    Some(terrain) => terrains.push(terrain.clone()),
                    None => problems.push(said!(
                        "{}{} : aucun terrain n'a le symbole « {symbol} »",
                        "{}{}: no terrain has the symbol '{symbol}'",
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
                arid: false,
                world: None,
                levels: vec![0; width * rows.len()],
                rows,
                sight: Sight::default(),
                ground: Vec::new(),
            })
        } else {
            Err(problems)
        }
    }

    /// Reads the heights: one line per row, one digit per hexagon.
    ///
    /// # Errors
    /// Every mistake found in the grid.
    pub(crate) fn raise(&mut self, grid: &str) -> Result<(), Vec<Text>> {
        let (width, height) = self.size();
        let lines: Vec<&str> = grid.trim().lines().map(str::trim).collect();
        if lines.len() != height {
            return Err(vec![said!(
                "hauteurs : {} lignes au lieu de {height}",
                "heights: {} rows instead of {height}",
                lines.len()
            )]);
        }
        let mut problems = Vec::new();
        let mut levels = Vec::new();
        for (row, line) in lines.into_iter().enumerate() {
            let length = line.chars().count();
            if length != width {
                problems.push(said!(
                    "hauteurs, ligne {} : {length} hexagones au lieu de {width}",
                    "heights, row {}: {length} hexes instead of {width}",
                    row + 1
                ));
                continue;
            }
            for (column, digit) in line.chars().enumerate() {
                let level = digit.to_digit(10).and_then(|level| u8::try_from(level).ok());
                match level.filter(|level| *level <= HIGHEST) {
                    Some(level) => levels.push(level),
                    None => problems.push(said!(
                        "hauteurs, {}{} : « {digit} » au lieu d'un chiffre de 0 à {HIGHEST}",
                        "heights, {}{}: '{digit}' instead of a digit from 0 to {HIGHEST}",
                        column_name(column),
                        row + 1
                    )),
                }
            }
        }
        if problems.is_empty() {
            self.levels = levels;
            Ok(())
        } else {
            Err(problems)
        }
    }

    /// A map made of terrain keys, row by row, and of the height of each hexagon.
    pub(crate) fn from_rows(
        name: Text,
        rows: Vec<Vec<String>>,
        levels: Vec<u8>,
        terrains: &BTreeMap<String, Terrain>,
    ) -> Self {
        let mut map = Self {
            arid: false,
            world: None,
            name,
            rows,
            levels,
            sight: Sight::default(),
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
            arid: self.arid,
            world: self.world,
            name: self.name.clone(),
            rows,
            levels: self.levels.clone(),
            sight: Sight::default(),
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
        let arid = if self.arid { "arid = true\n" } else { "" };
        let mut name = format!("name.fr = {:?}\n", self.name.french());
        if self.name.has_english() {
            name.push_str(&format!("name.en = {:?}\n", self.name.get(Lang::En)));
        }
        let world = self
            .world
            .map_or_else(String::new, |world| format!("world = {:?}\n", world.key()));
        let mut file = format!("{name}{arid}{world}grid = '''\n{grid}'''\n");
        if self.is_hilly() {
            let row = |levels: &[u8]| -> String {
                let digits = levels.iter().map(|level| char::from(b'0' + level));
                digits.chain(['\n']).collect()
            };
            let heights: String = self.levels.chunks(self.size().0).map(row).collect();
            file += &format!("heights = '''\n{heights}'''\n");
        }
        file
    }

    /// Whether some hexagons are higher than others.
    #[must_use]
    pub fn is_hilly(&self) -> bool {
        self.levels.iter().any(|level| *level > 0)
    }

    /// How high a hexagon is, from 0 to [`HIGHEST`]. 0 outside the map.
    #[must_use]
    pub fn level(&self, hex: Hex) -> u8 {
        let level = self.rank(hex).and_then(|rank| self.levels.get(rank));
        level.copied().unwrap_or(0)
    }

    /// Puts another terrain in a hexagon. Whether it has changed anything.
    ///
    /// Lines of sight are no longer known in advance afterwards: only for drawing maps.
    pub fn set_terrain(&mut self, hex: Hex, key: &str, terrains: &BTreeMap<String, Terrain>) -> bool {
        let (Some(rank), Some(terrain)) = (self.rank(hex), terrains.get(key)) else {
            return false;
        };
        let width = self.size().0;
        let place = &mut self.rows[rank / width][rank % width];
        if place == key {
            return false;
        }
        key.clone_into(place);
        if let Some(ground) = self.ground.get_mut(rank) {
            *ground = Ground::of(terrain);
        }
        self.sight = Sight::default();
        true
    }

    /// Gives another height to a hexagon. Whether it has changed anything.
    ///
    /// Lines of sight are no longer known in advance afterwards: only for drawing maps.
    pub fn set_level(&mut self, hex: Hex, level: u8) -> bool {
        let Some(rank) = self.rank(hex).filter(|rank| self.levels[*rank] != level) else {
            return false;
        };
        self.levels[rank] = level.min(HIGHEST);
        self.sight = Sight::default();
        true
    }

    /// Movement points added by the slope from a hexagon to the next one. None: too steep, only
    /// for vehicles, up or down.
    pub(crate) fn climb(&self, from: Hex, to: Hex, vehicle: bool) -> Option<u8> {
        let (from, to) = (self.level(from), self.level(to));
        if vehicle && from.abs_diff(to) > 1 {
            return None;
        }
        Some(CLIMB[usize::from(vehicle)] * to.saturating_sub(from))
    }

    /// Whether a slope is too steep for vehicles somewhere.
    fn is_steep(&self) -> bool {
        self.is_hilly()
            && self.hexes().any(|(hex, _)| {
                let mut near = hex.neighbours().filter(|other| self.rank(*other).is_some());
                near.any(|other| self.climb(hex, other, true).is_none())
            })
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
        if grounds.iter().all(|ground| ground.cost(vehicle).is_some()) && !(vehicle && self.is_steep()) {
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
            let from = hex;
            for hex in hex.neighbours() {
                if let Some(rank) = self.rank(hex)
                    && steps[rank] == u32::MAX
                    && grounds[rank].cost(vehicle).is_some()
                    && self.climb(hex, from, vehicle).is_some()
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

    /// Works out the ground, and gets the lines of sight ready.
    pub(crate) fn survey(&mut self, terrains: &BTreeMap<String, Terrain>) {
        self.ground = self.hexes().map(|(_, key)| Ground::of(&terrains[key])).collect();
        self.sight = Sight::default();
        if self.ground.len() <= KNOWN {
            self.sight.tops = self.hexes().map(|(hex, _)| self.top(hex, terrains)).collect();
        }
    }

    /// Every line of sight: the computer asks for them all the time.
    fn lines(&self) -> Vec<bool> {
        let hexes: Vec<Hex> = self.hexes().map(|(hex, _)| hex).collect();
        let levels: Vec<u8> = hexes.iter().map(|hex| self.level(*hex)).collect();
        let top = |hex| self.rank(hex).map_or(0, |rank| self.sight.tops[rank]);
        let ground = |hex| self.rank(hex).map_or(0, |rank| levels[rank]);
        let count = hexes.len();
        let mut sight = vec![true; count * count];
        // Who sees is seen: each line is followed once.
        for from in 0..count {
            for to in from + 1..count {
                let clear = clear_line((hexes[from], levels[from]), (hexes[to], levels[to]), ground, top);
                sight[from * count + to] = clear;
                sight[to * count + from] = clear;
            }
        }
        sight
    }

    /// How high the view is stopped over a hexagon: woods, houses and rocks are one level high.
    pub(crate) fn top(&self, hex: Hex, terrains: &BTreeMap<String, Terrain>) -> u8 {
        let screen = self.terrain(hex).is_some_and(|key| terrains[key].blocks_sight);
        self.level(hex) + u8::from(screen)
    }

    /// Whether nothing stops the view between two hexagons, unless the map is too large to know.
    pub(crate) fn sight(&self, from: Hex, to: Hex) -> Option<bool> {
        let count = self.sight.tops.len();
        if count == 0 {
            return None;
        }
        let lines = self.sight.lines.get_or_init(|| self.lines());
        lines.get(self.rank(from)? * count + self.rank(to)?).copied()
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

#[must_use]
pub fn to_grid(hex: Hex) -> Option<(usize, usize)> {
    let column = usize::try_from(hex.q).ok()?;
    let row = usize::try_from(i32::from(hex.r) + i32::from(hex.q) / 2).ok()?;
    Some((column, row))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(grid: &str) -> Result<Map, Vec<Text>> {
        let name = Text::new("Essai");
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
    fn heights_are_read_and_mistakes_explained() {
        let mut map = read("..b\nb..\n").expect("grid");
        assert!(!map.is_hilly());
        map.raise("012\n300\n").expect("heights");
        assert!(map.is_hilly());
        let level = |text| map.level(parse_position(text).expect(text));
        assert_eq!(["A1", "B1", "C1", "A2", "B9"].map(level), [0, 1, 2, 3, 0]);
        for (grid, message) in [
            ("012", "1 lignes au lieu de 2"),
            ("012\n01", "ligne 2 : 2 hexagones"),
            ("012\n0.4", "B2 : « . »"),
            ("012\n004", "C2 : « 4 »"),
        ] {
            let problems = map.raise(grid).expect_err(grid);
            assert!(problems[0].french().contains(message), "{problems:?}");
        }
    }

    #[test]
    fn climbing_costs_and_cliffs_stop_vehicles() {
        let mut map = read("...\n...\n").expect("grid");
        map.raise("012\n020\n").expect("heights");
        let climb = |from, to, vehicle| {
            let [from, to] = [from, to].map(|text| parse_position(text).expect(text));
            map.climb(from, to, vehicle)
        };
        assert_eq!(
            (climb("A1", "B1", false), climb("A1", "B1", true)),
            (Some(1), Some(2))
        );
        assert_eq!(
            (climb("B1", "A1", false), climb("B1", "A1", true)),
            (Some(0), Some(0))
        );
        assert_eq!(
            (climb("A2", "B2", false), climb("A2", "B2", true)),
            (Some(2), None)
        );
        assert_eq!(
            (climb("B2", "A2", false), climb("B2", "A2", true)),
            (Some(0), None)
        );
        assert!(map.is_steep());
    }

    #[test]
    fn empty_or_huge_grids_are_refused() {
        assert!(read(" \n").expect_err("empty")[0].french().contains("vide"));
        assert!(
            read(&".".repeat(201)).expect_err("wide")[0]
                .french()
                .contains("trop grande")
        );
        assert!(
            read(&".\n".repeat(201)).expect_err("high")[0]
                .french()
                .contains("trop grande")
        );
    }
}
