//! What a computer player does at sea (design document, section 12, "Lojistik ve deniz": "Kıyı
//! haritalarında balık ekonomisi ve deniz bölgeleri için ayrı bir 'deniz hakimiyeti' puanı
//! vardır"). With a shore within its rules' reach of its town center:
//!
//! - **Fish**: a harbour on the shore nearest its base, the rules' fishing boats trained there,
//!   and each idle boat sent to the nearest fish with room for one more.
//! - **Sea control**: the share of the map's sea regions it holds, 0 to 1. From the dockyard's age
//!   it keeps as many warships as the rivals' it knows of, and at least the rules' number times
//!   the share it does not hold; a dockyard goes up for them, and they are sent, at the army's
//!   reorder pace, to the nearest sea region not its own (a warship takes a sea region's flag by
//!   standing at it).
//!
//! A landing (section 12: "Takımada'da çıkarma planlar") is [`super::landing`]'s.

use gizmo::prelude::*;

use super::act::{Campaign, Ctx};
use super::orders::Orders;
use super::own::Own;
use super::site;
use crate::data::{GameData, PlanRules};
use crate::sim::region::{RegionKind, Regions};
use crate::sim::worker::{Task, Worker};
use crate::sim::{nation, CommandKind, Job, SimId, SimIndex, SimResource, SimUnit, HZ};

/// The share of the map's sea regions `own`'s player holds; `None` on a map with none.
pub fn sea_control(world: &World, own: &Own) -> Option<f32> {
    let regions = world.get_resource::<Regions>()?;
    let sea: Vec<_> = regions
        .list
        .iter()
        .filter(|r| r.kind == RegionKind::Sea)
        .collect();
    (!sea.is_empty()).then(|| {
        sea.iter().filter(|r| r.owner == Some(own.player)).count() as f32 / sea.len() as f32
    })
}

/// Its harbour and fishing boats, its dockyard and warships, and the warships' orders.
pub fn run(ctx: &Ctx, campaign: &mut Campaign, orders: &mut Orders) {
    let (world, data, own, rules, known, step) =
        (ctx.world, ctx.data, ctx.own, ctx.rules, ctx.known, ctx.step);
    let nv = &rules.naval;
    let Some(base) = own.base() else { return };
    if !nation::open_now(world, own.player, &nv.harbour) {
        return;
    }
    let harbour = own.buildings.iter().find(|b| b.kind == nv.harbour);
    let Some(harbour) = harbour else {
        raise(world, data, own, rules, &nv.harbour, base, orders);
        return;
    };
    if !harbour.finished {
        return;
    }
    fish(world, data, own, rules, harbour, orders);

    // Sea control.
    let Some(control) = sea_control(world, own) else {
        return;
    };
    if !nation::open_now(world, own.player, &nv.dockyard) {
        return;
    }
    let afloat = |kind: &str| data.unit(kind).is_some_and(|u| u.water.is_some());
    let rival_ships: u32 = known
        .enemy_units
        .iter()
        .filter(|(k, _)| afloat(k))
        .map(|(_, n)| n)
        .sum();
    let wanted = ((nv.warships as f32 * (1.0 - control)).ceil() as u32).max(rival_ships) as usize;
    let fleet: Vec<(SimId, Vec2)> = own
        .soldiers
        .iter()
        .filter(|s| afloat(&s.kind))
        .map(|s| (s.id, s.at))
        .collect();
    let Some(dockyard) = own.buildings.iter().find(|b| b.kind == nv.dockyard) else {
        if wanted > 0 {
            raise(world, data, own, rules, &nv.dockyard, base, orders);
        }
        return;
    };
    if dockyard.finished
        && dockyard.jobs.is_empty()
        && fleet.len() < wanted
        && own.population.used < own.population.cap
    {
        let ship = super::army::pick(
            world,
            data,
            rules,
            own,
            known,
            &nv.dockyard,
            ctx.level.counters,
        );
        if let Some((ship, price)) = ship.and_then(|s| data.unit(&s).map(|d| (s, d.cost))) {
            if orders.pay(price) {
                orders.give(
                    CommandKind::Train {
                        building: dockyard.id,
                        unit: ship,
                    },
                    &[],
                );
            }
        }
    }
    let due = campaign
        .fleet_ordered_at
        .is_none_or(|at| step.saturating_sub(at) >= (rules.reorder * HZ as f32) as u64);
    if fleet.is_empty() || !due {
        return;
    }
    let Some(centre) = fleet
        .iter()
        .map(|(_, at)| *at)
        .reduce(|a, b| a + b)
        .map(|s| s / fleet.len() as f32)
    else {
        return;
    };
    let open = world.get_resource::<Regions>().and_then(|r| {
        r.list
            .iter()
            .filter(|r| r.kind == RegionKind::Sea && r.owner != Some(own.player))
            .min_by(|a, b| {
                a.centre
                    .distance(centre)
                    .total_cmp(&b.centre.distance(centre))
                    .then(a.id.cmp(&b.id))
            })
            .map(|r| r.centre)
    });
    if let Some(to) = open {
        let units: Vec<SimId> = fleet.iter().map(|(id, _)| *id).collect();
        tracing::debug!(
            step,
            player = own.player.0,
            ships = units.len(),
            control,
            "computer player's fleet goes for a sea region"
        );
        orders.give(
            CommandKind::Move {
                units: units.clone(),
                to,
            },
            &units,
        );
        campaign.fleet_ordered_at = Some(step);
    }
}

