//! The files of the `data/` folder: nations, terrains, units, maps and scenarios.
//!
//! Every problem found is reported, with its file, so that an author can fix them all at once.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::{fs, io};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::battle::STACK_LIMIT;
use crate::boats::Berths;
use crate::map::{Map, parse_position};

/// The file of the aircraft.
const AIRCRAFT: &str = "aircraft.toml";

/// Holds the extensions, a folder each.
const EXTENSIONS: &str = "extensions";
/// The extension for the battles between armies of different wars.
pub const MIXED: &str = "epoques";
/// Presents an extension.
const EXTENSION: &str = "extension.toml";

/// Something wrong in a data file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.say(Lang::Fr))]
pub struct Problem {
    /// Path inside the data folder.
    pub file: String,
    /// What is wrong, for the author of the file.
    pub message: Text,
}

impl Problem {
    /// The file and what is wrong with it, in a language.
    #[must_use]
    pub fn say(&self, lang: Lang) -> String {
        let colon = match lang {
            Lang::Fr => " :",
            Lang::En => ":",
        };
        format!("{}{colon} {}", self.file, self.message.get(lang))
    }
}

/// A message for the author of a file, in both languages: French, English, then what they hold.
macro_rules! said {
    ($fr:literal, $en:literal $(, $value:expr)* $(,)?) => {
        $crate::data::Text::new(format!($fr $(, $value)*)).with_english(format!($en $(, $value)*))
    };
}
pub(crate) use said;

/// A language of the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lang {
    /// French, the language every text has.
    #[default]
    Fr,
    /// English.
    En,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::Fr, Self::En];

    /// Its short name, as in the files: `fr` or `en`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }

    /// The language with this short name. A longer one, like `en_GB.UTF-8`, counts by its beginning.
    #[must_use]
    pub fn named(code: &str) -> Option<Self> {
        let code = code.trim().to_lowercase();
        let short = code.split(['-', '_', '.']).next().unwrap_or_default();
        Self::ALL.into_iter().find(|lang| lang.code() == short)
    }
}

/// A text shown to the player, in each language. French is required.
///
/// Nobody reads a language directly: [`Text::get`] falls back on French when English is missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    /// French.
    fr: String,
    /// English.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    en: Option<String>,
}

impl Text {
    /// A text that only exists in French: it is shown as it is in every language.
    pub fn new(french: impl Into<String>) -> Self {
        Self {
            fr: french.into(),
            en: None,
        }
    }

    /// The same with its English.
    #[must_use]
    pub fn with_english(mut self, english: impl Into<String>) -> Self {
        self.en = Some(english.into());
        self
    }

    /// The same after some other words.
    #[must_use]
    pub(crate) fn after(&self, first: &Self) -> Self {
        let both = |lang| format!("{}{}", first.get(lang), self.get(lang));
        Self::new(both(Lang::Fr)).with_english(both(Lang::En))
    }

    /// What to show in a language: French when the text has nothing else.
    #[must_use]
    pub fn get(&self, lang: Lang) -> &str {
        match (lang, &self.en) {
            (Lang::En, Some(english)) if !english.is_empty() => english,
            _ => &self.fr,
        }
    }

    /// The French text, for the files and for the tool, which only speaks French.
    #[must_use]
    pub fn french(&self) -> &str {
        &self.fr
    }

    /// Whether the text has its own English.
    #[must_use]
    pub fn has_english(&self) -> bool {
        self.en.as_ref().is_some_and(|english| !english.is_empty())
    }
}

/// The mark of a nation on its counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Emblem {
    /// Red, white and blue rings.
    Roundel,
    /// A straight black cross with a white edge.
    Cross,
    /// A white star.
    Star,
    /// A red star with a white edge.
    RedStar,
    /// Blue, white and red rings, the red one in the middle.
    #[serde(rename = "redroundel")]
    RedRoundel,
    /// A yellow star on red.
    GoldStar,
    /// A yellow star on red and blue.
    HalfStar,
    /// Three red stripes on yellow.
    Stripes,
    /// Green, white and red bars.
    Tricolour,
    /// Black, red and green bars.
    DarkBars,
    /// Red, white and black, one above the other.
    FlatBars,
    /// A green eye with a slit, for those who come from elsewhere.
    Eye,
    /// A blue globe with its meridians, for the whole Earth.
    Globe,
}

/// A country taking part in the war.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nation {
    /// Shown to the player.
    pub name: Text,
    /// Colour of the counters.
    pub color: Color,
    /// Mark on the counters.
    pub emblem: Emblem,
    /// What its soldiers wear on their heads.
    #[serde(default)]
    pub headgear: Headgear,
    /// Colour of its uniforms and of its vehicles. A dark shade of `color` by default.
    pub uniform: Option<Color>,
    /// Key of the extension it comes from.
    #[serde(skip)]
    pub era: Option<String>,
}

/// Another war, in its own folder: nations, units, terrains, maps and battles that are added to
/// those of the game.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Era {
    /// Shown to the player.
    pub name: Text,
    /// When it begins, to show wars in order. The last ones have none.
    pub year: Option<u16>,
    /// A nation of another war that the ones of this extension fight. Their battles belong here.
    #[serde(default)]
    pub against: Option<String>,
}

/// A colour, written `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Color {
    /// Red, green and blue.
    pub rgb: [u8; 3],
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.strip_prefix('#')
            .filter(|digits| digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit()))
            .and_then(|digits| u32::from_str_radix(digits, 16).ok())
            .map(|value| {
                let [_, red, green, blue] = value.to_be_bytes();
                Self {
                    rgb: [red, green, blue],
                }
            })
            .ok_or_else(|| {
                format!("couleur « {text} » : écrire # et six chiffres hexadécimaux / write # and six hexadecimal digits, like #5b7a99")
            })
    }
}

/// What the window draws on a terrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Drawing {
    /// A road, joined to the neighbouring roads.
    Road,
    /// Trees.
    Trees,
    /// Rows of wheat.
    Wheat,
    /// A house seen from above.
    House,
    /// A river, or the sea.
    Water,
    /// A road over the water.
    Bridge,
    /// Shallow water.
    Ford,
    /// Bare rocks.
    Rocks,
    /// Sand.
    Sand,
    /// Thick trees.
    Jungle,
    /// Flooded fields between dikes.
    Paddy,
    /// A house of straw.
    Hut,
    /// A door to another time.
    Gate,
    /// A round hollow with a rim.
    Crater,
    /// Crystals taller than a man.
    Crystal,
    /// Molten stone.
    Lava,
    /// A crack without a bottom.
    Chasm,
    /// Giant mushrooms.
    Mushroom,
    /// Towers built by the insects.
    Spire,
    /// Eggs of the insects.
    Eggs,
    /// A shelter of a colony.
    Dome,
    /// A wall inside a ship.
    Bulkhead,
    /// A door in such a wall.
    Door,
    /// Consoles, crates and tanks.
    Gear,
    /// Nothing at all, around a ship.
    Void,
}

/// A type of country, to find terrains when drawing maps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Landscape {
    /// Fields, woods and rivers.
    Europe,
    /// Sand and rocks.
    Desert,
    /// Heights and forests.
    Mountain,
    /// Coasts.
    Sea,
    /// Streets.
    Town,
    /// Jungle and paddies.
    Jungle,
    /// Other worlds, and ships.
    Space,
}

impl Landscape {
    /// All of them.
    pub const ALL: [Self; 7] = [
        Self::Europe,
        Self::Desert,
        Self::Mountain,
        Self::Sea,
        Self::Town,
        Self::Jungle,
        Self::Space,
    ];
}

/// What covers a hexagon.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    /// Shown to the player.
    pub name: Text,
    /// The letter that draws it in the map files.
    pub symbol: char,
    /// Main colour of its drawing: leaves, wheat, earth, tiles, or grass without a drawing.
    pub color: Color,
    /// What is drawn over the grass.
    pub drawing: Option<Drawing>,
    /// Where it is found. Everywhere by default.
    #[serde(default)]
    landscapes: Vec<Landscape>,
    /// Movement points spent to enter. 0: nobody can, only for water.
    pub movement: u8,
    /// The same for vehicles, 0 where they cannot go. As on foot by default.
    vehicles: Option<u8>,
    /// Protection against fire.
    pub cover: u8,
    /// Whether boats can run aground there, to put their passengers down.
    #[serde(default)]
    pub landing: bool,
    /// Whether it stops the line of sight.
    pub blocks_sight: bool,
    /// Who cannot go there, when it is not water. Its movement is then 0.
    pub closed: Option<Closed>,
}

