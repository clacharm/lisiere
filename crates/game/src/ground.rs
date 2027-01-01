//! Paints the map as seen from a plane: grass, woods tree by tree, fields, roads and roofs.
//!
//! Everything is computed here, nothing comes from an existing picture.

use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_3;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::math::{Rect, Vec2, Vec3};
use lisiere_rules::data::{Drawing, Terrain, World};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::{Map, to_grid};

use crate::layout::{INNER_RADIUS, RADIUS, centre, hex_at};
use crate::noise::{cloudy, fade, hash, smooth, to_segment};
use crate::worlds::{self, Thing};

/// Pixels per unit of the board, on maps of an ordinary size.
const DETAIL: f32 = 2.5;
/// The same, for the picture shown while the fine one is being painted.
const COARSE: f32 = 0.8;
/// For the pictures that nothing stops.
static GO_ON: AtomicBool = AtomicBool::new(false);
/// Largest side of the picture: what every graphics card accepts.
const LARGEST: f32 = 8000.0;
/// Most pixels in the fine picture of a whole map. Larger maps have a coarser one, of so many pixels,
/// and [`crate::tiles`] shows the details.
const WHOLE: f32 = 92e6;
const LARGE: f32 = 30e6;
/// Most pixels in the first picture, which the player waits for.
const FIRST: f32 = 5e6;
/// Threads painting at the same time.
const THREADS: usize = 4;
/// Side of the squares that hold one tree each.
const TREE_SPACING: f32 = 9.5;
/// Direction of the sun, from the upper left.
pub const SUN: Vec3 = Vec3::new(-0.49, 0.57, 0.66);

/// How much the slopes are exaggerated.
const RELIEF: f32 = 32.0;
/// The ground of dry countries, and the walls built with it.
const DUST: Vec3 = Vec3::new(0.77, 0.67, 0.49);
pub const MUD: Vec3 = Vec3::new(0.74, 0.59, 0.42);
const TARMAC: Vec3 = Vec3::new(0.47, 0.44, 0.4);
/// Colour of the contour lines.
const CONTOUR: Vec3 = Vec3::new(0.36, 0.22, 0.1);

/// Every drawing, in the order of their declaration.
const DRAWINGS: [Drawing; 25] = [
    Drawing::Road,
    Drawing::Trees,
    Drawing::Wheat,
    Drawing::House,
    Drawing::Water,
    Drawing::Bridge,
    Drawing::Ford,
    Drawing::Rocks,
    Drawing::Sand,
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
];

/// Bridges and fords are water too.
const fn family(drawing: Option<Drawing>) -> Option<Drawing> {
    match drawing {
        Some(Drawing::Bridge | Drawing::Ford) => Some(Drawing::Water),
        other => other,
    }
}

const fn bit(drawing: Drawing) -> u32 {
    1 << drawing as u16
}

const fn is_road(drawing: Option<Drawing>) -> bool {
    matches!(drawing, Some(Drawing::Road | Drawing::Bridge))
}

/// The painted map.
#[derive(Debug)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Red, green, blue and opacity of each pixel, from the top left.
    pub pixels: Vec<u8>,
    /// Where it goes on the board.
    pub place: Rect,
}

/// The crown of a tree.
#[derive(Debug, Clone, Copy)]
struct Crown {
    centre: Vec2,
    radius: f32,
    /// Lightness of its leaves.
    tint: f32,
    /// Woods or jungle.
    wood: Drawing,
}

/// A tree as the map shows it, for the view in relief.
#[derive(Debug, Clone, Copy)]
pub struct Tree {
    pub at: Vec2,
    pub radius: f32,
    /// From 0 to 1: its own shade among the others.
    pub tint: f32,
    pub color: Vec3,
    pub jungle: bool,
    pub palm: bool,
}

