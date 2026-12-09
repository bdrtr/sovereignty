//! Landings (design document, section 12, "Lojistik ve deniz": "Takımada'da çıkarma planlar"):
//! where its army is sent — the region to take, the rival building to fall on — lies on land it
//! cannot walk to from its base, a computer player carries it there by sea.
//!
//! - **The land's parts**: the cells walked on (land and fords), parted into the pieces a unit can
//!   walk between ([`Parts`]), worked out once a match from the pathfinding grid. A map without
//!   islands is one piece, and nothing here does anything on it.
//! - **A voyage**: the army's soldiers that cannot walk where it is sent and that the rules'
//!   transport takes, from one piece of land, as many as its hold, are told to board it — trained at a harbour first, if it has none — and once
//!   all are aboard, or the rules' `board_wait` has passed with some, it sails to the landing
//!   nearest where they were sent and puts them ashore. One voyage at a time.
//! - **Ashore**: its soldiers on another piece of land than its base's take the region there not
//!   yet its own first; else they are the army's, and go on by sea where it is sent next; those
//!   the army leaves where they are fall on the rival building there nearest them. At the army's
//!   reorder pace.

use std::collections::BTreeMap;

use gizmo::ai::pathfinding::GridPos;
use gizmo::ai::{NavGrid, Surface};
use gizmo::prelude::*;

use super::act::{Campaign, Ctx};
use super::orders::Orders;
use super::perception::Memory;
use crate::sim::garrison::Garrison;
use crate::sim::region::{RegionKind, Regions};
use crate::sim::{CommandKind, Job, SimId, SimIndex, SimUnit, HZ};

/// How many rings of cells round a point on the water its land is looked for in (a harbour's
/// middle stands over the water).
const LOOK: i32 = 4;

/// The land's pieces a unit walks between: each walked cell's piece, numbered from 1; 0 the water.
#[derive(Clone, Debug, Default)]
pub struct Parts {
    labels: Vec<u16>,
    width: i32,
    height: i32,
}

impl Parts {
    /// The pieces of `nav`'s land and fords, four cells round each neighbouring.
    pub fn of(nav: &NavGrid) -> Self {
        let (width, height) = (nav.width, nav.height);
        let walked = |x: i32, z: i32| {
            matches!(
                nav.surface_at(GridPos::new(x, 0, z)),
                Surface::Land | Surface::Ford
            )
        };
        let mut labels = vec![0u16; (width * height).max(0) as usize];
        let mut next = 0u16;
        for start in 0..labels.len() {
            let (x, z) = (start as i32 % width, start as i32 / width);
            if labels[start] != 0 || !walked(x, z) {
                continue;
            }
            next += 1;
            labels[start] = next;
            let mut open = vec![(x, z)];
            while let Some((x, z)) = open.pop() {
                for (nx, nz) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
                    let i = (nz * width + nx) as usize;
                    if (0..width).contains(&nx)
                        && (0..height).contains(&nz)
                        && labels[i] == 0
                        && walked(nx, nz)
                    {
                        labels[i] = next;
                        open.push((nx, nz));
                    }
                }
            }
        }
        Self {
            labels,
            width,
            height,
        }
    }

    /// How many pieces there are.
    pub fn count(&self) -> u16 {
        self.labels.iter().copied().max().unwrap_or(0)
    }

    fn label(&self, x: i32, z: i32) -> u16 {
        if (0..self.width).contains(&x) && (0..self.height).contains(&z) {
            self.labels[(z * self.width + x) as usize]
        } else {
            0
        }
    }

    /// The piece world `p` is on: its cell's, or on the water the nearest land's within `LOOK`
    /// rings, the first found ring by ring in the cells' order; 0 if none.
    pub fn at(&self, nav: &NavGrid, p: Vec2) -> u16 {
        let c = nav.world_to_grid(Vec3::new(p.x, 0.0, p.y));
        for ring in 0..=LOOK {
            for dz in -ring..=ring {
                for dx in -ring..=ring {
                    if dx.abs().max(dz.abs()) == ring {
                        let label = self.label(c.x + dx, c.z + dz);
                        if label != 0 {
                            return label;
                        }
                    }
                }
            }
        }
        0
    }
}

/// A voyage under way: the transport, the soldiers told to board it, where they are going, and
/// whether it has sailed.
#[derive(Clone, Debug, PartialEq)]
pub struct Voyage {
    pub transport: SimId,
    pub units: Vec<SimId>,
    pub to: Vec2,
    pub since: u64,
    pub sailed: bool,
}

/// How many are aboard `transport`, if it is afloat still.
fn aboard(world: &World, transport: SimId) -> Option<usize> {
    let e = world.get_resource::<SimIndex>()?.entity(transport)?;
    world.query::<&SimUnit>().get(e)?;
    Some(world.query::<&Garrison>().get(e).map_or(0, |g| g.0.len()))
}

