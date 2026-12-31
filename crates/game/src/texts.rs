//! The texts of the window, apart from the code that shows them, in each language.
//!
//! Every text is written here once per language, side by side: a constant with [`tr`], a text made
//! on the spot with `t!`. A test reads this file and refuses a text that has only one language.

use bevy::color::Color;
use lisiere_outside::ask::{Player, Silence};
use lisiere_rules::air::Raid;
use lisiere_rules::battle::{BattleUnit, Order, Refusal, STACK_LIMIT, State};
use lisiere_rules::building::{Done, Task};
use lisiere_rules::computer::Level;
use lisiere_rules::data::{
    Aircraft, Armour, Closed, Craft, Flak, Landscape, Lang, Obstacle, Terrain, Unit, World,
};
use lisiere_rules::fire::{Factor, Impact};
use lisiere_rules::generator::{self, Kind, Trouble};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::position_name;
use lisiere_rules::save::Unusable;
use lisiere_rules::turn::Phase;
use lisiere_rules::veterans::Roster;

use std::collections::BTreeMap;

use crate::editor::Dial;
use crate::lang::{self, Say};
use crate::menu::Toll;
use crate::play::{News, Selection, Tone};
use crate::tips::{Hold, Role};
use crate::troops::Choice;
use crate::ui::Slot;
use crate::{Editing, Game, draft};

/// A text that never changes, in each language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tr {
    fr: &'static str,
    en: &'static str,
}

/// A text in French, then in English.
pub const fn tr(fr: &'static str, en: &'static str) -> Tr {
    Tr { fr, en }
}

impl Tr {
    /// The text in the language of the player.
    pub fn say(self) -> &'static str {
        self.get(lang::now())
    }

    pub const fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::Fr => self.fr,
            Lang::En => self.en,
        }
    }
}

/// One of two texts, made only for the language of the player: French first, then English.
macro_rules! t {
    ($fr:expr, $en:expr $(,)?) => {
        match lang::now() {
            Lang::Fr => $fr,
            Lang::En => $en,
        }
    };
}

/// What to do, and how.
pub const HELP: &[(Tr, Tr)] = &[
    (
        tr("Choisir", "Select"),
        tr(
            "Clic sur une unité. Recliquer : en prendre moins, puis aucune.",
            "Click a unit. Click again: take fewer, then none.",
        ),
    ),
    (
        tr("Agir", "Act"),
        tr(
            "Clic sur une destination ou une cible.",
            "Click a destination or a target.",
        ),
    ),
    (
        tr("Finir la phase", "End the phase"),
        tr("Entrée, ou le bouton noir", "Enter, or the black button"),
    ),
    (tr("Unité suivante", "Next unit"), tr("Tab", "Tab")),
    (tr("Désélectionner", "Deselect"), tr("Échap", "Esc")),
    (tr("Voir ses troupes", "See your troops"), tr("T", "T")),
    (
        tr("Revoir la mission", "Read the mission"),
        tr("O, ou le bouton « Mission »", "O, or the “Mission” button"),
    ),
    (
        tr("Demander conseil", "Ask for advice"),
        tr(
            "C, ou le bouton « Conseil » : le meilleur ordre que trouve l'ordinateur au niveau difficile. Il ne sait que ce que vous voyez.",
            "C, or the “Advice” button: the best order the computer finds at the hard level. It only knows what you see.",
        ),
    ),
    (
        tr("Astuces", "Tips"),
        tr(
            "I, ou le bouton : à quoi sert chaque troupe, et avec quoi attaquer chaque ennemi en vue.",
            "I, or the button: what each kind of troops is for, and what to attack each enemy in sight with.",
        ),
    ),
    (
        tr("Déplacer la carte", "Move the map"),
        tr(
            "Deux doigts, clic droit ou flèches",
            "Two fingers, right click or arrow keys",
        ),
    ),
    (
        tr("Zoomer", "Zoom"),
        tr(
            "Pincer ou molette. Espace : recentrer",
            "Pinch or wheel. Space: centre the map",
        ),
    ),
    (
        tr("Vue en relief", "Relief view"),
        tr(
            "B, ou les réglages. W et X, ou les boutons en bas de la carte : tourner autour. Alt et les flèches, ou Alt et deux doigts : tourner et changer de hauteur. Les valeurs des unités s'affichent de très près.",
            "B, or the settings. Z and X, or the buttons at the bottom of the map: turn around. Alt and the arrows, or Alt and two fingers: turn and change height. The values of the units show from very close.",
        ),
    ),
    (
        tr("Lire un pion", "Read a counter"),
        tr(
            "En haut : hommes. En bas : feu, portée, moral.",
            "Top: men. Bottom: fire, range, morale.",
        ),
    ),
    (
        tr("Pastille verte", "Green dot"),
        tr(
            "Nombre d'unités qui peuvent encore agir.",
            "How many units can still act.",
        ),
    ),
    (
        tr("Mortiers et canons", "Mortars and guns"),
        tr(
            "Ils règlent leur tir : chaque tir sur la même case ou une case voisine ajoute 25 % de puissance au suivant, jusqu'à 75 %. Bouger ou viser ailleurs annule le réglage.",
            "They range in: each shot at the same hex or the next one adds 25% of power to the following shot, up to 75%. Moving or aiming elsewhere loses the ranging.",
        ),
    ),
    (
        tr("Appui aérien", "Air support"),
        tr(
            "Pendant le tir : V ou le bouton, puis une case que vos hommes voient. Un chasseur mitraille 1 case, un bombardier en touche 2 ou 3 en ligne. Il frappe après votre mouvement, peut dévier d'une case, et n'épargne pas vos troupes. Une pièce antiaérienne ennemie peut l'abattre : chacune ne tire que sur un avion par tour.",
            "During fire: V or the button, then a hex your men can see. A fighter strafes 1 hex, a bomber hits 2 or 3 in a line. It strikes after your movement, may drift by one hex, and does not spare your troops. An enemy anti-aircraft gun may shoot it down: each one fires at a single aircraft per turn.",
        ),
    ),
    (
        tr("Nuit", "Night"),
        tr(
            "On ne voit qu'à 3 cases, mais un tir trahit celui qui tire. F ou le bouton, pendant un tir : une fusée éclaire une case et tout ce qui est à 2 cases.",
            "You only see 3 hexes away, but firing gives the shooter away. F or the button, during fire: a flare lights a hex and everything within 2 hexes.",
        ),
    ),
    (
        tr("Rallier", "Rally"),
        tr(
            "Au début du tour, clic sur l'unité démoralisée. Un camarade valide sur la case aide, un chef encore plus.",
            "At the start of the turn, click the broken unit. A steady comrade in the hex helps, a leader even more.",
        ),
    ),
    (
        tr("Chef", "Leader"),
        tr(
            "Les unités à pied et les canons de sa case tirent, marchent et tiennent mieux. Elles ne craquent pas avant 50 % de pertes. Il aide aussi à rallier, jusqu'aux cases voisines.",
            "Foot units and guns in his hex fire, march and hold better. They do not break before 50% losses. He also helps to rally, as far as the next hexes.",
        ),
    ),
    (
        tr("Joindre", "Join"),
        tr(
            "Pendant le mouvement : 2 ou 3 équipes d'une case font un seul pion, qui tire et tient mieux, mais reçoit tout le feu.",
            "During movement: 2 or 3 teams in a hex make a single counter, which fires and holds better, but takes all the fire.",
        ),
    ),
    (
        tr("Caché", "Hidden"),
        tr(
            "Tireurs d'élite à l'abri, commandos et corps franc partout, tant que l'ennemi ne les repère pas.",
            "Snipers in cover, commandos and raiders anywhere, as long as the enemy does not spot them.",
        ),
    ),
    (
        tr("À l'abri", "In cover"),
        tr(
            "Les autres équipes sont protégées, mais l'ennemi les voit.",
            "Other teams are protected, but the enemy sees them.",
        ),
    ),
    (
        tr("Blindés", "Armour"),
        tr(
            "Flèche jaune : l'avant, mieux protégé. Pivoter : R ou les boutons. Il faut une arme qui perce, ou le corps à corps.",
            "Yellow arrow: the front, better protected. Turn: R or the buttons. It takes a weapon that pierces, or close combat.",
        ),
    ),
    (
        tr("Transport", "Transport"),
        tr(
            "Pendant le mouvement, sur la même case : E ou le bouton. Le véhicule roule, puis débarque. S'il est détruit, ses passagers souffrent.",
            "During movement, in the same hex: E or the button. The vehicle drives, then unloads. If it is destroyed, its passengers suffer.",
        ),
    ),
    (
        tr("Sapeurs", "Engineers"),
        tr(
            "Sans avoir bougé, sur leur case ou à côté : dégager, poser barbelés et mines, retrancher, construire ou faire sauter un pont. Chaque ouvrage prend une charge. Ils repèrent les mines voisines.",
            "Without having moved, in their hex or the next one: clear, lay wire and mines, dig in, build or blow up a bridge. Each work takes one charge. They spot mines next to them.",
        ),
    ),
    (
        tr("Commandos", "Commandos"),
        tr(
            "Se cachent partout, même à découvert, mais mieux à l'abri. Leurs charges détruisent ponts, obstacles, véhicules et canons voisins. L'explosion les trahit. Ils traversent l'eau à la nage.",
            "They hide anywhere, even in the open, but better in cover. Their charges destroy bridges, obstacles, vehicles and guns next to them. The blast gives them away. They swim across water.",
        ),
    ),
    (
        tr("Barbelés, mines", "Wire, mines"),
        tr(
            "Les barbelés ralentissent et arrêtent l'avance à pied. Les mines ennemies sont cachées et sautent quand on entre.",
            "Wire slows movement and stops the advance on foot. Enemy mines are hidden and go off when you enter.",
        ),
    ),
    (
        tr("Renforts", "Reinforcements"),
        tr(
            "Des unités peuvent arriver en cours de partie. Mes troupes (T) dit quand et où.",
            "Units may arrive during the game. My troops (T) tells when and where.",
        ),
    ),
    (
        tr("Menu, sauvegarder", "Menu, save"),
        tr(
            "F10, F5. La partie en cours est aussi gardée toute seule.",
            "F10, F5. The game under way is also kept by itself.",
        ),
    ),
    (
        tr("Aide, réglages, muet", "Help, settings, mute"),
        tr("F1, F2, M", "F1, F2, M"),
    ),
];
pub const HELP_TITLE: Tr = tr("Aide", "Help");
pub const RULES: Tr = tr("Règles", "Rules");
pub const ALL_RULES: Tr = tr("Toutes les règles", "All the rules");

/// The button that shows the rules of a unit.
pub fn rules_of(unit: &Unit) -> String {
    t!(
        format!("Règles : {}", unit.name.say()),
        format!("Rules: {}", unit.name.say()),
    )
}

/// The range of a unit, or the word for those who only have claws.
fn range(unit: &Unit) -> String {
    if unit.has_claws() {
        t!("corps à corps seulement", "close combat only").into()
    } else {
        t!(format!("portée {}", unit.range), format!("range {}", unit.range))
    }
}

/// The values of a unit, all on a line.
pub fn figures(unit: &Unit) -> String {
    let range = range(unit);
    let mut text = t!(
        format!(
            "Effectif {}, feu {}, {range}, moral {}, mouvement {}",
            unit.strength, unit.fire, unit.morale, unit.movement
        ),
        format!(
            "Strength {}, fire {}, {range}, morale {}, movement {}",
            unit.strength, unit.fire, unit.morale, unit.movement
        ),
    );
    if let Some(armour) = unit.armour {
        text = t!(
            format!(
                "{text}, blindage {} de face et {} de flanc",
                armour.front, armour.side
            ),
            format!("{text}, armour {} front and {} side", armour.front, armour.side),
        );
    }
    if unit.pierce > 0 {
        text = t!(
            format!("{text}, perce {}", unit.pierce),
            format!("{text}, pierces {}", unit.pierce),
        );
    }
    if unit.charges > 0 {
        text = t!(
            format!("{text}, charges {}", unit.charges),
            format!("{text}, charges {}", unit.charges),
        );
    }
    text
}
pub const SETTINGS: Tr = tr("Réglages", "Settings");
pub const CLOSE: Tr = tr("Fermer", "Close");
pub const TROOPS: Tr = tr("Mes troupes", "My troops");
pub const SORT: Tr = tr("Trier :", "Sort:");
pub const SORT_BUSY: Tr = tr("À jouer d'abord", "To play first");
pub const SORT_FIXED: Tr = tr("Ordre fixe", "Fixed order");
/// The parts of the list of troops, when it is sorted by what they can still do.
pub const PARTS: [Tr; 4] = [
    tr("À jouer maintenant", "To play now"),
    tr("Plus tard, ou sans cible", "Later, or without a target"),
    tr("Tour terminé", "Turn done"),
    tr("Perdues", "Lost"),
];
pub const TROOPS_BUTTON: Tr = tr("Troupes", "Troops");
pub const CHIPS: Tr = tr(
    "Vert : possible maintenant. Gris : plus tard dans le tour, ou sans cible.",
    "Green: possible now. Grey: later in the turn, or without a target.",
);
pub const SOUND: Tr = tr("Son", "Sound");
pub const LOUDER: Tr = tr("Plus fort", "Louder");
pub const QUIETER: Tr = tr("Moins fort", "Quieter");
pub const MUTE: Tr = tr("Muet", "Mute");
pub const MUTED: Tr = tr("coupé", "off");
pub const LEVEL: Tr = tr("Niveau de l'ordinateur", "Computer level");
pub const VIEW: Tr = tr("Vue", "View");
pub const FLAT: Tr = tr("À plat", "Flat");
pub const RELIEF: Tr = tr("En relief", "In relief");
pub const AROUND_LEFT: Tr = tr("Tourner à gauche", "Turn left");
pub const AROUND_RIGHT: Tr = tr("Tourner à droite", "Turn right");
pub const HIGHER: Tr = tr("Plus haut", "Higher");
pub const LOWER: Tr = tr("Plus bas", "Lower");
pub const RIVAL: Tr = tr("Adversaire", "Opponent");
pub const COMPUTER: Tr = tr("Ordinateur du jeu", "The game's computer");
pub const LOOK_FOR_MODELS: Tr = tr("Chercher une IA sur ce poste", "Look for an AI on this computer");
pub const LOOKING: Tr = tr("Recherche d'Ollama…", "Looking for Ollama…");
pub const NO_MODEL: Tr = tr(
    "Aucun modèle trouvé : Ollama n'est pas lancé, ou n'en a pas encore.",
    "No model found: Ollama is not running, or has none yet.",
);
pub const RIVAL_NOTE: Tr = tr(
    "Une IA extérieure ne reçoit que ce que voit son camp. Elle peut mettre plusieurs secondes par ordre. \
     Si elle ne répond plus, l'ordinateur reprend.",
    "An outside AI only receives what its side sees. It can take several seconds per order. \
     If it stops answering, the computer takes over.",
);
/// The same words in both languages: each one names itself.
pub const LANGUAGE: Tr = tr("Langue / Language", "Langue / Language");