/// Where all the trees of a map are painted.
pub fn trees(map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<Tree> {
    let painter = Painter::new(map, terrains, whole(map));
    let seen = painter.crowns.iter().flatten();
    seen.filter(|crown| map.terrain(hex_at(crown.centre)).is_some())
        .map(|crown| Tree {
            at: crown.centre,
            radius: crown.radius,
            tint: crown.tint,
            color: painter.tint(crown.wood),
            jungle: crown.wood == Drawing::Jungle,
            palm: crown.is_palm(),
        })
        .collect()
}

/// A house with two roofs that meet: how it is turned, and half of the size of its parts.
#[derive(Debug, Clone, Copy)]
pub struct House {
    pub turn: Vec2,
    pub main: Vec2,
    pub wing: Vec2,
    /// The middle of the wing, from that of the main part.
    pub wing_at: Vec2,
    pub winged: bool,
}

impl House {
    pub fn of(hex: Hex) -> Self {
        let chance = |seed| hash(hex.q.into(), hex.r.into(), seed);
        let main = Vec2::new(21.0 + 4.0 * chance(72), 12.0 + 1.5 * chance(73));
        let wing = Vec2::new(9.0, 11.0);
        let side = if chance(74) < 0.5 { 1.0 } else { -1.0 };
        Self {
            turn: Vec2::from_angle((chance(71) - 0.5) * 1.1),
            main,
            wing,
            wing_at: Vec2::new((main.x - wing.x) * side, -11.0),
            winged: chance(75) < 0.75,
        }
    }
}

/// A hut of straw: its middle, how it lies, and half of its size.
#[derive(Debug, Clone, Copy)]
pub struct Hut {
    pub at: Vec2,
    pub lie: Vec2,
    pub half: Vec2,
}

/// The three huts of a hexagon, each one turned its own way.
pub fn huts(hex: Hex) -> [Hut; 3] {
    let chance = |seed| hash(hex.q.into(), hex.r.into(), seed);
    let around = Vec2::from_angle(chance(101) * 6.0);
    [(0.0, 102), (2.2, 103), (4.1, 104)].map(|(turn, seed)| {
        let own = chance(seed);
        Hut {
            at: centre(hex) + around.rotate(Vec2::from_angle(turn)) * (20.0 + 3.0 * own),
            lie: Vec2::from_angle((own - 0.5) * 2.4),
            half: Vec2::new(12.5 + 2.0 * own, 8.0),
        }
    })
}

/// A house of earth: rooms on two sides of a yard.
#[derive(Debug, Clone, Copy)]
pub struct Rooms {
    pub turn: Vec2,
    pub flipped: bool,
    pub half: Vec2,
    /// Where the rooms begin, upwards and to the right.
    pub inner: Vec2,
}

impl Rooms {
    pub fn of(hex: Hex) -> Self {
        let chance = |seed| hash(hex.q.into(), hex.r.into(), seed);
        let half = Vec2::new(23.0 + 3.0 * chance(113), 17.0 + 3.0 * chance(114));
        Self {
            turn: Vec2::from_angle((chance(111) - 0.5) * 0.8),
            flipped: chance(112) < 0.5,
            half,
            inner: Vec2::new(half.x - 13.0, 3.0 - 4.0 * chance(116)),
        }
    }
}

/// What a hexagon holds, ready to paint.
#[derive(Debug, Default)]
struct Cell {
    drawing: Option<Drawing>,
    /// Neighbours with the same drawing.
    alike: Vec<Vec2>,
    /// How high it is.
    level: f32,
    /// What stands there on other worlds.
    things: Vec<Thing>,
    /// Pieces of road.
    road: Vec<[Vec2; 2]>,
    /// Families of drawings up to two hexagons away, one bit each: the others have no effect here,
    /// and need no computing.
    near: u32,
    /// Whether the ground is flat up to two hexagons away.
    flat: bool,
}

struct Painter {
    /// Row by row, as in [`Map::hexes`]. They are looked up many times for each pixel.
    cells: Vec<Cell>,
    /// Columns and rows.
    size: (usize, usize),
    /// Row by row, in squares of the side of [`TREE_SPACING`].
    crowns: Vec<Option<Crown>>,
    /// The first square, and how many there are in each row.
    wood: ((i32, i32), usize),
    grass: Vec3,
    /// Whether the houses are made of earth.
    arid: bool,
    world: Option<World>,
    /// Whether there are heights to draw.
    hilly: bool,
    /// In the order of [`DRAWINGS`].
    colors: [Vec3; DRAWINGS.len()],
}

/// Paints a whole map coarsely, to show something at once.
pub fn sketch(map: &Map, terrains: &BTreeMap<String, Terrain>) -> Picture {
    let place = extent(map, |_| true);
    render(
        map,
        terrains,
        place,
        sharpest(place).min(COARSE).min(shared(FIRST, place)),
        |_| true,
        &GO_ON,
    )
}

/// Paints a whole map, unless `stop` becomes true meanwhile: the picture is then unfinished.
pub fn paint(map: &Map, terrains: &BTreeMap<String, Terrain>, stop: &AtomicBool) -> Picture {
    let place = extent(map, |_| true);
    render(map, terrains, place, sharpest(place), |_| true, stop)
}

/// What these hexagons cover.
fn extent(map: &Map, near: impl Fn(Hex) -> bool) -> Rect {
    let hexes = map.hexes().map(|(hex, _)| hex).filter(|hex| near(*hex));
    hexes.fold(Rect::EMPTY, |place, hex| {
        place.union(Rect::from_center_half_size(
            centre(hex),
            Vec2::new(RADIUS, INNER_RADIUS),
        ))
    })
}

/// Pixels per unit of the board, when so many pixels are shared out over a place.
fn shared(pixels: f32, place: Rect) -> f32 {
    (pixels / (place.width() * place.height())).sqrt()
}

fn is_too_wide(place: Rect) -> bool {
    shared(WHOLE, place) < DETAIL || LARGEST / place.size().max_element() < DETAIL
}

fn sharpest(place: Rect) -> f32 {
    if is_too_wide(place) {
        shared(LARGE, place).min(LARGEST / place.size().max_element())
    } else {
        DETAIL
    }
}

/// What a map covers on the board.
pub fn whole(map: &Map) -> Rect {
    extent(map, |_| true)
}

/// Whether a map is too large to show every detail in a single picture.
pub fn is_large(map: &Map) -> bool {
    is_too_wide(whole(map))
}

/// Paints a part of a map with every detail.
pub fn paint_square(map: &Map, terrains: &BTreeMap<String, Terrain>, place: Rect) -> Picture {
    render(map, terrains, place, DETAIL, |_| true, &GO_ON)
}

/// Paints a map, or only a hexagon and its neighbours, exactly as the whole map would show them.
pub fn paint_around(map: &Map, terrains: &BTreeMap<String, Terrain>, only: Option<Hex>) -> Picture {
    let near = |hex: Hex| only.is_none_or(|only| only.distance(hex) <= 1);
    let place = extent(map, near);
    render(map, terrains, place, sharpest(place), near, &GO_ON)
}

/// Paints a part of a map, `width` pixels wide, to show it in small.
pub fn sample(map: &Map, terrains: &BTreeMap<String, Terrain>, place: Rect, width: f32) -> Picture {
    render(map, terrains, place, width / place.width(), |_| true, &GO_ON)
}

/// Paints the hexagons that are `near`, with `detail` pixels per unit of the board.
fn render(
    map: &Map,
    terrains: &BTreeMap<String, Terrain>,
    place: Rect,
    detail: f32,
    near: impl Fn(Hex) -> bool + Sync,
    stop: &AtomicBool,
) -> Picture {
    let size = (place.size() * detail).ceil();
    let (width, height) = (size.x as usize, size.y as usize);
    let painter = Painter::new(map, terrains, place);

    let mut pixels = vec![0; width * height * 4];
    let rows = height.div_ceil(THREADS * 16).max(1);
    // Bands shared out in turn, so that every thread gets its part of the woods.
    let mut shares: Vec<Vec<(usize, &mut [u8])>> = (0..THREADS).map(|_| Vec::new()).collect();
    for (band, part) in pixels.chunks_mut(rows * width * 4).enumerate() {
        shares[band % THREADS].push((band * rows, part));
    }
    std::thread::scope(|scope| {
        for share in shares {
            let (near, painter) = (&near, &painter);
            scope.spawn(move || {
                for (first, part) in share {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    for (number, pixel) in part.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let at = Vec2::new((number % width) as f32, (first + number / width) as f32) + 0.5;
                        let point = Vec2::new(place.min.x + at.x / detail, place.max.y - at.y / detail);
                        if near(hex_at(point))
                            && let Some(color) = painter.color(point)
                        {
                            let [red, green, blue] = (color * 255.0).to_array().map(|part| part as u8);
                            pixel.copy_from_slice(&[red, green, blue, 255]);
                        }
                    }
                }
            });
        }
    });
    Picture {
        width: width as u32,
        height: height as u32,
        pixels,
        place,
    }
}

