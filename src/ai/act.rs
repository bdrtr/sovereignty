//! Carrying out a plan's steps (section 12): each step whose preconditions hold becomes orders, in
//! the plan's order, the stock spent in that order — a step that cannot be paid for keeps its price
//! back from the later ones.
//!
//! - Villagers are trained at its idle town centers up to the age's target; soldiers at its idle
//!   buildings of the step's kind, the latest it may train there (the cheapest of those; army
//!   composition is a later layer's).
//! - A building goes up by the node its drop-off takes (a mill by the bushes) or near its town
//!   center, by the rules' number of villagers nearest the spot — unless one is already going up.
//! - A given unit (an opening's step) at its idle buildings that train it, up to a count.
//! - Technologies and the next age at an idle building of theirs.
//! - The army goes to war on the nearest rival building it knows of, or where a rival's base would
//!   stand on a map mirrored about its centre, as a player would guess; takes the nearest neutral
//!   region it does not hold; falls on the rival soldier in its base nearest its town center. An
//!   order to the army is given again only after the rules' `reorder` seconds.

use gizmo::prelude::*;

use super::orders::Orders;
use super::own::{worth, Own};
use super::perception::{Memory, Perception};
use super::plan::Act;
use super::site;
use crate::data::{GameData, PlanRules};
use crate::grid::CELL_SIZE;
use crate::sim::region::{RegionKind, Regions};
use crate::sim::{age, nation, CommandKind, Job, SimId, HZ};

/// What a computer player's army is about, between weighings.
#[derive(Clone, Debug, Default)]
pub struct Campaign {
    /// The step it last went to war.
    pub attacked_at: Option<u64>,
    /// The neutral regions it means to hold: one more than it held when it set out.
    pub regions_wanted: usize,
    /// The step its army was last given an order.
    pub ordered_at: Option<u64>,
}

/// What the steps are carried out with.
pub struct Ctx<'a> {
    pub world: &'a World,
    pub data: &'a GameData,
    pub own: &'a Own,
    pub known: &'a Perception,
    pub rules: &'a PlanRules,
    /// The villagers wanted in its age, and the unit a villager is.
    pub villagers: u32,
    pub villager: &'a str,
    pub step: u64,
}

/// Its land soldiers.
fn army(ctx: &Ctx) -> Vec<SimId> {
    ctx.own.soldiers.iter().filter(|s| ctx.data.unit(&s.kind).is_some_and(|d| d.water.is_none())).map(|s| s.id).collect()
}

/// The soldier to train at a building of `kind`: the latest it may train there, then the cheapest,
/// then by id.
fn soldier(ctx: &Ctx, kind: &str) -> Option<String> {
    let def = ctx.data.buildings.get(kind)?;
    def.trains
        .iter()
        .filter(|u| army_unit(ctx.data, ctx.rules, u) && nation::open_now(ctx.world, ctx.own.player, u))
        .filter_map(|u| ctx.data.unit(u).map(|d| (d.age, d.cost.food + d.cost.wood + d.cost.gold, u.clone())))
        .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)))
        .map(|(.., u)| u)
}

/// Whether a unit of `kind` is trained as the army: a soldier, not tagged as kept out of it.
pub fn army_unit(data: &GameData, rules: &PlanRules, kind: &str) -> bool {
    worth(data, kind) > 0.0 && !data.unit(kind).is_some_and(|d| d.tags.iter().any(|t| rules.not_army.contains(t)))
}

/// Whether the army may be given another order now.
fn may_order(ctx: &Ctx, campaign: &Campaign) -> bool {
    campaign.ordered_at.is_none_or(|at| ctx.step.saturating_sub(at) >= (ctx.rules.reorder * HZ as f32) as u64)
}

