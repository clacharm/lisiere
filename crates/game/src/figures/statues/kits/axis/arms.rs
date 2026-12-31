//! What the men hold: each army has its own rifles, machine guns and tubes.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use lisiere_rules::data::Figures;

use super::build::slab;
use super::{BAKELITE, BEECH, BRASS, BRIGHT, GUNMETAL, LEATHER, OCHRE, WALNUT, camouflaged};
use crate::figures::men::{self, Held};
use crate::figures::statues::Soldier;
use crate::solid::Solid;

/// The dark green of shells and rockets.
const SHELL: Vec3 = Vec3::new(0.26, 0.31, 0.24);
const LENS: Vec3 = Vec3::new(0.55, 0.68, 0.75);

pub fn weapon(solid: &mut Solid, soldier: &Soldier) -> bool {
    let held = soldier.held;
    let italian = soldier.nation == "italy";
    if held.is_empty() {
        spare(solid, soldier);
    } else if held == men::RIFLE_RUNNING || held == men::RIFLE_FIRING || held == men::RIFLE_AIMING {
        shoulder_arm(solid, soldier);
    } else if held == men::BINOCULARS || held == men::FIELD_GLASSES {
        Line::of(held, 0).build(solid, binoculars);
    } else if held == men::SCOPED_RIFLE {
        Line::of(held, 1).build(solid, |solid, long| {
            rifle(solid, long, italian);
            scope(solid);
        });
    } else if held == men::HEAVY_RIFLE {
        let line = Line::of(held, 2);
        line.build(solid, tank_rifle);
        bipod(solid, line.at(0.66 * line.long));
    } else if held == men::LIGHT_MACHINE_GUN {
        light_machine_gun(solid, soldier);
    } else if held == men::PANZERFAUST {
        // On the right shoulder, beside the head.
        solid.within(Transform::from_xyz(0.0, -1.1, 0.0), |solid| {
            Line::of(held, 2).build(solid, panzerfaust);
        });
    } else if held == men::BAZOOKA {
        solid.within(Transform::from_xyz(0.0, -1.2, 0.0), |solid| {
            Line::of(held, 0).build(solid, stovepipe);
        });
    } else if held == men::DETECTOR {
        detector(solid, held);
    } else {
        return false;
    }
    true
}

/// The line of what a man holds, from its butt to its muzzle.
struct Line {
    butt: Vec3,
    turn: Quat,
    long: f32,
}

impl Line {
    /// From the start of the first piece of the drawing to the end of piece `last`.
    fn of(held: &Held, last: usize) -> Self {
        let limb = |rank: usize| {
            held.get(rank)
                .map_or((0.0, 0.0, 0.0, 1.0, 0.0, 0.0), |piece| piece.1)
        };
        let (first, last) = (limb(0), limb(last));
        let butt = Vec3::new(first.0, 0.0, first.1);
        let line = Vec3::new(last.3, 0.0, last.4) - butt;
        Self {
            butt,
            turn: Quat::from_rotation_y(-line.z.atan2(line.x)),
            long: line.length(),
        }
    }

    /// A point of the line, in the place of the man.
    fn at(&self, along: f32) -> Vec3 {
        self.butt + self.turn * Vec3::X * along
    }

    /// Builds a weapon whose butt is at the origin and whose barrel runs along `x`.
    fn build(&self, solid: &mut Solid, weapon: impl FnOnce(&mut Solid, f32)) {
        let place = Transform::from_translation(self.butt).with_rotation(self.turn);
        solid.within(place, |solid| weapon(solid, self.long));
    }
}

/// A point of a weapon: along its barrel, and above it.
const fn on(along: f32, lift: f32) -> Vec3 {
    Vec3::new(along, 0.0, lift)
}

/// Rifles for most, a submachine gun for the sergeant, assault rifles at the end of the war.
fn shoulder_arm(solid: &mut Solid, soldier: &Soldier) {
    let italian = soldier.nation == "italy";
    let late = camouflaged(soldier.nation, soldier.look);
    let squad = soldier.look.figures == Figures::Squad;
    let leads = squad && *soldier.pose == men::RUNNING;
    let kneels = squad && *soldier.pose == men::AIMING;
    Line::of(soldier.held, 1).build(solid, |solid, long| match (italian, leads) {
        (true, true) => beretta(solid),
        (false, true) if !late => schmeisser(solid),
        (false, _) if late && (leads || kneels) => assault_rifle(solid),
        _ => rifle(solid, long, italian),
    });
}