impl Painter {
    fn new(map: &Map, terrains: &BTreeMap<String, Terrain>, place: Rect) -> Self {
        let color = |drawing| {
            terrains
                .values()
                .find(|terrain| terrain.drawing == drawing)
                .map_or(Vec3::splat(0.5), |terrain| {
                    Vec3::from_array(terrain.color.rgb.map(f32::from)) / 255.0
                })
        };
        let drawing = |hex| map.terrain(hex).and_then(|key| terrains[key].drawing);
        let around = place.inflate(6.0 * RADIUS);
        let cells = map
            .hexes()
            .map(|(hex, key)| {
                // Nothing that far shows here: large maps would be long to prepare.
                if !around.contains(centre(hex)) {
                    return Cell::default();
                }
                let drawing_here = terrains[key].drawing;
                Cell {
                    drawing: drawing_here,
                    level: map.level(hex).into(),
                    alike: hex
                        .neighbours()
                        .filter(|other| {
                            let own = family(drawing_here);
                            // Rivers and seas go on beyond the map.
                            let beyond = own == Some(Drawing::Water) && map.terrain(*other).is_none();
                            own.is_some() && (family(drawing(*other)) == own || beyond)
                        })
                        .map(centre)
                        .collect(),
                    road: if is_road(drawing_here) {
                        road(hex, map, terrains)
                    } else {
                        Vec::new()
                    },
                    things: worlds::things(hex, map, terrains),
                    near: 0,
                    flat: true,
                }
            })
            .collect();
        let mut painter = Self {
            cells,
            size: map.size(),
            crowns: Vec::new(),
            wood: ((0, 0), 1),
            grass: if map.arid { DUST } else { color(None) },
            arid: map.arid,
            world: map.world,
            hilly: map.is_hilly(),
            colors: DRAWINGS.map(|drawing| {
                let own = map.world.and_then(|world| worlds::tint(world, drawing));
                own.unwrap_or_else(|| color(Some(drawing)))
            }),
        };
        painter.look_around(map);
        // Trees just outside still spread their leaves and their shadow inside.
        painter.plant(place.inflate(20.0));
        painter
    }

    const fn tint(&self, drawing: Drawing) -> Vec3 {
        self.colors[drawing as usize]
    }

    /// Notes what is near each hexagon.
    fn look_around(&mut self, map: &Map) {
        for (place, (hex, _)) in map.hexes().enumerate() {
            let near = hex.neighbours().flat_map(|next| next.neighbours().chain([next]));
            let (mut families, mut flat) = (0, true);
            for cell in near.chain([hex]).filter_map(|hex| self.cell(hex)) {
                families |= family(cell.drawing).map_or(0, bit);
                flat &= cell.level <= 0.0;
            }
            (self.cells[place].near, self.cells[place].flat) = (families, flat);
        }
    }

    fn cell(&self, hex: Hex) -> Option<&Cell> {
        let (column, row) = to_grid(hex)?;
        let (width, height) = self.size;
        (column < width && row < height).then(|| &self.cells[row * width + column])
    }

    /// Whether a drawing may show at a point. Unknown beyond the map: it may.
    fn may_have(&self, point: Vec2, drawing: Drawing) -> bool {
        self.cell(hex_at(point))
            .is_none_or(|cell| cell.near & bit(drawing) != 0)
    }

    fn crown(&self, x: i32, y: i32) -> Option<&Crown> {
        let ((left, bottom), width) = self.wood;
        let column = usize::try_from(x - left).ok().filter(|column| *column < width)?;
        let row = usize::try_from(y - bottom).ok()?;
        self.crowns.get(row * width + column)?.as_ref()
    }

    /// Chooses where the trees stand.
    fn plant(&mut self, place: Rect) {
        let (from, to) = (
            (place.min / TREE_SPACING).floor(),
            (place.max / TREE_SPACING).ceil(),
        );
        let (from, to) = (from.as_ivec2(), to.as_ivec2());
        self.wood = ((from.x, from.y), (to.x - from.x + 1) as usize);
        for y in from.y..=to.y {
            for x in from.x..=to.x {
                let jitter = Vec2::new(hash(x, y, 1), hash(x, y, 2));
                let centre = (Vec2::new(x as f32, y as f32) + jitter) * TREE_SPACING;
                let woods = -self.outside(centre, Drawing::Trees, 33.0, 25.0, 17.0);
                let jungle = -self.outside(centre, Drawing::Jungle, 35.0, 31.0, 14.0);
                let (depth, wood) = if jungle > woods {
                    (jungle, Drawing::Jungle)
                } else {
                    (woods, Drawing::Trees)
                };
                // Smaller trees and bushes along the edge.
                self.crowns.push((depth > 0.0).then(|| Crown {
                    centre,
                    radius: (4.2 + depth * 0.25).min(6.4) + 2.4 * hash(x, y, 3),
                    tint: hash(x, y, 4),
                    wood,
                }));
            }
        }
    }

    /// Distance to an area with irregular edges, negative inside. Alike neighbours are joined.
    fn outside(&self, point: Vec2, drawing: Drawing, radius: f32, link: f32, wander: f32) -> f32 {
        if !self.may_have(point, drawing) {
            return f32::MAX;
        }
        let shift = Vec2::new(cloudy(point / 26.0, 11), cloudy(point / 26.0, 17)) - 0.5;
        let point = point + shift * 2.0 * wander;
        let mut nearest = f32::MAX;
        for (centre, cell) in self.around(point) {
            if family(cell.drawing) == Some(drawing) {
                nearest = nearest.min(point.distance(centre) - radius);
                for other in &cell.alike {
                    nearest = nearest.min(to_segment(point, centre, *other) - link);
                }
            }
        }
        nearest
    }

    /// The hexagon under a point and those around it.
    fn around(&self, point: Vec2) -> impl Iterator<Item = (Vec2, &Cell)> {
        let hex = hex_at(point);
        std::iter::once(hex)
            .chain(hex.neighbours())
            .filter_map(|hex| Some((centre(hex), self.cell(hex)?)))
    }

