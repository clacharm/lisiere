//! What the men of Indochina and Vietnam hold. Each weapon is built along `x`, from its butt at the
//! shoulder to its muzzle, its sights upwards.

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Headgear, Model};

use super::forms::{aim, brick, drum, rod, slab};
use super::{Army, BAMBOO, BLUED, BRASS, BRIGHT, CANVAS, RUBBER, Task};
use crate::figures::men::{Held, WOOD};
use crate::figures::statues::Soldier;
use crate::solid::Solid;

/// Bare steel, worn.
const GREY: Vec3 = Vec3::new(0.4, 0.41, 0.42);
/// Paler wood, for the stocks made in the East.
const BIRCH: Vec3 = Vec3::new(0.5, 0.32, 0.16);

/// What a man fires from the shoulder or from the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arm {
    M16,
    Carbine,
    M79,
    M60,
    Mas36,
    Mat49,
    Fm2429,
    Aa52,
    Sks,
    Ak,
    Rpd,
    Dp,
    /// A rifle with a scope: where its wood ends, and its muzzle.
    Scoped(u8, u8),
}

pub fn weapon(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    let task = Task::of(soldier.pose);
    let Some((from, to)) = line(soldier.held) else {
        return empty_hands(solid, soldier, army, task);
    };
    let along = (to - from).normalize_or(Vec3::X);
    match task {
        Task::Running | Task::Firing | Task::Kneeling => {
            let (arm, blade) = shouldered(soldier, army, task);
            // A short weapon is carried further forward, its grip in the front hand.
            let ahead = if arm == Arm::Mat49 && task == Task::Running {
                1.2
            } else {
                0.0
            };
            solid.within(aim(from + along * ahead, to), |solid| arm.build(solid, blade));
        }
        Task::Lying => {
            let arm = if soldier.look.figures == Figures::Sniper {
                match army {
                    Army::FrenchUnion => Arm::Scoped(86, 102),
                    Army::Usa | Army::SouthVietnam => Arm::Scoped(64, 110),
                    _ => Arm::Scoped(102, 120),
                }
            } else {
                match army {
                    Army::FrenchUnion => Arm::Aa52,
                    Army::Usa | Army::SouthVietnam => Arm::M60,
                    Army::VietCong => Arm::Dp,
                    _ => Arm::Rpd,
                }
            };
            solid.within(aim(from, to), |solid| arm.build(solid, false));
            if let Some(legs) = arm.bipod() {
                bipod(solid, from + along * legs);
            }
        }
        Task::Watching | Task::Leading => solid.within(aim(from, to), field_glasses),
        Task::Sweeping if army.peoples() => {
            solid.within(aim(from - along * 1.3, to), |solid| pole_charge(solid, 12.4));
        }
        Task::Sweeping => solid.within(aim(from - along * 1.3, to), |solid| {
            detector(solid, 12.4, soldier.palette.hull * 0.8);
        }),
        Task::Shouldering => {
            // On the right shoulder, not through the neck.
            let (from, to) = (from - Vec3::Y * 1.05, to - Vec3::Y * 1.05);
            let paint = soldier.palette.hull * 0.8;
            solid.within(aim(from, to), |solid| match (soldier.look.model, army) {
                (Some(Model::Rpg), Army::VietCong) => rpg(solid, false, paint),
                (Some(Model::Rpg), _) => rpg(solid, true, paint),
                (_, Army::FrenchUnion) => bazooka(solid, true, paint),
                _ => bazooka(solid, false, paint),
            });
        }
        _ => return false,
    }
    true
}

/// The line of what a man holds: its butt, and a point further along.
fn line(held: &Held) -> Option<(Vec3, Vec3)> {
    let (_, first) = held.first()?;
    let (_, last) = held.get(1).or(held.first())?;
    Some((Vec3::new(first.0, 0.0, first.1), Vec3::new(last.3, 0.0, last.4)))
}

