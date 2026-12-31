//! Draws the counters: a card, its figures seen from the side and the mark of their nation.

mod machines;
mod men;
mod sculpt;
mod shapes;
pub mod statues;

use bevy::math::{Vec2, Vec3};
use lisiere_rules::data::{Color, Emblem, Figures, Headgear, Model, Nation, Unit};

use self::machines::Machine;
use self::men::{Held, Palette, Pose};
use self::sculpt::Picture;
use self::shapes::{INK, Scene, Style};
use crate::noise::{fade, smooth};

/// Pixels per unit of the board.
const DETAIL: f32 = 4.0;
/// Side of the picture, in units of the board. The shadow needs more room than the card.
pub const SIDE: f32 = 64.0;
/// Side of the card.
pub const CARD: f32 = 54.0;
/// Where the figures stand.
const GROUND: f32 = -9.8;
/// How large a creature is drawn: units of the board for a metre.
const CREATURE: f32 = 7.1;
/// Top of the band where the values are printed.
const BAND: f32 = -11.2;
/// The mark of the nation, and the plate under the number of men: centre and half of the size.
const MARK: Vec2 = Vec2::new(-19.5, 19.5);
const PLATE: (Vec2, Vec2) = (Vec2::new(18.8, 19.6), Vec2::new(6.2, 4.7));

/// What a counter shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Colour of the card.
    pub color: Vec3,
    pub emblem: Emblem,
    pub figures: Figures,
    pub model: Option<Model>,
    pub headgear: Headgear,
    /// Berets of this colour, in place of the headgear.
    pub beret: Option<Vec3>,
    /// Colour of the uniforms and of the vehicles.
    pub uniform: Vec3,
}

impl Look {
    /// The counter of a type of unit.
    pub fn of(kind: &Unit, nation: &Nation) -> Self {
        let shade = |color: Color| Vec3::from_array(color.rgb.map(f32::from)) / 255.0;
        let color = shade(nation.color);
        Self {
            color,
            emblem: nation.emblem,
            figures: kind.figures,
            model: kind.model,
            headgear: kind.headgear.unwrap_or(nation.headgear),
            beret: kind.beret.map(shade),
            uniform: kind.uniform.or(nation.uniform).map_or(color * 0.42, shade),
        }
    }
}

/// The picture of a counter: its side in pixels, then red, green, blue and opacity.
/// Its figures look to the right, or to the left when `mirrored`: nothing else moves.
pub fn counter(look: &Look, mirrored: bool) -> (u32, Vec<u8>) {
    let side = (SIDE * DETAIL) as u32;
    let scene = scene(look);
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for row in 0..side {
        for column in 0..side {
            let point = Vec2::new(column as f32 + 0.5, side as f32 - row as f32 - 0.5) / DETAIL - SIDE / 2.0;
            let (shade, opacity) = paint(point, look, &scene, mirrored);
            let [red, green, blue] = (shade.clamp(Vec3::ZERO, Vec3::ONE) * 255.0)
                .to_array()
                .map(|part| part as u8);
            pixels.extend([red, green, blue, (opacity * 255.0) as u8]);
        }
    }
    (side, pixels)
}

fn paint(point: Vec2, look: &Look, scene: &Scene, mirrored: bool) -> (Vec3, f32) {
    let edge = card(point);
    let shadow = 0.5 * fade(2.5, -2.5, card(point - Vec2::new(2.2, -2.8)));
    let solid = fade(0.15, -0.15, edge);
    if solid <= 0.0 {
        return (Vec3::ZERO, shadow);
    }
    let color = look.color;
    // Paper: a fine grain, fibres that run across, and more light towards the top.
    let grain = smooth(point * 3.0, 5) - 0.5;
    let fibre = smooth(point * Vec2::new(0.6, 7.0), 7) - 0.5;
    let mut shade = color * (1.0 + 0.05 * grain + 0.035 * fibre + 0.05 * point.y / CARD);
    let (pale, dark) = (color.lerp(Vec3::ONE, 0.55), color * 0.58);
    let line = |far: f32| 0.6 * fade(0.24, 0.06, far.abs());
    // The band of the values, and a thin frame around the card.
    shade = shade.lerp(pale, 0.5 * fade(BAND + 0.15, BAND - 0.15, point.y));
    shade = shade.lerp(dark, line(point.y - BAND));
    let plate = box_far(point - PLATE.0, PLATE.1, 1.6);
    shade = shade.lerp(dark, line(edge + 1.9) * fade(-0.3, 0.3, plate));
    shade = shade.lerp(pale, 0.5 * fade(0.15, -0.15, plate));
    shade = shade.lerp(dark, line(plate));
    // The thickness of the cardboard: lit above and on the left, dark below and on the right.
    let rim = fade(-1.3, -0.5, edge);
    let lit = if point.y - point.x > 0.0 { 1.2 } else { 0.6 };
    shade = shade.lerp(color * lit, rim);

    let drawn = if mirrored {
        Vec2::new(-point.x, point.y)
    } else {
        point
    };
    if scene.outside(drawn) < 1.3 {
        shade = scene.over(drawn, shade);
    }
    shade = mark(point - MARK, look.emblem, shade);
    // The shadow only shows beside the card.
    let opacity = solid + shadow * (1.0 - solid);
    (shade * (solid / opacity.max(1e-3)), opacity)
}

