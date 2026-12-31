//! The soldiers: their poses, what they wear on their heads and what they hold.

use bevy::math::{Vec2, Vec3};
use lisiere_rules::data::Headgear;

use super::shapes::{INK, Limb, Scene, Style};

/// A point of a pose, from the feet of the man, who looks to the right.
pub type Joint = (f32, f32);

/// How a man holds himself. Legs: knee, ankle, toe. Arms: shoulder, elbow, hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub hip: Joint,
    pub chest: Joint,
    pub head: Joint,
    pub near_leg: [Joint; 3],
    pub far_leg: [Joint; 3],
    pub near_arm: [Joint; 3],
    pub far_arm: [Joint; 3],
    pub pack: bool,
}

/// What a thing in the hands is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Made {
    Wood,
    Steel,
    /// Painted like the vehicles.
    Painted,
    Fire,
    /// The heart of the fire.
    Glow,
}

/// A thing in the hands: its pieces.
pub type Held = [(Made, Limb)];

/// Running, rifle across the body.
pub const RUNNING: Pose = Pose {
    hip: (0.0, 8.4),
    chest: (1.1, 12.6),
    head: (1.9, 16.3),
    near_leg: [(2.7, 5.3), (2.3, 0.9), (3.8, 0.6)],
    far_leg: [(-1.7, 4.9), (-4.7, 2.7), (-5.3, 1.5)],
    near_arm: [(0.6, 13.4), (-0.8, 10.6), (1.5, 10.0)],
    far_arm: [(1.8, 13.4), (3.6, 11.0), (5.3, 11.7)],
    pack: true,
};

/// Standing, firing from the shoulder.
pub const FIRING: Pose = Pose {
    hip: (0.0, 8.6),
    chest: (0.1, 13.0),
    head: (1.0, 16.5),
    near_leg: [(1.9, 4.7), (2.7, 0.8), (4.2, 0.6)],
    far_leg: [(-1.4, 4.6), (-3.1, 0.8), (-1.7, 0.6)],
    near_arm: [(-0.5, 13.7), (1.2, 11.5), (2.9, 13.7)],
    far_arm: [(1.0, 13.9), (3.8, 12.5), (5.9, 14.0)],
    pack: true,
};

/// Standing, a tube on the shoulder that looks up.
pub const SKYWARD: Pose = Pose {
    near_arm: [(-0.5, 13.7), (1.6, 12.4), (3.0, 15.2)],
    far_arm: [(1.0, 13.9), (3.9, 13.6), (5.5, 16.6)],
    pack: false,
    ..FIRING
};

/// Standing behind a weapon, both hands on it.
pub const SERVING: Pose = Pose {
    near_arm: [(-0.2, 13.7), (2.0, 11.4), (4.6, 11.6)],
    far_arm: [(1.0, 13.9), (3.4, 12.0), (5.4, 12.0)],
    pack: false,
    ..FIRING
};

/// Kneeling, binoculars at the eyes.
pub const WATCHING: Pose = Pose {
    hip: (-0.5, 4.7),
    chest: (0.0, 9.1),
    head: (0.7, 12.6),
    near_leg: [(3.2, 4.9), (3.0, 0.8), (4.5, 0.6)],
    far_leg: [(-0.4, 0.9), (-4.4, 1.0), (-5.0, 0.5)],
    near_arm: [(0.4, 10.0), (2.9, 9.2), (2.9, 12.3)],
    far_arm: [(0.8, 10.0), (3.4, 9.6), (3.2, 12.5)],
    pack: true,
};

/// Kneeling, firing.
pub const AIMING: Pose = Pose {
    near_arm: [(-0.6, 9.8), (1.1, 7.6), (2.8, 9.8)],
    far_arm: [(0.9, 10.0), (3.7, 8.7), (5.8, 10.1)],
    ..WATCHING
};

/// Kneeling, a tube on the shoulder.
pub const SHOULDERING: Pose = Pose {
    near_arm: [(0.2, 9.9), (2.6, 8.0), (3.6, 10.6)],
    far_arm: [(0.8, 10.0), (3.6, 9.0), (5.6, 10.6)],
    pack: false,
    ..WATCHING
};

/// Kneeling, both hands forward on a weapon.
pub const TENDING: Pose = Pose {
    near_arm: [(0.3, 9.9), (2.6, 8.4), (4.9, 9.4)],
    far_arm: [(0.7, 10.0), (3.2, 9.2), (5.4, 10.0)],
    pack: false,
    ..WATCHING
};

