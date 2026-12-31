//! What the men of the modern armies hold: each army has its own rifle, machine gun and tubes.
//! A weapon is built along `x` from its butt, its barrel at height 0.

use std::f32::consts::PI;

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Model};

use super::shape::{drum, frame, pipe, slab, taper};
use super::{Army, BRASS, GUNMETAL, LENS, OLIVE, POLYMER, SHELL, Task, bearer};
use crate::figures::men::{Held, WOOD};
use crate::figures::statues::Soldier;
use crate::solid::Solid;

/// The reddish grips and magazines of the Kalashnikovs.
const BAKELITE: Vec3 = Vec3::new(0.5, 0.25, 0.12);
/// The green stocks of the American sniper rifles.
const STOCK: Vec3 = Vec3::new(0.27, 0.31, 0.24);
/// Where the right hand and the left hand hold a weapon, from its butt.
type Grips = (f32, f32);

pub fn weapon(solid: &mut Solid, soldier: &Soldier) -> bool {
    let army = Army::of(soldier.nation);
    let task = Task::of(soldier);
    match task {
        Task::Rifle => rifle(solid, soldier, army),
        Task::Watch => binoculars(solid, soldier),
        Task::Chief => field_glasses(solid, soldier),
        Task::Gunner => machine_gun(solid, soldier, army),
        Task::Marksman => sniper_rifle(solid, soldier, army),
        Task::Heavy => heavy_rifle(solid, soldier),
        Task::Grenadier => {
            let place = hold(soldier, (2.4, 5.4), -0.45);
            solid.within(place, grenade_launcher);
        }
        Task::Sweeper => detector(solid, soldier),
        Task::Tube if soldier.look.model == Some(Model::Javelin) => javelin(solid, soldier),
        Task::Tube if soldier.look.model == Some(Model::Rpg) => rpg(solid, soldier),
        Task::Loader if soldier.rank.is_multiple_of(2) => bomb(solid, soldier),
        Task::Loader | Task::Crew => {}
        Task::Tube | Task::Other => return false,
    }
    if bearer(soldier) {
        rounds(solid, soldier, army);
    } else if task.slings() {
        let place = back(soldier, 0.38);
        solid.within(place, |solid| plain_rifle(solid, army));
    }
    true
}

/// From the back end to the front end of what a man holds.
fn span(held: &Held) -> (Vec3, Vec3) {
    let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let mut ends = (Vec3::ZERO, Vec3::X);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for (_, (ax, az, _, bx, bz, _)) in held {
        if *ax < low {
            (low, ends.0) = (*ax, at(*ax, *az));
        }
        if *bx > high {
            (high, ends.1) = (*bx, at(*bx, *bz));
        }
    }
    ends
}

/// The place of a weapon in the hands of a man: along what he holds, both hands as close as they
/// can be to its grips, and `side` away from his middle.
fn hold(soldier: &Soldier, (grip, fore): Grips, side: f32) -> Transform {
    let (rear, front) = span(soldier.held);
    let along = (front - rear).normalize_or(Vec3::X);
    let reach = |hand: Vec3| (Vec3::new(hand.x, 0.0, hand.z) - rear).dot(along);
    let [near, far] = soldier.body.hands;
    let start = (reach(near) + reach(far) - grip - fore) / 2.0;
    frame(rear + along * start + Vec3::Y * side, along)
}

/// The place of something long that hangs across the back, leaning towards the left shoulder.
fn back(soldier: &Soldier, lean: f32) -> Transform {
    let body = &soldier.body;
    let along = (body.up * lean.cos() + Vec3::Y * lean.sin()).normalize_or(Vec3::Z);
    let away = -body.front;
    let at = body.hip - body.up * 0.6 + away * 2.2 - Vec3::Y * 1.5;
    let turn = Mat3::from_cols(along, away, along.cross(away));
    Transform::from_translation(at).with_rotation(Quat::from_mat3(&turn))
}

/// Two legs from a point of a weapon down to the ground.
fn bipod(solid: &mut Solid, place: Transform, hinge: Vec3) {
    let top = place.transform_point(hinge);
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(top.x + 0.5, top.y + side * 1.3, 0.12);
        solid.bar((top, 0.14), (foot, 0.12), 5, GUNMETAL);
    }
}

/// Two legs folded back under a barrel.
fn folded(solid: &mut Solid, hinge: f32) {
    for side in [-0.2, 0.2] {
        let (top, foot) = (Vec3::new(hinge, side, -0.3), Vec3::new(hinge - 2.2, side, -0.5));
        solid.bar((top, 0.11), (foot, 0.11), 4, GUNMETAL);
    }
}

