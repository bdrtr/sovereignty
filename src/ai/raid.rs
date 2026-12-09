//! Raids on the rivals' logistics (design document, section 12: "Rakibin taşıyıcılarını ve ray
//! hatlarını baskın hedefi olarak puanlar"): while it is not defending its base, a computer player
//! that knows of a rival's carrier or logistics building ([`Memory::haulage`]) sends a small party
//! of its riders at the one nearest them — a carrier before a building, as one hauling now costs
//! the rival most — and keeps those riders out of its army's orders until the target is gone or
//! forgotten, or the riders are. At a difficulty that hunts ("köylü avlama"), or for a personality
//! that does (the raider), a rival's villager seen away from their town centers ([`Memory::prey`])
//! is a target too, after a carrier and before a building; at a difficulty that makes no raids, or
//! while it holds off, none go.

use gizmo::prelude::*;

use super::act::{Campaign, Ctx};
use super::orders::Orders;
use super::perception::Memory;
use crate::sim::{CommandKind, SimId};

/// Its raid, kept going or begun.
pub fn run(
    ctx: &Ctx,
    memory: &Memory,
    defending: bool,
    campaign: &mut Campaign,
    orders: &mut Orders,
) {
    let (data, own, rules) = (ctx.data, ctx.own, ctx.rules);
    let r = &rules.raid;
    let hunts = ctx.level.hunts || ctx.personality.hunts;
    campaign
        .raiders
        .retain(|id| own.soldiers.iter().any(|s| s.id == *id));
    let known =
        |t: &SimId| memory.haulage.contains_key(t) || (hunts && memory.prey.contains_key(t));
    let under_way = campaign.raid_target.is_some_and(|t| known(&t)) && !campaign.raiders.is_empty();
    if under_way {
        for id in &campaign.raiders {
            orders.hold(*id);
        }
        return;
    }
    campaign.raid_target = None;
    campaign.raiders.clear();
    if defending || !ctx.level.raids || ctx.holding_off() {
        return;
    }
    let rider = |kind: &str| {
        data.unit(kind).is_some_and(|u| {
            u.tags.contains(&r.tag) && !u.tags.iter().any(|t| rules.not_army.contains(t))
        })
    };
    let riders: Vec<(SimId, Vec2)> = own
        .soldiers
        .iter()
        .filter(|s| rider(&s.kind) && !orders.is_busy(s.id))
        .map(|s| (s.id, s.at))
        .collect();
    if riders.len() < r.least as usize {
        return;
    }
    let centre = riders.iter().map(|(_, at)| *at).sum::<Vec2>() / riders.len() as f32;
    // Carriers first, then villagers, then buildings; the nearest of each.
    let targets = memory
        .haulage
        .iter()
        .map(|(id, h)| (*id, h.at, if h.carrier { 0 } else { 2 }))
        .chain(
            memory
                .prey
                .iter()
                .filter(|_| hunts)
                .map(|(id, v)| (*id, v.at, 1)),
        );
    let Some((target, at, rank)) = targets.min_by(|a, b| {
        a.2.cmp(&b.2)
            .then(a.1.distance(centre).total_cmp(&b.1.distance(centre)))
            .then(a.0.cmp(&b.0))
    }) else {
        return;
    };
    let mut party = riders;
    party.sort_by(|a, b| {
        a.1.distance(at)
            .total_cmp(&b.1.distance(at))
            .then(a.0.cmp(&b.0))
    });
    let units: Vec<SimId> = party
        .into_iter()
        .take(r.party as usize)
        .map(|(id, _)| id)
        .collect();
    tracing::debug!(
        player = own.player.0,
        target = target.0,
        villager = rank == 1,
        carrier = rank == 0,
        riders = units.len(),
        "computer player raids the rival"
    );
    orders.give(
        CommandKind::Attack {
            units: units.clone(),
            target,
        },
        &units,
    );
    campaign.raid_target = Some(target);
    campaign.raiders = units;
}
