//! Paints the picture behind the menu: dawn at the edge of a wood.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::thread;

use bevy::math::{Vec2, Vec3};

use crate::noise::{cloudy, fade, hash, smooth, to_segment};

/// Size of the picture, in pixels.
pub const WIDTH: u32 = 1600;
pub const HEIGHT: u32 = 1000;
/// Bands painted at the same time.
const PAINTERS: u32 = 4;
/// Side of the squares that sort the strokes of a sheet.
const SQUARE: f32 = 12.0;

const SUN: Vec2 = Vec2::new(1010.0, 455.0);
const DARK: Vec3 = Vec3::new(0.055, 0.06, 0.065);
const GLOW: Vec3 = Vec3::new(1.0, 0.74, 0.42);
const HAZE: Vec3 = Vec3::new(0.8, 0.56, 0.46);
const LEAF: Vec3 = Vec3::new(0.04, 0.055, 0.04);
const LIT_LEAF: Vec3 = Vec3::new(0.46, 0.38, 0.12);

/// Lines of hills in the haze, from the farthest: height of the foot, of the relief, width, seed, colour.
const HILLS: [(f32, f32, f32, u32, Vec3); 3] = [
    (432.0, 46.0, 420.0, 3, Vec3::new(0.69, 0.5, 0.46)),
    (425.0, 70.0, 260.0, 5, Vec3::new(0.56, 0.42, 0.42)),
    (400.0, 55.0, 170.0, 9, Vec3::new(0.38, 0.31, 0.33)),
];

/// Where the tank stands, and how much it leans down the slope: cosine and sine.
const TANK: Vec2 = Vec2::new(1140.0, 306.0);
const TILT: Vec2 = Vec2::new(0.9972, 0.0746);
const TANK_SCALE: f32 = 1.2;

/// The picture: red, green, blue and opacity, from the top left corner.
pub fn paint() -> Vec<u8> {
    let scene = Scene::new();
    let share = HEIGHT / PAINTERS;
    let band = |number: u32| -> Vec<u8> {
        let rows = number * share..(number + 1) * share;
        let points = rows.flat_map(|row| (0..WIDTH).map(move |column| (column, row)));
        points
            .flat_map(|(column, row)| {
                let point = Vec2::new(column as f32 + 0.5, (HEIGHT - row) as f32 - 0.5);
                let color = scene.look(point).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
                [color.x as u8, color.y as u8, color.z as u8, 255]
            })
            .collect()
    };
    thread::scope(|scope| {
        let painters: Vec<_> = (0..PAINTERS)
            .map(|number| scope.spawn(move || band(number)))
            .collect();
        let bands = painters.into_iter();
        bands
            .flat_map(|painter| painter.join().unwrap_or_default())
            .collect()
    })
}

/// A stroke of the brush: two ends, their half widths and a colour.
#[derive(Debug, Clone, Copy)]
struct Stroke {
    from: Vec2,
    to: Vec2,
    thick: (f32, f32),
    color: Vec3,
}

impl Stroke {
    fn dot(at: Vec2, radius: f32, color: Vec3) -> Self {
        let thick = (radius, radius);
        Self {
            from: at,
            to: at,
            thick,
            color,
        }
    }

    /// Distance to the stroke, negative inside.
    fn far(&self, point: Vec2) -> f32 {
        let along = self.to - self.from;
        let t = ((point - self.from).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
        point.distance(self.from + along * t) - (self.thick.0 + (self.thick.1 - self.thick.0) * t)
    }
}

/// Strokes sorted into squares, to find quickly those near a point.
#[derive(Debug)]
struct Sheet {
    strokes: Vec<Stroke>,
    squares: Vec<Vec<u32>>,
}

impl Sheet {
    fn new(strokes: Vec<Stroke>) -> Self {
        let (across, up) = (
            WIDTH.div_ceil(SQUARE as u32) as i32,
            HEIGHT.div_ceil(SQUARE as u32) as i32,
        );
        let mut squares = vec![Vec::new(); (across * up) as usize];
        for (number, stroke) in strokes.iter().enumerate() {
            let reach = stroke.thick.0.max(stroke.thick.1) + 1.0;
            let low = ((stroke.from.min(stroke.to) - reach) / SQUARE).floor();
            let high = ((stroke.from.max(stroke.to) + reach) / SQUARE).floor();
            for row in (low.y as i32).max(0)..=(high.y as i32).min(up - 1) {
                for column in (low.x as i32).max(0)..=(high.x as i32).min(across - 1) {
                    if let Some(square) = squares.get_mut((row * across + column) as usize) {
                        square.push(number as u32);
                    }
                }
            }
        }
        Self { strokes, squares }
    }

    fn near(&self, point: Vec2) -> impl Iterator<Item = &Stroke> {
        let across = WIDTH.div_ceil(SQUARE as u32) as usize;
        let inside = point.x >= 0.0 && point.x < WIDTH as f32 && point.y >= 0.0;
        let square = (point.y / SQUARE) as usize * across + (point.x / SQUARE) as usize;
        let numbers = self.squares.get(square).filter(|_| inside);
        numbers
            .into_iter()
            .flatten()
            .filter_map(|number| self.strokes.get(*number as usize))
    }

    /// Lays the strokes over a colour, the first ones under the others.
    fn over(&self, point: Vec2, under: Vec3) -> Vec3 {
        self.near(point).fold(under, |color, stroke| {
            color.lerp(stroke.color, fade(0.7, -0.7, stroke.far(point)))
        })
    }

    /// Distance to the nearest stroke, negative inside.
    fn far(&self, point: Vec2) -> f32 {
        let strokes = self.near(point);
        strokes.map(|stroke| stroke.far(point)).fold(f32::MAX, f32::min)
    }
}

/// Throws the same numbers at every launch.
#[derive(Debug)]
struct Dice(u32, i32);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.1 += 1;
        hash(self.1, 7, self.0)
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }
}

/// The lines of the land above one column of the picture.
#[derive(Debug, Clone, Copy)]
struct Relief {
    ridges: [f32; 3],
    crowns: f32,
    meadow: f32,
    crest: f32,
}

/// Everything prepared once: the land, column by column, and what is drawn stroke by stroke.
#[derive(Debug)]
struct Scene {
    land: Vec<Relief>,
    distant: Sheet,
    column: Sheet,
    ears: Sheet,
    wood: Sheet,
}

impl Scene {
    fn new() -> Self {
        let land = |column: u32| {
            let x = column as f32 + 0.5;
            let crowns = 388.0
                + 26.0 * smooth(Vec2::new(x / 60.0, 0.0), 14)
                + 15.0 * cloudy(Vec2::new(x / 13.0, 0.0), 15);
            let ridges = [0, 1, 2].map(|number| ridge(x, number));
            Relief {
                ridges,
                crowns,
                meadow: meadow(x),
                crest: crest_at(x) + 5.0 * smooth(Vec2::new(x / 30.0, 0.0), 8),
            }
        };
        Self {
            land: (0..WIDTH).map(land).collect(),
            distant: Sheet::new(distant()),
            column: Sheet::new(column()),
            ears: Sheet::new(ears()),
            wood: Sheet::new(wood()),
        }
    }

