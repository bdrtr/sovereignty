//! Bringing what is on the map up to new data (`sim::replace_data`, the live reload of `data/`).
//!
//! Some of a unit's or a node's numbers are copied from the data when it appears: a unit's walking
//! speed (times its owner's technologies), road affinity, load, a cart's haul and loading time, its
//! hit points; a node's gather rate and what it holds. Everything else is read from the data when
//! used. A new file reaches the copies here, so a balance change shows on the units and nodes
//! already in the match, not only on the next ones. Hit points keep their share of the most; what
//! a node holds keeps its share of its kind's amount.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::economy::{per_step, MICRO};
use super::haul::Hauler;
use super::health::Health;
use super::resource::SimResource;
use super::unit::SimUnit;
use super::worker::Worker;
use crate::data::GameData;

/// What [`refresh`] changed: units brought up to date, units whose kind is gone, nodes.
pub(super) struct Refreshed {
    pub units: usize,
    pub orphaned: usize,
    pub nodes: usize,
}

/// Brings every unit and node up to the data in the world, `old` being the data it replaced.
pub(super) fn refresh(world: &mut World, old: Option<&GameData>) -> Refreshed {
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return Refreshed {
            units: 0,
            orphaned: 0,
            nodes: 0,
        };
    };
    let units: Vec<(Entity, SimUnit)> = world
        .query::<(Entity, &SimUnit)>()
        .iter()
        .map(|(e, u)| (e, u.clone()))
        .collect();
    let (mut updated, mut orphaned) = (0, 0);
    for (e, unit) in units {
        let Some(def) = data.unit(&unit.kind) else {
            orphaned += 1;
            continue;
        };
        let speed =
            super::modifiers::unit_speed(world, unit.owner, &unit.kind).unwrap_or(def.speed);
        let bonus = super::modifiers::road_bonus(world, unit.owner, &unit.kind);
        if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
            agent.max_speed = speed;
            agent.road_affinity = def.road_affinity.unwrap_or(1.0);
            agent.road_bonus = bonus;
        }
        if let (Some(carry), Some(mut w)) = (def.carry, world.query_mut::<&mut Worker>().get_mut(e))
        {
            w.capacity = u64::from(carry) * MICRO;
        }
        if let (Some(haul), Some(mut h)) = (def.haul, world.query_mut::<&mut Hauler>().get_mut(e)) {
            let fresh = Hauler::new(
                haul,
                def.load_time.unwrap_or(0.0),
                def.unload_time.unwrap_or(0.0),
            );
            h.capacity = fresh.capacity;
            h.load_steps = fresh.load_steps;
            h.unload_steps = fresh.unload_steps;
        }
        let max = super::modifiers::max_hp(world, unit.owner, &unit.kind).unwrap_or(def.hp);
        if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(e) {
            let share = h.hp / h.max.max(1.0);
            h.max = max;
            h.hp = max * share;
        }
        updated += 1;
    }
    let mut nodes = 0;
    for mut node in world.query_mut::<&mut SimResource>().iter_mut() {
        let Some(def) = data.resources.get(&node.kind) else {
            continue;
        };
        node.rate = per_step(def.rate);
        if let Some(before) = old
            .and_then(|o| o.resources.get(&node.kind))
            .map(|d| d.amount)
            .filter(|&a| a > 0 && a != def.amount)
        {
            node.remaining =
                (u128::from(node.remaining) * u128::from(def.amount) / u128::from(before)) as u64;
        }
        nodes += 1;
    }
    Refreshed {
        units: updated,
        orphaned,
        nodes,
    }
}