/// Whom a terrain stops, whatever they spend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Closed {
    /// All but those who fly: lava, a crevasse.
    Ground,
    /// Everyone: a wall of a ship, the void around it.
    All,
}

/// Where a map is, when it is not on Earth. Only its look changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum World {
    /// The Moon: grey dust.
    Moon,
    /// Mars: rust.
    Mars,
    /// An asteroid: broken stone.
    Asteroid,
    /// A frozen moon.
    Ice,
    /// Basalt and lava.
    Fire,
    /// Giant mushrooms and green lagoons.
    Mauve,
    /// The planet of the insects.
    Hive,
    /// The decks of a ship of the Earth.
    Ship,
    /// The inside of a living ship.
    Nest,
}

impl World {
    /// All of them.
    pub const ALL: [Self; 9] = [
        Self::Moon,
        Self::Mars,
        Self::Asteroid,
        Self::Ice,
        Self::Fire,
        Self::Mauve,
        Self::Hive,
        Self::Ship,
        Self::Nest,
    ];

    /// Its name in the map files.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Moon => "moon",
            Self::Mars => "mars",
            Self::Asteroid => "asteroid",
            Self::Ice => "ice",
            Self::Fire => "fire",
            Self::Mauve => "mauve",
            Self::Hive => "hive",
            Self::Ship => "ship",
            Self::Nest => "nest",
        }
    }
}

impl Terrain {
    /// Whether it is found in a type of country.
    #[must_use]
    pub fn belongs(&self, landscape: Landscape) -> bool {
        self.landscapes.is_empty() || self.landscapes.contains(&landscape)
    }

    /// Movement points that a vehicle spends to enter, or `None` where it cannot go.
    #[must_use]
    pub fn vehicles(&self) -> Option<u8> {
        Some(self.vehicles.unwrap_or(self.movement)).filter(|points| *points > 0)
    }
}

/// The protection of a vehicle, in steps of about one centimetre of steel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armour {
    /// Against what comes from the front.
    pub front: u8,
    /// Against what comes from the sides and from behind.
    pub side: u8,
}

/// Which soldiers are drawn on a counter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Figures {
    /// Three riflemen.
    #[default]
    Squad,
    /// One running, one watching.
    Scouts,
    /// A machine gun and its crew.
    Gunners,
    /// A man lying, rifle aimed.
    Sniper,
    /// A mortar and its crew.
    Mortar,
    /// A gun behind its shield.
    Gun,
    /// A man standing, binoculars in hand.
    Leader,
    /// A man kneeling, a rocket launcher on his shoulder, and his loader.
    Rocket,
    /// A tank with a small turret.
    LightTank,
    /// A larger tank.
    Tank,
    /// An armoured car, on wheels.
    ArmouredCar,
    /// A truck with its cover.
    Truck,
    /// Wheels in front, tracks behind, and an open body.
    HalfTrack,
    /// A landing craft, its ramp in front.
    Barge,
    /// A larger one, with a tank on board.
    TankBarge,
    /// Light guns that look up.
    Flak,
    /// A helicopter.
    Helicopter,
    /// A warship: turrets, bridge and funnel.
    Ship,
    /// A man kneeling with a mine detector, and another one running.
    Engineers,
    /// A man alone, on his feet, with field glasses.
    Spy,
    /// A creature: its [`Model`] tells which one.
    Creature,
    /// Troops or a machine of the Earth to come, sculpted like the creatures: its [`Model`] tells
    /// which one. They follow the rules of men, vehicles and helicopters.
    Sculpted,
}

/// What the soldiers of a counter wear on their heads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Headgear {
    /// A plain round steel helmet.
    #[default]
    Helmet,
    /// A helmet that comes down over the ears and the neck.
    Stahlhelm,
    /// A helmet with a crest and a brim.
    Adrian,
    /// A shallow helmet with a wide flat brim.
    Brodie,
    /// A helmet a little flared at the bottom.
    Flared,
    /// A recent helmet, low over the ears.
    Modern,
    /// A hard sun hat with a sloping brim.
    Pith,
    /// A pointed straw hat.
    Conical,
    /// A soft hat with a wide brim.
    Bush,
    /// A flat woollen cap, rolled at the bottom.
    Pakol,
    /// A turban, one end hanging behind.
    Turban,
    /// A knitted cap.
    Cap,
    /// A round cap with a flat top and a visor.
    Kepi,
    /// A cap with a wide top and a visor.
    Peaked,
    /// A helmet with a plume of feathers.
    Plumed,
}

/// A particular drawing for a counter, in place of the plain one of its [`Figures`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Model {
    // Tanks.
    Somua,
    Panzer3,
    Panzer4,
    Panzer4Long,
    Panther,
    Tiger,
    Sherman,
    Firefly,
    M10,
    T34,
    Kv1,
    M14,
    Semovente,
    Cromwell,
    Churchill,
    M48,
    T54,
    T62,
    T72,
    Abrams,
    Leclerc,
    // Light tanks and tracked carriers.
    Hotchkiss,
    Panzer2,
    Stuart,
    T70,
    L3,
    Chaffee,
    Bmp,
    Bradley,
    M113,
    Carrier,
    // Half-tracks.
    Sdkfz251,
    /// A half-track with four machine guns that look up.
    M16,
    // Armoured cars.
    Panhard,
    Sdkfz222,
    M8,
    Ba64,
    Ab41,
    Daimler,
    Vab,
    Amx10,
    Humvee,
    Vbl,
    // Helicopters.
    Huey,
    /// The same, with rockets on its sides.
    Gunship,
    Mi8,
    Mi24,
    Apache,
    BlackHawk,
    Tigre,
    Cougar,
    // Creatures of the Swarm.
    Warrior,
    Runner,
    Spitter,
    Burrower,
    Flyer,
    Colossus,
    Matriarch,
    // The Earth to come.
    Exo,
    ExoLeader,
    Railgun,
    ExoFlamer,
    ScoutRobot,
    Mecha,
    HoverTank,
    Shuttle,
    ExoSniper,
    // Boats of the commandos.
    Zodiac,
    Etraco,
    Gazelle,
    // Guns.
    /// A short gun behind a tall shield.
    InfantryGun,
    /// A long gun on a split trail.
    LongGun,
    /// A field gun, its barrel raised.
    FieldGun,
    /// A howitzer in its pit, its barrel high.
    Howitzer,
    /// A tube on a tripod.
    Recoilless,
    // Light guns that look up.
    /// One long barrel on a carriage with four wheels.
    Bofors,
    /// A heavy machine gun on a tall tripod.
    Dshk,
    /// Four barrels and a radar on tracks.
    Shilka,
    // Weapons of the infantry.
    /// A machine gun on a tripod.
    Tripod,
    /// Short grenade launchers in the hands.
    Grenadiers,
    /// A very long rifle on a bipod.
    HeavyRifle,
    // Flamethrowers: the German one with a single tank, the American one with two.
    Flammenwerfer,
    FlameBottles,
    /// A tube with a fat head, fired from under the arm.
    Panzerfaust,
    /// A thin tube with a pointed rocket.
    Rpg,
    /// A missile on its firing post.
    Missile,
    /// A thick tube on the shoulder.
    Javelin,
    /// A tube on the shoulder that looks up.
    Stinger,
    // Ships.
    /// A longer warship, with more turrets.
    Cruiser,
}

/// What the strength of a unit counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Counted {
    /// Men, lost several at a time.
    #[default]
    Men,
    /// Guns or vehicles, lost one at a time.
    Weapons,
}

/// How hard a unit is to find: its chance to be spotted, in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stealth {
    /// At the beginning of each player turn, when an enemy could see it.
    pub quiet: u8,
    /// Each time it fires.
    pub firing: u8,
    /// The same as `quiet` where nothing gives cover. Without it, the unit does not hide there.
    pub open: Option<u8>,
}

/// How a weapon spreads its fire: what its firepower is divided by, against one, two or three units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "[f64; STACK_LIMIT]")]
pub struct Spread([u32; STACK_LIMIT]);

impl Spread {
    /// The divisor against `targets` units, in hundredths. Never less than 100.
    #[must_use]
    pub fn hundredths(self, targets: usize) -> u32 {
        self.0[targets.clamp(1, STACK_LIMIT) - 1]
    }
}

impl TryFrom<[f64; STACK_LIMIT]> for Spread {
    type Error = String;