    fn color(&self, point: Vec2) -> Option<Vec3> {
        let hex = hex_at(point);
        let flat = self.cell(hex)?.flat;
        let mut color = self.meadow(point);
        color = self.sand(point, color);
        color = self.wheat(point, color);
        color = self.paddy(point, color);
        color = self.crags(point, color);
        color = self.hollows(point, hex, color);
        color = self.water(point, color);
        color = self.track(point, color);
        color = self.deck(point, color);
        color = self.yard(point, color);
        // Under the trees, the ground is dark.
        color *= 1.0 - 0.45 * fade(4.0, -6.0, self.outside(point, Drawing::Trees, 33.0, 25.0, 17.0));
        color *= 1.0 - 0.6 * fade(4.0, -6.0, self.outside(point, Drawing::Jungle, 35.0, 31.0, 14.0));
        let towards_sun = Vec2::new(SUN.x, SUN.y);
        if self.leaves(point + towards_sun * 6.0).is_some() || self.roof(point + towards_sun * 8.0).is_some()
        {
            color *= 0.55;
        }
        if let Some(roof) = self.roof(point) {
            color = roof;
        }
        if let Some(leaves) = self.leaves(point) {
            color = leaves;
        }
        color = self.gate(point, hex, color);
        let shade = self.thing(point + towards_sun * 7.0).is_some();
        color = self
            .thing(point)
            .unwrap_or(if shade { color * 0.6 } else { color });
        if self.hilly && !flat {
            color = self.relief(point, color);
        }
        if self.cell(hex)?.drawing == Some(Drawing::Void) {
            return Some(color);
        }
        Some(grid(point, hex, color).clamp(Vec3::ZERO, Vec3::ONE))
    }

    /// How high the ground is, in levels, without any step from one hexagon to the next.
    fn height(&self, point: Vec2) -> f32 {
        let (mut sum, mut weight) = (0.0, 0.0);
        for (centre, cell) in self.around(point) {
            // Nothing beyond the hexagons around weighs anything.
            let near = (1.0 - point.distance_squared(centre) / (4.0 * RADIUS * RADIUS)).max(0.0);
            sum += near.powi(3) * cell.level;
            weight += near.powi(3);
        }
        if weight > 0.0 { sum / weight } else { 0.0 }
    }

    /// Slopes in the light or in the shade, higher ground lighter, and contour lines.
    fn relief(&self, point: Vec2, under: Vec3) -> Vec3 {
        let step = 3.0;
        let here = self.height(point);
        let slope = Vec2::new(
            here - self.height(point + Vec2::X * step),
            here - self.height(point + Vec2::Y * step),
        ) / step;
        if here <= 0.0 {
            return under;
        }
        let facing = (slope * RELIEF).extend(1.0).normalize().dot(SUN).max(0.0) / SUN.z;
        let color = under * (0.25 + 0.75 * facing).clamp(0.45, 1.4) * (1.0 + 0.05 * here);
        // Between two levels, whatever the slope, the line is as wide.
        let far = ((here - 0.5) - (here - 0.5).round()).abs() / slope.length().max(0.001);
        color.lerp(CONTOUR, 0.6 * fade(1.8, 0.8, far))
    }

    fn meadow(&self, point: Vec2) -> Vec3 {
        if let Some(world) = self.world {
            return worlds::soil(world, point);
        }
        let dry = fade(0.5, 0.75, cloudy(point / 90.0, 21));
        let change = if self.arid {
            Vec3::new(1.05, 0.99, 0.92)
        } else {
            Vec3::new(1.14, 1.02, 0.88)
        };
        let color = self.grass.lerp(self.grass * change, dry);
        let patches = cloudy(point / 22.0, 22) - 0.5;
        let blades = smooth(point * Vec2::new(1.1, 0.7), 23) - 0.5;
        color * (1.0 + 0.24 * patches + 0.11 * blades)
    }

    fn sand(&self, point: Vec2, under: Vec3) -> Vec3 {
        let edge = self.outside(point, Drawing::Sand, 38.0, 36.0, 12.0);
        if edge > 6.0 {
            return under;
        }
        // Ripples left by the wind, on large dunes.
        let bend = 14.0 * cloudy(point / 60.0, 81);
        let ripples = ((point.dot(Vec2::from_angle(1.0)) + bend) * 0.9).sin();
        let dunes = cloudy(point / 45.0, 82) - cloudy((point + Vec2::new(-9.0, 9.0)) / 45.0, 82);
        let light = 1.0 + 0.045 * ripples + 1.5 * dunes + 0.08 * (smooth(point * 1.4, 83) - 0.5);
        under.lerp(self.tint(Drawing::Sand) * light, fade(6.0, -6.0, edge))
    }

    /// What opens in the ground of other worlds: craters, lava, crevasses, and the void around ships.
    fn hollows(&self, point: Vec2, hex: Hex, mut color: Vec3) -> Vec3 {
        if self.may_have(point, Drawing::Crater) {
            for (centre, cell) in self.around(point) {
                if cell.drawing == Some(Drawing::Crater) {
                    color *= worlds::crater(point - centre);
                }
            }
        }
        color = worlds::lava(
            point,
            self.outside(point, Drawing::Lava, 34.0, 30.0, 9.0),
            self.tint(Drawing::Lava),
            color,
        );
        color = worlds::chasm(
            point,
            |point| self.outside(point, Drawing::Chasm, 29.0, 29.0, 11.0),
            self.tint(Drawing::Chasm),
            color,
        );
        if self.cell(hex).and_then(|cell| cell.drawing) == Some(Drawing::Void) {
            color = worlds::stars(point, self.tint(Drawing::Void));
        }
        color
    }

