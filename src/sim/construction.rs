//! Construction (design document, section 4). A building goes down as a foundation, paid for when it
//! is placed, and the workers at it raise it. One worker needs the building's `build_time`; each
//! more shortens it, with less and less effect: n workers build `n^build_speedup` times as fast
//! (match rules — the document's 2 workers ×1.7, 4 workers ×2.8). A foundation starts at
//! `foundation_hp` of its hit points and gains the rest as it rises. Until it is finished a building
//! takes no drop-off and gives no population. Its builders then go back to work on their own (design
//! document, section 10): to the nearest resource node — of a kind the building takes, if it takes
//! any (the lumber camp's builders cut wood).

use gizmo::prelude::*;

use super::building::{self, Blocked, SimBuilding, STAND_OFF};
use super::clock::HZ;
use super::economy::{Stocks, MICRO};
use super::health::Health;
use super::ids::{SimId, SimIndex};
use super::worker::{position, set_task, standing, stop, walk, Task, Worker, AT_SPOT};
use super::PlayerId;
use crate::data::GameData;

/// A building still going up. Work is counted in micro worker-steps: one worker at the site adds
/// [`MICRO`] a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Construction {
    pub work_done: u64,
    pub work_total: u64,
}
gizmo::core::impl_component!(Construction);

impl Construction {
    /// How far along it is, 0 to 1.
    pub fn progress(&self) -> f32 {
        (self.work_done as f64 / self.work_total.max(1) as f64) as f32
    }
}

/// Why a building was not placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No building of that id in the data.
    Unknown,
    /// Its data gives it no footprint.
    NoFootprint,
    /// A building, a tree or the map's edge is in the way, or the ground is not what it needs.
    Taken,
    /// The player's stock does not cover its cost by this much.
    CannotAfford(super::economy::Shortfall),
    /// It belongs to an age the player is not in yet.
    TooEarly,
    /// The player has as many as its limit allows, foundations counted.
    AtLimit(u32),
}

/// Lays a foundation of `kind` for `player` as near `at` as the grid allows and takes its cost
/// from the player's stock.
pub(super) fn place(
    world: &mut World,
    player: PlayerId,
    kind: &str,
    at: Vec2,
) -> Result<(SimId, Entity), Refused> {
    place_sized(world, player, kind, at, None)
}

/// The same, its footprint `(x, z)` metres `size` where given: a bridge, as long as its crossing
/// and as wide as its data's footprint (refused otherwise, as not fitting there).
pub(super) fn place_sized(
    world: &mut World,
    player: PlayerId,
    kind: &str,
    at: Vec2,
    size: Option<Vec2>,
) -> Result<(SimId, Entity), Refused> {
    let (def, foundation_hp) = {
        let data = world
            .get_resource::<GameData>()
            .expect("sim::setup inserts the GameData");
        (
            data.buildings.get(kind).cloned().ok_or(Refused::Unknown)?,
            data.rules.foundation_hp,
        )
    };
    match super::nation::opens(world, player, kind) {
        None => return Err(Refused::Unknown),
        Some(age) if super::age::of(world, player) < age => return Err(Refused::TooEarly),
        Some(_) => {}
    }
    if let Some(limit) = at_limit(world, player, kind) {
        return Err(Refused::AtLimit(limit));
    }
    if let Some(size) = size {
        let wide = def.footprint.map(|(x, _)| x).ok_or(Refused::NoFootprint)?;
        if def.span.is_none() || size.min_element() != wide {
            return Err(Refused::Taken);
        }
    }
    let cost = super::modifiers::exact_price(world, player, kind);
    let have = world
        .get_resource::<Stocks>()
        .and_then(|s| s.0.get(&player).copied())
        .unwrap_or_default();
    if !have.covers(&cost) {
        return Err(Refused::CannotAfford(have.shortfall(&cost)));
    }
    let (id, entity) = building::spawn_sized(world, &def, player, Vec3::new(at.x, 0.0, at.y), size)
        .map_err(|b| match b {
            Blocked::NoFootprint => Refused::NoFootprint,
            Blocked::Taken => Refused::Taken,
        })?;
    if let Some(mut stocks) = world.get_resource_mut::<Stocks>() {
        if let Some(stock) = stocks.0.get_mut(&player) {
            stock.pay(&cost);
        }
    }
    let work_total = ((def.build_time * HZ as f32).round() as u64).max(1) * MICRO;
    world.add_component(
        entity,
        Construction {
            work_done: 0,
            work_total,
        },
    );
    if let Some(mut health) = world.query_mut::<&mut Health>().get_mut(entity) {
        health.hp = health.max * foundation_hp;
    }
    Ok((id, entity))
}