/// A grip under a weapon, leaning back.
fn grip(solid: &mut Solid, at: f32, color: Vec3) {
    let outline = [
        (at - 0.25, -0.4),
        (at + 0.3, -0.4),
        (at - 0.05, -1.45),
        (at - 0.55, -1.45),
    ];
    slab(solid, &outline, (-0.2, 0.2), color);
}

/// A magazine under a weapon, from `at` to `at + wide`, leaning forward.
fn magazine(solid: &mut Solid, (at, wide): (f32, f32), deep: f32, color: Vec3) {
    let outline = [
        (at, -0.4),
        (at + wide, -0.4),
        (at + wide + 0.3, -deep),
        (at + 0.3, -deep),
    ];
    slab(solid, &outline, (-0.17, 0.17), color);
}

/// A sight post on a barrel.
fn post(solid: &mut Solid, at: f32, tall: f32) {
    let outline = [
        (at - 0.3, 0.1),
        (at + 0.3, 0.1),
        (at + 0.1, tall),
        (at - 0.1, tall),
    ];
    slab(solid, &outline, (-0.1, 0.1), GUNMETAL);
}

/// A telescope over a weapon, between two places.
fn scope(solid: &mut Solid, (from, to): (f32, f32), lift: f32) {
    pipe(solid, (from, to), lift, 0.24, POLYMER);
    pipe(solid, (from - 0.1, from + 0.4), lift, 0.3, POLYMER);
    pipe(solid, (to - 0.6, to), lift, 0.36, POLYMER);
    pipe(solid, (to, to + 0.05), lift, 0.28, LENS);
    for at in [from + 0.8, to - 1.0] {
        solid.block(
            Vec3::new(at, 0.0, lift - 0.3),
            Vec3::new(0.15, 0.12, 0.25),
            GUNMETAL,
        );
    }
}

/// A belt of cartridges that hangs from the left side of a machine gun.
fn belt(solid: &mut Solid, at: f32) {
    solid.block(Vec3::new(at, 0.6, 0.3), Vec3::new(0.3, 0.4, 0.1), BRASS);
    solid.block(Vec3::new(at, 1.0, -0.35), Vec3::new(0.3, 0.1, 0.7), BRASS);
}

fn rifle(solid: &mut Solid, soldier: &Soldier, army: Army) {
    // The third man of a squad has something heavier.
    let third = soldier.look.figures == Figures::Squad && soldier.rank % 3 == 2;
    let second = soldier.rank % 3 == 1;
    match army {
        Army::Desert | Army::Recent | Army::Marsouin if third => {
            solid.within(hold(soldier, (3.0, 6.0), -0.45), |solid| {
                m249(solid);
                folded(solid, 8.0);
            });
        }
        Army::Desert => solid.within(hold(soldier, (3.0, 6.2), -0.45), |solid| m16(solid, second)),
        Army::Recent => solid.within(hold(soldier, (2.55, 5.5), -0.45), m4),
        Army::France | Army::Marsouin => {
            solid.within(hold(soldier, (3.5, 5.2), -0.45), |solid| famas(solid, third))
        }
        Army::Iraq if third => {
            solid.within(hold(soldier, (3.0, 5.9), -0.45), |solid| {
                kalashnikov(solid, true);
                folded(solid, 9.6);
            });
        }
        Army::Iraq => solid.within(hold(soldier, (3.0, 5.9), -0.45), |solid| {
            kalashnikov(solid, false)
        }),
    }
}

/// The rifle of an army, without anything added.
fn plain_rifle(solid: &mut Solid, army: Army) {
    match army {
        Army::Desert => m16(solid, false),
        Army::Recent => m4(solid),
        Army::France | Army::Marsouin => famas(solid, false),
        Army::Iraq => kalashnikov(solid, false),
    }
}

