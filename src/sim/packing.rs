//! Buildings packed up and set up elsewhere (design document, section 6: the Mongols' house,
//! barracks, stable, archery range and war camp). Packing takes the nation's `pack_time`, the
//! building standing useless meanwhile; then it leaves the ground and its owner has a packed
//! building — a unit, the nation's `packs.unit` — bearing the share of hit points it had. Sent to a
//! spot, it walks there and goes down as a foundation that raises itself in `setup_time`, no worker
//! needed, at the share it bore.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::{self, Blocked, SimBuilding};
use super::clock::HZ;
use super::construction::Construction;
use super::economy::MICRO;
use super::health::Health;
use super::ids::{SimId, SimIndex};
use super::production::ProductionQueue;
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::GameData;

/// A building being packed up (a component): it is gone at step `until`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Packing {
    pub until: u64,
}
gizmo::core::impl_component!(Packing);

/// A packed building (a component of the unit that carries it): its kind, and where it is to be
/// set up, if it has been sent.
#[derive(Clone, Debug, PartialEq)]
pub struct Packed {
    pub building: String,
    pub to: Option<Vec2>,
}
gizmo::core::impl_component!(Packed);

/// A foundation that raises itself (a component): a packed building being set up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SettingUp;
gizmo::core::impl_component!(SettingUp);

/// Why a building was not packed, or a packed one not sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not the player's, gone, or not something their nation packs.
    NotPackable,
    /// Still going up.
    NotBuilt,
    /// Training or researching something, or packing already.
    Busy,
}

/// One of the simulation's objects: its id and its entity here.
type Held = (SimId, Entity);

/// How far from its spot a packed building may stand to set itself up there, metres.
const AT_SPOT: f32 = 1.5;

/// Starts packing up `building`, one of `player`'s finished buildings their nation packs.
pub(super) fn pack(world: &mut World, player: PlayerId, building: SimId) -> Result<(), Refused> {
    let packs = super::nation::packs(world, player).ok_or(Refused::NotPackable)?;
    let e = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(building))
        .ok_or(Refused::NotPackable)?;
    let ours = world
        .query::<&SimBuilding>()
        .get(e)
        .is_some_and(|b| b.owner == player && packs.buildings.contains(&b.kind));
    if !ours {
        return Err(Refused::NotPackable);
    }
    if world.query::<&Construction>().get(e).is_some() {
        return Err(Refused::NotBuilt);
    }
    let busy = world
        .query::<&ProductionQueue>()
        .get(e)
        .is_some_and(|q| !q.items.is_empty());
    if busy || world.query::<&Packing>().get(e).is_some() {
        return Err(Refused::Busy);
    }
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let until = step + ((packs.pack_time * HZ as f32).round() as u64).max(1);
    world.add_component(e, Packing { until });
    Ok(())
}

/// Sends `unit`, one of `player`'s packed buildings, to be set up at world `(x, z)` `at`.
pub(super) fn send(
    world: &mut World,
    player: PlayerId,
    unit: SimId,
    at: Vec2,
) -> Result<(), Refused> {
    let e = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(unit))
        .ok_or(Refused::NotPackable)?;
    if !world
        .query::<&SimUnit>()
        .get(e)
        .is_some_and(|u| u.owner == player)
    {
        return Err(Refused::NotPackable);
    }
    match world.query_mut::<&mut Packed>().get_mut(e) {
        Some(mut packed) => packed.to = Some(at),
        None => return Err(Refused::NotPackable),
    }
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(e) {
        agent.set_target(Vec3::new(at.x, 0.0, at.y));
    }
    Ok(())
}

/// Whether `building` is being packed up (the HUD dims what it cannot do meanwhile).
pub fn packing(world: &World, building: Entity) -> bool {
    world.query::<&Packing>().get(building).is_some()
}

/// One step: buildings whose packing is done leave the ground; packed buildings at their spots go
/// down. In id order.
pub(super) fn step(world: &mut World) {
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let (done, arrived): (Vec<Held>, Vec<Held>) = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let packing = world.query::<&Packing>();
        let packed = world.query::<(&Packed, &Transform, &NavAgent)>();
        let done = index
            .iter()
            .filter(|(_, e)| packing.get(*e).is_some_and(|p| p.until <= step))
            .collect();
        let arrived = index
            .iter()
            .filter(|(_, e)| {
                packed.get(*e).is_some_and(|(p, t, agent)| {
                    p.to.is_some_and(|to| {
                        Vec2::new(t.position.x, t.position.z).distance(to) <= AT_SPOT
                            || agent.target.is_none()
                    })
                })
            })
            .collect();
        (done, arrived)
    };
    for (id, e) in done {
        pack_up(world, id, e);
    }
    for (id, e) in arrived {
        set_up(world, id, e);
    }
}