/// The wooden butt of a rifle, from its plate to its wrist.
fn butt(solid: &mut Solid, long: f32, color: Vec3) {
    let shape = [(0.0, 0.4), (0.0, -1.0), (0.4, -1.05), (long, -0.3), (long, 0.4)];
    slab(solid, &shape, (-0.32, 0.32), color);
}

/// A grip under a weapon.
fn grip(solid: &mut Solid, along: f32, color: Vec3) {
    solid.bar((on(along, -0.3), 0.28), (on(along - 0.3, -1.3), 0.26), 5, color);
}

/// A bolt-action rifle: the German one, or the Italian one with its magazine under the stock.
fn rifle(solid: &mut Solid, long: f32, italian: bool) {
    let (wood, bare) = if italian { (BEECH, 0.62) } else { (WALNUT, 0.74) };
    butt(solid, 2.8, wood);
    solid.bar((on(2.6, 0.05), 0.42), (on(bare * long, 0.08), 0.33), 6, wood);
    solid.bar(
        (on(bare * long - 0.4, 0.16), 0.23),
        (on(long, 0.16), 0.2),
        6,
        GUNMETAL,
    );
    solid.bar((on(2.7, 0.38), 0.27), (on(4.0, 0.38), 0.27), 6, GUNMETAL);
    solid.ball(Vec3::new(3.0, -0.6, 0.2), Vec3::splat(0.26), 0.0, 5, BRIGHT);
    solid.block(on(bare * long, 0.1), Vec3::new(0.12, 0.38, 0.4), GUNMETAL);
    solid.block(on(long - 0.3, 0.45), Vec3::new(0.1, 0.08, 0.16), GUNMETAL);
    let sling = |along: f32, lift: f32| Vec3::new(along, 0.4, lift);
    solid.bar(
        (sling(1.0, -0.55), 0.1),
        (sling(bare * long, -0.25), 0.1),
        4,
        LEATHER,
    );
    if italian {
        solid.block(on(3.5, -0.6), Vec3::new(0.5, 0.2, 0.38), GUNMETAL);
    }
}

/// The telescope of a sniper, on its two mounts.
fn scope(solid: &mut Solid) {
    solid.bar((on(2.9, 0.98), 0.3), (on(5.3, 0.98), 0.3), 6, GUNMETAL);
    solid.ball(on(5.55, 0.98), Vec3::new(0.12, 0.28, 0.28), 0.0, 5, LENS);
    for along in [3.3, 4.8] {
        solid.block(on(along, 0.62), Vec3::new(0.14, 0.14, 0.2), GUNMETAL);
    }
}

/// The German submachine gun: all steel and bakelite, a straight magazine, a folding stock.
fn schmeisser(solid: &mut Solid) {
    solid.bar((on(0.7, 0.1), 0.15), (on(4.0, 0.0), 0.15), 4, GUNMETAL);
    solid.block(on(0.65, -0.25), Vec3::new(0.1, 0.25, 0.55), GUNMETAL);
    solid.bar((on(3.9, 0.1), 0.42), (on(6.9, 0.1), 0.4), 6, GUNMETAL);
    grip(solid, 4.5, BAKELITE);
    solid.block(on(5.4, -0.35), Vec3::new(0.9, 0.28, 0.22), BAKELITE);
    solid.block(on(6.9, -1.2), Vec3::new(0.26, 0.2, 1.05), GUNMETAL);
    solid.bar((on(6.9, 0.1), 0.23), (on(8.8, 0.1), 0.2), 5, GUNMETAL);
    solid.block(on(8.6, 0.42), Vec3::new(0.1, 0.1, 0.18), GUNMETAL);
}

/// The German assault rifle: a wooden butt, a stamped body, a long curved magazine.
fn assault_rifle(solid: &mut Solid) {
    butt(solid, 2.7, WALNUT);
    solid.block(on(4.1, 0.05), Vec3::new(1.5, 0.3, 0.5), GUNMETAL);
    grip(solid, 3.4, WALNUT);
    solid.bar((on(5.0, -0.4), 0.3), (on(5.3, -1.4), 0.3), 4, GUNMETAL);
    solid.bar((on(5.3, -1.4), 0.3), (on(5.9, -2.2), 0.28), 4, GUNMETAL);
    solid.bar((on(5.6, -0.05), 0.36), (on(7.1, -0.05), 0.33), 6, GUNMETAL);
    solid.bar((on(7.1, -0.1), 0.2), (on(8.9, -0.1), 0.18), 5, GUNMETAL);
    solid.bar((on(5.6, 0.36), 0.16), (on(7.9, 0.3), 0.14), 4, GUNMETAL);
    solid.block(on(8.5, 0.25), Vec3::new(0.1, 0.1, 0.3), GUNMETAL);
}