    /// The colour at a point, `y` up. From the farthest to the nearest.
    fn look(&self, point: Vec2) -> Vec3 {
        let Some(land) = self.land.get(point.x as usize) else {
            return Vec3::ZERO;
        };
        let near_sun = (-point.distance(SUN) / 380.0).exp();
        let mut color = Vec3::ZERO;
        // The field hides what is behind it.
        if point.y > land.crest - 12.0 {
            color = self.distant.over(point, backdrop(point, near_sun, land));
            // Dust in the light, then a tank and men in file behind it, against the light.
            if point.y < land.crest + 60.0 {
                let dust = cloudy(point / Vec2::new(70.0, 22.0), 31) * fade(160.0, 520.0, point.x);
                color = color.lerp(
                    HAZE.lerp(GLOW, 0.6),
                    0.4 * dust * fade(land.crest + 60.0, land.crest, point.y),
                );
            }
            // The engine smokes a little.
            let behind = aboard(point) - Vec2::new(-84.0, 33.0);
            let around = (behind / Vec2::new(45.0, 22.0) + Vec2::new(0.5, -0.4)).length();
            let fumes = cloudy(behind / Vec2::new(16.0, 9.0), 33) * fade(1.0, 0.2, around);
            color = color.lerp(Vec3::new(0.3, 0.26, 0.27), 0.5 * fumes);
            let rim = 0.3 + 0.7 * near_sun;
            color = against(color, DARK, rim, point, |point| self.marching(point));
            color = color.lerp(Vec3::new(0.14, 0.12, 0.11), 0.6 * rims(aboard(point)));
        }
        if point.y < land.crest + 9.0 {
            color = self.field(point, land.crest, near_sun, color);
        }
        let color = self.ears.over(point, color);
        let color = self.wood.over(point, trunks(point, thicket(point, color)));
        // Darker towards the corners, with the grain of a print.
        let from_middle = (point - Vec2::new(850.0, 480.0)) / Vec2::new(1150.0, 800.0);
        let grain = hash(point.x as i32, point.y as i32, 77) - 0.5;
        color * (1.0 - 0.45 * from_middle.length_squared()) + Vec3::splat(0.022 * grain)
    }

    /// Distance to the tank and to the men who follow it, negative inside.
    fn marching(&self, point: Vec2) -> f32 {
        let local = aboard(point);
        let near = local.x.abs() < 120.0 && local.y > -6.0 && local.y < 112.0;
        let tank = if near { tank(local) * TANK_SCALE } else { f32::MAX };
        tank.min(self.column.far(point))
    }

    /// The wheat, golden where the light grazes it, with the ruts the tank left.
    fn field(&self, point: Vec2, crest: f32, near_sun: f32, under: Vec3) -> Vec3 {
        let spike = |wide: f32, seed: u32| {
            let place = point.x / wide;
            hash(place.floor() as i32, 3, seed) * (1.0 - 2.0 * (place.fract() - 0.5).abs())
        };
        let top = crest - 2.0 + 10.0 * spike(3.0, 40).max(0.8 * spike(4.3, 44));
        if point.y > top + 1.0 {
            return under;
        }
        let down = (crest - point.y).max(0.0);
        let near = (down / crest).min(1.0);
        let gold = Vec3::new(0.72, 0.46, 0.2).lerp(GLOW, 0.5 * near_sun);
        let earth = Vec3::new(0.1, 0.085, 0.07);
        let mut wheat = gold.lerp(earth, (0.22 + 0.8 * near).min(0.88));

        // Rows that meet under the sun, waves of wind and the grain of the stalks.
        let (fan, deep) = ((point.x - SUN.x) / (down + 90.0), (down + 12.0).ln());
        let wander = cloudy(Vec2::new(fan * 3.0, deep * 2.0), 43);
        let row = (fan * 110.0 + 3.0 * wander).cos() * fade(3.5, 1.5, fan.abs());
        let waves = cloudy(Vec2::new(fan * 7.0, deep * 6.0), 41);
        let grain = hash(
            point.x as i32,
            (point.y / 3.0) as i32 + (7.0 * hash(point.x as i32, 0, 46)) as i32,
            42,
        ) - 0.5;
        wheat *= 0.7 + 0.5 * waves + 0.1 * row + 0.14 * grain;

        // Two ruts climb from the foreground and turn along the crest.
        let run = down / 320.0;
        let middle = 640.0 + 490.0 * run.powf(0.55);
        let slant = (1.0 + (0.84 * run.max(0.004).powf(-0.45)).powi(2)).sqrt();
        let from_rut = (((point.x - middle) / slant).abs() - 3.0 - 52.0 * run).abs();
        let wide = 1.0 + 13.0 * run;
        let rut = fade(wide + 1.0, wide - 1.0, from_rut) * fade(0.02, 0.12, run);
        let cleats = 0.8 + 0.2 * (deep * 60.0).cos() * fade(0.3, 0.6, run);
        wheat = wheat.lerp(earth.lerp(gold, 0.12) * cleats, 0.75 * rut);
        wheat += gold * 0.14 * fade(wide + 5.0, wide, from_rut) * (1.0 - rut) * fade(0.05, 0.2, run);

        // Long shadows of the column, thrown towards us.
        if down < 150.0 && point.x > 480.0 && point.x < 1420.0 {
            let source = SUN.x + (point.x - SUN.x) * 170.0 / (170.0 + down);
            let high = Vec2::new(source, crest_at(source) + 2.0 + 0.42 * down);
            let shadow = fade(1.0 + 0.04 * down, -1.0, self.marching(high));
            wheat *= 1.0 - 0.36 * shadow * fade(150.0, 30.0, down);
        }
        wheat += GLOW * 0.28 * fade(24.0, 0.0, down) * (0.35 + 0.65 * near_sun);
        under.lerp(wheat, fade(top + 1.0, top - 1.0, point.y))
    }
}

/// A dark shape against the light: the edge that faces the sun catches it.
fn against(under: Vec3, body: Vec3, light: f32, point: Vec2, shape: impl Fn(Vec2) -> f32) -> Vec3 {
    let far = shape(point);
    if far > 1.0 {
        return under;
    }
    let toward = (SUN - point).normalize_or_zero() * 2.0;
    let rim = fade(-2.6, -0.2, far) * fade(0.6, 1.8, shape(point + toward) - far);
    under.lerp(body.lerp(GLOW, 0.85 * rim * light), fade(0.8, -0.8, far))
}

/// Distance to the edge of a shape with straight sides, negative inside. The corners: `x`, `y`, and so on.
fn outline(point: Vec2, corners: &[f32]) -> f32 {
    let corners = corners.as_chunks::<2>().0.iter().map(|&[x, y]| Vec2::new(x, y));
    let (mut near, mut inside) = (f32::MAX, false);
    for (from, to) in corners.clone().zip(corners.cycle().skip(1)) {
        near = near.min(to_segment(point, from, to));
        let crossing = from.x + (point.y - from.y) / (to.y - from.y) * (to.x - from.x);
        inside ^= (from.y > point.y) != (to.y > point.y) && point.x < crossing;
    }
    if inside { -near } else { near }
}