/// The M16A2, with a grenade launcher under its barrel or not.
fn m16(solid: &mut Solid, launcher: bool) {
    let stock = [(0.0, -1.15), (0.0, 0.3), (2.7, 0.3), (2.7, -0.45)];
    slab(solid, &stock, (-0.26, 0.26), POLYMER);
    solid.block(Vec3::new(3.75, 0.0, -0.08), Vec3::new(1.15, 0.28, 0.42), GUNMETAL);
    // Its handle, that carries the sight.
    let handle = [(2.9, 0.3), (4.7, 0.3), (4.5, 0.95), (3.1, 0.95)];
    slab(solid, &handle, (-0.13, 0.13), GUNMETAL);
    grip(solid, 3.0, POLYMER);
    magazine(solid, (3.8, 0.7), 1.9, GUNMETAL * 1.15);
    pipe(solid, (4.9, 7.5), 0.0, 0.42, POLYMER);
    pipe(solid, (7.5, 9.6), 0.0, 0.17, GUNMETAL);
    pipe(solid, (9.5, 10.0), 0.0, 0.23, GUNMETAL);
    post(solid, 7.8, 0.95);
    if launcher {
        pipe(solid, (5.0, 7.5), -0.78, 0.42, GUNMETAL * 1.1);
        solid.block(Vec3::new(4.8, 0.0, -0.8), Vec3::new(0.3, 0.2, 0.3), GUNMETAL);
    }
}

/// The M4 of the years 2000: short, with a sight, a box and a grip on its rails.
fn m4(solid: &mut Solid) {
    let butt = [(0.0, -0.95), (0.0, 0.3), (0.9, 0.3), (1.3, -0.35), (0.5, -0.95)];
    slab(solid, &butt, (-0.22, 0.22), POLYMER);
    pipe(solid, (0.6, 2.2), 0.0, 0.2, GUNMETAL);
    solid.block(Vec3::new(3.1, 0.0, -0.06), Vec3::new(1.0, 0.28, 0.42), GUNMETAL);
    grip(solid, 2.55, POLYMER);
    magazine(solid, (3.25, 0.7), 1.85, GUNMETAL * 1.15);
    solid.block(Vec3::new(5.25, 0.0, -0.02), Vec3::new(1.15, 0.33, 0.36), POLYMER);
    let fore = [(5.3, -0.35), (5.75, -0.35), (5.7, -1.35), (5.35, -1.35)];
    slab(solid, &fore, (-0.18, 0.18), POLYMER);
    pipe(solid, (6.4, 8.0), 0.0, 0.16, GUNMETAL);
    pipe(solid, (7.8, 8.2), 0.0, 0.22, GUNMETAL);
    post(solid, 6.7, 0.9);
    // The sight, and the box of the laser.
    solid.block(Vec3::new(3.1, 0.0, 0.48), Vec3::new(0.6, 0.12, 0.12), GUNMETAL);
    pipe(solid, (2.4, 3.7), 0.88, 0.28, POLYMER);
    pipe(solid, (3.4, 3.85), 0.88, 0.36, POLYMER);
    pipe(solid, (3.85, 3.9), 0.88, 0.28, LENS);
    let tan = Vec3::new(0.56, 0.48, 0.34);
    solid.block(Vec3::new(5.6, 0.0, 0.48), Vec3::new(0.42, 0.26, 0.15), tan);
}

/// The M249: a box of cartridges under it, a handle over its barrel.
fn m249(solid: &mut Solid) {
    let stock = [(0.0, -1.0), (0.0, 0.35), (2.6, 0.35), (2.6, -0.5)];
    slab(solid, &stock, (-0.24, 0.24), POLYMER);
    solid.block(Vec3::new(4.0, 0.0, -0.03), Vec3::new(1.4, 0.32, 0.5), GUNMETAL);
    solid.block(
        Vec3::new(3.9, 0.0, 0.58),
        Vec3::new(0.9, 0.28, 0.12),
        GUNMETAL * 1.15,
    );
    solid.block(Vec3::new(4.35, 0.0, -1.25), Vec3::new(0.75, 0.45, 0.7), OLIVE);
    grip(solid, 3.0, POLYMER);
    solid.block(Vec3::new(6.2, 0.0, -0.25), Vec3::new(0.8, 0.3, 0.3), POLYMER);
    pipe(solid, (5.4, 10.0), 0.05, 0.2, GUNMETAL);
    pipe(solid, (5.4, 8.0), -0.32, 0.13, GUNMETAL);
    pipe(solid, (9.9, 10.4), 0.05, 0.27, GUNMETAL);
    post(solid, 8.2, 0.85);
    let (foot, top) = (Vec3::new(5.8, 0.0, 0.25), Vec3::new(6.6, 0.3, 0.8));
    solid.bar((foot, 0.12), (top, 0.16), 4, POLYMER);
}

