//! What the figures are made of: rounded shapes, grouped in parts of one colour, lit from above.

use bevy::math::{Vec2, Vec3};

use super::sculpt::Picture;
use crate::noise::fade;

/// The outlines.
pub const INK: Vec3 = Vec3::new(0.11, 0.11, 0.1);
/// Where the light comes from: above, on the left.
const LIGHT: Vec2 = Vec2::new(-0.6, 0.8);
/// The most corners of a polygon.
const CORNERS: usize = 8;

/// A limb: one end and its thickness, then the other.
pub type Limb = (f32, f32, f32, f32, f32, f32);

#[derive(Debug, Clone, Copy)]
enum Shape {
    /// A segment, thicker at one end than at the other.
    Limb { from: Vec2, to: Vec2, thick: (f32, f32) },
    /// A disc, cut flat below a height.
    Dome { centre: Vec2, radius: f32, cut: f32 },
    /// A polygon without hollows: a point and the way out for each side.
    Polygon {
        sides: [(Vec2, Vec2); CORNERS],
        count: usize,
        round: f32,
    },
}

impl Shape {
    /// Distance to the shape, negative inside.
    fn far(&self, point: Vec2) -> f32 {
        match *self {
            Self::Limb { from, to, thick } => {
                let along = to - from;
                let t = ((point - from).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
                point.distance(from + along * t) - (thick.0 + (thick.1 - thick.0) * t)
            }
            Self::Dome { centre, radius, cut } => (point.distance(centre) - radius).max(cut - point.y),
            Self::Polygon { sides, count, round } => {
                let out = |(corner, out): &(Vec2, Vec2)| (point - *corner).dot(*out);
                sides[..count].iter().map(out).fold(f32::MIN, f32::max) - round
            }
        }
    }

    /// The corners of a box around it.
    fn bounds(&self) -> (Vec2, Vec2) {
        match *self {
            Self::Limb { from, to, thick } => {
                let thick = Vec2::splat(thick.0.max(thick.1));
                (from.min(to) - thick, from.max(to) + thick)
            }
            Self::Dome { centre, radius, cut } => {
                (Vec2::new(centre.x - radius, cut), centre + Vec2::splat(radius))
            }
            Self::Polygon { sides, count, round } => {
                let corners = sides[..count].iter().map(|side| side.0);
                let low = corners.clone().fold(Vec2::MAX, Vec2::min);
                (low - round, corners.fold(Vec2::MIN, Vec2::max) + round)
            }
        }
    }
}

/// How a part is painted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Lit, with a dark outline.
    Solid,
    /// One colour, without an outline.
    Flat,
    /// A soft shadow on the ground.
    Soft,
    /// Seen through: the blur of a rotor.
    Blur,
}

/// Shapes of one colour, that share their outline.
#[derive(Debug, Clone)]
pub struct Part {
    shapes: Vec<Shape>,
    colour: Vec3,
    style: Style,
    low: Vec2,
    high: Vec2,
}

impl Part {
    /// Distance to the part, negative inside.
    fn far(&self, point: Vec2) -> f32 {
        self.shapes
            .iter()
            .map(|shape| shape.far(point))
            .fold(f32::MAX, f32::min)
    }

    fn reaches(&self, point: Vec2) -> bool {
        point.cmpge(self.low).all() && point.cmple(self.high).all()
    }

    /// The part painted over what is already there.
    fn over(&self, point: Vec2, under: Vec3) -> Vec3 {
        let far = self.far(point);
        match self.style {
            Style::Soft => under.lerp(self.colour, 0.4 * fade(1.3, -0.5, far)),
            Style::Blur => under.lerp(self.colour, 0.22 * fade(0.2, -0.2, far)),
            Style::Flat => under.lerp(self.colour, fade(0.12, -0.12, far)),
            Style::Solid if far > 0.12 => under,
            Style::Solid => {
                // Brighter where the surface turns to the light, mostly near the edges.
                let lit = ((self.far(point + LIGHT * 0.5) - far) * 2.0).clamp(-1.0, 1.0);
                let shade = self.colour * (1.0 + 0.3 * lit * fade(-2.6, 0.0, far));
                let shade = shade.lerp(INK, 0.88 * fade(-0.5, -0.22, far));
                under.lerp(shade, fade(0.12, -0.12, far))
            }
        }
    }
}

/// The figures of a counter, part after part, the last ones in front.
#[derive(Debug, Clone)]
pub struct Scene {
    parts: Vec<Part>,
    /// A creature, behind everything else.
    creature: Option<Picture>,
    origin: Vec2,
    scale: f32,
    /// How much taller than wide the next figure is drawn.
    tall: f32,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            creature: None,
            origin: Vec2::ZERO,
            scale: 1.0,
            tall: 1.0,
        }
    }
}

