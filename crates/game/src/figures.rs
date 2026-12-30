//! Draws the counters: a card, soldiers seen from the side and the mark of their nation.

use bevy::math::{Vec2, Vec3};
use lisiere_rules::data::{Emblem, Figures};

use crate::noise::{fade, smooth, to_segment};

/// Pixels per unit of the board.
const DETAIL: f32 = 4.0;
/// Side of the picture, in units of the board. The shadow needs more room than the card.
pub const SIDE: f32 = 64.0;
/// Side of the card.
pub const CARD: f32 = 54.0;

const INK: Vec3 = Vec3::new(0.13, 0.13, 0.11);

/// A limb: two ends and a thickness, from the feet of the soldier.
type Limb = (f32, f32, f32, f32, f32);

/// Running, rifle in hand.
const RUNNING: [Limb; 14] = [
    (0.6, 17.0, 0.8, 17.0, 1.9),
    (0.4, 18.0, 0.6, 18.0, 2.5),
    (-2.2, 17.4, 3.3, 17.2, 0.55),
    (0.1, 13.2, -0.9, 8.6, 2.0),
    (-2.9, 13.0, -3.3, 10.2, 1.4),
    (-0.4, 7.6, 2.9, 5.2, 1.35),
    (2.9, 5.2, 2.2, 0.8, 1.05),
    (2.2, 0.6, 3.7, 0.5, 0.65),
    (-1.0, 7.6, -2.3, 4.0, 1.35),
    (-2.3, 4.0, -5.4, 2.4, 1.05),
    (-5.4, 2.4, -5.9, 1.2, 0.65),
    (0.5, 13.0, 2.4, 9.8, 0.95),
    (2.4, 9.8, 5.0, 10.8, 0.8),
    (-1.6, 8.7, 9.2, 12.3, 0.5),
];

/// Standing, firing from the shoulder.
const FIRING: [Limb; 13] = [
    (0.6, 17.3, 0.8, 17.3, 1.9),
    (0.4, 18.3, 0.6, 18.3, 2.5),
    (-2.2, 17.7, 3.3, 17.5, 0.55),
    (-0.2, 13.4, -0.4, 8.6, 2.0),
    (-2.9, 13.0, -3.0, 10.2, 1.3),
    (0.2, 7.8, 2.0, 4.2, 1.35),
    (2.0, 4.2, 2.4, 0.8, 1.05),
    (2.4, 0.6, 3.8, 0.5, 0.65),
    (-0.8, 7.8, -2.4, 4.2, 1.35),
    (-2.4, 4.2, -3.6, 0.7, 1.05),
    (0.4, 13.6, 3.0, 12.6, 0.95),
    (3.0, 12.6, 5.4, 15.0, 0.8),
    (0.6, 14.8, 11.5, 15.6, 0.5),
];

/// Kneeling, looking through binoculars.
const WATCHING: [Limb; 11] = [
    (0.6, 13.0, 0.8, 13.0, 1.9),
    (0.4, 14.0, 0.6, 14.0, 2.5),
    (-2.2, 13.4, 3.3, 13.2, 0.55),
    (0.0, 9.4, -0.8, 5.0, 2.0),
    (-2.8, 9.0, -3.2, 6.2, 1.3),
    (-0.4, 4.4, 3.4, 4.2, 1.35),
    (3.4, 4.2, 3.2, 0.7, 1.05),
    (-0.8, 4.2, -1.2, 1.0, 1.35),
    (-1.2, 0.9, -5.4, 0.7, 0.95),
    (0.5, 9.4, 3.6, 9.6, 0.95),
    (3.6, 9.6, 3.6, 12.6, 0.8),
];

/// Lying behind a machine gun on its bipod.
const LYING: [Limb; 9] = [
    (2.4, 5.0, 2.6, 5.0, 1.8),
    (2.0, 6.0, 2.2, 6.0, 2.4),
    (-0.4, 5.4, 4.9, 5.2, 0.55),
    (0.8, 3.0, -4.4, 2.0, 1.7),
    (-4.4, 1.9, -11.0, 1.1, 1.1),
    (1.2, 2.8, 5.0, 3.0, 0.85),
    (4.2, 4.0, 12.4, 4.8, 0.75),
    (9.6, 4.4, 8.4, 0.5, 0.35),
    (9.6, 4.4, 10.8, 0.5, 0.35),
];

