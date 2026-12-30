//! The texts of the window, apart from the code that shows them.

use bevy::color::Color;
use lisiere_outside::ask::{Player, Silence};
use lisiere_rules::air::Raid;
use lisiere_rules::battle::{BattleUnit, Order, Refusal, State};
use lisiere_rules::building::{Done, Task};
use lisiere_rules::computer::Level;
use lisiere_rules::data::{Aircraft, Armour, Flak, Landscape, Obstacle, Terrain, Unit};
use lisiere_rules::fire::Impact;
use lisiere_rules::generator::Kind;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::position_name;
use lisiere_rules::turn::Phase;
use lisiere_rules::veterans::Roster;

use std::collections::BTreeMap;

use crate::editor::Dial;
use crate::play::{News, Selection, Tone};
use crate::tips::{Hold, Role};
use crate::troops::Choice;
use crate::ui::Slot;
use crate::{Editing, Game, draft};

/// What to do, and how.
pub const HELP: &[(&str, &str)] = &[
    (
        "Choisir",
        "Clic sur une unité. Recliquer : en prendre moins, puis aucune.",
    ),
    ("Agir", "Clic sur une destination ou une cible."),
    ("Finir la phase", "Entrée, ou le bouton noir"),
    ("Unité suivante", "Tab"),
    ("Désélectionner", "Échap"),
    ("Voir ses troupes", "T"),
    ("Revoir la mission", "O, ou le bouton « Mission »"),
    (
        "Demander conseil",
        "C, ou le bouton « Conseil » : le meilleur ordre que trouve l'ordinateur au niveau difficile. Il ne sait que ce que vous voyez.",
    ),
    (
        "Astuces",
        "I, ou le bouton : à quoi sert chaque troupe, et avec quoi attaquer chaque ennemi en vue.",
    ),
    ("Déplacer la carte", "Deux doigts, clic droit ou flèches"),
    ("Zoomer", "Pincer ou molette. Espace : recentrer"),
    ("Lire un pion", "En haut : hommes. En bas : feu, portée, moral."),
    ("Pastille verte", "Nombre d'unités qui peuvent encore agir."),
    (
        "Mortiers et canons",
        "Ils règlent leur tir : chaque tir sur la même case ou une case voisine ajoute 25 % de puissance au suivant, jusqu'à 75 %. Bouger ou viser ailleurs annule le réglage.",
    ),
    (
        "Appui aérien",
        "Pendant le tir : V ou le bouton, puis une case que vos hommes voient. Un chasseur mitraille 1 case, un bombardier en touche 2 ou 3 en ligne. Il frappe après votre mouvement, peut dévier d'une case, et n'épargne pas vos troupes. Une pièce antiaérienne ennemie peut l'abattre : chacune ne tire que sur un avion par tour.",
    ),
    (
        "Nuit",
        "On ne voit qu'à 3 cases, mais un tir trahit celui qui tire. F ou le bouton, pendant un tir : une fusée éclaire une case et tout ce qui est à 2 cases.",
    ),
    (
        "Rallier",
        "Au début du tour, clic sur l'unité démoralisée. Un camarade valide sur la case aide, un chef encore plus.",
    ),
    (
        "Chef",
        "Les unités à pied et les canons de sa case tirent, marchent et tiennent mieux. Elles ne craquent pas avant 50 % de pertes. Il aide aussi à rallier, jusqu'aux cases voisines.",
    ),
    (
        "Joindre",
        "Pendant le mouvement : 2 ou 3 équipes d'une case font un seul pion, qui tire et tient mieux, mais reçoit tout le feu.",
    ),
    (
        "Caché",
        "Tireurs d'élite à l'abri, commandos et corps franc partout, tant que l'ennemi ne les repère pas.",
    ),
    (
        "À l'abri",
        "Les autres équipes sont protégées, mais l'ennemi les voit.",
    ),
    (
        "Blindés",
        "Flèche jaune : l'avant, mieux protégé. Pivoter : R ou les boutons. Il faut une arme qui perce, ou le corps à corps.",
    ),
    (
        "Transport",
        "Pendant le mouvement, sur la même case : E ou le bouton. Le véhicule roule, puis débarque. S'il est détruit, ses passagers souffrent.",
    ),
    (
        "Sapeurs",
        "Sans avoir bougé, sur leur case ou à côté : dégager, poser barbelés et mines, retrancher, construire ou faire sauter un pont. Chaque ouvrage prend une charge. Ils repèrent les mines voisines.",
    ),
    (
        "Commandos",
        "Se cachent partout, même à découvert, mais mieux à l'abri. Leurs charges détruisent ponts, obstacles, véhicules et canons voisins. L'explosion les trahit.",
    ),
    (
        "Barbelés, mines",
        "Les barbelés ralentissent et arrêtent l'avance à pied. Les mines ennemies sont cachées et sautent quand on entre.",
    ),
    (
        "Renforts",
        "Des unités peuvent arriver en cours de partie. Mes troupes (T) dit quand et où.",
    ),
    (
        "Menu, sauvegarder",
        "F10, F5. La partie en cours est aussi gardée toute seule.",
    ),
    ("Aide, réglages, muet", "F1, F2, M"),
];
pub const HELP_TITLE: &str = "Aide";
pub const RULES: &str = "Règles";
pub const ALL_RULES: &str = "Toutes les règles";

/// The button that shows the rules of a unit.
pub fn rules_of(unit: &Unit) -> String {
    format!("Règles : {}", unit.name.fr)
}

/// The values of a unit, all on a line.
pub fn figures(unit: &Unit) -> String {
    let mut text = format!(
        "Effectif {}, feu {}, portée {}, moral {}, mouvement {}",
        unit.strength, unit.fire, unit.range, unit.morale, unit.movement
    );
    if let Some(armour) = unit.armour {
        text = format!(
            "{text}, blindage {} de face et {} de flanc",
            armour.front, armour.side
        );
    }
    if unit.pierce > 0 {
        text = format!("{text}, perce {}", unit.pierce);
    }
    if unit.charges > 0 {
        text = format!("{text}, charges {}", unit.charges);
    }
    text
}
pub const SETTINGS: &str = "Réglages";
pub const CLOSE: &str = "Fermer";
pub const TROOPS: &str = "Mes troupes";
pub const SORT: &str = "Trier :";
pub const SORT_BUSY: &str = "À jouer d'abord";
pub const SORT_FIXED: &str = "Ordre fixe";
/// The parts of the list of troops, when it is sorted by what they can still do.
pub const PARTS: [&str; 4] = [
    "À jouer maintenant",
    "Plus tard, ou sans cible",
    "Tour terminé",
    "Perdues",
];
pub const TROOPS_BUTTON: &str = "Troupes";
pub const CHIPS: &str = "Vert : possible maintenant. Gris : plus tard dans le tour, ou sans cible.";
pub const SOUND: &str = "Son";
pub const LOUDER: &str = "Plus fort";
pub const QUIETER: &str = "Moins fort";
pub const MUTE: &str = "Muet";
pub const MUTED: &str = "coupé";
pub const LEVEL: &str = "Niveau de l'ordinateur";
pub const RIVAL: &str = "Adversaire";
pub const COMPUTER: &str = "Ordinateur du jeu";
pub const LOOK_FOR_MODELS: &str = "Chercher une IA sur ce poste";
pub const LOOKING: &str = "Recherche d'Ollama…";
pub const NO_MODEL: &str = "Aucun modèle trouvé : Ollama n'est pas lancé, ou n'en a pas encore.";
pub const RIVAL_NOTE: &str = "Une IA extérieure ne reçoit que ce que voit son camp. Elle peut mettre plusieurs \
    secondes par ordre. Si elle ne répond plus, l'ordinateur reprend.";
