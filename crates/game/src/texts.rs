//! The texts of the window, apart from the code that shows them.

use lisiere_rules::battle::Refusal;
use lisiere_rules::data::{Control, Terrain, Unit};
use lisiere_rules::turn::Clock;

pub const HELP: &str = "Clic sur une unité, puis sur sa destination\nRecliquer : en prendre moins, puis aucune\nTab : unité suivante   Échap : désélectionner\nDeux doigts, clic droit ou flèches : déplacer\nPincer ou molette : zoom\nEspace : recentrer";
pub const NOTHING_CHOSEN: &str = "Survolez la carte, ou cliquez sur un hexagone.";
pub const COUNTER_LEGEND: &str = "Sur un pion : feu, portée, moral.";

pub const END_PHASE: &str = "Finir le mouvement (Entrée)";

pub fn over(turns: u32) -> String {
    format!("Fin de la bataille\nLes {turns} tours sont joués.")
}

pub fn arrival(cost: u8) -> String {
    format!("Clic : s'y déplacer ({cost} points)")
}

pub fn forbidden(why: Refusal) -> String {
    format!("Impossible : {why}")
}

pub const WHO_MOVES: &str = "Qui se déplace ? (clic ou touches 1 à 3)";

pub fn pile_row(number: usize, unit: &Unit, left: u8, taken: bool) -> String {
    let choice = if taken { "part" } else { "reste" };
    format!("{number}. {} ({left} pts) : {choice}", unit.name.fr)
}

pub fn side(name: &str, control: Control, units: usize) -> String {
    let control = match control {
        Control::Human => "joueur",
        Control::Computer => "ordinateur",
    };
    format!("{name}\n{control}, {units} unités")
}

pub fn clock(clock: Clock, turns: u32, side: &str) -> String {
    format!("Tour {} sur {turns}\n{side}\n{}", clock.turn, clock.phase)
}

pub fn ready(units: usize) -> String {
    match units {
        0 => "Plus aucune unité à bouger".into(),
        1 => "1 unité peut encore bouger".into(),
        _ => format!("{units} unités peuvent encore bouger"),
    }
}

pub fn terrain(position: &str, terrain: &Terrain) -> String {
    let sight = if terrain.blocks_sight {
        "arrête la vue"
    } else {
        "laisse voir"
    };
    format!(
        "{position} · {}\nCoût {}, abri {}, {sight}",
        terrain.name.fr, terrain.movement, terrain.cover
    )
}

pub fn objective(name: &str) -> String {
    format!("Objectif : {name}")
}

pub fn unit(unit: &Unit, left: u8) -> String {
    let scout = if unit.reconnaissance {
        "\nSpécialiste de la reconnaissance"
    } else {
        ""
    };
    format!(
        "{} ({left} pts sur {})\nFeu {}, portée {}, moral {}{scout}",
        unit.name.fr, unit.movement, unit.fire, unit.range, unit.morale
    )
}