/// A mortar: its tube, its legs and its plate.
const MORTAR: [Limb; 4] = [
    (-3.0, 1.6, 4.6, 13.0, 1.35),
    (3.0, 9.6, 6.4, 0.6, 0.5),
    (3.0, 9.6, 3.4, 0.6, 0.5),
    (-5.4, 0.7, -1.2, 0.7, 0.8),
];

/// A light gun: barrel, shield, wheel and trail.
const GUN: [Limb; 6] = [
    (-2.0, 6.4, 13.6, 7.6, 0.75),
    (12.6, 7.5, 13.6, 7.6, 1.1),
    (0.6, 3.4, 1.8, 11.4, 0.8),
    (-3.0, 6.0, 1.0, 6.4, 1.5),
    (-0.6, 3.4, -0.6, 3.4, 3.3),
    (-1.0, 4.6, -11.0, 0.9, 0.85),
];

/// A tank seen from the side: tracks, hull, turret and gun.
const TANK: [Limb; 7] = [
    (-10.5, 2.8, 10.5, 2.8, 2.8),
    (-8.5, 6.6, 9.0, 6.6, 2.0),
    (9.0, 6.6, 12.0, 4.8, 1.2),
    (-3.6, 10.6, 2.4, 10.6, 2.4),
    (-1.4, 13.2, 0.6, 13.2, 1.0),
    (2.0, 10.8, 15.0, 11.4, 0.7),
    (14.0, 11.4, 15.0, 11.4, 1.0),
];

/// A smaller one, with a short gun.
const LIGHT_TANK: [Limb; 6] = [
    (-8.0, 2.8, 8.0, 2.8, 2.8),
    (-6.0, 6.6, 6.0, 6.6, 1.9),
    (6.0, 6.6, 9.0, 4.8, 1.1),
    (-2.6, 10.2, 1.2, 10.2, 2.2),
    (-1.2, 12.6, 0.0, 12.6, 0.9),
    (1.0, 10.4, 9.0, 10.8, 0.6),
];

/// An armoured car: two wheels, a sloped body and a small turret.
const ARMOURED_CAR: [Limb; 7] = [
    (-6.6, 2.7, -6.6, 2.7, 2.7),
    (6.4, 2.7, 6.4, 2.7, 2.7),
    (-8.5, 5.8, 8.8, 5.6, 1.5),
    (-6.2, 7.8, 5.0, 7.8, 1.6),
    (-2.8, 11.0, 1.0, 11.0, 1.8),
    (1.0, 11.0, 10.5, 11.4, 0.55),
    (-4.0, 9.6, -5.4, 16.0, 0.25),
];

/// A truck: two wheels, a bonnet, a cab and a cover over the back.
const TRUCK: [Limb; 9] = [
    (-7.0, 2.6, -7.0, 2.6, 2.6),
    (7.4, 2.6, 7.4, 2.6, 2.6),
    (-11.0, 5.2, 11.4, 5.2, 0.9),
    (-10.0, 8.0, 1.0, 8.0, 2.2),
    (-9.6, 12.0, 0.6, 12.0, 2.6),
    (4.4, 7.4, 4.4, 11.6, 1.5),
    (3.4, 13.2, 5.6, 13.2, 0.7),
    (7.0, 7.4, 10.6, 7.0, 1.6),
    (10.8, 5.4, 11.6, 5.4, 1.0),
];

/// A half-track: a wheel in front, tracks behind, and a machine gun above the open body.
const HALF_TRACK: [Limb; 8] = [
    (-8.4, 2.6, 1.0, 2.6, 2.6),
    (8.6, 2.5, 8.6, 2.5, 2.5),
    (-10.6, 6.6, 6.0, 6.4, 1.5),
    (-10.6, 8.8, 3.4, 8.8, 1.4),
    (3.4, 8.8, 5.2, 7.2, 1.3),
    (6.0, 6.6, 11.2, 5.6, 1.4),
    (0.4, 10.0, 0.4, 12.2, 0.5),
    (-2.4, 12.6, 6.4, 13.2, 0.6),
];

/// A landing craft on the water: hull, side, ramp, helmets above the edge, and the helmsman behind.
const BARGE: [Limb; 10] = [
    (-9.6, 3.4, 9.4, 3.4, 1.7),
    (-10.6, 6.6, 10.4, 6.8, 1.6),
    (9.6, 4.0, 13.2, 9.6, 0.9),
    (-9.6, 8.6, -9.6, 11.6, 1.7),
    (-9.6, 14.4, -9.6, 14.4, 1.5),
    (-4.2, 9.8, -4.2, 9.8, 1.5),
    (0.0, 9.8, 0.0, 9.8, 1.5),
    (4.2, 9.8, 4.2, 9.8, 1.5),
    (-15.0, 0.6, -5.0, 0.6, 0.35),
    (1.0, 0.6, 14.0, 0.6, 0.35),
];

