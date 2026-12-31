//! What the men of the east hold in their hands.

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Headgear};

use super::forge::{drum, rod, towards};
use super::{Army, WOOD};
use crate::figures::men;
use crate::figures::statues::Soldier;
use crate::solid::Solid;

const WALNUT: Vec3 = Vec3::new(0.34, 0.22, 0.13);
const STEEL: Vec3 = Vec3::new(0.2, 0.21, 0.22);
const BRIGHT: Vec3 = Vec3::new(0.58, 0.6, 0.6);
const BAKELITE: Vec3 = Vec3::new(0.58, 0.27, 0.11);
const OLIVE: Vec3 = Vec3::new(0.33, 0.36, 0.23);
const RUBBER: Vec3 = Vec3::new(0.14, 0.14, 0.15);
const SAND: Vec3 = Vec3::new(0.6, 0.54, 0.38);

/// What a man does with his hands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    Rifle,
    /// A submachine gun.
    Burp,
    /// A light machine gun on its bipod.
    Light,
    Scoped,
    /// A rifle against tanks.
    Heavy,
    Glasses,
    Lead,
    /// A rocket launcher on the shoulder.
    Tube,
    /// A missile against aircraft.
    Missile,
    Sweep,
    /// He brings the rockets.
    Loader,
    /// He drops the bombs in the mortar.
    Bomber,
    Crew,
}

impl Arm {
    pub fn of(soldier: &Soldier) -> Self {
        let (held, look) = (soldier.held, soldier.look);
        if held.is_empty() {
            return match look.figures {
                Figures::Rocket => Self::Loader,
                Figures::Mortar => Self::Bomber,
                _ => Self::Crew,
            };
        }
        let is = |other: &men::Held| held == other;
        if is(men::BINOCULARS) {
            Self::Glasses
        } else if is(men::FIELD_GLASSES) {
            Self::Lead
        } else if is(men::SCOPED_RIFLE) {
            Self::Scoped
        } else if is(men::HEAVY_RIFLE) {
            Self::Heavy
        } else if is(men::LIGHT_MACHINE_GUN) {
            Self::Light
        } else if is(men::DETECTOR) {
            Self::Sweep
        } else if is(men::RPG) {
            Self::Tube
        } else if is(men::STINGER) {
            Self::Missile
        } else if Self::burp(soldier) {
            Self::Burp
        } else {
            Self::Rifle
        }
    }

    /// In an assault team of the Red Army, one man in three keeps his rifle; the men of the navy have
    /// submachine guns.
    fn burp(soldier: &Soldier) -> bool {
        match soldier.look.figures {
            Figures::Squad => soldier.rank % 3 != 1,
            Figures::Scouts => soldier.palette.headgear == Headgear::Cap,
            _ => false,
        }
    }
}

/// A piece of a weapon, seen from the side: what it is made of, then both ends as `[x, z, thickness]`.
/// The butt is at the start of `x`, the muzzle at its end.
type Rod = (Vec3, [f32; 3], [f32; 3]);

