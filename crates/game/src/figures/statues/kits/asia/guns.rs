//! The guns and the heavy weapons that men serve on foot.

use bevy::prelude::*;

use super::forms::{aim, brick, drum, rod, slab, wire};
use super::{Army, BLUED, BRASS, GLASS};
use crate::figures::machines::Tone;
use crate::figures::statues::Engine;
use crate::figures::statues::kits::parts::tyres;
use crate::solid::Solid;

/// The American howitzer of 105: a short barrel between two cylinders, a shield in two halves,
/// tyres, and two trails that open.
pub fn howitzer(solid: &mut Solid, engine: &Engine) {
    let palette = engine.palette;
    let (hull, dark) = (palette.hull, Tone::Dark.color(palette));
    tyres(solid, palette, (-0.8, 5.0), 3.0, 0.85);
    solid.bar(
        (Vec3::new(-0.8, -4.4, 3.0), 0.45),
        (Vec3::new(-0.8, 4.4, 3.0), 0.45),
        6,
        dark,
    );
    brick(solid, Vec3::new(-2.4, -1.5, 2.8), Vec3::new(0.8, 1.5, 5.6), dark);
    for way in [-1.0, 1.0] {
        let (hinge, end) = (Vec3::new(-1.6, way * 1.3, 3.2), Vec3::new(-11.2, way * 1.9, 0.75));
        solid.bar((hinge, 0.62), (end, 0.5), 4, hull);
        brick(
            solid,
            end - Vec3::new(0.7, 0.8, 0.75),
            end + Vec3::new(-0.3, 0.8, 1.0),
            dark,
        );
        // Half of the shield, and the flap under it.
        let plate = [(1.6, 2.6), (2.0, 2.6), (1.5, 9.6), (1.1, 9.6)];
        slab(solid, &plate, (way * 3.4, 2.05), hull);
        slab(
            solid,
            &[(1.75, 1.0), (2.0, 1.0), (2.0, 2.6), (1.75, 2.6)],
            (way * 3.3, 1.6),
            hull * 0.9,
        );
        solid.wheel(Vec3::new(-0.9, way * 1.75, 5.9), 0.62, 0.1, BLUED);
    }
    solid.within(
        aim(Vec3::new(-2.6, 0.0, 6.0), Vec3::new(7.4, 0.0, 14.2)),
        |solid| {
            brick(
                solid,
                Vec3::new(-1.7, -0.95, -0.95),
                Vec3::new(0.3, 0.95, 0.95),
                BLUED * 1.3,
            );
            solid.bar((Vec3::ZERO, 0.95), (Vec3::X * 12.7, 0.72), 10, hull * 0.8);
            drum(
                solid,
                (Vec3::X * 12.5, 0.86),
                (Vec3::X * 13.1, 0.86),
                10,
                hull * 0.7,
            );
            brick(solid, Vec3::new(0.4, -0.8, -1.8), Vec3::new(7.6, 0.8, -0.8), hull);
            rod(solid, (0.6, 8.4), (0.0, -2.0), 0.5, hull * 0.85);
            rod(solid, (0.3, 6.6), (0.0, 1.2), 0.58, hull * 0.9);
            brick(solid, Vec3::new(1.6, 0.8, -0.2), Vec3::new(2.4, 1.2, 1.4), BLUED);
        },
    );
}