    fn try_from(divisors: [f64; STACK_LIMIT]) -> Result<Self, String> {
        match divisors.iter().find(|divisor| !(1.0..=100.0).contains(*divisor)) {
            Some(wrong) => Err(format!(
                "diviseur {wrong} : attendu de 1 à 100 / from 1 to 100 expected"
            )),
            None => Ok(Self(divisors.map(|divisor| (divisor * 100.0).round() as u32))),
        }
    }
}

/// A type of unit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    /// Shown to the player.
    pub name: Text,
    /// Key of its nation.
    pub nation: String,
    /// Key of its weapon, in `fire.toml`.
    pub weapon: String,
    /// Men at the start, or weapons.
    pub strength: u8,
    /// What `strength` counts.
    #[serde(default)]
    pub counted: Counted,
    /// Firepower at full strength.
    pub fire: u8,
    /// Range, in hexagons.
    pub range: u8,
    /// Morale, from 1 to 10.
    pub morale: u8,
    /// Movement points per turn.
    pub movement: u8,
    /// Whether it is trained to find the enemy.
    #[serde(default)]
    pub reconnaissance: bool,
    /// Shots per player turn with one man left, two, and so on. One by default.
    #[serde(default)]
    pub shots: Vec<u8>,
    /// Whether it aims at a single unit, that no cover protects once it has fired.
    #[serde(default)]
    pub precise: bool,
    /// The most men a hit can cost, instead of following the fire received.
    pub worst: Option<u8>,
    /// Whether it fires over obstacles, at what a comrade sees.
    #[serde(default)]
    pub indirect: bool,
    /// Nearest range it can fire at, in hexagons.
    #[serde(default)]
    pub nearest: u8,
    /// Whether it needs time to be set up: it does not fire in a turn when it has moved.
    #[serde(default)]
    pub heavy: bool,
    /// Whether cover only protects half as well from it.
    #[serde(default)]
    pub piercing: bool,
    /// Whether it throws fire, that no cover stops.
    #[serde(default)]
    pub flames: bool,
    /// For vehicles: their protection.
    pub armour: Option<Armour>,
    /// The armour that its fire goes through half of the time. 0: it does nothing to vehicles.
    #[serde(default)]
    pub pierce: u8,
    /// For vehicles: how many units on foot, or guns, it can carry.
    #[serde(default)]
    pub carries: u8,
    /// For vehicles: whether it sails. It only goes on deep water, and aground where it can land.
    #[serde(default)]
    pub boat: bool,
    /// The colour of its berets, drawn on its counter in place of the helmets.
    #[serde(default)]
    pub beret: Option<Color>,
    /// Whether it sees far at night, with goggles or thermal sights.
    #[serde(default)]
    pub night_vision: bool,
    /// For vehicles: whether it flies over everything. It only takes and lands units in clearings.
    #[serde(default)]
    pub flies: bool,
    /// For boats: whether it also carries vehicles.
    #[serde(default)]
    pub ferry: bool,
    /// For boats: whether it is made of rubber. It runs aground on any bank, and swimmers can hide it
    /// under the water.
    #[serde(default)]
    pub inflatable: bool,
    /// What the shell of a creature stops, in percent, of the fire of weapons that pierce nothing.
    #[serde(default)]
    pub carapace: u8,
    /// Whether it crosses deep water by swimming.
    #[serde(default)]
    pub swims: bool,
    /// Whether it finds mines and clears obstacles.
    #[serde(default)]
    pub engineer: bool,
    /// Explosives and materials: each thing built or blown up takes one.
    #[serde(default)]
    pub charges: u8,
    /// Whether it fires at the aircraft that come near.
    pub flak: Option<Flak>,
    /// Whether it helps the units around to rally.
    #[serde(default)]
    pub leader: bool,
    /// Whether it passes for a civilian: it takes no objective, and joins no team.
    #[serde(default)]
    pub civilian: bool,
    /// Whether it can hide, where the terrain gives cover.
    pub stealth: Option<Stealth>,
    /// The soldiers on its counter.
    #[serde(default)]
    pub figures: Figures,
    /// A particular drawing of these figures: this tank, this gun.
    pub model: Option<Model>,
    /// What its soldiers wear on their heads, when it is not what their nation wears.
    pub headgear: Option<Headgear>,
    /// Colour of its uniform, when it is not the one of its nation.
    pub uniform: Option<Color>,
}

/// What a unit does to the enemy aircraft that come near.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flak {
    /// How far from it they can strike without a risk, in hexagons.
    pub range: u8,
    /// Its chance to shoot one down, in percent.
    pub chance: u8,
}

/// A type of aircraft. It is never on the map: it strikes where it is sent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aircraft {
    /// Shown to the player.
    pub name: Text,
    /// Firepower, on each unit of the hexagon.
    pub fire: u8,
    /// The armour that it goes through half of the time. 0: it does nothing to vehicles.
    #[serde(default)]
    pub pierce: u8,
    /// Its chance to strike next door, in percent.
    pub drift: u8,
    /// How many hexagons it hits in a row: one for a fighter, more for a bomber.
    #[serde(default = "one")]
    pub hexes: u8,
    /// Whether no cover protects from it.
    #[serde(default)]
    pub napalm: bool,
    /// What it is, for the drawing. Nothing shoots down a strike from orbit.
    #[serde(default)]
    pub craft: Craft,
    /// Key of the extension it comes from.
    #[serde(skip)]
    pub era: Option<String>,
}

/// What strikes from above.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Craft {
    /// An aircraft.
    #[default]
    Plane,
    /// A fighter that comes down from space.
    Spaceship,
    /// A shot from a ship in orbit: nothing flies over the map.
    Orbit,
}

/// Who gives the orders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    /// A player.
    Human,
    /// The program.
    Computer,
}

/// Units of one type and where they start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    /// Key of the unit type.
    pub unit: String,
    /// One position per unit, such as `C4`.
    pub at: Vec<String>,
    /// The turn when they arrive, at the beginning of the player turn of their side. 1: they are
    /// there from the start.
    #[serde(default = "first_turn")]
    pub turn: u32,
    /// Whether they start in a vehicle of the same hexagon. At sea, they always do.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aboard: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // as serde asks
const fn is_zero(count: &u8) -> bool {
    *count == 0
}

#[allow(clippy::trivially_copy_pass_by_ref)] // as serde asks
const fn no_turn(turns: &u32) -> bool {
    *turns == 0
}

const fn first_turn() -> u32 {
    1
}

/// Aircraft that a side can call, once each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirSupport {
    /// Key of the aircraft type.
    pub aircraft: String,
    /// How many there are.
    #[serde(default = "one")]
    pub count: u8,
    /// The first turn when they can come.
    #[serde(default = "first_turn")]
    pub turn: u32,
}

const fn one() -> u8 {
    1
}

/// What slows the enemy down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Obstacle {
    /// Barbed wire, seen by everyone.
    Wire,
    /// Mines, that the enemy has to find.
    Mines,
    /// Trenches and sandbags: cover for whoever is there.
    Shelter,
    /// The entrance of a tunnel, that the enemy has to find. It leads to the others.
    Tunnel,
    /// A trap for men on foot, that the enemy has to find. It only works once.
    Trap,
}

/// Obstacles laid before the battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laid {
    /// What they are.
    pub kind: Obstacle,
    /// Their positions, such as `C4`.
    pub at: Vec<String>,
}

/// A side of a scenario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioSide {
    /// Shown to the player.
    pub name: Text,
    /// Key of its nation.
    pub nation: String,
    /// Sides with the same number are allies.
    pub team: u8,
    /// Who gives the orders.
    pub control: Control,
    /// Flares it can fire at night.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub flares: u8,
    /// Units at the start, and reinforcements.
    pub units: Vec<Placement>,
    /// Aircraft it can call.
    #[serde(default)]
    pub air: Vec<AirSupport>,
    /// Obstacles it has laid.
    #[serde(default)]
    pub works: Vec<Laid>,
}

/// A hexagon to hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    /// Shown to the player.
    pub name: Text,
    /// Position, such as `C4`.
    pub at: String,
}

/// A battle: a map, sides in playing order, objectives and a length.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// Shown to the player.
    pub name: Text,
    /// Introduces the battle.
    pub briefing: Text,
    /// Key of the map: its file name without `.toml`.
    pub map: String,
    /// Number of turns.
    pub turns: u32,
    /// How many of them are at night, from the first one.
    #[serde(default, skip_serializing_if = "no_turn")]
    pub night: u32,
    /// The team that must hold every objective at the end. Otherwise its enemies win.
    pub attacker: u8,
    /// Sides, in playing order.
    pub sides: Vec<ScenarioSide>,
    /// Hexagons to hold.
    pub objectives: Vec<Objective>,
}

