//! Carrying out a plan's steps (section 12): each step whose preconditions hold becomes orders, in
//! the plan's order, the stock spent in that order — a step that cannot be paid for keeps its price
//! back from the later ones.
//!
//! - Villagers are trained at its idle town centers up to the age's target; soldiers at its idle
//!   buildings of the step's kind, the counter its army lacks most or else the latest it may
//!   train there — at a difficulty that does not answer, the one it has fewest of
//!   ([`super::army`]).
//! - A building goes up by the node its drop-off takes (a mill by the bushes) or near its town
//!   center, by the rules' number of villagers nearest the spot — unless one is already going up.
//! - A given unit (an opening's step) at its idle buildings that train it, up to a count.
//! - Technologies and the next age at an idle building of theirs.
//! - The army goes to war on the nearest rival building it knows of, or where a rival's base would
//!   stand on a map mirrored about its centre, as a player would guess — on as many fronts as its
//!   difficulty has, and not while the difficulty holds it off; takes the nearest
//!   region it does not hold — one it can walk to first, and while held off none a rival holds;
//!   falls on the rival soldier in its base nearest its town center. An order to the army is given again only after the rules' `reorder`
//!   seconds. Its soldiers on other land than where they are sent go by sea ([`super::landing`]);
//!   it defends with those on its base's.

use gizmo::prelude::*;

use super::landing::{Parts, Voyage};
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
    /// The raid under way ([`super::raid`]): what it is after, and who.
    pub raid_target: Option<SimId>,
    pub raiders: Vec<SimId>,
    /// The step its fleet was last given an order ([`super::naval`]).
    pub fleet_ordered_at: Option<u64>,
    /// Where the army was sent across the water at the last weighing, and the voyage taking it
    /// there ([`super::landing`]).
    pub over_sea: Option<Vec2>,
    pub voyage: Option<Voyage>,
    /// The step its soldiers ashore away from its base were last given an order.
    pub ashore_at: Option<u64>,
    /// The soldiers it keeps on the regions it holds, and when they were last sent
    /// ([`super::guard`]).
    pub guards: super::guard::Guards,
    pub guarded_at: Option<u64>,
    /// The step its claimers were last sent on ([`super::claim`]).
    pub claimed_at: Option<u64>,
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
    /// The land's pieces a unit walks between.
    pub parts: &'a Parts,
    /// The match's difficulty.
    pub level: &'a crate::data::Difficulty,
    /// Its personality.
    pub personality: &'a crate::data::ai::Personality,
}

impl Ctx<'_> {
    /// Whether its difficulty still holds it off war (Easy's first ten minutes).
    pub fn holding_off(&self) -> bool {
        self.step < (self.level.holds_off * HZ as f32) as u64
    }

    /// Whether a unit walks from `from` to `to`: on a map of one piece of land always; else when
    /// both are on the same piece, or either is not on land.
    pub fn walks(&self, from: Vec2, to: Vec2) -> bool {
        let Some(nav) = self
            .world
            .get_resource::<gizmo::ai::NavGrid>()
            .filter(|_| self.parts.count() > 1)
        else {
            return true;
        };
        let (a, b) = (self.parts.at(&nav, from), self.parts.at(&nav, to));
        a == 0 || b == 0 || a == b
    }

    /// Whether `to` lies across the water from its base.
    pub fn over_sea(&self, to: Vec2) -> bool {
        self.own.base().is_some_and(|base| !self.walks(base, to))
    }
}

/// Its land soldiers, where they are, but those with orders of their own (raiders, those ashore
/// with work there) and those boarding a transport.
pub(super) fn army(ctx: &Ctx, orders: &Orders, campaign: &Campaign) -> Vec<(SimId, Vec2)> {
    let boarding = campaign
        .voyage
        .as_ref()
        .filter(|v| !v.sailed)
        .map_or(&[][..], |v| &v.units[..]);
    ctx.own
        .soldiers
        .iter()
        .filter(|s| {
            ctx.data.unit(&s.kind).is_some_and(|d| d.water.is_none())
                && !orders.is_busy(s.id)
                && !boarding.contains(&s.id)
        })
        .map(|s| (s.id, s.at))
        .collect()
}

/// Of `units`, those that walk to `to`; if some do not, the army is wanted there across the water
/// (the first such place this weighing).
fn walkers(ctx: &Ctx, units: &[(SimId, Vec2)], to: Vec2, campaign: &mut Campaign) -> Vec<SimId> {
    let walk: Vec<SimId> = units
        .iter()
        .filter(|(_, at)| ctx.walks(*at, to))
        .map(|(id, _)| *id)
        .collect();
    if walk.len() < units.len() && campaign.over_sea.is_none() {
        campaign.over_sea = Some(to);
    }
    walk
}

/// A front: the rival building gone for (none: a place), where, and its soldiers with where they are.
pub(super) type Front = (Option<SimId>, Vec2, Vec<(SimId, Vec2)>);

