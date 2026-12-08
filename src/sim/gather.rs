//! Gathering: a worker walks to a node, takes from it at the node's rate until its hands are full
//! or the node is empty, carries the load to the nearest finished building that accepts it, and
//! goes back (design document, section 2).
//!
//! Fish lie on the water and are worked by boats alone, which carry their catch to a building on
//! the shore (a harbour); a villager works the land's nodes and drops off at any building that
//! takes the load.
//!
//! When a node runs out the worker finds the next one itself: the nearest of the same kind within
//! [`NEXT_NODE_RADIUS`] of the old one, else the one of that kind nearest its drop-off in a region
//! its owner holds — on foot, only one it can walk to ([`super::reach`]): not across the sea or a
//! river with no way over. With none, it stands idle, and is counted so.
//! Every "nearest" breaks ties by id, so the choice is the same on every machine.

use gizmo::prelude::*;

use super::building::{SimBuilding, STAND_OFF};
use super::construction::Construction;
use super::ids::{SimId, SimIndex};
use super::resource::{self, SimResource};
use super::unit::SimUnit;
use super::worker::{position, set_task, standing, walk, Task, Worker, AT_SPOT};
use super::PlayerId;
use crate::data::Resource;

/// Where a worker looks for the next node of the same kind when one runs out, metres
/// (design document, section 2: "8 m içindeki aynı tür kaynağa geçer").
pub const NEXT_NODE_RADIUS: f32 = 8.0;

/// Whether `unit`, a worker, can work `node`: a boat the water's, anyone else the land's.
pub(super) fn can_work(world: &World, unit: Entity, node: SimId) -> bool {
    let afloat = world.get_resource::<SimIndex>().and_then(|i| i.entity(node)).and_then(|e| world.query::<&SimResource>().get(e).map(|n| n.afloat));
    afloat.is_some_and(|a| a == super::combat::afloat(world, unit))
}

/// Sends a worker to gather `node`, walking there, if it [can work](can_work) it. Done by the
/// `Gather` command.
pub(super) fn assign(world: &mut World, unit: Entity, node: SimId) {
    if can_work(world, unit, node) {
        go_to_node(world, unit, node);
    }
}

/// Walks a worker to `node` and remembers what it is going for: if the node is gone before the
/// worker gets there (another emptied it), it looks for the next of that kind around it.
fn go_to_node(world: &mut World, unit: Entity, node: SimId) {
    let Some(target) = node_approach(world, unit, node) else { return next_node(world, unit) };
    let kind = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
        .and_then(|e| world.query::<(&SimResource, &Transform)>().get(e).map(|(n, t)| (n.kind.clone(), t.position)));
    if let (Some(kind), Some(mut w)) = (kind, world.query_mut::<&mut Worker>().get_mut(unit)) {
        w.last_node = Some(kind);
    }
    set_task(world, unit, Task::ToNode(node));
    walk(world, unit, target);
}

pub(super) fn to_node(world: &mut World, unit: Entity, node: SimId) {
    let Some(spot) = node_approach(world, unit, node) else { return next_node(world, unit) };
    // At work once near its spot, but still walking on to it: stopped there, it worked up to two
    // metres off (playtest, 2026-11-30); held short by a crowd, it works where it is held.
    if position(world, unit).distance(spot) <= AT_SPOT {
        set_task(world, unit, Task::Gathering(node));
    } else if standing(world, unit) {
        // Pushed off its way, or its spot changed (a neighbouring node ran out): walk on.
        walk(world, unit, spot);
    }
}

pub(super) fn gathering(world: &mut World, unit: Entity, node: SimId) {
    let Some(entity) = world.get_resource::<SimIndex>().and_then(|i| i.entity(node)) else { return next_node(world, unit) };
    let Some((owner, tags)) = world.query::<&SimUnit>().get(unit).map(|u| u.owner).zip(unit_tags(world, unit)) else { return };
    let Some((resource, rate, kind, at)) = world
        .query::<(&SimResource, &Transform)>()
        .get(entity)
        .map(|(n, t)| (n.resource, super::region::fishing(world, owner, &n.kind, t.position, super::modifiers::gather_rate(world, owner, &tags, n)), n.kind.clone(), t.position))
    else {
        return next_node(world, unit);
    };
    let (capacity, carried) = {
        let Some(w) = world.query::<&Worker>().get(unit).map(|w| (w.capacity, w.carrying)) else { return };
        // A load of another resource is dropped where the worker stands.
        (w.0 + super::modifiers::extra_carry(world, owner, &tags), w.1.filter(|(r, _)| *r == resource).map_or(0, |(_, m)| m))
    };
    let taken = resource::take(world, entity, rate.min(capacity - carried));
    let full = carried + taken >= capacity;
    let emptied = world.live(entity).is_none();
    if let Some(mut w) = world.query_mut::<&mut Worker>().get_mut(unit) {
        w.carrying = Some((resource, carried + taken));
        w.last_node = Some((kind, at));
    }
    if full || emptied {
        set_task(world, unit, Task::ToDrop { node: (!emptied).then_some(node) });
        head_for_drop_off(world, unit);
    }
}

