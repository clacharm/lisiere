//! What the men of the east wear on their heads.

use bevy::prelude::*;
use lisiere_rules::data::Headgear;

use super::Army;
use super::forge::stack;
use crate::figures::men;
use crate::figures::statues::Soldier;
use crate::solid::Solid;

/// The band of an officer's cap.
const BAND: Vec3 = Vec3::new(0.56, 0.17, 0.15);
const VISOR: Vec3 = Vec3::new(0.13, 0.12, 0.11);
const BEARD: Vec3 = Vec3::new(0.17, 0.14, 0.12);
const GREY_BEARD: Vec3 = Vec3::new(0.7, 0.69, 0.66);
/// The wool of the flat caps, and the cloth of the turbans.
const WOOLS: [Vec3; 3] = [
    Vec3::new(0.56, 0.42, 0.29),
    Vec3::new(0.52, 0.5, 0.45),
    Vec3::new(0.68, 0.58, 0.42),
];
const DARK_CLOTH: Vec3 = Vec3::new(0.2, 0.2, 0.23);
const SAND_CLOTH: Vec3 = Vec3::new(0.66, 0.6, 0.48);

pub fn hat(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    let (palette, head) = (soldier.palette, soldier.body.head);
    if palette.beret.is_some() {
        return false;
    }
    let color = palette.hat();
    let leads = *soldier.pose == men::LEADING;
    if army.afghan() {
        let hair = if leads { GREY_BEARD } else { BEARD };
        solid.ball(
            head + Vec3::new(0.7, 0.0, -1.1),
            Vec3::new(0.9, 1.05, 1.0),
            0.0,
            7,
            hair,
        );
    }
    match palette.headgear {
        Headgear::Flared if army == Army::Red => helmet(solid, head, 0.0, color),
        Headgear::Flared => helmet(solid, head, 0.3, color),
        Headgear::Peaked => peaked(solid, head, color),
        Headgear::Cap => sailor(solid, head, color),
        Headgear::Bush => panama(solid, head, color),
        Headgear::Pakol => pakol(solid, head, WOOLS[soldier.rank % WOOLS.len()]),
        Headgear::Turban => {
            let cloths = match army {
                _ if leads => [color; 3],
                Army::Insurgents => [DARK_CLOTH, color, SAND_CLOTH],
                _ => [color, SAND_CLOTH, DARK_CLOTH],
            };
            turban(solid, head, cloths[soldier.rank % cloths.len()]);
        }
        _ => return false,
    }
    true
}

/// A hat that sits level on the head, a little higher over the eyes.
fn tilted(head: Vec3, lean: f32) -> Transform {
    Transform::from_translation(head).with_rotation(Quat::from_rotation_y(-lean))
}

/// The steel helmet: a round bowl that flares over the ears and the neck. The later one is taller.
fn helmet(solid: &mut Solid, head: Vec3, taller: f32, color: Vec3) {
    let rings = [
        (-0.4, 2.7, 2.5),
        (0.1, 2.25, 2.1),
        (0.9, 2.1, 1.98),
        (1.6 + 0.5 * taller, 1.8, 1.7),
        (2.1 + taller, 1.2, 1.15),
        (2.36 + taller, 0.45, 0.42),
    ];
    stack(solid, tilted(head, 0.2), &rings, 12, color);
}

/// The cap of an officer: a wide flat top, a coloured band and a short visor.
fn peaked(solid: &mut Solid, head: Vec3, color: Vec3) {
    let place = tilted(head, 0.16);
    stack(solid, place, &[(0.55, 1.78, 1.72), (1.25, 1.78, 1.72)], 12, BAND);
    let top = [
        (1.25, 1.8, 1.75),
        (1.9, 2.55, 2.45),
        (2.25, 2.5, 2.4),
        (2.4, 1.6, 1.5),
    ];
    stack(solid, place, &top, 12, color);
    solid.within(place, |solid| {
        solid.ball(
            Vec3::new(1.75, 0.0, 0.62),
            Vec3::new(1.1, 1.45, 0.16),
            0.0,
            8,
            VISOR,
        );
    });
}

/// The flat cap of a sailor, with its two ribbons.
fn sailor(solid: &mut Solid, head: Vec3, color: Vec3) {
    let place = tilted(head, 0.1);
    let rings = [
        (0.6, 1.75, 1.7),
        (1.25, 1.75, 1.7),
        (1.4, 2.4, 2.3),
        (1.85, 2.4, 2.3),
        (2.0, 1.6, 1.5),
    ];
    stack(solid, place, &rings, 12, color);
    for y in [-0.4, 0.4] {
        let from = head + Vec3::new(-1.7, y, 0.9);
        solid.bar((from, 0.22), (from + Vec3::new(-0.7, y, -2.0), 0.18), 5, color);
    }
}

/// The soft sun hat of the hot countries.
fn panama(solid: &mut Solid, head: Vec3, color: Vec3) {
    let place = tilted(head, 0.12);
    stack(
        solid,
        place,
        &[(0.5, 3.3, 3.2), (0.8, 3.1, 3.0), (0.95, 1.7, 1.65)],
        14,
        color,
    );
    let crown = [(0.8, 1.75, 1.7), (1.9, 1.6, 1.55), (2.35, 1.0, 0.9)];
    stack(solid, place, &crown, 12, color * 0.94);
}

/// The flat woollen cap, with its thick rolled rim.
fn pakol(solid: &mut Solid, head: Vec3, color: Vec3) {
    let place = tilted(head, 0.08);
    let rim = [
        (0.5, 1.7, 1.65),
        (0.75, 2.15, 2.1),
        (1.2, 2.15, 2.1),
        (1.4, 1.8, 1.75),
    ];
    stack(solid, place, &rim, 12, color * 0.86);
    let top = [
        (1.35, 1.9, 1.85),
        (1.5, 2.4, 2.35),
        (1.85, 2.4, 2.35),
        (2.05, 1.5, 1.45),
    ];
    stack(solid, place, &top, 12, color);
}

/// A long cloth wound around the head, its end falling on a shoulder.
fn turban(solid: &mut Solid, head: Vec3, color: Vec3) {
    for (lean, lift, shade) in [(0.3, 0.9, 1.0), (-0.3, 1.2, 0.9)] {
        let place =
            Transform::from_translation(head + Vec3::Z * lift).with_rotation(Quat::from_rotation_x(lean));
        solid.within(place, |solid| {
            solid.ball(Vec3::ZERO, Vec3::new(2.25, 2.2, 1.0), 0.0, 10, color * shade);
        });
    }
    solid.ball(head + Vec3::Z * 1.75, Vec3::new(1.6, 1.6, 0.85), 0.0, 8, color);
    let knot = head + Vec3::new(-1.5, 1.2, 0.4);
    solid.bar(
        (knot, 0.6),
        (knot + Vec3::new(-0.5, 0.5, -2.6), 0.4),
        6,
        color * 0.92,
    );
}
