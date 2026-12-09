//! Ships that carry units (design document, section 7: "the transport comes alongside the shore, 10
//! units land in 5 seconds; if a loaded transport sinks, those inside die").
//!
//! Boarding: units ordered onto one of their owner's ships whose hold takes their kind walk to the
//! shore nearest it — the ship, if it stands idle, coming in to the landing nearest them; if that
//! shore is not on their land (an island, the river's other bank), to their own shore nearest
//! them, to wait — and in reach of it go aboard: into its [`Garrison`], off the map, still their owner's and still counted
//! in the population. Landing: a loaded ship sent to a point on land sails to the water beside the
//! shore nearest that point and, alongside, puts one unit ashore every `landing / capacity`
//! seconds, each on the land beside it under its own id. A ship that sinks takes its hold with it.

use gizmo::ai::{Mover, NavAgent, NavGrid, Travel};
use gizmo::prelude::*;

use super::garrison::{self, Garrison};
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::worker::AT_SPOT;
use super::{combat, march, worker, Health, PlayerId, SimClock, HZ};
use crate::data::GameData;
use crate::grid::CELL_SIZE;

/// How far past the two bodies a unit steps aboard from, metres: from a shore cell to the ship on
/// the water beside it, with room for the crowd waiting there.
const BOARD_REACH: f32 = 2.5;
/// How far around the point clicked a landing is looked for, cells.
const LANDING_RINGS: i32 = 16;
/// How far a loaded ship sent to a point well inland looks for a landing, when there is none within
/// [`LANDING_RINGS`] of it: the nearest farther out, its units to walk on from there, cells.
const FAR_LANDING_RINGS: i32 = 64;
/// How near the shore it lands at a ship puts its units ashore from, past its own body, metres.
const ALONGSIDE: f32 = 2.0 * CELL_SIZE;
/// How far apart the landed stand on the shore, metres.
const ASHORE_SPACING: f32 = 1.2;

/// On its way aboard `transport` (a component on the units going).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Boarding {
    pub transport: SimId,
}
gizmo::core::impl_component!(Boarding);

/// A ship putting its units ashore (a component on it): the water it makes for, the shore beside
/// it, how many it has landed, and the step the next goes — `None` until it is alongside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    pub water: Vec3,
    pub shore: Vec3,
    pub landed: u32,
    pub next: Option<u64>,
}
gizmo::core::impl_component!(Landing);

impl Landing {
    pub(super) fn hash_into(&self, h: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        for c in self
            .water
            .to_array()
            .into_iter()
            .chain(self.shore.to_array())
        {
            c.to_bits().hash(h);
        }
        (self.landed, self.next).hash(h);
    }
}

/// Whether a ship of `ship` kind takes a unit of `unit` kind aboard.
pub fn holds(data: &GameData, ship: &str, unit: &str) -> bool {
    let Some(hold) = data.unit(ship).and_then(|s| s.hold.as_ref()) else {
        return false;
    };
    data.unit(unit)
        .is_some_and(|u| u.tags.iter().any(|t| hold.takes.contains(t)))
}

/// Whether `ship` carries anyone.
pub fn loaded(world: &World, ship: Entity) -> bool {
    world
        .query::<&Garrison>()
        .get(ship)
        .is_some_and(|g| !g.0.is_empty())
}