pub const BROKEN: &str = "à rallier";
pub const HIDDEN: &str = "caché";
pub const SPOTTED: &str = "repéré";
pub const COVERED: &str = "Équipes ordinaires : protégées, mais visibles.";
pub const GONE: &str = "hors de combat";
pub const DONE: &str = "a fini";
pub const WON: &str = "Victoire !";
pub const LOST: &str = "Défaite";
pub const OVER: &str = "La bataille est finie";
pub const YOU_PLAY: &str = "À vous de jouer";
pub const COMPUTER_PLAYS: &str = "L'ordinateur joue";
pub const EDITOR: &str = "Éditeur de cartes";
pub const ALWAYS_SAVED: &str = "Chaque changement est enregistré aussitôt.";
pub const MAP: &str = "Carte";
pub const SCENARIO: &str = "Scénario";
pub const KEEP: &str = "Enregistrer";
pub const NOT_KEPT: &str = "Carte non enregistrée : aucun dossier pour la garder.";
pub const MY_MAP: &str = "Ma carte";
pub const MY_MAPS: &str = "Mes cartes";
pub const NO_OWN_MAP: &str = "Aucune carte pour l'instant.";
pub const GAME_MAPS: &str = "Partir d'une copie d'une carte du jeu";
pub const NEW_MAP: &str = "Nouvelle carte";
pub const NO_MAP: &str = "Carte introuvable";
pub const DRAFTS: &str = "Éditeur de scénarios";
pub const MY_SCENARIO: &str = "Mon scénario";
pub const MY_SCENARIOS: &str = "Mes scénarios";
pub const NO_OWN_SCENARIO: &str = "Aucun scénario pour l'instant.";
pub const NO_SCENARIO: &str = "Scénario introuvable";
pub const NEW_SCENARIO: &str = "Nouveau scénario : choisissez sa carte";
pub const GAME_SCENARIOS: &str = "Partir d'une copie d'un scénario du jeu";
pub const SCENARIO_OPEN: &str = "Ce scénario est ouvert : ouvrez-en un autre avant de le supprimer.";
pub const SCENARIO_NOT_KEPT: &str = "Scénario non enregistré : aucun dossier pour le garder.";
pub const EDIT_AGAIN: &str = "Modifier ce scénario";
pub const ATTACKERS: &str = "Attaquants";
pub const DEFENDERS: &str = "Défenseurs";
pub const NAME: &str = "Nom";
pub const BRIEFING: &str = "Présentation";
pub const NO_BRIEFING: &str = "Aucune présentation.";
pub const WRITE: &str = "Écrire";
pub const TURNS: &str = "Nombre de tours";
pub const TRY: &str = "Essayer la bataille, en jouant :";
pub const TO_FINISH: &str = "Avant de jouer, il reste à corriger :";
pub const ADD_SIDE: &str = "Ajouter un camp";
pub const REMOVE_SIDE: &str = "Retirer ce camp";
pub const NATION: &str = "Nation (en changer retire ses unités)";
pub const TEAM: &str = "Équipe (même numéro : alliés)";
pub const ATTACKS: &str = "Attaque : doit tenir tous les objectifs";
pub const DEFENDS: &str = "Défend";
pub const LET_ATTACK: &str = "Faire attaquer";
pub const ORDER: &str = "Les camps jouent dans cet ordre.";
pub const REMOVE: &str = "Retirer";
pub const PUT_UNITS: &str = "Un clic sur la carte pose l'unité choisie, 3 au plus par case.";
pub const SCROLLS: &str = "La liste continue plus bas : faites-la défiler.";
pub const PUT: &str = "Poser";
pub const ARRIVALS: &str = "Arrivées";
pub const ARRIVALS_HELP: &str =
    "Réglez le tour d'arrivée. Tour 1 : là dès le début. Clic sur un nom : voir ce tour sur la carte.";
pub const NOBODY_YET: &str = "Aucune unité dans ce camp.";
pub const TAKE_UNITS: &str = "Un clic sur la carte retire une unité, de n'importe quel camp.";
pub const PUT_WORKS: &str = "Cliquez ou glissez sur la carte. Partir d'un obstacle déjà posé : en retirer.";
pub const TAKE_WORKS: &str = "Cliquez ou glissez sur la carte pour tout retirer d'une case.";
pub const PUT_GOALS: &str = "Un clic sur la carte pose un objectif ; un second clic le retire.";
pub const NO_GOAL: &str = "Aucun objectif.";
pub const ARRIVAL: &str = "Tour d'arrivée";
pub const FROM_TURN: &str = "à partir du tour";
pub const ARID: &str = "Pays aride : terre sèche, maisons en terre";
pub const NIGHT_TURNS: &str = "Tours de nuit";
pub const FLARES: &str = "Fusées éclairantes";

/// What has just been saved.
pub fn saved(map: Option<&str>, scenario: Option<&str>) -> String {
    let what = match (map, scenario) {
        (Some(map), Some(scenario)) => format!("Carte « {map} » et scénario « {scenario} » enregistrés"),
        (Some(map), None) => format!("Carte « {map} » enregistrée"),
        (None, scenario) => format!("Scénario « {} » enregistré", scenario.unwrap_or_default()),
    };
    format!("{what}. À retrouver dans le menu.")
}

/// The map of the game that a scenario used has been copied.
pub fn copied(name: &str) -> String {
    format!("« {name} » : votre copie. La carte du jeu ne change pas.")
}

/// What no longer had its place on the map.
pub fn refitted(moved: usize, lost: usize) -> String {
    let mut text = format!("La carte a changé. Déplacés sur la case possible la plus proche : {moved}.");
    if lost > 0 {
        text.push_str(&format!(" Retirés, faute de place : {lost}."));
    }
    text
}

pub const fn editing(editing: Editing) -> &'static str {
    match editing {
        Editing::Map => EDITOR,
        Editing::Scenario => DRAFTS,
    }
}

pub const fn draft_tab(tab: draft::Tab) -> &'static str {
    match tab {
        draft::Tab::Battle => "Bataille",
        draft::Tab::Sides => "Camps",
        draft::Tab::Units => "Unités",
        draft::Tab::Works => "Obstacles",
        draft::Tab::Air => "Avions",
        draft::Tab::Goals => "Objectifs",
    }
}

pub fn numbered_side(number: usize) -> String {
    format!("Camp {number}")
}

pub fn numbered_goal(number: usize) -> String {
    format!("Objectif {number}")
}

/// How many units of a side come at each turn: `(turn, units)`.
pub fn waves(waves: &BTreeMap<u32, usize>) -> String {
    if waves.is_empty() {
        return "Aucune unité.".into();
    }
    let list: Vec<String> = waves
        .iter()
        .map(|(turn, units)| format!("tour {turn} : {units}"))
        .collect();
    format!("Unités du camp, {}", list.join(", "))
}

/// A line of the arrivals: how many units of a type, and where.
pub fn entry(unit: &str, places: &[String]) -> String {
    format!("{} × {unit}", places.len())
}

pub fn map_used(scenario: &str) -> String {
    format!("Cette carte sert au scénario « {scenario} » : supprimez-le d'abord.")
}