/// Kneeling, one hand raised over a mortar.
pub const LOADING: Pose = Pose {
    near_arm: [(0.3, 10.0), (2.9, 11.0), (5.2, 13.2)],
    far_arm: [(0.7, 10.0), (3.2, 8.8), (5.0, 7.6)],
    pack: false,
    ..WATCHING
};

/// Lying behind a weapon.
pub const LYING: Pose = Pose {
    hip: (-3.8, 1.8),
    chest: (0.2, 2.9),
    head: (2.5, 4.9),
    near_leg: [(-7.8, 1.4), (-11.2, 1.0), (-12.2, 1.6)],
    far_leg: [(-7.2, 1.7), (-10.2, 2.1), (-11.0, 2.8)],
    near_arm: [(0.9, 3.3), (2.6, 1.0), (4.6, 3.1)],
    far_arm: [(1.3, 3.5), (4.4, 1.4), (6.6, 3.4)],
    pack: false,
};

/// Standing, one arm pointing forward, binoculars in the other hand.
pub const LEADING: Pose = Pose {
    hip: (0.0, 8.6),
    chest: (0.0, 13.1),
    head: (0.4, 16.7),
    near_leg: [(1.3, 4.6), (1.9, 0.8), (3.4, 0.6)],
    far_leg: [(-1.0, 4.6), (-2.2, 0.8), (-0.8, 0.6)],
    near_arm: [(0.3, 14.0), (3.3, 14.3), (6.2, 15.3)],
    far_arm: [(-0.4, 13.8), (1.0, 11.2), (2.8, 11.9)],
    pack: false,
};

/// Walking slowly, a mine detector held forward.
pub const SWEEPING: Pose = Pose {
    hip: (0.0, 8.5),
    chest: (0.9, 12.8),
    head: (1.7, 16.4),
    near_leg: [(1.9, 4.8), (2.2, 0.8), (3.7, 0.6)],
    far_leg: [(-1.2, 4.6), (-3.2, 1.0), (-2.0, 0.6)],
    near_arm: [(0.5, 13.5), (2.4, 11.0), (4.6, 9.4)],
    far_arm: [(1.5, 13.5), (3.4, 11.6), (5.2, 10.0)],
    pack: true,
};

/// Walking bent under the tanks of a flamethrower.
pub const BURNING: Pose = Pose {
    pack: false,
    ..SWEEPING
};