/// Battles to win one after the other.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    /// Shown to the player.
    pub name: Text,
    /// Introduces the campaign.
    pub briefing: Text,
    /// When it begins, to show campaigns in order. The last ones have none.
    pub year: Option<u16>,
    /// Keys of the scenarios, in order.
    pub battles: Vec<String>,
}

/// A map as written in its file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MapFile {
    name: Text,
    grid: String,
    /// How high each hexagon is. Flat by default.
    heights: Option<String>,
    /// Dust instead of grass, and houses of earth.
    #[serde(default)]
    arid: bool,
    /// Another world than the Earth.
    world: Option<World>,
}

impl MapFile {
    fn into_map(
        self,
        symbols: &HashMap<char, String>,
        terrains: &BTreeMap<String, Terrain>,
    ) -> Result<Map, Vec<Text>> {
        let mut map = Map::parse(self.name, &self.grid, symbols)?;
        if let Some(heights) = self.heights {
            map.raise(&heights)?;
        }
        map.arid = self.arid;
        map.world = self.world;
        map.survey(terrains);
        Ok(map)
    }
}

/// Everything the data folder holds, checked. Keys are the names used in the files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameData {
    /// Nations.
    pub nations: BTreeMap<String, Nation>,
    /// Terrains.
    pub terrains: BTreeMap<String, Terrain>,
    /// How each weapon spreads its fire.
    pub fire: BTreeMap<String, Spread>,
    /// Unit types.
    pub units: BTreeMap<String, Unit>,
    /// Aircraft types.
    pub aircraft: BTreeMap<String, Aircraft>,
    /// The extensions found.
    pub eras: BTreeMap<String, Era>,
    /// Maps.
    pub maps: BTreeMap<String, Map>,
    /// Scenarios.
    pub scenarios: BTreeMap<String, Scenario>,
    /// Campaigns.
    pub campaigns: BTreeMap<String, Campaign>,
}

impl Unit {
    /// Whether it is a vehicle: it has armour, looks one way, and cannot go everywhere.
    #[must_use]
    pub const fn is_vehicle(&self) -> bool {
        self.armour.is_some()
    }

    /// Whether it never fires and only fights in close combat.
    #[must_use]
    pub const fn has_claws(&self) -> bool {
        self.range == 0 && self.fire > 0
    }

    /// The part of its fire, in percent, that hurts `target`, hit in front or not.
    #[must_use]
    pub fn effect(&self, target: &Self, front: bool) -> u32 {
        let Some(armour) = target.armour else {
            return if self.pierce == 0 {
                100u32.saturating_sub(target.carapace.into())
            } else {
                100
            };
        };
        pierced(self.pierce, if front { armour.front } else { armour.side })
    }

    /// Shots per player turn with `left` men.
    #[must_use]
    pub fn shots(&self, left: u8) -> u8 {
        let rank = usize::from(left).clamp(1, self.shots.len().max(1)) - 1;
        self.shots.get(rank).copied().unwrap_or(1)
    }
}

/// The chance to go through some armour, in percent.
pub(crate) fn pierced(pierce: u8, armour: u8) -> u32 {
    if armour == 0 {
        // Sheet metal: any bullet will do.
        return 100;
    }
    if pierce == 0 {
        return 0;
    }
    let chance = 50 + 20 * (i32::from(pierce) - i32::from(armour));
    chance.clamp(0, 95).unsigned_abs()
}

impl GameData {
    /// Reads and checks a data folder.
    ///
    /// # Errors
    /// Every problem found: missing or unreadable files, then mistakes in their content.
    pub fn load(folder: &Path) -> Result<Self, Vec<Problem>> {
        let mut problems = Problems::default();
        let mut files = BTreeMap::new();
        let mut names: Vec<String> = ["nations.toml", "terrains.toml", "fire.toml", "units.toml"]
            .map(String::from)
            .into();
        // Aircraft and campaigns are optional.
        if folder.join(AIRCRAFT).is_file() {
            names.push(AIRCRAFT.into());
        }
        let campaigns = folder.join("campaigns").is_dir().then_some("campaigns");
        for subfolder in ["maps", "scenarios"].into_iter().chain(campaigns) {
            match toml_files(&folder.join(subfolder)) {
                Ok(found) => names.extend(found.into_iter().map(|name| format!("{subfolder}/{name}"))),
                Err(error) => problems.add(
                    subfolder,
                    said!(
                        "dossier illisible ({error})",
                        "this folder cannot be read ({error})"
                    ),
                ),
            }
        }
        let extensions = folder.join(EXTENSIONS);
        for era in subfolders(&extensions) {
            for part in ["", "maps", "scenarios", "campaigns"] {
                let inside = extensions.join(&era).join(part);
                if inside.is_dir() {
                    let part = if part.is_empty() {
                        String::new()
                    } else {
                        format!("{part}/")
                    };
                    match toml_files(&inside) {
                        Ok(found) => names.extend(
                            found
                                .into_iter()
                                .map(|name| format!("{EXTENSIONS}/{era}/{part}{name}")),
                        ),
                        Err(error) => problems.add(
                            &era,
                            said!(
                                "dossier illisible ({error})",
                                "this folder cannot be read ({error})"
                            ),
                        ),
                    }
                }
            }
        }
        for name in names {
            match fs::read_to_string(folder.join(&name)) {
                Ok(text) => {
                    files.insert(name, text);
                }
                Err(error) => problems.add(
                    &name,
                    said!(
                        "fichier illisible ({error})",
                        "this file cannot be read ({error})"
                    ),
                ),
            }
        }
        if problems.0.is_empty() {
            Self::parse(&files)
        } else {
            Err(problems.0)
        }
    }

    /// Checks files already read: path inside the data folder, then content.
    ///
    /// # Errors
    /// Every problem found.
    pub fn parse(files: &BTreeMap<String, String>) -> Result<Self, Vec<Problem>> {
        let mut problems = Problems::default();
        let mut nations: BTreeMap<String, Nation> = problems.table(files, "nations.toml");
        let mut terrains = problems.table(files, "terrains.toml");
        let mut fire = problems.table(files, "fire.toml");
        let mut units = problems.table(files, "units.toml");
        let mut aircraft = if files.contains_key(AIRCRAFT) {
            problems.table(files, AIRCRAFT)
        } else {
            BTreeMap::new()
        };
        let mut map_files: BTreeMap<String, MapFile> = problems.folder(files, "maps/");
        let mut scenarios = problems.folder(files, "scenarios/");
        let mut campaigns: BTreeMap<String, Campaign> = problems.folder(files, "campaigns/");
        let mut eras: BTreeMap<String, Era> = BTreeMap::new();
        for path in files.keys() {
            let inside = path
                .strip_prefix(EXTENSIONS)
                .and_then(|path| path.strip_prefix('/'));
            let Some((key, _)) = inside.and_then(|path| path.split_once('/')) else {
                continue;
            };
            if eras.contains_key(key) {
                continue;
            }
            let from = format!("{EXTENSIONS}/{key}/");
            let Some(era) = files
                .get(&format!("{from}{EXTENSION}"))
                .and_then(|text| problems.read(&format!("{from}{EXTENSION}"), text))
            else {
                // Said once, whatever the number of files.
                if problems.0.iter().all(|problem| !problem.file.starts_with(&from)) {
                    problems.add(
                        &format!("{from}{EXTENSION}"),
                        said!("fichier absent", "missing file"),
                    );
                }
                continue;
            };
            eras.insert(key.to_owned(), era);
            let mut own = BTreeMap::new();
            problems.join(files, &format!("{from}nations.toml"), &mut own);
            for nation in own.values_mut() {
                let nation: &mut Nation = nation;
                nation.era = Some(key.to_owned());
            }
            problems.merge(&format!("{from}nations.toml"), own, &mut nations);
            problems.join(files, &format!("{from}terrains.toml"), &mut terrains);
            problems.join(files, &format!("{from}fire.toml"), &mut fire);
            problems.join(files, &format!("{from}units.toml"), &mut units);
            let mut own = BTreeMap::new();
            problems.join(files, &format!("{from}{AIRCRAFT}"), &mut own);
            for plane in own.values_mut() {
                let plane: &mut Aircraft = plane;
                plane.era = Some(key.to_owned());
            }
            problems.merge(&format!("{from}{AIRCRAFT}"), own, &mut aircraft);
            let found = problems.folder(files, &format!("{from}maps/"));
            problems.merge(&format!("{from}maps"), found, &mut map_files);
            let found = problems.folder(files, &format!("{from}scenarios/"));
            problems.merge(&format!("{from}scenarios"), found, &mut scenarios);
            let found = problems.folder(files, &format!("{from}campaigns/"));
            problems.merge(&format!("{from}campaigns"), found, &mut campaigns);
        }
        // A file that cannot be read would make every reference to it look wrong.
        if !problems.0.is_empty() {
            return Err(problems.0);
        }

        let symbols = check_terrains(&terrains, &mut problems);
        // Same reason: maps are only read with sound terrains.
        let map_files = if problems.0.is_empty() {
            map_files
        } else {
            BTreeMap::new()
        };
        for (key, era) in &eras {
            if let Some(against) = era
                .against
                .as_ref()
                .filter(|against| !nations.contains_key(*against))
            {
                problems.add(
                    &format!("{EXTENSIONS}/{key}/{EXTENSION}"),
                    said!(
                        "against : nation « {against} » inconnue",
                        "against: unknown nation '{against}'"
                    ),
                );
            }
        }
        check_units(&units, &nations, &fire, &mut problems);
        let mut maps = BTreeMap::new();
        for (key, file) in map_files {
            match file.into_map(&symbols, &terrains) {
                Ok(map) => {
                    maps.insert(key, map);
                }
                Err(messages) => {
                    for message in messages {
                        problems.add(&format!("maps/{key}.toml"), message);
                    }
                }
            }
        }
        // Same reason: scenarios are only checked against sound maps and units.
        if !problems.0.is_empty() {
            return Err(problems.0);
        }

        let data = Self {
            nations,
            terrains,
            fire,
            units,
            aircraft,
            eras,
            maps,
            scenarios,
            campaigns,
        };
        for (key, campaign) in &data.campaigns {
            let file = format!("campaigns/{key}.toml");
            if campaign.battles.is_empty() {
                problems.add(
                    &file,
                    said!("il faut au moins une bataille", "at least one battle is needed"),
                );
            }
            for battle in &campaign.battles {
                match data.scenarios.get(battle) {
                    None => problems.add(
                        &file,
                        said!("scénario « {battle} » inconnu", "unknown scenario '{battle}'"),
                    ),
                    Some(scenario) if scenario.sides.iter().all(|side| side.control != Control::Human) => {
                        problems.add(
                            &file,
                            said!(
                                "scénario « {battle} » : aucun camp pour le joueur",
                                "scenario '{battle}': no side for the player"
                            ),
                        );
                    }
                    Some(_) => {}
                }
            }
        }
        for (key, scenario) in &data.scenarios {
            for message in data.scenario_problems(scenario) {
                problems.add(&format!("scenarios/{key}.toml"), message);
            }
        }
        if problems.0.is_empty() {
            Ok(data)
        } else {
            Err(problems.0)
        }
    }