pub const MAP_OPEN: &str = "Cette carte est ouverte : ouvrez-en une autre avant de la supprimer.";
pub const OPEN: &str = "Ouvrir";
pub const RENAME: &str = "Renommer";
pub const TYPING: &str = "Tapez le nom, puis Entrée. Échap : annuler.";
pub const UNDO: &str = "Annuler";
pub const DRAW: &str = "Dessiner";
pub const MAKE: &str = "Générer";
pub const AGAIN: &str = "Refaire";
pub const TERRAIN: &str = "TERRAIN";
pub const HEIGHT: &str = "HAUTEUR";
pub const BRUSH: &str = "PINCEAU";
pub const EVERY_TERRAIN: &str = "Tous";
pub const LANDSCAPE: &str = "PAYSAGE";
pub const SIZE: &str = "TAILLE";
pub const CONTENT: &str = "CONTENU";
pub const NARROW: &str = "1 case";
pub const WIDE: &str = "7 cases";
pub const MAKE_MAP: &str = "Générer une nouvelle carte";
pub const MAKE_ANOTHER: &str = "Une autre carte au hasard";
pub const MAKES_AGAIN: &str = "La carte suit chaque réglage. Le bouton en tire une autre, avec les mêmes.";
pub const MAKES_ANOTHER: &str = "Votre dessin est gardé : la nouvelle carte aura son propre fichier.";
pub const CHOOSE_AREA: &str = "Choisissez les cases avec la souris. Partir d'une case choisie : en retirer.";
pub const NO_AREA: &str = "Aucune case";
pub const EMPTY_AREA: &str = "Aucune case choisie.";
pub const RIVER: &str = "Rivière";
pub const YES: &str = "Oui";
pub const NO: &str = "Non";

pub fn map_size(width: usize, height: usize) -> String {
    // A hexagon is about 50 m wide.
    let across = |hexes: usize| {
        format!("{:.1}", hexes as f32 / 20.0)
            .replace(".0", "")
            .replace('.', ",")
    };
    format!(
        "{width} × {height} cases, soit {} × {} km",
        across(width),
        across(height)
    )
}

pub const fn country(landscape: Landscape) -> &'static str {
    match landscape {
        Landscape::Europe => "Europe",
        Landscape::Desert => "Désert",
        Landscape::Mountain => "Montagne",
        Landscape::Sea => "Mer",
        Landscape::Town => "Ville",
        Landscape::Jungle => "Jungle",
    }
}

pub fn metres(level: u8) -> String {
    format!("{} m", 10 * u32::from(level))
}

pub fn make_again(hexes: usize) -> String {
    let plural = if hexes > 1 { "s" } else { "" };
    format!("Refaire {hexes} case{plural}")
}

pub const fn landscape(kind: Kind) -> &'static str {
    match kind {
        Kind::Plain => "Plaine",
        Kind::Forest => "Forêt",
        Kind::River => "Rivière",
        Kind::Coast => "Côte",
        Kind::Mountain => "Montagne",
        Kind::Desert => "Désert",
        Kind::Town => "Ville",
    }
}

pub const fn dial(dial: Dial) -> &'static str {
    match dial {
        Dial::Width => "Largeur",
        Dial::Height => "Hauteur",
        Dial::Woods => "Bois",
        Dial::Fields => "Champs",
        Dial::Houses => "Maisons",
        Dial::Rocks => "Rochers",
        Dial::Sand => "Sable",
        Dial::Sea => "Mer",
        Dial::Hills => "Collines",
        Dial::Roads => "Routes",
    }
}

pub fn dialled(dial: Dial, value: usize) -> String {
    match dial {
        Dial::Width | Dial::Height | Dial::Roads => value.to_string(),
        _ => format!("{value} %"),
    }
}

pub const MAP_ALONE: &str = "Une carte seule, sans bataille.";
pub const WAIT: &str = "Rien à faire : l'adversaire joue.";
pub const NOBODY: &str = "Personne. Cliquez sur une unité à pastille verte, ou Tab.";
pub const NOTHING_NOW: &str = "Rien à faire dans cette phase.";
pub const PILE: &str = "Cliquez pour prendre ou laisser une unité.";

/// The title of a card.
pub const fn card(slot: Slot) -> &'static str {
    match slot {
        Slot::Tools => "OUTILS",
        Slot::Todo => "À FAIRE",
        Slot::Chosen => "SÉLECTION",
        Slot::Place => "CASE SURVOLÉE",
        Slot::News => "VIENT DE SE PASSER",
        Slot::Bar | Slot::Troops | Slot::Page => "",
    }
}

pub const fn level(level: Level) -> &'static str {
    match level {
        Level::Easy => "Laisse passer des tirs et s'expose. Pour découvrir le jeu.",
        Level::Normal => "Cherche l'abri et choisit ses cibles.",
        Level::Hard => "Imagine la suite avant chaque ordre. Ne triche pas.",
    }
}

/// The name of a phase in the bar.
pub const fn phase(phase: Phase) -> &'static str {
    match phase {
        Phase::Rally => "Ralliement",
        Phase::PrepFire => "Tir",
        Phase::Movement => "Mouvement",
        Phase::DefensiveFire => "Riposte",
        Phase::AdvancingFire => "Tir en marche",
        Phase::Rout => "Repli",
        Phase::Advance => "Avance",
        Phase::CloseCombat => "Corps à corps",
    }
}

pub const fn todo(phase: Phase) -> &'static str {
    match phase {
        Phase::PrepFire => "Faites tirer ceux qui ne bougeront pas.",
        Phase::Movement => "Déplacez vos unités.",
        Phase::DefensiveFire => "Ripostez : l'ennemi vient de bouger.",
        Phase::AdvancingFire => {
            "Faites tirer ceux qui ont encore un tir. Feu divisé par deux après un mouvement."
        }
        Phase::Advance => "Avancez d'une case, ou donnez l'assaut.",
        Phase::Rout => "Repliez les unités démoralisées vers un abri.",
        Phase::Rally => "Ralliez les unités démoralisées.",
        Phase::CloseCombat => "Continuez.",
    }
}

pub const fn choice(choice: Choice) -> &'static str {
    match choice {
        Choice::Fire => "Tir",
        Choice::Move => "Mouvement",
        Choice::Advance => "Avance",
        Choice::Rally => "Rallier",
        Choice::Retreat => "Repli",
    }
}

/// How many units are about to act, and from where.
pub fn acting(units: usize, phase: Phase, place: &str) -> String {
    let act = if phase == Phase::Rally {
        "rallier"
    } else if on_foot(phase) {
        "déplacer"
    } else {
        "faire tirer"
    };
    match units {
        1 => format!("1 unité à {act}, en {place}"),
        _ => format!("{units} unités à {act}, en {place}"),
    }
}

/// What a unit has for this phase.
pub fn means(unit: &Unit, now: &BattleUnit, led: bool, phase: Phase, points: u8) -> String {
    let mut men = format!("{}/{}", now.left, unit.strength);
    if unit.charges > 0 {
        men = format!("{men}, charges {}", now.charges);
    }
    if let Some(ranging) = now.ranging.filter(|ranging| ranging.from == now.hex) {
        let place = position_name(ranging.at).unwrap_or_default();
        men = format!("{men}, tir réglé sur {place}");
    }
    if led {
        men = format!("{men}, avec un chef");
    }
    if phase == Phase::Rally {
        format!("{men}, moral {}", unit.morale)
    } else if on_foot(phase) {
        format!("{men}, {points} points de mouvement")
    } else {
        format!("{men}, feu {}, portée {}", fire(unit, now), unit.range)
    }
}

