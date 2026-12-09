//! The player's hand on the simulation: turns what `gizmo::rts` saw them do — and what the command
//! grid's keys and buttons ask ([`grid`]) — into simulation commands.
//!
//! Selection and pointing happen on the *views* the player sees; the simulation knows units by
//! [`SimId`]. This module is where one becomes the other, and the only way player input reaches
//! the simulation: every order becomes a [`Command`] in the [`CommandQueue`], stamped for the
//! next step.

pub mod grid;
pub mod line;
pub mod quick;

use gizmo::prelude::*;
use gizmo::rts::{
    LineConfirmed, OrderKind, OrderRequest, OrderTarget, PlacementConfirmed, PlacementGrid,
    RtsFrame, Selection,
};

use crate::data::GameData;
use crate::sim::{
    Command, CommandKind, CommandQueue, Construction, ProductionQueue, Rally, SimBuilding,
    SimClock, SimId, SimIndex, SimResource, SimUnit, Worker,
};
use crate::view::{SimView, Viewer};

/// The viewing player gives up the match.
pub fn surrender(world: &mut World) {
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    tracing::info!(step, player = player.0, "player surrenders");
    if let Some(mut queue) = world.get_resource_mut::<CommandQueue>() {
        queue.push(Command {
            player,
            step,
            kind: CommandKind::Surrender,
        });
    }
    // A paused match goes on: the surrender is carried out at its next step.
    if let Some(mut pace) = world.get_resource_mut::<crate::view::Pace>() {
        pace.paused = false;
    }
}

/// Queues the frame's orders, and the building it put down, as commands from the viewing player.
/// Returns how many were queued.
pub fn apply(world: &mut World, frame: &RtsFrame) -> usize {
    let Some(player) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return 0;
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    // The haul line's picks first: they arm the next pick, so they need the world mutable.
    let lines: Vec<CommandKind> = frame
        .orders
        .iter()
        .filter_map(|order| line_pick(world, order))
        .collect();
    let commands: Vec<Command> = frame
        .orders
        .iter()
        .filter(|order| !matches!(order.kind, OrderKind::Command(code) if line::is_line(code)))
        .flat_map(|order| commands(world, order))
        .chain(lines)
        .chain(frame.placed.and_then(|placed| build(world, &placed)))
        .chain(frame.laid.as_ref().and_then(|laid| build_line(world, laid)))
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

/// A pick for the haul line being given ([`mod@line`]): its command once the line is whole.
fn line_pick(world: &mut World, order: &OrderRequest) -> Option<CommandKind> {
    let OrderKind::Command(code) = order.kind else {
        return None;
    };
    if !line::is_line(code) {
        return None;
    }
    let (_, units) = split(world, &order.units);
    let picked = match order.target {
        Some(OrderTarget::Entity(view)) => world.query::<&SimView>().get(view).map(|v| v.id),
        _ => None,
    };
    line::pick(world, code, units, picked)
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
        (OrderKind::Smart, Some(OrderTarget::Ground(at)))
            if carrying(world, &units) && on_land(world, at) =>
        {
            // A loaded transport among them, sent to land: it puts its units ashore there.
            Some(CommandKind::Unload {
                units,
                at: Vec2::new(at.x, at.z),
            })
        }
        (OrderKind::Smart, Some(OrderTarget::Ground(at))) => Some(CommandKind::Move {
            units,
            to: Vec2::new(at.x, at.z),
        }),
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
            if let Some(field) = field_of(world, id) {
                // On one of the player's farms: work its field.
                return Some(CommandKind::Gather { units, node: field });
            }
            let kinds = unit_kinds(world, &units);
            let data = world.get_resource::<GameData>();
            let trades = world.query::<&SimBuilding>().get(sim).is_some_and(|b| {
                data.as_ref().is_some_and(|d| {
                    d.buildings.get(&b.kind).is_some_and(|d| d.trades)
                        || kinds.iter().any(|k| {
                            d.unit(k)
                                .is_some_and(|u| u.trades_at.as_ref() == Some(&b.kind))
                        })
                })
            });
            if trades {
                // On one of the player's markets, or a harbour with trade ships among them: the
                // traders trade with it, the rest go there.
                return Some(CommandKind::Trade { units, market: id });
            }
            let building = world
                .query::<&SimBuilding>()
                .get(sim)
                .filter(|_| world.query::<&Construction>().get(sim).is_none())
                .cloned();
            let carriers = data.as_ref().is_some_and(|d| {
                kinds
                    .iter()
                    .any(|k| d.unit(k).is_some_and(|u| u.haul.is_some()))
            });
            let shelters = building.as_ref().zip(data.as_ref()).is_some_and(|(b, d)| {
                kinds
                    .iter()
                    .any(|k| crate::sim::garrison::takes(d, &b.kind, k))
            });
            if shelters && !carriers {
                // On one of the player's shelters (a town center, a castle): those it takes go in,
                // the rest stay as they were. Carriers among them make it a drop-off instead.
                return Some(CommandKind::Garrison {
                    units,
                    building: id,
                });
            }
            if building.is_some_and(|b| !b.accepts.is_empty()) && !carrying(world, &units) {
                // Shift + right click with carriers on a route: this store is the end they unload
                // at (section 9's controls: "Shift + sağ tıkla hedef depo").
                if let Some(from) = route_source(world, &units).filter(|&f| order.queued && f != id)
                {
                    return Some(CommandKind::Haul {
                        units,
                        from,
                        to: Some(id),
                    });
                }
                // On one of the player's drop-offs: the carriers haul from it to the main stock,
                // the rest walk there. (A transport with units aboard just sails there.)
                return Some(CommandKind::Haul {
                    units,
                    from: id,
                    to: None,
                });
            }
            let boards = world
                .query::<&SimUnit>()
                .get(sim)
                .zip(data.as_ref())
                .is_some_and(|(ship, d)| {
                    kinds
                        .iter()
                        .any(|k| crate::sim::transport::holds(d, &ship.kind, k))
                });
            if boards {
                // On one of the player's transports: those it takes go aboard, the rest stay.
                return Some(CommandKind::Board {
                    units,
                    transport: id,
                });
            }
            // On one of the player's own units or buildings: walk to it.
            let at = world.query::<&Transform>().get(sim)?.position;
            Some(CommandKind::Move {
                units,
                to: Vec2::new(at.x, at.z),
            })
        }
        _ => {
            tracing::debug!(kind = ?order.kind, "order the simulation has no command for yet");
            None
        }
    }
}