    /// The extension that a scenario belongs to: that of its sides, or [`MIXED`] when they do not
    /// come from the same war. An extension with an enemy `against` it keeps all its battles.
    #[must_use]
    pub fn era(&self, scenario: &Scenario) -> Option<&str> {
        let nations = scenario.sides.iter();
        let mut eras = nations.filter_map(|side| Some(self.nations.get(&side.nation)?.era.as_deref()));
        let invaders = eras
            .clone()
            .flatten()
            .find(|era| self.eras.get(*era).is_some_and(|era| era.against.is_some()));
        if invaders.is_some() {
            return invaders;
        }
        let first = eras.next()?;
        if self.eras.contains_key(MIXED) && eras.any(|era| era != first) {
            return Some(MIXED);
        }
        first
    }

    /// Reads a map file from another folder, with the terrains of this one.
    ///
    /// # Errors
    /// Every mistake found.
    pub fn read_map(&self, text: &str) -> Result<Map, Vec<Text>> {
        let file: MapFile = toml::from_str(text).map_err(|error| vec![Text::new(error.to_string())])?;
        let symbols = self.terrains.iter();
        let symbols = symbols
            .map(|(key, terrain)| (terrain.symbol, key.clone()))
            .collect();
        file.into_map(&symbols, &self.terrains)
    }

    /// Every mistake in a scenario, for its author.
    #[must_use]
    pub fn scenario_problems(&self, scenario: &Scenario) -> Vec<Text> {
        let mut messages = Vec::new();
        if scenario.turns == 0 {
            messages.push(said!(
                "turns : il faut au moins un tour",
                "turns: at least one turn is needed"
            ));
        }
        if !(2..=4).contains(&scenario.sides.len()) {
            messages.push(said!(
                "{} camp(s) : il en faut de 2 à 4",
                "{} side(s): between 2 and 4 are needed",
                scenario.sides.len()
            ));
        }
        if scenario
            .sides
            .iter()
            .all(|side| side.team == scenario.sides[0].team)
        {
            messages.push(said!(
                "tous les camps sont dans la même équipe : il faut des adversaires",
                "every side is in the same team: there must be opponents"
            ));
        }
        if scenario.sides.iter().all(|side| side.team != scenario.attacker) {
            messages.push(said!(
                "attacker : aucun camp dans l'équipe {}",
                "attacker: no side in team {}",
                scenario.attacker
            ));
        }
        if scenario.objectives.is_empty() {
            messages.push(said!(
                "il faut au moins un objectif",
                "at least one objective is needed"
            ));
        }
        let Some(map) = self.maps.get(&scenario.map) else {
            messages.push(said!("carte « {} » inconnue", "unknown map '{}'", scenario.map));
            return messages;
        };

        // Reinforcements only have to fit with those of their turn: the others will have moved.
        let mut occupied: HashMap<_, (u8, usize)> = HashMap::new();
        let mut berths: HashMap<_, Berths> = HashMap::new();
        for (number, side) in scenario.sides.iter().enumerate() {
            for placement in &side.units {
                let Some(boat) = self.units.get(&placement.unit).filter(|unit| unit.carries > 0) else {
                    continue;
                };
                for hex in placement
                    .at
                    .iter()
                    .filter_map(|position| parse_position(position))
                {
                    let there = berths.entry((hex, placement.turn, number)).or_default();
                    there.add(0, boat);
                }
            }
        }
        for (number, side) in scenario.sides.iter().enumerate() {
            let name = side.name.french();
            if !self.nations.contains_key(&side.nation) {
                messages.push(said!(
                    "{name} : nation « {} » inconnue",
                    "{name}: unknown nation '{}'",
                    side.nation
                ));
            }
            if side
                .units
                .iter()
                .all(|placement| placement.at.is_empty() || placement.turn > 1)
            {
                messages.push(said!(
                    "{name} : aucune unité au premier tour",
                    "{name}: no unit on the first turn"
                ));
            }
            for air in &side.air {
                if !self.aircraft.contains_key(&air.aircraft) {
                    messages.push(said!(
                        "{name} : avion « {} » inconnu",
                        "{name}: unknown aircraft '{}'",
                        air.aircraft
                    ));
                }
                if air.count == 0 || !(1..=scenario.turns.max(1)).contains(&air.turn) {
                    messages.push(said!(
                        "{name} : « {} » ne viendrait jamais, vérifier count et turn",
                        "{name}: '{}' would never come, check count and turn",
                        air.aircraft
                    ));
                }
            }
            let mut laid = Vec::new();
            for works in &side.works {
                for position in &works.at {
                    match position_on(map, position) {
                        Err(message) => {
                            messages.push(message.after(&said!("{name}, obstacle : ", "{name}, obstacle: ")))
                        }
                        Ok(hex) => {
                            if map.ground(hex).is_some_and(|ground| ground.foot.is_none()) {
                                messages.push(if map.ground(hex).is_some_and(|ground| ground.is_deep()) {
                                    said!(
                                        "{name} : obstacle dans l'eau en {position}",
                                        "{name}: obstacle in the water at {position}"
                                    )
                                } else {
                                    said!(
                                        "{name} : aucun obstacle ne tient en {position}",
                                        "{name}: no obstacle can stand at {position}"
                                    )
                                });
                            }
                            if laid.contains(&(hex, works.kind)) {
                                messages.push(said!(
                                    "{name} : obstacle posé deux fois en {position}",
                                    "{name}: obstacle laid twice at {position}"
                                ));
                            }
                            laid.push((hex, works.kind));
                        }
                    }
                }
            }
            for placement in &side.units {
                if !(1..=scenario.turns.max(1)).contains(&placement.turn) {
                    messages.push(said!(
                        "{name} : « {} » arrive au tour {}, la bataille va du tour 1 au tour {}",
                        "{name}: '{}' arrives on turn {}, the battle goes from turn 1 to turn {}",
                        placement.unit,
                        placement.turn,
                        scenario.turns
                    ));
                }
                match self.units.get(&placement.unit) {
                    None => messages.push(said!(
                        "{name} : unité « {} » inconnue",
                        "{name}: unknown unit '{}'",
                        placement.unit
                    )),
                    Some(unit) if unit.nation != side.nation => messages.push(said!(
                        "{name} : l'unité « {} » appartient à la nation « {} »",
                        "{name}: the unit '{}' belongs to the nation '{}'",
                        placement.unit,
                        unit.nation
                    )),
                    Some(_) => {}
                }
                for position in &placement.at {
                    match position_on(map, position) {
                        Err(message) => messages.push(message.after(&said!("{name} : ", "{name}: "))),
                        Ok(hex) => {
                            let unit = self.units.get(&placement.unit);
                            let boat = unit.is_some_and(|unit| unit.boat);
                            let sea = map.ground(hex).is_some_and(|ground| ground.is_deep());
                            if boat
                                && map.ground(hex).is_some_and(|ground| {
                                    unit.is_some_and(|unit| ground.sail(unit).is_none())
                                })
                            {
                                messages.push(said!(
                                    "{name} : un navire ne va que sur l'eau, et une barge aussi sur la plage : pas en {position}", "{name}: a ship only goes on water, and a landing craft on the beach too: not at {position}"
                                ));
                            }
                            let closed = map.ground(hex).and_then(|ground| ground.closed);
                            let above = unit.is_some_and(|unit| unit.flies);
                            if closed.is_some() && !(above && closed == Some(Closed::Ground)) {
                                messages.push(said!(
                                    "{name} : personne ne peut être en {position}",
                                    "{name}: nobody can be at {position}"
                                ));
                                continue;
                            }
                            // At sea, they come aboard a boat.
                            let mut aboard = || {
                                let there = berths.get_mut(&(hex, placement.turn, number))?;
                                there.take(unit?)
                            };
                            let flies = unit.is_some_and(|unit| unit.flies);
                            if placement.aboard && !sea && aboard().is_none() {
                                messages.push(said!(
                                    "{name} : en {position}, aucun véhicule n'a de place à bord",
                                    "{name}: at {position}, no vehicle has room on board"
                                ));
                            }
                            let swims = unit.is_some_and(|unit| unit.swims);
                            if sea && !boat && !flies && aboard().is_none() && !swims {
                                messages.push(said!(
                                    "{name} : {position} est dans l'eau, il faut d'abord une barge avec de la place", "{name}: {position} is in the water, a landing craft with room is needed first"
                                ));
                            }
                            let vehicle = !boat && !flies && !sea && unit.is_some_and(Unit::is_vehicle);
                            if vehicle && map.ground(hex).is_some_and(|ground| ground.vehicles.is_none()) {
                                messages.push(said!(
                                    "{name} : aucun véhicule ne peut être en {position}",
                                    "{name}: no vehicle can be at {position}"
                                ));
                            }
                            let (team, pile) =
                                occupied.entry((hex, placement.turn)).or_insert((side.team, 0));
                            *pile += 1;
                            if *team != side.team {
                                messages.push(said!(
                                    "{name} : {position} est déjà occupé par un ennemi",
                                    "{name}: {position} is already held by an enemy"
                                ));
                            } else if *pile > STACK_LIMIT {
                                messages.push(said!(
                                    "{name} : {position} porte plus de {STACK_LIMIT} unités",
                                    "{name}: {position} holds more than {STACK_LIMIT} units"
                                ));
                            }
                        }
                    }
                }
            }
        }
        for objective in &scenario.objectives {
            let name = objective.name.french();
            match position_on(map, &objective.at) {
                Err(message) => {
                    messages.push(message.after(&said!("objectif « {name} » : ", "objective '{name}': ")))
                }
                Ok(hex) if map.ground(hex).is_some_and(|ground| ground.foot.is_none()) => {
                    messages.push(if map.ground(hex).is_some_and(|ground| ground.is_deep()) {
                        said!(
                            "objectif « {name} » : {} est dans l'eau",
                            "objective '{name}': {} is in the water",
                            objective.at
                        )
                    } else {
                        said!(
                            "objectif « {name} » : personne ne peut tenir {}",
                            "objective '{name}': nobody can hold {}",
                            objective.at
                        )
                    });
                }
                Ok(_) => {}
            }
        }
        messages
    }
}

