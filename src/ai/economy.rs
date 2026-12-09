//! What a computer player's villagers do whatever it pursues (the 15-minute economy's script made
//! general): a foundation nobody builds gets a builder; a house goes up when the population nears
//! its cap; an idle villager goes to the resource furthest below the age's share — food from a
//! field of its own nobody works, else wild food near the town center, else a new farm; and one
//! worker a weighing moves from the resource furthest over its share to the one furthest under.
//! A resource a step could not be paid for gets the rules' `short_shift` more of the share (the
//! shares then scaled back to one), so the villagers go where the plan is waiting. A villager whose node lies beyond the rules' reach of its town centers — one that went on, as
//! workers do, to the next node of the kind, perhaps in a rival's base — is sent to work as an
//! idle one is — unless it lies about one of its outposts' stores ([`super::logistics`]).

use gizmo::prelude::*;

use super::orders::Orders;
use super::own::Own;
use super::site;
use crate::data::ai::Shares;
use crate::data::{GameData, PlanRules, Resource};
use crate::sim::{CommandKind, Task};

const RESOURCES: [Resource; 3] = [Resource::Food, Resource::Wood, Resource::Gold];

/// Builders for its foundations nobody is building; a line's pieces are its layers' to build, one
/// after the next ([`super::rails`]).
pub fn builders(own: &Own, data: &GameData, orders: &mut Orders) {
    let line = |kind: &str| data.buildings.get(kind).is_some_and(|d| d.line);
    for site in own
        .buildings
        .iter()
        .filter(|b| !b.finished && !line(&b.kind))
    {
        let built = own.villagers.iter().any(|v| v.task == Task::Build(site.id));
        if built {
            continue;
        }
        if let Some(v) = orders.spare(own, site.at).first().map(|v| v.id) {
            orders.give(
                CommandKind::Construct {
                    units: vec![v],
                    site: site.id,
                },
                &[v],
            );
        }
    }
}

/// A house, when the population nears its cap and none is going up.
pub fn houses(world: &World, data: &GameData, own: &Own, rules: &PlanRules, orders: &mut Orders) {
    let pop = own.population;
    if pop.cap >= pop.used + rules.house_margin
        || pop.cap >= data.rules.pop_cap
        || own.going_up(&rules.house)
    {
        return;
    }
    raise(world, data, own, rules, &rules.house, orders);
}

/// A building of `kind` near its town center, by the nearest spare villager, if it can be paid
/// for and there is room.
fn raise(
    world: &World,
    data: &GameData,
    own: &Own,
    rules: &PlanRules,
    kind: &str,
    orders: &mut Orders,
) -> bool {
    let (Some(base), Some(def)) = (own.base(), data.buildings.get(kind)) else {
        return false;
    };
    let Some(at) = site::spot(world, data, own, kind, base, rules.build_near) else {
        return false;
    };
    let Some(v) = orders.spare(own, at).first().map(|v| v.id) else {
        return false;
    };
    if !orders.pay(def.cost) {
        return false;
    }
    orders.give(
        CommandKind::Build {
            units: vec![v],
            building: kind.to_string(),
            at,
        },
        &[v],
    );
    true
}