/// Distance to the edge of the card, negative inside.
fn card(point: Vec2) -> f32 {
    box_far(point, Vec2::splat(CARD / 2.0), 3.0)
}

/// Distance to a box with round corners, negative inside.
fn box_far(point: Vec2, half: Vec2, corner: f32) -> f32 {
    let far = point.abs() - (half - corner);
    far.max(Vec2::ZERO).length() + far.max_element().min(0.0) - corner
}

/// A man of a counter: where he stands, how large, his pose and what he holds.
type Man = (f32, f32, &'static Pose, &'static Held);

/// The men of a counter, the last ones in front.
fn crew(look: &Look) -> Vec<Man> {
    use lisiere_rules::data::Model as M;
    match (look.figures, look.model) {
        (Figures::Squad, _) => vec![
            (-15.0, 1.22, &men::RUNNING, men::RIFLE_RUNNING),
            (-0.5, 1.32, &men::FIRING, men::RIFLE_FIRING),
            (11.5, 1.25, &men::AIMING, men::RIFLE_AIMING),
        ],
        (Figures::Scouts, _) => vec![
            (-9.0, 1.45, &men::RUNNING, men::RIFLE_RUNNING),
            (11.0, 1.45, &men::WATCHING, men::BINOCULARS),
        ],
        (Figures::Gunners, Some(M::Grenadiers)) => vec![
            (-9.0, 1.32, &men::FIRING, men::LAUNCHER_FIRING),
            (9.0, 1.3, &men::AIMING, men::LAUNCHER_AIMING),
        ],
        (Figures::Gunners, Some(M::HeavyRifle)) => vec![
            (4.0, 1.25, &men::LYING, men::HEAVY_RIFLE),
            (-15.0, 1.2, &men::WATCHING, men::BINOCULARS),
        ],
        (Figures::Gunners, Some(M::Tripod)) => vec![(-10.0, 1.4, &men::TENDING, &[])],
        (Figures::Gunners, _) => vec![
            (7.0, 1.3, &men::LYING, men::LIGHT_MACHINE_GUN),
            (-14.0, 1.3, &men::WATCHING, men::BINOCULARS),
        ],
        (Figures::Sniper, Some(M::HeavyRifle)) => vec![(-4.5, 1.45, &men::LYING, men::HEAVY_RIFLE)],
        (Figures::Sniper, _) => vec![(-2.0, 1.7, &men::LYING, men::SCOPED_RIFLE)],
        (Figures::Rocket, Some(M::Missile)) => vec![(-9.0, 1.35, &men::TENDING, &[])],
        (Figures::Rocket, Some(M::Stinger)) => vec![
            (13.5, 1.1, &men::WATCHING, men::BINOCULARS),
            (-3.0, 1.4, &men::SKYWARD, men::STINGER),
        ],
        (Figures::Rocket, model) => {
            let tube = match model {
                Some(M::Panzerfaust) => men::PANZERFAUST,
                Some(M::Rpg) => men::RPG,
                Some(M::Javelin) => men::JAVELIN,
                _ => men::BAZOOKA,
            };
            vec![
                (-15.0, 1.15, &men::TENDING, &[]),
                (4.0, 1.5, &men::SHOULDERING, tube),
            ]
        }
        (Figures::Engineers, Some(model @ (M::Flammenwerfer | M::FlameBottles))) => {
            let held = if model == M::Flammenwerfer {
                men::FLAMMENWERFER
            } else {
                men::FLAME_BOTTLES
            };
            vec![
                (-17.0, 1.2, &men::RUNNING, men::RIFLE_RUNNING),
                (-2.0, 1.4, &men::BURNING, held),
            ]
        }
        (Figures::Engineers, _) => vec![
            (-14.0, 1.25, &men::RUNNING, men::RIFLE_RUNNING),
            (2.0, 1.38, &men::SWEEPING, men::DETECTOR),
        ],
        (Figures::Leader, _) => vec![
            (14.0, 1.1, &men::WATCHING, men::BINOCULARS),
            (-4.0, 1.6, &men::LEADING, men::FIELD_GLASSES),
        ],
        (Figures::Spy, _) => vec![(0.0, 1.65, &men::LEADING, men::FIELD_GLASSES)],
        (Figures::Mortar, _) => vec![(-8.0, 1.35, &men::LOADING, &[])],
        (Figures::Gun, _) => vec![(-14.0, 1.2, &men::TENDING, &[])],
        (Figures::Flak, Some(M::Dshk)) => vec![(-6.0, 1.3, &men::SERVING, &[])],
        (Figures::Flak, Some(M::Shilka)) => Vec::new(),
        (Figures::Flak, _) => vec![(-11.0, 1.3, &men::TENDING, &[])],
        _ => Vec::new(),
    }
}

