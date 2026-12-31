//! Makes the sounds of the battle, and plays them. Nothing is recorded: everything is computed.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::audio::Volume as Loudness;
use bevy::prelude::*;
use lisiere_rules::data::{Figures, Unit};

use crate::noise::hash;
use crate::play::player_acts;
use crate::{Game, texts};

/// Samples per second.
const RATE: f32 = 22_050.0;
/// Highest setting of the volume.
pub const LOUDEST: u8 = 10;

/// Everything that can be heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sound {
    /// A few rifles.
    Rifles,
    /// A machine gun.
    Burst,
    /// A single marksman.
    Marksman,
    /// A shell leaving a mortar.
    Mortar,
    /// A gun.
    Gun,
    /// A shell landing.
    Blast,
    /// Men walking.
    Steps,
    /// Vehicles on the move.
    Engine,
    /// An aircraft that dives.
    Dive,
    /// A unit rallies.
    Rally,
    /// A unit of the player is lost.
    Lost,
    /// The player's turn to act.
    Turn,
    Victory,
    Defeat,
}

impl Sound {
    const ALL: [Self; 14] = [
        Self::Rifles,
        Self::Burst,
        Self::Marksman,
        Self::Mortar,
        Self::Gun,
        Self::Blast,
        Self::Steps,
        Self::Engine,
        Self::Dive,
        Self::Rally,
        Self::Lost,
        Self::Turn,
        Self::Victory,
        Self::Defeat,
    ];

    /// What a unit sounds like when it fires.
    pub fn of(unit: &Unit) -> Self {
        if unit.precise {
            Self::Marksman
        } else if unit.indirect {
            Self::Mortar
        } else if unit.heavy || unit.is_vehicle() || unit.figures == Figures::Rocket {
            Self::Gun
        } else if unit.weapon == "machinegun" {
            Self::Burst
        } else {
            Self::Rifles
        }
    }

    /// Whether a shell lands some time after the shot.
    pub const fn lands(self) -> bool {
        matches!(self, Self::Mortar | Self::Gun)
    }

    /// The samples, from -1 to 1.
    fn samples(self) -> Vec<f32> {
        let mut wave = Wave::default();
        match self {
            Self::Rifles => {
                for (rank, at) in [0.0, 0.13, 0.21, 0.42].into_iter().enumerate() {
                    wave.bang(at, 0.05, 0.55, 130.0, 0.9 - 0.12 * rank as f32);
                }
            }
            Self::Burst => {
                for shot in 0..9u8 {
                    wave.bang(f32::from(shot) * 0.085, 0.032, 0.45, 110.0, 0.8);
                }
            }
            Self::Marksman => {
                wave.bang(0.0, 0.07, 0.8, 150.0, 1.0);
                // The echo comes back from the edge of the wood.
                wave.bang(0.28, 0.16, 0.12, 90.0, 0.25);
            }
            Self::Mortar => wave.bang(0.0, 0.11, 0.08, 75.0, 0.9),
            Self::Gun => {
                wave.bang(0.0, 0.16, 0.35, 60.0, 1.0);
                wave.bang(0.3, 0.25, 0.06, 45.0, 0.3);
            }
            Self::Blast => {
                wave.bang(0.0, 0.32, 0.14, 42.0, 1.0);
                wave.bang(0.06, 0.5, 0.05, 34.0, 0.6);
            }
            Self::Steps => {
                for step in 0..5u8 {
                    let gain = if step % 2 == 0 { 0.4 } else { 0.3 };
                    wave.bang(f32::from(step) * 0.17, 0.028, 0.1, 85.0, gain);
                }
            }
            Self::Engine => wave.engine(1.5),
            Self::Dive => wave.dive(1.5),
            Self::Rally => wave.tune(&[(0.0, 392.0), (0.13, 523.3)], 0.3),
            Self::Lost => wave.tune(&[(0.0, 233.1), (0.2, 174.6)], 0.45),
            Self::Turn => wave.tune(&[(0.0, 587.3)], 0.25),
            Self::Victory => wave.tune(&[(0.0, 392.0), (0.18, 523.3), (0.36, 659.3), (0.54, 784.0)], 0.7),
            Self::Defeat => wave.tune(&[(0.0, 392.0), (0.3, 311.1), (0.6, 261.6), (0.9, 196.0)], 0.8),
        }
        wave.finished()
    }
}

/// A sound being made.
#[derive(Default)]
struct Wave(Vec<f32>);

impl Wave {
    /// Adds what `sound` gives for each moment, in seconds, from `at` and for `long`.
    fn add(&mut self, at: f32, long: f32, mut sound: impl FnMut(f32) -> f32) {
        let start = (at * RATE) as usize;
        let count = (long * RATE) as usize;
        self.0.resize(self.0.len().max(start + count), 0.0);
        for (step, sample) in self.0[start..start + count].iter_mut().enumerate() {
            *sample += sound(step as f32 / RATE);
        }
    }

