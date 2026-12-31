//! A battle being played: the units on the map, the clock and the orders given.
//!
//! The state only changes through [`Battle::apply`]. The same orders on the same scenario
//! always give the same battle: this is what saving and replaying will rely on.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use serde::{Deserialize, Serialize};

use crate::air::{Raid, Support};
use crate::assault::Fight;
use crate::building::{Changes, Done, Task};
use crate::data::{Closed, Counted, GameData, Obstacle, Scenario};
use crate::divers::SWIM;
use crate::engineers::{SHELTER, TUNNEL, Work};
use crate::fire::{Dice, Impact};
use crate::hex::Hex;
use crate::map::{Ground, parse_position};
use crate::turn::{Clock, Phase};

/// How many units can share a hexagon.
pub const STACK_LIMIT: usize = 3;
/// How far from their hexagon reinforcements may arrive when it is taken.
const ENTRY: u32 = 3;

/// What a steady leader adds to the morale and to the movement of those of its hexagon.
const LED_MORALE: u8 = 1;
pub(crate) const LED_MOVEMENT: u8 = 1;

/// How a unit holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Ready to fight.
    Good,
    /// Shaken by a hit: it neither moves nor fires until it rallies.
    Broken,
    /// Nobody left. It keeps its number but is no longer on the map.
    Lost,
}

/// A unit on the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleUnit {
    /// Key of its type.
    pub kind: String,
    /// Its side, numbered in playing order from 0.
    pub side: usize,
    /// Where it stands.
    pub hex: Hex,
    /// Movement points spent in the current phase.
    pub spent: u8,
    /// Men left, or weapons. Its firepower follows.
    pub left: u8,
    /// How it holds.
    pub state: State,
    /// Whether it has moved in this player turn.
    pub moved: bool,
    /// Whether it has tried to rally in this player turn.
    pub tried: bool,
    /// Shots fired in this player turn.
    pub shots: u8,
    /// Whether it has fired in this player turn or in the one before.
    pub exposed: bool,
    /// Whether its enemies know where it is.
    pub spotted: bool,
    /// The side of its hexagon that it looks at, as in [`Hex::direction`]. Only matters for vehicles.
    pub facing: u8,
    /// Number of the group it has joined.
    pub group: Option<usize>,
    /// The vehicle that carries it.
    pub aboard: Option<usize>,
    /// Charges left, to build and to blow up.
    pub charges: u8,
    /// Where a heavy weapon has set its aim. See [`Battle::ranged`].
    pub ranging: Option<Ranging>,
    /// Whether a leader was with it when its side began to move: it goes further.
    pub led: bool,
    /// The battles of a campaign that it has come through, at most [`crate::veterans::ELITE`].
    pub rank: u8,
}

/// The aim of a mortar or a gun, corrected shot after shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ranging {
    /// Where the weapon stands.
    pub from: Hex,
    /// Where its last shot fell.
    pub at: Hex,
    /// Shots fired there or next door.
    pub shots: u8,
}

/// A unit that is not on the map yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    /// The turn when it arrives, or later if there is no room.
    pub turn: u32,
    /// The unit, in the hexagon where it is expected.
    pub unit: BattleUnit,
    /// Whether it comes in a vehicle.
    pub aboard: bool,
}

/// What a side can ask for. Units are numbered as in [`Battle::units`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    /// Moves units of the same hexagon together, by the cheapest way.
    Move {
        /// The units that move.
        units: Vec<usize>,
        /// Where they stop.
        to: Hex,
    },
    /// A vehicle turns on the spot, one movement point for each sixth of a turn.
    Turn {
        /// The vehicle.
        unit: usize,
        /// The side of its hexagon that it will look at.
        facing: u8,
    },
    /// Units of the same hexagon fire together at the enemies of another one.
    Fire {
        /// The units that fire.
        units: Vec<usize>,
        /// The hexagon aimed at.
        at: Hex,
    },
    /// Calls an aircraft, which strikes at the beginning of the advancing fire.
    Strike {
        /// Its number in [`Battle::air`].
        support: usize,
        /// The hexagon aimed at.
        at: Hex,
    },
    /// Lights up a place at night.
    Flare {
        /// Where it bursts.
        at: Hex,
    },
    /// A broken unit tries to recover.
    Rally {
        /// The broken unit.
        unit: usize,
    },
    /// Teams of the same hexagon join: they act and hold as one.
    Join {
        /// The teams, or groups, that join.
        units: Vec<usize>,
    },
    /// The teams of a group part.
    Split {
        /// One of the group.
        unit: usize,
    },
    /// Swimmers hide an empty rubber boat under the water.
    Sink {
        /// The swimmers.
        unit: usize,
        /// The boat.
        boat: usize,
    },
    /// Swimmers blow it up again: it can leave at once.
    Raise {
        /// The swimmers.
        unit: usize,
        /// The boat.
        boat: usize,
    },
    /// Units get on a vehicle of their hexagon.
    Board {
        /// The units on foot.
        units: Vec<usize>,
        /// The vehicle.
        carrier: usize,
    },
    /// Everyone gets off a vehicle.
    Alight {
        /// The vehicle.
        carrier: usize,
    },
    /// Engineers try to clear wire or mines, in their hexagon or next door.
    Clear {
        /// The engineers.
        unit: usize,
        /// The hexagon to clear.
        at: Hex,
    },
    /// Builds or destroys something, in the hexagon of the unit or next door.
    Work {
        /// The engineers, or the commando.
        unit: usize,
        /// What to do.
        task: Task,
        /// Where.
        at: Hex,
    },
    /// Units disappear instead of moving, if they know how.
    Hide {
        /// The units.
        units: Vec<usize>,
    },
    /// Leaves the current phase. In the rally phase, those who have not tried to recover do.
    EndPhase,
    /// The only team left has won: it goes on, to take the objectives that it does not hold yet.
    Pursue,
}

/// What an order caused, for the window to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Units went along a path, from their old hexagon to the new one.
    Moved {
        /// The units that moved, then those that they carried.
        units: Vec<usize>,
        /// Every hexagon crossed, both ends included.
        path: Vec<Hex>,
        /// Whether a hidden enemy has stopped them on the way.
        ambushed: bool,
        /// What mines did to them, in the last hexagon.
        mined: Vec<Impact>,
    },
    /// Units have got on a vehicle, or off.
    Loaded {
        /// The vehicle.
        carrier: usize,
        /// The units.
        units: Vec<usize>,
    },
    /// Engineers have tried to clear a hexagon.
    Cleared {
        /// The engineers.
        unit: usize,
        /// Where.
        at: Hex,
        /// What was there.
        kind: Obstacle,
        /// Whether it is gone.
        success: bool,
    },
    /// A vehicle has turned.
    Turned {
        /// The vehicle.
        unit: usize,
    },
    /// Units fired.
    Fired {
        /// The units that fired.
        units: Vec<usize>,
        /// The hexagon aimed at.
        at: Hex,
        /// What happened to each target.
        impacts: Vec<Impact>,
    },
    /// An aircraft is on its way.
    Called {
        /// Its number in [`Battle::air`].
        support: usize,
        /// The hexagon aimed at.
        at: Hex,
    },
    /// A flare burns over a hexagon.
    Lit {
        /// Where.
        at: Hex,
    },
    /// A broken unit has tried to recover.
    Rallied {
        /// The unit.
        unit: usize,
        /// Whether it is ready to fight again.
        success: bool,
    },
    /// Teams have joined, or parted.
    Regrouped {
        /// The teams.
        units: Vec<usize>,
    },
    /// Engineers or a commando have built or destroyed something, or tried to.
    Worked {
        /// Who.
        unit: usize,
        /// What.
        task: Task,
        /// Where.
        at: Hex,
        /// How it went.
        done: Done,
    },
    /// Another phase begins.
    PhaseBegan {
        /// The turn, the side and the phase.
        clock: Clock,
        /// The units that have just rallied.
        rallied: Vec<usize>,
        /// The close combats that have just ended.
        fights: Vec<Fight>,
        /// The reinforcements that have just arrived.
        arrived: Vec<usize>,
        /// The aircraft that have just struck.
        raids: Vec<Raid>,
    },
    /// The last turn has been played.
    Over,
    /// The winners go on, to take the last objectives.
    Pursued,
    /// A rubber boat is hidden under the water.
    Sunk {
        /// The boat.
        boat: usize,
    },
    /// A rubber boat is back, full of air.
    Raised {
        /// The boat.
        boat: usize,
    },
    /// Units have tried to disappear.
    Hidden {
        /// Those that tried.
        units: Vec<usize>,
        /// Those that the enemy does not see.
        unseen: Vec<usize>,
    },
}

