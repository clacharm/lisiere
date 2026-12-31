//! What is told to an outside player: only what its side sees.

use lisiere_rules::battle::{Battle, BattleUnit, Order, State};
use lisiere_rules::building::Task;
use lisiere_rules::data::{GameData, Obstacle, Scenario};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::position_name;
use lisiere_rules::turn::Phase;
use serde::Serialize;

/// Changes when a program written for the former reports would no longer understand them.
pub const VERSION: u32 = 1;

/// The most orders proposed at once.
pub const MOST_OPTIONS: usize = 40;

/// The situation of a side that must give an order.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// See [`VERSION`].
    pub version: u32,
    /// Name of the battle.
    pub battle: String,
    /// What the player reads before the battle.
    pub briefing: String,
    /// The turn being played, from 1.
    pub turn: u32,
    /// The last turn.
    pub turns: u32,
    /// The phase, such as `movement`.
    pub phase: &'static str,
    /// The side that must answer.
    pub side: String,
    /// Whether it must take every objective before the end, or keep one from the enemy.
    pub attacks: bool,
    /// Whether it is night.
    pub night: bool,
    pub objectives: Vec<Objective>,
    /// The units of this side and of its allies.
    pub friends: Vec<Unit>,
    /// The enemies that this side sees. There may be others.
    pub enemies: Vec<Unit>,
    /// The wire, mines, traps… that this side knows about.
    pub obstacles: Vec<Laid>,
    /// The orders allowed. The last one always ends the phase.
    pub options: Vec<Choice>,
    pub map: Ground,
}

/// A place to hold.
#[derive(Debug, Clone, Serialize)]
pub struct Objective {
    pub name: String,
    pub at: String,
    /// Whether the team of this side holds it.
    pub ours: bool,
}

/// A unit that this side sees.
#[derive(Debug, Clone, Serialize)]
pub struct Unit {
    /// Its number in the battle, the same until the end.
    pub id: usize,
    pub name: String,
    pub at: String,
    /// Men, or weapons, left.
    pub left: u8,
    pub fire: u8,
    /// In hexagons.
    pub range: u8,
    /// `good`, or `broken` until it rallies.
    pub state: &'static str,
    /// Whether it has armour.
    pub vehicle: bool,
    /// The vehicle that carries it. Only told for the units of the team.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aboard: Option<usize>,
}

/// An obstacle on the ground.
#[derive(Debug, Clone, Serialize)]
pub struct Laid {
    pub kind: &'static str,
    pub at: String,
}

/// An order that can be chosen.
#[derive(Debug, Clone, Serialize)]
pub struct Choice {
    /// What to answer to choose it.
    pub number: usize,
    /// What it does, in English.
    pub text: String,
}

/// The board: a letter per hexagon. Every second column (B, D, F…) sits half a hexagon lower.
#[derive(Debug, Clone, Serialize)]
pub struct Ground {
    pub width: usize,
    pub height: usize,
    /// The rows from the top, one letter per column.
    pub rows: Vec<String>,
    /// The height of each hexagon, from 0 to 3, written the same way. Empty on a flat map.
    pub levels: Vec<String>,
    pub legend: Vec<Letter>,
}

/// What a letter of the map means.
#[derive(Debug, Clone, Serialize)]
pub struct Letter {
    pub letter: char,
    pub name: String,
    pub cover: u8,
    pub blocks_sight: bool,
}

/// What the side that acts knows, with the orders that it can give.
#[must_use]
pub fn report(data: &GameData, scenario: &Scenario, battle: &Battle, options: &[Order]) -> Report {
    let acting = battle.clock.acting;
    let own = battle.teams[acting];
    let (mut friends, mut enemies) = (Vec::new(), Vec::new());
    for (id, unit) in battle.units.iter().enumerate() {
        if unit.state == State::Lost || !battle.sees(acting, unit) {
            continue;
        }
        let ours = battle.teams[unit.side] == own;
        let list = if ours { &mut friends } else { &mut enemies };
        list.push(tell_unit(data, id, unit, ours));
    }
    Report {
        version: VERSION,
        battle: scenario.name.french().to_owned(),
        briefing: scenario.briefing.french().to_owned(),
        turn: battle.clock.turn,
        turns: battle.turns,
        phase: phase(battle.clock.phase),
        side: scenario.sides[acting].name.french().to_owned(),
        attacks: own == battle.attacker,
        night: battle.clock.turn <= battle.night,
        objectives: battle
            .objectives
            .iter()
            .zip(&scenario.objectives)
            .map(|((hex, holder), objective)| Objective {
                name: objective.name.french().to_owned(),
                at: place(*hex),
                ours: *holder == Some(own),
            })
            .collect(),
        friends,
        enemies,
        obstacles: battle
            .works
            .iter()
            .filter(|work| battle.knows(acting, work))
            .map(|work| Laid {
                kind: obstacle(work.kind),
                at: place(work.hex),
            })
            .collect(),
        options: options
            .iter()
            .enumerate()
            .map(|(number, order)| Choice {
                number,
                text: tell_order(data, battle, order),
            })
            .collect(),
        map: ground(data, battle),
    }
}

