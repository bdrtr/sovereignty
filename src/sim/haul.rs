//! Carriers (design document, section 2): an ox cart given a route — the store to load at, the
//! store to unload at — shuttles between them on its own until it is given another order. It
//! loads up to its haul of whatever its source holds most of, and unloads it at the other end
//! (into the main stock if that end writes to it). With no end named it unloads at its owner's
//! nearest drop-off that writes to the main stock. Loading takes its unit's `load_time` and
//! unloading its `unload_time`, standing; at an empty source it waits for the source to fill; at a
//! full end it waits for room. A transport ship hauls the same way between stores on the shore
//! (section 2: "200 resources or 10 units"): it loads and unloads from the water, takes no route
//! with units aboard, and takes no units with a route or a load. A horse wagon hauls the same way
//! between stores with rails beside them, running along its owner's rails ([`super::rails`]) and
//! loading and unloading at their platforms. What a carrier hauls is its kind's `haul` times its
//! owner's factor (`Stat::Haul`: the Mongols' ox carts in the Industrial Age). A carrier that
//! burns `fuel` (the locomotive: section
//! 2, "her sefer 5 Odun yakar") pays it from its owner's main stock each time it loads, and waits at
//! its source while the stock cannot.

use gizmo::ai::NavAgent;
use gizmo::prelude::*;

use super::building::{SimBuilding, STAND_OFF};
use super::depot;
use super::economy::MICRO;
use super::ids::{SimId, SimIndex};
use super::unit::SimUnit;
use super::PlayerId;
use crate::data::Resource;

/// How close to a store's footprint a carrier counts as there, metres.
const ARRIVED: f32 = 1.5;

/// How a carrier goes from store to store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// Walking on land.
    Land,
    /// Sailing: it loads and unloads from the water.
    Afloat,
    /// Running on its owner's rails: it loads and unloads at the platform.
    Rails,
}

fn way(world: &World, cart: Entity) -> Way {
    if super::rails::on_rails(world, cart) {
        Way::Rails
    } else if super::combat::afloat(world, cart) {
        Way::Afloat
    } else {
        Way::Land
    }
}

/// A carrier: what it hauls at most, its route, and its load (a component).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Hauler {
    /// Micro-units.
    pub capacity: u64,
    /// The store it loads at.
    pub from: Option<SimId>,
    /// The one it unloads at; `None`: its owner's nearest that writes to the main stock.
    pub to: Option<SimId>,
    pub load: Option<(Resource, u64)>,
    /// Steps left standing to load.
    pub loading: u32,
    /// Steps loading takes.
    pub load_steps: u32,
    /// Steps left standing to unload (the load is delivered when they start).
    pub unloading: u32,
    /// Steps unloading takes.
    pub unload_steps: u32,
}
gizmo::core::impl_component!(Hauler);

impl Hauler {
    /// A carrier that hauls `haul` whole units, loads in `load_time` seconds and unloads in
    /// `unload_time`.
    pub fn new(haul: u32, load_time: f32, unload_time: f32) -> Self {
        let steps = |s: f32| (s * super::HZ as f32).round() as u32;
        Self {
            capacity: u64::from(haul) * MICRO,
            load_steps: steps(load_time),
            unload_steps: steps(unload_time),
            ..Self::default()
        }
    }
}

/// Gives `unit` (a carrier of `owner`'s) its route: load at `from`, unload at `to` (or the nearest
/// main drop-off). Nothing happens if `from` is not one of the owner's stores.
pub(super) fn route(
    world: &mut World,
    owner: PlayerId,
    unit: Entity,
    from: SimId,
    to: Option<SimId>,
) {
    let way = way(world, unit);
    let store = |id: SimId| depot::depot(world, owner, id).filter(|&e| reaches(world, way, e));
    if store(from).is_none() {
        return;
    }
    if super::garrison::filled(world, unit).is_some_and(|(inside, _)| inside > 0) {
        let step = world
            .get_resource::<super::SimClock>()
            .map_or(0, |c| c.step);
        tracing::debug!(
            step,
            owner = owner.0,
            "a ship with units aboard takes no route"
        );
        return;
    }
    let to = to.filter(|&t| t != from && store(t).is_some());
    if let Some(mut h) = world.query_mut::<&mut Hauler>().get_mut(unit) {
        h.from = Some(from);
        h.to = to;
    }
}

