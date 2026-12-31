//! What the men of the three armies hold: each army has its own rifles, machine guns and tubes.

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Headgear};

use crate::figures::Held;
use crate::figures::men::{self, STEEL, WOOD};
use crate::figures::statues::Soldier;
use crate::solid::Solid;

use super::Army;
use super::tools::{BRASS, BRIGHT, CANVAS, PLANKS, SIDES, rod, towards};

/// What a piece of a weapon is made of.
#[derive(Debug, Clone, Copy)]
enum Tint {
    Wood,
    Steel,
    Bright,
    Pad,
}

impl Tint {
    const fn color(self) -> Vec3 {
        match self {
            Self::Wood => WOOD,
            Self::Steel => STEEL,
            Self::Bright => BRIGHT,
            Self::Pad => CANVAS,
        }
    }
}

/// A round piece of a weapon. The weapon lies along `x` from its butt, `z` is up and `y` goes to
/// the left of the man: one end and its thickness, then the other.
type Piece = (Tint, [f32; 3], f32, [f32; 3], f32);

/// What kind of weapon it is: the pouches of the man depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Rifle,
    Submachine,
    Automatic,
}

/// A weapon held in both hands.
#[derive(Debug)]
pub struct Arm {
    pub kind: Kind,
    /// How far from the butt the right hand holds it.
    grip: f32,
    /// Where its bipod is, when it has one.
    bipod: Option<f32>,
    pieces: &'static [Piece],
}

use Tint::{Bright, Pad, Steel, Wood};

const fn rifle(pieces: &'static [Piece]) -> Arm {
    Arm {
        kind: Kind::Rifle,
        grip: 2.7,
        bipod: None,
        pieces,
    }
}