/// The sky, the smoke, the hills, the farm: all that the field does not hide.
fn backdrop(point: Vec2, near_sun: f32, land: &Relief) -> Vec3 {
    // The nearest hills hide the bottom of the sky.
    let mut color = if point.y > 398.0 {
        smoke(point, sky(point))
    } else {
        Vec3::ZERO
    };
    let haze = HAZE.lerp(GLOW, 0.5 * near_sun);
    for (ridge, hill) in land.ridges.into_iter().zip(HILLS) {
        // Mist lies in the hollows.
        let low = fade(0.0, 50.0, ridge - point.y);
        let tint = hill.4.lerp(GLOW, 0.45 * near_sun).lerp(haze, 0.45 * low);
        color = color.lerp(tint, fade(ridge + 1.0, ridge - 1.0, point.y));
    }
    if point.y < 440.0 {
        // A distant wood, its foot in the mist.
        let wood = Vec3::new(0.2, 0.18, 0.19).lerp(GLOW, 0.22 * near_sun);
        color = color.lerp(wood, fade(land.crowns + 1.5, land.crowns - 1.5, point.y));
        let wisps = cloudy(point / Vec2::new(190.0, 16.0), 17);
        let mist = fade(404.0, 352.0, point.y + 30.0 * (wisps - 0.5)) * (0.55 + 0.4 * wisps);
        color = color.lerp(haze, mist);
    }
    color = farm(point, color, near_sun);
    // A meadow between the farm and the wheat.
    let grass = Vec3::new(0.36, 0.28, 0.22).lerp(haze, 0.5 * fade(14.0, 0.0, land.meadow - point.y));
    color.lerp(grass, fade(land.meadow + 1.0, land.meadow - 1.0, point.y))
}

fn sky(point: Vec2) -> Vec3 {
    let up = ((point.y - 400.0) / 600.0).clamp(0.0, 1.0);
    let low = Vec3::new(0.98, 0.68, 0.4);
    let middle = Vec3::new(0.72, 0.47, 0.42);
    let high = Vec3::new(0.2, 0.25, 0.35);
    let mut color = low
        .lerp(middle, fade(0.0, 0.42, up))
        .lerp(high, fade(0.25, 1.0, up));
    let far = point.distance(SUN);
    // Rays fan out from the sun.
    let rays = cloudy(Vec2::new((point - SUN).to_angle() * 6.0, 0.5), 66);
    color += GLOW * 0.1 * fade(0.45, 0.8, rays) * (-far / 380.0).exp() * fade(40.0, 160.0, far);
    // Thin veils high up, then long clouds lit from below. The sky stays quiet behind the title.
    let quiet = 1.0 - 0.8 * fade(980.0, 1100.0, point.x) * fade(730.0, 800.0, point.y);
    let veil = cloudy(Vec2::new(point.x / 420.0 + point.y / 700.0, point.y / 24.0), 63);
    let pink = Vec3::new(0.86, 0.55, 0.5);
    color = color.lerp(pink, 0.3 * fade(0.52, 0.8, veil) * fade(0.2, 0.55, up) * quiet);
    let place = Vec2::new(point.x / 260.0, point.y / 62.0);
    let frayed = 0.1 * (cloudy(point / Vec2::new(38.0, 13.0), 64) - 0.5);
    let thick = cloudy(place, 60);
    let cloud = fade(0.5, 0.78, thick + frayed);
    let below = cloudy(place - Vec2::new(0.0, 0.22), 60) - thick;
    let fire = Vec3::new(0.99, 0.62, 0.4).lerp(GLOW, 0.6 * (-far / 420.0).exp());
    let lit = fire.lerp(Vec3::new(0.36, 0.33, 0.4), fade(-0.08, 0.08, below) * up.sqrt());
    color = color.lerp(lit, 0.75 * cloud * fade(0.02, 0.2, up) * quiet);
    color += GLOW * 0.55 * (-far / 170.0).exp();
    color.lerp(Vec3::new(1.0, 0.95, 0.8), fade(47.0, 44.0, far))
}

/// Smoke of a battle, far away, leaning with the wind.
fn smoke(point: Vec2, under: Vec3) -> Vec3 {
    let up = point.y - 430.0;
    if up < 0.0 || point.x < 1200.0 {
        return under;
    }
    let mut color = under;
    for (foot, seed) in [(1330.0, 21), (1475.0, 34)] {
        let middle =
            foot + 0.22 * up + 0.0003 * up * up + 26.0 * (cloudy(Vec2::new(up / 90.0, 0.0), seed) - 0.5);
        let width = 10.0 + 0.11 * up + 0.0004 * up * up;
        let side = (point.x - middle) / width;
        let rising = point - Vec2::new(0.3 * up, 0.0);
        let puffs = cloudy(rising / 34.0, seed) + 0.35 * (cloudy(rising / 9.0, seed + 7) - 0.5);
        let thick = fade(1.0, 0.15, side.abs() + 1.3 * (puffs - 0.5));
        // The side that faces the sun is warmer.
        let shade = Vec3::new(0.19, 0.17, 0.2).lerp(Vec3::new(0.5, 0.33, 0.29), 0.7 * fade(0.3, -0.9, side));
        color = color.lerp(shade * (0.8 + 0.4 * puffs), 0.78 * thick * fade(430.0, 90.0, up));
    }
    color
}

/// Top of a line of hills at `x`.
fn ridge(x: f32, number: usize) -> f32 {
    let (base, height, wide, seed, _) = HILLS.get(number).copied().unwrap_or_default();
    // Hedges and trees show on the nearest ones.
    let trees = number as f32 * 1.6 * cloudy(Vec2::new(x / 7.0, 0.0), seed + 50);
    base + height * cloudy(Vec2::new(x / wide, 0.0), seed) + trees
}

/// Top of the meadow at `x`.
fn meadow(x: f32) -> f32 {
    336.0 + 26.0 * fade(800.0, 1450.0, x) + 4.0 * cloudy(Vec2::new(x / 90.0, 0.0), 19)
}

/// Height of the field at `x`, without the blades.
fn crest_at(x: f32) -> f32 {
    318.0 + 26.0 * (x / 330.0).sin() + 10.0 * (x / 121.0).cos()
}

const HOUSE: &[f32] = &[
    1406.0, 345.0, 1406.0, 391.0, 1399.0, 390.0, 1411.0, 424.0, 1487.0, 424.0, 1498.0, 390.0, 1492.0, 391.0,
    1492.0, 345.0,
];
const ROOF: &[f32] = &[1400.5, 391.5, 1411.5, 423.0, 1486.5, 423.0, 1496.5, 391.5];
const CHIMNEY: &[f32] = &[
    1472.0, 420.0, 1472.0, 437.0, 1470.5, 437.0, 1470.5, 440.5, 1482.5, 440.5, 1482.5, 437.0, 1481.0, 437.0,
    1481.0, 420.0,
];
const SHED: &[f32] = &[1490.0, 345.0, 1490.0, 379.0, 1514.0, 385.0, 1514.0, 345.0];
const BARN: &[f32] = &[
    1513.0, 345.0, 1513.0, 388.0, 1507.0, 386.0, 1542.0, 430.0, 1577.0, 386.0, 1571.0, 388.0, 1571.0, 345.0,
];