/// Why an order is not allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The last turn has been played.
    #[error("la bataille est finie")]
    Over,
    /// Units only move in the movement, rout and advance phases.
    #[error("on ne se déplace que pendant le mouvement, le repli et l'avance")]
    WrongPhase,
    /// No unit, an unknown one, or the same one twice.
    #[error("unités mal choisies")]
    BadUnits,
    /// The unit belongs to a side that is not playing now.
    #[error("ce n'est pas à cette unité de jouer")]
    NotYours,
    /// The unit must rally first.
    #[error("cette unité est démoralisée")]
    Broken,
    /// Only broken units retreat or rally.
    #[error("cette unité n'est pas démoralisée")]
    Steady,
    /// No flare, or no use for it now.
    #[error("pas de fusée éclairante à tirer maintenant")]
    NoFlare,
    /// Units only rally at the beginning of their turn.
    #[error("on ne se rallie qu'au début de son tour")]
    NotRallying,
    /// Teams join and part in the movement phase.
    #[error("on ne se joint et ne se sépare que pendant le mouvement")]
    NotRegrouping,
    /// Machine guns and marksmen stay on their own.
    #[error("seules les équipes d'infanterie peuvent se joindre")]
    NotTeams,
    /// A group moves as one.
    #[error("ce groupe bouge en entier : séparez-le d'abord")]
    Joined,
    /// One attempt per turn.
    #[error("cette unité a déjà essayé de se rallier")]
    Tried,
    /// Broken units only retreat to where they can recover.
    #[error("il faut un abri ou un endroit que l'ennemi ne voit pas, et pas à son contact")]
    Unsafe,
    /// A unit fires once per player turn, and does not move afterwards.
    #[error("cette unité a déjà tiré")]
    HasFired,
    /// Units only fire in the three fire phases.
    #[error("on ne tire que pendant les phases de tir")]
    NotFiring,
    /// Marksmen do not fire with others.
    #[error("le tireur d'élite tire seul")]
    Alone,
    /// Nobody to fire at.
    #[error("aucun ennemi dans cet hexagone")]
    NoTarget,
    /// The target is beyond the range of the weapon.
    #[error("hors de portée")]
    OutOfRange,
    /// Mortars do not fire at their feet.
    #[error("trop près pour cette arme")]
    TooNear,
    /// Heavy weapons do not fire in a turn when they have moved.
    #[error("cette arme lourde vient de bouger : elle tirera au prochain tour")]
    NotSetUp,
    /// Nobody sees the target for those who fire over obstacles.
    #[error("aucune de vos unités ne voit la cible")]
    NoObserver,
    /// Aircraft are called before moving.
    #[error("l'appui aérien se demande pendant le tir, avant le mouvement")]
    NotCalling,
    /// None is left, or not yet.
    #[error("aucun avion n'est disponible")]
    NoAircraft,
    /// Something stops the view.
    #[error("la vue est cachée")]
    Hidden,
    /// None of the weapons goes through the armour.
    #[error("ces armes ne percent pas ce blindage")]
    Armoured,
    /// Vehicles do not cross woods and houses.
    #[error("on ne passe pas ici")]
    Impassable,
    /// Vehicles only climb, or go down, one level at a time.
    #[error("pente trop raide pour un véhicule")]
    Steep,
    /// Men look all around.
    #[error("seuls les véhicules pivotent")]
    NotVehicle,
    /// Passengers do nothing until they get off.
    #[error("cette unité est à bord d'un véhicule : débarquez-la d'abord")]
    Aboard,
    /// Units get on and off in the movement phase.
    #[error("on n'embarque et ne débarque que pendant le mouvement")]
    NotLoading,
    /// Most vehicles carry nobody.
    #[error("ce véhicule ne transporte personne")]
    NotCarrier,
    /// Vehicles do not carry vehicles.
    #[error("seules les unités à pied et les canons embarquent")]
    NotPassengers,
    /// The vehicle is full.
    #[error("plus de place dans ce véhicule")]
    NoRoom,
    /// Boats put their passengers down on a beach.
    #[error("en pleine eau : menez d'abord la barge sur une plage")]
    AtSea,
    /// Helicopters need room to land.
    #[error("trop d'arbres ou d'eau : posez d'abord l'hélicoptère dans une clairière")]
    NoClearing,
    /// Nobody to put down.
    #[error("personne à bord")]
    Empty,
    /// No movement point left.
    #[error("cette unité a déjà bougé")]
    Tired,
    /// Engineers and commandos work in the movement phase.
    #[error("on construit et on détruit pendant le mouvement")]
    NotWorking,
    /// Swimmers have their hands full.
    #[error("on ne tire pas en nageant")]
    Swimming,
    /// Swimmers sink or raise an empty rubber boat where they are.
    #[error("il faut des nageurs dans l'eau, à côté d'un Zodiac vide")]
    NoBoat,
    /// A boat under the water does nothing.
    #[error("ce Zodiac est sous l'eau : des nageurs doivent d'abord le regonfler")]
    Underwater,
    /// Only discreet units and scouts hide, in cover, instead of moving.
    #[error("seules les unités discrètes et la voltige se cachent, à l'abri, au lieu de bouger")]
    NotHiding,
    /// No charge left.
    #[error("cette unité n'a plus de charges")]
    NoCharge,
    /// This cannot be built or destroyed there.
    #[error("impossible à cet endroit")]
    NotHere,
    /// A bridge to take or to keep must not be blown up.
    #[error("ce pont est un objectif : il doit rester intact")]
    Ordered,
    /// Nobody blows up a bridge under friends.
    #[error("des amis sont sur ce pont")]
    FriendsThere,
    /// No vehicle or gun of the enemy there.
    #[error("ni véhicule ni canon ennemi ici")]
    NoPrey,
    /// Only engineers clear obstacles.
    #[error("il faut des sapeurs")]
    NotEngineer,
    /// No obstacle there, as far as the side knows.
    #[error("rien à dégager ici")]
    NothingToClear,
    /// Men do not rush through wire.
    #[error("les barbelés arrêtent l'avance à pied")]
    Wired,
    /// Units that act together start from the same hexagon.
    #[error("ces unités ne sont pas dans le même hexagone")]
    Apart,
    /// Not enough movement points, or no way there.
    #[error("trop loin")]
    TooFar,
    /// An enemy holds the hexagon.
    #[error("un ennemi occupe cet hexagone")]
    Enemy,
    /// The pile would be too high.
    #[error("la pile dépasserait {STACK_LIMIT} unités")]
    Full,
}

/// Where units can go in one move.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reach {
    /// Every hexagon crossed: points spent since the start, and hexagon before it.
    steps: BTreeMap<Hex, (u8, Hex)>,
    /// Those where there is room to stop.
    stops: Vec<Hex>,
}

impl Reach {
    /// Only the hexagon the units come from.
    pub(crate) fn starting(from: Hex) -> Self {
        Self {
            steps: BTreeMap::from([(from, (0, from))]),
            stops: Vec::new(),
        }
    }

