//! Gathering: a villager walks to a node, takes from it at the node's rate until its hands are
//! full or the node is empty, carries the load to the nearest building that accepts it, and goes
//! back (design document, section 2).
//!
//! When a node runs out the gatherer finds the next one itself: the nearest of the same kind within
//! [`NEXT_NODE_RADIUS`] of the old one, else the one of that kind nearest its drop-off. Gatherers
//! are worked in [`SimId`] order and every "nearest" breaks ties by id, so two gatherers reaching
//! for the last wood of a tree on the same step resolve the same way on every machine.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::economy::{Stocks, MICRO};
use super::ids::{SimId, SimIndex};
use super::resource::{self, SimResource};
use super::unit::{SimUnit, ARRIVAL_SLACK};
use super::PlayerId;
use crate::data::Resource;

/// How far outside a drop-off's footprint a gatherer is sent to stand, metres.
const DROP_STAND_OFF: f32 = 0.6;
/// How far from the spot it was sent to a gatherer counts as there, metres: as far short as the
/// pathfinder stops a unit ([`ARRIVAL_SLACK`]), plus room for neighbours pushing it about. Less,
/// and a gatherer the pathfinder called arrived waits short of its node or door for ever.
const AT_SPOT: f32 = ARRIVAL_SLACK + 0.4;
/// Where a gatherer looks for the next node of the same kind when one runs out, metres
/// (design document, section 2: "8 m içindeki aynı tür kaynağa geçer").
pub const NEXT_NODE_RADIUS: f32 = 8.0;

/// What a gatherer is doing.
#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    Idle,
    /// Walking to a node.
    ToNode(SimId),
    /// Working a node.
    Gathering(SimId),
    /// Carrying a load to a drop-off; then back to `node`, if it still stands.
    ToDrop { node: Option<SimId> },
}

/// A unit that gathers (villagers).
#[derive(Clone, Debug)]
pub struct Gatherer {
    /// What it carries at most, micro-units.
    pub capacity: u64,
    /// What it carries now.
    pub carrying: Option<(Resource, u64)>,
    pub task: Task,
    /// The last node it worked: its kind and where it stood, for finding the next.
    last_node: Option<(String, Vec3)>,
}
gizmo::core::impl_component!(Gatherer);

impl Gatherer {
    /// A gatherer that carries `carry` whole units.
    pub fn new(carry: u32) -> Self {
        Self { capacity: u64::from(carry) * MICRO, carrying: None, task: Task::Idle, last_node: None }
    }

    /// Whether it has nothing to do.
    pub fn is_idle(&self) -> bool {
        self.task == Task::Idle
    }
}

/// Sends a gatherer to work `node`, walking there. Done by the `Gather` command.
pub(super) fn assign(world: &mut World, unit: Entity, node: SimId) {
    go_to_node(world, unit, node);
}

/// Walks a gatherer to `node` and remembers what it is going for: if the node is gone before the
/// gatherer gets there (another emptied it), it looks for the next of that kind around it.
fn go_to_node(world: &mut World, unit: Entity, node: SimId) {
    let Some(target) = node_approach(world, unit, node) else { return next_node(world, unit) };
    let kind = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(node))
        .and_then(|e| world.query::<(&SimResource, &Transform)>().get(e).map(|(n, t)| (n.kind.clone(), t.position)));
    if let (Some(kind), Some(mut g)) = (kind, world.query_mut::<&mut Gatherer>().get_mut(unit)) {
        g.last_node = Some(kind);
    }
    set_task(world, unit, Task::ToNode(node));
    walk(world, unit, target);
}

/// One step of every gatherer's work.
pub(super) fn step(world: &mut World) {
    let gatherers: Vec<Entity> = {
        let Some(index) = world.get_resource::<SimIndex>() else { return };
        let gatherers = world.query::<&Gatherer>();
        index.iter().filter(|(_, e)| gatherers.get(*e).is_some()).map(|(_, e)| e).collect()
    };
    for unit in gatherers {
        let Some(task) = world.query::<&Gatherer>().get(unit).map(|g| g.task.clone()) else { continue };
        match task {
            Task::Idle => {}
            Task::ToNode(node) => to_node(world, unit, node),
            Task::Gathering(node) => gathering(world, unit, node),
            Task::ToDrop { node } => to_drop(world, unit, node),
        }
    }
}