/// A farm on the horizon: a house, a barn, poplars and a walnut tree.
fn farm(point: Vec2, under: Vec3, near_sun: f32) -> Vec3 {
    if point.x < 1345.0 || point.y > 560.0 || point.y < 335.0 {
        return under;
    }
    let shape = |point: Vec2| {
        let walls = [HOUSE, CHIMNEY, SHED, BARN].map(|walls| outline(point, walls));
        let leaves = 5.0 * cloudy(point / 6.0, 51) - 2.5;
        // Two poplars, pointed, and a round walnut tree.
        let poplars = [(1380.0, 142.0, 12.0), (1397.0, 100.0, 9.0)].map(|(x, high, wide)| {
            let part = ((point.y - 345.0) / high).clamp(0.0, 1.0);
            let half = wide * (6.0 * part).min(1.0).sqrt() * (1.0 - part).powf(0.55);
            ((point.x - x).abs() - half).max(point.y - 345.0 - high) + leaves
        });
        let walnut =
            ((point - Vec2::new(1596.0, 376.0)) / Vec2::new(27.0, 30.0)).length() * 27.0 - 27.0 + leaves;
        walls.into_iter().chain(poplars).fold(walnut, f32::min)
    };
    let shade = Vec3::new(0.13, 0.115, 0.125);
    let mut color = against(under, shade, 0.4 + 0.4 * near_sun, point, shape);
    // The roof takes the colour of the sky, tile after tile.
    let tiles = 0.9 + 0.1 * (point.y * 2.1).sin();
    let slates = Vec3::new(0.23, 0.19, 0.21) * tiles;
    color = color.lerp(slates, fade(0.6, -0.6, outline(point, ROOF)));
    // Someone is awake.
    let from_window = point - Vec2::new(1432.0, 377.0);
    let window = (from_window.abs() - Vec2::new(4.5, 6.0)).max_element();
    let bars = from_window.abs().min_element();
    let lamp = Vec3::new(1.0, 0.78, 0.4).lerp(Vec3::new(0.45, 0.27, 0.13), fade(1.1, 0.4, bars));
    color = color.lerp(lamp, fade(0.7, -0.7, window));
    let spill = (-window.max(0.0) / 9.0).exp() * fade(0.5, -0.5, outline(point, HOUSE));
    color += Vec3::new(0.5, 0.3, 0.12) * 0.3 * spill * fade(-1.0, 1.0, window);
    // And the stove is lit.
    let up = point.y - 441.0;
    let middle = 1476.5 + 0.45 * up + 5.0 * (up / 13.0).sin();
    let wisp = fade(1.0, 0.0, (point.x - middle).abs() / (2.5 + 0.09 * up));
    color.lerp(
        Vec3::new(0.8, 0.68, 0.64),
        0.5 * wisp * fade(0.0, 6.0, up) * fade(105.0, 15.0, up),
    )
}

/// Small things far away: birds, a village, the poles along the lane and the fence of the farm.
fn distant() -> Vec<Stroke> {
    let mut dice = Dice(61, 0);
    let mut strokes = Vec::new();
    let mut line = |from: Vec2, to: Vec2, thick: (f32, f32), color: Vec3| {
        strokes.push(Stroke {
            from,
            to,
            thick,
            color,
        });
    };
    let bird = Vec3::new(0.27, 0.21, 0.23);
    for (flock, count, spread) in [
        (Vec2::new(770.0, 615.0), 9, 115.0),
        (Vec2::new(1215.0, 660.0), 4, 45.0),
    ] {
        for _ in 0..count {
            let at = flock + Vec2::new(dice.between(-1.0, 1.0), dice.between(-0.4, 0.4)) * spread;
            let span = dice.between(3.5, 6.5);
            for side in [-1.0, 1.0] {
                let tip = at + Vec2::new(side * span, span * dice.between(0.05, 0.6));
                line(at, tip, (0.9, 0.25), bird);
            }
        }
    }
    // A steeple and a few roofs on the skyline, of the colour of their hill.
    let village = |x: f32| Vec2::new(x, ridge(x, 1) - 0.5);
    let stone = HILLS[1]
        .4
        .lerp(GLOW, 0.45 * (-village(868.0).distance(SUN) / 380.0).exp());
    line(village(868.0), village(868.0) + Vec2::Y * 16.0, (2.2, 0.2), stone);
    line(village(868.0), village(868.0) + Vec2::Y * 5.0, (2.4, 2.4), stone);
    for x in [853.0, 878.0, 888.0, 903.0] {
        line(village(x), village(x + 5.0), (2.0, 1.7), stone);
    }
    // Telephone poles run away to the horizon, a wire to the house.
    let pole = |step: i32| {
        let size = 0.62_f32.powi(step);
        let foot = Vec2::new(1300.0 + 52.0 * size, 367.0 - 67.0 * size);
        (size, foot, foot + Vec2::Y * 92.0 * size)
    };
    for step in 0..7 {
        let (size, foot, bar) = pole(step);
        let color = Vec3::new(0.1, 0.09, 0.1).lerp(Vec3::new(0.5, 0.39, 0.37), 1.0 - size);
        let arm = Vec2::X * 7.5 * size;
        line(
            foot,
            bar + Vec2::Y * 6.0 * size,
            (1.6 * size + 0.25, 1.1 * size + 0.2),
            color,
        );
        line(
            bar - arm,
            bar + arm,
            (0.8 * size + 0.15, 0.8 * size + 0.15),
            color,
        );
        let (next, _, far_bar) = pole(step + 1);
        for side in [-1.0, 1.0] {
            let (from, to) = (bar + side * arm, far_bar + side * Vec2::X * 7.5 * next);
            let sag = from.lerp(to, 0.5) - Vec2::Y * 4.0 * size;
            line(
                from + Vec2::Y * 1.5 * size,
                from + Vec2::Y * 1.6 * size,
                (1.2 * size, 1.2 * size),
                color,
            );
            line(from, sag, (0.3, 0.3), color);
            line(sag, to, (0.3, 0.3), color);
        }
    }
    let (_, _, bar) = pole(0);
    line(bar, Vec2::new(1380.0, 387.0), (0.3, 0.3), Vec3::splat(0.1));
    line(
        Vec2::new(1380.0, 387.0),
        Vec2::new(1407.0, 390.0),
        (0.3, 0.3),
        Vec3::splat(0.1),
    );
    // The fence, with its gate open.
    let wood = Vec3::new(0.11, 0.095, 0.1);
    let post = |x: f32, high: f32| Vec2::new(x, meadow(x) + high);
    for step in 0..22 {
        let x = 1362.0 + 11.0 * step as f32;
        line(post(x, -1.0), post(x, 8.5), (0.9, 0.8), wood);
        if step != 8 {
            line(post(x, 6.5), post(x + 11.0, 6.5), (0.45, 0.45), wood);
            line(post(x, 3.2), post(x + 11.0, 3.2), (0.45, 0.45), wood);
        }
    }
    strokes
}

