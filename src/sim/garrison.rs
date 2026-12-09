//! Sheltering in a building (design document, section 4: the town center takes in ten villagers,
//! the castle twenty units). A unit ordered into one of its owner's finished buildings that has
//! room for its kind walks there and, at its wall, leaves the map: it is kept in the building's
//! [`Garrison`] — its id, kind and hit points — still counted in its owner's population, out of
//! every fight. Released, or when the building falls, each comes out at the door under the same
//! id and stands there.
//!
//! A ship's hold is a [`Garrison`] too, on the ship ([`super::transport`] boards and lands it): what
//! counts the units inside counts those aboard.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::SimBuilding;
use super::construction::Construction;
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::{combat, worker, Health, PlayerId};
use crate::data::GameData;

/// How near the footprint's edge a unit steps inside, metres.
const ENTER_REACH: f32 = 1.5;

/// A unit inside a building: what it needs to come out as itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheltered {
    pub id: SimId,
    pub kind: String,
    pub hp: f32,
}

/// The units inside a building or aboard a ship, in the order they went in (a component on those
/// with any).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Garrison(pub Vec<Sheltered>);
gizmo::core::impl_component!(Garrison);

impl Garrison {
    pub(super) fn hash_into(&self, h: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        for s in &self.0 {
            (s.id, &s.kind, s.hp.to_bits()).hash(h);
        }
    }
}

/// On its way into `building` (a component on the units going in).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Entering {
    pub building: SimId,
}
gizmo::core::impl_component!(Entering);

/// Whether a building of `building` kind takes a unit of `unit` kind in.
pub fn takes(data: &GameData, building: &str, unit: &str) -> bool {
    let Some(shelter) = data
        .buildings
        .get(building)
        .and_then(|b| b.shelter.as_ref())
    else {
        return false;
    };
    data.unit(unit)
        .is_some_and(|u| u.tags.iter().any(|t| shelter.takes.contains(t)))
}

/// How many are inside `holder` — a building, or a ship — and how many it holds; `None` for one
/// that holds nobody.
pub fn filled(world: &World, holder: Entity) -> Option<(u32, u32)> {
    let data = world.get_resource::<GameData>()?;
    let capacity = match world.query::<&SimBuilding>().get(holder) {
        Some(b) => data.buildings.get(&b.kind)?.shelter.as_ref()?.capacity,
        None => {
            data.unit(&world.query::<&SimUnit>().get(holder)?.kind)?
                .hold
                .as_ref()?
                .capacity
        }
    };
    let inside = world
        .query::<&Garrison>()
        .get(holder)
        .map_or(0, |g| g.0.len() as u32);
    Some((inside, capacity))
}

/// Every unit of `player`'s inside a building or aboard a ship.
pub fn held(world: &World, player: PlayerId) -> Vec<Sheltered> {
    let (buildings, units) = (world.query::<&SimBuilding>(), world.query::<&SimUnit>());
    let owner = |e: Entity| {
        buildings
            .get(e)
            .map(|b| b.owner)
            .or_else(|| units.get(e).map(|u| u.owner))
    };
    world
        .query::<(Entity, &Garrison)>()
        .iter()
        .filter(|(e, _)| owner(*e) == Some(player))
        .flat_map(|(_, g)| g.0.iter().cloned())
        .collect()
}

/// The ids of every unit sheltering anywhere.
pub fn sheltered(world: &World) -> std::collections::BTreeSet<SimId> {
    world
        .query::<&Garrison>()
        .iter()
        .flat_map(|g| g.0.iter().map(|s| s.id))
        .collect()
}

/// The population `player`'s sheltered units, and those aboard ships, take: they are still theirs.
pub fn population(world: &World, player: PlayerId, data: &GameData) -> u32 {
    let modifiers = world.get_resource::<super::Modifiers>();
    held(world, player)
        .iter()
        .filter_map(|s| {
            data.unit(&s.kind)
                .map(|d| super::modifiers::pop_of(modifiers.as_deref(), player, d))
        })
        .sum()
}

