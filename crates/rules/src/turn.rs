//! The sequence of play: each side in turn plays the eight phases, then the next turn begins.

use std::fmt;

/// The eight phases of a player turn, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Broken units try to recover.
    Rally,
    /// The active side fires instead of moving.
    PrepFire,
    /// The active side moves.
    Movement,
    /// The enemies fire at what moved.
    DefensiveFire,
    /// Units that moved fire, less effectively.
    AdvancingFire,
    /// Broken units flee to cover.
    Rout,
    /// The active side advances by one hexagon.
    Advance,
    /// Units sharing a hexagon fight.
    CloseCombat,
}

impl Phase {
    /// All the phases, in order.
    pub const ALL: [Self; 8] = [
        Self::Rally,
        Self::PrepFire,
        Self::Movement,
        Self::DefensiveFire,
        Self::AdvancingFire,
        Self::Rout,
        Self::Advance,
        Self::CloseCombat,
    ];

    /// The phase that follows, or `None` when the player turn is over.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        match self {
            Self::Rally => Some(Self::PrepFire),
            Self::PrepFire => Some(Self::Movement),
            Self::Movement => Some(Self::DefensiveFire),
            Self::DefensiveFire => Some(Self::AdvancingFire),
            Self::AdvancingFire => Some(Self::Rout),
            Self::Rout => Some(Self::Advance),
            Self::Advance => Some(Self::CloseCombat),
            Self::CloseCombat => None,
        }
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Rally => "Ralliement",
            Self::PrepFire => "Tir de préparation",
            Self::Movement => "Mouvement",
            Self::DefensiveFire => "Tir défensif",
            Self::AdvancingFire => "Tir en marche",
            Self::Rout => "Déroute",
            Self::Advance => "Avance",
            Self::CloseCombat => "Combat rapproché",
        })
    }
}

/// Where the game stands. Sides are numbered in playing order, from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    /// Turn number, from 1.
    pub turn: u32,
    /// The side whose player turn it is.
    pub active: usize,
    /// The side giving orders now: the active one, except in defensive fire.
    pub acting: usize,
    /// The current phase.
    pub phase: Phase,
}

impl Clock {
    /// The beginning of a game.
    #[must_use]
    pub const fn start() -> Self {
        Self {
            turn: 1,
            active: 0,
            acting: 0,
            phase: Phase::Rally,
        }
    }

    /// What comes next, given the team of each side in playing order.
    ///
    /// In defensive fire, every enemy of the active side acts, one after the other.
    #[must_use]
    pub fn advance(self, teams: &[u8]) -> Self {
        if self.phase == Phase::DefensiveFire
            && let Some(acting) = self.next_enemy(teams, self.acting)
        {
            return Self { acting, ..self };
        }
        match self.phase.next() {
            Some(phase) => {
                let next = Self {
                    phase,
                    acting: self.active,
                    ..self
                };
                if phase == Phase::DefensiveFire {
                    // Without any enemy, nobody fires back.
                    next.next_enemy(teams, self.active)
                        .map_or_else(|| next.advance(teams), |acting| Self { acting, ..next })
                } else {
                    next
                }
            }
            None if self.active + 1 < teams.len() => Self {
                active: self.active + 1,
                acting: self.active + 1,
                phase: Phase::Rally,
                ..self
            },
            None => Self {
                turn: self.turn.saturating_add(1),
                ..Self::start()
            },
        }
    }

    /// The first enemy of the active side to play after `side`, stopping at the active side.
    fn next_enemy(self, teams: &[u8], side: usize) -> Option<usize> {
        let own = teams.get(self.active)?;
        (1..teams.len())
            .map(|step| (side + step) % teams.len())
            .take_while(|other| *other != self.active)
            .find(|other| teams[*other] != *own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The active and acting sides of each step of the first turn.
    fn first_turn(teams: &[u8]) -> Vec<(usize, usize, Phase)> {
        std::iter::successors(Some(Clock::start()), |clock| Some(clock.advance(teams)))
            .take_while(|clock| clock.turn == 1)
            .map(|clock| (clock.active, clock.acting, clock.phase))
            .collect()
    }

    #[test]
    fn phases_follow_each_other_in_order() {
        for pair in Phase::ALL.windows(2) {
            assert_eq!(pair[0].next(), Some(pair[1]));
        }
        assert_eq!(Phase::CloseCombat.next(), None);
    }

    #[test]
    fn two_sides_play_eight_phases_each() {
        let steps = first_turn(&[1, 2]);
        assert_eq!(steps.len(), 16);
        assert_eq!(steps[3], (0, 1, Phase::DefensiveFire));
        assert_eq!(steps[4], (0, 0, Phase::AdvancingFire));
        assert_eq!(steps[8], (1, 1, Phase::Rally));
        assert_eq!(steps[11], (1, 0, Phase::DefensiveFire));
    }

    #[test]
    fn every_enemy_fires_back_and_no_ally_does() {
        let firing: Vec<_> = first_turn(&[1, 2, 1, 2])
            .into_iter()
            .filter(|step| step.2 == Phase::DefensiveFire)
            .map(|step| (step.0, step.1))
            .collect();
        assert_eq!(
            firing,
            [(0, 1), (0, 3), (1, 2), (1, 0), (2, 3), (2, 1), (3, 0), (3, 2)]
        );
    }

    #[test]
    fn without_enemies_nobody_fires_back() {
        assert_eq!(first_turn(&[1, 1]).len(), 14);
    }
}