    /// An explosion: noise that fades in `fade` seconds, the duller as `bright` is small, over a
    /// deep note that falls.
    fn bang(&mut self, at: f32, fade: f32, bright: f32, note: f32, gain: f32) {
        let seed = (at * 1000.0) as u32 + note as u32;
        let (mut step, mut heard, mut turn) = (0, 0.0, 0.0);
        self.add(at, fade * 7.0, |time| {
            step += 1;
            heard += (hash(step, 0, seed) * 2.0 - 1.0 - heard) * bright;
            turn += note * (1.0 + 1.5 * (-time / 0.02).exp()) / RATE;
            // Dull noise is quieter: brought back to the same level.
            let noise = heard * (1.0 + 0.5 / bright.sqrt());
            let body = (turn * TAU).sin() * (-time / (fade * 1.4)).exp();
            let attack = (time / 0.001).min(1.0);
            gain * attack * (0.6 * noise * (-time / fade).exp() + 0.5 * body)
        });
    }

    /// An engine and its tracks, that comes and goes in `long` seconds.
    fn engine(&mut self, long: f32) {
        let (mut step, mut heard, mut turn) = (0, 0.0, 0.0);
        self.add(0.0, long, |time| {
            step += 1;
            let share = time / long;
            heard += (hash(step, 1, 9) * 2.0 - 1.0 - heard) * 0.12;
            turn += (38.0 + 14.0 * (share * 3.0).min(1.0)) / RATE;
            // Uneven strokes of the pistons.
            let stroke = (turn * TAU).sin() + 0.6 * (turn * 2.0 * TAU).sin() + 0.4 * (turn * 3.5 * TAU).sin();
            let clatter = heard * (1.0 + (turn * 0.5 * TAU).sin());
            (share * std::f32::consts::PI).sin() * (0.28 * stroke + 0.9 * clatter)
        });
    }

    /// An aircraft that dives, louder and louder, then pulls out, in `long` seconds.
    fn dive(&mut self, long: f32) {
        let (mut step, mut heard, mut turn) = (0, 0.0, 0.0);
        self.add(0.0, long, |time| {
            step += 1;
            let share = time / long;
            heard += (hash(step, 2, 5) * 2.0 - 1.0 - heard) * 0.3;
            // The pitch rises as it comes, and drops once it has passed.
            let pitch = if share < 0.75 { 1.0 + 0.7 * share } else { 1.2 };
            turn += 150.0 * pitch / RATE;
            let drone = (turn * TAU).sin() + 0.5 * (turn * 2.0 * TAU).sin() + 0.3 * (turn * 0.5 * TAU).sin();
            let near = if share < 0.75 {
                (share / 0.75).powi(2)
            } else {
                (1.0 - share) / 0.25
            };
            near * (0.35 * drone + 0.3 * heard)
        });
    }

    /// Notes, each from its moment, that fade in `fade` seconds.
    fn tune(&mut self, notes: &[(f32, f32)], fade: f32) {
        for (at, note) in notes {
            self.add(*at, fade * 3.0, |time| {
                let turn = time * note * TAU;
                let tone = turn.sin() + 0.35 * (2.0 * turn).sin() + 0.15 * (3.0 * turn).sin();
                0.22 * tone * (time / 0.008).min(1.0) * (-time / fade * 1.6).exp()
            });
        }
    }

    /// Never too loud, and silent at the end so that nothing clicks.
    fn finished(mut self) -> Vec<f32> {
        let peak = self.0.iter().fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        let gain = 0.9 / peak.max(0.9);
        let count = self.0.len();
        for (rank, sample) in self.0.iter_mut().enumerate() {
            *sample *= gain * ((count - 1 - rank) as f32 / (0.02 * RATE)).min(1.0);
        }
        self.0
    }
}

