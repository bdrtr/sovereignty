//! The player's hand on the simulation: turns what `gizmo::rts` saw them do into simulation
//! commands, and starts placing a building from its key.
//!
//! Selection and pointing happen on the *views* the player sees; the simulation knows units by
//! [`SimId`]. This module is where one becomes the other, and the only way player input reaches
//! the simulation: every order becomes a [`Command`] in the [`CommandQueue`], stamped for the
//! next step.

use gizmo::core::input::{code_from_name, Input};
use gizmo::prelude::*;
use gizmo::rts::{OrderKind, OrderRequest, OrderTarget, PlacementConfirmed, PlacementGrid, Placing, RtsFrame, SelectMode, Selection};

use crate::data::GameData;
use crate::grid::CELL_SIZE;
use crate::sim::{Command, CommandKind, CommandQueue, Construction, SimClock, SimId, SimResource, SimUnit, Worker};
use crate::view::{SimView, Viewer};

/// The keys that start placing a building while the player's workers are selected — until the
/// command grid (HUD v0) gives every building its button. W, A, S, D move the camera.
const BUILD_KEYS: [(&str, &str); 3] = [("h", "house"), ("b", "barracks"), ("l", "lumber_camp")];

/// The key that selects the next idle worker and brings the camera to it (design document,
/// section 10).
const NEXT_IDLE_KEY: &str = "period";

/// On the next-idle key: selects the viewer's next idle worker — the first after the one selected,
/// in id order, so pressing again walks through them all — and centres the camera on it.
pub fn next_idle(world: &mut World) {
    let pressed = world
        .get_resource::<Input>()
        .is_some_and(|input| code_from_name(NEXT_IDLE_KEY).is_some_and(|k| input.is_key_just_pressed(k)));
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player).filter(|_| pressed) else { return };
    let idle = crate::sim::worker::idle(world, viewer);
    let current = {
        let selection = world.get_resource::<Selection>();
        let views = world.query::<&SimView>();
        selection.and_then(|s| (s.len() == 1).then(|| s.entities()[0])).and_then(|e| views.get(e)).map(|v| v.id)
    };
    let Some(next) = idle.iter().copied().find(|id| Some(*id) > current).or_else(|| idle.first().copied()) else { return };
    let Some((view, at)) = crate::view::view_of(world, next) else { return };
    if let Some(mut selection) = world.get_resource_mut::<Selection>() {
        selection.apply(&[view], SelectMode::Replace);
    }
    if let Some(mut camera) = world.get_resource_mut::<crate::view::camera::RtsCamera>() {
        camera.look_at(Vec2::new(at.x, at.z));
    }
    tracing::debug!(unit = next.0, idle = idle.len(), "next idle worker");
}

/// Starts placing a building when its key is pressed with one of the viewer's workers selected:
/// `gizmo::rts` then shows the ghost on the placement grid and reports where it is put down. Call
/// it before `gizmo::rts::rts_frame`.
pub fn start_placing(world: &mut World) {
    if world.get_resource::<Placing>().is_some() {
        return;
    }
    let pressed = {
        let Some(input) = world.get_resource::<Input>() else { return };
        BUILD_KEYS.iter().find(|(key, _)| code_from_name(key).is_some_and(|k| input.is_key_just_pressed(k))).map(|(_, b)| *b)
    };
    let Some(building) = pressed else { return };
    if selected_workers(world).is_empty() {
        return;
    }
    let placing = {
        let Some(data) = world.get_resource::<GameData>() else { return };
        let Some((w, d)) = data.buildings.get(building).and_then(|b| b.footprint) else { return };
        let kind = data.buildings.keys().position(|k| k == building).expect("found above") as u32;
        Placing { kind, size: ((w / CELL_SIZE).round() as u32, (d / CELL_SIZE).round() as u32) }
    };
    tracing::debug!(building, "placing");
    world.insert_resource(placing);
}

/// Queues the frame's orders, and the building it put down, as commands from the viewing player.
/// Returns how many were queued.
pub fn apply(world: &mut World, frame: &RtsFrame) -> usize {
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else { return 0 };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let commands: Vec<Command> = frame
        .orders
        .iter()
        .filter_map(|order| command(world, order))
        .chain(frame.placed.and_then(|placed| build(world, &placed)))
        .map(|kind| Command { player, step, kind })
        .collect();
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
            if world.query::<&Construction>().get(sim).is_some() {
                // On a foundation: build it (the simulation checks it is the player's own).
                return Some(CommandKind::Construct { units, site: id });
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

/// The building put down: a `Build` command for the selected workers, at the footprint's centre.
fn build(world: &World, placed: &PlacementConfirmed) -> Option<CommandKind> {
    let building = world.get_resource::<GameData>()?.buildings.keys().nth(placed.kind as usize)?.clone();
    let at = world.get_resource::<PlacementGrid>()?.centre_of(placed.cells);
    let units = selected_workers(world);
    (!units.is_empty()).then(|| CommandKind::Build { units, building, at: Vec2::new(at.x, at.z) })
}

/// The viewer's selected workers, by simulation id.
fn selected_workers(world: &World) -> Vec<SimId> {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else { return Vec::new() };
    let Some(selection) = world.get_resource::<Selection>() else { return Vec::new() };
    let views = world.query::<&SimView>();
    let sims = world.query::<(&SimUnit, &Worker)>();
    selection
        .entities()
        .iter()
        .filter_map(|&e| views.get(e))
        .filter(|v| sims.get(v.sim).is_some_and(|(u, _)| u.owner == viewer))
        .map(|v| v.id)
        .collect()
}

/// The simulation ids behind selected views, in selection order. The simulation checks ownership.
fn sim_ids(world: &World, views: &[Entity]) -> Vec<SimId> {
    let sim_views = world.query::<&SimView>();
    views.iter().filter_map(|&v| sim_views.get(v).map(|s| s.id)).collect()
}
