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
use crate::sim::{
    Combat, Command, CommandKind, CommandQueue, Construction, ProductionQueue, Rally, SimBuilding, SimClock, SimId, SimResource, SimUnit, Stance,
    Worker,
};
use crate::view::{SimView, Viewer};

/// The keys that start placing a building while the player's workers are selected: the first
/// places of the villager's command grid (R T Y U / F G H J / V B N M; W A S D move the camera), so
/// they stay when the grid is drawn (HUD v0).
const BUILD_KEYS: [(&str, &str); 3] = [("r", "house"), ("t", "barracks"), ("y", "lumber_camp")];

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

/// The stance keys while units that fight are selected: the third row of the soldiers' command grid.
const STANCE_KEYS: [(&str, Stance); 4] =
    [("v", Stance::Aggressive), ("b", Stance::Defensive), ("n", Stance::StandGround), ("m", Stance::Passive)];

/// On a stance key: the viewer's selected units that fight take that stance.
pub fn stance_keys(world: &mut World) {
    let stance = {
        let Some(input) = world.get_resource::<Input>() else { return };
        STANCE_KEYS.iter().find(|(key, _)| code_from_name(key).is_some_and(|k| input.is_key_just_pressed(k))).map(|(_, s)| *s)
    };
    let Some(stance) = stance else { return };
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else { return };
    let units: Vec<SimId> = {
        let Some(selection) = world.get_resource::<Selection>() else { return };
        let views = world.query::<&SimView>();
        let fighters = world.query::<(&SimUnit, &Combat)>();
        selection
            .entities()
            .iter()
            .filter_map(|&e| views.get(e))
            .filter(|v| fighters.get(v.sim).is_some_and(|(u, _)| u.owner == player))
            .map(|v| v.id)
            .collect()
    };
    if units.is_empty() {
        return;
    }
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let kind = CommandKind::SetStance { units, stance };
    tracing::debug!(step, player = player.0, ?kind, "player order");
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.push(Command { player, step, kind });
    }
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
        .flat_map(|order| commands(world, order))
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

/// What an order means for the simulation. Units and buildings in one selection hear it
/// differently: units walk, stop, gather, build; buildings that train take a right click as their
/// rally point.
fn commands(world: &World, order: &OrderRequest) -> Vec<CommandKind> {
    let (buildings, units) = split(world, &order.units);
    let mut out = Vec::new();
    if !units.is_empty() {
        out.extend(unit_command(world, order, units));
    }
    if !buildings.is_empty() {
        out.extend(rally_command(world, order, buildings));
    }
    out
}

fn unit_command(world: &World, order: &OrderRequest, units: Vec<SimId>) -> Option<CommandKind> {
    match (order.kind, order.target) {
        (OrderKind::Stop, _) => Some(CommandKind::Stop { units }),
        (OrderKind::Smart, Some(OrderTarget::Ground(at))) => Some(CommandKind::Move { units, to: Vec2::new(at.x, at.z) }),
        (OrderKind::Smart, Some(OrderTarget::Entity(view))) => {
            let (id, sim) = world.query::<&SimView>().get(view).map(|v| (v.id, v.sim))?;
            if world.query::<&SimResource>().get(sim).is_some() {
                // A right click on a tree, a bush, a deer: gather it.
                return Some(CommandKind::Gather { units, node: id });
            }
            let viewer = world.get_resource::<Viewer>().map(|v| v.player);
            let owner = world
                .query::<&SimUnit>()
                .get(sim)
                .map(|u| u.owner)
                .or_else(|| world.query::<&SimBuilding>().get(sim).map(|b| b.owner));
            if owner.is_some() && owner != viewer {
                // Someone else's unit or building: attack it.
                return Some(CommandKind::Attack { units, target: id });
            }
            if world.query::<&Construction>().get(sim).is_some() {
                // On a foundation: build it (the simulation checks it is the player's own).
                return Some(CommandKind::Construct { units, site: id });
            }
            // On one of the player's own units or buildings: walk to it, until garrisoning exists.
            let at = world.query::<&Transform>().get(sim)?.position;
            Some(CommandKind::Move { units, to: Vec2::new(at.x, at.z) })
        }
        _ => {
            tracing::debug!(kind = ?order.kind, "order the simulation has no command for yet");
            None
        }
    }
}

