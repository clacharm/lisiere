//! The German tanks.

use bevy::prelude::*;

use super::build::{
    Gear, TRACK, aerial, barrel, brake, cupola, hatch, lamp, prism, race, slab, stack, strip,
};
use super::{BEECH, GUNMETAL, RUST};
use crate::figures::men::Palette;
use crate::solid::Solid;

/// The hull of the three tanks of the first years: a tub between the tracks, a cabin over them, the
/// engine behind.
struct Chassis {
    gear: Gear,
    /// Where the hull ends, behind and in front.
    ends: (f32, f32),
    roof: f32,
    /// Where the cabin stands, from its back to its front.
    cabin: (f32, f32),
}

impl Chassis {
    /// The height of the mudguards.
    fn deck(&self) -> f32 {
        self.gear.top + 0.4
    }

    /// Half the width of the cabin.
    fn wide(&self) -> f32 {
        self.gear.band.1 - 0.4
    }

    fn build(&self, solid: &mut Solid, palette: &Palette) {
        let (paint, deck, wide) = (palette.hull, self.deck(), self.wide());
        let ((back, front), (rear, fore)) = (self.ends, self.cabin);
        let inner = self.gear.band.0;
        self.gear.build(solid, palette);
        let tub = [
            (back + 0.4, 1.3),
            (front - 2.6, 1.3),
            (front, 0.6 * deck),
            (front - 0.5, deck - 0.6),
            (fore + 0.4, deck),
            (back, deck),
        ];
        prism(solid, &tub, |_, _| inner, paint * 0.92);
        let cabin = [
            (rear, deck),
            (fore + 0.4, deck),
            (fore, self.roof),
            (rear + 0.3, self.roof),
        ];
        prism(solid, &cabin, |_, _| wide, paint);
        let engine = [
            (back, deck),
            (rear + 0.4, deck),
            (rear + 0.4, self.roof - 0.5),
            (back + 2.2, self.roof - 0.9),
            (back - 0.1, deck + 0.6),
        ];
        prism(solid, &engine, |_, _| wide - 0.6, paint * 0.96);
        let guard = [
            (back - 0.9, deck - 0.9),
            (back - 0.2, deck + 0.05),
            (front - 1.3, deck + 0.05),
            (front - 0.2, deck - 1.0),
        ];
        for way in [-1.0, 1.0] {
            strip(
                solid,
                &guard,
                0.25,
                (way * inner, way * (wide + 0.65)),
                paint * 0.9,
            );
        }
        self.fittings(solid, paint);
    }

    /// What is fixed on the hull: visor, machine gun, lids, lamps, spare track, exhaust, grilles.
    fn fittings(&self, solid: &mut Solid, paint: Vec3) {
        let (deck, wide, inner) = (self.deck(), self.wide(), self.gear.band.0);
        let ((back, front), (rear, fore)) = (self.ends, self.cabin);
        let face = fore + 0.25;
        solid.block(
            Vec3::new(face, 0.45 * wide, self.roof - 1.0),
            Vec3::new(0.14, 0.95, 0.32),
            paint * 0.5,
        );
        let ball = Vec3::new(face, -0.45 * wide, self.roof - 1.3);
        solid.ball(ball, Vec3::splat(0.6), 0.0, 6, paint * 0.8);
        solid.bar((ball, 0.16), (ball + Vec3::X * 1.6, 0.14), 4, GUNMETAL);
        let middle = f32::midpoint(fore, front) - 0.2;
        for way in [-1.0, 1.0] {
            let lid = Vec3::new(middle, way * 0.5 * inner, deck - 0.02);
            hatch(solid, lid, (0.22 * (front - fore), 0.32 * inner), paint * 0.84);
            lamp(
                solid,
                Vec3::new(front - 1.9, way * (inner + 1.1), deck + 0.6),
                0.5,
                paint,
            );
            let grille = [
                (rear - 0.5, self.roof - 0.42),
                (back + 2.8, self.roof - 0.78),
                (back + 2.8, self.roof - 0.95),
                (rear - 0.5, self.roof - 0.6),
            ];
            slab(
                solid,
                &grille,
                (way * 0.2 * wide, way * 0.72 * wide),
                paint * 0.55,
            );
        }
        let links = [
            (front + 0.05, 0.6 * deck + 0.2),
            (front + 0.35, 0.6 * deck + 0.2),
            (front - 0.1, deck - 0.7),
            (front - 0.4, deck - 0.7),
        ];
        slab(solid, &links, (-0.6 * inner, 0.6 * inner), TRACK);
        let pipe = Vec3::new(back - 0.5, 0.0, deck - 0.9);
        solid.bar(
            (pipe - Vec3::Y * 0.6 * inner, 0.65),
            (pipe + Vec3::Y * 0.6 * inner, 0.65),
            7,
            RUST,
        );
        // A jack and its block on the right mudguard, a shovel on the left one.
        solid.block(
            Vec3::new(fore + 1.6, -(inner + 1.2), deck + 0.4),
            Vec3::new(0.9, 0.45, 0.3),
            paint * 0.7,
        );
        let shovel = Vec3::new(fore + 0.8, inner + 1.3, deck + 0.22);
        solid.bar((shovel, 0.16), (shovel + Vec3::X * 2.6, 0.16), 4, BEECH);
        solid.block(shovel + Vec3::X * 3.0, Vec3::new(0.5, 0.4, 0.08), GUNMETAL);
    }
}