/// The store the first carrier among `units` on a route loads at.
fn route_source(world: &World, units: &[SimId]) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let haulers = world.query::<&crate::sim::Hauler>();
    let found = units
        .iter()
        .filter_map(|&u| index.entity(u))
        .find_map(|e| haulers.get(e).and_then(|h| h.from));
    found
}

/// Whether any of `units` is a ship with units aboard.
fn carrying(world: &World, units: &[SimId]) -> bool {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return false;
    };
    units
        .iter()
        .filter_map(|&u| index.entity(u))
        .any(|e| crate::sim::transport::loaded(world, e))
}

/// Whether world point `at` is ground a soldier stands on — land or a ford (or the map has no water).
fn on_land(world: &World, at: Vec3) -> bool {
    world
        .get_resource::<gizmo::ai::NavGrid>()
        .is_none_or(|nav| gizmo::ai::Travel::Land.crosses(nav.surface_at_world(at)))
}

/// The kinds of `units`, those still on the map.
fn unit_kinds(world: &World, units: &[SimId]) -> Vec<String> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let sims = world.query::<&SimUnit>();
    units
        .iter()
        .filter_map(|&u| {
            index
                .entity(u)
                .and_then(|e| sims.get(e).map(|u| u.kind.clone()))
        })
        .collect()
}

/// The field growing on `farm`, if it is a farm with one.
fn field_of(world: &World, farm: SimId) -> Option<SimId> {
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<&SimResource>();
    let found = index
        .iter()
        .find(|(_, e)| {
            nodes
                .get(*e)
                .is_some_and(|n| n.farm.is_some_and(|(f, _)| f == farm))
        })
        .map(|(id, _)| id);
    found
}

