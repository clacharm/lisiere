//! Makes maps: whole ones, or a part of an existing one whose roads, rivers and woods go on.
//!
//! The same recipe with the same seed always gives the same map.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashSet, VecDeque};
use std::fmt;
use std::str::FromStr;

use crate::data::{Drawing, Terrain, Text};
use crate::fire::Dice;
use crate::hex::Hex;
use crate::map::{HIGHEST, Map, from_grid, to_grid};

/// Sizes that make sense, in hexagons.
pub const SIZES: std::ops::RangeInclusive<usize> = 8..=200;
/// River hexagons for each ford.
const FORD_EVERY: usize = 16;
/// What all the shares together can take, in percent: roads need room.
pub const LARGEST_SHARE: u32 = 94;
/// From this share of houses, they form a town with its streets.
const TOWN: u8 = 15;
/// Hexagons from one street to the next.
const BLOCK: i32 = 3;
/// Houses gathered around the same centre.
const HAMLET: usize = 9;

/// A kind of landscape, with its usual shares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// Fields, some woods and a village.
    #[default]
    Plain,
    /// Mostly trees.
    Forest,
    /// A river crosses the map.
    River,
    /// The sea along one side.
    Coast,
    /// Rocks and few roads.
    Mountain,
    /// Sand.
    Desert,
    /// Streets and houses.
    Town,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 7] = [
        Self::Plain,
        Self::Forest,
        Self::River,
        Self::Coast,
        Self::Mountain,
        Self::Desert,
        Self::Town,
    ];
}

impl fmt::Display for Kind {
    fn fmt(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
        text.write_str(match self {
            Self::Plain => "plaine",
            Self::Forest => "foret",
            Self::River => "riviere",
            Self::Coast => "cote",
            Self::Mountain => "montagne",
            Self::Desert => "desert",
            Self::Town => "ville",
        })
    }
}

impl FromStr for Kind {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let kind = Self::ALL.into_iter().find(|kind| kind.to_string() == text);
        kind.ok_or_else(|| {
            format!(
                "types possibles : {}",
                Self::ALL.map(|kind| kind.to_string()).join(", ")
            )
        })
    }
}

/// What to put on a map. Shares are in percent of the hexagons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    /// Columns.
    pub width: usize,
    /// Rows.
    pub height: usize,
    /// Another seed gives another map.
    pub seed: u64,
    /// Share of woods.
    pub woods: u8,
    /// Share of fields.
    pub fields: u8,
    /// Share of houses.
    pub houses: u8,
    /// Share of rocks.
    pub rocks: u8,
    /// Share of sand.
    pub sand: u8,
    /// Share of sea, along one side.
    pub sea: u8,
    /// Share of hills, whatever covers them.
    pub hills: u8,
    /// Whether a river crosses the map.
    pub river: bool,
    /// Roads from one side to the other.
    pub roads: u8,
}

/// Why a map cannot be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Trouble {
    /// Too small or too large.
    #[error("taille {0} × {1} : de {min} à {max} hexagones de côté", min = SIZES.start(), max = SIZES.end())]
    Size(usize, usize),
    /// The shares add up to more than the whole map.
    #[error(
        "les parts font {0} % de la carte : {LARGEST_SHARE} % au plus, il faut de la place pour les routes"
    )]
    TooMuch(u32),
    /// The data files have no terrain for something.
    #[error("terrains.toml : aucun terrain avec drawing = « {0} »")]
    Missing(&'static str),
    /// Nothing to draw again.
    #[error("aucun hexagone à refaire")]
    Nothing,
}

impl Recipe {
    /// The usual recipe of a kind of landscape.
    #[must_use]
    pub const fn new(kind: Kind, width: usize, height: usize, seed: u64) -> Self {
        // Woods, fields, houses, rocks, sand, sea; hills; river; roads.
        let ([woods, fields, houses, rocks, sand, sea], hills, river, roads) = match kind {
            Kind::Plain => ([14, 22, 3, 0, 0, 0], 20, false, 2),
            Kind::Forest => ([52, 6, 1, 2, 0, 0], 30, false, 1),
            Kind::River => ([18, 16, 3, 0, 0, 0], 25, true, 2),
            Kind::Coast => ([12, 10, 3, 3, 6, 24], 20, false, 2),
            Kind::Mountain => ([22, 4, 1, 28, 0, 0], 70, true, 1),
            Kind::Desert => ([0, 0, 2, 7, 84, 0], 25, false, 1),
            Kind::Town => ([5, 6, 27, 0, 0, 0], 10, false, 3),
        };
        Self {
            width,
            height,
            seed,
            woods,
            fields,
            houses,
            rocks,
            sand,
            sea,
            hills,
            river,
            roads,
        }
    }

