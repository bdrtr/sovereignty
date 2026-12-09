//! Wagon rails and the wagons on them (design document, section 2: "Vagon Rayı … Yalnız Atlı Vagon
//! gider; parça başına 150 can"; "İstasyon … Ray hattının ucu"; "Atlı Vagon … Yalnız rayda 7,0").
//!
//! Rails are laid by villagers like a road, a piece on every cell; each finished piece joins its
//! owner's rail network (`gizmo::rts::RailNetwork`: its switches and the stretches between them).
//! A piece destroyed takes its cell out of the network, and the line is cut there. Units walk over
//! rails like open ground.
//!
//! A unit that runs on rails (the horse wagon) has no navigation agent: its owner's
//! `gizmo::rts::RailTraffic` moves it along the network by block signalling — on a single line one
//! wagon waits at its end for the one coming the other way, and wagons the same way keep
//! `rail_gap` apart. It stops at a building at the building's platform: the rail cell beside its
//! footprint where the line ends, else the first in order. Wagons whose owner has the switch pass
//! one another on a single line rather than wait. Each step, after everything else has moved, the
//! wagons are put where the traffic has them, their velocity along the rails (which way a view
//! faces them).

use std::collections::BTreeMap;

use gizmo::prelude::*;
use gizmo::rts::rail::Cell;
use gizmo::rts::{Going, PlacementGrid, RailNetwork, RailTraffic};

use super::building::SimBuilding;
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// Every player's rail network, made of their finished rail pieces, and the wagons on it (a
/// resource).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rails {
    nets: BTreeMap<PlayerId, RailNetwork>,
    traffic: BTreeMap<PlayerId, RailTraffic>,
}

impl Rails {
    /// `player`'s network, if they have laid any rail.
    pub fn of(&self, player: PlayerId) -> Option<&RailNetwork> {
        self.nets.get(&player)
    }

    /// The network of `player`, made empty if they have none yet.
    fn net(&mut self, player: PlayerId, grid: &PlacementGrid) -> &mut RailNetwork {
        self.nets
            .entry(player)
            .or_insert_with(|| RailNetwork::new(grid.origin, grid.cell))
    }
}

/// A unit on rails, and the cell it was last sent to (a component).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct OnRails {
    pub to: Option<Cell>,
}
gizmo::core::impl_component!(OnRails);

/// The cell of a finished rail piece and its owner; `None` for any other building.
fn piece(world: &World, building: Entity) -> Option<(PlayerId, Cell)> {
    let (b, at) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))?;
    if !world
        .get_resource::<GameData>()?
        .buildings
        .get(&b.kind)?
        .rail
    {
        return None;
    }
    Some((b.owner, world.get_resource::<PlacementGrid>()?.cell_at(at)))
}

/// A finished rail piece joins its owner's network.
pub(super) fn lay(world: &mut World, building: Entity) {
    let Some((owner, cell)) = piece(world, building) else {
        return;
    };
    let Some(grid) = world.get_resource::<PlacementGrid>().map(|g| g.clone()) else {
        return;
    };
    let mut rails = world.remove_resource::<Rails>().unwrap_or_default();
    let net = rails.net(owner, &grid);
    net.lay(cell);
    tracing::debug!(
        owner = owner.0,
        x = cell.0,
        z = cell.1,
        pieces = net.cells().count(),
        "rail laid"
    );
    world.insert_resource(rails);
}

/// A rail piece going: its cell leaves its owner's network.
pub(super) fn lift(world: &mut World, building: Entity) {
    let Some((owner, cell)) = piece(world, building) else {
        return;
    };
    let Some(mut rails) = world.get_resource_mut::<Rails>() else {
        return;
    };
    if rails.nets.get_mut(&owner).is_some_and(|net| net.lift(cell)) {
        tracing::debug!(owner = owner.0, x = cell.0, z = cell.1, "rail cut");
    }
}