pub const RIFLE_RUNNING: &Held = &[
    (Made::Wood, (-1.4, 9.2, 0.55, 2.0, 10.3, 0.5)),
    (Made::Steel, (2.0, 10.3, 0.32, 8.4, 12.9, 0.28)),
];
pub const RIFLE_FIRING: &Held = &[
    (Made::Wood, (0.2, 14.2, 0.6, 4.8, 14.4, 0.45)),
    (Made::Steel, (4.8, 14.45, 0.32, 10.6, 14.8, 0.28)),
];
pub const RIFLE_AIMING: &Held = &[
    (Made::Wood, (0.1, 10.3, 0.6, 4.7, 10.5, 0.45)),
    (Made::Steel, (4.7, 10.55, 0.32, 10.4, 10.9, 0.28)),
];
pub const BINOCULARS: &Held = &[(Made::Steel, (2.7, 12.7, 0.75, 4.1, 12.8, 0.8))];
/// At the chest of a leader.
pub const FIELD_GLASSES: &Held = &[(Made::Steel, (2.6, 12.0, 0.7, 3.7, 12.5, 0.7))];
/// A rifle with a scope, for a man lying.
pub const SCOPED_RIFLE: &Held = &[
    (Made::Wood, (0.9, 3.9, 0.6, 4.8, 3.95, 0.45)),
    (Made::Steel, (4.8, 4.0, 0.32, 12.2, 4.35, 0.26)),
    (Made::Steel, (4.2, 4.95, 0.36, 6.8, 5.05, 0.36)),
];
/// A very long one, on its bipod.
pub const HEAVY_RIFLE: &Held = &[
    (Made::Wood, (0.9, 3.9, 0.65, 4.4, 3.95, 0.55)),
    (Made::Steel, (4.4, 4.0, 0.42, 14.6, 4.5, 0.34)),
    (Made::Steel, (14.4, 4.5, 0.75, 15.6, 4.55, 0.75)),
    (Made::Steel, (4.2, 5.1, 0.36, 6.6, 5.2, 0.36)),
    (Made::Steel, (10.4, 4.2, 0.22, 9.4, 0.3, 0.22)),
    (Made::Steel, (10.4, 4.2, 0.22, 11.6, 0.3, 0.22)),
];
/// A light machine gun on its bipod.
pub const LIGHT_MACHINE_GUN: &Held = &[
    (Made::Wood, (0.9, 3.9, 0.65, 4.2, 3.9, 0.55)),
    (Made::Steel, (4.2, 4.0, 0.5, 8.0, 4.15, 0.45)),
    (Made::Steel, (8.0, 4.15, 0.34, 12.6, 4.4, 0.3)),
    (Made::Steel, (6.0, 4.7, 0.5, 6.3, 5.9, 0.45)),
    (Made::Steel, (10.2, 4.2, 0.22, 9.2, 0.3, 0.22)),
    (Made::Steel, (10.2, 4.2, 0.22, 11.4, 0.3, 0.22)),
];
pub const DETECTOR: &Held = &[
    (Made::Steel, (3.6, 10.6, 0.3, 10.2, 1.6, 0.3)),
    (Made::Steel, (8.4, 1.0, 0.6, 12.2, 1.0, 0.6)),
];
/// The German flamethrower: a single large tank on the back, and a long lance.
pub const FLAMMENWERFER: &Held = &[
    (Made::Painted, (-2.1, 9.4, 1.5, -1.5, 14.0, 1.5)),
    (Made::Steel, (3.2, 9.3, 0.5, 10.4, 10.9, 0.42)),
    (Made::Fire, (10.9, 10.9, 0.45, 13.3, 11.7, 1.0)),
    (Made::Fire, (13.3, 11.7, 1.0, 16.3, 12.6, 1.7)),
    (Made::Fire, (16.1, 13.3, 1.2, 18.3, 15.2, 0.3)),
    (Made::Fire, (16.5, 12.1, 1.1, 19.1, 12.4, 0.3)),
    (Made::Glow, (11.3, 11.0, 0.3, 15.9, 12.5, 0.85)),
];
/// The American one: two bottles side by side, and a short lance.
pub const FLAME_BOTTLES: &Held = &[
    (Made::Painted, (-3.2, 9.6, 1.0, -2.6, 13.6, 1.0)),
    (Made::Painted, (-1.4, 9.4, 1.0, -0.8, 13.8, 1.0)),
    (Made::Steel, (3.2, 9.4, 0.6, 9.0, 10.5, 0.36)),
    (Made::Fire, (9.5, 10.9, 0.45, 11.9, 11.7, 1.0)),
    (Made::Fire, (11.9, 11.7, 1.0, 14.9, 12.6, 1.7)),
    (Made::Fire, (14.7, 13.3, 1.2, 16.9, 15.2, 0.3)),
    (Made::Fire, (15.1, 12.1, 1.1, 17.7, 12.4, 0.3)),
    (Made::Glow, (9.9, 11.0, 0.3, 14.5, 12.5, 0.85)),
];
/// A short and fat grenade launcher, fired standing, then kneeling.
pub const LAUNCHER_FIRING: &Held = &[
    (Made::Wood, (0.2, 14.2, 0.6, 3.0, 14.3, 0.5)),
    (Made::Steel, (3.0, 14.4, 0.8, 7.2, 14.7, 0.8)),
];
pub const LAUNCHER_AIMING: &Held = &[
    (Made::Wood, (0.1, 10.3, 0.6, 2.9, 10.4, 0.5)),
    (Made::Steel, (2.9, 10.5, 0.8, 7.0, 10.8, 0.8)),
];
/// Tubes for a man kneeling.
pub const BAZOOKA: &Held = &[
    (Made::Painted, (-5.4, 11.1, 0.8, 9.0, 11.9, 0.8)),
    (Made::Painted, (8.6, 11.9, 1.2, 9.4, 11.95, 1.2)),
];
pub const PANZERFAUST: &Held = &[
    (Made::Painted, (-4.4, 11.2, 0.42, 6.2, 11.8, 0.42)),
    (Made::Painted, (6.2, 11.8, 0.6, 7.8, 11.9, 1.3)),
    (Made::Painted, (7.8, 11.9, 1.3, 9.4, 12.0, 0.5)),
];
pub const RPG: &Held = &[
    (Made::Painted, (-3.6, 11.2, 0.5, 6.6, 11.8, 0.5)),
    (Made::Painted, (-5.6, 11.1, 1.0, -3.6, 11.2, 0.5)),
    (Made::Wood, (0.4, 11.4, 0.8, 2.6, 11.5, 0.8)),
    (Made::Painted, (6.6, 11.8, 0.5, 8.4, 11.9, 1.15)),
    (Made::Painted, (8.4, 11.9, 1.15, 10.6, 12.05, 0.25)),
];
pub const JAVELIN: &Held = &[
    (Made::Painted, (-4.6, 11.2, 1.05, 6.4, 11.8, 1.05)),
    (Made::Steel, (-4.8, 11.2, 1.45, -4.2, 11.25, 1.45)),
    (Made::Steel, (6.2, 11.8, 1.45, 6.8, 11.85, 1.45)),
    (Made::Steel, (1.8, 13.2, 0.9, 3.4, 13.3, 0.9)),
];
/// For a man standing.
pub const STINGER: &Held = &[
    (Made::Painted, (-4.0, 12.4, 0.62, 8.2, 19.2, 0.62)),
    (Made::Steel, (4.6, 17.9, 0.3, 6.4, 20.6, 0.3)),
    (Made::Steel, (0.6, 14.0, 0.8, 1.6, 14.6, 0.8)),
];