/// The weapon of a rifleman, and whether its bayonet is out.
fn shouldered(soldier: &Soldier, army: Army, task: Task) -> (Arm, bool) {
    if soldier.look.model == Some(Model::Grenadiers) {
        return (Arm::M79, false);
    }
    let (running, headgear) = (task == Task::Running, soldier.palette.headgear);
    match army {
        Army::FrenchUnion => match task {
            Task::Firing => (Arm::Mat49, false),
            Task::Kneeling => (Arm::Fm2429, false),
            _ if soldier.look.beret.is_some_and(|beret| beret.x > beret.y) => (Arm::Mat49, false),
            _ => (Arm::Mas36, true),
        },
        Army::VietMinh if headgear == Headgear::Conical => (Arm::Mas36, false),
        Army::VietMinh => (Arm::Sks, running),
        Army::Usa => (Arm::M16, false),
        Army::SouthVietnam if task == Task::Firing => (Arm::Carbine, false),
        Army::SouthVietnam => (Arm::M16, false),
        Army::NorthVietnam if headgear == Headgear::Cap => (Arm::Ak, false),
        Army::NorthVietnam if task == Task::Kneeling => (Arm::Sks, true),
        Army::NorthVietnam => (Arm::Ak, running),
        Army::VietCong if headgear == Headgear::Cap => (Arm::Ak, false),
        Army::VietCong => (Arm::Sks, false),
    }
}

/// The rifle that the crew of a weapon carries on the back.
const fn slung(army: Army) -> Arm {
    match army {
        Army::FrenchUnion => Arm::Mas36,
        Army::Usa => Arm::M16,
        Army::SouthVietnam => Arm::Carbine,
        Army::NorthVietnam => Arm::Ak,
        Army::VietMinh | Army::VietCong => Arm::Sks,
    }
}

/// Men who serve a weapon: a rifle across the back, and a shell or a rocket ready.
fn empty_hands(solid: &mut Solid, soldier: &Soldier, army: Army, task: Task) -> bool {
    if !matches!(task, Task::Tending | Task::Loading) {
        return false;
    }
    let body = &soldier.body;
    let butt = body.hip - body.front * 1.85 - Vec3::Y * 1.3 - body.up;
    let muzzle = butt + body.up * 5.0 + Vec3::Y * 2.6;
    solid.within(aim(butt, muzzle), |solid| slung(army).build(solid, false));
    let paint = soldier.palette.hull * 0.8;
    match soldier.look.figures {
        Figures::Rocket => {
            // The next rocket, upright between the hands.
            let low = (body.hands[0] + body.hands[1]) / 2.0 - Vec3::Z * 2.4;
            solid.within(aim(low, low + Vec3::new(0.3, 0.0, 4.0)), |solid| {
                if soldier.look.model == Some(Model::Rpg) {
                    grenade(solid, 0.0, army != Army::VietCong, paint);
                } else {
                    drum(solid, (Vec3::ZERO, 0.42), (Vec3::X * 3.6, 0.42), 6, paint);
                    drum(
                        solid,
                        (Vec3::X * 3.6, 0.42),
                        (Vec3::X * 4.8, 0.12),
                        6,
                        paint * 0.8,
                    );
                    drum(solid, (Vec3::X * -0.9, 0.5), (Vec3::ZERO, 0.3), 6, GREY);
                }
            });
        }
        Figures::Mortar if soldier.rank == 0 => {
            // A bomb over the muzzle, its fins up.
            let (hand, size) = (body.hands[0], if army == Army::VietCong { 0.8 } else { 1.0 });
            solid.ball(
                hand - Vec3::Z * 0.7 * size,
                Vec3::new(0.5, 0.5, 1.1) * size,
                0.0,
                6,
                paint,
            );
            solid.bar((hand, 0.18), (hand + Vec3::Z * 1.3 * size, 0.18), 5, GREY);
            solid.block(
                hand + Vec3::Z * 1.2 * size,
                Vec3::new(0.45, 0.08, 0.3) * size,
                GREY,
            );
            solid.block(
                hand + Vec3::Z * 1.2 * size,
                Vec3::new(0.08, 0.45, 0.3) * size,
                GREY,
            );
        }
        _ => {}
    }
    true
}

impl Arm {
    /// Where its bipod stands, from the butt.
    const fn bipod(self) -> Option<f32> {
        match self {
            Self::Aa52 => Some(7.6),
            Self::M60 => Some(9.8),
            Self::Rpd | Self::Dp => Some(9.6),
            _ => None,
        }
    }