/// The French rifle of 1936: short, its steel receiver between two pieces of wood.
static MAS_36: Arm = rifle(&[
    (Wood, [0.0, 0.0, -0.5], 0.62, [2.6, 0.0, -0.1], 0.46),
    (Steel, [2.6, 0.0, 0.0], 0.47, [4.4, 0.0, 0.02], 0.45),
    (Steel, [3.2, -0.3, 0.2], 0.14, [3.7, -0.8, -0.1], 0.2),
    (Wood, [4.4, 0.0, -0.02], 0.44, [9.0, 0.0, 0.0], 0.36),
    (Steel, [9.0, 0.0, 0.05], 0.24, [10.2, 0.0, 0.05], 0.2),
    (Steel, [9.9, 0.0, 0.2], 0.12, [9.9, 0.0, 0.5], 0.12),
]);
/// Its needle bayonet.
const NEEDLE: &[Piece] = &[(Bright, [10.3, 0.0, -0.22], 0.12, [13.0, 0.0, -0.22], 0.06)];
/// The small French submachine gun of 1938.
static MAS_38: Arm = Arm {
    kind: Kind::Submachine,
    grip: 2.7,
    bipod: None,
    pieces: &[
        (Wood, [0.0, 0.0, -0.75], 0.55, [2.5, 0.0, -0.1], 0.4),
        (Steel, [2.5, 0.0, 0.0], 0.4, [5.2, 0.0, 0.1], 0.38),
        (Steel, [4.3, 0.0, -0.3], 0.3, [4.2, 0.0, -1.6], 0.27),
        (Steel, [5.2, 0.0, 0.1], 0.22, [6.6, 0.0, 0.15], 0.2),
    ],
};
/// The British rifle: wood up to the muzzle, a magazine under it.
static LEE_ENFIELD: Arm = rifle(&[
    (Wood, [0.0, 0.0, -0.55], 0.62, [2.7, 0.0, -0.1], 0.44),
    (Wood, [2.7, 0.0, -0.05], 0.44, [10.6, 0.0, 0.0], 0.37),
    (Steel, [3.0, 0.0, 0.22], 0.3, [5.0, 0.0, 0.22], 0.28),
    (Steel, [3.1, -0.3, 0.3], 0.14, [3.5, -0.8, 0.0], 0.2),
    (Steel, [4.0, 0.0, -0.3], 0.36, [4.1, 0.0, -0.85], 0.32),
    (Steel, [10.6, 0.0, 0.05], 0.22, [11.3, 0.0, 0.05], 0.18),
]);
/// The British submachine gun: a tube, a bare butt, its magazine out of the left side.
static STEN: Arm = Arm {
    kind: Kind::Submachine,
    grip: 2.6,
    bipod: None,
    pieces: &[
        (Steel, [0.0, 0.0, -0.9], 0.16, [0.0, 0.0, 0.3], 0.16),
        (Steel, [0.0, 0.0, 0.1], 0.16, [2.6, 0.0, 0.05], 0.16),
        (Steel, [0.0, 0.0, -0.8], 0.14, [2.6, 0.0, -0.2], 0.14),
        (Steel, [2.5, 0.0, 0.0], 0.38, [6.8, 0.0, 0.0], 0.36),
        (Steel, [2.8, 0.0, -0.3], 0.2, [2.6, 0.0, -0.9], 0.2),
        (Steel, [5.6, 0.2, 0.0], 0.3, [5.6, 2.2, 0.0], 0.27),
        (Steel, [6.8, 0.0, 0.0], 0.22, [8.0, 0.0, 0.0], 0.2),
    ],
};
/// The American submachine gun: wooden butt, grip and forearm, a straight magazine.
static THOMPSON: Arm = Arm {
    kind: Kind::Submachine,
    grip: 2.7,
    bipod: None,
    pieces: &[
        (Wood, [0.0, 0.0, -0.6], 0.56, [2.4, 0.0, -0.15], 0.42),
        (Steel, [2.4, 0.0, 0.0], 0.44, [5.2, 0.0, 0.0], 0.42),
        (Wood, [2.9, 0.0, -0.35], 0.3, [2.6, 0.0, -1.1], 0.3),
        (Steel, [4.2, 0.0, -0.3], 0.32, [4.2, 0.0, -1.8], 0.28),
        (Wood, [5.3, 0.0, -0.28], 0.38, [7.0, 0.0, -0.28], 0.34),
        (Steel, [5.2, 0.0, 0.05], 0.25, [8.0, 0.0, 0.05], 0.21),
        (Steel, [8.0, 0.0, 0.05], 0.31, [8.4, 0.0, 0.05], 0.31),
    ],
};
/// The American self-loading rifle: a heavy stock, wood over the barrel, steel under its end.
static GARAND: Arm = rifle(&[
    (Wood, [0.0, 0.0, -0.55], 0.64, [2.8, 0.0, -0.12], 0.5),
    (Wood, [2.8, 0.0, -0.1], 0.52, [6.6, 0.0, -0.05], 0.44),
    (Steel, [3.3, 0.0, 0.3], 0.3, [5.3, 0.0, 0.3], 0.3),
    (Wood, [6.6, 0.0, 0.1], 0.37, [9.2, 0.0, 0.1], 0.34),
    (Steel, [6.6, 0.0, -0.22], 0.22, [10.6, 0.0, -0.16], 0.2),
    (Steel, [9.2, 0.0, 0.1], 0.22, [11.0, 0.0, 0.1], 0.18),
]);
/// The short American carbine.
static CARBINE: Arm = rifle(&[
    (Wood, [0.0, 0.0, -0.5], 0.55, [2.6, 0.0, -0.1], 0.42),
    (Wood, [2.6, 0.0, -0.08], 0.42, [6.2, 0.0, -0.02], 0.34),
    (Steel, [3.2, 0.0, 0.22], 0.26, [4.8, 0.0, 0.22], 0.26),
    (Steel, [4.2, 0.0, -0.3], 0.26, [4.2, 0.0, -1.0], 0.24),
    (Steel, [6.2, 0.0, 0.05], 0.2, [9.0, 0.0, 0.05], 0.17),
]);
/// The American automatic rifle.
static BROWNING: Arm = Arm {
    kind: Kind::Automatic,
    grip: 3.0,
    bipod: Some(11.0),
    pieces: &[
        (Wood, [0.0, 0.0, -0.5], 0.64, [2.8, 0.0, -0.1], 0.5),
        (Steel, [2.8, 0.0, 0.0], 0.52, [5.4, 0.0, 0.0], 0.5),
        (Steel, [4.5, 0.0, -0.4], 0.38, [4.5, 0.0, -1.5], 0.34),
        (Wood, [5.4, 0.0, -0.15], 0.52, [7.4, 0.0, -0.15], 0.44),
        (Steel, [7.4, 0.0, 0.05], 0.26, [11.4, 0.0, 0.05], 0.23),
        (Steel, [11.4, 0.0, 0.05], 0.32, [12.0, 0.0, 0.05], 0.32),
    ],
};
/// The British light machine gun: its curved magazine stands on it.
static BREN: Arm = Arm {
    kind: Kind::Automatic,
    grip: 3.6,
    bipod: Some(9.3),
    pieces: &[
        (Wood, [0.0, 0.0, -0.35], 0.64, [2.8, 0.0, -0.05], 0.5),
        (Steel, [2.8, 0.0, 0.0], 0.52, [6.4, 0.0, 0.0], 0.5),
        (Wood, [3.7, 0.0, -0.4], 0.3, [3.4, 0.0, -1.2], 0.3),
        (Steel, [5.0, 0.0, 0.45], 0.44, [5.3, 0.0, 1.5], 0.42),
        (Steel, [5.3, 0.0, 1.5], 0.42, [6.0, 0.0, 2.25], 0.38),
        (Steel, [6.4, 0.0, 0.05], 0.32, [10.6, 0.0, 0.05], 0.27),
        (Steel, [6.4, 0.0, -0.4], 0.2, [9.3, 0.0, -0.4], 0.2),
        (Steel, [10.6, 0.0, 0.05], 0.26, [11.6, 0.0, 0.05], 0.44),
        (Wood, [7.0, 0.0, 0.35], 0.2, [7.7, 0.6, 0.85], 0.2),
    ],
};
/// The French light machine gun of 1924: a straight magazine on top, wood under the barrel.
static CHATELLERAULT: Arm = Arm {
    kind: Kind::Automatic,
    grip: 3.6,
    bipod: Some(9.8),
    pieces: &[
        (Wood, [0.0, 0.0, -0.4], 0.64, [2.9, 0.0, -0.05], 0.5),
        (Steel, [2.9, 0.0, 0.0], 0.52, [5.8, 0.0, 0.0], 0.5),
        (Wood, [3.7, 0.0, -0.4], 0.3, [3.4, 0.0, -1.2], 0.3),
        (Steel, [4.9, 0.0, 0.45], 0.45, [5.1, 0.0, 2.1], 0.42),
        (Wood, [5.8, 0.0, -0.25], 0.45, [7.6, 0.0, -0.2], 0.4),
        (Steel, [5.8, 0.0, 0.08], 0.3, [10.4, 0.0, 0.08], 0.25),
        (Steel, [10.4, 0.0, 0.08], 0.24, [11.2, 0.0, 0.08], 0.4),
    ],
};
/// A British rifle against armour: a padded butt, a magazine on top, a flat brake at the muzzle.
static BOYS: Arm = Arm {
    kind: Kind::Rifle,
    grip: 3.6,
    bipod: Some(8.6),
    pieces: &[
        (Pad, [0.0, 0.0, -0.15], 0.72, [0.5, 0.0, -0.15], 0.72),
        (Steel, [0.5, 0.0, 0.0], 0.52, [5.8, 0.0, 0.0], 0.46),
        (Wood, [3.7, 0.0, -0.4], 0.3, [3.4, 0.0, -1.2], 0.3),
        (Steel, [4.7, 0.0, 0.4], 0.46, [4.8, 0.0, 1.55], 0.42),
        (Steel, [5.8, 0.0, 0.05], 0.36, [13.6, 0.0, 0.05], 0.28),
        (Steel, [13.6, 0.0, 0.05], 0.62, [14.2, 0.0, 0.05], 0.62),
    ],
};
/// A telescope on a rifle.
const TELESCOPE: &[Piece] = &[
    (Steel, [3.0, 0.0, 0.8], 0.3, [5.8, 0.0, 0.8], 0.3),
    (Steel, [3.5, 0.0, 0.3], 0.14, [3.5, 0.0, 0.7], 0.14),
    (Steel, [5.2, 0.0, 0.3], 0.14, [5.2, 0.0, 0.7], 0.14),
];