/// A gun without recoil on a tripod. The American one of Vietnam is longer, with a rifle on top
/// to find the range, and a small wheel under its front leg.
pub fn recoilless(solid: &mut Solid, engine: &Engine, long: bool) {
    let (hull, steel) = (engine.palette.hull, Tone::Dark.color(engine.palette));
    let top = Vec3::new(0.6, 0.0, 5.3);
    let feet = if long {
        [
            Vec3::new(4.8, 0.0, 1.0),
            Vec3::new(-3.4, -2.7, 0.3),
            Vec3::new(-3.4, 2.7, 0.3),
        ]
    } else {
        [
            Vec3::new(-5.0, 0.0, 0.3),
            Vec3::new(4.2, -2.6, 0.3),
            Vec3::new(4.2, 2.6, 0.3),
        ]
    };
    for foot in feet {
        solid.bar((top, 0.3), (foot, 0.26), 6, steel);
    }
    if long {
        solid.wheel(
            Vec3::new(4.8, 0.0, 0.95),
            0.95,
            0.3,
            Tone::Tyre.color(engine.palette),
        );
    }
    solid.bar((top, 0.5), (Vec3::new(0.6, 0.0, 6.3), 0.45), 6, steel);
    let (breech, muzzle) = (Vec3::new(-6.6, 0.0, 6.5), Vec3::new(9.6, 0.0, 7.3));
    solid.within(aim(breech, muzzle), |solid| {
        let (end, thick) = if long { (17.0, 0.75) } else { (14.2, 0.7) };
        let at = |x: f32| Vec3::X * x;
        // The breech that opens, the chamber pierced with holes, the tube.
        drum(solid, (at(-1.3), 1.2), (at(-0.1), 1.05), 8, BLUED * 1.2);
        drum(solid, (at(-0.1), 1.05), (at(3.4), 1.0), 10, hull * 0.85);
        drum(solid, (at(3.4), thick), (at(end), thick), 10, hull);
        drum(
            solid,
            (at(end - 0.4), thick + 0.12),
            (at(end), thick + 0.12),
            10,
            hull * 0.8,
        );
        brick(
            solid,
            Vec3::new(6.4, -0.6, -1.3),
            Vec3::new(8.0, 0.6, -0.4),
            steel,
        );
        brick(solid, Vec3::new(4.2, 0.6, 0.2), Vec3::new(5.4, 1.0, 1.5), BLUED);
        if long {
            rod(solid, (4.8, 10.8), (0.0, 1.3), 0.3, BLUED);
            for x in [5.2, 8.2] {
                brick(
                    solid,
                    Vec3::new(x, -0.2, 0.6),
                    Vec3::new(x + 0.4, 0.2, 1.2),
                    BLUED,
                );
            }
        }
    });
}

/// A mortar: a tube on a plate, held up by two legs. Those of the East stand on a round plate,
/// and the one of the Viêt-Cong is smaller.
pub fn mortar(solid: &mut Solid, engine: &Engine, army: Army) {
    let (hull, steel) = (engine.palette.hull, Tone::Dark.color(engine.palette));
    let size = if army == Army::VietCong { 0.78 } else { 1.0 };
    // Further back than on the drawing: its mouth comes under the hands of the crew.
    let foot = Vec3::new(-5.3, 0.0, 0.7);
    let mouth = foot + Vec3::new(6.4, 0.0, 9.6) * size;
    if army.peoples() {
        drum(
            solid,
            (foot - Vec3::Z * 0.6, 2.3 * size),
            (foot - Vec3::Z * 0.15, 1.9 * size),
            10,
            steel,
        );
    } else {
        brick(
            solid,
            foot - Vec3::new(1.5, 1.8, 0.6),
            foot + Vec3::new(1.5, 1.8, -0.2),
            steel,
        );
        brick(
            solid,
            foot - Vec3::new(1.5, 0.2, 0.2),
            foot + Vec3::new(1.5, 0.2, 0.1),
            steel,
        );
    }
    solid.ball(foot, Vec3::splat(0.6), 0.0, 6, steel);
    let thick = 0.82 * size.sqrt();
    drum(solid, (foot, thick), (mouth, thick), 10, hull);
    drum(
        solid,
        (foot.lerp(mouth, 0.97), thick + 0.12),
        (mouth, thick + 0.12),
        10,
        hull * 0.8,
    );
    // The collar, the two legs with their chain, the screw between them and the sight.
    let collar = foot.lerp(mouth, 0.64);
    drum(
        solid,
        (collar, thick + 0.2),
        (foot.lerp(mouth, 0.7), thick + 0.2),
        8,
        steel,
    );
    let feet = [-1.0, 1.0].map(|way| Vec3::new(collar.x + 3.0 * size, way * 2.6 * size, 0.2));
    for at in feet {
        solid.bar((collar, 0.24), (at, 0.2), 5, steel);
        solid.ball(at, Vec3::new(0.5, 0.5, 0.2), 0.0, 5, steel);
    }
    let rung = |share: f32| [collar.lerp(feet[0], share), collar.lerp(feet[1], share)];
    wire(solid, &rung(0.7), 0.08, 4, BLUED);
    wire(solid, &rung(0.3), 0.2, 5, steel);
    let sight = collar + Vec3::new(0.2, 1.1, 0.5);
    brick(
        solid,
        sight - Vec3::splat(0.3),
        sight + Vec3::new(0.3, 0.3, 0.6),
        BLUED,
    );
    solid.ball(sight + Vec3::Z * 0.75, Vec3::splat(0.2), 0.0, 4, GLASS);
}

