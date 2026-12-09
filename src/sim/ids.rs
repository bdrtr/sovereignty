use std::collections::BTreeMap;

use gizmo::prelude::*;

/// The simulation's own number for anything in it — a unit, a building, a resource node — given in
/// spawn order. Not an `Entity`: entity numbers differ between processes (server and client,
/// recording and replay); this one does not. Commands name their targets by it.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct SimId(pub u32);

/// `SimId` → entity, ordered so that walking it is the same on every machine (a resource).
#[derive(Default)]
pub struct SimIndex {
    by_id: BTreeMap<SimId, Entity>,
    next: u32,
}

impl SimIndex {
    /// The entity behind `id`, if it still exists.
    pub fn entity(&self, id: SimId) -> Option<Entity> {
        self.by_id.get(&id).copied()
    }

    /// Every object, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (SimId, Entity)> + '_ {
        self.by_id.iter().map(|(&id, &e)| (id, e))
    }

    /// How many objects there are.
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// The next id, without using it.
    pub(super) fn peek(&self) -> SimId {
        SimId(self.next)
    }

    /// Records `entity` under the next id and returns it.
    pub(super) fn insert(&mut self, entity: Entity) -> SimId {
        let id = SimId(self.next);
        self.next += 1;
        self.by_id.insert(id, entity);
        id
    }

    /// Records `entity` under `id` again: one that left the map and came back (a unit out of
    /// shelter) keeps its id.
    pub(super) fn restore(&mut self, id: SimId, entity: Entity) {
        debug_assert!(id.0 < self.next, "only an id given before");
        self.by_id.insert(id, entity);
    }

    /// Forgets `id` (its entity was despawned).
    pub(super) fn remove(&mut self, id: SimId) {
        self.by_id.remove(&id);
    }
}
