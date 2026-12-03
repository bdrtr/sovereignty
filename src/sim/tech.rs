//! Technologies (design document, section 7): what each player has researched, and what that
//! changes.
//!
//! A technology is researched at its building, in the queue the building trains units in, so a
//! building researching trains nothing (section 7). When it is done its effects hold for the
//! player ([`super::modifiers`]).

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;

use super::building::SimBuilding;
use super::ids::SimIndex;
use super::production::{Job, ProductionQueue};
use super::PlayerId;
use crate::data::{GameData, TechDef};

/// What each player has researched (a resource).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Researched(pub BTreeMap<PlayerId, BTreeSet<String>>);

impl Researched {
    /// Whether `player` has researched `tech`.
    pub fn has(&self, player: PlayerId, tech: &str) -> bool {
        self.0.get(&player).is_some_and(|s| s.contains(tech))
    }
}

/// Why a technology was not queued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not a technology this building researches.
    NotHere,
    /// Already researched, or already in one of the player's queues.
    AlreadyDone,
    /// The player's age is too early for it.
    TooEarly,
    /// A technology it requires is not researched yet.
    Requires,
}

/// Whether `player` may queue `tech` at a building of kind `building` now.
pub(super) fn may_research(world: &World, player: PlayerId, building: &str, tech: &TechDef) -> Result<(), Refused> {
    // Or at the player's own building standing in for it (the Ottomans' külliye for the temple).
    if tech.building != building && super::nation::stands_in(world, player, &tech.building) != Some(building.to_string()) {
        return Err(Refused::NotHere);
    }
    let researched = world.get_resource::<Researched>();
    if researched.as_ref().is_some_and(|r| r.has(player, &tech.id)) || queued(world, player, &tech.id) {
        return Err(Refused::AlreadyDone);
    }
    match super::nation::opens(world, player, &tech.id) {
        None => return Err(Refused::NotHere),
        Some(age) if super::age::of(world, player) < age => return Err(Refused::TooEarly),
        Some(_) => {}
    }
    if !tech.requires.iter().all(|r| researched.as_ref().is_some_and(|d| d.has(player, r))) {
        return Err(Refused::Requires);
    }
    Ok(())
}

/// Whether `player` can research `tech` at a building of kind `building` now (for the command
/// grid: what to offer).
pub fn available(world: &World, player: PlayerId, building: &str, tech: &TechDef) -> bool {
    may_research(world, player, building, tech).is_ok()
}

/// Whether `tech` waits or is being researched in one of `player`'s queues.
fn queued(world: &World, player: PlayerId, tech: &str) -> bool {
    let Some(index) = world.get_resource::<SimIndex>() else { return false };
    let buildings = world.query::<(&SimBuilding, &ProductionQueue)>();
    let found = index
        .iter()
        .filter_map(|(_, e)| buildings.get(e))
        .any(|(b, q)| b.owner == player && q.items.iter().any(|j| matches!(j, Job::Tech(t) if t == tech)));
    found
}

/// `tech` is done for `player`: its effects take hold.
pub(super) fn complete(world: &mut World, player: PlayerId, tech: &str) {
    let Some(def) = world.get_resource::<GameData>().and_then(|d| d.techs.get(tech).cloned()) else { return };
    world.get_resource_mut::<Researched>().expect("sim::setup inserts Researched").0.entry(player).or_default().insert(tech.to_string());
    let step = world.get_resource::<super::SimClock>().map_or(0, |c| c.step);
    tracing::debug!(step, player = player.0, tech, "technology researched");
    for effect in &def.effects {
        super::modifiers::apply(world, player, effect);
    }
}
