//! The ground drawn: the simulation's height field ([`crate::sim::ground`]) as one smooth-shaded
//! mesh (2 m facets banded the grass), painted with the engine's layered ground
//! ([`GroundSurface`]) from the textures `tools/blender/ground.py` makes: grass, with wide patches of
//! dry grass, and drier on the hills' sides; rock where the ground is steepest; dirt under and around what is built; sand along the
//! water. Without the surface (a windowless run) it is the grass swatch, flat.
//!
//! Repainted and redrawn when its heights or its buildings change: a 160 m field at 2 m rebuilds in
//! about a millisecond.

use gizmo::prelude::*;
use gizmo::renderer::renderer::Vertex;
use gizmo::terrain::{
    ground_material, ground_vertices, Brush, GroundLayer, GroundNormals, GroundPaint,
    GroundSurface, HeightField, Variation,
};

use crate::sim::map::MapSpec;
use crate::sim::{SimBuilding, SimId};

/// The layers, in texture order: what `tools/blender/ground.py` writes.
const LAYERS: [&str; 5] = ["grass", "dry_grass", "dirt", "rock", "sand"];
const DRY: u32 = 1;
const DIRT: u32 = 2;
const ROCK: u32 = 3;
const SAND: u32 = 4;
/// One texture's width on the ground, metres.
const TILE: f32 = 6.0;
/// Rock shows from this slope (1 − the normal's y; 0.12 is about 28°) and is all there is from the
/// next: only on the steepest, so a grassy hill stays grass.
const ROCK_FROM: (f32, f32) = (0.12, 0.2);
/// Dry grass on a slope, from this one to the next (about 8° to 17°): the hills' sides, drier in
/// the sun, so a hill reads from above.
const DRY_SLOPE: (f32, f32) = (0.01, 0.045);
/// How far past a building's footprint its dirt reaches, metres.
const YARD: f32 = 1.5;
/// How near the water sand reaches, metres.
const SHORE: f32 = 2.5;

/// The ground's look as the renderer composed it (a resource, before the match starts).
pub struct GroundLook(pub gizmo::renderer::custom_material::SurfaceId);

/// How the ground's layers are read, for `Renderer::add_ground_surface`.
pub fn surface() -> GroundSurface {
    GroundSurface::new([
        // Grass, lusher and drier in wide patches read from the dry grass.
        GroundLayer::new(0.95).with_variation(Variation::from_layer(DRY)),
        GroundLayer::new(0.95),
        GroundLayer::new(0.95),
        GroundLayer::new(0.85).triplanar(),
        GroundLayer::new(0.9),
    ])
    .with_tile(TILE)
}

/// The ground's mesh, what it was drawn from, and the map for its shores (a resource).
pub struct GroundView {
    mesh: Entity,
    drawn: (Vec<f32>, Vec<SimId>),
    map: MapSpec,
}

/// Spawns the ground of `map`, its grass `colour` (linear) where there is no layered surface.
pub fn spawn(world: &mut World, map: &MapSpec, colour: Vec4) {
    let Some(field) = world.get_resource::<HeightField>().map(|f| f.clone()) else {
        return;
    };
    let look = world.get_resource::<GroundLook>().map(|l| l.0);
    let material = material(world, colour);
    let mesh = world.spawn_bundle((
        Transform::new(Vec3::ZERO),
        GlobalTransform::default(),
        MeshData::new(Vec::new()),
        material,
        MeshRenderer::new(),
    ));
    let mut view = GroundView {
        mesh,
        drawn: (Vec::new(), Vec::new()),
        map: map.clone(),
    };
    draw(world, &mut view, &field, look.is_some());
    world.insert_resource(view);
}

/// The ground's material: the layered surface, or the plain grass `colour` (linear) without one —
/// for the land past the map's edge ([`super::beyond`]) too, so the two meet without a seam.
pub(super) fn material(world: &World, colour: Vec4) -> MaterialDesc {
    match world.get_resource::<GroundLook>().map(|l| l.0) {
        Some(surface) => ground_material(
            surface,
            LAYERS.map(|l| {
                crate::data::root()
                    .join(format!("assets/textures/ground_{l}.png"))
                    .to_string_lossy()
                    .into_owned()
            }),
        ),
        None => MaterialDesc::new().with_pbr(colour, 0.95, 0.0),
    }
}