/// `player`'s `units` that `transport`, one of their ships, takes set off to board it; the rest are
/// left as they were. An idle ship comes in to the landing nearest them.
pub(super) fn board(world: &mut World, player: PlayerId, units: &[Entity], transport: SimId) {
    let Some(ship) = world
        .get_resource::<SimIndex>()
        .and_then(|i| i.entity(transport))
    else {
        return;
    };
    let Some(kind) = world
        .query::<&SimUnit>()
        .get(ship)
        .filter(|s| s.owner == player)
        .map(|s| s.kind.clone())
    else {
        return;
    };
    if super::haul::busy(world, ship) {
        // Goods or units, not both (section 2).
        let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
        tracing::debug!(
            step,
            player = player.0,
            transport = transport.0,
            "a ship hauling goods takes no units"
        );
        return;
    }
    let Some(data) = world.get_resource::<GameData>().map(|d| d.clone()) else {
        return;
    };
    let going: Vec<Entity> = units
        .iter()
        .copied()
        .filter(|&e| {
            e != ship
                && world
                    .query::<&SimUnit>()
                    .get(e)
                    .is_some_and(|u| holds(&data, &kind, &u.kind))
        })
        .collect();
    if going.is_empty() {
        return;
    }
    let ship_at = position(world, ship);
    let mut meet = None;
    if worker::standing(world, ship) {
        let centre = going.iter().map(|&e| position(world, e)).sum::<Vec3>() / going.len() as f32;
        let travel = world
            .query::<&NavAgent>()
            .get(ship)
            .map_or(Travel::ShallowDraught, |a| a.travel);
        if let Some((water, shore)) = landing_spot(world, travel, centre) {
            set_target(world, ship, water);
            meet = Some(shore);
        }
    }
    for e in going {
        worker::drop_task(world, e);
        combat::disengage(world, e);
        world.add_component(e, Boarding { transport });
        let to = meet.unwrap_or_else(|| shore_for(world, e, ship, ship_at));
        set_target(world, e, to);
    }
}

/// Where `unit` waits for its `ship` (at `ship_at`): on the land nearest the ship, if it can walk
/// there ([`super::reach`]); else — the ship off another island's shore, or across a river — on
/// the shore of its own land nearest itself, where the ship, once it stands idle, comes for those
/// it is to take aboard; else where it stands.
fn shore_for(world: &World, unit: Entity, ship: Entity, ship_at: Vec3) -> Vec3 {
    let at = position(world, unit);
    let near_ship = mover(world, unit).map_or(ship_at, |m| march::own_ground(world, m, ship_at));
    if super::reach::walkable(world, at, near_ship) {
        return near_ship;
    }
    let travel = world
        .query::<&NavAgent>()
        .get(ship)
        .map_or(Travel::ShallowDraught, |a| a.travel);
    landing_spot(world, travel, at)
        .map(|(_, shore)| shore)
        .filter(|shore| super::reach::walkable(world, at, *shore))
        .unwrap_or(at)
}

/// `units`' loaded ships set off to put their units ashore near `at`; the rest — and a loaded ship
/// with no landing near it — are returned, for the caller to send there as a move.
pub(super) fn land(world: &mut World, units: &[Entity], at: Vec2) -> Vec<Entity> {
    let mut rest = Vec::new();
    for &e in units {
        let travel = world
            .query::<&NavAgent>()
            .get(e)
            .map(|a| a.travel)
            .filter(|t| *t != Travel::Land);
        let point = Vec3::new(at.x, 0.0, at.y);
        let spot = travel
            .filter(|_| loaded(world, e))
            .and_then(|t| landing_spot(world, t, point).or_else(|| landing_far(world, t, point)));
        match spot {
            Some((water, shore)) => {
                combat::disengage(world, e);
                world.add_component(
                    e,
                    Landing {
                        water,
                        shore,
                        landed: 0,
                        next: None,
                    },
                );
                set_target(world, e, water);
            }
            None => {
                if travel.is_some() && loaded(world, e) {
                    tracing::debug!(
                        x = at.x,
                        z = at.y,
                        "no landing near the point for a loaded ship; it sails there"
                    );
                }
                rest.push(e);
            }
        }
    }
    rest
}

/// `unit` is no longer boarding, or putting ashore (another order came).
pub(super) fn forget(world: &mut World, unit: Entity) {
    if world.query::<&Boarding>().get(unit).is_some() {
        world.remove_component::<Boarding>(unit);
    }
    if world.query::<&Landing>().get(unit).is_some() {
        world.remove_component::<Landing>(unit);
    }
}

