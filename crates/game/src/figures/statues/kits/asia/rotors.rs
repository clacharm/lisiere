//! The helicopters of the Americans in Vietnam.

use bevy::prelude::*;

use super::forms::{brick, drum, slab, taper, wire};
use super::{BLUED, RUBBER};
use crate::figures::statues::Engine;
use crate::solid::Solid;

/// Half of the width of the cabin, at its floor and at its roof.
const CABIN: (f32, f32) = (3.0, 2.5);
/// Its floor and its roof.
const FLOOR: f32 = 4.3;
const ROOF: f32 = 9.9;
/// Panes that show the sky.
const PANE: Vec3 = Vec3::new(0.56, 0.7, 0.76);
/// The blades.
const BLADE: Vec3 = Vec3::new(0.2, 0.21, 0.2);

/// The Huey: a rounded nose of glass, a wide cabin, an engine on its roof, a thin tail. The armed
/// one carries rockets and guns on its sides in place of men.
pub fn huey(solid: &mut Solid, engine: &Engine, armed: bool) {
    let hull = engine.palette.hull;
    let side = [
        (-5.2, 5.0),
        (-4.4, FLOOR),
        (3.6, FLOOR),
        (4.8, 5.2),
        (3.4, ROOF - 0.3),
        (-3.6, ROOF),
        (-5.8, 8.2),
    ];
    taper(solid, &side, CABIN, hull);
    solid.ball(Vec3::new(4.2, 0.0, 6.0), Vec3::new(4.3, 2.9, 1.9), 0.0, 12, hull);
    solid.ball(Vec3::new(4.5, 0.0, 7.6), Vec3::new(2.7, 2.3, 1.75), 0.0, 12, PANE);
    // The post between the two panes, and the brow of the roof over them.
    solid.bar(
        (Vec3::new(4.2, 0.0, 9.4), 0.2),
        (Vec3::new(7.3, 0.0, 7.3), 0.2),
        4,
        hull,
    );
    brick(solid, Vec3::new(3.0, -2.4, 9.3), Vec3::new(4.6, 2.4, 9.62), hull);
    for way in [-1.0, 1.0] {
        solid.ball(
            Vec3::new(6.4, way * 1.2, 4.9),
            Vec3::new(0.9, 0.75, 0.6),
            0.0,
            6,
            PANE,
        );
        // The window of the pilot, then the wide door: open on the men, or shut on the armed one.
        panel(solid, way, (1.9, 3.3), (7.3, 9.1), PANE);
        if armed {
            panel(solid, way, (-2.9, 1.3), (5.0, 9.2), hull * 0.9);
            panel(solid, way * 1.02, (-2.0, 0.4), (7.2, 8.8), PANE);
            weapons(solid, way, hull);
        } else {
            panel(solid, way, (-2.9, 1.3), (5.0, 9.2), hull * 0.38);
            panel(solid, way * 1.03, (-5.2, -3.0), (5.2, 9.0), hull * 0.9);
            door_gun(solid, way);
        }
    }
    if armed {
        // A turret under the nose.
        solid.ball(Vec3::new(6.3, 0.0, 4.3), Vec3::splat(0.95), 0.0, 8, hull * 0.7);
        solid.bar(
            (Vec3::new(6.8, 0.0, 4.1), 0.3),
            (Vec3::new(8.2, 0.0, 3.9), 0.3),
            6,
            BLUED,
        );
    }
    tail(solid, hull);
    rotor(solid, hull);
    skids(solid, hull * 0.55);
}

/// A flat piece on a side of the cabin, which leans inwards.
fn panel(solid: &mut Solid, way: f32, (back, front): (f32, f32), (low, high): (f32, f32), color: Vec3) {
    let wide = |z: f32| CABIN.0 + (CABIN.1 - CABIN.0) * (z - FLOOR) / (ROOF - FLOOR);
    let face = |out: f32| {
        [(back, low), (front, low), (front, high), (back, high)]
            .map(|(x, z)| Vec3::new(x, way * (wide(z) + out), z))
    };
    solid.between(&face(-0.3), &face(0.07), color);
}

/// The gun of a door, on its arm.
fn door_gun(solid: &mut Solid, way: f32) {
    let mount = Vec3::new(-0.6, way * 2.9, 6.3);
    let gun = (
        mount + Vec3::new(0.2, way * 0.5, 0.5),
        mount + Vec3::new(1.6, way * 3.2, 0.1),
    );
    solid.bar((mount - Vec3::Z * 1.2, 0.14), (gun.0, 0.14), 4, BLUED);
    solid.bar((gun.0, 0.3), (gun.0.lerp(gun.1, 0.4), 0.3), 4, BLUED);
    solid.bar((gun.0, 0.14), (gun.1, 0.12), 5, BLUED * 1.1);
}

