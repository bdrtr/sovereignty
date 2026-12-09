//! Claiming the map's open regions beside whatever is pursued (the plan rules' `claim`): its units
//! of the rules' tag — its scout — ride each to the nearest neutral region no one holds that it can
//! walk to, and stand on the flag until the region is its owner's; then on to the next. As a player
//! sends a rider round the flags before the armies come: the regions' points begin early (until
//! 2026-12-08 the computer players held nothing but their start region for the first ten minutes,
//! and the matches ran long). A region a rival holds is not theirs to take: wearing its meter down
//! is the army's.
//!
//! The claimers are kept out of the other orders of the weighing, and sent again at the rules'
//! `reorder` pace.

use gizmo::prelude::*;

use super::act::{Campaign, Ctx};
use super::orders::Orders;
use crate::sim::region::{RegionKind, Regions};
use crate::sim::{CommandKind, SimId, HZ};

/// How near its flag a claimer stands, flag radii: within it, it is taking the region.
const ON_FLAG: f32 = 0.5;

/// Sends its claimers on.
pub fn run(ctx: &Ctx, campaign: &mut Campaign, orders: &mut Orders) {
    let Some(claim) = ctx.rules.claim.as_ref() else {
        return;
    };
    let Some(regions) = ctx.world.get_resource::<Regions>() else {
        return;
    };
    let tagged = |kind: &str| {
        ctx.data
            .unit(kind)
            .is_some_and(|d| d.tags.contains(&claim.tag))
    };
    let mut claimers: Vec<(SimId, Vec2)> = ctx
        .own
        .soldiers
        .iter()
        .filter(|s| tagged(&s.kind))
        .map(|s| (s.id, s.at))
        .collect();
    claimers.sort_by_key(|(id, _)| *id);
    claimers.truncate(claim.most.map_or(usize::MAX, |m| m as usize));
    if claimers.is_empty() {
        return;
    }
    let open: Vec<Vec2> = regions
        .list
        .iter()
        .filter(|r| matches!(r.kind, RegionKind::Normal | RegionKind::Rich) && r.owner.is_none())
        .map(|r| r.centre)
        .collect();
    for (id, _) in &claimers {
        orders.hold(*id);
    }
    let paced = campaign
        .claimed_at
        .is_none_or(|at| ctx.step.saturating_sub(at) >= (ctx.rules.reorder * HZ as f32) as u64);
    if !paced {
        return;
    }
    let on_flag = ctx.data.rules.regions.flag_radius * ON_FLAG;
    // Of two as near, the one farther from its rivals' bases: a choice the same for every base,
    // however the map turns it.
    let rivals: Vec<Vec2> = regions
        .list
        .iter()
        .filter_map(|r| match r.kind {
            RegionKind::Start(p) if p != ctx.own.player => Some(r.centre),
            _ => None,
        })
        .collect();
    let from_rivals = |c: Vec2| {
        rivals
            .iter()
            .map(|r| r.distance(c))
            .fold(f32::INFINITY, f32::min)
    };
    let mut sent = false;
    for (id, at) in claimers {
        let Some(flag) = open
            .iter()
            .copied()
            .filter(|c| ctx.walks(at, *c))
            .min_by(|a, b| {
                a.distance(at)
                    .total_cmp(&b.distance(at))
                    .then(from_rivals(*b).total_cmp(&from_rivals(*a)))
            })
        else {
            continue;
        };
        if flag.distance(at) > on_flag {
            tracing::debug!(
                step = ctx.step,
                player = ctx.own.player.0,
                unit = id.0,
                x = flag.x,
                z = flag.y,
                "computer player sends a claimer to an open region"
            );
            orders.give(
                CommandKind::Move {
                    units: vec![id],
                    to: flag,
                },
                &[id],
            );
            sent = true;
        }
    }
    if sent {
        campaign.claimed_at = Some(ctx.step);
    }
}