fn to_node(world: &mut World, unit: Entity, node: SimId) {
    let Some(spot) = node_approach(world, unit, node) else { return next_node(world, unit) };
    if position(world, unit).distance(spot) <= AT_SPOT {
        set_task(world, unit, Task::Gathering(node));
        stop(world, unit);
    }
}

fn gathering(world: &mut World, unit: Entity, node: SimId) {
    let Some(entity) = world.get_resource::<SimIndex>().and_then(|i| i.entity(node)) else { return next_node(world, unit) };
    let Some((resource, rate, kind, at)) = world
        .query::<(&SimResource, &Transform)>()
        .get(entity)
        .map(|(n, t)| (n.resource, n.rate, n.kind.clone(), t.position))
    else {
        return next_node(world, unit);
    };
    let (capacity, carried) = {
        let Some(g) = world.query::<&Gatherer>().get(unit).map(|g| (g.capacity, g.carrying)) else { return };
        // A load of another resource is dropped where the gatherer stands.
        (g.0, g.1.filter(|(r, _)| *r == resource).map_or(0, |(_, m)| m))
    };
    let taken = resource::take(world, entity, rate.min(capacity - carried));
    let full = carried + taken >= capacity;
    let emptied = world.live(entity).is_none();
    if let Some(mut g) = world.query_mut::<&mut Gatherer>().get_mut(unit) {
        g.carrying = Some((resource, carried + taken));
        g.last_node = Some((kind, at));
    }
    if full || emptied {
        set_task(world, unit, Task::ToDrop { node: (!emptied).then_some(node) });
        head_for_drop_off(world, unit);
    }
}

fn to_drop(world: &mut World, unit: Entity, node: Option<SimId>) {
    let Some((owner, resource, load)) = load_of(world, unit) else {
        // Nothing to unload: straight back to work.
        return resume(world, unit, node);
    };
    let Some((_, centre, building)) = nearest_drop_off(world, owner, resource, position(world, unit)) else {
        tracing::debug!(owner = owner.0, ?resource, "no building accepts this load; the gatherer waits");
        return set_task(world, unit, Task::Idle);
    };
    if building.distance_to(centre, position(world, unit)) <= DROP_STAND_OFF + AT_SPOT {
        if let Some(mut stocks) = world.get_resource_mut::<Stocks>() {
            stocks.0.entry(owner).or_default().add(resource, load);
        }
        if let Some(mut g) = world.query_mut::<&mut Gatherer>().get_mut(unit) {
            g.carrying = None;
        }
        resume(world, unit, node);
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
/// else the one of that kind nearest the gatherer's drop-off; else nothing to do.
fn next_node(world: &mut World, unit: Entity) {
    let Some((kind, was)) = world.query::<&Gatherer>().get(unit).and_then(|g| g.last_node.clone()) else {
        return set_task(world, unit, Task::Idle);
    };
    let candidates: Vec<(SimId, Vec3)> = {
        let Some(index) = world.get_resource::<SimIndex>() else { return };
        let nodes = world.query::<(&SimResource, &Transform)>();
        index.iter().filter_map(|(id, e)| nodes.get(e).filter(|(n, _)| n.kind == kind).map(|(_, t)| (id, t.position))).collect()
    };
    let nearest_to = |p: Vec3| candidates.iter().copied().min_by(|a, b| a.1.distance(p).total_cmp(&b.1.distance(p)).then(a.0.cmp(&b.0)));
    let near = nearest_to(was).filter(|(_, at)| at.distance(was) <= NEXT_NODE_RADIUS);
    let next = near.or_else(|| {
        let owner = world.query::<&SimUnit>().get(unit)?.owner;
        let resource = world.query::<&Gatherer>().get(unit)?.carrying.map(|(r, _)| r);
        let home = resource.and_then(|r| nearest_drop_off(world, owner, r, was)).map(|(_, c, _)| c).unwrap_or(was);
        nearest_to(home)
    });
    match next {
        Some((id, _)) => go_to_node(world, unit, id),
        None => set_task(world, unit, Task::Idle),
    }
}

fn head_for_drop_off(world: &mut World, unit: Entity) {
    let Some((owner, resource, _)) = load_of(world, unit) else { return };
    let from = position(world, unit);
    if let Some((_, centre, building)) = nearest_drop_off(world, owner, resource, from) {
        // The nearest point of the footprint, stepped out of it.
        let half = building.footprint * 0.5 + Vec2::splat(DROP_STAND_OFF);
        let local = Vec2::new(from.x - centre.x, from.z - centre.z).clamp(-half, half);
        walk(world, unit, Vec3::new(centre.x + local.x, 0.0, centre.z + local.y));
    }
}

/// The owner's nearest building that accepts `resource`, by footprint edge distance, ties by id.
fn nearest_drop_off(world: &World, owner: PlayerId, resource: Resource, from: Vec3) -> Option<(SimId, Vec3, SimBuilding)> {
    let index = world.get_resource::<SimIndex>()?;
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| buildings.get(e).map(|(b, t)| (id, t.position, b.clone())))
        .filter(|(_, _, b)| b.owner == owner && b.accepts.contains(&resource))
        .min_by(|a, b| a.2.distance_to(a.1, from).total_cmp(&b.2.distance_to(b.1, from)).then(a.0.cmp(&b.0)))
}

/// Where a node stands and its radius.
fn node_spot(world: &World, node: SimId) -> Option<(Vec3, f32)> {
    let entity = world.get_resource::<SimIndex>()?.entity(node)?;
    world.query::<(&SimResource, &Transform)>().get(entity).map(|(n, t)| (t.position, n.radius))
}

/// Where to stand to work a node. A node that blocks paths sits on an obstacle cell, often with
/// more nodes around it (a forest): the gatherer walks to the walkable cell next to it that is
/// nearest the gatherer. A node that does not block (a deer) is walked up to, on the gatherer's side.
fn node_approach(world: &World, unit: Entity, node: SimId) -> Option<Vec3> {
    let (at, radius) = node_spot(world, node)?;
    let blocks = world.get_resource::<SimIndex>()?.entity(node).and_then(|e| world.query::<&SimResource>().get(e).map(|n| n.blocks))?;
    let from = position(world, unit);
    if !blocks {
        let dir = Vec3::new(from.x - at.x, 0.0, from.z - at.z).normalize_or(Vec3::Z);
        return Some(at + dir * (radius + 0.4));
    }
    let grid = world.get_resource::<gizmo::ai::NavGrid>()?;
    let cell = grid.world_to_grid(at);
    let neighbours = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
    neighbours
        .iter()
        .map(|(dx, dz)| gizmo::ai::pathfinding::GridPos::new(cell.x + dx, cell.y, cell.z + dz))
        .filter(|c| grid.is_walkable(*c))
        .map(|c| grid.grid_to_world(c))
        // Nearest the gatherer; ties broken by position, which is the same everywhere.
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)).then(a.x.total_cmp(&b.x)).then(a.z.total_cmp(&b.z)))
        .map(|c| Vec3::new(c.x, 0.0, c.z))
}