/// The M60: a long barrel, its legs near the muzzle, a belt on its left.
fn m60(solid: &mut Solid) {
    let stock = [(0.0, -1.0), (0.0, 0.4), (2.4, 0.35), (2.4, -0.45)];
    slab(solid, &stock, (-0.28, 0.28), POLYMER);
    solid.block(Vec3::new(4.0, 0.0, -0.03), Vec3::new(1.6, 0.32, 0.48), GUNMETAL);
    solid.block(
        Vec3::new(4.3, 0.0, 0.58),
        Vec3::new(0.9, 0.34, 0.14),
        GUNMETAL * 1.15,
    );
    belt(solid, 4.3);
    grip(solid, 3.2, POLYMER);
    solid.block(Vec3::new(6.6, 0.0, -0.3), Vec3::new(1.0, 0.33, 0.3), POLYMER);
    pipe(solid, (5.6, 10.6), 0.0, 0.2, GUNMETAL);
    pipe(solid, (5.6, 8.8), -0.36, 0.16, GUNMETAL);
    pipe(solid, (10.4, 11.0), 0.0, 0.26, GUNMETAL);
    post(solid, 10.0, 0.8);
}

/// The Kalashnikov with its curved magazine, or the longer one with a drum and legs.
fn kalashnikov(solid: &mut Solid, long: bool) {
    let stock = [(0.0, -1.25), (0.0, -0.05), (2.6, 0.25), (2.6, -0.5)];
    slab(solid, &stock, (-0.24, 0.24), WOOD);
    solid.block(Vec3::new(3.75, 0.0, -0.1), Vec3::new(1.15, 0.27, 0.4), GUNMETAL);
    pipe(solid, (2.7, 4.8), 0.22, 0.3, GUNMETAL * 1.12);
    grip(solid, 3.0, BAKELITE);
    if long {
        solid.wheel(Vec3::new(4.6, 0.0, -1.25), 0.85, 0.3, GUNMETAL * 1.1);
    } else {
        let upper = [(4.0, -0.4), (4.75, -0.4), (5.05, -1.35), (4.3, -1.5)];
        let lower = [(4.3, -1.5), (5.05, -1.35), (5.7, -2.1), (5.0, -2.45)];
        slab(solid, &upper, (-0.17, 0.17), GUNMETAL * 1.15);
        slab(solid, &lower, (-0.17, 0.17), GUNMETAL * 1.15);
    }
    let end = if long { 10.4 } else { 8.8 };
    solid.block(Vec3::new(5.8, 0.0, -0.2), Vec3::new(0.85, 0.3, 0.28), WOOD);
    pipe(solid, (4.95, 6.6), 0.4, 0.24, WOOD);
    pipe(solid, (6.6, 7.3), 0.4, 0.13, GUNMETAL);
    pipe(solid, (4.9, end), 0.0, 0.16, GUNMETAL);
    solid.block(Vec3::new(7.3, 0.0, 0.2), Vec3::new(0.15, 0.15, 0.3), GUNMETAL);
    post(solid, end - 0.6, 0.8);
}

/// The PKM: a hollow wooden stock, a box under it, a long thin barrel.
fn pkm(solid: &mut Solid) {
    let stock = [
        (0.0, -1.2),
        (0.0, 0.3),
        (0.5, 0.3),
        (2.6, 0.1),
        (2.6, -0.4),
        (0.6, -1.2),
    ];
    slab(solid, &stock, (-0.22, 0.22), WOOD);
    solid.block(Vec3::new(4.1, 0.0, -0.05), Vec3::new(1.5, 0.3, 0.45), GUNMETAL);
    solid.block(
        Vec3::new(4.2, 0.0, 0.5),
        Vec3::new(0.9, 0.3, 0.12),
        GUNMETAL * 1.15,
    );
    solid.block(Vec3::new(4.6, 0.0, -1.15), Vec3::new(0.9, 0.42, 0.6), OLIVE);
    belt(solid, 4.3);
    grip(solid, 3.1, BAKELITE);
    pipe(solid, (5.6, 11.2), 0.0, 0.2, GUNMETAL);
    pipe(solid, (5.6, 8.4), -0.33, 0.15, GUNMETAL);
    let muzzle = |x: f32| Vec3::X * x;
    taper(solid, (muzzle(11.2), 0.2), (muzzle(11.8), 0.32), 8, GUNMETAL);
    post(solid, 10.8, 0.8);
    let (foot, top) = (Vec3::new(6.0, 0.0, 0.2), Vec3::new(6.8, 0.3, 0.75));
    solid.bar((foot, 0.12), (top, 0.16), 4, WOOD);
}