/// A turret seen from above: narrow in front, cut at the corners behind.
struct Turret {
    /// Its back and its front.
    span: (f32, f32),
    heights: (f32, f32),
    half: f32,
    /// How far to the left of the middle of the tank.
    shift: f32,
}

impl Turret {
    fn middle(&self) -> f32 {
        f32::midpoint(self.heights.0, self.heights.1)
    }

    /// Builds the turret with its mantlet, and gives back where its gun starts.
    fn build(&self, solid: &mut Solid, paint: Vec3) -> Vec3 {
        let ((back, front), half) = (self.span, self.half);
        let at = |share: f32| back + (front - back) * share;
        let right = [(front, 0.55), (at(0.62), 1.0), (at(0.2), 1.0), (back, 0.7)];
        let plan: Vec<(f32, f32)> = right
            .iter()
            .map(|&(x, wide)| (x, self.shift - wide * half))
            .chain(right.iter().rev().map(|&(x, wide)| (x, self.shift + wide * half)))
            .collect();
        stack(solid, &plan, self.heights, (0.88, 0.15), paint);
        let tall = self.heights.1 - self.heights.0;
        let mantlet = Vec3::new(front + 0.3, self.shift, self.middle() - 0.1);
        solid.block(mantlet, Vec3::new(0.45, 0.5 * half, 0.32 * tall), paint * 0.88);
        for way in [-1.0, 1.0] {
            let door = Vec3::new(at(0.42), self.shift + way * 0.95 * half, self.middle());
            solid.block(
                door,
                Vec3::new(0.16 * (front - back), 0.12, 0.3 * tall),
                paint * 0.86,
            );
        }
        mantlet + Vec3::X * 0.3
    }

    /// The box behind the turret.
    fn bin(&self, solid: &mut Solid, paint: Vec3) {
        let tall = self.heights.1 - self.heights.0;
        let at = Vec3::new(self.span.0 - 0.9, self.shift, self.middle() + 0.2);
        solid.block(at, Vec3::new(1.0, 0.62 * self.half, 0.36 * tall), paint * 0.92);
        hatch(
            solid,
            at + Vec3::Z * 0.36 * tall,
            (0.9, 0.55 * self.half),
            paint * 0.8,
        );
    }

    /// The middle of the ring it turns on, which stays on the roof of the hull.
    fn pivot(&self, solid: &mut Solid, paint: Vec3) -> Vec3 {
        let pivot = Vec3::new(
            f32::midpoint(self.span.0, self.span.1),
            self.shift,
            self.heights.0,
        );
        race(solid, pivot, 0.8 * self.half, paint);
        pivot
    }

    /// Where the cupola of the commander stands.
    fn top(&self, share: f32) -> Vec3 {
        let (back, front) = self.span;
        Vec3::new(back + (front - back) * share, self.shift, self.heights.1)
    }
}