/// The Italian submachine gun: a rifle stock, a pierced jacket around the barrel.
fn beretta(solid: &mut Solid) {
    butt(solid, 2.8, BEECH);
    solid.bar((on(2.6, 0.0), 0.42), (on(5.8, 0.0), 0.36), 6, BEECH);
    solid.bar((on(3.0, 0.4), 0.3), (on(5.8, 0.4), 0.3), 6, GUNMETAL);
    solid.bar((on(5.8, 0.3), 0.32), (on(8.4, 0.3), 0.3), 6, GUNMETAL * 1.3);
    solid.bar((on(8.4, 0.3), 0.36), (on(8.8, 0.3), 0.36), 6, GUNMETAL);
    solid.block(on(5.3, -1.1), Vec3::new(0.26, 0.2, 0.9), GUNMETAL);
}

/// The machine gun of a squad, lying on its bipod.
fn light_machine_gun(solid: &mut Solid, soldier: &Soldier) {
    let line = Line::of(soldier.held, 2);
    let late = camouflaged(soldier.nation, soldier.look);
    line.build(solid, |solid, long| match (soldier.nation == "italy", late) {
        (true, _) => breda(solid, long),
        (false, true) => saw(solid, long, true),
        (false, false) => drum_gun(solid, long, true),
    });
    bipod(solid, line.at(0.76 * line.long));
}

/// Two legs from a point of a weapon to the ground.
fn bipod(solid: &mut Solid, top: Vec3) {
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(top.x + 0.5, side * 1.7, 0.15);
        solid.bar((top, 0.17), (foot, 0.14), 4, GUNMETAL);
    }
}

/// The German machine gun of the first years: a round pierced jacket, a drum on its left.
pub fn drum_gun(solid: &mut Solid, long: f32, drum: bool) {
    let stock = [(0.0, 0.45), (0.0, -0.85), (0.5, -0.9), (2.2, -0.3), (2.2, 0.4)];
    slab(solid, &stock, (-0.3, 0.3), BAKELITE);
    solid.bar((on(2.2, 0.05), 0.48), (on(4.9, 0.05), 0.48), 7, GUNMETAL);
    grip(solid, 3.0, BAKELITE);
    solid.bar(
        (on(4.9, 0.05), 0.4),
        (on(long - 1.2, 0.05), 0.38),
        8,
        GUNMETAL * 1.3,
    );
    for hole in 0..6u8 {
        let along = 5.4 + (long - 7.2) * f32::from(hole) / 5.0;
        for side in [-0.33, 0.33] {
            solid.ball(
                Vec3::new(along, side, 0.15),
                Vec3::splat(0.16),
                0.0,
                4,
                GUNMETAL * 0.5,
            );
        }
    }
    solid.bar(
        (on(long - 1.2, 0.05), 0.26),
        (on(long - 0.3, 0.05), 0.42),
        7,
        GUNMETAL,
    );
    solid.block(on(long - 1.5, 0.5), Vec3::new(0.1, 0.08, 0.22), GUNMETAL);
    if drum {
        solid.wheel(Vec3::new(4.0, 0.75, -0.1), 0.85, 0.3, GUNMETAL * 1.15);
    }
}