/// The FAMAS: short, its magazine behind the grip, a long handle over it.
fn famas(solid: &mut Solid, grenade: bool) {
    let body = [(0.0, -0.95), (0.0, 0.4), (3.0, 0.4), (3.0, -0.55), (1.2, -0.95)];
    slab(solid, &body, (-0.3, 0.3), POLYMER);
    solid.block(
        Vec3::new(-0.05, 0.0, -0.27),
        Vec3::new(0.12, 0.32, 0.7),
        POLYMER * 0.8,
    );
    solid.block(Vec3::new(4.3, 0.0, -0.08), Vec3::new(1.3, 0.28, 0.44), GUNMETAL);
    magazine(solid, (1.9, 0.7), 2.1, GUNMETAL * 1.15);
    grip(solid, 3.6, POLYMER);
    // The handle, on its two posts.
    let bar = [(2.2, 0.95), (5.5, 0.95), (5.5, 1.22), (2.2, 1.22)];
    let rear = [(1.7, 0.4), (2.2, 0.4), (2.6, 1.22), (2.2, 1.22)];
    let fore = [(5.6, 0.36), (6.1, 0.36), (5.5, 1.22), (5.2, 1.22)];
    for outline in [bar, rear, fore] {
        slab(solid, &outline, (-0.15, 0.15), GUNMETAL * 1.1);
    }
    pipe(solid, (5.6, 7.7), 0.0, 0.17, GUNMETAL);
    for ring in [6.25, 6.7] {
        pipe(solid, (ring, ring + 0.15), 0.0, 0.25, GUNMETAL);
    }
    pipe(solid, (7.35, 7.8), 0.0, 0.22, GUNMETAL);
    // Its legs, folded along both sides.
    for side in [-0.38, 0.38] {
        let (hinge, foot) = (Vec3::new(5.4, side, 0.25), Vec3::new(3.3, side, 0.12));
        solid.bar((hinge, 0.09), (foot, 0.09), 4, GUNMETAL * 1.3);
    }
    if grenade {
        let at = |x: f32| Vec3::X * x;
        pipe(solid, (7.0, 8.5), 0.0, 0.34, SHELL);
        taper(solid, (at(8.5), 0.34), (at(9.1), 0.1), 8, SHELL);
        pipe(solid, (6.9, 7.0), 0.0, 0.42, GUNMETAL);
    }
}

/// The French machine gun: a round body, a thin stock, a cone at the muzzle.
fn aa52(solid: &mut Solid) {
    pipe(solid, (0.2, 2.6), -0.1, 0.15, GUNMETAL);
    solid.block(Vec3::new(0.1, 0.0, -0.3), Vec3::new(0.12, 0.22, 0.7), POLYMER);
    pipe(solid, (2.6, 6.0), 0.0, 0.42, GUNMETAL);
    solid.block(
        Vec3::new(4.2, 0.0, 0.46),
        Vec3::new(0.8, 0.3, 0.12),
        GUNMETAL * 1.15,
    );
    belt(solid, 4.2);
    grip(solid, 3.3, POLYMER);
    pipe(solid, (6.0, 11.0), 0.0, 0.2, GUNMETAL);
    let muzzle = |x: f32| Vec3::X * x;
    taper(solid, (muzzle(11.0), 0.2), (muzzle(11.6), 0.34), 8, GUNMETAL);
    let (foot, top) = (Vec3::new(6.2, 0.0, 0.2), Vec3::new(6.9, 0.3, 0.75));
    solid.bar((foot, 0.12), (top, 0.16), 4, POLYMER);
}

fn machine_gun(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let light = soldier.look.model.is_none() && matches!(army, Army::Recent | Army::Marsouin);
    let (grips, hinge): (Grips, f32) = match army {
        Army::Desert | Army::Recent | Army::Marsouin if light => ((3.0, 5.4), 8.0),
        Army::Desert | Army::Recent | Army::Marsouin => ((3.2, 5.2), 9.8),
        Army::France => ((3.3, 5.3), 7.0),
        Army::Iraq => ((3.1, 5.2), 8.4),
    };
    let place = hold(soldier, grips, -0.3);
    solid.within(place, |solid| match army {
        Army::Desert | Army::Recent | Army::Marsouin if light => m249(solid),
        Army::Desert | Army::Recent | Army::Marsouin => m60(solid),
        Army::France => aa52(solid),
        Army::Iraq => pkm(solid),
    });
    bipod(solid, place, Vec3::new(hinge, 0.0, -0.2));
}