pub fn panzer2(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let chassis = Chassis {
        gear: Gear {
            ends: (-11.0, 10.5),
            top: 4.4,
            band: (3.8, 6.2),
            wheels: (5, 1.5),
            rollers: 4,
            lapped: false,
        },
        ends: (-11.3, 11.3),
        roof: 8.8,
        cabin: (-4.0, 5.6),
    };
    chassis.build(solid, palette);
    let turret = Turret {
        span: (-4.4, 3.6),
        heights: (8.8, 11.9),
        half: 3.3,
        shift: 0.5,
    };
    let pivot = turret.pivot(solid, paint);
    solid.turning(pivot, |solid| {
        let root = turret.build(solid, paint * 1.06);
        // A thin cannon on the left, a machine gun on its right.
        let muzzle = barrel(solid, root + Vec3::Y * 0.7, (5.0, 0.1), 0.3, GUNMETAL * 1.2);
        solid.bar((muzzle, 0.42), (muzzle + Vec3::X * 0.5, 0.36), 6, GUNMETAL);
        barrel(solid, root - Vec3::Y * 0.9, (2.6, 0.0), 0.18, GUNMETAL);
        hatch(solid, turret.top(0.4), (1.5, 1.6), paint * 0.86);
        solid.block(
            turret.top(0.75) + Vec3::new(0.0, 0.9, 0.2),
            Vec3::new(0.3, 0.4, 0.2),
            paint * 0.7,
        );
    });
    aerial(solid, Vec3::new(-3.0, -5.2, 8.8), Vec3::new(-4.6, -5.2, 15.2));
}

pub fn panzer3(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let chassis = Chassis {
        gear: Gear {
            ends: (-14.0, 13.0),
            top: 4.6,
            band: (4.4, 7.0),
            wheels: (6, 1.2),
            rollers: 3,
            lapped: false,
        },
        ends: (-14.3, 14.3),
        roof: 9.2,
        cabin: (-5.6, 7.2),
    };
    chassis.build(solid, palette);
    let turret = Turret {
        span: (-5.6, 4.8),
        heights: (9.2, 12.7),
        half: 4.1,
        shift: 0.0,
    };
    let pivot = turret.pivot(solid, paint);
    solid.turning(pivot, |solid| {
        let root = turret.build(solid, paint * 1.06);
        turret.bin(solid, paint);
        solid.bar((root, 0.8), (root + Vec3::X * 1.6, 0.7), 8, paint * 0.8);
        barrel(solid, root + Vec3::X * 1.4, (4.4, 0.1), 0.42, paint * 0.72);
        barrel(
            solid,
            root + Vec3::new(0.0, -1.2, 0.1),
            (1.6, 0.0),
            0.16,
            GUNMETAL,
        );
        cupola(solid, turret.top(0.22), 1.35, paint);
    });
    aerial(solid, Vec3::new(-3.0, -6.2, 9.2), Vec3::new(-5.0, -6.2, 16.4));
}

pub fn panzer4(solid: &mut Solid, palette: &Palette, late: bool) {
    let paint = palette.hull;
    let gear = Gear {
        ends: (-15.5, 14.5),
        top: 4.6,
        band: (4.4, 7.0),
        wheels: (8, 0.95),
        rollers: 4,
        lapped: false,
    };
    let chassis = Chassis {
        gear,
        ends: (-15.8, 15.6),
        roof: 9.4,
        cabin: (-7.0, 8.2),
    };
    chassis.build(solid, palette);
    let turret = Turret {
        span: (-6.6, 4.8),
        heights: (9.4, 13.1),
        half: 4.3,
        shift: 0.0,
    };
    aerial(solid, Vec3::new(-4.0, -6.3, 9.4), Vec3::new(-6.2, -6.3, 16.8));
    if late {
        hull_skirts(solid, paint);
    }
    let pivot = turret.pivot(solid, paint);
    solid.turning(pivot, |solid| {
        let root = turret.build(solid, paint * 1.06);
        turret.bin(solid, paint);
        cupola(solid, turret.top(0.18), 1.4, paint);
        barrel(
            solid,
            root + Vec3::new(0.0, -1.3, 0.1),
            (1.6, 0.0),
            0.16,
            GUNMETAL,
        );
        if late {
            solid.bar((root, 0.85), (root + Vec3::X * 2.2, 0.7), 8, paint * 0.8);
            let muzzle = barrel(solid, root + Vec3::X * 2.0, (10.5, 0.2), 0.5, paint * 0.72);
            brake(solid, muzzle, 0.5, paint * 0.6);
            turret_skirts(solid, paint, &turret);
        } else {
            // The short gun of the first years.
            solid.bar((root, 1.0), (root + Vec3::X * 1.2, 0.95), 8, paint * 0.8);
            let muzzle = barrel(solid, root + Vec3::X, (3.2, 0.0), 0.75, paint * 0.72);
            solid.bar((muzzle - Vec3::X * 0.3, 0.86), (muzzle, 0.86), 8, paint * 0.62);
        }
    });
}