    fn check(&self) -> Result<(), Trouble> {
        if !SIZES.contains(&self.width) || !SIZES.contains(&self.height) {
            return Err(Trouble::Size(self.width, self.height));
        }
        let shares = [
            self.woods,
            self.fields,
            self.houses,
            self.rocks,
            self.sand,
            self.sea,
        ];
        let total = shares.into_iter().map(u32::from).sum();
        if total > LARGEST_SHARE {
            return Err(Trouble::TooMuch(total));
        }
        Ok(())
    }
}

/// Makes a whole map.
///
/// # Errors
/// Why this recipe is impossible with these terrains.
pub fn generate(name: Text, recipe: &Recipe, terrains: &BTreeMap<String, Terrain>) -> Result<Map, Trouble> {
    recipe.check()?;
    let count = recipe.width * recipe.height;
    let canvas = Canvas {
        width: recipe.width,
        height: recipe.height,
        cells: vec![None; count],
        levels: vec![0; count],
        old: vec![None; count],
        free: vec![true; count],
        dice: Dice::new(recipe.seed),
        seed: recipe.seed,
    };
    canvas.paint(recipe, true).into_map(name, terrains)
}

/// Makes a part of a map again. Outside, nothing changes ; what crossed the limit goes on inside.
///
/// The size in the recipe does not matter.
///
/// # Errors
/// Why this recipe is impossible with these terrains.
pub fn redraw(
    map: &Map,
    area: &HashSet<Hex>,
    recipe: &Recipe,
    terrains: &BTreeMap<String, Terrain>,
) -> Result<Map, Trouble> {
    let (width, height) = map.size();
    Recipe {
        width,
        height,
        ..recipe.clone()
    }
    .check()?;
    let old: Vec<Option<Drawing>> = map.hexes().map(|(_, key)| terrains[key].drawing).collect();
    let free: Vec<bool> = map.hexes().map(|(hex, _)| area.contains(&hex)).collect();
    if !free.contains(&true) {
        return Err(Trouble::Nothing);
    }
    let cells = old
        .iter()
        .zip(&free)
        .map(|(cell, free)| cell.filter(|_| !free))
        .collect();
    let canvas = Canvas {
        width,
        height,
        cells,
        levels: map.hexes().map(|(hex, _)| map.level(hex)).collect(),
        old,
        free,
        dice: Dice::new(recipe.seed),
        seed: recipe.seed,
    };
    let new = canvas.paint(recipe, false);
    // Terrains without a drawing of their own stay as they were outside.
    let keys = Palette::new(terrains)?;
    let rows = map.hexes().zip(new.cells.iter().zip(&new.free));
    let rows: Vec<String> = rows
        .map(|((_, key), (cell, free))| if *free { keys.key(*cell).into() } else { key.into() })
        .collect();
    let mut again = Map::from_rows(
        map.name.clone(),
        rows.chunks(width).map(<[String]>::to_vec).collect(),
        new.levels,
        terrains,
    );
    again.arid = map.arid;
    again.world = map.world;
    Ok(again)
}

const fn is_road(cell: Option<Drawing>) -> bool {
    matches!(cell, Some(Drawing::Road | Drawing::Bridge))
}

const fn is_water(cell: Option<Drawing>) -> bool {
    matches!(cell, Some(Drawing::Water | Drawing::Bridge | Drawing::Ford))
}

/// The terrain for each drawing.
struct Palette<'data>(Vec<(Option<Drawing>, &'data String)>);

impl<'data> Palette<'data> {
    fn new(terrains: &'data BTreeMap<String, Terrain>) -> Result<Self, Trouble> {
        let wanted = [
            (None, "rien"),
            (Some(Drawing::Road), "road"),
            (Some(Drawing::Trees), "trees"),
            (Some(Drawing::Wheat), "wheat"),
            (Some(Drawing::House), "house"),
            (Some(Drawing::Water), "water"),
            (Some(Drawing::Bridge), "bridge"),
            (Some(Drawing::Ford), "ford"),
            (Some(Drawing::Rocks), "rocks"),
            (Some(Drawing::Sand), "sand"),
        ];
        let found = wanted.into_iter().map(|(drawing, name)| {
            let mut all = terrains.iter();
            let (key, _) = all
                .find(|(_, terrain)| terrain.drawing == drawing)
                .ok_or(Trouble::Missing(name))?;
            Ok((drawing, key))
        });
        let mut palette = found.collect::<Result<Vec<_>, _>>()?;
        // Those of an extension are only there to stay where they were.
        for drawing in [
            Drawing::Jungle,
            Drawing::Paddy,
            Drawing::Hut,
            Drawing::Gate,
            Drawing::Crater,
            Drawing::Crystal,
            Drawing::Lava,
            Drawing::Chasm,
            Drawing::Mushroom,
            Drawing::Spire,
            Drawing::Eggs,
            Drawing::Dome,
            Drawing::Bulkhead,
            Drawing::Door,
            Drawing::Gear,
            Drawing::Void,
        ] {
            let known = terrains
                .iter()
                .find(|(_, terrain)| terrain.drawing == Some(drawing));
            palette.extend(known.map(|(key, _)| (Some(drawing), key)));
        }
        Ok(Self(palette))
    }