/// Its transports, by id, with how many each carries.
fn transports(ctx: &Ctx) -> Vec<(SimId, usize)> {
    let Some(index) = ctx.world.get_resource::<SimIndex>() else {
        return Vec::new();
    };
    let units = ctx.world.query::<&SimUnit>();
    let kind = &ctx.rules.naval.transport;
    index
        .iter()
        .filter(|(_, e)| {
            units
                .get(*e)
                .is_some_and(|u| u.owner == ctx.own.player && &u.kind == kind)
        })
        .filter_map(|(id, _)| aboard(ctx.world, id).map(|n| (id, n)))
        .collect()
}

/// Its land soldiers on land away from its base, free of orders this weighing, by piece.
fn away(ctx: &Ctx, nav: &NavGrid, orders: &Orders) -> BTreeMap<u16, Vec<(SimId, Vec2)>> {
    let parts = ctx.parts;
    let mut away: BTreeMap<u16, Vec<(SimId, Vec2)>> = BTreeMap::new();
    let Some(base) = ctx.own.base().filter(|_| parts.count() > 1) else {
        return away;
    };
    let home = parts.at(nav, base);
    for s in &ctx.own.soldiers {
        let piece = parts.at(nav, s.at);
        if piece != 0
            && piece != home
            && ctx.data.unit(&s.kind).is_some_and(|d| d.water.is_none())
            && !orders.is_busy(s.id)
        {
            away.entry(piece).or_default().push((s.id, s.at));
        }
    }
    away
}

/// Gives `order` to `units` ashore if their reorder time has come, else keeps them on what they
/// do; says whether it gave it.
fn order_ashore(
    ctx: &Ctx,
    campaign: &mut Campaign,
    orders: &mut Orders,
    piece: u16,
    units: &[SimId],
    order: CommandKind,
) -> bool {
    let reorder = (ctx.rules.reorder * HZ as f32) as u64;
    if campaign
        .ashore_at
        .is_some_and(|at| at != ctx.step && ctx.step.saturating_sub(at) < reorder)
    {
        units.iter().for_each(|u| orders.hold(*u));
        return false;
    }
    tracing::debug!(
        step = ctx.step,
        player = ctx.own.player.0,
        piece,
        ?order,
        "computer player's soldiers ashore"
    );
    orders.give(order, units);
    campaign.ashore_at = Some(ctx.step);
    true
}

/// Its soldiers ashore on land away from its base where a region is not yet its own take it, at
/// the army's reorder pace, kept from the army's orders meanwhile. Before the army is given its
/// orders.
pub fn take_regions(ctx: &Ctx, campaign: &mut Campaign, orders: &mut Orders) {
    let Some(nav) = ctx.world.get_resource::<NavGrid>() else {
        return;
    };
    let Some(regions) = ctx.world.get_resource::<Regions>() else {
        return;
    };
    for (piece, soldiers) in away(ctx, &nav, orders) {
        let near = soldiers[0].1;
        let region = regions
            .list
            .iter()
            .filter(|r| {
                matches!(r.kind, RegionKind::Normal | RegionKind::Rich)
                    && r.owner != Some(ctx.own.player)
                    && (r.owner.is_none() || !ctx.holding_off())
                    && ctx.parts.at(&nav, r.centre) == piece
            })
            .min_by(|a, b| {
                a.centre
                    .distance(near)
                    .total_cmp(&b.centre.distance(near))
                    .then(a.id.cmp(&b.id))
            });
        if let Some(r) = region {
            let units: Vec<SimId> = soldiers.iter().map(|s| s.0).collect();
            order_ashore(
                ctx,
                campaign,
                orders,
                piece,
                &units,
                CommandKind::Move {
                    units: units.clone(),
                    to: r.centre,
                },
            );
        }
    }
}

/// Its soldiers ashore on land away from its base the army's orders left alone fall on the rival
/// building there nearest them, at the army's reorder pace — it is at war, as when it attacks on
/// foot. After the army is given its orders and the voyage has taken its soldiers.
pub fn fight(ctx: &Ctx, memory: &mut Memory, campaign: &mut Campaign, orders: &mut Orders) {
    let Some(nav) = ctx
        .world
        .get_resource::<NavGrid>()
        .filter(|_| !ctx.holding_off())
    else {
        return;
    };
    for (piece, soldiers) in away(ctx, &nav, orders) {
        let near = soldiers[0].1;
        let rival = memory
            .buildings
            .iter()
            .filter(|(_, at)| ctx.parts.at(&nav, **at) == piece)
            .min_by(|a, b| {
                a.1.distance(near)
                    .total_cmp(&b.1.distance(near))
                    .then(a.0.cmp(b.0))
            })
            .map(|(id, _)| *id);
        if let Some(target) = rival {
            let units: Vec<SimId> = soldiers.iter().map(|s| s.0).collect();
            if order_ashore(
                ctx,
                campaign,
                orders,
                piece,
                &units,
                CommandKind::Attack {
                    units: units.clone(),
                    target,
                },
            ) {
                campaign.attacked_at = Some(ctx.step);
                memory.last_war = ctx.step;
            }
        }
    }
}

