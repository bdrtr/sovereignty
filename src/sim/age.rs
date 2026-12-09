//! Each player's age (design document, section 3). Every player starts in the first; advancing is
//! researched at the town center — paid when queued, done in its time, the town center training
//! nothing meanwhile — once the player meets what `data/ages.ron` requires. Every player is told.

use std::collections::{BTreeMap, BTreeSet};

use gizmo::prelude::*;

use super::building::{SimBuilding, TOWN_CENTER};
use super::construction::Construction;
use super::ids::SimIndex;
use super::production::{Job, ProductionQueue};
use super::PlayerId;
use crate::data::{Age, AgeDef, AgeRequirement, GameData};

/// Each player's age (a resource); a player not in it is in the first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ages(pub BTreeMap<PlayerId, Age>);

/// `player`'s age.
pub fn of(world: &World, player: PlayerId) -> Age {
    world
        .get_resource::<Ages>()
        .and_then(|a| a.0.get(&player).copied())
        .unwrap_or(Age::Tribal)
}

/// Why advancing was not queued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not the player's finished town center.
    NotHere,
    /// The player is in the last age there is, or is already advancing.
    NothingNext,
    /// A requirement is not met: the first one that is not.
    Requires(Unmet),
}

/// The first requirement for advancing that a player does not meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmet {
    /// Finished buildings of `count` different kinds of `age` (the town center aside).
    KindsOf { age: Age, count: u32 },
    /// The buildings or the technology advancing into `age` names (`AgeRequirement::Buildings`,
    /// `Tech`).
    Named { age: Age },
}

/// The age after `age`, if there is one in the data.
pub fn next(data: &GameData, age: Age) -> Option<&AgeDef> {
    data.ages.values().find(|a| a.age > age)
}

/// What `player` has not yet done of what advancing into `def` requires, the first of it.
pub fn unmet(world: &World, player: PlayerId, def: &AgeDef) -> Option<Unmet> {
    let data = world.get_resource::<GameData>()?;
    let kinds = finished_kinds(world, player);
    def.requires.iter().find_map(|r| match r {
        AgeRequirement::KindsOf { age, count } => {
            let have = kinds
                .iter()
                .filter(|k| {
                    *k != TOWN_CENTER && data.buildings.get(*k).is_some_and(|b| b.age == *age)
                })
                .count();
            (have < *count as usize).then_some(Unmet::KindsOf {
                age: *age,
                count: *count,
            })
        }
        AgeRequirement::Buildings(need) => need
            .iter()
            .any(|k| !kinds.contains(k))
            .then_some(Unmet::Named { age: def.age }),
        AgeRequirement::Tech(t) => (!world
            .get_resource::<super::tech::Researched>()
            .is_some_and(|r| r.has(player, t)))
        .then_some(Unmet::Named { age: def.age }),
    })
}

/// The kinds of `player`'s finished buildings.
fn finished_kinds(world: &World, player: PlayerId) -> BTreeSet<String> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return BTreeSet::new();
    };
    let buildings = world.query::<&SimBuilding>();
    let sites = world.query::<&Construction>();
    let kinds = index
        .iter()
        .filter(|(_, e)| sites.get(*e).is_none())
        .filter_map(|(_, e)| buildings.get(e))
        .filter(|b| b.owner == player)
        .map(|b| b.kind.clone())
        .collect();
    kinds
}

/// Whether `player` is advancing now: an advance waits in one of their queues.
pub fn advancing(world: &World, player: PlayerId) -> bool {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return false;
    };
    let queues = world.query::<(&SimBuilding, &ProductionQueue)>();
    let found = index
        .iter()
        .filter_map(|(_, e)| queues.get(e))
        .any(|(b, q)| b.owner == player && q.items.iter().any(|j| matches!(j, Job::Advance(_))));
    found
}

/// The age `player` may start advancing into at a building of kind `building`, or why not.
pub(super) fn may_advance(
    world: &World,
    player: PlayerId,
    building: &str,
) -> Result<AgeDef, Refused> {
    if building != TOWN_CENTER {
        return Err(Refused::NotHere);
    }
    let def = world
        .get_resource::<GameData>()
        .and_then(|d| next(&d, of(world, player)).cloned())
        .ok_or(Refused::NothingNext)?;
    if advancing(world, player) {
        return Err(Refused::NothingNext);
    }
    match unmet(world, player, &def) {
        Some(u) => Err(Refused::Requires(u)),
        None => Ok(def),
    }
}

/// Whether a building of kind `building` is where `player` advances, and there is an age to go to
/// that the player is not already advancing into (the command grid offers the button; whether
/// the requirements are met it says when pressed).
pub fn may_advance_here(world: &World, player: PlayerId, building: &str) -> bool {
    !matches!(
        may_advance(world, player, building),
        Err(Refused::NotHere | Refused::NothingNext)
    )
}

/// `player` starts the match in `age` (the match's settings): in it, with what reaching each age
/// up to it gives their nation, and no one told.
pub(super) fn start_in(world: &mut World, player: PlayerId, age: Age) {
    let passed: Vec<Age> = world
        .get_resource::<GameData>()
        .map(|d| {
            d.ages
                .values()
                .map(|a| a.age)
                .filter(|a| *a <= age)
                .collect()
        })
        .unwrap_or_default();
    for reached in passed {
        super::nation::reach(world, player, reached);
    }
    if age != Age::Tribal {
        world
            .get_resource_mut::<Ages>()
            .expect("sim::setup inserts Ages")
            .0
            .insert(player, age);
    }
}

/// `player` is in `age` now: every player is told.
pub(super) fn reach(world: &mut World, player: PlayerId, age: Age) {
    world
        .get_resource_mut::<Ages>()
        .expect("sim::setup inserts Ages")
        .0
        .insert(player, age);
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::info!(step, player = player.0, ?age, "advanced to a new age");
    super::stats::reached(world, player, age);
    super::nation::reach(world, player, age);
    let players: Vec<PlayerId> = world
        .get_resource::<super::Stocks>()
        .map(|s| s.0.keys().copied().collect())
        .unwrap_or_default();
    for to in players {
        super::notice::tell(
            world,
            to,
            super::notice::NoticeKind::Advanced { who: player, age },
        );
    }
}