    fn key(&self, cell: Option<Drawing>) -> &'data str {
        self.0
            .iter()
            .find(|(drawing, _)| *drawing == cell)
            .map_or("", |(_, key)| key)
    }
}

/// A map being made. Cells are numbered row by row, as in [`Map::hexes`].
struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<Option<Drawing>>,
    /// How high each cell is.
    levels: Vec<u8>,
    /// What was there before.
    old: Vec<Option<Drawing>>,
    /// Whether each cell can change.
    free: Vec<bool>,
    dice: Dice,
    seed: u64,
}

impl Canvas {
    fn into_map(self, name: Text, terrains: &BTreeMap<String, Terrain>) -> Result<Map, Trouble> {
        let keys = Palette::new(terrains)?;
        let cells: Vec<String> = self.cells.iter().map(|cell| keys.key(*cell).into()).collect();
        let rows = cells.chunks(self.width).map(<[String]>::to_vec).collect();
        Ok(Map::from_rows(name, rows, self.levels, terrains))
    }

    fn paint(mut self, recipe: &Recipe, whole: bool) -> Self {
        let area = self.free.iter().filter(|free| **free).count();
        // As many cells as asked, whatever the shape of the area.
        let count = |share: u8| (usize::from(share) * area + 50) / 100;
        self.sea(count(recipe.sea), whole);
        if whole && recipe.river {
            self.river();
        } else if !whole && recipe.sea == 0 {
            self.join_rivers();
        }
        self.spread(Drawing::Rocks, count(recipe.rocks), 3.2);
        if whole {
            for number in 0..recipe.roads {
                self.road(number);
            }
        } else {
            self.join_roads();
        }
        // Roads may have gone through some rocks.
        let rocks = (0..self.cells.len())
            .filter(|cell| self.free[*cell] && self.cells[*cell] == Some(Drawing::Rocks));
        let missing = count(recipe.rocks).saturating_sub(rocks.count());
        self.spread(Drawing::Rocks, missing, 3.2);
        if recipe.houses >= TOWN {
            self.streets(count(recipe.houses));
        }
        self.fords();
        self.build(count(recipe.houses), recipe.houses >= TOWN);
        self.spread(Drawing::Trees, count(recipe.woods), 3.6);
        self.spread(Drawing::Wheat, count(recipe.fields), 2.6);
        self.spread(Drawing::Sand, count(recipe.sand), 5.0);
        self.raise(count(recipe.hills));
        self
    }

    /// Hills on the `count` highest cells, away from the water. From one cell to the next, there is
    /// never more than one level: vehicles go everywhere, and slopes go on outside the area.
    fn raise(&mut self, count: usize) {
        let free: Vec<usize> = (0..self.cells.len()).filter(|cell| self.free[*cell]).collect();
        for cell in &free {
            self.levels[*cell] = 0;
        }
        // What the slopes outside ask for, one level lower at each step.
        for _ in 0..HIGHEST {
            for cell in &free {
                let near = self.neighbours(*cell).map(|other| self.levels[other]).max();
                let asked = near.unwrap_or(0).saturating_sub(1);
                self.levels[*cell] = self.levels[*cell].max(asked);
            }
        }
        let mut scores: Vec<(f32, usize)> = free
            .iter()
            .filter(|cell| !is_water(self.cells[**cell]))
            .map(|cell| (self.noise(*cell, 6.0, 200), *cell))
            .collect();
        scores.sort_by(|one, other| other.0.total_cmp(&one.0).then(one.1.cmp(&other.1)));
        for (rank, (_, cell)) in scores.into_iter().take(count).enumerate() {
            // Half of the hills rise to the second level, and a fifth to the third one.
            let level = 1 + u8::from(rank * 2 < count) + u8::from(rank * 5 < count);
            self.levels[cell] = self.levels[cell].max(level);
        }
        for _ in 0..HIGHEST {
            for cell in &free {
                let near = self.neighbours(*cell).map(|other| self.levels[other]).min();
                let allowed = near.unwrap_or(HIGHEST) + 1;
                self.levels[*cell] = self.levels[*cell].min(allowed);
            }
        }
    }

