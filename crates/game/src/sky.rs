//! What flies over the board: aircraft that dive on their target, and their bombs.

use bevy::prelude::*;
use lisiere_rules::air::Raid;
use lisiere_rules::data::Craft;

use crate::layout::centre;
use crate::sound::Sound;
use crate::ui::Opened;
use crate::view::{Goal, Pointed};
use crate::{Fonts, Game, board, texts, view};

/// Speed of an aircraft, in units of the board per second.
const SPEED: f32 = 620.0;
/// Seconds before it is over its target, and between two aircraft.
const COMING: f32 = 1.3;
const APART: f32 = 1.5;
/// How far a falling aircraft goes, compared with one that flies.
const FALL: f32 = 0.3;
/// Seconds between two bombs, and how long each cloud and each text stay.
const BOMBS: f32 = 0.16;
const CLOUD: f32 = 1.6;
const WORDS: f32 = 3.5;
/// Where aircraft fly: above everything on the board.
const SKY: f32 = 40.0;

const BODY: Color = Color::srgb(0.33, 0.36, 0.29);
const WING: Color = Color::srgb(0.42, 0.45, 0.36);
const GLASS: Color = Color::srgb(0.70, 0.82, 0.86);
const SHADE: Color = Color::srgba(0.0, 0.0, 0.0, 0.28);
const FIRE: Color = Color::srgb(1.0, 0.62, 0.15);
const SMOKE: Color = Color::srgb(0.22, 0.20, 0.18);
/// A fighter that comes from space, and a strike from orbit.
const HULL: Color = Color::srgb(0.66, 0.68, 0.69);
const EDGE: Color = Color::srgb(0.86, 0.36, 0.16);
const AMBER: Color = Color::srgb(0.96, 0.74, 0.22);
const BEAM: Color = Color::srgb(0.45, 0.78, 1.0);
const HEART: Color = Color::srgb(0.95, 0.99, 1.0);

/// An aircraft on its way. Its age is below zero while it waits.
#[derive(Debug, Component)]
pub struct Flight {
    age: f32,
    over: Vec2,
    way: Vec2,
    /// Shot down: it falls instead of flying away.
    downed: bool,
    /// Large, with two engines.
    pub bomber: bool,
    /// It comes from space.
    pub spaceship: bool,
}

/// A cloud, or a text, that shows up at zero then goes away.
#[derive(Debug, Component)]
pub struct Puff {
    age: f32,
    lasts: f32,
    grows: bool,
}

/// Something is still flying: the computer waits.
pub type Busy = Or<(With<Flight>, With<Puff>)>;

/// The boxes of an aircraft seen from above, its nose to the right: place, size and colour.
fn shape(bomber: bool) -> Vec<(Vec2, Vec2, Color)> {
    let mut shape = vec![
        (Vec2::new(6.0, 0.0), Vec2::new(26.0, 150.0), WING),
        (Vec2::new(-52.0, 0.0), Vec2::new(16.0, 52.0), WING),
        (Vec2::new(0.0, 0.0), Vec2::new(128.0, 17.0), BODY),
        (Vec2::new(16.0, 0.0), Vec2::new(24.0, 9.0), GLASS),
        (Vec2::new(66.0, 0.0), Vec2::new(3.0, 44.0), SHADE),
    ];
    if bomber {
        // Wider, with an engine on each wing.
        shape[0].1 = Vec2::new(32.0, 220.0);
        shape[1].1 = Vec2::new(18.0, 74.0);
        shape[2].1 = Vec2::new(150.0, 22.0);
        shape[4] = (Vec2::new(72.0, 0.0), Vec2::new(10.0, 14.0), GLASS);
        for side in [-1.0, 1.0] {
            shape.push((Vec2::new(18.0, 44.0 * side), Vec2::new(48.0, 15.0), BODY));
            shape.push((Vec2::new(44.0, 44.0 * side), Vec2::new(3.0, 40.0), SHADE));
        }
    }
    shape
}

/// The same for a fighter that comes from space: a needle, two engines behind, and short wings.
fn spaceship() -> Vec<(Vec2, Vec2, Color)> {
    let mut shape = vec![(Vec2::new(-14.0, 0.0), Vec2::new(44.0, 128.0), HULL)];
    for side in [-1.0, 1.0] {
        shape.extend([
            (Vec2::new(-16.0, 50.0 * side), Vec2::new(30.0, 9.0), EDGE),
            (Vec2::new(-26.0, 19.0 * side), Vec2::new(76.0, 19.0), HULL),
            (Vec2::new(-64.0, 19.0 * side), Vec2::new(16.0, 11.0), BEAM),
        ]);
    }
    shape.extend([
        (Vec2::new(8.0, 0.0), Vec2::new(136.0, 21.0), HULL),
        (Vec2::new(24.0, 0.0), Vec2::new(34.0, 11.0), AMBER),
    ]);
    shape
}