/// A right click with training buildings selected: a rally point on the ground, or on a resource
/// node for the workers to gather.
fn rally_command(
    world: &World,
    order: &OrderRequest,
    buildings: Vec<SimId>,
) -> Option<CommandKind> {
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
/// The viewer's own among the selected `views`: the buildings that train, and the units. Someone
/// else's — an enemy clicked to look at it — is left out: an order is the viewer's to give only to
/// their own (playtest, 2026-11-29: an enemy selected and right-clicked sent the simulation an order
/// for a unit the player does not own).
fn split(world: &World, views: &[Entity]) -> (Vec<SimId>, Vec<SimId>) {
    let viewer = world.get_resource::<Viewer>().map(|v| v.player);
    let sim_views = world.query::<&SimView>();
    let trainers = world.query::<&ProductionQueue>();
    let buildings = world.query::<&SimBuilding>();
    let units = world.query::<&SimUnit>();
    let (mut b, mut u) = (Vec::new(), Vec::new());
    for v in views.iter().filter_map(|&v| sim_views.get(v)) {
        if buildings
            .get(v.sim)
            .is_some_and(|x| Some(x.owner) == viewer)
        {
            if trainers.get(v.sim).is_some() {
                b.push(v.id);
            }
        } else if units.get(v.sim).is_some_and(|x| Some(x.owner) == viewer) {
            u.push(v.id);
        }
    }
    (b, u)
}

/// The building put down: a `Build` command for the selected workers, at the footprint's centre.
fn build(world: &World, placed: &PlacementConfirmed) -> Option<CommandKind> {
    let building = world
        .get_resource::<GameData>()?
        .buildings
        .keys()
        .nth(placed.kind as usize)?
        .clone();
    let at = world
        .get_resource::<PlacementGrid>()?
        .centre_of(placed.cells);
    let units = selected_workers(world);
    if units.is_empty() {
        // A packed building of that kind selected: set it up there.
        let unit = selected_packed(world, &building)?;
        return Some(CommandKind::SetUp {
            unit,
            at: Vec2::new(at.x, at.z),
        });
    }
    Some(CommandKind::Build {
        units,
        building,
        at: Vec2::new(at.x, at.z),
    })
}

/// The first of the viewer's selected packed buildings of kind `building`.
fn selected_packed(world: &World, building: &str) -> Option<SimId> {
    let viewer = world.get_resource::<Viewer>()?.player;
    let selection = world.get_resource::<Selection>()?;
    let views = world.query::<&SimView>();
    let packed = world.query::<(&SimUnit, &crate::sim::packing::Packed)>();
    let found = selection
        .entities()
        .iter()
        .filter_map(|&e| views.get(e))
        .find(|v| {
            packed
                .get(v.sim)
                .is_some_and(|(u, p)| u.owner == viewer && p.building == building)
        })
        .map(|v| v.id);
    found
}

/// The line laid: a `BuildLine` command for the selected workers, a piece on each cell — or, for a
/// bridge, a `BuildSpan` over its one rectangle.
fn build_line(world: &World, laid: &LineConfirmed) -> Option<CommandKind> {
    let data = world.get_resource::<GameData>()?;
    let (building, def) = data
        .buildings
        .iter()
        .nth(laid.kind as usize)
        .map(|(k, d)| (k.clone(), d))?;
    let grid = world.get_resource::<PlacementGrid>()?;
    if def.span.is_some() {
        let cells = *laid.cells.first()?;
        let at = grid.centre_of(cells);
        let size = Vec2::new(cells.width as f32, cells.depth as f32) * grid.cell;
        let units = selected_workers(world);
        return (!units.is_empty()).then_some(CommandKind::BuildSpan {
            units,
            building,
            at: Vec2::new(at.x, at.z),
            size,
        });
    }
    let at: Vec<Vec2> = laid
        .cells
        .iter()
        .map(|c| grid.centre_of(*c))
        .map(|p| Vec2::new(p.x, p.z))
        .collect();
    let units = selected_workers(world);
    (!units.is_empty() && !at.is_empty()).then_some(CommandKind::BuildLine {
        units,
        building,
        at,
    })
}

/// The viewer's selected workers, by simulation id.
fn selected_workers(world: &World) -> Vec<SimId> {
    let Some(viewer) = world.get_resource::<Viewer>().map(|v| v.player) else {
        return Vec::new();
    };
    let Some(selection) = world.get_resource::<Selection>() else {
        return Vec::new();
    };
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