/// The name of a language, in that language.
pub const fn language(lang: Lang) -> Tr {
    match lang {
        Lang::Fr => tr("Français", "Français"),
        Lang::En => tr("English", "English"),
    }
}

pub const BROKEN: Tr = tr("à rallier", "to rally");
pub const HIDDEN: Tr = tr("caché", "hidden");
pub const SPOTTED: Tr = tr("repéré", "spotted");
pub const COVERED: Tr = tr(
    "Équipes ordinaires : protégées, mais visibles.",
    "Ordinary teams: protected, but visible.",
);
pub const GONE: Tr = tr("hors de combat", "out of action");
pub const DONE: Tr = tr("a fini", "done");
pub const WON: Tr = tr("Victoire !", "Victory!");
pub const LOST: Tr = tr("Défaite", "Defeat");
pub const PURSUE: Tr = tr("Prendre les drapeaux restants", "Take the remaining flags");
pub const PURSUIT: Tr = tr(
    "La victoire est acquise. Il reste des drapeaux à prendre.",
    "The victory is yours. There are flags left to take.",
);
pub const OVER: Tr = tr("La bataille est finie", "The battle is over");
pub const YOU_PLAY: Tr = tr("À vous de jouer", "Your turn");
pub const COMPUTER_PLAYS: Tr = tr("L'ordinateur joue", "The computer plays");
pub const EDITOR: Tr = tr("Éditeur de cartes", "Map editor");
pub const ALWAYS_SAVED: Tr = tr(
    "Chaque changement est enregistré aussitôt.",
    "Every change is saved at once.",
);
pub const MAP: Tr = tr("Carte", "Map");
pub const SCENARIO: Tr = tr("Scénario", "Scenario");
pub const KEEP: Tr = tr("Enregistrer", "Save");
pub const NOT_KEPT: Tr = tr(
    "Carte non enregistrée : aucun dossier pour la garder.",
    "Map not saved: no folder to keep it.",
);
pub const MY_MAP: Tr = tr("Ma carte", "My map");
pub const MY_MAPS: Tr = tr("Mes cartes", "My maps");
pub const NO_OWN_MAP: Tr = tr("Aucune carte pour l'instant.", "No map yet.");
pub const GAME_MAPS: Tr = tr(
    "Partir d'une copie d'une carte du jeu",
    "Start from a copy of a map of the game",
);
pub const NEW_MAP: Tr = tr("Nouvelle carte", "New map");
pub const NO_MAP: Tr = tr("Carte introuvable", "Map not found");
pub const DRAFTS: Tr = tr("Éditeur de scénarios", "Scenario editor");
pub const MY_SCENARIO: Tr = tr("Mon scénario", "My scenario");
pub const MY_SCENARIOS: Tr = tr("Mes scénarios", "My scenarios");
pub const NO_OWN_SCENARIO: Tr = tr("Aucun scénario pour l'instant.", "No scenario yet.");
pub const NO_SCENARIO: Tr = tr("Scénario introuvable", "Scenario not found");
pub const NEW_SCENARIO: Tr = tr(
    "Nouveau scénario : choisissez sa carte",
    "New scenario: choose its map",
);
pub const GAME_SCENARIOS: Tr = tr(
    "Partir d'une copie d'un scénario du jeu",
    "Start from a copy of a scenario of the game",
);
pub const SCENARIO_OPEN: Tr = tr(
    "Ce scénario est ouvert : ouvrez-en un autre avant de le supprimer.",
    "This scenario is open: open another one before deleting it.",
);
pub const SCENARIO_NOT_KEPT: Tr = tr(
    "Scénario non enregistré : aucun dossier pour le garder.",
    "Scenario not saved: no folder to keep it.",
);
pub const EDIT_AGAIN: Tr = tr("Modifier ce scénario", "Edit this scenario");
pub const ATTACKERS: Tr = tr("Attaquants", "Attackers");
pub const DEFENDERS: Tr = tr("Défenseurs", "Defenders");
pub const NAME: Tr = tr("Nom", "Name");
pub const BRIEFING: Tr = tr("Présentation", "Briefing");
pub const NO_BRIEFING: Tr = tr("Aucune présentation.", "No briefing.");
pub const WRITE: Tr = tr("Écrire", "Write");
pub const TURNS: Tr = tr("Nombre de tours", "Number of turns");
pub const TRY: Tr = tr("Essayer la bataille, en jouant :", "Try the battle, playing:");
pub const TO_FINISH: Tr = tr(
    "Avant de jouer, il reste à corriger :",
    "Before playing, this must be fixed:",
);
pub const ADD_SIDE: Tr = tr("Ajouter un camp", "Add a side");
pub const REMOVE_SIDE: Tr = tr("Retirer ce camp", "Remove this side");
pub const NATION: Tr = tr(
    "Nation (en changer retire ses unités)",
    "Nation (changing it removes its units)",
);
pub const TEAM: Tr = tr("Équipe (même numéro : alliés)", "Alliance (same number: allies)");
pub const ATTACKS: Tr = tr(
    "Attaque : doit tenir tous les objectifs",
    "Attacks: must hold every objective",
);
pub const DEFENDS: Tr = tr("Défend", "Defends");
pub const LET_ATTACK: Tr = tr("Faire attaquer", "Make it attack");
pub const ORDER: Tr = tr(
    "Les camps jouent dans cet ordre.",
    "The sides play in this order.",
);
pub const REMOVE: Tr = tr("Retirer", "Remove");
pub const PUT_UNITS: Tr = tr(
    "Un clic sur la carte pose l'unité choisie, 3 au plus par case.",
    "A click on the map places the chosen unit, 3 at most per hex.",
);
pub const SCROLLS: Tr = tr(
    "La liste continue plus bas : faites-la défiler.",
    "The list goes on below: scroll it.",
);
pub const PUT: Tr = tr("Poser", "Place");
pub const ARRIVALS: Tr = tr("Arrivées", "Arrivals");
pub const ARRIVALS_HELP: Tr = tr(
    "Réglez le tour d'arrivée. Tour 1 : là dès le début. Clic sur un nom : voir ce tour sur la carte.",
    "Set the turn of arrival. Turn 1: there from the start. Click a name: see that turn on the map.",
);
pub const NOBODY_YET: Tr = tr("Aucune unité dans ce camp.", "No units on this side.");
pub const TAKE_UNITS: Tr = tr(
    "Un clic sur la carte retire une unité, de n'importe quel camp.",
    "A click on the map removes a unit, from any side.",
);
pub const PUT_WORKS: Tr = tr(
    "Cliquez ou glissez sur la carte. Partir d'un obstacle déjà posé : en retirer.",
    "Click or drag on the map. Starting from an obstacle already there: remove some.",
);
pub const TAKE_WORKS: Tr = tr(
    "Cliquez ou glissez sur la carte pour tout retirer d'une case.",
    "Click or drag on the map to remove everything from a hex.",
);
pub const PUT_GOALS: Tr = tr(
    "Un clic sur la carte pose un objectif ; un second clic le retire.",
    "A click on the map places an objective; a second click removes it.",
);
pub const NO_GOAL: Tr = tr("Aucun objectif.", "No objective.");
pub const ARRIVAL: Tr = tr("Tour d'arrivée", "Turn of arrival");
pub const FROM_TURN: Tr = tr("à partir du tour", "from turn");
pub const ARID: Tr = tr(
    "Pays aride : terre sèche, maisons en terre",
    "Arid country: dry earth, mud houses",
);
/// Where a map is.
pub fn world(world: Option<World>) -> String {
    let place = match world {
        None => t!("la Terre", "the Earth"),
        Some(World::Moon) => t!("la Lune", "the Moon"),
        Some(World::Mars) => t!("Mars", "Mars"),
        Some(World::Asteroid) => t!("un astéroïde", "an asteroid"),
        Some(World::Ice) => t!("une lune de glace", "a moon of ice"),
        Some(World::Fire) => t!("un monde de feu", "a world of fire"),
        Some(World::Mauve) => t!("une planète mauve", "a mauve planet"),
        Some(World::Hive) => t!("la planète des insectes", "the planet of the insects"),
        Some(World::Ship) => t!("un vaisseau de la Terre", "a ship of the Earth"),
        Some(World::Nest) => t!("un vaisseau de l'Essaim", "a ship of the Swarm"),
    };
    t!(format!("Lieu : {place}"), format!("Place: {place}"))
}

pub const NIGHT_TURNS: Tr = tr("Tours de nuit", "Night turns");
pub const FLARES: Tr = tr("Fusées éclairantes", "Flares");

/// What has just been saved.
pub fn saved(map: Option<&str>, scenario: Option<&str>) -> String {
    let scenario_alone = scenario.unwrap_or_default();
    match (map, scenario) {
        (Some(map), Some(scenario)) => t!(
            format!("Carte « {map} » et scénario « {scenario} » enregistrés. À retrouver dans le menu."),
            format!("Map “{map}” and scenario “{scenario}” saved. Find them in the menu."),
        ),
        (Some(map), None) => t!(
            format!("Carte « {map} » enregistrée. À retrouver dans le menu."),
            format!("Map “{map}” saved. Find it in the menu."),
        ),
        (None, _) => t!(
            format!("Scénario « {scenario_alone} » enregistré. À retrouver dans le menu."),
            format!("Scenario “{scenario_alone}” saved. Find it in the menu."),
        ),
    }
}

/// The map of the game that a scenario used has been copied.
pub fn copied(name: &str) -> String {
    t!(
        format!("« {name} » : votre copie. La carte du jeu ne change pas."),
        format!("“{name}”: your copy. The map of the game does not change."),
    )
}

/// What no longer had its place on the map.
pub fn refitted(moved: usize, lost: usize) -> String {
    let mut text = t!(
        format!("La carte a changé. Déplacés sur la case possible la plus proche : {moved}."),
        format!("The map has changed. Moved to the nearest possible hex: {moved}."),
    );
    if lost > 0 {
        text.push_str(&t!(
            format!(" Retirés, faute de place : {lost}."),
            format!(" Removed, for lack of room: {lost}."),
        ));
    }
    text
}

pub fn editing(editing: Editing) -> &'static str {
    match editing {
        Editing::Map => EDITOR.say(),
        Editing::Scenario => DRAFTS.say(),
    }
}

pub fn draft_tab(tab: draft::Tab) -> &'static str {
    match tab {
        draft::Tab::Battle => t!("Bataille", "Battle"),
        draft::Tab::Sides => t!("Camps", "Sides"),
        draft::Tab::Units => t!("Unités", "Units"),
        draft::Tab::Works => t!("Obstacles", "Obstacles"),
        draft::Tab::Air => t!("Avions", "Aircraft"),
        draft::Tab::Goals => t!("Objectifs", "Objectives"),
    }
}

pub fn numbered_side(number: usize) -> String {
    t!(format!("Camp {number}"), format!("Side {number}"))
}

/// An objective in the list of the editor: where it is, and its name.
pub fn goal_at(at: &str, name: &str) -> String {
    t!(format!("{at} : {name}"), format!("{at}: {name}"))
}

pub fn numbered_goal(number: usize) -> String {
    t!(format!("Objectif {number}"), format!("Objective {number}"))
}

/// How many units of a side come at each turn: `(turn, units)`.
pub fn waves(waves: &BTreeMap<u32, usize>) -> String {
    if waves.is_empty() {
        return t!("Aucune unité.", "No unit.").into();
    }
    let list: Vec<String> = waves
        .iter()
        .map(|(turn, units)| t!(format!("tour {turn} : {units}"), format!("turn {turn}: {units}"),))
        .collect();
    t!(
        format!("Unités du camp, {}", list.join(", ")),
        format!("Units of the side, {}", list.join(", ")),
    )
}

/// A line of the arrivals: how many units of a type, and where.
pub fn entry(unit: &str, places: &[String]) -> String {
    format!("{} × {unit}", places.len())
}

pub fn map_used(scenario: &str) -> String {
    t!(
        format!("Cette carte sert au scénario « {scenario} » : supprimez-le d'abord."),
        format!("This map is used by the scenario “{scenario}”: delete it first."),
    )
}

pub const MAP_OPEN: Tr = tr(
    "Cette carte est ouverte : ouvrez-en une autre avant de la supprimer.",
    "This map is open: open another one before deleting it.",
);
pub const OPEN: Tr = tr("Ouvrir", "Open");
pub const RENAME: Tr = tr("Renommer", "Rename");
pub const TYPING: Tr = tr(
    "Tapez le nom, puis Entrée. Échap : annuler.",
    "Type the name, then Enter. Esc: cancel.",
);
pub const UNDO: Tr = tr("Annuler", "Undo");
pub const DRAW: Tr = tr("Dessiner", "Draw");
pub const MAKE: Tr = tr("Générer", "Generate");
pub const AGAIN: Tr = tr("Refaire", "Redo");
pub const TERRAIN: Tr = tr("TERRAIN", "TERRAIN");
pub const HEIGHT: Tr = tr("HAUTEUR", "HEIGHT");
pub const BRUSH: Tr = tr("PINCEAU", "BRUSH");
pub const EVERY_TERRAIN: Tr = tr("Tous", "All");
pub const LANDSCAPE: Tr = tr("PAYSAGE", "LANDSCAPE");
pub const SIZE: Tr = tr("TAILLE", "SIZE");
pub const CONTENT: Tr = tr("CONTENU", "CONTENT");
pub const NARROW: Tr = tr("1 case", "1 hex");
pub const WIDE: Tr = tr("7 cases", "7 hexes");
pub const MAKE_MAP: Tr = tr("Générer une nouvelle carte", "Generate a new map");
pub const MAKE_ANOTHER: Tr = tr("Une autre carte au hasard", "Another random map");
pub const MAKES_AGAIN: Tr = tr(
    "La carte suit chaque réglage. Le bouton en tire une autre, avec les mêmes.",
    "The map follows each setting. The button draws another one, with the same settings.",
);
pub const MAKES_ANOTHER: Tr = tr(
    "Votre dessin est gardé : la nouvelle carte aura son propre fichier.",
    "Your drawing is kept: the new map will have its own file.",
);
pub const CHOOSE_AREA: Tr = tr(
    "Choisissez les cases avec la souris. Partir d'une case choisie : en retirer.",
    "Choose the hexes with the mouse. Starting from a chosen hex: remove some.",
);
pub const NO_AREA: Tr = tr("Aucune case", "No hex");
pub const EMPTY_AREA: Tr = tr("Aucune case choisie.", "No hex chosen.");
pub const RIVER: Tr = tr("Rivière", "River");
pub const YES: Tr = tr("Oui", "Yes");
pub const NO: Tr = tr("Non", "No");

