//! The water as the player sees it. A coast map's sea (`sim::map::Sea`): a strip of sand along the
//! shore, the shallows, then the deep water out to the map's edge, each a flat sheet just above the
//! ground following the shore as it wanders in and out. A river map's river (`sim::map::River`):
//! sand along both banks, the shallow water between them, and sand across it where it is forded.
//! Drawn once, when the match starts: the water does not change. A plain look for now; how water
//! and coast should look is phase 4's design work.

use gizmo::prelude::*;
use gizmo::renderer::components::MeshData;
use gizmo::renderer::gpu_types::Vertex;

use crate::data::Palette;
use crate::sim::map::{MapSpec, Sea};

/// How wide the beach is, inland of the shore, metres.
const BEACH: f32 = 3.0;
/// How finely the shore is followed along the coast, metres.
const STEP: f32 = 1.0;
/// How wide the sand is along each bank of a river, metres.
const BANK: f32 = 1.0;
/// How far above the ground each sheet lies, so the nearer one always shows: sand, shallows, deep,
/// and a ford's sand over the river.
const LIFT: [f32; 4] = [0.01, 0.02, 0.025, 0.022];

/// Spawns the water's sheets on `map`: its sea's and its river's, as it has them.
pub fn spawn(world: &mut World, map: &MapSpec, palette: &Palette) {
    let half = map.half_extent();
    if let Some(sea) = map.sea {
        type Edge = fn(&Sea, f32) -> f32;
        let sheets: [(&str, f32, f32, Edge, Edge); 3] = [
            ("sand", LIFT[0], 0.95, |s, z| s.shore_at(z) - BEACH, Sea::shore_at),
            ("shallow_water", LIFT[1], 0.3, Sea::shore_at, Sea::deep_at),
            ("deep_water", LIFT[2], 0.15, Sea::deep_at, |_, _| f32::INFINITY),
        ];
        for (swatch, lift, roughness, from, to) in sheets {
            let vertices = sheet((-half, half), lift, |z| from(&sea, z).min(half), |z| to(&sea, z).min(half));
            paint(world, palette, swatch, roughness, vertices);
        }
    }
    if let Some(river) = map.river {
        // Each sheet reaches this far either side of the river's middle: sand to its banks' edge,
        // then the water, then a ford's sand across it.
        let (water, sand) = (river.width * 0.5, river.width * 0.5 + BANK);
        let mut sheets = vec![("sand", LIFT[0], 0.95, (-half, half), sand), ("shallow_water", LIFT[1], 0.3, (-half, half), water)];
        sheets.extend(river.fords.iter().map(|&ford| ("sand", LIFT[3], 0.95, ford, water)));
        for (swatch, lift, roughness, along, reach) in sheets {
            // Laid along x: the sheet's z made x, its x made z, and each triangle turned back up.
            let vertices = across(sheet(along, lift, |x| river.middle_at(x) - reach, |x| river.middle_at(x) + reach));
            paint(world, palette, swatch, roughness, vertices);
        }
    }
}

/// One sheet in the palette's `swatch`.
fn paint(world: &mut World, palette: &Palette, swatch: &str, roughness: f32, vertices: Vec<Vertex>) {
    let colour = match palette.terrain.iter().find(|s| s.name == swatch) {
        Some(s) => super::albedo(s.colour),
        None => {
            tracing::warn!(swatch, "terrain swatch missing from palette.ron; the water drawn grey");
            Vec4::new(0.2, 0.2, 0.2, 1.0)
        }
    };
    world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices),
        MaterialDesc::new().with_pbr(colour, roughness, 0.0),
        MeshRenderer::new(),
    ));
}

/// A flat sheet at height `lift` between x = `from(z)` and x = `to(z)`, along z from `along.0` to
/// `along.1`, facing up.
fn sheet(along: (f32, f32), lift: f32, from: impl Fn(f32) -> f32, to: impl Fn(f32) -> f32) -> Vec<Vertex> {
    let steps = ((along.1 - along.0) / STEP).ceil().max(1.0) as i32;
    let step = (along.1 - along.0) / steps as f32;
    let mut out = Vec::with_capacity(steps as usize * 6);
    let v = |x: f32, z: f32| Vertex { position: [x, lift, z], normal: [0.0, 1.0, 0.0], ..Default::default() };
    for i in 0..steps {
        let (z0, z1) = (along.0 + i as f32 * step, along.0 + (i + 1) as f32 * step);
        let (a0, a1, b0, b1) = (from(z0), from(z1), to(z0), to(z1));
        // Two triangles, wound to face up.
        out.extend([v(a0, z0), v(a1, z1), v(b0, z0), v(b0, z0), v(a1, z1), v(b1, z1)]);
    }
    out
}

/// A sheet laid along x instead of z: x and z swapped, and each triangle wound back to face up (the
/// swap is a mirror).
fn across(mut vertices: Vec<Vertex>) -> Vec<Vertex> {
    for v in &mut vertices {
        v.position.swap(0, 2);
    }
    for t in vertices.chunks_mut(3) {
        t.swap(1, 2);
    }
    vertices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_covers_its_strip_and_faces_up() {
        let vertices = sheet((-80.0, 80.0), 0.02, |_| 30.0, |_| 40.0);
        assert_eq!(vertices.len(), 160 * 6);
        for t in vertices.chunks(3) {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position].map(Vec3::from);
            assert!((b - a).cross(c - a).y > 0.0, "wound to face up");
            assert!(t.iter().all(|v| (30.0..=40.0).contains(&v.position[0])));
        }
    }

    #[test]
    fn a_sheet_laid_along_x_still_faces_up() {
        let vertices = across(sheet((-50.0, -44.0), 0.02, |_| -4.0, |_| 4.0));
        assert_eq!(vertices.len(), 6 * 6);
        for t in vertices.chunks(3) {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position].map(Vec3::from);
            assert!((b - a).cross(c - a).y > 0.0, "wound to face up");
            assert!(t.iter().all(|v| (-50.0..=-44.0).contains(&v.position[0]) && (-4.0..=4.0).contains(&v.position[2])));
        }
    }
}
