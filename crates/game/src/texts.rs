//! The texts of the window, apart from the code that shows them.

use lisiere_rules::battle::{BattleUnit, Refusal, State};
use lisiere_rules::data::{Terrain, Unit};
use lisiere_rules::fire::Impact;
use lisiere_rules::turn::Phase;

use crate::panel::Card;

/// What to do, and how.
pub const HELP: &[(&str, &str)] = &[
    (
        "Choisir",
        "Clic sur une unité. Recliquer : en prendre moins, puis aucune.",
    ),
    ("Agir", "Clic sur une destination ou une cible."),
    ("Unité suivante", "Tab"),
    ("Désélectionner", "Échap"),
    ("Déplacer la carte", "Deux doigts, clic droit ou flèches"),
    ("Zoomer", "Pincer ou molette. Espace : recentrer"),
    ("Lire un pion", "En haut : hommes. En bas : feu, portée, moral."),
    ("Fermer l'aide", "F1 ou le bouton ?"),
];
pub const LEVEL: &str = "Ordinateur";
pub const OBJECTIVES: &str = "Objectifs tenus";
pub const NOTHING_CHOSEN: &str = "Survolez la carte pour en savoir plus. Aide : F1 ou le bouton ?";
pub const COLUMNS: [&str; 5] = ["Effectif", "Feu", "Portée", "Moral", "Points"];
pub const BROKEN: &str = "à rallier";
pub const HIDDEN: &str = "caché";
pub const WON: &str = "Victoire !";
pub const LOST: &str = "Défaite";

/// The title of a card, when its content is not enough.
pub const fn card(card: Card) -> Option<&'static str> {
    match card {
        Card::Turn | Card::Place => None,
        Card::Sides => Some("FORCES"),
        Card::Help => Some("AIDE"),
        Card::Briefing => Some("SITUATION"),
        Card::News => Some("DERNIERS ÉVÉNEMENTS"),
        Card::Pile => Some("PILE CHOISIE"),
    }
}

/// Whether units move in this phase. They fire in the others.
pub fn on_foot(phase: Phase) -> bool {
    matches!(phase, Phase::Movement | Phase::Advance)
}

pub fn end_phase(phase: Phase) -> String {
    if phase == Phase::Advance {
        "Finir l'avance (Entrée)".into()
    } else if on_foot(phase) {
        "Finir le mouvement (Entrée)".into()
    } else {
        "Finir le tir (Entrée)".into()
    }
}

pub fn shot(units: usize) -> String {
    match units {
        1 => "Clic : tirer".into(),
        _ => format!("Clic : tirer à {units} unités"),
    }
}

pub fn losses(worst: u8) -> String {
    match worst {
        1 => "1 perte".into(),
        worst => format!("1 à {worst} pertes"),
    }
}

pub fn impact(unit: &Unit, impact: Impact) -> String {
    let name = &unit.name.fr;
    let losses = match impact.losses {
        0 => return format!("{name} : aucun effet"),
        1 => "1 perte".into(),
        losses => format!("{losses} pertes"),
    };
    match impact.state {
        State::Good => format!("{name} : {losses}"),
        State::Broken => format!("{name} : {losses}, à rallier"),
        State::Lost => format!("{name} : hors de combat !"),
    }
}

pub const AMBUSH: &str = "Embuscade ! Un ennemi était caché là.";

pub fn spotted(unit: &Unit) -> String {
    format!("{} : l'ennemi vous a repéré", unit.name.fr)
}

pub fn rallied(unit: &Unit) -> String {
    format!("{} : se rallie", unit.name.fr)
}

pub fn held(held: usize, objectives: usize) -> String {
    format!("Objectifs tenus : {held} sur {objectives}")
}

pub const COMPUTER_PLAYS: &str = "L'ordinateur joue…";

pub const ASSAULT: &str = "Clic : donner l'assaut. Corps à corps à la fin de l'avance.";

pub fn fight(place: &str, winner: &str) -> String {
    format!("Corps à corps en {place} : {winner} l'emporte")
}

pub fn enemy_fire(name: Option<&str>) -> String {
    name.map_or_else(
        || "L'ennemi tire, sans se montrer :".into(),
        |name| format!("L'ennemi tire ({name}) :"),
    )
}

pub const ENEMY_AMBUSHED: &str = "L'ennemi est tombé sur vos hommes cachés.";

pub fn arrival(cost: u8) -> String {
    format!("Clic : s'y déplacer ({cost} points)")
}

pub fn forbidden(why: Refusal) -> String {
    format!("Impossible : {why}")
}

pub fn who(phase: Phase) -> String {
    let acts = if on_foot(phase) { "se déplace" } else { "tire" };
    format!("Qui {acts} ? (clic ou touches 1 à 3)")
}

/// What a unit of the pile will do, and with what.
pub fn choice(unit: &Unit, phase: Phase, left: u8, taken: bool) -> String {
    if on_foot(phase) {
        let choice = if taken { "part" } else { "reste" };
        format!("{left} pts, {choice}")
    } else {
        let choice = if taken { "tire" } else { "attend" };
        format!("feu {}, {choice}", unit.fire)
    }
}

/// How many units a side has: those of the enemy are only the ones in sight.
pub fn units(count: usize, own: bool) -> String {
    let plural = if count > 1 { "s" } else { "" };
    let sight = if own { "" } else { " en vue" };
    format!("{count} unité{plural}{sight}")
}

pub fn turn(turn: u32, turns: u32) -> String {
    format!("Tour {turn} sur {turns}")
}

pub fn ready(units: usize, phase: Phase) -> String {
    let act = if on_foot(phase) { "bouger" } else { "tirer" };
    match units {
        0 => format!("Plus aucune unité à faire {act}"),
        1 => format!("1 unité peut encore {act}"),
        _ => format!("{units} unités peuvent encore {act}"),
    }
}

/// The labels and values of a terrain.
pub fn terrain(terrain: &Terrain) -> [(&'static str, String); 3] {
    let sight = if terrain.blocks_sight {
        "arrêtée"
    } else {
        "libre"
    };
    [
        ("Coût d'entrée", terrain.movement.to_string()),
        ("Abri", terrain.cover.to_string()),
        ("Vue", sight.into()),
    ]
}

pub fn objective(name: &str, held: bool) -> String {
    let state = if held { "tenu" } else { "à prendre" };
    format!("Objectif {state} : {name}")
}

/// The values of a unit, in the order of [`COLUMNS`].
pub fn values(unit: &Unit, now: &BattleUnit, points: u8) -> [String; 5] {
    let fire = u32::from(unit.fire) * u32::from(now.left) / u32::from(unit.strength);
    [
        format!("{}/{}", now.left, unit.strength),
        fire.to_string(),
        unit.range.to_string(),
        unit.morale.to_string(),
        points.to_string(),
    ]
}