/// Idle villagers to work, and one worker moved toward `shares` (the age's, or an opening's).
pub fn workers(
    world: &World,
    data: &GameData,
    own: &Own,
    rules: &PlanRules,
    shares: Shares,
    orders: &mut Orders,
) {
    let Some(base) = own.base() else { return };
    let short = orders.short;
    let raw = |r: Resource| {
        let (s, missing) = match r {
            Resource::Food => (shares.food, short.food),
            Resource::Wood => (shares.wood, short.wood),
            Resource::Gold => (shares.gold, short.gold),
        };
        s + if missing > 0 { rules.short_shift } else { 0.0 }
    };
    let sum: f32 = RESOURCES.iter().map(|r| raw(*r)).sum();
    let share = |r: Resource| raw(r) / sum.max(f32::EPSILON);
    let total = own.villagers.len() as f32;
    let mut working: Vec<(Resource, f32)> = RESOURCES
        .iter()
        .map(|&r| {
            (
                r,
                own.villagers.iter().filter(|v| v.works == Some(r)).count() as f32,
            )
        })
        .collect();
    let gap = |working: &[(Resource, f32)], r: Resource| {
        share(r) * total - working.iter().find(|w| w.0 == r).map_or(0.0, |w| w.1)
    };
    let mut worked = site::worked(own);
    let around: Vec<Vec2> = super::logistics::outposts(own, data, rules)
        .iter()
        .filter(|o| o.finished)
        .map(|o| o.at)
        .collect();
    let node =
        |r: Resource, worked: &[_]| site::node_for(world, own, rules, r, base, &around, worked);
    let mut farm_laid = own.going_up(&rules.farm);
    let lay_farm = |by: crate::sim::SimId, orders: &mut Orders| -> Option<CommandKind> {
        let at = site::spot(world, data, own, &rules.farm, base, rules.build_near)?;
        let price = data.buildings.get(&rules.farm)?.cost;
        orders.pay(price).then(|| CommandKind::Build {
            units: vec![by],
            building: rules.farm.clone(),
            at,
        })
    };

    let astray = |v: &&super::own::Villager| {
        v.node_at.is_some_and(|n| {
            !own.in_base(n, rules.reach)
                && !around
                    .iter()
                    .any(|s| s.distance(n) <= rules.logistics.around)
        })
    };
    let idle: Vec<_> = own
        .villagers
        .iter()
        .filter(|v| (v.task == Task::Idle || astray(v)) && !orders.is_busy(v.id))
        .collect();
    for v in idle {
        let Some(want) = RESOURCES
            .iter()
            .copied()
            .max_by(|a, b| gap(&working, *a).total_cmp(&gap(&working, *b)))
        else {
            continue;
        };
        let order = match (want, node(want, &worked)) {
            (_, Some(n)) => Some((
                CommandKind::Gather {
                    units: vec![v.id],
                    node: n,
                },
                Some(n),
            )),
            (Resource::Food, None) if !farm_laid => {
                farm_laid = true;
                lay_farm(v.id, orders).map(|o| (o, None))
            }
            _ => node(Resource::Wood, &worked).map(|n| {
                (
                    CommandKind::Gather {
                        units: vec![v.id],
                        node: n,
                    },
                    Some(n),
                )
            }),
        };
        if let Some((order, n)) = order {
            worked.extend(n);
            orders.give(order, &[v.id]);
            if let Some(w) = working.iter_mut().find(|w| w.0 == want) {
                w.1 += 1.0;
            }
        }
    }

    // One worker from the resource furthest over its share to the one furthest under.
    let under = RESOURCES
        .iter()
        .copied()
        .max_by(|a, b| gap(&working, *a).total_cmp(&gap(&working, *b)));
    let over = RESOURCES
        .iter()
        .copied()
        .min_by(|a, b| gap(&working, *a).total_cmp(&gap(&working, *b)));
    if let (Some(under), Some(over)) = (under, over) {
        if gap(&working, under) >= 1.0 && gap(&working, over) <= -1.0 {
            let mover = own
                .villagers
                .iter()
                .find(|v| {
                    matches!(v.task, Task::Gathering(_) | Task::ToNode(_))
                        && v.works == Some(over)
                        && !orders.is_busy(v.id)
                })
                .map(|v| v.id);
            let order = match (mover, node(under, &worked)) {
                (Some(mover), Some(n)) => Some(CommandKind::Gather {
                    units: vec![mover],
                    node: n,
                }),
                (Some(mover), None) if under == Resource::Food && !farm_laid => {
                    lay_farm(mover, orders)
                }
                _ => None,
            };
            if let (Some(order), Some(mover)) = (order, mover) {
                orders.give(order, &[mover]);
            }
        }
    }
}