    /// What stands on the ground of other worlds, or in ships.
    fn thing(&self, point: Vec2) -> Option<Vec3> {
        let around = self.around(point);
        let things = around.flat_map(|(_, cell)| cell.things.iter().map(|thing| (thing, cell.drawing)));
        let seen = things.filter_map(|(thing, drawing)| {
            let color = self.tint(drawing?);
            thing.seen_from_above(point, self.world, color)
        });
        // The highest hides the others.
        seen.max_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, color)| color)
    }

    /// Bare rocks, lit from the upper left.
    fn crags(&self, point: Vec2, under: Vec3) -> Vec3 {
        let edge = self.outside(point, Drawing::Rocks, 35.0, 31.0, 15.0);
        if edge > 5.0 {
            return under;
        }
        let height = |point: Vec2| {
            let broken = (cloudy(point / 13.0, 84) - 0.5).abs() * 2.0;
            11.0 * (1.0 - broken) + 4.0 * smooth(point / 3.5, 85)
        };
        let step = 1.2;
        let here = height(point);
        let slope = Vec2::new(
            here - height(point + Vec2::X * step),
            here - height(point + Vec2::Y * step),
        ) / step;
        let facing = slope.extend(1.0).normalize().dot(SUN).max(0.0);
        let light = 0.35 + 0.95 * facing + 0.12 * (smooth(point * 1.2, 86) - 0.5);
        under
            .lerp(under * 0.6, fade(5.0, 0.0, edge))
            .lerp(self.tint(Drawing::Rocks) * light, fade(1.0, -1.5, edge))
    }

    fn water(&self, point: Vec2, under: Vec3) -> Vec3 {
        let edge = self.outside(point, Drawing::Water, 30.0, 27.0, 9.0);
        if edge > 7.0 {
            return under;
        }
        let bank = under.lerp(self.tint(Drawing::Road) * 0.85, 0.7 * fade(7.0, 0.5, edge));
        // Deeper far from the land.
        let land = self
            .around(point)
            .filter(|(_, cell)| family(cell.drawing) != Some(Drawing::Water));
        let land = land
            .map(|(centre, _)| point.distance(centre))
            .fold(f32::MAX, f32::min);
        let deep = fade(48.0, 86.0, land);
        let waves = smooth(Vec2::new(point.x / 9.0, point.y / 2.6), 87) - 0.5;
        let glints = fade(0.72, 0.9, smooth(Vec2::new(point.x / 6.0, point.y / 1.7), 88));
        let light = 1.18 - 0.38 * deep + 0.12 * waves;
        let mut color = self.tint(Drawing::Water) * light + Vec3::splat(0.09 * glints);
        // Fords: the bottom shows, with stones.
        let shallow = self
            .around(point)
            .filter(|(_, cell)| cell.drawing == Some(Drawing::Ford))
            .map(|(centre, _)| fade(38.0, 20.0, point.distance(centre)))
            .fold(0.0, f32::max);
        if shallow > 0.0 {
            let stones = fade(0.62, 0.7, smooth(point / 3.2, 89));
            let bottom = self.tint(Drawing::Ford) * (0.95 + 0.3 * stones + 0.1 * waves);
            color = color.lerp(bottom, 0.85 * shallow);
        }
        bank.lerp(color, fade(0.8, -0.8, edge))
    }

    /// The stones of a bridge, over the road that it carries.
    fn deck(&self, point: Vec2, under: Vec3) -> Vec3 {
        let Some(cell) = self.cell(hex_at(point)) else {
            return under;
        };
        if cell.drawing != Some(Drawing::Bridge) {
            return under;
        }
        let far = cell.road.iter().map(|[from, to]| to_segment(point, *from, *to));
        let far = far.fold(f32::MAX, f32::min);
        if far > 14.0 {
            return under;
        }
        let stone = self.tint(Drawing::Bridge) * (0.9 + 0.25 * smooth(point / 2.4, 90));
        // The parapets stand out, and throw a shadow on the water.
        let wall = fade(1.9, 1.3, (far - 9.5).abs());
        under
            .lerp(Vec3::splat(0.08), 0.45 * fade(14.0, 11.0, far))
            .lerp(stone, fade(9.6, 9.0, far))
            .lerp(stone * 1.4, wall)
    }

    fn wheat(&self, point: Vec2, under: Vec3) -> Vec3 {
        let edge = self.outside(point, Drawing::Wheat, 38.0, 36.0, 5.0);
        if edge > 2.0 {
            return under;
        }
        let across = point.dot(Vec2::from_angle(0.35)) + 2.0 * cloudy(point / 30.0, 31);
        let rows = 0.5 + 0.5 * (across * 1.9).sin();
        let ears = smooth(point * 1.3, 32);
        let wind = cloudy(point / 18.0, 33) - 0.5;
        let light = 0.84 + 0.14 * rows + 0.14 * ears + 0.22 * wind - 0.2 * fade(-3.0, 0.5, edge);
        under.lerp(self.tint(Drawing::Wheat) * light, fade(1.5, -0.5, edge))
    }

    /// Flooded fields: small basins between dikes of earth, with rows of young rice.
    fn paddy(&self, point: Vec2, under: Vec3) -> Vec3 {
        let edge = self.outside(point, Drawing::Paddy, 38.0, 36.0, 6.0);
        if edge > 3.0 {
            return under;
        }
        let bend = Vec2::new(cloudy(point / 40.0, 91), cloudy(point / 40.0, 92)) - 0.5;
        let local = Vec2::from_angle(-0.25).rotate(point + 22.0 * bend);
        let basin = Vec2::new(46.0, 27.0);
        let row = (local.y / basin.y).floor();
        // Every other row is shifted, like bricks.
        let along = local.x / basin.x + 0.5 * row.rem_euclid(2.0);
        let near = Vec2::new((along - along.round()).abs() * basin.x, {
            let across = local.y / basin.y;
            (across - across.round()).abs() * basin.y
        });
        let dike = near.min_element().min(-edge);
        let number = (along.floor() as i32, row as i32);
        let sky = Vec3::new(0.5, 0.6, 0.6);
        let depth = hash(number.0, number.1, 93);
        let water = self.tint(Drawing::Paddy).lerp(sky, 0.25 + 0.4 * depth);
        let water = water * (0.92 + 0.16 * smooth(Vec2::new(point.x / 8.0, point.y / 3.0), 94));
        let rice = fade(0.35, 0.75, (local.x * 1.5).sin() * (local.y * 1.9).sin());
        let green = self.tint(Drawing::Paddy) * Vec3::new(0.8, 1.12, 0.6);
        let field = water.lerp(green, rice * (0.85 - 0.5 * depth));
        let earth = Vec3::new(0.36, 0.46, 0.2) * (0.85 + 0.35 * smooth(point / 2.6, 95));
        let ground = field
            .lerp(field * 0.6, fade(2.4, 1.2, dike))
            .lerp(earth, fade(1.3, 0.7, dike));
        under.lerp(ground, fade(3.0, 0.5, edge))
    }

    /// A ring of old stones around a whirl of light, that shines on the ground.
    fn gate(&self, point: Vec2, hex: Hex, under: Vec3) -> Vec3 {
        if self.cell(hex).and_then(|cell| cell.drawing) != Some(Drawing::Gate) {
            return under;
        }
        let local = point - centre(hex);
        let far = local.length();
        let turn = local.to_angle();
        let light = self.tint(Drawing::Gate);
        let ground = under.lerp(light, 0.5 * fade(47.0, 34.0, far));
        // Two arms that wind up towards the middle.
        let arms = 0.5 + 0.5 * (2.0 * turn + 0.32 * far + 3.0 * cloudy(point / 12.0, 111)).sin();
        let mist = cloudy(point / 7.0, 112);
        let whirl = light * (0.35 + 0.75 * arms * mist) + Vec3::splat(0.75 * fade(13.0, 0.0, far));
        let blocks = turn * 14.0 / std::f32::consts::TAU;
        let joint = fade(0.03, 0.08, (blocks - blocks.round()).abs());
        let towards_sun = local.normalize_or_zero().dot(Vec2::new(SUN.x, SUN.y));
        let round = 1.0 + 0.5 * towards_sun * (far - 31.0) / 5.0;
        let stone = Vec3::new(0.56, 0.54, 0.5) * round * (0.75 + 0.4 * smooth(point / 2.2, 113));
        ground
            .lerp(stone * (0.45 + 0.55 * joint), fade(36.4, 35.6, far))
            .lerp(whirl, fade(26.4, 25.6, far))
    }

    fn track(&self, point: Vec2, under: Vec3) -> Vec3 {
        let mut far = f32::MAX;
        for (_, cell) in self.around(point) {
            for [from, to] in &cell.road {
                far = far.min(to_segment(point, *from, *to));
            }
        }
        if far > 16.0 {
            return under;
        }
        let far = far + 2.4 * (smooth(point / 5.0, 41) - 0.5);
        // Dirt would not show on dust: old tarmac there.
        let color = if self.arid {
            TARMAC
        } else {
            self.tint(Drawing::Road)
        };
        let dirt = color * (0.88 + 0.24 * cloudy(point / 7.0, 42));
        // Two wheel tracks, and some grass between them.
        let wheels = fade(1.8, 0.4, (far - 4.0).abs());
        let worn = dirt * (1.0 - 0.16 * wheels);
        let middle = fade(2.4, 0.4, far) * fade(0.4, 0.7, smooth(point / 6.0, 43));
        let surface = worn.lerp(under, 0.55 * middle);
        under
            .lerp(dirt * 0.78, 0.6 * fade(12.0, 8.0, far))
            .lerp(surface, fade(9.0, 7.4, far))
    }

    /// Beaten earth around the houses.
    fn yard(&self, point: Vec2, under: Vec3) -> Vec3 {
        let edge = self
            .outside(point, Drawing::House, 28.0, 14.0, 12.0)
            .min(self.outside(point, Drawing::Hut, 30.0, 16.0, 12.0));
        if edge > 5.0 {
            return under;
        }
        let earth = self.tint(Drawing::Road) * (0.8 + 0.25 * cloudy(point / 6.0, 51));
        under.lerp(earth, 0.8 * fade(5.0, -7.0, edge))
    }

    fn leaves(&self, point: Vec2) -> Option<Vec3> {
        if !self.may_have(point, Drawing::Trees) && !self.may_have(point, Drawing::Jungle) {
            return None;
        }
        let cell = (point / TREE_SPACING).floor();
        let ragged = 1.0 + 0.5 * (smooth(point * 0.55, 61) - 0.5);
        let mut top: Option<(f32, Vec2, Crown)> = None;
        for x in -1..=1 {
            for y in -1..=1 {
                let Some(crown) = self.crown(cell.x as i32 + x, cell.y as i32 + y) else {
                    continue;
                };
                let mut offset = (point - crown.centre) * ragged / crown.radius;
                if crown.is_palm() {
                    // Fronds all around the trunk.
                    let turn = offset.to_angle() * 4.0 + 9.0 * crown.tint;
                    offset *= 0.75 + 0.9 * turn.sin().abs().powf(1.5);
                }
                let height = (1.0 - offset.length_squared()).max(0.0).sqrt() * crown.radius + crown.tint;
                if offset.length_squared() < 1.0 && top.is_none_or(|(highest, ..)| height > highest) {
                    top = Some((height, offset, *crown));
                }
            }
        }
        let (_, offset, crown) = top?;
        // Clumps of leaves break the roundness.
        let clumps = Vec2::new(smooth(point * 0.6, 62), smooth(point * 0.6, 63)) - 0.5;
        let slope = offset * 0.9 + clumps * 1.1;
        let facing = slope
            .extend(1.0 - 0.5 * offset.length_squared())
            .normalize()
            .dot(SUN);
        let light = 0.42 + 0.85 * facing.max(0.0) + 0.3 * (smooth(point * 1.5, 64) - 0.5);
        let hue = Vec3::new(0.86, 0.92, 0.9).lerp(Vec3::new(1.2, 1.1, 0.95), crown.tint);
        let light = if crown.is_palm() { light * 1.3 } else { light };
        Some(self.tint(crown.wood) * hue * light)
    }

    /// Three huts with roofs of straw, each one turned its own way.
    fn thatch(&self, point: Vec2, hex: Hex) -> Option<Vec3> {
        for Hut { at, lie, half } in huts(hex) {
            let local = Vec2::new(lie.x, -lie.y).rotate(point - at);
            let ragged = 0.9 * (smooth(point * 1.8, 106) - 0.5);
            let half = half + ragged;
            let Some((height, down)) = slope(local, half, false) else {
                continue;
            };
            let facing = lie.rotate(down) * 0.8;
            let facing = facing.extend(1.0).normalize().dot(SUN).max(0.0);
            // The straw runs down the slope.
            let straw = smooth(Vec2::new(local.x * 1.9, local.y * 0.35), 107);
            let mut light = (0.42 + 0.75 * facing) * (0.78 + 0.42 * straw);
            light *= 1.0 - 0.5 * fade(1.2, 0.2, height);
            light *= 1.0 + 0.25 * fade(1.3, 0.4, half.y - height);
            return Some(self.tint(Drawing::Hut) * light);
        }
        None
    }

    fn roof(&self, point: Vec2) -> Option<Vec3> {
        let hex = hex_at(point);
        match self.cell(hex)?.drawing {
            Some(Drawing::House) if self.arid => return mud_house(point, hex),
            Some(Drawing::House) => {}
            Some(Drawing::Hut) => return self.thatch(point, hex),
            _ => return None,
        }
        let House {
            turn,
            main,
            wing,
            wing_at,
            winged,
        } = House::of(hex);
        let local = Vec2::new(turn.x, -turn.y).rotate(point - centre(hex));
        let (height, down) = slope(local, main, false)
            .into_iter()
            .chain(slope(local - wing_at, wing, true).filter(|_| winged))
            .max_by(|a, b| a.0.total_cmp(&b.0))?;

        let along = local.dot(down.perp());
        let row = (height / 2.1).floor();
        let shingle = hash((along / 1.7 + 0.5 * (row % 2.0)).floor() as i32, row as i32, 76);
        let joint = fade(0.0, 0.35, (height / 2.1).fract());
        let facing = (turn.rotate(down) * 0.75)
            .extend(1.0)
            .normalize()
            .dot(SUN)
            .max(0.0);
        let mut light = (0.4 + 0.78 * facing) * (0.86 + 0.2 * shingle) * (0.8 + 0.2 * joint);
        light *= 0.88 + 0.24 * cloudy(point / 9.0, 77);
        light *= 1.0 - 0.6 * fade(1.1, 0.3, height);

        // The chimney, on the main ridge.
        let stack = (local - Vec2::new(-wing_at.x * 0.6, 2.5)).abs();
        if stack.max_element() < 2.6 {
            let brick = Vec3::new(0.5, 0.42, 0.37);
            return Some(if stack.max_element() < 1.3 {
                brick * 0.25
            } else {
                brick * 1.25
            });
        }
        Some(self.tint(Drawing::House) * light)
    }
}