/// The samples as a WAV file: one channel, 16 bits.
fn wav(samples: &[f32]) -> Vec<u8> {
    let rate = RATE as u32;
    let size = u32::try_from(samples.len() * 2).unwrap_or(0);
    let mut file = Vec::new();
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend(1_u16.to_le_bytes());
    file.extend(1_u16.to_le_bytes());
    file.extend(rate.to_le_bytes());
    file.extend((rate * 2).to_le_bytes());
    file.extend(2_u16.to_le_bytes());
    file.extend(16_u16.to_le_bytes());
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    for sample in samples {
        file.extend(((sample.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    file
}

/// How loud the player wants the game.
#[derive(Debug, Resource)]
pub struct Volume {
    /// From 0 to [`LOUDEST`].
    pub level: u8,
    pub muted: bool,
}

impl Default for Volume {
    fn default() -> Self {
        Self {
            level: 6,
            muted: false,
        }
    }
}

impl Volume {
    /// One step louder or quieter. The player wants to hear the difference: no longer muted.
    pub fn step(&mut self, louder: bool) {
        self.level = if louder {
            (self.level + 1).min(LOUDEST)
        } else {
            self.level.saturating_sub(1)
        };
        self.muted = false;
    }

    pub fn text(&self) -> String {
        if self.muted {
            texts::MUTED.say().into()
        } else {
            texts::percent(u32::from(self.level) * 100 / u32::from(LOUDEST))
        }
    }

    /// Ears hear loudness by ratios: half way must not sound almost as loud as the end.
    fn loudness(&self) -> Loudness {
        let share = if self.muted {
            0.0
        } else {
            f32::from(self.level) / f32::from(LOUDEST)
        };
        Loudness::Linear(share * share)
    }
}

/// Every sound, ready to be played.
#[derive(Debug, Resource)]
pub struct Sounds(HashMap<Sound, Handle<AudioSource>>);

/// Sounds asked for, each with the seconds to wait before it.
#[derive(Debug, Default)]
pub struct Queue(Vec<(f32, Sound)>);

impl Queue {
    pub fn play(&mut self, sound: Sound) {
        self.play_after(0.0, sound);
    }

    pub fn play_after(&mut self, wait: f32, sound: Sound) {
        self.0.push((wait, sound));
    }
}

/// Makes the sounds, once, when the window opens.
pub fn prepare(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let sounds = Sound::ALL.into_iter().map(|sound| {
        let bytes = wav(&sound.samples()).into();
        (sound, sources.add(AudioSource { bytes }))
    });
    commands.insert_resource(Sounds(sounds.collect()));
}

/// Mutes with the keyboard.
pub fn keys(keys: Res<ButtonInput<KeyCode>>, mut volume: ResMut<Volume>) {
    if keys.just_pressed(KeyCode::KeyM) {
        volume.muted = !volume.muted;
    }
}

/// Plays what the orders have caused, and tells when the player must act or the battle ends.
pub fn play(
    mut commands: Commands,
    mut game: ResMut<Game>,
    (sounds, volume, time): (Res<Sounds>, Res<Volume>, Res<Time>),
    mut before: Local<Option<(bool, bool)>>,
    mut waiting: Local<Vec<(f32, Sound)>>,
) {
    // Taking the sounds away changes nothing to what is shown.
    waiting.append(&mut game.bypass_change_detection().sounds.0);
    let now = (player_acts(&game), game.battle.is_over());
    if let Some((acted, over)) = before.replace(now) {
        if now.1 && !over {
            let attacks = game.battle.teams[game.viewer] == game.battle.attacker;
            let won = game.battle.attackers_won() == Some(attacks);
            waiting.push((0.8, if won { Sound::Victory } else { Sound::Defeat }));
        } else if now.0 && !acted && !now.1 {
            waiting.push((0.5, Sound::Turn));
        }
    }
    waiting.retain_mut(|(wait, sound)| {
        *wait -= time.delta_secs();
        if *wait > 0.0 {
            return true;
        }
        if !volume.muted && volume.level > 0 {
            commands.spawn((
                AudioPlayer::new(sounds.0[sound].clone()),
                PlaybackSettings::DESPAWN.with_volume(volume.loudness()),
            ));
        }
        false
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::Decodable;

    #[test]
    fn the_player_reads_every_sound() {
        for sound in Sound::ALL {
            let samples = sound.samples();
            let bytes = wav(&samples).into();
            let read = AudioSource { bytes }.decoder().count();
            assert_eq!(read, samples.len(), "{sound:?}");
        }
    }

    #[test]
    fn every_sound_is_heard_and_ends_in_silence() {
        for sound in Sound::ALL {
            let samples = sound.samples();
            let long = samples.len() as f32 / RATE;
            assert!((0.1..5.0).contains(&long), "{sound:?} lasts {long} s");
            let peak = samples
                .iter()
                .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
            assert!((0.1..=0.91).contains(&peak), "{sound:?} peaks at {peak}");
            assert!(samples[samples.len() - 1].abs() < 0.001, "{sound:?} clicks");
        }
    }

    #[test]
    fn the_file_says_how_long_it_is() {
        let file = wav(&[0.0, 1.0, -1.0]);
        assert_eq!(file.len(), 44 + 6);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(file[40..44], 6_u32.to_le_bytes());
    }

    #[test]
    fn the_volume_stays_in_its_limits() {
        let mut volume = Volume {
            level: LOUDEST,
            muted: true,
        };
        volume.step(true);
        assert_eq!((volume.level, volume.muted), (LOUDEST, false));
        for _ in 0..=LOUDEST {
            volume.step(false);
        }
        assert_eq!(volume.level, 0);
    }
}
