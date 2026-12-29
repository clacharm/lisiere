//! The texts of the window, apart from the code that shows them.

use lisiere_rules::battle::{BattleUnit, Refusal, State};
use lisiere_rules::data::{Control, Counted, Terrain, Unit};
use lisiere_rules::fire::{Impact, Threat};
use lisiere_rules::turn::{Clock, Phase};

pub const HELP: &str = "Clic sur une unité, puis destination ou cible\nRecliquer : en prendre moins, puis aucune\nTab : unité suivante   Échap : désélectionner\nDeux doigts, clic droit ou flèches : déplacer\nPincer ou molette : zoom\nEspace : recentrer";
pub const NOTHING_CHOSEN: &str = "Survolez la carte, ou cliquez sur un hexagone.";
pub const COUNTER_LEGEND: &str = "Pion : hommes ; feu, portée, moral.";

pub fn end_phase(phase: Phase) -> String {
    if phase == Phase::Movement {
        "Finir le mouvement (Entrée)".into()
    } else {
        "Finir le tir (Entrée)".into()
    }
}

pub fn shot(units: usize) -> String {
    match units {
        1 => "Clic : tirer. Chances de toucher :".into(),
        _ => format!("Clic : tirer à {units} unités. Chances de toucher :"),
    }
}

pub fn threat(unit: &Unit, threat: Threat) -> String {
    let losses = match threat.worst {
        1 => "1 perte".into(),
        worst => format!("1 à {worst} pertes"),
    };
    format!("{} : {} %, {losses}", unit.name.fr, threat.chance)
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

pub fn over(turns: u32) -> String {
    format!("Fin de la bataille\nLes {turns} tours sont joués.")
}

pub fn arrival(cost: u8) -> String {
    format!("Clic : s'y déplacer ({cost} points)")
}

pub fn forbidden(why: Refusal) -> String {
    format!("Impossible : {why}")
}

pub fn who(phase: Phase) -> String {
    let acts = if phase == Phase::Movement {
        "se déplace"
    } else {
        "tire"
    };
    format!("Qui {acts} ? (clic ou touches 1 à 3)")
}

pub fn pile_row(number: usize, unit: &Unit, phase: Phase, left: u8, taken: bool) -> String {
    let name = &unit.name.fr;
    if phase == Phase::Movement {
        let choice = if taken { "part" } else { "reste" };
        format!("{number}. {name} ({left} pts) : {choice}")
    } else {
        let choice = if taken { "tire" } else { "attend" };
        format!("{number}. {name} (feu {}) : {choice}", unit.fire)
    }
}

pub fn side(name: &str, control: Control, units: usize) -> String {
    let control = match control {
        Control::Human => format!("joueur, {units} unités"),
        Control::Computer => format!("ordinateur, {units} unités en vue"),
    };
    format!("{name}\n{control}")
}

pub fn clock(clock: Clock, turns: u32, side: &str) -> String {
    format!("Tour {} sur {turns}\n{side}\n{}", clock.turn, clock.phase)
}

pub fn ready(units: usize, phase: Phase) -> String {
    let act = if phase == Phase::Movement {
        "bouger"
    } else {
        "tirer"
    };
    match units {
        0 => format!("Plus aucune unité à faire {act}"),
        1 => format!("1 unité peut encore {act}"),
        _ => format!("{units} unités peuvent encore {act}"),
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

pub fn unit(unit: &Unit, now: &BattleUnit, points: u8) -> String {
    let counted = match unit.counted {
        Counted::Men => "hommes",
        Counted::Weapons => "pièces",
    };
    let broken = if now.state == State::Broken {
        "\nÀ rallier : ne bouge ni ne tire"
    } else {
        ""
    };
    let hidden = if now.spotted { "" } else { "\nCaché" };
    format!(
        "{}\n{} {counted} sur {}, {points} points\nFeu {}, portée {}, moral {}{hidden}{broken}",
        unit.name.fr,
        now.left,
        unit.strength,
        u32::from(unit.fire) * u32::from(now.left) / u32::from(unit.strength),
        unit.range,
        unit.morale
    )
}