/// The thin plates hung along the hull of the late tanks.
fn hull_skirts(solid: &mut Solid, paint: Vec3) {
    for way in [-1.0, 1.0] {
        for plate in 0..5u8 {
            let x = -11.2 + 5.0 * f32::from(plate);
            let shade = if plate.is_multiple_of(2) { 0.9 } else { 0.84 };
            solid.block(
                Vec3::new(x, way * 7.75, 5.1),
                Vec3::new(2.38, 0.1, 2.3),
                paint * shade,
            );
        }
        let rail = Vec3::new(-0.7, way * 7.55, 7.45);
        solid.bar(
            (rail - Vec3::X * 12.6, 0.14),
            (rail + Vec3::X * 12.6, 0.14),
            4,
            paint * 0.6,
        );
    }
}

/// The thin plates around the sides and the back of their turret.
fn turret_skirts(solid: &mut Solid, paint: Vec3, turret: &Turret) {
    let half = turret.half;
    for way in [-1.0, 1.0] {
        solid.block(
            Vec3::new(-1.0, way * (half + 0.7), 11.55),
            Vec3::new(4.2, 0.1, 1.35),
            paint * 0.9,
        );
        let corner = [(-5.4, way * (half + 0.8)), (-9.4, way * 2.3)];
        let sheet = [
            corner[0],
            corner[1],
            (corner[1].0 + 0.25, corner[1].1),
            (corner[0].0 + 0.25, corner[0].1),
        ];
        stack(solid, &sheet, (10.2, 12.9), (1.0, 0.0), paint * 0.9);
    }
    solid.block(
        Vec3::new(turret.span.0 - 2.9, 0.0, 11.55),
        Vec3::new(0.1, 2.3, 1.35),
        paint * 0.86,
    );
}

pub fn tiger(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let gear = Gear {
        ends: (-17.5, 16.5),
        top: 5.8,
        band: (4.6, 7.8),
        wheels: (8, 2.0),
        rollers: 0,
        lapped: true,
    };
    gear.build(solid, palette);
    let tub = [
        (-17.2, 1.4),
        (14.0, 1.4),
        (17.0, 4.8),
        (16.6, 6.8),
        (12.2, 7.4),
        (-17.3, 7.4),
    ];
    prism(solid, &tub, |_, _| 4.6, paint * 0.92);
    let body = [(12.4, 6.3), (12.0, 10.8), (-17.2, 10.8), (-17.4, 6.3)];
    prism(solid, &body, |_, _| 7.6, paint);
    let guard = [(12.2, 6.4), (15.6, 6.4), (16.9, 5.0)];
    for way in [-1.0, 1.0] {
        strip(solid, &guard, 0.25, (way * 4.6, way * 8.0), paint * 0.9);
    }
    tiger_fittings(solid, paint);
    let pivot = Vec3::new(-1.2, 0.0, 10.8);
    race(solid, pivot, 3.8, paint);
    solid.turning(pivot, |solid| {
        // The turret is a horseshoe, its sides upright.
        let plan = [
            (5.0, 3.0),
            (2.0, 4.5),
            (-3.0, 4.6),
            (-6.0, 3.4),
            (-7.4, 1.4),
            (-7.4, -1.4),
            (-6.0, -3.4),
            (-3.0, -4.6),
            (2.0, -4.5),
            (5.0, -3.0),
        ];
        stack(solid, &plan, (10.8, 14.6), (0.97, 0.0), paint * 1.06);
        solid.block(Vec3::new(5.6, 0.0, 12.7), Vec3::new(0.6, 3.4, 1.5), paint * 0.9);
        solid.block(Vec3::new(-8.5, 0.0, 12.9), Vec3::new(1.0, 2.5, 1.2), paint * 0.92);
        cupola(solid, Vec3::new(-3.6, 2.2, 14.6), 1.5, paint);
        hatch(solid, Vec3::new(-1.2, -2.2, 14.6), (1.2, 1.2), paint * 0.84);
        for way in [-1.0, 1.0] {
            solid.block(Vec3::new(1.2, way * 4.62, 12.9), Vec3::new(1.6, 0.14, 0.5), TRACK);
        }
        let root = Vec3::new(6.0, 0.0, 12.8);
        solid.bar((root, 1.15), (root + Vec3::X * 3.4, 0.95), 8, paint * 0.8);
        let muzzle = barrel(solid, root + Vec3::X * 3.2, (10.6, 0.2), 0.62, paint * 0.72);
        brake(solid, muzzle, 0.6, paint * 0.6);
    });
}