/// The firepower with the men left.
fn fire(unit: &Unit, now: &BattleUnit) -> u32 {
    let fire = u32::from(unit.fire) * u32::from(now.left) / u32::from(unit.strength);
    fire * (10 + u32::from(now.rank)) / 10
}

/// Whether units move in this phase. They fire in the others.
pub fn on_foot(phase: Phase) -> bool {
    matches!(phase, Phase::Movement | Phase::Rout | Phase::Advance)
}

pub fn end_phase(phase: Phase) -> String {
    if phase == Phase::Advance {
        "Finir l'avance (Entrée)".into()
    } else if phase == Phase::Rally {
        "Finir le ralliement (Entrée)".into()
    } else if phase == Phase::Rout {
        "Finir le repli (Entrée)".into()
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

/// What a shot did. `shooter` is known when an enemy in sight fired.
pub fn impact(unit: &Unit, impact: Impact, own: bool, shooter: Option<&str>) -> News {
    let name = &unit.name.fr;
    let what = match (own, shooter) {
        (true, _) => "Votre tir".into(),
        (false, Some(shooter)) => format!("Tir ennemi : {shooter}"),
        (false, None) => "Tir d'un ennemi caché".into(),
    };
    let effect: String = match (impact.state, impact.losses) {
        (State::Lost, _) => "hors de combat".into(),
        (_, 0) => "aucun effet".into(),
        (State::Broken, count) => format!("{}, moral brisé", losses_so_far(count)),
        (State::Good, count) => losses_so_far(count),
    };
    let tone = match (impact.losses, own) {
        (0, _) => Tone::Neutral,
        (_, true) => Tone::Good,
        (_, false) => Tone::Bad,
    };
    News {
        what,
        effect: format!("{name} : {effect}"),
        tone,
    }
}

fn losses_so_far(count: u8) -> String {
    match count {
        1 => "1 perte".into(),
        _ => format!("{count} pertes"),
    }
}

/// An aircraft has been called.
pub fn called(aircraft: &Aircraft, at: Hex) -> News {
    let place = position_name(at).unwrap_or_default();
    News {
        what: format!("Appui aérien : {}", aircraft.name.fr),
        effect: format!("En route vers {place}, avant votre tir en marche"),
        tone: Tone::Neutral,
    }
}

/// Men and vehicles lost to a raid, as far as the player knows: friends, then enemies.
fn raid_losses(game: &Game, raid: &Raid) -> (u8, u8) {
    let team = game.battle.teams[game.viewer];
    let lost = |friends: bool| -> u8 {
        let hit = raid.impacts.iter().filter(|impact| {
            let there = game.battle.teams[game.battle.units[impact.unit].side] == team;
            // The player only learns what it can see.
            there == friends && game.battle.sees(game.viewer, &game.battle.units[impact.unit])
        });
        hit.map(|impact| impact.losses).sum()
    };
    (lost(true), lost(false))
}

/// The same in a few words, for the board, and their colour behind.
pub fn toll(game: &Game, raid: &Raid) -> (String, Color) {
    let (green, red, grey) = (
        Color::srgb(0.16, 0.42, 0.20),
        Color::srgb(0.70, 0.16, 0.12),
        Color::srgb(0.25, 0.24, 0.21),
    );
    if raid.downed {
        let own = game.battle.teams[game.battle.air[raid.support].side] == game.battle.teams[game.viewer];
        return if own {
            ("Avion abattu".into(), red)
        } else {
            ("Avion ennemi abattu".into(), green)
        };
    }
    match raid_losses(game, raid) {
        (0, 0) if raid.fell.first() == Some(&raid.aimed) => ("Aucun effet visible".into(), grey),
        (0, 0) => ("Tombé à côté".into(), grey),
        (0, enemies) => (format!("Ennemi : {}", losses_so_far(enemies)), green),
        (friends, _) => (format!("Chez vous : {}", losses_so_far(friends)), red),
    }
}

/// What an aircraft did, in short: men and vehicles lost on each side.
pub fn raid(game: &Game, raid: &Raid) -> News {
    let support = &game.battle.air[raid.support];
    let team = game.battle.teams[game.viewer];
    let own = game.battle.teams[support.side] == team;
    let name = &game.data.aircraft[&support.aircraft].name.fr;
    if raid.downed {
        let aimed = position_name(raid.aimed).unwrap_or_default();
        return News {
            what: if own {
                format!("{name}, vers {aimed}")
            } else {
                format!("Avion ennemi, {name}, vers {aimed}")
            },
            effect: "Abattu avant de frapper".into(),
            tone: if own { Tone::Bad } else { Tone::Good },
        };
    }
    let places: Vec<String> = raid.fell.iter().filter_map(|hex| position_name(*hex)).collect();
    let place = places.join(", ");
    let what = match (own, raid.fell.first() == Some(&raid.aimed)) {
        (true, true) => format!("{name} sur {place}"),
        (true, false) => format!("{name}, tombé à côté, sur {place}"),
        (false, _) => format!("Avion ennemi, {name}, sur {place}"),
    };
    let (effect, tone) = match raid_losses(game, raid) {
        (0, 0) => ("aucun effet visible".into(), Tone::Neutral),
        (0, enemies) => (format!("ennemi : {}", losses_so_far(enemies)), Tone::Good),
        (friends, 0) => (format!("chez vous : {}", losses_so_far(friends)), Tone::Bad),
        (friends, enemies) => (
            format!(
                "chez vous : {}, ennemi : {}",
                losses_so_far(friends),
                losses_so_far(enemies)
            ),
            Tone::Bad,
        ),
    };
    News { what, effect, tone }
}

pub fn ambush(own: bool) -> News {
    let (effect, tone) = if own {
        ("Un ennemi était caché là : arrêt.", Tone::Bad)
    } else {
        ("L'ennemi est tombé sur vos hommes cachés.", Tone::Good)
    };
    News {
        what: "Embuscade".into(),
        effect: effect.into(),
        tone,
    }
}

pub fn spotted(unit: &Unit) -> News {
    News {
        what: unit.name.fr.clone(),
        effect: "L'ennemi vous a repéré".into(),
        tone: Tone::Bad,
    }
}

pub const TURN_LEFT: &str = "Pivoter à gauche";
pub const TURN_RIGHT: &str = "à droite (R)";

/// Where a shot hits a vehicle.
pub const fn hit_side(front: bool) -> &'static str {
    if front {
        "De face : son blindage le plus épais"
    } else {
        "De flanc ou de dos : blindage plus mince"
    }
}

pub fn armour(armour: Armour) -> String {
    format!("Blindage : face {}, flanc {}", armour.front, armour.side)
}

pub fn pierce(pierce: u8) -> String {
    format!("Perce un blindage de {pierce} une fois sur deux")
}

pub fn flak(flak: Flak) -> String {
    format!("Antiaérien : {} % à {} cases au plus", flak.chance, flak.range)
}

/// What the known guns could do to an aircraft.
pub fn flak_risk(risk: u8) -> String {
    format!("Défense antiaérienne : {risk} % d'être abattu")
}

pub const BOARD: &str = "Embarquer (E)";
pub const ALIGHT: &str = "Débarquer (E)";
pub const ABOARD: &str = "à bord";

/// A passenger, under its vehicle.
pub fn aboard(game: &Game, unit: usize) -> String {
    let (left, full) = men(game, unit);
    let kind = &game.data.units[&game.battle.units[unit].kind];
    format!("  à bord : {}, {left}/{full}", kind.name.fr)
}

/// What the button of the engineers does.
pub fn clear(kinds: impl IntoIterator<Item = Obstacle>, at: Hex, chance: u8) -> String {
    let seen: Vec<Obstacle> = kinds.into_iter().collect();
    let what = if seen.contains(&Obstacle::Trap) {
        "le piège"
    } else if seen.contains(&Obstacle::Mines) {
        "les mines"
    } else if seen.contains(&Obstacle::Wire) {
        "les barbelés"
    } else if seen.contains(&Obstacle::Tunnel) {
        "le tunnel"
    } else {
        "le retranchement"
    };
    let place = position_name(at).unwrap_or_default();
    format!("Dégager {what} en {place} ({chance} %)")
}

pub const fn obstacle(kind: Obstacle, friends: bool) -> &'static str {
    match (kind, friends) {
        (Obstacle::Wire, _) => "Barbelés : 3 points de plus à pied, 1 en véhicule",
        (Obstacle::Shelter, _) => "Retranchement : abri 2 pour qui s'y trouve",
        (Obstacle::Tunnel, true) => {
            "Entrée de tunnel : 3 points pour ressortir par une autre, à 10 cases au plus"
        }
        (Obstacle::Tunnel, false) => "Entrée d'un tunnel ennemi : à détruire, il peut en sortir du monde",
        (Obstacle::Trap, true) => "Votre piège : il attend un ennemi à pied",
        (Obstacle::Trap, false) => "Piège repéré : 3 points de plus à pied pour l'éviter",
        (Obstacle::Mines, true) => "Vos mines : vous connaissez le passage",
        (Obstacle::Mines, false) => "Mines ennemies : danger en entrant",
    }
}