const MOSIN: &[Rod] = &[
    (WOOD, [0.0, -0.45, 0.6], [2.7, -0.05, 0.45]),
    (WOOD, [2.7, -0.05, 0.45], [8.6, 0.0, 0.38]),
    (STEEL, [3.0, 0.3, 0.3], [11.2, 0.3, 0.26]),
    (STEEL, [3.3, 0.45, 0.34], [4.3, 0.45, 0.3]),
];
const BAYONET: &[Rod] = &[(BRIGHT, [11.0, 0.05, 0.17], [13.8, 0.05, 0.09])];
const SCOPE: &[Rod] = &[
    (RUBBER, [3.2, 1.15, 0.36], [5.6, 1.15, 0.36]),
    (STEEL, [3.8, 0.6, 0.2], [3.8, 0.9, 0.2]),
    (STEEL, [5.0, 0.6, 0.2], [5.0, 0.9, 0.2]),
];
const PPSH: &[Rod] = &[
    (WOOD, [0.0, -0.5, 0.62], [2.9, 0.0, 0.48]),
    (WOOD, [2.9, -0.1, 0.48], [4.4, -0.1, 0.42]),
    (STEEL, [2.9, 0.2, 0.5], [5.6, 0.2, 0.5]),
    (STEEL, [5.6, 0.2, 0.47], [8.2, 0.2, 0.44]),
    (STEEL, [8.2, 0.25, 0.32], [8.7, 0.35, 0.3]),
];
const AK: &[Rod] = &[
    (STEEL, [2.6, 0.05, 0.5], [5.0, 0.05, 0.5]),
    (STEEL, [5.2, 0.48, 0.22], [7.4, 0.48, 0.2]),
    (STEEL, [7.0, 0.05, 0.27], [9.0, 0.05, 0.25]),
    (STEEL, [8.4, 0.1, 0.2], [8.4, 0.7, 0.15]),
];
/// The wood of the old one, then of the new one with its orange magazine.
const AKM_WOOD: &[Rod] = &[
    (WALNUT, [0.0, -0.4, 0.55], [2.5, 0.0, 0.4]),
    (WALNUT, [3.0, -0.35, 0.32], [2.6, -1.2, 0.3]),
    (WALNUT, [5.2, 0.0, 0.46], [7.0, 0.0, 0.4]),
    (STEEL, [4.5, -0.4, 0.36], [4.9, -1.3, 0.36]),
    (STEEL, [4.9, -1.3, 0.36], [5.7, -2.0, 0.32]),
];
const AK74_WOOD: &[Rod] = &[
    (WOOD, [0.0, -0.4, 0.55], [2.5, 0.0, 0.4]),
    (BAKELITE, [3.0, -0.35, 0.32], [2.6, -1.2, 0.3]),
    (WOOD, [5.2, 0.0, 0.46], [7.0, 0.0, 0.4]),
    (BAKELITE, [4.5, -0.4, 0.36], [4.8, -1.3, 0.36]),
    (BAKELITE, [4.8, -1.3, 0.36], [5.4, -2.0, 0.32]),
    (STEEL, [9.0, 0.05, 0.36], [9.6, 0.05, 0.36]),
];
/// A folding stock and a silencer.
const SILENT_PARTS: &[Rod] = &[
    (STEEL, [0.0, -0.5, 0.2], [2.6, 0.2, 0.2]),
    (STEEL, [0.0, -0.9, 0.24], [0.0, 0.0, 0.24]),
    (BAKELITE, [3.0, -0.35, 0.32], [2.6, -1.2, 0.3]),
    (WOOD, [5.2, 0.0, 0.46], [7.0, 0.0, 0.4]),
    (STEEL, [4.5, -0.4, 0.36], [4.9, -1.3, 0.36]),
    (STEEL, [4.9, -1.3, 0.36], [5.7, -2.0, 0.32]),
    (RUBBER, [8.8, 0.05, 0.48], [11.0, 0.05, 0.48]),
];
const DP: &[Rod] = &[
    (WOOD, [0.0, -0.45, 0.62], [2.6, 0.0, 0.45]),
    (STEEL, [2.6, 0.1, 0.5], [5.8, 0.1, 0.5]),
    (STEEL, [5.8, 0.1, 0.44], [9.8, 0.1, 0.42]),
    (STEEL, [9.8, 0.1, 0.27], [11.0, 0.1, 0.27]),
    (STEEL, [11.0, 0.1, 0.27], [11.9, 0.1, 0.55]),
    (WOOD, [3.0, -0.3, 0.3], [2.7, -1.0, 0.28]),
];
const PKM: &[Rod] = &[
    (WOOD, [0.0, -0.8, 0.3], [2.6, -0.2, 0.3]),
    (WOOD, [0.0, 0.3, 0.3], [2.6, 0.25, 0.3]),
    (WOOD, [0.0, -0.85, 0.33], [0.0, 0.35, 0.33]),
    (STEEL, [2.6, 0.1, 0.55], [5.8, 0.1, 0.5]),
    (WOOD, [3.2, -0.4, 0.3], [2.9, -1.2, 0.28]),
    (STEEL, [5.8, 0.25, 0.3], [10.8, 0.25, 0.27]),
    (STEEL, [5.8, -0.25, 0.24], [8.8, -0.25, 0.22]),
    (STEEL, [10.8, 0.25, 0.38], [11.6, 0.25, 0.3]),
    (WOOD, [6.0, 0.85, 0.2], [7.2, 0.85, 0.2]),
];
const SVD: &[Rod] = &[
    (WOOD, [0.0, -0.85, 0.32], [2.6, -0.25, 0.3]),
    (WOOD, [0.0, 0.2, 0.3], [2.6, 0.15, 0.3]),
    (WOOD, [0.0, -0.9, 0.34], [0.0, 0.25, 0.34]),
    (STEEL, [2.6, 0.1, 0.46], [5.0, 0.1, 0.44]),
    (STEEL, [4.1, -0.3, 0.36], [4.3, -1.15, 0.34]),
    (WOOD, [5.0, 0.1, 0.45], [7.6, 0.1, 0.4]),
    (STEEL, [7.6, 0.1, 0.27], [12.0, 0.1, 0.25]),
    (STEEL, [12.0, 0.1, 0.33], [12.7, 0.1, 0.3]),
    (RUBBER, [2.6, 1.1, 0.34], [5.4, 1.1, 0.38]),
    (STEEL, [4.0, 0.5, 0.2], [4.0, 0.85, 0.2]),
];
const PTRD: &[Rod] = &[
    (WALNUT, [0.0, -0.3, 0.68], [1.6, 0.0, 0.5]),
    (STEEL, [1.6, 0.05, 0.5], [5.2, 0.05, 0.5]),
    (WOOD, [3.0, -0.4, 0.3], [2.7, -1.2, 0.28]),
    (STEEL, [5.2, 0.05, 0.36], [15.4, 0.05, 0.3]),
    (STEEL, [15.4, 0.05, 0.6], [16.3, 0.05, 0.6]),
    (WOOD, [7.4, 0.85, 0.24], [8.8, 0.85, 0.24]),
    (STEEL, [7.4, 0.3, 0.15], [7.4, 0.85, 0.15]),
    (STEEL, [8.8, 0.3, 0.15], [8.8, 0.85, 0.15]),
];
const ENFIELD: &[Rod] = &[
    (WALNUT, [0.0, -0.5, 0.62], [2.8, -0.05, 0.45]),
    (WALNUT, [2.8, -0.05, 0.47], [10.2, 0.05, 0.42]),
    (STEEL, [2.8, 0.32, 0.32], [4.8, 0.32, 0.3]),
    (STEEL, [10.2, 0.1, 0.3], [10.9, 0.1, 0.28]),
    (STEEL, [3.6, -0.3, 0.36], [3.7, -0.95, 0.36]),
];