pub fn weapon(solid: &mut Solid, soldier: &Soldier) -> bool {
    let Some(army) = Army::of(soldier.nation) else {
        return false;
    };
    let held = soldier.held;
    if let Some(arm) = carried(army, soldier) {
        let needle = army == Army::France && soldier.rank == 0 && soldier.look.figures == Figures::Squad;
        let more = if needle && arm.kind == Kind::Rifle {
            NEEDLE
        } else {
            &[]
        };
        shoulder(solid, soldier, arm, more);
    } else if held == men::SCOPED_RIFLE {
        let arm = match army {
            Army::France => &MAS_36,
            Army::Britain => &LEE_ENFIELD,
            Army::Usa => &GARAND,
        };
        shoulder(solid, soldier, arm, TELESCOPE);
    } else if held == men::HEAVY_RIFLE {
        shoulder(solid, soldier, &BOYS, &[]);
    } else if held == men::LIGHT_MACHINE_GUN {
        let arm = match army {
            Army::France => &CHATELLERAULT,
            Army::Britain => &BREN,
            Army::Usa => &BROWNING,
        };
        shoulder(solid, soldier, arm, &[]);
    } else if held == men::BINOCULARS || held == men::FIELD_GLASSES {
        glasses(solid, held);
    } else if held == men::DETECTOR {
        detector(solid, soldier);
    } else if held == men::BAZOOKA {
        match army {
            Army::Britain => piat(solid, soldier),
            _ => bazooka(solid, soldier),
        }
    } else if held.is_empty() {
        super::loads::carry(solid, soldier, army);
    } else {
        return false;
    }
    true
}