fn tell_unit(data: &GameData, id: usize, unit: &BattleUnit, ours: bool) -> Unit {
    let kind = &data.units[&unit.kind];
    Unit {
        id,
        name: kind.name.french().to_owned(),
        at: place(unit.hex),
        left: unit.left,
        fire: kind.fire,
        range: kind.range,
        state: if unit.state == State::Broken {
            "broken"
        } else {
            "good"
        },
        vehicle: kind.armour.is_some(),
        aboard: unit.aboard.filter(|_| ours),
    }
}

fn ground(data: &GameData, battle: &Battle) -> Ground {
    let map = battle.map_now(data);
    let (width, height) = map.size();
    let (mut rows, mut levels) = (vec![String::new(); height], vec![String::new(); height]);
    let mut used = Vec::new();
    for (number, (hex, key)) in map.hexes().enumerate() {
        let row = number / width.max(1);
        rows[row].push(data.terrains[key].symbol);
        levels[row].push(char::from(b'0' + map.level(hex)));
        if !used.contains(&key) {
            used.push(key);
        }
    }
    if !map.is_hilly() {
        levels.clear();
    }
    let legend = used.into_iter().map(|key| {
        let terrain = &data.terrains[key];
        Letter {
            letter: terrain.symbol,
            name: terrain.name.french().to_owned(),
            cover: terrain.cover,
            blocks_sight: terrain.blocks_sight,
        }
    });
    Ground {
        width,
        height,
        legend: legend.collect(),
        rows,
        levels,
    }
}

/// An order in plain words, with what is worth knowing before choosing it.
fn tell_order(data: &GameData, battle: &Battle, order: &Order) -> String {
    let name = |unit: &usize| {
        let there = &battle.units[*unit];
        format!("{} #{unit}", data.units[&there.kind].name.french())
    };
    let names = |units: &[usize]| units.iter().map(name).collect::<Vec<_>>().join(", ");
    let from = |units: &[usize]| {
        units
            .first()
            .map_or_else(String::new, |unit| place(battle.units[*unit].hex))
    };
    match order {
        Order::Move { units, to } => {
            format!(
                "move {} from {} to {}{}",
                names(units),
                from(units),
                place(*to),
                near(data, battle, *to)
            )
        }
        Order::Turn { unit, facing } => format!("turn {} towards side {facing}", name(unit)),
        Order::Fire { units, at } => {
            let threats = battle.aim(data, units, *at).unwrap_or_default();
            let chances: Vec<_> = threats
                .iter()
                .map(|threat| {
                    format!(
                        "{} ({} % to hit, at most {} lost)",
                        name(&threat.unit),
                        threat.chance,
                        threat.worst
                    )
                })
                .collect();
            format!(
                "fire with {} from {} at {}: {}",
                names(units),
                from(units),
                place(*at),
                chances.join(", ")
            )
        }
        Order::Strike { support, at } => {
            let aircraft = &data.aircraft[&battle.air[*support].aircraft];
            format!("call {} on {}", aircraft.name.french(), place(*at))
        }
        Order::Flare { at } => format!("light up {}", place(*at)),
        Order::Rally { unit } => format!("rally {}", name(unit)),
        Order::Join { units } => format!("join {} into one unit", names(units)),
        Order::Split { unit } => format!("part the group of {}", name(unit)),
        Order::Board { units, carrier } => format!("put {} aboard {}", names(units), name(carrier)),
        Order::Alight { carrier } => format!("put down everyone aboard {}", name(carrier)),
        Order::Clear { unit, at } => format!("clear the obstacle in {} with {}", place(*at), name(unit)),
        Order::Work { unit, task, at } => format!("{} in {} with {}", work(*task), place(*at), name(unit)),
        Order::EndPhase => "end this phase".into(),
        Order::Sink { boat, .. } => format!("hide {} under the water", name(boat)),
        Order::Raise { boat, .. } => format!("blow up {} again", name(boat)),
        Order::Hide { units } => format!("hide {}", names(units)),
        Order::Pursue => "go on to take the last objectives".into(),
    }
}