    fn hex(&self, cell: usize) -> Hex {
        from_grid(cell % self.width, cell / self.width).unwrap_or(Hex::new(0, 0))
    }

    fn cell(&self, hex: Hex) -> Option<usize> {
        let (column, row) = to_grid(hex)?;
        (column < self.width && row < self.height).then_some(row * self.width + column)
    }

    fn neighbours(&self, cell: usize) -> impl Iterator<Item = usize> {
        self.hex(cell).neighbours().filter_map(|hex| self.cell(hex))
    }

    /// Cells that can still take anything.
    fn empty(&self) -> impl Iterator<Item = usize> {
        (0..self.cells.len()).filter(|cell| self.free[*cell] && self.cells[*cell].is_none())
    }

    /// Smooth randomness from 0 to 1, with details `size` hexagons wide.
    fn noise(&self, cell: usize, size: f32, layer: u64) -> f32 {
        let hex = self.hex(cell);
        let (x, y) = (
            f32::from(hex.q) * 0.866,
            f32::from(hex.r) + f32::from(hex.q) / 2.0,
        );
        let one = |x: f32, y: f32, layer: u64| {
            let (left, top) = (x.floor(), y.floor());
            let blend = |part: f32| part * part * (3.0 - 2.0 * part);
            let (along, down) = (blend(x - left), blend(y - top));
            let at = |x: f32, y: f32| {
                let place = (x as i64).cast_unsigned() << 32 ^ (y as i64).cast_unsigned() & 0xffff_ffff;
                let mut dice = Dice::new(self.seed ^ place.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ layer << 20);
                dice.below(1000) as f32 / 999.0
            };
            let row = |y| at(left, y) + (at(left + 1.0, y) - at(left, y)) * along;
            row(top) + (row(top + 1.0) - row(top)) * down
        };
        0.7 * one(x / size, y / size, layer) + 0.3 * one(x * 2.1 / size, y * 2.1 / size, layer + 1)
    }

    /// How much what stands outside the area calls for the same inside, from -1 to 1.
    fn call(&self, cell: usize, drawing: Drawing) -> f32 {
        let own = self.hex(cell);
        let (mut sum, mut weight) = (0.0, 0.0);
        let near = own.neighbours().flat_map(|hex| hex.neighbours().chain([hex]));
        let near: HashSet<Hex> = near.filter(|hex| *hex != own).collect();
        for other in near.into_iter().filter_map(|hex| self.cell(hex)) {
            if !self.free[other] {
                let close = if self.hex(other).distance(own) == 1 {
                    3.0
                } else {
                    1.0
                };
                weight += close;
                sum += if self.cells[other] == Some(drawing) {
                    close
                } else {
                    -close
                };
            }
        }
        if weight == 0.0 { 0.0 } else { sum / weight }
    }

    /// Fills the `count` best cells, the ones with the highest score.
    fn fill(&mut self, drawing: Drawing, count: usize, score: impl Fn(&Self, usize) -> f32) {
        let mut scores: Vec<(f32, usize)> = self.empty().map(|cell| (score(self, cell), cell)).collect();
        scores.sort_by(|one, other| other.0.total_cmp(&one.0).then(one.1.cmp(&other.1)));
        for (_, cell) in scores.into_iter().take(count) {
            self.cells[cell] = Some(drawing);
        }
    }

    /// Patches about `size` hexagons wide, that go on with those outside the area.
    fn spread(&mut self, drawing: Drawing, count: usize, size: f32) {
        let layer = 10 * drawing as u64;
        self.fill(drawing, count, |canvas, cell| {
            canvas.noise(cell, size, layer) + 0.6 * canvas.call(cell, drawing)
        });
    }

    fn sea(&mut self, count: usize, whole: bool) {
        if count == 0 {
            return;
        }
        let side = self.dice.below(4);
        let (width, height) = (self.width, self.height);
        self.fill(Drawing::Water, count, |canvas, cell| {
            if !whole {
                return canvas.noise(cell, 5.0, 3) + 1.5 * canvas.call(cell, Drawing::Water);
            }
            let (column, row) = (cell % width, cell / width);
            let far = [row, width - 1 - column, height - 1 - row, column][side];
            3.0 * canvas.noise(cell, 5.0, 3) - far as f32
        });
    }