    fn build(self, solid: &mut Solid, blade: bool) {
        match self {
            Self::M16 => m16(solid),
            Self::Carbine => carbine(solid),
            Self::M79 => m79(solid),
            Self::M60 => m60(solid),
            Self::Mas36 => mas36(solid, blade),
            Self::Mat49 => mat49(solid),
            Self::Fm2429 => fm2429(solid),
            Self::Aa52 => aa52(solid),
            Self::Sks => sks(solid, blade),
            Self::Ak => ak(solid, blade),
            Self::Rpd => rpd(solid),
            Self::Dp => dp(solid),
            Self::Scoped(wood, muzzle) => scoped(solid, f32::from(wood) / 10.0, f32::from(muzzle) / 10.0),
        }
    }
}

/// A butt: how long, how far its heel drops, and what it is made of.
fn butt(solid: &mut Solid, long: f32, drop: f32, color: Vec3) {
    let corners = [(0.0, -drop), (long, -0.42), (long, 0.34), (0.0, 0.12)];
    slab(solid, &corners, (0.0, 0.27), color);
}

/// The wood under a barrel.
fn fore_end(solid: &mut Solid, (from, to): (f32, f32), color: Vec3) {
    let corners = [(from, -0.42), (to, -0.3), (to, 0.3), (from, 0.34)];
    slab(solid, &corners, (0.0, 0.27), color);
}

/// The steel between a butt and a barrel.
fn receiver(solid: &mut Solid, (from, to): (f32, f32), (low, high): (f32, f32), color: Vec3) {
    brick(solid, Vec3::new(from, -0.3, low), Vec3::new(to, 0.3, high), color);
}

fn pistol_grip(solid: &mut Solid, x: f32, color: Vec3) {
    let corners = [(x - 0.3, -1.2), (x + 0.25, -1.3), (x + 0.6, -0.3), (x, -0.3)];
    slab(solid, &corners, (0.0, 0.2), color);
}

/// A magazine under the weapon: how long, and how far its foot goes forward.
fn magazine(solid: &mut Solid, x: f32, (long, lean): (f32, f32), color: Vec3) {
    let corners = [
        (x, -0.3),
        (x + 0.7, -0.3),
        (x + 0.7 + lean, -0.3 - long),
        (x + lean, -0.3 - long),
    ];
    slab(solid, &corners, (0.0, 0.17), color);
}

fn barrel(solid: &mut Solid, (from, to): (f32, f32), thick: f32) {
    rod(solid, (from, to), (0.0, 0.1), thick, BLUED);
}

fn front_sight(solid: &mut Solid, x: f32) {
    brick(
        solid,
        Vec3::new(x - 0.1, -0.08, 0.2),
        Vec3::new(x + 0.1, 0.08, 0.85),
        BLUED,
    );
}

/// A bayonet ahead of the muzzle.
fn bayonet(solid: &mut Solid, from: f32, long: f32) {
    rod(solid, (from, from + long), (0.0, -0.12), 0.14, BRIGHT);
}

/// Two legs under a weapon lying, down to the ground.
fn bipod(solid: &mut Solid, top: Vec3) {
    for side in [-1.0, 1.0] {
        let foot = Vec3::new(top.x + 0.5, side * 1.5, 0.15);
        solid.bar((top, 0.16), (foot, 0.16), 5, BLUED);
    }
}

/// The black rifle: a straight stock, a handle over it, a triangular handguard.
fn m16(solid: &mut Solid) {
    slab(
        solid,
        &[(0.0, -0.8), (2.5, -0.4), (2.5, 0.4), (0.0, 0.4)],
        (0.0, 0.27),
        RUBBER,
    );
    receiver(solid, (2.5, 4.7), (-0.4, 0.42), BLUED);
    slab(
        solid,
        &[(2.9, 0.42), (4.6, 0.42), (4.35, 0.98), (3.2, 0.98)],
        (0.0, 0.13),
        BLUED,
    );
    pistol_grip(solid, 2.9, RUBBER);
    magazine(solid, 3.9, (0.95, -0.05), GREY);
    rod(solid, (4.9, 7.3), (0.0, 0.05), 0.5, RUBBER);
    barrel(solid, (7.4, 9.9), 0.2);
    front_sight(solid, 8.0);
    rod(solid, (9.7, 10.1), (0.0, 0.1), 0.27, BLUED);
}

