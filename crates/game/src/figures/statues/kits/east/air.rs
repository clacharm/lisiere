//! The helicopters of Soviet make.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Paint;
use super::forge::{at, crate_at, drum, rod, slab, spindle, towards};
use crate::solid::Solid;

const BLADE: Vec3 = Vec3::new(0.24, 0.24, 0.22);

/// A rotor: its mast, its hub, and blades that droop a little.
fn rotor(solid: &mut Solid, paint: &Paint, (foot, top): (Vec3, Vec3), radius: f32, blades: u8) {
    drum(solid, (foot, 0.55), (top, 0.45), 8, paint.steel);
    solid.ball(top, Vec3::new(1.3, 1.3, 0.55), 0.0, 8, paint.steel);
    for blade in 0..blades {
        let turn = Quat::from_rotation_z(0.3 + TAU * f32::from(blade) / f32::from(blades));
        let place = Transform::from_translation(top).with_rotation(turn * Quat::from_rotation_y(0.035));
        let half = Vec3::new(radius / 2.0, 0.5, 0.09);
        crate_at(
            solid,
            place.mul_transform(Transform::from_xyz(radius / 2.0, 0.0, 0.0)),
            half,
            BLADE,
        );
    }
}

/// The small rotor of the tail, on one side of the fin.
fn tail_rotor(solid: &mut Solid, paint: &Paint, hub: Vec3, radius: f32) {
    solid.ball(hub, Vec3::splat(0.4), 0.0, 6, paint.steel);
    for blade in 0..3u8 {
        let turn = Quat::from_rotation_y(0.5 + TAU * f32::from(blade) / 3.0);
        let place = Transform::from_translation(hub).with_rotation(turn);
        let half = Vec3::new(radius / 2.0, 0.07, 0.22);
        crate_at(
            solid,
            place.mul_transform(Transform::from_xyz(radius / 2.0, 0.0, 0.0)),
            half,
            BLADE,
        );
    }
}

/// A pod of rockets under a wing.
fn pod(solid: &mut Solid, paint: &Paint, middle: Vec3, half: f32, radius: f32) {
    let (back, front) = (middle - Vec3::X * half, middle + Vec3::X * half);
    solid.bar(
        (back, 0.5 * radius),
        (back + Vec3::X * 0.6, radius),
        8,
        paint.dark,
    );
    drum(
        solid,
        (back + Vec3::X * 0.6, radius),
        (front, radius),
        8,
        paint.dark,
    );
    drum(
        solid,
        (front, 0.75 * radius),
        (front + Vec3::X * 0.08, 0.75 * radius),
        8,
        paint.dark * 0.5,
    );
}

