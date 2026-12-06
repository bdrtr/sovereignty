//! The ground drawn: the simulation's height field ([`crate::sim::ground`]) as one mesh, smooth-shaded
//! (2 m facets banded the grass), in the map's grass. Redrawn when its heights change (a building levels
//! its site): a 160 m field at 2 m rebuilds in about a millisecond.

use gizmo::prelude::*;
use gizmo::terrain::{ground_vertices, GroundNormals, HeightField};

/// The ground's mesh and the heights it was drawn from (a resource).
pub struct GroundView {
    mesh: Entity,
    drawn: Vec<f32>,
}

/// Spawns the ground in `colour` (linear); nothing without a field.
pub fn spawn(world: &mut World, colour: Vec4) {
    let Some(field) = world.get_resource::<HeightField>().map(|f| f.clone()) else { return };
    let mesh = world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(vertices(&field)),
        MaterialDesc::new().with_pbr(colour, 0.95, 0.0),
        MeshRenderer::new(),
    ));
    world.insert_resource(GroundView { mesh, drawn: field.heights().to_vec() });
}

/// Redraws the ground if its heights changed since it was drawn.
pub fn update(world: &mut World) {
    let Some(mut view) = world.remove_resource::<GroundView>() else { return };
    let changed = world.get_resource::<HeightField>().filter(|f| f.heights() != view.drawn.as_slice()).map(|f| f.clone());
    if let Some(field) = changed {
        if let Some(mut mesh) = world.query_mut::<&mut MeshData>().get_mut(view.mesh) {
            *mesh = MeshData::new(vertices(&field));
        }
        view.drawn = field.heights().to_vec();
        tracing::debug!("ground redrawn");
    }
    world.insert_resource(view);
}

/// The ground's height at `(x, z)`, for laying a ribbon on it (a road, a border): a copy of the field
/// as it is now; flat without one.
pub fn heights(world: &World) -> impl Fn(f32, f32) -> f32 + use<> {
    let field = world.get_resource::<HeightField>().map(|f| f.clone());
    move |x, z| field.as_ref().map_or(0.0, |f| f.height_at(x, z))
}

/// The field's triangles, white (the material gives the colour).
fn vertices(field: &HeightField) -> Vec<gizmo::renderer::renderer::Vertex> {
    let mut vertices = ground_vertices(field, None, GroundNormals::Smooth);
    for v in &mut vertices {
        v.color = [1.0; 4];
    }
    vertices
}
