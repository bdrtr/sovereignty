//! Resource nodes: trees, bushes, deer. Each holds an amount and gives it to gatherers at its
//! rate; an empty node is gone, and stops blocking paths.

use gizmo::prelude::*;
use gizmo::rts::{CellRect, PlacementGrid};

use super::building::take_ground;
use super::economy::{per_step, MICRO};
use super::ids::{SimId, SimIndex};
use super::PlayerId;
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
    /// The farm it grows on, and that farm's owner — the only player who works it. `None` for a
    /// node of the map, anyone's.
    pub farm: Option<(SimId, PlayerId)>,
    /// It lies on the water (fish): only ships work it, and only it.
    pub afloat: bool,
}

impl SimResource {
    /// Whether `player` may work it.
    pub fn open_to(&self, player: PlayerId) -> bool {
        self.farm.is_none_or(|(_, owner)| owner == player)
    }
}
gizmo::core::impl_component!(SimResource);

// Every node takes its cell from building — a barracks laid over a bush would leave the bush
// inside it, out of every gatherer's reach — and one that `blocks` takes it from walking too
// (`building::take_ground`). A farm's field takes nothing: the farm holds the ground; nor does an
// animal on its feet, which walks out from under (`super::animal`).

/// The grid cell a node at `at` stands on.
fn cell(world: &World, at: Vec3) -> Option<CellRect> {
    let (x, z) = world.get_resource::<PlacementGrid>()?.cell_at(at);
    Some(CellRect {
        x,
        z,
        width: 1,
        depth: 1,
    })
}

/// Puts a node of `def` on the ground at `at`; a blocking one takes its cell, for building and for
/// pathfinding.
pub(super) fn spawn(world: &mut World, def: &ResourceDef, at: Vec3) -> SimId {
    let at = Vec3::new(at.x, 0.0, at.z);
    let id = world
        .get_resource::<SimIndex>()
        .expect("sim::setup inserts the SimIndex")
        .peek();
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
            farm: None,
            afloat: def.water.is_some(),
        },
    ));
    // An animal on its feet holds no ground (`super::animal`): it takes its cell when it falls.
    if let Some(animal) = &def.animal {
        super::animal::spawn(world, entity, animal, at);
    } else if let Some(cell) = cell(world, at) {
        take_ground(world, cell, def.blocks, true);
    }
    world
        .get_resource_mut::<SimIndex>()
        .expect("checked above")
        .insert(entity)
}

/// Grows a field of `def` on `farm` (owned by `owner`), at its centre `at`. It takes no ground:
/// the farm holds it.
pub(super) fn spawn_field(
    world: &mut World,
    def: &ResourceDef,
    farm: SimId,
    owner: PlayerId,
    at: Vec3,
) -> SimId {
    let id = world
        .get_resource::<SimIndex>()
        .expect("sim::setup inserts the SimIndex")
        .peek();
    let entity = world.spawn_bundle((
        Transform::new(Vec3::new(at.x, 0.0, at.z)),
        GlobalTransform::default(),
        SimResource {
            id,
            kind: def.id.clone(),
            resource: def.resource,
            remaining: u64::from(def.amount) * MICRO,
            rate: per_step(def.rate),
            radius: def.radius,
            blocks: false,
            farm: Some((farm, owner)),
            afloat: false,
        },
    ));
    world
        .get_resource_mut::<SimIndex>()
        .expect("checked above")
        .insert(entity)
}

/// Takes `entity`, a node, off the map: its id retired, its cell (if it holds one) freed.
pub(super) fn remove(world: &mut World, entity: Entity) {
    let Some((id, blocks, farm)) = world
        .query::<&SimResource>()
        .get(entity)
        .map(|n| (n.id, n.blocks, n.farm))
    else {
        return;
    };
    if farm.is_none() && super::animal::holds_ground(world, entity) {
        let at = world.query::<&Transform>().get(entity).map(|t| t.position);
        if let Some(cell) = at.and_then(|at| cell(world, at)) {
            take_ground(world, cell, blocks, false);
        }
    }
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup")
        .remove(id);
    if let Some(e) = world.live(entity) {
        world.despawn(e);
    }
}

/// Takes up to `want` micro-units from the node. Returns what was taken; an emptied node is
/// removed — and a farm's, the farm reseeded or gone (`farm::run_out`).
pub(super) fn take(world: &mut World, entity: Entity, want: u64) -> u64 {
    let (taken, emptied) = {
        let mut nodes = world.query_mut::<&mut SimResource>();
        let Some(mut node) = nodes.get_mut(entity) else {
            return 0;
        };
        let taken = want.min(node.remaining);
        node.remaining -= taken;
        (taken, (node.remaining == 0).then(|| (node.id, node.farm)))
    };
    if let Some((id, farm)) = emptied {
        remove(world, entity);
        tracing::debug!(node = id.0, "resource node emptied");
        if let Some((farm, owner)) = farm {
            super::farm::run_out(world, farm, owner);
        }
    }
    taken
}