const HULL: &[f32] = &[
    -75.0, 24.0, -71.0, 40.0, -64.0, 42.0, -38.0, 42.0, -35.0, 40.0, 40.0, 40.0, 45.0, 31.0, 70.0, 26.5,
    66.0, 18.0, 52.0, 13.0, -58.0, 13.0, -69.0, 19.0,
];
const TURRET: &[f32] = &[
    -22.0, 40.0, -27.0, 44.0, -25.0, 57.0, -18.0, 60.0, 14.0, 60.0, 24.0, 55.0, 28.0, 44.0, 24.0, 40.0,
];
const MANTLET: &[f32] = &[24.0, 43.5, 24.0, 55.5, 31.0, 54.0, 33.5, 49.5, 31.0, 45.0];
const BIN: &[f32] = &[-26.0, 45.5, -38.0, 45.5, -38.0, 55.0, -25.5, 55.0];
const CUPOLA: &[f32] = &[-17.0, 60.0, -16.5, 65.5, -5.0, 65.5, -4.5, 60.0];
const CRATE: &[f32] = &[-66.0, 42.0, -66.0, 48.5, -52.0, 48.5, -52.0, 42.0];
/// The track, around the sprocket in front, under the wheels and around the idler behind.
const TRACK: &[f32] = &[
    -62.0, 25.2, -30.0, 27.0, 0.0, 26.6, 30.0, 27.0, 58.0, 28.3, 64.9, 25.4, 67.8, 18.5, 64.9, 11.6, 58.0,
    8.7, 45.0, 0.6, -52.0, 0.6, -62.0, 6.8, -68.5, 9.5, -71.2, 16.0, -68.5, 22.5,
];
/// Six wheels in pairs, three rollers, the sprocket and the idler: `x`, `y` and radius.
const WHEELS: &[f32] = &[
    -50.5, 7.5, 7.0, -33.5, 7.5, 7.0, -12.5, 7.5, 7.0, 4.5, 7.5, 7.0, 25.5, 7.5, 7.0, 42.5, 7.5, 7.0, -36.0,
    23.6, 2.4, -4.0, 23.6, 2.4, 28.0, 23.6, 2.4, 58.0, 18.5, 8.4, -62.0, 16.0, 7.6,
];
/// What sticks out of the armour: two ends and a half width. The gun with its sleeve and the two
/// baffles of its brake; the mudguards; the open hatch and the commander, a hand on the rim; the
/// aerial; the bow machine gun; a lamp, a sight, the exhaust, a tarpaulin, a hook, spare links;
/// the arms that carry the wheels.
const FITTINGS: &[f32] = &[
    30.0, 49.5, 50.0, 50.2, 2.4, 30.0, 49.5, 98.0, 52.0, 1.3, 90.5, 51.7, 92.5, 51.8, 2.6, 96.0, 51.9, 98.5,
    52.0, 2.6, -79.0, 28.5, 71.0, 29.0, 0.9, 71.0, 29.0, 78.0, 22.5, 0.9, -79.0, 28.5, -82.0, 21.0, 0.9,
    -17.0, 65.5, -22.5, 72.5, 0.8, -14.0, 67.5, -7.5, 67.5, 3.1, -10.4, 73.0, -10.0, 73.0, 2.9, -13.4, 74.6,
    -6.6, 74.2, 0.7, -7.5, 68.5, -2.0, 66.5, 1.2, -21.0, 60.0, -21.3, 64.5, 1.2, -21.3, 64.0, -23.5, 86.0,
    0.45, -23.5, 86.0, -28.0, 107.0, 0.4, 44.5, 35.5, 44.7, 35.5, 2.1, 44.5, 35.5, 53.5, 34.3, 0.7, 62.0,
    31.5, 62.2, 31.5, 2.0, 4.0, 60.0, 8.0, 60.0, 1.6, -77.5, 31.0, -77.5, 36.0, 3.0, -36.0, 56.3, -28.0,
    56.3, 1.6, 69.0, 21.0, 72.5, 19.5, 1.2, 50.0, 31.6, 63.0, 29.2, 1.3, -42.0, 6.0, -42.0, 12.0, 2.8, -4.0,
    6.0, -4.0, 12.0, 2.8, 34.0, 6.0, 34.0, 12.0, 2.8,
];

/// A point of the picture, seen from the tank: from the ground under its middle.
fn aboard(point: Vec2) -> Vec2 {
    TILT.rotate(point - TANK) / TANK_SCALE
}

/// Distance to a tank seen from its left side, negative inside.
fn tank(point: Vec2) -> f32 {
    let plates = [HULL, TURRET, MANTLET, BIN, CUPOLA, CRATE].map(|plate| outline(point, plate));
    let track = outline(point, TRACK).abs() - 1.5 - 0.5 * ((point.x + point.y) * 1.2).sin().max(0.0);
    let wheels = WHEELS.as_chunks::<3>().0.iter();
    let wheels = wheels.map(|&[x, y, radius]| point.distance(Vec2::new(x, y)) - radius);
    let fittings = FITTINGS.as_chunks::<5>().0.iter();
    let fittings = fittings
        .map(|&[ax, ay, bx, by, thick]| to_segment(point, Vec2::new(ax, ay), Vec2::new(bx, by)) - thick);
    let parts = plates.into_iter().chain(wheels).chain(fittings);
    parts.fold(track, f32::min)
}

/// The little light that the rims and the hubs of its wheels catch, from 0 to 1.
fn rims(point: Vec2) -> f32 {
    if point.x.abs() > 72.0 || point.y.abs() > 30.0 {
        return 0.0;
    }
    let wheels = WHEELS.as_chunks::<3>().0.iter().map(|&[x, y, radius]| {
        let far = point.distance(Vec2::new(x, y));
        fade(1.0, 0.3, (far - radius + 1.7).abs()).max(fade(2.0, 1.2, far))
    });
    wheels.fold(0.0, f32::max)
}

/// What a man of the column carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Load {
    Slung,
    Trailed,
    Shouldered,
    MachineGun,
    Boxes,
    Radio,
    Mortar,
}

/// A limb, from the hips of a man one unit tall: two ends and their half widths.
type Limb = (Vec2, Vec2, f32, f32);

/// The men who follow the tank, each with his own step and his own load.
fn column() -> Vec<Stroke> {
    let mut dice = Dice(90, 0);
    let men = [
        (1012.0, Load::Trailed),
        (967.0, Load::Slung),
        (931.0, Load::MachineGun),
        (880.0, Load::Boxes),
        (844.0, Load::Slung),
        (797.0, Load::Shouldered),
        (757.0, Load::Radio),
        (700.0, Load::Slung),
        (664.0, Load::Mortar),
        (615.0, Load::Shouldered),
        (576.0, Load::Trailed),
    ];
    let mut strokes = Vec::new();
    for (x, load) in men {
        let (feet, tall) = (Vec2::new(x, crest_at(x) - 2.0), dice.between(45.0, 51.0));
        let (limbs, lowest) = walker(load, &mut dice);
        strokes.extend(limbs.into_iter().map(|(from, to, wide, thin)| Stroke {
            from: feet + (from - Vec2::Y * lowest) * tall,
            to: feet + (to - Vec2::Y * lowest) * tall,
            thick: (wide * tall, thin * tall),
            color: DARK,
        }));
    }
    strokes
}

