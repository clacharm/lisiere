//! The hexagonal board, in axial coordinates.

/// One hexagon of the board: `q` is the column, `r` runs along it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hex {
    /// Column.
    pub q: i16,
    /// Position along the column.
    pub r: i16,
}

/// Steps towards the six neighbours, in rotation order.
const STEPS: [(i16, i16); 6] = [(0, -1), (1, -1), (1, 0), (0, 1), (-1, 1), (-1, 0)];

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
