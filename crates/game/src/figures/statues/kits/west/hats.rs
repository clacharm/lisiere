//! What the men of the three armies wear on their heads.

use bevy::prelude::*;
use lisiere_rules::data::Headgear;

use crate::figures::men::Palette;
use crate::figures::statues::Soldier;
use crate::solid::Solid;

use super::tools::{BRASS, LEATHER, ring};
use super::{Army, Grade};

/// The red top of a French kepi.
const MADDER: Vec3 = Vec3::new(0.66, 0.17, 0.15);
/// The bars painted behind American helmets.
const WHITE: Vec3 = Vec3::new(0.9, 0.9, 0.86);

pub fn hat(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    wear(
        solid,
        soldier.body.head,
        soldier.palette,
        army,
        Grade::of(soldier),
    )
}

/// Puts on a head what its army wears, when it is one of ours.
pub fn wear(solid: &mut Solid, head: Vec3, palette: &Palette, army: Army, grade: Grade) -> bool {
    if palette.beret.is_some() {
        return false;
    }
    let color = palette.hat();
    match (palette.headgear, army) {
        (Headgear::Adrian, _) => adrian(solid, head, color),
        (Headgear::Brodie, _) => brodie(solid, head, color),
        (Headgear::Helmet, _) => {
            pot(solid, head, color);
            bar_behind(solid, head, grade);
        }
        (Headgear::Kepi, _) => kepi(solid, head, color),
        (Headgear::Cap, Army::France) => side_cap(solid, head, color),
        (Headgear::Cap, Army::Britain) => comforter(solid, head, color),
        (Headgear::Cap, Army::Usa) => knit_cap(solid, head, color),
        _ => return false,
    }
    true
}

/// The French helmet of 1926: a bowl, a brim that falls all around, a crest and a badge.
fn adrian(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    solid.ball(up(0.4), Vec3::new(1.8, 1.72, 1.7), 1.0, 12, color);
    let brim = [
        ring(up(0.55), 1.8, 1.72),
        ring(up(-0.1) + Vec3::X * 0.1, 2.8, 2.25),
    ];
    solid.tube(&brim, 14, color * 0.93);
    // The crest runs from front to back.
    let crest = [
        (-1.6, 1.25, 0.14),
        (-0.9, 1.95, 0.3),
        (0.6, 2.2, 0.3),
        (1.4, 1.5, 0.14),
    ];
    for pair in crest.windows(2) {
        let [from, to] = [pair[0], pair[1]].map(|(x, z, thick)| (up(z) + Vec3::X * x, thick));
        solid.bar(from, to, 5, color * 1.12);
    }
    solid.ball(
        up(0.95) + Vec3::X * 1.62,
        Vec3::new(0.2, 0.42, 0.42),
        0.0,
        6,
        color * 0.7,
    );
}

/// The flat British helmet: a shallow bowl in the middle of a wide brim.
fn brodie(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    solid.ball(up(0.9), Vec3::new(1.8, 1.72, 1.15), 1.0, 12, color);
    solid.tube(
        &[ring(up(1.05), 1.85, 1.75), ring(up(0.5), 3.15, 3.0)],
        16,
        color * 0.92,
    );
    // Its strap, under the chin.
    for side in [-1.0, 1.0] {
        let (brim, chin) = (
            up(0.6) + Vec3::Y * side * 1.5,
            up(-1.5) + Vec3::new(0.75, side * 0.35, 0.0),
        );
        solid.bar((brim, 0.12), (chin, 0.12), 4, color * 1.3);
    }
}

/// The American helmet: a deep pot, lower behind, with a short peak.
fn pot(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    solid.ball(up(0.2), Vec3::new(2.05, 1.95, 2.0), 1.0, 12, color);
    // Its edge leans: high over the eyes, low on the neck.
    let lean = Vec3::new(2.0, 0.0, 0.32);
    let edge = [
        (up(0.2), Vec3::X * 2.05, Vec3::Y * 1.95),
        (up(-0.3) - Vec3::X * 0.1, lean, Vec3::Y * 1.92),
    ];
    solid.tube(&edge, 12, color);
    solid.ball(
        up(0.0) + Vec3::X * 1.75,
        Vec3::new(0.7, 1.35, 0.2),
        0.0,
        8,
        color * 0.93,
    );
}

/// American leaders have a white bar behind their helmet: upright for an officer, flat for a sergeant.
fn bar_behind(solid: &mut Solid, head: Vec3, grade: Grade) {
    let half = match grade {
        Grade::Officer => Vec3::new(0.1, 0.22, 0.6),
        Grade::Sergeant => Vec3::new(0.1, 0.6, 0.22),
        Grade::Plain => return,
    };
    solid.block(head + Vec3::new(-2.02, 0.0, 0.75), half, WHITE);
}

/// The kepi of a French officer: a red top, a gold braid, a leather peak.
fn kepi(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    let crown = [
        ring(up(0.75), 1.6, 1.5),
        ring(up(2.55) + Vec3::X * 0.15, 1.72, 1.62),
    ];
    solid.tube(&crown, 12, color);
    solid.tube(
        &[ring(up(0.75), 1.66, 1.56), ring(up(1.2), 1.68, 1.58)],
        12,
        BRASS,
    );
    let top = [
        ring(up(2.5) + Vec3::X * 0.15, 1.5, 1.4),
        ring(up(2.68) + Vec3::X * 0.15, 1.5, 1.4),
    ];
    solid.tube(&top, 12, MADDER);
    solid.ball(
        up(0.8) + Vec3::X * 1.7,
        Vec3::new(1.0, 1.35, 0.14),
        0.0,
        8,
        LEATHER * 0.45,
    );
}

/// The French side cap, with its two points.
fn side_cap(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    let cap = [
        ring(up(0.7), 1.7, 1.45),
        ring(up(1.5), 1.95, 1.2),
        ring(up(2.25), 2.1, 0.3),
    ];
    solid.tube(&cap, 10, color);
    solid.tube(
        &[ring(up(0.7), 1.76, 1.5), ring(up(1.15), 1.9, 1.42)],
        10,
        color * 1.25,
    );
}

/// The woollen cap of the commandos, rolled around the head.
fn comforter(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    solid.ball(up(0.6), Vec3::new(1.7, 1.6, 1.75), 1.0, 10, color);
    solid.tube(
        &[ring(up(0.35), 1.85, 1.75), ring(up(1.05), 1.85, 1.75)],
        12,
        color * 1.25,
    );
    solid.ball(up(2.2) - Vec3::X * 0.5, Vec3::new(0.7, 0.6, 0.4), 0.0, 6, color);
}

/// The knitted American cap, with its small stiff peak.
fn knit_cap(solid: &mut Solid, head: Vec3, color: Vec3) {
    let up = |lift: f32| head + Vec3::Z * lift;
    solid.ball(up(0.5), Vec3::new(1.7, 1.6, 1.6), 1.0, 10, color);
    solid.tube(
        &[ring(up(0.3), 1.8, 1.7), ring(up(0.9), 1.8, 1.7)],
        12,
        color * 1.2,
    );
    solid.ball(
        up(0.75) + Vec3::X * 1.7,
        Vec3::new(0.65, 1.0, 0.13),
        0.0,
        6,
        color * 1.2,
    );
}