/// A larger one, with a tank above its edge.
const TANK_BARGE: [Limb; 9] = [
    (-11.0, 3.2, 10.6, 3.2, 1.9),
    (-12.0, 6.4, 11.6, 6.6, 1.5),
    (11.0, 4.0, 14.2, 9.8, 0.9),
    (-11.0, 8.4, -11.0, 13.6, 1.6),
    (-5.4, 9.4, 5.0, 9.4, 1.4),
    (-2.6, 12.2, 1.6, 12.2, 1.6),
    (1.6, 12.4, 10.0, 12.8, 0.6),
    (-15.0, 0.4, -6.0, 0.4, 0.35),
    (0.0, 0.4, 14.6, 0.4, 0.35),
];

/// A light gun that points at the sky: two barrels, mount, feet, shield and a gunner.
const FLAK: [Limb; 9] = [
    (-1.0, 6.4, 7.6, 16.6, 0.6),
    (0.8, 5.4, 9.4, 15.6, 0.6),
    (-2.6, 4.6, 0.8, 7.2, 1.5),
    (-0.6, 5.0, -0.6, 2.0, 1.2),
    (-7.6, 0.9, 7.0, 0.9, 0.9),
    (3.4, 5.2, -0.8, 10.6, 0.6),
    (-6.8, 9.6, -6.8, 9.6, 1.9),
    (-7.6, 7.0, -8.0, 3.6, 1.5),
    (-6.8, 6.8, -2.6, 5.6, 0.8),
];

/// A warship from the side: hull, turrets and their guns, bridge, funnel, mast.
const SHIP: [Limb; 12] = [
    (-12.6, 3.6, 12.0, 3.6, 1.5),
    (-13.4, 5.4, 14.6, 5.8, 1.0),
    (6.6, 7.4, 8.4, 7.4, 1.4),
    (8.4, 7.8, 13.0, 9.0, 0.5),
    (-9.4, 7.4, -7.6, 7.4, 1.4),
    (-9.4, 7.8, -13.8, 9.0, 0.5),
    (1.6, 7.6, 1.6, 12.4, 1.9),
    (-3.6, 7.4, -3.9, 12.0, 1.3),
    (1.4, 12.4, 1.2, 18.6, 0.4),
    (-0.8, 16.0, 3.2, 16.0, 0.35),
    (-15.0, 1.0, -5.0, 1.0, 0.35),
    (0.0, 1.0, 14.6, 1.0, 0.35),
];

/// A helicopter from the side: cabin, tail, its small rotor, mast, blades and skids.
const HELICOPTER: [Limb; 9] = [
    (-3.4, 7.6, 5.4, 7.2, 3.0),
    (-4.6, 9.0, -14.0, 10.6, 0.9),
    (-14.0, 10.6, -15.2, 14.0, 0.8),
    (0.4, 10.0, 0.4, 13.6, 0.8),
    (-13.6, 14.2, 14.6, 14.2, 0.45),
    (-2.6, 4.8, -3.2, 2.2, 0.35),
    (3.6, 4.6, 4.2, 2.2, 0.35),
    (-6.0, 1.9, 7.4, 1.9, 0.5),
    (7.4, 1.9, 8.8, 2.9, 0.4),
];

/// A mine detector: its handle and its plate on the ground. Goes with a man looking down.
const DETECTOR: [Limb; 2] = [(3.4, 9.4, 11.0, 1.2, 0.55), (9.0, 0.8, 13.4, 0.8, 0.8)];

/// A tube on the shoulder, and the arm that holds it. Goes with a kneeling man.
const LAUNCHER: [Limb; 3] = [
    (-6.5, 10.6, 11.5, 12.2, 0.95),
    (0.5, 9.2, 4.6, 8.6, 0.95),
    (4.6, 8.6, 5.2, 11.4, 0.7),
];

/// The men, among all these figures.
const MEN: [&[Limb]; 4] = [&RUNNING, &FIRING, &WATCHING, &LYING];

/// Binoculars, lighter work than a rifle.
const BINOCULARS: Limb = (3.0, 13.0, 5.0, 13.1, 0.85);