/// The light carbine of the Americans, given to their allies.
fn carbine(solid: &mut Solid) {
    butt(solid, 3.0, 0.85, WOOD);
    fore_end(solid, (3.0, 6.2), WOOD);
    receiver(solid, (3.0, 4.6), (0.3, 0.5), BLUED);
    magazine(solid, 3.9, (1.3, 0.1), BLUED);
    barrel(solid, (6.2, 9.0), 0.18);
    front_sight(solid, 8.7);
}

/// A grenade launcher that breaks open: a short fat barrel on a wooden butt.
fn m79(solid: &mut Solid) {
    butt(solid, 3.0, 1.0, WOOD);
    receiver(solid, (2.8, 3.8), (-0.45, 0.5), BLUED);
    fore_end(solid, (3.8, 5.6), WOOD);
    drum(
        solid,
        (Vec3::new(3.6, 0.0, 0.25), 0.56),
        (Vec3::new(7.2, 0.0, 0.25), 0.56),
        8,
        BLUED * 1.2,
    );
    brick(solid, Vec3::new(4.6, -0.2, 0.8), Vec3::new(5.2, 0.2, 1.3), BLUED);
    front_sight(solid, 7.0);
}

/// The machine gun of the Americans, its belt hanging on the left.
fn m60(solid: &mut Solid) {
    slab(
        solid,
        &[(0.0, -0.8), (2.4, -0.5), (2.4, 0.45), (0.0, 0.45)],
        (0.0, 0.3),
        RUBBER,
    );
    receiver(solid, (2.4, 6.0), (-0.45, 0.5), BLUED);
    brick(
        solid,
        Vec3::new(3.6, -0.36, 0.5),
        Vec3::new(5.6, 0.36, 0.75),
        BLUED * 1.2,
    );
    pistol_grip(solid, 3.6, RUBBER);
    rod(solid, (6.1, 7.9), (0.0, -0.1), 0.5, RUBBER);
    barrel(solid, (7.9, 10.6), 0.24);
    rod(solid, (6.0, 9.2), (0.0, -0.4), 0.18, BLUED);
    rod(solid, (10.6, 11.1), (0.0, 0.1), 0.3, BLUED);
    front_sight(solid, 10.3);
    belt(solid, 4.6);
}

/// A belt of cartridges that falls from the left of a machine gun.
fn belt(solid: &mut Solid, x: f32) {
    brick(
        solid,
        Vec3::new(x - 0.3, 0.3, -0.1),
        Vec3::new(x + 0.3, 1.0, 0.25),
        BRASS,
    );
    brick(
        solid,
        Vec3::new(x - 0.3, 0.8, -1.9),
        Vec3::new(x + 0.3, 1.05, 0.2),
        BRASS,
    );
}

/// The short French rifle, its needle bayonet out or not.
fn mas36(solid: &mut Solid, blade: bool) {
    butt(solid, 2.9, 0.95, WOOD);
    receiver(solid, (2.9, 4.4), (-0.45, 0.42), BLUED);
    solid.bar(
        (Vec3::new(3.5, -0.3, 0.2), 0.12),
        (Vec3::new(3.9, -0.75, -0.1), 0.2),
        5,
        BRIGHT,
    );
    fore_end(solid, (4.4, 8.7), WOOD);
    brick(
        solid,
        Vec3::new(6.3, -0.3, -0.36),
        Vec3::new(6.6, 0.3, 0.36),
        BLUED,
    );
    barrel(solid, (8.7, 10.0), 0.2);
    front_sight(solid, 9.5);
    if blade {
        bayonet(solid, 10.0, 2.6);
    }
}

/// The French submachine gun: a steel tube, a wire stock, a magazine that serves as a grip.
fn mat49(solid: &mut Solid) {
    for side in [-0.25, 0.25] {
        rod(solid, (0.2, 2.6), (side, 0.0), 0.09, BLUED);
    }
    brick(
        solid,
        Vec3::new(0.0, -0.3, -0.8),
        Vec3::new(0.25, 0.3, 0.25),
        BLUED,
    );
    brick(
        solid,
        Vec3::new(2.4, -0.3, -0.45),
        Vec3::new(5.4, 0.3, 0.45),
        BLUED * 1.15,
    );
    pistol_grip(solid, 2.7, RUBBER * 1.3);
    brick(
        solid,
        Vec3::new(5.3, -0.22, -2.1),
        Vec3::new(5.9, 0.22, -0.4),
        BLUED,
    );
    rod(solid, (5.4, 7.1), (0.0, 0.05), 0.24, BLUED);
    brick(
        solid,
        Vec3::new(5.0, -0.06, 0.45),
        Vec3::new(5.2, 0.06, 0.7),
        BLUED,
    );
}