/// What is fixed on the hull of the Tiger: the visor and the machine gun of its upright front, the
/// lamps, the grilles, the two tall exhausts behind.
fn tiger_fittings(solid: &mut Solid, paint: Vec3) {
    solid.block(Vec3::new(12.4, 3.0, 9.6), Vec3::new(0.14, 1.3, 0.4), paint * 0.5);
    let ball = Vec3::new(12.4, -3.0, 9.2);
    solid.ball(ball, Vec3::splat(0.75), 0.0, 6, paint * 0.8);
    solid.bar((ball, 0.18), (ball + Vec3::X * 1.8, 0.15), 4, GUNMETAL);
    let links = [(17.1, 4.9), (17.4, 5.0), (17.0, 6.7), (16.7, 6.6)];
    slab(solid, &links, (-3.6, 3.6), TRACK);
    for way in [-1.0, 1.0] {
        lamp(solid, Vec3::new(11.6, way * 5.6, 11.3), 0.55, paint);
        hatch(solid, Vec3::new(9.4, way * 3.6, 10.8), (1.3, 1.5), paint * 0.84);
        solid.block(
            Vec3::new(-12.8, way * 5.0, 10.86),
            Vec3::new(3.6, 2.0, 0.08),
            paint * 0.55,
        );
        let pipe = Vec3::new(-18.2, way * 2.3, 7.6);
        solid.bar((pipe, 0.85), (pipe + Vec3::Z * 3.6, 0.85), 8, RUST);
        solid.bar(
            (pipe + Vec3::Z * 3.6, 0.5),
            (pipe + Vec3::Z * 4.3, 0.5),
            6,
            RUST * 0.7,
        );
        // A tow cable along the roof.
        let cable = Vec3::new(-2.0, way * 6.9, 10.9);
        solid.bar(
            (cable - Vec3::X * 8.0, 0.16),
            (cable + Vec3::X * 12.0, 0.16),
            4,
            GUNMETAL,
        );
    }
    solid.block(
        Vec3::new(-12.8, 0.0, 10.86),
        Vec3::new(2.6, 1.6, 0.1),
        paint * 0.86,
    );
}