/// Where the army goes to war, and with whom: the rival building it knows of nearest its base,
/// then — as many fronts as its difficulty has, each with the rules' least soldiers — the next
/// nearest at least the rules' `apart` from those chosen; with none known, where a rival's base
/// would stand on a map mirrored about its centre (its own turned half round). Each front takes
/// its share of the soldiers, those nearest it, the first front first.
pub(super) fn fronts(
    ctx: &Ctx,
    memory: &Memory,
    base: Vec2,
    units: Vec<(SimId, Vec2)>,
) -> Vec<Front> {
    let rules = &ctx.rules.fronts;
    let most = (ctx.level.fronts as usize)
        .min(units.len() / rules.least.max(1) as usize)
        .max(1);
    let mut known: Vec<(SimId, Vec2)> =
        memory.buildings.iter().map(|(id, at)| (*id, *at)).collect();
    known.sort_by(|a, b| {
        a.1.distance(base)
            .total_cmp(&b.1.distance(base))
            .then(a.0.cmp(&b.0))
    });
    let mut targets: Vec<(Option<SimId>, Vec2)> = Vec::new();
    for (id, at) in known {
        if targets.len() < most && targets.iter().all(|(_, t)| t.distance(at) >= rules.apart) {
            targets.push((Some(id), at));
        }
    }
    if targets.is_empty() {
        targets.push((None, -base));
    }
    let mut left = units;
    let count = targets.len();
    targets
        .into_iter()
        .enumerate()
        .map(|(i, (id, at))| {
            let share = left.len().div_ceil(count - i);
            left.sort_by(|a, b| {
                a.1.distance(at)
                    .total_cmp(&b.1.distance(at))
                    .then(a.0.cmp(&b.0))
            });
            let rest = left.split_off(share);
            (id, at, std::mem::replace(&mut left, rest))
        })
        .collect()
}

/// Whether a unit of `kind` is trained as the army: a soldier, not tagged as kept out of it.
pub fn army_unit(data: &GameData, rules: &PlanRules, kind: &str) -> bool {
    worth(data, kind) > 0.0
        && !data
            .unit(kind)
            .is_some_and(|d| d.tags.iter().any(|t| rules.not_army.contains(t)))
}

/// Whether the army may be given another order now.
fn may_order(ctx: &Ctx, campaign: &Campaign) -> bool {
    campaign
        .ordered_at
        .is_none_or(|at| ctx.step.saturating_sub(at) >= (ctx.rules.reorder * HZ as f32) as u64)
}

