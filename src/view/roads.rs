//! Roads and rails as the player sees them: the finished pieces of each road kind, and of rail,
//! drawn as one network of ribbons (`gizmo`'s `MeshData::ribbon`), a strip along each straight run of pieces of the same
//! kind, so a road runs on through its bends and junctions rather than as a row of tiles.
//! Rebuilt when the set of finished pieces changes. The ribbons lie on the ground's heights.
//!
//! Each kind samples its strip texture (`tools/blender/roads.py`): u across, v along, repeating
//! every two widths (the texture is twice as long as it is wide). A straight run of pieces is one
//! strip, so the texture runs on unbroken; where strips overlap at a bend or a junction, those
//! along z lie a little above those along x, so the same one always shows.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;
use gizmo::renderer::asset::primitives::ribbon::{ribbon_data, Ribbon};
use gizmo::renderer::components::MeshData;
use gizmo::rts::PlacementGrid;

use crate::data::GameData;
use crate::sim::{Construction, SimBuilding};

/// The network as last drawn: per road kind, its cells and the entity drawing it (a resource).
#[derive(Default)]
pub(super) struct RoadViews {
    drawn: BTreeMap<String, (BTreeSet<(i32, i32)>, Entity)>,
}

/// How a road kind looks: its width across, metres, and its texture (under `assets/textures`).
fn look(kind: &str) -> (f32, &'static str) {
    match kind {
        "stone_road" => (2.0, "road_stone.png"),
        "wagon_rail" => (1.6, "road_rail.png"),
        _ => (1.9, "road_track.png"),
    }
}

/// Over the ground: a lone piece's square, the strips along x, the strips along z, metres.
const LIFT: [f32; 3] = [0.026, 0.030, 0.034];

/// Brings the drawn network up to date with the finished road pieces.
pub(super) fn update(world: &mut World) {
    let pieces: BTreeMap<String, BTreeSet<(i32, i32)>> = {
        let (Some(data), Some(grid)) = (
            world.get_resource::<GameData>(),
            world.get_resource::<PlacementGrid>(),
        ) else {
            return;
        };
        let buildings = world.query::<(gizmo::prelude::Entity, &SimBuilding, &Transform)>();
        let sites = world.query::<&Construction>();
        let mut out: BTreeMap<String, BTreeSet<(i32, i32)>> = BTreeMap::new();
        for (e, b, t) in buildings.iter() {
            if sites.get(e).is_none()
                && data
                    .buildings
                    .get(&b.kind)
                    .is_some_and(|d| d.ground_speed.is_some() || d.rail)
            {
                out.entry(b.kind.clone())
                    .or_default()
                    .insert(grid.cell_at(t.position));
            }
        }
        out
    };
    let mut views = world.remove_resource::<RoadViews>().unwrap_or_default();
    let kinds: BTreeSet<String> = pieces.keys().chain(views.drawn.keys()).cloned().collect();
    for kind in kinds {
        let cells = pieces.get(&kind).cloned().unwrap_or_default();
        if views
            .drawn
            .get(&kind)
            .is_some_and(|(drawn, _)| *drawn == cells)
        {
            continue;
        }
        if let Some((_, old)) = views.drawn.remove(&kind) {
            if let Some(e) = world.live(old) {
                world.despawn(e);
            }
        }
        if cells.is_empty() {
            continue;
        }
        let entity = draw(world, &kind, &cells);
        views.drawn.insert(kind, (cells, entity));
    }
    world.insert_resource(views);
}

fn draw(world: &mut World, kind: &str, cells: &BTreeSet<(i32, i32)>) -> Entity {
    let (width, texture) = look(kind);
    let centre = |c: (i32, i32)| {
        world
            .get_resource::<PlacementGrid>()
            .map_or(Vec2::ZERO, |g| {
                let p = g.centre_of(gizmo::rts::CellRect {
                    x: c.0,
                    z: c.1,
                    width: 1,
                    depth: 1,
                });
                Vec2::new(p.x, p.z)
            })
    };
    let ribbon = |lift: f32| Ribbon {
        lift,
        skirt: 0.0,
        repeat: width * 2.0,
        ..Ribbon::new(width)
    };
    let ground = super::ground::heights(world);
    let mut vertices = Vec::new();
    // Straight runs along x, then along z: one strip each, so the texture runs on unbroken, each
    // reaching half a width past its end cells' middles to close the corner at a bend.
    let runs = |along_x: bool| {
        let mut out: Vec<((i32, i32), (i32, i32))> = Vec::new();
        for &c in cells {
            let step = |c: (i32, i32), k: i32| {
                if along_x {
                    (c.0 + k, c.1)
                } else {
                    (c.0, c.1 + k)
                }
            };
            if cells.contains(&step(c, -1)) {
                continue;
            }
            let mut end = c;
            while cells.contains(&step(end, 1)) {
                end = step(end, 1);
            }
            out.push((c, end));
        }
        out
    };
    let mut alone: BTreeSet<(i32, i32)> = cells.clone();
    for (along_x, lift) in [(true, LIFT[1]), (false, LIFT[2])] {
        for (first, last) in runs(along_x) {
            if first == last {
                continue;
            }
            alone.remove(&first);
            alone.remove(&last);
            let (a, b) = (centre(first), centre(last));
            let dir = (b - a).normalize_or_zero() * width * 0.5;
            vertices.extend(ribbon_data(&[a - dir, b + dir], &ribbon(lift), &ground));
            // The cells between are in the run too.
            let mut c = first;
            while c != last {
                alone.remove(&c);
                c = if along_x {
                    (c.0 + 1, c.1)
                } else {
                    (c.0, c.1 + 1)
                };
            }
        }
    }
    // A piece with no neighbour: a square of road.
    for &c in &alone {
        let half = Vec2::new(width * 0.5, 0.0);
        vertices.extend(ribbon_data(
            &[centre(c) - half, centre(c) + half],
            &ribbon(LIFT[0]),
            &ground,
        ));
    }
    let path = crate::data::root()
        .join("assets/textures")
        .join(texture)
        .to_string_lossy()
        .into_owned();
    world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices),
        // The track's ragged grass edges are cut out.
        MaterialDesc::new()
            .with_pbr(Vec4::ONE, 0.95, 0.0)
            .with_alpha_cutoff(0.5)
            .with_texture_source(path),
        MeshRenderer::new(),
    ))
}
