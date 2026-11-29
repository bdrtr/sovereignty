//! Resource nodes: trees, bushes, deer. Each holds an amount and gives it to gatherers at its
//! rate; an empty node is gone, and stops blocking paths.

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::building::occupy;
use super::economy::{per_step, MICRO};
use super::ids::{SimId, SimIndex};
use crate::data::{Resource, ResourceDef};

/// A resource node in the simulation.
#[derive(Clone, Debug)]
pub struct SimResource {
    pub id: SimId,
    /// Id in `data/resources.ron`.
    pub kind: String,
    pub resource: Resource,
    /// What is left, micro-units.
    pub remaining: u64,
    /// What one gatherer takes per step, micro-units.
    pub rate: u64,
    /// Radius a gatherer works from, metres.
    pub radius: f32,
    /// Whether it blocks paths (its cell is an obstacle while it stands).
    pub blocks: bool,
}
gizmo::core::impl_component!(SimResource);

/// The grid cell a node at `at` stands on.
fn cell(world: &World, at: Vec3) -> Option<CellRect> {
    let (x, z) = world.get_resource::<PlacementGrid>()?.cell_at(at);
    Some(CellRect { x, z, width: 1, depth: 1 })
}

/// Puts a node of `def` on the ground at `at`; a blocking one takes its cell, for building and for
/// pathfinding.
pub(super) fn spawn(world: &mut World, def: &ResourceDef, at: Vec3) -> SimId {
    let at = Vec3::new(at.x, 0.0, at.z);
    let id = world.get_resource::<SimIndex>().expect("sim::setup inserts the SimIndex").peek();
    let entity = world.spawn_bundle((
        Transform::new(at),
        GlobalTransform::default(),
        SimResource {
            id,
            kind: def.id.clone(),
            resource: def.resource,
            remaining: u64::from(def.amount) * MICRO,
            rate: per_step(def.rate),
            radius: def.radius,
            blocks: def.blocks,
        },
    ));
    if let (true, Some(cell)) = (def.blocks, cell(world, at)) {
        occupy(world, cell, true);
    }
    world.get_resource_mut::<SimIndex>().expect("checked above").insert(entity)
}

/// Takes up to `want` micro-units from the node. Returns what was taken; an emptied node is
/// despawned and its cell freed.
pub(super) fn take(world: &mut World, entity: Entity, want: u64) -> u64 {
    let (taken, emptied) = {
        let mut nodes = world.query_mut::<&mut SimResource>();
        let Some(mut node) = nodes.get_mut(entity) else { return 0 };
        let taken = want.min(node.remaining);
        node.remaining -= taken;
        (taken, (node.remaining == 0).then(|| (node.id, node.blocks)))
    };
    if let Some((id, blocks)) = emptied {
        let at = world.query::<&Transform>().get(entity).map(|t| t.position);
        if let (true, Some(cell)) = (blocks, at.and_then(|at| cell(world, at))) {
            occupy(world, cell, false);
        }
        world.get_resource_mut::<SimIndex>().expect("sim::setup").remove(id);
        if let Some(e) = world.live(entity) {
            world.despawn(e);
        }
        tracing::debug!(node = id.0, "resource node emptied");
    }
    taken
}