    /// Adds a hexagon, reached from the one `before`, with or without room to stop.
    pub(crate) fn add(&mut self, hex: Hex, cost: u8, before: Hex, room: bool) {
        self.steps.insert(hex, (cost, before));
        if room && !self.stops.contains(&hex) {
            self.stops.push(hex);
        }
    }

    /// Where the units can stop.
    #[must_use]
    pub fn stops(&self) -> &[Hex] {
        &self.stops
    }

    /// Movement points spent to stop at `hex`, or `None` if it is out of reach.
    #[must_use]
    pub fn cost(&self, hex: Hex) -> Option<u8> {
        self.stops.contains(&hex).then(|| self.steps[&hex].0)
    }

    /// Whether the units can cross `hex`, even without stopping there. They can where they start.
    #[must_use]
    pub fn crosses(&self, hex: Hex) -> bool {
        self.steps.contains_key(&hex)
    }

    /// Every hexagon the units can cross, their own included.
    pub fn crossed(&self) -> impl Iterator<Item = Hex> {
        self.steps.keys().copied()
    }

    /// The hexagons crossed to reach `hex`, both ends included.
    #[must_use]
    pub fn path(&self, hex: Hex) -> Vec<Hex> {
        let mut path = vec![hex];
        let mut at = hex;
        while let Some((_, before)) = self.steps.get(&at)
            && *before != at
        {
            at = *before;
            path.push(at);
        }
        path.reverse();
        path
    }
}

/// The state of a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Battle {
    /// Key of the map.
    pub map: String,
    /// Number of turns.
    pub turns: u32,
    /// Team of each side, in playing order.
    pub teams: Vec<u8>,
    /// Every unit on the map.
    pub units: Vec<BattleUnit>,
    /// The reinforcements still expected. They get the next numbers once they arrive.
    pub arrivals: Vec<Arrival>,
    /// The aircraft of every side.
    pub air: Vec<Support>,
    /// How many turns are at night, from the first one.
    pub night: u32,
    /// The flares left to each side.
    pub flares: Vec<u8>,
    /// The flares that burn, and for how many player turns.
    pub burning: Vec<(Hex, u8)>,
    /// Wire and mines.
    pub works: Vec<Work>,
    /// Bridges built, and those destroyed: the terrains that the map no longer tells.
    pub changed: Changes,
    /// Turns of work already done on the bridges being built.
    pub sites: BTreeMap<Hex, u8>,
    /// Turn, side and phase.
    pub clock: Clock,
    /// The team that must take the objectives.
    pub attacker: u8,
    /// The objectives, each with the team that holds it.
    pub objectives: Vec<(Hex, Option<u8>)>,
    /// The units that hide on order, until they move or fire.
    pub hiding: BTreeSet<usize>,
    /// Where each unit was when it last fired: from there, it no longer surprises anyone.
    pub fired_from: BTreeMap<usize, Hex>,
    /// The rubber boats that wait under the water.
    pub sunk: BTreeSet<usize>,
    /// Whether the only team left goes on, to take the last objectives.
    pub pursuit: bool,
    /// Every order obeyed since the beginning.
    pub orders: Vec<Order>,
    /// The dice.
    pub dice: Dice,
}

impl Battle {
    /// Sets up a scenario. Its positions are right once [`GameData`] is loaded.
    ///
    /// All the dice of the battle depend on `seed`.
    #[must_use]
    pub fn new(data: &GameData, scenario: &Scenario, seed: u64) -> Self {
        let (mut units, mut arrivals) = (Vec::new(), Vec::new());
        let mut riders = Vec::new();
        for (side, camp) in scenario.sides.iter().enumerate() {
            for placement in &camp.units {
                let placed = placement.at.iter().filter_map(|position| {
                    Some(BattleUnit {
                        kind: placement.unit.clone(),
                        side,
                        hex: parse_position(position)?,
                        spent: 0,
                        left: data.units.get(&placement.unit)?.strength,
                        state: State::Good,
                        moved: false,
                        tried: false,
                        shots: 0,
                        exposed: false,
                        spotted: true,
                        facing: 0,
                        group: None,
                        aboard: None,
                        charges: data.units.get(&placement.unit)?.charges,
                        ranging: None,
                        led: false,
                        rank: 0,
                    })
                });
                if placement.turn > 1 {
                    let turn = placement.turn;
                    let aboard = placement.aboard;
                    arrivals.extend(placed.map(|unit| Arrival { turn, unit, aboard }));
                } else {
                    let first = units.len();
                    units.extend(placed);
                    if placement.aboard {
                        riders.extend(first..units.len());
                    }
                }
            }
        }
        let mut battle = Self {
            map: scenario.map.clone(),
            turns: scenario.turns,
            teams: scenario.sides.iter().map(|side| side.team).collect(),
            units,
            arrivals,
            air: scenario
                .sides
                .iter()
                .enumerate()
                .flat_map(|(side, camp)| camp.air.iter().map(move |air| (side, air)))
                .flat_map(|(side, air)| {
                    let support = Support {
                        aircraft: air.aircraft.clone(),
                        side,
                        turn: air.turn,
                        sent: None,
                        toward: 0,
                        gone: false,
                    };
                    std::iter::repeat_n(support, usize::from(air.count))
                })
                .collect(),
            night: scenario.night,
            flares: scenario.sides.iter().map(|side| side.flares).collect(),
            burning: Vec::new(),
            works: scenario
                .sides
                .iter()
                .enumerate()
                .flat_map(|(side, camp)| camp.works.iter().map(move |laid| (side, laid)))
                .flat_map(|(side, laid)| {
                    let hexes = laid.at.iter().filter_map(|position| parse_position(position));
                    hexes.map(move |hex| Work {
                        kind: laid.kind,
                        side,
                        hex,
                        // Mines are buried, tunnels closed.
                        spotted: !matches!(laid.kind, Obstacle::Mines | Obstacle::Tunnel | Obstacle::Trap),
                    })
                })
                .collect(),
            changed: Changes::new(),
            sites: BTreeMap::new(),
            clock: Clock::start(),
            attacker: scenario.attacker,
            objectives: scenario
                .objectives
                .iter()
                .filter_map(|objective| Some((parse_position(&objective.at)?, None)))
                .collect(),
            hiding: BTreeSet::new(),
            sunk: BTreeSet::new(),
            fired_from: BTreeMap::new(),
            pursuit: false,
            orders: Vec::new(),
            dice: Dice::new(seed),
        };
        battle.embark(data, &riders);
        for unit in 0..battle.units.len() {
            battle.face_enemy(unit);
        }
        for unit in 0..battle.units.len() {
            battle.units[unit].spotted = !battle.fades(data, unit);
        }
        battle.uncover(data);
        battle.occupy(data);
        battle
    }

    /// Turns a unit towards the nearest enemy that its side sees.
    fn face_enemy(&mut self, unit: usize) {
        let BattleUnit { side, hex, .. } = self.units[unit];
        let enemies = self.units.iter().filter(|other| {
            other.state != State::Lost && self.teams[other.side] != self.teams[side] && self.sees(side, other)
        });
        let nearest = enemies
            .map(|enemy| enemy.hex)
            .min_by_key(|enemy| (enemy.distance(hex), *enemy));
        self.units[unit].facing = nearest.map_or(0, |enemy| hex.direction(enemy));
    }