/// A shore building of `kind` on the shore nearest `base`, by the nearest spare villagers.
fn raise(
    world: &World,
    data: &GameData,
    own: &Own,
    rules: &PlanRules,
    kind: &str,
    base: Vec2,
    orders: &mut Orders,
) {
    let Some(def) = data.buildings.get(kind) else {
        return;
    };
    let Some(at) = site::spot_shore(world, data, kind, base, rules.naval.shore_within) else {
        return;
    };
    let builders: Vec<SimId> = orders
        .spare(own, at)
        .iter()
        .take(rules.builders as usize)
        .map(|v| v.id)
        .collect();
    if !builders.is_empty() && orders.pay(def.cost) {
        tracing::info!(
            player = own.player.0,
            building = kind,
            x = at.x,
            z = at.y,
            "computer player builds on the shore"
        );
        orders.give(
            CommandKind::Build {
                units: builders.clone(),
                building: kind.to_string(),
                at,
            },
            &builders,
        );
    }
}

/// Fishing boats trained up to the rules' number, and the idle ones sent to fish.
fn fish(
    world: &World,
    data: &GameData,
    own: &Own,
    rules: &PlanRules,
    harbour: &super::own::Building,
    orders: &mut Orders,
) {
    let nv = &rules.naval;
    let Some(index) = world.get_resource::<SimIndex>() else {
        return;
    };
    let boats: Vec<(SimId, Task)> = {
        let units = world.query::<(&SimUnit, &Worker)>();
        index
            .iter()
            .filter_map(|(id, e)| {
                units
                    .get(e)
                    .filter(|(u, _)| u.owner == own.player && u.kind == nv.boat)
                    .map(|(_, w)| (id, w.task.clone()))
            })
            .collect()
    };
    let queued = harbour
        .jobs
        .iter()
        .filter(|j| **j == Job::Unit(nv.boat.clone()))
        .count();
    if boats.len() + queued < nv.boats as usize
        && harbour.jobs.is_empty()
        && own.population.used < own.population.cap
        && data.unit(&nv.boat).is_some_and(|u| orders.pay(u.cost))
    {
        orders.give(
            CommandKind::Train {
                building: harbour.id,
                unit: nv.boat.clone(),
            },
            &[],
        );
    }
    let mut on: Vec<SimId> = boats
        .iter()
        .filter_map(|(_, t)| {
            if let Task::ToNode(n) | Task::Gathering(n) = t {
                Some(*n)
            } else {
                None
            }
        })
        .collect();
    let fish: Vec<(SimId, Vec2)> = {
        let nodes = world.query::<(&SimResource, &Transform)>();
        let afloat = |kind: &str| data.resources.get(kind).is_some_and(|r| r.water.is_some());
        index
            .iter()
            .filter_map(|(id, e)| {
                nodes
                    .get(e)
                    .filter(|(n, _)| afloat(&n.kind))
                    .map(|(_, t)| (id, Vec2::new(t.position.x, t.position.z)))
            })
            .collect()
    };
    let idle: Vec<SimId> = boats
        .iter()
        .filter(|(b, t)| *t == Task::Idle && !orders.is_busy(*b))
        .map(|(b, _)| *b)
        .collect();
    for boat in idle {
        let room = |id: SimId| on.iter().filter(|n| **n == id).count() < rules.per_node as usize;
        let Some(&(node, _)) = fish.iter().filter(|(id, _)| room(*id)).min_by(|a, b| {
            a.1.distance(harbour.at)
                .total_cmp(&b.1.distance(harbour.at))
                .then(a.0.cmp(&b.0))
        }) else {
            break;
        };
        on.push(node);
        orders.give(
            CommandKind::Gather {
                units: vec![boat],
                node,
            },
            &[boat],
        );
    }
}