/// A machine gun on a tripod, with its belt and its box. The Viêt-Minh had old ones cooled by
/// water; the army of the North, a Soviet one with a ribbed barrel.
pub fn tripod(solid: &mut Solid, engine: &Engine, army: Army) {
    let (hull, steel) = (engine.palette.hull, Tone::Dark.color(engine.palette));
    let top = Vec3::new(1.0, 0.0, 6.4);
    for foot in [
        Vec3::new(5.6, 0.0, 0.3),
        Vec3::new(-3.2, -2.7, 0.3),
        Vec3::new(-3.2, 2.7, 0.3),
    ] {
        solid.bar((top, 0.32), (foot, 0.26), 6, steel);
        solid.ball(foot, Vec3::new(0.5, 0.5, 0.2), 0.0, 5, steel);
    }
    brick(solid, Vec3::new(-0.3, -0.7, 6.2), Vec3::new(2.3, 0.7, 7.7), hull);
    solid.within(
        aim(Vec3::new(-2.6, 0.0, 8.4), Vec3::new(10.4, 0.0, 9.1)),
        |solid| {
            let at = |x: f32| Vec3::X * x;
            brick(
                solid,
                Vec3::new(0.0, -0.55, -0.8),
                Vec3::new(4.4, 0.55, 0.8),
                BLUED * 1.2,
            );
            // Two grips behind it, a belt that comes in from the right.
            for side in [-0.4, 0.4] {
                rod(solid, (-0.9, 0.0), (side, 0.0), 0.16, BLUED);
            }
            solid.bar(
                (Vec3::new(-0.9, -0.5, 0.0), 0.2),
                (Vec3::new(-0.9, 0.5, 0.0), 0.2),
                5,
                BLUED,
            );
            brick(solid, Vec3::new(2.6, -1.6, 0.0), Vec3::new(3.2, -0.5, 0.3), BRASS);
            brick(
                solid,
                Vec3::new(2.6, -1.8, -4.6),
                Vec3::new(3.2, -1.5, 0.2),
                BRASS,
            );
            if army == Army::VietMinh {
                drum(solid, (at(4.4), 0.98), (at(10.8), 0.98), 10, hull * 0.9);
                drum(solid, (at(10.8), 0.4), (at(11.8), 0.4), 6, BLUED);
                solid.ball(Vec3::new(9.6, 0.0, 0.95), Vec3::splat(0.3), 0.0, 5, BRASS);
            } else {
                drum(solid, (at(4.4), 0.36), (at(12.0), 0.32), 6, BLUED);
                for rib in 0..5u8 {
                    let x = 4.8 + 0.7 * f32::from(rib);
                    drum(solid, (at(x), 0.6), (at(x + 0.3), 0.6), 8, BLUED * 1.2);
                }
                drum(solid, (at(12.0), 0.3), (at(12.8), 0.5), 6, BLUED);
                brick(
                    solid,
                    Vec3::new(7.6, -0.08, 0.3),
                    Vec3::new(9.0, 0.08, 0.9),
                    BLUED,
                );
            }
        },
    );
    // The box of the belt, on the ground.
    brick(
        solid,
        Vec3::new(-1.0, -2.6, 0.0),
        Vec3::new(1.4, -1.5, 1.7),
        hull * 0.8,
    );
}