/// The long guns of the four armies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Gun {
    Mosin,
    /// With its long bayonet.
    Pike,
    Sniper,
    Ppsh,
    Akm,
    Ak74,
    Silent,
    Dp,
    Pkm,
    Svd,
    Ptrd,
    Enfield,
}

impl Gun {
    fn of(soldier: &Soldier, army: Army, arm: Arm) -> Self {
        let panama = soldier.palette.headgear == Headgear::Bush;
        match (arm, army) {
            (Arm::Burp, Army::Red) => Self::Ppsh,
            (Arm::Light, Army::Red) => Self::Dp,
            (Arm::Scoped, Army::Red) => Self::Sniper,
            (Arm::Heavy, _) => Self::Ptrd,
            (_, Army::Red) if *soldier.pose == men::FIRING => Self::Pike,
            (_, Army::Red) => Self::Mosin,
            (Arm::Light, _) => Self::Pkm,
            // Old rifles of the British Empire were still prized in the mountains.
            (Arm::Scoped, Army::Mujahideen) => Self::Enfield,
            (Arm::Scoped, _) => Self::Svd,
            (_, Army::Afghanka) if panama => Self::Silent,
            (_, Army::Afghanka) => Self::Ak74,
            _ => Self::Akm,
        }
    }

    /// The gun a man carries on his back when his hands are busy.
    fn spare(soldier: &Soldier, army: Army) -> Self {
        match army {
            Army::Red if soldier.palette.headgear == Headgear::Cap => Self::Ppsh,
            Army::Red => Self::Mosin,
            Army::Afghanka if soldier.palette.headgear == Headgear::Bush => Self::Silent,
            Army::Afghanka => Self::Ak74,
            Army::Mujahideen if soldier.rank % 2 == 1 => Self::Enfield,
            _ => Self::Akm,
        }
    }