/// A length in kilometres, written as the language wants: `1,5` or `1.5`.
fn kilometres(hexes: usize) -> String {
    // A hexagon is about 50 m wide.
    let length = format!("{:.1}", hexes as f32 / 20.0).replace(".0", "");
    t!(length.replace('.', ","), length)
}

pub fn map_size(width: usize, height: usize) -> String {
    let (across, down) = (kilometres(width), kilometres(height));
    t!(
        format!("{width} × {height} cases, soit {across} × {down} km"),
        format!("{width} × {height} hexes, or {across} × {down} km"),
    )
}

pub fn country(landscape: Landscape) -> &'static str {
    match landscape {
        Landscape::Europe => t!("Europe", "Europe"),
        Landscape::Desert => t!("Désert", "Desert"),
        Landscape::Mountain => t!("Montagne", "Mountain"),
        Landscape::Sea => t!("Mer", "Sea"),
        Landscape::Town => t!("Ville", "Town"),
        Landscape::Jungle => t!("Jungle", "Jungle"),
        Landscape::Space => t!("Espace", "Space"),
    }
}

pub fn metres(level: u8) -> String {
    let metres = 10 * u32::from(level);
    t!(format!("{metres} m"), format!("{metres} m"))
}

pub fn make_again(hexes: usize) -> String {
    if hexes > 1 {
        t!(format!("Refaire {hexes} cases"), format!("Redo {hexes} hexes"),)
    } else {
        t!(format!("Refaire {hexes} case"), format!("Redo {hexes} hex"))
    }
}

pub fn landscape(kind: Kind) -> &'static str {
    match kind {
        Kind::Plain => t!("Plaine", "Plain"),
        Kind::Forest => t!("Forêt", "Forest"),
        Kind::River => t!("Rivière", "River"),
        Kind::Coast => t!("Côte", "Coast"),
        Kind::Mountain => t!("Montagne", "Mountain"),
        Kind::Desert => t!("Désert", "Desert"),
        Kind::Town => t!("Ville", "Town"),
    }
}

pub fn dial(dial: Dial) -> &'static str {
    match dial {
        Dial::Width => t!("Largeur", "Width"),
        Dial::Height => t!("Hauteur", "Height"),
        Dial::Woods => t!("Bois", "Woods"),
        Dial::Fields => t!("Champs", "Fields"),
        Dial::Houses => t!("Maisons", "Houses"),
        Dial::Rocks => t!("Rochers", "Rocks"),
        Dial::Sand => t!("Sable", "Sand"),
        Dial::Sea => t!("Mer", "Sea"),
        Dial::Hills => t!("Collines", "Hills"),
        Dial::Roads => t!("Routes", "Roads"),
    }
}

/// A share of something, written as the language wants: `25 %` or `25%`.
pub fn percent(value: impl std::fmt::Display) -> String {
    t!(format!("{value} %"), format!("{value}%"))
}

pub fn dialled(dial: Dial, value: usize) -> String {
    match dial {
        Dial::Width | Dial::Height | Dial::Roads => value.to_string(),
        _ => percent(value),
    }
}

pub const MAP_ALONE: Tr = tr(
    "Une carte seule, sans bataille.",
    "A map alone, without a battle.",
);
pub const WAIT: Tr = tr(
    "Rien à faire : l'adversaire joue.",
    "Nothing to do: the opponent plays.",
);
pub const NOBODY: Tr = tr(
    "Personne. Cliquez sur une unité à pastille verte, ou Tab.",
    "Nobody. Click a unit with a green dot, or Tab.",
);
pub const NOTHING_NOW: Tr = tr("Rien à faire dans cette phase.", "Nothing to do in this phase.");
pub const PILE: Tr = tr(
    "Cliquez pour prendre ou laisser une unité.",
    "Click to take or leave a unit.",
);

/// The title of a card.
pub fn card(slot: Slot) -> &'static str {
    match slot {
        Slot::Tools => t!("OUTILS", "TOOLS"),
        Slot::Todo => t!("À FAIRE", "TO DO"),
        Slot::Chosen => t!("SÉLECTION", "SELECTION"),
        Slot::Place => t!("CASE SURVOLÉE", "HEX UNDER THE MOUSE"),
        Slot::News => t!("VIENT DE SE PASSER", "JUST HAPPENED"),
        Slot::Bar | Slot::Troops | Slot::Page => "",
    }
}

pub fn level(level: Level) -> &'static str {
    match level {
        Level::Easy => t!(
            "Laisse passer des tirs et s'expose. Pour découvrir le jeu.",
            "Passes up shots and exposes itself. To learn the game.",
        ),
        Level::Normal => t!(
            "Cherche l'abri et choisit ses cibles.",
            "Seeks cover and picks its targets.",
        ),
        Level::Hard => t!(
            "Imagine la suite avant chaque ordre. Ne triche pas.",
            "Thinks ahead before each order. Does not cheat.",
        ),
    }
}

/// The name of a level. The rules keep the French one for the files and the command line.
pub fn level_name(level: Level) -> String {
    match level {
        Level::Easy => t!(level.to_string(), "easy".into()),
        Level::Normal => t!(level.to_string(), "normal".into()),
        Level::Hard => t!(level.to_string(), "hard".into()),
    }
}

/// The name of a phase in the bar.
pub fn phase(phase: Phase) -> &'static str {
    match phase {
        Phase::Rally => t!("Ralliement", "Rally"),
        Phase::PrepFire => t!("Tir", "Fire"),
        Phase::Movement => t!("Mouvement", "Movement"),
        Phase::DefensiveFire => t!("Riposte", "Defensive fire"),
        Phase::AdvancingFire => t!("Tir en marche", "Advancing fire"),
        Phase::Rout => t!("Repli", "Retreat"),
        Phase::Advance => t!("Avance", "Advance"),
        Phase::CloseCombat => t!("Corps à corps", "Close combat"),
    }
}

pub fn todo(phase: Phase) -> &'static str {
    match phase {
        Phase::PrepFire => t!(
            "Faites tirer ceux qui ne bougeront pas.",
            "Fire with those who will not move.",
        ),
        Phase::Movement => t!("Déplacez vos unités.", "Move your units."),
        Phase::DefensiveFire => t!(
            "Ripostez : l'ennemi vient de bouger.",
            "Fire back: the enemy has just moved.",
        ),
        Phase::AdvancingFire => t!(
            "Faites tirer ceux qui ont encore un tir. Feu divisé par deux après un mouvement.",
            "Fire with those who still have a shot. Fire is halved after a move.",
        ),
        Phase::Advance => t!(
            "Avancez d'une case, ou entrez chez l'ennemi : c'est l'assaut.",
            "Advance one hex, or enter an enemy hex: that is an assault.",
        ),
        Phase::Rout => t!(
            "Repliez les unités démoralisées vers un abri.",
            "Retreat broken units towards cover.",
        ),
        Phase::Rally => t!("Ralliez les unités démoralisées.", "Rally broken units."),
        Phase::CloseCombat => t!("Continuez.", "Go on."),
    }
}

pub fn choice(choice: Choice) -> &'static str {
    match choice {
        Choice::Fire => t!("Tir", "Fire"),
        Choice::Move => t!("Mouvement", "Movement"),
        Choice::Advance => t!("Avance", "Advance"),
        Choice::Rally => t!("Rallier", "Rally"),
        Choice::Retreat => t!("Repli", "Retreat"),
    }
}

/// How many units are about to act, and from where.
pub fn acting(units: usize, phase: Phase, place: &str) -> String {
    let act = if phase == Phase::Rally {
        t!("rallier", "rally")
    } else if on_foot(phase) {
        t!("déplacer", "move")
    } else {
        t!("faire tirer", "fire")
    };
    match units {
        1 => t!(
            format!("1 unité à {act}, en {place}"),
            format!("1 unit to {act}, at {place}"),
        ),
        _ => t!(
            format!("{units} unités à {act}, en {place}"),
            format!("{units} units to {act}, at {place}"),
        ),
    }
}

/// What a unit has for this phase.
pub fn means(unit: &Unit, now: &BattleUnit, led: bool, phase: Phase, points: u8) -> String {
    let mut men = format!("{}/{}", now.left, unit.strength);
    if unit.charges > 0 {
        men = t!(
            format!("{men}, charges {}", now.charges),
            format!("{men}, charges {}", now.charges),
        );
    }
    if let Some(ranging) = now.ranging.filter(|ranging| ranging.from == now.hex) {
        let place = position_name(ranging.at).unwrap_or_default();
        men = t!(
            format!("{men}, tir réglé sur {place}"),
            format!("{men}, ranged in on {place}"),
        );
    }
    if led {
        men = t!(format!("{men}, avec un chef"), format!("{men}, with a leader"));
    }
    if phase == Phase::Rally {
        t!(
            format!("{men}, moral {}", unit.morale),
            format!("{men}, morale {}", unit.morale),
        )
    } else if on_foot(phase) {
        t!(
            format!("{men}, {points} points de mouvement"),
            format!("{men}, {points} movement points"),
        )
    } else {
        t!(
            format!("{men}, feu {}, {}", fire(unit, now), range(unit)),
            format!("{men}, fire {}, {}", fire(unit, now), range(unit)),
        )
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
        t!("Finir l'avance (Entrée)", "End the advance (Enter)").into()
    } else if phase == Phase::Rally {
        t!("Finir le ralliement (Entrée)", "End the rally (Enter)").into()
    } else if phase == Phase::Rout {
        t!("Finir le repli (Entrée)", "End the retreat (Enter)").into()
    } else if on_foot(phase) {
        t!("Finir le mouvement (Entrée)", "End movement (Enter)").into()
    } else {
        t!("Finir le tir (Entrée)", "End fire (Enter)").into()
    }
}

pub fn shot(units: usize) -> String {
    match units {
        1 => t!("Clic : tirer", "Click: fire").into(),
        _ => t!(
            format!("Clic : tirer à {units} unités"),
            format!("Click: fire with {units} units"),
        ),
    }
}

pub fn at_least_one(chance: u8) -> String {
    t!(
        format!("Au moins une unité touchée : {chance} %"),
        format!("At least one unit hit: {chance}%"),
    )
}

/// Why a chance is high or low, and whether it helps.
pub fn factor(factor: Factor) -> (String, bool) {
    match factor {
        Factor::FirstShot => (
            t!(
                "Premier tir, ennemi surpris : feu × 3, sans effet de la distance",
                "First shot, enemy surprised: fire × 3, whatever the distance",
            )
            .into(),
            true,
        ),
        Factor::Ambush => (t!("Embuscade : feu × 2", "Ambush: fire × 2").into(), true),
        Factor::PointBlank => (t!("À bout portant : +50 %", "Point-blank: +50%").into(), true),
        Factor::Distance(lost) => (
            t!(format!("Distance : −{lost} %"), format!("Distance: −{lost}%")),
            false,
        ),
        Factor::Moved => (
            t!("Après un mouvement : feu ÷ 2", "After moving: fire ÷ 2").into(),
            false,
        ),
        Factor::Pile(shared) => {
            let whole = shared / 100;
            let shared = if shared % 100 == 0 {
                whole.to_string()
            } else {
                let tenths = shared % 100 / 10;
                t!(format!("{whole},{tenths}"), format!("{whole}.{tenths}"))
            };
            (
                t!(
                    format!("Balles partagées dans la pile : feu ÷ {shared}"),
                    format!("Bullets shared in the stack: fire ÷ {shared}"),
                ),
                false,
            )
        }
        Factor::Cover(cover) => (
            t!(
                format!("Cible à l'abri : {cover}"),
                format!("Target in cover: {cover}")
            ),
            false,
        ),
        Factor::Ranged(more) => (
            t!(format!("Tir réglé : +{more} %"), format!("Ranged in: +{more}%")),
            true,
        ),
        Factor::High => (
            t!("Tir vers le bas : +10 %", "Firing downwards: +10%").into(),
            true,
        ),
        Factor::Led => (t!("Avec un chef : +15 %", "With a leader: +15%").into(), true),
        Factor::Flames => (
            t!(
                "Lance-flammes : l'abri ne protège pas",
                "Flamethrower: cover does not protect"
            )
            .into(),
            true,
        ),
        Factor::Carapace(stopped) => (
            t!(
                format!("Carapace, contre une arme qui ne perce pas : -{stopped} %"),
                format!("Shell, against a weapon that does not pierce: -{stopped}%"),
            ),
            false,
        ),
    }
}

pub fn losses(worst: u8) -> String {
    match worst {
        1 => t!("1 perte", "1 loss").into(),
        worst => t!(format!("1 à {worst} pertes"), format!("1 to {worst} losses")),
    }
}