/// A rifle with a bolt and a telescope: the American one in its green stock, or the French one
/// with its wooden stock and a sleeve around its barrel.
fn sniper_rifle(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let french = matches!(army, Army::France | Army::Marsouin);
    let wood = if french { WOOD } else { STOCK };
    let place = hold(soldier, (2.7, 5.2), -0.3);
    solid.within(place, |solid| {
        let butt = [(0.0, -1.05), (0.0, 0.2), (2.4, 0.2), (3.0, -0.1), (2.9, -0.6)];
        slab(solid, &butt, (-0.26, 0.26), wood);
        solid.block(Vec3::new(4.9, 0.0, -0.3), Vec3::new(2.0, 0.27, 0.25), wood);
        let handle = [(2.5, -0.55), (3.0, -0.55), (2.65, -1.4), (2.2, -1.3)];
        slab(solid, &handle, (-0.2, 0.2), wood);
        pipe(solid, (2.6, 4.7), 0.1, 0.22, GUNMETAL);
        let (bolt, knob) = (Vec3::new(3.4, -0.2, 0.1), Vec3::new(3.3, -0.75, -0.25));
        solid.bar((bolt, 0.1), (knob, 0.16), 4, GUNMETAL * 1.2);
        if french {
            magazine(solid, (3.7, 0.6), 1.3, GUNMETAL);
            pipe(solid, (4.7, 10.0), 0.1, 0.3, POLYMER);
            pipe(solid, (10.0, 11.3), 0.1, 0.17, GUNMETAL);
        } else {
            pipe(solid, (4.7, 10.9), 0.1, 0.19, GUNMETAL);
        }
        scope(solid, (2.8, 5.6), 0.78);
    });
    let hinge = if french { 5.4 } else { 6.6 };
    bipod(solid, place, Vec3::new(hinge, 0.0, -0.3));
}

/// The heavy rifle of the years 2000: a long box, a thick barrel and a wide brake at its end.
fn heavy_rifle(solid: &mut Solid, soldier: &Soldier) {
    let place = hold(soldier, (2.6, 4.6), -0.3);
    solid.within(place, |solid| {
        solid.block(Vec3::new(0.1, 0.0, -0.2), Vec3::new(0.15, 0.3, 0.7), POLYMER);
        solid.block(Vec3::new(4.0, 0.0, -0.08), Vec3::new(3.8, 0.32, 0.5), GUNMETAL);
        grip(solid, 2.6, POLYMER);
        magazine(solid, (3.6, 1.1), 2.0, GUNMETAL * 1.15);
        pipe(solid, (7.8, 13.4), 0.0, 0.26, GUNMETAL * 1.1);
        pipe(solid, (13.4, 14.5), 0.0, 0.2, GUNMETAL);
        for at in [13.6, 14.25] {
            solid.block(Vec3::new(at, 0.0, 0.0), Vec3::new(0.18, 0.62, 0.3), GUNMETAL);
        }
        scope(solid, (2.6, 5.6), 1.0);
        let handle = [(5.9, 0.4), (7.3, 0.4), (7.1, 0.9), (6.1, 0.9)];
        slab(solid, &handle, (-0.12, 0.12), GUNMETAL);
    });
    bipod(solid, place, Vec3::new(7.5, 0.0, -0.4));
}

/// The M32: six grenades in a drum.
fn grenade_launcher(solid: &mut Solid) {
    let butt = [(0.0, -0.95), (0.0, 0.3), (0.9, 0.3), (1.3, -0.35), (0.5, -0.95)];
    slab(solid, &butt, (-0.22, 0.22), POLYMER);
    pipe(solid, (0.6, 2.1), 0.0, 0.2, GUNMETAL);
    solid.block(Vec3::new(2.6, 0.0, -0.05), Vec3::new(0.6, 0.3, 0.42), GUNMETAL);
    grip(solid, 2.4, POLYMER);
    let at = |x: f32| Vec3::new(x, 0.0, -0.15);
    drum(solid, at(3.2), at(4.75), 0.88, 10, GUNMETAL * 1.15);
    drum(solid, at(4.75), at(6.6), 0.42, 8, GUNMETAL);
    let fore = [(5.3, -0.5), (5.75, -0.5), (5.7, -1.5), (5.35, -1.5)];
    slab(solid, &fore, (-0.18, 0.18), POLYMER);
    // The sight, on its rail.
    solid.block(Vec3::new(4.2, 0.0, 0.8), Vec3::new(1.2, 0.14, 0.1), GUNMETAL);
    solid.block(Vec3::new(3.9, 0.0, 1.15), Vec3::new(0.35, 0.2, 0.28), POLYMER);
}