/// The colours of a counter.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub cloth: Vec3,
    pub skin: Vec3,
    /// The paint of the vehicles and of the heavy weapons.
    pub hull: Vec3,
    pub headgear: Headgear,
    pub beret: Option<Vec3>,
}

pub const STEEL: Vec3 = Vec3::new(0.17, 0.18, 0.18);
pub const WOOD: Vec3 = Vec3::new(0.36, 0.24, 0.14);
const SKIN: Vec3 = Vec3::new(0.78, 0.6, 0.45);

impl Palette {
    pub fn new(uniform: Vec3, headgear: Headgear, beret: Option<Vec3>) -> Self {
        Self {
            cloth: uniform,
            skin: SKIN,
            hull: uniform.lerp(Vec3::splat(0.4), 0.12) * 1.08,
            headgear,
            beret,
        }
    }

    pub fn made(&self, made: Made) -> Vec3 {
        match made {
            Made::Wood => WOOD,
            Made::Steel => STEEL,
            Made::Painted => self.hull * 0.8,
            Made::Fire => Vec3::new(0.95, 0.45, 0.1),
            Made::Glow => Vec3::new(1.0, 0.84, 0.36),
        }
    }

    /// Colour of what the men wear on their heads.
    pub fn hat(&self) -> Vec3 {
        match self.headgear {
            Headgear::Modern | Headgear::Bush => self.cloth * 1.08,
            Headgear::Pith => self.cloth.lerp(Vec3::new(0.62, 0.6, 0.38), 0.5),
            Headgear::Conical => Vec3::new(0.86, 0.76, 0.5),
            Headgear::Pakol => Vec3::new(0.56, 0.42, 0.29),
            Headgear::Turban => Vec3::new(0.9, 0.88, 0.82),
            Headgear::Cap => Vec3::new(0.2, 0.22, 0.28),
            Headgear::Kepi => Vec3::new(0.16, 0.19, 0.33),
            _ => self.cloth.lerp(Vec3::splat(0.3), 0.3) * 0.82,
        }
    }
}

