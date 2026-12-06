//! Winning and losing, phase 1's rule (design document, section 8, and the roadmap's core
//! prototype): a player who has no town center left is defeated; the last one standing wins.

use std::collections::BTreeSet;

use gizmo::prelude::*;

use super::building::{SimBuilding, TOWN_CENTER};
use super::economy::Stocks;
use super::PlayerId;

/// How the match stands (a resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub defeated: BTreeSet<PlayerId>,
    /// The last player standing, once there is one.
    pub winner: Option<PlayerId>,
}

/// Marks the players whose last town center fell, and the winner when one is left.
pub(super) fn step(world: &mut World) {
    let players: Vec<PlayerId> = world.get_resource::<Stocks>().map(|s| s.0.keys().copied().collect()).unwrap_or_default();
    let standing: BTreeSet<PlayerId> =
        world.query::<&SimBuilding>().iter().filter(|b| b.kind == TOWN_CENTER).map(|b| b.owner).collect();
    let step = world.get_resource::<super::SimClock>().map_or(0, |c| c.step);
    let Some(mut outcome) = world.get_resource_mut::<Outcome>() else { return };
    for player in players {
        if !standing.contains(&player) && outcome.defeated.insert(player) {
            tracing::info!(step, player = player.0, "player defeated: no town center left");
        }
    }
    let left: Vec<PlayerId> = standing.iter().copied().filter(|p| !outcome.defeated.contains(p)).collect();
    if outcome.winner.is_none() && !outcome.defeated.is_empty() && left.len() == 1 {
        outcome.winner = Some(left[0]);
        tracing::info!(step, player = left[0].0, "match won");
    }
}
