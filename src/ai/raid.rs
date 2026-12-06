//! Raids on the rivals' logistics (design document, section 12: "Rakibin taşıyıcılarını ve ray
//! hatlarını baskın hedefi olarak puanlar"): while it is not defending its base, a computer player
//! that knows of a rival's carrier or logistics building ([`Memory::haulage`]) sends a small party
//! of its riders at the one nearest them — a carrier before a building, as one hauling now costs
//! the rival most — and keeps those riders out of its army's orders until the target is gone or
//! forgotten, or the riders are.

use gizmo::prelude::*;

use super::act::Campaign;
use super::orders::Orders;
use super::own::Own;
use super::perception::Memory;
use crate::data::{GameData, PlanRules};
use crate::sim::{CommandKind, SimId};

/// Its raid, kept going or begun.
pub fn run(data: &GameData, own: &Own, rules: &PlanRules, memory: &Memory, defending: bool, campaign: &mut Campaign, orders: &mut Orders) {
    let r = &rules.raid;
    campaign.raiders.retain(|id| own.soldiers.iter().any(|s| s.id == *id));
    let under_way = campaign.raid_target.is_some_and(|t| memory.haulage.contains_key(&t)) && !campaign.raiders.is_empty();
    if under_way {
        for id in &campaign.raiders {
            orders.hold(*id);
        }
        return;
    }
    campaign.raid_target = None;
    campaign.raiders.clear();
    if defending || memory.haulage.is_empty() {
        return;
    }
    let rider = |kind: &str| data.unit(kind).is_some_and(|u| u.tags.contains(&r.tag) && !u.tags.iter().any(|t| rules.not_army.contains(t)));
    let riders: Vec<(SimId, Vec2)> = own.soldiers.iter().filter(|s| rider(&s.kind) && !orders.is_busy(s.id)).map(|s| (s.id, s.at)).collect();
    if riders.len() < r.least as usize {
        return;
    }
    let centre = riders.iter().map(|(_, at)| *at).sum::<Vec2>() / riders.len() as f32;
    let Some((&target, h)) = memory.haulage.iter().min_by(|a, b| (!a.1.carrier).cmp(&!b.1.carrier).then(a.1.at.distance(centre).total_cmp(&b.1.at.distance(centre))).then(a.0.cmp(b.0))) else { return };
    let mut party = riders;
    party.sort_by(|a, b| a.1.distance(h.at).total_cmp(&b.1.distance(h.at)).then(a.0.cmp(&b.0)));
    let units: Vec<SimId> = party.into_iter().take(r.party as usize).map(|(id, _)| id).collect();
    tracing::debug!(player = own.player.0, target = target.0, carrier = h.carrier, riders = units.len(), "computer player raids the rival's logistics");
    orders.give(CommandKind::Attack { units: units.clone(), target }, &units);
    campaign.raid_target = Some(target);
    campaign.raiders = units;
}