/// A man walking to the right, and how far his lowest foot is under his hips.
fn walker(load: Load, dice: &mut Dice) -> (Vec<Limb>, f32) {
    // A limb that hangs down, swung forward by an angle.
    let hang = |angle: f32| Vec2::new(angle.sin(), -angle.cos());
    let mut limbs: Vec<Limb> = Vec::new();
    let mut lowest = 0.0_f32;
    let stride = dice.between(0.0, TAU);
    for phase in [stride, stride + PI] {
        // The leg that comes forward is bent, the one that carries is straight.
        let thigh = 0.44 * phase.sin();
        let shin = thigh - 0.12 - 0.8 * phase.cos().max(0.0);
        let knee = hang(thigh) * 0.245;
        let ankle = knee + hang(shin) * 0.25;
        let toe = ankle + hang(shin).perp() * 0.075;
        lowest = lowest.min(ankle.y.min(toe.y) - 0.03);
        limbs.extend([
            (Vec2::ZERO, knee, 0.052, 0.042),
            (knee, ankle, 0.04, 0.032),
            (ankle, toe, 0.03, 0.024),
        ]);
    }
    let heavy = matches!(load, Load::MachineGun | Load::Mortar | Load::Radio | Load::Boxes);
    let lean = dice.between(0.05, 0.16) + if heavy { 0.08 } else { 0.0 };
    let up = Vec2::new(lean.sin(), lean.cos());
    let back = up.perp();
    let (shoulder, head) = (up * 0.28, up * 0.385 + Vec2::new(0.014, 0.0));
    let brim = dice.between(0.085, 0.105);
    limbs.extend([
        (Vec2::ZERO, up * 0.26, 0.07, 0.077),
        (shoulder, head, 0.03, 0.03),
        (head, head, 0.054, 0.054),
        (
            head + Vec2::new(-0.022, 0.03),
            head + Vec2::new(0.026, 0.024),
            0.064,
            0.061,
        ),
        (
            head + Vec2::new(-brim, 0.004),
            head + Vec2::new(brim - 0.004, -0.012),
            0.012,
            0.01,
        ),
    ]);
    // An arm from the shoulder: its swing, the bend of the elbow. Gives the hand.
    let arm = |limbs: &mut Vec<Limb>, swing: f32, bend: f32| {
        let elbow = shoulder + hang(swing) * 0.15;
        let hand = elbow + hang(swing + bend) * 0.14;
        limbs.extend([(shoulder, elbow, 0.032, 0.027), (elbow, hand, 0.027, 0.024)]);
        hand
    };
    // A rifle: the butt is thicker than the barrel.
    let rifle = |limbs: &mut Vec<Limb>, butt: Vec2, muzzle: Vec2| {
        let wood = butt.lerp(muzzle, 0.36);
        limbs.extend([(butt, wood, 0.021, 0.013), (wood, muzzle, 0.011, 0.007)]);
    };
    let pace = -0.5 * stride.sin();
    match load {
        Load::Slung => {
            arm(&mut limbs, pace, 0.35);
            rifle(&mut limbs, back * 0.085 - up * 0.04, back * 0.03 + up * 0.56);
        }
        Load::Trailed => {
            let hand = arm(&mut limbs, 0.15 + 0.3 * pace, 0.25);
            let slope = Vec2::new(0.99, dice.between(0.02, 0.2));
            rifle(&mut limbs, hand - slope * 0.25, hand + slope * 0.36);
        }
        Load::Shouldered => {
            let hand = arm(&mut limbs, 0.55, 1.5);
            let top = shoulder + Vec2::new(-0.01, 0.045);
            rifle(
                &mut limbs,
                hand - Vec2::Y * 0.03,
                hand + (top - hand).normalize() * 0.6,
            );
        }
        Load::MachineGun => {
            // On the shoulder, the barrel forward, its bipod folded.
            let (top, aim) = (shoulder + Vec2::new(0.0, 0.055), Vec2::from_angle(0.22));
            arm(&mut limbs, 1.9, 0.8);
            limbs.extend([
                (top - aim * 0.3, top - aim * 0.13, 0.03, 0.02),
                (top - aim * 0.13, top + aim * 0.1, 0.025, 0.025),
                (top + aim * 0.1, top + aim * 0.36, 0.015, 0.015),
                (top + aim * 0.36, top + aim * 0.43, 0.008, 0.008),
                (top + aim * 0.32, top + aim * 0.2 - Vec2::Y * 0.07, 0.007, 0.006),
                (top + aim * 0.32, top + aim * 0.25 - Vec2::Y * 0.085, 0.007, 0.006),
            ]);
        }
        Load::Boxes => {
            // A box of ammunition in each hand, the rifle on the back.
            for swing in [0.16, -0.2] {
                let hand = arm(&mut limbs, swing, 0.12) - Vec2::Y * 0.02;
                for low in [0.035, 0.085] {
                    let middle = hand - Vec2::Y * low;
                    limbs.push((middle - Vec2::X * 0.04, middle + Vec2::X * 0.04, 0.034, 0.034));
                }
            }
            rifle(&mut limbs, back * 0.085 - up * 0.04, back * 0.03 + up * 0.56);
        }
        Load::Radio => {
            // The set on the back, its aerial bent by the walk, the handset at the ear.
            arm(&mut limbs, 1.0, 2.0);
            let set = back * 0.12;
            let whip = set + up * 0.33;
            limbs.extend([
                (set + up * 0.07, set + up * 0.27, 0.06, 0.06),
                (whip, whip + Vec2::new(-0.02, 0.28), 0.008, 0.006),
                (
                    whip + Vec2::new(-0.02, 0.28),
                    whip + Vec2::new(-0.085, 0.52),
                    0.006,
                    0.004,
                ),
            ]);
        }
        Load::Mortar => {
            // The tube over the shoulder, the bipod strapped along it.
            let (top, aim) = (shoulder + Vec2::new(-0.01, 0.05), Vec2::from_angle(2.15));
            arm(&mut limbs, 0.8, 1.3);
            limbs.extend([
                (top - aim * 0.22, top + aim * 0.44, 0.027, 0.027),
                (top + aim * 0.42, top + aim * 0.45, 0.034, 0.034),
                (
                    top - aim * 0.1 + Vec2::Y * 0.04,
                    top + aim * 0.3 + Vec2::Y * 0.05,
                    0.008,
                    0.008,
                ),
            ]);
        }
    }
    if load != Load::Radio {
        // A pack, sometimes a rolled blanket on it, a canteen and a spade.
        let pack = back * (0.1 + 0.01 * dice.roll());
        limbs.extend([
            (pack + up * 0.12, pack + up * 0.24, 0.045, 0.042),
            (back * 0.08 + up * 0.02, back * 0.08 + up * 0.02, 0.036, 0.036),
            (back * 0.07 + up * 0.05, back * 0.115 - up * 0.13, 0.012, 0.016),
        ]);
        if dice.roll() < 0.55 {
            limbs.push((pack + up * 0.3, pack + up * 0.3, 0.033, 0.033));
        }
    }
    (limbs, lowest)
}