impl Scene {
    /// A man, with what he holds.
    pub fn man(&mut self, pose: &Pose, palette: &Palette, held: &Held) {
        let (cloth, behind, boots) = (palette.cloth, palette.cloth * 0.76, palette.cloth * 0.45);
        let arm = |[shoulder, elbow, hand]: [Joint; 3]| {
            [
                (shoulder.0, shoulder.1, 0.9, elbow.0, elbow.1, 0.74),
                (elbow.0, elbow.1, 0.74, hand.0, hand.1, 0.6),
            ]
        };
        let leg = |[knee, ankle, _]: [Joint; 3]| {
            [
                (pose.hip.0, pose.hip.1, 1.25, knee.0, knee.1, 0.98),
                (knee.0, knee.1, 0.95, ankle.0, ankle.1, 0.72),
            ]
        };
        let boot = |[_, ankle, toe]: [Joint; 3]| [(ankle.0, ankle.1, 0.78, toe.0, toe.1, 0.62)];
        let hand = |[.., hand]: [Joint; 3]| [(hand.0, hand.1, 0.62, hand.0, hand.1, 0.62)];
        let (hip, chest, head) = (pose.hip, pose.chest, pose.head);

        let feet = [pose.near_leg[2].0, pose.far_leg[2].0, pose.far_leg[1].0, hip.0];
        let (left, right) = feet.iter().fold((f32::MAX, f32::MIN), |(left, right), x| {
            (left.min(*x), right.max(*x))
        });
        self.limbs(INK, Style::Soft, &[(left, 0.0, 0.25, right, 0.0, 0.25)]);

        self.limbs(behind, Style::Solid, &arm(pose.far_arm));
        self.limbs(behind, Style::Solid, &leg(pose.far_leg));
        self.limbs(boots, Style::Solid, &boot(pose.far_leg));
        let [thigh, shin] = leg(pose.near_leg);
        let torso = (hip.0, hip.1, 1.45, chest.0, chest.1, 1.8);
        self.limbs(cloth, Style::Solid, &[torso, thigh, shin]);
        self.limbs(boots, Style::Solid, &boot(pose.near_leg));
        if pose.pack {
            let (hip, chest) = (Vec2::from(hip), Vec2::from(chest));
            let up = (chest - hip).normalize_or_zero();
            let back = Vec2::new(-up.y, up.x);
            let (top, bottom) = (chest - up * 0.3 + back * 1.7, chest - up * 2.7 + back * 1.5);
            self.limbs(
                cloth * 0.6,
                Style::Solid,
                &[(top.x, top.y, 1.15, bottom.x, bottom.y, 1.2)],
            );
        }
        self.limbs(
            palette.skin,
            Style::Solid,
            &[
                (chest.0, chest.1, 0.7, head.0, head.1, 0.7),
                (head.0, head.1, 1.45, head.0, head.1, 1.45),
            ],
        );
        self.hat(head, palette);
        // The tongues of a flame make a single shape.
        for pieces in held.chunk_by(|one, other| one.0 == Made::Fire && other.0 == Made::Fire) {
            let limbs: Vec<Limb> = pieces.iter().map(|piece| piece.1).collect();
            let style = if pieces[0].0 == Made::Glow {
                Style::Flat
            } else {
                Style::Solid
            };
            self.limbs(palette.made(pieces[0].0), style, &limbs);
        }
        self.limbs(palette.skin, Style::Solid, &hand(pose.far_arm));
        self.limbs(cloth, Style::Solid, &arm(pose.near_arm));
        self.limbs(palette.skin, Style::Solid, &hand(pose.near_arm));
    }