    /// Brings the reinforcements of the active side that are due, each as near as possible to its
    /// hexagon. Without any room, they wait for the next turn.
    fn arrive(&mut self, data: &GameData) -> Vec<usize> {
        let mut arrived = Vec::new();
        let expected = std::mem::take(&mut self.arrivals);
        let mut expected: Vec<Option<Arrival>> = expected.into_iter().map(Some).collect();
        // Boats and other carriers first: they bring their passengers.
        let boat = |arrival: &Arrival| data.units[&arrival.unit.kind].carries > 0;
        let (boats, others): (Vec<usize>, Vec<usize>) =
            (0..expected.len()).partition(|rank| expected[*rank].as_ref().is_some_and(boat));
        for rank in boats.into_iter().chain(others) {
            let Some(arrival) = expected[rank].take() else {
                continue;
            };
            let due = arrival.turn <= self.clock.turn && arrival.unit.side == self.clock.active;
            let crew = self.crew(data, &arrival, &expected);
            // Without their boat, passengers wait for it.
            let waits = self.waits(data, &arrival);
            let hex = (due && !waits).then(|| self.entry(data, &arrival.unit, 1 + crew.len()));
            let Some(hex) = hex.flatten() else {
                expected[rank] = Some(arrival);
                continue;
            };
            let number = self.units.len();
            self.units.push(BattleUnit { hex, ..arrival.unit });
            self.units[number].spotted = !self.fades(data, number);
            self.face_enemy(number);
            arrived.push(number);
            for unit in crew.into_iter().filter_map(|rank| expected[rank].take()) {
                arrived.push(self.units.len());
                self.units.push(BattleUnit {
                    hex,
                    aboard: Some(number),
                    ..unit.unit
                });
            }
        }
        self.arrivals = expected.into_iter().flatten().collect();
        arrived
    }

    /// Where a reinforcement can arrive now.
    fn entry(&self, data: &GameData, unit: &BattleUnit, load: usize) -> Option<Hex> {
        let map = &data.maps[&self.map];
        let kind = &data.units[&unit.kind];
        let room = |hex: Hex| {
            let there = || self.alive_at(hex);
            there().count() + load <= STACK_LIMIT
                && there().all(|other| self.team(other) == self.teams[unit.side])
        };
        map.hexes()
            .map(|(hex, _)| hex)
            .filter(|hex| hex.distance(unit.hex) <= ENTRY)
            .filter(|hex| {
                self.ground(data, *hex)
                    .is_some_and(|ground| ground.enter(kind).is_some())
            })
            .filter(|hex| room(*hex))
            .min_by_key(|hex| (hex.distance(unit.hex), *hex))
    }

    /// Whether the last turn has been played, or only one team is left. When this team goes on, the
    /// battle ends once it holds every objective.
    #[must_use]
    pub fn is_over(&self) -> bool {
        let ends = |team| !self.pursuit || self.holds_all(team);
        self.clock.turn > self.turns || self.last_team().is_some_and(ends)
    }

    /// Whether the only team left still has time and objectives to take.
    #[must_use]
    pub fn can_pursue(&self) -> bool {
        let short = |team| !self.holds_all(team);
        !self.pursuit && self.clock.turn <= self.turns && self.last_team().is_some_and(short)
    }

    /// Whether a side sees a unit. The window and the computer player must both ask here.
    ///
    /// A side always sees its team, and the enemies that do not hide or have been spotted.
    #[must_use]
    pub fn sees(&self, side: usize, unit: &BattleUnit) -> bool {
        unit.spotted || self.teams[unit.side] == self.teams[side]
    }

    /// The units of a hexagon that a side sees.
    pub fn seen_at(&self, side: usize, hex: Hex) -> impl Iterator<Item = &BattleUnit> {
        self.units
            .iter()
            .filter(move |unit| unit.hex == hex && unit.state != State::Lost && self.sees(side, unit))
    }

    /// Movement points a unit still has in this phase.
    #[must_use]
    pub fn movement_left(&self, data: &GameData, unit: usize) -> u8 {
        self.units
            .get(unit)
            .and_then(|unit| {
                let more = if unit.led { LED_MOVEMENT } else { 0 };
                Some((data.units.get(&unit.kind)?.movement + more).saturating_sub(unit.spent))
            })
            .unwrap_or(0)
    }

    /// Whether broken units can retreat to a hexagon: away from the known enemies, and either
    /// covered or out of their sight.
    fn shelters(&self, data: &GameData, hex: Hex) -> bool {
        let own = self.teams[self.clock.acting];
        let mut enemies = self.units.iter().filter(|unit| {
            unit.state != State::Lost && self.teams[unit.side] != own && self.sees(self.clock.acting, unit)
        });
        let covered = self.cover(data, hex) > 0;
        enemies.all(|enemy| enemy.hex.distance(hex) > 1 && (covered || !self.in_sight(data, enemy.hex, hex)))
    }

    /// The cover of a hexagon, 0 in the open.
    pub(crate) fn cover(&self, data: &GameData, hex: Hex) -> u8 {
        let dug = || {
            let mut works = self.works.iter();
            works.any(|work| work.hex == hex && work.kind == Obstacle::Shelter)
        };
        let natural = self.ground(data, hex).map_or(0, |ground| ground.cover);
        if natural < SHELTER && dug() {
            SHELTER
        } else {
            natural
        }
    }

    /// Whether there is a vehicle among these units.
    pub(crate) fn with_vehicle(&self, data: &GameData, units: &[usize]) -> bool {
        units
            .iter()
            .any(|unit| data.units[&self.units[*unit].kind].is_vehicle())
    }

    /// Whether these units can be in a hexagon, together, whatever it costs.
    pub(crate) fn fits(&self, data: &GameData, units: &[usize], hex: Hex) -> bool {
        let ground = self.ground(data, hex);
        ground.is_some_and(|ground| self.points(data, units, ground).is_some())
    }

    /// Whether these units fly, all together.
    pub(crate) fn fly(&self, data: &GameData, units: &[usize]) -> bool {
        units.iter().all(|unit| data.units[&self.units[*unit].kind].flies)
    }

    /// Movement points for units that go together. Boats only go with boats, helicopters with
    /// helicopters.
    fn points(&self, data: &GameData, units: &[usize], ground: Ground) -> Option<u8> {
        if units.iter().any(|unit| data.units[&self.units[*unit].kind].flies) {
            return (ground.closed != Some(Closed::All) && self.fly(data, units)).then_some(1);
        }
        let boats = units.iter().filter(|unit| self.is_boat(data, **unit)).count();
        match boats {
            // In deep water, only if they all swim.
            0 if ground.is_deep() => {
                let mut kinds = units.iter().map(|unit| &data.units[&self.units[*unit].kind]);
                kinds.all(|kind| kind.swims).then_some(SWIM)
            }
            0 => ground.cost(self.with_vehicle(data, units)),
            _ if boats == units.len() => {
                let mut kinds = units.iter().map(|unit| &data.units[&self.units[*unit].kind]);
                kinds.all(|kind| ground.sail(kind).is_some()).then_some(1)
            }
            _ => None,
        }
    }

    /// Whether the slope from these units to the next hexagon stops them.
    pub(crate) fn too_steep(&self, data: &GameData, units: &[usize], next: Hex) -> bool {
        if self.fly(data, units) {
            return false;
        }
        let map = &data.maps[&self.map];
        let from = units.first().map_or(next, |unit| self.units[*unit].hex);
        map.climb(from, next, self.with_vehicle(data, units)).is_none()
    }