/// One step of boarding and landing, each in id order.
pub(super) fn step(world: &mut World) {
    boarding(world);
    landing(world);
}

/// Units in reach of their ship go aboard; those whose ship is gone, someone else's or full stop
/// where they are.
fn boarding(world: &mut World) {
    let going: Vec<(SimId, Entity, SimId)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let boarding = world.query::<&Boarding>();
        index
            .iter()
            .filter_map(|(id, e)| boarding.get(e).map(|b| (id, e, b.transport)))
            .collect()
    };
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    for (id, unit, transport) in going {
        let owner = world.query::<&SimUnit>().get(unit).map(|u| u.owner);
        let ship = world
            .get_resource::<SimIndex>()
            .and_then(|i| i.entity(transport))
            .filter(|&s| world.query::<&SimUnit>().get(s).map(|u| u.owner) == owner);
        let room = ship
            .filter(|&s| !super::haul::busy(world, s))
            .and_then(|s| garrison::filled(world, s))
            .is_some_and(|(inside, capacity)| inside < capacity);
        let (Some(ship), true) = (ship, room) else {
            forget(world, unit);
            worker::stop(world, unit);
            continue;
        };
        let (at, ship_at) = (position(world, unit), position(world, ship));
        if flat(at).distance(flat(ship_at))
            <= radius(world, ship) + radius(world, unit) + BOARD_REACH
        {
            forget(world, unit);
            garrison::enter(world, id, unit, ship);
            tracing::debug!(step, unit = id.0, transport = transport.0, "unit boarded");
        } else if worker::standing(world, unit) {
            // Waiting on the shore: if the ship has moved, to the shore nearest it now (of the
            // land it can walk on).
            let to = shore_for(world, unit, ship, ship_at);
            if flat(to).distance(flat(at)) > AT_SPOT {
                set_target(world, unit, to);
            } else if worker::standing(world, ship)
                || world
                    .query::<&NavAgent>()
                    .get(ship)
                    .is_some_and(|a| a.route_failed())
            {
                // There, and the ship out of reach and idle — by a harbour whose quay keeps the
                // land a few metres off, where it was left, or stuck on its way to a landing its
                // route does not reach: it comes alongside them. (Until 2026-12-08 the two waited
                // for each other for ever.)
                let travel = world
                    .query::<&NavAgent>()
                    .get(ship)
                    .map_or(Travel::ShallowDraught, |a| a.travel);
                if let Some((water, _)) = landing_spot(world, travel, at)
                    .filter(|(w, _)| flat(*w).distance(flat(ship_at)) > AT_SPOT)
                {
                    tracing::debug!(
                        step,
                        unit = id.0,
                        transport = transport.0,
                        "a transport comes alongside those waiting to board"
                    );
                    set_target(world, ship, water);
                }
            }
        }
    }
}

/// Ships alongside their landing put the next unit ashore when its time comes; one that stopped
/// short of it gives up, one emptied is done.
fn landing(world: &mut World) {
    let ships: Vec<(SimId, Entity, Landing)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let landing = world.query::<&Landing>();
        index
            .iter()
            .filter_map(|(id, e)| landing.get(e).map(|l| (id, e, *l)))
            .collect()
    };
    let now = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    for (id, ship, mut l) in ships {
        if !loaded(world, ship) {
            world.remove_component::<Landing>(ship);
            tracing::debug!(
                step = now,
                transport = id.0,
                landed = l.landed,
                "transport emptied"
            );
            continue;
        }
        let next = match l.next {
            Some(next) => next,
            None if flat(position(world, ship)).distance(flat(l.shore))
                <= radius(world, ship) + ALONGSIDE =>
            {
                worker::stop(world, ship);
                now
            }
            None if worker::standing(world, ship) => {
                tracing::debug!(
                    step = now,
                    transport = id.0,
                    "transport could not come alongside its landing"
                );
                world.remove_component::<Landing>(ship);
                continue;
            }
            None => continue,
        };
        if now >= next {
            put_ashore(world, ship, &l);
            l.landed += 1;
            l.next = Some(now + interval(world, ship));
        } else {
            l.next = Some(next);
        }
        if let Some(mut c) = world.query_mut::<&mut Landing>().get_mut(ship) {
            *c = l;
        }
    }
}