/// The rifle or the gun that a man holds at his shoulder or across his body.
pub fn carried(army: Army, soldier: &Soldier) -> Option<&'static Arm> {
    let held = soldier.held;
    if held != men::RIFLE_RUNNING && held != men::RIFLE_FIRING && held != men::RIFLE_AIMING {
        return None;
    }
    let raider = soldier.palette.headgear == Headgear::Cap;
    Some(match (army, soldier.look.figures, soldier.rank) {
        (Army::France, Figures::Squad, 0) if raider => &MAS_38,
        (Army::France, ..) => &MAS_36,
        (Army::Britain, Figures::Squad, 0) => &STEN,
        (Army::Britain | Army::Usa, Figures::Scouts, _) if raider => &THOMPSON,
        (Army::Britain, ..) => &LEE_ENFIELD,
        (Army::Usa, Figures::Squad, 0) => &THOMPSON,
        (Army::Usa, Figures::Squad, 2) => &BROWNING,
        (Army::Usa, Figures::Scouts | Figures::Engineers, _) => &CARBINE,
        (Army::Usa, ..) => &GARAND,
    })
}

/// The line of what is held: from the start of its first piece to the end of another.
fn line(held: &Held, last: usize) -> (Vec3, Vec3) {
    let ends = held.first().zip(held.get(last).or(held.last()));
    ends.map_or((Vec3::ZERO, Vec3::X), |((_, first), (_, last))| {
        (Vec3::new(first.0, 0.0, first.1), Vec3::new(last.3, 0.0, last.4))
    })
}

/// Builds a weapon on the line of what the man holds, its grip in his right hand.
fn shoulder(solid: &mut Solid, soldier: &Soldier, arm: &Arm, more: &[Piece]) {
    let barrel = if soldier.held == men::LIGHT_MACHINE_GUN {
        2
    } else {
        1
    };
    let (from, to) = line(soldier.held, barrel);
    let along = (to - from).normalize_or(Vec3::X);
    let butt = from + along * ((soldier.body.hands[0] - from).dot(along) - arm.grip);
    solid.within(towards(butt, butt + along), |solid| {
        for (tint, from, thick, to, thin) in arm.pieces.iter().chain(more) {
            solid.bar(
                (Vec3::from_array(*from), *thick),
                (Vec3::from_array(*to), *thin),
                6,
                tint.color(),
            );
        }
    });
    // Lying, the weapon stands on its legs.
    if let Some(bipod) = arm.bipod.filter(|_| *soldier.pose == men::LYING) {
        let top = butt + along * bipod;
        for side in SIDES {
            rod(solid, top, Vec3::new(top.x + 0.7, side * 1.5, 0.15), 0.16, STEEL);
        }
    }
}

/// Binoculars: two barrels side by side.
fn glasses(solid: &mut Solid, held: &Held) {
    let (from, to) = line(held, 0);
    for side in SIDES {
        let aside = Vec3::Y * side * 0.48;
        solid.bar((from + aside, 0.4), (to + aside, 0.5), 6, STEEL * 1.3);
    }
    rod(
        solid,
        from.lerp(to, 0.5) - Vec3::Y * 0.4,
        from.lerp(to, 0.5) + Vec3::Y * 0.4,
        0.2,
        STEEL,
    );
}