/// Wheat, row after row, larger and larger towards us, and a few poppies.
fn ears() -> Vec<Stroke> {
    let mut dice = Dice(47, 0);
    let mut strokes = Vec::new();
    for row in 0..14 {
        let near = row as f32 / 13.0;
        let size = near.powf(1.4);
        let (base, long, thick) = (
            268.0 - 255.0 * near.powf(0.75),
            4.0 + 15.0 * size,
            0.75 + 1.25 * size,
        );
        let mut x = 320.0;
        while x < 1620.0 {
            x += (3.2 + 9.0 * near) * dice.between(0.4, 1.6);
            let top = Vec2::new(x, base + dice.between(-9.0, 9.0) * (1.0 + 2.0 * near));
            let lean = dice.between(-0.3, 0.4);
            let glow = (-(x - SUN.x).abs() / 700.0).exp() * dice.between(0.3, 1.0);
            let straw = Vec3::new(0.4, 0.27, 0.12) * (1.0 - 0.55 * near);
            let foot = top - Vec2::new(lean * 22.0, 22.0 + 80.0 * near);
            let waist = top.lerp(foot, 0.45) - Vec2::X * lean * 4.0;
            let stem = (0.2 * thick + 0.2, 0.2 * thick + 0.2);
            strokes.push(Stroke {
                from: foot,
                to: waist,
                thick: stem,
                color: straw,
            });
            strokes.push(Stroke {
                from: waist,
                to: top,
                thick: stem,
                color: straw,
            });
            // The ear bows, and its beards catch the light.
            let nod = FRAC_PI_2 - 2.4 * lean - 0.15;
            let (middle, tip) = (
                top + Vec2::from_angle(nod) * 0.45 * long,
                top + Vec2::from_angle(nod) * long,
            );
            let husk = Vec3::new(0.34, 0.22, 0.09).lerp(Vec3::new(0.98, 0.7, 0.32), 0.85 * glow);
            let beard = husk.lerp(GLOW, 0.4) * (0.55 + 0.45 * glow);
            for (part, splay) in [(0.2, -0.3), (0.5, 0.25), (0.8, -0.13), (1.0, 0.07)] {
                let from = top.lerp(tip, part);
                let to = from + Vec2::from_angle(nod + splay) * long * 1.1;
                strokes.push(Stroke {
                    from,
                    to,
                    thick: (0.3 + 0.2 * size, 0.1),
                    color: beard,
                });
            }
            strokes.push(Stroke {
                from: top,
                to: middle,
                thick: (0.55 * thick, thick),
                color: husk,
            });
            strokes.push(Stroke {
                from: middle,
                to: tip,
                thick: (thick, 0.3 * thick),
                color: husk,
            });
            if row > 7 && dice.roll() < 0.028 {
                let flower = top + Vec2::new(dice.between(-8.0, 8.0), dice.between(-2.0, 9.0));
                let petal = Vec3::new(0.6, 0.12, 0.07) * (0.5 + 0.5 * glow);
                strokes.push(Stroke::dot(flower, 1.2 + 3.0 * size, petal));
                strokes.push(Stroke::dot(flower - Vec2::Y * 0.5 * thick, 0.45 * thick, DARK));
            }
        }
    }
    strokes
}

/// A bough still to draw: where it starts, where it heads, its length and its half width.
#[derive(Debug, Clone, Copy)]
struct Bough {
    from: Vec2,
    heading: f32,
    long: f32,
    thick: f32,
}

/// Grows a bough into branches and twigs, and notes a tuft of leaves, middle and radius, at each tip.
fn grow(first: Bough, dice: &mut Dice, strokes: &mut Vec<Stroke>, tufts: &mut Vec<(Vec2, f32)>) {
    let mut waiting = vec![first];
    while let Some(bough) = waiting.pop() {
        let (mut at, mut heading, mut thick) = (bough.from, bough.heading, bough.thick);
        for step in 0..3 {
            heading += dice.between(-0.24, 0.24);
            let next = at + Vec2::from_angle(heading) * bough.long / 3.0;
            let (from, to, taper) = (at, next, (thick, 0.87 * thick));
            strokes.push(Stroke {
                from,
                to,
                thick: taper,
                color: DARK,
            });
            (at, thick) = (next, taper.1);
            if step == 1 && thick > 1.0 && dice.roll() < 0.7 {
                let heading = heading + dice.between(0.6, 1.1) * if dice.roll() < 0.5 { -1.0 } else { 1.0 };
                let (long, thick) = (0.55 * bough.long, 0.45 * thick);
                waiting.push(Bough {
                    from: at,
                    heading,
                    long,
                    thick,
                });
            }
        }
        if thick < 2.4 {
            tufts.push((at, (9.0 + 0.36 * bough.long) * dice.between(0.8, 1.2)));
        }
        if thick > 0.8 && bough.long > 16.0 {
            for side in [-1.0, 1.0] {
                let heading = heading + side * dice.between(0.22, 0.6);
                let (long, thick) = (bough.long * dice.between(0.62, 0.82), 0.68 * thick);
                waiting.push(Bough {
                    from: at,
                    heading,
                    long,
                    thick,
                });
            }
        }
    }
}

/// A frond of fern: a stem that bows, and leaflets on both sides.
fn frond(base: Vec2, heading: f32, long: f32, color: Vec3, strokes: &mut Vec<Stroke>) {
    let droop = if heading.cos() < 0.0 { 0.085 } else { -0.085 };
    let (mut at, mut heading) = (base, heading);
    for step in 0..16 {
        let part = step as f32 / 16.0;
        let next = at + Vec2::from_angle(heading) * long / 16.0;
        let thick = (1.7 * (1.0 - part) + 0.3, 1.6 * (1.0 - part) + 0.25);
        strokes.push(Stroke {
            from: at,
            to: next,
            thick,
            color,
        });
        if step > 2 {
            let reach = 0.3 * long * (3.5 * part).min(1.0) * (1.0 - part).powf(0.8);
            for side in [-1.1, 1.1] {
                let tip = next + Vec2::from_angle(heading + side) * reach;
                let thick = (1.9 * (1.0 - part) + 0.5, 0.2);
                strokes.push(Stroke {
                    from: next,
                    to: tip,
                    thick,
                    color,
                });
            }
        }
        (at, heading) = (next, heading + droop * (0.4 + 1.6 * part));
    }
}

