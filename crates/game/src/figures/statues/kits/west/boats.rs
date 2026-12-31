//! The landing craft and the warships, each on a patch of sea.

use bevy::prelude::*;

use crate::figures::machines::Tone;
use crate::figures::men::{Palette, STEEL};
use crate::figures::statues::Engine;
use crate::solid::Solid;

use super::Army;
use super::tools::{PLANKS, SIDES, bust, cast, deck, drum, prism, rod, slab};

/// The foam around a hull.
const FOAM: Vec3 = Vec3::new(0.86, 0.91, 0.93);

/// A patch of sea under a boat, with the foam of its bow and of its wake.
fn sea(solid: &mut Solid, palette: &Palette, (back, front): (f32, f32), wide: f32) {
    let (middle, long) = (f32::midpoint(back, front), (front - back) / 2.0);
    let water = Tone::Water.color(palette);
    cast(
        solid,
        &[[middle, 0.02, long, wide], [middle, 1.9, long - 1.2, wide - 1.2]],
        water,
    );
    solid.ball(
        Vec3::new(front - 2.4, 0.0, 1.8),
        Vec3::new(2.0, 0.55 * wide, 0.5),
        0.0,
        8,
        FOAM,
    );
    solid.ball(
        Vec3::new(back + 2.0, 0.0, 1.8),
        Vec3::new(1.8, 0.5 * wide, 0.4),
        0.0,
        8,
        FOAM,
    );
}

/// A landing craft: a flat hull open on top, a ramp up in front, a shelter behind.
fn craft(solid: &mut Solid, palette: &Palette, (back, front): (f32, f32), high: f32) {
    let grey = Tone::Grey.color(palette);
    sea(solid, palette, (back - 1.2, front + 2.4), 7.6);
    let bottom = [
        (back + 0.6, 1.6),
        (front - 2.4, 1.6),
        (front, 3.4),
        (front, 4.3),
        (back, 4.3),
    ];
    prism(solid, &bottom, |_, _| 5.7, grey * 0.9);
    deck(solid, (back + 0.4, front - 0.3), 5.2, (4.3, 4.5), PLANKS * 0.75);
    for side in SIDES {
        let wall = [(back + 0.2, 4.2), (front, 4.2), (front, high), (back, high)];
        slab(solid, &wall, (side * 5.25, side * 5.8), grey);
        solid.block(
            Vec3::new(-1.0, side * 5.9, high - 0.9),
            Vec3::new(12.0, 0.15, 0.2),
            grey * 0.8,
        );
    }
    deck(solid, (back, back + 0.6), 5.8, (4.2, high), grey);
    // The ramp, half lowered.
    let ramp = [
        (front - 0.1, 3.8),
        (front + 0.5, 3.7),
        (front + 3.2, high + 4.0),
        (front + 2.6, high + 4.2),
    ];
    prism(solid, &ramp, |_, _| 4.6, grey * 1.06);
    for y in [-2.8, 0.0, 2.8] {
        let (low, top) = (
            Vec3::new(front + 0.6, y, 4.2),
            Vec3::new(front + 3.2, y, high + 3.9),
        );
        rod(solid, low, top, 0.22, grey * 0.8);
    }
}

/// The shelter of the man who steers, at the back of a landing craft.
fn shelter(solid: &mut Solid, palette: &Palette, (back, front): (f32, f32), (low, high): (f32, f32)) {
    let grey = Tone::Grey.color(palette);
    deck(solid, (back, front), 3.0, (low - 3.6, high), grey * 1.05);
    deck(
        solid,
        (front - 0.1, front + 0.1),
        2.5,
        (high - 1.6, high - 0.6),
        Tone::Glass.color(palette),
    );
    rod(
        solid,
        Vec3::new(back + 0.8, 2.2, high),
        Vec3::new(back + 0.4, 2.2, high + 5.0),
        0.12,
        STEEL,
    );
}

/// A landing craft full of men.
pub fn barge(solid: &mut Solid, engine: &Engine, army: Army) {
    let palette = engine.palette;
    craft(solid, palette, (-15.4, 13.4), 8.2);
    shelter(solid, palette, (-14.8, -9.8), (8.2, 11.6));
    for (x, y) in [-7.0, -3.8, -0.6, 2.6, 5.8, 9.0]
        .iter()
        .flat_map(|x| [-3.4, 0.0, 3.4].map(|y| (*x, y)))
    {
        bust(solid, Vec3::new(x, y, 8.4), palette, army);
    }
}