/// What a shot did. `shooter` is known when an enemy in sight fired.
pub fn impact(unit: &Unit, impact: Impact, own: bool, shooter: Option<&str>) -> News {
    let name = unit.name.say();
    let what = match (own, shooter) {
        (true, _) => t!("Votre tir", "Your fire").into(),
        (false, Some(shooter)) => t!(
            format!("Tir ennemi : {shooter}"),
            format!("Enemy fire: {shooter}"),
        ),
        (false, None) => t!("Tir d'un ennemi caché", "Fire from a hidden enemy").into(),
    };
    let effect: String = match (impact.state, impact.losses) {
        (State::Lost, _) => t!("hors de combat", "out of action").into(),
        (_, 0) => t!("aucun effet", "no effect").into(),
        (State::Broken, count) => t!(
            format!("{}, moral brisé", losses_so_far(count)),
            format!("{}, broken", losses_so_far(count)),
        ),
        (State::Good, count) => losses_so_far(count),
    };
    let tone = match (impact.losses, own) {
        (0, _) => Tone::Neutral,
        (_, true) => Tone::Good,
        (_, false) => Tone::Bad,
    };
    News {
        what,
        effect: t!(format!("{name} : {effect}"), format!("{name}: {effect}")),
        tone,
    }
}

fn losses_so_far(count: u8) -> String {
    match count {
        1 => t!("1 perte", "1 loss").into(),
        _ => t!(format!("{count} pertes"), format!("{count} losses")),
    }
}

/// An aircraft has been called.
pub fn called(aircraft: &Aircraft, at: Hex) -> News {
    let place = position_name(at).unwrap_or_default();
    News {
        what: t!(
            format!("Appui aérien : {}", aircraft.name.say()),
            format!("Air support: {}", aircraft.name.say()),
        ),
        effect: t!(
            format!("En route vers {place}, avant votre tir en marche"),
            format!("On its way to {place}, before your advancing fire"),
        ),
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
            (t!("Avion abattu", "Aircraft shot down").into(), red)
        } else {
            (
                t!("Avion ennemi abattu", "Enemy aircraft shot down").into(),
                green,
            )
        };
    }
    match raid_losses(game, raid) {
        (0, 0) if raid.fell.first() == Some(&raid.aimed) => {
            (t!("Aucun effet visible", "No visible effect").into(), grey)
        }
        (0, 0) => (t!("Tombé à côté", "Missed").into(), grey),
        (0, enemies) => (
            t!(
                format!("Ennemi : {}", losses_so_far(enemies)),
                format!("Enemy: {}", losses_so_far(enemies)),
            ),
            green,
        ),
        (friends, _) => (
            t!(
                format!("Chez vous : {}", losses_so_far(friends)),
                format!("Yours: {}", losses_so_far(friends)),
            ),
            red,
        ),
    }
}

/// What an aircraft did, in short: men and vehicles lost on each side.
pub fn raid(game: &Game, raid: &Raid) -> News {
    let support = &game.battle.air[raid.support];
    let team = game.battle.teams[game.viewer];
    let own = game.battle.teams[support.side] == team;
    let name = game.data.aircraft[&support.aircraft].name.say();
    if raid.downed {
        let aimed = position_name(raid.aimed).unwrap_or_default();
        return News {
            what: if own {
                t!(
                    format!("{name}, vers {aimed}"),
                    format!("{name}, towards {aimed}")
                )
            } else {
                t!(
                    format!("Avion ennemi, {name}, vers {aimed}"),
                    format!("Enemy aircraft, {name}, towards {aimed}"),
                )
            },
            effect: t!("Abattu avant de frapper", "Shot down before it struck").into(),
            tone: if own { Tone::Bad } else { Tone::Good },
        };
    }
    let places: Vec<String> = raid.fell.iter().filter_map(|hex| position_name(*hex)).collect();
    let place = places.join(", ");
    let what = match (own, raid.fell.first() == Some(&raid.aimed)) {
        (true, true) => t!(format!("{name} sur {place}"), format!("{name} on {place}")),
        (true, false) => t!(
            format!("{name}, tombé à côté, sur {place}"),
            format!("{name}, off target, on {place}"),
        ),
        (false, _) => t!(
            format!("Avion ennemi, {name}, sur {place}"),
            format!("Enemy aircraft, {name}, on {place}"),
        ),
    };
    let (effect, tone) = match raid_losses(game, raid) {
        (0, 0) => (
            t!("aucun effet visible", "no visible effect").into(),
            Tone::Neutral,
        ),
        (0, enemies) => (
            t!(
                format!("ennemi : {}", losses_so_far(enemies)),
                format!("enemy: {}", losses_so_far(enemies)),
            ),
            Tone::Good,
        ),
        (friends, 0) => (
            t!(
                format!("chez vous : {}", losses_so_far(friends)),
                format!("yours: {}", losses_so_far(friends)),
            ),
            Tone::Bad,
        ),
        (friends, enemies) => (
            t!(
                format!(
                    "chez vous : {}, ennemi : {}",
                    losses_so_far(friends),
                    losses_so_far(enemies)
                ),
                format!(
                    "yours: {}, enemy: {}",
                    losses_so_far(friends),
                    losses_so_far(enemies)
                ),
            ),
            Tone::Bad,
        ),
    };
    News { what, effect, tone }
}

pub fn ambush(own: bool) -> News {
    let (effect, tone) = if own {
        (
            t!(
                "Un ennemi était caché là : arrêt.",
                "An enemy was hidden there: halt.",
            ),
            Tone::Bad,
        )
    } else {
        (
            t!(
                "L'ennemi est tombé sur vos hommes cachés.",
                "The enemy ran into your hidden men.",
            ),
            Tone::Good,
        )
    };
    News {
        what: t!("Embuscade", "Ambush").into(),
        effect: effect.into(),
        tone,
    }
}

pub fn spotted(unit: &Unit) -> News {
    News {
        what: unit.name.say().to_owned(),
        effect: t!("L'ennemi vous a repéré", "The enemy has spotted you").into(),
        tone: Tone::Bad,
    }
}

/// The button that hides the chosen units.
pub fn hide(chance: u8) -> String {
    t!(
        format!("Se cacher sans bouger, {chance} % (H)"),
        format!("Hide without moving, {chance}% (H)"),
    )
}

pub const SINK: Tr = tr(
    "Cacher le bateau sous l'eau (G)",
    "Hide the boat under the water (G)",
);
pub const RAISE: Tr = tr("Regonfler le bateau (G)", "Blow the boat up again (G)");

/// A rubber boat has just gone under the water, or come back.
pub fn under_water(boat: &Unit, down: bool) -> News {
    News {
        what: boat.name.say().to_owned(),
        effect: if down {
            t!(
                "Sous l'eau : personne ne peut le voir",
                "Under the water: nobody can see it"
            )
            .into()
        } else {
            t!(
                "Regonflé : montez à bord, il peut partir tout de suite",
                "Full of air again: get aboard, it can leave at once"
            )
            .into()
        },
        tone: Tone::Good,
    }
}

/// Whether a unit that has tried to hide is out of sight.
pub fn hidden(unit: &Unit, unseen: bool) -> News {
    News {
        what: unit.name.say().to_owned(),
        effect: if unseen {
            t!(
                "Cachée : l'ennemi ne vous voit plus",
                "Hidden: the enemy no longer sees you"
            )
            .into()
        } else {
            t!("L'ennemi vous voit encore", "The enemy still sees you").into()
        },
        tone: if unseen { Tone::Good } else { Tone::Bad },
    }
}

pub const TURN_LEFT: Tr = tr("Pivoter à gauche", "Turn left");
pub const TURN_RIGHT: Tr = tr("à droite (R)", "right (R)");

/// Where a shot hits a vehicle.
pub fn hit_side(front: bool) -> &'static str {
    if front {
        t!(
            "De face : son blindage le plus épais",
            "From the front: its thickest armour",
        )
    } else {
        t!(
            "De flanc ou de dos : blindage plus mince",
            "From the side or the rear: thinner armour",
        )
    }
}

pub fn armour(armour: Armour) -> String {
    t!(
        format!("Blindage : face {}, flanc {}", armour.front, armour.side),
        format!("Armour: front {}, side {}", armour.front, armour.side),
    )
}

pub fn pierce(pierce: u8) -> String {
    t!(
        format!("Perce un blindage de {pierce} une fois sur deux"),
        format!("Pierces armour of {pierce} half the time"),
    )
}

pub fn flak(flak: Flak) -> String {
    t!(
        format!("Antiaérien : {} % à {} cases au plus", flak.chance, flak.range),
        format!("Anti-aircraft: {}% up to {} hexes", flak.chance, flak.range),
    )
}

/// What the known guns could do to an aircraft.
pub fn flak_risk(risk: u8) -> String {
    t!(
        format!("Défense antiaérienne : {risk} % d'être abattu"),
        format!("Anti-aircraft defence: {risk}% risk of being shot down"),
    )
}

pub const BOARD: Tr = tr("Embarquer (E)", "Board (E)");
pub const ALIGHT: Tr = tr("Débarquer (E)", "Unload (E)");
pub const ABOARD: Tr = tr("à bord", "aboard");

/// A passenger, under its vehicle.
pub fn aboard(game: &Game, unit: usize) -> String {
    let (left, full) = men(game, unit);
    let kind = &game.data.units[&game.battle.units[unit].kind];
    t!(
        format!("  à bord : {}, {left}/{full}", kind.name.say()),
        format!("  aboard: {}, {left}/{full}", kind.name.say()),
    )
}

/// What the button of the engineers does.
pub fn clear(kinds: impl IntoIterator<Item = Obstacle>, at: Hex, chance: u8) -> String {
    let seen: Vec<Obstacle> = kinds.into_iter().collect();
    let what = if seen.contains(&Obstacle::Trap) {
        t!("le piège", "the trap")
    } else if seen.contains(&Obstacle::Mines) {
        t!("les mines", "the mines")
    } else if seen.contains(&Obstacle::Wire) {
        t!("les barbelés", "the wire")
    } else if seen.contains(&Obstacle::Tunnel) {
        t!("le tunnel", "the tunnel")
    } else {
        t!("le retranchement", "the entrenchment")
    };
    let place = position_name(at).unwrap_or_default();
    t!(
        format!("Dégager {what} en {place} ({chance} %)"),
        format!("Clear {what} at {place} ({chance}%)"),
    )
}

pub fn obstacle(kind: Obstacle, friends: bool) -> &'static str {
    match (kind, friends) {
        (Obstacle::Wire, _) => t!(
            "Barbelés : 3 points de plus à pied, 1 en véhicule",
            "Wire: 3 more points on foot, 1 in a vehicle",
        ),
        (Obstacle::Shelter, _) => t!(
            "Retranchement : abri 2 pour qui s'y trouve",
            "Entrenchment: cover 2 for whoever is in it",
        ),
        (Obstacle::Tunnel, true) => t!(
            "Entrée de tunnel : 3 points pour ressortir par une autre, à 10 cases au plus",
            "Tunnel entrance: 3 points to come out of another one, up to 10 hexes away",
        ),
        (Obstacle::Tunnel, false) => t!(
            "Entrée d'un tunnel ennemi : à détruire, il peut en sortir du monde",
            "Entrance of an enemy tunnel: destroy it, men may come out of it",
        ),
        (Obstacle::Trap, true) => t!(
            "Votre piège : il attend un ennemi à pied",
            "Your trap: it waits for an enemy on foot",
        ),
        (Obstacle::Trap, false) => t!(
            "Piège repéré : 3 points de plus à pied pour l'éviter",
            "Trap spotted: 3 more points on foot to avoid it",
        ),
        (Obstacle::Mines, true) => t!(
            "Vos mines : vous connaissez le passage",
            "Your mines: you know the way through",
        ),
        (Obstacle::Mines, false) => t!(
            "Mines ennemies : danger en entrant",
            "Enemy mines: danger on entering",
        ),
    }
}

pub const PLACE_IT: Tr = tr("Cliquez sur une case entourée.", "Click an outlined hex.");
pub const BUILDING: Tr = tr("Pont en construction", "Bridge under construction");

/// The button of a task.
pub fn task(task: Task) -> &'static str {
    match task {
        Task::Wire => t!("Poser des barbelés", "Lay wire"),
        Task::Mines => t!("Poser des mines", "Lay mines"),
        Task::Shelter => t!("Creuser un retranchement", "Dig an entrenchment"),
        Task::Bridge => t!("Construire ou réparer un pont", "Build or repair a bridge"),
        Task::Demolish => t!("Faire sauter le pont", "Blow up the bridge"),
        Task::Sabotage => t!("Saboter véhicule ou canon", "Sabotage a vehicle or gun"),
    }
}

pub fn work_here(chance: u8) -> String {
    t!(
        format!("Clic : ici ({chance} %)"),
        format!("Click: here ({chance}%)"),
    )
}

/// What a unit has built or destroyed.
pub fn worked(task: Task, at: Hex, done: &Done, own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    let what = match task {
        Task::Wire => t!("Barbelés", "Wire"),
        Task::Mines => t!("Mines", "Mines"),
        Task::Shelter => t!("Retranchement", "Entrenchment"),
        Task::Bridge => t!("Pont", "Bridge"),
        Task::Demolish => t!("Charges sur le pont", "Charges on the bridge"),
        Task::Sabotage => t!("Sabotage", "Sabotage"),
    };
    let effect = match (task, done.success, done.left) {
        (Task::Demolish, true, _) => t!("Le pont est détruit", "The bridge is destroyed").into(),
        (Task::Demolish, false, _) => t!("Le pont tient encore", "The bridge still stands").into(),
        (Task::Sabotage, true, _) => t!("Au but", "On target").into(),
        (Task::Sabotage, false, _) => t!("Manqué", "Missed").into(),
        (Task::Bridge, _, 0) => t!("On peut passer", "It can be crossed").into(),
        (Task::Bridge, _, 1) => t!("Encore un tour de travail", "One more turn of work").into(),
        (Task::Bridge, _, left) => t!(
            format!("Encore {left} tours de travail"),
            format!("{left} more turns of work"),
        ),
        _ => t!("En place", "In place").into(),
    };
    News {
        what: t!(format!("{what} en {place}"), format!("{what} at {place}")),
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
        what: t!("Explosion", "Explosion").into(),
        ..self::impact(unit, impact, own, None)
    }
}

/// Engineers have tried to clear a hexagon.
/// An obstacle in a word.
pub fn obstacle_name(kind: Obstacle) -> &'static str {
    match kind {
        Obstacle::Wire => t!("Barbelés", "Wire"),
        Obstacle::Mines => t!("Mines", "Mines"),
        Obstacle::Trap => t!("Piège", "Trap"),
        Obstacle::Shelter => t!("Retranchement", "Entrenchment"),
        Obstacle::Tunnel => t!("Tunnel", "Tunnel"),
    }
}