/// The Mi-8: a round cabin like a bus, a glass nose, two engines on the roof, wheels that stay down.
pub fn mi8(solid: &mut Solid, paint: &Paint) {
    let cabin = [
        (-8.4, 9.3, 0.8, 0.9),
        (-5.6, 7.7, 2.6, 2.9),
        (-2.0, 7.3, 3.0, 3.4),
        (4.6, 7.2, 3.0, 3.4),
        (7.0, 6.9, 2.75, 2.9),
        (8.8, 6.4, 1.9, 1.9),
        (9.6, 6.2, 0.8, 0.8),
    ];
    spindle(solid, &cabin, 12, paint.hull);
    solid.ball(at(6.9, 0.0, 7.1), Vec3::new(2.75, 2.8, 2.9), 1.0, 12, paint.glass);
    solid.ball(at(8.3, 0.0, 6.2), Vec3::new(1.35, 1.6, 1.2), 0.0, 8, paint.glass);
    // The frame of the windscreen, the windows and the door.
    solid.block(at(8.0, 0.0, 8.0), Vec3::new(1.6, 0.1, 1.55), paint.hull);
    for side in [-1.0, 1.0] {
        for x in [-3.4, -0.6, 2.2] {
            let pane = at(x, side * 2.85, 8.2);
            drum(
                solid,
                (pane, 0.75),
                (pane + Vec3::Y * side * 0.25, 0.7),
                8,
                paint.glass,
            );
        }
        // The tanks along the cabin, the pods on their arms, the wheels on their struts.
        solid.bar(
            (at(-3.6, side * 3.3, 5.2), 0.95),
            (at(2.6, side * 3.3, 5.2), 0.95),
            8,
            paint.pale,
        );
        rod(
            solid,
            at(0.6, side * 2.6, 6.6),
            at(0.6, side * 5.9, 6.3),
            0.2,
            paint.steel,
        );
        rod(
            solid,
            at(0.6, side * 5.9, 6.3),
            at(0.6, side * 5.9, 5.6),
            0.2,
            paint.steel,
        );
        pod(solid, paint, at(0.6, side * 5.9, 5.0), 1.9, 0.8);
        let wheel = at(-3.0, side * 4.6, 1.3);
        solid.wheel(wheel, 1.3, 0.5, paint.tyre);
        solid.wheel(wheel, 0.6, 0.62, paint.pale);
        rod(solid, wheel, at(-2.0, side * 2.7, 6.4), 0.26, paint.steel);
        rod(solid, wheel, at(-4.4, side * 2.2, 4.6), 0.22, paint.steel);
        solid.wheel(at(7.4, side * 0.55, 1.1), 1.0, 0.4, paint.tyre);
        solid.bar(
            (at(0.4, side * 2.1, 11.1), 0.6),
            (at(-1.2, side * 2.3, 11.1), 0.5),
            6,
            paint.dark * 0.7,
        );
        drum(
            solid,
            (at(5.0, side * 1.0, 11.15), 0.75),
            (at(5.5, side * 1.0, 11.1), 0.7),
            8,
            paint.dark * 0.5,
        );
        solid.block(at(-14.6, side * 1.7, 10.7), Vec3::new(0.9, 1.7, 0.1), paint.hull);
    }
    solid.block(at(3.9, 3.0, 7.0), Vec3::new(1.0, 0.08, 1.5), paint.dark);
    rod(solid, at(7.4, 0.0, 1.1), at(7.1, 0.0, 4.4), 0.26, paint.steel);
    let engines = [
        (-4.2, 10.6, 0.9, 0.5),
        (-2.0, 11.1, 2.0, 1.25),
        (3.4, 11.1, 2.0, 1.25),
        (5.2, 10.9, 1.9, 1.0),
    ];
    spindle(solid, &engines, 10, paint.hull * 0.92);
    // The boom, the fin and its rotor on the right.
    solid.bar(
        (at(-6.6, 0.0, 9.5), 1.5),
        (at(-17.0, 0.0, 11.0), 0.6),
        8,
        paint.hull,
    );
    let fin = [(-15.8, 10.8), (-17.6, 10.5), (-19.4, 14.7), (-18.0, 14.9)];
    slab(solid, &fin, (-0.28, 0.28), paint.hull);
    tail_rotor(solid, paint, at(-18.5, -0.75, 14.2), 2.0);
    rotor(solid, paint, (at(0.6, 0.0, 12.0), at(0.6, 0.0, 14.4)), 15.6, 5);
}