/// The figures of a counter.
fn scene(look: &Look) -> Scene {
    let palette = Palette::new(look.uniform, look.headgear, look.beret);
    let mut scene = Scene::default();
    if let Some(cast) = sculpt::creature(look.model) {
        // What floats or flies has its shadow under it.
        let lift = (cast.lowest() * CREATURE).min(2.6);
        if cast.floats() {
            scene.stand(-1.5, GROUND, 1.0);
            scene.limbs(INK, Style::Soft, &[(-12.0, 0.0, 0.35, 12.0, 0.0, 0.35)]);
            scene.creature(Picture::of(cast, Vec2::new(-1.5, GROUND + lift), CREATURE));
        } else {
            scene.creature(Picture::of(cast, Vec2::new(-1.5, GROUND), CREATURE));
        }
        return scene;
    }
    let machine = Machine::of(look.figures, look.model);
    if look.figures == Figures::Sniper {
        // He hides in front of a bush.
        scene.stand(-12.0, GROUND, 1.0);
        let bush = [
            (-6.0, 2.6, 2.8, -1.0, 4.4, 3.6),
            (-1.0, 4.4, 3.6, 4.0, 3.0, 2.6),
            (-9.0, 1.6, 1.8, 7.0, 1.6, 1.8),
        ];
        scene.limbs(Vec3::new(0.36, 0.45, 0.26), Style::Solid, &bush);
    }
    for (rank, (x, scale, pose, held)) in crew(look).into_iter().enumerate() {
        if look.figures == Figures::Leader && rank == 1 {
            // The aerial of the radio, behind the leader.
            scene.limbs(men::STEEL, Style::Solid, &[(-1.8, 10.6, 0.2, -3.0, 17.6, 0.14)]);
        }
        scene.stand(x, GROUND, scale);
        scene.man(pose, &palette, held);
    }
    // Those who serve a weapon are behind it. A vehicle is drawn taller than it is, to fill its card.
    if let Some(machine) =
        machine.filter(|_| !matches!(look.model, Some(Model::HeavyRifle | Model::Grenadiers)))
    {
        let (lift, tall) = match look.figures {
            Figures::Helicopter => (0.8, 1.12),
            Figures::Gun | Figures::Mortar | Figures::Gunners | Figures::Rocket => (0.0, 1.0),
            Figures::Flak if look.model != Some(Model::Shilka) => (0.0, 1.0),
            _ => (0.0, 1.25),
        };
        if look.figures == Figures::Helicopter {
            scene.stand(0.0, GROUND, 1.0);
            scene.limbs(INK, Style::Soft, &[(-11.0, 0.0, 0.3, 11.0, 0.0, 0.3)]);
        }
        scene.machine(machine, GROUND + lift, tall, &palette);
    }
    scene
}

