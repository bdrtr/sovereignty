//! The match's record (roadmap, phase 7: "maç sonu istatistik ekranı"): for each player, the units
//! they trained, killed and lost, the buildings they finished, razed and lost, what their workers
//! gathered (and their factories made), the gold their trade and taxes brought, what their carriers
//! brought home to the main stock, and the step they reached each age. Counted by the simulation as it happens, so a replay counts the same; read by
//! the match's end (`crate::hud`) and decides nothing, so it is not in the state's hash.
//!
//! A kill is the killer's owner's: the unit or building that struck the dead one last
//! ([`super::combat`]); a death no one else caused (a building its owner pulled down) is only a
//! loss.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::economy::Stock;
use super::PlayerId;
use crate::data::{Age, Resource};

/// One player's record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub trained: u32,
    /// Units of others this player's struck dead.
    pub killed: u32,
    pub lost: u32,
    /// Buildings finished (not those a match starts with).
    pub built: u32,
    /// Buildings of others this player's brought down.
    pub razed: u32,
    /// Buildings of theirs that fell.
    pub fallen: u32,
    /// Gathered and made, micro-units: what workers brought in and factories turned out.
    pub gathered: Stock,
    /// Gold from trade and taxes, micro-units.
    pub earned: u64,
    /// Carried into the main stock by carriers, every resource together, micro-units.
    pub hauled: u64,
    /// Each age reached in the match, and the step it was reached at.
    pub ages: Vec<(Age, u64)>,
}

/// Every player's record (a resource, put in by `super::setup`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Records(pub BTreeMap<PlayerId, Record>);

/// Counts on `player`'s record.
pub(super) fn count(world: &mut World, player: PlayerId, f: impl FnOnce(&mut Record)) {
    if let Some(mut records) = world.get_resource_mut::<Records>() {
        f(records.0.entry(player).or_default());
    }
}

/// `player`'s workers brought in `micro` of `resource`.
pub(super) fn gathered(world: &mut World, player: PlayerId, resource: Resource, micro: u64) {
    count(world, player, |r| r.gathered.add(resource, micro));
}

/// `player` reached `age` now.
pub(super) fn reached(world: &mut World, player: PlayerId, age: Age) {
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    count(world, player, |r| r.ages.push((age, step)));
}

/// The owner of `who` (a unit or a building) if it is still in the world.
pub(super) fn owner_of(world: &World, who: super::SimId) -> Option<PlayerId> {
    let e = world.get_resource::<super::SimIndex>()?.entity(who)?;
    world
        .query::<&super::SimUnit>()
        .get(e)
        .map(|u| u.owner)
        .or_else(|| world.query::<&super::SimBuilding>().get(e).map(|b| b.owner))
}