fn position_on(map: &Map, position: &str) -> Result<crate::hex::Hex, Text> {
    let hex = parse_position(position).ok_or_else(|| {
        said!(
            "position « {position} » mal écrite : attendu une colonne et une ligne, comme C4",
            "'{position}' is not a position: a column and a row are expected, like C4"
        )
    })?;
    if map.terrain(hex).is_none() {
        return Err(said!(
            "position {position} hors de la carte",
            "position {position} is outside the map"
        ));
    }
    Ok(hex)
}

fn check_terrains(terrains: &BTreeMap<String, Terrain>, problems: &mut Problems) -> HashMap<char, String> {
    let mut symbols: HashMap<char, String> = HashMap::new();
    for (key, terrain) in terrains {
        if terrain.symbol.is_whitespace() {
            problems.add(
                "terrains.toml",
                said!(
                    "{key} : le symbole ne peut pas être un espace",
                    "{key}: the symbol cannot be a space"
                ),
            );
        }
        let open = terrain.closed.is_none();
        if (terrain.movement == 0) == open && (!open || terrain.drawing != Some(Drawing::Water)) {
            problems.add(
                "terrains.toml",
                said!(
                    "{key} : movement doit valoir au moins 1, ou 0 si closed est donné",
                    "{key}: movement must be at least 1, or 0 when closed is given"
                ),
            );
        }
        if let Some(other) = symbols.insert(terrain.symbol, key.clone()) {
            problems.add(
                "terrains.toml",
                said!(
                    "{other} et {key} ont le même symbole « {} »",
                    "{other} and {key} have the same symbol '{}'",
                    terrain.symbol
                ),
            );
        }
    }
    symbols
}

fn check_units(
    units: &BTreeMap<String, Unit>,
    nations: &BTreeMap<String, Nation>,
    fire: &BTreeMap<String, Spread>,
    problems: &mut Problems,
) {
    for (key, unit) in units {
        if !nations.contains_key(&unit.nation) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : nation « {} » inconnue",
                    "{key}: unknown nation '{}'",
                    unit.nation
                ),
            );
        }
        if !fire.contains_key(&unit.weapon) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : arme « {} » inconnue",
                    "{key}: unknown weapon '{}'",
                    unit.weapon
                ),
            );
        }
        if unit.strength == 0 {
            problems.add(
                "units.toml",
                said!(
                    "{key} : strength doit valoir au moins 1",
                    "{key}: strength must be at least 1"
                ),
            );
        }
        if unit.nearest > unit.range {
            problems.add(
                "units.toml",
                said!(
                    "{key} : nearest dépasse range, elle ne tirerait jamais",
                    "{key}: nearest is more than range, it would never fire"
                ),
            );
        }
        if unit.carries > 0 && (!unit.is_vehicle() || usize::from(unit.carries) >= STACK_LIMIT) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : carries est réservé aux véhicules, et vaut {} au plus",
                    "{key}: carries is only for vehicles, and at most {}",
                    STACK_LIMIT - 1
                ),
            );
        }
        if unit.flak.is_some_and(|flak| flak.chance > 100) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : flak, chance dépasse 100",
                    "{key}: flak, chance is more than 100"
                ),
            );
        }
        if unit.ferry && (!unit.boat || unit.carries == 0) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : ferry demande boat et carries",
                    "{key}: ferry needs boat and carries"
                ),
            );
        }
        if unit.inflatable && (!unit.boat || unit.carries == 0) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : inflatable demande boat et carries",
                    "{key}: inflatable needs boat and carries"
                ),
            );
        }
        if unit.carapace > 0 && (unit.is_vehicle() || unit.carapace > 90) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : carapace est pour les unités à pied, et vaut 90 au plus",
                    "{key}: carapace is for units on foot, and at most 90"
                ),
            );
        }
        if unit.swims && unit.is_vehicle() {
            problems.add(
                "units.toml",
                said!(
                    "{key} : swims est pour les unités à pied",
                    "{key}: swims is for units on foot"
                ),
            );
        }
        if unit.flies && (!unit.is_vehicle() || unit.boat) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : flies demande armour, sans boat",
                    "{key}: flies needs armour, without boat"
                ),
            );
        }
        if !(1..=10).contains(&unit.morale) {
            problems.add(
                "units.toml",
                said!(
                    "{key} : morale vaut {}, attendu de 1 à 10",
                    "{key}: morale is {}, between 1 and 10 expected",
                    unit.morale
                ),
            );
        }
    }
}