pub fn cleared(kind: Obstacle, at: Hex, success: bool, own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    let what = obstacle_name(kind);
    let (effect, tone) = match (success, own) {
        (true, true) => (t!("Passage dégagé", "The way is clear"), Tone::Good),
        (true, false) => (t!("Dégagés par l'ennemi", "Cleared by the enemy"), Tone::Bad),
        (false, true) => (
            t!(
                "Pas encore dégagés : réessayez au prochain tour",
                "Not cleared yet: try again next turn",
            ),
            Tone::Bad,
        ),
        (false, false) => (
            t!(
                "L'ennemi essaie de les dégager",
                "The enemy is trying to clear it"
            ),
            Tone::Neutral,
        ),
    };
    News {
        what: t!(format!("{what} en {place}"), format!("{what} at {place}")),
        effect: effect.into(),
        tone,
    }
}

/// What mines did to a unit.
pub fn mined(unit: &Unit, impact: Impact, (at, trap): (Hex, bool), own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    let what = if trap {
        t!("Piège", "Trap")
    } else {
        t!("Mines", "Mines")
    };
    News {
        what: t!(format!("{what} en {place}"), format!("{what} at {place}")),
        // The shooter does not matter: only what happened.
        ..self::impact(unit, impact, !own, None)
    }
}

pub const JOIN: Tr = tr("Joindre en un groupe", "Join into a group");
pub const SPLIT: Tr = tr("Séparer le groupe", "Split the group");
pub const GROUPED: Tr = tr(
    "Groupe : un seul pion, une seule cible.",
    "Group: a single counter, a single target.",
);

/// The name of a unit, or of its group.
pub fn name(game: &Game, unit: usize) -> String {
    match game.battle.group(unit).len() {
        0 | 1 => game.data.units[&game.battle.units[unit].kind]
            .name
            .say()
            .to_owned(),
        teams => t!(
            format!("Groupe de {teams} équipes"),
            format!("Group of {teams} teams"),
        ),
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
        t!(
            format!("{left}/{full}, moral {morale}, {points} points de mouvement"),
            format!("{left}/{full}, morale {morale}, {points} movement points"),
        )
    } else {
        t!(
            format!("{left}/{full}, moral {morale}"),
            format!("{left}/{full}, morale {morale}"),
        )
    }
}

/// What the band under a pile says: the teams that have joined, and those the enemy has not found.
pub fn label(hidden: usize, all: usize, joined: usize, aboard: usize) -> Option<String> {
    let concealed = HIDDEN.say();
    if aboard > 0 {
        let more = if hidden > 0 {
            format!(", {concealed}")
        } else {
            String::new()
        };
        return Some(t!(
            format!("{aboard} à bord{more}"),
            format!("{aboard} aboard{more}"),
        ));
    }
    let group = (joined > 0).then(|| t!("groupe", "group").to_owned());
    let hidden = match hidden {
        0 => None,
        _ if hidden == all => Some(concealed.to_owned()),
        _ => Some(format!("{concealed} {hidden}/{all}")),
    };
    match (group, hidden) {
        (Some(_), Some(hidden)) => Some(t!(format!("x{joined}, {hidden}"), format!("x{joined}, {hidden}"),)),
        (group, hidden) => group.or(hidden),
    }
}

pub fn rally(chance: u8) -> String {
    t!(
        format!("Clic : rallier ({chance} %)"),
        format!("Click: rally ({chance}%)"),
    )
}

pub fn still_broken(unit: &Unit) -> News {
    News {
        what: unit.name.say().to_owned(),
        effect: t!("Reste démoralisée", "Still broken").into(),
        tone: Tone::Bad,
    }
}

pub fn rallied(unit: &Unit, own: bool) -> News {
    let whose = if own { "" } else { t!(" (ennemi)", " (enemy)") };
    News {
        what: format!("{}{whose}", unit.name.say()),
        effect: t!("Reprend le combat", "Back in the fight").into(),
        tone: if own { Tone::Good } else { Tone::Neutral },
    }
}

pub const MISSION: Tr = tr("Mission", "Mission");
pub const ADVICE: Tr = tr("Conseil", "Advice");
pub const TIPS: Tr = tr("Astuces", "Tips");
pub const AGAINST: Tr = tr("Contre les ennemis en vue", "Against the enemies in sight");
pub const AGAINST_HOW: Tr = tr(
    "Vos meilleures troupes contre chacun d'eux.",
    "Your best troops against each of them.",
);
pub const OWN_TROOPS: Tr = tr("Vos troupes", "Your troops");
pub const OWN_TROOPS_HOW: Tr = tr("Ce que chacune fait le mieux.", "What each one does best.");
pub const ALWAYS: Tr = tr("Dans toutes les batailles", "In every battle");

pub const TACTICS: &[(Tr, Tr)] = &[
    (
        tr("Fixer, puis déborder", "Pin, then outflank"),
        tr(
            "Pendant le tir, mitrailleuses et mortiers frappent les défenseurs. Pendant le mouvement, les autres passent sur le côté, à l'abri.",
            "During fire, machine guns and mortars hit the defenders. During movement, the others go round the side, in cover.",
        ),
    ),
    (
        tr("Se rapprocher", "Close in"),
        tr(
            "À portée maximale, le feu tombe à la moitié. Quelques cases de moins valent souvent mieux qu'un tireur de plus.",
            "At maximum range, fire falls to half. A few hexes closer are often worth more than one more shooter.",
        ),
    ),
    (
        tr("Ne pas s'entasser", "Do not bunch up"),
        tr(
            "Chaque équipe d'une pile reçoit tout le feu d'un obus. Près d'un mortier ou d'un canon ennemi, étalez-vous.",
            "Each team of a stack takes the full fire of a shell. Near an enemy mortar or gun, spread out.",
        ),
    ),
    (
        tr("Profiter d'une équipe démoralisée", "Exploit a broken team"),
        tr(
            "Elle ne tire plus. Avancez avant qu'elle ne se rallie.",
            "It no longer fires. Advance before it rallies.",
        ),
    ),
    (
        tr("Prendre et garder", "Take and hold"),
        tr(
            "Un objectif reste à vous quand vous le quittez, jusqu'à ce que l'ennemi y passe. Laissez une équipe là où il peut revenir.",
            "An objective stays yours when you leave it, until the enemy goes through it. Leave a team where he may come back.",
        ),
    ),
];

/// What a type of troops does best.
pub fn tip(role: Role) -> &'static str {
    match role {
        Role::Leader => t!(
            "Gardez-le avec vos meilleures équipes, jamais seul en tête : sur sa case, 15 % de feu et 1 point de moral en plus. Il aide aussi au ralliement sur les cases voisines.",
            "Keep him with your best teams, never alone in front: in his hex, 15% more fire and 1 more point of morale. He also helps to rally in the next hexes.",
        ),
        Role::Spy => t!(
            "Glissez-le près de l'ennemi avant l'attaque, à deux cases au moins : ce qu'il voit, vos mortiers et votre artillerie peuvent le viser. Il ne combat pas et ne prend pas d'objectif.",
            "Slip him close to the enemy before the attack, at least two hexes away: what he sees, your mortars and artillery can aim at. He does not fight and takes no objective.",
        ),
        Role::Sniper => t!(
            "Visez un chef, une mitrailleuse ou un lance-roquettes : il ne touche qu'une unité, mais la bonne. L'abri ne protège plus une cible qui vient de tirer. Gardez-le loin, et à l'abri pour qu'il reste caché.",
            "Aim at a leader, a machine gun or a rocket launcher: he hits only one unit, but the right one. Cover no longer protects a target that has just fired. Keep him far away, and in cover so that he stays hidden.",
        ),
        Role::Mortar => t!(
            "Installez-le derrière une colline ou un bois et ne le bougez plus : il tire par-dessus les obstacles dès qu'un camarade voit la cible, et chaque tir au même endroit ajoute 25 % au suivant. Visez les piles et les armes qui ne bougent pas.",
            "Set it up behind a hill or a wood and leave it there: it fires over obstacles as soon as a comrade sees the target, and each shot at the same place adds 25% to the next. Aim at stacks and at weapons that do not move.",
        ),
        Role::MachineGun => t!(
            "Placez-la avec une longue vue et laissez-la tirer sans bouger. Elle arrête l'infanterie à découvert, et perd peu de feu contre une pile. Contre un blindé, elle ne peut presque rien.",
            "Give it a long field of view and let it fire without moving. It stops infantry in the open, and loses little fire against a stack. Against armour, it can do almost nothing.",
        ),
        Role::Rocket => t!(
            "Attendez les blindés de près, à l'abri, et visez le flanc. Ne le gaspillez pas contre l'infanterie.",
            "Wait for armour at close range, in cover, and aim at the side. Do not waste it on infantry.",
        ),
        Role::AntiTank => t!(
            "Mettez-le face à une route, à l'abri, avant l'arrivée des chars : il ne tire pas dans un tour où il a bougé. Un chef sur sa case le rend plus précis.",
            "Put it facing a road, in cover, before the tanks arrive: it does not fire in a turn when it has moved. A leader in its hex makes it more accurate.",
        ),
        Role::Gun => t!(
            "Il frappe fort une maison ou un retranchement, mais ne tire pas dans un tour où il a bougé. Laissez-le régler son tir au même endroit.",
            "It hits a house or an entrenchment hard, but does not fire in a turn when it has moved. Let it range in on the same place.",
        ),
        Role::Flak => t!(
            "Laissez-la près de vos chars et de vos canons : elle tire toute seule sur les avions à portée.",
            "Leave it near your tanks and your guns: it fires by itself at aircraft within range.",
        ),
        Role::Engineer => t!(
            "Ils ouvrent la route : ils repèrent mines et pièges voisins, dégagent les barbelés, et leurs charges détruisent ou construisent. Faites-les couvrir par une mitrailleuse.",
            "They open the way: they spot mines and traps next to them, clear wire, and their charges destroy or build. Have a machine gun cover them.",
        ),
        Role::Scout => t!(
            "Envoyez-les devant, par les bois et les côtés : ils trouvent l'ennemi caché et les pièges, puis le mortier tire sur ce qu'ils voient.",
            "Send them ahead, through the woods and round the sides: they find the hidden enemy and the traps, then the mortar fires at what they see.",
        ),
        Role::Squad => t!(
            "C'est elle qui prend et tient les objectifs. Avancez d'abri en abri, et donnez l'assaut sur un ennemi déjà touché ou démoralisé.",
            "This is the one that takes and holds objectives. Advance from cover to cover, and assault an enemy already hit or broken.",
        ),
        Role::Tank => t!(
            "Tournez toujours l'avant vers le danger : le flanc est bien plus mince. Restez loin des bois et des maisons, d'où partent les roquettes, et gardez de l'infanterie à côté.",
            "Always turn the front towards danger: the side is much thinner. Stay away from woods and houses, where rockets come from, and keep infantry alongside.",
        ),
        Role::Carrier => t!(
            "Amenez les équipes ou les canons par la route, débarquez-les hors de vue de l'ennemi, puis reculez.",
            "Bring teams or guns up by road, unload them out of the enemy's sight, then pull back.",
        ),
        Role::Helicopter => t!(
            "Passez par-dessus le relief pour frapper ou déposer des hommes derrière l'ennemi. Aucun abri ne le protège : évitez les mitrailleuses lourdes et les missiles. Il ne tient pas un objectif.",
            "Fly over the hills to strike or to drop men behind the enemy. No cover protects it: avoid heavy machine guns and missiles. It does not hold an objective.",
        ),
        Role::Boat => t!(
            "Il reste sur l'eau profonde. Une barge s'échoue sur le sable pour débarquer ses passagers.",
            "It stays on deep water. A landing craft beaches on sand to unload its passengers.",
        ),
    }
}

/// Why a unit is right to fire at this target.
pub fn why_fire(own: Role, target: Role, hold: Hold, pile: usize) -> &'static str {
    match (own, target, hold) {
        (_, Role::Tank | Role::Carrier | Role::Helicopter, Hold::Front) => t!(
            "Astuce : cette arme perce ce véhicule, même de face.",
            "Tip: this weapon pierces this vehicle, even from the front.",
        ),
        (_, Role::Tank | Role::Carrier | Role::Helicopter, _) => t!(
            "Astuce : cette arme le perce surtout de flanc. Cherchez son côté.",
            "Tip: this weapon pierces it mostly from the side. Look for its flank.",
        ),
        (Role::Mortar | Role::Gun, ..) if pile > 1 => t!(
            "Astuce : chaque équipe de la pile reçoit tout le feu de l'obus.",
            "Tip: each team of the stack takes the full fire of the shell.",
        ),
        (Role::Mortar | Role::Gun, ..) => t!(
            "Astuce : continuez au même endroit, chaque tir ajoute 25 % au suivant.",
            "Tip: keep firing at the same place, each shot adds 25% to the next.",
        ),
        (Role::Sniper, Role::Leader, _) => t!(
            "Astuce : sans son chef, l'ennemi tire moins bien et lâche plus vite.",
            "Tip: without its leader, the enemy fires less well and breaks sooner.",
        ),
        (Role::Sniper, ..) => t!(
            "Astuce : il ne touche qu'une unité, alors visez celle qui compte.",
            "Tip: he hits only one unit, so aim at the one that matters.",
        ),
        (Role::MachineGun, ..) if pile > 1 => t!(
            "Astuce : la mitrailleuse perd peu de feu contre une pile.",
            "Tip: the machine gun loses little fire against a stack.",
        ),
        (_, Role::Leader, _) => t!(
            "Astuce : sans son chef, l'ennemi tire moins bien et lâche plus vite.",
            "Tip: without its leader, the enemy fires less well and breaks sooner.",
        ),
        (_, Role::MachineGun | Role::Mortar | Role::Gun | Role::AntiTank, _) => t!(
            "Astuce : faites taire les armes lourdes avant de bouger les autres.",
            "Tip: silence the heavy weapons before moving the others.",
        ),
        (Role::Tank | Role::Helicopter, ..) => t!(
            "Astuce : tirez de loin, hors de portée des fusils et des lance-roquettes.",
            "Tip: fire from afar, out of range of rifles and rocket launchers.",
        ),
        _ => t!(
            "Astuce : plusieurs tireurs de la même case unissent leur feu. Un chef avec eux ajoute 15 %.",
            "Tip: several shooters in the same hex combine their fire. A leader with them adds 15%.",
        ),
    }
}