/// What an armed Huey carries on a side: a pod of rockets and a gun with several barrels.
fn weapons(solid: &mut Solid, way: f32, hull: Vec3) {
    let far = |x: f32, y: f32, z: f32| Vec3::new(x, way * y, z);
    solid.bar(
        (far(-0.8, 2.8, 5.5), 0.3),
        (far(-0.8, 5.6, 5.3), 0.3),
        6,
        hull * 0.7,
    );
    drum(
        solid,
        (far(-3.4, 5.6, 4.9), 1.15),
        (far(1.8, 5.6, 4.75), 1.15),
        10,
        hull * 0.85,
    );
    drum(
        solid,
        (far(1.8, 5.6, 4.75), 0.95),
        (far(2.05, 5.6, 4.74), 0.95),
        10,
        RUBBER * 1.4,
    );
    drum(
        solid,
        (far(-4.3, 5.6, 4.92), 0.6),
        (far(-3.4, 5.6, 4.9), 1.15),
        10,
        hull * 0.7,
    );
    solid.bar(
        (far(-1.6, 4.1, 5.9), 0.42),
        (far(1.0, 4.1, 5.8), 0.42),
        6,
        BLUED * 1.2,
    );
    solid.bar((far(1.0, 4.1, 5.8), 0.26), (far(4.4, 4.1, 5.6), 0.26), 6, BLUED);
}

/// The engine on the roof, the boom, the fin and the small rotor.
fn tail(solid: &mut Solid, hull: Vec3) {
    solid.bar(
        (Vec3::new(-4.6, 0.0, 10.2), 1.35),
        (Vec3::new(0.6, 0.0, 10.5), 1.2),
        8,
        hull * 0.85,
    );
    let pipe = (Vec3::new(-6.0, 0.0, 10.3), Vec3::new(-4.8, 0.0, 10.3));
    drum(solid, (pipe.0, 0.8), (pipe.1, 0.95), 8, RUBBER * 1.6);
    solid.bar(
        (Vec3::new(-4.4, 0.0, 8.2), 1.5),
        (Vec3::new(-15.0, 0.0, 9.6), 0.5),
        8,
        hull,
    );
    let fin = [(-14.0, 9.4), (-15.4, 9.2), (-17.5, 13.5), (-16.2, 13.7)];
    slab(solid, &fin, (0.0, 0.22), hull);
    brick(
        solid,
        Vec3::new(-12.4, -2.7, 9.3),
        Vec3::new(-10.8, 2.7, 9.48),
        hull * 0.9,
    );
    wire(
        solid,
        &[Vec3::new(-14.6, 0.0, 9.2), Vec3::new(-16.2, 0.0, 8.0)],
        0.1,
        4,
        BLUED,
    );
    let hub = Vec3::new(-16.7, 0.55, 13.2);
    solid.bar((hub - Vec3::Y * 0.4, 0.2), (hub + Vec3::Y * 0.2, 0.2), 5, BLUED);
    let turn = Transform::from_translation(hub).with_rotation(Quat::from_rotation_y(0.5));
    solid.within(turn, |solid| {
        solid.block(Vec3::ZERO, Vec3::new(1.75, 0.06, 0.22), BLADE);
    });
}

/// The mast and its two blades, with the short bar that steadies them.
fn rotor(solid: &mut Solid, hull: Vec3) {
    let top = Vec3::new(0.2, 0.0, 13.6);
    solid.bar((Vec3::new(0.2, 0.0, 10.6), 0.34), (top, 0.26), 6, BLUED);
    solid.ball(top, Vec3::new(0.9, 0.9, 0.45), 0.0, 8, hull * 0.6);
    let turn = Transform::from_translation(top).with_rotation(Quat::from_rotation_z(0.42));
    solid.within(turn, |solid| {
        solid.block(Vec3::ZERO, Vec3::new(14.8, 0.62, 0.1), BLADE);
        solid.block(Vec3::Z * 0.55, Vec3::new(0.1, 2.8, 0.07), BLUED);
        for side in [-2.8, 2.8] {
            solid.ball(Vec3::new(0.0, side, 0.55), Vec3::splat(0.26), 0.0, 5, BLUED);
        }
    });
}

/// Two skids on their curved tubes.
fn skids(solid: &mut Solid, color: Vec3) {
    for way in [-1.0, 1.0] {
        let far = |x: f32, y: f32, z: f32| Vec3::new(x, way * y, z);
        let skid = [far(-6.0, 3.3, 1.2), far(7.4, 3.3, 1.2), far(8.8, 3.3, 2.2)];
        wire(solid, &skid, 0.32, 6, color);
        for (high, low) in [(-2.5, -2.9), (3.4, 3.9)] {
            wire(solid, &[far(high, 1.4, 4.5), far(low, 3.3, 1.3)], 0.24, 5, color);
        }
    }
}