pub const PLACE_IT: &str = "Cliquez sur une case entourée.";
pub const BUILDING: &str = "Pont en construction";

/// The button of a task.
pub const fn task(task: Task) -> &'static str {
    match task {
        Task::Wire => "Poser des barbelés",
        Task::Mines => "Poser des mines",
        Task::Shelter => "Creuser un retranchement",
        Task::Bridge => "Construire ou réparer un pont",
        Task::Demolish => "Faire sauter le pont",
        Task::Sabotage => "Saboter véhicule ou canon",
    }
}

pub fn work_here(chance: u8) -> String {
    format!("Clic : ici ({chance} %)")
}

/// What a unit has built or destroyed.
pub fn worked(task: Task, at: Hex, done: &Done, own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    let what = match task {
        Task::Wire => "Barbelés",
        Task::Mines => "Mines",
        Task::Shelter => "Retranchement",
        Task::Bridge => "Pont",
        Task::Demolish => "Charges sur le pont",
        Task::Sabotage => "Sabotage",
    };
    let effect = match (task, done.success, done.left) {
        (Task::Demolish, true, _) => "Le pont est détruit".into(),
        (Task::Demolish, false, _) => "Le pont tient encore".into(),
        (Task::Sabotage, true, _) => "Au but".into(),
        (Task::Sabotage, false, _) => "Manqué".into(),
        (Task::Bridge, _, 0) => "On peut passer".into(),
        (Task::Bridge, _, 1) => "Encore un tour de travail".into(),
        (Task::Bridge, _, left) => format!("Encore {left} tours de travail"),
        _ => "En place".into(),
    };
    News {
        what: format!("{what} en {place}"),
        effect,
        tone: match (done.success, own) {
            (true, true) => Tone::Good,
            (true, false) => Tone::Bad,
            (false, _) => Tone::Neutral,
        },
    }
}

/// Who has suffered from a charge.
pub fn blasted(unit: &Unit, impact: Impact, own: bool) -> News {
    News {
        what: "Explosion".into(),
        ..self::impact(unit, impact, own, None)
    }
}

/// Engineers have tried to clear a hexagon.
/// An obstacle in a word.
pub const fn obstacle_name(kind: Obstacle) -> &'static str {
    match kind {
        Obstacle::Wire => "Barbelés",
        Obstacle::Mines => "Mines",
        Obstacle::Trap => "Piège",
        Obstacle::Shelter => "Retranchement",
        Obstacle::Tunnel => "Tunnel",
    }
}

pub fn cleared(kind: Obstacle, at: Hex, success: bool, own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    let what = obstacle_name(kind);
    let (effect, tone) = match (success, own) {
        (true, true) => ("Passage dégagé", Tone::Good),
        (true, false) => ("Dégagés par l'ennemi", Tone::Bad),
        (false, true) => ("Pas encore dégagés : réessayez au prochain tour", Tone::Bad),
        (false, false) => ("L'ennemi essaie de les dégager", Tone::Neutral),
    };
    News {
        what: format!("{what} en {place}"),
        effect: effect.into(),
        tone,
    }
}

/// What mines did to a unit.
pub fn mined(unit: &Unit, impact: Impact, (at, trap): (Hex, bool), own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    News {
        what: format!("{} en {place}", if trap { "Piège" } else { "Mines" }),
        // The shooter does not matter: only what happened.
        ..self::impact(unit, impact, !own, None)
    }
}

pub const JOIN: &str = "Joindre en un groupe";
pub const SPLIT: &str = "Séparer le groupe";
pub const GROUPED: &str = "Groupe : un seul pion, une seule cible.";

/// The name of a unit, or of its group.
pub fn name(game: &Game, unit: usize) -> String {
    match game.battle.group(unit).len() {
        0 | 1 => game.data.units[&game.battle.units[unit].kind].name.fr.clone(),
        teams => format!("Groupe de {teams} équipes"),
    }
}

/// The men left in a unit or its group, and how many they were.
pub fn men(game: &Game, unit: usize) -> (u8, u8) {
    let group = game.battle.group(unit);
    if group.len() < 2 {
        let now = &game.battle.units[unit];
        return (now.left, game.data.units[&now.kind].strength);
    }
    let full = group
        .iter()
        .map(|unit| game.data.units[&game.battle.units[*unit].kind].strength);
    (game.battle.men(unit), full.sum())
}

/// What a group has for this phase.
pub fn group_means(game: &Game, unit: usize, points: u8) -> String {
    let (left, full) = men(game, unit);
    let morale = game.battle.morale(&game.data, unit);
    if on_foot(game.battle.clock.phase) {
        format!("{left}/{full}, moral {morale}, {points} points de mouvement")
    } else {
        format!("{left}/{full}, moral {morale}")
    }
}

/// What the band under a pile says: the teams that have joined, and those the enemy has not found.
pub fn label(hidden: usize, all: usize, joined: usize, aboard: usize) -> Option<String> {
    if aboard > 0 {
        let more = if hidden > 0 {
            format!(", {HIDDEN}")
        } else {
            String::new()
        };
        return Some(format!("{aboard} à bord{more}"));
    }
    let group = (joined > 0).then(|| "groupe".to_owned());
    let hidden = match hidden {
        0 => None,
        _ if hidden == all => Some(HIDDEN.to_owned()),
        _ => Some(format!("{HIDDEN} {hidden}/{all}")),
    };
    match (group, hidden) {
        (Some(_), Some(hidden)) => Some(format!("x{joined}, {hidden}")),
        (group, hidden) => group.or(hidden),
    }
}

pub fn rally(chance: u8) -> String {
    format!("Clic : rallier ({chance} %)")
}

pub fn still_broken(unit: &Unit) -> News {
    News {
        what: unit.name.fr.clone(),
        effect: "Reste démoralisée".into(),
        tone: Tone::Bad,
    }
}