fn binoculars(solid: &mut Solid, soldier: &Soldier) {
    let head = soldier.body.head;
    for side in [-0.52, 0.52] {
        let (eye, front) = (
            head + Vec3::new(1.6, side, 0.15),
            head + Vec3::new(3.3, side * 1.1, 0.25),
        );
        taper(solid, (eye, 0.36), (front, 0.5), 8, OLIVE * 0.75);
        taper(solid, (front, 0.42), (front + Vec3::X * 0.06, 0.42), 8, LENS);
    }
    solid.block(
        head + Vec3::new(2.4, 0.0, 0.25),
        Vec3::new(0.45, 0.3, 0.22),
        POLYMER,
    );
}

/// The glasses of a chief, in his left hand at his chest.
fn field_glasses(solid: &mut Solid, soldier: &Soldier) {
    let hand = soldier.body.hands[1];
    let along = Vec3::new(0.85, 0.0, 0.5).normalize();
    for side in [-0.42, 0.42] {
        let middle = hand + Vec3::new(0.2, side, 0.35);
        let (eye, front) = (middle - along * 0.75, middle + along * 0.75);
        taper(solid, (eye, 0.32), (front, 0.44), 8, OLIVE * 0.75);
    }
    // Their strap, around his neck.
    let neck = soldier.body.chest + soldier.body.up * 1.3;
    for side in [-0.9, 0.9] {
        let from = hand + Vec3::new(-0.3, side * 0.5, 0.5);
        solid.bar((from, 0.08), (neck + Vec3::Y * side, 0.08), 4, POLYMER);
    }
}

/// A mine detector: its head near the ground, its box in the left hand.
fn detector(solid: &mut Solid, soldier: &Soldier) {
    let [near, far] = soldier.body.hands;
    let (top, low) = (near + Vec3::new(-1.2, 0.55, 1.3), Vec3::new(10.0, 0.0, 1.5));
    solid.bar((top, 0.2), (low, 0.18), 6, OLIVE * 0.8);
    solid.bar(
        (low, 0.18),
        (low + Vec3::new(0.5, 0.0, -0.6), 0.18),
        5,
        OLIVE * 0.8,
    );
    let head = Vec3::new(10.5, 0.0, 0.75);
    let disc = |lift: f32, radius: f32| (head + Vec3::Z * lift, Vec3::X * radius, Vec3::Y * radius);
    solid.tube(&[disc(0.0, 1.9), disc(0.3, 1.9)], 12, OLIVE * 1.25);
    solid.tube(&[disc(0.3, 1.1), disc(0.4, 1.1)], 10, POLYMER);
    solid.block(far + Vec3::new(0.1, 0.2, -0.75), Vec3::new(0.7, 0.4, 0.5), OLIVE);
    solid.bar(
        (far + Vec3::new(0.3, 0.2, -1.2), 0.08),
        (top.lerp(low, 0.25), 0.08),
        4,
        POLYMER,
    );
}

/// The place of a tube on the right shoulder, and where both hands are along it.
fn shouldered(soldier: &Soldier, side: f32) -> (Transform, [Vec3; 2]) {
    let (rear, front) = span(soldier.held);
    let place = frame(rear + Vec3::Y * side, front - rear);
    let seen = |hand: Vec3| place.rotation.inverse() * (hand - place.translation);
    (place, soldier.body.hands.map(seen))
}

/// The Javelin: a tube between two large caps, and the sight that the man holds against it.
fn javelin(solid: &mut Solid, soldier: &Soldier) {
    let (place, [near, far]) = shouldered(soldier, -1.95);
    solid.within(place, |solid| {
        spare_missile(solid);
        // The sight: its lens looks forward, its eyepiece is at the face.
        let middle = Vec3::new(f32::midpoint(near.x, far.x), 1.95, -0.25);
        solid.block(middle, Vec3::new(1.25, 0.95, 0.85), OLIVE * 0.72);
        solid.block(middle - Vec3::Y * 1.1, Vec3::new(0.5, 0.3, 0.3), OLIVE * 0.72);
        let lens = middle + Vec3::new(1.25, 0.2, 0.1);
        drum(solid, lens, lens + Vec3::X * 0.25, 0.55, 8, POLYMER);
        drum(solid, lens + Vec3::X * 0.25, lens + Vec3::X * 0.3, 0.42, 8, LENS);
        let eye = middle + Vec3::new(-1.25, 0.0, 0.35);
        drum(solid, eye - Vec3::X * 0.45, eye, 0.36, 8, POLYMER);
        for hand in [near, far] {
            let top = Vec3::new(hand.x, hand.y, middle.z - 0.6);
            solid.bar((top, 0.3), (hand, 0.3), 5, POLYMER);
        }
    });
}

