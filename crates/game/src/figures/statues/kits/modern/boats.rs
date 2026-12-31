//! The boats of the commandos: the Zodiac and the fast ETRACO, each on a patch of sea.

use bevy::prelude::*;

use super::fittings::{aerial, crewman, heavy_gun};
use super::shape::{drum, prism, slab};
use super::{GUNMETAL, POLYMER};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::solid::Solid;

const FOAM: Vec3 = Vec3::new(0.86, 0.91, 0.93);
const RUBBER: Vec3 = Vec3::new(0.2, 0.21, 0.21);

/// Water around a hull, with its foam in front and behind.
fn sea(solid: &mut Solid, palette: &Palette, (back, front): (f32, f32), wide: f32) {
    let middle = Vec3::new(f32::midpoint(back, front), 0.0, 0.7);
    let half = Vec3::new((front - back) / 2.0, wide, 0.7);
    solid.block(middle, half, Tone::Water.color(palette));
    for (x, long, share) in [(front - 2.0, 1.8, 0.5), (back + 1.8, 2.0, 0.7)] {
        let size = Vec3::new(long, wide * share, 0.4);
        solid.ball(Vec3::new(x, 0.0, 1.4), size, 0.0, 9, FOAM);
    }
}

/// The round rubber sides of a boat, which meet at its bow.
fn tubes(solid: &mut Solid, (back, front): (f32, f32), wide: f32, lift: f32, thick: f32) {
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, side * y, lift + z);
        let knee = at(front - 6.0, wide, 0.0);
        let bow = at(front, 0.3, 1.7);
        drum(solid, at(back, wide, 0.0), knee, thick, 10, RUBBER);
        solid.ball(knee, Vec3::splat(thick), 0.0, 10, RUBBER);
        drum(solid, knee, bow, thick, 10, RUBBER);
        solid.ball(bow, Vec3::splat(thick), 0.0, 8, RUBBER);
        solid.ball(at(back, wide, 0.0), Vec3::splat(thick), 0.0, 8, RUBBER * 1.2);
        // The rope along the side.
        let rope = |x: f32| at(x, wide + thick, 0.2);
        solid.bar(
            (rope(back + 1.5), 0.12),
            (rope(front - 7.0), 0.12),
            4,
            FOAM * 0.75,
        );
    }
}

fn engine(solid: &mut Solid, at: Vec3) {
    solid.block(at + Vec3::Z * 1.6, Vec3::new(1.1, 0.8, 1.3), POLYMER * 1.2);
    solid.block(at - Vec3::Z * 1.2, Vec3::new(0.5, 0.25, 1.6), GUNMETAL);
}

/// The Zodiac: six men low on its sides, a small engine behind.
pub fn zodiac(solid: &mut Solid, palette: &Palette) {
    sea(solid, palette, (-15.5, 15.5), 7.4);
    tubes(solid, (-11.5, 13.0), 3.9, 2.6, 1.25);
    solid.block(
        Vec3::new(-1.6, 0.0, 2.2),
        Vec3::new(9.6, 3.6, 0.3),
        palette.hull * 0.6,
    );
    solid.block(
        Vec3::new(-11.0, 0.0, 3.0),
        Vec3::new(0.3, 3.4, 1.3),
        palette.hull * 0.7,
    );
    engine(solid, Vec3::new(-12.2, 0.0, 3.4));
    for x in [-7.4, -2.6, 2.4] {
        for side in [-2.9, 2.9] {
            crewman(solid, Vec3::new(x, side, 4.0), palette);
            let (butt, mouth) = (Vec3::new(x + 0.4, side * 0.8, 5.0), Vec3::new(x + 4.0, side, 6.2));
            solid.bar((butt, 0.22), (mouth, 0.14), 5, GUNMETAL);
        }
    }
}

/// The ETRACO: a long hard hull between its rubber sides, a tall frame behind, a heavy gun in front.
pub fn etraco(solid: &mut Solid, palette: &Palette) {
    let grey = Tone::Grey.color(palette);
    sea(solid, palette, (-18.5, 19.0), 8.0);
    let hull = [(-15.0, 1.2), (7.0, 1.2), (13.0, 4.8), (-15.0, 4.6)];
    prism(solid, &hull, |z| 1.6 + (z - 1.2) * 0.75, grey * 0.8);
    tubes(solid, (-15.0, 17.0), 4.5, 4.6, 1.3);
    solid.block(Vec3::new(-3.0, 0.0, 4.4), Vec3::new(12.0, 4.0, 0.25), grey * 0.7);
    for side in [-1.6, 1.6] {
        engine(solid, Vec3::new(-16.2, side, 5.2));
    }
    // The wheel, behind its windscreen.
    let desk = [(-1.6, 4.6), (1.8, 4.6), (1.2, 7.8), (-0.8, 8.2)];
    slab(solid, &desk, (-1.5, 1.5), grey);
    let glass = [(1.2, 7.8), (1.5, 7.8), (0.5, 9.8), (0.2, 9.8)];
    slab(solid, &glass, (-1.4, 1.4), Tone::Glass.color(palette));
    crewman(solid, Vec3::new(-3.0, 0.0, 6.4), palette);
    for side in [-2.2, 2.2] {
        crewman(solid, Vec3::new(-7.4, side, 5.6), palette);
        // The frame that carries the radar.
        let (foot, top) = (
            Vec3::new(-12.2, side * 1.5, 5.0),
            Vec3::new(-11.0, side * 1.3, 11.6),
        );
        solid.bar((foot, 0.3), (top, 0.3), 6, grey * 1.1);
        aerial(solid, top, 5.0);
    }
    let top = |y: f32| Vec3::new(-11.0, y, 11.6);
    solid.bar((top(-2.9), 0.3), (top(2.9), 0.3), 6, grey * 1.1);
    drum(solid, top(0.0), top(0.0) + Vec3::Z * 0.9, 1.1, 10, FOAM);
    let ring = Vec3::new(6.4, 0.0, 4.6);
    drum(solid, ring, ring + Vec3::Z * 2.4, 0.4, 8, GUNMETAL);
    heavy_gun(solid, ring + Vec3::Z * 3.0);
    crewman(solid, ring + Vec3::new(-2.6, 0.0, 1.4), palette);
}