    fn parts(self) -> [&'static [Rod]; 2] {
        match self {
            Self::Mosin => [MOSIN, &[]],
            Self::Pike => [MOSIN, BAYONET],
            Self::Sniper => [MOSIN, SCOPE],
            Self::Ppsh => [PPSH, &[]],
            Self::Akm => [AK, AKM_WOOD],
            Self::Ak74 => [AK, AK74_WOOD],
            Self::Silent => [AK, SILENT_PARTS],
            Self::Dp => [DP, &[]],
            Self::Pkm => [PKM, &[]],
            Self::Svd => [SVD, &[]],
            Self::Ptrd => [PTRD, &[]],
            Self::Enfield => [ENFIELD, &[]],
        }
    }

    /// How far from the butt its bipod is.
    const fn bipod(self) -> Option<f32> {
        match self {
            Self::Dp => Some(9.6),
            Self::Pkm => Some(8.6),
            Self::Ptrd => Some(9.4),
            _ => None,
        }
    }

    /// Builds it along `x`, its butt at the middle.
    fn build(self, solid: &mut Solid) {
        for (color, from, to) in self.parts().into_iter().flatten() {
            let end = |[x, z, thick]: [f32; 3]| (Vec3::new(x, 0.0, z), thick);
            solid.bar(end(*from), end(*to), 6, *color);
        }
        match self {
            // The round magazine, under the gun.
            Self::Ppsh => {
                let (back, front) = (Vec3::new(4.5, 0.0, -1.0), Vec3::new(5.4, 0.0, -1.0));
                drum(solid, (back, 1.2), (front, 1.2), 10, STEEL);
            }
            // The flat one, over it.
            Self::Dp => {
                let (low, high) = (Vec3::new(4.5, 0.0, 0.6), Vec3::new(4.5, 0.0, 0.95));
                drum(solid, (low, 1.6), (high, 1.5), 12, STEEL);
                solid.ball(high, Vec3::new(0.5, 0.5, 0.25), 1.0, 6, STEEL * 1.3);
            }
            // The box of its belt.
            Self::Pkm => solid.block(Vec3::new(4.7, 0.0, -1.05), Vec3::new(0.85, 0.42, 0.62), OLIVE),
            // The bolt.
            Self::Mosin | Self::Pike | Self::Sniper | Self::Enfield => {
                solid.ball(Vec3::new(3.5, -0.6, 0.3), Vec3::splat(0.3), 0.0, 5, BRIGHT);
            }
            _ => {}
        }
    }
}

pub fn weapon(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    let body = &soldier.body;
    let hands = (body.hands[0] + body.hands[1]) / 2.0;
    match Arm::of(soldier) {
        Arm::Crew => {}
        Arm::Loader => rocket(
            solid,
            hands + Vec3::new(0.2, 0.0, -2.2),
            hands + Vec3::new(1.4, 0.0, 3.2),
        ),
        Arm::Bomber => bomb(solid, body.hands[0]),
        Arm::Glasses => {
            let eyes = body.head + Vec3::new(1.45, 0.0, 0.15);
            binoculars(solid, eyes, eyes + Vec3::new(1.9, 0.0, 0.1));
        }
        Arm::Lead => {
            let hand = body.hands[1] + Vec3::new(0.0, 0.3, 0.5);
            binoculars(solid, hand - Vec3::X * 0.5, hand + Vec3::new(1.2, 0.0, 0.5));
            if army == Army::Red {
                pistol(solid, body.elbows[0], body.hands[0]);
            }
        }
        Arm::Tube => launcher(solid, soldier),
        Arm::Missile => missile(solid, soldier),
        Arm::Sweep => sweeper(solid, soldier, army),
        arm => {
            let Some(place) = aim(soldier) else {
                return false;
            };
            let gun = Gun::of(soldier, army, arm);
            solid.within(place, |solid| gun.build(solid));
            if let Some(far) = gun.bipod() {
                bipod(solid, place.transform_point(Vec3::new(far, 0.0, -0.1)));
            }
        }
    }
    true
}

/// Where a long gun is: against the right shoulder, or across the body of a man who runs.
fn aim(soldier: &Soldier) -> Option<Transform> {
    let (stock, barrel) = (soldier.held.first()?.1, soldier.held.get(1)?.1);
    let (near, far) = if *soldier.pose == men::RUNNING {
        (-2.3, 1.6)
    } else {
        (-0.9, 0.45)
    };
    let butt = Vec3::new(stock.0, near, stock.1);
    Some(towards(butt, Vec3::new(barrel.3, far, barrel.4)))
}