/// The mark of a nation on its colour, for the base of a statue: its side in pixels, then its pixels.
pub fn badge(look: &Look) -> (u32, Vec<u8>) {
    const PIXELS: u32 = 64;
    let mut pixels = Vec::with_capacity((PIXELS * PIXELS * 4) as usize);
    for row in 0..PIXELS {
        for column in 0..PIXELS {
            let point =
                Vec2::new(column as f32 + 0.5, PIXELS as f32 - row as f32 - 0.5) / PIXELS as f32 - 0.5;
            let shade = mark(point * 13.0, look.emblem, look.color).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
            let [red, green, blue] = shade.to_array().map(|part| part as u8);
            pixels.extend([red, green, blue, 255]);
        }
    }
    (PIXELS, pixels)
}

fn mark(point: Vec2, emblem: Emblem, under: Vec3) -> Vec3 {
    let disc =
        |radius: f32, color: Vec3, under: Vec3| under.lerp(color, fade(0.15, -0.15, point.length() - radius));
    match emblem {
        Emblem::Roundel => {
            let red = disc(4.6, Vec3::new(0.72, 0.16, 0.15), under);
            let white = disc(3.1, Vec3::splat(0.95), red);
            disc(1.6, Vec3::new(0.13, 0.24, 0.5), white)
        }
        Emblem::RedRoundel => {
            let blue = disc(4.8, Vec3::new(0.13, 0.22, 0.48), under);
            let white = disc(3.3, Vec3::splat(0.95), blue);
            disc(1.8, Vec3::new(0.74, 0.14, 0.15), white)
        }
        Emblem::Star => star(point, 5.2, Vec3::splat(0.97), under),
        Emblem::RedStar => star(
            point,
            4.4,
            Vec3::new(0.72, 0.12, 0.1),
            star(point, 5.8, Vec3::splat(0.95), under),
        ),
        Emblem::GoldStar | Emblem::HalfStar => {
            let far = point.abs() - Vec2::new(5.8, 4.6);
            let red = Vec3::new(0.74, 0.12, 0.12);
            let field = if emblem == Emblem::HalfStar && point.y < 0.0 {
                Vec3::new(0.16, 0.34, 0.62)
            } else {
                red
            };
            let flag = under.lerp(field, fade(0.15, -0.15, far.max_element()));
            star(point, 3.6, Vec3::new(0.98, 0.82, 0.2), flag)
        }
        Emblem::Stripes => {
            let far = point.abs() - Vec2::new(5.8, 4.2);
            // Three red stripes on yellow.
            let stripe = [-1.7, 0.0, 1.7].iter().map(|y| (point.y - y).abs() - 0.42);
            let stripe = fade(0.12, -0.12, stripe.fold(f32::MAX, f32::min));
            let flag = Vec3::new(0.96, 0.8, 0.24).lerp(Vec3::new(0.76, 0.14, 0.13), stripe);
            under.lerp(flag, fade(0.15, -0.15, far.max_element()))
        }
        Emblem::Tricolour => {
            let far = point.abs() - Vec2::new(5.0, 3.6);
            let band = if point.x < -1.67 {
                Vec3::new(0.1, 0.42, 0.24)
            } else if point.x < 1.67 {
                Vec3::splat(0.95)
            } else {
                Vec3::new(0.74, 0.14, 0.15)
            };
            under.lerp(band, fade(0.15, -0.15, far.max_element()))
        }
        Emblem::FlatBars => {
            let far = point.abs() - Vec2::new(5.0, 3.6);
            let band = if point.y > 1.2 {
                Vec3::new(0.74, 0.14, 0.15)
            } else if point.y > -1.2 {
                Vec3::splat(0.95)
            } else {
                Vec3::splat(0.12)
            };
            under.lerp(band, fade(0.15, -0.15, far.max_element()))
        }
        Emblem::DarkBars => {
            let far = point.abs() - Vec2::new(5.0, 3.6);
            let band = if point.x < -1.67 {
                Vec3::splat(0.12)
            } else if point.x < 1.67 {
                Vec3::new(0.74, 0.14, 0.15)
            } else {
                Vec3::new(0.1, 0.42, 0.24)
            };
            under.lerp(band, fade(0.15, -0.15, far.max_element()))
        }
        Emblem::Eye => {
            // Between two arcs, with a slit in the middle.
            let lids = (point - Vec2::Y * 3.4)
                .length()
                .max((point + Vec2::Y * 3.4).length())
                - 6.2;
            let dark = under.lerp(Vec3::new(0.2, 0.07, 0.06), fade(0.15, -0.15, lids - 0.7));
            let green = dark.lerp(Vec3::new(0.78, 0.88, 0.2), fade(0.15, -0.15, lids));
            let slit = Vec2::new(point.x * 3.2, point.y).length() - 2.5;
            green.lerp(INK, fade(0.2, -0.2, slit))
        }
        Emblem::Globe => {
            // A blue disc in a white ring, its equator, two parallels and three meridians.
            let sea = disc(
                4.2,
                Vec3::new(0.12, 0.33, 0.6),
                disc(5.0, Vec3::splat(0.96), under),
            );
            let far = point.length();
            let bend =
                |wide: f32| (Vec2::new(point.x * 4.2 / wide, point.y).length() - 4.2).abs() * wide / 4.2;
            let parallels = point.y.abs().min((point.y.abs() - 2.2).abs());
            let lines = point.x.abs().min(bend(2.3)).min(parallels) - 0.2;
            sea.lerp(Vec3::splat(0.96), fade(0.15, -0.15, lines) * fade(4.3, 4.1, far))
        }
        Emblem::Cross => {
            let arms = |half: f32, long: f32| {
                let far = point.abs();
                (far.x - half)
                    .max(far.y - long)
                    .min((far.y - half).max(far.x - long))
            };
            let white = under.lerp(Vec3::splat(0.95), fade(0.15, -0.15, arms(1.9, 4.6)));
            white.lerp(INK, fade(0.15, -0.15, arms(1.0, 4.6)))
        }
    }
}