    /// The cheapest way through free cells, both ends included. Ends outside the area are allowed.
    fn way(&self, from: usize, ends: &[usize], cost: impl Fn(usize) -> u32) -> Vec<usize> {
        let mut before: Vec<Option<usize>> = vec![None; self.cells.len()];
        let mut best = vec![u32::MAX; self.cells.len()];
        best[from] = 0;
        let mut waiting = BinaryHeap::from([Reverse((0, from))]);
        while let Some(Reverse((spent, cell))) = waiting.pop() {
            if ends.contains(&cell) && cell != from {
                let mut way = vec![cell];
                let mut at = cell;
                while let Some(last) = before[at] {
                    at = last;
                    way.push(at);
                }
                way.reverse();
                return way;
            }
            if spent > best[cell] || cell != from && !self.free[cell] {
                continue;
            }
            for next in self.neighbours(cell) {
                if !self.free[next] && !ends.contains(&next) {
                    continue;
                }
                let total = spent + cost(next);
                if total < best[next] {
                    best[next] = total;
                    before[next] = Some(cell);
                    waiting.push(Reverse((total, next)));
                }
            }
        }
        Vec::new()
    }

    /// A free cell of a side of the map, away from the corners: 0 top, 1 right, 2 bottom, 3 left.
    fn gate(&mut self, side: usize) -> usize {
        let length = if side.is_multiple_of(2) {
            self.width
        } else {
            self.height
        };
        let place = length / 5 + self.dice.below((length - 2 * (length / 5)).max(1));
        let cell = |place: usize| match side {
            0 => place,
            1 => place * self.width + self.width - 1,
            2 => (self.height - 1) * self.width + place,
            _ => place * self.width,
        };
        // Not in the sea, if possible.
        let dry = |place: &usize| self.cells[cell(*place)] != Some(Drawing::Water);
        let near = (0..length).filter(dry).min_by_key(|other| other.abs_diff(place));
        let gate = cell(near.unwrap_or(place));
        if near.is_some() {
            return gate;
        }
        // Nothing but the sea on this side: a harbour on the shore.
        let start = self.hex(gate);
        let dry = (0..self.cells.len()).filter(|cell| self.free[*cell] && !is_water(self.cells[*cell]));
        dry.min_by_key(|cell| (self.hex(*cell).distance(start), *cell))
            .unwrap_or(gate)
    }

    fn flood(&mut self, way: &[usize]) {
        for cell in way {
            if self.free[*cell] {
                self.cells[*cell] = Some(Drawing::Water);
            }
        }
    }

    /// Rivers wander: they follow the low places.
    fn stream(&self) -> impl Fn(usize) -> u32 {
        |cell| {
            let height = self.noise(cell, 3.5, 5);
            1 + (70.0 * height * height) as u32
        }
    }

    fn river(&mut self) {
        let side = self.dice.below(2);
        let (from, to) = (self.gate(side), self.gate(side + 2));
        let way = self.way(from, &[to], self.stream());
        self.flood(&way);
    }

    /// The cells outside the area whose road, or river, went on inside.
    fn cut(&self, alike: impl Fn(Option<Drawing>) -> bool) -> Vec<usize> {
        (0..self.cells.len())
            .filter(|cell| !self.free[*cell] && alike(self.cells[*cell]))
            .filter(|cell| {
                self.neighbours(*cell)
                    .any(|other| self.free[other] && alike(self.old[other]))
            })
            .collect()
    }

    /// A place to go to, for what comes from a single side: the edge of the map if it is in the
    /// area, or else the free cell farthest from there.
    fn exit(&self, from: usize) -> Option<usize> {
        let edge = |cell: &usize| {
            let (column, row) = (cell % self.width, cell / self.width);
            column == 0 || row == 0 || column + 1 == self.width || row + 1 == self.height
        };
        let start = self.hex(from);
        let free = (0..self.cells.len()).filter(|cell| self.free[*cell]);
        free.max_by_key(|cell| (edge(cell), self.hex(*cell).distance(start), Reverse(*cell)))
    }

    fn join_rivers(&mut self) {
        let cut = self.cut(is_water);
        // Neighbours belong to the same river.
        let mut mouths: Vec<usize> = Vec::new();
        for cell in cut {
            if !self.neighbours(cell).any(|other| mouths.contains(&other)) {
                mouths.push(cell);
            }
        }
        let Some((first, others)) = mouths.split_first() else {
            return;
        };
        if others.is_empty() {
            if let Some(end) = self.exit(*first) {
                let way = self.way(*first, &[end], self.stream());
                self.flood(&way);
            }
            return;
        }
        for mouth in others {
            let ends: Vec<usize> = (0..self.cells.len())
                .filter(|cell| cell == first || self.free[*cell] && self.cells[*cell] == Some(Drawing::Water))
                .collect();
            let way = self.way(*mouth, &ends, self.stream());
            self.flood(&way);
        }
    }

    /// What a road costs: it follows the others, avoids rocks, and crosses water where it must.
    fn effort(&self) -> impl Fn(usize) -> u32 {
        |cell| match self.cells[cell] {
            _ if is_road(self.cells[cell]) => 3,
            Some(Drawing::Water | Drawing::Ford) => 90,
            Some(Drawing::Rocks) => 45,
            _ => 10 + (8.0 * self.noise(cell, 3.0, 7)) as u32,
        }
    }