/// The tube of a Javelin alone, from its back end.
fn spare_missile(solid: &mut Solid) {
    let at = |x: f32| Vec3::X * x;
    drum(solid, at(0.4), at(11.0), 0.62, 10, OLIVE);
    drum(solid, at(-0.2), at(0.9), 1.05, 10, POLYMER * 1.15);
    drum(solid, at(10.3), at(11.5), 1.05, 10, POLYMER * 1.15);
    solid.block(Vec3::new(5.6, 0.0, 0.75), Vec3::new(1.0, 0.12, 0.14), POLYMER);
}

/// The RPG-7: a thin tube, wood around its middle, a cone behind and its rocket in front.
fn rpg(solid: &mut Solid, soldier: &Soldier) {
    let (place, hands) = shouldered(soldier, -1.5);
    let paint = OLIVE * 0.85;
    solid.within(place, |solid| {
        let at = |x: f32| Vec3::X * x;
        taper(solid, (at(0.0), 0.8), (at(1.5), 0.4), 8, paint);
        drum(solid, at(1.5), at(12.4), 0.4, 8, paint);
        drum(solid, at(4.0), at(8.0), 0.54, 8, WOOD);
        // The sight, on the left.
        solid.block(Vec3::new(8.6, 0.5, 0.75), Vec3::new(0.55, 0.22, 0.4), POLYMER);
        solid.block(Vec3::new(8.6, 0.3, 0.3), Vec3::new(0.2, 0.2, 0.2), POLYMER);
        post(solid, 11.8, 1.0);
        for hand in hands {
            let top = Vec3::new(hand.x + 0.2, 0.0, -0.3);
            solid.bar((top, 0.3), (hand, 0.3), 5, WOOD);
        }
        rocket(solid, at(12.4), Vec3::X);
    });
}

/// The rocket of an RPG-7, from the mouth of its tube.
fn rocket(solid: &mut Solid, from: Vec3, along: Vec3) {
    let at = |far: f32| from + along * far;
    drum(solid, at(0.0), at(0.7), 0.3, 8, SHELL);
    taper(solid, (at(0.7), 0.3), (at(1.6), 0.88), 10, SHELL);
    taper(solid, (at(1.6), 0.88), (at(3.4), 0.28), 10, SHELL);
    drum(solid, at(3.4), at(3.8), 0.16, 6, GUNMETAL * 1.4);
}

/// A mortar bomb in the raised hand of a loader, its nose down towards the tube.
fn bomb(solid: &mut Solid, soldier: &Soldier) {
    let hand = soldier.body.hands[0];
    let along = Vec3::new(0.5, 0.0, -0.87);
    let at = |far: f32| hand + along * far;
    taper(solid, (at(-0.5), 0.3), (at(0.3), 0.5), 8, SHELL);
    taper(solid, (at(0.3), 0.5), (at(1.5), 0.18), 8, SHELL);
    drum(solid, at(1.5), at(1.75), 0.14, 6, BRASS);
    drum(solid, at(-1.5), at(-0.5), 0.15, 6, GUNMETAL);
    drum(solid, at(-1.7), at(-1.2), 0.42, 6, GUNMETAL * 1.2);
}

/// What the helper of a tube carries on his back.
fn rounds(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let body = &soldier.body;
    if army == Army::Iraq {
        // Three rockets stand out of a canvas pack.
        let canvas = Vec3::new(0.5, 0.47, 0.31);
        super::super::parts::pouch(solid, body, (PI, 0.55), Vec3::new(0.65, 1.4, 1.3), canvas);
        for side in [-0.85, 0.0, 0.85] {
            let from = body.chest - body.up * 0.9 - body.front * 2.15 + Vec3::Y * side;
            rocket(solid, from, body.up);
        }
    } else {
        solid.within(back(soldier, 0.5), |solid| {
            solid.within(Transform::from_xyz(0.0, 0.8, 0.0), spare_missile);
        });
    }
}
