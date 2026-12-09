//! A computer player's Industrial Age (design document, section 4, "Sanayi Çağı"). Section 12 says
//! nothing of it, so what it does is its rules' (`data/ai/plan.ron`'s `industry`): from the age
//! its factory opens in, it raises factories by a town center, one at a time, where what they
//! make goes into the main stock, up to the rules' number or as many as it may have; each is set
//! to make what the stock is shortest of against the age's shares; and the age's technologies are
//! researched in the rules' order, one at a time, each at the least busy of its buildings that
//! may research it, skipping one it has no building for. The rail layer ([`super::rails`]) trains
//! the rules' locomotive in place of a wagon once it may.

use gizmo::prelude::*;

use super::orders::Orders;
use super::own::Own;
use super::site;
use crate::data::ai::{IndustryRules, Shares};
use crate::data::{GameData, PlanRules, Resource};
use crate::sim::{factory, nation, tech, CommandKind, Job, SimId, SimIndex};

/// Factories, what they make and the age's technologies, as far as its stock goes.
pub fn run(
    world: &World,
    data: &GameData,
    own: &Own,
    rules: &PlanRules,
    shares: Shares,
    orders: &mut Orders,
) {
    let ind = &rules.industry;
    if !nation::open_now(world, own.player, &ind.factory) {
        return;
    }
    raise(world, data, own, rules, orders);
    outputs(world, own, ind, shares, orders);
    research(world, data, own, ind, orders);
}

/// A factory more by a town center, if it has fewer than it wants and none going up.
fn raise(world: &World, data: &GameData, own: &Own, rules: &PlanRules, orders: &mut Orders) {
    let ind = &rules.industry;
    let Some(def) = data.buildings.get(&ind.factory) else {
        return;
    };
    let mine: Vec<&super::own::Building> = own
        .buildings
        .iter()
        .filter(|b| b.kind == ind.factory)
        .collect();
    let most = def.limit.map_or(ind.factories, |l| l.min(ind.factories)) as usize;
    if mine.len() >= most || mine.iter().any(|b| !b.finished) {
        return;
    }
    let Some(base) = own.base() else { return };
    let Some(at) = site::spot(world, data, own, &ind.factory, base, rules.build_near) else {
        return;
    };
    let builders: Vec<SimId> = orders
        .spare(own, at)
        .iter()
        .take(rules.builders as usize)
        .map(|v| v.id)
        .collect();
    if !builders.is_empty() && orders.pay(def.cost) {
        tracing::debug!(
            player = own.player.0,
            factories = mine.len() + 1,
            "computer player raises a factory"
        );
        orders.give(
            CommandKind::Build {
                units: builders.clone(),
                building: ind.factory.clone(),
                at,
            },
            &builders,
        );
    }
}

/// The resource its stock is shortest of against `shares`: the least held for its share.
pub fn shortest(own: &Own, shares: Shares) -> Resource {
    [
        (Resource::Food, shares.food),
        (Resource::Wood, shares.wood),
        (Resource::Gold, shares.gold),
    ]
    .into_iter()
    .filter(|(_, share)| *share > 0.0)
    .map(|(r, share)| (r, own.stock.whole(r) as f32 / share))
    .min_by(|a, b| a.1.total_cmp(&b.1))
    .map_or(factory::FIRST, |(r, _)| r)
}

/// Each finished factory set to make what the stock is shortest of, if it makes something else.
fn outputs(world: &World, own: &Own, ind: &IndustryRules, shares: Shares, orders: &mut Orders) {
    let want = shortest(own, shares);
    let Some(index) = world.get_resource::<SimIndex>() else {
        return;
    };
    for b in own
        .buildings
        .iter()
        .filter(|b| b.kind == ind.factory && b.finished)
    {
        let now = index.entity(b.id).and_then(|e| factory::output(world, e));
        if now.is_some_and(|r| r != want) {
            orders.give(
                CommandKind::SetOutput {
                    building: b.id,
                    resource: want,
                },
                &[],
            );
        }
    }
}

/// The first of the rules' technologies it may research now, at the least busy building of its
/// that may, unless one of them is under way.
fn research(world: &World, data: &GameData, own: &Own, ind: &IndustryRules, orders: &mut Orders) {
    if ind
        .techs
        .iter()
        .any(|t| own.queued(&Job::Tech(t.clone())) > 0)
    {
        return;
    }
    for t in &ind.techs {
        let Some(def) = data.techs.get(t) else {
            continue;
        };
        let at = own
            .buildings
            .iter()
            .filter(|b| b.finished && tech::available(world, own.player, &b.kind, def))
            .min_by_key(|b| (b.jobs.len(), b.id));
        let Some(at) = at else { continue };
        if orders.pay(def.cost) {
            tracing::debug!(player = own.player.0, tech = %t, "computer player researches an Industrial technology");
            orders.give(
                CommandKind::Research {
                    building: at.id,
                    tech: t.clone(),
                },
                &[],
            );
        }
        // The first it may research waits for its price; the others wait for it.
        return;
    }
}