fn load_of(world: &World, unit: Entity) -> Option<(PlayerId, Resource, u64)> {
    let owner = world.query::<&SimUnit>().get(unit)?.owner;
    let (resource, load) = world.query::<&Gatherer>().get(unit)?.carrying?;
    (load > 0).then_some((owner, resource, load))
}

fn position(world: &World, unit: Entity) -> Vec3 {
    world.query::<&Transform>().get(unit).map_or(Vec3::ZERO, |t| t.position)
}

fn set_task(world: &mut World, unit: Entity, task: Task) {
    let id = world.query::<&SimUnit>().get(unit).map(|u| u.id.0);
    let at = position(world, unit);
    let step = world.get_resource::<super::SimClock>().map_or(0, |c| c.step);
    if let Some(mut g) = world.query_mut::<&mut Gatherer>().get_mut(unit) {
        if g.task != task {
            tracing::debug!(step, unit = ?id, from = ?g.task, to = ?task, x = at.x, z = at.z, "gatherer");
        }
        g.task = task;
    }
}

fn walk(world: &mut World, unit: Entity, to: Vec3) {
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.set_target(to);
    }
}

fn stop(world: &mut World, unit: Entity) {
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.clear_target();
    }
}

/// How many of `player`'s gatherers have nothing to do: no task and not walking anywhere (the
/// idle-villager count).
pub fn idle_count(world: &World, player: PlayerId) -> usize {
    let units = world.query::<&SimUnit>();
    let agents = world.query::<&NavAgent>();
    world
        .query::<(Entity, &Gatherer)>()
        .iter()
        .filter(|(e, g)| g.is_idle() && units.get(*e).is_some_and(|u| u.owner == player) && agents.get(*e).is_none_or(|a| a.target.is_none()))
        .count()
}