/// The terrain of a hexagon, and the nearest objective still to take.
fn near(data: &GameData, battle: &Battle, hex: Hex) -> String {
    let terrain = battle.terrain(data, hex).map(|key| &data.terrains[key]);
    let ground = terrain.map_or_else(String::new, |terrain| {
        format!(" ({}, cover {})", terrain.name.french(), terrain.cover)
    });
    let own = battle.teams[battle.clock.acting];
    let wanted = battle
        .objectives
        .iter()
        .filter(|(_, holder)| *holder != Some(own));
    let far = wanted.map(|(goal, _)| (goal.distance(hex), *goal)).min();
    match far {
        Some((0, _)) => format!("{ground}, takes this objective"),
        Some((far, goal)) => format!("{ground}, {far} hexagons from objective {}", place(goal)),
        None => ground,
    }
}

fn place(hex: Hex) -> String {
    position_name(hex).unwrap_or_default()
}

const fn phase(phase: Phase) -> &'static str {
    match phase {
        Phase::Rally => "rally",
        Phase::PrepFire => "fire",
        Phase::Movement => "movement",
        Phase::DefensiveFire => "defensive fire",
        Phase::AdvancingFire => "advancing fire",
        Phase::Rout => "retreat",
        Phase::Advance => "advance",
        Phase::CloseCombat => "close combat",
    }
}

const fn obstacle(kind: Obstacle) -> &'static str {
    match kind {
        Obstacle::Wire => "wire",
        Obstacle::Mines => "mines",
        Obstacle::Shelter => "shelter",
        Obstacle::Tunnel => "tunnel",
        Obstacle::Trap => "trap",
    }
}

const fn work(task: Task) -> &'static str {
    match task {
        Task::Wire => "lay wire",
        Task::Mines => "lay mines",
        Task::Shelter => "dig a shelter",
        Task::Bridge => "build a bridge",
        Task::Demolish => "blow up the bridge",
        Task::Sabotage => "sabotage the enemy",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn data() -> GameData {
        GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data folder")
    }

    #[test]
    fn a_report_only_tells_what_the_side_sees() {
        let data = data();
        let mut hidden = 0;
        for (key, scenario) in data.scenarios.iter().filter(|(_, scenario)| scenario.turns < 20) {
            let battle = Battle::new(&data, scenario, 1);
            let options = battle.options(&data, MOST_OPTIONS);
            let report = report(&data, scenario, &battle, &options);
            let acting = battle.clock.acting;
            for (id, unit) in battle.units.iter().enumerate() {
                let told = report
                    .friends
                    .iter()
                    .chain(&report.enemies)
                    .any(|told| told.id == id);
                assert_eq!(told, battle.sees(acting, unit), "{key}: {id}");
                hidden += usize::from(!told);
            }
            let known = battle.works.iter().filter(|work| battle.knows(acting, work));
            assert_eq!(report.obstacles.len(), known.count(), "{key}");
            assert_eq!(report.map.rows.len(), report.map.height);
            assert!(
                report
                    .map
                    .rows
                    .iter()
                    .all(|row| row.chars().count() == report.map.width)
            );
        }
        assert!(hidden > 0, "some enemies hide");
    }

    #[test]
    fn every_option_is_allowed() {
        let data = data();
        let scenario = &data.scenarios["crossing"];
        let mut battle = Battle::new(&data, scenario, 3);
        for _ in 0..300 {
            if battle.is_over() {
                break;
            }
            let options = battle.options(&data, MOST_OPTIONS);
            assert!(options.len() <= MOST_OPTIONS);
            assert_eq!(options.last(), Some(&Order::EndPhase));
            for order in &options {
                assert!(battle.clone().apply(&data, order.clone()).is_ok(), "{order:?}");
            }
            assert_eq!(
                report(&data, scenario, &battle, &options).options.len(),
                options.len()
            );
            battle.apply(&data, options[0].clone()).expect("allowed");
        }
    }
}
