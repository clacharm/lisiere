//! Veterans: the teams that come through a battle of a campaign are better in the next one.

use std::collections::BTreeMap;

use crate::battle::{Battle, BattleUnit, State};
use crate::data::GameData;

/// The highest rank.
pub const ELITE: u8 = 2;
/// What each rank adds to the firepower, in percent. It also adds one to the morale.
pub(crate) const VETERAN_FIRE: u32 = 10;

/// The ranks of the veterans of each type of unit, by key, the highest ones first.
pub type Roster = BTreeMap<String, Vec<u8>>;

impl Battle {
    /// The units of a side, on the map or expected.
    fn enlisted(&mut self, side: usize) -> impl Iterator<Item = &mut BattleUnit> {
        let expected = self.arrivals.iter_mut().map(|arrival| &mut arrival.unit);
        self.units
            .iter_mut()
            .chain(expected)
            .filter(move |unit| unit.side == side)
    }

    /// Gives the veterans of the battles before to a side, just after [`Battle::new`]. They take the
    /// place of recruits of the same type, those already on the map first.
    pub fn enlist(&mut self, side: usize, roster: &Roster) {
        let mut roster = roster.clone();
        for ranks in roster.values_mut() {
            ranks.sort_unstable();
        }
        for unit in self.enlisted(side) {
            let best = roster.get_mut(&unit.kind).and_then(Vec::pop);
            unit.rank = best.unwrap_or(0).min(ELITE);
        }
    }

    /// The veterans of a side after this battle: the teams that have kept half of their men, those
    /// that never came, and those of `before` that had no place here.
    #[must_use]
    pub fn veterans(&self, data: &GameData, side: usize, before: &Roster) -> Roster {
        let mut roster = Roster::new();
        let mut used: BTreeMap<&str, usize> = BTreeMap::new();
        let mut keep = |kind: &str, rank: u8| {
            if rank > 0 {
                roster.entry(kind.to_owned()).or_default().push(rank.min(ELITE));
            }
        };
        for unit in self.units.iter().filter(|unit| unit.side == side) {
            *used.entry(&unit.kind).or_default() += 1;
            let whole = data.units[&unit.kind].strength;
            if unit.state != State::Lost && unit.left * 2 >= whole {
                keep(&unit.kind, unit.rank + 1);
            }
        }
        for arrival in self.arrivals.iter().filter(|arrival| arrival.unit.side == side) {
            *used.entry(&arrival.unit.kind).or_default() += 1;
            keep(&arrival.unit.kind, arrival.unit.rank);
        }
        for (kind, ranks) in before {
            let mut ranks = ranks.clone();
            ranks.sort_unstable_by(|a, b| b.cmp(a));
            let places = used.get(kind.as_str()).copied().unwrap_or(0);
            for rank in ranks.into_iter().skip(places) {
                keep(kind, rank);
            }
        }
        for ranks in roster.values_mut() {
            ranks.sort_unstable_by(|a, b| b.cmp(a));
        }
        roster
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn farm() -> (GameData, Battle, String) {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
        let data = GameData::load(&folder).expect("data folder");
        let battle = Battle::new(&data, &data.scenarios["farm"], 1);
        let kind = battle.units[0].kind.clone();
        (data, battle, kind)
    }

    #[test]
    fn veterans_fight_better() {
        let (data, mut battle, kind) = farm();
        let before = battle.morale(&data, 0);
        battle.enlist(0, &Roster::from([(kind, vec![1, 2])]));
        assert_eq!((battle.units[0].rank, battle.morale(&data, 0)), (2, before + 2));
        assert!(
            battle
                .units
                .iter()
                .filter(|unit| unit.side == 1)
                .all(|unit| unit.rank == 0)
        );
    }

    #[test]
    fn only_teams_with_half_of_their_men_become_veterans() {
        let (data, mut battle, kind) = farm();
        let own = |battle: &Battle| battle.units.iter().filter(|unit| unit.side == 0).count();
        let all = |roster: &Roster| roster.values().map(Vec::len).sum::<usize>();
        let nobody = Roster::new();
        assert_eq!(all(&battle.veterans(&data, 0, &nobody)), own(&battle));
        battle.units[0].left = data.units[&kind].strength / 2 - 1;
        assert_eq!(all(&battle.veterans(&data, 0, &nobody)), own(&battle) - 1);
        battle.units[0].left = data.units[&kind].strength;
        battle.units[0].rank = ELITE;
        let ranks = &battle.veterans(&data, 0, &nobody)[&kind];
        assert_eq!(ranks[0], ELITE, "never above");
        battle.units[0].state = State::Lost;
        assert!(
            !battle
                .veterans(&data, 0, &nobody)
                .get(&kind)
                .is_some_and(|ranks| ranks[0] == ELITE)
        );
    }

    #[test]
    fn veterans_without_a_place_wait_for_another_battle() {
        let (data, battle, _) = farm();
        let before = Roster::from([("elsewhere".into(), vec![1, 2])]);
        assert_eq!(battle.veterans(&data, 0, &before)["elsewhere"], [2, 1]);
    }
}
