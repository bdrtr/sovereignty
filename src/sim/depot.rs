//! The main stock and local stores (design document, section 2, "Lojistik").
//!
//! What is brought to a drop-off within the match rules' `main_radius` of its owner's town center
//! — or to the town center itself — goes into the main stock at once, the stock everything is paid
//! from. What is brought to one farther out stays there, in that building's [`Store`]: counted, but
//! not spent until a carrier hauls it home (a road to it speeds the carrier, it does not bring the
//! goods by itself). A store holds at most its building's `capacity`; a worker bringing more than
//! fits waits until there is room.

use gizmo::prelude::*;

use super::building::{SimBuilding, TOWN_CENTER};
use super::construction::Construction;
use super::economy::{Stock, Stocks, MICRO};
use super::ids::{SimId, SimIndex};
use super::PlayerId;
use crate::data::{GameData, Resource};

/// What a local store holds (a component on drop-offs away from the town center).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Store {
    pub held: Stock,
}
gizmo::core::impl_component!(Store);

impl Store {
    /// All it holds, whole units of every resource together.
    pub fn total(&self) -> u64 {
        (self.held.food + self.held.wood + self.held.gold) / MICRO
    }
}

/// Whether its owner's roads join `building` to one of its town centers (as of this step).
pub fn is_connected(world: &World, building: Entity) -> bool {
    let Some(id) = world.query::<&SimBuilding>().get(building).map(|b| b.id) else {
        return false;
    };
    world
        .get_resource::<super::roads::Depots>()
        .is_some_and(|d| d.connected.contains(&id))
}

/// Whether `building` (an entity) writes to its owner's main stock: a town center, or a drop-off
/// within `main_radius` of a finished one of its owner's.
pub fn is_main(world: &World, building: Entity) -> bool {
    let Some((b, at)) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.clone(), t.position))
    else {
        return false;
    };
    // This step's answer (`roads::index`); before the first step, worked out here.
    if let Some(depots) = world.get_resource::<super::roads::Depots>() {
        return depots.main.contains(&b.id);
    }
    if b.kind == TOWN_CENTER {
        return true;
    }
    let Some(radius) = world
        .get_resource::<GameData>()
        .map(|d| d.rules.main_radius)
    else {
        return true;
    };
    let Some(index) = world.get_resource::<SimIndex>() else {
        return false;
    };
    let buildings = world.query::<(&SimBuilding, &Transform)>();
    let sites = world.query::<&Construction>();
    let found = index.iter().any(|(_, e)| {
        sites.get(e).is_none()
            && buildings.get(e).is_some_and(|(tc, t)| {
                tc.owner == b.owner && tc.kind == TOWN_CENTER && t.position.distance(at) <= radius
            })
    });
    found
}

/// How much more `building`'s store takes, micro-units; `None` for no limit.
fn room(world: &World, building: Entity) -> Option<u64> {
    let cap = u64::from(capacity(world, building)?) * MICRO;
    let held = world
        .query::<&Store>()
        .get(building)
        .map_or(0, |s| s.held.food + s.held.wood + s.held.gold);
    Some(cap.saturating_sub(held))
}

/// What `building`'s store holds for its owner, whole units: its data's capacity times its owner's
/// factor (Big Granary's 2, the Byzantines' 1.25), rounded; `None` for no limit.
pub fn capacity(world: &World, building: Entity) -> Option<u32> {
    let (kind, owner) = world
        .query::<&SimBuilding>()
        .get(building)
        .map(|b| (b.kind.clone(), b.owner))?;
    let cap = world
        .get_resource::<GameData>()?
        .buildings
        .get(&kind)?
        .capacity?;
    let factor = world.get_resource::<super::Modifiers>().map_or(1.0, |m| {
        m.factor(owner, &[STORE_TAG.to_string()], crate::data::Stat::Capacity)
    });
    Some((cap as f32 * factor).round() as u32)
}

/// The tag a capacity technology names: every local store.
pub const STORE_TAG: &str = "store";

/// `owner` brings `amount` micro-units of `resource` to `building`: into the main stock, or into
/// its store if it is a local one and has room. Returns whether it was taken (all or nothing).
pub(super) fn deliver(
    world: &mut World,
    owner: PlayerId,
    building: Entity,
    resource: Resource,
    amount: u64,
) -> bool {
    if is_main(world, building) {
        world
            .get_resource_mut::<Stocks>()
            .expect("sim::setup")
            .0
            .entry(owner)
            .or_default()
            .add(resource, amount);
        return true;
    }
    if room(world, building).is_some_and(|r| r < amount) {
        return false;
    }
    if world.query::<&Store>().get(building).is_none() {
        world.add_component(building, Store::default());
    }
    if let Some(mut s) = world.query_mut::<&mut Store>().get_mut(building) {
        s.held.add(resource, amount);
    }
    true
}

/// Takes up to `want` micro-units out of `building`'s store: of `resource`, or, given none, of the
/// resource it holds most of (food, wood, gold on a tie). Returns what was taken.
pub(super) fn take(
    world: &mut World,
    building: Entity,
    resource: Option<Resource>,
    want: u64,
) -> Option<(Resource, u64)> {
    let mut store = world.query_mut::<&mut Store>();
    let mut s = store.get_mut(building)?;
    let pick = resource.unwrap_or_else(|| {
        let h = s.held;
        [
            (Resource::Food, h.food),
            (Resource::Wood, h.wood),
            (Resource::Gold, h.gold),
        ]
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(r, _)| r)
        .expect("three")
    });
    let have = match pick {
        Resource::Food => &mut s.held.food,
        Resource::Wood => &mut s.held.wood,
        Resource::Gold => &mut s.held.gold,
    };
    let taken = want.min(*have);
    *have -= taken;
    (taken > 0).then_some((pick, taken))
}

/// The building `id` names, if it is `owner`'s, finished, and takes drop-offs.
pub(super) fn depot(world: &World, owner: PlayerId, id: SimId) -> Option<Entity> {
    let e = world.get_resource::<SimIndex>()?.entity(id)?;
    let ok = world
        .query::<&SimBuilding>()
        .get(e)
        .is_some_and(|b| b.owner == owner && !b.accepts.is_empty());
    (ok && world.query::<&Construction>().get(e).is_none()).then_some(e)
}
