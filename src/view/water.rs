//! The sea as the player sees it (a coast map's, `sim::map::Sea`): a strip of sand along the shore,
//! the shallows, then the deep water out to the map's edge, each a flat sheet just above the ground
//! following the shore as it wanders in and out. Drawn once, when the match starts: the sea does not
//! change. A plain look for now; how water and coast should look is phase 4's design work.

use gizmo::prelude::*;
use gizmo::renderer::components::MeshData;
use gizmo::renderer::gpu_types::Vertex;

use crate::data::Palette;
use crate::sim::map::{MapSpec, Sea};

/// How wide the beach is, inland of the shore, metres.
const BEACH: f32 = 3.0;
/// How finely the shore is followed along the coast, metres.
const STEP: f32 = 1.0;
/// How far above the ground each sheet lies, so the nearer one always shows: sand, shallows, deep.
const LIFT: [f32; 3] = [0.01, 0.02, 0.025];

/// Spawns the sea's sheets on `map`, if it has a sea.
pub fn spawn(world: &mut World, map: &MapSpec, palette: &Palette) {
    let Some(sea) = map.sea else { return };
    let half = map.half_extent();
    type Edge = fn(&Sea, f32) -> f32;
    let sheets: [(&str, f32, f32, Edge, Edge); 3] = [
        ("sand", LIFT[0], 0.95, |s, z| s.shore_at(z) - BEACH, Sea::shore_at),
        ("shallow_water", LIFT[1], 0.3, Sea::shore_at, Sea::deep_at),
        ("deep_water", LIFT[2], 0.15, Sea::deep_at, |_, _| f32::INFINITY),
    ];
    for (swatch, lift, roughness, from, to) in sheets {
        let colour = match palette.terrain.iter().find(|s| s.name == swatch) {
            Some(s) => super::albedo(s.colour),
            None => {
                tracing::warn!(swatch, "terrain swatch missing from palette.ron; the sea drawn grey");
                Vec4::new(0.2, 0.2, 0.2, 1.0)
            }
        };
        let vertices = sheet(half, lift, |z| from(&sea, z).min(half), |z| to(&sea, z).min(half));
        world.spawn_bundle((
            Transform::new(Vec3::ZERO),
            GlobalTransform::default(),
            MeshData::new(vertices),
            MaterialDesc::new().with_pbr(colour, roughness, 0.0),
            MeshRenderer::new(),
        ));
    }
}

/// A flat sheet at height `lift` between x = `from(z)` and x = `to(z)`, along the whole map's z,
/// facing up.
fn sheet(half: f32, lift: f32, from: impl Fn(f32) -> f32, to: impl Fn(f32) -> f32) -> Vec<Vertex> {
    let steps = (2.0 * half / STEP).round() as i32;
    let mut out = Vec::with_capacity(steps as usize * 6);
    let v = |x: f32, z: f32| Vertex { position: [x, lift, z], normal: [0.0, 1.0, 0.0], ..Default::default() };
    for i in 0..steps {
        let (z0, z1) = (-half + i as f32 * STEP, -half + (i + 1) as f32 * STEP);
        let (a0, a1, b0, b1) = (from(z0), from(z1), to(z0), to(z1));
        // Two triangles, wound to face up.
        out.extend([v(a0, z0), v(a1, z1), v(b0, z0), v(b0, z0), v(a1, z1), v(b1, z1)]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_covers_its_strip_and_faces_up() {
        let vertices = sheet(80.0, 0.02, |_| 30.0, |_| 40.0);
        assert_eq!(vertices.len(), 160 * 6);
        for t in vertices.chunks(3) {
            let [a, b, c] = [t[0].position, t[1].position, t[2].position].map(Vec3::from);
            assert!((b - a).cross(c - a).y > 0.0, "wound to face up");
            assert!(t.iter().all(|v| (30.0..=40.0).contains(&v.position[0])));
        }
    }
}
