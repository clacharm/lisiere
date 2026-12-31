//! What the men who serve a weapon carry to it: shells, bombs, boxes and belts.

use bevy::prelude::*;
use lisiere_rules::data::{Figures, Model};

use crate::figures::men::STEEL;
use crate::figures::statues::Soldier;
use crate::solid::Solid;

use super::Army;
use super::tools::{BRASS, PLANKS, chest, drum, rod};

/// Gives his load to a man whose hands are empty: the two men of a crew do not carry the same.
pub fn carry(solid: &mut Solid, soldier: &Soldier, army: Army) {
    let hands = soldier.body.hands;
    let middle = (hands[0] + hands[1]) / 2.0;
    let (paint, first) = (soldier.palette.hull * 0.8, soldier.rank.is_multiple_of(2));
    match soldier.look.figures {
        Figures::Mortar => bomb(solid, hands[usize::from(!first)], paint),
        Figures::Gun if first => {
            let heavy = matches!(
                soldier.look.model,
                Some(Model::FieldGun | Model::InfantryGun | Model::LongGun)
            );
            shell(
                solid,
                middle + Vec3::new(-1.6, 0.0, 0.75),
                if heavy { 0.55 } else { 0.4 },
                paint,
            );
        }
        Figures::Gun => {
            let low = middle + Vec3::new(-0.5, -1.4, -1.0);
            chest(solid, low, low + Vec3::new(2.0, 2.8, 1.3), PLANKS);
            chest(
                solid,
                low + Vec3::new(-0.05, 0.5, 0.5),
                low + Vec3::new(2.05, 0.8, 1.35),
                PLANKS * 0.7,
            );
            chest(
                solid,
                low + Vec3::new(-0.05, 2.0, 0.5),
                low + Vec3::new(2.05, 2.3, 1.35),
                PLANKS * 0.7,
            );
        }
        Figures::Gunners if first => {
            let low = middle + Vec3::new(-0.6, -0.5, -1.1);
            chest(solid, low, low + Vec3::new(2.3, 1.0, 1.4), paint);
            rod(
                solid,
                low + Vec3::new(0.6, 0.5, 1.5),
                low + Vec3::new(1.7, 0.5, 1.5),
                0.14,
                STEEL,
            );
        }
        // French strips of cartridges are stiff; the others feed a belt.
        Figures::Gunners if army == Army::France => {
            let low = middle + Vec3::new(-0.8, -0.45, 0.45);
            chest(solid, low, low + Vec3::new(3.2, 0.9, 0.22), BRASS);
            chest(
                solid,
                low + Vec3::Z * 0.3,
                low + Vec3::new(3.2, 0.9, 0.5),
                BRASS * 0.85,
            );
        }
        Figures::Gunners => {
            let path = [(-0.4, 0.5), (1.4, 0.7), (2.3, -0.2), (2.5, -1.6)];
            for pair in path.windows(2) {
                let [from, to] = [pair[0], pair[1]].map(|(x, z)| middle + Vec3::new(x, 0.0, z));
                solid.bar((from, 0.3), (to, 0.3), 5, BRASS);
            }
        }
        Figures::Flak if army == Army::France => {
            let low = middle + Vec3::new(-0.3, -0.35, -0.2);
            chest(solid, low, low + Vec3::new(1.5, 0.7, 1.9), STEEL * 1.5);
        }
        Figures::Flak => {
            for row in [-0.75, -0.25, 0.25, 0.75] {
                shell(solid, middle + Vec3::new(-0.6, row, 0.65), 0.22, paint);
            }
            chest(
                solid,
                middle + Vec3::new(-0.7, -1.0, 0.4),
                middle + Vec3::new(-0.4, 1.0, 0.9),
                STEEL * 1.5,
            );
        }
        Figures::Rocket if army == Army::Britain => {
            let tail = middle + Vec3::new(-1.6, 0.0, 0.7);
            rod(solid, tail, tail + Vec3::X * 2.4, 0.2, STEEL);
            drum(
                solid,
                tail - Vec3::X * 0.5,
                tail + Vec3::X * 0.5,
                0.6,
                STEEL * 1.3,
            );
            solid.ball(
                tail + Vec3::X * 3.0,
                Vec3::new(1.0, 0.6, 0.6),
                0.0,
                8,
                paint * 0.8,
            );
            rod(solid, tail + Vec3::X * 3.8, tail + Vec3::X * 4.4, 0.14, BRASS);
        }
        Figures::Rocket => {
            let tail = middle + Vec3::new(-2.0, 0.0, 0.7);
            solid.bar((tail, 0.28), (tail + Vec3::X * 3.2, 0.28), 6, paint);
            drum(
                solid,
                tail - Vec3::X * 0.2,
                tail + Vec3::X * 0.7,
                0.55,
                paint * 0.8,
            );
            solid.bar(
                (tail + Vec3::X * 3.2, 0.45),
                (tail + Vec3::X * 4.6, 0.16),
                6,
                paint * 0.8,
            );
        }
        _ => {}
    }
}

/// A shell lying forward: its brass case, then its head.
fn shell(solid: &mut Solid, back: Vec3, thick: f32, paint: Vec3) {
    let long = 5.0 * thick + 0.6;
    drum(solid, back, back + Vec3::X * long, thick, BRASS);
    solid.bar(
        (back + Vec3::X * long, thick),
        (back + Vec3::X * (long + 2.6 * thick), 0.3 * thick),
        8,
        paint * 0.7,
    );
}

/// A mortar bomb held by its middle, its fins down.
fn bomb(solid: &mut Solid, hand: Vec3, paint: Vec3) {
    solid.ball(
        hand + Vec3::Z * 1.0,
        Vec3::new(0.55, 0.55, 1.1),
        0.0,
        8,
        paint * 0.75,
    );
    rod(
        solid,
        hand + Vec3::Z * 0.2,
        hand - Vec3::Z * 0.9,
        0.2,
        STEEL * 1.5,
    );
    drum(
        solid,
        hand - Vec3::Z * 1.3,
        hand - Vec3::Z * 0.6,
        0.5,
        STEEL * 1.5,
    );
    rod(solid, hand + Vec3::Z * 2.0, hand + Vec3::Z * 2.3, 0.12, BRASS);
}