    /// What a man wears on his head, at `(x, y)`.
    fn hat(&mut self, (x, y): Joint, palette: &Palette) {
        let hat = palette.hat();
        let limb = |(ax, ay, thick, bx, by, thin): Limb| (x + ax, y + ay, thick, x + bx, y + by, thin);
        let limbs = |scene: &mut Self, colour: Vec3, limbs: &[Limb]| {
            let limbs: Vec<Limb> = limbs.iter().copied().map(limb).collect();
            scene.limbs(colour, Style::Solid, &limbs);
        };
        let dome = |scene: &mut Self, lift: f32, radius: f32, cut: f32| {
            scene.dome(hat, Style::Solid, (x, y + lift, radius, cut));
        };
        if let Some(beret) = palette.beret {
            // Flat, and falling behind the head.
            let shapes = [
                (-1.5, 1.0, 1.0, 1.3, 1.35, 0.85),
                (-2.4, 0.1, 0.75, -1.5, 0.9, 0.95),
            ];
            return limbs(self, beret, &shapes);
        }
        match palette.headgear {
            Headgear::Helmet => {
                dome(self, 0.15, 2.0, 0.0);
                limbs(self, hat, &[(-2.0, 0.15, 0.3, 2.3, 0.05, 0.3)]);
            }
            Headgear::Stahlhelm => {
                dome(self, 0.2, 2.05, 0.2);
                let skirt = [
                    (-2.0, 0.4, 0.5, -2.5, -1.2, 0.45),
                    (-1.6, -0.2, 0.9, 0.0, -0.3, 0.8),
                    (0.0, 0.3, 0.5, 2.5, -0.1, 0.3),
                ];
                limbs(self, hat, &skirt);
            }
            Headgear::Adrian => {
                dome(self, 0.3, 1.8, 0.0);
                let brim = [(-2.6, -0.2, 0.3, 0.0, 0.4, 0.4), (0.0, 0.4, 0.4, 2.6, -0.1, 0.3)];
                limbs(self, hat, &brim);
                limbs(self, hat, &[(-1.1, 2.15, 0.42, 0.9, 2.25, 0.42)]);
            }
            Headgear::Brodie => {
                dome(self, 0.5, 1.75, 0.4);
                limbs(self, hat, &[(-3.1, 0.85, 0.32, 3.1, 0.75, 0.32)]);
            }
            Headgear::Flared => {
                dome(self, 0.2, 2.0, 0.0);
                let flare = [
                    (-1.9, 0.2, 0.4, -2.4, -0.7, 0.32),
                    (1.8, 0.2, 0.4, 2.4, -0.5, 0.3),
                ];
                limbs(self, hat, &flare);
            }
            Headgear::Modern => {
                dome(self, 0.2, 2.05, 0.2);
                let sides = [
                    (-1.5, -0.2, 0.95, -0.3, -0.4, 0.85),
                    (0.0, 0.4, 0.45, 2.3, 0.3, 0.3),
                ];
                limbs(self, hat, &sides);
                limbs(self, STEEL, &[(1.5, 1.5, 0.5, 2.5, 1.7, 0.45)]);
            }
            Headgear::Pith => {
                dome(self, 0.6, 1.75, 0.2);
                let brim = [
                    (-3.0, 0.1, 0.3, -1.3, 0.8, 0.5),
                    (-1.3, 0.8, 0.5, 1.3, 0.8, 0.5),
                    (1.3, 0.8, 0.5, 3.0, 0.1, 0.3),
                ];
                limbs(self, hat, &brim);
            }
            Headgear::Conical => {
                let (left, right, top) = ((x - 3.6, y + 0.5), (x + 3.6, y + 0.5), (x, y + 3.0));
                self.polygon(hat, Style::Solid, 0.2, &[left, right, top]);
            }
            Headgear::Bush => {
                limbs(self, hat, &[(-1.1, 1.5, 1.0, 1.1, 1.5, 1.0)]);
                limbs(self, hat, &[(-3.1, 0.75, 0.32, 3.1, 0.6, 0.32)]);
            }
            Headgear::Pakol => {
                limbs(self, hat, &[(-1.6, 1.6, 0.85, 1.6, 1.6, 0.85)]);
                limbs(self, hat * 0.85, &[(-1.75, 0.75, 0.55, 1.75, 0.75, 0.55)]);
            }
            Headgear::Turban => {
                limbs(self, hat * 0.9, &[(-1.9, 0.4, 0.5, -2.6, -2.4, 0.35)]);
                limbs(self, hat, &[(-1.0, 1.1, 1.5, 1.0, 1.1, 1.5)]);
            }
            Headgear::Cap => dome(self, 0.1, 1.8, 0.4),
            Headgear::Kepi => {
                let (low, high) = (y + 0.7, y + 2.7);
                let crown = [(x - 1.5, low), (x + 1.6, low), (x + 1.75, high), (x - 1.65, high)];
                self.polygon(hat, Style::Solid, 0.15, &crown);
                limbs(
                    self,
                    Vec3::new(0.72, 0.16, 0.15),
                    &[(-1.3, 2.6, 0.42, 1.4, 2.6, 0.42)],
                );
                limbs(self, INK, &[(1.5, 0.8, 0.32, 3.0, 0.45, 0.22)]);
            }
            Headgear::Peaked => {
                limbs(self, hat, &[(-1.5, 1.0, 0.65, 1.5, 1.0, 0.65)]);
                limbs(self, hat, &[(-2.1, 2.0, 0.58, 2.3, 2.25, 0.62)]);
                limbs(self, INK, &[(1.5, 0.75, 0.32, 3.0, 0.4, 0.22)]);
            }
            Headgear::Plumed => {
                dome(self, 0.15, 2.0, 0.0);
                limbs(self, hat, &[(-2.0, 0.15, 0.3, 2.3, 0.05, 0.3)]);
                let feathers = [(0.6, 1.7, 0.5, -2.2, 2.2, 1.0), (-2.2, 2.2, 1.0, -3.6, 0.2, 0.4)];
                limbs(self, Vec3::new(0.1, 0.17, 0.14), &feathers);
            }
        }
    }
}