/// Orders for the `ready` steps, in order.
pub fn carry_out(ctx: &Ctx, ready: &[Act], memory: &mut Memory, campaign: &mut Campaign, orders: &mut Orders) {
    let own = ctx.own;
    let Some(base) = own.base() else { return };
    let room = || own.population.used < own.population.cap;
    for act in ready {
        match act {
            Act::TrainVillagers => {
                let Some(price) = ctx.data.unit(ctx.villager).map(|d| d.cost) else { continue };
                let queued = own.queued(&Job::Unit(ctx.villager.to_string()));
                for tc in own.centres().filter(|c| c.jobs.is_empty()) {
                    if own.villagers.len() + queued < ctx.villagers as usize && room() && orders.pay(price) {
                        orders.give(CommandKind::Train { building: tc.id, unit: ctx.villager.to_string() }, &[]);
                    }
                }
            }
            Act::TrainArmy(kind) => {
                for b in own.buildings.iter().filter(|b| &b.kind == kind && b.finished && b.jobs.is_empty()) {
                    let Some(unit) = soldier(ctx, kind) else { continue };
                    let Some(price) = ctx.data.unit(&unit).map(|d| d.cost) else { continue };
                    if room() && orders.pay(price) {
                        orders.give(CommandKind::Train { building: b.id, unit }, &[]);
                    }
                }
            }
            Act::Train { unit, count } => {
                let Some(price) = ctx.data.unit(unit).map(|d| d.cost) else { continue };
                if !nation::open_now(ctx.world, own.player, unit) {
                    continue;
                }
                let mut have = own.units.get(unit).copied().unwrap_or(0) + own.queued(&Job::Unit(unit.clone()));
                let trains = |kind: &str| ctx.data.buildings.get(kind).is_some_and(|d| d.trains.contains(unit));
                for b in own.buildings.iter().filter(|b| b.finished && b.jobs.is_empty() && trains(&b.kind)) {
                    if have < *count as usize && room() && orders.pay(price) {
                        orders.give(CommandKind::Train { building: b.id, unit: unit.clone() }, &[]);
                        have += 1;
                    }
                }
            }
            Act::Build(kind) => {
                let Some(def) = ctx.data.buildings.get(kind) else { continue };
                if own.going_up(kind) {
                    continue;
                }
                let near = if def.accepts.is_empty() { None } else { site::drop_off_near(ctx.world, ctx.data, own, &def.accepts, base, ctx.rules.reach) };
                let reach = if near.is_some() { 2.0 * CELL_SIZE } else { ctx.rules.build_near };
                let Some(at) = site::spot(ctx.world, ctx.data, own, kind, near.unwrap_or(base), reach) else { continue };
                let builders: Vec<SimId> = orders.spare(own, at).iter().take(ctx.rules.builders as usize).map(|v| v.id).collect();
                if !builders.is_empty() && orders.pay(def.cost) {
                    orders.give(CommandKind::Build { units: builders.clone(), building: kind.clone(), at }, &builders);
                }
            }
            Act::Research(tech) => {
                let Some(def) = ctx.data.techs.get(tech) else { continue };
                let at = nation::stands_in(ctx.world, own.player, &def.building).unwrap_or_else(|| def.building.clone());
                if let Some(b) = own.buildings.iter().find(|b| b.kind == at && b.finished && b.jobs.is_empty()) {
                    if orders.pay(def.cost) {
                        orders.give(CommandKind::Research { building: b.id, tech: tech.clone() }, &[]);
                    }
                }
            }
            Act::Advance => {
                let Some(next) = age::next(ctx.data, own.age) else { continue };
                if let Some(tc) = own.centres().find(|c| c.jobs.is_empty()) {
                    if orders.pay(next.cost) {
                        orders.give(CommandKind::Advance { building: tc.id }, &[]);
                    }
                }
            }
            Act::Attack => {
                let units = army(ctx);
                if units.is_empty() {
                    continue;
                }
                let target = memory.buildings.iter().min_by(|a, b| a.1.distance(base).total_cmp(&b.1.distance(base)).then(a.0.cmp(b.0)));
                let order = match target {
                    Some((&id, _)) => CommandKind::Attack { units, target: id },
                    // A map mirrored about its centre: the rival's base where its own is turned half
                    // round.
                    None => CommandKind::Move { units, to: -base },
                };
                tracing::debug!(step = ctx.step, player = own.player.0, ?order, "computer player goes to war");
                orders.give(order, &[]);
                campaign.attacked_at = Some(ctx.step);
                campaign.ordered_at = Some(ctx.step);
                memory.last_war = ctx.step;
            }
            Act::TakeRegion => {
                let units = army(ctx);
                if units.is_empty() || !may_order(ctx, campaign) {
                    continue;
                }
                let target = ctx.world.get_resource::<Regions>().and_then(|r| {
                    r.list
                        .iter()
                        .filter(|r| matches!(r.kind, RegionKind::Normal | RegionKind::Rich) && r.owner != Some(own.player))
                        .min_by(|a, b| a.centre.distance(base).total_cmp(&b.centre.distance(base)).then(a.id.cmp(&b.id)))
                        .map(|r| r.centre)
                });
                if let Some(to) = target {
                    orders.give(CommandKind::Move { units, to }, &[]);
                    campaign.ordered_at = Some(ctx.step);
                }
            }
            Act::Defend => {
                let units = army(ctx);
                if units.is_empty() || !may_order(ctx, campaign) {
                    continue;
                }
                if let Some(&(target, _)) = ctx.known.intruders.iter().min_by(|a, b| a.1.distance(base).total_cmp(&b.1.distance(base)).then(a.0.cmp(&b.0))) {
                    orders.give(CommandKind::Attack { units, target }, &[]);
                    campaign.ordered_at = Some(ctx.step);
                }
            }
        }
    }
}
