//! What the simulation tells a player when it does not do what they asked (a resource the screen
//! reads): an order it refused, and why — the stock does not cover the cost, the queue is full, the
//! building is still going up, the ground is taken — a unit trained but waiting for a house, that
//! a player has advanced into a new age, and that a region has changed hands.
//!
//! An output, like the log: no step reads it back, and it is not in `state_hash`. A server would
//! send each player their own.

use std::collections::VecDeque;

use gizmo::prelude::*;

use super::economy::Shortfall;
use super::{PlayerId, SimClock};
use crate::data::Age;

/// How many notices are kept: the screen shows the latest few seconds' only.
const KEPT: usize = 32;

/// Why an order did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    /// The stock is short by this much.
    CannotAfford(Shortfall),
    /// The building's queue holds as many units as it can.
    QueueFull,
    /// The building is still going up.
    NotBuilt,
    /// Something is in the way where the building was to go.
    PlaceTaken,
    /// The player has `limit` of that unit already, the most they may (a super unit).
    AtLimit { limit: u32 },
    /// A unit is trained but the population cap has no room: it waits at the door.
    NeedsHouse,
    /// A unit that runs on rails is trained but its building has no rails beside it: it waits.
    NeedsRail,
    /// Advancing needs finished buildings of `count` different kinds of `age` first.
    NeedsKindsOf { age: Age, count: u32 },
    /// Advancing into `age` needs the buildings or the technology its data names.
    NeedsNamed { age: Age },
    /// Not a refusal: a player (`who`, perhaps the one told) has advanced into `age`.
    Advanced { who: PlayerId, age: Age },
    /// Not a refusal: `who` has taken a region (told to everyone).
    RegionTaken { who: PlayerId },
    /// Not a refusal: a region the player told held is no one's now.
    RegionLost,
    /// Not a refusal: `who` has finished a wonder, which wins if it stands (told to everyone).
    WonderStanding { who: PlayerId },
    /// Not a refusal: `who` has three quarters of the sovereignty that wins (told to everyone).
    NearSovereignty { who: PlayerId },
    /// Not a refusal: `who` has given up the match (told to everyone).
    Surrendered { who: PlayerId },
}

/// One notice: to whom, when (the step), what.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notice {
    pub player: PlayerId,
    pub step: u64,
    pub kind: NoticeKind,
}

/// The latest notices, oldest first (a resource).
#[derive(Default)]
pub struct Notices(VecDeque<Notice>);

impl Notices {
    /// `player`'s latest notice, if any.
    pub fn latest(&self, player: PlayerId) -> Option<Notice> {
        self.0.iter().rev().find(|n| n.player == player).copied()
    }
}

/// Tells `player` `kind`, at this step.
pub(super) fn tell(world: &mut World, player: PlayerId, kind: NoticeKind) {
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let Some(mut notices) = world.get_resource_mut::<Notices>() else {
        return;
    };
    if notices.0.len() == KEPT {
        notices.0.pop_front();
    }
    notices.0.push_back(Notice { player, step, kind });
}