/// The picture of a counter: its side in pixels, then red, green, blue and opacity.
pub fn counter(color: Vec3, emblem: Emblem, figures: (Figures, Option<Vec3>)) -> (u32, Vec<u8>) {
    let side = (SIDE * DETAIL) as u32;
    let mut pixels = Vec::new();
    for row in 0..side {
        for column in 0..side {
            let point = Vec2::new(column as f32 + 0.5, side as f32 - row as f32 - 0.5) / DETAIL - SIDE / 2.0;
            let (shade, opacity) = paint(point, color, emblem, figures);
            let [red, green, blue] = (shade.clamp(Vec3::ZERO, Vec3::ONE) * 255.0)
                .to_array()
                .map(|part| part as u8);
            pixels.extend([red, green, blue, (opacity * 255.0) as u8]);
        }
    }
    (side, pixels)
}

fn paint(point: Vec2, color: Vec3, emblem: Emblem, (figures, beret): (Figures, Option<Vec3>)) -> (Vec3, f32) {
    let edge = card(point);
    let shadow = 0.5 * fade(2.5, -2.5, card(point - Vec2::new(2.2, -2.8)));
    let solid = fade(0.15, -0.15, edge);
    let grain = smooth(point * 3.0, 5) - 0.5;
    let mut shade = color * (1.0 + 0.05 * grain);
    // The thickness of the cardboard: lit above and on the left, dark below and on the right.
    let rim = fade(-1.4, -0.6, edge);
    let lit = if point.y - point.x > 0.0 { 1.18 } else { 0.62 };
    shade = shade.lerp(color * lit, rim);

    let part = if beret.is_some() {
        Part::Bareheaded
    } else {
        Part::Helmeted
    };
    let far = outline(point, figures, part);
    shade = shade.lerp(color * 1.25, 0.8 * fade(1.1, 0.4, far));
    shade = shade.lerp(INK, fade(0.12, -0.12, far));
    if let Some(beret) = beret {
        let far = outline(point, figures, Part::Berets);
        shade = shade.lerp(INK, fade(0.45, 0.25, far));
        shade = shade.lerp(beret, fade(0.12, -0.12, far));
    }
    shade = mark(point - Vec2::new(-19.5, 19.5), emblem, shade);
    // The shadow only shows beside the card.
    let opacity = solid + shadow * (1.0 - solid);
    (shade * (solid / opacity.max(1e-3)), opacity)
}

/// Distance to the edge of the card, negative inside.
fn card(point: Vec2) -> f32 {
    let corner = 3.0;
    let far = point.abs() - (CARD / 2.0 - corner);
    far.max(Vec2::ZERO).length() + far.max_element().min(0.0) - corner
}

/// What is drawn of the soldiers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Helmeted,
    /// Without the helmets, for those who wear berets.
    Bareheaded,
    /// Only the berets.
    Berets,
}