/// The French light machine gun: its magazine stands on top.
fn fm2429(solid: &mut Solid) {
    butt(solid, 2.8, 1.0, WOOD);
    receiver(solid, (2.8, 6.0), (-0.5, 0.45), BLUED);
    pistol_grip(solid, 3.2, WOOD);
    brick(
        solid,
        Vec3::new(4.5, -0.2, 0.45),
        Vec3::new(5.2, 0.2, 2.1),
        BLUED * 1.2,
    );
    fore_end(solid, (5.2, 6.6), WOOD);
    barrel(solid, (6.0, 10.2), 0.26);
    drum(
        solid,
        (Vec3::new(10.2, 0.0, 0.1), 0.2),
        (Vec3::new(10.9, 0.0, 0.1), 0.36),
        6,
        BLUED,
    );
    // Its bipod, folded back under the barrel.
    for side in [-0.25, 0.25] {
        rod(solid, (6.6, 9.4), (side, -0.35), 0.12, BLUED);
    }
}

/// The French machine gun that came after: a round body, a thin stock, a belt.
fn aa52(solid: &mut Solid) {
    for side in [-0.2, 0.2] {
        rod(solid, (0.3, 2.8), (side, 0.0), 0.1, BLUED);
    }
    brick(
        solid,
        Vec3::new(0.0, -0.3, -0.9),
        Vec3::new(0.35, 0.3, 0.4),
        BLUED,
    );
    drum(
        solid,
        (Vec3::new(2.6, 0.0, 0.05), 0.46),
        (Vec3::new(6.6, 0.0, 0.05), 0.42),
        8,
        BLUED * 1.2,
    );
    pistol_grip(solid, 3.5, RUBBER * 1.3);
    barrel(solid, (6.6, 10.9), 0.24);
    rod(solid, (10.9, 11.5), (0.0, 0.1), 0.3, BLUED);
    brick(
        solid,
        Vec3::new(5.0, -0.08, 0.45),
        Vec3::new(6.2, 0.08, 0.85),
        BLUED,
    );
    belt(solid, 4.6);
}

/// A carbine with a full wooden stock and a bayonet that folds under the barrel.
fn sks(solid: &mut Solid, blade: bool) {
    butt(solid, 3.0, 0.95, BIRCH);
    fore_end(solid, (3.0, 7.2), BIRCH);
    receiver(solid, (2.9, 4.8), (0.3, 0.55), BLUED);
    magazine(solid, 3.9, (0.55, 0.0), BLUED);
    rod(solid, (5.0, 7.0), (0.0, 0.5), 0.24, BIRCH);
    barrel(solid, (7.2, 10.0), 0.2);
    front_sight(solid, 9.5);
    if blade {
        bayonet(solid, 9.8, 2.2);
    } else {
        rod(solid, (7.4, 9.4), (0.0, -0.25), 0.09, BRIGHT);
    }
}

/// The assault rifle of the East: a curved magazine, a gas tube over the barrel.
fn ak(solid: &mut Solid, blade: bool) {
    butt(solid, 2.5, 0.9, BIRCH);
    receiver(solid, (2.5, 5.0), (-0.4, 0.42), BLUED);
    pistol_grip(solid, 2.8, BIRCH);
    magazine(solid, 4.2, (0.95, 0.45), BLUED * 1.25);
    slab(
        solid,
        &[(4.65, -1.25), (5.35, -1.25), (5.95, -2.05), (5.35, -2.3)],
        (0.0, 0.17),
        BLUED * 1.25,
    );
    rod(solid, (5.1, 6.8), (0.0, -0.05), 0.42, BIRCH);
    rod(solid, (5.0, 7.4), (0.0, 0.5), 0.17, BLUED);
    barrel(solid, (6.8, 9.1), 0.2);
    front_sight(solid, 8.7);
    if blade {
        bayonet(solid, 9.0, 2.0);
    }
}