/// Whether `unit` (a carrier) is on a route or has a load: a ship takes no units then.
pub(super) fn busy(world: &World, unit: Entity) -> bool {
    world
        .query::<&Hauler>()
        .get(unit)
        .is_some_and(|h| h.from.is_some() || h.load.is_some())
}

/// Whether a carrier going its `way` loads and unloads at `building`: a ship only at a store on
/// the shore, a wagon only at one with rails beside it.
fn reaches(world: &World, way: Way, building: Entity) -> bool {
    match way {
        Way::Land => true,
        Way::Afloat => world
            .query::<&SimBuilding>()
            .get(building)
            .is_some_and(|b| {
                world
                    .get_resource::<crate::data::GameData>()
                    .is_some_and(|d| d.buildings.get(&b.kind).is_some_and(|d| d.shore))
            }),
        Way::Rails => super::rails::platform(world, building).is_some(),
    }
}

/// Any other order ends the route (the load stays on the cart).
pub(super) fn stop(world: &mut World, unit: Entity) {
    if let Some(mut h) = world.query_mut::<&mut Hauler>().get_mut(unit) {
        h.from = None;
        h.to = None;
        h.loading = 0;
        h.unloading = 0;
    }
}

/// One step of every carrier on a route, in id order.
pub(super) fn step(world: &mut World) {
    let carts: Vec<(Entity, PlayerId, Hauler)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let haulers = world.query::<(&Hauler, &SimUnit)>();
        index
            .iter()
            .filter_map(|(_, e)| {
                haulers
                    .get(e)
                    .filter(|(h, _)| h.from.is_some())
                    .map(|(h, u)| (e, u.owner, *h))
            })
            .collect()
    };
    for (cart, owner, h) in carts {
        let Some(from) = h.from.and_then(|f| depot::depot(world, owner, f)) else {
            // Its source is gone: the route is over.
            stop(world, cart);
            continue;
        };
        if h.loading > 0 || h.unloading > 0 {
            if let Some(mut h) = world.query_mut::<&mut Hauler>().get_mut(cart) {
                h.loading = h.loading.saturating_sub(1);
                h.unloading = h.unloading.saturating_sub(1);
            }
            // Done standing at its end: back to the source.
            if h.unloading == 1 {
                walk_to(world, cart, from);
            }
            continue;
        }
        let at = world
            .query::<&Transform>()
            .get(cart)
            .map_or(Vec3::ZERO, |t| t.position);
        let way = way(world, cart);
        match h.load {
            None => {
                if !arrived(world, cart, from, at, way) {
                    walk_to(world, cart, from);
                    continue;
                }
                let fuel = fuel(world, cart);
                let stock = world
                    .get_resource::<super::Stocks>()
                    .and_then(|s| s.0.get(&owner).copied())
                    .unwrap_or_default();
                if fuel.is_some_and(|f| !stock.covers(&f)) {
                    continue;
                }
                let capacity = capacity(world, owner, cart, h.capacity);
                if let Some(load) = depot::take(world, from, None, capacity) {
                    if let (Some(f), Some(mut stocks)) =
                        (fuel, world.get_resource_mut::<super::Stocks>())
                    {
                        stocks.0.entry(owner).or_default().pay(&f);
                    }
                    // Taken now, then it stands loading before it sets off.
                    set_load(world, cart, Some(load));
                    if let Some(mut h) = world.query_mut::<&mut Hauler>().get_mut(cart) {
                        h.loading = h.load_steps;
                    }
                }
            }
            Some((resource, amount)) => {
                let Some(to) = destination(world, owner, &h, at, way) else {
                    continue;
                };
                if !arrived(world, cart, to, at, way) {
                    walk_to(world, cart, to);
                    continue;
                }
                let home = depot::is_main(world, to);
                if depot::deliver(world, owner, to, resource, amount) {
                    if home {
                        super::stats::count(world, owner, |r| r.hauled += amount);
                    }
                    let step = world
                        .get_resource::<super::SimClock>()
                        .map_or(0, |c| c.step);
                    tracing::debug!(
                        step,
                        owner = owner.0,
                        ?resource,
                        amount = amount / MICRO,
                        "cart unloaded"
                    );
                    set_load(world, cart, None);
                    if let Some(mut h) = world.query_mut::<&mut Hauler>().get_mut(cart) {
                        h.unloading = h.unload_steps;
                    }
                    if h.unload_steps == 0 {
                        walk_to(world, cart, from);
                    }
                }
            }
        }
    }
}

