//! The player's hand on the simulation: turns what `gizmo::rts` saw them do into simulation
//! commands.
//!
//! Selection and pointing happen on the *views* the player sees; the simulation knows units by
//! [`SimId`]. This module is where one becomes the other, and the only way player input reaches
//! the simulation: every order becomes a [`Command`] in the [`CommandQueue`], stamped for the
//! next step.

use gizmo::prelude::*;
use gizmo::rts::{OrderKind, OrderRequest, OrderTarget, RtsFrame};

use crate::sim::{Command, CommandKind, CommandQueue, SimClock, SimId, SimResource};
use crate::view::{SimView, Viewer};

/// Queues the frame's orders as commands from the viewing player. Returns how many were queued.
pub fn apply(world: &mut World, frame: &RtsFrame) -> usize {
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else { return 0 };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let commands: Vec<Command> = frame.orders.iter().filter_map(|order| command(world, order)).map(|kind| Command { player, step, kind }).collect();
    let queued = commands.len();
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        for command in commands {
            tracing::debug!(step, player = player.0, kind = ?command.kind, "player order");
            queue.push(command);
        }
    }
    queued
}

/// What an order means for the simulation, if anything yet. Phase 1 knows walking, stopping and
/// gathering; attacking and building join as the simulation learns them.
fn command(world: &World, order: &OrderRequest) -> Option<CommandKind> {
    let units = sim_ids(world, &order.units);
    if units.is_empty() {
        return None;
    }
    match (order.kind, order.target) {
        (OrderKind::Stop, _) => Some(CommandKind::Stop { units }),
        (OrderKind::Smart, Some(OrderTarget::Ground(at))) => Some(CommandKind::Move { units, to: Vec2::new(at.x, at.z) }),
        (OrderKind::Smart, Some(OrderTarget::Entity(view))) => {
            let (id, sim) = world.query::<&SimView>().get(view).map(|v| (v.id, v.sim))?;
            if world.query::<&SimResource>().get(sim).is_some() {
                // A right click on a tree, a bush, a deer: gather it.
                return Some(CommandKind::Gather { units, node: id });
            }
            // On a unit or a building: walk to it, until attacking and garrisoning exist.
            let at = world.query::<&Transform>().get(sim)?.position;
            Some(CommandKind::Move { units, to: Vec2::new(at.x, at.z) })
        }
        _ => {
            tracing::debug!(kind = ?order.kind, "order the simulation has no command for yet");
            None
        }
    }
}

/// The simulation ids behind selected views, in selection order. The simulation checks ownership.
fn sim_ids(world: &World, views: &[Entity]) -> Vec<SimId> {
    let sim_views = world.query::<&SimView>();
    views.iter().filter_map(|&v| sim_views.get(v).map(|s| s.id)).collect()
}