/// The light machine gun of the East: a drum under it.
fn rpd(solid: &mut Solid) {
    butt(solid, 2.6, 1.1, BIRCH);
    receiver(solid, (2.6, 5.6), (-0.45, 0.45), BLUED);
    pistol_grip(solid, 3.4, BIRCH);
    solid.wheel(Vec3::new(4.8, 0.0, -1.3), 1.05, 0.45, BLUED * 1.25);
    rod(solid, (5.7, 7.0), (0.0, -0.05), 0.44, BIRCH);
    barrel(solid, (7.0, 10.4), 0.22);
    rod(solid, (5.6, 8.6), (0.0, -0.35), 0.16, BLUED);
    front_sight(solid, 10.0);
}

/// An older one: a flat pan on top.
fn dp(solid: &mut Solid) {
    butt(solid, 2.8, 1.1, BIRCH);
    receiver(solid, (2.8, 5.4), (-0.45, 0.4), BLUED);
    solid.ball(
        Vec3::new(4.3, 0.0, 0.65),
        Vec3::new(1.35, 1.35, 0.3),
        0.0,
        10,
        BLUED * 1.25,
    );
    rod(solid, (5.4, 9.4), (0.0, 0.05), 0.36, BLUED * 1.1);
    barrel(solid, (9.4, 10.2), 0.2);
    drum(
        solid,
        (Vec3::new(10.2, 0.0, 0.1), 0.2),
        (Vec3::new(10.9, 0.0, 0.1), 0.4),
        6,
        BLUED,
    );
}

/// A rifle with a bolt and a scope.
fn scoped(solid: &mut Solid, wood: f32, muzzle: f32) {
    butt(solid, 3.0, 1.0, WOOD);
    fore_end(solid, (3.0, wood), WOOD);
    receiver(solid, (3.0, 4.6), (0.3, 0.5), BLUED);
    solid.bar(
        (Vec3::new(3.6, -0.3, 0.3), 0.12),
        (Vec3::new(3.9, -0.8, 0.0), 0.2),
        5,
        BRIGHT,
    );
    barrel(solid, (wood, muzzle), 0.22);
    rod(solid, (3.4, 6.2), (0.0, 1.0), 0.3, BLUED);
    for x in [3.9, 5.6] {
        brick(
            solid,
            Vec3::new(x - 0.15, -0.12, 0.4),
            Vec3::new(x + 0.15, 0.12, 0.8),
            BLUED,
        );
    }
}

/// Binoculars: two barrels side by side.
fn field_glasses(solid: &mut Solid) {
    for side in [-0.45, 0.45] {
        rod(solid, (-0.2, 0.7), (side, 0.0), 0.34, BLUED);
        rod(solid, (0.7, 1.6), (side, 0.0), 0.46, BLUED * 1.2);
    }
    brick(
        solid,
        Vec3::new(0.2, -0.3, -0.15),
        Vec3::new(0.8, 0.3, 0.15),
        BLUED,
    );
}

/// A mine detector: a pole, a box, and a flat plate over the ground.
fn detector(solid: &mut Solid, long: f32, paint: Vec3) {
    rod(solid, (0.0, long), (0.0, 0.0), 0.2, paint);
    brick(
        solid,
        Vec3::new(3.6, -0.5, -0.4),
        Vec3::new(5.4, 0.5, 0.5),
        paint * 0.8,
    );
    // The plate lies flat: the pole of the drawing goes down by this angle.
    let lie = Transform::from_xyz(long, 0.0, 0.0).with_rotation(Quat::from_rotation_y(-0.94));
    solid.within(lie, |solid| {
        solid.ball(
            Vec3::new(0.6, 0.0, -0.4),
            Vec3::new(2.0, 1.7, 0.22),
            0.0,
            10,
            paint * 1.1,
        );
    });
}

