//! The hexagonal board, in axial coordinates.

use serde::{Deserialize, Serialize};

/// One hexagon of the board: `q` is the column, `r` runs along it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Hex {
    /// Column.
    pub q: i16,
    /// Position along the column.
    pub r: i16,
}

/// Steps towards the six neighbours, in rotation order.
const STEPS: [(i16, i16); 6] = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];

/// Twice the scalar product of two steps, when neighbours are one unit apart.
fn along(one: (i16, i16), other: (i16, i16)) -> i64 {
    let [q, r, other_q, other_r] = [one.0, one.1, other.0, other.1].map(i64::from);
    2 * (q * other_q + r * other_r) + q * other_r + r * other_q
}

impl Hex {
    /// The hexagon at column `q`, position `r`.
    #[must_use]
    pub const fn new(q: i16, r: i16) -> Self {
        Self { q, r }
    }

    /// The adjacent hexagons: six, or fewer at the very limit of the coordinates.
    pub fn neighbours(self) -> impl Iterator<Item = Self> {
        STEPS
            .into_iter()
            .filter_map(move |(q, r)| Some(Self::new(self.q.checked_add(q)?, self.r.checked_add(r)?)))
    }

    /// The number of the side, from 0 to 5 in the order of [`Hex::neighbours`], that looks the
    /// most towards another hexagon.
    #[must_use]
    pub fn direction(self, to: Self) -> u8 {
        let mut best = (i64::MIN, 0);
        for (side, step) in (0..).zip(STEPS) {
            let along = along(step, self.gap(to));
            if along > best.0 {
                best = (along, side);
            }
        }
        best.1
    }

    /// Whether another hexagon is in front of someone here who looks towards the side `facing`:
    /// at most 60 degrees to the left or to the right.
    #[must_use]
    pub fn in_front(self, facing: u8, other: Self) -> bool {
        let gap = self.gap(other);
        let along = along(STEPS[usize::from(facing % 6)], gap);
        // `along` is twice the length of the gap times the cosine, at least 1/2 here.
        along >= 0 && along * along >= self::along(gap, gap) / 2
    }

    fn gap(self, to: Self) -> (i16, i16) {
        (to.q.saturating_sub(self.q), to.r.saturating_sub(self.r))
    }

    /// Range between two hexagons, counted in hexagons.
    ///
    /// ```
    /// use lisiere_rules::hex::Hex;
    /// assert_eq!(Hex::new(0, 0).distance(Hex::new(2, 1)), 3);
    /// ```
    #[must_use]
    pub fn distance(self, other: Self) -> u32 {
        let q = i32::from(self.q) - i32::from(other.q);
        let r = i32::from(self.r) - i32::from(other.r);
        (q.unsigned_abs() + r.unsigned_abs() + (q + r).unsigned_abs()) / 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn six_different_neighbours_at_range_one() {
        let centre = Hex::new(3, -2);
        let neighbours: HashSet<Hex> = centre.neighbours().collect();
        assert_eq!(neighbours.len(), 6);
        assert!(neighbours.iter().all(|hex| centre.distance(*hex) == 1));
    }

    #[test]
    fn a_third_of_the_surroundings_is_in_front() {
        let centre = Hex::new(5, 5);
        for (side, next) in (0..).zip(centre.neighbours()) {
            assert_eq!(centre.direction(next), side);
            let far = Hex::new(5 + 4 * (next.q - 5), 5 + 4 * (next.r - 5));
            assert_eq!(centre.direction(far), side);
            assert!(centre.in_front(side, far));
            let front = centre.neighbours().filter(|other| centre.in_front(side, *other));
            assert_eq!(front.count(), 3, "this side and the two beside it");
            let behind = Hex::new(5 - (next.q - 5), 5 - (next.r - 5));
            assert!(!centre.in_front(side, behind));
        }
        // Just beyond 60 degrees.
        assert!(!centre.in_front(0, Hex::new(9, 6)));
    }

    #[test]
    fn distance_is_the_same_both_ways() {
        let (a, b) = (Hex::new(-4, 1), Hex::new(2, -3));
        assert_eq!(a.distance(b), 6);
        assert_eq!(b.distance(a), 6);
        assert_eq!(a.distance(a), 0);
    }

    #[test]
    fn extreme_coordinates_do_not_overflow() {
        let corner = Hex::new(i16::MAX, i16::MAX);
        assert_eq!(corner.distance(Hex::new(i16::MIN, i16::MIN)), 131_070);
        assert_eq!(corner.neighbours().count(), 2);
    }
}