pub fn rallied(unit: &Unit, own: bool) -> News {
    let whose = if own { "" } else { " (ennemi)" };
    News {
        what: format!("{}{whose}", unit.name.fr),
        effect: "Reprend le combat".into(),
        tone: if own { Tone::Good } else { Tone::Neutral },
    }
}

pub const MISSION: &str = "Mission";
pub const ADVICE: &str = "Conseil";
pub const TIPS: &str = "Astuces";
pub const AGAINST: &str = "Contre les ennemis en vue";
pub const AGAINST_HOW: &str = "Vos meilleures troupes contre chacun d'eux.";
pub const OWN_TROOPS: &str = "Vos troupes";
pub const OWN_TROOPS_HOW: &str = "Ce que chacune fait le mieux.";
pub const ALWAYS: &str = "Dans toutes les batailles";

pub const TACTICS: &[(&str, &str)] = &[
    (
        "Fixer, puis déborder",
        "Pendant le tir, mitrailleuses et mortiers frappent les défenseurs. Pendant le mouvement, les autres passent sur le côté, à l'abri.",
    ),
    (
        "Se rapprocher",
        "À portée maximale, le feu tombe à la moitié. Quelques cases de moins valent souvent mieux qu'un tireur de plus.",
    ),
    (
        "Ne pas s'entasser",
        "Chaque équipe d'une pile reçoit tout le feu d'un obus. Près d'un mortier ou d'un canon ennemi, étalez-vous.",
    ),
    (
        "Profiter d'une équipe démoralisée",
        "Elle ne tire plus. Avancez avant qu'elle ne se rallie.",
    ),
    (
        "Prendre et garder",
        "Un objectif reste à vous quand vous le quittez, jusqu'à ce que l'ennemi y passe. Laissez une équipe là où il peut revenir.",
    ),
];

/// What a type of troops does best.
pub const fn tip(role: Role) -> &'static str {
    match role {
        Role::Leader => {
            "Gardez-le avec vos meilleures équipes, jamais seul en tête : sur sa case, 15 % de feu et 1 point de moral en plus. Il aide aussi au ralliement sur les cases voisines."
        }
        Role::Sniper => {
            "Visez un chef, une mitrailleuse ou un lance-roquettes : il ne touche qu'une unité, mais la bonne. L'abri ne protège plus une cible qui vient de tirer. Gardez-le loin, et à l'abri pour qu'il reste caché."
        }
        Role::Mortar => {
            "Installez-le derrière une colline ou un bois et ne le bougez plus : il tire par-dessus les obstacles dès qu'un camarade voit la cible, et chaque tir au même endroit ajoute 25 % au suivant. Visez les piles et les armes qui ne bougent pas."
        }
        Role::MachineGun => {
            "Placez-la avec une longue vue et laissez-la tirer sans bouger. Elle arrête l'infanterie à découvert, et perd peu de feu contre une pile. Contre un blindé, elle ne peut presque rien."
        }
        Role::Rocket => {
            "Attendez les blindés de près, à l'abri, et visez le flanc. Ne le gaspillez pas contre l'infanterie."
        }
        Role::AntiTank => {
            "Mettez-le face à une route, à l'abri, avant l'arrivée des chars : il ne tire pas dans un tour où il a bougé. Un chef sur sa case le rend plus précis."
        }
        Role::Gun => {
            "Il frappe fort une maison ou un retranchement, mais ne tire pas dans un tour où il a bougé. Laissez-le régler son tir au même endroit."
        }
        Role::Flak => {
            "Laissez-la près de vos chars et de vos canons : elle tire toute seule sur les avions à portée."
        }
        Role::Engineer => {
            "Ils ouvrent la route : ils repèrent mines et pièges voisins, dégagent les barbelés, et leurs charges détruisent ou construisent. Faites-les couvrir par une mitrailleuse."
        }
        Role::Scout => {
            "Envoyez-les devant, par les bois et les côtés : ils trouvent l'ennemi caché et les pièges, puis le mortier tire sur ce qu'ils voient."
        }
        Role::Squad => {
            "C'est elle qui prend et tient les objectifs. Avancez d'abri en abri, et donnez l'assaut sur un ennemi déjà touché ou démoralisé."
        }
        Role::Tank => {
            "Tournez toujours l'avant vers le danger : le flanc est bien plus mince. Restez loin des bois et des maisons, d'où partent les roquettes, et gardez de l'infanterie à côté."
        }
        Role::Carrier => {
            "Amenez les équipes ou les canons par la route, débarquez-les hors de vue de l'ennemi, puis reculez."
        }
        Role::Helicopter => {
            "Passez par-dessus le relief pour frapper ou déposer des hommes derrière l'ennemi. Aucun abri ne le protège : évitez les mitrailleuses lourdes et les missiles. Il ne tient pas un objectif."
        }
        Role::Boat => {
            "Il reste sur l'eau profonde. Une barge s'échoue sur le sable pour débarquer ses passagers."
        }
    }
}

/// Why a unit is right to fire at this target.
pub const fn why_fire(own: Role, target: Role, hold: Hold, pile: usize) -> &'static str {
    match (own, target, hold) {
        (_, Role::Tank | Role::Carrier | Role::Helicopter, Hold::Front) => {
            "Astuce : cette arme perce ce véhicule, même de face."
        }
        (_, Role::Tank | Role::Carrier | Role::Helicopter, _) => {
            "Astuce : cette arme le perce surtout de flanc. Cherchez son côté."
        }
        (Role::Mortar | Role::Gun, ..) if pile > 1 => {
            "Astuce : chaque équipe de la pile reçoit tout le feu de l'obus."
        }
        (Role::Mortar | Role::Gun, ..) => {
            "Astuce : continuez au même endroit, chaque tir ajoute 25 % au suivant."
        }
        (Role::Sniper, Role::Leader, _) => {
            "Astuce : sans son chef, l'ennemi tire moins bien et lâche plus vite."
        }
        (Role::Sniper, ..) => "Astuce : il ne touche qu'une unité, alors visez celle qui compte.",
        (Role::MachineGun, ..) if pile > 1 => "Astuce : la mitrailleuse perd peu de feu contre une pile.",
        (_, Role::Leader, _) => "Astuce : sans son chef, l'ennemi tire moins bien et lâche plus vite.",
        (_, Role::MachineGun | Role::Mortar | Role::Gun | Role::AntiTank, _) => {
            "Astuce : faites taire les armes lourdes avant de bouger les autres."
        }
        (Role::Tank | Role::Helicopter, ..) => {
            "Astuce : tirez de loin, hors de portée des fusils et des lance-roquettes."
        }
        _ => "Astuce : plusieurs tireurs de la même case unissent leur feu. Un chef avec eux ajoute 15 %.",
    }
}

/// Why a unit is right to move.
pub const fn why_move(role: Role) -> &'static str {
    match role {
        Role::Leader => "Astuce : là où va le chef, les équipes tirent mieux et tiennent mieux.",
        Role::Scout => "Astuce : les éclaireurs devant, pour voir avant d'être vus.",
        Role::Engineer => "Astuce : les sapeurs repèrent mines et pièges pour les autres.",
        Role::Mortar | Role::Gun | Role::AntiTank => {
            "Astuce : cette arme ne tirera pas ce tour-ci. Ne la bougez que pour une bien meilleure place."
        }
        Role::Tank => "Astuce : finissez l'avant tourné vers l'ennemi.",
        Role::Carrier | Role::Helicopter | Role::Boat => "Astuce : débarquez hors de vue de l'ennemi.",
        Role::Rocket => "Astuce : attendez les blindés de près, à l'abri.",
        Role::MachineGun => "Astuce : cherchez une longue vue, puis ne bougez plus.",
        Role::Sniper => "Astuce : restez à l'abri pour ne pas être vu.",
        Role::Squad | Role::Flak => "Astuce : allez d'abri en abri, et restez groupés autour du chef.",
    }
}