/// The German machine gun of the last years: a square jacket open on the right, a flared muzzle,
/// and its belt.
pub fn saw(solid: &mut Solid, long: f32, belt: bool) {
    let stock = [(0.0, 0.3), (0.0, -0.7), (0.6, -0.9), (2.0, -0.2), (2.0, 0.35)];
    slab(solid, &stock, (-0.3, 0.3), BAKELITE);
    solid.block(on(3.6, 0.05), Vec3::new(1.6, 0.4, 0.5), GUNMETAL);
    grip(solid, 3.0, BAKELITE);
    let (from, to) = (5.2, long - 1.5);
    let (middle, half) = (f32::midpoint(from, to), (to - from) / 2.0);
    solid.block(on(middle, 0.05), Vec3::new(half, 0.36, 0.42), GUNMETAL * 1.3);
    solid.block(
        Vec3::new(middle, -0.37, 0.05),
        Vec3::new(0.7 * half, 0.03, 0.18),
        GUNMETAL * 0.5,
    );
    solid.bar((on(to, 0.05), 0.22), (on(long - 0.4, 0.05), 0.5), 7, GUNMETAL);
    solid.block(on(to - 0.3, 0.6), Vec3::new(0.1, 0.08, 0.2), GUNMETAL);
    if belt {
        solid.block(Vec3::new(4.2, 0.75, 0.1), Vec3::new(0.45, 0.4, 0.12), BRASS);
        solid.block(Vec3::new(4.2, 1.1, -0.6), Vec3::new(0.45, 0.1, 0.7), BRASS);
    }
}

/// The Italian light machine gun: a square body, its magazine flat on the right, a finned barrel.
fn breda(solid: &mut Solid, long: f32) {
    butt(solid, 2.4, BEECH);
    solid.block(on(3.9, 0.05), Vec3::new(1.7, 0.42, 0.52), GUNMETAL);
    grip(solid, 3.0, BEECH);
    solid.block(
        Vec3::new(4.6, -1.0, 0.1),
        Vec3::new(1.1, 0.6, 0.28),
        GUNMETAL * 1.25,
    );
    solid.bar((on(5.6, 0.1), 0.32), (on(long - 1.0, 0.1), 0.28), 7, GUNMETAL);
    for fin in 0..4u8 {
        let along = 6.0 + 0.55 * f32::from(fin);
        solid.bar(
            (on(along, 0.1), 0.5),
            (on(along + 0.1, 0.1), 0.5),
            7,
            GUNMETAL * 1.2,
        );
    }
    solid.bar(
        (on(long - 1.0, 0.1), 0.24),
        (on(long - 0.2, 0.1), 0.42),
        6,
        GUNMETAL,
    );
    solid.bar((on(5.0, 0.6), 0.14), (on(6.4, 0.9), 0.14), 4, GUNMETAL);
}

/// The German rifle against tanks: a very long barrel with its brake, a box of rounds on each side.
fn tank_rifle(solid: &mut Solid, long: f32) {
    let stock = [(0.0, 0.4), (0.0, -0.8), (0.5, -0.85), (1.6, -0.2), (1.6, 0.4)];
    slab(solid, &stock, (-0.3, 0.3), BAKELITE);
    solid.block(on(3.2, 0.05), Vec3::new(1.7, 0.36, 0.48), GUNMETAL);
    grip(solid, 2.8, BAKELITE);
    for side in [-0.75, 0.75] {
        solid.block(
            Vec3::new(3.9, side, 0.0),
            Vec3::new(0.7, 0.3, 0.5),
            GUNMETAL * 1.3,
        );
    }
    solid.bar((on(4.8, 0.1), 0.36), (on(long - 0.9, 0.1), 0.28), 6, GUNMETAL);
    solid.bar(
        (on(long - 0.9, 0.1), 0.55),
        (on(long - 0.2, 0.1), 0.55),
        6,
        GUNMETAL,
    );
    solid.bar((on(4.4, 0.6), 0.14), (on(6.0, 0.95), 0.14), 4, GUNMETAL);
}

/// Binoculars: two tubes, wider in front.
fn binoculars(solid: &mut Solid, long: f32) {
    for side in [-0.45, 0.45] {
        let tube = |along: f32| Vec3::new(along, side, 0.0);
        solid.bar((tube(-0.2), 0.36), (tube(0.5 * long), 0.4), 6, LEATHER);
        solid.bar((tube(0.5 * long), 0.52), (tube(long + 0.2), 0.56), 6, LEATHER);
    }
    solid.block(on(0.5 * long, 0.0), Vec3::new(0.3, 0.45, 0.2), GUNMETAL);
}

/// The German throwaway tube against tanks: a thin pipe and a large head.
fn panzerfaust(solid: &mut Solid, long: f32) {
    let neck = long - 3.2;
    solid.bar((on(0.0, 0.0), 0.34), (on(neck, 0.0), 0.34), 6, OCHRE);
    solid.bar((on(neck, 0.0), 0.4), (on(neck + 1.4, 0.0), 1.2), 8, OCHRE * 0.92);
    solid.bar((on(neck + 1.4, 0.0), 1.2), (on(long, 0.0), 0.4), 8, OCHRE * 0.92);
    solid.block(on(0.62 * long, 0.5), Vec3::new(0.5, 0.1, 0.2), GUNMETAL);
}