/// Orders for the `ready` steps, in order.
pub fn carry_out(
    ctx: &Ctx,
    ready: &[Act],
    memory: &mut Memory,
    campaign: &mut Campaign,
    orders: &mut Orders,
) {
    let own = ctx.own;
    let Some(base) = own.base() else { return };
    let room = || own.population.used < own.population.cap;
    campaign.over_sea = None;
    for act in ready {
        match act {
            Act::TrainVillagers => {
                let Some(price) = ctx.data.unit(ctx.villager).map(|d| d.cost) else {
                    continue;
                };
                let queued = own.queued(&Job::Unit(ctx.villager.to_string()));
                for tc in own.centres().filter(|c| c.jobs.is_empty()) {
                    if own.villagers.len() + queued < ctx.villagers as usize
                        && room()
                        && orders.pay(price)
                    {
                        orders.give(
                            CommandKind::Train {
                                building: tc.id,
                                unit: ctx.villager.to_string(),
                            },
                            &[],
                        );
                    }
                }
            }
            Act::TrainArmy(kind) => {
                for b in own
                    .buildings
                    .iter()
                    .filter(|b| &b.kind == kind && b.finished && b.jobs.is_empty())
                {
                    let Some(unit) = super::army::riders_first(ctx, kind).or_else(|| {
                        super::army::pick(
                            ctx.world,
                            ctx.data,
                            ctx.rules,
                            own,
                            ctx.known,
                            kind,
                            ctx.level.counters,
                        )
                    }) else {
                        continue;
                    };
                    let Some(price) = ctx.data.unit(&unit).map(|d| d.cost) else {
                        continue;
                    };
                    if room() && orders.pay(price) {
                        orders.give(
                            CommandKind::Train {
                                building: b.id,
                                unit,
                            },
                            &[],
                        );
                    }
                }
            }
            Act::Train { unit, count } => {
                let Some(price) = ctx.data.unit(unit).map(|d| d.cost) else {
                    continue;
                };
                if !nation::open_now(ctx.world, own.player, unit) {
                    continue;
                }
                let mut have = own.units.get(unit).copied().unwrap_or(0)
                    + own.queued(&Job::Unit(unit.clone()));
                let trains = |kind: &str| {
                    ctx.data
                        .buildings
                        .get(kind)
                        .is_some_and(|d| d.trains.contains(unit))
                };
                for b in own
                    .buildings
                    .iter()
                    .filter(|b| b.finished && b.jobs.is_empty() && trains(&b.kind))
                {
                    if have < *count as usize && room() && orders.pay(price) {
                        orders.give(
                            CommandKind::Train {
                                building: b.id,
                                unit: unit.clone(),
                            },
                            &[],
                        );
                        have += 1;
                    }
                }
            }
            Act::Build(kind) => {
                let Some(def) = ctx.data.buildings.get(kind) else {
                    continue;
                };
                if own.going_up(kind) {
                    continue;
                }
                let near = if def.accepts.is_empty() {
                    None
                } else {
                    site::drop_off_near(
                        ctx.world,
                        ctx.data,
                        own,
                        &def.accepts,
                        base,
                        ctx.rules.reach,
                    )
                };
                let reach = if near.is_some() {
                    2.0 * CELL_SIZE
                } else {
                    ctx.rules.build_near
                };
                let Some(at) =
                    site::spot(ctx.world, ctx.data, own, kind, near.unwrap_or(base), reach)
                else {
                    continue;
                };
                let builders: Vec<SimId> = orders
                    .spare(own, at)
                    .iter()
                    .take(ctx.rules.builders as usize)
                    .map(|v| v.id)
                    .collect();
                if !builders.is_empty() && orders.pay(def.cost) {
                    orders.give(
                        CommandKind::Build {
                            units: builders.clone(),
                            building: kind.clone(),
                            at,
                        },
                        &builders,
                    );
                }
            }
            Act::Research(tech) => {
                let Some(def) = ctx.data.techs.get(tech) else {
                    continue;
                };
                let at = nation::stands_in(ctx.world, own.player, &def.building)
                    .unwrap_or_else(|| def.building.clone());
                if let Some(b) = own
                    .buildings
                    .iter()
                    .find(|b| b.kind == at && b.finished && b.jobs.is_empty())
                {
                    if orders.pay(def.cost) {
                        orders.give(
                            CommandKind::Research {
                                building: b.id,
                                tech: tech.clone(),
                            },
                            &[],
                        );
                    }
                }
            }
            Act::Advance => {
                // Its price is kept back while its town centers are busy too: what they train
                // after does not eat it.
                let Some(next) = age::next(ctx.data, own.age) else {
                    continue;
                };
                if orders.pay(next.cost) {
                    if let Some(tc) = own.centres().find(|c| c.jobs.is_empty()) {
                        orders.give(CommandKind::Advance { building: tc.id }, &[]);
                    }
                }
            }
            Act::Attack => {
                let units = army(ctx, orders, campaign);
                if units.is_empty() || ctx.holding_off() {
                    continue;
                }
                campaign.attacked_at = Some(ctx.step);
                memory.last_war = ctx.step;
                for (front, (target, at, units)) in
                    fronts(ctx, memory, base, units).into_iter().enumerate()
                {
                    let units = walkers(ctx, &units, at, campaign);
                    if units.is_empty() {
                        continue;
                    }
                    let order = match target {
                        Some(id) => CommandKind::Attack {
                            units: units.clone(),
                            target: id,
                        },
                        None => CommandKind::Move {
                            units: units.clone(),
                            to: at,
                        },
                    };
                    tracing::debug!(
                        step = ctx.step,
                        player = own.player.0,
                        front,
                        ?order,
                        "computer player goes to war"
                    );
                    orders.give(order, &units);
                    campaign.ordered_at = Some(ctx.step);
                }
            }
            Act::TakeRegion => {
                let units = army(ctx, orders, campaign);
                if units.is_empty() || !may_order(ctx, campaign) {
                    continue;
                }
                // The nearest it can walk to, else the nearest across the water.
                let target = ctx.world.get_resource::<Regions>().and_then(|r| {
                    r.list
                        .iter()
                        .filter(|r| {
                            matches!(r.kind, RegionKind::Normal | RegionKind::Rich)
                                && r.owner != Some(own.player)
                                && (r.owner.is_none() || !ctx.holding_off())
                        })
                        .min_by(|a, b| {
                            ctx.over_sea(a.centre)
                                .cmp(&ctx.over_sea(b.centre))
                                .then(a.centre.distance(base).total_cmp(&b.centre.distance(base)))
                                .then(a.id.cmp(&b.id))
                        })
                        .map(|r| r.centre)
                });
                let Some(to) = target else { continue };
                let units = walkers(ctx, &units, to, campaign);
                if !units.is_empty() {
                    orders.give(
                        CommandKind::Move {
                            units: units.clone(),
                            to,
                        },
                        &units,
                    );
                    campaign.ordered_at = Some(ctx.step);
                }
            }
            Act::Defend => {
                let units: Vec<SimId> = army(ctx, orders, campaign)
                    .into_iter()
                    .filter(|(_, at)| ctx.walks(*at, base))
                    .map(|(id, _)| id)
                    .collect();
                if units.is_empty() || !may_order(ctx, campaign) {
                    continue;
                }
                if let Some(&(target, _)) = ctx.known.intruders.iter().min_by(|a, b| {
                    a.1.distance(base)
                        .total_cmp(&b.1.distance(base))
                        .then(a.0.cmp(&b.0))
                }) {
                    orders.give(
                        CommandKind::Attack {
                            units: units.clone(),
                            target,
                        },
                        &units,
                    );
                    campaign.ordered_at = Some(ctx.step);
                }
            }
        }
    }
}