    fn pave(&mut self, way: &[usize]) {
        for cell in way {
            if self.free[*cell] {
                self.cells[*cell] = Some(if is_water(self.cells[*cell]) {
                    Drawing::Bridge
                } else {
                    Drawing::Road
                });
            }
        }
    }

    /// The first road goes along the map, the next one across, and so on.
    fn road(&mut self, number: u8) {
        let side = usize::from((number + u8::from(self.width >= self.height)) % 2);
        let (from, to) = (self.gate(side), self.gate(side + 2));
        let way = self.way(from, &[to], self.effort());
        self.pave(&way);
    }

    fn join_roads(&mut self) {
        let cut = self.cut(is_road);
        let Some((first, others)) = cut.split_first() else {
            return;
        };
        if others.is_empty() {
            if let Some(end) = self.exit(*first) {
                let way = self.way(*first, &[end], self.effort());
                self.pave(&way);
            }
            return;
        }
        for other in others {
            let ends: Vec<usize> = (0..self.cells.len())
                .filter(|cell| cell == first || self.free[*cell] && is_road(self.cells[*cell]))
                .collect();
            let way = self.way(*other, &ends, self.effort());
            self.pave(&way);
        }
    }

    /// Fords, some at random and those without which a bank could not be reached.
    fn fords(&mut self) {
        let narrow = |canvas: &Self, cell: usize| {
            canvas.free[cell]
                && canvas.cells[cell] == Some(Drawing::Water)
                && canvas
                    .neighbours(cell)
                    .filter(|other| is_water(canvas.cells[*other]))
                    .count()
                    <= 2
        };
        let river: Vec<usize> = (0..self.cells.len()).filter(|cell| narrow(self, *cell)).collect();
        for _ in 0..river.len() / FORD_EVERY {
            let cell = river[self.dice.below(river.len())];
            let near = (0..self.cells.len()).any(|other| {
                matches!(self.cells[other], Some(Drawing::Bridge | Drawing::Ford))
                    && self.hex(other).distance(self.hex(cell)) < 5
            });
            if !near {
                self.cells[cell] = Some(Drawing::Ford);
            }
        }
        // Each ford joins two banks at least: there cannot be more than there are cells.
        for _ in 0..self.cells.len() {
            let banks = self.banks();
            let join = (0..self.cells.len()).find(|cell| {
                let mut near = self.neighbours(*cell).filter_map(|other| banks[other]);
                let first = near.next();
                self.free[*cell]
                    && self.cells[*cell] == Some(Drawing::Water)
                    && near.any(|bank| Some(bank) != first)
            });
            let Some(cell) = join else {
                break;
            };
            self.cells[cell] = Some(Drawing::Ford);
        }
    }

    /// The number of the bank of each cell, from which one can walk to all the others of the same
    /// bank. None in the water.
    fn banks(&self) -> Vec<Option<usize>> {
        let mut banks = vec![None; self.cells.len()];
        for start in 0..self.cells.len() {
            if banks[start].is_some() || self.cells[start] == Some(Drawing::Water) {
                continue;
            }
            banks[start] = Some(start);
            let mut waiting = vec![start];
            while let Some(cell) = waiting.pop() {
                for next in self.neighbours(cell) {
                    if banks[next].is_none() && self.cells[next] != Some(Drawing::Water) {
                        banks[next] = Some(start);
                        waiting.push(next);
                    }
                }
            }
        }
        banks
    }

    /// The busiest road of the area, or its middle without any road.
    fn heart(&self) -> Option<usize> {
        let roads = |cell: usize| {
            let near = self.neighbours(cell).filter(|other| is_road(self.cells[*other]));
            if self.cells[cell] == Some(Drawing::Road) {
                1 + near.count().min(4)
            } else {
                0
            }
        };
        let free: Vec<usize> = (0..self.cells.len()).filter(|cell| self.free[*cell]).collect();
        let count = free.len().max(1);
        let sum = |part: fn(usize, usize) -> usize| {
            free.iter().map(|cell| part(*cell, self.width)).sum::<usize>() / count
        };
        let middle = from_grid(sum(|cell, width| cell % width), sum(|cell, width| cell / width))?;
        let far = |cell: usize| self.hex(cell).distance(middle);
        free.iter()
            .copied()
            .max_by_key(|cell| (roads(*cell), Reverse(far(*cell)), Reverse(*cell)))
    }