pub fn panther(solid: &mut Solid, palette: &Palette) {
    let paint = palette.hull;
    let gear = Gear {
        ends: (-17.5, 16.0),
        top: 5.6,
        band: (4.5, 7.6),
        wheels: (8, 2.0),
        rollers: 0,
        lapped: true,
    };
    gear.build(solid, palette);
    let tub = [(-16.2, 1.4), (12.6, 1.4), (17.3, 6.4), (-16.2, 6.4)];
    prism(solid, &tub, |_, _| 4.5, paint * 0.92);
    // Every plate leans: the long glacis, the sides over the tracks, the back.
    let body = [
        (17.3, 6.3),
        (9.0, 11.0),
        (-14.8, 11.0),
        (-17.4, 9.6),
        (-16.2, 6.3),
    ];
    prism(solid, &body, |_, z| 7.6 - 0.52 * (z - 6.3), paint);
    let guard = [(11.0, 6.5), (16.2, 6.5), (17.2, 5.6)];
    for way in [-1.0, 1.0] {
        strip(solid, &guard, 0.22, (way * 4.5, way * 7.9), paint * 0.9);
    }
    panther_fittings(solid, paint);
    let pivot = Vec3::new(-0.7, 0.0, 11.0);
    race(solid, pivot, 3.3, paint);
    solid.turning(pivot, |solid| {
        let plan = [
            (5.2, 2.9),
            (-5.6, 4.5),
            (-6.6, 3.0),
            (-6.6, -3.0),
            (-5.6, -4.5),
            (5.2, -2.9),
        ];
        stack(solid, &plan, (11.0, 14.5), (0.8, 0.3), paint * 1.06);
        // A round mantlet across the narrow front.
        let mantlet = Vec3::new(5.9, 0.0, 12.7);
        solid.bar(
            (mantlet - Vec3::Y * 2.3, 1.3),
            (mantlet + Vec3::Y * 2.3, 1.3),
            9,
            paint * 0.9,
        );
        cupola(solid, Vec3::new(-3.4, 1.6, 14.5), 1.3, paint);
        hatch(solid, Vec3::new(-0.2, -1.2, 14.5), (1.0, 0.9), paint * 0.84);
        let root = mantlet + Vec3::X * 0.9;
        solid.bar((root, 0.8), (root + Vec3::X * 2.0, 0.7), 8, paint * 0.8);
        let muzzle = barrel(solid, root + Vec3::X * 1.8, (13.2, 0.2), 0.5, paint * 0.72);
        brake(solid, muzzle, 0.5, paint * 0.6);
    });
}

/// What is fixed on the hull of the Panther: machine gun and visor in the glacis, the tube of the
/// cleaning rods, spare links, two exhausts between two boxes, the fans of the engine.
fn panther_fittings(solid: &mut Solid, paint: Vec3) {
    let ball = Vec3::new(12.4, -3.0, 9.2);
    solid.ball(ball, Vec3::splat(0.75), 0.0, 6, paint * 0.8);
    solid.bar((ball, 0.18), (ball + Vec3::new(1.8, 0.0, 0.3), 0.15), 4, GUNMETAL);
    let visor = [(12.9, 8.95), (11.9, 9.5), (12.0, 9.7), (13.0, 9.15)];
    slab(solid, &visor, (2.0, 4.2), paint * 0.5);
    lamp(solid, Vec3::new(13.6, 5.6, 8.9), 0.55, paint);
    let rods = Vec3::new(-2.0, 6.35, 9.5);
    solid.bar(
        (rods - Vec3::X * 6.0, 0.5),
        (rods + Vec3::X * 6.0, 0.5),
        7,
        paint * 0.82,
    );
    let tools = Vec3::new(3.0, -6.2, 9.3);
    solid.bar(
        (tools - Vec3::X * 3.0, 0.16),
        (tools + Vec3::X * 2.0, 0.16),
        4,
        BEECH,
    );
    solid.block(tools + Vec3::X * 2.6, Vec3::new(0.6, 0.12, 0.45), GUNMETAL);
    for way in [-1.0, 1.0] {
        solid.block(Vec3::new(-9.5, way * 6.5, 8.6), Vec3::new(2.2, 0.16, 0.6), TRACK);
        hatch(solid, Vec3::new(6.6, way * 2.8, 11.0), (1.2, 1.3), paint * 0.84);
        solid.cone(Vec3::new(-11.6, way * 3.2, 11.0), 1.4, 0.12, 12, paint * 0.55);
        solid.block(
            Vec3::new(-8.2, way * 3.3, 11.04),
            Vec3::new(1.0, 1.4, 0.06),
            paint * 0.55,
        );
        let pipe = Vec3::new(-17.5, way * 1.3, 7.2);
        solid.bar((pipe, 0.42), (pipe + Vec3::new(-0.5, 0.0, 3.6), 0.42), 6, RUST);
        solid.block(
            Vec3::new(-17.5, way * 4.9, 8.0),
            Vec3::new(0.7, 1.5, 1.4),
            paint * 0.86,
        );
    }
}
