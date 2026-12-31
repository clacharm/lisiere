//! The night over the board: the farther from the eyes of the player, the darker.

use bevy::prelude::*;
use lisiere_rules::battle::State;
use lisiere_rules::hex::Hex;

use crate::Game;
use crate::layout::{RADIUS, centre};

/// The light of a flare.
pub const FLAME: Color = Color::srgb(1.0, 0.86, 0.5);
const DARK: Color = Color::srgb(0.03, 0.05, 0.13);

/// A piece of night over a hexagon.
#[derive(Debug, Component)]
pub struct Shade;

/// How a hexagon looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Nobody of the player sees it.
    None,
    /// Seen from close.
    Dim,
    /// Under a flare.
    Flare,
}

impl Light {
    /// The veil over a hexagon.
    pub fn color(self) -> Color {
        match self {
            Self::None => DARK.with_alpha(0.68),
            Self::Dim => DARK.with_alpha(0.38),
            Self::Flare => FLAME.with_alpha(0.14),
        }
    }
}

/// The light of every hexagon. Nothing by day, nor in the editors.
pub fn lights(game: &Game) -> Vec<(Hex, Light)> {
    if !game.battle.is_dark() || game.editing.is_some() {
        return Vec::new();
    }
    let own = game.battle.teams[game.viewer];
    let units = game.battle.units.iter();
    let mut eyes: Vec<Hex> = units
        .filter(|unit| unit.state != State::Lost && game.battle.teams[unit.side] == own)
        .map(|unit| unit.hex)
        .collect();
    eyes.sort_unstable();
    eyes.dedup();
    let light = |hex: Hex| {
        if game.battle.is_lit(hex) {
            Light::Flare
        } else if eyes.iter().any(|eye| game.battle.in_sight(&game.data, *eye, hex)) {
            Light::Dim
        } else {
            Light::None
        }
    };
    game.map().hexes().map(|(hex, _)| (hex, light(hex))).collect()
}

/// Darkens the board again when something has changed.
pub fn fall(
    mut commands: Commands,
    game: Res<Game>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut last: Local<Vec<(Hex, Light)>>,
    old: Query<Entity, With<Shade>>,
) {
    let now = lights(&game);
    if *last == now {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if !now.is_empty() {
        let mesh = meshes.add(RegularPolygon::new(RADIUS + 0.4, 6));
        let dark = materials.add(Light::None.color());
        let dim = materials.add(Light::Dim.color());
        let flare = materials.add(Light::Flare.color());
        for (hex, light) in &now {
            let material = match light {
                Light::None => &dark,
                Light::Dim => &dim,
                Light::Flare => &flare,
            };
            commands.spawn((
                Mesh2d(mesh.clone()),
                MeshMaterial2d(material.clone()),
                // Over the obstacles, under everything that the player can choose.
                Transform::from_translation(centre(*hex).extend(3.5))
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_6)),
                Shade,
            ));
        }
    }
    *last = now;
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::battle::{Battle, Order};
    use lisiere_rules::data::GameData;
    use lisiere_rules::turn::Phase;
    use std::path::Path;

    #[test]
    fn a_flare_shows_on_the_board() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let mut scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 1);
        assert!(
            lights(&Game::new(data.clone(), scenario.clone(), battle)).is_empty(),
            "by day"
        );
        (scenario.night, scenario.sides[0].flares) = (3, 1);
        let mut battle = Battle::new(&data, &scenario, 1);
        while battle.clock.phase != Phase::PrepFire {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let mut game = Game::new(data, scenario, battle);
        let count = |game: &Game, light| lights(game).iter().filter(|(_, own)| *own == light).count();
        assert!(count(&game, Light::None) > 0 && count(&game, Light::Dim) > 0);
        assert_eq!(count(&game, Light::Flare), 0);
        let at = lights(&game)
            .into_iter()
            .find(|(hex, light)| *light == Light::None && game.battle.can_light(&game.data, *hex).is_ok());
        let at = at.expect("somewhere dark").0;
        let Game { battle, data, .. } = &mut game;
        battle.apply(data, Order::Flare { at }).expect("fired");
        assert!(count(&game, Light::Flare) > 5);
    }
}