/// The German rocket launcher: a long pipe, a shield with its window, a guard at the muzzle.
fn stovepipe(solid: &mut Solid, long: f32) {
    solid.bar((on(0.0, 0.0), 0.62), (on(long, 0.0), 0.62), 8, OCHRE * 0.9);
    solid.bar((on(0.1, 0.0), 0.85), (on(0.4, 0.0), 0.85), 8, OCHRE * 0.75);
    solid.bar(
        (on(long - 0.4, 0.0), 0.8),
        (on(long - 0.1, 0.0), 0.8),
        8,
        OCHRE * 0.75,
    );
    let shield = Vec3::new(0.6 * long, 0.5, 0.9);
    solid.block(shield, Vec3::new(0.1, 1.6, 1.5), OCHRE * 0.82);
    solid.block(
        shield + Vec3::new(0.0, 0.7, 0.6),
        Vec3::new(0.14, 0.45, 0.35),
        LENS,
    );
    grip(solid, 0.47 * long, GUNMETAL);
}

/// A rocket for that launcher.
fn rocket(solid: &mut Solid, long: f32) {
    solid.bar((on(0.0, 0.0), 0.5), (on(0.3, 0.0), 0.5), 6, SHELL * 0.8);
    solid.bar((on(0.0, 0.0), 0.26), (on(0.6 * long, 0.0), 0.26), 5, SHELL * 0.8);
    solid.bar((on(0.6 * long, 0.0), 0.56), (on(long - 0.8, 0.0), 0.56), 6, SHELL);
    solid.bar((on(long - 0.8, 0.0), 0.5), (on(long, 0.0), 0.12), 6, SHELL);
}

/// A mine detector: a pole, its box, and a flat search frame on the ground.
fn detector(solid: &mut Solid, held: &Held) {
    let line = Line::of(held, 0);
    line.build(solid, |solid, long| {
        solid.bar((on(-2.5, 0.0), 0.22), (on(long, 0.0), 0.22), 5, BEECH);
        solid.block(on(-1.2, 0.5), Vec3::new(0.8, 0.5, 0.45), GUNMETAL * 1.3);
    });
    let frame = line.at(line.long) + Vec3::new(1.1, 0.0, -0.45);
    solid.block(frame, Vec3::new(1.9, 1.3, 0.18), BEECH * 0.85);
    solid.block(frame + Vec3::Z * 0.1, Vec3::new(1.4, 0.85, 0.14), GUNMETAL);
}

/// What the men who serve a weapon have in their hands: a rocket, a spare tube, a mortar bomb.
fn spare(solid: &mut Solid, soldier: &Soldier) {
    let hands = soldier.body.hands;
    let middle = hands[0].midpoint(hands[1]).with_y(0.0);
    match soldier.look.figures {
        Figures::Rocket if soldier.look.model.is_some() => {
            // A second tube, held upright.
            let place = Transform::from_translation(middle - Vec3::Z * 5.0)
                .with_rotation(Quat::from_rotation_y(-FRAC_PI_2));
            solid.within(place, |solid| panzerfaust(solid, 11.5));
        }
        Figures::Rocket => {
            let place = Transform::from_translation(middle - Vec3::new(2.4, 0.0, 0.6))
                .with_rotation(Quat::from_rotation_y(-0.3));
            solid.within(place, |solid| rocket(solid, 6.0));
        }
        Figures::Mortar if soldier.rank == 0 => {
            let at = hands[0] + Vec3::new(0.3, 0.0, 0.7);
            solid.ball(at, Vec3::new(0.58, 0.58, 1.15), 0.0, 6, SHELL);
            solid.bar(
                (at - Vec3::Z * 0.9, 0.22),
                (at - Vec3::Z * 2.0, 0.22),
                5,
                SHELL * 0.8,
            );
            solid.bar(
                (at - Vec3::Z * 1.7, 0.5),
                (at - Vec3::Z * 2.0, 0.5),
                6,
                SHELL * 0.8,
            );
        }
        _ => {}
    }
}