/// A unit to use against an enemy; for a vehicle, from where.
pub fn with(unit: &Unit, hold: Option<Hold>) -> String {
    let from = match hold {
        Some(Hold::Front) => " (même de face)",
        Some(Hold::Side) => " (de flanc)",
        _ => "",
    };
    format!("{}{from}", unit.name.fr)
}

pub fn use_against(best: &[String]) -> String {
    if best.is_empty() {
        "Rien ne le perce : évitez-le, ou donnez l'assaut au corps à corps.".into()
    } else {
        best.join(", puis ")
    }
}

pub const THINKING: &str = "Je réfléchis…";

/// What a side must do to win.
pub fn duty(attacks: bool, turns: u32) -> String {
    if attacks {
        format!("Vous attaquez : tenez tous les objectifs à la fin du tour {turns}.")
    } else {
        format!("Vous défendez : tenez au moins un objectif à la fin du tour {turns}.")
    }
}

pub fn turns_left(turn: u32, turns: u32) -> String {
    match turns.saturating_sub(turn) {
        0 => "C'est le dernier tour.".into(),
        1 => format!("Tour {turn} : encore un tour après celui-ci."),
        left => format!("Tour {turn} : encore {left} tours après celui-ci."),
    }
}

pub fn show(at: &str) -> String {
    format!("Voir {at}")
}

/// An order as advice. The units are already chosen.
pub fn advice(game: &Game, selection: &Selection, order: &Order, goal: Option<(&str, bool)>) -> String {
    let place = |hex: Hex| position_name(hex).unwrap_or_default();
    let units = &selection.units;
    let who = match units.iter().filter(|unit| game.battle.leads(**unit)).count() {
        0 | 1 => units.first().map_or_else(String::new, |unit| name(game, *unit)),
        teams => format!("{teams} équipes"),
    };
    let here = units
        .first()
        .map_or_else(String::new, |unit| place(game.battle.units[*unit].hex));
    let who = format!("{who} ({here})");
    match order {
        Order::Fire { at, .. } => {
            let threats = selection.targets.get(at).map(|(_, threats)| threats.iter());
            let best = threats.and_then(|threats| threats.max_by_key(|threat| threat.chance));
            let hope = best.map_or_else(String::new, |threat| {
                format!(
                    " : {}, {} % de chances de toucher",
                    name(game, threat.unit),
                    threat.chance
                )
            });
            format!("{who} : tirez en {}{hope}.", place(*at))
        }
        Order::Move { to, .. } => {
            let why = match goal {
                _ if game.battle.clock.phase == Phase::Rout => "C'est un abri".into(),
                Some((goal, true)) => format!("C'est l'objectif « {goal} »"),
                Some((goal, false)) => format!("Vous vous rapprochez de l'objectif « {goal} »"),
                None => "La position y est meilleure".into(),
            };
            format!("{who} : allez en {}. {why}.", place(*to))
        }
        Order::Strike { support, at } => {
            let kind = &game.data.aircraft[&game.battle.air[*support].aircraft];
            format!("Appelez l'avion ({}) sur {}.", kind.name.fr, place(*at))
        }
        Order::Flare { at } => format!("Tirez une fusée éclairante sur {}.", place(*at)),
        Order::Rally { .. } => format!("{who} : ralliez l'équipe, elle ne peut rien faire d'autre."),
        Order::Join { .. } => format!("{who} : formez un groupe."),
        Order::Split { .. } => format!("{who} : séparez le groupe."),
        Order::Turn { .. } => format!("{who} : tournez le véhicule."),
        Order::Board { .. } => format!("{who} : montez dans le véhicule."),
        Order::Alight { .. } => format!("{who} : faites descendre les hommes."),
        Order::Clear { at, .. } => format!("{who} : dégagez {}.", place(*at)),
        Order::Work { task, at, .. } => {
            format!("{who} : {} en {}.", self::task(*task).to_lowercase(), place(*at))
        }
        Order::EndPhase => "Rien de mieux à faire maintenant : finissez la phase.".into(),
    }
}

pub fn held(held: usize, objectives: usize) -> String {
    format!("Objectifs tenus : {held} sur {objectives}")
}

pub const ASSAULT: &str = "Clic : donner l'assaut";

pub fn fight(place: &str, winner: &str, won: bool) -> News {
    News {
        what: format!("Corps à corps en {place}"),
        effect: format!("{winner} l'emporte"),
        tone: if won { Tone::Good } else { Tone::Bad },
    }
}

pub fn reinforcements(units: usize, place: &str, friends: bool) -> News {
    let (what, tone) = if friends {
        ("Renforts", Tone::Good)
    } else {
        ("Renforts ennemis", Tone::Bad)
    };
    News {
        what: what.into(),
        effect: match units {
            1 => format!("Une unité arrive en {place}"),
            _ => format!("{units} unités arrivent, vers {place}"),
        },
        tone,
    }
}

pub const CANCEL: &str = "Annuler (Échap)";
pub const AIMING: &str = "Cliquez sur la case à bombarder.";
pub const FRIENDS_THERE: &str = "Vos troupes sont là !";

pub fn night_until(turn: u32) -> String {
    format!("Nuit jusqu'à la fin du tour {turn} : on voit à 3 cases")
}

pub fn flare(left: u8) -> String {
    format!("Fusée éclairante{} (F)", times(left.into()))
}

pub fn flares_left(left: u8) -> String {
    format!("Fusées éclairantes : {left}")
}

pub const NIGHT_VISION: &str = "Lunettes de nuit : voit à 14 cases";
pub const LIGHTING: &str = "Cliquez sur la case à éclairer.";

pub fn lit(at: Hex, own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    News {
        what: "Fusée éclairante".into(),
        effect: format!("La zone de {place} est éclairée jusqu'à la fin du prochain tour de joueur."),
        tone: if own { Tone::Good } else { Tone::Neutral },
    }
}

pub fn dawn() -> News {
    News {
        what: "L'aube".into(),
        effect: "Le jour se lève : on voit de nouveau loin.".into(),
        tone: Tone::Neutral,
    }
}

pub fn call(aircraft: &Aircraft, count: usize) -> String {
    format!("Appeler : {}{} (V)", aircraft.name.fr, times(count))
}

/// How many there are, when there are several.
fn times(count: usize) -> String {
    if count > 1 {
        format!(" × {count}")
    } else {
        String::new()
    }
}

pub fn expected_aircraft(aircraft: &Aircraft, count: usize, turn: u32) -> String {
    format!("{}{} : à partir du tour {turn}", aircraft.name.fr, times(count))
}

pub fn drift(aircraft: &Aircraft) -> String {
    let hits = match aircraft.hexes {
        1 => "Mitraille 1 case".into(),
        hexes => format!("Bombarde {hexes} cases en ligne"),
    };
    let napalm = if aircraft.napalm {
        ", au napalm : aucun abri ne protège"
    } else {
        ""
    };
    format!("{hits}{napalm}, {} % de risque de tomber à côté", aircraft.drift)
}