/// A right click with training buildings selected: a rally point on the ground, or on a resource
/// node for the workers to gather.
fn rally_command(world: &World, order: &OrderRequest, buildings: Vec<SimId>) -> Option<CommandKind> {
    let rally = match (order.kind, order.target) {
        (OrderKind::Smart, Some(OrderTarget::Ground(at))) => Rally::Ground(Vec2::new(at.x, at.z)),
        (OrderKind::Smart, Some(OrderTarget::Entity(view))) => {
            let (id, sim) = world.query::<&SimView>().get(view).map(|v| (v.id, v.sim))?;
            if world.query::<&SimResource>().get(sim).is_some() {
                Rally::Node(id)
            } else {
                let at = world.query::<&Transform>().get(sim)?.position;
                Rally::Ground(Vec2::new(at.x, at.z))
            }
        }
        _ => return None,
    };
    Some(CommandKind::SetRally { buildings, rally })
}

/// The simulation ids behind selected views, split into training buildings and everything else
/// (the simulation checks ownership).
fn split(world: &World, views: &[Entity]) -> (Vec<SimId>, Vec<SimId>) {
    let sim_views = world.query::<&SimView>();
    let trainers = world.query::<&ProductionQueue>();
    let buildings = world.query::<&SimBuilding>();
    let (mut b, mut u) = (Vec::new(), Vec::new());
    for v in views.iter().filter_map(|&v| sim_views.get(v)) {
        if trainers.get(v.sim).is_some() {
            b.push(v.id);
        } else if buildings.get(v.sim).is_none() {
            u.push(v.id);
        }
    }
    (b, u)
}

/// The keys that work a selected building's production, at their places in the town center's
/// command grid: R trains the first unit it trains (five with Shift), G turns repeat mode on (or
/// off, when every selected building has it on).
const TRAIN_KEY: &str = "r";
const REPEAT_KEY: &str = "g";
const SHIFT_BATCH: usize = 5;

/// Production orders from the keys, for the viewer's selected buildings that train.
pub fn production_keys(world: &mut World) {
    let (train, repeat, shift) = {
        let Some(input) = world.get_resource::<Input>() else { return };
        let just = |name: &str| code_from_name(name).is_some_and(|k| input.is_key_just_pressed(k));
        let held = |name: &str| code_from_name(name).is_some_and(|k| input.is_key_pressed(k));
        (just(TRAIN_KEY), just(REPEAT_KEY), held("lshift") || held("rshift"))
    };
    if !train && !repeat {
        return;
    }
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else { return };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    let selected: Vec<(SimId, Option<String>, bool)> = {
        let Some(selection) = world.get_resource::<Selection>() else { return };
        let Some(data) = world.get_resource::<GameData>() else { return };
        let views = world.query::<&SimView>();
        let sims = world.query::<(&SimBuilding, &ProductionQueue)>();
        selection
            .entities()
            .iter()
            .filter_map(|&e| views.get(e))
            .filter_map(|v| sims.get(v.sim).filter(|(b, _)| b.owner == player).map(|(b, q)| (v.id, b, q.repeat)))
            .map(|(id, b, on)| (id, data.buildings.get(&b.kind).and_then(|d| d.trains.first().cloned()), on))
            .collect()
    };
    let mut kinds = Vec::new();
    if train {
        for (building, unit, _) in &selected {
            if let Some(unit) = unit {
                let times = if shift { SHIFT_BATCH } else { 1 };
                kinds.extend((0..times).map(|_| CommandKind::Train { building: *building, unit: unit.clone() }));
            }
        }
    }
    if repeat {
        let on = !selected.iter().all(|(_, _, on)| *on);
        kinds.extend(selected.iter().map(|(building, _, _)| CommandKind::Repeat { building: *building, on }));
    }
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        for kind in kinds {
            tracing::debug!(step, player = player.0, ?kind, "player order");
            queue.push(Command { player, step, kind });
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