/// Distance to a part of the soldiers, negative inside.
fn outline(point: Vec2, figures: Figures, part: Part) -> f32 {
    let figure = |limbs: &[Limb], x: f32, y: f32, scale: f32| {
        let local = (point - Vec2::new(x, y)) / scale;
        let far = |(ax, ay, bx, by, thick): &Limb| {
            to_segment(local, Vec2::new(*ax, *ay), Vec2::new(*bx, *by)) - thick
        };
        // A man begins with his head, then his helmet and its edge.
        let head = MEN.contains(&limbs).then(|| limbs[1]);
        let nearest =
            match (part, head) {
                (Part::Helmeted, _) | (Part::Bareheaded, None) => {
                    limbs.iter().map(far).fold(f32::MAX, f32::min)
                }
                (Part::Bareheaded, Some(_)) => {
                    let rest = limbs.iter().take(1).chain(&limbs[3..]);
                    rest.map(far).fold(f32::MAX, f32::min)
                }
                (Part::Berets, None) => f32::MAX,
                // Flat, and falling behind the head.
                (Part::Berets, Some((x, y, ..))) => far(&(x - 2.0, y + 0.3, x + 1.6, y + 0.9, 1.35))
                    .min(far(&(x - 2.9, y - 0.7, x - 1.8, y + 0.2, 1.1))),
            };
        nearest * scale
    };
    match figures {
        Figures::Scouts => figure(&RUNNING, -7.0, -8.0, 1.25)
            .min(figure(&WATCHING, 11.0, -8.0, 1.25))
            .min(figure(&[BINOCULARS], 11.0, -8.0, 1.25)),
        Figures::Squad => figure(&RUNNING, -13.0, -7.0, 1.12)
            .min(figure(&FIRING, 1.5, -5.0, 1.12))
            .min(figure(&RUNNING, 14.0, -9.0, 1.12)),
        Figures::Gunners => figure(&WATCHING, -9.0, -3.5, 1.15)
            .min(figure(&[BINOCULARS], -9.0, -3.5, 1.15))
            .min(figure(&LYING, 8.0, -9.0, 1.2)),
        Figures::Sniper => figure(&LYING, 0.0, -7.0, 1.6),
        Figures::Mortar => figure(&WATCHING, -11.0, -7.0, 1.15)
            .min(figure(&[BINOCULARS], -11.0, -7.0, 1.15))
            .min(figure(&MORTAR, 9.0, -7.0, 1.4)),
        Figures::Rocket => figure(&WATCHING, -13.0, -8.0, 1.05)
            .min(figure(&WATCHING, 4.0, -8.0, 1.35).min(figure(&LAUNCHER, 4.0, -8.0, 1.35))),
        Figures::Gun => figure(&GUN, -2.0, -7.0, 1.55),
        Figures::Tank => figure(&TANK, -1.5, -8.0, 1.4),
        Figures::LightTank => figure(&LIGHT_TANK, 0.0, -8.0, 1.5),
        Figures::ArmouredCar => figure(&ARMOURED_CAR, 0.0, -8.0, 1.55),
        Figures::Truck => figure(&TRUCK, 0.0, -8.0, 1.5),
        Figures::HalfTrack => figure(&HALF_TRACK, 0.0, -8.0, 1.5),
        Figures::Barge => figure(&BARGE, 0.0, -8.0, 1.45),
        Figures::TankBarge => figure(&TANK_BARGE, 0.0, -8.0, 1.45),
        Figures::Flak => figure(&FLAK, 2.0, -8.0, 1.5),
        Figures::Helicopter => figure(&HELICOPTER, 0.0, -9.0, 1.45),
        Figures::Ship => figure(&SHIP, 0.0, -9.0, 1.4),
        Figures::Engineers => figure(&RUNNING, -12.5, -8.0, 1.12)
            .min(figure(&WATCHING, 5.0, -8.0, 1.3))
            .min(figure(&DETECTOR, 5.0, -8.0, 1.3)),
        Figures::Leader => figure(&WATCHING, -1.0, -8.0, 1.75).min(figure(&[BINOCULARS], -1.0, -8.0, 1.75)),
    }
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

    #[test]
    fn a_counter_is_solid_inside_and_clear_outside() {
        let (side, pixels) = counter(Vec3::splat(0.7), Emblem::Cross, (Figures::Squad, None));
        let opacity = |x: u32, y: u32| pixels[((y * side + x) * 4 + 3) as usize];
        assert_eq!(pixels.len(), (side * side * 4) as usize);
        assert_eq!(opacity(side / 2, side / 2), 255);
        assert_eq!(opacity(0, 0), 0);
    }

    #[test]
    fn berets_take_the_place_of_helmets() {
        let green = Vec3::new(0.0, 1.0, 0.0);
        for figures in [
            Figures::Squad,
            Figures::Scouts,
            Figures::Gunners,
            Figures::Leader,
            Figures::Sniper,
        ] {
            let greens = |beret| {
                let (_, pixels) = counter(Vec3::splat(0.7), Emblem::Cross, (figures, beret));
                let green = |pixel: &&[u8]| pixel[1] > 200 && pixel[0] < 40;
                pixels.chunks(4).filter(green).count()
            };
            assert_eq!(greens(None), 0);
            assert!(greens(Some(green)) > 100, "{figures:?}");
        }
        let far = outline(Vec2::ZERO, Figures::Tank, Part::Berets);
        assert!(far > SIDE, "nobody to be seen in a tank");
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
    fn soldiers_stay_on_their_card() {
        for figures in [
            Figures::Squad,
            Figures::Scouts,
            Figures::Gunners,
            Figures::Sniper,
            Figures::Mortar,
            Figures::Gun,
            Figures::Leader,
            Figures::Rocket,
            Figures::Tank,
            Figures::LightTank,
            Figures::ArmouredCar,
            Figures::Truck,
            Figures::HalfTrack,
            Figures::Barge,
            Figures::TankBarge,
            Figures::Flak,
            Figures::Ship,
            Figures::Helicopter,
            Figures::Engineers,
        ] {
            for step in -320..=320i16 {
                let along = f32::from(step) / 10.0;
                for point in [Vec2::new(along, CARD / 2.0), Vec2::new(CARD / 2.0, along)] {
                    for part in [Part::Helmeted, Part::Berets] {
                        assert!(outline(point, figures, part) > 0.0);
                        assert!(outline(-point, figures, part) > 0.0);
                    }
                }
            }
        }
    }
}