/// The folders inside another one, if there is one.
fn subfolders(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let folders = entries.filter(|entry| entry.path().is_dir());
    let mut names: Vec<String> = folders
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort();
    names
}

fn toml_files(folder: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        // Hidden files: macOS leaves some next to the real ones on shared disks.
        if name.ends_with(".toml") && !name.starts_with('.') {
            names.push(name);
        }
    }
    Ok(names)
}

#[derive(Default)]
struct Problems(Vec<Problem>);

impl Problems {
    fn add(&mut self, file: &str, message: Text) {
        self.0.push(Problem {
            file: file.into(),
            message,
        });
    }

    fn table<T: DeserializeOwned>(
        &mut self,
        files: &BTreeMap<String, String>,
        name: &str,
    ) -> BTreeMap<String, T> {
        let Some(text) = files.get(name) else {
            self.add(name, said!("fichier absent", "missing file"));
            return BTreeMap::new();
        };
        self.read(name, text).unwrap_or_default()
    }

    /// Adds a table of an extension, if it has one, to that of the game.
    fn join<T: DeserializeOwned>(
        &mut self,
        files: &BTreeMap<String, String>,
        name: &str,
        all: &mut BTreeMap<String, T>,
    ) {
        if files.contains_key(name) {
            let own = self.table(files, name);
            self.merge(name, own, all);
        }
    }

    /// Adds things of an extension to those of the game. Nothing can be replaced.
    fn merge<T>(&mut self, name: &str, own: BTreeMap<String, T>, all: &mut BTreeMap<String, T>) {
        for (key, value) in own {
            match all.entry(key) {
                Entry::Occupied(known) => {
                    self.add(
                        name,
                        said!(
                            "{} existe déjà dans le jeu",
                            "{} is already in the game",
                            known.key()
                        ),
                    );
                }
                Entry::Vacant(free) => {
                    free.insert(value);
                }
            }
        }
    }

    /// The files of a folder, by name without `.toml`.
    fn folder<T: DeserializeOwned>(
        &mut self,
        files: &BTreeMap<String, String>,
        folder: &str,
    ) -> BTreeMap<String, T> {
        let mut found = BTreeMap::new();
        for (path, text) in files {
            if let Some(key) = path
                .strip_prefix(folder)
                .and_then(|name| name.strip_suffix(".toml"))
                && let Some(value) = self.read(path, text)
            {
                found.insert(key.to_owned(), value);
            }
        }
        found
    }

    fn read<T: DeserializeOwned>(&mut self, name: &str, text: &str) -> Option<T> {
        toml::from_str(text)
            .map_err(|error| self.add(name, Text::new(error.to_string())))
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [&str; 6] = [
        "fire.toml",
        "nations.toml",
        "terrains.toml",
        "units.toml",
        "maps/farm.toml",
        "scenarios/farm.toml",
    ];

    fn folder() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data")
    }