/// `kind`'s limit if `player` has that many already, standing or going up.
pub fn at_limit(world: &World, player: PlayerId, kind: &str) -> Option<u32> {
    let limit = world
        .get_resource::<GameData>()?
        .buildings
        .get(kind)?
        .limit?;
    let have = world
        .query::<&SimBuilding>()
        .iter()
        .filter(|b| b.owner == player && b.kind == kind)
        .count();
    (have >= limit as usize).then_some(limit)
}

/// Sends a worker to build `site`. Nothing happens if the site is not one of the worker owner's
/// foundations (finished, gone, or someone else's).
pub(super) fn assign(world: &mut World, unit: Entity, site: SimId) {
    let owner = world
        .query::<&super::unit::SimUnit>()
        .get(unit)
        .map(|u| u.owner);
    let Some((centre, b)) = site_of(world, site).filter(|(_, b)| Some(b.owner) == owner) else {
        return;
    };
    set_task(world, unit, Task::Build(site));
    let from = position(world, unit);
    walk(world, unit, b.stand_spot(centre, from));
}

/// A worker's step on its way to (or at) `site`: it walks up to the foundation and stays; when the
/// site is finished or gone it has nothing more to do here.
pub(super) fn approach(world: &mut World, unit: Entity, site: SimId) {
    let Some((centre, b)) = site_of(world, site) else {
        return set_task(world, unit, Task::Idle);
    };
    let at = position(world, unit);
    if b.distance_to(centre, at) <= STAND_OFF + AT_SPOT {
        if !standing(world, unit) {
            stop(world, unit);
        }
    } else if standing(world, unit) {
        walk(world, unit, b.stand_spot(centre, at));
    }
}

/// One step of every foundation's work, in id order: as much as the workers at it do together.
pub(super) fn step(world: &mut World) {
    let exponent = match world.get_resource::<GameData>() {
        Some(data) => data.rules.build_speedup,
        None => return,
    };
    let sites: Vec<(SimId, Entity)> = {
        let Some(index) = world.get_resource::<SimIndex>() else {
            return;
        };
        let sites = world.query::<&Construction>();
        index
            .iter()
            .filter(|(_, e)| sites.get(*e).is_some())
            .collect()
    };
    if sites.is_empty() {
        return;
    }
    // Who is at which site this step.
    let mut at_site: std::collections::BTreeMap<SimId, u32> = std::collections::BTreeMap::new();
    {
        let workers = world.query::<(&Worker, &Transform)>();
        let buildings = world.query::<(&SimBuilding, &Transform)>();
        let index = world.get_resource::<SimIndex>().expect("checked above");
        for (w, t) in workers.iter() {
            let Task::Build(site) = w.task else { continue };
            let Some((b, bt)) = index.entity(site).and_then(|e| buildings.get(e)) else {
                continue;
            };
            if b.distance_to(bt.position, t.position) <= STAND_OFF + AT_SPOT {
                *at_site.entry(site).or_default() += 1;
            }
        }
    }
    for (id, entity) in sites {
        // A packed building setting itself up works as one worker would, and alone.
        let sets_up = world
            .query::<&super::packing::SettingUp>()
            .get(entity)
            .is_some();
        let builders = if sets_up {
            1
        } else {
            at_site.get(&id).copied().unwrap_or(0)
        };
        if builders == 0 {
            continue;
        }
        let Some(before) = world.query::<&Construction>().get(entity).copied() else {
            continue;
        };
        let faster = build_speed(world, entity);
        let work = (speedup(builders, exponent) as f64 * f64::from(faster)).round() as u64;
        let done = (before.work_done + work).min(before.work_total);
        let gained = (done - before.work_done) as f32 / before.work_total as f32;
        if let Some(mut c) = world.query_mut::<&mut Construction>().get_mut(entity) {
            c.work_done = done;
        }
        let rules_hp = world
            .get_resource::<GameData>()
            .map_or(0.0, |d| d.rules.foundation_hp);
        if let Some(mut health) = world
            .query_mut::<&mut Health>()
            .get_mut(entity)
            .filter(|_| !sets_up)
        {
            health.hp = (health.hp + health.max * (1.0 - rules_hp) * gained).min(health.max);
        }
        if done == before.work_total {
            finish(world, id, entity);
        }
    }
}

/// How much faster than its data says `site` goes up, by its owner's technologies (architecture).
fn build_speed(world: &World, site: Entity) -> f32 {
    let Some(b) = world.query::<&SimBuilding>().get(site).cloned() else {
        return 1.0;
    };
    let Some(def) = world
        .get_resource::<GameData>()
        .and_then(|d| d.buildings.get(&b.kind).cloned())
    else {
        return 1.0;
    };
    world.get_resource::<super::Modifiers>().map_or(1.0, |m| {
        m.factor(
            b.owner,
            &super::modifiers::building_tags(&def),
            crate::data::Stat::BuildSpeed,
        )
    })
}

