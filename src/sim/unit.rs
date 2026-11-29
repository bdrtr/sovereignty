use std::collections::BTreeMap;

use gizmo::ai::NavAgent;
use gizmo::physics::Velocity;
use gizmo::prelude::*;

use super::PlayerId;
use crate::data::UnitDef;

/// The simulation's own unit number, given in spawn order. Not an `Entity`: entity numbers differ
/// between processes (server and client, recording and replay), this one does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnitId(pub u32);

/// A unit in the simulation. Its entity's `Transform` is the truth; nothing on it is drawn.
#[derive(Clone, Debug)]
pub struct SimUnit {
    pub id: UnitId,
    pub owner: PlayerId,
    /// Id in `data/units.ron`.
    pub kind: String,
}
gizmo::core::impl_component!(SimUnit);

/// Where the unit stood one step ago. Written by every step, for whoever blends between steps.
#[derive(Clone, Copy, Debug)]
pub struct PrevPosition(pub Vec3);
gizmo::core::impl_component!(PrevPosition);

/// `UnitId` → entity, ordered so that walking it is the same on every machine (a resource).
#[derive(Default)]
pub struct UnitIndex {
    by_id: BTreeMap<UnitId, Entity>,
    next: u32,
}

impl UnitIndex {
    pub fn entity(&self, id: UnitId) -> Option<Entity> {
        self.by_id.get(&id).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (UnitId, Entity)> + '_ {
        self.by_id.iter().map(|(&id, &e)| (id, e))
    }

    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }
}

/// Arrival radius of a walk order, metres.
const ARRIVAL_RADIUS: f32 = 0.6;
/// How hard an agent turns toward its route; high, so units do not drift past corners.
const STEERING: f32 = 12.0;
/// Neighbours closer than this push each other apart, metres; under the 2 m spacing units start at.
const SEPARATION_RADIUS: f32 = 1.0;
const SEPARATION_WEIGHT: f32 = 1.5;

/// Puts a unit on the ground at `at` (y is ignored). The world must have been through [`super::setup`].
pub(super) fn spawn(world: &mut World, def: &UnitDef, owner: PlayerId, at: Vec3) -> UnitId {
    let at = Vec3::new(at.x, 0.0, at.z);
    let id = world.get_resource::<UnitIndex>().expect("sim::setup inserts the UnitIndex").next;
    let entity = world.spawn_bundle((
        Transform::new(at),
        GlobalTransform::default(),
        Velocity::default(),
        NavAgent::new(def.speed, STEERING, ARRIVAL_RADIUS).with_separation(SEPARATION_RADIUS, SEPARATION_WEIGHT),
        SimUnit { id: UnitId(id), owner, kind: def.id.clone() },
        PrevPosition(at),
    ));
    let mut index = world.get_resource_mut::<UnitIndex>().expect("checked above");
    index.by_id.insert(UnitId(id), entity);
    index.next += 1;
    UnitId(id)
}