/// A larger landing craft, with a tank on board.
pub fn tank_barge(solid: &mut Solid, engine: &Engine) {
    let (palette, hull) = (engine.palette, engine.palette.hull);
    craft(solid, palette, (-16.8, 14.4), 8.6);
    shelter(solid, palette, (-16.2, -11.6), (8.6, 13.0));
    for side in SIDES {
        solid.block(
            Vec3::new(-0.6, side * 3.6, 5.8),
            Vec3::new(7.6, 0.9, 1.3),
            Tone::Tyre.color(palette),
        );
    }
    let body = [(-8.2, 6.4), (6.2, 6.4), (7.4, 8.4), (5.0, 11.2), (-7.6, 11.2)];
    prism(solid, &body, |_, _| 4.4, hull);
    cast(
        solid,
        &[
            [-1.0, 11.2, 3.4, 3.0],
            [-1.1, 12.6, 3.6, 3.1],
            [-1.2, 13.8, 2.6, 2.3],
        ],
        hull * 1.1,
    );
    solid.bar(
        (Vec3::new(2.0, 0.0, 12.6), 0.5),
        (Vec3::new(9.6, 0.0, 12.75), 0.4),
        8,
        hull * 0.72,
    );
    drum(
        solid,
        Vec3::new(-1.6, -1.2, 13.8),
        Vec3::new(-1.6, -1.2, 14.2),
        1.0,
        hull,
    );
}

/// The outline of a hull seen from above, at a height: a sharp bow, a narrower stern.
fn plan((back, front): (f32, f32), half: f32, z: f32) -> Vec<Vec3> {
    let (middle, long) = (f32::midpoint(back, front), (front - back) / 2.0);
    let shape = [
        (1.0, 0.0),
        (0.84, 0.36),
        (0.6, 0.76),
        (0.25, 1.0),
        (-0.5, 1.0),
        (-0.9, 0.82),
        (-1.0, 0.55),
    ];
    let side =
        |way: f32| shape.map(|(along, across)| Vec3::new(middle + along * long, way * across * half, z));
    let mut outline: Vec<Vec3> = side(1.0).to_vec();
    outline.extend(side(-1.0).iter().skip(1).rev());
    outline
}

/// What a warship is made of.
struct Ship {
    /// Its hull at the deck and at the keel: from back to front, and half its width.
    deck: ((f32, f32), f32),
    keel: ((f32, f32), f32),
    /// Its bridge, seen from the side, and half its width.
    bridge: &'static [(f32, f32)],
    /// Where its funnels stand, and where its mast does: its foot, and its top.
    funnels: &'static [f32],
    mast: (f32, f32, f32),
    /// The turrets: where, how high, how many guns, and whether they look back.
    turrets: &'static [(f32, f32, u8, bool)],
}

fn ship(solid: &mut Solid, palette: &Palette, ship: &Ship) {
    let grey = Tone::Grey.color(palette);
    let (span, half) = ship.deck;
    sea(solid, palette, (span.0 - 1.0, span.1 + 0.6), half + 2.4);
    solid.between(&plan(ship.keel.0, ship.keel.1, 1.4), &plan(span, half, 5.8), grey);
    solid.between(
        &plan(span, half - 0.5, 5.8),
        &plan(span, half - 0.5, 5.95),
        grey * 0.72,
    );
    deck(
        solid,
        (span.0 + 9.0, span.1 - 13.0),
        0.45 * half,
        (5.9, 7.4),
        grey * 0.95,
    );
    prism(solid, ship.bridge, |_, _| 0.55 * half, grey * 1.06);
    let front = ship.bridge.iter().map(|corner| corner.0).fold(f32::MIN, f32::max);
    let top = ship.bridge.iter().map(|corner| corner.1).fold(f32::MIN, f32::max);
    deck(
        solid,
        (front - 0.1, front + 0.1),
        0.45 * half,
        (top - 3.2, top - 2.4),
        grey * 0.4,
    );
    for x in ship.funnels {
        let funnel = [
            (Vec3::new(*x, 0.0, 7.2), Vec3::X * 1.5, Vec3::Y * 1.05),
            (Vec3::new(x - 0.5, 0.0, 12.0), Vec3::X * 1.35, Vec3::Y * 0.95),
        ];
        solid.tube(&funnel, 12, grey);
        let (top, long, wide) = funnel[1];
        let cap = [
            (top - Vec3::Z * 0.4, long * 1.06, wide * 1.06),
            (top + Vec3::Z * 0.3, long * 1.06, wide * 1.06),
        ];
        solid.tube(&cap, 12, grey * 0.45);
    }
    let (x, foot, tip) = ship.mast;
    solid.bar(
        (Vec3::new(x, 0.0, foot), 0.3),
        (Vec3::new(x - 0.2, 0.0, tip), 0.16),
        6,
        STEEL * 1.6,
    );
    rod(
        solid,
        Vec3::new(x - 0.1, -2.0, tip - 3.0),
        Vec3::new(x - 0.1, 2.0, tip - 3.0),
        0.14,
        STEEL * 1.6,
    );
    solid.block(
        Vec3::new(x + 0.3, 0.0, tip - 1.4),
        Vec3::new(0.15, 0.9, 0.5),
        STEEL * 1.6,
    );
    for (x, z, guns, back) in ship.turrets {
        turret(
            solid,
            Vec3::new(*x, 0.0, *z),
            *guns,
            if *back { -1.0 } else { 1.0 },
            grey,
        );
    }
    // Boats on both sides, behind the bridge.
    for side in SIDES {
        solid.ball(
            Vec3::new(front - 5.0, side * 0.75 * half, 7.0),
            Vec3::new(1.8, 0.6, 0.55),
            0.0,
            8,
            PLANKS,
        );
    }
}