/// The two legs of a gun fired lying, down to the ground.
fn bipod(solid: &mut Solid, top: Vec3) {
    for way in [-1.0, 1.0] {
        let foot = Vec3::new(top.x + 0.8, top.y + way * 1.5, 0.15);
        rod(solid, top, foot, 0.2, STEEL);
    }
}

/// A gun carried on the back, its muzzle up.
pub fn slung(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let body = &soldier.body;
    let back = -body.front * 2.15;
    let from = body.hip - body.up * 0.6 + back - Vec3::Y * 1.5;
    let to = body.chest + body.up * 2.0 + back + Vec3::Y * 1.3;
    let gun = Gun::spare(soldier, army);
    solid.within(towards(from, to), |solid| gun.build(solid));
}

fn binoculars(solid: &mut Solid, from: Vec3, to: Vec3) {
    for y in [-0.5, 0.5] {
        let side = Vec3::Y * y;
        solid.bar((from + side, 0.4), (to + side * 1.15, 0.55), 7, RUBBER);
    }
    let middle = from.lerp(to, 0.5);
    rod(solid, middle - Vec3::Y * 0.4, middle + Vec3::Y * 0.4, 0.25, STEEL);
}

/// A pistol at the end of an arm.
fn pistol(solid: &mut Solid, elbow: Vec3, hand: Vec3) {
    let along = (hand - elbow).normalize_or(Vec3::X);
    let top = hand + Vec3::Z * 0.55;
    solid.bar((top - along * 0.5, 0.3), (top + along * 1.9, 0.27), 6, STEEL);
    rod(solid, top, hand - Vec3::Z * 0.6, 0.3, RUBBER);
}

/// The rocket of a launcher: its thin tail, then its fat head.
fn rocket(solid: &mut Solid, tail: Vec3, tip: Vec3) {
    let (neck, belly) = (tail.lerp(tip, 0.45), tail.lerp(tip, 0.68));
    solid.bar((tail, 0.28), (neck, 0.3), 6, SAND);
    solid.bar((neck, 0.42), (belly, 1.0), 8, OLIVE);
    solid.bar((belly, 1.0), (tip, 0.22), 8, OLIVE);
}

/// The bomb of a mortar, tail up, in a raised hand.
fn bomb(solid: &mut Solid, hand: Vec3) {
    let (tail, belly, nose) = (
        hand + Vec3::new(-0.3, 0.0, 1.5),
        hand + Vec3::new(0.2, 0.0, -0.3),
        hand + Vec3::new(0.5, 0.0, -1.4),
    );
    solid.bar((tail, 0.3), (belly, 0.72), 7, OLIVE);
    solid.bar((belly, 0.72), (nose, 0.3), 7, OLIVE);
    solid.block(tail, Vec3::new(0.12, 0.6, 0.45), STEEL);
}

/// The launcher on the right shoulder of a kneeling man: its cone behind, its wooden sleeve, its
/// sight and its rocket.
fn launcher(solid: &mut Solid, soldier: &Soldier) {
    let body = &soldier.body;
    let rest = body.shoulders[0] + Vec3::new(0.0, 0.35, 1.4);
    let along = Vec3::new(0.998, 0.0, 0.058);
    let place = towards(rest - along * 5.7, rest + along * 6.0);
    let pieces: [Rod; 5] = [
        (OLIVE, [0.0, 0.0, 0.95], [1.8, 0.0, 0.45]),
        (OLIVE * 0.9, [1.8, 0.0, 0.45], [12.0, 0.0, 0.45]),
        (WOOD, [4.4, 0.0, 0.62], [7.4, 0.0, 0.62]),
        (RUBBER, [8.3, 0.95, 0.32], [9.6, 0.95, 0.36]),
        (STEEL, [9.0, 0.3, 0.2], [9.0, 0.8, 0.2]),
    ];
    solid.within(place, |solid| {
        for (color, from, to) in pieces {
            let end = |[x, z, thick]: [f32; 3]| (Vec3::new(x, 0.0, z), thick);
            solid.bar(end(from), end(to), 7, color);
        }
        rocket(solid, Vec3::X * 10.6, Vec3::X * 16.0);
    });
    grips(solid, body.hands, place, WALNUT);
}