/// The voyage: under way, carried on; else, with the army wanted across the water this weighing
/// (the campaign's `over_sea`), begun with its soldiers that cannot walk there, from one piece of
/// land — its base's if any are there, else where the most are. After the army is given its orders.
pub fn sail(ctx: &Ctx, campaign: &mut Campaign, orders: &mut Orders) {
    let parts = ctx.parts;
    let (Some(nav), Some(base)) = (ctx.world.get_resource::<NavGrid>(), ctx.own.base()) else {
        return;
    };
    if parts.count() < 2 {
        return;
    }
    let wait = (ctx.rules.naval.board_wait * HZ as f32) as u64;
    if let Some(v) = campaign.voyage.as_mut() {
        let Some(load) = aboard(ctx.world, v.transport) else {
            tracing::debug!(
                step = ctx.step,
                player = ctx.own.player.0,
                transport = v.transport.0,
                "computer player's transport is lost"
            );
            campaign.voyage = None;
            return;
        };
        if v.sailed {
            if load == 0 {
                tracing::debug!(step = ctx.step, player = ctx.own.player.0, to = ?v.to, "computer player's landing is ashore");
                campaign.voyage = None;
            }
            return;
        }
        let waiting = v
            .units
            .iter()
            .filter(|id| ctx.own.soldiers.iter().any(|s| s.id == **id))
            .count();
        let waited = ctx.step.saturating_sub(v.since);
        if load > 0 && (waiting == 0 || waited >= wait) {
            tracing::info!(
                step = ctx.step,
                player = ctx.own.player.0,
                aboard = load,
                x = v.to.x,
                z = v.to.y,
                "computer player's transport sails"
            );
            orders.give(
                CommandKind::Unload {
                    units: vec![v.transport],
                    at: v.to,
                },
                &[v.transport],
            );
            v.sailed = true;
        } else if load == 0 && waited >= 2 * wait {
            campaign.voyage = None;
        }
        return;
    }
    let Some(to) = campaign.over_sea else { return };
    let kind = &ctx.rules.naval.transport;
    let Some(capacity) = ctx
        .data
        .unit(kind)
        .and_then(|u| u.hold.as_ref())
        .map(|h| h.capacity as usize)
    else {
        return;
    };
    let Some(&(transport, _)) = transports(ctx).iter().find(|(_, load)| *load == 0) else {
        // A transport from a harbour, if none is on its way.
        if ctx.own.queued(&Job::Unit(kind.clone())) == 0 {
            let harbour = ctx
                .own
                .buildings
                .iter()
                .find(|b| b.kind == ctx.rules.naval.harbour && b.finished && b.jobs.is_empty());
            if let (Some(h), Some(price)) = (harbour, ctx.data.unit(kind).map(|u| u.cost)) {
                if ctx.own.population.used < ctx.own.population.cap && orders.pay(price) {
                    orders.give(
                        CommandKind::Train {
                            building: h.id,
                            unit: kind.clone(),
                        },
                        &[],
                    );
                }
            }
        }
        return;
    };
    let there = parts.at(&nav, to);
    let mut by_piece: BTreeMap<u16, Vec<SimId>> = BTreeMap::new();
    for s in &ctx.own.soldiers {
        let piece = parts.at(&nav, s.at);
        if piece != 0
            && piece != there
            && !orders.is_busy(s.id)
            && crate::sim::transport::holds(ctx.data, kind, &s.kind)
        {
            by_piece.entry(piece).or_default().push(s.id);
        }
    }
    let home = parts.at(&nav, base);
    let Some(mut units) = by_piece
        .remove(&home)
        .or_else(|| by_piece.into_values().max_by_key(|u| u.len()))
    else {
        return;
    };
    units.truncate(capacity);
    tracing::info!(
        step = ctx.step,
        player = ctx.own.player.0,
        units = units.len(),
        x = to.x,
        z = to.y,
        "computer player plans a landing"
    );
    orders.give(
        CommandKind::Board {
            units: units.clone(),
            transport,
        },
        &units,
    );
    campaign.voyage = Some(Voyage {
        transport,
        units,
        to,
        since: ctx.step,
        sailed: false,
    });
}