pub(super) fn to_drop(world: &mut World, unit: Entity, node: Option<SimId>) {
    let Some((owner, resource, load)) = load_of(world, unit) else {
        // Nothing to unload: straight back to work.
        return resume(world, unit, node);
    };
    let at = position(world, unit);
    let afloat = super::combat::afloat(world, unit);
    let Some((_, centre, building)) = nearest_drop_off(world, owner, resource, at, afloat) else {
        tracing::debug!(owner = owner.0, ?resource, "no building accepts this load; the worker waits");
        return set_task(world, unit, Task::Idle);
    };
    // A boat stops on the water before the pier, a cell farther out.
    let slack = if afloat { crate::grid::CELL_SIZE } else { 0.0 };
    if building.distance_to(centre, at) <= STAND_OFF + AT_SPOT + slack {
        // Into the main stock, or the building's store; a full store keeps the worker waiting.
        let Some(entity) = world.get_resource::<SimIndex>().and_then(|i| i.entity(building.id)) else { return };
        if !super::depot::deliver(world, owner, entity, resource, load) {
            return;
        }
        super::stats::gathered(world, owner, resource, load);
        if let Some(mut w) = world.query_mut::<&mut Worker>().get_mut(unit) {
            w.carrying = None;
        }
        resume(world, unit, node);
    } else if standing(world, unit) {
        // Pushed off its way, or a nearer drop-off has been finished since it set out.
        walk(world, unit, building.stand_spot(centre, at));
    }
}

/// Back to `node` after unloading, or on to the next one if it is gone.
fn resume(world: &mut World, unit: Entity, node: Option<SimId>) {
    match node {
        Some(n) => go_to_node(world, unit, n),
        None => next_node(world, unit),
    }
}

/// The node ran out (or vanished): the nearest of the same kind within [`NEXT_NODE_RADIUS`] of it,
/// else the one of that kind nearest the worker's drop-off in a region its owner holds — of those
/// it can get to; else nothing to do.
fn next_node(world: &mut World, unit: Entity) {
    let Some((kind, was)) = world.query::<&Worker>().get(unit).and_then(|w| w.last_node.clone()) else {
        return set_task(world, unit, Task::Idle);
    };
    let Some(owner) = world.query::<&SimUnit>().get(unit).map(|u| u.owner) else { return };
    let here = position(world, unit);
    let afloat = super::combat::afloat(world, unit);
    let candidates: Vec<(SimId, Vec3)> = {
        let Some(index) = world.get_resource::<SimIndex>() else { return };
        let nodes = world.query::<(&SimResource, &Transform)>();
        index
            .iter()
            .filter_map(|(id, e)| nodes.get(e).filter(|(n, _)| n.kind == kind && n.open_to(owner)).map(|(_, t)| (id, t.position)))
            // On foot, only what it can walk to: not a node across the sea or the river.
            .filter(|(_, at)| afloat || super::reach::walkable(world, here, *at))
            .collect()
    };
    let nearest_to = |p: Vec3| candidates.iter().copied().min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)).then(a.0.cmp(&b.0)));
    let near = nearest_to(was).filter(|(_, at)| at.distance(was) <= NEXT_NODE_RADIUS);
    let next = near.or_else(|| {
        let resource = world.query::<&Worker>().get(unit)?.carrying.map(|(r, _)| r);
        let home = resource.and_then(|r| nearest_drop_off(world, owner, r, was, afloat)).map(|(_, c, _)| c).unwrap_or(was);
        // Farther out, on foot, only in its owner's own regions: not into a rival's base, where it
        // would be cut down (the owner's limit on the design document's rule, 2026-12-08).
        let regions = world.get_resource::<super::region::Regions>();
        let held = |at: Vec3| afloat || regions.as_ref().is_none_or(|r| r.at(Vec2::new(at.x, at.z)).is_some_and(|id| r.get(id).owner == Some(owner)));
        candidates.iter().copied().filter(|(_, at)| held(*at)).min_by(|a, b| a.1.distance(home).total_cmp(&b.1.distance(home)).then(a.0.cmp(&b.0)))
    });
    match next {
        Some((id, _)) => go_to_node(world, unit, id),
        None => set_task(world, unit, Task::Idle),
    }
}

/// [`next_node`], for the tests.
#[cfg(test)]
pub(super) fn next_node_for_test(world: &mut World, unit: Entity) {
    next_node(world, unit);
}

fn head_for_drop_off(world: &mut World, unit: Entity) {
    let Some((owner, resource, _)) = load_of(world, unit) else { return };
    let from = position(world, unit);
    if let Some((_, centre, building)) = nearest_drop_off(world, owner, resource, from, super::combat::afloat(world, unit)) {
        walk(world, unit, building.stand_spot(centre, from));
    }
}