pub const GAME: &str = "Lisière";
pub const SUBTITLE: &str = "Jeu tactique au tour par tour";
/// The battles that are not in an extension.
pub const FIRST_ERA: &str = "Seconde Guerre mondiale";
pub const MENU: &str = "Menu";
pub const BACK: &str = "Retour";
pub const GO_ON: &str = "Continuer";
pub const RESUME: &str = "Reprendre la partie";
pub const NEW_GAME: &str = "Batailles";
pub const ANY_ORDER: &str = "Chaque bataille se joue seule, dans l'ordre et dans le camp de votre choix.";
pub const CAMPAIGNS: &str = "Campagnes";
pub const SAVES: &str = "Parties sauvegardées";
pub const LOAD: &str = "Charger";
pub const SAVE: &str = "Sauvegarder";
pub const SAVED: &str = "Partie sauvegardée";
pub const DELETE: &str = "Supprimer";
pub const SURE: &str = "Vraiment ?";
pub const QUIT: &str = "Quitter";
pub const VERSION: &str = concat!("Version ", env!("CARGO_PKG_VERSION"));
pub const NO_SAVE: &str = "Aucune partie sauvegardée.";
pub const PREVIOUS: &str = "Partie précédente, gardée toute seule";
pub const PLAY: &str = "Jouer";
pub const REPLAY: &str = "Rejouer";
pub const PLAY_AS: &str = "Jouer :";
pub const BATTLE_WON: &str = "gagnée";
pub const NEXT_BATTLE: &str = "Bataille suivante";

pub fn failed(why: &dyn std::fmt::Display) -> String {
    format!("Impossible : {why}")
}

pub fn level_now(level: Level, outside: Option<&Player>) -> String {
    outside.map_or_else(
        || format!("Ordinateur : niveau {level}. Il se change dans les réglages."),
        |player| {
            format!(
                "Adversaire : {}, une IA extérieure. Il se change dans les réglages.",
                player.name()
            )
        },
    )
}

/// The player from outside has not decided: the computer has, in its place.
pub fn silence(why: &Silence, gone: bool) -> News {
    News {
        what: if gone {
            "L'IA extérieure ne répond plus : l'ordinateur reprend.".into()
        } else {
            "Réponse de l'IA incomprise : l'ordinateur a joué cet ordre.".into()
        },
        effect: why.to_string(),
        tone: Tone::Neutral,
    }
}

pub fn size((width, height): (usize, usize), turns: u32) -> String {
    format!("Carte de {width} × {height}, {turns} tours")
}

/// The same for a scenario of the player.
pub fn own_size(turns: u32) -> String {
    format!("Votre scénario, {turns} tours")
}

pub fn saved_game(scenario: &str, turn: u32, campaign: bool) -> String {
    let campaign = if campaign { ", campagne" } else { "" };
    format!("{scenario}{campaign}, tour {turn}")
}

/// How long ago, from seconds.
pub fn age(seconds: u64) -> String {
    match seconds {
        0..60 => "à l'instant".into(),
        60..3_600 => format!("il y a {} min", seconds / 60),
        3_600..86_400 => format!("il y a {} h", seconds / 3_600),
        86_400..172_800 => "hier".into(),
        _ => format!("il y a {} jours", seconds / 86_400),
    }
}

pub const EXPECTED: &str = "Renforts attendus";

/// When a reinforcement arrives, and where.
pub fn expected(turn: u32, now: u32, place: &str) -> String {
    if turn > now {
        format!("tour {turn}, en {place}")
    } else {
        format!("dès que possible, en {place}")
    }
}

pub fn arrival(cost: u8) -> String {
    format!("Clic : s'y déplacer ({cost} points)")
}

pub fn forbidden(why: Refusal) -> String {
    format!("Impossible : {why}")
}

pub fn turn(turn: u32, turns: u32, side: &str) -> String {
    format!("Tour {turn} sur {turns} : {side}")
}

pub fn ready(units: usize, phase: Phase) -> String {
    let act = if on_foot(phase) { "bouger" } else { "tirer" };
    if phase == Phase::Rally {
        return match units {
            1 => "1 unité peut essayer".into(),
            _ => format!("{units} unités peuvent essayer"),
        };
    }
    match units {
        0 => format!("Plus aucune unité à faire {act}"),
        1 => format!("1 unité peut encore {act}"),
        _ => format!("{units} unités peuvent encore {act}"),
    }
}

pub fn terrain(terrain: &Terrain) -> String {
    if terrain.movement == 0 {
        return "Barges seulement, vue libre".into();
    }
    let cover = match terrain.cover {
        0 => "Aucun abri".into(),
        cover => format!("Abri {cover}"),
    };
    let sight = if terrain.blocks_sight {
        "bloque la vue"
    } else {
        "vue libre"
    };
    let plural = if terrain.movement > 1 { "s" } else { "" };
    let vehicles = match terrain.vehicles() {
        None => ". Véhicules : interdit".into(),
        Some(points) if points != terrain.movement => format!(". Véhicules : {points}"),
        Some(_) => String::new(),
    };
    format!(
        "{cover}, {sight}, coûte {} point{plural}{vehicles}",
        terrain.movement
    )
}

/// How high a hexagon is.
pub fn height(level: u8) -> String {
    format!("Hauteur {level} ({} m)", 10 * u32::from(level))
}

pub fn objective(name: &str, held: bool) -> String {
    let state = if held { "tenu" } else { "à prendre" };
    format!("Objectif {state} : {name}")
}

/// The state and the values of a unit.
pub fn values(unit: &Unit, now: &BattleUnit) -> String {
    format!(
        "{}/{}, feu {}, portée {}, moral {}{}",
        now.left,
        unit.strength,
        fire(unit, now),
        unit.range,
        unit.morale + now.rank,
        rank(now.rank)
    )
}

/// What a unit has become in the battles of a campaign.
const fn rank(rank: u8) -> &'static str {
    match rank {
        0 => "",
        1 => ", vétérans",
        _ => ", élite",
    }
}

/// How many teams will be better in the next battle.
pub fn veterans(roster: &Roster) -> Option<String> {
    let ranks = || roster.values().flatten();
    let (all, elite) = (ranks().count(), ranks().filter(|rank| **rank > 1).count());
    let teams = |count: usize| if count > 1 { "équipes" } else { "équipe" };
    let best = if elite > 0 {
        format!(", dont {elite} d'élite")
    } else {
        String::new()
    };
    (all > 0).then(|| format!("{all} {} de vétérans{best}", teams(all)))
}

/// What a war has to play.
pub fn campaigns(campaigns: usize, battles: usize, won: usize) -> String {
    let some = |count: usize, one: &str| format!("{count} {one}{}", if count > 1 { "s" } else { "" });
    let won = match won {
        0 => String::new(),
        1 => ", 1 gagnée".into(),
        _ => format!(", {won} gagnées"),
    };
    format!(
        "{}, {}{won}",
        some(campaigns, "campagne"),
        some(battles, "bataille")
    )
}

/// Why a battle of a campaign cannot be played yet.
pub fn locked(before: usize) -> String {
    format!("après la bataille {before}")
}

pub const CHOOSE_WAR: &str = "Choisissez un conflit.";

pub fn starts(year: u16) -> String {
    year.to_string()
}

pub const VETERANS: &str = "Une victoire ouvre la bataille suivante. Les équipes qui gardent la moitié de leurs hommes reviennent complétées, avec un meilleur moral et un meilleur tir.";
