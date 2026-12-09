//! Villagers' work. A [`Worker`] gathers ([`super::gather`]) and builds ([`super::construction`]),
//! one job at a time: its [`Task`] says which. This module runs every worker's task each step, in
//! [`SimId`] order (so two workers reaching for the same thing on the same step resolve the same way
//! on every machine), and holds what the jobs share: where a worker stands, walking it, stopping it.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::economy::MICRO;
use super::ids::{SimId, SimIndex};
use super::unit::{SimUnit, ARRIVAL_SLACK};
use super::{construction, gather, PlayerId};
use crate::data::Resource;

/// How far from the spot it was sent to a worker counts as there, metres: as far short as the
/// pathfinder stops a unit in a crowd ([`ARRIVAL_SLACK`]), plus room for neighbours pushing it
/// about. Less, and a worker the pathfinder called arrived waits short of its node or door for ever.
pub(super) const AT_SPOT: f32 = ARRIVAL_SLACK + 0.4;

/// What a worker is doing.
#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    Idle,
    /// Walking to a node.
    ToNode(SimId),
    /// Working a node.
    Gathering(SimId),
    /// Carrying a load to a drop-off; then back to `node`, if it still stands.
    ToDrop {
        node: Option<SimId>,
    },
    /// Raising a building: walking to it, then working on it.
    Build(SimId),
}

/// A unit that gathers and builds (villagers).
#[derive(Clone, Debug)]
pub struct Worker {
    /// What it carries at most, micro-units.
    pub capacity: u64,
    /// What it carries now. A new job does not empty its hands.
    pub carrying: Option<(Resource, u64)>,
    pub task: Task,
    /// The last node it worked: its kind and where it stood, for finding the next.
    pub(super) last_node: Option<(String, Vec3)>,
}
gizmo::core::impl_component!(Worker);

impl Worker {
    /// A worker that carries `carry` whole units.
    pub fn new(carry: u32) -> Self {
        Self {
            capacity: u64::from(carry) * MICRO,
            carrying: None,
            task: Task::Idle,
            last_node: None,
        }
    }

    /// Whether it has nothing to do.
    pub fn is_idle(&self) -> bool {
        self.task == Task::Idle
    }
}

/// One step of every worker's task.
pub(super) fn step(world: &mut World) {
    let workers: Vec<Entity> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let workers = world.query::<&Worker>();
        index
            .iter()
            .filter(|(_, e)| workers.get(*e).is_some())
            .map(|(_, e)| e)
            .collect()
    };
    for unit in workers {
        let Some(task) = world.query::<&Worker>().get(unit).map(|w| w.task.clone()) else {
            continue;
        };
        match task {
            Task::Idle => {}
            Task::ToNode(node) => gather::to_node(world, unit, node),
            Task::Gathering(node) => gather::gathering(world, unit, node),
            Task::ToDrop { node } => gather::to_drop(world, unit, node),
            Task::Build(site) => construction::approach(world, unit, site),
        }
    }
}

/// A new order replaces a worker's job (it keeps what it carries).
pub(super) fn drop_task(world: &mut World, unit: Entity) {
    set_task(world, unit, Task::Idle);
}

/// `player`'s workers with nothing to do — no task and not walking anywhere — in id order.
pub fn idle(world: &World, player: PlayerId) -> Vec<SimId> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let units = world.query::<&SimUnit>();
    let workers = world.query::<&Worker>();
    let agents = world.query::<&NavAgent>();
    index
        .iter()
        .filter(|(_, e)| {
            workers.get(*e).is_some_and(Worker::is_idle)
                && units.get(*e).is_some_and(|u| u.owner == player)
                && agents.get(*e).is_none_or(|a| a.target.is_none())
        })
        .map(|(id, _)| id)
        .collect()
}

/// How many of `player`'s workers are [`idle`] (the idle-villager count).
pub fn idle_count(world: &World, player: PlayerId) -> usize {
    idle(world, player).len()
}

pub(super) fn position(world: &World, unit: Entity) -> Vec3 {
    world
        .query::<&Transform>()
        .get(unit)
        .map_or(Vec3::ZERO, |t| t.position)
}

/// Changes a worker's task, noting the change at `debug`.
pub(super) fn set_task(world: &mut World, unit: Entity, task: Task) {
    let id = world.query::<&SimUnit>().get(unit).map(|u| u.id.0);
    let at = position(world, unit);
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut w) = world.query_mut::<&mut Worker>().get_mut(unit) {
        if w.task != task {
            tracing::debug!(step, unit = ?id, from = ?w.task, to = ?task, x = at.x, z = at.z, "worker");
        }
        w.task = task;
    }
}

/// Sends the worker to `to` — a boat to the open water nearest it.
pub(super) fn walk(world: &mut World, unit: Entity, to: Vec3) {
    let Some(who) = world.query::<&NavAgent>().get(unit).map(|a| a.mover()) else {
        return;
    };
    let to = if who.travel == gizmo::ai::Travel::Land {
        to
    } else {
        super::march::nearest_open(world, who, to)
    };
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.set_target(to);
    }
}

pub(super) fn stop(world: &mut World, unit: Entity) {
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.clear_target();
    }
}

/// Whether the unit has stopped walking (it arrived, or was never sent).
pub(super) fn standing(world: &World, unit: Entity) -> bool {
    world
        .query::<&NavAgent>()
        .get(unit)
        .is_none_or(|a| a.target.is_none())
}
