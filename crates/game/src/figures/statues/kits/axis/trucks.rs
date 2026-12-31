//! The trucks: the German one with its long bonnet, the Italian one with its cab over the engine.

use bevy::prelude::*;

use super::build::{lamp, pair, prism, slab, strip, tyres};
use crate::figures::machines::Tone;
use crate::figures::men::Palette;
use crate::solid::Solid;

/// The frame, the wheels, the wooden bed and its cover, from the back of the truck to `front`.
fn bed(solid: &mut Solid, palette: &Palette, front: f32) {
    let paint = palette.hull;
    tyres(solid, paint, (9.2, 4.2), 2.8, 0.7);
    tyres(solid, paint, (-8.4, 3.9), 2.8, 1.15);
    solid.block(Vec3::new(-0.2, 0.0, 3.9), Vec3::new(14.7, 2.2, 0.5), paint * 0.55);
    let (middle, half) = (f32::midpoint(-15.0, front), (front + 15.0) / 2.0);
    solid.block(
        Vec3::new(middle, 0.0, 4.9),
        Vec3::new(half, 4.9, 0.5),
        paint * 0.86,
    );
    let board = [(-15.0, 5.4), (front, 5.4), (front, 7.5), (-15.0, 7.5)];
    pair(solid, &board, (4.6, 4.9), paint * 0.94);
    for end in [-14.85, front - 0.15] {
        solid.block(Vec3::new(end, 0.0, 6.45), Vec3::new(0.15, 4.9, 1.05), paint * 0.9);
    }
    let posts = ((half * 2.0) / 3.4).round().max(2.0);
    let mut x = -14.6;
    while x < front {
        for way in [-1.0, 1.0] {
            solid.block(
                Vec3::new(x, way * 4.98, 6.45),
                Vec3::new(0.2, 0.1, 1.05),
                paint * 0.72,
            );
        }
        x += (half * 2.0 - 0.8) / posts;
    }
    cover(solid, Tone::Canvas.color(palette), (-14.6, front - 0.4));
}

/// The canvas over its hoops, open behind.
fn cover(solid: &mut Solid, canvas: Vec3, (back, front): (f32, f32)) {
    let arch = |x: f32, more: f32| -> Vec<Vec3> {
        [
            (-4.6, 7.3),
            (-4.6, 11.6),
            (-3.7, 12.9),
            (-1.6, 13.6),
            (1.6, 13.6),
            (3.7, 12.9),
            (4.6, 11.6),
            (4.6, 7.3),
        ]
        .iter()
        .map(|&(y, z): &(f32, f32)| Vec3::new(x, y * more, 10.4 + (z - 10.4) * more))
        .collect()
    };
    solid.between(&arch(back, 1.0), &arch(front, 1.0), canvas);
    let hoops = 4u8;
    for hoop in 0..=hoops {
        let x = back + (front - back) * f32::from(hoop) / f32::from(hoops);
        solid.between(&arch(x - 0.18, 1.025), &arch(x + 0.18, 1.025), canvas * 0.86);
    }
    solid.block(
        Vec3::new(back - 0.03, 0.0, 9.9),
        Vec3::new(0.05, 3.7, 2.4),
        canvas * 0.35,
    );
}

/// A pane of glass on each side of the middle of a windscreen drawn from the side.
fn windscreen(solid: &mut Solid, palette: &Palette, pane: &[(f32, f32)], wide: f32) {
    pair(solid, pane, (0.25, wide), Tone::Glass.color(palette));
}

/// The German truck: the engine in front under a narrow bonnet, between two round mudguards.
pub fn bonnet(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    bed(solid, palette, 2.4);
    let cab = [
        (2.8, 4.6),
        (8.0, 4.6),
        (8.0, 9.2),
        (7.0, 12.2),
        (3.2, 12.5),
        (2.8, 12.2),
    ];
    prism(solid, &cab, |_, z| if z > 12.0 { 4.1 } else { 4.5 }, paint);
    windscreen(
        solid,
        palette,
        &[(8.0, 9.5), (7.25, 11.8), (7.4, 11.85), (8.15, 9.55)],
        3.9,
    );
    for way in [-1.0, 1.0] {
        solid.block(
            Vec3::new(5.3, way * 4.5, 10.7),
            Vec3::new(1.3, 0.08, 0.95),
            Tone::Glass.color(palette),
        );
        let guard = [(5.6, 4.4), (7.0, 6.1), (9.4, 6.5), (11.6, 6.0), (13.0, 4.4)];
        strip(solid, &guard, 0.25, (way * 2.6, way * 5.1), paint * 0.9);
        lamp(solid, Vec3::new(12.2, way * 3.5, 6.9), 0.6, paint);
        solid.block(
            Vec3::new(4.6, way * 4.9, 4.3),
            Vec3::new(1.6, 0.5, 0.12),
            paint * 0.7,
        );
    }
    let engine = [(8.0, 4.8), (14.0, 4.8), (14.3, 7.4), (13.6, 8.2), (8.0, 9.0)];
    prism(
        solid,
        &engine,
        |x, z| (3.5 - 0.14 * (x - 8.0)) * if z > 8.0 { 0.8 } else { 1.0 },
        paint,
    );
    // The grille, between two uprights.
    solid.block(Vec3::new(14.3, 0.0, 6.4), Vec3::new(0.12, 2.1, 1.3), paint * 0.45);
    solid.block(Vec3::new(14.4, 0.0, 6.4), Vec3::new(0.12, 0.15, 1.4), paint * 0.9);
    solid.block(Vec3::new(14.75, 0.0, 3.9), Vec3::new(0.25, 4.7, 0.4), paint * 0.6);
}

/// The Italian truck: a tall flat front, the driver over the engine.
pub fn cab_over(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    bed(solid, palette, 6.6);
    let cab = [
        (7.0, 4.4),
        (14.2, 4.4),
        (14.6, 9.0),
        (14.0, 12.3),
        (7.4, 12.5),
        (7.0, 12.2),
    ];
    prism(solid, &cab, |_, z| if z > 12.0 { 4.2 } else { 4.7 }, paint);
    windscreen(
        solid,
        palette,
        &[(14.55, 9.6), (14.1, 11.9), (14.25, 11.95), (14.7, 9.65)],
        4.2,
    );
    for way in [-1.0, 1.0] {
        solid.block(
            Vec3::new(10.6, way * 4.7, 10.7),
            Vec3::new(1.6, 0.08, 0.95),
            Tone::Glass.color(palette),
        );
        let guard = [(5.8, 4.6), (7.2, 6.0), (11.2, 6.0), (12.6, 4.6)];
        strip(solid, &guard, 0.25, (way * 4.6, way * 5.2), paint * 0.86);
        lamp(solid, Vec3::new(14.7, way * 3.4, 5.6), 0.6, paint);
    }
    // The radiator fills the front.
    let face = [(14.45, 5.2), (14.6, 5.2), (14.9, 8.6), (14.75, 8.6)];
    slab(solid, &face, (-2.1, 2.1), paint * 0.45);
    for bar in [-1.4, -0.7, 0.0, 0.7, 1.4] {
        slab(
            solid,
            &face.map(|(x, z)| (x + 0.08, z)),
            (bar - 0.1, bar + 0.1),
            paint * 0.9,
        );
    }
    solid.block(Vec3::new(15.1, 0.0, 3.9), Vec3::new(0.25, 4.7, 0.4), paint * 0.6);
}