    /// Checks that units can obey an order together, and gives their hexagon.
    pub(crate) fn check(&self, units: &[usize]) -> Result<Hex, Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        if units.iter().any(|unit| self.sunk.contains(unit)) {
            return Err(Refusal::Underwater);
        }
        let first = units
            .first()
            .and_then(|unit| self.units.get(*unit))
            .ok_or(Refusal::BadUnits)?;
        for (rank, number) in units.iter().enumerate() {
            let unit = self.units.get(*number).ok_or(Refusal::BadUnits)?;
            if unit.state == State::Lost || units[..rank].contains(number) {
                return Err(Refusal::BadUnits);
            }
            if unit.side != self.clock.acting {
                return Err(Refusal::NotYours);
            }
            if unit.aboard.is_some() {
                return Err(Refusal::Aboard);
            }
            if unit.hex != first.hex {
                return Err(Refusal::Apart);
            }
            let retreat = self.clock.phase == Phase::Rout;
            match unit.state {
                State::Broken if !retreat => return Err(Refusal::Broken),
                State::Good if retreat => return Err(Refusal::Steady),
                _ => {}
            }
        }
        Ok(first.hex)
    }

    /// Where units of the same hexagon can go together: as far as the slowest of them, or next
    /// door in the advance phase.
    ///
    /// They may cross a full hexagon of their team, but not stop there. Enemies block the way.
    ///
    /// # Errors
    /// Why these units cannot move now.
    pub fn reach(&self, data: &GameData, units: &[usize]) -> Result<Reach, Refusal> {
        if self.is_over() {
            return Err(Refusal::Over);
        }
        if !matches!(self.clock.phase, Phase::Movement | Phase::Rout | Phase::Advance) {
            return Err(Refusal::WrongPhase);
        }
        let from = self.check(units)?;
        self.whole(units)?;
        if self.clock.phase == Phase::Advance {
            return Ok(self.next_door(data, units, from));
        }
        let retreat = self.clock.phase == Phase::Rout;
        if !retreat && units.iter().any(|unit| self.units[*unit].shots > 0) {
            return Err(Refusal::HasFired);
        }
        let budget = units
            .iter()
            .map(|unit| self.movement_left(data, *unit))
            .min()
            .unwrap_or(0);

        let own = self.teams[self.clock.acting];
        let mut present: BTreeMap<Hex, (usize, bool)> = BTreeMap::new();
        for unit in self
            .units
            .iter()
            .filter(|unit| unit.state != State::Lost && self.sees(self.clock.acting, unit))
        {
            let (count, enemy) = present.entry(unit.hex).or_default();
            *count += 1;
            *enemy |= self.teams[unit.side] != own;
        }
        let vehicles = self.with_vehicle(data, units);
        let map = &data.maps[&self.map];
        let on_foot = units
            .iter()
            .any(|unit| !data.units[&self.units[*unit].kind].is_vehicle());
        let load = self.with_passengers(units).len();
        let boats = units.iter().any(|unit| self.is_boat(data, *unit));
        let flying = self.fly(data, units);
        let mut reach = Reach::starting(from);
        let mut waiting = BinaryHeap::from([Reverse((0, from))]);
        while let Some(Reverse((spent, hex))) = waiting.pop() {
            if spent > reach.steps[&hex].0 {
                continue;
            }
            // A boat that runs aground stops there.
            if !flying && self.tunnels(hex) {
                // Underground, whatever lies between.
                for next in self.ways_out(hex) {
                    let (count, enemy) = present.get(&next).copied().unwrap_or_default();
                    let cost = spent.saturating_add(TUNNEL);
                    let known = reach.steps.get(&next).is_some_and(|(known, _)| *known <= cost);
                    if on_foot && !vehicles && !enemy && cost <= budget && !known {
                        reach.add(next, cost, hex, count + load <= STACK_LIMIT);
                        waiting.push(Reverse((cost, next)));
                    }
                }
            }
            let aground = boats && !self.at_sea(data, hex);
            if aground && hex != from {
                continue;
            }
            for next in hex.neighbours() {
                let Some(ground) = self.ground(data, next) else {
                    continue;
                };
                let Some(points) = self.points(data, units, ground) else {
                    continue;
                };
                if aground && ground.foot.is_some() {
                    continue;
                }
                // Together, at the pace of the slowest.
                let points = if on_foot {
                    points.max(ground.foot.unwrap_or(SWIM))
                } else {
                    points
                };
                let points = if flying {
                    points
                } else {
                    let Some(slope) = map.climb(hex, next, vehicles) else {
                        continue;
                    };
                    points
                        .saturating_add(slope)
                        .saturating_add(self.delay(next, on_foot))
                };
                let (count, enemy) = present.get(&next).copied().unwrap_or_default();
                let Some(cost) = spent.checked_add(points) else {
                    continue;
                };
                if enemy && !flying
                    || cost > budget
                    || reach.steps.get(&next).is_some_and(|(known, _)| *known <= cost)
                {
                    continue;
                }
                // Helicopters fly over the enemies, but do not stop there.
                reach.add(next, cost, hex, !enemy && count + load <= STACK_LIMIT);
                waiting.push(Reverse((cost, next)));
            }
        }
        if retreat {
            reach.stops.retain(|hex| self.shelters(data, *hex));
        }
        Ok(reach)
    }

    /// Whether so many more units can stop in a hexagon.
    pub(crate) fn has_room(&self, units: usize, hex: Hex) -> bool {
        self.alive_at(hex).count() + units <= STACK_LIMIT
    }

    /// Follows a path until its end, or until a hidden enemy stops the units: it is spotted, and
    /// they stay in the last hexagon with room for them.
    fn advance(&mut self, data: &GameData, units: &[usize], mut path: Vec<Hex>) -> (Vec<Hex>, bool) {
        // Those who fly only meet the ones where they stop.
        let above = if self.fly(data, &units[..1]) {
            path.len().saturating_sub(1)
        } else {
            0
        };
        let acting = self.clock.acting;
        let hidden = |battle: &Self, unit: &BattleUnit, hex: Hex| {
            unit.hex == hex && unit.state != State::Lost && !battle.sees(acting, unit)
        };
        let met = path
            .iter()
            .skip(above)
            .position(|hex| self.units.iter().any(|unit| hidden(self, unit, *hex)))
            .map(|met| met + above);
        let Some(met) = met else {
            return (path, false);
        };
        for number in 0..self.units.len() {
            if hidden(self, &self.units[number], path[met]) {
                self.units[number].spotted = true;
            }
        }
        path.truncate(met.max(1));
        while path.len() > 1 {
            if self.has_room(units.len(), path[path.len() - 1]) {
                break;
            }
            path.pop();
        }
        (path, true)
    }

    /// Why units that can move cannot stop at `hex`.
    #[must_use]
    pub fn obstacle(&self, data: &GameData, units: &[usize], hex: Hex) -> Refusal {
        let Some(own) = units.first().and_then(|unit| self.units.get(*unit)) else {
            return Refusal::BadUnits;
        };
        let there: Vec<_> = self
            .units
            .iter()
            .filter(|unit| unit.hex == hex && unit.state != State::Lost && self.sees(own.side, unit))
            .collect();
        if there
            .iter()
            .any(|unit| self.teams[unit.side] != self.teams[own.side])
        {
            Refusal::Enemy
        } else if hex != own.hex && there.len() + self.with_passengers(units).len() > STACK_LIMIT {
            Refusal::Full
        } else if !self.fits(data, units, hex) {
            Refusal::Impassable
        } else if own.hex.distance(hex) == 1 && self.too_steep(data, units, hex) {
            Refusal::Steep
        } else if self.clock.phase == Phase::Rout {
            Refusal::Unsafe
        } else if self.clock.phase == Phase::Advance && self.wired(hex) && own.hex.distance(hex) == 1 {
            Refusal::Wired
        } else {
            Refusal::TooFar
        }
    }

    /// Obeys an order, or refuses it and changes nothing.
    ///
    /// # Errors
    /// Why the order is not allowed.
    pub fn apply(&mut self, data: &GameData, order: Order) -> Result<Event, Refusal> {
        let event = match &order {
            Order::Move { units, to } => {
                let reach = self.reach(data, units)?;
                reach.cost(*to).ok_or_else(|| self.obstacle(data, units, *to))?;
                let all = self.with_passengers(units);
                let (mut path, ambushed) = self.advance(data, &all, reach.path(*to));
                let trap = if self.fly(data, &units[..1]) {
                    None
                } else {
                    self.trap(data, &all, &path)
                };
                let underground = path.windows(2).any(|pair| pair[0].distance(pair[1]) > 1);
                if let Some(rank) = trap {
                    path.truncate(rank + 1);
                }
                let end = path.last().copied().unwrap_or(*to);
                let last = path
                    .len()
                    .checked_sub(2)
                    .map(|before| path[before].direction(end));
                for unit in &all {
                    let cost = if ambushed || trap.is_some() {
                        self.movement_left(data, *unit)
                    } else {
                        reach.steps[&end].0
                    };
                    let unit = &mut self.units[*unit];
                    unit.hex = end;
                    unit.facing = last.unwrap_or(unit.facing);
                    unit.spent += cost;
                    unit.moved = true;
                }
                self.hiding.retain(|unit| !all.contains(unit));
                if underground {
                    // Nobody saw where they went.
                    for unit in &all {
                        self.units[*unit].spotted = !self.can_hide(data, *unit);
                    }
                }
                self.find_tunnel(end);
                let mined = trap.map_or_else(Vec::new, |_| self.blow(data, units, end));
                self.uncover(data);
                self.occupy(data);
                Event::Moved {
                    units: all,
                    path,
                    ambushed,
                    mined,
                }
            }
            Order::Turn { unit, facing } => {
                self.can_turn(data, *unit, *facing)?;
                let cost = turning(self.units[*unit].facing, *facing);
                let turned = &mut self.units[*unit];
                turned.facing = *facing;
                turned.spent += cost;
                turned.moved = true;
                Event::Turned { unit: *unit }
            }
            Order::Fire { units, at } => {
                let shot = self.aim(data, units, *at)?;
                let impacts = self.fire(data, units, &shot);
                self.correct(data, units, *at);
                Event::Fired {
                    units: units.clone(),
                    at: *at,
                    impacts,
                }
            }
            Order::Strike { support, at } => {
                self.can_call(data, *support, *at)?;
                self.air[*support].toward = self.heading(*support, *at);
                self.air[*support].sent = Some(*at);
                Event::Called {
                    support: *support,
                    at: *at,
                }
            }
            Order::Flare { at } => {
                self.can_light(data, *at)?;
                self.light(data, *at);
                Event::Lit { at: *at }
            }
            Order::Rally { unit } => {
                let chance = self.rally_chance(data, *unit)?;
                Event::Rallied {
                    unit: *unit,
                    success: self.try_rally(*unit, chance),
                }
            }
            Order::Join { units } => {
                self.can_join(data, units)?;
                let first = units.iter().min().copied();
                for unit in units {
                    self.units[*unit].group = first;
                }
                Event::Regrouped { units: units.clone() }
            }
            Order::Split { unit } => {
                let units = self.group(*unit);
                self.check(&units)?;
                if self.clock.phase != Phase::Movement {
                    return Err(Refusal::NotRegrouping);
                }
                for unit in &units {
                    self.units[*unit].group = None;
                }
                Event::Regrouped { units }
            }
            Order::Board { units, carrier } => {
                self.can_board(data, units, *carrier)?;
                self.ride(data, units, Some(*carrier));
                self.hiding.retain(|unit| !units.contains(unit));
                Event::Loaded {
                    carrier: *carrier,
                    units: units.clone(),
                }
            }
            Order::Alight { carrier } => {
                self.can_alight(data, *carrier)?;
                let units: Vec<usize> = self.passengers(*carrier).collect();
                self.ride(data, &units, None);
                self.uncover(data);
                Event::Loaded {
                    carrier: *carrier,
                    units,
                }
            }
            Order::Clear { unit, at } => {
                let chance = self.can_clear(data, *unit, *at)?;
                let (kind, success) = self.clear(data, *unit, *at, chance);
                Event::Cleared {
                    unit: *unit,
                    at: *at,
                    kind,
                    success,
                }
            }
            Order::Work { unit, task, at } => {
                let chance = self.can_work(data, *unit, *task, *at)?;
                let done = self.work(data, *unit, *task, *at, chance);
                Event::Worked {
                    unit: *unit,
                    task: *task,
                    at: *at,
                    done,
                }
            }
            Order::Hide { units } => {
                self.can_lie_low(data, units)?;
                Event::Hidden {
                    units: units.clone(),
                    unseen: self.lie_low(data, units),
                }
            }
            Order::Sink { unit, boat } => {
                if self.can_sink(data, *unit)? != *boat {
                    return Err(Refusal::NoBoat);
                }
                self.sink(*boat);
                Event::Sunk { boat: *boat }
            }
            Order::Raise { unit, boat } => {
                if self.can_raise(data, *unit)? != *boat {
                    return Err(Refusal::NoBoat);
                }
                self.raise(data, *unit, *boat);
                Event::Raised { boat: *boat }
            }
            Order::Pursue if !self.can_pursue() => return Err(Refusal::Over),
            Order::Pursue => {
                self.pursuit = true;
                Event::Pursued
            }
            Order::EndPhase if self.is_over() => return Err(Refusal::Over),
            Order::EndPhase => {
                let rallied = if self.clock.phase == Phase::Rally {
                    self.rally(data)
                } else {
                    Vec::new()
                };
                let active = self.clock.active;
                self.clock = self.clock.advance(&self.teams);
                let new_player = self.clock.active != active;
                let fights = if self.clock.phase == Phase::CloseCombat {
                    self.close_combat(data)
                } else {
                    Vec::new()
                };
                let raids = if self.clock.phase == Phase::AdvancingFire {
                    self.raids(data)
                } else {
                    Vec::new()
                };
                let arrived = if new_player && !self.is_over() {
                    self.arrive(data)
                } else {
                    Vec::new()
                };
                self.occupy(data);
                for unit in 0..self.units.len() {
                    self.units[unit].led = self.clock.phase == Phase::Movement && self.is_led(data, unit);
                }
                for unit in &mut self.units {
                    unit.spent = 0;
                    if new_player {
                        if unit.moved {
                            unit.ranging = None;
                        }
                        unit.moved = false;
                        unit.tried = false;
                        unit.exposed = unit.shots > 0;
                        unit.shots = 0;
                    }
                }
                if new_player {
                    self.burn_down();
                    self.search(data);
                }
                if self.is_over() {
                    Event::Over
                } else {
                    Event::PhaseBegan {
                        clock: self.clock,
                        rallied,
                        fights,
                        arrived,
                        raids,
                    }
                }
            }
        };
        self.tie();
        self.orders.push(order);
        Ok(event)
    }

    /// Whether a vehicle can turn towards a side of its hexagon.
    ///
    /// # Errors
    /// Why it cannot.
    pub fn can_turn(&self, data: &GameData, unit: usize, facing: u8) -> Result<(), Refusal> {
        self.check(&[unit])?;
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::WrongPhase);
        }
        if !self.with_vehicle(data, &[unit]) {
            return Err(Refusal::NotVehicle);
        }
        if self.units[unit].shots > 0 {
            return Err(Refusal::HasFired);
        }
        if facing > 5 || turning(self.units[unit].facing, facing) > self.movement_left(data, unit) {
            return Err(Refusal::TooFar);
        }
        Ok(())
    }

    /// The units that act as one with this one, itself included, in order. Alone, only itself.
    #[must_use]
    pub fn group(&self, unit: usize) -> Vec<usize> {
        let Some(group) = self.units.get(unit).and_then(|unit| unit.group) else {
            return vec![unit];
        };
        (0..self.units.len())
            .filter(|other| {
                self.units[*other].group == Some(group) && self.units[*other].state != State::Lost
            })
            .collect()
    }

    /// Whether a unit stands for its group. Units on their own do.
    #[must_use]
    pub fn leads(&self, unit: usize) -> bool {
        self.units[unit].group.is_none() || self.group(unit).first() == Some(&unit)
    }

    /// Whether a steady leader is in the hexagon of a unit. Vehicles and other leaders do without.
    #[must_use]
    pub fn is_led(&self, data: &GameData, unit: usize) -> bool {
        let own = &self.units[unit];
        let kind = &data.units[&own.kind];
        !kind.leader
            && !kind.is_vehicle()
            && self.units.iter().any(|other| {
                other.hex == own.hex
                    && other.state == State::Good
                    && self.teams[other.side] == self.teams[own.side]
                    && data.units[&other.kind].leader
            })
    }

    /// Whether nothing can break a unit: a leader is there, and it has lost less than half of its
    /// men. In a group, all the teams count together.
    #[must_use]
    pub fn is_firm(&self, data: &GameData, unit: usize) -> bool {
        let group = self.group(unit);
        let whole: u32 = group
            .iter()
            .map(|unit| u32::from(data.units[&self.units[*unit].kind].strength))
            .sum();
        self.is_led(data, unit) && 2 * u32::from(self.men(unit)) > whole
    }

    /// How well a unit holds, out of 10. A group holds better than its steadiest team, and a
    /// leader helps.
    #[must_use]
    pub fn morale(&self, data: &GameData, unit: usize) -> u8 {
        let group = self.group(unit);
        let best = group
            .iter()
            .map(|unit| data.units[&self.units[*unit].kind].morale + self.units[*unit].rank)
            .max();
        let led = if self.is_led(data, unit) { LED_MORALE } else { 0 };
        best.unwrap_or(0) + u8::from(group.len() > 1) + led
    }

    /// Whether these units can join.
    ///
    /// # Errors
    /// Why they cannot.
    pub fn can_join(&self, data: &GameData, units: &[usize]) -> Result<(), Refusal> {
        self.check(units)?;
        if self.clock.phase != Phase::Movement {
            return Err(Refusal::NotRegrouping);
        }
        if units.len() < 2 {
            return Err(Refusal::BadUnits);
        }
        let team = |unit: &usize| {
            let kind = &data.units[&self.units[*unit].kind];
            kind.counted == Counted::Men && !kind.precise && !kind.leader && !kind.civilian
        };
        if !units.iter().all(team) {
            return Err(Refusal::NotTeams);
        }
        self.whole(units)
    }

    /// Checks that no group is torn apart.
    pub(crate) fn whole(&self, units: &[usize]) -> Result<(), Refusal> {
        let whole = |unit: &usize| self.group(*unit).iter().all(|other| units.contains(other));
        units.iter().all(whole).then_some(()).ok_or(Refusal::Joined)
    }

    /// Keeps the groups in step: seen as one, and dissolved when a single team is left or when
    /// they are scattered.
    fn tie(&mut self) {
        for unit in 0..self.units.len() {
            if self.units[unit].group.is_none() {
                continue;
            }
            let group = self.group(unit);
            let hex = self.units[unit].hex;
            let lost = self.units[unit].state == State::Lost;
            if lost || group.len() < 2 || group.iter().any(|other| self.units[*other].hex != hex) {
                for other in group.into_iter().filter(|_| !lost).chain([unit]) {
                    self.units[other].group = None;
                }
            } else if group.iter().any(|other| self.units[*other].spotted) {
                for other in group {
                    self.units[other].spotted = true;
                }
            }
        }
    }
}