/// A charge at the end of a bamboo pole, to push under barbed wire.
fn pole_charge(solid: &mut Solid, long: f32) {
    rod(solid, (0.0, long - 1.6), (0.0, 0.0), 0.26, BAMBOO);
    for knot in [2.5, 5.2, 7.9] {
        rod(solid, (knot, knot + 0.1), (0.0, 0.0), 0.33, BAMBOO * 0.8);
    }
    let (from, to) = (Vec3::X * (long - 2.6), Vec3::X * (long - 0.2));
    drum(solid, (from, 0.75), (to, 0.75), 7, CANVAS * 0.85);
    for tie in [0.5, 1.7] {
        let at = from + Vec3::X * tie;
        drum(solid, (at, 0.8), (at + Vec3::X * 0.2, 0.8), 7, RUBBER * 1.5);
    }
}

/// A rocket launcher of the Americans: with the bell and the two halves of the later one, or
/// the plain tube that was copied in the jungle.
fn bazooka(solid: &mut Solid, later: bool, paint: Vec3) {
    let thick = if later { 0.62 } else { 0.5 };
    drum(solid, (Vec3::ZERO, thick), (Vec3::X * 14.4, thick), 8, paint);
    drum(
        solid,
        (Vec3::X * -0.5, thick + 0.35),
        (Vec3::X * 0.3, thick),
        8,
        paint * 0.8,
    );
    if later {
        drum(
            solid,
            (Vec3::X * 13.7, thick),
            (Vec3::X * 14.7, 1.05),
            8,
            paint * 0.9,
        );
        drum(
            solid,
            (Vec3::X * 6.9, 0.76),
            (Vec3::X * 7.4, 0.76),
            8,
            paint * 0.7,
        );
    } else {
        drum(
            solid,
            (Vec3::X * 14.2, thick + 0.12),
            (Vec3::X * 14.5, thick + 0.12),
            8,
            paint * 0.8,
        );
    }
    // A rest on the shoulder, a grip for each hand, a sight on the left.
    slab(
        solid,
        &[(4.6, -0.5), (6.2, -0.5), (5.8, -1.7), (4.8, -1.7)],
        (0.0, 0.3),
        BLUED,
    );
    for x in [8.7, 10.7] {
        slab(
            solid,
            &[(x, -0.5), (x + 0.6, -0.5), (x + 0.4, -1.5), (x - 0.1, -1.5)],
            (0.5, 0.22),
            WOOD,
        );
    }
    brick(
        solid,
        Vec3::new(9.2, thick, 0.1),
        Vec3::new(9.8, thick + 0.3, 1.1),
        BLUED,
    );
}

/// The launcher of the East. The later one has a cone at the back and a fatter grenade.
fn rpg(solid: &mut Solid, later: bool, paint: Vec3) {
    let thick = if later { 0.45 } else { 0.4 };
    drum(
        solid,
        (Vec3::ZERO, thick),
        (Vec3::X * 10.2, thick),
        8,
        BLUED * 1.2,
    );
    if later {
        drum(solid, (Vec3::X * -2.0, 1.0), (Vec3::ZERO, thick), 8, BLUED * 1.2);
        brick(
            solid,
            Vec3::new(6.4, thick, 0.2),
            Vec3::new(7.6, thick + 0.4, 1.0),
            BLUED,
        );
    }
    drum(
        solid,
        (Vec3::X * 3.6, thick + 0.2),
        (Vec3::X * 6.4, thick + 0.2),
        8,
        WOOD,
    );
    let grips: &[f32] = if later { &[6.9, 8.9] } else { &[8.9] };
    for &x in grips {
        slab(
            solid,
            &[(x, -0.4), (x + 0.6, -0.4), (x + 0.4, -1.5), (x - 0.1, -1.5)],
            (0.5, 0.2),
            WOOD,
        );
    }
    grenade(solid, 10.2, later, paint);
}

/// The grenade of such a launcher, from the mouth of the tube.
fn grenade(solid: &mut Solid, x: f32, later: bool, paint: Vec3) {
    let fat = if later { 1.1 } else { 0.85 };
    let at = |along: f32| Vec3::X * (x + along);
    drum(solid, (at(-2.0), 0.3), (at(0.0), 0.3), 6, paint * 0.8);
    drum(solid, (at(0.0), 0.42), (at(1.6), fat), 8, paint);
    drum(solid, (at(1.6), fat), (at(3.6), 0.3), 8, paint);
    drum(solid, (at(3.6), 0.3), (at(4.1), 0.16), 6, GREY);
}
