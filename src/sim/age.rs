//! Each player's age (design document, section 3). Every player starts in the first; advancing is
//! researched at the town center.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::PlayerId;
use crate::data::Age;

/// Each player's age (a resource); a player not in it is in the first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ages(pub BTreeMap<PlayerId, Age>);

/// `player`'s age.
pub fn of(world: &World, player: PlayerId) -> Age {
    world.get_resource::<Ages>().and_then(|a| a.0.get(&player).copied()).unwrap_or(Age::Tribal)
}