/// The Mi-24: a narrow body, two bubbles of glass one behind the other, short wings loaded with
/// rockets, a gun under the nose. Its wheels are up.
pub fn mi24(solid: &mut Solid, paint: &Paint) {
    let body = [
        (-8.0, 8.3, 0.9, 1.1),
        (-5.2, 7.3, 1.9, 2.6),
        (0.0, 6.8, 2.2, 2.9),
        (4.0, 6.2, 2.0, 2.3),
        (7.2, 5.4, 1.5, 1.6),
        (9.4, 4.8, 0.8, 0.85),
        (10.2, 4.6, 0.25, 0.25),
    ];
    spindle(solid, &body, 12, paint.hull);
    solid.ball(at(3.4, 0.0, 8.5), Vec3::new(1.8, 1.45, 1.5), 0.0, 10, paint.glass);
    solid.ball(
        at(6.5, 0.0, 6.95),
        Vec3::new(1.6, 1.25, 1.25),
        0.0,
        10,
        paint.glass,
    );
    solid.block(at(3.4, 0.0, 8.5), Vec3::new(0.1, 1.48, 1.53), paint.hull);
    solid.block(at(6.5, 0.0, 6.95), Vec3::new(0.1, 1.28, 1.28), paint.hull);
    let engines = [
        (-4.6, 9.6, 0.9, 0.5),
        (-2.4, 10.1, 2.0, 1.2),
        (1.4, 10.0, 2.0, 1.2),
        (2.4, 9.8, 1.7, 0.9),
    ];
    spindle(solid, &engines, 10, paint.hull * 0.92);
    for side in [-1.0, 1.0] {
        // The round filters of the engines, their exhausts, the windows of the cabin.
        solid.ball(at(2.5, side * 0.95, 9.95), Vec3::splat(0.85), 0.0, 8, paint.pale);
        solid.bar(
            (at(-1.4, side * 2.0, 10.0), 0.6),
            (at(-2.6, side * 2.5, 10.0), 0.5),
            6,
            paint.dark * 0.7,
        );
        for x in [-2.6, -0.4] {
            let pane = at(x, side * 2.1, 7.6);
            drum(
                solid,
                (pane, 0.6),
                (pane + Vec3::Y * side * 0.2, 0.55),
                8,
                paint.glass,
            );
        }
        // A wing that hangs down, its pods, and the missiles at its tip.
        let (root, tip) = (at(-2.4, side * 1.9, 6.6), at(-2.9, side * 7.4, 4.9));
        let span = (tip - root).length() / 2.0;
        let wing = towards(root, tip).mul_transform(Transform::from_xyz(span, 0.0, 0.0));
        crate_at(solid, wing, Vec3::new(span, 1.3, 0.2), paint.hull);
        for share in [0.42, 0.78] {
            let under = root.lerp(tip, share) - Vec3::Z * 0.55;
            rod(solid, under, under - Vec3::Z * 0.5, 0.2, paint.steel);
            pod(solid, paint, under - Vec3::Z * 1.1, 1.7, 0.72);
        }
        solid.block(tip - Vec3::Z * 0.5, Vec3::new(1.1, 0.12, 0.7), paint.hull);
        for drop in [0.7, 1.3] {
            let rail = tip + Vec3::new(-1.0, side * 0.35, -drop);
            solid.bar((rail, 0.26), (rail + Vec3::X * 2.6, 0.26), 6, paint.pale);
        }
        solid.block(at(-16.4, side * 1.8, 9.7), Vec3::new(0.9, 1.8, 0.1), paint.hull);
    }
    // The gun under the nose and the eyes of its gunner.
    solid.ball(at(8.2, 0.0, 4.2), Vec3::splat(0.75), 0.0, 7, paint.dark);
    rod(solid, at(8.4, 0.0, 4.0), at(10.9, 0.0, 3.7), 0.22, paint.steel);
    solid.ball(at(6.6, -0.9, 4.5), Vec3::new(0.9, 0.5, 0.5), 0.0, 6, paint.dark);
    solid.bar(
        (at(-6.6, 0.0, 8.4), 1.35),
        (at(-17.4, 0.0, 9.8), 0.55),
        8,
        paint.hull,
    );
    let fin = [(-16.2, 9.6), (-18.0, 9.3), (-20.0, 13.9), (-18.6, 14.1)];
    slab(solid, &fin, (-0.28, 0.28), paint.hull);
    tail_rotor(solid, paint, at(-19.1, 0.75, 13.4), 2.0);
    rotor(solid, paint, (at(-1.0, 0.0, 11.0), at(-1.0, 0.0, 13.4)), 15.4, 5);
}