    fn files() -> BTreeMap<String, String> {
        FILES
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    fs::read_to_string(folder().join(name)).expect(name),
                )
            })
            .collect()
    }

    /// Every TOML file under a folder, with its text.
    fn written(folder: &Path, found: &mut Vec<(String, String)>) {
        let mut entries: Vec<_> = fs::read_dir(folder).expect("folder").flatten().collect();
        entries.sort_by_key(fs::DirEntry::path);
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                written(&path, found);
            } else if path.extension().is_some_and(|end| end == "toml") {
                let text = fs::read_to_string(&path).expect("file");
                found.push((path.display().to_string(), text));
            }
        }
    }

    /// The French texts of a file that have no English, wherever they are.
    fn untranslated(value: &toml::Value, missing: &mut Vec<String>) {
        match value {
            toml::Value::Table(table) => {
                if let Some(toml::Value::String(french)) = table.get("fr") {
                    let english = table.get("en").and_then(toml::Value::as_str);
                    if english.is_none_or(|english| english.trim().is_empty()) {
                        missing.push(french.clone());
                    }
                }
                for inner in table.values() {
                    untranslated(inner, missing);
                }
            }
            toml::Value::Array(items) => {
                for inner in items {
                    untranslated(inner, missing);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn every_text_of_the_game_has_its_english() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut files = Vec::new();
        written(&folder, &mut files);
        assert!(files.len() > 100);
        let mut texts = 0;
        for (path, text) in files {
            let value: toml::Value = toml::from_str(&text).expect(&path);
            let mut missing = Vec::new();
            untranslated(&value, &mut missing);
            assert!(missing.is_empty(), "{path} : sans anglais : {missing:?}");
            texts += text.matches(".fr = ").count();
            assert_eq!(
                text.matches(".fr = ").count(),
                text.matches(".en = ").count(),
                "{path}"
            );
        }
        assert!(texts > 600);
    }

    #[test]
    fn a_text_without_english_is_shown_in_french() {
        let mut text = Text::new("Le gué");
        assert_eq!((text.get(Lang::Fr), text.get(Lang::En)), ("Le gué", "Le gué"));
        assert!(!text.has_english());
        text = text.with_english("The ford");
        assert_eq!((text.get(Lang::Fr), text.get(Lang::En)), ("Le gué", "The ford"));
        assert_eq!(text.french(), "Le gué");
        // An empty English text is no text.
        assert_eq!(Text::new("Le gué").with_english("").get(Lang::En), "Le gué");
    }

    #[test]
    fn a_language_is_known_by_the_beginning_of_its_name() {
        assert_eq!(Lang::named("en_GB.UTF-8"), Some(Lang::En));
        assert_eq!(Lang::named("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::named("EN"), Some(Lang::En));
        assert_eq!(Lang::named("de_DE"), None);
        assert_eq!(Lang::named("english"), None);
        assert_eq!(Lang::default(), Lang::Fr);
    }

    /// The problems found once `old` is replaced by `new` in one of the real files.
    fn problems(file: &str, old: &str, new: &str) -> String {
        let mut files = files();
        let text = files.get_mut(file).expect(file);
        assert!(text.contains(old), "{old} is not in {file}");
        *text = text.replacen(old, new, 1);
        let found = GameData::parse(&files).expect_err("the mistake was not seen");
        assert!(found.iter().all(|problem| problem.file == file), "{found:?}");
        found.iter().map(|problem| format!("{problem}\n")).collect()
    }

    #[test]
    fn the_test_files_are_sound() {
        let data = GameData::load(&folder()).expect("data folder");
        let scenario = &data.scenarios["farm"];
        assert_eq!(scenario.sides[1].control, Control::Computer);
        assert_eq!(data.nations["france"].color.rgb, [0x9f, 0xbc, 0xd2]);
        assert!(data.units["french_scout_squad"].reconnaissance);
        let hex = parse_position(&scenario.objectives[0].at).expect("position");
        assert_eq!(data.maps["farm"].terrain(hex), Some("house"));
    }

    #[test]
    fn an_extension_with_an_enemy_keeps_its_battles() {
        let mut files = files();
        let mut add = |name: &str, text: &str| files.insert(format!("extensions/other/{name}"), text.into());
        add(
            "nations.toml",
            "[elsewhere]\nname.fr = \"Ailleurs\"\ncolor = \"#a3ab82\"\nemblem = \"star\"\n",
        );
        add("extension.toml", "name.fr = \"Autre\"\nagainst = \"nobody\"");
        let found = GameData::parse(&files).expect_err("nobody fights there");
        assert!(found[0].message.french().contains("nobody"), "{found:?}");
        files.insert(
            "extensions/other/extension.toml".into(),
            "name.fr = \"Autre\"\nagainst = \"france\"".into(),
        );
        files.insert(
            format!("extensions/{MIXED}/{EXTENSION}"),
            "name.fr = \"Mixte\"".into(),
        );
        let data = GameData::parse(&files).expect("sound");
        let own = fs::read_to_string(folder().join("scenarios/farm.toml")).expect("farm");
        let other = own.replacen("nation = \"germany\"", "nation = \"elsewhere\"", 1);
        assert_ne!(own, other);
        let scenario: Scenario = toml::from_str(&other).expect("a scenario");
        assert_eq!(data.era(&scenario), Some("other"));
        assert_eq!(data.era(&data.scenarios["farm"]), None);
    }

    #[test]
    fn an_extension_adds_to_the_game_and_replaces_nothing() {
        let nation = "[NAME]\nname.fr = \"Ailleurs\"\ncolor = \"#a3ab82\"\nemblem = \"star\"\n";
        let mut files = files();
        let mut add = |name: &str, text: &str| files.insert(format!("extensions/other/{name}"), text.into());
        add("extension.toml", "name.fr = \"Une autre guerre\"");
        add("nations.toml", &nation.replace("NAME", "elsewhere"));
        let own = fs::read_to_string(folder().join("scenarios/farm.toml")).expect("farm");
        let french = own.replacen("nation = \"france\"", "nation = \"elsewhere\"", 1);
        assert_ne!(own, french);
        let data = GameData::parse(&files).expect("sound");
        assert_eq!(data.eras["other"].name.french(), "Une autre guerre");
        assert_eq!(data.nations["elsewhere"].era.as_deref(), Some("other"));
        assert_eq!(data.nations["france"].era, None);
        assert_eq!(data.era(&data.scenarios["farm"]), None);
        let scenario: Scenario = toml::from_str(&french).expect("a scenario");
        assert_eq!(data.era(&scenario), Some("other"));

        // The same key twice, then an extension without its name.
        files.insert(
            "extensions/other/nations.toml".into(),
            nation.replace("NAME", "france"),
        );
        let found = GameData::parse(&files).expect_err("twice");
        assert!(
            found[0].message.french().contains("france existe déjà"),
            "{found:?}"
        );
        files.remove("extensions/other/extension.toml");
        let found = GameData::parse(&files).expect_err("no name");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].file, "extensions/other/extension.toml");
    }

    #[test]
    fn passengers_from_the_start_need_a_vehicle_with_room() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let data = data.expect("sound");
        let mut scenario = data.scenarios["valley"].clone();
        assert!(data.scenario_problems(&scenario).is_empty());
        let huey = |placement: &Placement| placement.unit == "vn_us_huey";
        scenario.sides[0].units.retain(|placement| !huey(placement));
        let found = data.scenario_problems(&scenario);
        assert!(
            found[0].french().contains("aucun véhicule n'a de place"),
            "{found:?}"
        );
    }

    #[test]
    fn the_files_of_the_game_are_sound() {
        let data = GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"));
        let data = data.expect("sound");
        for landscape in Landscape::ALL {
            let mut terrains = data.terrains.values();
            assert!(
                terrains.any(|terrain| terrain.belongs(landscape)),
                "{landscape:?}"
            );
        }
        assert!(!data.terrains["sand"].belongs(Landscape::Mountain));
        assert!(data.terrains["road"].belongs(Landscape::Mountain), "everywhere");
    }

    #[test]
    fn mistakes_are_explained() {
        for (file, old, new, expected) in [
            ("nations.toml", "#9fbcd2", "bleu", "couleur « bleu »"),
            ("nations.toml", "#9fbcd2", "#+b7a99", "couleur « #+b7a99 »"),
            ("terrains.toml", "cover = 0", "covr = 0", "covr"),
            (
                "terrains.toml",
                "\"=\"",
                "\".\"",
                "open et road ont le même symbole « . »",
            ),
            (
                "terrains.toml",
                "\"=\"",
                "\" \"",
                "road : le symbole ne peut pas être un espace",
            ),
            (
                "terrains.toml",
                "movement = 1",
                "movement = 0",
                "open : movement doit valoir au moins 1",
            ),
            (
                "units.toml",
                "\"france\"",
                "\"francia\"",
                "nation « francia » inconnue",
            ),
            ("units.toml", "\"rifles\"", "\"bow\"", "arme « bow » inconnue"),
            ("fire.toml", "3.0", "0.5", "diviseur 0.5 : attendu de 1 à 100"),
            (
                "units.toml",
                "strength = 10",
                "strength = 0",
                "strength doit valoir au moins 1",
            ),
            ("units.toml", "morale = 6", "morale = 11", "morale vaut 11"),
            (
                "maps/farm.toml",
                "bbb....=",
                "bbb..?.=",
                "F1 : aucun terrain n'a le symbole « ? »",
            ),
            (
                "maps/farm.toml",
                "bbb....=",
                "bbb....",
                "ligne 2 : 14 hexagones au lieu de 13",
            ),
            (
                "scenarios/farm.toml",
                "turns = 6",
                "turns = 0",
                "au moins un tour",
            ),
            (
                "scenarios/farm.toml",
                "\"farm\"",
                "\"ferme\"",
                "carte « ferme » inconnue",
            ),
            ("scenarios/farm.toml", "team = 2", "team = 1", "la même équipe"),
            (
                "scenarios/farm.toml",
                "attacker = 1",
                "attacker = 3",
                "aucun camp dans l'équipe 3",
            ),
            (
                "scenarios/farm.toml",
                "nation = \"france\"",
                "nation = \"x\"",
                "nation « x » inconnue",
            ),
            (
                "scenarios/farm.toml",
                "nation = \"france\"",
                "nation = \"germany\"",
                "appartient à la nation « france »",
            ),
            (
                "scenarios/farm.toml",
                "\"french_scout_squad\"",
                "\"tank\"",
                "unité « tank » inconnue",
            ),
            (
                "scenarios/farm.toml",
                "\"B8\"",
                "\"8B\"",
                "position « 8B » mal écrite",
            ),
            (
                "scenarios/farm.toml",
                "\"B8\"",
                "\"B11\"",
                "position B11 hors de la carte",
            ),
            (
                "scenarios/farm.toml",
                "\"B2\", \"C3\"",
                "\"B4\", \"B4\"",
                "B4 porte plus de 3 unités",
            ),
            (
                "scenarios/farm.toml",
                "at = [\"L2\"]",
                "at = [\"L2\"], turn = 7",
                "arrive au tour 7, la bataille va du tour 1 au tour 6",
            ),
            (
                "scenarios/farm.toml",
                "at = [\"L2\"]",
                "at = [\"L2\"], turn = 0",
                "arrive au tour 0",
            ),
            (
                "scenarios/farm.toml",
                "at = [\"L2\"]",
                "at = [\"L2\", \"L2\", \"L2\", \"L2\"], turn = 2",
                "L2 porte plus de 3 unités",
            ),
            (
                "scenarios/farm.toml",
                "\"L2\"",
                "\"B8\"",
                "B8 est déjà occupé par un ennemi",
            ),
            (
                "scenarios/farm.toml",
                "at = \"I7\"",
                "at = \"Z6\"",
                "objectif « La grange » : position Z6",
            ),
        ] {
            let found = problems(file, old, new);
            assert!(found.contains(expected), "{new} in {file} gave: {found}");
        }
    }

    #[test]
    fn a_scenario_needs_sides_units_and_objectives() {
        let mut data = GameData::load(&folder()).expect("data folder");
        let mut scenario = data.scenarios.remove("farm").expect("farm");
        scenario.objectives.clear();
        scenario.sides.truncate(1);
        for placement in &mut scenario.sides[0].units {
            placement.turn = 2;
        }
        let found = data.scenario_problems(&scenario);
        assert!(found.iter().all(Text::has_english), "{found:?}");
        let said: Vec<_> = found.iter().map(Text::french).collect();
        let found = said.join("\n");
        for expected in [
            "1 camp(s)",
            "aucune unité au premier tour",
            "au moins un objectif",
        ] {
            assert!(found.contains(expected), "{found}");
        }
        scenario.sides.clear();
        assert!(
            data.scenario_problems(&scenario)[0]
                .french()
                .contains("0 camp(s)")
        );
    }

    #[test]
    fn a_campaign_only_has_known_battles() {
        let campaign = |battles: &str| {
            let text = format!("name.fr = \"A\"\nbriefing.fr = \"B\"\nbattles = {battles}");
            let mut files = files();
            files.insert("campaigns/test.toml".into(), text);
            GameData::parse(&files)
        };
        assert_eq!(campaign("[\"farm\"]").expect("sound").campaigns.len(), 1);
        for (battles, expected) in [("[]", "au moins une bataille"), ("[\"x\"]", "« x » inconnu")] {
            let found = campaign(battles).expect_err("wrong")[0].to_string();
            assert!(found.contains(expected), "{found}");
        }
    }

    #[test]
    fn missing_files_are_all_reported() {
        assert_eq!(GameData::parse(&BTreeMap::new()).expect_err("no file").len(), 4);
        assert_eq!(
            GameData::load(Path::new("/nowhere"))
                .expect_err("no folder")
                .len(),
            6
        );
    }
}