/// Sixths of a turn between two sides of a hexagon, the shortest way.
pub(crate) fn turning(from: u8, to: u8) -> u8 {
    let gap = from.abs_diff(to) % 6;
    gap.min(6 - gap)
}

/// The scenario called `key`, or the first one, with its key.
#[must_use]
pub fn choose<'data>(data: &'data GameData, key: Option<&str>) -> Option<(&'data String, &'data Scenario)> {
    match key {
        Some(key) => data.scenarios.get_key_value(key),
        None => data.scenarios.first_key_value(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn at(position: &str) -> Hex {
        parse_position(position).expect(position)
    }

    /// The first scenario, at the first movement phase. Units 0 to 5 are French, in B2, C3, B4,
    /// B4, B8 and C8; units 6 to 10 are German, in G5, G5, I7, L2 and I7.
    fn moving() -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let (_, scenario) = choose(&data, Some("farm")).expect("farm");
        let mut battle = Battle::new(&data, scenario, 1);
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        (data, battle)
    }

    fn go(units: &[usize], to: &str) -> Order {
        Order::Move {
            units: units.to_vec(),
            to: at(to),
        }
    }

    #[test]
    fn a_scenario_is_set_up() {
        let (data, battle) = moving();
        assert_eq!(choose(&data, Some("unknown")), None);
        assert_eq!(choose(&data, None), choose(&data, Some("farm")));
        assert_eq!(
            (battle.units.len(), battle.teams.as_slice()),
            (11, [1, 2].as_slice())
        );
        let seen: Vec<_> = battle
            .seen_at(0, at("G5"))
            .map(|unit| (unit.side, unit.kind.as_str()))
            .collect();
        assert_eq!(seen, [(1, "german_rifle_squad"); 2]);
    }

    #[test]
    fn terrain_costs_movement_points() {
        let (data, battle) = moving();
        let reach = battle.reach(&data, &[1]).expect("reach");
        // From the edge of the wood: open ground costs 1, the wood 3.
        assert_eq!(reach.cost(at("D3")), Some(1));
        assert_eq!(reach.cost(at("C2")), Some(3));
        assert_eq!(reach.cost(at("G4")), Some(5));
        assert_eq!(reach.cost(at("J3")), None);
        assert_eq!(reach.cost(at("C3")), None, "staying is not moving");
        assert_eq!(reach.path(at("D3")), [at("C3"), at("D3")]);
    }

    #[test]
    fn a_unit_moves_until_its_points_are_spent() {
        let (data, mut battle) = moving();
        let event = battle.apply(&data, go(&[1], "E3")).expect("move");
        let Event::Moved { units, path, .. } = event else {
            panic!("{event:?}")
        };
        assert_eq!((units, path.len()), (vec![1], 3));
        assert_eq!(
            (battle.units[1].hex, battle.movement_left(&data, 1)),
            (at("E3"), 4)
        );
        assert_eq!(battle.apply(&data, go(&[1], "J3")), Err(Refusal::TooFar));
        battle.apply(&data, go(&[1], "I3")).expect("move again");
        assert_eq!(battle.movement_left(&data, 1), 0);
        assert!(battle.reach(&data, &[1]).expect("reach").stops().is_empty());
    }

    #[test]
    fn a_pile_moves_together_or_splits() {
        let (data, mut battle) = moving();
        battle.apply(&data, go(&[2, 3], "C5")).expect("together");
        assert_eq!((battle.units[2].hex, battle.units[3].hex), (at("C5"), at("C5")));
        battle.apply(&data, go(&[3], "D5")).expect("alone");
        assert_eq!((battle.units[2].hex, battle.units[3].hex), (at("C5"), at("D5")));
        // The pile goes at the pace of its slowest unit.
        battle.units[2].hex = at("D5");
        let (tired, fresh) = (battle.movement_left(&data, 3), battle.movement_left(&data, 2));
        assert!(tired < fresh);
        let farthest = battle.reach(&data, &[2, 3]).expect("reach");
        assert!(
            farthest
                .stops()
                .iter()
                .all(|hex| farthest.cost(*hex) <= Some(tired))
        );
    }

    #[test]
    fn a_full_hexagon_is_crossed_but_not_joined() {
        let (data, mut battle) = moving();
        for unit in [0, 2, 3] {
            battle.units[unit].hex = at("D3");
        }
        let reach = battle.reach(&data, &[1]).expect("reach");
        assert_eq!(reach.cost(at("D3")), None);
        assert!(reach.crosses(at("D3")) && reach.crossed().any(|hex| hex == at("D3")));
        assert_eq!(battle.apply(&data, go(&[1], "D3")), Err(Refusal::Full));
        assert_eq!(battle.obstacle(&data, &[], at("D3")), Refusal::BadUnits);
        // With two units there, one more fits but not two.
        battle.units[0].hex = at("C3");
        assert!(battle.reach(&data, &[1]).expect("one").cost(at("D3")).is_some());
        assert!(
            battle
                .reach(&data, &[0, 1])
                .expect("two")
                .cost(at("D3"))
                .is_none()
        );
    }

    #[test]
    fn enemies_block_the_way() {
        let (data, mut battle) = moving();
        battle.units[1].hex = at("F5");
        let reach = battle.reach(&data, &[1]).expect("reach");
        assert_eq!(reach.cost(at("G5")), None);
        assert!(!reach.crosses(at("G5")));
    }

    #[test]
    fn wrong_orders_are_refused_and_change_nothing() {
        let (data, mut battle) = moving();
        let before = battle.clone();
        for (order, refusal) in [
            (go(&[], "D3"), Refusal::BadUnits),
            (go(&[99], "D3"), Refusal::BadUnits),
            (go(&[1, 99], "D3"), Refusal::BadUnits),
            (go(&[1, 1], "D3"), Refusal::BadUnits),
            (go(&[6], "F5"), Refusal::NotYours),
            (go(&[0, 1], "D3"), Refusal::Apart),
            (go(&[1], "N10"), Refusal::TooFar),
            (go(&[1], "C3"), Refusal::TooFar),
            (go(&[1], "G5"), Refusal::Enemy),
        ] {
            assert_eq!(battle.apply(&data, order), Err(refusal));
        }
        assert_eq!(battle, before);
        assert_eq!(battle.movement_left(&data, 99), 0);
        battle.apply(&data, Order::EndPhase).expect("next phase");
        assert_eq!(battle.apply(&data, go(&[1], "D3")), Err(Refusal::WrongPhase));
    }

    #[test]
    fn points_come_back_and_the_battle_ends() {
        let (data, mut battle) = moving();
        battle.apply(&data, go(&[1], "E3")).expect("move");
        battle.apply(&data, Order::EndPhase).expect("next phase");
        assert_eq!(battle.units[1].spent, 0);
        let mut last = None;
        while !battle.is_over() {
            last = battle.apply(&data, Order::EndPhase).ok();
        }
        assert_eq!(last, Some(Event::Over));
        assert_eq!(battle.apply(&data, Order::EndPhase), Err(Refusal::Over));
        assert_eq!(battle.reach(&data, &[1]), Err(Refusal::Over));
    }

    #[test]
    fn the_same_orders_give_the_same_battle() {
        let (data, mut battle) = moving();
        battle.apply(&data, go(&[2, 3], "D5")).expect("move");
        battle.apply(&data, Order::EndPhase).expect("next phase");
        let mut replayed = Battle::new(&data, &data.scenarios["farm"], 1);
        for order in battle.orders.clone() {
            replayed.apply(&data, order).expect("same order");
        }
        assert_eq!(replayed, battle);
    }

    /// The farm, where the German scouts, expected in L2, arrive at the second turn.
    fn waiting() -> (GameData, Battle) {
        let (data, _) = moving();
        let mut scenario = data.scenarios["farm"].clone();
        scenario.sides[1].units[1].turn = 2;
        let battle = Battle::new(&data, &scenario, 1);
        (data, battle)
    }

    /// Ends the phases until reinforcements arrive.
    fn wait(data: &GameData, battle: &mut Battle) -> (Clock, Vec<usize>) {
        loop {
            match battle.apply(data, Order::EndPhase).expect("next phase") {
                Event::PhaseBegan { clock, arrived, .. } if !arrived.is_empty() => return (clock, arrived),
                Event::Over => panic!("nobody came"),
                _ => {}
            }
        }
    }

    #[test]
    fn reinforcements_arrive_at_their_turn() {
        let (data, mut battle) = waiting();
        assert_eq!((battle.units.len(), battle.arrivals.len()), (10, 1));
        let (clock, arrived) = wait(&data, &mut battle);
        assert_eq!((clock.turn, clock.active, clock.phase), (2, 1, Phase::Rally));
        assert_eq!((arrived, battle.arrivals.len()), (vec![10], 0));
        assert_eq!(battle.units[10].hex, at("L2"));
        assert_eq!(battle.units[10].kind, "german_scout_squad");
    }

    #[test]
    fn reinforcements_find_room_nearby_or_wait() {
        let (data, mut battle) = waiting();
        // An enemy sits where they are expected.
        battle.units[0].hex = at("L2");
        wait(&data, &mut battle);
        assert_eq!(battle.units[10].hex.distance(at("L2")), 1);

        let (data, mut battle) = waiting();
        let around: Vec<Hex> = data.maps["farm"]
            .hexes()
            .map(|(hex, _)| hex)
            .filter(|hex| hex.distance(at("L2")) <= ENTRY)
            .collect();
        let guard = battle.units[0].clone();
        battle.units.extend(around.iter().map(|hex| BattleUnit {
            hex: *hex,
            ..guard.clone()
        }));
        while battle.clock.turn < 3 {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        assert_eq!(battle.arrivals.len(), 1, "no room at the second turn");
        battle.units.truncate(10);
        assert_eq!(wait(&data, &mut battle).0.turn, 3);
    }

    #[test]
    fn a_team_that_expects_reinforcements_is_not_beaten() {
        let (data, mut battle) = waiting();
        for unit in battle.units.iter_mut().filter(|unit| unit.side == 1) {
            unit.state = State::Lost;
        }
        assert!(!battle.is_over());
        wait(&data, &mut battle);
        battle.units[10].state = State::Lost;
        assert!(battle.is_over());
    }

    /// The same, with a vehicle instead of unit 1, that the woods and the houses stop.
    fn driving() -> (GameData, Battle) {
        let (mut data, mut battle) = moving();
        let mut tank = data.units[&battle.units[1].kind].clone();
        tank.armour = Some(crate::data::Armour { front: 3, side: 1 });
        data.units.insert("tank".into(), tank);
        battle.units[1].kind = "tank".into();
        let map = data.maps.get_mut("farm").expect("farm");
        map.close_to_vehicles(&["wood", "house"]);
        (data, battle)
    }

    #[test]
    fn vehicles_go_round_woods_and_houses() {
        let (data, mut battle) = driving();
        let reach = battle.reach(&data, &[1]).expect("reach");
        assert_eq!(reach.cost(at("D3")), Some(1));
        assert_eq!((reach.cost(at("C2")), reach.cost(at("G4"))), (None, None));
        assert_eq!(battle.apply(&data, go(&[1], "C2")), Err(Refusal::Impassable));
        battle.apply(&data, go(&[1], "D3")).expect("move");
        assert_eq!(battle.units[1].facing, at("C3").direction(at("D3")));
    }

    #[test]
    fn vehicles_turn_for_movement_points() {
        let (data, mut battle) = driving();
        battle.units[1].facing = 0;
        let turn = |unit, facing| Order::Turn { unit, facing };
        assert_eq!(battle.apply(&data, turn(0, 1)), Err(Refusal::NotVehicle));
        assert_eq!(battle.apply(&data, turn(1, 6)), Err(Refusal::TooFar));
        let before = battle.movement_left(&data, 1);
        battle.apply(&data, turn(1, 4)).expect("turn");
        assert_eq!(battle.units[1].facing, 4);
        assert_eq!(battle.movement_left(&data, 1), before - 2, "the shortest way");
        battle.apply(&data, turn(1, 1)).expect("turn again");
        battle.units[1].spent = before;
        assert_eq!(battle.apply(&data, turn(1, 2)), Err(Refusal::TooFar));
    }
}
