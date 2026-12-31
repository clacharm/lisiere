//! Helmets and caps.

use bevy::prelude::*;
use lisiere_rules::data::Headgear;

use super::{BLOTCHES, BRIGHT, LEATHER, camouflaged};
use crate::figures::statues::Soldier;
use crate::solid::Solid;

/// The cock feathers of the bersaglieri.
const FEATHERS: Vec3 = Vec3::new(0.09, 0.16, 0.13);
/// The dark green band of a German cap, and of the collar.
pub const BOTTLE: Vec3 = Vec3::new(0.2, 0.28, 0.23);

pub fn hat(solid: &mut Solid, soldier: &Soldier) -> bool {
    let (palette, head) = (soldier.palette, soldier.body.head);
    if palette.beret.is_some() {
        return false;
    }
    let color = palette.hat();
    match palette.headgear {
        Headgear::Stahlhelm => {
            stahlhelm(solid, head, color);
            if camouflaged(soldier.nation, soldier.look) {
                cover(solid, head);
            }
        }
        Headgear::Helmet => round_helmet(solid, head, color),
        Headgear::Plumed => {
            round_helmet(solid, head, color);
            plume(solid, head);
        }
        Headgear::Peaked => peaked(solid, head, palette.cloth),
        Headgear::Cap if soldier.nation == "italy" => side_cap(solid, head, color),
        Headgear::Cap => field_cap(solid, head, color),
        _ => return false,
    }
    true
}

/// One ring of a helmet around a head: how far forward and how high its middle is, its half length
/// and half width, and how much its front rises.
fn ring(head: Vec3, (forward, lift): (f32, f32), (long, wide): (f32, f32), tilt: f32) -> (Vec3, Vec3, Vec3) {
    (
        head + Vec3::new(forward, 0.0, lift),
        Vec3::new(long, 0.0, tilt),
        Vec3::Y * wide,
    )
}

/// The German helmet: a dome over a skirt that covers the ears and the neck, with a short visor.
pub fn stahlhelm(solid: &mut Solid, head: Vec3, color: Vec3) {
    let shell = [
        ring(head, (-0.3, -0.8), (2.75, 2.45), 0.4),
        ring(head, (-0.2, -0.05), (2.15, 1.95), 0.15),
        ring(head, (-0.1, 0.9), (2.05, 1.9), 0.0),
        ring(head, (-0.1, 1.7), (1.65, 1.5), 0.0),
        ring(head, (-0.1, 2.2), (0.9, 0.8), 0.0),
        ring(head, (-0.1, 2.35), (0.3, 0.3), 0.0),
    ];
    solid.tube(&shell, 12, color);
}

/// Blotches on a helmet cover.
fn cover(solid: &mut Solid, head: Vec3) {
    let spots = [
        (Vec3::new(0.9, 1.0, 1.6), 0),
        (Vec3::new(-1.1, -0.8, 1.7), 1),
        (Vec3::new(-1.5, 1.2, 0.7), 0),
        (Vec3::new(1.1, -1.3, 0.9), 1),
        (Vec3::new(-0.1, 0.2, 2.2), 1),
    ];
    for (at, tint) in spots {
        solid.ball(head + at * 0.82, Vec3::splat(0.75), 0.0, 6, BLOTCHES[tint]);
    }
}

/// The Italian helmet: round and deep, with a narrow rim.
fn round_helmet(solid: &mut Solid, head: Vec3, color: Vec3) {
    let shell = [
        ring(head, (0.0, -0.4), (2.3, 2.1), 0.12),
        ring(head, (0.0, 0.15), (2.08, 1.9), 0.05),
        ring(head, (0.0, 1.1), (1.95, 1.8), 0.0),
        ring(head, (0.0, 1.85), (1.45, 1.35), 0.0),
        ring(head, (0.0, 2.25), (0.7, 0.65), 0.0),
        ring(head, (0.0, 2.35), (0.25, 0.25), 0.0),
    ];
    solid.tube(&shell, 12, color);
}

/// Dark feathers that fall on the right side of the helmet.
fn plume(solid: &mut Solid, head: Vec3) {
    let root = head + Vec3::new(0.4, -1.6, 1.3);
    let tips = [
        (Vec3::new(-2.3, -2.5, 1.9), 1.0),
        (Vec3::new(-3.0, -2.3, 0.6), 1.0),
        (Vec3::new(-2.6, -3.0, -0.5), 1.5),
        (Vec3::new(-1.5, -3.2, -1.3), 1.0),
        (Vec3::new(-3.2, -1.7, -0.7), 1.0),
        (Vec3::new(-0.9, -3.0, 0.4), 1.5),
    ];
    for (tip, sheen) in tips {
        solid.bar((root, 0.5), (head + tip, 0.22), 5, FEATHERS * sheen);
    }
}

/// The cap of a German officer: a wide crown that rises in front, a dark band, a leather visor.
fn peaked(solid: &mut Solid, head: Vec3, cloth: Vec3) {
    let band = [
        ring(head, (0.0, 0.7), (1.62, 1.5), 0.0),
        ring(head, (0.0, 1.45), (1.66, 1.55), 0.0),
    ];
    solid.tube(&band, 10, BOTTLE);
    let crown = [
        ring(head, (0.0, 1.45), (1.7, 1.6), 0.0),
        ring(head, (0.15, 2.2), (2.35, 2.2), 0.4),
        ring(head, (0.1, 2.55), (1.9, 1.8), 0.45),
    ];
    solid.tube(&crown, 10, cloth * 0.95);
    solid.ball(
        head + Vec3::new(1.85, 0.0, 0.8),
        Vec3::new(0.95, 1.25, 0.16),
        0.0,
        8,
        LEATHER,
    );
    let cord = head + Vec3::new(1.64, 0.0, 1.05);
    solid.bar((cord - Vec3::Y, 0.13), (cord + Vec3::Y, 0.13), 4, BRIGHT);
}

/// The German field cap, with its short peak.
fn field_cap(solid: &mut Solid, head: Vec3, color: Vec3) {
    let crown = [
        ring(head, (0.0, 0.6), (1.7, 1.55), 0.0),
        ring(head, (0.05, 1.95), (1.6, 1.4), 0.1),
        ring(head, (0.05, 2.1), (1.3, 1.1), 0.1),
    ];
    solid.tube(&crown, 10, color);
    solid.ball(
        head + Vec3::new(1.8, 0.0, 0.75),
        Vec3::new(1.0, 1.15, 0.15),
        0.0,
        8,
        color * 0.85,
    );
}

/// The Italian side cap, long and narrow, its flap turned up.
fn side_cap(solid: &mut Solid, head: Vec3, color: Vec3) {
    solid.ball(
        head + Vec3::new(-0.1, 0.0, 1.3),
        Vec3::new(2.0, 1.4, 0.9),
        0.0,
        8,
        color,
    );
    solid.ball(
        head + Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(2.1, 1.5, 0.45),
        0.0,
        8,
        color * 1.2,
    );
}