/// `building` leaves the ground and its packed self stands at its centre.
fn pack_up(world: &mut World, id: SimId, e: Entity) {
    let Some((b, centre)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(e)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    let Some(packs) = super::nation::packs(world, b.owner) else {
        return;
    };
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(&packs.unit).cloned())
    else {
        return;
    };
    let share = world
        .query::<&Health>()
        .get(e)
        .map_or(1.0, |h| h.hp / h.max.max(1.0));
    if let Some(cells) = world
        .get_resource::<gizmo::rts::PlacementGrid>()
        .map(|g| g.footprint_at(centre, cells_of(b.footprint)))
    {
        building::free_ground(world, &b, cells);
    }
    super::garrison::release(world, e);
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup")
        .remove(id);
    if let Some(e) = world.live(e) {
        world.despawn(e);
    }
    let cart = super::unit::spawn(world, &def, b.owner, centre);
    let Some(c) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(cart))
    else {
        return;
    };
    world.add_component(
        c,
        Packed {
            building: b.kind.clone(),
            to: None,
        },
    );
    if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(c) {
        h.hp = h.max * share;
    }
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    tracing::debug!(step, owner = b.owner.0, building = %b.kind, was = id.0, now = cart.0, share, "building packed up");
}

/// The packed building `unit` goes down at its spot, as a foundation raising itself; where the
/// ground is taken it stays packed, its owner told.
fn set_up(world: &mut World, id: SimId, unit: Entity) {
    let Some((kind, to, owner)) = world
        .query::<(&Packed, &SimUnit)>()
        .get(unit)
        .and_then(|(p, u)| Some((p.building.clone(), p.to?, u.owner)))
    else {
        return;
    };
    let Some(packs) = super::nation::packs(world, owner) else {
        return;
    };
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(&kind).cloned())
    else {
        return;
    };
    let share = world
        .query::<&Health>()
        .get(unit)
        .map_or(1.0, |h| h.hp / h.max.max(1.0));
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    if let Some(mut p) = world.query_mut::<&mut Packed>().get_mut(unit) {
        p.to = None;
    }
    // Stopped short of a spot it could not reach: it stays packed where it is.
    let at = world
        .query::<&Transform>()
        .get(unit)
        .map_or(Vec3::ZERO, |t| t.position);
    let reach = AT_SPOT
        + def
            .footprint
            .map_or(0.0, |(w, d)| Vec2::new(w, d).length() * 0.5);
    if Vec2::new(at.x, at.z).distance(to) > reach {
        tracing::debug!(step, owner = owner.0, building = %kind, unit = id.0, "packed building stopped short of its spot");
        return;
    }
    let (site, e) = match building::spawn(world, &def, owner, Vec3::new(to.x, 0.0, to.y)) {
        Ok(placed) => placed,
        Err(Blocked::Taken | Blocked::NoFootprint) => {
            tracing::debug!(step, owner = owner.0, building = %kind, unit = id.0, "packed building's spot is taken");
            super::notice::tell(world, owner, super::NoticeKind::PlaceTaken);
            return;
        }
    };
    world
        .get_resource_mut::<SimIndex>()
        .expect("sim::setup")
        .remove(id);
    if let Some(u) = world.live(unit) {
        world.despawn(u);
    }
    let work_total = ((packs.setup_time * HZ as f32).round() as u64).max(1) * MICRO;
    world.add_component(
        e,
        Construction {
            work_done: 0,
            work_total,
        },
    );
    world.add_component(e, SettingUp);
    if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(e) {
        h.hp = h.max * share;
    }
    tracing::debug!(step, owner = owner.0, building = %kind, unit = id.0, site = site.0, "packed building setting up");
}

fn cells_of(footprint: Vec2) -> (u32, u32) {
    use crate::grid::CELL_SIZE;
    (
        (footprint.x / CELL_SIZE).round() as u32,
        (footprint.y / CELL_SIZE).round() as u32,
    )
}