/// The first unit aboard `ship` steps ashore at its landing, rows of three going inland.
fn put_ashore(world: &mut World, ship: Entity, l: &Landing) {
    let Some(s) = world
        .query_mut::<&mut Garrison>()
        .get_mut(ship)
        .and_then(|mut g| (!g.0.is_empty()).then(|| g.0.remove(0)))
    else {
        return;
    };
    let Some(owner) = world.query::<&SimUnit>().get(ship).map(|u| u.owner) else {
        return;
    };
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.unit(&s.kind).cloned())
    else {
        return;
    };
    let inland = (flat(l.shore) - flat(l.water)).normalize_or(Vec2::X);
    let across = Vec2::new(-inland.y, inland.x);
    let (row, col) = ((l.landed / 3) as f32, (l.landed % 3) as f32 - 1.0);
    let spot = flat(l.shore) + inland * row * ASHORE_SPACING + across * col * ASHORE_SPACING;
    let at = march::nearest_open(world, Mover::land(None), Vec3::new(spot.x, 0.0, spot.y));
    let e = super::unit::respawn(world, &def, owner, at, s.id);
    if let Some(mut h) = world.query_mut::<&mut Health>().get_mut(e) {
        h.hp = s.hp.min(h.max);
    }
    let step = world.get_resource::<SimClock>().map_or(0, |c| c.step);
    tracing::debug!(step, unit = s.id.0, kind = %s.kind, x = at.x, z = at.z, "unit landed");
}

/// Steps between two units going ashore from `ship`: its full hold over its landing time.
fn interval(world: &World, ship: Entity) -> u64 {
    let hold = world.query::<&SimUnit>().get(ship).and_then(|u| {
        world
            .get_resource::<GameData>()
            .and_then(|d| d.unit(&u.kind).and_then(|d| d.hold.clone()))
    });
    hold.map_or(1, |h| {
        ((h.landing / h.capacity as f32 * HZ as f32).round() as u64).max(1)
    })
}

/// Where a ship of `travel` lands near `at`: the water it comes to, and the shore beside it.
fn landing_spot(world: &World, travel: Travel, at: Vec3) -> Option<(Vec3, Vec3)> {
    let nav = world.get_resource::<NavGrid>()?;
    let (water, shore) = nav.landing_near(at, travel, LANDING_RINGS)?;
    Some((nav.grid_to_world(water), nav.grid_to_world(shore)))
}

/// [`landing_spot`], out to [`FAR_LANDING_RINGS`].
fn landing_far(world: &World, travel: Travel, at: Vec3) -> Option<(Vec3, Vec3)> {
    let nav = world.get_resource::<NavGrid>()?;
    let (water, shore) = nav.landing_near(at, travel, FAR_LANDING_RINGS)?;
    Some((nav.grid_to_world(water), nav.grid_to_world(shore)))
}

fn set_target(world: &mut World, unit: Entity, to: Vec3) {
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(unit) {
        agent.set_target(to);
    }
}

fn mover(world: &World, unit: Entity) -> Option<Mover> {
    world.query::<&NavAgent>().get(unit).map(|a| a.mover())
}

fn position(world: &World, e: Entity) -> Vec3 {
    world
        .query::<&Transform>()
        .get(e)
        .map_or(Vec3::ZERO, |t| t.position)
}

fn radius(world: &World, unit: Entity) -> f32 {
    let kind = world.query::<&SimUnit>().get(unit).map(|u| u.kind.clone());
    kind.and_then(|k| {
        world
            .get_resource::<GameData>()
            .and_then(|d| d.unit(&k).map(|u| u.radius))
    })
    .unwrap_or(0.5)
}

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
