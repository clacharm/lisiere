//! Saved games: the dice and every order, played again to find the battle where it was.

use serde::{Deserialize, Serialize};

use crate::battle::{Battle, Order};
use crate::data::{Control, GameData, Scenario};
use crate::veterans::Roster;

/// Changes when the files can no longer be read.
const FORMAT: u32 = 1;

/// Where a battle belongs in a campaign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage {
    /// Key of the campaign.
    pub campaign: String,
    /// Rank of the battle, from 0.
    pub battle: usize,
    /// The teams that have come through the battles before.
    #[serde(default)]
    pub veterans: Roster,
}

/// A saved game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Save {
    format: u32,
    /// Key of the scenario.
    pub scenario: String,
    /// The side of the player.
    pub player: usize,
    /// The level of the computer, by name.
    pub level: String,
    /// The campaign it belongs to.
    pub stage: Option<Stage>,
    /// The turn it has reached, to tell the saves apart.
    pub turn: u32,
    /// The dice.
    pub seed: u64,
    orders: Vec<Order>,
    /// Sums up the battle at that time.
    mark: u64,
}

/// Why a saved game cannot go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Unusable {
    /// Not a save, or damaged.
    #[error("fichier illisible")]
    Unreadable,
    /// The rules, the units or the scenario have changed since.
    #[error("partie d'une autre version du jeu")]
    Outdated,
}

/// The scenario with one side for the player, and the computer for the others.
#[must_use]
pub fn played_by(scenario: &Scenario, player: usize) -> Scenario {
    let mut scenario = scenario.clone();
    for (number, side) in scenario.sides.iter_mut().enumerate() {
        side.control = if number == player {
            Control::Human
        } else {
            Control::Computer
        };
    }
    scenario
}

/// A number that changes with anything in the battle.
fn mark(battle: &Battle) -> u64 {
    let mut all = format!(
        "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
        battle.units,
        battle.air,
        battle.arrivals,
        battle.works,
        battle.changed,
        battle.sites,
        battle.clock,
        battle.objectives,
        battle.dice,
        battle.turns,
        battle.attacker
    );
    if battle.night > 0 {
        all += &format!("{:?}{:?}{:?}", battle.night, battle.flares, battle.burning);
    }
    // Recruits are the rule: battles saved before there were veterans stay readable.
    all = all.replace(", rank: 0 ", " ");
    // FNV-1a: the same everywhere, unlike the hashes of the standard library.
    all.bytes().fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

impl Save {
    /// Keeps a battle that began with the dice `seed`.
    #[must_use]
    pub fn new(
        battle: &Battle,
        scenario: &str,
        seed: u64,
        player: usize,
        level: &str,
        stage: Option<Stage>,
    ) -> Self {
        Self {
            format: FORMAT,
            scenario: scenario.into(),
            player,
            level: level.into(),
            stage,
            turn: battle.clock.turn.min(battle.turns),
            seed,
            orders: battle.orders.clone(),
            mark: mark(battle),
        }
    }

    /// The content of its file.
    #[must_use]
    pub fn write(&self) -> String {
        // Only maps with odd keys can fail, and there are none.
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Reads the content of a file.
    ///
    /// # Errors
    /// It is not a save, or not of this version.
    pub fn read(text: &str) -> Result<Self, Unusable> {
        let save: serde_json::Value = serde_json::from_str(text).map_err(|_| Unusable::Unreadable)?;
        match save.get("format").and_then(serde_json::Value::as_u64) {
            None => Err(Unusable::Unreadable),
            Some(format) if format != u64::from(FORMAT) => Err(Unusable::Outdated),
            Some(_) => serde_json::from_value(save).map_err(|_| Unusable::Unreadable),
        }
    }

    /// Plays every order again. Gives the scenario, as it was played, and the battle.
    ///
    /// # Errors
    /// The game has changed since: the battle would not be the same.
    pub fn restore(&self, data: &GameData) -> Result<(Scenario, Battle), Unusable> {
        let scenario = data.scenarios.get(&self.scenario).ok_or(Unusable::Outdated)?;
        if self.player >= scenario.sides.len() {
            return Err(Unusable::Outdated);
        }
        let scenario = played_by(scenario, self.player);
        let mut battle = Battle::new(data, &scenario, self.seed);
        if let Some(stage) = &self.stage {
            battle.enlist(self.player, &stage.veterans);
        }
        for order in &self.orders {
            battle
                .apply(data, order.clone())
                .map_err(|_| Unusable::Outdated)?;
        }
        if mark(&battle) == self.mark {
            Ok((scenario, battle))
        } else {
            Err(Unusable::Outdated)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::computer::Level;
    use std::path::Path;

    fn halfway() -> (GameData, Battle) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let mut battle = Battle::new(&data, &data.scenarios["farm"], 7);
        while battle.clock.turn < 3 {
            let order = battle.decide(&data, Level::Normal);
            battle.apply(&data, order).expect("a good order");
        }
        (data, battle)
    }

    #[test]
    fn a_saved_battle_goes_on_where_it_was() {
        let (data, battle) = halfway();
        let stage = Some(Stage {
            campaign: "test".into(),
            battle: 1,
            veterans: Roster::from([("french_assault".into(), vec![1])]),
        });
        let save = Save::new(&battle, "farm", 7, 1, "normal", stage);
        let read = Save::read(&save.write()).expect("a save");
        assert_eq!((&read, read.turn), (&save, 3));
        let (scenario, restored) = read.restore(&data).expect("same version");
        assert_eq!(restored, battle);
        let controls: Vec<_> = scenario.sides.iter().map(|side| side.control).collect();
        assert_eq!(controls, [Control::Computer, Control::Human]);
    }

    #[test]
    fn a_save_of_another_version_is_refused() {
        let (mut data, battle) = halfway();
        let save = Save::new(&battle, "farm", 7, 0, "normal", None);
        for wrong in ["", "{}", "{\"format\": 1}"] {
            assert_eq!(Save::read(wrong), Err(Unusable::Unreadable));
        }
        assert_eq!(Save::read("{\"format\": 99}"), Err(Unusable::Outdated));
        let mut odd = save.clone();
        odd.player = 9;
        assert_eq!(odd.restore(&data).err(), Some(Unusable::Outdated));
        for unit in data.units.values_mut() {
            unit.strength += 1;
        }
        assert_eq!(save.restore(&data).err(), Some(Unusable::Outdated));
        data.scenarios.clear();
        assert_eq!(save.restore(&data).err(), Some(Unusable::Outdated));
    }
}
