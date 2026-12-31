//! Pictures of the statues without opening the game, to work on them:
//! `LISIERE_STATUES=<folder> LISIERE_ARMY=<nation> cargo test -p lisiere -- --ignored every_statue`.
//! With `LISIERE_UNIT=<key>`, one unit only, larger and from four sides.
//! With `LISIERE_TURN=<degrees>`, only what has a turret, with its turret turned aside.

use std::path::Path;

use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use lisiere_rules::data::GameData;

use super::{base, statue};
use crate::figures::Look;

struct Sheet {
    wide: usize,
    pixels: Vec<Vec3>,
    depth: Vec<f32>,
}

impl Sheet {
    /// Draws a mesh in a square, seen from a side and from above, in radians.
    fn draw(
        &mut self,
        (mesh, pivot): (&Mesh, Vec3),
        corner: (usize, usize),
        side: usize,
        (turn, rise): (f32, f32),
    ) {
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|own| own.as_float3())
            .expect("points");
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|own| own.as_float3())
            .expect("normals");
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("colours");
        };
        let toward = Vec3::new(turn.cos() * rise.cos(), turn.sin() * rise.cos(), rise.sin());
        let right = Vec3::Z.cross(toward).normalize();
        let up = toward.cross(right);
        let zoom = side as f32 / 58.0;
        let sun = Vec3::new(-0.5, 0.45, 0.75).normalize();
        let seen: Vec<Vec3> = points
            .iter()
            .map(|point| {
                let point = Vec3::from_array(*point) + pivot - Vec3::Z * 9.0;
                let half = side as f32 / 2.0;
                Vec3::new(
                    half + zoom * point.dot(right),
                    half - zoom * point.dot(up),
                    point.dot(toward),
                )
            })
            .collect();
        let corners: Vec<usize> = mesh.indices().expect("corners").iter().collect();
        for corner_of in corners.as_chunks::<3>().0 {
            let [a, b, c] = corner_of.map(|number| seen[number]);
            let area = (b - a).truncate().perp_dot((c - a).truncate());
            if area.abs() < 1e-6 {
                continue;
            }
            let (low, high) = (a.min(b).min(c), a.max(b).max(c));
            let limit = side as f32 - 1.0;
            for y in low.y.clamp(0.0, limit) as usize..=high.y.clamp(0.0, limit) as usize {
                for x in low.x.clamp(0.0, limit) as usize..=high.x.clamp(0.0, limit) as usize {
                    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let one = (b.truncate() - at).perp_dot(c.truncate() - at) / area;
                    let two = (c.truncate() - at).perp_dot(a.truncate() - at) / area;
                    let three = 1.0 - one - two;
                    if one < 0.0 || two < 0.0 || three < 0.0 {
                        continue;
                    }
                    let depth = one * a.z + two * b.z + three * c.z;
                    let place = (corner.1 + y) * self.wide + corner.0 + x;
                    if depth <= self.depth[place] {
                        continue;
                    }
                    self.depth[place] = depth;
                    let mix = |values: [Vec3; 3]| values[0] * one + values[1] * two + values[2] * three;
                    let normal = mix(corner_of.map(|number| Vec3::from_array(normals[number])));
                    let normal = normal.normalize_or(Vec3::Z);
                    let color = mix(corner_of.map(|number| {
                        let [red, green, blue, _] = colors[number];
                        Vec3::new(red, green, blue)
                    }));
                    let light = 0.42 + 0.12 * normal.z + 0.75 * normal.dot(sun).max(0.0);
                    self.pixels[place] = color * light;
                }
            }
        }
    }
}

#[test]
#[ignore = "writes pictures, to work on the statues"]
fn every_statue_can_be_seen() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let data = GameData::load(&folder).expect("data folder");
    let target = std::env::var("LISIERE_STATUES").expect("LISIERE_STATUES");
    let (army, only) = (
        std::env::var("LISIERE_ARMY").ok(),
        std::env::var("LISIERE_UNIT").ok(),
    );
    // In degrees: only what has a turret is drawn then, with its turret turned aside.
    let turned = std::env::var("LISIERE_TURN").ok();
    let turned: Option<f32> = turned.map(|turn| turn.parse().expect("degrees"));
    let units: Vec<_> = data
        .units
        .iter()
        .filter(|(key, kind)| {
            army.as_ref().is_none_or(|army| *army == kind.nation)
                && only.as_ref().is_none_or(|only| only == *key)
                && (turned.is_none()
                    || statue(&Look::of(kind, &data.nations[&kind.nation]), &kind.nation)
                        .1
                        .is_some())
        })
        .collect();
    assert!(!units.is_empty(), "no such unit");
    // From the usual side of the player, then from behind.
    let (side, views): (usize, &[(f32, f32)]) = if only.is_some() {
        (720, &[(-0.9, 0.6), (0.5, 0.35), (2.2, 0.6), (-1.57, 0.12)])
    } else {
        (330, &[(-0.9, 0.6), (2.2, 0.6)])
    };
    let across = if only.is_some() { 2 } else { 6 };
    let cells = units.len() * views.len();
    let (wide, tall) = (across * side, cells.div_ceil(across) * side);
    let mut sheet = Sheet {
        wide,
        pixels: vec![Vec3::new(0.12, 0.2, 0.07); wide * tall],
        depth: vec![f32::MIN; wide * tall],
    };
    let mut cell = 0;
    for (key, kind) in &units {
        let look = Look::of(kind, &data.nations[&kind.nation]);
        let (base, (statue, turret)) = (base(&look), statue(&look, &kind.nation));
        let turret = turret.map(|(mesh, pivot)| {
            let turn = Quat::from_rotation_z(turned.unwrap_or(0.0).to_radians());
            (mesh.rotated_by(turn), pivot)
        });
        let triangles = |mesh: &Mesh| mesh.indices().map_or(0, |corners| corners.len() / 3);
        let triangles = triangles(&statue) + turret.as_ref().map_or(0, |turret| triangles(&turret.0));
        println!(
            "row {} column {}: {key}, {triangles} triangles",
            cell / across + 1,
            cell % across + 1
        );
        for view in views {
            let corner = (cell % across * side, cell / across * side);
            sheet.draw((&base, Vec3::ZERO), corner, side, *view);
            sheet.draw((&statue, Vec3::ZERO), corner, side, *view);
            if let Some((turret, pivot)) = &turret {
                sheet.draw((turret, *pivot), corner, side, *view);
            }
            cell += 1;
        }
    }
    let bytes = sheet
        .pixels
        .iter()
        .flat_map(|color| {
            Color::linear_rgb(color.x, color.y, color.z)
                .to_srgba()
                .to_u8_array()
        })
        .collect();
    let size = Extent3d {
        width: wide as u32,
        height: tall as u32,
        depth_or_array_layers: 1,
    };
    let picture = Image::new(
        size,
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let name = only.or(army).unwrap_or_else(|| "all".into());
    let name = turned.map_or(name.clone(), |turn| format!("{name}_{turn}"));
    let file = Path::new(&target).join(format!("{name}.png"));
    let picture = picture.try_into_dynamic().expect("a picture");
    picture.save(&file).expect("a folder to write in");
    println!("{}", file.display());
}