/// `building`'s platform on its owner's rails: of the rail cells beside its footprint, an end of
/// the line if there is one ("Ray hattının ucu"), the first in order.
pub fn platform(world: &World, building: Entity) -> Option<Cell> {
    let (b, at) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))?;
    let net = world.get_resource::<Rails>()?.nets.get(&b.owner)?.clone();
    let grid = world.get_resource::<PlacementGrid>()?;
    let r = grid.footprint_at(
        at,
        (
            (b.footprint.x / CELL_SIZE).round() as u32,
            (b.footprint.y / CELL_SIZE).round() as u32,
        ),
    );
    let (x1, z1) = (r.x + r.width as i32, r.z + r.depth as i32);
    let rim = (r.x..x1)
        .flat_map(|x| [(x, r.z - 1), (x, z1)])
        .chain((r.z..z1).flat_map(|z| [(r.x - 1, z), (x1, z)]));
    rim.filter(|&c| net.has(c))
        .min_by_key(|&c| (!net.is_end(c), c))
}

/// Puts `unit`, a unit on rails of `owner`'s just come out at `building`, on the building's
/// platform. False when the building has none: the unit cannot come out.
pub(super) fn board(world: &mut World, owner: PlayerId, unit: Entity, building: Entity) -> bool {
    let Some(cell) = platform(world, building) else {
        return false;
    };
    put_on(world, owner, unit, cell)
}

/// Puts `unit`, a unit on rails of `owner`'s, on their rails at `cell`: a wagon come out at a
/// platform, or one a scenario puts on the map. False when `cell` is not on their network.
pub(super) fn put_on(world: &mut World, owner: PlayerId, unit: Entity, cell: Cell) -> bool {
    let Some((id, kind)) = world
        .query::<&SimUnit>()
        .get(unit)
        .map(|u| (u.id, u.kind.clone()))
    else {
        return false;
    };
    let speed = super::modifiers::unit_speed(world, owner, &kind).unwrap_or(0.0);
    let gap = world
        .get_resource::<GameData>()
        .map_or(0.0, |d| d.rules.rail_gap);
    let mut rails = world.remove_resource::<Rails>().unwrap_or_default();
    let Some(net) = rails.nets.get(&owner).filter(|n| n.has(cell)).cloned() else {
        world.insert_resource(rails);
        return false;
    };
    let traffic = rails
        .traffic
        .entry(owner)
        .or_insert_with(|| RailTraffic::new(gap));
    traffic.add(&net, id.0, cell, speed);
    let at = net.centre_of(cell);
    world.insert_resource(rails);
    world.add_component(unit, OnRails::default());
    put(world, unit, at, Vec3::ZERO);
    tracing::debug!(
        owner = owner.0,
        unit = id.0,
        x = cell.0,
        z = cell.1,
        "wagon on the rails"
    );
    true
}

/// A unit on rails gone: off its owner's traffic.
pub(super) fn leave(world: &mut World, owner: PlayerId, unit: SimId) {
    if let Some(traffic) = world
        .get_resource_mut::<Rails>()
        .as_deref_mut()
        .and_then(|r| r.traffic.get_mut(&owner))
    {
        traffic.remove(unit.0);
    }
}

/// Whether `unit` runs on rails.
pub(super) fn on_rails(world: &World, unit: Entity) -> bool {
    world.query::<&OnRails>().get(unit).is_some()
}

/// Sends `unit` (on rails) to `cell`, unless it was sent there last. Whether there is a way.
pub(super) fn send(world: &mut World, unit: Entity, cell: Cell) -> bool {
    if world
        .query::<&OnRails>()
        .get(unit)
        .is_some_and(|r| r.to == Some(cell))
    {
        return true;
    }
    let Some((id, owner)) = world.query::<&SimUnit>().get(unit).map(|u| (u.id, u.owner)) else {
        return false;
    };
    let mut rails = world.remove_resource::<Rails>().unwrap_or_default();
    let found = match (rails.nets.get(&owner), rails.traffic.get_mut(&owner)) {
        (Some(net), Some(traffic)) => traffic.send(net, id.0, cell),
        _ => false,
    };
    world.insert_resource(rails);
    if let Some(mut r) = world.query_mut::<&mut OnRails>().get_mut(unit) {
        r.to = Some(cell);
    }
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(
        step,
        owner = owner.0,
        unit = id.0,
        x = cell.0,
        z = cell.1,
        found,
        "wagon sent"
    );
    found
}

/// Sends `unit` (on rails) toward world `(x, z)` `to`: to its owner's rail cell nearest it.
pub(super) fn send_toward(world: &mut World, unit: Entity, to: Vec2) {
    let Some(owner) = world.query::<&SimUnit>().get(unit).map(|u| u.owner) else {
        return;
    };
    if let Some(cell) = nearest(world, owner, to) {
        send(world, unit, cell);
    }
}

