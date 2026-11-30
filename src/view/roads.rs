//! Roads as the player sees them: the finished pieces of each road kind drawn as one network of
//! ribbons (`gizmo`'s `MeshData::ribbon`), a strip from each piece's middle to each neighbour's of
//! the same kind, so a road runs on through its bends and junctions rather than as a row of tiles.
//! Rebuilt when the set of finished pieces changes. The map is flat for now: the ribbons lie on
//! y = 0.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;
use gizmo::renderer::asset::primitives::ribbon::{ribbon_data, Ribbon};
use gizmo::renderer::components::MeshData;
use gizmo::rts::PlacementGrid;

use crate::data::GameData;
use crate::grid::CELL_SIZE;
use crate::sim::{Construction, SimBuilding};

/// The network as last drawn: per road kind, its cells and the entity drawing it (a resource).
#[derive(Default)]
pub(super) struct RoadViews {
    drawn: BTreeMap<String, (BTreeSet<(i32, i32)>, Entity)>,
}

/// How a road kind looks: its width across, metres, and its colour (palette swatch).
fn look(kind: &str) -> (f32, &'static str) {
    match kind {
        "stone_road" => (1.9, "grey_ashlar"),
        _ => (1.5, "dirt"),
    }
}

/// Brings the drawn network up to date with the finished road pieces.
pub(super) fn update(world: &mut World) {
    let pieces: BTreeMap<String, BTreeSet<(i32, i32)>> = {
        let (Some(data), Some(grid)) = (world.get_resource::<GameData>(), world.get_resource::<PlacementGrid>()) else { return };
        let buildings = world.query::<(gizmo::prelude::Entity, &SimBuilding, &Transform)>();
        let sites = world.query::<&Construction>();
        let mut out: BTreeMap<String, BTreeSet<(i32, i32)>> = BTreeMap::new();
        for (e, b, t) in buildings.iter() {
            if sites.get(e).is_none() && data.buildings.get(&b.kind).is_some_and(|d| d.ground_speed.is_some()) {
                out.entry(b.kind.clone()).or_default().insert(grid.cell_at(t.position));
            }
        }
        out
    };
    let mut views = world.remove_resource::<RoadViews>().unwrap_or_default();
    let kinds: BTreeSet<String> = pieces.keys().chain(views.drawn.keys()).cloned().collect();
    for kind in kinds {
        let cells = pieces.get(&kind).cloned().unwrap_or_default();
        if views.drawn.get(&kind).is_some_and(|(drawn, _)| *drawn == cells) {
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
    let (width, swatch) = look(kind);
    let colour = world
        .get_resource::<GameData>()
        .and_then(|d| d.palette.materials.iter().chain(d.palette.terrain.iter()).find(|s| s.name == swatch).map(|s| super::albedo(s.colour)))
        .unwrap_or(Vec4::splat(0.5));
    let centre = |c: (i32, i32)| world.get_resource::<PlacementGrid>().map_or(Vec2::ZERO, |g| {
        let p = g.centre_of(gizmo::rts::CellRect { x: c.0, z: c.1, width: 1, depth: 1 });
        Vec2::new(p.x, p.z)
    });
    let ribbon = Ribbon { lift: 0.03, skirt: 0.0, repeat: width, ..Ribbon::new(width) };
    let mut vertices = Vec::new();
    for &c in cells {
        let at = centre(c);
        let mut joined = false;
        // Each join once: to the neighbours to +x and +z.
        for n in [(c.0 + 1, c.1), (c.0, c.1 + 1)] {
            if cells.contains(&n) {
                vertices.extend(ribbon_data(&[at, centre(n)], &ribbon, &|_, _| 0.0));
                joined = true;
            }
        }
        let alone = !joined && ![(c.0 - 1, c.1), (c.0, c.1 - 1)].iter().any(|n| cells.contains(n));
        if alone {
            // A piece on its own: a square of road.
            let half = Vec2::new(CELL_SIZE * 0.5, 0.0);
            vertices.extend(ribbon_data(&[at - half, at + half], &Ribbon { width: CELL_SIZE * 0.8, ..ribbon }, &|_, _| 0.0));
        }
        // A square at every piece's middle fills the corner where two strips meet at a bend.
        let half = Vec2::new(width * 0.5, 0.0);
        vertices.extend(ribbon_data(&[at - half, at + half], &ribbon, &|_, _| 0.0));
    }
    world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices),
        MaterialDesc::new().with_pbr(colour, 0.95, 0.0),
        MeshRenderer::new(),
    ))
}
