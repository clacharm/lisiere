//! Turns a sculpture into triangles: a surface is laid where the distance changes its sign.

use bevy::prelude::*;

use super::{Clay, Mould};

/// Side of the cells that a sculpture is cut into, in metres, for a creature of size 1.
const CELL: f32 = 0.077;
/// Cells along a block. A block far from the surface is not looked at any closer.
const BLOCK: i32 = 5;
/// The corners of a cell, in the order that [`EDGES`] counts them.
const CORNERS: [IVec3; 8] = [
    IVec3::new(0, 0, 0),
    IVec3::new(1, 0, 0),
    IVec3::new(0, 1, 0),
    IVec3::new(1, 1, 0),
    IVec3::new(0, 0, 1),
    IVec3::new(1, 0, 1),
    IVec3::new(0, 1, 1),
    IVec3::new(1, 1, 1),
];
const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

/// A creature in triangles. Here it looks towards `x` and `z` goes up, like the statues.
#[derive(Debug, Clone, Default)]
pub struct Cast {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    /// As on a screen, darker in the hollows.
    pub colors: Vec<Vec3>,
    pub corners: Vec<u32>,
    /// How far it is turned away on its counter, in radians.
    pub aside: f32,
}

/// From the axes of a sculpture to those of a statue.
const fn turned(point: Vec3) -> Vec3 {
    Vec3::new(-point.z, -point.x, point.y)
}

/// The distances at every corner of the cells.
struct Grid {
    /// Side of a cell.
    cell: f32,
    low: Vec3,
    size: IVec3,
    far: Vec<f32>,
}

impl Grid {
    fn of(clay: fn(Vec3) -> Clay, (low, high): (Vec3, Vec3), cell: f32) -> Self {
        let blocks = ((high - low) / (cell * BLOCK as f32)).ceil().as_ivec3();
        let size = blocks * BLOCK + 1;
        let mut grid = Self {
            cell,
            low,
            size,
            far: vec![f32::MAX; (size.x * size.y * size.z) as usize],
        };
        // Half of the diagonal of a block, and room for distances that are only close to the truth.
        let reach = 0.5 * cell * BLOCK as f32 * 3f32.sqrt() * 1.6;
        for_each(blocks, |block| {
            let first = block * BLOCK;
            let middle = grid.place(first) + cell * BLOCK as f32 / 2.0;
            let around = clay(middle).far;
            for_each(IVec3::splat(BLOCK + 1), |step| {
                let at = first + step;
                let number = grid.number(at);
                if around.abs() < reach {
                    grid.far[number] = clay(grid.place(at)).far;
                } else if grid.far[number] == f32::MAX {
                    grid.far[number] = around;
                }
            });
        });
        grid
    }

    fn place(&self, at: IVec3) -> Vec3 {
        self.low + at.as_vec3() * self.cell
    }

    const fn number(&self, at: IVec3) -> usize {
        ((at.z * self.size.y + at.y) * self.size.x + at.x) as usize
    }
}

fn for_each(size: IVec3, mut each: impl FnMut(IVec3)) {
    for z in 0..size.z {
        for y in 0..size.y {
            for x in 0..size.x {
                each(IVec3::new(x, y, z));
            }
        }
    }
}

/// The way out of the clay.
fn outwards(clay: fn(Vec3) -> Clay, at: Vec3) -> Vec3 {
    const STEP: f32 = 0.012;
    let ways = [
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(-1.0, -1.0, 1.0),
        Vec3::new(-1.0, 1.0, -1.0),
        Vec3::ONE,
    ];
    let slope: Vec3 = ways.iter().map(|way| *way * clay(at + *way * STEP).far).sum();
    slope.normalize_or(Vec3::Y)
}