    /// Streets along and across, around the heart of the town, wide enough for `houses`.
    fn streets(&mut self, houses: usize) {
        let Some(heart) = self.heart() else {
            return;
        };
        // Four cells out of nine are left between the streets, and some gardens among them.
        let radius = (1..).find(|radius: &u32| {
            let cells = 3 * radius * (radius + 1) + 1;
            cells as usize * 4 / 9 >= houses
        });
        let radius = radius.unwrap_or(1);
        let place = |cell: usize| {
            let part = |value: usize| i32::try_from(value).unwrap_or(0);
            (part(cell % self.width), part(cell / self.width))
        };
        let (column, row) = place(heart);
        let centre = self.hex(heart);
        let paved: Vec<usize> = (0..self.cells.len())
            .filter(|cell| {
                let (x, y) = place(*cell);
                let along = (x - column).rem_euclid(BLOCK) == 0 || (y - row).rem_euclid(BLOCK) == 0;
                along && self.hex(*cell).distance(centre) <= radius
            })
            .filter(|cell| !matches!(self.cells[*cell], Some(Drawing::Water | Drawing::Rocks)))
            .collect();
        self.pave(&paved);
    }

    /// Houses gather along the roads, near the crossroads first.
    fn build(&mut self, count: usize, town: bool) {
        if count == 0 {
            return;
        }
        let mut streets: Vec<usize> = (0..self.cells.len())
            .filter(|cell| self.free[*cell] && self.cells[*cell] == Some(Drawing::Road))
            .collect();
        if streets.is_empty() {
            streets = self.empty().collect();
        }
        if streets.is_empty() {
            return;
        }
        let mut centres: Vec<Hex> = Vec::new();
        centres.extend(self.heart().map(|heart| self.hex(heart)));
        while !town && centres.len() < count.div_ceil(HAMLET) {
            // The farthest from the others among a few.
            let tries = (0..4).map(|_| self.dice.below(streets.len())).collect::<Vec<_>>();
            let far = |hex: Hex| {
                centres
                    .iter()
                    .map(|centre| centre.distance(hex))
                    .min()
                    .unwrap_or(0)
            };
            let next = tries
                .into_iter()
                .map(|place| self.hex(streets[place]))
                .max_by_key(|hex| far(*hex));
            centres.extend(next);
        }
        let away = self.steps(&streets);
        self.fill(Drawing::House, count, |canvas, cell| {
            let hex = canvas.hex(cell);
            let near = centres
                .iter()
                .map(|centre| centre.distance(hex))
                .min()
                .unwrap_or(0);
            2.5 * canvas.noise(cell, 1.5, 9) - near as f32 - 2.0 * away[cell].min(5) as f32
        });
    }