/// Why a unit is right to move.
pub fn why_move(role: Role) -> &'static str {
    match role {
        Role::Leader => t!(
            "Astuce : là où va le chef, les équipes tirent mieux et tiennent mieux.",
            "Tip: where the leader goes, teams fire better and hold better.",
        ),
        Role::Scout => t!(
            "Astuce : les éclaireurs devant, pour voir avant d'être vus.",
            "Tip: scouts in front, to see before being seen.",
        ),
        Role::Engineer => t!(
            "Astuce : les sapeurs repèrent mines et pièges pour les autres.",
            "Tip: engineers spot mines and traps for the others.",
        ),
        Role::Mortar | Role::Gun | Role::AntiTank => t!(
            "Astuce : cette arme ne tirera pas ce tour-ci. Ne la bougez que pour une bien meilleure place.",
            "Tip: this weapon will not fire this turn. Only move it for a much better place.",
        ),
        Role::Tank => t!(
            "Astuce : finissez l'avant tourné vers l'ennemi.",
            "Tip: end with the front turned towards the enemy.",
        ),
        Role::Carrier | Role::Helicopter | Role::Boat => t!(
            "Astuce : débarquez hors de vue de l'ennemi.",
            "Tip: unload out of the enemy's sight.",
        ),
        Role::Rocket => t!(
            "Astuce : attendez les blindés de près, à l'abri.",
            "Tip: wait for armour at close range, in cover.",
        ),
        Role::MachineGun => t!(
            "Astuce : cherchez une longue vue, puis ne bougez plus.",
            "Tip: look for a long field of view, then stay put.",
        ),
        Role::Spy => t!(
            "Astuce : ne passez jamais à côté d'un ennemi.",
            "Tip: never go next to an enemy.",
        ),
        Role::Sniper => t!(
            "Astuce : restez à l'abri pour ne pas être vu.",
            "Tip: stay in cover so as not to be seen.",
        ),
        Role::Squad | Role::Flak => t!(
            "Astuce : allez d'abri en abri, et restez groupés autour du chef.",
            "Tip: go from cover to cover, and stay close to the leader.",
        ),
    }
}

/// A unit to use against an enemy; for a vehicle, from where.
pub fn with(unit: &Unit, hold: Option<Hold>) -> String {
    let from = match hold {
        Some(Hold::Front) => t!(" (même de face)", " (even from the front)"),
        Some(Hold::Side) => t!(" (de flanc)", " (from the side)"),
        _ => "",
    };
    format!("{}{from}", unit.name.say())
}

pub fn use_against(best: &[String]) -> String {
    if best.is_empty() {
        t!(
            "Rien ne le perce : évitez-le, ou donnez l'assaut au corps à corps.",
            "Nothing pierces it: avoid it, or assault it in close combat.",
        )
        .into()
    } else {
        best.join(t!(", puis ", ", then "))
    }
}

pub const THINKING: Tr = tr("Je réfléchis…", "Thinking…");

/// What a side must do to win.
pub fn duty(attacks: bool, turns: u32) -> String {
    if attacks {
        t!(
            format!("Vous attaquez : tenez tous les objectifs à la fin du tour {turns}."),
            format!("You attack: hold every objective at the end of turn {turns}."),
        )
    } else {
        t!(
            format!("Vous défendez : tenez au moins un objectif à la fin du tour {turns}."),
            format!("You defend: hold at least one objective at the end of turn {turns}."),
        )
    }
}

pub fn turns_left(turn: u32, turns: u32) -> String {
    match turns.saturating_sub(turn) {
        0 => t!("C'est le dernier tour.", "This is the last turn.").into(),
        1 => t!(
            format!("Tour {turn} : encore un tour après celui-ci."),
            format!("Turn {turn}: one more turn after this one."),
        ),
        left => t!(
            format!("Tour {turn} : encore {left} tours après celui-ci."),
            format!("Turn {turn}: {left} more turns after this one."),
        ),
    }
}

pub fn show(at: &str) -> String {
    t!(format!("Voir {at}"), format!("See {at}"))
}

/// An order as advice. The units are already chosen.
pub fn advice(game: &Game, selection: &Selection, order: &Order, goal: Option<(&str, bool)>) -> String {
    let place = |hex: Hex| position_name(hex).unwrap_or_default();
    let units = &selection.units;
    let who = match units.iter().filter(|unit| game.battle.leads(**unit)).count() {
        0 | 1 => units.first().map_or_else(String::new, |unit| name(game, *unit)),
        teams => t!(format!("{teams} équipes"), format!("{teams} teams")),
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
                t!(
                    format!(
                        " : {}, {} % de chances de toucher",
                        name(game, threat.unit),
                        threat.chance
                    ),
                    format!(": {}, {}% chance to hit", name(game, threat.unit), threat.chance),
                )
            });
            t!(
                format!("{who} : tirez en {}{hope}.", place(*at)),
                format!("{who}: fire at {}{hope}.", place(*at)),
            )
        }
        Order::Move { to, .. } => {
            let why = match goal {
                _ if game.battle.clock.phase == Phase::Rout => t!("C'est un abri", "It is cover").into(),
                Some((goal, true)) => t!(
                    format!("C'est l'objectif « {goal} »"),
                    format!("It is the objective “{goal}”"),
                ),
                Some((goal, false)) => t!(
                    format!("Vous vous rapprochez de l'objectif « {goal} »"),
                    format!("You get closer to the objective “{goal}”"),
                ),
                None => t!("La position y est meilleure", "The position is better there").into(),
            };
            t!(
                format!("{who} : allez en {}. {why}.", place(*to)),
                format!("{who}: go to {}. {why}.", place(*to)),
            )
        }
        Order::Strike { support, at } => {
            let kind = &game.data.aircraft[&game.battle.air[*support].aircraft];
            t!(
                format!("Appelez l'avion ({}) sur {}.", kind.name.say(), place(*at)),
                format!("Call the aircraft ({}) on {}.", kind.name.say(), place(*at)),
            )
        }
        Order::Flare { at } => t!(
            format!("Tirez une fusée éclairante sur {}.", place(*at)),
            format!("Fire a flare over {}.", place(*at)),
        ),
        Order::Rally { .. } => t!(
            format!("{who} : ralliez l'équipe, elle ne peut rien faire d'autre."),
            format!("{who}: rally the team, it can do nothing else."),
        ),
        Order::Join { .. } => t!(
            format!("{who} : formez un groupe."),
            format!("{who}: form a group."),
        ),
        Order::Split { .. } => t!(
            format!("{who} : séparez le groupe."),
            format!("{who}: split the group."),
        ),
        Order::Turn { .. } => t!(
            format!("{who} : tournez le véhicule."),
            format!("{who}: turn the vehicle."),
        ),
        Order::Board { .. } => t!(
            format!("{who} : montez dans le véhicule."),
            format!("{who}: board the vehicle."),
        ),
        Order::Alight { .. } => t!(
            format!("{who} : faites descendre les hommes."),
            format!("{who}: unload the men."),
        ),
        Order::Clear { at, .. } => t!(
            format!("{who} : dégagez {}.", place(*at)),
            format!("{who}: clear {}.", place(*at)),
        ),
        Order::Work { task, at, .. } => t!(
            format!("{who} : {} en {}.", self::task(*task).to_lowercase(), place(*at)),
            format!("{who}: {} at {}.", self::task(*task).to_lowercase(), place(*at)),
        ),
        Order::Sink { .. } => t!(
            format!("{who} : cachez le bateau sous l'eau."),
            format!("{who}: hide the boat under the water."),
        ),
        Order::Raise { .. } => t!(
            format!("{who} : regonflez le bateau."),
            format!("{who}: blow the boat up again."),
        ),
        Order::Hide { .. } => t!(format!("{who} : cachez-vous."), format!("{who}: hide."),),
        Order::EndPhase | Order::Pursue => t!(
            "Rien de mieux à faire maintenant : finissez la phase.",
            "Nothing better to do now: end the phase.",
        )
        .into(),
    }
}

pub fn held(held: usize, objectives: usize) -> String {
    t!(
        format!("Objectifs tenus : {held} sur {objectives}"),
        format!("Objectives held: {held} of {objectives}"),
    )
}

pub const ASSAULT_LATER: Tr = tr(
    "Pas pendant le mouvement : placez-vous à côté, puis donnez l'assaut à la phase « Avance ».",
    "Not while moving: stop next to it, then assault in the “Advance” phase.",
);

pub fn assault_here(chance: u8) -> String {
    t!(
        format!("Clic : donner l'assaut, {chance} % de chances de l'emporter"),
        format!("Click: assault, {chance}% chance to win"),
    )
}

/// The button that sends the chosen units into a position.
pub fn assault(at: Hex, chance: u8) -> String {
    let place = position_name(at).unwrap_or_default();
    t!(
        format!("Assaut en {place} : {chance} %"),
        format!("Assault {place}: {chance}%"),
    )
}

/// How many units can assault, and how to know them on the map.
pub fn assailants(units: usize) -> String {
    match units {
        1 => t!(
            "1 unité peut donner l'assaut (pastille orange)",
            "1 unit can assault (orange dot)",
        )
        .into(),
        _ => t!(
            format!("{units} unités peuvent donner l'assaut (pastille orange)"),
            format!("{units} units can assault (orange dot)"),
        ),
    }
}

/// Where units have entered among enemies.
pub fn assaulted(places: &[Hex]) -> String {
    let places: Vec<String> = places.iter().filter_map(|at| position_name(*at)).collect();
    let places = places.join(", ");
    t!(
        format!("Assaut lancé en {places} : le combat a lieu à la fin de l'avance."),
        format!("Assault under way at {places}: the fight takes place at the end of the advance."),
    )
}

pub fn fight(place: &str, winner: &str, won: bool) -> News {
    News {
        what: t!(
            format!("Corps à corps en {place}"),
            format!("Close combat at {place}"),
        ),
        effect: t!(format!("{winner} l'emporte"), format!("{winner} wins")),
        tone: if won { Tone::Good } else { Tone::Bad },
    }
}

pub fn reinforcements(units: usize, place: &str, friends: bool) -> News {
    let (what, tone) = if friends {
        (t!("Renforts", "Reinforcements"), Tone::Good)
    } else {
        (t!("Renforts ennemis", "Enemy reinforcements"), Tone::Bad)
    };
    News {
        what: what.into(),
        effect: match units {
            1 => t!(
                format!("Une unité arrive en {place}"),
                format!("One unit arrives at {place}"),
            ),
            _ => t!(
                format!("{units} unités arrivent, vers {place}"),
                format!("{units} units arrive, near {place}"),
            ),
        },
        tone,
    }
}

pub const CANCEL: Tr = tr("Annuler (Échap)", "Cancel (Esc)");
pub const AIMING: Tr = tr("Cliquez sur la case à bombarder.", "Click the hex to bomb.");
pub const FRIENDS_THERE: Tr = tr("Vos troupes sont là !", "Your troops are there!");

pub fn night_until(turn: u32) -> String {
    t!(
        format!("Nuit jusqu'à la fin du tour {turn} : on voit à 3 cases"),
        format!("Night until the end of turn {turn}: you see 3 hexes away"),
    )
}

pub fn flare(left: u8) -> String {
    t!(
        format!("Fusée éclairante{} (F)", times(left.into())),
        format!("Flare{} (F)", times(left.into())),
    )
}

pub fn flares_left(left: u8) -> String {
    t!(format!("Fusées éclairantes : {left}"), format!("Flares: {left}"),)
}

pub const NIGHT_VISION: Tr = tr(
    "Lunettes de nuit : voit à 14 cases",
    "Night-vision goggles: sees 14 hexes away",
);
pub const LIGHTING: Tr = tr("Cliquez sur la case à éclairer.", "Click the hex to light.");

pub fn lit(at: Hex, own: bool) -> News {
    let place = position_name(at).unwrap_or_default();
    News {
        what: t!("Fusée éclairante", "Flare").into(),
        effect: t!(
            format!("La zone de {place} est éclairée jusqu'à la fin du prochain tour de joueur."),
            format!("The area around {place} is lit until the end of the next player turn."),
        ),
        tone: if own { Tone::Good } else { Tone::Neutral },
    }
}

pub fn dawn() -> News {
    News {
        what: t!("L'aube", "Dawn").into(),
        effect: t!(
            "Le jour se lève : on voit de nouveau loin.",
            "Day breaks: you can see far again.",
        )
        .into(),
        tone: Tone::Neutral,
    }
}

pub fn call(aircraft: &Aircraft, count: usize) -> String {
    t!(
        format!("Appeler : {}{} (V)", aircraft.name.say(), times(count)),
        format!("Call: {}{} (V)", aircraft.name.say(), times(count)),
    )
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
    t!(
        format!(
            "{}{} : à partir du tour {turn}",
            aircraft.name.say(),
            times(count)
        ),
        format!("{}{}: from turn {turn}", aircraft.name.say(), times(count)),
    )
}

pub fn drift(aircraft: &Aircraft) -> String {
    let orbit = aircraft.craft == Craft::Orbit;
    let hits = match aircraft.hexes {
        1 if orbit => t!("Frappe 1 case depuis l'orbite", "Strikes 1 hex from orbit").into(),
        1 => t!("Mitraille 1 case", "Strafes 1 hex").into(),
        hexes => t!(
            format!("Bombarde {hexes} cases en ligne"),
            format!("Bombs {hexes} hexes in a line"),
        ),
    };
    let napalm = if aircraft.napalm && orbit {
        t!(" : aucun abri ne protège", ": no cover protects")
    } else if aircraft.napalm {
        t!(
            ", au napalm : aucun abri ne protège",
            ", with napalm: no cover protects",
        )
    } else {
        ""
    };
    t!(
        format!("{hits}{napalm}, {} % de risque de tomber à côté", aircraft.drift),
        format!("{hits}{napalm}, {}% risk of missing", aircraft.drift),
    )
}