/// Repaints and redraws the ground if its heights or its buildings changed since it was drawn.
pub fn update(world: &mut World) {
    let Some(mut view) = world.remove_resource::<GroundView>() else {
        return;
    };
    let built = buildings(world);
    let field = world
        .get_resource::<HeightField>()
        .filter(|f| f.heights() != view.drawn.0.as_slice() || built != view.drawn.1)
        .map(|f| f.clone());
    if let Some(field) = field {
        let painted = world.get_resource::<GroundLook>().is_some();
        draw(world, &mut view, &field, painted);
        tracing::debug!(buildings = built.len(), "ground redrawn");
    }
    world.insert_resource(view);
}

fn draw(world: &mut World, view: &mut GroundView, field: &HeightField, painted: bool) {
    let built = buildings(world);
    let paint = painted.then(|| paint(world, field, &view.map));
    let vertices = vertices(field, paint.as_ref());
    if let Some(mut mesh) = world.query_mut::<&mut MeshData>().get_mut(view.mesh) {
        *mesh = MeshData::new(vertices);
    }
    view.drawn = (field.heights().to_vec(), built);
}

/// What stands on the ground, by id: what its dirt is painted from.
fn buildings(world: &World) -> Vec<SimId> {
    world
        .query::<&SimBuilding>()
        .iter()
        .filter(|b| b.blocks || b.gate)
        .map(|b| b.id)
        .collect()
}

/// The layers' weights over the field (the map's, or the land past its edge).
pub(super) fn paint(world: &World, field: &HeightField, map: &MapSpec) -> GroundPaint {
    let mut paint = GroundPaint::new(*field.grid(), LAYERS.len() as u32).expect("five layers fit");
    // Dry grass in wide patches: a few slow waves across the map, the same every match.
    paint.paint_with(DRY, |p| {
        let n = (p.x * 0.045 + 0.7).sin() * (p.y * 0.038 + 1.9).sin()
            + 0.5 * (p.x * 0.021 - p.y * 0.027 + 0.4).sin();
        let patch = smoothstep(0.35, 0.85, n) * 0.85;
        let slope = smoothstep(DRY_SLOPE.0, DRY_SLOPE.1, 1.0 - field.normal_at(p.x, p.y).y) * 0.7;
        patch.max(slope)
    });
    // Rock on the steep.
    paint.paint_with(ROCK, |p| {
        smoothstep(ROCK_FROM.0, ROCK_FROM.1, 1.0 - field.normal_at(p.x, p.y).y)
    });
    // Sand along the water.
    if map.sea.is_some() || map.river.is_some() {
        let wet = |p: Vec2| map.surface_at(p.x, p.y) != gizmo::ai::Surface::Land;
        paint.paint_with(SAND, |p| {
            let near = [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
                .iter()
                .any(|d| wet(p + *d * SHORE));
            if near {
                1.0
            } else {
                0.0
            }
        });
    }
    // Dirt under and around what is built.
    for (b, t) in world
        .query::<(&SimBuilding, &Transform)>()
        .iter()
        .filter(|(b, _)| b.blocks || b.gate)
    {
        let radius = b.footprint.max_element() * 0.5 + YARD;
        paint.brush(
            DIRT,
            &Brush::circle(Vec2::new(t.position.x, t.position.z), radius).hardness(0.6),
        );
    }
    paint
}

fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The ground's height at `(x, z)`, for laying a ribbon on it (a road, a border): a copy of the field
/// as it is now; flat without one.
pub fn heights(world: &World) -> impl Fn(f32, f32) -> f32 + use<> {
    let field = world.get_resource::<HeightField>().map(|f| f.clone());
    move |x, z| field.as_ref().map_or(0.0, |f| f.height_at(x, z))
}

/// The field's triangles: the paint's weights in their colours, or white for the plain material.
pub(super) fn vertices(field: &HeightField, paint: Option<&GroundPaint>) -> Vec<Vertex> {
    let mut vertices = ground_vertices(field, paint, GroundNormals::Smooth);
    if paint.is_none() {
        for v in &mut vertices {
            v.color = [1.0; 4];
        }
    }
    vertices
}