impl Crown {
    /// Some trees of the jungle are palms.
    fn is_palm(&self) -> bool {
        self.wood == Drawing::Jungle && self.tint > 0.8
    }
}

/// Rooms with flat roofs on two sides of a yard, and a wall around.
fn mud_house(point: Vec2, hex: Hex) -> Option<Vec3> {
    let Rooms {
        turn,
        flipped,
        half,
        inner,
    } = Rooms::of(hex);
    let mut local = Vec2::new(turn.x, -turn.y).rotate(point - centre(hex));
    if flipped {
        local.x = -local.x;
    }
    let wall = (half - local.abs()).min_element() + 0.8 * (smooth(point / 3.0, 115) - 0.5);
    if wall < 0.0 {
        return None;
    }
    // How far inside the rooms, along the top and one side.
    let rooms = (local.y - inner.y).max(local.x - inner.x);
    if rooms < 0.0 && wall > 2.6 {
        return None;
    }
    let earth = 0.9 + 0.22 * cloudy(point / 7.0, 117) + 0.08 * (smooth(point * 1.6, 118) - 0.5);
    let rim = if rooms < 0.0 { wall } else { wall.min(rooms) };
    // The parapet stands out over the roof.
    let light = earth * (1.0 + 0.2 * fade(2.6, 1.8, rim) - 0.14 * fade(1.6, 0.0, (rim - 3.4).abs()));
    Some(MUD * light)
}