/// The name of the game, the same everywhere.
pub const GAME: Tr = tr("Lisière", "Lisière");
pub const SUBTITLE: Tr = tr("Jeu tactique au tour par tour", "Turn-based tactical game");
/// The battles that are not in an extension.
pub const FIRST_ERA: Tr = tr("Seconde Guerre mondiale", "Second World War");
pub const MENU: Tr = tr("Menu", "Menu");
pub const BACK: Tr = tr("Retour", "Back");
pub const GO_ON: Tr = tr("Continuer", "Continue");
pub const RESUME: Tr = tr("Reprendre la partie", "Resume the game");
pub const NEW_GAME: Tr = tr("Batailles", "Battles");
pub const ANY_ORDER: Tr = tr(
    "Chaque bataille se joue seule, dans l'ordre et dans le camp de votre choix.",
    "Each battle is played on its own, in the order and on the side you choose.",
);
pub const CAMPAIGNS: Tr = tr("Campagnes", "Campaigns");
pub const SAVES: Tr = tr("Parties sauvegardées", "Saved games");
pub const LOAD: Tr = tr("Charger", "Load");
pub const SAVE: Tr = tr("Sauvegarder", "Save");
pub const SAVED: Tr = tr("Partie sauvegardée", "Game saved");
pub const DELETE: Tr = tr("Supprimer", "Delete");
pub const SURE: Tr = tr("Vraiment ?", "Really?");
pub const QUIT: Tr = tr("Quitter", "Quit");
pub const VERSION: Tr = tr(
    concat!("Version ", env!("CARGO_PKG_VERSION")),
    concat!("Version ", env!("CARGO_PKG_VERSION")),
);
pub const NO_SAVE: Tr = tr("Aucune partie sauvegardée.", "No saved game.");
pub const PREVIOUS: Tr = tr(
    "Partie précédente, gardée toute seule",
    "Previous game, kept by itself",
);
pub const PLAY: Tr = tr("Jouer", "Play");
pub const REPLAY: Tr = tr("Rejouer", "Replay");
pub const PLAY_AS: Tr = tr("Jouer :", "Play:");
pub const BATTLE_WON: Tr = tr("gagnée", "won");
pub const NEXT_BATTLE: Tr = tr("Bataille suivante", "Next battle");
pub const GO_ON_CAMPAIGN: Tr = tr("Continuer la campagne", "Go on with the campaign");
pub const CAMPAIGN_WON: Tr = tr("La campagne est gagnée !", "The campaign is won!");
pub const BEGIN: Tr = tr("Commencer la bataille", "Begin the battle");
pub const TRY_AGAIN: Tr = tr(
    "La campagne continue après une victoire. Vous repartez avec les mêmes équipes qu'au début de cette bataille.",
    "The campaign goes on after a victory. You start again with the same teams as at the beginning of this battle.",
);

/// Where a battle is in its campaign.
pub fn rank_of(campaign: &str, battle: usize, battles: usize) -> String {
    t!(
        format!("{campaign} : bataille {battle} sur {battles}"),
        format!("{campaign}: battle {battle} of {battles}"),
    )
}

pub fn own_toll(toll: Toll) -> String {
    let (came, lost) = (toll.came, toll.lost);
    t!(
        format!("Vos équipes hors de combat : {lost} sur {came}"),
        format!("Your teams out of action: {lost} of {came}"),
    )
}

pub fn enemy_toll(toll: Toll) -> String {
    let (came, lost) = (toll.came, toll.lost);
    t!(
        format!("Équipes ennemies hors de combat : {lost} sur {came}"),
        format!("Enemy teams out of action: {lost} of {came}"),
    )
}

/// The teams of a kind that go on to the next battle.
pub fn come_through(name: &str, ranks: &[u8]) -> String {
    let best = ranks.iter().filter(|rank| **rank > 1).count();
    let count = ranks.len();
    match best {
        0 if count == 1 => name.into(),
        0 => format!("{name} × {count}"),
        _ => t!(
            format!("{name} × {count}, dont {best} d'élite"),
            format!("{name} × {count}, {best} of them elite"),
        ),
    }
}

pub fn failed(why: &dyn std::fmt::Display) -> String {
    t!(format!("Impossible : {why}"), format!("Impossible: {why}"))
}

pub fn level_now(level: Level, outside: Option<&Player>) -> String {
    if let Some(player) = outside.map(Player::name) {
        return t!(
            format!("Adversaire : {player}, une IA extérieure. Il se change dans les réglages."),
            format!("Opponent: {player}, an outside AI. Change it in the settings."),
        );
    }
    let level = level_name(level);
    t!(
        format!("Ordinateur : niveau {level}. Il se change dans les réglages."),
        format!("Computer: {level} level. Change it in the settings."),
    )
}

/// The player from outside has not decided: the computer has, in its place.
pub fn silence(why: &Silence, gone: bool) -> News {
    let what = if gone {
        t!(
            "L'IA extérieure ne répond plus : l'ordinateur reprend.",
            "The outside AI no longer answers: the computer takes over.",
        )
    } else {
        t!(
            "Réponse de l'IA incomprise : l'ordinateur a joué cet ordre.",
            "The AI's answer made no sense: the computer played this order.",
        )
    };
    let effect = t!(
        why.to_string(),
        match why {
            Silence::Unreachable(why) => format!("the outside AI does not answer: {why}"),
            Silence::Absent(model) =>
                format!("Ollama does not have the model “{model}”: install it with “ollama pull {model}”"),
            Silence::Unclear(answer) => format!("answer not understood: {answer}"),
        },
    );
    News {
        what: what.into(),
        effect,
        tone: Tone::Neutral,
    }
}

pub fn size((width, height): (usize, usize), turns: u32) -> String {
    t!(
        format!("Carte de {width} × {height}, {turns} tours"),
        format!("Map of {width} × {height}, {turns} turns"),
    )
}

/// The same for a scenario of the player.
pub fn own_size(turns: u32) -> String {
    t!(
        format!("Votre scénario, {turns} tours"),
        format!("Your scenario, {turns} turns"),
    )
}

pub fn saved_game(scenario: &str, turn: u32, campaign: bool) -> String {
    let campaign = if campaign {
        t!(", campagne", ", campaign")
    } else {
        ""
    };
    t!(
        format!("{scenario}{campaign}, tour {turn}"),
        format!("{scenario}{campaign}, turn {turn}"),
    )
}

/// How long ago, from seconds.
pub fn age(seconds: u64) -> String {
    match seconds {
        0..60 => t!("à l'instant", "just now").into(),
        60..3_600 => t!(
            format!("il y a {} min", seconds / 60),
            format!("{} min ago", seconds / 60),
        ),
        3_600..86_400 => t!(
            format!("il y a {} h", seconds / 3_600),
            format!("{} h ago", seconds / 3_600),
        ),
        86_400..172_800 => t!("hier", "yesterday").into(),
        _ => t!(
            format!("il y a {} jours", seconds / 86_400),
            format!("{} days ago", seconds / 86_400),
        ),
    }
}

pub const EXPECTED: Tr = tr("Renforts attendus", "Reinforcements expected");

/// When a reinforcement arrives, and where.
pub fn expected(turn: u32, now: u32, place: &str) -> String {
    if turn > now {
        t!(
            format!("tour {turn}, en {place}"),
            format!("turn {turn}, at {place}"),
        )
    } else {
        t!(
            format!("dès que possible, en {place}"),
            format!("as soon as possible, at {place}"),
        )
    }
}

pub fn arrival(cost: u8) -> String {
    t!(
        format!("Clic : s'y déplacer ({cost} points)"),
        format!("Click: move there ({cost} points)"),
    )
}

/// Why an order is refused. The rules say it in French; every refusal has its English here.
pub fn refusal(why: Refusal) -> String {
    t!(
        why.to_string(),
        match why {
            Refusal::Over => "the battle is over".into(),
            Refusal::WrongPhase => "units only move during movement, retreat and advance".into(),
            Refusal::BadUnits => "wrong choice of units".into(),
            Refusal::NotYours => "it is not this unit's turn to play".into(),
            Refusal::Broken => "this unit is broken".into(),
            Refusal::Steady => "this unit is not broken".into(),
            Refusal::NoFlare => "no flare to fire now".into(),
            Refusal::NotRallying => "units only rally at the start of their turn".into(),
            Refusal::NotRegrouping => "teams only join and split during movement".into(),
            Refusal::NotTeams => "only infantry teams can join".into(),
            Refusal::Joined => "this group moves as a whole: split it first".into(),
            Refusal::Tried => "this unit has already tried to rally".into(),
            Refusal::Unsafe => {
                "it takes cover or a place the enemy cannot see, and not next to him".into()
            }
            Refusal::HasFired => "this unit has already fired".into(),
            Refusal::NotFiring => "units only fire during the fire phases".into(),
            Refusal::Alone => "the sniper fires alone".into(),
            Refusal::NoTarget => "no enemy in this hex".into(),
            Refusal::OutOfRange => "out of range".into(),
            Refusal::TooNear => "too close for this weapon".into(),
            Refusal::NotSetUp => "this heavy weapon has just moved: it will fire next turn".into(),
            Refusal::NoObserver => "none of your units sees the target".into(),
            Refusal::NotCalling => "air support is called during fire, before movement".into(),
            Refusal::NoAircraft => "no aircraft is available".into(),
            Refusal::Hidden => "the line of sight is blocked".into(),
            Refusal::Armoured => "these weapons do not pierce this armour".into(),
            Refusal::Impassable => "no way through here".into(),
            Refusal::Steep => "slope too steep for a vehicle".into(),
            Refusal::NotVehicle => "only vehicles turn".into(),
            Refusal::NotHiding => {
                "only discreet units and rifle teams hide, in cover, instead of moving".into()
            }
            Refusal::Swimming => "nobody fires while swimming".into(),
            Refusal::NoBoat => "it takes swimmers in the water, next to an empty Zodiac".into(),
            Refusal::Underwater => "this Zodiac is under the water: swimmers must blow it up first".into(),
            Refusal::Aboard => "this unit is aboard a vehicle: unload it first".into(),
            Refusal::NotLoading => "units only board and unload during movement".into(),
            Refusal::NotCarrier => "this vehicle carries nobody".into(),
            Refusal::NotPassengers => "only foot units and guns can board".into(),
            Refusal::NoRoom => "no room left in this vehicle".into(),
            Refusal::AtSea => "in open water: take the landing craft to a beach first".into(),
            Refusal::NoClearing => {
                "too many trees or too much water: land the helicopter in a clearing first".into()
            }
            Refusal::Empty => "nobody aboard".into(),
            Refusal::Tired => "this unit has already moved".into(),
            Refusal::NotWorking => "units build and destroy during movement".into(),
            Refusal::NoCharge => "this unit has no charges left".into(),
            Refusal::NotHere => "impossible here".into(),
            Refusal::Ordered => "this bridge is an objective: it must stay intact".into(),
            Refusal::FriendsThere => "friends are on this bridge".into(),
            Refusal::NoPrey => "no enemy vehicle or gun here".into(),
            Refusal::NotEngineer => "it takes engineers".into(),
            Refusal::NothingToClear => "nothing to clear here".into(),
            Refusal::Wired => "wire stops the advance on foot".into(),
            Refusal::Apart => "these units are not in the same hex".into(),
            Refusal::TooFar => "too far".into(),
            Refusal::Enemy => "an enemy holds this hex".into(),
            Refusal::Full => format!("the stack would exceed {STACK_LIMIT} units"),
        }
    )
}

pub fn forbidden(why: Refusal) -> String {
    failed(&refusal(why))
}

/// Why a map cannot be made. What only the author of a data file can mend stays as the rules say it.
pub fn trouble(why: &Trouble) -> String {
    let (least, most) = (generator::SIZES.start(), generator::SIZES.end());
    t!(
        why.to_string(),
        match why {
            Trouble::Size(width, height) => {
                format!("size {width} × {height}: from {least} to {most} hexes a side")
            }
            Trouble::TooMuch(share) => format!(
                "the shares make {share}% of the map: {}% at most, the roads need room",
                generator::LARGEST_SHARE
            ),
            Trouble::Missing(_) => why.to_string(),
            Trouble::Nothing => "no hex to redo".into(),
        }
    )
}

/// Why a saved game cannot go on.
pub fn unusable(why: Unusable) -> String {
    t!(
        why.to_string(),
        match why {
            Unusable::Unreadable => "unreadable file".into(),
            Unusable::Outdated => "game from another version of the game".into(),
        }
    )
}

pub fn turn(turn: u32, turns: u32, side: &str) -> String {
    t!(
        format!("Tour {turn} sur {turns} : {side}"),
        format!("Turn {turn} of {turns}: {side}"),
    )
}

pub fn ready(units: usize, phase: Phase) -> String {
    let act = if on_foot(phase) {
        t!("bouger", "move")
    } else {
        t!("tirer", "fire")
    };
    if phase == Phase::Rally {
        return match units {
            1 => t!("1 unité peut essayer", "1 unit can try").into(),
            _ => t!(
                format!("{units} unités peuvent essayer"),
                format!("{units} units can try"),
            ),
        };
    }
    match units {
        0 => t!(
            format!("Plus aucune unité à faire {act}"),
            format!("No unit left to {act}"),
        ),
        1 => t!(
            format!("1 unité peut encore {act}"),
            format!("1 unit can still {act}"),
        ),
        _ => t!(
            format!("{units} unités peuvent encore {act}"),
            format!("{units} units can still {act}"),
        ),
    }
}

pub fn terrain(terrain: &Terrain) -> String {
    if terrain.movement == 0 {
        let text = match terrain.closed {
            None => t!("Barges seulement, vue libre", "Boats only, clear view"),
            Some(Closed::Ground) => t!(
                "On ne passe qu'en volant, vue libre",
                "Only for those who fly, clear view"
            ),
            Some(Closed::All) if terrain.blocks_sight => {
                t!(
                    "Personne ne passe, bloque la vue",
                    "Nobody goes through, blocks sight"
                )
            }
            Some(Closed::All) => t!("Personne ne passe, vue libre", "Nobody goes there, clear view"),
        };
        return text.into();
    }
    let cover = match terrain.cover {
        0 => t!("Aucun abri", "No cover").into(),
        cover => t!(format!("Abri {cover}"), format!("Cover {cover}")),
    };
    let sight = if terrain.blocks_sight {
        t!("bloque la vue", "blocks sight")
    } else {
        t!("vue libre", "clear view")
    };
    let several = terrain.movement > 1;
    let vehicles = match terrain.vehicles() {
        None => t!(". Véhicules : interdit", ". Vehicles: forbidden").into(),
        Some(points) if points != terrain.movement => {
            t!(format!(". Véhicules : {points}"), format!(". Vehicles: {points}"),)
        }
        Some(_) => String::new(),
    };
    let cost = terrain.movement;
    if several {
        t!(
            format!("{cover}, {sight}, coûte {cost} points{vehicles}"),
            format!("{cover}, {sight}, costs {cost} points{vehicles}"),
        )
    } else {
        t!(
            format!("{cover}, {sight}, coûte {cost} point{vehicles}"),
            format!("{cover}, {sight}, costs {cost} point{vehicles}"),
        )
    }
}