/// What `cart` (`owner`'s) hauls in one trip, micro-units: its kind's `base` times its owner's
/// factor.
fn capacity(world: &World, owner: PlayerId, cart: Entity, base: u64) -> u64 {
    let Some(kind) = world.query::<&SimUnit>().get(cart).map(|u| u.kind.clone()) else {
        return base;
    };
    let Some(def) = world
        .get_resource::<crate::data::GameData>()
        .and_then(|d| d.unit(&kind).cloned())
    else {
        return base;
    };
    let factor = world.get_resource::<super::Modifiers>().map_or(1.0, |m| {
        m.factor(
            owner,
            &super::modifiers::unit_tags(&def),
            crate::data::Stat::Haul,
        )
    });
    (base as f64 * f64::from(factor)).round() as u64
}

/// What `cart` burns on a trip, in micro-units, if it burns anything.
fn fuel(world: &World, cart: Entity) -> Option<super::Stock> {
    let kind = world.query::<&SimUnit>().get(cart)?.kind.clone();
    world
        .get_resource::<crate::data::GameData>()?
        .unit(&kind)?
        .fuel
        .map(super::Stock::from_cost)
}

/// The two ends of `cart`'s route — where it loads, where it unloads — if it is on one.
pub fn ends(world: &World, cart: Entity) -> Option<(Entity, Entity)> {
    let (h, owner) = world
        .query::<(&Hauler, &SimUnit)>()
        .get(cart)
        .map(|(h, u)| (*h, u.owner))?;
    let from = depot::depot(world, owner, h.from?)?;
    let at = world
        .query::<&Transform>()
        .get(cart)
        .map_or(Vec3::ZERO, |t| t.position);
    Some((from, destination(world, owner, &h, at, way(world, cart))?))
}

/// Where `h` unloads: its named end if it is still one of `owner`'s stores, else the owner's
/// drop-off writing to the main stock nearest `at` (ties by id) that it reaches going its `way`.
fn destination(world: &World, owner: PlayerId, h: &Hauler, at: Vec3, way: Way) -> Option<Entity> {
    if let Some(to) = h.to.and_then(|t| depot::depot(world, owner, t)) {
        return Some(to);
    }
    let index = world.get_resource::<SimIndex>()?;
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let found = index
        .iter()
        .filter_map(|(id, _)| {
            depot::depot(world, owner, id)
                .filter(|e| depot::is_main(world, *e) && reaches(world, way, *e))
                .map(|e| (id, e))
        })
        .filter_map(|(id, e)| {
            buildings
                .get(e)
                .map(|(b, t)| (id, e, b.distance_to(t.position, at)))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)))
        .map(|(_, e, _)| e);
    found
}

/// Whether `cart`, at `at`, is at `building` — a ship stops on the water before the pier, a cell
/// farther out; a wagon stands at its platform.
fn arrived(world: &World, cart: Entity, building: Entity, at: Vec3, way: Way) -> bool {
    if way == Way::Rails {
        return super::rails::platform(world, building)
            .is_some_and(|c| super::rails::standing_at(world, cart, c));
    }
    let slack = if way == Way::Afloat {
        crate::grid::CELL_SIZE
    } else {
        0.0
    };
    world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .is_some_and(|(b, t)| b.distance_to(t.position, at) <= STAND_OFF + ARRIVED + slack)
}

fn set_load(world: &mut World, cart: Entity, load: Option<(Resource, u64)>) {
    if let Some(mut h) = world.query_mut::<&mut Hauler>().get_mut(cart) {
        h.load = load;
    }
}

/// Walks the cart to `building`'s nearest side, unless it is already going there; a wagon runs to
/// its platform.
fn walk_to(world: &mut World, cart: Entity, building: Entity) {
    if super::rails::on_rails(world, cart) {
        if let Some(platform) = super::rails::platform(world, building) {
            super::rails::send(world, cart, platform);
        }
        return;
    }
    let Some((b, centre)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return;
    };
    let from = world
        .query::<&Transform>()
        .get(cart)
        .map_or(centre, |t| t.position);
    let spot = b.stand_spot(centre, from);
    let going = world.query::<&NavAgent>().get(cart).and_then(|a| a.target);
    if going.is_some_and(|g| g.distance(spot) < 0.5) {
        return;
    }
    if let Some(mut agent) = world.query_mut::<&mut NavAgent>().get_mut(cart) {
        agent.set_target(spot);
    }
}