/// A gun turret of a ship on its deck, with one gun or several.
fn turret(solid: &mut Solid, foot: Vec3, guns: u8, way: f32, grey: Vec3) {
    let wide = 0.9 + 0.5 * f32::from(guns);
    if foot.z > 6.0 {
        drum(solid, Vec3::new(foot.x, 0.0, 5.9), foot, 0.9 * wide, grey * 0.95);
    }
    let house = [(-1.9, 0.0), (1.9, 0.0), (1.5, 1.5), (-1.9, 1.7)];
    let house = house.map(|(x, z)| (foot.x + way * x, foot.z + z));
    prism(solid, &house, |_, _| wide, grey * 1.08);
    for gun in 0..guns {
        let y = 0.9 * (f32::from(gun) - f32::from(guns - 1) / 2.0);
        let from = foot + Vec3::new(way * 1.5, y, 0.9);
        solid.bar(
            (from, 0.36),
            (from + Vec3::new(way * 5.0, 0.0, 0.7), 0.26),
            6,
            grey * 0.6,
        );
    }
}

/// A destroyer: narrow, one gun before and one behind for the British, two funnels for the Americans.
pub fn destroyer(solid: &mut Solid, engine: &Engine, army: Army) {
    let funnels: &[f32] = if army == Army::Usa { &[-2.6, -6.8] } else { &[-4.0] };
    let plans = Ship {
        deck: ((-20.6, 21.4), 4.3),
        keel: ((-19.0, 16.5), 3.0),
        bridge: &[(-1.0, 5.9), (4.4, 5.9), (4.4, 9.6), (3.0, 11.4), (-1.0, 11.4)],
        funnels,
        mast: (0.8, 11.0, 17.6),
        turrets: &[
            (8.4, 5.95, 1, false),
            (12.6, 5.95, 1, false),
            (-11.4, 5.95, 1, true),
            (-15.6, 5.95, 1, true),
        ],
    };
    ship(solid, engine.palette, &plans);
    // Charges to roll behind, against submarines.
    for side in SIDES {
        let rack = Vec3::new(-19.4, side * 1.2, 6.4);
        drum(
            solid,
            rack - Vec3::X * 0.9,
            rack + Vec3::X * 0.9,
            0.5,
            STEEL * 1.5,
        );
    }
}

/// A cruiser: wider, two funnels, three turrets of three guns.
pub fn cruiser(solid: &mut Solid, engine: &Engine) {
    let plans = Ship {
        deck: ((-21.8, 22.4), 5.2),
        keel: ((-20.6, 17.6), 3.6),
        bridge: &[(0.0, 5.9), (6.0, 5.9), (6.0, 11.4), (4.6, 13.4), (0.0, 13.4)],
        funnels: &[-3.1, -7.3],
        mast: (2.4, 13.0, 19.0),
        turrets: &[
            (14.4, 5.95, 3, false),
            (9.6, 7.7, 3, false),
            (-14.0, 5.95, 3, true),
        ],
    };
    ship(solid, engine.palette, &plans);
    let grey = Tone::Grey.color(engine.palette);
    for (x, side) in [-10.0, -0.6].iter().flat_map(|x| SIDES.map(|side| (*x, side))) {
        solid.ball(
            Vec3::new(x, side * 3.6, 6.0),
            Vec3::new(1.0, 0.9, 1.1),
            1.0,
            8,
            grey * 1.08,
        );
        rod(
            solid,
            Vec3::new(x, side * 3.6, 6.8),
            Vec3::new(x + 1.2, side * 4.6, 7.8),
            0.14,
            grey * 0.6,
        );
    }
}
