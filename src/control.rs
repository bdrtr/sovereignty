//! The player's hand on the simulation: turns what `gizmo::rts` saw them do into simulation
//! commands.
//!
//! Selection and pointing happen on the *views* the player sees; the simulation knows units by
//! [`UnitId`]. This module is where one becomes the other, and the only way player input reaches
//! the simulation: every order becomes a [`Command`] in the [`CommandQueue`], stamped for the
//! next step.

use gizmo::prelude::*;
use gizmo::rts::{OrderKind, OrderRequest, OrderTarget, RtsFrame};

use crate::sim::{Command, CommandKind, CommandQueue, SimClock, SimUnit, UnitId};
use crate::view::{UnitView, Viewer};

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

/// What an order means for the simulation, if anything yet. Phase 1 knows walking and stopping;
/// gathering, attacking and building join as the simulation learns them.
fn command(world: &World, order: &OrderRequest) -> Option<CommandKind> {
    let units = unit_ids(world, &order.units);
    if units.is_empty() {
        return None;
    }
    match (order.kind, order.target) {
        (OrderKind::Stop, _) => Some(CommandKind::Stop { units }),
        (OrderKind::Smart, Some(OrderTarget::Ground(at))) => Some(CommandKind::Move { units, to: Vec2::new(at.x, at.z) }),
        (OrderKind::Smart, Some(OrderTarget::Entity(e))) => {
            // Pointing at a unit: walk to it, until attacking exists.
            let at = sim_position(world, e)?;
            Some(CommandKind::Move { units, to: Vec2::new(at.x, at.z) })
        }
        _ => {
            tracing::debug!(kind = ?order.kind, "order the simulation has no command for yet");
            None
        }
    }
}

/// The simulation ids behind selected views, in selection order. The simulation checks ownership.
fn unit_ids(world: &World, views: &[Entity]) -> Vec<UnitId> {
    let unit_views = world.query::<&UnitView>();
    views.iter().filter_map(|&v| unit_views.get(v).map(|u| u.unit)).collect()
}

/// Where the unit behind a view stands in the simulation.
fn sim_position(world: &World, view: Entity) -> Option<Vec3> {
    let sim = world.query::<&UnitView>().get(view)?.sim;
    world.query::<(&SimUnit, &Transform)>().get(sim).map(|(_, t)| t.position)
}