/// A star with five points, `size` from its centre to each of them.
fn star(point: Vec2, size: f32, color: Vec3, under: Vec3) -> Vec3 {
    let far = point.length();
    // Folded onto half of one of the five points.
    let turn = std::f32::consts::TAU / 5.0;
    let angle = (point.x.atan2(point.y) + 5.5 * turn).rem_euclid(turn) - turn / 2.0;
    let folded = Vec2::new(far * angle.sin().abs(), far * angle.cos());
    let (tip, hollow) = (
        Vec2::new(0.0, size),
        Vec2::from_angle(turn.mul_add(-0.5, 1.570_796_4)) * (0.385 * size),
    );
    let side = hollow - tip;
    let gap = side.perp_dot(folded - tip) / side.length();
    under.lerp(color, fade(0.15, -0.15, gap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::data::GameData;

    fn plain(figures: Figures, beret: Option<Vec3>) -> Look {
        Look {
            color: Vec3::splat(0.7),
            emblem: Emblem::Cross,
            figures,
            model: None,
            headgear: Headgear::Helmet,
            beret,
            uniform: Vec3::splat(0.3),
        }
    }

    /// Every counter of the game.
    fn looks() -> Vec<(String, Look)> {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let look = |(key, kind): (&String, &Unit)| (key.clone(), Look::of(kind, &data.nations[&kind.nation]));
        data.units.iter().map(look).collect()
    }

    #[test]
    fn a_counter_is_solid_inside_and_clear_outside() {
        let (side, pixels) = counter(&plain(Figures::Squad, None), false);
        let opacity = |x: u32, y: u32| pixels[((y * side + x) * 4 + 3) as usize];
        assert_eq!(pixels.len(), (side * side * 4) as usize);
        assert_eq!(opacity(side / 2, side / 2), 255);
        assert_eq!(opacity(0, 0), 0);
    }

    #[test]
    fn a_mirror_turns_the_figures_and_nothing_else() {
        let look = plain(Figures::Tank, None);
        let ((side, right), (_, left)) = (counter(&look, false), counter(&look, true));
        let pixel = |pixels: &[u8], x: f32, y: f32| {
            let (column, row) = ((x + SIDE / 2.0) * DETAIL, (SIDE / 2.0 - y) * DETAIL);
            let at = ((row as u32 * side + column as u32) * 4) as usize;
            pixels[at..at + 4].to_vec()
        };
        let mut turned = 0;
        for step in 0..540u16 {
            let x = f32::from(step) / 10.0 - 27.0;
            // The band of the values.
            assert_eq!(pixel(&right, x, BAND - 5.0), pixel(&left, x, BAND - 5.0));
            turned += u32::from(pixel(&right, x, 0.0) != pixel(&left, x, 0.0));
        }
        assert_eq!(pixel(&right, MARK.x, MARK.y), pixel(&left, MARK.x, MARK.y));
        assert!(turned > 50, "the tank has not turned");
    }

    #[test]
    fn berets_take_the_place_of_helmets() {
        let green = Vec3::new(0.0, 1.0, 0.0);
        for figures in [
            Figures::Squad,
            Figures::Scouts,
            Figures::Gunners,
            Figures::Leader,
            Figures::Spy,
            Figures::Sniper,
        ] {
            let greens = |beret| {
                let (_, pixels) = counter(&plain(figures, beret), false);
                let green = |pixel: &&[u8]| pixel[1] > 200 && pixel[0] < 40;
                pixels.chunks(4).filter(green).count()
            };
            assert_eq!(greens(None), 0);
            assert!(greens(Some(green)) > 100, "{figures:?}");
        }
        let tank = |beret| counter(&plain(Figures::Tank, beret), false);
        assert_eq!(tank(None), tank(Some(green)), "nobody to be seen in a tank");
    }

    #[test]
    fn a_star_has_five_points() {
        let white = |x: f32, y: f32| mark(Vec2::new(x, y), Emblem::Star, Vec3::ZERO).x > 0.5;
        assert!(white(0.0, 0.0) && white(0.0, 4.5), "one point upwards");
        assert!(!white(0.0, -4.0) && !white(0.0, 6.0));
        assert!(white(4.1, 1.3) && white(-4.1, 1.3) && white(2.5, -3.5) && white(-2.5, -3.5));
        assert!(!white(2.4, 3.4) && !white(-2.4, 3.4));
    }

    #[test]
    fn figures_stay_on_their_card_and_clear_of_what_is_printed() {
        let mut wrong = Vec::new();
        for (key, look) in looks() {
            let scene = scene(&look);
            let mut clear = |point: Vec2, place: &str| {
                if scene.far(point) <= 0.0
                    && wrong
                        .last()
                        .is_none_or(|last| last != &(key.clone(), place.into()))
                {
                    wrong.push((key.clone(), place.to_string()));
                }
            };
            for step in -270..=270i16 {
                let along = f32::from(step) / 10.0;
                for point in [
                    Vec2::new(along, CARD / 2.0 - 1.5),
                    Vec2::new(CARD / 2.0 - 1.5, along),
                ] {
                    clear(point, "the edge");
                    clear(-point, "the edge");
                }
                // The values, below the band; the mark and the number of men, in the corners.
                clear(Vec2::new(along, BAND - 1.0), "the band");
                let turn = Vec2::from_angle(along);
                clear(MARK + turn * 5.0, "the mark");
                clear(PLATE.0 + turn * PLATE.1 * 0.9, "the number of men");
                // The same when the figures look to the left.
                let mirror = Vec2::new(-1.0, 1.0);
                clear((MARK + turn * 5.0) * mirror, "the mark, mirrored");
                clear(
                    (PLATE.0 + turn * PLATE.1 * 0.9) * mirror,
                    "the number of men, mirrored",
                );
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn two_units_of_an_army_never_share_a_counter() {
        let looks = looks();
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        for (index, (key, look)) in looks.iter().enumerate() {
            for (other, same) in &looks[..index] {
                let twins = look == same && data.units[key].name != data.units[other].name;
                assert!(!twins, "{key} and {other} look the same");
            }
        }
    }

    /// Writes every counter of the game as raw pictures, for `scripts/pions.py`:
    /// `LISIERE_PIONS=<folder> cargo test -p lisiere -- --ignored every_counter`.
    #[test]
    #[ignore = "writes files, for the booklet of counters"]
    fn every_counter_can_be_painted() {
        let target = std::env::var_os("LISIERE_PIONS").map(std::path::PathBuf::from);
        let looks = looks();
        let start = std::time::Instant::now();
        let only = std::env::var("LISIERE_UNIT").ok();
        for (key, look) in looks
            .iter()
            .filter(|(key, _)| only.as_ref().is_none_or(|only| only == key))
        {
            let (side, pixels) = counter(look, false);
            assert_eq!(pixels.len(), (side * side * 4) as usize, "{key}");
            if let Some(target) = &target {
                std::fs::write(target.join(format!("{key}.rgba")), pixels).expect("a folder to write in");
            }
        }
        println!("{} counters in {:?}", looks.len(), start.elapsed());
    }
}