    /// Hexagons between each cell and the nearest of some others.
    fn steps(&self, from: &[usize]) -> Vec<usize> {
        let mut steps = vec![usize::MAX; self.cells.len()];
        let mut waiting: VecDeque<usize> = from.iter().copied().collect();
        for cell in from {
            steps[*cell] = 0;
        }
        while let Some(cell) = waiting.pop_front() {
            for next in self.neighbours(cell) {
                if steps[next] == usize::MAX {
                    steps[next] = steps[cell] + 1;
                    waiting.push_back(next);
                }
            }
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::map::parse_position;
    use std::path::Path;

    fn terrains() -> BTreeMap<String, Terrain> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        GameData::load(&folder).expect("data folder").terrains
    }

    fn name() -> Text {
        Text::new("Essai")
    }

    fn share(map: &Map, key: &str) -> usize {
        let all = map.hexes().count();
        let count = map.hexes().filter(|(_, other)| *other == key).count();
        (count * 100 + all / 2) / all
    }

    /// Whether men can walk from anywhere to anywhere.
    fn walkable(map: &Map, terrains: &BTreeMap<String, Terrain>) -> bool {
        let dry: HashSet<Hex> = map
            .hexes()
            .filter(|(_, key)| terrains[*key].drawing != Some(Drawing::Water))
            .map(|(hex, _)| hex)
            .collect();
        let mut seen = HashSet::new();
        let mut waiting: Vec<Hex> = dry.iter().next().copied().into_iter().collect();
        while let Some(hex) = waiting.pop() {
            if seen.insert(hex) {
                waiting.extend(hex.neighbours().filter(|next| dry.contains(next)));
            }
        }
        seen.len() == dry.len()
    }

    /// Whether there is never more than one level between neighbours.
    fn gentle(map: &Map) -> bool {
        map.hexes().all(|(hex, _)| {
            let mut near = hex.neighbours().filter(|other| map.terrain(*other).is_some());
            near.all(|other| map.level(other).abs_diff(map.level(hex)) <= 1)
        })
    }

    #[test]
    fn maps_follow_their_recipe() {
        let terrains = terrains();
        for kind in Kind::ALL {
            assert_eq!(kind.to_string().parse(), Ok(kind));
            for seed in 0..6 {
                let recipe = Recipe::new(kind, 22, 18, seed);
                let map = generate(name(), &recipe, &terrains).expect("map");
                assert_eq!(map.size(), (22, 18));
                if seed == 0 {
                    assert_eq!(
                        Ok(map.clone()),
                        generate(name(), &recipe, &terrains),
                        "repeatable"
                    );
                }
                for (key, wanted) in [
                    ("wood", recipe.woods),
                    ("field", recipe.fields),
                    ("house", recipe.houses),
                    ("rocks", recipe.rocks),
                    ("sand", recipe.sand),
                ] {
                    assert_eq!(share(&map, key), usize::from(wanted), "{kind} {seed}: {key}");
                }
                let high = map.hexes().filter(|(hex, _)| map.level(*hex) > 0).count();
                let asked = usize::from(recipe.hills) * 22 * 18 / 100;
                assert!(high.abs_diff(asked) <= 1, "{kind} {seed}: {high} hills");
                assert!(gentle(&map), "{kind} {seed}: a cliff");
                let sea_bridges = map.hexes().filter(|(hex, key)| {
                    let mut near = hex.neighbours().filter_map(|other| map.terrain(other));
                    *key == "bridge" && near.all(|other| other == "water" || other == "bridge")
                });
                assert!(
                    recipe.sea == 0 || sea_bridges.count() == 0,
                    "{seed}: a road in the sea"
                );
                assert!(share(&map, "water") > 0 || !recipe.river && recipe.sea == 0);
                assert!(
                    recipe.sea > 0 || walkable(&map, &terrains),
                    "{kind} {seed}: a bank is cut off"
                );
            }
        }
        assert!("lune".parse::<Kind>().is_err());
    }

    #[test]
    fn a_part_is_made_again_and_everything_goes_on() {
        let terrains = terrains();
        for seed in 0..20 {
            let map = generate(name(), &Recipe::new(Kind::River, 22, 18, seed), &terrains).expect("map");
            let middle = parse_position("K9").expect("K9");
            let area: HashSet<Hex> = map
                .hexes()
                .map(|(hex, _)| hex)
                .filter(|hex| hex.distance(middle) <= 5)
                .collect();
            let recipe = Recipe::new(Kind::Plain, 22, 18, seed + 100);
            let new = redraw(&map, &area, &recipe, &terrains).expect("again");
            let drawing = |map: &Map, hex: Hex| terrains[map.terrain(hex).expect("inside")].drawing;
            let mut changed = 0;
            for (hex, key) in map.hexes() {
                if area.contains(&hex) {
                    changed += usize::from(new.terrain(hex) != Some(key));
                    continue;
                }
                assert_eq!(new.terrain(hex), Some(key), "nothing changes outside");
                assert_eq!(new.level(hex), map.level(hex), "nor the heights");
                for (what, alike) in [("road", is_road as fn(_) -> _), ("river", is_water)] {
                    let goes_in = |map: &Map, hex: Hex| {
                        let mut near = hex.neighbours().filter(|other| area.contains(other));
                        alike(drawing(map, hex)) && near.any(|other| alike(drawing(map, other)))
                    };
                    // Two neighbours that both went in are already joined: one is enough.
                    let mut beside = hex
                        .neighbours()
                        .filter(|other| !area.contains(other) && map.terrain(*other).is_some());
                    let joined = beside.any(|other| goes_in(&map, other));
                    assert!(
                        !goes_in(&map, hex) || goes_in(&new, hex) || joined,
                        "{seed}: the {what} stops"
                    );
                }
            }
            assert!(changed > 20, "{seed}: only {changed} changes");
            assert!(gentle(&new), "{seed}: a cliff");
            assert!(walkable(&new, &terrains), "{seed}: a bank is cut off");
        }
    }

    #[test]
    fn impossible_recipes_are_explained() {
        let mut terrains = terrains();
        let mut recipe = Recipe::new(Kind::Plain, 5, 24, 1);
        let refused = |recipe: &Recipe, terrains: &BTreeMap<_, _>| {
            generate(name(), recipe, terrains)
                .expect_err("refused")
                .to_string()
        };
        assert!(refused(&recipe, &terrains).contains("5 × 24"));
        recipe.width = 20;
        recipe.woods = 80;
        assert!(refused(&recipe, &terrains).contains("105 %"));
        recipe.woods = 10;
        let map = generate(name(), &recipe, &terrains).expect("map");
        assert_eq!(
            redraw(&map, &HashSet::new(), &recipe, &terrains),
            Err(Trouble::Nothing)
        );
        terrains.remove("sand");
        assert!(refused(&recipe, &terrains).contains("sand"));
    }
}