/// Height on a gabled roof and the way down its slope, or `None` outside.
fn slope(point: Vec2, half: Vec2, upright: bool) -> Option<(f32, Vec2)> {
    let far = half - point.abs();
    if far.min_element() < 0.0 {
        return None;
    }
    // Upright: the ridge follows the other direction.
    Some(if upright {
        (far.x, Vec2::X * point.x.signum())
    } else {
        (far.y, Vec2::Y * point.y.signum())
    })
}

/// Thin lines between the hexagons and a dot in their middle.
fn grid(point: Vec2, hex: Hex, color: Vec3) -> Vec3 {
    let offset = point - centre(hex);
    let across = (0..3u8)
        .map(|side| {
            offset
                .dot(Vec2::from_angle((f32::from(side) + 0.5) * FRAC_PI_3))
                .abs()
        })
        .fold(0.0, f32::max);
    let line = fade(1.1, 0.4, INNER_RADIUS - across);
    let dot = fade(1.7, 1.1, offset.length());
    color
        .lerp(Vec3::new(0.08, 0.09, 0.05), 0.62 * line)
        .lerp(Vec3::ONE, 0.75 * dot)
}

/// The neighbouring roads.
fn roads(hex: Hex, map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<Hex> {
    hex.neighbours()
        .filter(|other| {
            map.terrain(*other)
                .is_some_and(|key| is_road(terrains[key].drawing))
        })
        .collect()
}

/// The neighbouring roads that a road joins.
///
/// Three roads touching each other would draw a triangle: they only meet in the busiest one.
fn joined_roads(hex: Hex, map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<Hex> {
    let rank = |hex: Hex| (roads(hex, map, terrains).len(), hex.r, hex.q);
    let near = roads(hex, map, terrains);
    near.iter()
        .copied()
        .filter(|other| {
            !near.iter().any(|third| {
                third.distance(*other) == 1 && rank(*third) > rank(hex) && rank(*third) > rank(*other)
            })
        })
        .collect()
}

/// The pieces of road of a hexagon.
pub fn road(hex: Hex, map: &Map, terrains: &BTreeMap<String, Terrain>) -> Vec<[Vec2; 2]> {
    let at = centre(hex);
    // From the centre to the sides crossed.
    let mut sides: Vec<Vec2> = joined_roads(hex, map, terrains)
        .into_iter()
        .map(|other| (centre(other) - at) / 2.0)
        .collect();
    // A road that ends on the edge of the map leaves it.
    if let [only] = sides[..]
        && map.terrain(hex_at(at - only * 2.0)).is_none()
    {
        sides.push(-only);
    }
    if let [from, to] = sides[..] {
        // A curve from one side to the other, drawn towards the centre.
        let curve = |step: u8| {
            let t = f32::from(step) / 8.0;
            at + from * (1.0 - t).powi(2) + to * t.powi(2)
        };
        (0..8).map(|step| [curve(step), curve(step + 1)]).collect()
    } else {
        sides.iter().map(|side| [at, at + *side]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::data::GameData;
    use lisiere_rules::map::{parse_position, position_name};
    use std::path::Path;

    fn data() -> GameData {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data folder")
    }

    #[test]
    fn dry_countries_have_neither_grass_nor_tiles() {
        let data = data();
        let mut map = data.maps["village"].clone();
        let green = |map: &Map| {
            let picture = sketch(map, &data.terrains);
            let pixels = picture.pixels.chunks(4);
            pixels.filter(|pixel| pixel[3] > 0 && pixel[1] > pixel[0]).count()
        };
        let before = green(&map);
        map.arid = true;
        assert!(green(&map) * 2 < before, "only the trees stay green");
    }

    #[test]
    fn the_crossroads_has_no_triangle() {
        let data = data();
        let joined = |text| {
            let hex = parse_position(text).expect(text);
            let mut names: Vec<_> = joined_roads(hex, &data.maps["farm"], &data.terrains)
                .into_iter()
                .filter_map(position_name)
                .collect();
            names.sort();
            names
        };
        assert_eq!(joined("H6"), ["G6", "H5", "H7", "I6"]);
        assert_eq!(joined("H5"), ["H4", "H6"]);
        assert_eq!(joined("G6"), ["F6", "H6"]);
        assert_eq!(joined("A6"), ["B6"]);
    }

    #[test]
    fn drawings_are_in_order() {
        for (rank, drawing) in DRAWINGS.into_iter().enumerate() {
            assert_eq!(drawing as usize, rank);
        }
    }

    #[test]
    fn a_changed_hexagon_blends_into_the_map() {
        let data = data();
        let map = &data.maps["crossing"];
        for position in ["U9", "S4"] {
            let hex = parse_position(position).expect(position);
            let patch = paint_around(map, &data.terrains, Some(hex));
            let whole = Painter::new(map, &data.terrains, Rect::new(-50.0, -1700.0, 1700.0, 50.0));
            let detail = patch.width as f32 / patch.place.width();
            let mut seen = 0;
            for (number, pixel) in patch.pixels.as_chunks::<4>().0.iter().enumerate().step_by(7) {
                let (column, row) = (number as u32 % patch.width, number as u32 / patch.width);
                let at = (Vec2::new(column as f32, row as f32) + 0.5) / detail;
                let point = Vec2::new(patch.place.min.x + at.x, patch.place.max.y - at.y);
                if pixel[3] == 0 {
                    continue;
                }
                assert!(hex_at(point).distance(hex) <= 1);
                let color = whole.color(point).expect("on the map") * 255.0;
                let far = color
                    .to_array()
                    .into_iter()
                    .zip(pixel)
                    .map(|(one, other)| (one - f32::from(*other)).abs());
                assert!(far.fold(0.0, f32::max) < 12.0, "{position} {point}");
                seen += 1;
            }
            assert!(seen > 1000);
        }
    }

    #[test]
    fn each_terrain_is_painted_in_its_place() {
        let data = data();
        let map = &data.maps["farm"];
        let painter = Painter::new(map, &data.terrains, Rect::new(-50.0, -900.0, 1100.0, 50.0));
        for (hex, key) in map.hexes() {
            let at = centre(hex) + Vec2::new(3.0, 3.0);
            assert!(painter.color(at).is_some());
            assert_eq!(painter.roof(at).is_some(), key == "house", "{key}");
            if key != "wood" {
                assert!(painter.leaves(at).is_none(), "a tree on {key}");
            }
        }
        assert!(painter.color(Vec2::new(-60.0, 0.0)).is_none());
    }

    /// Writes a hexagon of every terrain and its neighbours as raw pictures, for `scripts/livret.py`:
    /// `LISIERE_TERRAINS=<folder> cargo test -p lisiere -- --ignored every_terrain`. The first eight
    /// bytes of each are its width and its height.
    #[test]
    #[ignore = "writes files, for the booklet of the rules"]
    fn every_terrain_can_be_painted() {
        let target = std::env::var_os("LISIERE_TERRAINS").map(std::path::PathBuf::from);
        let data = data();
        let mut map = data.maps["farm"].clone();
        let (middle, hexes) = (
            Hex::new(3, 2),
            map.hexes().map(|(hex, _)| hex).collect::<Vec<_>>(),
        );
        for key in data.terrains.keys() {
            // Each one where the battles show it.
            map.world = match key.as_str() {
                "crater" | "dome" => Some(World::Moon),
                "chasm" | "crystal" => Some(World::Ice),
                "lava" => Some(World::Fire),
                "mushroom" => Some(World::Mauve),
                "spire" | "eggs" => Some(World::Hive),
                "bulkhead" | "door" | "gear" | "void" => Some(World::Ship),
                _ => None,
            };
            for hex in &hexes {
                let on_road = hex.q == middle.q;
                let around = match key.as_str() {
                    "road" | "bulkhead" | "door" if !on_road => "open",
                    "door" if *hex != middle => "bulkhead",
                    "bridge" | "ford" if *hex != middle => {
                        if on_road {
                            "road"
                        } else {
                            "water"
                        }
                    }
                    "house" | "hut" | "dome" if hex.distance(middle) == 1 && hex.q > middle.q => "open",
                    "gate" if *hex != middle => "open",
                    _ => key.as_str(),
                };
                map.set_terrain(*hex, around, &data.terrains);
                map.set_level(*hex, 0);
            }
            let picture = paint_around(&map, &data.terrains, Some(middle));
            assert!(picture.pixels.iter().any(|value| *value > 0), "{key}");
            if let Some(target) = &target {
                let mut bytes = [picture.width.to_le_bytes(), picture.height.to_le_bytes()].concat();
                bytes.extend(picture.pixels);
                std::fs::write(target.join(format!("{key}.rgba")), bytes).expect("a folder to write in");
            }
        }
    }
}