/// The owner's nearest finished building that accepts `resource`, by footprint edge distance, ties
/// by id — for a boat (`afloat`), only one on the shore. A building still going up takes nothing.
fn nearest_drop_off(world: &World, owner: PlayerId, resource: Resource, from: Vec3, afloat: bool) -> Option<(SimId, Vec3, SimBuilding)> {
    let index = world.get_resource::<SimIndex>()?;
    let data = world.get_resource::<crate::data::GameData>()?;
    let reached = |b: &SimBuilding| !afloat || data.buildings.get(&b.kind).is_some_and(|d| d.shore);
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let sites = world.query::<&Construction>();
    index
        .iter()
        .filter(|(_, e)| sites.get(*e).is_none())
        .filter_map(|(id, e)| buildings.get(e).map(|(b, t)| (id, t.position, b.clone())))
        .filter(|(_, _, b)| b.owner == owner && b.accepts.contains(&resource) && reached(b))
        .min_by(|a, b| a.2.distance_to(a.1, from).total_cmp(&b.2.distance_to(b.1, from)).then(a.0.cmp(&b.0)))
}

/// Where a node stands and its radius.
fn node_spot(world: &World, node: SimId) -> Option<(Vec3, f32)> {
    let entity = world.get_resource::<SimIndex>()?.entity(node)?;
    world.query::<(&SimResource, &Transform)>().get(entity).map(|(n, t)| (t.position, n.radius))
}

/// How far beyond a node's edge a worker stands to work it, metres.
const WORK_GAP: f32 = 0.5;
/// How far inside its open cell the work spot stays, metres: past the cell's near edge or corner.
const INSIDE: f32 = 0.15;

/// Where to stand to work a node. A node that blocks paths sits on an obstacle cell, often with
/// more nodes around it (a forest): the worker walks to the open cell beside it nearest the worker
/// — side or corner: preferring side cells crowded a bush's few of them — and stands at that cell's
/// edge toward the node, not its centre (playtest, 2026-11-30: villagers picked berries four metres
/// off the bush). A node that does not block (a deer) is walked up to, on the
/// worker's side.
fn node_approach(world: &World, unit: Entity, node: SimId) -> Option<Vec3> {
    let (at, radius) = node_spot(world, node)?;
    let (blocks, field) = world.get_resource::<SimIndex>()?.entity(node).and_then(|e| world.query::<&SimResource>().get(e).map(|n| (n.blocks, n.farm.is_some())))?;
    let from = position(world, unit);
    if field {
        // A farmer works standing in its field, a little off the middle on its own side.
        let dir = Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z);
        return Some(Vec3::new(at.x, 0.0, at.z) + dir * (radius * 0.25));
    }
    if !blocks {
        let dir = Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z);
        return Some(at + dir * (radius + 0.4));
    }
    let grid = world.get_resource::<gizmo::ai::NavGrid>()?;
    let cell = grid.world_to_grid(at);
    let (offset, open) = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)]
        .iter()
        .map(|&(dx, dz)| ((dx, dz), gizmo::ai::pathfinding::GridPos::new(cell.x + dx, cell.y, cell.z + dz)))
        .filter(|(_, c)| grid.is_walkable(*c))
        .map(|(d, c)| (d, grid.grid_to_world(c)))
        // Nearest the worker; ties broken by position, which is the same everywhere.
        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)).then(a.1.x.total_cmp(&b.1.x)).then(a.1.z.total_cmp(&b.1.z)))?;
    // From the node's centre toward the open cell: just past the node's edge, but inside the cell —
    // its near edge is half a cell off for a side cell, its corner √2 times that for a corner one.
    let away = Vec3::new(open.x - at.x, 0.0, open.z - at.z).normalize_or_zero();
    let near_side = crate::grid::CELL_SIZE * 0.5 * if offset.0 != 0 && offset.1 != 0 { std::f32::consts::SQRT_2 } else { 1.0 };
    let reach = (radius + WORK_GAP).max(near_side + INSIDE);
    Some(Vec3::new(at.x, 0.0, at.z) + away * reach)
}

/// The tags of `unit`'s kind, from its data.
fn unit_tags(world: &World, unit: Entity) -> Option<Vec<String>> {
    let kind = world.query::<&SimUnit>().get(unit)?.kind.clone();
    Some(world.get_resource::<crate::data::GameData>()?.unit(&kind)?.tags.clone())
}

fn load_of(world: &World, unit: Entity) -> Option<(PlayerId, Resource, u64)> {
    let owner = world.query::<&SimUnit>().get(unit)?.owner;
    let (resource, load) = world.query::<&Worker>().get(unit)?.carrying?;
    (load > 0).then_some((owner, resource, load))
}