/// `owner`'s rail cell nearest world `(x, z)` `to`; none without rails.
pub(super) fn nearest(world: &World, owner: PlayerId, to: Vec2) -> Option<Cell> {
    let net = world.get_resource::<Rails>()?.nets.get(&owner)?.clone();
    net.cells().min_by(|&a, &b| {
        let d = |c: Cell| Vec2::new(net.centre_of(c).x, net.centre_of(c).z).distance_squared(to);
        d(a).total_cmp(&d(b)).then(a.cmp(&b))
    })
}

/// Whether `unit` (on rails) stands at `cell`.
pub(super) fn standing_at(world: &World, unit: Entity, cell: Cell) -> bool {
    let Some((id, owner)) = world.query::<&SimUnit>().get(unit).map(|u| (u.id, u.owner)) else {
        return false;
    };
    let Some(rails) = world.get_resource::<Rails>() else {
        return false;
    };
    let (Some(net), Some(traffic)) = (rails.nets.get(&owner), rails.traffic.get(&owner)) else {
        return false;
    };
    traffic.going(id.0) == Some(Going::Idle) && traffic.cell(net, id.0) == Some(cell)
}

/// One step of every player's wagons, after everything else has moved: each at its speed now
/// (a technology may have changed it), run on by the traffic, and put where it has them.
pub(super) fn step(world: &mut World) {
    let wagons: Vec<(Entity, PlayerId, SimId, String)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let on = world.query::<(&OnRails, &SimUnit)>();
        index
            .iter()
            .filter_map(|(id, e)| on.get(e).map(|(_, u)| (e, u.owner, id, u.kind.clone())))
            .collect()
    };
    if wagons.is_empty() {
        return;
    }
    let speeds: Vec<f32> = wagons
        .iter()
        .map(|(_, owner, _, kind)| super::modifiers::unit_speed(world, *owner, kind).unwrap_or(0.0))
        .collect();
    let passes: Vec<bool> = wagons
        .iter()
        .map(|(_, owner, _, kind)| passes(world, *owner, kind))
        .collect();
    let mut rails = world.remove_resource::<Rails>().unwrap_or_default();
    for (((_, owner, id, _), speed), passes) in wagons.iter().zip(&speeds).zip(&passes) {
        if let Some(traffic) = rails.traffic.get_mut(owner) {
            traffic.set_speed(id.0, *speed);
            traffic.set_passes(id.0, *passes);
        }
    }
    let Rails { nets, traffic } = &mut rails;
    for (owner, traffic) in traffic.iter_mut() {
        if let Some(net) = nets.get(owner) {
            traffic.step(net, super::DT);
        }
    }
    let placed: Vec<(Entity, Vec3, Vec3)> = wagons
        .iter()
        .zip(&speeds)
        .filter_map(|((e, owner, id, _), speed)| {
            let (net, traffic) = (rails.nets.get(owner)?, rails.traffic.get(owner)?);
            let at = traffic.position(net, id.0)?;
            let moving = traffic.going(id.0) == Some(Going::Moving);
            let velocity = if moving {
                traffic.heading(net, id.0)? * *speed
            } else {
                Vec3::ZERO
            };
            Some((*e, at, velocity))
        })
        .collect();
    world.insert_resource(rails);
    for (e, at, velocity) in placed {
        put(world, e, at, velocity);
    }
}

/// Whether `owner`'s units of `kind` pass those coming the other way (the switch).
fn passes(world: &World, owner: PlayerId, kind: &str) -> bool {
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(kind).cloned())
    else {
        return false;
    };
    world.get_resource::<super::Modifiers>().is_some_and(|m| {
        m.bonus(
            owner,
            &super::modifiers::unit_tags(&def),
            crate::data::Stat::Passes,
        ) > 0.0
    })
}

fn put(world: &mut World, unit: Entity, at: Vec3, velocity: Vec3) {
    if let Some(mut t) = world.query_mut::<&mut Transform>().get_mut(unit) {
        t.position = at;
    }
    if let Some(mut v) = world.query_mut::<&mut Velocity>().get_mut(unit) {
        v.linear = velocity;
    }
}