/// Sends an aircraft over the board for each raid.
pub fn take_off(
    mut commands: Commands,
    mut game: ResMut<Game>,
    fonts: Res<Fonts>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    (mut pointed, opened): (ResMut<Pointed>, Res<Opened>),
    camera: Single<(&Transform, &Projection), With<Camera2d>>,
) {
    if game.raids.is_empty() {
        return;
    }
    let raids = std::mem::take(&mut game.raids);
    // An enemy aircraft on its way deserves a look.
    let enemy = |raid: &&Raid| {
        game.battle.teams[game.battle.air[raid.support].side] != game.battle.teams[game.viewer]
    };
    if let Some(raid) = raids.iter().find(enemy) {
        view::follow(&mut pointed, Goal::at(raid.aimed), &opened, *camera);
    }
    for (rank, raid) in (0u8..).zip(&raids) {
        let wait = APART * f32::from(rank);
        let aircraft = &game.data.aircraft[&game.battle.air[raid.support].aircraft];
        let craft = aircraft.craft;
        // Nothing flies over the map for a strike from orbit, but it blows up its hexagon.
        let bomber = aircraft.hexes > 1 || craft == Craft::Orbit;
        if craft != Craft::Orbit {
            game.sounds.play_after(wait, Sound::Dive);
            launch(
                &mut commands,
                (&mut meshes, &mut materials),
                raid,
                wait,
                (bomber, craft == Craft::Spaceship),
            );
        }
        for burst in 0..u8::try_from(raid.flak.len()).unwrap_or(u8::MAX).min(4) * 4 {
            // Black clouds around its way, one after the other.
            let along = f32::from(burst) * 34.0 - 330.0;
            let across = [38.0, -52.0, 64.0, -30.0][usize::from(burst % 4)];
            let way = heading(raid);
            let when = wait + COMING + along / SPEED;
            commands.spawn((
                Mesh2d(meshes.add(Circle::new(15.0))),
                MeshMaterial2d(materials.add(SMOKE)),
                Transform::from_translation(
                    (centre(raid.aimed) + way * along + way.perp() * across).extend(SKY - 1.0),
                )
                .with_scale(Vec3::ZERO),
                Puff {
                    age: -when,
                    lasts: CLOUD,
                    grows: true,
                },
            ));
        }
        if !raid.flak.is_empty() {
            game.sounds.play_after(wait + COMING - 0.5, Sound::Burst);
        }
        if raid.downed {
            game.sounds.play_after(wait + 2.0 * COMING, Sound::Blast);
            let at = centre(raid.aimed) + heading(raid) * COMING * SPEED * FALL;
            for (color, size, z) in [(SMOKE, 52.0, 0.0), (FIRE, 32.0, 0.1)] {
                commands.spawn((
                    Mesh2d(meshes.add(Circle::new(size))),
                    MeshMaterial2d(materials.add(color)),
                    Transform::from_translation(at.extend(SKY - 5.0 + z)).with_scale(Vec3::ZERO),
                    Puff {
                        age: -(wait + 2.0 * COMING),
                        lasts: CLOUD,
                        grows: true,
                    },
                ));
            }
        }
        for (bomb, hex) in (0u8..).zip(&raid.fell) {
            let when = wait + COMING + BOMBS * f32::from(bomb);
            game.sounds
                .play_after(when, if bomber { Sound::Blast } else { Sound::Burst });
            // A fighter riddles its hexagon, a bomber blows it up.
            let clouds: &[(f32, f32, f32)] = if craft == Craft::Orbit {
                &[(0.0, 0.0, 58.0), (0.0, 0.0, 40.0), (0.0, 0.0, 24.0)]
            } else if bomber {
                &[(0.0, 0.0, 46.0), (14.0, 12.0, 26.0), (-15.0, -9.0, 24.0)]
            } else {
                &[
                    (-26.0, 5.0, 9.0),
                    (-13.0, -5.0, 9.0),
                    (0.0, 5.0, 9.0),
                    (13.0, -5.0, 9.0),
                    (26.0, 5.0, 9.0),
                ]
            };
            let way = heading(raid);
            for (step, (along, across, size)) in (0u8..).zip(clouds) {
                let at = centre(*hex) + way * *along + way.perp() * *across;
                let colors = if craft == Craft::Orbit {
                    [(BEAM, 1.0, 0.0), (HEART, 0.6, 0.1)]
                } else {
                    [(SMOKE, 1.0, 0.0), (FIRE, 0.6, 0.1)]
                };
                for (color, share, z) in colors {
                    commands.spawn((
                        Mesh2d(meshes.add(Circle::new(size * share))),
                        MeshMaterial2d(materials.add(color)),
                        Transform::from_translation(at.extend(SKY - 5.0 + z)).with_scale(Vec3::ZERO),
                        Puff {
                            age: -(when + 0.05 * f32::from(step)),
                            lasts: CLOUD * share,
                            grows: true,
                        },
                    ));
                }
            }
        }
        let (words, color) = texts::toll(&game, raid);
        let at = centre(*raid.fell.first().unwrap_or(&raid.aimed)) + Vec2::new(0.0, 72.0);
        let puff = || Puff {
            age: -(wait + COMING + 0.3),
            lasts: WORDS,
            grows: false,
        };
        let wide = f32::from(u8::try_from(words.chars().count()).unwrap_or(u8::MAX)) * 20.0 + 36.0;
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(wide, 52.0))),
            MeshMaterial2d(materials.add(color)),
            Transform::from_translation(at.extend(SKY + 5.0)),
            Visibility::Hidden,
            puff(),
        ));
        commands.spawn((
            board::text(words, &fonts.bold, 34.0, Color::WHITE, at.extend(SKY + 5.1)),
            Visibility::Hidden,
            puff(),
        ));
    }
}