/// The branches, the leaves, the ferns and the grass of the edge of the wood.
fn wood() -> Vec<Stroke> {
    let mut dice = Dice(83, 0);
    let (mut strokes, mut tufts) = (Vec::new(), Vec::new());
    // Boughs of the two big trees, and of trees out of the picture: start, heading, length, half width.
    for (x, y, heading, long, thick) in [
        (60.0, 690.0, 0.8, 150.0, 13.0),
        (55.0, 830.0, 0.45, 170.0, 12.0),
        (50.0, 930.0, 0.2, 160.0, 10.0),
        (290.0, 715.0, 0.9, 120.0, 9.0),
        (297.0, 850.0, 0.35, 150.0, 9.0),
        (300.0, 945.0, 0.1, 140.0, 7.0),
        (430.0, 1004.0, -0.45, 105.0, 5.0),
        (640.0, 1006.0, -1.9, 70.0, 3.2),
    ] {
        let from = Vec2::new(x, y);
        grow(
            Bough {
                from,
                heading,
                long,
                thick,
            },
            &mut dice,
            &mut strokes,
            &mut tufts,
        );
    }
    // A young tree stands in front: a slender stem that forks, few leaves.
    let stem = |y: f32| Vec2::new(506.0 + 9.0 * (y / 200.0).sin() - 0.03 * y, y);
    let fork =
        |y: f32| stem(520.0) + Vec2::new(0.13 * (y - 520.0) + 6.0 * ((y - 520.0) / 110.0).sin(), y - 520.0);
    for step in 0..20 {
        let (low, high) = (20.0 + 50.0 * step as f32, 70.0 + 50.0 * step as f32);
        let thick = (7.5 - 0.0055 * low, 7.5 - 0.0055 * high);
        strokes.push(Stroke {
            from: stem(low),
            to: stem(high),
            thick,
            color: DARK,
        });
        if low >= 520.0 {
            let thick = (0.6 * thick.0, 0.6 * thick.1);
            strokes.push(Stroke {
                from: fork(low),
                to: fork(high),
                thick,
                color: DARK,
            });
        }
    }
    let tall = tufts.len();
    for (forked, y, heading, long) in [
        (false, 450.0, 0.75, 42.0),
        (true, 600.0, 0.5, 48.0),
        (true, 690.0, 0.75, 50.0),
        (false, 800.0, 2.4, 55.0),
        (true, 790.0, 0.4, 55.0),
        (false, 900.0, 2.2, 55.0),
        (true, 880.0, 0.6, 55.0),
        (true, 960.0, 1.9, 50.0),
        (false, 960.0, 1.0, 50.0),
    ] {
        let from = if forked { fork(y) } else { stem(y) };
        grow(
            Bough {
                from,
                heading,
                long,
                thick: 1.7,
            },
            &mut dice,
            &mut strokes,
            &mut tufts,
        );
    }
    for tuft in tufts.iter_mut().skip(tall) {
        tuft.1 *= 0.7;
    }
    // Bushes under the trees.
    for step in 0..24 {
        let x = 10.0 + 21.0 * step as f32 + dice.between(-8.0, 8.0);
        tufts.push((
            Vec2::new(x, 232.0 - 0.32 * x - dice.between(0.0, 30.0)),
            dice.between(20.0, 36.0),
        ));
    }
    // Each tuft: leaves all around a twig, lit where they face the sun.
    for (middle, radius) in &tufts {
        for _ in 0..(0.125 * radius * radius) as u32 {
            let out = dice.roll().powf(0.7) * 1.12;
            let at =
                *middle + Vec2::from_angle(dice.between(0.0, TAU)) * Vec2::new(1.0, 0.82) * out * *radius;
            let facing = (at - *middle)
                .normalize_or_zero()
                .dot((SUN - *middle).normalize_or_zero());
            let lit = fade(0.5, 1.0, out) * fade(-0.2, 0.9, facing) * 1.3 * dice.roll().powi(2);
            let half = Vec2::from_angle(dice.between(0.0, TAU)) * dice.between(2.6, 4.6);
            let (thick, color) = ((0.42 * half.length(), 0.3), LEAF.lerp(LIT_LEAF, lit.min(1.0)));
            strokes.push(Stroke {
                from: at - half,
                to: at + half,
                thick,
                color,
            });
        }
    }
    // Ferns in clumps, and grass where the wheat begins.
    let green = Vec3::new(0.035, 0.05, 0.035);
    for (x, y) in [
        (130.0, 45.0),
        (215.0, 20.0),
        (300.0, 70.0),
        (385.0, 35.0),
        (462.0, 10.0),
        (548.0, 38.0),
        (600.0, 0.0),
    ] {
        for _ in 0..6 {
            let lit = 0.5 * dice.roll().powi(3);
            let (heading, long) = (FRAC_PI_2 + dice.between(-1.1, 1.1), dice.between(80.0, 150.0));
            frond(
                Vec2::new(x, y),
                heading,
                long,
                green.lerp(LIT_LEAF, lit),
                &mut strokes,
            );
        }
    }
    for _ in 0..280 {
        let x = dice.between(300.0, 690.0);
        let mut at = Vec2::new(x, (0.4 * (690.0 - x) * dice.roll() - 10.0).max(-5.0));
        let (mut heading, long) = (FRAC_PI_2 + dice.between(-0.6, 0.6), dice.between(22.0, 65.0));
        let bend = dice.between(-0.3, 0.3);
        let color = green.lerp(LIT_LEAF, 0.6 * dice.roll().powi(3));
        for step in 0..4 {
            let next = at + Vec2::from_angle(heading) * long / 4.0;
            let thick = (1.4 - 0.3 * step as f32, 1.1 - 0.3 * step as f32);
            strokes.push(Stroke {
                from: at,
                to: next,
                thick,
                color,
            });
            (at, heading) = (next, heading + bend);
        }
    }
    strokes
}

/// Leaves of the trees behind: masses with a ragged edge, thinner towards the light.
fn thicket(point: Vec2, under: Vec3) -> Vec3 {
    let canopy = (point.x - 250.0 - 0.9 * (point.y - 660.0).max(0.0)).max(630.0 - point.y);
    let bushes = (point.x - 470.0).max(point.y - 235.0 + 0.32 * point.x);
    if canopy.min(bushes) > 130.0 {
        return under;
    }
    let ragged = 190.0 * (cloudy(point / 105.0, 81) - 0.5) + 60.0 * (cloudy(point / 17.0, 82) - 0.5);
    let far = (canopy + ragged).min(bushes + 0.6 * ragged);
    let leaf = cloudy(point / 11.0, 83);
    let light = fade(-55.0, 0.0, far) * fade(0.45, 0.75, leaf);
    let leaves = Vec3::new(0.05, 0.07, 0.055).lerp(Vec3::new(0.5, 0.36, 0.16), 0.55 * light);
    under.lerp(leaves, fade(2.0, -2.0, far))
}

/// The two big trees: bark with furrows, roots that spread, light on the side of the sun.
fn trunks(point: Vec2, under: Vec3) -> Vec3 {
    if point.x > 400.0 {
        return under;
    }
    let mut color = under;
    for (foot, top, thick) in [
        (Vec2::new(66.0, 0.0), Vec2::new(40.0, 1000.0), 40.0),
        (Vec2::new(262.0, 0.0), Vec2::new(300.0, 1000.0), 25.0),
    ] {
        let roots =
            0.9 * thick * (-point.y / 45.0).exp() * (0.6 + 0.8 * smooth(Vec2::new(point.x / 14.0, 0.0), 73));
        let bark = 5.0 * cloudy(point / Vec2::new(9.0, 60.0), 71);
        let far = to_segment(point, foot, top) - thick - roots + bark;
        let furrows = fade(0.35, 0.65, cloudy(point / Vec2::new(3.5, 42.0), 72));
        let rim = fade(-15.0, -1.0, far) * fade(0.0, 12.0, point.x - foot.x) * (0.25 + 0.75 * furrows);
        color = color.lerp(DARK.lerp(GLOW, 0.3 * rim), fade(1.0, -1.0, far));
    }
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_is_whole() {
        assert_eq!(HEIGHT % PAINTERS, 0);
        assert_eq!(paint().len(), (WIDTH * HEIGHT * 4) as usize);
        let scene = Scene::new();
        let bright = |x: f32, y: f32| scene.look(Vec2::new(x, y)).element_sum();
        assert!(bright(SUN.x, SUN.y + 35.0) > 2.0 && bright(60.0, 60.0) < 0.6);
    }
}
