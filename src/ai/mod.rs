//! The computer opponent (design document, section 12, "Yapay zekâ rakip"), in three layers: the
//! strategy layer weighs six priorities once a second ([`strategy`]); the plan layer turns the one
//! chosen into buildings, units and technologies in order (to come); the unit layer drives each
//! soldier (to come).
//!
//! It plays as a player does: it reads the simulation, through its own sight ([`perception`]),
//! and changes it only through the command queue. [`think`] runs before every simulation step;
//! each computer player weighs when its time comes, its rules from `data/ai/strategy.ron`.
//! Nothing here is in the simulation's state: a match replays from its commands alone.

pub mod perception;
pub mod strategy;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use gizmo::prelude::*;

use crate::data::ai::Priority;
use crate::data::GameData;
use crate::sim::{PlayerId, SimClock, HZ};
use perception::Memory;

/// One computer player.
#[derive(Clone, Debug)]
pub struct AiPlayer {
    /// Its personality's id in the rules, picked for the match.
    pub personality: String,
    /// What it pursues, since its last weighing.
    pub priority: Priority,
    /// The last weighing's scores.
    pub scores: BTreeMap<Priority, f32>,
    memory: Memory,
    /// The step it weighs next.
    next: u64,
}

/// The computer players of the match, by player (a resource).
#[derive(Clone, Debug, Default)]
pub struct AiPlayers(pub BTreeMap<PlayerId, AiPlayer>);

impl AiPlayers {
    /// What `player` pursues, if it is a computer player.
    pub fn priority(&self, player: PlayerId) -> Option<Priority> {
        self.0.get(&player).map(|a| a.priority)
    }
}

/// SplitMix64's step: the personality's pick from the seed.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Makes `players` computer players of the match set up in `world`, each with a personality the
/// `seed` picks (section 12, "Kişilikler": one a match). Without the rules
/// (`data/ai/strategy.ron`) none plays, and that is an error.
pub fn start(world: &mut World, players: &[PlayerId], seed: u64) {
    let Some(rules) = world.get_resource::<GameData>().and_then(|d| d.ai.clone()) else {
        if !players.is_empty() {
            tracing::error!(players = players.len(), "no computer player plays: data/ai/strategy.ron is missing");
        }
        return;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let ids: Vec<&String> = rules.personalities.keys().collect();
    let mut ais = BTreeMap::new();
    for &player in players {
        let personality = ids[(mix(seed ^ u64::from(player.0)) % ids.len() as u64) as usize].clone();
        tracing::info!(player = player.0, %personality, "computer player");
        // Their weighings a step apart, not all in one step.
        let memory = Memory::from(step);
        ais.insert(player, AiPlayer { personality, priority: Priority::Economy, scores: BTreeMap::new(), memory, next: step + u64::from(player.0) });
    }
    world.insert_resource(AiPlayers(ais));
}

/// Before a simulation step: each computer player whose time has come weighs its priorities.
pub fn think(world: &mut World) {
    let Some(mut ais) = world.remove_resource::<AiPlayers>() else { return };
    let rules = world.get_resource::<GameData>().and_then(|d| d.ai.clone());
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    if let Some(rules) = rules {
        let every = ((rules.think_every * HZ as f32).round() as u64).max(1);
        for (&player, ai) in ais.0.iter_mut().filter(|(_, a)| step >= a.next) {
            ai.next = step + every;
            let Some(known) = perception::perceive(world, player, &rules, &mut ai.memory) else { continue };
            let weighing = strategy::weigh(&known, &rules, &ai.personality, Some(ai.priority));
            if weighing.chosen != ai.priority {
                tracing::debug!(step, player = player.0, from = ?ai.priority, to = ?weighing.chosen, score = weighing.scores[&weighing.chosen], "computer player's priority changed");
                if weighing.chosen == Priority::Army {
                    ai.memory.last_war = step;
                }
            }
            ai.priority = weighing.chosen;
            ai.scores = weighing.scores;
        }
    }
    world.insert_resource(ais);
}