/// How high a hexagon is.
pub fn height(level: u8) -> String {
    t!(
        format!("Hauteur {level} ({} m)", 10 * u32::from(level)),
        format!("Height {level} ({} m)", 10 * u32::from(level)),
    )
}

pub fn objective(name: &str, held: bool) -> String {
    if held {
        t!(
            format!("Objectif tenu : {name}"),
            format!("Objective held: {name}"),
        )
    } else {
        t!(
            format!("Objectif à prendre : {name}"),
            format!("Objective to take: {name}"),
        )
    }
}

/// The state and the values of a unit.
pub fn values(unit: &Unit, now: &BattleUnit) -> String {
    let (left, full, fire, range) = (now.left, unit.strength, fire(unit, now), range(unit));
    let (morale, rank) = (unit.morale + now.rank, rank(now.rank));
    t!(
        format!("{left}/{full}, feu {fire}, {range}, moral {morale}{rank}"),
        format!("{left}/{full}, fire {fire}, {range}, morale {morale}{rank}"),
    )
}

/// What a unit has become in the battles of a campaign.
fn rank(rank: u8) -> &'static str {
    match rank {
        0 => "",
        1 => t!(", vétérans", ", veterans"),
        _ => t!(", élite", ", elite"),
    }
}

/// How many teams will be better in the next battle.
pub fn veterans(roster: &Roster) -> Option<String> {
    let ranks = || roster.values().flatten();
    let (all, elite) = (ranks().count(), ranks().filter(|rank| **rank > 1).count());
    let teams = if all > 1 {
        t!("équipes", "teams")
    } else {
        t!("équipe", "team")
    };
    let best = if elite > 0 {
        t!(
            format!(", dont {elite} d'élite"),
            format!(", {elite} of them elite")
        )
    } else {
        String::new()
    };
    (all > 0).then(|| {
        t!(
            format!("{all} {teams} de vétérans{best}"),
            format!("{all} veteran {teams}{best}"),
        )
    })
}

/// What a war has to play.
pub fn campaigns(campaigns: usize, battles: usize, won: usize) -> String {
    let some = |count: usize, one: &str, several: &str| {
        let what = if count > 1 { several } else { one };
        format!("{count} {what}")
    };
    let won = match won {
        0 => String::new(),
        1 => t!(", 1 gagnée", ", 1 won").into(),
        _ => t!(format!(", {won} gagnées"), format!(", {won} won")),
    };
    format!(
        "{}, {}{won}",
        some(
            campaigns,
            t!("campagne", "campaign"),
            t!("campagnes", "campaigns")
        ),
        some(battles, t!("bataille", "battle"), t!("batailles", "battles"))
    )
}

/// Why a battle of a campaign cannot be played yet.
pub fn locked(before: usize) -> String {
    t!(
        format!("après la bataille {before}"),
        format!("after battle {before}"),
    )
}

pub const CHOOSE_WAR: Tr = tr("Choisissez un conflit.", "Choose a war.");

pub fn starts(year: u16) -> String {
    year.to_string()
}

pub const VETERANS: Tr = tr(
    "Une victoire ouvre la bataille suivante. Les équipes qui gardent la moitié de leurs hommes reviennent complétées, avec un meilleur moral et un meilleur tir.",
    "A victory opens the next battle. Teams that keep half of their men come back at full strength, with better morale and better fire.",
);

/// What the program says before the window opens, when it cannot open what was asked.
pub fn unknown_scenario(known: &[&str]) -> String {
    t!(
        format!("Scénario introuvable. Scénarios présents : {}", known.join(", ")),
        format!("Scenario not found. Scenarios available: {}", known.join(", ")),
    )
}

pub fn unknown_map(known: &[&str]) -> String {
    t!(
        format!("Carte introuvable. Cartes présentes : {}", known.join(", ")),
        format!("Map not found. Maps available: {}", known.join(", ")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A string of a source file, and whether it is written once per language.
    struct Literal {
        text: String,
        line: usize,
        /// Inside `tr(…)` or `t!(…)`: the number of that call in the file.
        call: Option<usize>,
    }

    /// The strings of a source file, without its comments and without its tests.
    fn literals(source: &str) -> Vec<Literal> {
        let source = source
            .split("\n#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or_default();
        let letters: Vec<char> = source.chars().collect();
        let (mut found, mut calls, mut depth, mut line) = (Vec::new(), Vec::new(), 0_usize, 1);
        let (mut number, mut at) = (0, 0);
        let before = |at: usize, word: &str| {
            let start = at.saturating_sub(word.chars().count());
            let same = letters[start..at].iter().copied().eq(word.chars());
            let alone = start == 0 || !(letters[start - 1].is_alphanumeric() || letters[start - 1] == '_');
            same && alone
        };
        while at < letters.len() {
            match letters[at] {
                '\n' => line += 1,
                '/' if letters.get(at + 1) == Some(&'/') => {
                    while at + 1 < letters.len() && letters[at + 1] != '\n' {
                        at += 1;
                    }
                }
                // A letter between quotes, not the name of a lifetime.
                '\'' if letters.get(at + 1) == Some(&'\\') => at += 3,
                '\'' if letters.get(at + 2) == Some(&'\'') => at += 2,
                '(' => {
                    depth += 1;
                    if before(at, "tr") || before(at, "t!") {
                        number += 1;
                        calls.push((depth, number));
                    }
                }
                ')' => {
                    if calls.last().is_some_and(|(opened, _)| *opened == depth) {
                        calls.pop();
                    }
                    depth = depth.saturating_sub(1);
                }
                '"' => {
                    let mut text = String::new();
                    at += 1;
                    while at < letters.len() && letters[at] != '"' {
                        if letters[at] == '\\' {
                            at += 1;
                        }
                        if letters[at] == '\n' {
                            line += 1;
                        }
                        text.push(letters[at]);
                        at += 1;
                    }
                    found.push(Literal {
                        text,
                        line,
                        call: calls.last().map(|(_, number)| *number),
                    });
                }
                _ => {}
            }
            at += 1;
        }
        found
    }

    /// What a text shows of its own: its letters, without the values put in it.
    fn words(text: &str) -> String {
        let mut inside = false;
        let kept = text.chars().filter(|letter| {
            inside = (inside || *letter == '{') && *letter != '}';
            !inside && letter.is_alphabetic()
        });
        kept.collect()
    }

    /// The values put in a text, in order of their names.
    fn values(text: &str) -> Vec<&str> {
        let mut values: Vec<&str> = text
            .split('{')
            .skip(1)
            .filter_map(|rest| rest.split('}').next())
            .collect();
        values.sort_unstable();
        values
    }

    #[test]
    fn every_text_of_the_window_is_written_in_each_language() {
        let all = literals(include_str!("texts.rs"));
        assert!(all.len() > 1_000, "{}", all.len());
        for literal in &all {
            assert!(
                literal.call.is_some() || words(&literal.text).is_empty(),
                "texts.rs:{} : « {} » n'a qu'une langue",
                literal.line,
                literal.text
            );
        }
        // Side by side: French, then English, with the same values in them.
        let mut calls: BTreeMap<usize, Vec<&Literal>> = BTreeMap::new();
        for literal in &all {
            if let Some(call) = literal.call {
                calls.entry(call).or_default().push(literal);
            }
        }
        let mut pairs = 0;
        for texts in calls.values() {
            let [french, english] = texts[..] else {
                continue;
            };
            pairs += 1;
            let at = french.line;
            assert_eq!(values(&french.text), values(&english.text), "texts.rs:{at}");
            assert_eq!(
                words(&french.text).is_empty(),
                words(&english.text).is_empty(),
                "texts.rs:{at}"
            );
            for mark in [" :", "«", "»", " %", " !", " ?", " ;"] {
                assert!(!english.text.contains(mark), "texts.rs:{at} : {}", english.text);
            }
            for mark in ["“", "”"] {
                assert!(!french.text.contains(mark), "texts.rs:{at} : {}", french.text);
            }
        }
        assert!(pairs > 500, "{pairs}");
    }

    #[test]
    fn no_text_of_the_window_is_written_elsewhere() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        // Names of files, of keys and of options of the command line: nobody reads them in the window.
        let known = [
            "éditeur",
            "lourde",
            "indirecte",
            "précise",
            "discrète",
            "chef",
            "véhicule",
            "hélicoptère",
            "antiaérienne",
            "équipe",
            "général",
            "réglage",
            "Lisière",
            "<!-- pour : ",
            "langues possibles : fr, en",
        ];
        let mut read = 0;
        let mut waiting = vec![folder];
        while let Some(path) = waiting.pop() {
            if path.is_dir() {
                let files = std::fs::read_dir(path).expect("sources").flatten();
                waiting.extend(files.map(|file| file.path()));
                continue;
            }
            if path.file_name().is_some_and(|name| name == "texts.rs") {
                continue;
            }
            read += 1;
            let source = std::fs::read_to_string(&path).expect("source");
            for literal in literals(&source) {
                let french = literal
                    .text
                    .chars()
                    .any(|letter| !letter.is_ascii() && letter.is_alphabetic())
                    || ["« ", " »", " : ", " %", "l'", "d'"]
                        .iter()
                        .any(|mark| literal.text.contains(mark));
                assert!(
                    !french || known.contains(&literal.text.as_str()),
                    "{}:{} : « {} » doit aller dans texts.rs",
                    path.display(),
                    literal.line,
                    literal.text
                );
            }
        }
        assert!(read > 25, "{read}");
    }

    #[test]
    fn numbers_and_marks_follow_the_language() {
        let both = |text: fn() -> String| (lang::with(Lang::Fr, text), lang::with(Lang::En, text));
        assert_eq!(
            both(|| map_size(30, 20)),
            (
                "30 × 20 cases, soit 1,5 × 1 km".into(),
                "30 × 20 hexes, or 1.5 × 1 km".into()
            )
        );
        assert_eq!(both(|| percent(25)), ("25 %".into(), "25%".into()));
        assert_eq!(
            both(|| copied("Le gué")),
            (
                "« Le gué » : votre copie. La carte du jeu ne change pas.".into(),
                "“Le gué”: your copy. The map of the game does not change.".into()
            )
        );
        assert_eq!(
            both(|| make_again(1) + " / " + &make_again(3)),
            (
                "Refaire 1 case / Refaire 3 cases".into(),
                "Redo 1 hex / Redo 3 hexes".into()
            )
        );
        assert_eq!(
            both(|| campaigns(2, 1, 3)),
            (
                "2 campagnes, 1 bataille, 3 gagnées".into(),
                "2 campaigns, 1 battle, 3 won".into()
            )
        );
        assert_eq!(
            both(|| level_name(Level::Hard)),
            ("difficile".into(), "hard".into())
        );
        assert_eq!(
            both(|| SETTINGS.say().into()),
            ("Réglages".into(), "Settings".into())
        );
    }

    #[test]
    fn every_refusal_is_said_in_each_language() {
        let both = |why: Refusal| {
            (
                lang::with(Lang::Fr, || refusal(why)),
                lang::with(Lang::En, || refusal(why)),
            )
        };
        let (french, english) = both(Refusal::TooFar);
        assert_eq!((french.as_str(), english.as_str()), ("trop loin", "too far"));
        let (french, english) = both(Refusal::Full);
        assert_eq!(french, Refusal::Full.to_string());
        assert_eq!(english, "the stack would exceed 3 units");
        assert_eq!(
            lang::with(Lang::En, || forbidden(Refusal::OutOfRange)),
            "Impossible: out of range"
        );
        assert_eq!(
            lang::with(Lang::En, || trouble(&Trouble::Size(4, 300))),
            "size 4 × 300: from 8 to 200 hexes a side"
        );
        assert_eq!(
            lang::with(Lang::Fr, || trouble(&Trouble::Nothing)),
            Trouble::Nothing.to_string()
        );
    }

    /// The texts of the buttons that share a line: in English they must not be much longer than in
    /// French, or the line no longer fits.
    #[test]
    fn the_english_of_the_buttons_is_not_much_longer() {
        let buttons = [
            SETTINGS,
            CLOSE,
            TROOPS_BUTTON,
            SORT_BUSY,
            SORT_FIXED,
            LOUDER,
            QUIETER,
            MUTE,
            KEEP,
            OPEN,
            RENAME,
            UNDO,
            DRAW,
            MAKE,
            AGAIN,
            EVERY_TERRAIN,
            NARROW,
            WIDE,
            YES,
            NO,
            WRITE,
            REMOVE,
            PUT,
            ADD_SIDE,
            REMOVE_SIDE,
            LET_ATTACK,
            MISSION,
            ADVICE,
            TIPS,
            BOARD,
            ALIGHT,
            JOIN,
            SPLIT,
            TURN_LEFT,
            TURN_RIGHT,
            CANCEL,
            BACK,
            GO_ON,
            RESUME,
            NEW_GAME,
            CAMPAIGNS,
            SAVES,
            LOAD,
            SAVE,
            DELETE,
            SURE,
            QUIT,
            PLAY,
            REPLAY,
            NEXT_BATTLE,
            EDITOR,
            DRAFTS,
            HELP_TITLE,
            RULES,
            ALL_RULES,
            EDIT_AGAIN,
            NEW_MAP,
            MAKE_MAP,
            MAKE_ANOTHER,
        ];
        for button in buttons {
            let (french, english) = (button.get(Lang::Fr), button.get(Lang::En));
            assert!(
                english.chars().count() <= french.chars().count() + 4,
                "{french} / {english}"
            );
        }
    }
}