/// The missile launcher that looks up, on the right shoulder of a standing man.
fn missile(solid: &mut Solid, soldier: &Soldier) {
    let body = &soldier.body;
    let rest = body.shoulders[0] + Vec3::new(0.0, 0.35, 1.7);
    let along = Vec3::new(0.874, 0.0, 0.487);
    let place = towards(rest - along * 4.6, rest + along * 9.0);
    let pieces: [Rod; 6] = [
        (OLIVE, [0.0, 0.0, 0.62], [13.6, 0.0, 0.62]),
        (RUBBER, [-0.3, 0.0, 0.8], [0.3, 0.0, 0.8]),
        (RUBBER, [13.3, 0.0, 0.8], [13.9, 0.0, 0.8]),
        (OLIVE * 0.8, [7.6, -0.95, 0.55], [10.6, -0.95, 0.55]),
        (STEEL, [10.4, -1.2, 0.42], [11.4, -1.9, 0.42]),
        (STEEL, [8.6, 0.6, 0.2], [9.2, 1.9, 0.2]),
    ];
    solid.within(place, |solid| {
        for (color, from, to) in pieces {
            let end = |[x, z, thick]: [f32; 3]| (Vec3::new(x, 0.0, z), thick);
            solid.bar(end(from), end(to), 7, color);
        }
        // The folding aerial, in front of the sight.
        solid.block(Vec3::new(10.4, 0.0, 1.9), Vec3::new(0.12, 0.9, 0.7), STEEL);
    });
    grips(solid, body.hands, place, OLIVE * 0.8);
}

/// The handles that go from a tube down to the hands.
fn grips(solid: &mut Solid, hands: [Vec3; 2], place: Transform, color: Vec3) {
    for hand in hands {
        // The point of the tube that is nearest to the hand.
        let along = place.rotation * Vec3::X;
        let top = place.translation + along * (hand - place.translation).dot(along);
        rod(solid, top, hand, 0.3, color);
    }
}

/// What a sapper holds forward: a mine detector, or a spade and the mine to bury.
fn sweeper(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let body = &soldier.body;
    let top = (body.hands[0] + body.hands[1]) / 2.0 + Vec3::new(-1.0, 0.0, 1.2);
    let foot = Vec3::new(top.x + 7.8, 0.0, 1.1);
    match army {
        // A square frame of wood.
        Army::Red => {
            rod(solid, top, foot, 0.28, WOOD);
            for (half, at) in [
                (Vec3::new(1.9, 0.16, 0.16), Vec3::Y * 1.3),
                (Vec3::new(1.9, 0.16, 0.16), Vec3::Y * -1.3),
                (Vec3::new(0.16, 1.3, 0.16), Vec3::X * 1.9),
                (Vec3::new(0.16, 1.3, 0.16), Vec3::X * -1.9),
            ] {
                solid.block(foot + Vec3::new(0.6, 0.0, -0.4) + at, half, WOOD);
            }
            solid.block(top.lerp(foot, 0.25), Vec3::new(0.5, 0.35, 0.5), OLIVE);
        }
        // A flat ring at the end of a rod.
        Army::Afghanka => {
            rod(solid, top, foot, 0.25, STEEL);
            let ring = foot + Vec3::new(0.8, 0.0, -0.5);
            drum(solid, (ring, 1.7), (ring + Vec3::Z * 0.35, 1.7), 12, OLIVE);
            solid.block(top.lerp(foot, 0.3), Vec3::new(0.6, 0.3, 0.4), STEEL);
        }
        Army::Mujahideen | Army::Insurgents => {
            rod(solid, top, foot, 0.3, WOOD);
            let blade = Transform::from_translation(foot).with_rotation(Quat::from_rotation_y(0.9));
            solid.within(blade, |solid| {
                solid.block(Vec3::X * 0.9, Vec3::new(1.1, 0.85, 0.1), STEEL * 1.6);
            });
            let mine = Vec3::new(foot.x + 0.4, 2.8, 0.0);
            drum(solid, (mine, 1.75), (mine + Vec3::Z * 0.6, 1.6), 12, SAND);
            drum(
                solid,
                (mine + Vec3::Z * 0.6, 0.6),
                (mine + Vec3::Z * 0.85, 0.5),
                8,
                OLIVE,
            );
        }
    }
}
