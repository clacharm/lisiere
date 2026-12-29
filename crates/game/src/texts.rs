//! The texts of the window, apart from the code that shows them.

use lisiere_rules::data::{Control, Terrain, Unit};
use lisiere_rules::turn::Clock;

pub const HELP: &str = "Clic sur une unité, puis sur sa destination\nPile : recliquer pour choisir une seule unité\nDeux doigts, clic droit ou flèches : déplacer\nPincer ou molette : zoom\nEspace : recentrer";
pub const NOTHING_CHOSEN: &str = "Survolez la carte, ou cliquez sur un hexagone.";
pub const COUNTER_LEGEND: &str = "Sur un pion : feu, portée, moral.";

pub const END_PHASE: &str = "Finir le mouvement (Entrée)";

pub fn over(turns: u32) -> String {
    format!("Fin de la bataille\nLes {turns} tours sont joués.")
}

pub fn arrival(cost: u8) -> String {
    format!("Clic : s'y déplacer ({cost} points)")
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

pub fn unit(unit: &Unit, side: &str, left: u8) -> String {
    let scout = if unit.reconnaissance {
        "\nSpécialiste de la reconnaissance"
    } else {
        ""
    };
    format!(
        "{}\n{side}\nFeu {}, portée {}, moral {}\nMouvement : {left} sur {}{scout}",
        unit.name.fr, unit.fire, unit.range, unit.morale, unit.movement
    )
}