impl Scene {
    pub fn creature(&mut self, picture: Picture) {
        self.creature = Some(picture);
    }

    /// Where the next figure stands, and how large.
    pub fn stand(&mut self, x: f32, y: f32, scale: f32) {
        (self.origin, self.scale, self.tall) = (Vec2::new(x, y), scale, 1.0);
    }

    /// Draws the next figure taller than it is: a long machine is easier to read that way.
    pub fn stretch(&mut self, tall: f32) {
        self.tall = tall;
    }

    fn place(&self, x: f32, y: f32) -> Vec2 {
        self.origin + Vec2::new(x, y * self.tall) * self.scale
    }

    /// The size of what is round, whatever the stretch.
    fn round(&self) -> f32 {
        self.scale * self.tall.sqrt()
    }

    fn part(&mut self, colour: Vec3, style: Style, shapes: Vec<Shape>) {
        // Room for the soft edge of a shadow.
        let margin = Vec2::splat(if style == Style::Soft { 1.4 } else { 0.2 });
        let (low, high) = shapes
            .iter()
            .map(Shape::bounds)
            .fold((Vec2::MAX, Vec2::MIN), |(low, high), (least, most)| {
                (low.min(least), high.max(most))
            });
        self.parts.push(Part {
            shapes,
            colour,
            style,
            low: low - margin,
            high: high + margin,
        });
    }

    /// Limbs that make one part.
    pub fn limbs(&mut self, colour: Vec3, style: Style, limbs: &[Limb]) {
        let shapes = limbs
            .iter()
            .map(|&(ax, ay, thick, bx, by, thin)| Shape::Limb {
                from: self.place(ax, ay),
                to: self.place(bx, by),
                thick: (thick * self.round(), thin * self.round()),
            })
            .collect();
        self.part(colour, style, shapes);
    }

    /// A polygon without hollows, its corners rounded by `round`.
    pub fn polygon(&mut self, colour: Vec3, style: Style, round: f32, corners: &[(f32, f32)]) {
        let corners: Vec<Vec2> = corners.iter().map(|&(x, y)| self.place(x, y)).collect();
        let count = corners.len().min(CORNERS);
        let next = |index: usize| corners[(index + 1) % count];
        let area: f32 = (0..count).map(|index| corners[index].perp_dot(next(index))).sum();
        let mut sides = [(Vec2::ZERO, Vec2::ZERO); CORNERS];
        for (index, side) in sides.iter_mut().enumerate().take(count) {
            let along = (next(index) - corners[index]).normalize_or_zero();
            *side = (corners[index], Vec2::new(along.y, -along.x) * area.signum());
        }
        let round = round * self.round();
        self.part(colour, style, vec![Shape::Polygon { sides, count, round }]);
    }

    /// A disc cut flat `cut` above its centre.
    pub fn dome(&mut self, colour: Vec3, style: Style, (x, y, radius, cut): (f32, f32, f32, f32)) {
        let dome = Shape::Dome {
            centre: self.place(x, y),
            radius: radius * self.round(),
            cut: self.place(x, y + cut).y,
        };
        self.part(colour, style, vec![dome]);
    }

    /// Distance to what is drawn with an outline, negative inside.
    #[cfg(test)]
    pub fn far(&self, point: Vec2) -> f32 {
        let solid = self.parts.iter().filter(|part| part.style == Style::Solid);
        solid
            .filter(|part| part.reaches(point))
            .map(|part| part.far(point))
            .chain(self.creature.iter().map(|creature| creature.far(point)))
            .fold(f32::MAX, f32::min)
    }

    /// Distance to a box around everything, negative inside.
    pub fn outside(&self, point: Vec2) -> f32 {
        let outside = |(low, high): (Vec2, Vec2)| (low - point).max(point - high).max_element();
        let parts = self.parts.iter().map(|part| (part.low, part.high));
        let creature = self.creature.iter().map(Picture::bounds);
        parts.chain(creature).map(outside).fold(f32::MAX, f32::min)
    }

    /// The figures painted over the card.
    pub fn over(&self, point: Vec2, card: Vec3) -> Vec3 {
        let mut shade = card;
        let mut far = self
            .creature
            .as_ref()
            .map_or(f32::MAX, |creature| creature.far(point));
        for part in &self.parts {
            // A little further than the part: the pale line around the figures.
            if part.style == Style::Solid
                && point.cmpge(part.low - 1.2).all()
                && point.cmple(part.high + 1.2).all()
            {
                far = far.min(part.far(point));
            }
        }
        shade = shade.lerp(card * 1.2, 0.7 * fade(1.1, 0.3, far) * fade(-0.2, 0.1, far));
        if let Some(creature) = &self.creature {
            shade = creature.over(point, shade);
        }
        for part in self.parts.iter().filter(|part| part.reaches(point)) {
            shade = part.over(point, shade);
        }
        shade
    }
}