/// `player`'s `units` that `building` takes set off into it; the rest are left as they were.
pub(super) fn order(world: &mut World, player: PlayerId, units: &[Entity], building: SimId) {
    let Some(target) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(building))
    else {
        return;
    };
    let Some(b) = world
        .query::<&SimBuilding>()
        .get(target)
        .filter(|b| b.owner == player)
        .cloned()
    else {
        return;
    };
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return;
    };
    let at = world
        .query::<&Transform>()
        .get(target)
        .map_or(Vec3::ZERO, |t| t.position);
    for &e in units {
        let Some(kind) = world.query::<&SimUnit>().get(e).map(|u| u.kind.clone()) else {
            continue;
        };
        if !takes(&data, &b.kind, &kind) {
            continue;
        }
        worker::drop_task(world, e);
        combat::disengage(world, e);
        world.add_component(e, Entering { building });
        if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
            agent.set_target(Vec3::new(at.x, 0.0, at.z));
        }
    }
}

/// `unit` is no longer going in (another order came).
pub(super) fn forget(world: &mut World, unit: Entity) {
    if world.query::<&Entering>().get(unit).is_some() {
        world.remove_component::<Entering>(unit);
    }
}

/// One step of the units going in, in id order: at the wall each steps inside if there is room;
/// one whose building is gone, someone else's, not finished or full stops where it is.
pub(super) fn step(world: &mut World) {
    let going: Vec<(SimId, Entity, SimId)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let entering = world.query::<&Entering>();
        index
            .iter()
            .filter_map(|(id, e)| entering.get(e).map(|g| (id, e, g.building)))
            .collect()
    };
    for (id, unit, building) in going {
        let target = world
            .get_resource::<SimIndex>()
            .and_then(|i| i.entity(building));
        let owner = world.query::<&SimUnit>().get(unit).map(|u| u.owner);
        let ready = target.filter(|&t| {
            world.query::<&Construction>().get(t).is_none()
                && world
                    .query::<&SimBuilding>()
                    .get(t)
                    .is_some_and(|b| Some(b.owner) == owner)
        });
        let room = ready
            .and_then(|t| filled(world, t))
            .is_some_and(|(inside, capacity)| inside < capacity);
        let (Some(target), true) = (ready, room) else {
            forget(world, unit);
            worker::stop(world, unit);
            continue;
        };
        let (Some((b, centre)), Some(at)) = (
            world
                .query::<(&SimBuilding, &Transform)>()
                .get(target)
                .map(|(b, t)| (b.clone(), t.position)),
            world.query::<&Transform>().get(unit).map(|t| t.position),
        ) else {
            continue;
        };
        if b.distance_to(centre, at) <= ENTER_REACH {
            enter(world, id, unit, target);
        } else if world
            .query::<&NavAgent>()
            .get(unit)
            .is_some_and(|a| a.target.is_none())
        {
            // Held back by a crowd: set off again.
            worker::walk(world, unit, centre);
        }
    }
}

/// `unit` (`id`) leaves the map into `holder`'s [`Garrison`] — a building's, or a ship's hold.
pub(super) fn enter(world: &mut World, id: SimId, unit: Entity, holder: Entity) {
    let Some(kind) = world.query::<&SimUnit>().get(unit).map(|u| u.kind.clone()) else {
        return;
    };
    let hp = world.query::<&Health>().get(unit).map_or(1.0, |h| h.hp);
    if world.query::<&Garrison>().get(holder).is_none() {
        world.add_component(holder, Garrison::default());
    }
    if let Some(mut g) = world.query_mut::<&mut Garrison>().get_mut(holder) {
        g.0.push(Sheltered {
            id,
            kind: kind.clone(),
            hp,
        });
    }
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup")
        .remove(id);
    if let Some(e) = world.live(unit) {
        world.despawn(e);
    }
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(step, unit = id.0, %kind, "unit sheltered");
}

/// Everyone inside `building` comes out at its door, in the order they went in.
pub(super) fn release(world: &mut World, building: Entity) {
    let Some(inside) = world
        .query_mut::<&mut Garrison>()
        .get_mut(building)
        .map(|mut g| std::mem::take(&mut g.0))
    else {
        return;
    };
    let Some(owner) = world.query::<&SimBuilding>().get(building).map(|b| b.owner) else {
        return;
    };
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return;
    };
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    for (k, s) in inside.into_iter().enumerate() {
        let Some(def) = data.unit(&s.kind) else {
            continue;
        };
        let at = super::production::door(world, building, None, k as u32);
        let e = super::unit::respawn(world, def, owner, at, s.id);
        if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(e) {
            h.hp = s.hp.min(h.max);
        }
        tracing::debug!(step, unit = s.id.0, kind = %s.kind, "unit came out");
    }
}