/// The work a step of `builders` workers together does, micro worker-steps.
pub fn speedup(builders: u32, exponent: f32) -> u64 {
    (f64::from(builders).powf(f64::from(exponent)) * MICRO as f64).round() as u64
}

/// What a building standing finished does to the ground: a farm's field grows, a road is paved, a
/// bridge opens its crossing, a rail joins its owner's network.
pub(super) fn stands(world: &mut World, entity: Entity) {
    super::farm::grow(world, entity);
    super::roads::pave(world, entity);
    super::bridge::open(world, entity);
    super::rails::lay(world, entity);
}

fn finish(world: &mut World, id: SimId, entity: Entity) {
    world.remove_component::<Construction>(entity);
    world.remove_component::<super::packing::SettingUp>(entity);
    let step = world
        .get_resource::<super::SimClock>()
        .map_or(0, |c| c.step);
    let (kind, owner) = world
        .query::<&SimBuilding>()
        .get(entity)
        .map_or((String::new(), 0), |b| (b.kind.clone(), b.owner.0));
    tracing::debug!(step, building = %kind, owner, id = id.0, "building finished");
    super::stats::count(world, PlayerId(owner), |r| r.built += 1);
    stands(world, entity);
    let builders: Vec<Entity> = world
        .query::<(Entity, &Worker)>()
        .iter()
        .filter(|(_, w)| w.task == Task::Build(id))
        .map(|(e, _)| e)
        .collect();
    // On to the next of the owner's foundations close by (the rest of a fence), else to gather.
    if let Some(site) = next_site(world, entity) {
        for unit in builders {
            assign(world, unit, site);
        }
        return;
    }
    let next = next_work(world, entity);
    for unit in builders {
        match next {
            Some(node) => super::gather::assign(world, unit, node),
            None => set_task(world, unit, Task::Idle),
        }
    }
}

/// How far from a finished building its builders look for another foundation to build, metres
/// (the design document's 8 m for a worker's next resource node, section 2).
pub const NEXT_SITE_RADIUS: f32 = 8.0;

/// The owner's unfinished foundation nearest `building` within [`NEXT_SITE_RADIUS`], ties by id.
fn next_site(world: &World, building: Entity) -> Option<SimId> {
    let (owner, at) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.owner, t.position))?;
    let index = world.get_resource::<SimIndex>()?;
    let sites = world.query::<(&SimBuilding, &Transform, &Construction)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            sites
                .get(e)
                .filter(|(b, _, _)| b.owner == owner)
                .map(|(_, t, _)| (id, t.position))
        })
        .filter(|(_, p)| p.distance(at) <= NEXT_SITE_RADIUS)
        .min_by(|a, b| {
            a.1.distance(at)
                .total_cmp(&b.1.distance(at))
                .then(a.0.cmp(&b.0))
        })
        .map(|(id, _)| id)
}

/// The resource node a finished building's builders go to: the nearest of a kind it takes, or of
/// any kind if it takes none. Ties by id.
fn next_work(world: &World, building: Entity) -> Option<SimId> {
    let (accepts, at, owner) = world
        .query::<(&SimBuilding, &Transform)>()
        .get(building)
        .map(|(b, t)| (b.accepts.clone(), t.position, b.owner))?;
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&super::resource::SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| n.open_to(owner))
                .map(|(n, t)| (id, n.resource, t.position))
        })
        .filter(|(_, r, _)| accepts.is_empty() || accepts.contains(r))
        .min_by(|a, b| {
            a.2.distance(at)
                .total_cmp(&b.2.distance(at))
                .then(a.0.cmp(&b.0))
        })
        .map(|(id, _, _)| id)
}

/// A foundation's centre and building, if `site` is one still going up.
fn site_of(world: &World, site: SimId) -> Option<(Vec3, SimBuilding)> {
    let entity = world.get_resource::<SimIndex>()?.entity(site)?;
    world.query::<&Construction>().get(entity)?;
    world
        .query::<(&SimBuilding, &Transform)>()
        .get(entity)
        .map(|(b, t)| (t.position, b.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_builders_build_faster_by_the_design_documents_curve() {
        // build_speedup 0.75: 2 workers ×1.68, 4 workers ×2.83 — the document's ×1.7 and ×2.8.
        let one = speedup(1, 0.75) as f64;
        assert_eq!(one, MICRO as f64);
        assert!((speedup(2, 0.75) as f64 / one - 1.7).abs() < 0.03);
        assert!((speedup(4, 0.75) as f64 / one - 2.8).abs() < 0.04);
    }
}