/// A mine detector: a pole, a flat round head near the ground, and its box on the pole.
fn detector(solid: &mut Solid, soldier: &Soldier) {
    let (from, to) = line(soldier.held, 0);
    let paint = soldier.palette.hull * 0.8;
    let top = from - (to - from) * 0.28;
    rod(solid, top, to, 0.2, PLANKS);
    solid.ball(
        Vec3::new(to.x + 0.4, 0.0, 0.9),
        Vec3::new(2.3, 1.9, 0.28),
        0.0,
        10,
        paint,
    );
    rod(solid, to, Vec3::new(to.x + 0.4, 0.0, 1.0), 0.2, STEEL);
    solid.block(
        from.lerp(to, 0.3) + Vec3::Z * 0.5,
        Vec3::new(0.6, 0.45, 0.45),
        paint * 0.8,
    );
    // The wire goes up to his ears.
    let ears = soldier.body.head + Vec3::new(0.0, 0.0, 0.1);
    for side in SIDES {
        solid.ball(
            ears + Vec3::Y * side * 1.3,
            Vec3::new(0.5, 0.25, 0.5),
            0.0,
            6,
            STEEL * 1.4,
        );
    }
}

/// The American rocket launcher: a long tube on the right shoulder, a wooden stock and two grips.
fn bazooka(solid: &mut Solid, soldier: &Soldier) {
    let (from, to) = line(soldier.held, 0);
    let (paint, aside) = (soldier.palette.hull * 0.8, Vec3::Y * -1.3);
    let reach = (soldier.body.hands[0] - from).dot((to - from).normalize_or(Vec3::X));
    solid.within(towards(from + aside, to + aside), |solid| {
        let long = from.distance(to);
        solid.bar((Vec3::ZERO, 0.55), (Vec3::X * long, 0.55), 8, paint);
        solid.bar((Vec3::X * -0.3, 0.78), (Vec3::X * 0.3, 0.58), 8, paint * 0.8);
        solid.bar(
            (Vec3::X * (long - 0.5), 0.58),
            (Vec3::X * (long + 0.3), 0.95),
            8,
            paint * 0.8,
        );
        // The stock against the shoulder, the grip in the right hand, the other one towards the left.
        let under = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        solid.bar(
            (under(reach - 2.9, 0.0, -0.5), 0.42),
            (under(reach - 2.5, 0.0, -1.6), 0.36),
            6,
            WOOD,
        );
        solid.bar(
            (under(reach, 0.2, -0.5), 0.3),
            (under(reach - 0.2, 0.6, -1.1), 0.3),
            6,
            WOOD,
        );
        solid.bar(
            (under(reach + 2.0, 0.3, -0.4), 0.3),
            (under(reach + 2.0, 1.7, -0.9), 0.3),
            6,
            WOOD,
        );
        rod(
            solid,
            under(reach - 1.0, 0.0, 0.5),
            under(reach - 1.0, 0.0, 1.0),
            0.12,
            STEEL,
        );
    });
}

/// The British spring launcher: a fat body with a padded butt, an open trough and its bomb.
fn piat(solid: &mut Solid, soldier: &Soldier) {
    let (from, to) = line(soldier.held, 0);
    let (paint, aside) = (soldier.palette.hull * 0.8, Vec3::Y * -1.3);
    let along = (to - from).normalize_or(Vec3::X);
    let butt = from + along * ((soldier.body.hands[0] - from).dot(along) - 3.2) + aside;
    solid.within(towards(butt, butt + along), |solid| {
        let at = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        solid.bar((at(0.0, -0.9), 0.42), (at(0.0, 0.5), 0.42), 6, CANVAS);
        solid.bar((at(0.4, 0.0), 0.64), (at(5.6, 0.0), 0.64), 8, paint);
        solid.bar((at(5.6, -0.2), 0.5), (at(8.4, -0.2), 0.5), 8, paint * 0.8);
        // The bomb: a thin tail, a fat head and its nose.
        rod(solid, at(6.6, 0.25), at(8.8, 0.25), 0.2, STEEL);
        solid.ball(at(9.5, 0.25), Vec3::new(1.0, 0.6, 0.6), 0.0, 8, paint * 0.65);
        rod(solid, at(10.2, 0.25), at(10.9, 0.25), 0.14, BRASS);
        solid.bar((at(3.0, -0.6), 0.16), (at(3.3, -1.2), 0.16), 5, STEEL);
        solid.bar(
            (Vec3::new(5.2, 0.3, -0.5), 0.3),
            (Vec3::new(5.2, 1.7, -0.9), 0.3),
            6,
            STEEL * 1.3,
        );
        rod(solid, at(4.4, -0.6), at(4.0, -2.2), 0.15, STEEL);
    });
}
