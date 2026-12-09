//! Holding regions (design document, section 12, "Muhafız: savunma ve bölge tutma"): a personality
//! with `guards` keeps that many soldiers on the flag point of each neutral region it holds. The
//! nearest spare soldiers that walk there are sent; while the region is its own they are kept out
//! of its army's orders, and one that has wandered off (after a rival, by its own stance) is sent
//! back at the rules' `reorder` pace. A region lost lets its guards go back to the army.

use std::collections::BTreeMap;

use gizmo::prelude::*;

use super::act::{army, Campaign, Ctx};
use super::orders::Orders;
use crate::sim::region::{RegionId, RegionKind, Regions};
use crate::sim::{CommandKind, SimId, HZ};

/// How far from its flag point a guard may stand before it is sent back, flag radii.
const STRAY: f32 = 3.0;

/// Its guards, by the region they hold (in its campaign).
pub type Guards = BTreeMap<RegionId, Vec<SimId>>;

/// Keeps its regions guarded.
pub fn run(ctx: &Ctx, campaign: &mut Campaign, orders: &mut Orders) {
    let wanted = ctx.personality.guards as usize;
    let Some(regions) = ctx.world.get_resource::<Regions>() else {
        return;
    };
    let held: Vec<(RegionId, Vec2)> = regions
        .list
        .iter()
        .filter(|r| {
            matches!(r.kind, RegionKind::Normal | RegionKind::Rich)
                && r.owner == Some(ctx.own.player)
        })
        .map(|r| (r.id, r.centre))
        .collect();
    let mut guards = std::mem::take(&mut campaign.guards);
    guards.retain(|region, _| held.iter().any(|(h, _)| h == region));
    if wanted == 0 {
        return;
    }
    let reach = ctx.data.rules.regions.flag_radius * STRAY;
    let paced = campaign.guarded_at.is_none_or(|at| {
        at == ctx.step || ctx.step.saturating_sub(at) >= (ctx.rules.reorder * HZ as f32) as u64
    });
    let mut sent = false;
    for (region, at) in held {
        let mut list: Vec<SimId> = guards.remove(&region).unwrap_or_default();
        list.retain(|id| ctx.own.soldiers.iter().any(|s| s.id == *id));
        for id in &list {
            orders.hold(*id);
        }
        let strayed: Vec<SimId> = list
            .iter()
            .copied()
            .filter(|id| {
                ctx.own
                    .soldiers
                    .iter()
                    .any(|s| s.id == *id && s.at.distance(at) > reach)
            })
            .collect();
        if paced && !strayed.is_empty() {
            orders.give(
                CommandKind::Move {
                    units: strayed.clone(),
                    to: at,
                },
                &strayed,
            );
            sent = true;
        }
        let short = wanted.saturating_sub(list.len());
        if short > 0 {
            let mut spare: Vec<(SimId, Vec2)> = army(ctx, orders, campaign)
                .into_iter()
                .filter(|(_, p)| ctx.walks(*p, at))
                .collect();
            spare.sort_by(|a, b| {
                a.1.distance(at)
                    .total_cmp(&b.1.distance(at))
                    .then(a.0.cmp(&b.0))
            });
            let new: Vec<SimId> = spare.into_iter().take(short).map(|(id, _)| id).collect();
            if !new.is_empty() {
                tracing::debug!(
                    step = ctx.step,
                    player = ctx.own.player.0,
                    region = region.0,
                    guards = new.len(),
                    "computer player guards a region it holds"
                );
                orders.give(
                    CommandKind::Move {
                        units: new.clone(),
                        to: at,
                    },
                    &new,
                );
                list.extend(new);
                sent = true;
            }
        }
        if !list.is_empty() {
            guards.insert(region, list);
        }
    }
    if sent {
        campaign.guarded_at = Some(ctx.step);
    }
    campaign.guards = guards;
}