/// The way that an aircraft flies.
fn heading(raid: &Raid) -> Vec2 {
    let next = raid.aimed.neighbours().nth(raid.toward.into());
    let way = next.map_or(Vec2::X, |next| centre(next) - centre(raid.aimed));
    way.normalize_or(Vec2::X)
}

fn launch(
    commands: &mut Commands,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<ColorMaterial>),
    raid: &Raid,
    wait: f32,
    (bomber, spaceship): (bool, bool),
) {
    let shape = if spaceship {
        self::spaceship()
    } else {
        shape(bomber)
    };
    let over = centre(*raid.fell.first().unwrap_or(&raid.aimed));
    let way = heading(raid);
    let turn = Quat::from_rotation_z(way.to_angle());
    let flight = Flight {
        age: -wait,
        over,
        way,
        downed: raid.downed,
        bomber,
        spaceship,
    };
    let body = (
        Transform::from_rotation(turn).with_scale(Vec3::new(1.4, 1.4, 1.0)),
        Visibility::Hidden,
        flight,
    );
    commands.spawn(body).with_children(|plane| {
        // The shadow falls to the lower right, whatever the way.
        let shadow = turn.inverse() * Vec3::new(34.0, -46.0, -1.0);
        for (z, (place, size, color)) in (0u8..).zip(shape) {
            let mesh = meshes.add(Ellipse::new(size.x / 2.0, size.y / 2.0));
            plane.spawn((
                Mesh2d(mesh.clone()),
                MeshMaterial2d(materials.add(color)),
                Transform::from_translation(place.extend(0.01 * f32::from(z))),
            ));
            if color != SHADE && color != GLASS {
                plane.spawn((
                    Mesh2d(mesh),
                    MeshMaterial2d(materials.add(SHADE)),
                    Transform::from_translation(place.extend(0.0) + shadow),
                ));
            }
        }
    });
}

/// Moves the aircraft, and takes them away once they are far.
pub fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut flights: Query<(Entity, &mut Flight, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut flight, mut place, mut seen) in &mut flights {
        flight.age += time.delta_secs();
        if flight.age < 0.0 {
            continue;
        }
        *seen = Visibility::Inherited;
        let past = (flight.age - COMING).max(0.0);
        let ahead = if flight.downed && past > 0.0 {
            // It turns over and gets smaller as it falls.
            let left = 1.0 - past / COMING;
            place.scale = Vec3::new(0.5 + 0.9 * left, 0.5 + 0.9 * left, 1.0);
            place.rotate_z(2.5 * time.delta_secs());
            past * FALL
        } else {
            flight.age - COMING
        };
        let at = flight.over + flight.way * ahead * SPEED;
        place.translation = at.extend(SKY);
        if flight.age > 2.0 * COMING {
            commands.entity(entity).despawn();
        }
    }
}

/// Makes the clouds grow then vanish, and shows the texts for a while.
pub fn drift(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    colors: Query<&MeshMaterial2d<ColorMaterial>>,
    mut puffs: Query<(Entity, &mut Puff, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut puff, mut place, mut seen) in &mut puffs {
        puff.age += time.delta_secs();
        if puff.age < 0.0 {
            continue;
        }
        *seen = Visibility::Inherited;
        let part = puff.age / puff.lasts;
        if part >= 1.0 {
            commands.entity(entity).despawn();
        } else if puff.grows {
            place.scale = Vec3::splat(0.4 + 0.9 * part.sqrt());
            let material = colors.get(entity).ok();
            if let Some(mut material) = material.and_then(|material| materials.get_mut(&material.0)) {
                material.color.set_alpha(1.0 - part * part);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lisiere_rules::hex::Hex;

    #[test]
    fn aircraft_fly_along_their_bombs() {
        let aimed = Hex::new(4, 4);
        for toward in 0..6u8 {
            let next = aimed.neighbours().nth(toward.into()).expect("six sides");
            let raid = Raid {
                support: 0,
                aimed,
                toward,
                flak: Vec::new(),
                downed: false,
                fell: vec![aimed, next],
                impacts: Vec::new(),
            };
            let way = (centre(next) - centre(aimed)).normalize();
            assert!(heading(&raid).distance(way) < 0.01, "{toward}");
        }
        assert!(shape(true).len() > shape(false).len(), "bombers have two engines");
    }
}