impl Cast {
    /// Casts a sculpture that fits in a box, and makes it as large as asked: its details keep the
    /// same size on the counter.
    pub(super) fn of(mould: &Mould) -> Self {
        let (clay, bounds, size) = (mould.clay, mould.bounds, mould.size);
        let side = CELL * mould.coarse / size;
        let grid = Grid::of(clay, bounds, side);
        let mut cast = Self {
            aside: mould.aside,
            ..default()
        };
        let mut known = vec![u32::MAX; grid.far.len()];
        for_each(grid.size - 1, |cell| {
            let far = CORNERS.map(|corner| grid.far[grid.number(cell + corner)]);
            let crossings = EDGES
                .iter()
                .filter(|(one, other)| (far[*one] < 0.0) != (far[*other] < 0.0));
            let (sum, count) = crossings.fold((Vec3::ZERO, 0u8), |(sum, count), &(one, other)| {
                let share = far[one] / (far[one] - far[other]);
                let at = CORNERS[one].as_vec3().lerp(CORNERS[other].as_vec3(), share);
                (sum + at, count + 1)
            });
            if count == 0 {
                return;
            }
            known[grid.number(cell)] = u32::try_from(cast.points.len()).unwrap_or(u32::MAX);
            cast.point(clay, grid.place(cell) + sum / f32::from(count) * side, side, size);
        });
        // Four cells meet along each side of the grid: where it crosses the surface, they make a face.
        for_each(grid.size - 1, |at| {
            let inside = grid.far[grid.number(at)] < 0.0;
            for (along, one, other) in [
                (IVec3::X, IVec3::Y, IVec3::Z),
                (IVec3::Y, IVec3::Z, IVec3::X),
                (IVec3::Z, IVec3::X, IVec3::Y),
            ] {
                let crossed = inside != (grid.far[grid.number(at + along)] < 0.0);
                if !crossed || at.dot(one) == 0 || at.dot(other) == 0 {
                    continue;
                }
                let [a, b, c, d] =
                    [at - one - other, at - other, at, at - one].map(|cell| known[grid.number(cell)]);
                let face = if inside {
                    [a, b, c, a, c, d]
                } else {
                    [a, c, b, a, d, c]
                };
                cast.corners.extend(face);
            }
        });
        for point in &mut cast.points {
            *point *= size;
        }
        cast
    }

    /// How high its lowest point is, in metres.
    pub fn lowest(&self) -> f32 {
        self.points.iter().map(|point| point.z).fold(f32::MAX, f32::min)
    }

    /// Whether it stays clear of the ground.
    pub fn floats(&self) -> bool {
        self.lowest() > 0.25
    }

    /// Whether it is far above the ground.
    pub fn flies(&self) -> bool {
        self.lowest() > 0.7
    }

    fn point(&mut self, clay: fn(Vec3) -> Clay, at: Vec3, side: f32, size: f32) {
        let away = outwards(clay, at);
        let touched = clay(at);
        // Onto the surface itself, without leaving the cell.
        let at = at - away * touched.far.clamp(-0.5 * side, 0.5 * side);
        // What is near above a point keeps the light from it.
        let mut open = 1.0;
        for step in [0.06, 0.14, 0.3] {
            open -= 0.28 * ((step - clay(at + away * step).far) / step).clamp(0.0, 1.0);
        }
        if touched.skin.glows() {
            open = 1.0;
        }
        self.points.push(turned(at));
        self.normals.push(turned(away));
        self.colors.push(touched.skin.color(at, size) * open);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{MOULDS, Mould, Skin, ball};
    use super::*;
    use std::collections::HashMap;

    fn egg(point: Vec3) -> Clay {
        Clay {
            far: ball(point, Vec3::ZERO, Vec3::new(0.5, 0.8, 0.4)),
            skin: Skin::Flesh,
        }
    }

    /// Every side of a triangle belongs to another one, the other way round.
    fn closed(cast: &Cast) -> bool {
        let mut sides: HashMap<(u32, u32), i32> = HashMap::new();
        for corners in cast.corners.as_chunks::<3>().0 {
            for (one, other) in [(0, 1), (1, 2), (2, 0)] {
                *sides.entry((corners[one], corners[other])).or_default() += 1;
            }
        }
        sides
            .iter()
            .all(|((one, other), count)| sides.get(&(*other, *one)) == Some(count))
    }

    #[test]
    fn an_egg_is_closed_and_seen_from_outside() {
        let cast = Cast::of(&Mould {
            clay: egg,
            bounds: (Vec3::splat(-1.0), Vec3::ONE),
            size: 1.0,
            coarse: 1.0,
            aside: 0.0,
        });
        assert!(closed(&cast) && cast.points.len() > 500);
        for corners in cast.corners.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(|number| cast.points[number as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) >= 0.0);
        }
        // The tallest way of the egg goes up.
        let top = cast.points.iter().map(|point| point.z).fold(0.0, f32::max);
        assert!((top - 0.8).abs() < 0.02, "{top}");
    }

    #[test]
    fn every_creature_fits_in_its_box_and_is_closed() {
        for (model, mould) in &MOULDS {
            let cast = Cast::of(mould);
            assert!(closed(&cast), "{model:?}: the box cuts it");
            let triangles = cast.corners.len() / 3;
            println!("{model:?}: {triangles}");
            assert!((4_000..14_000).contains(&triangles), "{model:?}: {triangles}");
            assert!(cast.corners.iter().all(|number| *number != u32::MAX));
        }
    }
}
