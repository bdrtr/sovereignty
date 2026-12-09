//! What a computer player works beyond its base (design document, section 12, "Lojistik ve
//! deniz": "uzak madenlere Ambar ve Kâğnı hattı kurar"): once it may train carriers, a resource it
//! wants with no free node within its reach gets an **outpost** — the rules' store (the granary)
//! raised by the nearest node of it out to their `out_to`, on its side of the map (no rival
//! building it knows of nearer the node than its town center) and on land its villagers walk to
//! from its base (on an archipelago, its own island) — and its villagers then work the
//! nodes about the store ([`super::site::node_for`]). Each finished outpost has the rules' number
//! of carriers, trained at the store and given its route: the store to the nearest drop-off
//! writing to the main stock. One outpost goes up at a time, up to the rules' `most`.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::act::Ctx;
use super::orders::Orders;
use super::own::Own;
use super::site;
use crate::data::{GameData, PlanRules, Resource};
use crate::grid::CELL_SIZE;
use crate::sim::{nation, CommandKind, Hauler, Job, SimId, SimIndex, SimResource, SimUnit};

/// An outpost: a store of the rules' kind beyond the main stock's radius of its town centers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outpost {
    pub id: SimId,
    pub at: Vec2,
    pub finished: bool,
}

/// Its outposts, standing or going up.
pub fn outposts(own: &Own, data: &GameData, rules: &PlanRules) -> Vec<Outpost> {
    own.buildings
        .iter()
        .filter(|b| b.kind == rules.logistics.store && !own.in_base(b.at, data.rules.main_radius))
        .map(|b| Outpost {
            id: b.id,
            at: b.at,
            finished: b.finished,
        })
        .collect()
}

/// Its carriers of the rules' kind, by the store each hauls from (`None`: given no route).
fn carriers(world: &World, own: &Own, rules: &PlanRules) -> Vec<(SimId, Option<SimId>)> {
    let Some(index) = world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let units = world.query::<(&SimUnit, &Hauler)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            units
                .get(e)
                .filter(|(u, _)| u.owner == own.player && u.kind == rules.logistics.carrier)
                .map(|(_, h)| (id, h.from))
        })
        .collect()
}

/// Routes for its idle carriers, carriers trained for outposts short of them, and an outpost set up
/// for a resource wanted that its base has no free node of.
pub fn run(ctx: &Ctx, wanted: &[Resource], rivals: &[Vec2], orders: &mut Orders) {
    let (world, data, own, rules) = (ctx.world, ctx.data, ctx.own, ctx.rules);
    let lg = &rules.logistics;
    if !nation::open_now(world, own.player, &lg.carrier) {
        return;
    }
    let posts = outposts(own, data, rules);
    let finished: Vec<&Outpost> = posts.iter().filter(|o| o.finished).collect();

    // Carriers: the idle ones to the outpost with fewest, then more trained where short.
    let carts = carriers(world, own, rules);
    let mut hauling: BTreeMap<SimId, u32> = finished.iter().map(|o| (o.id, 0)).collect();
    for (_, from) in &carts {
        if let Some(n) = from.and_then(|f| hauling.get_mut(&f)) {
            *n += 1;
        }
    }
    let idle: Vec<SimId> = carts
        .iter()
        .filter(|(c, from)| from.is_none() && !orders.is_busy(*c))
        .map(|(c, _)| *c)
        .collect();
    for cart in idle {
        let Some((&store, n)) = hauling.iter_mut().min_by_key(|(id, n)| (**n, **id)) else {
            break;
        };
        *n += 1;
        orders.give(
            CommandKind::Haul {
                units: vec![cart],
                from: store,
                to: None,
            },
            &[cart],
        );
    }
    let price = data.unit(&lg.carrier).map(|u| u.cost);
    for o in &finished {
        let Some(store) = own.buildings.iter().find(|b| b.id == o.id) else {
            continue;
        };
        let queued = store
            .jobs
            .iter()
            .filter(|j| **j == Job::Unit(lg.carrier.clone()))
            .count() as u32;
        let room = own.population.used < own.population.cap;
        if hauling[&o.id] + queued < lg.carriers
            && store.jobs.is_empty()
            && room
            && price.is_some_and(|p| orders.pay(p))
        {
            orders.give(
                CommandKind::Train {
                    building: o.id,
                    unit: lg.carrier.clone(),
                },
                &[],
            );
        }
    }

    // A new outpost, one at a time.
    if posts.len() >= lg.most as usize || posts.iter().any(|o| !o.finished) {
        return;
    }
    let Some(base) = own.base() else { return };
    let around: Vec<Vec2> = finished.iter().map(|o| o.at).collect();
    let worked = site::worked(own);
    for &r in wanted.iter().filter(|r| **r != Resource::Food) {
        if site::node_for(world, own, rules, r, base, &around, &worked).is_some() {
            continue;
        }
        let Some(node) = far_node(world, rules, r, base, rivals, &|at| !ctx.over_sea(at)) else {
            continue;
        };
        let Some(def) = data.buildings.get(&lg.store) else {
            return;
        };
        let Some(at) = site::spot_out(world, data, &lg.store, node, 2.0 * CELL_SIZE) else {
            continue;
        };
        let builders: Vec<SimId> = orders
            .spare(own, at)
            .iter()
            .take(rules.builders as usize)
            .map(|v| v.id)
            .collect();
        if !builders.is_empty() && orders.pay(def.cost) {
            tracing::info!(player = own.player.0, resource = ?r, x = at.x, z = at.y, "computer player sets up an outpost");
            orders.give(
                CommandKind::Build {
                    units: builders.clone(),
                    building: lg.store.clone(),
                    at,
                },
                &builders,
            );
        }
        return;
    }
}

/// The node of `resource` nearest `base` beyond the rules' reach and within their logistics'
/// `out_to`, nearer `base` than any rival building in `rivals`, `walked` to from `base`.
fn far_node(
    world: &World,
    rules: &PlanRules,
    resource: Resource,
    base: Vec2,
    rivals: &[Vec2],
    walked: &dyn Fn(Vec2) -> bool,
) -> Option<Vec2> {
    let index = world.get_resource::<SimIndex>()?;
    let nodes = world.query::<(&SimResource, &Transform)>();
    index
        .iter()
        .filter_map(|(id, e)| {
            nodes
                .get(e)
                .filter(|(n, _)| n.resource == resource && n.farm.is_none())
                .map(|(_, t)| (id, Vec2::new(t.position.x, t.position.z)))
        })
        .filter(|(_, at)| {
            let d = at.distance(base);
            d > rules.reach
                && d <= rules.logistics.out_to
                && rivals.iter().all(|r| r.distance(*at) > d)
                && walked(*at)
        })
        .min_by(|a, b| {
            a.1.distance(base)
                .total_cmp(&b.1.distance(base))
                .then(a.0.cmp(&b.0))
        })
        .map(|(_, at)| at)
}
